//! Dane Zapisek: SQLite, kopie zapasowe i eksport. Bez zależności od Tauri,
//! żeby testy działały bez bibliotek okienkowych (`cargo test -p zapiski-core`).

pub mod backup;
mod db;
pub mod export;
mod maps;

pub use db::{now, today, Counts, Day, Db, Entry, Fields, Removed, Result};
pub use maps::{MapSummary, Node};
