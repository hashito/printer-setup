//! 模擬プリンタ（フィクスチャ）とシミュレータ
//!
//! - `fixtures/printers/*.json` に各社・各世代の機種を「ネットワーク上でどう見えるか」で書く
//! - `cargo test` でフィクスチャを探索・判定の処理に通して、期待どおりのつなぎ方になるか確かめる
//! - `cargo run --example mock_printers` でシミュレータを起動すると、127.0.0.10〜 に各機種が並び、
//!   IPP(631) / RAW(9100) / LPD(515) / SNMP(161) / WSD(3702 + 53570) に実際に応答する
//! - アプリを `PRINTER_SETUP_MOCK=1` で起動すると、探索先がシミュレータ（127.0.0.0/24）になり、
//!   プリンタ登録は実行せずに中身だけ見せる（ドライラン）
use crate::discovery::{self, mdns, snmp, wsd};
use crate::ipp;
use crate::model::Device;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// シミュレータの制御用ポート（127.0.0.1）
pub const CONTROL_PORT: u16 = 8631;
/// WSD メタデータを返す HTTP ポート（Windows の 5357 と重ならないように）
pub const WSD_HTTP_PORT: u16 = 53570;
/// 1台目の IP の末尾（127.0.0.10〜）
pub const FIRST_HOST: u8 = 10;

pub fn enabled() -> bool {
    std::env::var("PRINTER_SETUP_MOCK")
        .map(|v| !v.is_empty() && v != "0")
        .unwrap_or(false)
}

