#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use noctiris_core::{Session, Snapshot};

#[tauri::command]
async fn snapshot(session: tauri::State<'_, Session>) -> Result<Snapshot, String> {
    session.snapshot().map_err(|_| "Lectura incompleta".to_owned())
}

fn main() {
    tauri::Builder::default()
        .manage(Session::default())
        .invoke_handler(tauri::generate_handler![snapshot])
        .run(tauri::generate_context!())
        .expect("Error al iniciar Noctiris");
}
