//! eSCL（AirScan / Mopria Scan）。/eSCL/ScannerCapabilities を GET して、機種名と読み取り口を調べる。
//!
//! 平文の http だけ問い合わせる（https だけの機種は mDNS _uscans の情報で判断する）。
use crate::discovery::{http_get, xml_all, xml_has, xml_text};
use crate::model::EsclHint;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EsclInfo {
    /// 応答があったか
    pub ok: bool,
    /// 応答した ScannerCapabilities の URL
    pub url: Option<String>,
    /// pwg:Version（例 "2.63"）
    pub version: Option<String>,
    pub make_and_model: Option<String>,
    pub serial: Option<String>,
    pub uuid: Option<String>,
    pub admin_uri: Option<String>,
    /// 読み取り口: "原稿台" / "ADF" / "ADF（両面）"
    pub sources: Vec<String>,
    /// "RGB24" / "Grayscale8" / "BlackAndWhite1" …
    pub color_modes: Vec<String>,
    /// "application/pdf" / "image/jpeg" …
    pub formats: Vec<String>,
    /// 一番細かい解像度（dpi）
    pub max_resolution: Option<u32>,
    /// 問い合わせた先と結果（詳細表示用）
    pub tried: Vec<String>,
}

/// ScannerCapabilities の XML を読む
pub fn parse_capabilities(xml: &str) -> Option<EsclInfo> {
    if !xml.contains("ScannerCapabilities") {
        return None;
    }
    let mut sources = vec![];
    if xml_has(xml, "Platen") {
        sources.push("原稿台".to_string());
    }
    if xml_has(xml, "Adf") {
        sources.push("ADF".to_string());
        if xml_has(xml, "AdfDuplexInputCaps") {
            sources.push("ADF（両面）".to_string());
        }
    }
    let mut formats = xml_all(xml, "DocumentFormat");
    for f in xml_all(xml, "DocumentFormatExt") {
        if !formats.contains(&f) {
            formats.push(f);
        }
    }
    let max_resolution = xml_all(xml, "XResolution")
        .iter()
        .filter_map(|v| v.trim().parse::<u32>().ok())
        .max();
    Some(EsclInfo {
        ok: true,
        version: xml_text(xml, "Version"),
        make_and_model: xml_text(xml, "MakeAndModel"),
        serial: xml_text(xml, "SerialNumber"),
        uuid: xml_text(xml, "UUID"),
        admin_uri: xml_text(xml, "AdminURI"),
        sources,
        color_modes: xml_all(xml, "ColorMode"),
        formats,
        max_resolution,
        ..Default::default()
    })
}

/// 問い合わせる URL の候補（mDNS で分かった場所 → よくある場所）
pub fn candidates(ip: &str, hint: Option<&EsclHint>) -> Vec<String> {
    let mut v = vec![];
    if let Some(h) = hint.filter(|h| !h.tls) {
        let p = h.path.trim_matches('/');
        let p = if p.is_empty() { "eSCL" } else { p };
        v.push(format!("http://{ip}:{}/{p}/ScannerCapabilities", h.port));
    }
    // 80 が多い。HP は 8080、京セラは 9095 の例がある（docs/research/scan-protocols.md 3.3）
    for port in [80u16, 8080, 9095] {
        let u = format!("http://{ip}:{port}/eSCL/ScannerCapabilities");
        if !v.contains(&u) {
            v.push(u);
        }
    }
    v
}

/// fetch を差し替えて調べる（テスト・模擬機器用）
pub fn check_with(
    ip: &str,
    hint: Option<&EsclHint>,
    mut fetch: impl FnMut(&str) -> Option<Vec<u8>>,
) -> EsclInfo {
    let mut tried = vec![];
    for url in candidates(ip, hint) {
        match fetch(&url) {
            Some(b) => {
                let text = String::from_utf8_lossy(&b).to_string();
                if let Some(mut info) = parse_capabilities(&text) {
                    tried.push(format!("{url} → 応答あり"));
                    info.url = Some(url);
                    info.tried = tried;
                    return info;
                }
                tried.push(format!("{url} → eSCL ではない応答"));
            }
            None => tried.push(format!("{url} → 応答なし")),
        }
    }
    if hint.map(|h| h.tls).unwrap_or(false) {
        tried.push("暗号化（https）の eSCL は、このアプリからは中身を問い合わせません".into());
    }
    EsclInfo {
        tried,
        ..Default::default()
    }
}

pub fn check(ip: &str, hint: Option<&EsclHint>) -> EsclInfo {
    let ip = ip.to_string();
    check_with(&ip, hint, |url| http_get(url, Duration::from_millis(1500)))
}

