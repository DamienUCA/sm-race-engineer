mod analysis;
mod db;
mod lmu;
mod models;

use models::{EventDraft, LiveSnapshot, RaceAlert};

#[tauri::command]
fn init_app() -> Result<(), String> {
    db::init().map_err(|e| e.to_string())
}

#[tauri::command]
fn create_event(event: EventDraft) -> Result<i64, String> {
    db::create_event(&event).map_err(|e| e.to_string())
}

#[tauri::command]
fn scan_lmu_results_folder(path: Option<String>) -> Result<usize, String> {
    lmu::results_importer::scan_results_folder(path).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_live_snapshot() -> Result<LiveSnapshot, String> {
    Ok(lmu::live_connector::read_snapshot())
}

#[tauri::command]
fn compute_live_alerts(snapshot: LiveSnapshot) -> Result<Vec<RaceAlert>, String> {
    Ok(analysis::live_alerts::compute_alerts(&snapshot))
}

#[tauri::command]
fn trigger_lift_beep(kind: String) -> Result<(), String> {
    analysis::lift_audio::beep(&kind).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            init_app,
            create_event,
            scan_lmu_results_folder,
            get_live_snapshot,
            compute_live_alerts,
            trigger_lift_beep
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
