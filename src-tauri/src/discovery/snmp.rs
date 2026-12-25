//! SNMP（v2c / v1, community "public"）。古い業務機・複合機の検出用。
use crate::model::Device;
use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

pub const SYS_DESCR: &str = "1.3.6.1.2.1.1.1.0";
pub const SYS_NAME: &str = "1.3.6.1.2.1.1.5.0";
pub const HR_DEV_TYPE: &str = "1.3.6.1.2.1.25.3.2.1.2.1";
pub const HR_DEV_DESCR: &str = "1.3.6.1.2.1.25.3.2.1.3.1";
pub const PRT_NAME: &str = "1.3.6.1.2.1.43.5.1.1.16.1";
pub const HR_PRINTER: &str = "1.3.6.1.2.1.25.3.1.5";
pub const PRT_DEVICE_ID_HP: &str = "1.3.6.1.4.1.11.2.3.9.1.1.7.0";
pub const PRT_DEVICE_ID_BROTHER: &str = "1.3.6.1.4.1.2435.2.3.9.1.1.7.0";

// ---- BER ----
fn enc_len(n: usize, out: &mut Vec<u8>) {
    if n < 128 {
        out.push(n as u8);
    } else if n < 256 {
        out.extend([0x81, n as u8]);
    } else {
        out.extend([0x82, (n >> 8) as u8, n as u8]);
    }
}
pub fn tlv(tag: u8, body: &[u8]) -> Vec<u8> {
    let mut o = vec![tag];
    enc_len(body.len(), &mut o);
    o.extend_from_slice(body);
    o
}
pub fn enc_int(v: i64) -> Vec<u8> {
    let mut b = v.to_be_bytes().to_vec();
    while b.len() > 1 && ((b[0] == 0 && b[1] & 0x80 == 0) || (b[0] == 0xff && b[1] & 0x80 != 0)) {
        b.remove(0);
    }
    tlv(0x02, &b)
}
pub fn enc_oid(oid: &str) -> Vec<u8> {
    let p: Vec<u64> = oid.split('.').filter_map(|x| x.parse().ok()).collect();
    let mut b = vec![(p[0] * 40 + p[1]) as u8];
    for &n in &p[2..] {
        let mut tmp = vec![(n & 0x7f) as u8];
        let mut v = n >> 7;
        while v > 0 {
            tmp.push(((v & 0x7f) as u8) | 0x80);
            v >>= 7;
        }
        tmp.reverse();
        b.extend(tmp);
    }
    tlv(0x06, &b)
}

pub fn get_request(version: i64, req_id: i64, oids: &[&str]) -> Vec<u8> {
    let mut vbs = vec![];
    for o in oids {
        let mut vb = enc_oid(o);
        vb.extend([0x05, 0x00]);
        vbs.extend(tlv(0x30, &vb));
    }
    let mut pdu = enc_int(req_id);
    pdu.extend(enc_int(0));
    pdu.extend(enc_int(0));
    pdu.extend(tlv(0x30, &vbs));
    let mut msg = enc_int(version);
    msg.extend(tlv(0x04, b"public"));
    msg.extend(tlv(0xA0, &pdu));
    tlv(0x30, &msg)
}

pub fn read_tlv(b: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let tag = *b.first()?;
    let l0 = *b.get(1)? as usize;
    let (len, hdr) = if l0 & 0x80 == 0 {
        (l0, 2)
    } else {
        let n = l0 & 0x7f;
        if n == 0 || n > 3 {
            return None;
        }
        let mut l = 0usize;
        for i in 0..n {
            l = (l << 8) | *b.get(2 + i)? as usize;
        }
        (l, 2 + n)
    };
    let body = b.get(hdr..hdr + len)?;
    Some((tag, body, &b[hdr + len..]))
}
pub fn dec_oid(b: &[u8]) -> String {
    if b.is_empty() {
        return String::new();
    }
    let mut parts = vec![(b[0] / 40) as u64, (b[0] % 40) as u64];
    let mut v = 0u64;
    for &x in &b[1..] {
        v = (v << 7) | (x & 0x7f) as u64;
        if x & 0x80 == 0 {
            parts.push(v);
            v = 0;
        }
    }
    parts
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(".")
}

/// SNMP メッセージ（要求・応答どちらも）
#[derive(Debug, Clone)]
pub struct Message {
    pub version: i64,
    pub community: String,
    pub pdu: u8,
    pub req_id: i64,
    pub error: i64,
    pub varbinds: Vec<(String, Value)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Str(String),
    Oid(String),
    Int(i64),
    /// v2c の noSuchObject / noSuchInstance
    NoSuch,
}

impl Value {
    fn encode(&self) -> Vec<u8> {
        match self {
            Value::Null => vec![0x05, 0x00],
            Value::Str(s) => tlv(0x04, s.as_bytes()),
            Value::Oid(o) => enc_oid(o),
            Value::Int(i) => enc_int(*i),
            Value::NoSuch => vec![0x80, 0x00],
        }
    }
}

