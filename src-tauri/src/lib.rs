pub mod catalog;
pub mod discovery;
pub mod escl;
pub mod ipp;
pub mod mock;
pub mod model;
pub mod scan;
pub mod scanfolder;
pub mod setup;
pub mod win;

use catalog::Recommendation;
use ipp::IppInfo;
use model::Device;
use serde::Serialize;
use std::net::Ipv4Addr;

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn scan_network() -> Result<discovery::ScanResult, String> {
    blocking(discovery::scan_network).await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UsbResult {
    devices: Vec<Device>,
    error: Option<String>,
}

#[tauri::command]
async fn scan_usb() -> Result<UsbResult, String> {
    blocking(|| {
        let (devices, error) = if mock::enabled() {
            mock::client_usb()
        } else {
            discovery::usb::scan()
        };
        UsbResult { devices, error }
    })
    .await
}

#[tauri::command]
async fn probe_ip(ip: String) -> Result<Device, String> {
    let ip: Ipv4Addr = ip
        .trim()
        .parse()
        .map_err(|_| "IP アドレスの形が正しくありません（例: 192.168.1.20）".to_string())?;
    blocking(move || discovery::probe_one(ip)).await
}

#[tauri::command]
async fn ipp_check(ip: String, path: Option<String>) -> Result<IppInfo, String> {
    let ip: Ipv4Addr = ip
        .parse()
        .map_err(|_| "IP アドレスが正しくありません".to_string())?;
    blocking(move || ipp::check(&ip.to_string(), path.as_deref())).await
}

#[tauri::command]
async fn escl_check(ip: String, hint: Option<model::EsclHint>) -> Result<escl::EsclInfo, String> {
    let ip: Ipv4Addr = ip
        .parse()
        .map_err(|_| "IP アドレスが正しくありません".to_string())?;
    blocking(move || escl::check(&ip.to_string(), hint.as_ref())).await
}

#[tauri::command]
async fn scanner_info() -> Result<scan::ScannerInfo, String> {
    blocking(scan::scanner_info).await
}

#[tauri::command]
async fn scan_recommend(
    device: Device,
    escl: Option<escl::EsclInfo>,
) -> Result<scan::ScanRecommendation, String> {
    blocking(move || {
        let info = scan::scanner_info();
        scan::recommend(
            &device,
            escl.as_ref().filter(|e| e.ok),
            &info.scanners,
            &info.win,
        )
    })
    .await
}

#[tauri::command]
async fn system_info() -> Result<setup::SystemInfo, String> {
    blocking(setup::system_info).await
}

#[tauri::command]
async fn recommend(device: Device, ipp: Option<IppInfo>) -> Result<Recommendation, String> {
    blocking(move || {
        let info = setup::system_info();
        catalog::recommend(&device, ipp.as_ref(), &info.drivers, &info.printers)
    })
    .await
}

#[tauri::command]
fn vendors() -> Vec<catalog::Vendor> {
    catalog::vendors()
}

#[tauri::command]
async fn apply_setup(plan: setup::Plan) -> Result<setup::ApplyResult, String> {
    blocking(move || setup::apply(&plan)).await
}

#[tauri::command]
async fn test_print(name: String) -> Result<(), String> {
    blocking(move || setup::test_print(&name)).await?
}

/// 対応表に載っているメーカー公式ページだけ開く
#[tauri::command]
fn open_link(url: String) -> Result<(), String> {
    if !catalog::allowed_url(&url) {
        return Err("このリンクは開けません".into());
    }
    win::cmd("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", &url])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn test_scan(name: String) -> Result<scan::TestScanResult, String> {
    blocking(move || scan::test_scan(&name)).await
}

/// 「Windows スキャン」アプリを開く（入っていなければ Microsoft Store のページ）
#[tauri::command]
fn open_scan_app() -> Result<(), String> {
    scan::open_scan_app()
}

/// 複合機の管理画面（同じネットワークの機械の http(s)://IP/ だけ）を開く
#[tauri::command]
fn open_admin(url: String) -> Result<(), String> {
    if !scan::allowed_admin_url(&url) {
        return Err("このリンクは開けません".into());
    }
    win::cmd("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", &url])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// スキャン to フォルダの受け口（共有フォルダ・送信用ユーザー）を作る（"create"）・消す（"remove"）
#[tauri::command]
async fn scan_folder_setup(action: String) -> Result<scanfolder::FolderResult, String> {
    blocking(move || scanfolder::setup(&action)).await
}

#[tauri::command]
fn open_printers_settings() -> Result<(), String> {
    win::cmd("explorer.exe")
        .arg("ms-settings:printers")
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            scan_network,
            scan_usb,
            probe_ip,
            ipp_check,
            escl_check,
            scanner_info,
            scan_recommend,
            system_info,
            recommend,
            vendors,
            apply_setup,
            test_print,
            open_link,
            open_printers_settings,
            test_scan,
            open_scan_app,
            open_admin,
            scan_folder_setup
        ])
        .run(tauri::generate_context!())
        .expect("起動に失敗しました");
}

#[cfg(test)]
mod live {
    /// 実ネットワークで探索する（cargo test live -- --ignored --nocapture）
    #[test]
    #[ignore]
    fn live_scan() {
        let r = crate::discovery::scan_network();
        println!("{:?} {:?}", r.subnet, r.log);
        for d in &r.devices {
            println!(
                "- {} | {:?} | {:?} | ports {:?} | pdl {:?}",
                d.name, d.ip, d.sources, d.ports, d.pdl
            );
            if let Some(ip) = &d.ip {
                let i = crate::ipp::check(ip, d.ipp_path.as_deref());
                println!(
                    "  ipp ok={} driverless={} model={:?} formats={:?}",
                    i.ok, i.driverless, i.make_and_model, i.formats
                );
                let s = crate::setup::system_info();
                let r = crate::catalog::recommend(
                    d,
                    if i.ok { Some(&i) } else { None },
                    &s.drivers,
                    &s.printers,
                );
                println!(
                    "  => {} / {} / driver {:?} / already {:?}",
                    r.method, r.title, r.driver, r.already
                );
            }
        }
        let (u, e) = crate::discovery::usb::scan();
        println!("usb {} {:?}", u.len(), e);
    }
}
