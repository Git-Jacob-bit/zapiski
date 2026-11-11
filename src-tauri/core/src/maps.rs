//! Mapy myśli: drzewo węzłów. Korzeń (węzeł bez rodzica) jest tytułem mapy.
//! Węzeł może być zadaniem — wtedy wskazuje wpis w `entries` i pojawia się w Dzienniku.

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use crate::db::{now, sql, Db, Fields, Result};

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MapSummary {
    pub id: i64,
    pub title: String,
    pub nodes: i64,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub position: i64,
    pub text: String,
    pub entry_id: Option<i64>,
    pub done: bool,
    pub due_date: Option<String>,
}

fn touch(conn: &Connection, map_id: i64) -> Result<()> {
    conn.execute("UPDATE maps SET updated_at = ?2 WHERE id = ?1", params![map_id, now()])
        .map_err(sql)?;
    Ok(())
}

/// Mapa i rodzic węzła.
fn place(conn: &Connection, id: i64) -> Result<(i64, Option<i64>, i64)> {
    conn.query_row(
        "SELECT map_id, parent_id, position FROM map_nodes WHERE id = ?1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
    .map_err(sql)
}

/// Robi miejsce na pozycji `position` wśród dzieci `parent`.
fn open_gap(conn: &Connection, parent: i64, position: i64) -> Result<()> {
    conn.execute(
        "UPDATE map_nodes SET position = position + 1 WHERE parent_id = ?1 AND position >= ?2",
        params![parent, position],
    )
    .map_err(sql)?;
    Ok(())
}

/// Zamyka lukę po węźle, który zniknął z pozycji `position`.
fn close_gap(conn: &Connection, parent: i64, position: i64) -> Result<()> {
    conn.execute(
        "UPDATE map_nodes SET position = position - 1 WHERE parent_id = ?1 AND position > ?2",
        params![parent, position],
    )
    .map_err(sql)?;
    Ok(())
}

impl Db {
    pub fn maps(&self) -> Result<Vec<MapSummary>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT m.id, r.text, (SELECT count(*) FROM map_nodes WHERE map_id = m.id), m.updated_at
                 FROM maps m JOIN map_nodes r ON r.map_id = m.id AND r.parent_id IS NULL
                 ORDER BY m.updated_at DESC, m.id DESC",
            )
            .map_err(sql)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(MapSummary { id: r.get(0)?, title: r.get(1)?, nodes: r.get(2)?, updated_at: r.get(3)? })
            })
            .map_err(sql)?;
        rows.collect::<rusqlite::Result<_>>().map_err(sql)
    }

    /// Tworzy mapę z samym korzeniem. Zwraca id mapy.
    pub fn map_create(&self, title: &str) -> Result<i64> {
        let conn = self.conn()?;
        let ts = now();
        conn.execute("INSERT INTO maps (created_at, updated_at) VALUES (?1, ?1)", [&ts])
            .map_err(sql)?;
        let id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO map_nodes (map_id, parent_id, position, text) VALUES (?1, NULL, 0, ?2)",
            params![id, title.trim()],
        )
        .map_err(sql)?;
        Ok(id)
    }

    pub fn map_delete(&self, id: i64) -> Result<()> {
        self.conn()?.execute("DELETE FROM maps WHERE id = ?1", [id]).map_err(sql)?;
        Ok(())
    }

    /// Wszystkie węzły mapy, posortowane po rodzicu i pozycji.
    pub fn map_nodes(&self, map_id: i64) -> Result<Vec<Node>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT n.id, n.parent_id, n.position, coalesce(e.title, n.text), n.entry_id,
                        e.done_at IS NOT NULL, e.due_date
                 FROM map_nodes n LEFT JOIN entries e ON e.id = n.entry_id
                 WHERE n.map_id = ?1
                 ORDER BY n.parent_id IS NOT NULL, n.parent_id, n.position",
            )
            .map_err(sql)?;
        let rows = stmt
            .query_map([map_id], |r| {
                Ok(Node {
                    id: r.get(0)?,
                    parent_id: r.get(1)?,
                    position: r.get(2)?,
                    text: r.get(3)?,
                    entry_id: r.get(4)?,
                    done: r.get(5)?,
                    due_date: r.get(6)?,
                })
            })
            .map_err(sql)?;
        rows.collect::<rusqlite::Result<_>>().map_err(sql)
    }

    /// Nowy węzeł jako dziecko `parent_id` na pozycji `position`. Zwraca id węzła.
    pub fn node_add(&self, parent_id: i64, position: i64, text: &str) -> Result<i64> {
        let conn = self.conn()?;
        let (map_id, _, _) = place(&conn, parent_id)?;
        open_gap(&conn, parent_id, position)?;
        conn.execute(
            "INSERT INTO map_nodes (map_id, parent_id, position, text) VALUES (?1, ?2, ?3, ?4)",
            params![map_id, parent_id, position, text],
        )
        .map_err(sql)?;
        let id = conn.last_insert_rowid();
        touch(&conn, map_id)?;
        Ok(id)
    }

    pub fn node_set_text(&self, id: i64, text: &str) -> Result<()> {
        let conn = self.conn()?;
        let (map_id, _, _) = place(&conn, id)?;
        conn.execute("UPDATE map_nodes SET text = ?2 WHERE id = ?1", params![id, text])
            .map_err(sql)?;
        let entry: Option<i64> = conn
            .query_row("SELECT entry_id FROM map_nodes WHERE id = ?1", [id], |r| r.get(0))
            .map_err(sql)?;
        // Pusty tekst nie czyści tytułu zadania — zadanie musi mieć treść.
        if let Some(entry) = entry.filter(|_| !text.trim().is_empty()) {
            conn.execute(
                "UPDATE entries SET title = ?2, updated_at = ?3 WHERE id = ?1",
                params![entry, text.trim(), now()],
            )
            .map_err(sql)?;
        }
        touch(&conn, map_id)
    }

    /// Przenosi węzeł (z poddrzewem) pod `parent_id` na pozycję `position`.
    pub fn node_move(&self, id: i64, parent_id: i64, position: i64) -> Result<()> {
        let conn = self.conn()?;
        let (map_id, old_parent, old_position) = place(&conn, id)?;
        let Some(old_parent) = old_parent else {
            return Err("Korzenia mapy nie da się przenieść".into());
        };
        // Węzła nie można wstawić do jego własnego poddrzewa.
        let cycle: Option<i64> = conn
            .query_row(
                "WITH RECURSIVE sub(id) AS (
                     SELECT ?1 UNION ALL SELECT n.id FROM map_nodes n JOIN sub ON n.parent_id = sub.id
                 ) SELECT id FROM sub WHERE id = ?2",
                params![id, parent_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(sql)?;
        if cycle.is_some() {
            return Err("Węzła nie można przenieść do jego własnej gałęzi".into());
        }
        close_gap(&conn, old_parent, old_position)?;
        open_gap(&conn, parent_id, position)?;
        conn.execute(
            "UPDATE map_nodes SET parent_id = ?2, position = ?3 WHERE id = ?1",
            params![id, parent_id, position],
        )
        .map_err(sql)?;
        touch(&conn, map_id)
    }

    /// Usuwa węzeł z całą gałęzią. Zadania z tej gałęzi zostają w Dzienniku.
    pub fn node_delete(&self, id: i64) -> Result<()> {
        let conn = self.conn()?;
        let (map_id, parent, position) = place(&conn, id)?;
        let Some(parent) = parent else {
            return Err("Korzeń usuwa się razem z mapą".into());
        };
        conn.execute("DELETE FROM map_nodes WHERE id = ?1", [id]).map_err(sql)?;
        close_gap(&conn, parent, position)?;
        touch(&conn, map_id)
    }

    /// Zamienia węzeł w zadanie (z terminem albo bez) albo z powrotem w zwykły węzeł.
    pub fn node_set_task(&self, id: i64, task: Option<Fields>) -> Result<()> {
        let conn = self.conn()?;
        let (map_id, _, _) = place(&conn, id)?;
        let current: Option<i64> = conn
            .query_row("SELECT entry_id FROM map_nodes WHERE id = ?1", [id], |r| r.get(0))
            .map_err(sql)?;
        match (task, current) {
            (Some(f), None) => {
                let e = Db::insert(&conn, "task", &f)?;
                conn.execute(
                    "UPDATE map_nodes SET entry_id = ?2, text = ?3 WHERE id = ?1",
                    params![id, e.id, e.title],
                )
                .map_err(sql)?;
            }
            (None, Some(entry)) => {
                conn.execute("DELETE FROM entries WHERE id = ?1", [entry]).map_err(sql)?;
            }
            _ => {}
        }
        touch(&conn, map_id)
    }
}

