mod db;
#[cfg(desktop)]
mod desktop;

use db::{Counts, Day, Db, Entry, Fields, Result};
use tauri::{AppHandle, Emitter, Manager, State};

/// Każda zmiana danych odświeża oba okna (główne i szybki zapis).
fn changed(app: &AppHandle) {
    let _ = app.emit("entries-changed", ());
}

#[tauri::command]
fn add_entry(app: AppHandle, db: State<'_, Db>, kind: String, fields: Fields) -> Result<Entry> {
    let e = db.add(&kind, fields)?;
    changed(&app);
    Ok(e)
}

#[tauri::command]
fn update_entry(app: AppHandle, db: State<'_, Db>, id: i64, fields: Fields) -> Result<Entry> {
    let e = db.update(id, fields)?;
    changed(&app);
    Ok(e)
}

#[tauri::command]
fn set_done(app: AppHandle, db: State<'_, Db>, id: i64, done: bool) -> Result<Entry> {
    let e = db.set_done(id, done)?;
    changed(&app);
    Ok(e)
}

#[tauri::command]
fn delete_entry(app: AppHandle, db: State<'_, Db>, id: i64) -> Result<()> {
    db.delete(id)?;
    changed(&app);
    Ok(())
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

#[cfg(desktop)]
#[tauri::command]
fn shortcut_ok(app: AppHandle) -> bool {
    desktop::shortcut_ok(&app)
}

#[cfg(not(desktop))]
#[tauri::command]
fn shortcut_ok() -> bool {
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
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            app.manage(Db::open(&dir.join("zapiski.db"))?);
            #[cfg(desktop)]
            desktop::setup(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            add_entry,
            update_entry,
            set_done,
            delete_entry,
            day,
            upcoming,
            undated,
            notes,
            search,
            counts,
            shortcut_ok,
        ])
        .run(tauri::generate_context!())
        .expect("nie udało się uruchomić aplikacji");
}