// ---------- フィクスチャ ----------

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Fixture {
    pub id: String,
    /// 期待するメーカー（catalog の id）。分からないはずなら null
    pub vendor: Option<String>,
    pub model: String,
    pub year: u16,
    pub kind: String,
    /// この機種で確かめたいこと（プロトコル・世代の特徴）
    #[serde(default)]
    pub covers: Vec<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub net: Option<Net>,
    /// Win32_PnPEntity 相当（親 USB\… と子 USBPRINT\… など）
    #[serde(default)]
    pub usb: Vec<serde_json::Value>,
    /// このパソコンに入っている（ことにする）メーカー製ドライバ
    #[serde(default)]
    pub installed_drivers: Vec<String>,
    pub expect: Expect,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Net {
    /// 開いている TCP ポート
    #[serde(default)]
    pub ports: Vec<u16>,
    #[serde(default)]
    pub mdns: Vec<mdns::Record>,
    #[serde(default)]
    pub wsd: Option<Wsd>,
    #[serde(default)]
    pub snmp: Option<Snmp>,
    #[serde(default)]
    pub ipp: Option<Ipp>,
    /// eSCL（AirScan / Mopria Scan）の HTTP 応答
    #[serde(default)]
    pub escl: Option<EsclSim>,
    /// アプリが未対応の探索方式（BJNP / ENPC / SLP / SSDP など）。シミュレータは応答しない
    #[serde(default)]
    pub other: Vec<String>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Wsd {
    pub types: String,
    pub manufacturer: String,
    pub model: String,
    #[serde(default)]
    pub friendly: String,
    /// メタデータ Get に答えない（スリープ代理応答など）
    #[serde(default)]
    pub no_metadata: bool,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Snmp {
    /// "v1"（v1 だけ答える）/ "v2c"（v1 も v2c も答える）
    pub version: String,
    #[serde(default = "public")]
    pub community: String,
    #[serde(default)]
    pub sys_descr: Option<String>,
    #[serde(default)]
    pub sys_name: Option<String>,
    /// "printer" / "other"。null なら Host Resources MIB 自体が無い
    #[serde(default)]
    pub hr_device_type: Option<String>,
    #[serde(default)]
    pub hr_device_descr: Option<String>,
    /// Printer-MIB の prtGeneralPrinterName。null なら無い
    #[serde(default)]
    pub prt_name: Option<String>,
    /// 1284 Device ID（各社 private MIB）
    #[serde(default)]
    pub device_id: Option<String>,
    /// device_id を返す OID: "hp"（既定）/ "brother"
    #[serde(default)]
    pub device_id_oid: Option<String>,
}

fn public() -> String {
    "public".into()
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EsclSim {
    /// HTTP のポート（80 / 8080 など）。https だけの機種は mDNS の _uscans で表し、ここは書かない
    pub port: u16,
    /// 例 "eSCL"
    #[serde(default = "escl_path")]
    pub path: String,
    pub caps: crate::escl::CapsSpec,
}

fn escl_path() -> String {
    "eSCL".into()
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScanExpect {
    /// スキャンのつなぎ方（scan::recommend の method）
    pub method: String,
    /// 見つかるはずのスキャン方式（eSCL / WSD Scan / WIA …）
    #[serde(default)]
    pub protocols: Vec<String>,
    /// eSCL で分かるはずの読み取り口（"原稿台" / "ADF" / "ADF（両面）"）
    #[serde(default)]
    pub sources: Vec<String>,
    /// eSCL の標準ドライバが無い古い Windows 10（19045.1000）でのつなぎ方
    #[serde(default)]
    pub old_windows: Option<String>,
}

/// 古い Windows 10（2022-06 の更新が入っていない）
pub const OLD_WIN10: crate::scan::WinVersion = crate::scan::WinVersion {
    build: 19045,
    ubr: 1000,
};

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Ipp {
    /// 受け付けるリソースパス（例 "ipp/print"）
    pub path: String,
    pub attrs: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Expect {
    /// 見つかるか（未対応の探索方式だけの機種は false）
    #[serde(default = "yes")]
    pub found: bool,
    /// ipp / raw / lpr / vendor / usb-ready / usb-driver
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub driver: Option<String>,
    /// IPPS（TLS）で登録する想定か
    #[serde(default)]
    pub ipp_tls: bool,
    /// 合体後の機種に必ず含まれる探索方式
    #[serde(default)]
    pub sources: Vec<String>,
    /// 今のアプリでは対応できていないこと（あれば理由）
    #[serde(default)]
    pub gap: Option<String>,
    /// 合体後の機種に必ず含まれる「できること」（print / scan / fax）
    #[serde(default)]
    pub functions: Vec<String>,
    /// スキャンの判定（スキャナ・複合機）
    #[serde(default)]
    pub scan: Option<ScanExpect>,
}

fn yes() -> bool {
    true
}

pub fn fixtures_dir() -> PathBuf {
    std::env::var("PRINTER_SETUP_FIXTURES")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures")
                .join("printers")
        })
}

pub fn load_fixtures(dir: &Path) -> Result<Vec<Fixture>, String> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map(|x| x == "json").unwrap_or(false))
        .collect();
    files.sort();
    let mut out = vec![];
    for f in files {
        let s = std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
        let v: Vec<Fixture> =
            serde_json::from_str(&s).map_err(|e| format!("{}: {e}", f.display()))?;
        out.extend(v);
    }
    let mut ids: Vec<&str> = out.iter().map(|f| f.id.as_str()).collect();
    ids.sort();
    if let Some(w) = ids.windows(2).find(|w| w[0] == w[1]) {
        return Err(format!("id が重複しています: {}", w[0]));
    }
    Ok(out)
}

/// ネットワーク機の IP を割り当てる（127.0.0.10〜）
pub fn assign_ips(fx: &[Fixture]) -> Vec<(Ipv4Addr, &Fixture)> {
    fx.iter()
        .filter(|f| f.net.is_some())
        .enumerate()
        .map(|(i, f)| (Ipv4Addr::new(127, 0, 0, FIRST_HOST + i as u8), f))
        .collect()
}

// ---------- 応答（シミュレータとテストで共用） ----------

fn snmp_values(s: &Snmp) -> HashMap<&'static str, snmp::Value> {
    use snmp::Value::*;
    let mut m = HashMap::new();
    if let Some(v) = &s.sys_descr {
        m.insert(snmp::SYS_DESCR, Str(v.clone()));
    }
    if let Some(v) = &s.sys_name {
        m.insert(snmp::SYS_NAME, Str(v.clone()));
    }
    if let Some(t) = &s.hr_device_type {
        let oid = if t == "printer" {
            snmp::HR_PRINTER
        } else {
            "1.3.6.1.2.1.25.3.1.1"
        };
        m.insert(snmp::HR_DEV_TYPE, Oid(oid.into()));
    }
    if let Some(v) = &s.hr_device_descr {
        m.insert(snmp::HR_DEV_DESCR, Str(v.clone()));
    }
    if let Some(v) = &s.prt_name {
        m.insert(snmp::PRT_NAME, Str(v.clone()));
    }
    if let Some(v) = &s.device_id {
        let oid = match s.device_id_oid.as_deref() {
            Some("brother") => snmp::PRT_DEVICE_ID_BROTHER,
            _ => snmp::PRT_DEVICE_ID_HP,
        };
        m.insert(oid, Str(v.clone()));
    }
    m
}

/// SNMP 要求に機種として答える。答えない場合は None。
pub fn respond_snmp(s: &Snmp, req: &[u8]) -> Option<Vec<u8>> {
    let m = snmp::parse_message(req)?;
    if m.pdu != 0xA0 || m.community != s.community {
        return None;
    }
    if m.version == 1 && s.version == "v1" {
        return None; // v1 しか話さない機種は v2c を無視する
    }
    let vals = snmp_values(s);
    let mut resp = snmp::Message {
        pdu: 0xA2,
        ..m.clone()
    };
    if m.version == 0 {
        // v1: 1つでも無ければ noSuchName(2) で要求をそのまま返す
        if let Some(i) = m
            .varbinds
            .iter()
            .position(|(o, _)| !vals.contains_key(o.as_str()))
        {
            resp.error = 2;
            let _ = i;
            return Some(snmp::encode_response(&resp));
        }
    }
    resp.varbinds = m
        .varbinds
        .iter()
        .map(|(o, _)| {
            (
                o.clone(),
                vals.get(o.as_str()).cloned().unwrap_or(snmp::Value::NoSuch),
            )
        })
        .collect();
    Some(snmp::encode_response(&resp))
}

/// IPP 要求に答える（パスが違えば None = 404 相当）
pub fn respond_ipp(f: &Ipp, ip: Ipv4Addr, path: &str, body: &[u8]) -> Option<Vec<u8>> {
    if path.trim_start_matches('/') != f.path.trim_start_matches('/') {
        return None;
    }
    let (op, id, _uri) = ipp::parse_request(body)?;
    match op {
        0x000B => {
            let mut attrs: Vec<(String, Vec<String>)> = f
                .attrs
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            attrs.push((
                "printer-uri-supported".into(),
                vec![format!("ipp://{ip}:631/{}", f.path)],
            ));
            if !f.attrs.contains_key("printer-state") {
                attrs.push(("printer-state".into(), vec!["3".into()]));
            }
            Some(ipp::encode_response(0, id, &attrs))
        }
        0x0002 | 0x0004 => Some(ipp::encode_response(
            0,
            id,
            &[("job-id".into(), vec!["1".into()])],
        )),
        _ => Some(ipp::encode_response(0x0501, id, &[])), // server-error-operation-not-supported
    }
}

/// eSCL の GET に答える（パスが違えば None = 404 相当）
pub fn escl_respond(e: &EsclSim, path: &str) -> Option<String> {
    let base = format!("/{}/", e.path.trim_matches('/'));
    let rest = path.strip_prefix(&base)?;
    match rest {
        "ScannerCapabilities" => Some(crate::escl::capabilities_xml(&e.caps)),
        "ScannerStatus" => Some(r#"<?xml version="1.0" encoding="UTF-8"?><scan:ScannerStatus xmlns:scan="http://schemas.hp.com/imaging/escl/2011/05/03" xmlns:pwg="http://www.pwg.org/schemas/2010/12/sm"><pwg:Version>2.63</pwg:Version><pwg:State>Idle</pwg:State></scan:ScannerStatus>"#.into()),
        _ => None,
    }
}

pub fn wsd_endpoint(f: &Fixture) -> String {
    format!(
        "urn:uuid:00000000-0000-4000-a000-{:012x}",
        fnv(&f.id) & 0xffff_ffff_ffff
    )
}

fn fnv(s: &str) -> u64 {
    s.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    })
}