#[cfg(test)]
mod tests {
    use crate::db::tests::task;
    use crate::db::Db;

    fn tree(db: &Db, map: i64) -> Vec<(Option<i64>, i64, String)> {
        db.map_nodes(map).unwrap().into_iter().map(|n| (n.parent_id, n.position, n.text)).collect()
    }

    fn root(db: &Db, map: i64) -> i64 {
        db.map_nodes(map).unwrap()[0].id
    }

    #[test]
    fn build_reorder_and_delete() {
        let db = Db::memory();
        let map = db.map_create("Migracja").unwrap();
        let r = root(&db, map);
        let a = db.node_add(r, 0, "a").unwrap();
        let c = db.node_add(r, 1, "c").unwrap();
        db.node_add(r, 1, "b").unwrap();
        let a1 = db.node_add(a, 0, "a1").unwrap();
        assert_eq!(
            tree(&db, map),
            vec![
                (None, 0, "Migracja".into()),
                (Some(r), 0, "a".into()),
                (Some(r), 1, "b".into()),
                (Some(r), 2, "c".into()),
                (Some(a), 0, "a1".into()),
            ]
        );

        // Wcięcie „c” pod „a” (Tab) i usunięcie „a” z gałęzią.
        db.node_move(c, a, 1).unwrap();
        assert!(db.node_move(a, a1, 0).is_err(), "cykl");
        db.node_delete(a).unwrap();
        assert_eq!(tree(&db, map), vec![(None, 0, "Migracja".into()), (Some(r), 0, "b".into())]);
        let _ = a1;

        assert_eq!(db.maps().unwrap()[0].title, "Migracja");
        assert!(db.node_delete(r).is_err());
        db.map_delete(map).unwrap();
        assert!(db.maps().unwrap().is_empty());
    }

