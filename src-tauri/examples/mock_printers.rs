//! 模擬プリンタのシミュレータ
//!
//! ```powershell
//! cargo run --manifest-path src-tauri/Cargo.toml --example mock_printers
//! ```
//! 127.0.0.10〜 に fixtures/printers/*.json の機種を並べ、IPP・RAW・LPD・SNMP・WSD に応答する。
fn main() {
    let dir = printer_setup_lib::mock::fixtures_dir();
    match printer_setup_lib::mock::load_fixtures(&dir) {
        Ok(fx) => printer_setup_lib::mock::run_simulator(fx),
        Err(e) => {
            eprintln!("フィクスチャを読めません: {e}");
            std::process::exit(1);
        }
    }
}
