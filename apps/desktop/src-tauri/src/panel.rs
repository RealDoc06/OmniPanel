//! The panel under the macOS menu bar icon: a borderless window that closes when it
//! loses focus. Like the main window it only exists while it is open.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Rect, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::window;

pub const PANEL: &str = "panel";

const WIDTH: f64 = 400.0;
/// Space between the panel and the menu bar, and the sides and bottom of the screen.
const GAP: f64 = 6.0;
/// The click that takes the focus away also reaches the icon: within this time it
/// means "close", not "open again".
const SAME_CLICK: Duration = Duration::from_millis(300);

#[derive(Default)]
pub struct Panel(Mutex<Inner>);

#[derive(Default)]
struct Inner {
    /// Where the menu bar icon was when it was clicked.
    icon: Option<Rect>,
    closed_at: Option<Instant>,
}

/// The menu bar icon was clicked. Runs on the main thread.
pub fn toggle(app: &AppHandle, icon: Rect) {
    if let Some(panel) = app.get_webview_window(PANEL) {
        close(&panel);
        return;
    }
    {
        let state = app.state::<Panel>();
        let mut state = state.0.lock().unwrap();
        if state.closed_at.is_some_and(|at| at.elapsed() < SAME_CLICK) {
            return;
        }
        state.icon = Some(icon);
    }
    // Shown by `fit_panel`, once the page knows its height.
    let built = WebviewWindowBuilder::new(app, PANEL, WebviewUrl::App("index.html?panel".into()))
        .title("OmniPanel")
        .inner_size(WIDTH, 200.0)
        .visible(false)
        .decorations(false)
        .transparent(true)
        .resizable(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .accept_first_mouse(true)
        .build();
    match built {
        Ok(_) => window::sync_ui_active(app, None),
        Err(e) => tracing::error!("can't open the menu bar panel: {e}"),
    }
}

pub fn close(panel: &WebviewWindow) {
    panel.state::<Panel>().0.lock().unwrap().closed_at = Some(Instant::now());
    let _ = panel.destroy();
}

/// Sizes the panel to its content, under the icon and inside the screen, and shows it the first time.
#[tauri::command]
pub fn fit_panel(app: AppHandle, height: f64) -> Result<(), String> {
    let Some(panel) = app.get_webview_window(PANEL) else { return Ok(()) };
    place(&app, &panel, height).map_err(|e| e.to_string())
}

fn place(app: &AppHandle, panel: &WebviewWindow, height: f64) -> tauri::Result<()> {
    let icon = app.state::<Panel>().0.lock().unwrap().icon;
    if let Some(icon) = icon {
        let (at, size) = (icon.position.to_physical::<f64>(1.0), icon.size.to_physical::<f64>(1.0));
        let (center, bottom) = (at.x + size.width / 2.0, at.y + size.height);
        if let Some(monitor) = app.monitor_from_point(center, at.y + size.height / 2.0)? {
            // Points of this screen: screens can differ in scale.
            let scale = monitor.scale_factor();
            let area = monitor.work_area();
            let (left, right) = (f64::from(area.position.x), f64::from(area.position.x) + f64::from(area.size.width));
            let area_bottom = (f64::from(area.position.y) + f64::from(area.size.height)) / scale;
            let (x, y) = position(center / scale, bottom / scale, left / scale, right / scale);
            panel.set_size(LogicalSize::new(WIDTH, height.clamp(1.0, (area_bottom - y - GAP).max(1.0))))?;
            panel.set_position(LogicalPosition::new(x, y))?;
        }
    }
    if !panel.is_visible()? {
        panel.show()?;
        panel.set_focus()?;
    }
    Ok(())
}

/// Top left corner: centered under the icon, kept between the sides of the screen.
fn position(icon_center: f64, icon_bottom: f64, left: f64, right: f64) -> (f64, f64) {
    let x = (icon_center - WIDTH / 2.0).min(right - WIDTH - GAP).max(left + GAP);
    (x, icon_bottom + GAP)
}

#[tauri::command]
pub fn close_panel(app: AppHandle) {
    if let Some(panel) = app.get_webview_window(PANEL) {
        close(&panel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_on_the_screen_of_its_icon() {
        assert_eq!(position(1000.0, 24.0, 0.0, 1920.0), (800.0, 30.0));
        assert_eq!(position(1900.0, 24.0, 0.0, 1920.0).0, 1920.0 - WIDTH - GAP);
        assert_eq!(position(10.0, 24.0, 0.0, 1920.0).0, GAP);
        // A second screen to the left of the main one.
        assert_eq!(position(-1000.0, 24.0, -1920.0, 0.0).0, -1200.0);
    }
}
