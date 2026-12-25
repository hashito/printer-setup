use serde::{Deserialize, Serialize};

/// 見つかったプリンタ1台ぶん。探索方式ごとの結果を `merge` で1つにまとめる。
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// "net:10.0.0.2" / "usb:<PNPDeviceID>"
    pub key: String,
    /// "network" / "usb"
    pub connection: String,
    pub ip: Option<String>,
    pub host: Option<String>,
    pub name: String,
    pub make: Option<String>,
    pub model: Option<String>,
    /// mdns / wsd / snmp / port / usb / manual
    pub sources: Vec<String>,
    /// 開いている印刷ポート（631 / 9100 / 515）
    pub ports: Vec<u16>,
    /// IPP のリソースパス（例 "ipp/print"）
    pub ipp_path: Option<String>,
    /// mDNS で _ipps._tcp（IPP over TLS）が見つかったときのポート
    pub ipps_port: Option<u16>,
    /// IEEE 1284 Device ID（MFG:..;MDL:..;CMD:..）
    pub device_id: Option<String>,
    /// 対応ページ記述言語（PCL / PostScript / PWG / URF / PDF / 独自…）
    pub pdl: Vec<String>,
    /// できること: "print" / "scan" / "fax"（手がかりがあったものだけ）
    pub functions: Vec<String>,
    /// スキャンの方式（eSCL / WSD Scan / メーカー独自 …）
    pub scan_protocols: Vec<String>,
    /// eSCL の場所（mDNS _uscan / _uscans で分かったとき）
    pub escl: Option<EsclHint>,
    /// 詳細表示用の生データ
    pub details: Vec<(String, String)>,
    /// 名前の信頼度（大きいほど優先）。表示しない。
    #[serde(skip)]
    pub name_rank: u8,
}

impl Device {
    pub fn net(ip: &str, source: &str) -> Self {
        Device {
            key: format!("net:{ip}"),
            connection: "network".into(),
            ip: Some(ip.to_string()),
            name: ip.to_string(),
            sources: vec![source.to_string()],
            ..Default::default()
        }
    }

    pub fn set_name(&mut self, name: &str, rank: u8) {
        let n = clean_text(name);
        if !n.is_empty() && rank > self.name_rank {
            self.name = n;
            self.name_rank = rank;
        }
    }

    pub fn detail(&mut self, k: &str, v: &str) {
        let v = clean_text(v);
        if v.is_empty() {
            return;
        }
        if !self.details.iter().any(|(a, b)| a == k && *b == v) {
            self.details.push((k.to_string(), v));
        }
    }

    pub fn add_port(&mut self, p: u16) {
        if !self.ports.contains(&p) {
            self.ports.push(p);
            self.ports.sort();
        }
    }

    pub fn add_pdl(&mut self, p: &str) {
        if !self.pdl.iter().any(|x| x == p) {
            self.pdl.push(p.to_string());
        }
    }

    pub fn add_function(&mut self, f: &str) {
        if !self.functions.iter().any(|x| x == f) {
            self.functions.push(f.to_string());
            self.functions
                .sort_by_key(|x| ["print", "scan", "fax"].iter().position(|y| y == x));
        }
    }

    pub fn has(&self, f: &str) -> bool {
        self.functions.iter().any(|x| x == f)
    }

    pub fn add_scan_protocol(&mut self, p: &str) {
        self.add_function("scan");
        if !self.scan_protocols.iter().any(|x| x == p) {
            self.scan_protocols.push(p.to_string());
        }
    }

