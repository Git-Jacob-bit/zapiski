mod background;
#[cfg(desktop)]
mod desktop;

use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};
use tauri_plugin_opener::OpenerExt;
use zapiski_core::{backup, export, Counts, Day, Db, Entry, Fields, MapSummary, Node, Removed, Result};

/// Po każdej zmianie oba okna (główne i szybki zapis) przeładowują dane.
fn changed<T>(app: &AppHandle, value: T) -> T {
    let _ = app.emit("data-changed", ());
    value
}

fn data_dir(app: &AppHandle) -> Result<PathBuf> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}

pub(crate) fn backup_dir(app: &AppHandle) -> Result<PathBuf> {
    Ok(data_dir(app)?.join("kopie"))
}

// ——— Wpisy ———

#[tauri::command]
fn add_entry(app: AppHandle, db: State<'_, Db>, kind: String, fields: Fields) -> Result<Entry> {
    db.add(&kind, fields).map(|e| changed(&app, e))
}

#[tauri::command]
fn update_entry(app: AppHandle, db: State<'_, Db>, id: i64, fields: Fields) -> Result<Entry> {
    db.update(id, fields).map(|e| changed(&app, e))
}

#[tauri::command]
fn set_done(app: AppHandle, db: State<'_, Db>, id: i64, done: bool) -> Result<Entry> {
    db.set_done(id, done).map(|e| changed(&app, e))
}

#[tauri::command]
fn delete_entry(app: AppHandle, db: State<'_, Db>, id: i64) -> Result<Removed> {
    db.delete(id).map(|e| changed(&app, e))
}

#[tauri::command]
fn restore_entry(app: AppHandle, db: State<'_, Db>, removed: Removed) -> Result<Entry> {
    db.restore(removed).map(|e| changed(&app, e))
}

#[tauri::command]
fn day(db: State<'_, Db>, date: String) -> Result<Day> {
    db.day(&date)
}

#[tauri::command]
fn upcoming(db: State<'_, Db>) -> Result<Vec<Entry>> {
    db.upcoming()
}

#[tauri::command]
fn undated(db: State<'_, Db>) -> Result<Vec<Entry>> {
    db.undated()
}

#[tauri::command]
fn notes(db: State<'_, Db>) -> Result<Vec<Entry>> {
    db.notes()
}

#[tauri::command]
fn search(db: State<'_, Db>, query: String) -> Result<Vec<Entry>> {
    db.search(&query)
}

#[tauri::command]
fn counts(db: State<'_, Db>) -> Result<Counts> {
    db.counts()
}

// ——— Mapy myśli ———

#[tauri::command]
fn maps(db: State<'_, Db>) -> Result<Vec<MapSummary>> {
    db.maps()
}

#[tauri::command]
fn map_create(app: AppHandle, db: State<'_, Db>, title: String) -> Result<i64> {
    db.map_create(&title).map(|id| changed(&app, id))
}

#[tauri::command]
fn map_delete(app: AppHandle, db: State<'_, Db>, id: i64) -> Result<()> {
    db.map_delete(id).map(|r| changed(&app, r))
}

#[tauri::command]
fn map_nodes(db: State<'_, Db>, map_id: i64) -> Result<Vec<Node>> {
    db.map_nodes(map_id)
}

#[tauri::command]
fn node_add(app: AppHandle, db: State<'_, Db>, parent_id: i64, position: i64, text: String) -> Result<i64> {
    db.node_add(parent_id, position, &text).map(|id| changed(&app, id))
}

#[tauri::command]
fn node_set_text(app: AppHandle, db: State<'_, Db>, id: i64, text: String) -> Result<()> {
    db.node_set_text(id, &text).map(|r| changed(&app, r))
}

#[tauri::command]
fn node_move(app: AppHandle, db: State<'_, Db>, id: i64, parent_id: i64, position: i64) -> Result<()> {
    db.node_move(id, parent_id, position).map(|r| changed(&app, r))
}

#[tauri::command]
fn node_delete(app: AppHandle, db: State<'_, Db>, id: i64) -> Result<()> {
    db.node_delete(id).map(|r| changed(&app, r))
}

#[tauri::command]
fn node_set_task(app: AppHandle, db: State<'_, Db>, id: i64, task: Option<Fields>) -> Result<()> {
    db.node_set_task(id, task).map(|r| changed(&app, r))
}

// ——— Ustawienia, kopie, eksport ———

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    reminders: bool,
    data_dir: String,
    backups: usize,
    last_backup: Option<String>,
    shortcut_ok: bool,
}

#[tauri::command]
fn settings(app: AppHandle, db: State<'_, Db>) -> Result<Settings> {
    let backups = backup::list(&backup_dir(&app)?)?;
    Ok(Settings {
        reminders: db.setting("reminders")?.as_deref() != Some("0"),
        data_dir: data_dir(&app)?.display().to_string(),
        backups: backups.len(),
        last_backup: backups
            .last()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().trim_start_matches("zapiski-").to_string()),
        shortcut_ok: shortcut_ok(&app),
    })
}

#[tauri::command]
fn set_reminders(db: State<'_, Db>, on: bool) -> Result<()> {
    db.set_setting("reminders", if on { "1" } else { "0" })
}

#[tauri::command]
fn export_markdown(db: State<'_, Db>, dir: String) -> Result<String> {
    export::markdown(&db, &PathBuf::from(dir)).map(|p| p.display().to_string())
}

/// Otwiera katalog w menedżerze plików: `data` (dane), `backups` (kopie) albo podaną ścieżkę.
#[tauri::command]
fn open_folder(app: AppHandle, which: String) -> Result<()> {
    let path = match which.as_str() {
        "data" => data_dir(&app)?,
        "backups" => backup_dir(&app)?,
        other => PathBuf::from(other),
    };
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(path.display().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_url(app: AppHandle, url: String) -> Result<()> {
    if !(url.starts_with("https://") || url.starts_with("http://") || url.starts_with("mailto:")) {
        return Err(format!("Nieobsługiwany adres: {url}"));
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[cfg(desktop)]
fn shortcut_ok(app: &AppHandle) -> bool {
    desktop::shortcut_ok(app)
}

#[cfg(not(desktop))]
fn shortcut_ok(_app: &AppHandle) -> bool {
    false
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();
    #[cfg(desktop)]
    {
        builder = desktop::plugins(builder);
    }

    builder
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = data_dir(app.handle())?;
            std::fs::create_dir_all(&dir)?;
            app.manage(Db::open(&dir.join("zapiski.db"))?);
            background::start(app.handle().clone());
            #[cfg(desktop)]
            desktop::setup(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            add_entry,
            update_entry,
            set_done,
            delete_entry,
            restore_entry,
            day,
            upcoming,
            undated,
            notes,
            search,
            counts,
            maps,
            map_create,
            map_delete,
            map_nodes,
            node_add,
            node_set_text,
            node_move,
            node_delete,
            node_set_task,
            settings,
            set_reminders,
            export_markdown,
            open_folder,
            open_url,
        ])
        .build(tauri::generate_context!())
        .expect("nie udało się uruchomić aplikacji")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                if let Err(e) = app.state::<Db>().checkpoint() {
                    eprintln!("Zapis bazy przy wyjściu: {e}");
                }
            }
        });
}
