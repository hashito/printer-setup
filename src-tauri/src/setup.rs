//! プリンタの登録（ポート作成・ドライバ追加・プリンタ追加）。管理者権限が要る処理はここだけ。
use crate::model::{clean_text, InstalledPrinter};
use crate::win::{cmd, is_admin, json_array, powershell, ps_quote};
use serde::{Deserialize, Serialize};
use std::net::Ipv4Addr;

/// Windows に最初から入っている汎用ドライバ（再配布不要）
pub const CLASS_DRIVERS: &[&str] = &[
    "Microsoft IPP Class Driver",
    "Microsoft PCL6 Class Driver",
    "Microsoft PS Class Driver",
    "Generic / Text Only",
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub printers: Vec<InstalledPrinter>,
    pub drivers: Vec<String>,
    pub is_admin: bool,
    pub error: Option<String>,
    /// モックモード（シミュレータ相手・登録はドライラン）
    pub mock: bool,
}

pub fn find_ipv4(s: &str) -> Option<String> {
    s.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .find(|t| t.parse::<Ipv4Addr>().is_ok())
        .map(|t| t.to_string())
}

pub fn system_info() -> SystemInfo {
    let script = r#"
$ports = @{}; foreach ($p in Get-PrinterPort) { $ports[$p.Name] = $p }
$pr = foreach ($x in Get-Printer) {
  $p = $ports[$x.PortName]; $h = $null
  if ($p) { $h = $p.PrinterHostAddress; if (-not $h) { $h = $p.LprHostAddress } }
  [pscustomobject]@{ Name = $x.Name; Driver = $x.DriverName; Port = $x.PortName; Host = $h }
}
$dr = @(Get-PrinterDriver | Select-Object -ExpandProperty Name | Sort-Object -Unique)
[pscustomobject]@{ printers = @($pr); drivers = $dr } | ConvertTo-Json -Compress -Depth 4
"#;
    let mut info = SystemInfo {
        printers: vec![],
        drivers: vec![],
        is_admin: is_admin(),
        error: None,
        mock: crate::mock::enabled(),
    };
    match powershell(script) {
        Ok(s) => {
            let v: serde_json::Value = serde_json::from_str(s.trim()).unwrap_or_default();
            let prs = v
                .get("printers")
                .map(|x| json_array(&x.to_string()))
                .unwrap_or_default();
            for p in prs {
                let g = |k: &str| {
                    p.get(k)
                        .and_then(|x| x.as_str())
                        .map(clean_text)
                        .unwrap_or_default()
                };
                let port = g("Port");
                let host = Some(g("Host"))
                    .filter(|h| !h.is_empty())
                    .or_else(|| find_ipv4(&port));
                info.printers.push(InstalledPrinter {
                    name: g("Name"),
                    driver: g("Driver"),
                    port,
                    host,
                });
            }
            if let Some(serde_json::Value::Array(d)) = v.get("drivers") {
                info.drivers = d
                    .iter()
                    .filter_map(|x| x.as_str().map(clean_text))
                    .collect();
            } else if let Some(serde_json::Value::String(d)) = v.get("drivers") {
                info.drivers = vec![clean_text(d)];
            }
        }
        Err(e) => info.error = Some(e),
    }
    for c in CLASS_DRIVERS {
        if !info.drivers.iter().any(|d| d == c) {
            info.drivers.push(c.to_string());
        }
    }
    info
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    /// "ipp" / "raw" / "lpr" / "usb-rescan"
    pub method: String,
    pub name: String,
    pub ip: Option<String>,
    pub ipp_path: Option<String>,
    #[serde(default)]
    pub ipp_tls: bool,
    #[serde(default)]
    pub ipp_port: Option<u16>,
    pub raw_port: Option<u16>,
    pub lpr_queue: Option<String>,
    pub driver: Option<String>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ApplyResult {
    pub ok: bool,
    pub printer_name: Option<String>,
    pub message: String,
    pub cancelled: bool,
}

/// プリンタ名に使えない文字を除く
pub fn safe_name(s: &str) -> String {
    let t: String = clean_text(s)
        .chars()
        .filter(|c| !matches!(c, '\\' | ',' | '!' | '"'))
        .take(100)
        .collect();
    let t = t.trim().to_string();
    if t.is_empty() {
        "プリンタ".into()
    } else {
        t
    }
}

fn safe_path(s: &str) -> String {
    s.trim_start_matches('/')
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '_' | '-' | '.'))
        .take(80)
        .collect()
}

