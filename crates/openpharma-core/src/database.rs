use rusqlite::{Connection, TransactionBehavior};
use thiserror::Error;

const MIGRATIONS: &[(i64, &str)] = &[
    (1, include_str!("../migrations/0001_initial.sql")),
    (
        2,
        include_str!("../migrations/0002_chembl_import_fields.sql"),
    ),
    (3, include_str!("../migrations/0003_source_record_key.sql")),
    (
        4,
        include_str!("../migrations/0004_source_annotations_and_observation_links.sql"),
    ),
    (5, include_str!("../migrations/0005_search_index.sql")),
    (
        6,
        include_str!("../migrations/0006_structures_and_graph.sql"),
    ),
    (
        7,
        include_str!("../migrations/0007_binding_site_contacts.sql"),
    ),
    (8, include_str!("../migrations/0008_pharmacokinetics.sql")),
    (9, include_str!("../migrations/0009_drug_interactions.sql")),
    (
        10,
        include_str!("../migrations/0010_signaling_pathways.sql"),
    ),
    (
        11,
        include_str!("../migrations/0011_literature_metadata.sql"),
    ),
];
const CURRENT_SCHEMA_VERSION: i64 = 11;

pub const fn current_schema_version() -> i64 {
    CURRENT_SCHEMA_VERSION
}

#[derive(Debug, Error)]
pub enum MigrationError {
    #[error("database schema version {found} is newer than supported version {supported}")]
    NewerSchema { found: i64, supported: i64 },
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error("database integrity check failed: {0}")]
    Integrity(String),
}

/// An embedded SQLite database with foreign-key enforcement and versioned migrations.
pub struct Database {
    connection: Connection,
}

impl Database {
    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, MigrationError> {
        let connection = Connection::open(path)?;
        Self::from_connection(connection)
    }

    pub fn open_in_memory() -> Result<Self, MigrationError> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(connection: Connection) -> Result<Self, MigrationError> {
        connection.pragma_update(None, "foreign_keys", "ON")?;
        let mut database = Self { connection };
        database.migrate()?;
        Ok(database)
    }

    pub fn schema_version(&self) -> Result<i64, MigrationError> {
        Ok(self
            .connection
            .pragma_query_value(None, "user_version", |row| row.get(0))?)
    }

    pub fn validate_integrity(&self) -> Result<(), MigrationError> {
        let integrity: String = self
            .connection
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        if integrity != "ok" {
            return Err(MigrationError::Integrity(integrity));
        }
        let foreign_key_violations: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM pragma_foreign_key_check",
            [],
            |row| row.get(0),
        )?;
        if foreign_key_violations != 0 {
            return Err(MigrationError::Integrity(format!(
                "{foreign_key_violations} foreign key violation(s)"
            )));
        }
        Ok(())
    }

    pub(crate) fn connection_mut(&mut self) -> &mut Connection {
        &mut self.connection
    }

    pub(crate) fn connection(&self) -> &Connection {
        &self.connection
    }

    fn migrate(&mut self) -> Result<(), MigrationError> {
        let mut version = self.schema_version()?;
        if version > CURRENT_SCHEMA_VERSION {
            return Err(MigrationError::NewerSchema {
                found: version,
                supported: CURRENT_SCHEMA_VERSION,
            });
        }
        for (migration_version, migration_sql) in MIGRATIONS {
            if *migration_version <= version {
                continue;
            }
            let transaction = self
                .connection
                .transaction_with_behavior(TransactionBehavior::Immediate)?;
            transaction.execute_batch(migration_sql)?;
            transaction.pragma_update(None, "user_version", migration_version)?;
            transaction.commit()?;
            version = *migration_version;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_creates_schema_from_zero_and_is_idempotent() {
        let mut database = Database::open_in_memory().expect("migration should succeed");
        assert_eq!(database.schema_version().unwrap(), CURRENT_SCHEMA_VERSION);

        database
            .migrate()
            .expect("rerunning migration should be safe");
        let table_count: i64 = database
            .connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'observations'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(table_count, 1);

        let columns: i64 = database.connection.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('observations') WHERE name IN ('data_validity_comment', 'potential_duplicate', 'source_record_key')",
            [],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(columns, 3);
        let annotation_tables: i64 = database.connection.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('target_source_annotations','target_synonyms','target_endogenous_ligands','observation_relations')",
            [], |row| row.get(0)
        ).unwrap();
        assert_eq!(annotation_tables, 4);
        let search_index: i64 = database.connection.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('search_documents','search_fts')",
            [], |row| row.get(0)
        ).unwrap();
        assert_eq!(search_index, 2);
    }

    #[test]
    fn schema_enforces_foreign_keys() {
        let database = Database::open_in_memory().unwrap();
        let result = database.connection.execute(
            "INSERT INTO observations (compound_id, target_id, metric, source_kind) VALUES ('missing-compound', 'missing-target', 'Ki', 'experimental')",
            [],
        );
        assert!(matches!(result, Err(rusqlite::Error::SqliteFailure(_, _))));

        let violations: i64 = database
            .connection
            .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(violations, 0);
    }
}
