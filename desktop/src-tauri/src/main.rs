#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[tauri::command]
fn app_info() -> serde_json::Value {
    serde_json::json!({
        "name": "MovieBox Desktop",
        "version": env!("CARGO_PKG_VERSION"),
        "platform": std::env::consts::OS,
        "architecture": std::env::consts::ARCH,
        "engine_available": true,
        "source_status": "Engine moviebox-tui dimuat sebagai dependency lokal dari folder moviebox/. Katalog GUI belum dihubungkan."
    })
}

#[derive(serde::Serialize)]
struct SelfTestResult { passed: bool, report: String }

#[tauri::command]
async fn moviebox_self_test() -> Result<SelfTestResult, String> {
    let client = moviebox_tui::providers::moviebox::client::MovieBoxClient::new();
    let report = client.run_self_test().await;
    Ok(SelfTestResult { passed: report.all_passed(), report: report.format_text() })
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info, moviebox_self_test])
        .run(tauri::generate_context!())
        .expect("failed to run MovieBox Desktop");
}
