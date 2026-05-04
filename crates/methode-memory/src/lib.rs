//! methode-memory — SQLite persistence layer with FTS5 full-text search.

pub mod store;
pub mod migrations;
pub mod seed;

pub use store::MemoryStore;
