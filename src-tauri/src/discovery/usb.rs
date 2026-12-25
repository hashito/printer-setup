//! パソコンに直接つながったプリンタ（USB・パラレル LPT・Bluetooth）
use crate::model::{clean_text, Device};
use crate::win::{json_array, powershell};

const SCRIPT: &str = r#"
$devs = Get-CimInstance Win32_PnPEntity | Where-Object {
  $_.PNPDeviceID -like 'USBPRINT\*' -or $_.PNPDeviceID -like 'LPTENUM\*' -or
  ($_.CompatibleID -match 'USB\\Class_07') -or $_.PNPClass -eq 'Printer' -or
  $_.PNPClass -eq 'Image' -or
  ($_.ConfigManagerErrorCode -eq 28 -and $_.PNPDeviceID -like 'USB\VID_*')
}
$out = foreach ($d in $devs) {
  [pscustomobject]@{
    Name = $d.Name; Manufacturer = $d.Manufacturer; Id = $d.PNPDeviceID; Status = $d.Status; Class = $d.PNPClass;
    Error = $d.ConfigManagerErrorCode; Hw = (@($d.HardwareID) -join ' | '); Compat = (@($d.CompatibleID) -join ' | ');
    Present = $d.Present
  }
}
@($out) | ConvertTo-Json -Compress
"#;

/// Win32_PnPEntity 1件 → 機種情報。プリンタでない・ネットワーク経由の登録（WSD 等）は None。
pub fn device_from_pnp(v: &serde_json::Value) -> Option<Device> {
    let g = |k: &str| {
        v.get(k)
            .and_then(|x| x.as_str())
            .map(clean_text)
            .unwrap_or_default()
    };
    let id = g("Id");
    let up = id.to_ascii_uppercase();
    let (source, conn_label) = if up.starts_with("USBPRINT\\") || up.starts_with("USB\\") {
        ("usb", "USB")
    } else if up.starts_with("LPTENUM\\") {
        ("lpt", "パラレル（LPT）")
    } else if up.starts_with("BTHENUM\\") || up.starts_with("BTH") {
        ("bluetooth", "Bluetooth")
    } else {
        // SWD\PRINTENUM（ソフトウェア上のプリンタ）や WSD\ はネットワーク側で扱う
        return None;
    };
    let compat = g("Compat");
    let hw = g("Hw");
    let class = g("Class");
    let name = g("Name");
    let err = v.get("Error").and_then(|x| x.as_i64()).unwrap_or(0);
    let printer = up.starts_with("USBPRINT\\")
        || up.starts_with("LPTENUM\\")
        || compat.contains("Class_07")
        || class.eq_ignore_ascii_case("Printer")
        || source == "bluetooth";
    let scanner = !printer && source == "usb" && is_scanner(&class, &name, &id, &compat, err);
    if !printer && !scanner {
        return None;
    }
    let mut d = Device {
        key: format!("usb:{id}"),
        connection: "usb".into(),
        sources: vec![source.into()],
        ..Default::default()
    };
    d.set_name(&name, 55);
    let mfr = g("Manufacturer");
    if !mfr.is_empty() && !mfr.starts_with('(') && !mfr.eq_ignore_ascii_case("Microsoft") {
        d.make = Some(mfr);
    }
    d.detail("接続", conn_label);
    d.detail("デバイス ID", &id);
    d.detail("ハードウェア ID", &hw);
    d.detail("互換 ID", &compat);
    d.detail("状態", &g("Status"));
    if let Some(vp) = vid_pid(&id) {
        d.detail("USB VID/PID", &vp);
        // ドライバが無いとメーカー名が空になるので、VID からメーカーを補う
        if d.make.is_none() {
            if let Some((_, m)) = SCANNER_VIDS.iter().find(|(v, _)| vp.starts_with(v)) {
                d.make = Some(m.to_string());
            }
        }
    }
    // プリンタとスキャナでドライバの有無を別々に持つ（複合機は片方だけ入っていることがある）
    let drv_key = if printer {
        "ドライバ"
    } else {
        "スキャナのドライバ"
    };
    if err == 28 {
        d.detail(drv_key, "未インストール（コード 28）");
    } else if err != 0 {
        d.detail(drv_key, &format!("問題あり（コード {err}）"));
    }
    if printer {
        d.add_function("print");
    } else {
        d.add_function("scan");
        if err == 0 && class.eq_ignore_ascii_case("Image") {
            d.add_scan_protocol("WIA");
        }
    }
    // USBPRINT\<MFG><MDL>… のハードウェア ID は 1284 の MFG+MDL を詰めたもの
    if compat.contains("Class_07&SubClass_01&Prot_04") {
        d.add_pdl("IPP over USB");
    }
    if let Some(cmd) = v.get("DeviceId1284").and_then(|x| x.as_str()) {
        d.apply_device_id(cmd);
    }
    if !v.get("Present").and_then(|x| x.as_bool()).unwrap_or(true) {
        d.detail("いまの状態", "外れています（前に接続した記録）");
    }
    Some(d)
}