    #[test]
    fn node_as_task_shows_in_journal() {
        let db = Db::memory();
        let map = db.map_create("Plan").unwrap();
        let n = db.node_add(root(&db, map), 0, "test").unwrap();
        db.node_set_task(n, Some(task("Test na kopii", None))).unwrap();

        let entry = db.undated().unwrap().pop().unwrap();
        assert_eq!(entry.title, "Test na kopii");

        // Odhaczenie i zmiana treści w Dzienniku widać na mapie, i odwrotnie.
        db.set_done(entry.id, true).unwrap();
        let mut f = task("Test na kopii bazy", None);
        f.body = entry.body.clone();
        db.update(entry.id, f).unwrap();
        let node = db.map_nodes(map).unwrap().pop().unwrap();
        assert!(node.done);
        assert_eq!(node.text, "Test na kopii bazy");
        db.node_set_text(n, "Inny tekst").unwrap();
        assert_eq!(db.all().unwrap()[0].title, "Inny tekst");
        db.node_set_text(n, "  ").unwrap();
        assert_eq!(db.all().unwrap()[0].title, "Inny tekst", "pusty tekst nie zeruje zadania");

        // Usunięcie zadania w Dzienniku i cofnięcie przywraca powiązanie z węzłem.
        let removed = db.delete(entry.id).unwrap();
        assert_eq!(removed.nodes, vec![n]);
        assert_eq!(db.map_nodes(map).unwrap().pop().unwrap().entry_id, None);
        db.restore(removed).unwrap();
        assert_eq!(db.map_nodes(map).unwrap().pop().unwrap().entry_id, Some(entry.id));

        // Cofnięcie zadania usuwa je z Dziennika, węzeł zostaje.
        db.node_set_task(n, None).unwrap();
        assert!(db.all().unwrap().is_empty());
        assert_eq!(db.map_nodes(map).unwrap().len(), 2);
    }
}
