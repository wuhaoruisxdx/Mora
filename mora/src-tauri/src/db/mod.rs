pub mod models;
pub mod repository;

use crate::errors::MoraError;
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use std::path::Path;

pub struct Database {
    pool: Pool<SqliteConnectionManager>,
}

impl Database {
    pub fn init(app_data_dir: &Path) -> Result<Self, MoraError> {
        std::fs::create_dir_all(app_data_dir)?;
        let db_path = app_data_dir.join("mora.db");
        let manager = SqliteConnectionManager::file(&db_path);
        let pool = Pool::builder()
            .max_size(8)
            .build(manager)?;

        // Enable WAL and foreign keys on a fresh connection
        {
            let conn = pool.get()?;
            conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        }

        let db = Database { pool };
        db.run_migrations()?;
        Ok(db)
    }

    pub fn conn(&self) -> Result<r2d2::PooledConnection<SqliteConnectionManager>, MoraError> {
        Ok(self.pool.get()?)
    }

    fn run_migrations(&self) -> Result<(), MoraError> {
        let conn = self.conn()?;

        // Check if the app_settings table already exists
        let has_settings = conn.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type='table' AND name='app_settings'",
            [],
            |row| row.get::<_, i64>(0),
        )? > 0;

        let current_version: i64 = if has_settings {
            conn.query_row(
                "SELECT COALESCE((SELECT value FROM app_settings WHERE key = 'db_version'), '0')",
                [],
                |row| {
                    let val: String = row.get(0)?;
                    Ok(val.trim_matches('"').parse::<i64>().unwrap_or(0))
                },
            )?
        } else {
            0
        };

        if current_version < 1 {
            let migration_sql = include_str!("migrations/001_init.sql");
            conn.execute_batch(migration_sql)?;
        }

        if current_version < 2 {
            let migration_sql = include_str!("migrations/002_projects.sql");
            conn.execute_batch(migration_sql)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_database_init() {
        let tmp = TempDir::new().unwrap();
        let db = Database::init(tmp.path()).unwrap();
        let conn = db.conn().unwrap();

        // Check that the tables exist
        let table_count: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN
                 ('folders','files','favorites','recent_folders','storage_configs','sync_records','app_settings','projects')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(table_count, 8);
    }

    #[test]
    fn test_migration_idempotent() {
        let tmp = TempDir::new().unwrap();
        let _db1 = Database::init(tmp.path()).unwrap();
        // Re-init should not fail
        let db2 = Database::init(tmp.path()).unwrap();
        let conn = db2.conn().unwrap();
        let version: String = conn
            .query_row("SELECT value FROM app_settings WHERE key = 'db_version'", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, "2");
    }

    #[test]
    fn test_wal_mode() {
        let tmp = TempDir::new().unwrap();
        let db = Database::init(tmp.path()).unwrap();
        let conn = db.conn().unwrap();
        let mode: String = conn
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .unwrap();
        assert_eq!(mode.to_lowercase(), "wal");
    }

    #[test]
    fn test_connection_pool() {
        let tmp = TempDir::new().unwrap();
        let db = Database::init(tmp.path()).unwrap();
        // Get multiple connections simultaneously
        let c1 = db.conn().unwrap();
        let c2 = db.conn().unwrap();
        // Both should work
        let v1: i64 = c1.query_row("SELECT 1", [], |row| row.get(0)).unwrap();
        let v2: i64 = c2.query_row("SELECT 2", [], |row| row.get(0)).unwrap();
        assert_eq!(v1, 1);
        assert_eq!(v2, 2);
    }
}