/// スキャナを作っている主なメーカーの USB ベンダー ID（ドライバ未導入で種類が分からないときの手がかり）
pub const SCANNER_VIDS: &[(&str, &str)] = &[
    ("04B8", "Epson"),
    ("04A9", "Canon"),
    ("1083", "Canon Electronics"),
    ("04C5", "PFU / Fujitsu"),
    ("04F9", "Brother"),
    ("03F0", "HP"),
    ("07B3", "Plustek"),
    ("0638", "Avision"),
    ("04A7", "Visioneer"),
    ("040A", "Kodak"),
    ("29CC", "Kodak Alaris"),
    ("04DA", "Panasonic"),
    ("0482", "Kyocera"),
    ("05CA", "Ricoh"),
    ("04E8", "Samsung"),
    ("0924", "Xerox"),
    ("043D", "Lexmark"),
    ("06BC", "OKI"),
    ("04DD", "Sharp"),
    ("132B", "Konica Minolta"),
    ("08F0", "Toshiba TEC"),
    ("232B", "Pantum"),
];

const NOT_SCANNER_WORDS: &[&str] = &[
    "camera",
    "webcam",
    "カメラ",
    "eos ",
    "powershot",
    "coolpix",
    "phone",
    "android",
    "mtp",
    "ptp",
    "capture",
];

const SCANNER_NAME_WORDS: &[&str] = &[
    "scan",
    "スキャ",
    "canoscan",
    "lide",
    "perfection",
    "gt-",
    "ds-",
    "ads-",
    "dr-",
    "fi-",
    "kv-s",
    "imageformula",
    "mfp",
    "mfc-",
    "dcp-",
    "wia",
];

/// "USB\VID_04B8&PID_1101&MI_01\…" → "04B8:1101"
pub fn vid_pid(id: &str) -> Option<String> {
    let up = id.to_ascii_uppercase();
    let v = up.find("VID_").map(|i| &up[i + 4..])?;
    let p = up.find("PID_").map(|i| &up[i + 4..])?;
    Some(format!("{}:{}", v.get(..4)?, p.get(..4)?))
}

/// Image クラス（WIA）か、ドライバ未導入でもスキャナらしい USB 機器か
fn is_scanner(class: &str, name: &str, id: &str, compat: &str, err: i64) -> bool {
    let n = name.to_lowercase();
    if NOT_SCANNER_WORDS.iter().any(|w| n.contains(w)) {
        return false;
    }
    if class.eq_ignore_ascii_case("Image") {
        return true;
    }
    // ドライバが無いとクラスが空になる。VID と名前・互換 ID で見分ける
    let vendor = vid_pid(id)
        .map(|vp| SCANNER_VIDS.iter().any(|(v, _)| vp.starts_with(v)))
        .unwrap_or(false);
    let still_image = compat.contains("Class_06");
    let vendor_specific = compat.contains("Class_ff") || compat.contains("Class_FF");
    err == 28
        && vendor
        && (SCANNER_NAME_WORDS.iter().any(|w| n.contains(w)) || still_image || vendor_specific)
}

