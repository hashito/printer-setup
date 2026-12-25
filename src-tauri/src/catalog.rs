//! メーカー対応表と「おすすめのつなぎ方」の判定
use crate::ipp::IppInfo;
use crate::model::Device;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    pub name: String,
    pub url: String,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Vendor {
    pub id: String,
    pub name: String,
    pub name_ja: String,
    /// 機種名・メーカー名に含まれていたらこのメーカー（小文字）
    pub keywords: Vec<String>,
    pub support: Option<Link>,
    pub universal: Option<Link>,
    /// スキャン用のソフト・ドライバのページ（あれば）
    #[serde(default)]
    pub scan_app: Option<Link>,
    #[serde(default)]
    pub note: Option<String>,
}

pub fn vendors() -> Vec<Vendor> {
    serde_json::from_str(include_str!("../catalog/vendors.json")).unwrap_or_default()
}

/// 提供元（株式会社ハシトシステム）のページ。フッターと OSS ライセンス画面から開く
pub const PUBLISHER_URLS: [&str; 4] = [
    "https://hashitosystem.com/",
    "https://hashitosystem.com/terms/",
    "https://hashitosystem.com/privacy/",
    "https://hashitosystem.com/contact/",
];

/// OSS ライセンス一覧（scripts/gen-licenses.mjs が作る）に載っているソースの URL
fn oss_repository_urls() -> Vec<String> {
    #[derive(Deserialize)]
    struct Crate {
        repository: Option<String>,
    }
    #[derive(Deserialize)]
    struct Licenses {
        crates: Vec<Crate>,
    }
    serde_json::from_str::<Licenses>(include_str!("../../src/licenses.json"))
        .map(|l| l.crates.into_iter().filter_map(|c| c.repository).collect())
        .unwrap_or_default()
}

/// アプリから既定のブラウザで開いてよい URL（決まった一覧に完全一致するものだけ）
pub fn allowed_url(url: &str) -> bool {
    url.starts_with("https://")
        && (PUBLISHER_URLS.contains(&url)
            || vendors().iter().any(|v| {
                [&v.support, &v.universal, &v.scan_app]
                    .into_iter()
                    .flatten()
                    .any(|l| l.url == url)
            })
            || oss_repository_urls().iter().any(|u| u == url))
}

/// メーカー判定に使う文字列。1段目は名前・メーカー名・機種名、2段目は 1284 ID と機器の説明文。
/// PDL（application/vnd.hp-PCL など）・URL・ID は見ない（「hp-」などを誤って拾うため）。
fn haystacks(d: &Device, ipp: Option<&IppInfo>) -> [String; 2] {
    let mut t1 = format!(
        "{} {} {}",
        d.name,
        d.make.clone().unwrap_or_default(),
        d.model.clone().unwrap_or_default()
    );
    if let Some(i) = ipp {
        t1.push(' ');
        t1.push_str(&i.make_and_model.clone().unwrap_or_default());
    }
    let mut t2 = d.device_id.clone().unwrap_or_default();
    const NAME_KEYS: &[&str] = &[
        "機種名 (mDNS ty)",
        "product",
        "WSD FriendlyName",
        "SNMP sysDescr",
        "SNMP sysName",
        "SNMP hrDeviceDescr",
        "SNMP prtGeneralPrinterName",
        "SNMP 1284 Device ID",
    ];
    for (k, v) in &d.details {
        if NAME_KEYS.contains(&k.as_str()) {
            t2.push(' ');
            t2.push_str(v);
        }
    }
    [
        format!(" {} ", t1.to_lowercase()),
        format!(" {} ", t2.to_lowercase()),
    ]
}

