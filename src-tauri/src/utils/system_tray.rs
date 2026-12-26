use tauri::{tray::{TrayIconBuilder}, Manager, AppHandle, Runtime, Listener};
use tauri::menu::{Menu, MenuItemBuilder};
use tauri::tray::{TrayIconEvent};

pub fn init_tray<R: Runtime>(app: &AppHandle<R>) -> Result<(), tauri::Error> {
    let toggle_i = MenuItemBuilder::with_id("toggle", "Hide").build(app)?;
    let kill_i = MenuItemBuilder::with_id("kill", "Force kill").build(app)?;
    let menu1 = Menu::with_items(app, &[&toggle_i, &kill_i])?;

    let toggle_c = toggle_i.clone();
    app.listen_any("sync_tray_toggle", move |event| {
        if event.payload() != "" {
            let new_text = event.payload().trim_matches('"');
            let _ = toggle_c.set_text(new_text);
        }
    });

    // https://github.com/tauri-apps/tauri/issues/14596
    let tray_icon = if cfg!(target_os = "windows") { tauri::image::Image::from_bytes(include_bytes!("../../icons/128x128@2x.png"))? } else { app.default_window_icon().unwrap().clone() };
    let _tray = TrayIconBuilder::with_id("tray_1").tooltip(&app.config().product_name.clone().unwrap()).show_menu_on_left_click(true).menu(&menu1)
        .icon(tray_icon)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "toggle" => {
                if let Some(window) = app.get_window("main") {
                    let new_title = if window.is_visible().unwrap_or_default() {
                        let _ = window.hide();
                        "Show"
                    } else {
                        let _ = window.show();
                        let _ = window.set_focus();
                        "Hide"
                    };
                    toggle_i.set_text(new_title).unwrap();
                }
            }
            "kill" => {
                app.cleanup_before_exit();
                app.exit(0);
                std::process::exit(0);
            }
            _ => ()
        })
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::Click { .. } => {
                let app = tray.app_handle();
                if let Some(window) = app.get_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            TrayIconEvent::Enter { .. } => {}
            TrayIconEvent::Move { .. } => {}
            TrayIconEvent::Leave { .. } => {}
            _ => {}
        }).build(app)?;
    #[cfg(target_os = "linux")]
    if let Err(e) = use_symbolic_icon(app, &_tray) { log::warn!("Keeping the coloured tray icon: {e}"); }
    log::info!("System tray initialized!");
    Ok(())
}

/// Shows a one-colour icon that matches the panel, like the other icons in the tray.
///
/// Tauri only takes bitmaps, but the tray itself also takes the path of an SVG. KDE paints that SVG in the text
/// colour of the panel and repaints it when the theme changes. Desktops that show it as is get a colour picked here.
#[cfg(target_os = "linux")]
fn use_symbolic_icon<R: Runtime>(app: &AppHandle<R>, tray: &tauri::tray::TrayIcon<R>) -> Result<(), Box<dyn std::error::Error>> {
    const SVG: &str = include_str!("../../icons/tray-symbolic.svg");
    // KDE repaints the icon anyway, and GNOME's top bar is dark even with the light theme
    let dark_panel = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("GNOME") || d.contains("KDE"));
    let light = !dark_panel && app.get_window("main").is_some_and(|w| matches!(w.theme(), Ok(tauri::Theme::Light)));
    let (name, svg) = if light { ("tray-dark.svg", SVG.replace("#fcfcfc", "#232629")) } else { ("tray-light.svg", SVG.to_string()) };

    let dir = app.path().app_cache_dir()?;
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(name);
    std::fs::write(&path, svg)?;
    let path = path.to_string_lossy().into_owned();
    tray.with_inner_tray_icon(move |inner| {
        // SAFETY: the pointer is valid while the tray icon lives, and this closure runs on the main thread, the only one that uses it
        unsafe { (*inner.app_indicator().cast_mut()).set_icon_full(&path, crate::utils::APP_NAME); }
    })?;
    Ok(())
}