fn norm(s: &str) -> String {
    s.to_lowercase()
        .replace("(usb)", "")
        .replace("wia-", "")
        .replace("wia ", "")
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// 同じ機械か（USB の VID/PID か、名前で見る）
fn same_machine(a: &Device, b: &Device) -> bool {
    let vp = |d: &Device| {
        d.details
            .iter()
            .find(|(k, _)| k == "USB VID/PID")
            .map(|(_, v)| v.clone())
    };
    if let (Some(x), Some(y)) = (vp(a), vp(b)) {
        if x == y {
            return true;
        }
    }
    let (x, y) = (norm(&a.name), norm(&b.name));
    x == y || (x.len().min(y.len()) >= 6 && (x.contains(&y) || y.contains(&x)))
}

/// 親（USB\VID_…）と子（USBPRINT\…）が同じ機械として両方出るので、子を残してまとめる。
/// 複合機のスキャナ（Image クラス）は同じ機械のプリンタに合体させる。
pub fn dedupe(list: Vec<Device>) -> Vec<Device> {
    let mut out: Vec<Device> = vec![];
    let (printers, scanners): (Vec<Device>, Vec<Device>) =
        list.into_iter().partition(|d| d.has("print"));
    for d in printers {
        let child = d.key.to_ascii_uppercase().starts_with("USB:USBPRINT");
        if let Some(i) = out.iter().position(|x| x.name == d.name) {
            if child {
                let old = std::mem::replace(&mut out[i], d);
                let mut keep = Device {
                    details: old
                        .details
                        .into_iter()
                        .filter(|(k, _)| k == "USB VID/PID")
                        .collect(),
                    ..Default::default()
                };
                keep.name_rank = 0;
                out[i].merge(keep);
            }
        } else {
            out.push(d);
        }
    }
    for s in scanners {
        if let Some(p) = out
            .iter_mut()
            .find(|x| x.has("print") && same_machine(x, &s))
        {
            let mut s = s;
            // 合体後もプリンタ側の名前・キーを使う。スキャナのデバイス ID は別名で残す
            s.name_rank = 0;
            s.details = s
                .details
                .into_iter()
                .map(|(k, v)| match k.as_str() {
                    "デバイス ID" => ("スキャナのデバイス ID".to_string(), v),
                    "ハードウェア ID" | "互換 ID" | "状態" | "接続" | "USB VID/PID" => {
                        (String::new(), v)
                    }
                    _ => (k, v),
                })
                .filter(|(k, _)| !k.is_empty())
                .collect();
            p.merge(s);
        } else if !out.iter().any(|x| x.has("scan") && same_machine(x, &s)) {
            out.push(s);
        }
    }
    out
}

pub fn from_json(s: &str) -> Vec<Device> {
    dedupe(json_array(s).iter().filter_map(device_from_pnp).collect())
}

pub fn scan() -> (Vec<Device>, Option<String>) {
    match powershell(SCRIPT) {
        Ok(s) => (from_json(&s), None),
        Err(e) => (vec![], Some(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parent_and_child_merge() {
        let s = r#"[{"Name":"Brother HL-L2375DW series","Id":"USB\\VID_04F9&PID_0062\\E1","Error":0,"Compat":"USB\\Class_07&SubClass_01&Prot_02"},
                   {"Name":"Brother HL-L2375DW series","Id":"USBPRINT\\BROTHERHL-L2375DW_SERIES\\7&1","Error":28},
                   {"Name":"Microsoft Print to PDF","Id":"SWD\\PRINTENUM\\{X}","Error":0}]"#;
        let v = from_json(s);
        assert_eq!(v.len(), 1);
        assert!(v[0].key.contains("USBPRINT"));
    }
}
