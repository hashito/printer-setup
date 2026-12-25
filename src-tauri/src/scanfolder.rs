//! スキャン to フォルダ（複合機のパネルから PC の共有フォルダへ保存）の受け口を作る・消す。
//!
//! 作るもの（すべて管理者権限・UAC で 1 回だけ確認）:
//! - 保存フォルダ（%USERPROFILE%\スキャン）
//! - SMB 共有「Scan」（送信用ユーザーに変更権限だけ）
//! - 送信用のローカル ユーザー「scanuser」（サインイン画面には出さない・パスワードは毎回ランダムに作る）
//! - ファイルとプリンターの共有のファイアウォール規則（プライベート ネットワークだけ）
//!
//! SMB1 は有効にしない（古い複合機向けの案内だけ）。「元に戻す」で共有とユーザーを消す（フォルダと中身は残す）。
use crate::model::clean_text;
use crate::setup::run_elevated;
use crate::win::ps_quote;
use serde::Serialize;

pub const SHARE: &str = "Scan";
pub const USER: &str = "scanuser";
/// このアプリが作ったことの目印（ユーザーと共有の説明欄に入れる。目印が無いものは触らない）
pub const MARK: &str = "プリンタかんたん接続が作成（スキャン受信用）";
pub const FOLDER_NAME: &str = "スキャン";

#[derive(Serialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FolderResult {
    pub ok: bool,
    pub cancelled: bool,
    pub message: String,
    pub computer: Option<String>,
    pub ip: Option<String>,
    pub share: Option<String>,
    pub user: Option<String>,
    /// 作ったときだけ。この画面でしか見せない
    pub password: Option<String>,
    pub folder: Option<String>,
    pub warnings: Vec<String>,
    /// モックモード（実行せず、実行するはずだったスクリプトを返す）
    pub mock: bool,
    pub script: Option<String>,
}

const COMMON: &str = r#"$ErrorActionPreference = 'Stop'
$share = __SHARE__
$user = __USER__
$mark = __MARK__
$folder = __FOLDER__
$acct = "$env:COMPUTERNAME\$user"
$hide = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon\SpecialAccounts\UserList'
$w = New-Object System.Collections.Generic.List[string]
$r = [ordered]@{ ok = $false; message = ''; computer = $env:COMPUTERNAME; ip = $null; share = $share; user = $user; password = $null; folder = $folder; warnings = @() }
"#;

const CREATE: &str = r#"try {
  $u = Get-LocalUser -Name $user -ErrorAction SilentlyContinue
  if ($u -and $u.Description -ne $mark) { throw "「$user」というユーザーがすでにあります。このアプリが作ったものではないので変更しません。" }
  $s = Get-SmbShare -Name $share -ErrorAction SilentlyContinue
  if ($s -and $s.Description -ne $mark) { throw "共有名「$share」はすでに使われています。このアプリが作ったものではないので変更しません。" }
  if ($s -and $s.Path -ne $folder) { throw "共有「$share」は別のフォルダ（$($s.Path)）を指しています。先に「元に戻す」を押してください。" }

  # パスワード（暗号用の乱数・紛らわしい文字なし・16 文字・大小英字と数字を必ず含む）
  $chars = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789'
  $limit = 256 - (256 % $chars.Length)
  $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
  $b = New-Object byte[] 1
  do {
    $sb = New-Object System.Text.StringBuilder
    while ($sb.Length -lt 16) { $rng.GetBytes($b); if ($b[0] -lt $limit) { [void]$sb.Append($chars[$b[0] % $chars.Length]) } }
    $pw = $sb.ToString()
  } until (($pw -cmatch '[A-Z]') -and ($pw -cmatch '[a-z]') -and ($pw -match '[0-9]'))
  $sec = ConvertTo-SecureString $pw -AsPlainText -Force

  if ($u) {
    Set-LocalUser -Name $user -Password $sec -PasswordNeverExpires $true -AccountNeverExpires
    Enable-LocalUser -Name $user
  } else {
    New-LocalUser -Name $user -Password $sec -FullName 'Scan' -Description $mark -PasswordNeverExpires -UserMayNotChangePassword -AccountNeverExpires | Out-Null
  }
  # サインイン画面に出さない
  if (-not (Test-Path $hide)) { New-Item -Path $hide -Force | Out-Null }
  New-ItemProperty -Path $hide -Name $user -Value 0 -PropertyType DWord -Force | Out-Null

  if (-not (Test-Path -LiteralPath $folder)) { New-Item -ItemType Directory -Path $folder | Out-Null }
  & icacls.exe $folder /grant "${acct}:(OI)(CI)M" | Out-Null
  if ($LASTEXITCODE -ne 0) { throw 'フォルダの権限を設定できませんでした' }

  if ($s) {
    Grant-SmbShareAccess -Name $share -AccountName $acct -AccessRight Change -Force | Out-Null
  } else {
    New-SmbShare -Name $share -Path $folder -Description $mark -ChangeAccess $acct | Out-Null
  }

  # ファイルとプリンターの共有（プライベート ネットワークの規則だけ）
  Get-NetFirewallRule -Group '@FirewallAPI.dll,-28502' -ErrorAction SilentlyContinue |
    Where-Object { $_.Profile.ToString() -match 'Private' } | Enable-NetFirewallRule

  $ipc = Get-NetIPConfiguration -ErrorAction SilentlyContinue | Where-Object { $_.IPv4DefaultGateway -and $_.NetAdapter.Status -eq 'Up' } | Select-Object -First 1
  if ($ipc) { $r.ip = @($ipc.IPv4Address)[0].IPAddress }

  if (Get-NetConnectionProfile -ErrorAction SilentlyContinue | Where-Object { "$($_.NetworkCategory)" -eq 'Public' }) {
    $w.Add('いまのネットワークが「パブリック」になっているので、複合機からこのパソコンが見えません。設定 → ネットワークとインターネット → 使っている Wi-Fi / イーサネット で「プライベート ネットワーク」にしてください。')
  }
  $cfg = Get-SmbServerConfiguration
  if ($cfg.RequireSecuritySignature) {
    $w.Add('このパソコンは SMB 署名を必須にしています（Windows 11 24H2 からの既定）。古い複合機は保存に失敗することがあります。そのときは複合機のファームウェアを更新するか、メール送信など別の方法を使ってください。')
  }
  if (-not $cfg.EnableSMB2Protocol) { $w.Add('このパソコンで SMB2/3 が無効になっています。有効にしないと共有フォルダに保存できません。') }

  $r.password = $pw
  $r.ok = $true
} catch { $r.message = $_.Exception.Message }
"#;