pub fn wsd_metadata(w: &Wsd, ip: Ipv4Addr) -> String {
    wsd::metadata_xml(
        &w.manufacturer,
        &w.model,
        if w.friendly.is_empty() {
            &w.model
        } else {
            &w.friendly
        },
        &format!("http://{ip}/"),
    )
}

pub fn mdns_records(fx: &[Fixture]) -> Vec<mdns::Record> {
    assign_ips(fx)
        .into_iter()
        .flat_map(|(ip, f)| {
            f.net
                .as_ref()
                .unwrap()
                .mdns
                .iter()
                .map(move |r| mdns::Record {
                    ip: ip.to_string(),
                    ..r.clone()
                })
        })
        .collect()
}

pub fn usb_entries(fx: &[Fixture]) -> Vec<serde_json::Value> {
    fx.iter().flat_map(|f| f.usb.iter().cloned()).collect()
}

// ---------- フィクスチャをソケットなしで処理に通す（テスト用） ----------

pub struct Outcome {
    pub device: Option<Device>,
    pub ipp: Option<ipp::IppInfo>,
    pub rec: Option<crate::catalog::Recommendation>,
    pub escl: Option<crate::escl::EsclInfo>,
    pub scan: Option<crate::scan::ScanRecommendation>,
}

/// テストで使う Windows の版（Windows 11 24H2）
pub const TEST_WIN: crate::scan::WinVersion = crate::scan::WinVersion {
    build: 26100,
    ubr: 4000,
};