pub fn detect_vendor(d: &Device, ipp: Option<&IppInfo>) -> Option<Vendor> {
    let all = vendors();
    haystacks(d, ipp).iter().find_map(|h| {
        all.iter()
            .find(|v| v.keywords.iter().any(|k| h.contains(k.as_str())))
            .cloned()
    })
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

/// 機種名の中で一番「型番らしい」語（英字と数字が混ざった最長の語）
pub fn model_token(d: &Device, ipp: Option<&IppInfo>) -> Option<String> {
    let src = [
        d.model.clone().unwrap_or_default(),
        ipp.and_then(|i| i.make_and_model.clone())
            .unwrap_or_default(),
        d.name.clone(),
    ]
    .join(" ");
    src.split(|c: char| c.is_whitespace() || c == '(' || c == ')' || c == ',' || c == '_')
        .map(norm)
        .filter(|t| {
            t.len() >= 4
                && t.chars().any(|c| c.is_ascii_digit())
                && t.chars().any(|c| c.is_ascii_alphabetic())
        })
        .max_by_key(|t| t.len())
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Recommendation {
    /// "ipp" / "raw" / "lpr" / "vendor" / "usb-ready" / "usb-driver"
    pub method: String,
    pub title: String,
    pub reason: String,
    pub driver: Option<String>,
    pub raw_port: Option<u16>,
    pub ipp_path: Option<String>,
    /// IPPS（TLS）で登録する
    pub ipp_tls: bool,
    pub ipp_port: Option<u16>,
    pub vendor: Option<Vendor>,
    /// 既にこのパソコンに登録されているプリンタ名
    pub already: Vec<String>,
    pub suggested_name: String,
}

pub fn recommend(
    d: &Device,
    ipp: Option<&IppInfo>,
    drivers: &[String],
    installed: &[crate::model::InstalledPrinter],
) -> Recommendation {
    let vendor = detect_vendor(d, ipp);
    let token = model_token(d, ipp);
    let already: Vec<String> = installed
        .iter()
        .filter(|p| match (&d.ip, &p.host) {
            (Some(a), Some(b)) => a == b,
            _ => false,
        } || (d.connection == "usb" && p.port.to_uppercase().starts_with("USB") && token.as_ref().map(|t| norm(&p.name).contains(t) || norm(&p.driver).contains(t)).unwrap_or(false)))
        .map(|p| p.name.clone())
        .collect();
    let suggested_name = ipp
        .and_then(|i| i.make_and_model.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| d.name.clone());
    let mut r = Recommendation {
        vendor: vendor.clone(),
        already,
        suggested_name,
        ..Default::default()
    };

    let matched_driver = token.as_ref().and_then(|t| {
        drivers
            .iter()
            .filter(|dr| !crate::setup::CLASS_DRIVERS.contains(&dr.as_str()))
            .find(|dr| norm(dr).contains(t.as_str()))
            .cloned()
    });

    if d.connection == "usb" {
        let no_driver = d
            .details
            .iter()
            .any(|(k, v)| k == "ドライバ" && v.contains("未インストール"));
        if d.pdl.iter().any(|p| p == "IPP over USB") && !no_driver {
            r.method = "usb-ready".into();
            r.title = "USB でそのまま使えます".into();
            r.reason = "IPP over USB に対応しているので、Windows 標準のドライバで動きます。".into();
        } else if no_driver {
            r.method = "usb-driver".into();
            r.title = "メーカーのドライバが必要です".into();
            r.reason = "USB で見えていますが、ドライバが入っていません。メーカーのページから入れたあと「もう一度さがす」を押してください。".into();
        } else {
            r.method = "usb-ready".into();
            r.title = "USB でつながっています".into();
            r.reason = "ドライバも入っているようです。テスト印刷で確かめましょう。".into();
        }
        return r;
    }

    // 送り先: RAW 9100 があればそれ、無ければ LPR 515
    let tcp: Option<(&str, Option<u16>)> = if d.ports.contains(&9100) {
        Some(("raw", Some(9100)))
    } else if d.ports.contains(&515) {
        Some(("lpr", None))
    } else {
        None
    };
    let formats: Vec<String> = ipp
        .map(|i| i.formats.iter().map(|f| f.to_ascii_lowercase()).collect())
        .unwrap_or_default();
    let fmt_has = |x: &str| formats.iter().any(|f| f.contains(x));

    if let Some(i) = ipp.filter(|i| i.ok && i.driverless) {
        r.method = "ipp".into();
        r.title = "ドライバなしでつなげます（おすすめ）".into();
        r.reason = "このプリンタは IPP Everywhere / Mopria に対応しています。Windows 標準の「Microsoft IPP Class Driver」で使えるので、メーカーのドライバを入れなくてOKです。".into();
        r.driver = Some("Microsoft IPP Class Driver".into());
        r.ipp_path = i
            .url
            .as_ref()
            .and_then(|u| u.splitn(4, '/').nth(3).map(|s| s.to_string()));
        if let Some(dr) = matched_driver {
            r.reason.push_str(&format!(
                "（メーカー製の「{dr}」も入っているので、詳細設定モードで選ぶこともできます）"
            ));
        }
        return r;
    }
    // 平文の IPP は閉じていて、IPPS（TLS）だけ広告している機種
    let mdns_driverless = d.pdl.iter().any(|p| p == "PWG Raster" || p == "PDF");
    if let (Some(port), true, false) = (
        d.ipps_port,
        mdns_driverless,
        ipp.map(|i| i.ok).unwrap_or(false),
    ) {
        r.method = "ipp".into();
        r.ipp_tls = true;
        r.ipp_port = Some(port);
        r.title = "暗号化した IPP（IPPS）でつなげます".into();
        r.reason = "このプリンタは暗号化した接続（IPPS）だけを受け付けています。Windows 標準の「Microsoft IPP Class Driver」で使えます。".into();
        r.driver = Some("Microsoft IPP Class Driver".into());
        r.ipp_path = Some(d.ipp_path.clone().unwrap_or_else(|| "ipp/print".into()));
        return r;
    }
    if let (Some(dr), Some((m, port))) = (&matched_driver, tcp) {
        r.method = m.into();
        r.title = "入っているドライバでつなげます".into();
        r.reason = format!("このパソコンに「{dr}」が入っているので、それを使って登録します。");
        r.driver = Some(dr.clone());
        r.raw_port = port;
        return r;
    }
    let pclxl = d.pdl.iter().any(|p| p == "PCL6") || fmt_has("pclxl");
    let ps = d.pdl.iter().any(|p| p == "PostScript") || fmt_has("postscript");
    if let (true, Some((m, port))) = (pclxl || ps, tcp) {
        let dr = if pclxl {
            "Microsoft PCL6 Class Driver"
        } else {
            "Microsoft PS Class Driver"
        };
        r.method = m.into();
        r.title = "Windows 標準のドライバでつなげます".into();
        r.reason = format!("このプリンタは {} に対応しているので、「{dr}」で印刷できます。細かい機能（ホチキス・両面の設定など）が必要なら、メーカーのドライバに切り替えてください。", if pclxl { "PCL6" } else { "PostScript" });
        r.driver = Some(dr.into());
        r.raw_port = port;
        return r;
    }
    r.method = "vendor".into();
    r.title = "メーカーのドライバが必要です".into();
    let airprint_only =
        fmt_has("image/urf") && !fmt_has("pwg-raster") && !fmt_has("application/pdf");
    r.reason = match &vendor {
        Some(v) if airprint_only => format!("このプリンタは AirPrint（Mac・iPhone 向け）には対応していますが、Windows のドライバなし印刷には対応していません。{} のドライバを入れて、「もう一度さがす」を押してください。", v.name_ja),
        Some(v) => format!("このプリンタは {} 独自の方式で印刷します。下のリンクからドライバを入れて、「もう一度さがす」を押してください。", v.name_ja),
        None => "メーカーが分かりませんでした。プリンタ本体の型番でメーカーのサポートページを探して、ドライバを入れてください。".into(),
    };
    if tcp.is_none() && !d.ports.is_empty() {
        r.reason.push_str(
            "（印刷用のポート 9100 / 515 が開いていないので、プリンタ側の設定も確かめてください）",
        );
    }
    r.raw_port = tcp.and_then(|t| t.1);
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vendors_json_is_valid() {
        let v = vendors();
        assert!(v.len() >= 8);
        for x in &v {
            for l in [&x.support, &x.universal, &x.scan_app]
                .into_iter()
                .flatten()
            {
                assert!(l.url.starts_with("https://"), "{}", l.url);
            }
        }
    }
    #[test]
    fn token_picks_model() {
        let mut d = Device::net("10.0.0.2", "mdns");
        d.name = "Canon LBP621C".into();
        assert_eq!(model_token(&d, None).as_deref(), Some("lbp621c"));
    }
    #[test]
    fn existing_driver_is_used() {
        let mut d = Device::net("10.0.0.2", "port");
        d.name = "Canon LBP621C".into();
        d.add_port(9100);
        let r = recommend(&d, None, &["Canon LBP621C CARPS2".into()], &[]);
        assert_eq!(r.method, "raw");
        assert_eq!(r.driver.as_deref(), Some("Canon LBP621C CARPS2"));
    }

    #[test]
    fn only_listed_urls_can_be_opened() {
        assert!(allowed_url("https://hashitosystem.com/terms/"));
        assert!(allowed_url("https://hashitosystem.com/privacy/"));
        assert!(allowed_url("https://github.com/tauri-apps/tauri"));
        assert!(!oss_repository_urls().is_empty());
        assert!(!allowed_url("https://hashitosystem.com/terms/../x"));
        assert!(!allowed_url("http://hashitosystem.com/terms/"));
        assert!(!allowed_url("https://example.com/"));
        assert!(!allowed_url("file:///C:/Windows/System32/cmd.exe"));
    }
}
