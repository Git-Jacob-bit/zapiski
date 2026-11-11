//! Eksport wszystkiego do zwykłych plików Markdown — dane nie są uwięzione w aplikacji.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::db::{today, Db, Entry, Result};
use crate::maps::Node;

fn io(e: std::io::Error) -> String {
    e.to_string()
}

/// Nazwa pliku bez znaków zakazanych w Windows, unikalna w obrębie `taken`.
fn file_name(title: &str, taken: &mut HashSet<String>) -> String {
    let clean: String = title
        .chars()
        .map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c })
        .take(80)
        .collect();
    let base = match clean.trim().trim_end_matches('.') {
        "" => "Bez tytułu".to_string(),
        s => s.to_string(),
    };
    // Nazwy zarezerwowane w Windows (CON, NUL, COM1…) — plik o takiej nazwie się nie zapisze.
    let stem = base.split('.').next().unwrap_or("").to_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.len() == 4
            && stem.as_bytes()[3].is_ascii_digit());
    let base = if reserved { format!("{base}_") } else { base };
    let mut name = base.clone();
    let mut n = 2;
    while !taken.insert(name.to_lowercase()) {
        name = format!("{base} ({n})");
        n += 1;
    }
    format!("{name}.md")
}

fn task_line(e: &Entry) -> String {
    let mark = if e.done_at.is_some() { "x" } else { " " };
    let when = [e.due_date.as_deref(), e.due_time.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    let mut line = format!("- [{mark}] {}", e.title);
    if !when.is_empty() {
        line += &format!(" — {when}");
    }
    for l in e.body.lines() {
        line += &format!("\n  {l}");
    }
    line
}

fn tasks_md(entries: &[Entry]) -> String {
    let tasks: Vec<&Entry> = entries.iter().filter(|e| e.kind == "task").collect();
    let mut open: Vec<&&Entry> = tasks.iter().filter(|e| e.done_at.is_none() && e.due_date.is_some()).collect();
    open.sort_by_key(|e| (e.due_date.clone(), e.due_time.clone()));
    let section = |title: &str, list: Vec<&&Entry>| {
        let lines: Vec<String> = list.iter().map(|e| task_line(e)).collect();
        format!("## {title}\n\n{}\n", if lines.is_empty() { "_brak_".into() } else { lines.join("\n") })
    };
    [
        "# Zadania\n".to_string(),
        section("Do zrobienia", open),
        section(
            "Bez terminu",
            tasks.iter().filter(|e| e.done_at.is_none() && e.due_date.is_none()).collect(),
        ),
        section("Zrobione", tasks.iter().filter(|e| e.done_at.is_some()).collect()),
    ]
    .join("\n")
}

fn map_md(nodes: &[Node]) -> String {
    let mut children: HashMap<Option<i64>, Vec<&Node>> = HashMap::new();
    for n in nodes {
        children.entry(n.parent_id).or_default().push(n);
    }
    fn walk(out: &mut String, children: &HashMap<Option<i64>, Vec<&Node>>, parent: i64, depth: usize) {
        for n in children.get(&Some(parent)).into_iter().flatten() {
            let mark = match (n.entry_id, n.done) {
                (Some(_), true) => "[x] ",
                (Some(_), false) => "[ ] ",
                _ => "",
            };
            out.push_str(&format!("{}- {mark}{}\n", "  ".repeat(depth), n.text));
            walk(out, children, n.id, depth + 1);
        }
    }
    let root = children[&None][0];
    let mut out = format!("# {}\n\n", root.text);
    walk(&mut out, &children, root.id, 0);
    out
}

/// Zapisuje wszystko do nowego katalogu wewnątrz `parent`. Zwraca ścieżkę tego katalogu.
pub fn markdown(db: &Db, parent: &Path) -> Result<PathBuf> {
    let mut dir = parent.join(format!("Zapiski {}", today()));
    let mut n = 2;
    while dir.exists() {
        dir = parent.join(format!("Zapiski {} ({n})", today()));
        n += 1;
    }
    fs::create_dir_all(dir.join("Notatki")).map_err(io)?;
    fs::create_dir_all(dir.join("Mapy")).map_err(io)?;

    let entries = db.all()?;
    fs::write(dir.join("Zadania.md"), tasks_md(&entries)).map_err(io)?;

    let mut taken = HashSet::new();
    for note in entries.iter().filter(|e| e.kind == "note") {
        if note.title.trim().is_empty() && note.body.trim().is_empty() {
            continue;
        }
        let text = format!("# {}\n\n_Utworzona {}_\n\n{}\n", note.title, note.created_at, note.body);
        fs::write(dir.join("Notatki").join(file_name(&note.title, &mut taken)), text).map_err(io)?;
    }

    let mut taken = HashSet::new();
    for map in db.maps()? {
        let nodes = db.map_nodes(map.id)?;
        fs::write(dir.join("Mapy").join(file_name(&map.title, &mut taken)), map_md(&nodes)).map_err(io)?;
    }
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::tests::task;
    use crate::db::Fields;

    #[test]
    fn safe_unique_file_names() {
        let mut taken = HashSet::new();
        assert_eq!(file_name("Plan: Q1/Q2?", &mut taken), "Plan_ Q1_Q2_.md");
        assert_eq!(file_name("plan: q1/q2?", &mut taken), "plan_ q1_q2_ (2).md");
        assert_eq!(file_name("  ", &mut taken), "Bez tytułu.md");
        assert_eq!(file_name("Con", &mut taken), "Con_.md");
        assert_eq!(file_name("com1.txt", &mut taken), "com1.txt_.md");
        assert_eq!(file_name("Comment", &mut taken), "Comment.md");
    }

    #[test]
    fn writes_tasks_notes_and_maps() {
        let db = Db::memory();
        db.add("task", task("Raport", Some("2030-01-02".into()))).unwrap();
        let done = db.add("task", task("Mail", None)).unwrap();
        db.set_done(done.id, true).unwrap();
        db.add("note", Fields { body: "Treść\n```\nkod\n```".into(), ..task("VPN", None) }).unwrap();
        let map = db.map_create("Migracja").unwrap();
        let root = db.map_nodes(map).unwrap()[0].id;
        let a = db.node_add(root, 0, "Backup").unwrap();
        let b = db.node_add(a, 0, "Test").unwrap();
        db.node_set_task(b, Some(task("Test", None))).unwrap();

        let parent = std::env::temp_dir().join(format!("zapiski-export-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&parent);
        let dir = markdown(&db, &parent).unwrap();

        let tasks = fs::read_to_string(dir.join("Zadania.md")).unwrap();
        assert!(tasks.contains("- [ ] Raport — 2030-01-02"));
        assert!(tasks.contains("- [x] Mail"));
        assert!(fs::read_to_string(dir.join("Notatki/VPN.md")).unwrap().contains("kod"));
        assert_eq!(
            fs::read_to_string(dir.join("Mapy/Migracja.md")).unwrap(),
            "# Migracja\n\n- Backup\n  - [ ] Test\n"
        );
        assert_ne!(markdown(&db, &parent).unwrap(), dir, "drugi eksport w nowym katalogu");
        fs::remove_dir_all(&parent).unwrap();
    }
}
