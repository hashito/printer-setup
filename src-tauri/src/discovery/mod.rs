pub mod mdns;
pub mod ports;
pub mod snmp;
pub mod usb;
pub mod wsd;

use crate::model::Device;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::time::Duration;

/// 既定経路の自分の IPv4（パケットは送らない）
pub fn local_ipv4() -> Option<Ipv4Addr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    match s.local_addr().ok()? {
        SocketAddr::V4(a) => Some(*a.ip()),
        _ => None,
    }
}

/// 同じ /24 の相手（自分以外）
pub fn subnet_targets(local: Ipv4Addr) -> Vec<Ipv4Addr> {
    let o = local.octets();
    (1..=254u8)
        .map(|h| Ipv4Addr::new(o[0], o[1], o[2], h))
        .filter(|ip| *ip != local)
        .collect()
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub local_ip: Option<String>,
    pub subnet: Option<String>,
    pub devices: Vec<Device>,
    pub log: Vec<String>,
}

pub fn merge_all(list: Vec<Device>) -> Vec<Device> {
    let mut out: Vec<Device> = vec![];
    for d in list {
        if let Some(x) = out.iter_mut().find(|x| x.key == d.key) {
            x.merge(d);
        } else {
            out.push(d);
        }
    }
    for d in &mut out {
        infer_functions(d);
    }
    out
}

/// 印刷ポートが開いている・印刷言語が分かっている機械は印刷できる。
/// 手がかりが何も無いもの（ポート確認だけ等）も、これまでどおりプリンタとして扱う。
pub fn infer_functions(d: &mut Device) {
    if !d.has("print") && (!d.ports.is_empty() || !d.pdl.is_empty() || d.functions.is_empty()) {
        d.add_function("print");
    }
}

/// ネットワーク探索（mDNS・WSD・SNMP・ポート確認を並行）
///
/// モックモード（環境変数 PRINTER_SETUP_MOCK）では 127.0.0.0/24 のシミュレータを相手にする。
/// mDNS はシミュレータの一覧 API から読み、WSD はマルチキャストの代わりに各 IP へ直接 Probe を送る。
pub fn scan_network() -> ScanResult {
    let mut log = vec![];
    let mock = crate::mock::enabled();
    let local = if mock {
        Some(Ipv4Addr::LOCALHOST)
    } else {
        local_ipv4()
    };
    let Some(local) = local else {
        return ScanResult {
            local_ip: None,
            subnet: None,
            devices: vec![],
            log: vec!["ネットワークにつながっていないようです".into()],
        };
    };
    let targets = subnet_targets(local);
    let o = local.octets();
    let subnet = format!("{}.{}.{}.0/24", o[0], o[1], o[2]);
    if mock {
        log.push("モックモード（シミュレータ相手）".into());
    }
    let t1 = std::thread::spawn(move || {
        if mock {
            crate::mock::client_mdns()
        } else {
            mdns::scan(Duration::from_secs(4))
        }
    });
    let tw = targets.clone();
    let t2 = std::thread::spawn(move || {
        wsd::scan(
            local,
            Duration::from_secs(3),
            if mock { Some(&tw) } else { None },
        )
    });
    let tg = targets.clone();
    let t3 = std::thread::spawn(move || snmp::scan(local, &tg, Duration::from_secs(3)));
    let t4 = std::thread::spawn(move || ports::scan(&targets, Duration::from_millis(500)));
    let mut all = vec![];
    for (name, h) in [("mDNS", t1), ("WSD", t2), ("SNMP", t3), ("ポート確認", t4)] {
        match h.join() {
            Ok(v) => {
                log.push(format!("{name}: {} 件", v.len()));
                all.extend(v);
            }
            Err(_) => log.push(format!("{name}: 失敗")),
        }
    }
    let mut devices = merge_all(all);
    // ポートだけ開いていて名前の手がかりが無いもの（PC の CUPS など）は後ろへ
    devices.sort_by_key(|d| (std::cmp::Reverse(d.name_rank), d.ip.clone()));
    ScanResult {
        local_ip: Some(local.to_string()),
        subnet: Some(subnet),
        devices,
        log,
    }
}

/// IP を1台だけ調べる（詳細モードの手入力用）
pub fn probe_one(ip: Ipv4Addr) -> Device {
    let mut d = Device::net(&ip.to_string(), "manual");
    for p in ports::probe_host(ip, Duration::from_millis(1500)) {
        d.add_port(p);
    }
    let local = if crate::mock::enabled() {
        Some(Ipv4Addr::LOCALHOST)
    } else {
        local_ipv4()
    };
    if let Some(local) = local {
        for x in snmp::scan(local, &[ip], Duration::from_millis(1500)) {
            d.merge(x);
        }
    }
    infer_functions(&mut d);
    d
}

/// 簡易 HTTP POST（平文 http のみ）。ボディを返す。
pub fn http_post(url: &str, ctype: &str, body: &[u8], timeout: Duration) -> Option<Vec<u8>> {
    http_request("POST", url, ctype, body, timeout)
}

/// 簡易 HTTP GET（平文 http のみ）。200 のときだけボディを返す。
pub fn http_get(url: &str, timeout: Duration) -> Option<Vec<u8>> {
    http_request("GET", url, "", b"", timeout)
}

