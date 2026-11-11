//! Wpisy (zadania i notatki), ustawienia i schemat bazy.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use chrono::Local;
use rusqlite::{params, Connection, OptionalExtension, Params, Row};
use serde::{Deserialize, Serialize};

pub type Result<T> = std::result::Result<T, String>;

/// Kolejne wersje schematu. Indeks + 1 trafia do `PRAGMA user_version`.
/// Wolno tylko dopisywać na końcu — baza użytkownika mogła już przejść starsze kroki.
const MIGRATIONS: &[&str] = &[
    // 1: wpisy (v0.1)
    "CREATE TABLE IF NOT EXISTS entries (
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
     CREATE INDEX IF NOT EXISTS entries_created ON entries (created_at);",
    // 2: mapy myśli i ustawienia (v0.3)
    "CREATE TABLE maps (
         id         INTEGER PRIMARY KEY,
         created_at TEXT NOT NULL,
         updated_at TEXT NOT NULL
     );
     CREATE TABLE map_nodes (
         id        INTEGER PRIMARY KEY,
         map_id    INTEGER NOT NULL REFERENCES maps (id) ON DELETE CASCADE,
         parent_id INTEGER REFERENCES map_nodes (id) ON DELETE CASCADE,
         position  INTEGER NOT NULL, -- kolejność wśród rodzeństwa, od 0
         text      TEXT NOT NULL DEFAULT '',
         entry_id  INTEGER REFERENCES entries (id) ON DELETE SET NULL
     );
     CREATE INDEX map_nodes_map ON map_nodes (map_id);
     CREATE TABLE settings (
         key   TEXT PRIMARY KEY,
         value TEXT NOT NULL
     );",
];

pub(crate) const COLS: &str = "id, kind, title, body, due_date, due_time, done_at, created_at, updated_at";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fields {
    pub title: String,
    pub body: String,
    pub due_date: Option<String>,
    pub due_time: Option<String>,
}

/// Usunięty wpis i węzły map, które na niego wskazywały.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Removed {
    pub entry: Entry,
    pub nodes: Vec<i64>,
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
    pub maps: i64,
}

