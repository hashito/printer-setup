//! WS-Discovery（WSD）。Probe で見つけ、メタデータ Get で機種名を取る。
use crate::discovery::{http_post, xml_text};
use crate::model::Device;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

pub fn probe_xml(msg_id: &str, types: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><soap:Envelope xmlns:soap="http://www.w3.org/2003/05/soap-envelope" xmlns:wsa="http://schemas.xmlsoap.org/ws/2004/08/addressing" xmlns:wsd="http://schemas.xmlsoap.org/ws/2005/04/discovery" xmlns:wsdp="http://schemas.xmlsoap.org/ws/2006/02/devprof" xmlns:wprt="http://schemas.microsoft.com/windows/2006/08/wdp/print"><soap:Header><wsa:To>urn:schemas-xmlsoap-org:ws:2005:04:discovery</wsa:To><wsa:Action>http://schemas.xmlsoap.org/ws/2005/04/discovery/Probe</wsa:Action><wsa:MessageID>urn:uuid:{msg_id}</wsa:MessageID></soap:Header><soap:Body><wsd:Probe><wsd:Types>{types}</wsd:Types></wsd:Probe></soap:Body></soap:Envelope>"#
    )
}

pub fn get_xml(to: &str, msg_id: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><soap:Envelope xmlns:soap="http://www.w3.org/2003/05/soap-envelope" xmlns:wsa="http://schemas.xmlsoap.org/ws/2004/08/addressing"><soap:Header><wsa:To>{to}</wsa:To><wsa:Action>http://schemas.xmlsoap.org/ws/2004/09/transfer/Get</wsa:Action><wsa:MessageID>urn:uuid:{msg_id}</wsa:MessageID><wsa:ReplyTo><wsa:Address>http://schemas.xmlsoap.org/ws/2004/08/addressing/role/anonymous</wsa:Address></wsa:ReplyTo></soap:Header><soap:Body/></soap:Envelope>"#
    )
}

pub fn pseudo_uuid(seed: u64) -> String {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
        ^ seed.wrapping_mul(0x9E3779B97F4A7C15);
    format!(
        "{:08x}-{:04x}-4{:03x}-a{:03x}-{:012x}",
        (t >> 32) as u32,
        (t >> 16) as u16,
        (t & 0xfff) as u16,
        ((t >> 12) & 0xfff) as u16,
        t & 0xffff_ffff_ffff
    )
}

/// ProbeMatch（シミュレータ・テスト用）
pub fn probe_match_xml(endpoint: &str, types: &str, xaddr: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><soap:Envelope xmlns:soap="http://www.w3.org/2003/05/soap-envelope" xmlns:wsa="http://schemas.xmlsoap.org/ws/2004/08/addressing" xmlns:wsd="http://schemas.xmlsoap.org/ws/2005/04/discovery" xmlns:wsdp="http://schemas.xmlsoap.org/ws/2006/02/devprof" xmlns:wprt="http://schemas.microsoft.com/windows/2006/08/wdp/print" xmlns:wscn="http://schemas.microsoft.com/windows/2006/08/wdp/scan"><soap:Header><wsa:Action>http://schemas.xmlsoap.org/ws/2005/04/discovery/ProbeMatches</wsa:Action></soap:Header><soap:Body><wsd:ProbeMatches><wsd:ProbeMatch><wsa:EndpointReference><wsa:Address>{endpoint}</wsa:Address></wsa:EndpointReference><wsd:Types>{types}</wsd:Types><wsd:XAddrs>{xaddr}</wsd:XAddrs><wsd:MetadataVersion>1</wsd:MetadataVersion></wsd:ProbeMatch></wsd:ProbeMatches></soap:Body></soap:Envelope>"#
    )
}

