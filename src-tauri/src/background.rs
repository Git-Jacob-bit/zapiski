//! Wątek w tle: przypomnienia o godzinie zadania i codzienna kopia bazy.

use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;
use zapiski_core::{backup, now, Db};

const CHECK_EVERY: Duration = Duration::from_secs(20);
const BACKUPS_KEPT: usize = 14;

/// „RRRR-MM-DD” i „GG:MM” teraz.
fn date_and_minute() -> (String, String) {
    let ts = now();
    (ts[..10].to_string(), ts[11..16].to_string())
}

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        // Przypominamy tylko o tym, co wypada od chwili uruchomienia — bez zalewu starych.
        let (mut last_date, mut last_minute) = date_and_minute();
        loop {
            let db = app.state::<Db>();
            if let Ok(dir) = crate::backup_dir(&app) {
                if let Err(e) = backup::daily(&db, &dir, BACKUPS_KEPT) {
                    eprintln!("Kopia zapasowa nie powiodła się: {e}");
                }
            }

            thread::sleep(CHECK_EVERY);

            let (date, minute) = date_and_minute();
            if date != last_date {
                last_minute = String::new();
                last_date = date.clone();
            }
            let enabled = db.setting("reminders").ok().flatten().as_deref() != Some("0");
            if enabled && minute != last_minute {
                for task in db.due_between(&date, &last_minute, &minute).unwrap_or_default() {
                    let _ = app
                        .notification()
                        .builder()
                        .title(format!("Zapiski · {}", task.due_time.as_deref().unwrap_or("")))
                        .body(&task.title)
                        .show();
                }
            }
            last_minute = minute;
        }
    });
}
