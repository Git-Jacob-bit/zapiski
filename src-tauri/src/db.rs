//! Wpisy (zadania i notatki) w jednej tabeli SQLite.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use chrono::Local;
use rusqlite::{params, Connection, Params, Row};
use serde::{Deserialize, Serialize};

pub type Result<T> = std::result::Result<T, String>;

const SCHEMA: &str = "
PRAGMA journal_mode = WAL;
CREATE TABLE IF NOT EXISTS entries (
    id         INTEGER PRIMARY KEY,
    kind       TEXT NOT NULL CHECK (kind IN ('task', 'note')),
    title      TEXT NOT NULL,
    body       TEXT NOT NULL DEFAULT '',
    due_date   TEXT,          -- RRRR-MM-DD
    due_time   TEXT,          -- GG:MM
    done_at    TEXT,          -- RRRR-MM-DD GG:MM:SS
    created_at TEXT NOT NULL, -- czas lokalny, jak wyżej
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS entries_due ON entries (due_date);
CREATE INDEX IF NOT EXISTS entries_created ON entries (created_at);
";

const COLS: &str = "id, kind, title, body, due_date, due_time, done_at, created_at, updated_at";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: i64,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub due_date: Option<String>,
    pub due_time: Option<String>,
    pub done_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Pola, które użytkownik może zmienić.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fields {
    pub title: String,
    pub body: String,
    pub due_date: Option<String>,
    pub due_time: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Day {
    /// Zadania na ten dzień; dla dzisiaj także zaległe.
    pub tasks: Vec<Entry>,
    /// Wszystko, co zapisano tego dnia.
    pub stream: Vec<Entry>,
}

#[derive(Debug, Serialize)]
pub struct Counts {
    pub today: i64,
    pub upcoming: i64,
    pub undated: i64,
    pub notes: i64,
}

fn entry(r: &Row) -> rusqlite::Result<Entry> {
    Ok(Entry {
        id: r.get(0)?,
        kind: r.get(1)?,
        title: r.get(2)?,
        body: r.get(3)?,
        due_date: r.get(4)?,
        due_time: r.get(5)?,
        done_at: r.get(6)?,
        created_at: r.get(7)?,
        updated_at: r.get(8)?,
    })
}

fn sql(e: rusqlite::Error) -> String {
    e.to_string()
}

fn now() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

/// Małe litery bez polskich znaków, żeby „zolw” znajdowało „Żółw”.
fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            c => c,
        })
        .collect()
}

pub struct Db(Mutex<Connection>);

impl Db {
    pub fn open(path: &Path) -> Result<Self> {
        Self::init(Connection::open(path).map_err(sql)?)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.execute_batch(SCHEMA).map_err(sql)?;
        Ok(Self(Mutex::new(conn)))
    }