/// メタデータ Get の応答（シミュレータ・テスト用）
pub fn metadata_xml(manufacturer: &str, model: &str, friendly: &str, presentation: &str) -> String {
    let e = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><soap:Envelope xmlns:soap="http://www.w3.org/2003/05/soap-envelope" xmlns:wsa="http://schemas.xmlsoap.org/ws/2004/08/addressing" xmlns:wsx="http://schemas.xmlsoap.org/ws/2004/09/mex" xmlns:wsdp="http://schemas.xmlsoap.org/ws/2006/02/devprof"><soap:Header><wsa:Action>http://schemas.xmlsoap.org/ws/2004/09/transfer/GetResponse</wsa:Action></soap:Header><soap:Body><wsx:Metadata><wsx:MetadataSection Dialect="http://schemas.xmlsoap.org/ws/2006/02/devprof/ThisModel"><wsdp:ThisModel><wsdp:Manufacturer xml:lang="en">{}</wsdp:Manufacturer><wsdp:ModelName xml:lang="en">{}</wsdp:ModelName><wsdp:PresentationUrl>{}</wsdp:PresentationUrl></wsdp:ThisModel></wsx:MetadataSection><wsx:MetadataSection Dialect="http://schemas.xmlsoap.org/ws/2006/02/devprof/ThisDevice"><wsdp:ThisDevice><wsdp:FriendlyName xml:lang="en">{}</wsdp:FriendlyName></wsdp:ThisDevice></wsx:MetadataSection></wsx:Metadata></soap:Body></soap:Envelope>"#,
        e(manufacturer),
        e(model),
        e(presentation),
        e(friendly)
    )
}

/// Types に印刷・スキャンのどちらかが入っているか（PC・NAS などは除く）
pub fn is_device_of_interest(types: &str) -> bool {
    let t = types.to_ascii_lowercase();
    t.contains("print") || t.contains("scan")
}

/// ProbeMatch とメタデータから機種情報を作る。印刷・スキャンのどちらでもなければ None。
pub fn device_from_meta(ip: &str, types: &str, xaddr: &str, meta: Option<&str>) -> Option<Device> {
    if !is_device_of_interest(types) {
        return None;
    }
    let mut d = Device::net(ip, "wsd");
    let t = types.to_ascii_lowercase();
    if t.contains("print") {
        d.add_function("print");
    }
    if t.contains("scandevicetype") || t.contains("wscn:") {
        d.add_scan_protocol("WSD Scan");
    }
    d.detail("WSD Types", types);
    if !xaddr.is_empty() {
        d.detail("WSD アドレス", xaddr);
    }
    if let Some(meta) = meta {
        let mfr = xml_text(meta, "Manufacturer");
        let model = xml_text(meta, "ModelName");
        if let Some(m) = &mfr {
            d.make = Some(m.clone());
        }
        if let Some(m) = &model {
            d.model = Some(m.clone());
            let full = match &mfr {
                Some(f) if !m.to_lowercase().contains(&f.to_lowercase()) => format!("{f} {m}"),
                _ => m.clone(),
            };
            d.set_name(&full, 65);
        }
        if let Some(f) = xml_text(meta, "FriendlyName") {
            d.detail("WSD FriendlyName", &f);
        }
        if let Some(u) = xml_text(meta, "PresentationUrl") {
            d.detail("管理画面", &u);
        }
    }
    Some(d)
}

/// XAddrs の http://<host>[:port]/… の host。応答した機器自身の IP と完全に一致するときだけ問い合わせる
/// （偽の応答で、パソコン自身や別の機械あてに通信させないため）
fn xaddr_host(a: &str) -> Option<&str> {
    a.strip_prefix("http://")?
        .split(['/', ':', '?', '#'])
        .next()
}

