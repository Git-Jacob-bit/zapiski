//! Tylko Windows i Linux: ikona w zasobniku, globalny skrót, autostart, jedna instancja.

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Builder, Emitter, Manager, WindowEvent, Wry};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

/// Uruchomienie z autostartu: aplikacja startuje schowana w zasobniku.
const HIDDEN_ARG: &str = "--hidden";
/// Uruchomienie z zewnątrz (np. skrót Windowsa do apki w WSL): otwiera okienko szybkiego zapisu.
const CAPTURE_ARG: &str = "--capture";

fn capture_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL), Code::Space)
}

pub fn plugins(builder: Builder<Wry>) -> Builder<Wry> {
    builder
        // Musi być pierwszy: drugie uruchomienie tylko pokazuje okno pierwszego
        // (z --capture: okienko szybkiego zapisu).
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if args.iter().any(|a| a == CAPTURE_ARG) {
                toggle_capture(app);
            } else {
                show_main(app);
            }
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![HIDDEN_ARG]),
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if shortcut == &capture_shortcut() && event.state() == ShortcutState::Pressed {
                        toggle_capture(app);
                    }
                })
                .build(),
        )
        // Zamknięcie okna tylko je chowa, żeby Ctrl+Space dalej działał.
        // Wyjście z aplikacji: menu ikony w zasobniku.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
}

pub fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    tray(app)?;
    if let Err(e) = app.global_shortcut().register(capture_shortcut()) {
        eprintln!("Nie udało się zarejestrować Ctrl+Space: {e}");
    }
    if std::env::args().any(|a| a == CAPTURE_ARG) {
        toggle_capture(app.handle());
    } else if !std::env::args().any(|a| a == HIDDEN_ARG) {
        show_main(app.handle());
    }
    Ok(())
}

pub fn shortcut_ok(app: &AppHandle) -> bool {
    app.global_shortcut().is_registered(capture_shortcut())
}

fn tray(app: &App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Otwórz Zapiski", true, None::<&str>)?;
    let capture = MenuItem::with_id(app, "capture", "Szybki zapis (Ctrl+Space)", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Zakończ", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &capture, &quit])?;

    let mut tray = TrayIconBuilder::with_id("tray")
        .tooltip("Zapiski")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main(app),
            "capture" => toggle_capture(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn toggle_capture(app: &AppHandle) {
    let Some(w) = app.get_webview_window("capture") else {
        return;
    };
    if w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false) {
        let _ = w.hide();
        return;
    }
    let _ = w.center();
    let _ = w.show();
    let _ = w.set_focus();
    let _ = app.emit_to("capture", "capture-shown", ());
}