fn dec_int(b: &[u8]) -> i64 {
    let neg = b.first().map(|x| x & 0x80 != 0).unwrap_or(false);
    b.iter()
        .fold(if neg { -1 } else { 0 }, |a, &x| (a << 8) | x as i64)
}

pub fn parse_message(b: &[u8]) -> Option<Message> {
    let (_, msg, _) = read_tlv(b)?;
    let (_, ver, rest) = read_tlv(msg)?;
    let (_, comm, rest) = read_tlv(rest)?;
    let (pdu, body, _) = read_tlv(rest)?;
    let (_, id, rest) = read_tlv(body)?;
    let (_, err, rest) = read_tlv(rest)?;
    let (_, _ei, rest) = read_tlv(rest)?;
    let (_, mut vbl, _) = read_tlv(rest)?;
    let mut varbinds = vec![];
    while !vbl.is_empty() {
        let (_, vb, next) = read_tlv(vbl)?;
        vbl = next;
        let (_, oid, rest) = read_tlv(vb)?;
        let (vt, val, _) = read_tlv(rest)?;
        let v = match vt {
            0x04 => Value::Str(String::from_utf8_lossy(val).to_string()),
            0x06 => Value::Oid(dec_oid(val)),
            0x02 | 0x41 | 0x42 | 0x43 => Value::Int(dec_int(val)),
            0x05 => Value::Null,
            _ => Value::NoSuch,
        };
        varbinds.push((dec_oid(oid), v));
    }
    Some(Message {
        version: dec_int(ver),
        community: String::from_utf8_lossy(comm).to_string(),
        pdu,
        req_id: dec_int(id),
        error: dec_int(err),
        varbinds,
    })
}

/// GetResponse を作る（シミュレータ・テスト用）
pub fn encode_response(m: &Message) -> Vec<u8> {
    let mut vbs = vec![];
    for (o, v) in &m.varbinds {
        let mut vb = enc_oid(o);
        vb.extend(v.encode());
        vbs.extend(tlv(0x30, &vb));
    }
    let mut pdu = enc_int(m.req_id);
    pdu.extend(enc_int(m.error));
    pdu.extend(enc_int(if m.error != 0 { 1 } else { 0 }));
    pdu.extend(tlv(0x30, &vbs));
    let mut msg = enc_int(m.version);
    msg.extend(tlv(0x04, m.community.as_bytes()));
    msg.extend(tlv(0xA2, &pdu));
    tlv(0x30, &msg)
}

/// 応答を解析して OID → 値（文字列）にする。エラー応答は None。
pub fn parse_response(b: &[u8]) -> Option<HashMap<String, String>> {
    let m = parse_message(b)?;
    if m.pdu != 0xA2 || m.error != 0 {
        return None;
    }
    Some(
        m.varbinds
            .into_iter()
            .filter_map(|(o, v)| match v {
                Value::Str(s) | Value::Oid(s) => Some((o, s)),
                Value::Int(i) => Some((o, i.to_string())),
                _ => None,
            })
            .collect(),
    )
}

/// sysDescr だけしか返さない古い機種・プリントサーバー向けの手がかり
const PRINTER_WORDS: &[&str] = &[
    "printer",
    "jetdirect",
    "print server",
    "printserver",
    "laserjet",
    "deskjet",
    "officejet",
    "pixma",
    "imagerunner",
    "satera",
    "lbp",
    "ecosys",
    "taskalfa",
    "bizhub",
    "docuprint",
    "docucentre",
    "apeos",
    "aficio",
    "imagio",
    "ipsio",
    "e-studio",
    "multiwriter",
    "phaser",
    "workcentre",
    "versalink",
    "altalink",
    "optra",
    "lexmark",
    "microline",
    "epson",
    "brother",
    "kyocera",
    "ricoh",
    "canon",
    "sharp mx",
    "riso",
    "comcolor",
    "zebra",
    "etg-ps",
    "lpv",
];

/// ネットワーク スキャナ単体機（プリンタの MIB を持たない）の sysDescr / hrDeviceDescr に出る語
pub const SCANNER_WORDS: &[&str] = &[
    "scanner",
    "scan server",
    "scansnap",
    "imageformula",
    "paperstream",
    "document capture",
];