/// unicast: Some なら各 IP に直接 Probe を送る（モックモード用）。None ならマルチキャスト。
pub fn scan(local: Ipv4Addr, wait: Duration, unicast: Option<&[Ipv4Addr]>) -> Vec<Device> {
    let Ok(sock) = UdpSocket::bind(SocketAddr::from((local, 0))) else {
        return vec![];
    };
    let _ = sock.set_multicast_ttl_v4(1);
    let _ = sock.set_read_timeout(Some(Duration::from_millis(200)));
    let dests: Vec<SocketAddr> = match unicast {
        Some(t) => t.iter().map(|ip| SocketAddr::from((*ip, 3702))).collect(),
        None => vec![SocketAddr::from((Ipv4Addr::new(239, 255, 255, 250), 3702))],
    };
    for (i, ty) in ["wprt:PrintDeviceType", "wscn:ScanDeviceType", "wsdp:Device"]
        .iter()
        .enumerate()
    {
        let x = probe_xml(&pseudo_uuid(i as u64 + 1), ty);
        for d in &dests {
            let _ = sock.send_to(x.as_bytes(), d);
        }
    }
    let mut found: Vec<(String, String, String, String)> = vec![]; // ip, endpoint, xaddr, types
    let end = Instant::now() + wait;
    let mut buf = vec![0u8; 65535];
    while Instant::now() < end {
        let Ok((n, from)) = sock.recv_from(&mut buf) else {
            continue;
        };
        let body = String::from_utf8_lossy(&buf[..n]).to_string();
        if !body.contains("ProbeMatch") {
            continue;
        }
        let types = xml_text(&body, "Types").unwrap_or_default();
        let ip = from.ip().to_string();
        let ep = xml_text(&body, "Address").unwrap_or_default();
        let xaddr = xml_text(&body, "XAddrs")
            .unwrap_or_default()
            .split_whitespace()
            .find(|a| xaddr_host(a) == Some(ip.as_str()))
            .map(|s| s.to_string())
            .unwrap_or_default();
        match found.iter_mut().find(|f| f.0 == ip) {
            None => found.push((ip, ep, xaddr, types)),
            Some(f) => {
                // 複合機は印刷とスキャンを別の応答で返すことがあるので Types を足し合わせる
                for t in types.split_whitespace() {
                    if !f.3.split_whitespace().any(|x| x == t) {
                        f.3 = format!("{} {t}", f.3).trim().to_string();
                    }
                }
                if f.2.is_empty() {
                    f.2 = xaddr;
                    f.1 = ep;
                }
            }
        }
    }
    let mut out = vec![];
    for (i, (ip, ep, xaddr, types)) in found.into_iter().enumerate() {
        if !is_device_of_interest(&types) {
            continue;
        }
        let meta = if xaddr.is_empty() {
            None
        } else {
            http_post(
                &xaddr,
                "application/soap+xml",
                get_xml(&ep, &pseudo_uuid(100 + i as u64)).as_bytes(),
                Duration::from_millis(1500),
            )
            .map(|b| String::from_utf8_lossy(&b).to_string())
        };
        if let Some(d) = device_from_meta(&ip, &types, &xaddr, meta.as_deref()) {
            out.push(d);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xaddr_must_be_the_device_itself() {
        assert_eq!(
            xaddr_host("http://192.168.1.5:5357/abc"),
            Some("192.168.1.5")
        );
        assert_eq!(xaddr_host("http://192.168.1.5/abc"), Some("192.168.1.5"));
        // 送信元の IP を「含む」だけの URL は別のホスト扱い
        assert_ne!(
            xaddr_host("http://127.0.0.1:8080/?192.168.1.5"),
            Some("192.168.1.5")
        );
        assert_ne!(xaddr_host("http://192.168.1.50/"), Some("192.168.1.5"));
        assert_eq!(xaddr_host("https://192.168.1.5/"), None);
    }
    #[test]
    fn meta_roundtrip() {
        let pm = probe_match_xml(
            "urn:uuid:1",
            "wsdp:Device wprt:PrintDeviceType",
            "http://127.0.0.10:53570/x",
        );
        assert_eq!(
            xml_text(&pm, "XAddrs").as_deref(),
            Some("http://127.0.0.10:53570/x")
        );
        let m = metadata_xml(
            "Canon",
            "TS8300 series",
            "Canon TS8300 series (living)",
            "http://127.0.0.10/",
        );
        let d = device_from_meta("127.0.0.10", "wprt:PrintDeviceType", "", Some(&m)).unwrap();
        assert_eq!(d.name, "Canon TS8300 series");
        assert_eq!(d.functions, vec!["print"]);
        let s = device_from_meta("1.2.3.4", "wsdp:Device wscn:ScanDeviceType", "", None).unwrap();
        assert_eq!(s.functions, vec!["scan"]);
        assert_eq!(s.scan_protocols, vec!["WSD Scan"]);
        let m = device_from_meta(
            "1.2.3.4",
            "wsdp:Device wprt:PrintDeviceType wscn:ScanDeviceType",
            "",
            None,
        )
        .unwrap();
        assert_eq!(m.functions, vec!["print", "scan"]);
        assert!(device_from_meta("1.2.3.4", "wsdp:Device pub:Computer", "", None).is_none());
    }
}
