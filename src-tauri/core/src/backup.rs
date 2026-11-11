//! Codzienna kopia bazy: `zapiski-RRRR-MM-DD.db` w osobnym katalogu, najwyżej `keep` sztuk.

use std::fs;
use std::path::{Path, PathBuf};

use crate::db::{sql, today, Db, Result};

const PREFIX: &str = "zapiski-";

/// Robi dzisiejszą kopię, jeśli jeszcze jej nie ma. Zwraca ścieżkę nowej kopii.
pub fn daily(db: &Db, dir: &Path, keep: usize) -> Result<Option<PathBuf>> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{PREFIX}{}.db", today()));
    if path.exists() {
        return Ok(None);
    }
    // VACUUM INTO daje spójną kopię także przy otwartej bazie w trybie WAL.
    let quoted = path.to_string_lossy().replace('\'', "''");
    db.conn()?
        .execute_batch(&format!("VACUUM INTO '{quoted}'"))
        .map_err(sql)?;

    let mut old = list(dir)?;
    while old.len() > keep {
        let _ = fs::remove_file(old.remove(0));
    }
    Ok(Some(path))
}

/// Kopie od najstarszej.
pub fn list(dir: &Path) -> Result<Vec<PathBuf>> {
    let Ok(read) = fs::read_dir(dir) else {
        return Ok(Vec::new());
    };
    let mut files: Vec<PathBuf> = read
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(PREFIX) && n.ends_with(".db"))
        })
        .collect();
    files.sort();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::tests::task;

    #[test]
    fn makes_one_copy_per_day_and_prunes() {
        let dir = std::env::temp_dir().join(format!("zapiski-backup-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for d in ["2020-01-01", "2020-01-02", "2020-01-03"] {
            fs::write(dir.join(format!("{PREFIX}{d}.db")), "").unwrap();
        }

        let db = Db::open(&dir.join("baza.sqlite")).unwrap();
        db.add("task", task("x", None)).unwrap();
        let copy = daily(&db, &dir, 2).unwrap().expect("pierwsza kopia dziś");
        assert!(daily(&db, &dir, 2).unwrap().is_none(), "druga tego samego dnia");

        let names: Vec<_> = list(&dir).unwrap();
        assert_eq!(names.len(), 2);
        assert_eq!(names.last().unwrap(), &copy);
        assert_eq!(Db::open(&copy).unwrap().all().unwrap().len(), 1);
        drop(db); // Windows nie usunie katalogu z otwartą bazą
        fs::remove_dir_all(&dir).unwrap();
    }
}