/// 1台ぶんの OID → 値 から機種情報を作る。プリンタでもスキャナでもなければ None。
pub fn device_from_values(ip: &str, m: &HashMap<String, String>) -> Option<Device> {
    let descr = format!(
        "{} {}",
        m.get(SYS_DESCR).cloned().unwrap_or_default(),
        m.get(HR_DEV_DESCR).cloned().unwrap_or_default()
    )
    .to_lowercase();
    let printer_mib = m.get(HR_DEV_TYPE).map(|v| v == HR_PRINTER).unwrap_or(false)
        || m.contains_key(PRT_NAME)
        || m.contains_key(PRT_DEVICE_ID_HP)
        || m.contains_key(PRT_DEVICE_ID_BROTHER);
    let scan_words = SCANNER_WORDS.iter().any(|w| descr.contains(w));
    let scanner = !printer_mib && scan_words;
    let printer = printer_mib || (!scanner && PRINTER_WORDS.iter().any(|w| descr.contains(w)));
    if !printer && !scanner {
        return None;
    }
    let mut d = Device::net(ip, "snmp");
    if printer {
        d.add_function("print");
    }
    // 複合機の sysDescr に「Network Scanner」などが並ぶ機種（リコーなど）はスキャンもできる
    if scan_words {
        d.add_function("scan");
    }
    if let Some(v) = m.get(SYS_DESCR) {
        d.detail("SNMP sysDescr", v);
        d.set_name(v, 30);
    }
    if let Some(v) = m.get(SYS_NAME) {
        d.detail("SNMP sysName", v);
    }
    if let Some(v) = m.get(PRT_NAME) {
        d.detail("SNMP prtGeneralPrinterName", v);
        d.set_name(v, 45);
    }
    if let Some(v) = m.get(HR_DEV_DESCR) {
        d.detail("SNMP hrDeviceDescr", v);
        d.set_name(v, 50);
    }
    if let Some(v) = m
        .get(PRT_DEVICE_ID_HP)
        .or_else(|| m.get(PRT_DEVICE_ID_BROTHER))
    {
        d.detail("SNMP 1284 Device ID", v);
        d.apply_device_id(v);
    }
    Some(d)
}

/// 探索で送る要求。v2c は1通にまとめ、v1 は1つでも無い OID があると全体がエラーになるので OID ごとに送る。
pub fn requests() -> Vec<Vec<u8>> {
    let all = [
        SYS_DESCR,
        SYS_NAME,
        HR_DEV_TYPE,
        HR_DEV_DESCR,
        PRT_NAME,
        PRT_DEVICE_ID_HP,
        PRT_DEVICE_ID_BROTHER,
    ];
    let mut v = vec![get_request(1, 1000, &all)];
    for (i, o) in all.iter().enumerate() {
        v.push(get_request(0, 1001 + i as i64, &[o]));
    }
    v
}

/// targets: 問い合わせる IP 一覧（/24 全体など）
pub fn scan(local: Ipv4Addr, targets: &[Ipv4Addr], wait: Duration) -> Vec<Device> {
    let Ok(sock) = UdpSocket::bind(SocketAddr::from((local, 0))) else {
        return vec![];
    };
    let _ = sock.set_read_timeout(Some(Duration::from_millis(150)));
    let reqs = requests();
    for t in targets {
        let a = SocketAddr::from((*t, 161));
        for r in &reqs {
            let _ = sock.send_to(r, a);
        }
    }
    let mut res: HashMap<String, HashMap<String, String>> = HashMap::new();
    let end = Instant::now() + wait;
    let mut buf = vec![0u8; 4096];
    while Instant::now() < end {
        let Ok((n, from)) = sock.recv_from(&mut buf) else {
            continue;
        };
        if let Some(m) = parse_response(&buf[..n]) {
            res.entry(from.ip().to_string()).or_default().extend(m);
        }
    }
    res.into_iter()
        .filter_map(|(ip, m)| device_from_values(&ip, &m))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oid_roundtrip() {
        let e = enc_oid("1.3.6.1.2.1.25.3.2.1.3.1");
        let (_, b, _) = read_tlv(&e).unwrap();
        assert_eq!(dec_oid(b), "1.3.6.1.2.1.25.3.2.1.3.1");
        let e = enc_oid("1.3.6.1.4.1.11.2.3.9.1.1.7.0");
        let (_, b, _) = read_tlv(&e).unwrap();
        assert_eq!(dec_oid(b), "1.3.6.1.4.1.11.2.3.9.1.1.7.0");
    }
    #[test]
    fn response_roundtrip() {
        let req = parse_message(&get_request(1, 7, &[SYS_DESCR, PRT_NAME])).unwrap();
        assert_eq!(req.pdu, 0xA0);
        assert_eq!(req.req_id, 7);
        let resp = Message {
            pdu: 0xA2,
            varbinds: vec![
                (SYS_DESCR.into(), Value::Str("RICOH IM C3000".into())),
                (PRT_NAME.into(), Value::NoSuch),
            ],
            ..req
        };
        let m = parse_response(&encode_response(&resp)).unwrap();
        assert_eq!(m[SYS_DESCR], "RICOH IM C3000");
        assert!(!m.contains_key(PRT_NAME));
    }
}