const REMOVE: &str = r#"try {
  $s = Get-SmbShare -Name $share -ErrorAction SilentlyContinue
  if ($s) {
    if ($s.Description -eq $mark) { Remove-SmbShare -Name $share -Force } else { $w.Add("共有「$share」はこのアプリが作ったものではないので残しました。") }
  }
  $u = Get-LocalUser -Name $user -ErrorAction SilentlyContinue
  if ($u) {
    if ($u.Description -eq $mark) {
      if (Test-Path -LiteralPath $folder) { & icacls.exe $folder /remove:g $acct | Out-Null }
      Remove-LocalUser -Name $user
      Remove-ItemProperty -Path $hide -Name $user -ErrorAction SilentlyContinue
    } else { $w.Add("ユーザー「$user」はこのアプリが作ったものではないので残しました。") }
  }
  $r.message = '保存したファイルとフォルダはそのまま残しています。ファイル共有のファイアウォール規則はほかの共有でも使うので元に戻していません。'
  $r.ok = $true
} catch { $r.message = $_.Exception.Message }
"#;

const TAIL: &str = r#"$r.warnings = @($w)
$r | ConvertTo-Json -Compress | Set-Content -LiteralPath __RESULT__ -Encoding UTF8
"#;

/// 保存フォルダ（%USERPROFILE%\スキャン）。昇格すると別の管理者ユーザーになることがあるので、昇格前に決める
pub fn default_folder() -> Result<String, String> {
    let home = std::env::var("USERPROFILE")
        .map_err(|_| "ユーザーのフォルダが分かりませんでした".to_string())?;
    check_folder(&format!("{}\\{FOLDER_NAME}", home.trim_end_matches('\\')))
}

/// フォルダのパスとして受け入れてよいか（ドライブ文字から始まる絶対パス・制御文字や改行なし）
pub fn check_folder(p: &str) -> Result<String, String> {
    let b = p.as_bytes();
    let abs = b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\';
    if !abs || p.chars().any(|c| c.is_control()) || p.contains("..") || p.len() > 240 {
        return Err("保存フォルダのパスが正しくありません".into());
    }
    Ok(p.to_string())
}

/// 実行する PowerShell を組み立てる（値はすべて検査・引用済み）
pub fn build_script(action: &str, folder: &str, result_path: &str) -> Result<String, String> {
    let body = match action {
        "create" => CREATE,
        "remove" => REMOVE,
        _ => return Err("操作が正しくありません".into()),
    };
    let folder = check_folder(folder)?;
    Ok(format!("{COMMON}{body}{TAIL}")
        .replace("__SHARE__", &ps_quote(SHARE))
        .replace("__USER__", &ps_quote(USER))
        .replace("__MARK__", &ps_quote(MARK))
        .replace("__FOLDER__", &ps_quote(&folder))
        .replace("__RESULT__", &ps_quote(result_path)))
}

/// スクリプトが返した JSON を読む
pub fn parse_result(v: &serde_json::Value) -> FolderResult {
    let s = |k: &str| {
        v.get(k)
            .and_then(|x| x.as_str())
            .map(clean_text)
            .filter(|x| !x.is_empty())
    };
    let warnings = match v.get("warnings") {
        Some(serde_json::Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str())
            .map(clean_text)
            .collect(),
        // 要素が 1 つだと ConvertTo-Json が配列にしないことがある
        Some(serde_json::Value::String(x)) => vec![clean_text(x)],
        _ => vec![],
    };
    FolderResult {
        ok: v.get("ok").and_then(|x| x.as_bool()).unwrap_or(false),
        message: s("message").unwrap_or_default(),
        computer: s("computer"),
        ip: s("ip"),
        share: s("share"),
        user: s("user"),
        // パスワードは英数字だけのはず（それ以外が来たら捨てる）
        password: v
            .get("password")
            .and_then(|x| x.as_str())
            .filter(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric()))
            .map(String::from),
        folder: s("folder"),
        warnings,
        ..Default::default()
    }
}

