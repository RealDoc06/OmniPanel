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
    icon: Option<Icon>,
    closed_at: Option<Instant>,
}

/// The middle of the icon and its bottom edge, in points: the one unit all screens share.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Icon {
    center: f64,
    bottom: f64,
}

impl Icon {
    /// macOS gives `rect` in the pixels of the icon's screen, whose scale is `scale`.
    fn new(rect: Rect, scale: f64) -> Self {
        let (at, size) = (rect.position.to_logical::<f64>(scale), rect.size.to_logical::<f64>(scale));
        Self { center: at.x + size.width / 2.0, bottom: at.y + size.height }
    }
}

/// Scale of the screen with the pointer, which is where the icon was just clicked. The
/// icon's own pixels can't tell: with screens of different scales they can fall on two.
fn pointer_scale(app: &AppHandle) -> tauri::Result<f64> {
    // tao scales the pointer by the main screen, and looks a screen up in points.
    let main = app.primary_monitor()?.map_or(1.0, |m| m.scale_factor());
    let pointer = app.cursor_position()?.to_logical::<f64>(main);
    Ok(app.monitor_from_point(pointer.x, pointer.y)?.map_or(main, |m| m.scale_factor()))
}

/// The menu bar icon was clicked. Runs on the main thread.
pub fn toggle(app: &AppHandle, rect: Rect) {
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
        state.icon = Some(Icon::new(rect, pointer_scale(app).unwrap_or(1.0)));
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
        // A point inside the icon: `bottom` itself can be the edge of the screen above another.
        if let Some(monitor) = app.monitor_from_point(icon.center, icon.bottom - 1.0)? {
            let area = monitor.work_area();
            let at = area.position.to_logical::<f64>(monitor.scale_factor());
            let size = area.size.to_logical::<f64>(monitor.scale_factor());
            let area_bottom = at.y + size.height;
            let (x, y) = position(icon, at.x, at.x + size.width);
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
fn position(icon: Icon, left: f64, right: f64) -> (f64, f64) {
    let x = (icon.center - WIDTH / 2.0).min(right - WIDTH - GAP).max(left + GAP);
    (x, icon.bottom + GAP)
}

#[tauri::command]
pub fn close_panel(app: AppHandle) {
    if let Some(panel) = app.get_webview_window(PANEL) {
        close(&panel);
    }
}

#[cfg(test)]
mod tests {
    use tauri::{PhysicalPosition, PhysicalSize};

    use super::*;

    #[test]
    fn stays_on_the_screen_of_its_icon() {
        let icon = |center| Icon { center, bottom: 24.0 };
        assert_eq!(position(icon(1000.0), 0.0, 1920.0), (800.0, 30.0));
        assert_eq!(position(icon(1900.0), 0.0, 1920.0).0, 1920.0 - WIDTH - GAP);
        assert_eq!(position(icon(10.0), 0.0, 1920.0).0, GAP);
        // A second screen to the left of the main one.
        assert_eq!(position(icon(-1000.0), -1920.0, 0.0).0, -1200.0);
    }

    #[test]
    fn icon_pixels_become_points() {
        let rect = |x, width, height| Rect {
            position: PhysicalPosition::new(x, 0).into(),
            size: PhysicalSize::new(width, height).into(),
        };
        let icon = Icon { center: 1300.0, bottom: 24.0 };
        assert_eq!(Icon::new(rect(1282, 36, 24), 1.0), icon);
        // The same place on a Retina screen.
        assert_eq!(Icon::new(rect(2564, 72, 48), 2.0), icon);
    }
}
