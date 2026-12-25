//! Tauri commands. Everything engine-related goes through `host`, which runs
//! on the async runtime; `apps/desktop/src/lib/api.ts` is the typed client.
//! The update commands live in `updater.rs`.

use omni_core::HostRequest;
use omni_host::Host;
use tauri::{AppHandle, State};

use crate::{panel, updater, window};

pub fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        host,
        quit_app,
        request_quit,
        show_main,
        panel::fit_panel,
        panel::close_panel,
        updater::update_status,
        updater::check_for_update,
        updater::download_update,
        updater::install_update
    ]
}

#[tauri::command]
async fn host(host: State<'_, Host>, request: HostRequest) -> Result<serde_json::Value, String> {
    host.handle(request).await.map_err(|e| format!("{e:#}"))
}

/// Quit from the menu bar panel, like the tray menu: the main window saves its edits first.
#[tauri::command]
fn request_quit(app: AppHandle) {
    crate::request_quit(&app);
}

/// Open the main window at a screen and section, see `window::show_at`.
#[tauri::command]
fn show_main(app: AppHandle, place: Option<String>) {
    window::show_at(&app, place);
}

/// The main window has saved its edits: end the app.
#[tauri::command]
fn quit_app(app: AppHandle) {
    crate::finish_quit(&app);
}
