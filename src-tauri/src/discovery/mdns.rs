//! mDNS / DNS-SD（Bonjour・AirPrint・Mopria）
use crate::model::{clean_text, pdl_from_token, Device};
use mdns_sd::{ServiceDaemon, ServiceEvent};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

pub const TYPES: &[&str] = &[
    "_ipp._tcp",
    "_ipps._tcp",
    "_pdl-datastream._tcp",
    "_printer._tcp",
    // スキャナ: eSCL（AirScan / Mopria Scan）と、古い Bonjour スキャナ
    "_uscan._tcp",
    "_uscans._tcp",
    "_scanner._tcp",
];

pub const PRINT_TYPES: &[&str] = &[
    "_ipp._tcp",
    "_ipps._tcp",
    "_pdl-datastream._tcp",
    "_printer._tcp",
];

/// 解決済みの DNS-SD レコード1件（実機・シミュレータ・フィクスチャ共通）
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Record {
    #[serde(default)]
    pub ip: String,
    /// "_ipp._tcp" など
    pub service: String,
    /// インスタンス名（例 "EPSON EW-M752T Series"）
    pub instance: String,
    #[serde(default)]
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub txt: BTreeMap<String, String>,
}

/// レコード → 機種情報
pub fn device_from_record(r: &Record) -> Device {
    let mut d = Device::net(&r.ip, "mdns");
    d.set_name(&r.instance, 60);
    if !r.host.is_empty() {
        d.host = Some(clean_text(r.host.trim_end_matches('.')));
    }
    if PRINT_TYPES.contains(&r.service.as_str()) {
        d.add_port(r.port);
    }
    d.detail("mDNS", &format!("{} :{}", r.service, r.port));
    // TXT のキーは大文字小文字を区別しない（RFC 6763）
    let txt = |k: &str| {
        r.txt
            .iter()
            .find(|(a, _)| a.eq_ignore_ascii_case(k))
            .map(|(_, v)| v.clone())
            .filter(|v| !v.is_empty())
    };
    if let Some(ty) = txt("ty") {
        d.set_name(&ty, 70);
        d.detail("機種名 (mDNS ty)", &ty);
    }
    if let Some(m) = txt("usb_MFG") {
        d.make = Some(clean_text(&m));
    }
    if let Some(m) = txt("usb_MDL") {
        d.model = Some(clean_text(&m));
    }
    if let Some(p) = txt("product") {
        d.detail("product", p.trim_matches(|c| c == '(' || c == ')'));
    }
    if r.service == "_ipps._tcp" {
        d.ipps_port = Some(r.port);
    }
    if r.service == "_ipp._tcp" || r.service == "_ipps._tcp" {
        if let Some(rp) = txt("rp") {
            d.ipp_path = Some(clean_text(&rp));
        }
    }
    let print_service = PRINT_TYPES.contains(&r.service.as_str());
    if let Some(pdl) = txt("pdl") {
        // _uscan の pdl は「スキャン結果の形式」なので印刷言語には数えない
        if !print_service {
            d.detail("スキャン形式 (pdl)", &pdl);
        }
    }
    if let Some(pdl) = txt("pdl").filter(|_| print_service) {
        d.detail("pdl", &pdl);
        for p in pdl.split(',') {
            if let Some(x) = pdl_from_token(p) {
                d.add_pdl(x);
            }
        }
    }
    if let Some(u) = txt("URF") {
        if !u.eq_ignore_ascii_case("none") {
            d.add_pdl("URF (AirPrint)");
            d.detail("URF", &u);
        }
    }
    if let Some(u) = txt("adminurl") {
        d.detail("管理画面", &u);
    }
    if let Some(u) = txt("note") {
        d.detail("設置場所 (note)", &u);
    }
    let yes = |k: &str| txt(k).map(|v| v.eq_ignore_ascii_case("t")).unwrap_or(false);
    if PRINT_TYPES.contains(&r.service.as_str()) {
        d.add_function("print");
        // AirPrint の TXT: Scan=T / Fax=T（複合機）
        if yes("Scan") {
            d.add_function("scan");
            d.detail("スキャン", "あり（mDNS Scan=T）");
        }
        if yes("Fax") {
            d.add_function("fax");
        }
    }
    match r.service.as_str() {
        "_uscan._tcp" | "_uscans._tcp" => {
            let tls = r.service == "_uscans._tcp";
            d.add_scan_protocol("eSCL");
            let rs = txt("rs").unwrap_or_else(|| "eSCL".into());
            d.escl = Some(crate::model::EsclHint {
                port: r.port,
                tls,
                path: clean_text(rs.trim_matches('/')),
            });
            if let Some(v) = txt("is") {
                d.detail("読み取り口 (is)", &v);
            }
            if let Some(v) = txt("cs") {
                d.detail("色 (cs)", &v);
            }
            if yes("duplex") {
                d.detail("両面読み取り", "あり（mDNS duplex=T）");
            }
            if let Some(v) = txt("vers") {
                d.detail("eSCL 版", &v);
            }
        }
        "_scanner._tcp" => d.add_scan_protocol("Bonjour スキャナ"),
        _ => {}
    }
    d
}

pub fn scan(wait: Duration) -> Vec<Device> {
    let Ok(daemon) = ServiceDaemon::new() else {
        return vec![];
    };
    let mut rxs = vec![];
    for t in TYPES {
        let full = format!("{t}.local.");
        if let Ok(rx) = daemon.browse(&full) {
            rxs.push((*t, full, rx));
        }
    }
    let mut out: Vec<Device> = vec![];
    let end = Instant::now() + wait;
    while Instant::now() < end {
        let mut got = false;
        for (t, full, rx) in &rxs {
            while let Ok(ev) = rx.try_recv() {
                got = true;
                if let ServiceEvent::ServiceResolved(info) = ev {
                    let Some(ip) = info
                        .get_addresses_v4()
                        .into_iter()
                        .next()
                        .map(|a| a.to_string())
                    else {
                        continue;
                    };
                    let rec = Record {
                        ip,
                        service: t.to_string(),
                        instance: info
                            .get_fullname()
                            .strip_suffix(full.as_str())
                            .unwrap_or(info.get_fullname())
                            .trim_end_matches('.')
                            .to_string(),
                        host: info.get_hostname().to_string(),
                        port: info.get_port(),
                        txt: info
                            .get_properties()
                            .iter()
                            .map(|p| (p.key().to_string(), p.val_str().to_string()))
                            .collect(),
                    };
                    out.push(device_from_record(&rec));
                }
            }
        }
        if !got {
            std::thread::sleep(Duration::from_millis(80));
        }
    }
    for (_, full, _) in &rxs {
        let _ = daemon.stop_browse(full);
    }
    let _ = daemon.shutdown();
    out
}