/// 実行する PowerShell を組み立てる（値はすべて検査・引用済み）
pub fn build_script(p: &Plan, result_path: &str) -> Result<(String, String), String> {
    let name = safe_name(&p.name);
    let body = match p.method.as_str() {
        "usb-rescan" => "pnputil.exe /scan-devices | Out-Null".to_string(),
        "ipp" | "raw" | "lpr" => {
            let ip: Ipv4Addr =
                p.ip.as_deref()
                    .unwrap_or("")
                    .parse()
                    .map_err(|_| "IP アドレスが正しくありません".to_string())?;
            match p.method.as_str() {
                "ipp" => {
                    let path = safe_path(p.ipp_path.as_deref().unwrap_or("ipp/print"));
                    let url = if p.ipp_tls {
                        format!("https://{ip}:{}/{path}", p.ipp_port.unwrap_or(443))
                    } else {
                        format!("http://{ip}:{}/{path}", p.ipp_port.unwrap_or(631))
                    };
                    format!("Add-Printer -Name $name -IppURL {}", ps_quote(&url))
                }
                m => {
                    let drv = p
                        .driver
                        .as_deref()
                        .map(clean_text)
                        .filter(|d| !d.is_empty())
                        .ok_or("ドライバを選んでください")?;
                    let port_cmd = if m == "raw" {
                        let n = p.raw_port.unwrap_or(9100);
                        format!("$port = 'IP_{ip}'; if ({n} -ne 9100) {{ $port = 'IP_{ip}_{n}' }}\nif (-not (Get-PrinterPort -Name $port -ErrorAction SilentlyContinue)) {{ Add-PrinterPort -Name $port -PrinterHostAddress '{ip}' -PortNumber {n} }}")
                    } else {
                        let q: String = p
                            .lpr_queue
                            .as_deref()
                            .unwrap_or("lp")
                            .chars()
                            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
                            .take(40)
                            .collect();
                        let q = if q.is_empty() { "lp".to_string() } else { q };
                        format!("$port = 'LPR_{ip}_{q}'\nif (-not (Get-PrinterPort -Name $port -ErrorAction SilentlyContinue)) {{ Add-PrinterPort -Name $port -LprHostAddress '{ip}' -LprQueueName '{q}' -LprByteCounting }}")
                    };
                    format!(
                        "$drv = {}\nif (-not (Get-PrinterDriver -Name $drv -ErrorAction SilentlyContinue)) {{ Add-PrinterDriver -Name $drv }}\n{port_cmd}\nAdd-Printer -Name $name -DriverName $drv -PortName $port",
                        ps_quote(&drv)
                    )
                }
            }
        }
        _ => return Err("接続方法が正しくありません".into()),
    };
    let script = format!(
        r#"$ErrorActionPreference = 'Stop'
$r = [ordered]@{{ ok = $false; name = $null; message = '' }}
try {{
  $name = {q_name}
  $base = $name; $i = 2
  while (Get-Printer -Name $name -ErrorAction SilentlyContinue) {{ $name = "$base ($i)"; $i++ }}
  {body}
  $r.ok = $true; $r.name = $name
}} catch {{ $r.message = $_.Exception.Message }}
$r | ConvertTo-Json -Compress | Set-Content -LiteralPath {q_res} -Encoding UTF8
"#,
        q_name = ps_quote(&name),
        q_res = ps_quote(result_path),
    );
    Ok((script, name))
}

fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        s.push(if c.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    s
}

pub(crate) fn encoded(script: &str) -> String {
    let utf16: Vec<u8> = script
        .encode_utf16()
        .flat_map(|u| u.to_le_bytes())
        .collect();
    b64(&utf16)
}

/// 昇格して実行できなかったとき
pub struct ElevatedError {
    pub cancelled: bool,
    pub message: String,
}

