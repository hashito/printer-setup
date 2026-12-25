//! IPP Get-Printer-Attributes で「ドライバなし（IPP クラスドライバ）で使えるか」を判定する
use crate::discovery::http_post;
use crate::model::clean_text;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct IppInfo {
    pub ok: bool,
    pub url: Option<String>,
    pub make_and_model: Option<String>,
    pub device_id: Option<String>,
    pub formats: Vec<String>,
    pub features: Vec<String>,
    /// IPP Everywhere / Mopria / AirPrint のいずれか → Microsoft IPP Class Driver で使える
    pub driverless: bool,
    pub state: Option<String>,
    pub more_info: Option<String>,
}

fn attr(out: &mut Vec<u8>, tag: u8, name: &str, value: &str) {
    out.push(tag);
    out.extend((name.len() as u16).to_be_bytes());
    out.extend(name.as_bytes());
    out.extend((value.len() as u16).to_be_bytes());
    out.extend(value.as_bytes());
}

pub fn request(printer_uri: &str) -> Vec<u8> {
    let mut b = vec![0x02, 0x00, 0x00, 0x0B, 0, 0, 0, 1, 0x01];
    attr(&mut b, 0x47, "attributes-charset", "utf-8");
    attr(&mut b, 0x48, "attributes-natural-language", "ja");
    attr(&mut b, 0x45, "printer-uri", printer_uri);
    let req = [
        "printer-make-and-model",
        "printer-device-id",
        "document-format-supported",
        "ipp-features-supported",
        "urf-supported",
        "printer-state",
        "printer-more-info",
        "printer-name",
    ];
    for (i, r) in req.iter().enumerate() {
        attr(
            &mut b,
            0x44,
            if i == 0 { "requested-attributes" } else { "" },
            r,
        );
    }
    b.push(0x03);
    b
}

pub fn parse(b: &[u8]) -> Option<(u16, HashMap<String, Vec<String>>)> {
    if b.len() < 8 {
        return None;
    }
    let status = u16::from_be_bytes([b[2], b[3]]);
    let mut i = 8;
    let mut m: HashMap<String, Vec<String>> = HashMap::new();
    let mut last = String::new();
    while i < b.len() {
        let tag = b[i];
        i += 1;
        if tag == 0x03 {
            break;
        }
        if tag < 0x10 {
            continue;
        }
        let nl = u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]) as usize;
        i += 2;
        let name = String::from_utf8_lossy(b.get(i..i + nl)?).to_string();
        i += nl;
        let vl = u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]) as usize;
        i += 2;
        let val = b.get(i..i + vl)?;
        i += vl;
        if !name.is_empty() {
            last = name;
        }
        let v = match tag {
            0x21 | 0x23 if vl == 4 => {
                i32::from_be_bytes([val[0], val[1], val[2], val[3]]).to_string()
            }
            0x22 => (val.first() == Some(&1)).to_string(),
            0x30..=0x4F => String::from_utf8_lossy(val).to_string(),
            _ => continue,
        };
        m.entry(last.clone()).or_default().push(clean_text(&v));
    }
    Some((status, m))
}

/// Get-Printer-Attributes の結果 → 判定
///
/// Windows の Microsoft IPP Class Driver が送れるのは PWG Raster と PDF。
/// AirPrint 専用（URF だけ）の機種はドライバなしでは使えない。
pub fn info_from_attrs(url: &str, m: &HashMap<String, Vec<String>>) -> IppInfo {
    let one = |k: &str| m.get(k).and_then(|v| v.first().cloned());
    let formats = m
        .get("document-format-supported")
        .cloned()
        .unwrap_or_default();
    let features = m.get("ipp-features-supported").cloned().unwrap_or_default();
    let driverless = formats
        .iter()
        .any(|f| f == "image/pwg-raster" || f == "application/pdf");
    let state = one("printer-state").map(|s| match s.as_str() {
        "3" => "待機中".to_string(),
        "4" => "印刷中".to_string(),
        "5" => "停止中".to_string(),
        x => x.to_string(),
    });
    IppInfo {
        ok: true,
        url: Some(url.to_string()),
        make_and_model: one("printer-make-and-model"),
        device_id: one("printer-device-id"),
        formats,
        features,
        driverless,
        state,
        more_info: one("printer-more-info"),
    }
}

/// IPP 要求の操作番号と printer-uri を読む（シミュレータ用）
pub fn parse_request(b: &[u8]) -> Option<(u16, u32, String)> {
    if b.len() < 9 {
        return None;
    }
    let op = u16::from_be_bytes([b[2], b[3]]);
    let id = u32::from_be_bytes([b[4], b[5], b[6], b[7]]);
    let mut uri = String::new();
    let mut i = 8;
    while i < b.len() {
        let tag = b[i];
        i += 1;
        if tag == 0x03 {
            break;
        }
        if tag < 0x10 {
            continue;
        }
        let nl = u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]) as usize;
        let name = String::from_utf8_lossy(b.get(i + 2..i + 2 + nl)?).to_string();
        i += 2 + nl;
        let vl = u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]) as usize;
        let val = b.get(i + 2..i + 2 + vl)?;
        i += 2 + vl;
        if name == "printer-uri" {
            uri = String::from_utf8_lossy(val).to_string();
        }
    }
    Some((op, id, uri))
}

