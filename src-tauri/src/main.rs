#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod identify;
mod ports;

use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

#[tauri::command(async)]
fn list_ports() -> Result<Vec<ports::Listener>, String> {
    ports::scan()
}

#[tauri::command(async)]
fn close_port(port: u16, pid: u32, started: u64) -> Result<(), String> {
    ports::close(port, pid, started)
}

#[tauri::command(async)]
fn open_port(app: AppHandle, port: u16) -> Result<(), String> {
    app.opener()
        .open_url(format!("http://localhost:{port}"), None::<&str>)
        .map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![list_ports, close_port, open_port])
        .run(tauri::generate_context!())
        .expect("could not start PortWatch");
}