/// 模擬機器が返す ScannerCapabilities（テスト・シミュレータ用。実機の応答を短くした形）
pub fn capabilities_xml(c: &CapsSpec) -> String {
    let e = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    let modes: String = c
        .color_modes
        .iter()
        .map(|m| format!("<scan:ColorMode>{}</scan:ColorMode>", e(m)))
        .collect();
    let formats: String = c
        .formats
        .iter()
        .map(|f| format!("<pwg:DocumentFormat>{}</pwg:DocumentFormat><scan:DocumentFormatExt>{}</scan:DocumentFormatExt>", e(f), e(f)))
        .collect();
    let res: String = c
        .resolutions
        .iter()
        .map(|r| format!("<scan:DiscreteResolution><scan:XResolution>{r}</scan:XResolution><scan:YResolution>{r}</scan:YResolution></scan:DiscreteResolution>"))
        .collect();
    let caps = format!(
        "<scan:SettingProfiles><scan:SettingProfile><scan:ColorModes>{modes}</scan:ColorModes><scan:DocumentFormats>{formats}</scan:DocumentFormats><scan:SupportedResolutions><scan:DiscreteResolutions>{res}</scan:DiscreteResolutions></scan:SupportedResolutions></scan:SettingProfile></scan:SettingProfiles>"
    );
    let platen = if c.sources.iter().any(|s| s == "platen") {
        format!("<scan:Platen><scan:PlatenInputCaps><scan:MinWidth>16</scan:MinWidth><scan:MaxWidth>2550</scan:MaxWidth><scan:MinHeight>16</scan:MinHeight><scan:MaxHeight>3508</scan:MaxHeight>{caps}</scan:PlatenInputCaps></scan:Platen>")
    } else {
        String::new()
    };
    let adf = if c.sources.iter().any(|s| s.starts_with("adf")) {
        let duplex = if c.sources.iter().any(|s| s == "adf-duplex") {
            format!("<scan:AdfDuplexInputCaps>{caps}</scan:AdfDuplexInputCaps>")
        } else {
            String::new()
        };
        format!("<scan:Adf><scan:AdfSimplexInputCaps>{caps}</scan:AdfSimplexInputCaps>{duplex}<scan:FeederCapacity>50</scan:FeederCapacity></scan:Adf>")
    } else {
        String::new()
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><scan:ScannerCapabilities xmlns:scan="http://schemas.hp.com/imaging/escl/2011/05/03" xmlns:pwg="http://www.pwg.org/schemas/2010/12/sm"><pwg:Version>{}</pwg:Version><pwg:MakeAndModel>{}</pwg:MakeAndModel><pwg:SerialNumber>{}</pwg:SerialNumber><scan:UUID>{}</scan:UUID><scan:AdminURI>{}</scan:AdminURI>{platen}{adf}</scan:ScannerCapabilities>"#,
        e(&c.version),
        e(&c.make_and_model),
        e(&c.serial),
        e(&c.uuid),
        e(&c.admin_uri),
    )
}

/// 模擬機器の eSCL の中身（フィクスチャに書く）
#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CapsSpec {
    #[serde(default = "v263")]
    pub version: String,
    pub make_and_model: String,
    #[serde(default)]
    pub serial: String,
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub admin_uri: String,
    /// "platen" / "adf" / "adf-duplex"
    pub sources: Vec<String>,
    #[serde(default = "default_modes")]
    pub color_modes: Vec<String>,
    #[serde(default = "default_formats")]
    pub formats: Vec<String>,
    #[serde(default = "default_res")]
    pub resolutions: Vec<u32>,
}

fn v263() -> String {
    "2.63".into()
}
fn default_modes() -> Vec<String> {
    vec!["BlackAndWhite1".into(), "Grayscale8".into(), "RGB24".into()]
}
fn default_formats() -> Vec<String> {
    vec!["application/pdf".into(), "image/jpeg".into()]
}
fn default_res() -> Vec<u32> {
    vec![75, 150, 300, 600]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_roundtrip() {
        let spec = CapsSpec {
            make_and_model: "EPSON EW-M752T Series".into(),
            sources: vec!["platen".into(), "adf".into(), "adf-duplex".into()],
            ..serde_json::from_str(r#"{"makeAndModel":"x","sources":[]}"#).unwrap()
        };
        let x = capabilities_xml(&spec);
        let i = parse_capabilities(&x).unwrap();
        assert_eq!(i.make_and_model.as_deref(), Some("EPSON EW-M752T Series"));
        assert_eq!(i.version.as_deref(), Some("2.63"));
        assert_eq!(i.sources, vec!["原稿台", "ADF", "ADF（両面）"]);
        assert_eq!(i.color_modes, vec!["BlackAndWhite1", "Grayscale8", "RGB24"]);
        assert_eq!(i.formats, vec!["application/pdf", "image/jpeg"]);
        assert_eq!(i.max_resolution, Some(600));
    }

    #[test]
    fn hint_comes_first_and_tls_is_skipped() {
        let h = EsclHint {
            port: 8080,
            tls: false,
            path: "/eSCL/".into(),
        };
        assert_eq!(
            candidates("10.0.0.2", Some(&h)),
            vec![
                "http://10.0.0.2:8080/eSCL/ScannerCapabilities",
                "http://10.0.0.2:80/eSCL/ScannerCapabilities",
                "http://10.0.0.2:9095/eSCL/ScannerCapabilities"
            ]
        );
        let t = EsclHint {
            port: 443,
            tls: true,
            path: "eSCL".into(),
        };
        let i = check_with("10.0.0.2", Some(&t), |_| None);
        assert!(!i.ok);
        assert!(i.tried.last().unwrap().contains("https"));
    }

    #[test]
    fn non_escl_answer_is_ignored() {
        let i = check_with("10.0.0.2", None, |_| Some(b"<html>router</html>".to_vec()));
        assert!(!i.ok);
    }
}