pub fn evaluate(f: &Fixture, ip: Ipv4Addr) -> Outcome {
    evaluate_on(f, ip, &TEST_WIN)
}

pub fn evaluate_on(f: &Fixture, ip: Ipv4Addr, win: &crate::scan::WinVersion) -> Outcome {
    let mut found: Vec<Device> = vec![];
    if let Some(n) = &f.net {
        for r in &n.mdns {
            found.push(mdns::device_from_record(&mdns::Record {
                ip: ip.to_string(),
                ..r.clone()
            }));
        }
        if let Some(w) = &n.wsd {
            let xaddr = format!("http://{ip}:{WSD_HTTP_PORT}/{}", wsd_endpoint(f));
            let meta = if w.no_metadata {
                None
            } else {
                Some(wsd_metadata(w, ip))
            };
            if let Some(d) =
                wsd::device_from_meta(&ip.to_string(), &w.types, &xaddr, meta.as_deref())
            {
                found.push(d);
            }
        }
        if let Some(s) = &n.snmp {
            let mut vals = HashMap::new();
            for r in snmp::requests() {
                if let Some(b) = respond_snmp(s, &r) {
                    if let Some(m) = snmp::parse_response(&b) {
                        vals.extend(m);
                    }
                }
            }
            if let Some(d) = snmp::device_from_values(&ip.to_string(), &vals) {
                found.push(d);
            }
        }
        let open: Vec<u16> = n
            .ports
            .iter()
            .copied()
            .filter(|p| discovery::ports::PRINT_PORTS.contains(p))
            .collect();
        if !open.is_empty() {
            let mut d = Device::net(&ip.to_string(), "port");
            for p in open {
                d.add_port(p);
            }
            found.push(d);
        }
    }
    let mut dev = discovery::merge_all(found).into_iter().next();
    if dev.is_none() && !f.usb.is_empty() {
        dev = discovery::usb::from_json(&serde_json::Value::Array(f.usb.clone()).to_string())
            .into_iter()
            .next();
    }
    let Some(d) = dev else {
        return Outcome {
            device: None,
            ipp: None,
            rec: None,
            escl: None,
            scan: None,
        };
    };
    // 画面と同じ条件で eSCL を問い合わせる（ネットワークのスキャナ・複合機）
    let escl = if crate::scan::wants_escl(&d) {
        let n = f.net.as_ref().unwrap();
        Some(crate::escl::check_with(
            &ip.to_string(),
            d.escl.as_ref(),
            |url| {
                let e = n.escl.as_ref()?;
                let rest = url.strip_prefix("http://")?;
                let (hp, path) = rest.split_at(rest.find('/')?);
                let port: u16 = hp.rsplit(':').next()?.parse().ok()?;
                if port != e.port {
                    return None;
                }
                escl_respond(e, path).map(|s| s.into_bytes())
            },
        ))
    } else {
        None
    };
    let scan = if d.has("scan") || escl.as_ref().map(|e| e.ok).unwrap_or(false) {
        let installed: Vec<crate::scan::InstalledScanner> = vec![];
        Some(crate::scan::recommend(
            &d,
            escl.as_ref().filter(|e| e.ok),
            &installed,
            win,
        ))
    } else {
        None
    };
    if !d.has("print") {
        return Outcome {
            device: Some(d),
            ipp: None,
            rec: None,
            escl,
            scan,
        };
    }
    // 画面と同じ条件で IPP を問い合わせる
    let ipp = if d.connection == "network"
        && (d.ports.contains(&631) || d.sources.iter().any(|s| s == "mdns"))
    {
        let n = f.net.as_ref().unwrap();
        let info = ipp::check_with(&ip.to_string(), d.ipp_path.as_deref(), |url, body| {
            let open = n.ports.contains(&631);
            let path = url.splitn(4, '/').nth(3).unwrap_or("");
            n.ipp
                .as_ref()
                .filter(|_| open)
                .and_then(|i| respond_ipp(i, ip, path, body))
        });
        Some(info)
    } else {
        None
    };
    let mut drivers: Vec<String> = crate::setup::CLASS_DRIVERS
        .iter()
        .map(|s| s.to_string())
        .collect();
    drivers.extend(f.installed_drivers.iter().cloned());
    let rec = crate::catalog::recommend(&d, ipp.as_ref().filter(|i| i.ok), &drivers, &[]);
    Outcome {
        device: Some(d),
        ipp,
        rec: Some(rec),
        escl,
        scan,
    }
}