/// 属性の値の型（IPP のタグ）
pub fn tag_for(name: &str) -> u8 {
    match name {
        "printer-state" => 0x23,
        "printer-is-accepting-jobs" | "color-supported" => 0x22,
        "printer-uri-supported" | "printer-more-info" | "printer-icons" => 0x45,
        "printer-make-and-model"
        | "printer-info"
        | "printer-location"
        | "printer-device-id"
        | "printer-name" => 0x41,
        "document-format-supported" | "document-format-default" => 0x49,
        "ipp-versions-supported"
        | "ipp-features-supported"
        | "operations-supported-names"
        | "urf-supported"
        | "sides-supported"
        | "media-supported"
        | "print-color-mode-supported"
        | "pwg-raster-document-type-supported" => 0x44,
        "attributes-charset" => 0x47,
        "attributes-natural-language" => 0x48,
        _ => 0x41,
    }
}

/// 応答を作る（シミュレータ・テスト用）。値は文字列で受け取り、タグに合わせて変換する。
pub fn encode_response(status: u16, req_id: u32, attrs: &[(String, Vec<String>)]) -> Vec<u8> {
    let mut b = vec![0x02, 0x00];
    b.extend(status.to_be_bytes());
    b.extend(req_id.to_be_bytes());
    b.push(0x01);
    attr(&mut b, 0x47, "attributes-charset", "utf-8");
    attr(&mut b, 0x48, "attributes-natural-language", "ja");
    if !attrs.is_empty() {
        b.push(0x04);
    }
    for (name, vals) in attrs {
        let tag = tag_for(name);
        for (i, v) in vals.iter().enumerate() {
            let n = if i == 0 { name.as_str() } else { "" };
            match tag {
                0x21 | 0x23 => {
                    let x: i32 = v.parse().unwrap_or(0);
                    b.push(tag);
                    b.extend((n.len() as u16).to_be_bytes());
                    b.extend(n.as_bytes());
                    b.extend(4u16.to_be_bytes());
                    b.extend(x.to_be_bytes());
                }
                0x22 => {
                    b.push(tag);
                    b.extend((n.len() as u16).to_be_bytes());
                    b.extend(n.as_bytes());
                    b.extend(1u16.to_be_bytes());
                    b.push(if v == "true" { 1 } else { 0 });
                }
                _ => attr(&mut b, tag, n, v),
            }
        }
    }
    b.push(0x03);
    b
}

pub fn check(ip: &str, hint_path: Option<&str>) -> IppInfo {
    check_with(ip, hint_path, |url, body| {
        http_post(url, "application/ipp", body, Duration::from_millis(2500))
    })
}

/// 通信部分を差し替えられる版（テストではシミュレータの応答関数を直接つなぐ）
pub fn check_with(
    ip: &str,
    hint_path: Option<&str>,
    mut send: impl FnMut(&str, &[u8]) -> Option<Vec<u8>>,
) -> IppInfo {
    let mut paths: Vec<String> = vec![];
    if let Some(p) = hint_path {
        paths.push(p.trim_start_matches('/').to_string());
    }
    for p in ["ipp/print", "ipp", "ipp/printer", "printer"] {
        if !paths.iter().any(|x| x == p) {
            paths.push(p.into());
        }
    }
    for p in paths {
        let uri = format!("ipp://{ip}:631/{p}");
        let http = format!("http://{ip}:631/{p}");
        let Some(body) = send(&http, &request(&uri)) else {
            continue;
        };
        let Some((status, m)) = parse(&body) else {
            continue;
        };
        if status >= 0x0400 {
            continue;
        }
        return info_from_attrs(&http, &m);
    }
    IppInfo::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_simple_response() {
        let mut b = vec![0x02, 0x00, 0x00, 0x00, 0, 0, 0, 1, 0x04];
        attr(&mut b, 0x41, "printer-make-and-model", "Canon LBP621C");
        attr(&mut b, 0x49, "document-format-supported", "application/pdf");
        attr(&mut b, 0x49, "", "image/pwg-raster");
        attr(&mut b, 0x23, "printer-state", "\0\0\0\x03");
        b.push(0x03);
        let (st, m) = parse(&b).unwrap();
        assert_eq!(st, 0);
        assert_eq!(
            m["document-format-supported"],
            vec!["application/pdf", "image/pwg-raster"]
        );
        assert_eq!(m["printer-state"], vec!["3"]);
    }
}