/// スクリプトを管理者として実行し、スクリプトが result_path に書いた JSON を返す（読んだら消す）。
/// 管理者でなければ UAC で昇格する（スクリプトはファイルに置かず引数で渡す）。
pub fn run_elevated(
    script: &str,
    result_path: &std::path::Path,
) -> Result<serde_json::Value, ElevatedError> {
    let enc = encoded(script);
    let run = if is_admin() {
        cmd("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-EncodedCommand",
                &enc,
            ])
            .output()
    } else {
        let outer = format!(
            "Start-Process -FilePath powershell.exe -Verb RunAs -Wait -WindowStyle Hidden -ArgumentList '-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-EncodedCommand','{enc}'"
        );
        cmd("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &outer])
            .output()
    };
    let out = run.map_err(|e| ElevatedError {
        cancelled: false,
        message: format!("起動できませんでした: {e}"),
    })?;
    // 結果ファイルは先に空で作ってあるので、空のままならスクリプトは書いていない（キャンセル・失敗）
    let text = std::fs::read_to_string(result_path)
        .ok()
        .filter(|t| !t.trim_start_matches('\u{feff}').trim().is_empty());
    let _ = std::fs::remove_file(result_path);
    let Some(text) = text else {
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        let cancelled =
            err.contains("canceled") || err.contains("キャンセル") || err.contains("取り消");
        return Err(ElevatedError {
            cancelled,
            message: if cancelled {
                "管理者の確認がキャンセルされました".into()
            } else {
                format!("設定できませんでした: {}", clean_text(&err))
            },
        });
    };
    Ok(serde_json::from_str(text.trim_start_matches('\u{feff}').trim()).unwrap_or_default())
}

/// 管理者権限の PowerShell が結果を書くファイルを、推測できない名前で先に作る。
/// 名前が分かると、承認までの間にリンクへ差し替えられ、管理者権限で別の場所へ書かされるおそれがあるため。
pub fn new_result_file(prefix: &str) -> Result<std::path::PathBuf, String> {
    use std::hash::{BuildHasher, Hasher};
    for _ in 0..8 {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
        );
        let a = h.finish();
        let b = std::collections::hash_map::RandomState::new().hash_one(a);
        let path = std::env::temp_dir().join(format!("{prefix}-{a:016x}{b:016x}.json"));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("作業用のファイルを作れませんでした: {e}")),
        }
    }
    Err("作業用のファイルを作れませんでした".into())
}

pub fn apply(p: &Plan) -> ApplyResult {
    let res_path = match new_result_file("printer-setup") {
        Ok(x) => x,
        Err(e) => {
            return ApplyResult {
                message: e,
                ..Default::default()
            }
        }
    };
    let res_str = res_path.to_string_lossy().to_string();
    let (script, _name) = match build_script(p, &res_str) {
        Ok(x) => x,
        Err(e) => {
            let _ = std::fs::remove_file(&res_path);
            return ApplyResult {
                message: e,
                ..Default::default()
            };
        }
    };
    if crate::mock::enabled() {
        let _ = std::fs::remove_file(&res_path);
        return ApplyResult {
            ok: true,
            printer_name: Some(_name),
            message: format!(
                "モックモードなので実行していません。実行するはずだったスクリプト:
{script}"
            ),
            cancelled: false,
        };
    }
    let v = match run_elevated(&script, &res_path) {
        Ok(v) => v,
        Err(e) => {
            return ApplyResult {
                cancelled: e.cancelled,
                message: e.message,
                ..Default::default()
            }
        }
    };
    ApplyResult {
        ok: v.get("ok").and_then(|x| x.as_bool()).unwrap_or(false),
        printer_name: v.get("name").and_then(|x| x.as_str()).map(clean_text),
        message: v
            .get("message")
            .and_then(|x| x.as_str())
            .map(clean_text)
            .unwrap_or_default(),
        cancelled: false,
    }
}

/// Windows 標準のテストページを印刷する
pub fn test_print(name: &str) -> Result<(), String> {
    let n = safe_name(name);
    if crate::mock::enabled() {
        return Ok(());
    }
    cmd("rundll32.exe")
        .args(["printui.dll,PrintUIEntry", "/k", "/n", &n])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn script_quotes_hostile_name() {
        let p = Plan {
            method: "raw".into(),
            name: "x'; Remove-Item C:\\ -Recurse; '".into(),
            ip: Some("10.0.0.2".into()),
            ipp_path: None,
            ipp_tls: false,
            ipp_port: None,
            raw_port: Some(9100),
            lpr_queue: None,
            driver: Some("Microsoft PCL6 Class Driver".into()),
        };
        let (s, _) = build_script(&p, "C:\\t\\r.json").unwrap();
        assert!(s.contains("$name = 'x''; Remove-Item C: -Recurse; '''"));
    }
    #[test]
    fn rejects_bad_ip() {
        let p = Plan {
            method: "ipp".into(),
            name: "a".into(),
            ip: Some("10.0.0.2; calc".into()),
            ipp_path: None,
            ipp_tls: false,
            ipp_port: None,
            raw_port: None,
            lpr_queue: None,
            driver: None,
        };
        assert!(build_script(&p, "r").is_err());
    }
    #[test]
    fn base64_matches() {
        assert_eq!(b64(b"hello"), "aGVsbG8=");
    }
}