fn http_request(
    method: &str,
    url: &str,
    ctype: &str,
    body: &[u8],
    timeout: Duration,
) -> Option<Vec<u8>> {
    let rest = url.strip_prefix("http://")?;
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let addr: SocketAddr = if hostport.contains(':') {
        hostport.parse().ok()?
    } else {
        format!("{hostport}:80").parse().ok()?
    };
    let mut s = TcpStream::connect_timeout(&addr, timeout).ok()?;
    s.set_read_timeout(Some(timeout)).ok()?;
    s.set_write_timeout(Some(timeout)).ok()?;
    let head = if method == "GET" {
        format!(
            "GET {path} HTTP/1.1\r\nHost: {hostport}\r\nAccept: */*\r\nConnection: close\r\n\r\n"
        )
    } else {
        format!(
            "{method} {path} HTTP/1.1\r\nHost: {hostport}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
    };
    s.write_all(head.as_bytes()).ok()?;
    s.write_all(body).ok()?;
    let mut buf = vec![];
    let mut chunk = [0u8; 8192];
    // 少しずつ返して引き延ばす機器でも止まらないよう、全体の締め切りを設ける
    let deadline = std::time::Instant::now() + timeout * 4;
    loop {
        if std::time::Instant::now() > deadline {
            break;
        }
        match s.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > MAX_BODY {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let sep = buf.windows(4).position(|w| w == b"\r\n\r\n")?;
    let header = String::from_utf8_lossy(&buf[..sep]).to_ascii_lowercase();
    let status_ok = header.starts_with("http/1.1 200") || header.starts_with("http/1.0 200");
    if !status_ok {
        return None;
    }
    let raw = buf[sep + 4..].to_vec();
    if header.contains("transfer-encoding: chunked") {
        Some(dechunk(&raw))
    } else {
        Some(raw)
    }
}

/// 機器からの応答の上限（IPP・eSCL・WSD の応答はふつう数十 KB）
const MAX_BODY: usize = 1024 * 1024;

fn dechunk(b: &[u8]) -> Vec<u8> {
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        let Some(e) = b[i..].windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let line = String::from_utf8_lossy(&b[i..i + e]).to_string();
        let size =
            usize::from_str_radix(line.split(';').next().unwrap_or("").trim(), 16).unwrap_or(0);
        i += e + 2;
        if size == 0 || i.checked_add(size).is_none_or(|end| end > b.len()) {
            break;
        }
        out.extend_from_slice(&b[i..i + size]);
        i += size + 2;
    }
    out
}

/// 名前空間の接頭辞を無視して、すべての <*:local>…</*:local> の中身を返す（重複は除く）
pub fn xml_all(xml: &str, local: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut from = 0;
    while from < xml.len() {
        let Some(p) = xml[from..].find('<') else {
            break;
        };
        let start = from + p + 1;
        let Some(e) = xml[start..].find('>') else {
            break;
        };
        let end = start + e;
        let tag = &xml[start..end];
        from = end;
        if tag.starts_with('/') || tag.starts_with('?') || tag.ends_with('/') {
            continue;
        }
        let name = tag.split_whitespace().next().unwrap_or("");
        if name.rsplit(':').next().unwrap_or("") != local {
            continue;
        }
        if let Some(v) = xml_text(&xml[start - 1..], local) {
            if !v.is_empty() && !v.contains('<') && !out.contains(&v) {
                out.push(v);
            }
        }
    }
    out
}

/// 名前空間の接頭辞を無視して、その要素があるか（<x:Adf> や <x:Adf/>）
pub fn xml_has(xml: &str, local: &str) -> bool {
    let mut from = 0;
    while let Some(p) = xml[from..].find('<') {
        let start = from + p + 1;
        let Some(e) = xml[start..].find('>') else {
            return false;
        };
        let tag = &xml[start..start + e];
        from = start + e;
        if tag.starts_with('/') || tag.starts_with('?') {
            continue;
        }
        let name = tag
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_end_matches('/');
        if name.rsplit(':').next().unwrap_or("") == local {
            return true;
        }
    }
    false
}

/// 名前空間の接頭辞を無視して、最初の <*:local>…</*:local> の中身を返す
pub fn xml_text(xml: &str, local: &str) -> Option<String> {
    let mut from = 0;
    while let Some(p) = xml[from..].find('<') {
        let start = from + p + 1;
        let end = start + xml[start..].find('>')?;
        let tag = &xml[start..end];
        from = end;
        if tag.starts_with('/') || tag.starts_with('?') {
            continue;
        }
        let name = tag.split_whitespace().next().unwrap_or("");
        let lname = name.rsplit(':').next().unwrap_or("");
        if lname == local && !tag.ends_with('/') {
            let close = xml[end..].find("</")?;
            let v = xml[end + 1..end + close].trim();
            let v = v
                .replace("&amp;", "&")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&apos;", "'");
            return Some(crate::model::clean_text(&v));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dechunk_survives_huge_sizes() {
        assert_eq!(dechunk(b"3\r\nabc\r\n0\r\n\r\n"), b"abc");
        assert!(dechunk(b"ffffffffffffffff\r\nabc").is_empty());
    }
    #[test]
    fn xml_text_ignores_prefix() {
        let x = r#"<a:Env><pnpx:Manufacturer xml:lang="ja">Canon &amp; Co</pnpx:Manufacturer><Model/></a:Env>"#;
        assert_eq!(xml_text(x, "Manufacturer").as_deref(), Some("Canon & Co"));
        assert_eq!(xml_text(x, "Nothing"), None);
    }
    #[test]
    fn dechunk_works() {
        assert_eq!(dechunk(b"3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n"), b"abcde");
    }
}