// ---------- クライアント側（アプリのモックモード） ----------

fn control_get(path: &str) -> Option<String> {
    let mut s = TcpStream::connect_timeout(
        &SocketAddr::from((Ipv4Addr::LOCALHOST, CONTROL_PORT)),
        Duration::from_millis(800),
    )
    .ok()?;
    s.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    write!(
        s,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )
    .ok()?;
    let mut buf = vec![];
    s.read_to_end(&mut buf).ok()?;
    let sep = buf.windows(4).position(|w| w == b"\r\n\r\n")?;
    Some(String::from_utf8_lossy(&buf[sep + 4..]).to_string())
}

pub fn client_mdns() -> Vec<Device> {
    control_get("/mdns")
        .and_then(|s| serde_json::from_str::<Vec<mdns::Record>>(&s).ok())
        .unwrap_or_default()
        .iter()
        .map(mdns::device_from_record)
        .collect()
}

pub fn client_usb() -> (Vec<Device>, Option<String>) {
    match control_get("/usb") {
        Some(s) => (discovery::usb::from_json(&s), None),
        None => (
            vec![],
            Some("シミュレータにつながりません（cargo run --example mock_printers）".into()),
        ),
    }
}

// ---------- シミュレータ ----------

fn jobs_dir() -> PathBuf {
    std::env::temp_dir().join("printer-setup-mock-jobs")
}

fn save_job(id: &str, proto: &str, data: &[u8]) {
    let dir = jobs_dir();
    let _ = std::fs::create_dir_all(&dir);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let _ = std::fs::write(dir.join(format!("{id}-{proto}-{t}.prn")), data);
    println!("  [job] {id} {proto} {} bytes", data.len());
}

fn read_http(s: &mut TcpStream) -> Option<(String, Vec<u8>)> {
    s.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut buf = vec![];
    let mut chunk = [0u8; 8192];
    let head_end = loop {
        let n = s.read(&mut chunk).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break p;
        }
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let path = head.split_whitespace().nth(1).unwrap_or("/").to_string();
    let len: usize = head
        .lines()
        .find_map(|l| {
            l.to_ascii_lowercase()
                .strip_prefix("content-length:")
                .map(|v| v.trim().parse().unwrap_or(0))
        })
        .unwrap_or(0);
    let mut body = buf[head_end + 4..].to_vec();
    while body.len() < len {
        let n = s.read(&mut chunk).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
    }
    Some((path, body))
}

