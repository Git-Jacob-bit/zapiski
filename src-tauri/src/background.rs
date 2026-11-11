//! Wątek w tle: przypomnienia o godzinie zadania i codzienna kopia bazy.

use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;
use zapiski_core::{backup, now, Db};

const CHECK_EVERY: Duration = Duration::from_secs(20);
const BACKUPS_KEPT: usize = 14;

/// Teraz jako „RRRR-MM-DD GG:MM” — ten sam format co termin zadania, więc da się porównywać napisy.
fn minute_now() -> String {
    now()[..16].to_string()
}

/// „RRRR-MM-DD GG:MM” przesunięte o `minutes` wstecz.
fn minus(minute: &str, minutes: i64) -> String {
    chrono::NaiveDateTime::parse_from_str(minute, "%Y-%m-%d %H:%M")
        .map(|t| (t - chrono::Duration::minutes(minutes)).format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|_| minute.to_string())
}

/// Po dłuższym uśpieniu komputera przypominamy najwyżej o godzinie wstecz, bez zalewu starych.
const CATCH_UP_MINUTES: i64 = 60;

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        // Minuta przed startem: zadanie na tę samą minutę też dostanie przypomnienie.
        let mut checked = minus(&minute_now(), 1);
        loop {
            let db = app.state::<Db>();
            if let Ok(dir) = crate::backup_dir(&app) {
                if let Err(e) = backup::daily(&db, &dir, BACKUPS_KEPT) {
                    eprintln!("Kopia zapasowa nie powiodła się: {e}");
                }
            }

            thread::sleep(CHECK_EVERY);

            let current = minute_now();
            if current <= checked {
                // Ta sama minuta albo zegar cofnięty (zmiana czasu na zimowy). Nie cofamy `checked`,
                // żeby powtórzona godzina nie przypomniała drugi raz o tym samym.
                continue;
            }
            let after = checked.max(minus(&current, CATCH_UP_MINUTES));
            let enabled = db.setting("reminders").ok().flatten().as_deref() != Some("0");
            if enabled {
                for task in db.due_between(&after, &current).unwrap_or_default() {
                    let _ = app
                        .notification()
                        .builder()
                        .title(format!("Zapiski · {}", task.due_time.as_deref().unwrap_or("")))
                        .body(&task.title)
                        .show();
                }
            }
            checked = current;
        }
    });
}
