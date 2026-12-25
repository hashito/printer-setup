//! 印刷ポート（IPP 631 / RAW 9100 / LPD 515）が開いているかを確認する
use crate::model::Device;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const PRINT_PORTS: &[u16] = &[631, 9100, 515];

pub fn probe_host(ip: Ipv4Addr, timeout: Duration) -> Vec<u16> {
    PRINT_PORTS
        .iter()
        .copied()
        .filter(|p| TcpStream::connect_timeout(&SocketAddr::from((ip, *p)), timeout).is_ok())
        .collect()
}

pub fn scan(targets: &[Ipv4Addr], timeout: Duration) -> Vec<Device> {
    let queue = Arc::new(Mutex::new(targets.to_vec()));
    let out = Arc::new(Mutex::new(vec![]));
    let mut hs = vec![];
    for _ in 0..64 {
        let q = queue.clone();
        let o = out.clone();
        hs.push(std::thread::spawn(move || loop {
            let Some(ip) = q.lock().unwrap().pop() else {
                break;
            };
            let open = probe_host(ip, timeout);
            if !open.is_empty() {
                let mut d = Device::net(&ip.to_string(), "port");
                for p in open {
                    d.add_port(p);
                }
                o.lock().unwrap().push(d);
            }
        }));
    }
    for h in hs {
        let _ = h.join();
    }
    let v = out.lock().unwrap().clone();
    v
}