pub fn setup(action: &str) -> FolderResult {
    let fail = |m: String| FolderResult {
        message: m,
        ..Default::default()
    };
    let folder = match default_folder() {
        Ok(f) => f,
        Err(e) => return fail(e),
    };
    let res_path = match crate::setup::new_result_file("printer-setup-folder") {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    let script = match build_script(action, &folder, &res_path.to_string_lossy()) {
        Ok(s) => s,
        Err(e) => {
            let _ = std::fs::remove_file(&res_path);
            return fail(e);
        }
    };
    if crate::mock::enabled() {
        let _ = std::fs::remove_file(&res_path);
        let computer = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "MY-PC".into());
        return FolderResult {
            ok: true,
            mock: true,
            message: "モックモードなので実行していません（ユーザー・共有・ファイアウォールは変更していません）".into(),
            computer: Some(computer),
            ip: Some("192.168.1.10".into()),
            share: Some(SHARE.into()),
            user: Some(USER.into()),
            password: None,
            folder: Some(folder),
            warnings: vec!["モックモードの表示です。実際のパスワードは作っていません。".into()],
            script: Some(script),
            ..Default::default()
        };
    }
    match run_elevated(&script, &res_path) {
        Ok(v) => parse_result(&v),
        Err(e) => FolderResult {
            cancelled: e.cancelled,
            message: e.message,
            ..Default::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_must_be_absolute_and_clean() {
        assert!(check_folder("C:\\Users\\taro\\スキャン").is_ok());
        assert!(check_folder("\\\\server\\x").is_err());
        assert!(check_folder("C:\\Users\\..\\Windows").is_err());
        assert!(check_folder("C:\\a\nb").is_err());
        assert!(check_folder("scan").is_err());
    }

    #[test]
    fn script_quotes_values_and_keeps_powershell_braces() {
        let s = build_script("create", "C:\\Users\\o'brien\\スキャン", "C:\\Temp\\r.json").unwrap();
        assert!(s.contains("$folder = 'C:\\Users\\o''brien\\スキャン'"));
        assert!(s.contains("$share = 'Scan'"));
        assert!(s.contains("\"${acct}:(OI)(CI)M\""));
        assert!(s.contains("-LiteralPath 'C:\\Temp\\r.json'"));
        assert!(!s.contains("__"));
        // SMB1 は触らない
        assert!(!s.to_lowercase().contains("smb1protocol"));
        assert!(!s.contains("EnableSMB1"));
        let r = build_script("remove", "C:\\x\\y", "C:\\r.json").unwrap();
        assert!(r.contains("Remove-SmbShare") && r.contains("Remove-LocalUser"));
        assert!(!r.contains("New-LocalUser"));
        assert!(build_script("format", "C:\\x\\y", "C:\\r.json").is_err());
    }

    #[test]
    fn result_is_parsed_and_password_is_checked() {
        let v: serde_json::Value = serde_json::from_str(
            r#"{"ok":true,"message":"","computer":"MY-PC","ip":"192.168.1.10","share":"Scan","user":"scanuser","password":"Ab3dEf5hJk7mNp9q","folder":"C:\\Users\\a\\スキャン","warnings":"一つだけ"}"#,
        )
        .unwrap();
        let r = parse_result(&v);
        assert!(r.ok);
        assert_eq!(r.password.as_deref(), Some("Ab3dEf5hJk7mNp9q"));
        assert_eq!(r.warnings, vec!["一つだけ"]);
        let bad: serde_json::Value =
            serde_json::from_str(r#"{"ok":true,"password":"<script>"}"#).unwrap();
        assert!(parse_result(&bad).password.is_none());
    }

    /// 組み立てたスクリプトを PowerShell の構文解析にかける（実行はしない）
    #[cfg(windows)]
    #[test]
    fn scripts_parse_in_powershell() {
        for action in ["create", "remove"] {
            let script =
                build_script(action, r"C:\Users\o'brien\スキャン", r"C:\Temp\r.json").unwrap();
            // 本番と同じく UTF-16 の Base64 で渡す（標準入力だとコンソールのコードページで日本語が化ける）
            let check = "$s = [Text.Encoding]::Unicode.GetString([Convert]::FromBase64String($env:PS_CHECK)); $e = $null; [void][System.Management.Automation.Language.Parser]::ParseInput($s, [ref]$null, [ref]$e); $e.Count; $e | ForEach-Object { $_.Message }";
            let child = crate::win::cmd("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-Command", check])
                .env("PS_CHECK", crate::setup::encoded(&script))
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            let out = child.wait_with_output().unwrap();
            let text = String::from_utf8_lossy(&out.stdout);
            assert_eq!(
                text.lines().next().map(str::trim),
                Some("0"),
                "{action}: {text}"
            );
        }
    }
}