fn http_reply(s: &mut TcpStream, status: &str, ctype: &str, body: &[u8]) {
    let _ = write!(s, "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
    let _ = s.write_all(body);
}

fn spawn_tcp(
    ip: Ipv4Addr,
    port: u16,
    name: String,
    handler: impl Fn(TcpStream) + Send + Sync + 'static,
) -> bool {
    match TcpListener::bind(SocketAddr::from((ip, port))) {
        Ok(l) => {
            let h = std::sync::Arc::new(handler);
            std::thread::spawn(move || {
                for c in l.incoming().flatten() {
                    let h = h.clone();
                    std::thread::spawn(move || h(c));
                }
            });
            true
        }
        Err(e) => {
            eprintln!("  ! {name} {ip}:{port} を開けません: {e}");
            false
        }
    }
}

fn lpd_session(mut s: TcpStream, id: &str) {
    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
    let line = |s: &mut TcpStream| -> Option<Vec<u8>> {
        let mut v = vec![];
        let mut b = [0u8; 1];
        loop {
            if s.read(&mut b).ok()? == 0 {
                return if v.is_empty() { None } else { Some(v) };
            }
            if b[0] == b'\n' {
                return Some(v);
            }
            v.push(b[0]);
        }
    };
    let Some(cmd) = line(&mut s) else { return };
    if cmd.first() != Some(&0x02) {
        let _ = s.write_all(b"\x01");
        return;
    }
    let _ = s.write_all(b"\0");
    let mut data = vec![];
    while let Some(sub) = line(&mut s) {
        if sub.is_empty() {
            break;
        }
        let text = String::from_utf8_lossy(&sub[1..]).to_string();
        let count: usize = text
            .split_whitespace()
            .next()
            .and_then(|c| c.parse().ok())
            .unwrap_or(0);
        let _ = s.write_all(b"\0");
        let mut body = vec![0u8; count + 1];
        if s.read_exact(&mut body).is_err() {
            break;
        }
        if sub[0] == 0x03 {
            data.extend_from_slice(&body[..count]);
        }
        let _ = s.write_all(b"\0");
    }
    save_job(id, "lpd", &data);
}

/// シミュレータを起動する（戻らない）
pub fn run_simulator(fx: Vec<Fixture>) -> ! {
    let fx: &'static [Fixture] = Box::leak(fx.into_boxed_slice());
    println!(
        "模擬プリンタ {} 台（ネットワーク {} 台・USB など {} 台）",
        fx.len(),
        assign_ips(fx).len(),
        fx.iter().filter(|f| !f.usb.is_empty()).count()
    );
    for (ip, f) in assign_ips(fx) {
        let n = f.net.as_ref().unwrap();
        let mut opened = vec![];
        for &port in &n.ports {
            if port == 443 {
                continue; // Windows（http.sys）が予約しているので開けない。アプリも探索には使わない
            }
            if n.escl.as_ref().map(|e| e.port) == Some(port) {
                continue; // 下で eSCL として開く
            }
            let id = f.id.clone();
            let ok = match port {
                631 => {
                    let ipp = n.ipp.clone();
                    spawn_tcp(ip, port, f.id.clone(), move |mut s| {
                        let Some((path, body)) = read_http(&mut s) else {
                            return;
                        };
                        match ipp.as_ref().and_then(|i| respond_ipp(i, ip, &path, &body)) {
                            Some(b) => {
                                if let Some((op, _, _)) = ipp::parse_request(&body) {
                                    if op == 0x0002 {
                                        save_job(&id, "ipp", &body);
                                    }
                                }
                                http_reply(&mut s, "200 OK", "application/ipp", &b)
                            }
                            None => http_reply(&mut s, "404 Not Found", "text/plain", b"not found"),
                        }
                    })
                }
                9100 => spawn_tcp(ip, port, f.id.clone(), move |mut s| {
                    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
                    let mut data = vec![];
                    let _ = s.read_to_end(&mut data);
                    if !data.is_empty() {
                        save_job(&id, "raw", &data);
                    }
                }),
                515 => spawn_tcp(ip, port, f.id.clone(), move |s| lpd_session(s, &id)),
                _ => spawn_tcp(ip, port, f.id.clone(), |_s| {}),
            };
            if ok {
                opened.push(port.to_string());
            }
        }
        if let Some(s) = n.snmp.clone() {
            match UdpSocket::bind(SocketAddr::from((ip, 161))) {
                Ok(sock) => {
                    opened.push("snmp".into());
                    std::thread::spawn(move || {
                        let mut buf = [0u8; 2048];
                        while let Ok((len, from)) = sock.recv_from(&mut buf) {
                            if let Some(r) = respond_snmp(&s, &buf[..len]) {
                                let _ = sock.send_to(&r, from);
                            }
                        }
                    });
                }
                Err(e) => eprintln!("  ! {} SNMP {ip}:161 を開けません: {e}", f.id),
            }
        }
        if let Some(w) = n.wsd.clone() {
            let ep = wsd_endpoint(f);
            let xaddr = format!("http://{ip}:{WSD_HTTP_PORT}/{ep}");
            match UdpSocket::bind(SocketAddr::from((ip, 3702))) {
                Ok(sock) => {
                    opened.push("wsd".into());
                    let types = w.types.clone();
                    let (ep2, xa) = (ep.clone(), xaddr.clone());
                    std::thread::spawn(move || {
                        let mut buf = vec![0u8; 65535];
                        while let Ok((len, from)) = sock.recv_from(&mut buf) {
                            if String::from_utf8_lossy(&buf[..len]).contains("Probe") {
                                let _ = sock.send_to(
                                    wsd::probe_match_xml(&ep2, &types, &xa).as_bytes(),
                                    from,
                                );
                            }
                        }
                    });
                    if !w.no_metadata {
                        spawn_tcp(ip, WSD_HTTP_PORT, f.id.clone(), move |mut s| {
                            if read_http(&mut s).is_some() {
                                http_reply(
                                    &mut s,
                                    "200 OK",
                                    "application/soap+xml",
                                    wsd_metadata(&w, ip).as_bytes(),
                                );
                            }
                        });
                    }
                }
                Err(e) => eprintln!("  ! {} WSD {ip}:3702 を開けません: {e}", f.id),
            }
        }
        if let Some(e) = n.escl.clone() {
            let port = e.port;
            let ok = spawn_tcp(ip, port, f.id.clone(), move |mut s| {
                let Some((path, _)) = read_http(&mut s) else {
                    return;
                };
                match escl_respond(&e, &path) {
                    Some(b) => http_reply(&mut s, "200 OK", "text/xml", b.as_bytes()),
                    None => http_reply(&mut s, "404 Not Found", "text/plain", b"not found"),
                }
            });
            if ok {
                opened.push(format!("escl:{port}"));
            }
        }
        if !n.mdns.is_empty() {
            opened.push("mdns(一覧API)".into());
        }
        println!("  {ip:<14} {:<32} {} [{}]", f.id, f.model, opened.join(" "));
    }
    let mdns = serde_json::to_string(&mdns_records(fx)).unwrap_or_default();
    let usb = serde_json::to_string(&usb_entries(fx)).unwrap_or_default();
    let list = serde_json::to_string(fx).unwrap_or_default();
    let ok = spawn_tcp(
        Ipv4Addr::LOCALHOST,
        CONTROL_PORT,
        "control".into(),
        move |mut s| {
            let Some((path, _)) = read_http(&mut s) else {
                return;
            };
            let body = match path.as_str() {
                "/mdns" => &mdns,
                "/usb" => &usb,
                "/fixtures" => &list,
                _ => return http_reply(&mut s, "404 Not Found", "text/plain", b""),
            };
            http_reply(
                &mut s,
                "200 OK",
                "application/json; charset=utf-8",
                body.as_bytes(),
            );
        },
    );
    if !ok {
        eprintln!("制御ポート {CONTROL_PORT} を開けませんでした（シミュレータが二重に起動していませんか？）");
        std::process::exit(1);
    }
    println!("\n準備できました。別のターミナルで `npm run dev:mock` を実行してください。印刷データは {} に保存します。Ctrl+C で終了。", jobs_dir().display());
    loop {
        std::thread::park();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// すべての模擬プリンタを探索・判定に通して、期待どおりか確かめる
    #[test]
    fn all_fixtures_behave_as_expected() {
        let fx = load_fixtures(&fixtures_dir()).expect("フィクスチャを読めません");
        assert!(fx.len() >= 40, "模擬プリンタが少なすぎます: {}", fx.len());
        let ips: HashMap<&str, Ipv4Addr> = assign_ips(&fx)
            .into_iter()
            .map(|(ip, f)| (f.id.as_str(), ip))
            .collect();
        let mut fails = vec![];
        let mut gaps = vec![];
        for f in &fx {
            let ip = ips
                .get(f.id.as_str())
                .copied()
                .unwrap_or(Ipv4Addr::new(127, 0, 0, 1));
            let o = evaluate(f, ip);
            let e = &f.expect;
            let mut why = vec![];
            match (&o.device, e.found) {
                (None, true) => why.push("見つからない".to_string()),
                (Some(_), false) => {
                    why.push("見つからない想定なのに見つかった（gap を更新）".to_string())
                }
                _ => {}
            }
            if let (Some(d), Some(r)) = (&o.device, &o.rec) {
                if let Some(m) = &e.method {
                    if &r.method != m {
                        why.push(format!("つなぎ方 {} ≠ 期待 {m}（{}）", r.method, r.title));
                    }
                }
                if let Some(dr) = &e.driver {
                    if r.driver.as_ref() != Some(dr) {
                        why.push(format!("ドライバ {:?} ≠ 期待 {dr}", r.driver));
                    }
                }
                if r.ipp_tls != e.ipp_tls {
                    why.push(format!("IPPS {} ≠ 期待 {}", r.ipp_tls, e.ipp_tls));
                }
                let got_vendor = r.vendor.as_ref().map(|v| v.id.clone());
                if got_vendor != f.vendor {
                    why.push(format!("メーカー {:?} ≠ 期待 {:?}", got_vendor, f.vendor));
                }
                for s in &e.sources {
                    if !d.sources.contains(s) {
                        why.push(format!("{s} で見つかっていない（{:?}）", d.sources));
                    }
                }
            }
            if let Some(d) = &o.device {
                for fnc in &e.functions {
                    if !d.has(fnc) {
                        why.push(format!(
                            "{fnc} ができると判定されていない（{:?}）",
                            d.functions
                        ));
                    }
                }
                if e.method.is_some() && o.rec.is_none() {
                    why.push(format!("印刷の判定が無い（{:?}）", d.functions));
                }
                if o.rec.is_none() {
                    // スキャナ単体機: メーカーはスキャンの判定で確かめる
                    let got = o
                        .scan
                        .as_ref()
                        .and_then(|s| s.vendor.as_ref())
                        .map(|v| v.id.clone());
                    if got != f.vendor {
                        why.push(format!("メーカー {:?} ≠ 期待 {:?}", got, f.vendor));
                    }
                }
                match (&e.scan, &o.scan) {
                    (Some(x), None) => {
                        why.push(format!("スキャンの判定が無い（期待 {}）", x.method))
                    }
                    (Some(x), Some(s)) => {
                        if s.method != x.method {
                            why.push(format!(
                                "スキャン {} ≠ 期待 {}（{}）",
                                s.method, x.method, s.title
                            ));
                        }
                        for p in &x.protocols {
                            if !s.protocols.contains(p) {
                                why.push(format!("スキャン方式 {p} が無い（{:?}）", s.protocols));
                            }
                        }
                        for p in &x.sources {
                            if !s.sources.contains(p) {
                                why.push(format!("読み取り口 {p} が無い（{:?}）", s.sources));
                            }
                        }
                        if let Some(old) = &x.old_windows {
                            let o2 = evaluate_on(f, ip, &OLD_WIN10);
                            let m = o2.scan.map(|s| s.method).unwrap_or_default();
                            if &m != old {
                                why.push(format!("古い Windows 10 でのスキャン {m} ≠ 期待 {old}"));
                            }
                        }
                    }
                    _ => {}
                }
            }
            if !why.is_empty() {
                fails.push(format!(
                    "{} ({} {}): {}",
                    f.id,
                    f.model,
                    f.year,
                    why.join(" / ")
                ));
            }
            if let Some(g) = &e.gap {
                gaps.push(format!("{}: {g}", f.id));
            }
        }
        println!(
            "模擬プリンタ {} 台。未対応として記録している点 {} 件:",
            fx.len(),
            gaps.len()
        );
        for g in &gaps {
            println!("  - {g}");
        }
        assert!(
            fails.is_empty(),
            "期待と違う模擬プリンタ {} 台:\n{}",
            fails.len(),
            fails.join("\n")
        );
    }

    /// メーカー対応表のどのメーカーにも、少なくとも1台の模擬プリンタがある
    #[test]
    fn every_vendor_has_fixtures() {
        let fx = load_fixtures(&fixtures_dir()).unwrap();
        let missing: Vec<String> = crate::catalog::vendors()
            .into_iter()
            .filter(|v| {
                !fx.iter()
                    .any(|f| f.vendor.as_deref() == Some(v.id.as_str()))
            })
            .map(|v| v.id)
            .collect();
        assert!(
            missing.is_empty(),
            "模擬プリンタの無いメーカー: {missing:?}"
        );
    }

    /// シミュレータを起動して、本物のソケット越しにアプリの探索を通す
    /// （cargo test simulator -- --ignored --nocapture）
    #[test]
    #[ignore]
    fn simulator_end_to_end() {
        let fx = load_fixtures(&fixtures_dir()).unwrap();
        // (IP, id, 見つかるか, 本物の HTTP で eSCL が答えるはずか, 印刷・スキャンの別)
        let expected: Vec<(Ipv4Addr, String, bool, bool, Vec<String>)> = assign_ips(&fx)
            .into_iter()
            .map(|(ip, f)| {
                let escl = f.net.as_ref().map(|n| n.escl.is_some()).unwrap_or(false);
                (
                    ip,
                    f.id.clone(),
                    f.expect.found,
                    escl,
                    f.expect.functions.clone(),
                )
            })
            .collect();
        std::thread::spawn(move || run_simulator(fx));
        std::thread::sleep(Duration::from_secs(2));
        std::env::set_var("PRINTER_SETUP_MOCK", "1");
        let r = discovery::scan_network();
        println!("{:?}", r.log);
        let mut miss = vec![];
        let mut escl_ok = 0;
        for (ip, id, found, escl, functions) in expected {
            let dev = r
                .devices
                .iter()
                .find(|d| d.ip.as_deref() == Some(&ip.to_string()));
            let hit = dev.is_some();
            if hit != found {
                miss.push(format!("{id} {ip} 見つかった={hit} 期待={found}"));
            }
            let Some(d) = dev else { continue };
            if !functions.is_empty() && d.functions != functions {
                miss.push(format!("{id} 機能 {:?} ≠ 期待 {functions:?}", d.functions));
            }
            // 本物の HTTP で ScannerCapabilities を取りに行く（mDNS の場所 → よくある場所の順）
            if escl {
                let info = crate::escl::check(&ip.to_string(), d.escl.as_ref());
                if info.ok {
                    escl_ok += 1;
                } else {
                    miss.push(format!("{id} eSCL が答えない: {:?}", info.tried));
                }
            }
        }
        println!("eSCL 応答 {escl_ok} 台");
        let (usb, err) = client_usb();
        assert!(err.is_none(), "{err:?}");
        println!("USB など {} 台", usb.len());
        assert!(miss.is_empty(), "{}", miss.join("\n"));
    }
}
