use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;
use tauri::{AppHandle, Manager};

static SHORTCUT_OK: AtomicBool = AtomicBool::new(false);

#[derive(Serialize)]
struct Diagnostics {
    os: String,
    data_dir: String,
    data_dir_writable: Result<(), String>,
    shortcut_registered: bool,
}

/// Sprawdza rzeczy, które firmowy Windows może zablokować.
#[tauri::command]
fn diagnostics(app: AppHandle) -> Diagnostics {
    let dir = app.path().app_data_dir();
    let data_dir = dir
        .as_ref()
        .map(|d| d.display().to_string())
        .unwrap_or_default();
    let data_dir_writable = dir.map_err(|e| e.to_string()).and_then(|d| {
        fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let probe = d.join("test-zapisu.txt");
        fs::write(&probe, "ok").map_err(|e| e.to_string())?;
        fs::remove_file(&probe).map_err(|e| e.to_string())
    });

    Diagnostics {
        os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        data_dir,
        data_dir_writable,
        shortcut_registered: SHORTCUT_OK.load(Ordering::Relaxed),
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutState};

        let capture = Shortcut::new(Some(Modifiers::CONTROL), Code::Space);
        builder = builder.plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if shortcut == &capture && event.state() == ShortcutState::Pressed {
                        show_main_window(app);
                    }
                })
                .build(),
        );
        builder = builder.setup(move |app| {
            use tauri_plugin_global_shortcut::GlobalShortcutExt;
            let ok = app.global_shortcut().register(capture).is_ok();
            SHORTCUT_OK.store(ok, Ordering::Relaxed);
            Ok(())
        });
    }

    builder
        .invoke_handler(tauri::generate_handler![diagnostics])
        .run(tauri::generate_context!())
        .expect("nie udało się uruchomić aplikacji");
}