    pub fn merge(&mut self, o: Device) {
        for s in o.sources {
            if !self.sources.contains(&s) {
                self.sources.push(s);
            }
        }
        for f in o.functions {
            self.add_function(&f);
        }
        for p in o.scan_protocols {
            self.add_scan_protocol(&p);
        }
        // 平文の eSCL を優先（TLS だけの情報より問い合わせやすい）
        match (&self.escl, o.escl) {
            (None, Some(e)) => self.escl = Some(e),
            (Some(a), Some(b)) if a.tls && !b.tls => self.escl = Some(b),
            _ => {}
        }
        for p in o.ports {
            self.add_port(p);
        }
        for p in o.pdl {
            self.add_pdl(&p);
        }
        for (k, v) in o.details {
            self.detail(&k, &v);
        }
        if o.name_rank > self.name_rank {
            self.name = o.name;
            self.name_rank = o.name_rank;
        }
        if self.make.is_none() {
            self.make = o.make;
        }
        if self.model.is_none() {
            self.model = o.model;
        }
        if self.host.is_none() {
            self.host = o.host;
        }
        if self.ipps_port.is_none() {
            self.ipps_port = o.ipps_port;
        }
        if self.ipp_path.is_none() {
            self.ipp_path = o.ipp_path;
        }
        if self.device_id.is_none() {
            self.device_id = o.device_id;
        }
    }

    /// 1284 Device ID から MFG / MDL / CMD を拾う

    pub fn apply_device_id(&mut self, id: &str) {
        let id = clean_text(id);
        if id.is_empty() {
            return;
        }
        for part in id.split(';') {
            let mut kv = part.splitn(2, ':');
            let k = kv.next().unwrap_or("").trim().to_ascii_uppercase();
            let v = kv.next().unwrap_or("").trim();
            match k.as_str() {
                "MFG" | "MANUFACTURER" if self.make.is_none() => self.make = Some(v.into()),
                "MDL" | "MODEL" if self.model.is_none() => self.model = Some(v.into()),
                "CMD" | "COMMAND SET" => {
                    for c in v.split(',') {
                        if let Some(p) = pdl_from_token(c) {
                            self.add_pdl(p);
                        }
                    }
                }
                _ => {}
            }
        }
        self.device_id = Some(id);
    }
}

/// 機種情報に出てくる言語名を正規化
pub fn pdl_from_token(t: &str) -> Option<&'static str> {
    let t = t.trim().to_ascii_lowercase();
    if t.is_empty() {
        return None;
    }
    Some(match t.as_str() {
        x if x.contains("pclxl")
            || x.contains("pcl6")
            || x.contains("pcl xl")
            || x.contains("vnd.hp-pclxl") =>
        {
            "PCL6"
        }
        x if x.contains("pcl") => "PCL5",
        x if x.contains("postscript")
            || x == "ps"
            || x.contains("br-script")
            || x.contains("kpdl") =>
        {
            "PostScript"
        }
        x if x.contains("pwg") => "PWG Raster",
        x if x.contains("urf") => "URF (AirPrint)",
        x if x.contains("pdf") => "PDF",
        x if x.contains("escpr") || x.contains("esc/p-r") => "ESC/P-R (Epson)",
        x if x.contains("escpage") || x.contains("esc/page") => "ESC/Page (Epson)",
        x if x.contains("ufr")
            || x.contains("carps")
            || x.contains("lips")
            || x.contains("bjraster") =>
        {
            "Canon 独自"
        }
        x if x.contains("rpcs") => "RPCS (Ricoh)",
        x if x.contains("prescribe") => "PRESCRIBE (Kyocera)",
        x if x.contains("jpeg") || x.contains("jpg") => "JPEG",
        _ => return None,
    })
}

/// 制御文字を除き、長さを抑える（ネットワーク由来の文字列は信用しない）
pub fn clean_text(s: &str) -> String {
    let t: String = s.chars().filter(|c| !c.is_control()).collect();
    let t = t.trim();
    t.chars().take(200).collect()
}

/// eSCL（AirScan / Mopria Scan）の問い合わせ先
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EsclHint {
    pub port: u16,
    /// _uscans（https）
    pub tls: bool,
    /// mDNS TXT の rs（例 "eSCL"）。先頭の / は付けない
    pub path: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPrinter {
    pub name: String,
    pub driver: String,
    pub port: String,
    pub host: Option<String>,
}
