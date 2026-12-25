//! Tray icon and menu. On macOS a click opens the menu bar panel (`panel.rs`) and a
//! right click the menu; elsewhere a click opens the window.

use tauri::AppHandle;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

use crate::{panel, window};

/// Fails when this desktop can't show one; never panics.
pub fn create(app: &AppHandle) -> anyhow::Result<()> {
    #[cfg(target_os = "linux")]
    if !indicator_library_installed() {
        anyhow::bail!("install libayatana-appindicator3 to get one");
    }
    let menu = menu(app, None)?;
    let macos = cfg!(target_os = "macos");
    let icon = if macos { Some(template_icon()) } else { app.default_window_icon().cloned() };
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("OmniPanel")
        .menu(&menu)
        .icon_as_template(macos)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" | "update" => window::show(app),
            "quit" => crate::request_quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            let TrayIconEvent::Click { button, button_state, rect, .. } = event else { return };
            let app = tray.app_handle();
            match (button, button_state) {
                // On press, like every other menu bar item.
                (MouseButton::Left, MouseButtonState::Down) if cfg!(target_os = "macos") => panel::toggle(app, rect),
                // The menu takes the panel's place.
                (MouseButton::Right, MouseButtonState::Down) => panel::close_panel(app.clone()),
                (MouseButton::Left, MouseButtonState::Up) if !cfg!(target_os = "macos") => window::show(app),
                _ => {}
            }
        });
    if let Some(icon) = icon {
        tray = tray.icon(icon);
    }
    tray.build(app)?;
    Ok(())
}

/// With `update`, the menu starts with a line announcing that version. It opens
/// the window, where Settings installs it.
fn menu(app: &AppHandle, update: Option<&str>) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    if let Some(version) = update {
        menu.append(&MenuItem::with_id(app, "update", format!("Update available: {version}"), true, None::<&str>)?)?;
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }
    menu.append(&MenuItem::with_id(app, "open", "Open OmniPanel", true, None::<&str>)?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(app, "quit", "Quit OmniPanel", true, None::<&str>)?)?;
    Ok(menu)
}

/// Shows or removes (`None`) the "Update available" line. No-op without a tray.
pub fn set_update(app: &AppHandle, version: Option<&str>) {
    let Some(tray) = app.tray_by_id("main") else { return };
    if let Err(e) = menu(app, version).and_then(|menu| tray.set_menu(Some(menu))) {
        tracing::warn!("can't update the tray menu: {e}");
    }
}

/// The tray crate loads this library at runtime and panics when it's missing,
/// which would abort the app (`panic = "abort"`). Same names it tries.
#[cfg(target_os = "linux")]
fn indicator_library_installed() -> bool {
    use std::ffi::{CStr, c_char, c_int, c_void};
    const RTLD_LAZY: c_int = 1;
    unsafe extern "C" {
        fn dlopen(file: *const c_char, flags: c_int) -> *mut c_void;
    }
    let names: [&CStr; 4] = [
        c"libayatana-appindicator3.so.1",
        c"libappindicator3.so.1",
        c"libayatana-appindicator3.so",
        c"libappindicator3.so",
    ];
    // SAFETY: the names are NUL-terminated. The handle stays open, the tray crate uses the same library.
    names.iter().any(|name| !unsafe { dlopen(name.as_ptr(), RTLD_LAZY) }.is_null())
}

/// The logo's 3x3 key grid as a 44x44 macOS template image (alpha only).
fn template_icon() -> Image<'static> {
    const SIZE: usize = 44;
    const KEY: usize = 11;
    const GAP: usize = 4;
    const RADIUS: f32 = 2.5;
    let origin = (SIZE - (3 * KEY + 2 * GAP)) / 2;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];
    for row in 0..3 {
        for col in 0..3 {
            let alpha = if row == 1 && col == 1 { 255 } else { 150 };
            let (x0, y0) = (origin + col * (KEY + GAP), origin + row * (KEY + GAP));
            for y in 0..KEY {
                for x in 0..KEY {
                    // distance outside the rounded corner, for a soft edge
                    let dx = (RADIUS - x as f32 - 0.5).max(x as f32 + 0.5 - (KEY as f32 - RADIUS)).max(0.0);
                    let dy = (RADIUS - y as f32 - 0.5).max(y as f32 + 0.5 - (KEY as f32 - RADIUS)).max(0.0);
                    let coverage = (RADIUS + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
                    let i = ((y0 + y) * SIZE + x0 + x) * 4;
                    rgba[i + 3] = (alpha as f32 * coverage) as u8;
                }
            }
        }
    }
    Image::new_owned(rgba, SIZE as u32, SIZE as u32)
}