    fn conn(&self) -> Result<MutexGuard<'_, Connection>> {
        self.0.lock().map_err(|e| e.to_string())
    }

    fn select(&self, filter: &str, params: impl Params) -> Result<Vec<Entry>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(&format!("SELECT {COLS} FROM entries WHERE {filter}"))
            .map_err(sql)?;
        let rows = stmt.query_map(params, entry).map_err(sql)?;
        rows.collect::<rusqlite::Result<_>>().map_err(sql)
    }

    fn get(conn: &Connection, id: i64) -> Result<Entry> {
        conn.query_row(&format!("SELECT {COLS} FROM entries WHERE id = ?1"), [id], entry)
            .map_err(sql)
    }

    pub fn add(&self, kind: &str, f: Fields) -> Result<Entry> {
        if kind != "task" && kind != "note" {
            return Err(format!("Nieznany typ wpisu: {kind}"));
        }
        let title = f.title.trim();
        if kind == "task" && title.is_empty() {
            return Err("Zadanie musi mieć treść".into());
        }
        let conn = self.conn()?;
        let ts = now();
        conn.execute(
            "INSERT INTO entries (kind, title, body, due_date, due_time, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            params![kind, title, f.body, f.due_date, f.due_time, ts],
        )
        .map_err(sql)?;
        Self::get(&conn, conn.last_insert_rowid())
    }

    pub fn update(&self, id: i64, f: Fields) -> Result<Entry> {
        let conn = self.conn()?;
        conn.execute(
            "UPDATE entries SET title = ?2, body = ?3, due_date = ?4, due_time = ?5, updated_at = ?6
             WHERE id = ?1",
            params![id, f.title.trim(), f.body, f.due_date, f.due_time, now()],
        )
        .map_err(sql)?;
        Self::get(&conn, id)
    }

    pub fn set_done(&self, id: i64, done: bool) -> Result<Entry> {
        let conn = self.conn()?;
        let ts = now();
        let done_at = done.then(|| ts.clone());
        conn.execute(
            "UPDATE entries SET done_at = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, done_at, ts],
        )
        .map_err(sql)?;
        Self::get(&conn, id)
    }

    pub fn delete(&self, id: i64) -> Result<()> {
        self.conn()?
            .execute("DELETE FROM entries WHERE id = ?1", [id])
            .map_err(sql)?;
        Ok(())
    }

    pub fn day(&self, date: &str) -> Result<Day> {
        // Zaległe zadania pokazujemy tylko na dzisiejszej stronie. Odhaczone dziś zostają
        // widoczne (przekreślone), żeby dało się cofnąć przypadkowe kliknięcie.
        let tasks = self.select(
            "kind = 'task' AND (
                 due_date = ?1
                 OR (?1 = ?2 AND due_date < ?1 AND (done_at IS NULL OR substr(done_at, 1, 10) = ?1))
             )
             ORDER BY done_at IS NOT NULL, due_date, due_time IS NULL, due_time, id",
            params![date, today()],
        )?;
        let stream = self.select(
            "substr(created_at, 1, 10) = ?1 ORDER BY created_at, id",
            [date],
        )?;
        Ok(Day { tasks, stream })
    }

    pub fn upcoming(&self) -> Result<Vec<Entry>> {
        self.select(
            "kind = 'task' AND due_date > ?1 AND (done_at IS NULL OR substr(done_at, 1, 10) = ?1)
             ORDER BY due_date, due_time IS NULL, due_time, id",
            [today()],
        )
    }

    pub fn undated(&self) -> Result<Vec<Entry>> {
        self.select(
            "kind = 'task' AND due_date IS NULL AND (done_at IS NULL OR substr(done_at, 1, 10) = ?1)
             ORDER BY id DESC",
            [today()],
        )
    }

    pub fn notes(&self) -> Result<Vec<Entry>> {
        self.select("kind = 'note' ORDER BY updated_at DESC, id DESC", ())
    }

    /// Każde słowo zapytania musi wystąpić w tytule albo treści.
    pub fn search(&self, query: &str) -> Result<Vec<Entry>> {
        let words: Vec<String> = fold(query).split_whitespace().map(String::from).collect();
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let all = self.select("1 ORDER BY updated_at DESC, id DESC", ())?;
        Ok(all
            .into_iter()
            .filter(|e| {
                let text = fold(&format!("{} {}", e.title, e.body));
                words.iter().all(|w| text.contains(w.as_str()))
            })
            .take(50)
            .collect())
    }

    pub fn counts(&self) -> Result<Counts> {
        self.conn()?
            .query_row(
                "SELECT
                    (SELECT count(*) FROM entries WHERE kind = 'task' AND done_at IS NULL AND due_date <= ?1),
                    (SELECT count(*) FROM entries WHERE kind = 'task' AND done_at IS NULL AND due_date > ?1),
                    (SELECT count(*) FROM entries WHERE kind = 'task' AND done_at IS NULL AND due_date IS NULL),
                    (SELECT count(*) FROM entries WHERE kind = 'note')",
                [today()],
                |r| {
                    Ok(Counts {
                        today: r.get(0)?,
                        upcoming: r.get(1)?,
                        undated: r.get(2)?,
                        notes: r.get(3)?,
                    })
                },
            )
            .map_err(sql)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Db {
        Db::init(Connection::open_in_memory().unwrap()).unwrap()
    }

    fn task(title: &str, due: Option<String>) -> Fields {
        Fields { title: title.into(), body: String::new(), due_date: due, due_time: None }
    }

    fn shifted(days: i64) -> String {
        (Local::now().date_naive() + chrono::Duration::days(days))
            .format("%Y-%m-%d")
            .to_string()
    }

    #[test]
    fn empty_task_is_rejected() {
        assert!(db().add("task", task("  ", None)).is_err());
    }

    #[test]
    fn today_shows_overdue_and_stream() {
        let db = db();
        let late = db.add("task", task("zaległe", Some(shifted(-2)))).unwrap();
        let now = db.add("task", task("na dziś", Some(today()))).unwrap();
        db.add("task", task("jutro", Some(shifted(1)))).unwrap();

        let day = db.day(&today()).unwrap();
        let ids: Vec<i64> = day.tasks.iter().map(|e| e.id).collect();
        assert_eq!(ids, vec![late.id, now.id]);
        assert_eq!(day.stream.len(), 3);

        // Na wczorajszej stronie zaległe z przedwczoraj się nie pojawia.
        assert!(db.day(&shifted(-1)).unwrap().tasks.is_empty());
    }

    #[test]
    fn done_today_stays_visible_until_tomorrow() {
        let db = db();
        let t = db.add("task", task("zaległe", Some(shifted(-1)))).unwrap();
        db.set_done(t.id, true).unwrap();
        assert_eq!(db.day(&today()).unwrap().tasks.len(), 1);
        assert_eq!(db.counts().unwrap().today, 0);
        db.set_done(t.id, false).unwrap();
        assert_eq!(db.counts().unwrap().today, 1);
    }

    #[test]
    fn search_ignores_case_and_polish_letters() {
        let db = db();
        db.add("note", Fields { body: "Konfiguracja VPN po aktualizacji".into(), ..task("Łączność", None) })
            .unwrap();
        assert_eq!(db.search("lacznosc vpn").unwrap().len(), 1);
        assert_eq!(db.search("vpn drukarka").unwrap().len(), 0);
    }

    #[test]
    fn counts_by_bucket() {
        let db = db();
        db.add("task", task("a", Some(today()))).unwrap();
        db.add("task", task("b", Some(shifted(3)))).unwrap();
        db.add("task", task("c", None)).unwrap();
        db.add("note", task("", None)).unwrap();
        let c = db.counts().unwrap();
        assert_eq!((c.today, c.upcoming, c.undated, c.notes), (1, 1, 1, 1));
    }
}