pub(crate) fn entry(r: &Row) -> rusqlite::Result<Entry> {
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

pub(crate) fn sql(e: rusqlite::Error) -> String {
    e.to_string()
}

pub fn now() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

/// Małe litery bez polskich znaków, żeby „zolw” znajdowało „Żółw”.
pub(crate) fn fold(s: &str) -> String {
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
        let conn = Connection::open(path).map_err(sql)?;
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))
            .map_err(sql)?;
        Self::init(conn)
    }

    #[cfg(test)]
    pub(crate) fn memory() -> Self {
        Self::init(Connection::open_in_memory().unwrap()).unwrap()
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.pragma_update(None, "foreign_keys", true).map_err(sql)?;
        let version: usize = conn
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .map_err(sql)?;
        for (i, step) in MIGRATIONS.iter().enumerate().skip(version) {
            conn.execute_batch(&format!("BEGIN; {step} PRAGMA user_version = {}; COMMIT;", i + 1))
                .map_err(|e| format!("Migracja bazy {}: {e}", i + 1))?;
        }
        Ok(Self(Mutex::new(conn)))
    }

    pub(crate) fn conn(&self) -> Result<MutexGuard<'_, Connection>> {
        self.0.lock().map_err(|e| e.to_string())
    }

    pub(crate) fn select(&self, filter: &str, params: impl Params) -> Result<Vec<Entry>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(&format!("SELECT {COLS} FROM entries WHERE {filter}"))
            .map_err(sql)?;
        let rows = stmt.query_map(params, entry).map_err(sql)?;
        rows.collect::<rusqlite::Result<_>>().map_err(sql)
    }

    pub(crate) fn get(conn: &Connection, id: i64) -> Result<Entry> {
        conn.query_row(&format!("SELECT {COLS} FROM entries WHERE id = ?1"), [id], entry)
            .map_err(sql)
    }

    pub(crate) fn insert(conn: &Connection, kind: &str, f: &Fields) -> Result<Entry> {
        if kind != "task" && kind != "note" {
            return Err(format!("Nieznany typ wpisu: {kind}"));
        }
        let title = f.title.trim();
        if kind == "task" && title.is_empty() {
            return Err("Zadanie musi mieć treść".into());
        }
        let ts = now();
        conn.execute(
            "INSERT INTO entries (kind, title, body, due_date, due_time, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            params![kind, title, f.body, f.due_date, f.due_time, ts],
        )
        .map_err(sql)?;
        Self::get(conn, conn.last_insert_rowid())
    }

    pub fn add(&self, kind: &str, f: Fields) -> Result<Entry> {
        let conn = self.conn()?;
        Self::insert(&conn, kind, &f)
    }

    pub fn update(&self, id: i64, f: Fields) -> Result<Entry> {
        let conn = self.conn()?;
        conn.execute(
            "UPDATE entries SET title = ?2, body = ?3, due_date = ?4, due_time = ?5, updated_at = ?6
             WHERE id = ?1",
            params![id, f.title.trim(), f.body, f.due_date, f.due_time, now()],
        )
        .map_err(sql)?;
        // Węzeł mapy powiązany z zadaniem pokazuje ten sam tekst.
        conn.execute(
            "UPDATE map_nodes SET text = ?2 WHERE entry_id = ?1",
            params![id, f.title.trim()],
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

    /// Usuwa wpis. Zwraca wszystko, czego trzeba do przywrócenia (`restore`).
    pub fn delete(&self, id: i64) -> Result<Removed> {
        let conn = self.conn()?;
        let entry = Self::get(&conn, id)?;
        let mut stmt = conn.prepare("SELECT id FROM map_nodes WHERE entry_id = ?1").map_err(sql)?;
        let nodes = stmt
            .query_map([id], |r| r.get(0))
            .map_err(sql)?
            .collect::<rusqlite::Result<_>>()
            .map_err(sql)?;
        conn.execute("DELETE FROM entries WHERE id = ?1", [id]).map_err(sql)?;
        Ok(Removed { entry, nodes })
    }

    /// Przywraca usunięty wpis razem z powiązaniem z węzłami map.
    /// Jeśli jego id zajął w międzyczasie nowy wpis, dostaje nowe id.
    pub fn restore(&self, r: Removed) -> Result<Entry> {
        let conn = self.conn()?;
        let e = &r.entry;
        let taken: bool = conn
            .query_row("SELECT count(*) > 0 FROM entries WHERE id = ?1", [e.id], |row| row.get(0))
            .map_err(sql)?;
        let id = if taken { None } else { Some(e.id) };
        conn.execute(
            &format!("INSERT INTO entries ({COLS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)"),
            params![
                id, e.kind, e.title, e.body, e.due_date, e.due_time, e.done_at, e.created_at,
                e.updated_at
            ],
        )
        .map_err(sql)?;
        let id = conn.last_insert_rowid();
        for node in &r.nodes {
            conn.execute(
                "UPDATE map_nodes SET entry_id = ?2 WHERE id = ?1 AND entry_id IS NULL",
                params![node, id],
            )
            .map_err(sql)?;
        }
        Self::get(&conn, id)
    }

    /// Zapisuje zaległe strony WAL do pliku bazy — przed wyjściem z aplikacji,
    /// żeby obok `zapiski.db` nie zostawały pliki `-wal`/`-shm`.
    pub fn checkpoint(&self) -> Result<()> {
        self.conn()?
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
            .map_err(sql)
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

    /// Wszystkie wpisy — do eksportu.
    pub fn all(&self) -> Result<Vec<Entry>> {
        self.select("1 ORDER BY created_at, id", ())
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

    /// Niezrobione zadania z terminem i godziną w przedziale (`after`, `until`],
    /// oba jako „RRRR-MM-DD GG:MM”. Przedział może przechodzić przez północ.
    pub fn due_between(&self, after: &str, until: &str) -> Result<Vec<Entry>> {
        self.select(
            "kind = 'task' AND done_at IS NULL AND due_time IS NOT NULL
             AND due_date || ' ' || due_time > ?1 AND due_date || ' ' || due_time <= ?2
             ORDER BY due_date, due_time, id",
            params![after, until],
        )
    }

    pub fn counts(&self) -> Result<Counts> {
        self.conn()?
            .query_row(
                "SELECT
                    (SELECT count(*) FROM entries WHERE kind = 'task' AND done_at IS NULL AND due_date <= ?1),
                    (SELECT count(*) FROM entries WHERE kind = 'task' AND done_at IS NULL AND due_date > ?1),
                    (SELECT count(*) FROM entries WHERE kind = 'task' AND done_at IS NULL AND due_date IS NULL),
                    (SELECT count(*) FROM entries WHERE kind = 'note'),
                    (SELECT count(*) FROM maps)",
                [today()],
                |r| {
                    Ok(Counts {
                        today: r.get(0)?,
                        upcoming: r.get(1)?,
                        undated: r.get(2)?,
                        notes: r.get(3)?,
                        maps: r.get(4)?,
                    })
                },
            )
            .map_err(sql)
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        self.conn()?
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0))
            .optional()
            .map_err(sql)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn()?
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT (key) DO UPDATE SET value = excluded.value",
                [key, value],
            )
            .map_err(sql)?;
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn task(title: &str, due: Option<String>) -> Fields {
        Fields { title: title.into(), body: String::new(), due_date: due, due_time: None }
    }

    pub fn shifted(days: i64) -> String {
        (Local::now().date_naive() + chrono::Duration::days(days))
            .format("%Y-%m-%d")
            .to_string()
    }

    #[test]
    fn migrates_v1_database() {
        // Baza z v0.1: tabela entries bez user_version.
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(MIGRATIONS[0]).unwrap();
        conn.execute(
            "INSERT INTO entries (kind, title, created_at, updated_at) VALUES ('note', 'stara', 'x', 'x')",
            [],
        )
        .unwrap();
        let db = Db::init(conn).unwrap();
        assert_eq!(db.notes().unwrap().len(), 1);
        assert_eq!(db.counts().unwrap().maps, 0);
    }

    #[test]
    fn empty_task_is_rejected() {
        assert!(Db::memory().add("task", task("  ", None)).is_err());
    }

    #[test]
    fn today_shows_overdue_and_stream() {
        let db = Db::memory();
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
        let db = Db::memory();
        let t = db.add("task", task("zaległe", Some(shifted(-1)))).unwrap();
        db.set_done(t.id, true).unwrap();
        assert_eq!(db.day(&today()).unwrap().tasks.len(), 1);
        assert_eq!(db.counts().unwrap().today, 0);
        db.set_done(t.id, false).unwrap();
        assert_eq!(db.counts().unwrap().today, 1);
    }

    #[test]
    fn delete_and_restore_keeps_everything() {
        let db = Db::memory();
        let t = db.add("task", task("x", Some(today()))).unwrap();
        let t = db.set_done(t.id, true).unwrap();
        let removed = db.delete(t.id).unwrap();
        assert!(db.all().unwrap().is_empty());
        assert_eq!(db.restore(removed).unwrap(), t);
    }

    #[test]
    fn restore_when_id_was_reused() {
        let db = Db::memory();
        let old = db.add("task", task("stary", None)).unwrap();
        let removed = db.delete(old.id).unwrap();
        let new = db.add("task", task("nowy", None)).unwrap();
        assert_eq!(new.id, old.id, "SQLite użył ponownie tego samego id");
        let back = db.restore(removed).unwrap();
        assert_ne!(back.id, new.id);
        assert_eq!(back.title, "stary");
        assert_eq!(db.all().unwrap().len(), 2);
    }

    #[test]
    fn search_ignores_case_and_polish_letters() {
        let db = Db::memory();
        db.add("note", Fields { body: "Konfiguracja VPN po aktualizacji".into(), ..task("Łączność", None) })
            .unwrap();
        assert_eq!(db.search("lacznosc vpn").unwrap().len(), 1);
        assert_eq!(db.search("vpn drukarka").unwrap().len(), 0);
    }

    #[test]
    fn due_between_for_reminders() {
        let db = Db::memory();
        let at = |date: &str, time: &str| Fields { due_time: Some(time.into()), ..task("t", Some(date.into())) };
        db.add("task", at("2030-01-01", "09:00")).unwrap();
        let ten = db.add("task", at("2030-01-01", "10:00")).unwrap();
        let done = db.add("task", at("2030-01-01", "10:00")).unwrap();
        db.set_done(done.id, true).unwrap();
        db.add("task", task("bez godziny", Some("2030-01-01".into()))).unwrap();
        let found = db.due_between("2030-01-01 09:00", "2030-01-01 10:00").unwrap();
        assert_eq!(found.iter().map(|e| e.id).collect::<Vec<_>>(), vec![ten.id]);

        // Przez północ (np. komputer uśpiony wieczorem, wybudzony po północy).
        let late = db.add("task", at("2030-01-01", "23:30")).unwrap();
        let early = db.add("task", at("2030-01-02", "00:10")).unwrap();
        let found = db.due_between("2030-01-01 23:00", "2030-01-02 00:15").unwrap();
        assert_eq!(found.iter().map(|e| e.id).collect::<Vec<_>>(), vec![late.id, early.id]);
    }

    #[test]
    fn settings_roundtrip() {
        let db = Db::memory();
        assert_eq!(db.setting("x").unwrap(), None);
        db.set_setting("x", "1").unwrap();
        db.set_setting("x", "2").unwrap();
        assert_eq!(db.setting("x").unwrap().as_deref(), Some("2"));
    }

    #[test]
    fn counts_by_bucket() {
        let db = Db::memory();
        db.add("task", task("a", Some(today()))).unwrap();
        db.add("task", task("b", Some(shifted(3)))).unwrap();
        db.add("task", task("c", None)).unwrap();
        db.add("note", task("", None)).unwrap();
        let c = db.counts().unwrap();
        assert_eq!((c.today, c.upcoming, c.undated, c.notes), (1, 1, 1, 1));
    }
}
