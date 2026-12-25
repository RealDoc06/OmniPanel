//! Main window lifecycle. The window is created on demand and destroyed on
//! close, so a backgrounded OmniPanel holds no webview in memory.

use omni_host::Host;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const MAIN: &str = "main";

/// Show the main window, creating it when needed. See [`show_at`].
pub fn show(app: &AppHandle) {
    show_at(app, None);
}

/// Show the main window, at `place` if given: a screen and section of the UI like
/// `settings-permissions` (`openHash` in lib/store.ts). Runs on the main thread
/// (inline when already there), so callers on other threads (single-instance
/// relaunch) and the tray / Reopen can't both pass the check and create two.
pub fn show_at(app: &AppHandle, place: Option<String>) {
    let handle = app.clone();
    if let Err(e) = app.run_on_main_thread(move || show_now(&handle, place)) {
        tracing::error!("can't open the window: {e}");
    }
}

fn show_now(app: &AppHandle, place: Option<String>) {
    if let Some(window) = app.get_webview_window(MAIN) {
        if let Some(place) = place {
            let _ = window.eval(format!("location.hash = {}", serde_json::Value::from(place)));
        }
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let url = place.map_or_else(WebviewUrl::default, |place| WebviewUrl::App(format!("index.html#{place}").into()));
    let built = WebviewWindowBuilder::new(app, MAIN, url)
        .title("OmniPanel")
        .inner_size(1200.0, 780.0)
        .min_inner_size(900.0, 580.0)
        .theme(Some(tauri::Theme::Dark))
        .background_color(tauri::webview::Color(0, 0, 0, 255))
        .build();
    match built {
        Ok(window) => {
            let _ = window.set_focus();
            set_dock_visible(app, true);
            sync_ui_active(app, None);
        }
        Err(e) => tracing::error!("can't open the window: {e}"),
    }
}

pub fn on_destroyed(app: &AppHandle) {
    crate::updater::on_window_closed(app);
    set_dock_visible(app, false);
}

/// Tells the engine whether any window (this one or the menu bar panel) is open,
/// apart from one being `destroyed`.
pub fn sync_ui_active(app: &AppHandle, destroyed: Option<&str>) {
    if let Some(host) = app.try_state::<Host>() {
        host.set_ui_active(app.webview_windows().keys().any(|label| Some(label.as_str()) != destroyed));
    }
}

/// macOS: show the Dock icon only while the window is open.
pub fn set_dock_visible(app: &AppHandle, visible: bool) {
    #[cfg(target_os = "macos")]
    {
        let policy = if visible { tauri::ActivationPolicy::Regular } else { tauri::ActivationPolicy::Accessory };
        let _ = app.set_activation_policy(policy);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (app, visible);
}
