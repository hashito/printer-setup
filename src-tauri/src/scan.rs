//! スキャンの「おすすめのつなぎ方」の判定と、Windows 側のスキャナ一覧
use crate::catalog::{detect_vendor, Link, Vendor};
use crate::escl::EsclInfo;
use crate::model::Device;
use serde::{Deserialize, Serialize};

/// このパソコンに入っているスキャナ（WIA / Image クラス）
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct InstalledScanner {
    pub name: String,
    /// "USB\…" / "SWD\…" / "WSD\…" など
    pub id: String,
    /// ドライバのサービス名やクラス（表示用）
    #[serde(default)]
    pub kind: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ScannerInfo {
    pub scanners: Vec<InstalledScanner>,
    pub win: WinVersion,
    pub error: Option<String>,
}

const SCANNER_SCRIPT: &str = r#"
$b = 0; $u = 0; try { $cv = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'; $b = [int]$cv.CurrentBuildNumber; $u = [int]$cv.UBR } catch {}
$s = Get-CimInstance Win32_PnPEntity | Where-Object { $_.PNPClass -eq 'Image' -and $_.ConfigManagerErrorCode -eq 0 } | ForEach-Object {
  [pscustomobject]@{ name = $_.Name; id = $_.PNPDeviceID; kind = $_.Service }
}
[pscustomobject]@{ build = $b; ubr = $u; scanners = @($s) } | ConvertTo-Json -Compress -Depth 4
"#;

/// このパソコンで使えるスキャナ（Image クラスでドライバが入っているもの）と Windows の版
pub fn scanner_info() -> ScannerInfo {
    if crate::mock::enabled() {
        // モックでは「Windows 11 24H2・スキャナなし」として扱う（実機の状態は見ない）
        return ScannerInfo {
            win: WinVersion {
                build: 26100,
                ubr: 0,
            },
            ..Default::default()
        };
    }
    match crate::win::powershell(SCANNER_SCRIPT) {
        Ok(s) => parse_scanner_info(&s),
        Err(e) => ScannerInfo {
            error: Some(e),
            ..Default::default()
        },
    }
}

pub fn parse_scanner_info(s: &str) -> ScannerInfo {
    let v: serde_json::Value = serde_json::from_str(s.trim()).unwrap_or_default();
    let scanners = v
        .get("scanners")
        .map(|x| crate::win::json_array(&x.to_string()))
        .unwrap_or_default()
        .iter()
        .filter_map(|x| {
            let g = |k: &str| {
                x.get(k)
                    .and_then(|y| y.as_str())
                    .map(crate::model::clean_text)
                    .unwrap_or_default()
            };
            let name = g("name");
            (!name.is_empty()).then(|| InstalledScanner {
                name,
                id: g("id"),
                kind: g("kind"),
            })
        })
        .collect();
    // 数値でも文字列（レジストリの CurrentBuild は REG_SZ）でも読む
    let num = |k: &str| {
        v.get(k)
            .and_then(|b| b.as_u64().or_else(|| b.as_str()?.trim().parse().ok()))
            .unwrap_or(0) as u32
    };
    ScannerInfo {
        scanners,
        win: WinVersion {
            build: num("build"),
            ubr: num("ubr"),
        },
        error: None,
    }
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct TestScanResult {
    pub ok: bool,
    /// 保存した画像の場所
    pub path: Option<String>,
    pub message: String,
}

/// テストスキャン: WIA で 1 枚（150dpi・カラー）読み取って「ピクチャ」に保存し、開く。
/// 管理者権限は要らない。モックでは実行しない。
pub fn test_scan(name: &str) -> TestScanResult {
    let name = crate::model::clean_text(name);
    let script = test_scan_script(&name);
    if crate::mock::enabled() {
        return TestScanResult {
            ok: true,
            path: None,
            message: format!(
                "モックモードなので読み取りはしていません。実行するはずだったスクリプト:\n{script}"
            ),
        };
    }
    match crate::win::powershell(&script) {
        Ok(out) => {
            let v: serde_json::Value = serde_json::from_str(out.trim()).unwrap_or_default();
            let ok = v.get("ok").and_then(|x| x.as_bool()).unwrap_or(false);
            let path = v
                .get("path")
                .and_then(|x| x.as_str())
                .map(crate::model::clean_text);
            if ok {
                if let Some(p) = &path {
                    let _ = crate::win::cmd("explorer.exe").arg(p).spawn();
                }
            }
            TestScanResult {
                ok,
                path,
                message: v
                    .get("message")
                    .and_then(|x| x.as_str())
                    .map(crate::model::clean_text)
                    .unwrap_or_default(),
            }
        }
        Err(e) => TestScanResult {
            message: format!("読み取れませんでした: {}", crate::model::clean_text(&e)),
            ..Default::default()
        },
    }
}

pub fn test_scan_script(name: &str) -> String {
    format!(
        r#"$r = [ordered]@{{ ok = $false; path = $null; message = '' }}
try {{
  $want = {q}
  $dm = New-Object -ComObject WIA.DeviceManager
  $all = @($dm.DeviceInfos | Where-Object {{ $_.Type -eq 1 }})
  if ($all.Count -eq 0) {{ throw 'Windows から使えるスキャナがありません（ドライバや追加がまだかもしれません）' }}
  $info = $all | Where-Object {{ $_.Properties.Item('Name').Value -eq $want }} | Select-Object -First 1
  if (-not $info) {{ $info = $all | Where-Object {{ $want -and ($_.Properties.Item('Name').Value -like "*$want*" -or $want -like ('*' + $_.Properties.Item('Name').Value + '*')) }} | Select-Object -First 1 }}
  if (-not $info -and $all.Count -eq 1) {{ $info = $all[0] }}
  if (-not $info) {{ throw "「$want」が WIA のスキャナ一覧に見つかりません" }}
  $dev = $info.Connect()
  $item = $dev.Items.Item(1)
  foreach ($p in $item.Properties) {{
    if ($p.PropertyID -eq 6147 -or $p.PropertyID -eq 6148) {{ try {{ $p.Value = 150 }} catch {{}} }}
    if ($p.PropertyID -eq 6146) {{ try {{ $p.Value = 1 }} catch {{}} }}
  }}
  $img = $item.Transfer('{{B96B3CAB-0728-11D3-9D7B-0000F81EF32E}}')
  $dir = Join-Path ([Environment]::GetFolderPath('MyPictures')) 'プリンタかんたん接続'
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  $path = Join-Path $dir ('テストスキャン-' + (Get-Date -Format 'yyyyMMdd-HHmmss') + '.jpg')
  $ip = New-Object -ComObject WIA.ImageProcess
  $ip.Filters.Add($ip.FilterInfos.Item('Convert').FilterID)
  $ip.Filters.Item(1).Properties.Item('FormatID').Value = '{{B96B3CAE-0728-11D3-9D7B-0000F81EF32E}}'
  $ip.Filters.Item(1).Properties.Item('Quality').Value = 85
  $img = $ip.Apply($img)
  $img.SaveFile($path)
  $r.ok = $true; $r.path = $path; $r.message = '読み取りました'
}} catch {{
  $m = $_.Exception.Message
  if ($m -match '0x80210003|紙|paper') {{ $m = '原稿がセットされていないようです。原稿台か ADF に紙を置いてください' }}
  elseif ($m -match '0x80210006|busy|使用中') {{ $m = 'スキャナが使用中です。少し待ってからもう一度試してください' }}
  elseif ($m -match '0x80210005|offline|オフライン') {{ $m = 'スキャナにつながりません。電源とネットワークを確かめてください' }}
  $r.message = $m
}}
$r | ConvertTo-Json -Compress"#,
        q = crate::win::ps_quote(name)
    )
}

/// 「Windows スキャン」アプリ（Microsoft 製・無料）の Store ID と起動名
pub const WINDOWS_SCAN_STORE_ID: &str = "9WZDNCRFJ3PV";
pub const WINDOWS_SCAN_AUMID: &str = "Microsoft.WindowsScan_8wekyb3d8bbwe!App";

pub fn open_scan_app() -> Result<(), String> {
    if crate::mock::enabled() {
        return Ok(());
    }
    let installed = crate::win::powershell(
        "[bool](Get-AppxPackage -Name Microsoft.WindowsScan -ErrorAction SilentlyContinue)",
    )
    .map(|s| s.trim().eq_ignore_ascii_case("true"))
    .unwrap_or(false);
    let target = if installed {
        format!("shell:AppsFolder\\{WINDOWS_SCAN_AUMID}")
    } else {
        format!("ms-windows-store://pdp/?ProductId={WINDOWS_SCAN_STORE_ID}")
    };
    crate::win::cmd("explorer.exe")
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// 管理画面として開いてよい URL: http(s)://<プライベート IPv4>[:port]/… だけ
pub fn allowed_admin_url(url: &str) -> bool {
    admin_host(url).is_some_and(|ip| ip.is_private() || ip.is_loopback() || ip.is_link_local())
}

/// http(s)://<IPv4>[:port]/… の IPv4。それ以外の形（名前・@・空白・引用符入り）は None
fn admin_host(url: &str) -> Option<std::net::Ipv4Addr> {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))?;
    if rest
        .chars()
        .any(|c| c.is_whitespace() || c == '"' || c == '\'' || c == '\\' || c == '@')
    {
        return None;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host
        .rsplit_once(':')
        .map(|(h, p)| {
            if p.chars().all(|c| c.is_ascii_digit()) {
                h
            } else {
                host
            }
        })
        .unwrap_or(host);
    host.parse().ok()
}

/// 機器が名乗った管理画面の URL は、その機器自身の IP を指すときだけ使う
/// （LAN 上の偽の機器に、パソコン自身や別の機械の画面を開かせないため）
fn same_host(url: &str, ip: Option<&str>) -> bool {
    let want = ip.and_then(|i| i.parse::<std::net::Ipv4Addr>().ok());
    want.is_some() && admin_host(url) == want
}

/// Windows の版（eSCL のクラスドライバの有無の判定に使う）
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct WinVersion {
    /// 例 26100（Windows 11 24H2）
    pub build: u32,
    /// 更新の番号（UBR。例 19045.**1806**）
    #[serde(default)]
    pub ubr: u32,
}

impl WinVersion {
    /// eSCL（Mopria スキャン）のスキャナを Windows 標準で使えるか。
    /// Windows 10 は 2022-06 のプレビュー更新 KB5014666（19042〜19045 の .1806 以降）で入った。
    /// Windows 11 は全版で使える扱い（Mopria の案内「June 2022 Update 以降」）。
    /// 出典と確度は docs/research/scan-protocols.md「A. Windows の eSCL 対応」。
    pub fn escl_class_driver(&self) -> bool {
        self.build >= 22000 || ((19042..=19045).contains(&self.build) && self.ubr >= 1806)
    }
    pub fn is_windows11(&self) -> bool {
        self.build >= 22000
    }
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ScanRecommendation {
    /// "escl" / "wsd" / "usb-ready" / "usb-driver" / "vendor"
    pub method: String,
    pub title: String,
    pub reason: String,
    /// 見つかったスキャン方式
    pub protocols: Vec<String>,
    /// 読み取り口（原稿台 / ADF / ADF（両面））
    pub sources: Vec<String>,
    pub vendor: Option<Vendor>,
    /// メーカーのスキャン用ソフト（対応表にあれば）
    pub app: Option<Link>,
    /// すでにこのパソコンで使えるスキャナの名前
    pub already: Vec<String>,
    /// 複合機の管理画面（スキャン to フォルダ・メールの設定先）
    pub admin_url: Option<String>,
    /// 複合機のパネルから PC へ送る（スキャン to フォルダ）を案内してよいか
    pub push_to_pc: bool,
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

fn already_installed(
    d: &Device,
    escl: Option<&EsclInfo>,
    installed: &[InstalledScanner],
) -> Vec<String> {
    let token = crate::catalog::model_token(d, None).or_else(|| {
        escl.and_then(|e| e.make_and_model.clone()).and_then(|m| {
            m.split_whitespace()
                .map(norm)
                .filter(|t| t.len() >= 4 && t.chars().any(|c| c.is_ascii_digit()))
                .max_by_key(|t| t.len())
        })
    });
    installed
        .iter()
        .filter(|s| {
            let n = norm(&s.name);
            let by_ip =
                d.ip.as_ref()
                    .map(|ip| s.id.contains(ip.as_str()))
                    .unwrap_or(false);
            by_ip
                || token
                    .as_ref()
                    .map(|t| n.contains(t.as_str()))
                    .unwrap_or(false)
        })
        .map(|s| s.name.clone())
        .collect()
}

/// eSCL を問い合わせるか（画面の「しらべる」とテストで同じ条件）。
/// ネットワークの機械で、スキャンの手がかりがあるか、印刷できる（複合機かもしれない）ものは聞いてみる。
pub fn wants_escl(d: &Device) -> bool {
    d.connection == "network" && (d.has("scan") || d.has("print"))
}

pub fn recommend(
    d: &Device,
    escl: Option<&EsclInfo>,
    installed: &[InstalledScanner],
    win: &WinVersion,
) -> ScanRecommendation {
    let vendor = detect_vendor(d, None).or_else(|| {
        escl.and_then(|e| e.make_and_model.as_ref()).and_then(|m| {
            let mut x = Device::default();
            x.name = m.clone();
            detect_vendor(&x, None)
        })
    });
    let mut protocols = d.scan_protocols.clone();
    if escl.map(|e| e.ok).unwrap_or(false) && !protocols.iter().any(|p| p == "eSCL") {
        protocols.insert(0, "eSCL".into());
    }
    let has = |p: &str| protocols.iter().any(|x| x == p);
    let admin_url = escl
        .and_then(|e| e.admin_uri.clone())
        .filter(|u| same_host(u, d.ip.as_deref()))
        .or_else(|| {
            d.details
                .iter()
                .filter(|(k, _)| k == "管理画面")
                .map(|(_, v)| v.clone())
                .find(|u| same_host(u, d.ip.as_deref()))
        })
        .or_else(|| d.ip.as_ref().map(|ip| format!("http://{ip}/")));
    let mut r = ScanRecommendation {
        vendor: vendor.clone(),
        app: vendor.as_ref().and_then(|v| v.scan_app.clone()),
        already: already_installed(d, escl, installed),
        sources: escl.map(|e| e.sources.clone()).unwrap_or_default(),
        admin_url: if d.connection == "network" {
            admin_url
        } else {
            None
        },
        push_to_pc: d.connection == "network" && d.has("print"),
        ..Default::default()
    };

    if d.connection == "usb" {
        let no_driver = d
            .details
            .iter()
            .any(|(k, v)| k == "スキャナのドライバ" && v.contains("未インストール"));
        if no_driver {
            r.method = "usb-driver".into();
            r.title = "スキャナのドライバが必要です".into();
            r.reason = "USB で見えていますが、スキャン用のドライバが入っていません。メーカーのページからスキャナのドライバ（WIA / TWAIN）を入れたあと「もう一度しらべる」を押してください。".into();
        } else {
            r.method = "usb-ready".into();
            r.title = "USB でスキャンできます".into();
            r.reason = "スキャナのドライバが入っています。「Windows スキャン」などのアプリから読み取れます。".into();
            if !has("WIA") {
                protocols.push("WIA".into());
            }
        }
        r.protocols = protocols;
        return r;
    }

    let escl_seen = has("eSCL");
    let wsd = has("WSD Scan");
    if escl_seen && win.escl_class_driver() {
        r.method = "escl".into();
        r.title = "ドライバなしでスキャンできます（おすすめ）".into();
        r.reason = "このスキャナは eSCL（Mopria スキャン / AirScan）に対応しています。Windows の標準ドライバで読み取れるので、メーカーのソフトを入れなくてOKです（Windows の一覧に出ないときは、Mopria 認定外の機種かもしれません。そのときはメーカーのソフトを使ってください）。".into();
    } else if wsd {
        r.method = "wsd".into();
        r.title = "Windows の標準機能（WSD スキャン）でスキャンできます".into();
        r.reason = if escl_seen {
            "このスキャナは WSD スキャンに対応しています。いまの Windows は eSCL の標準ドライバが無いので、WSD で追加します。".into()
        } else {
            "このスキャナは WSD スキャンに対応しています。Windows の標準ドライバで読み取れます。"
                .into()
        };
    } else if escl_seen {
        r.method = "vendor".into();
        r.title = "メーカーのスキャン用ソフトが必要です".into();
        r.reason = "このスキャナは eSCL に対応していますが、いまの Windows には eSCL の標準ドライバがありません（Windows Update で 2022 年 6 月以降の更新を入れると使えます）。それまではメーカーのスキャン用ソフトを使ってください。".into();
    } else {
        r.method = "vendor".into();
        r.title = "メーカーのスキャン用ソフトが必要です".into();
        r.reason = match &vendor {
            Some(v) => format!("このスキャナは {} 独自の方式で読み取ります。下のリンクからスキャン用のドライバとソフトを入れてください。", v.name_ja),
            None => "メーカーが分かりませんでした。本体の型番でメーカーのサポートページを探して、スキャン用のドライバを入れてください。".into(),
        };
    }
    r.protocols = protocols;
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_url_only_for_local_machines() {
        assert!(allowed_admin_url("http://192.168.1.20/"));
        assert!(allowed_admin_url("https://10.0.0.5:8443/airprint"));
        assert!(allowed_admin_url("http://169.254.10.2"));
        assert!(!allowed_admin_url("http://8.8.8.8/"));
        assert!(!allowed_admin_url("http://printer.example.com/"));
        assert!(!allowed_admin_url("http://192.168.1.20@evil.example/"));
        assert!(!allowed_admin_url("http://192.168.1.20:abc/"));
        assert!(!allowed_admin_url("file:///C:/Windows"));
        assert!(!allowed_admin_url("javascript:alert(1)"));
    }

    #[test]
    fn admin_url_must_point_at_the_device_itself() {
        let ip = Some("192.168.1.20");
        assert!(same_host("http://192.168.1.20/web", ip));
        assert!(same_host("https://192.168.1.20:8443/", ip));
        assert!(!same_host("http://127.0.0.1:8080/", ip));
        assert!(!same_host("http://192.168.1.99/", ip));
        assert!(!same_host("http://192.168.1.20/", None));
    }

    #[test]
    fn escl_class_driver_by_build_and_update() {
        let w = |build, ubr| WinVersion { build, ubr };
        assert!(w(26100, 0).escl_class_driver());
        assert!(w(22631, 0).escl_class_driver());
        assert!(w(19045, 1806).escl_class_driver());
        assert!(!w(19045, 1805).escl_class_driver());
        assert!(!w(19041, 9999).escl_class_driver());
        assert!(!w(17763, 9999).escl_class_driver());
    }

    #[test]
    fn scanner_info_is_parsed() {
        let i = parse_scanner_info(
            r#"{"build":"19045","ubr":4529,"scanners":{"name":"EPSON EW-M752T Series","id":"SWD\\ESCL\\192.168.1.20","kind":"escl"}}"#,
        );
        assert_eq!(i.win.build, 19045);
        assert_eq!(i.scanners.len(), 1);
    }

    #[test]
    fn already_added_scanner_is_found_by_ip_or_model() {
        let mut d = Device {
            connection: "network".into(),
            ip: Some("192.168.1.20".into()),
            name: "EPSON EW-M752T Series".into(),
            ..Default::default()
        };
        d.add_function("print");
        d.add_scan_protocol("eSCL");
        let by_ip = [InstalledScanner {
            name: "Scanner 1".into(),
            id: r"SWD\ESCL\192.168.1.20".into(),
            kind: String::new(),
        }];
        assert_eq!(already_installed(&d, None, &by_ip), vec!["Scanner 1"]);
        let other = [InstalledScanner {
            name: "Canon LiDE 400".into(),
            id: r"USB\VID_04A9".into(),
            kind: String::new(),
        }];
        assert!(already_installed(&d, None, &other).is_empty());
    }
}
