use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::Value;
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::database::Database;

const TRANSFORM_VERSION: &str = "chembl-subset-v3";

#[derive(Debug, Error)]
pub enum ImportError {
    #[error("snapshot does not declare ChEMBL release 37")]
    WrongRelease,
    #[error("snapshot is missing an array: {0}")]
    MissingArray(&'static str),
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejection {
    pub dataset: String,
    pub source_record_id: String,
    pub reason: String,
}

#[derive(Debug, Default)]
pub struct ImportReport {
    pub run_id: Option<i64>,
    pub idempotent_noop: bool,
    pub molecules: usize,
    pub synonyms: usize,
    pub targets: usize,
    pub assays: usize,
    pub documents: usize,
    pub activities: usize,
    pub rejected: Vec<Rejection>,
}

impl ImportReport {
    pub fn rejection_csv(&self) -> String {
        let mut output = String::from("dataset,source_record_id,reason\n");
        for rejection in &self.rejected {
            output.push_str(&format!(
                "{},{},{}\n",
                csv_field(&rejection.dataset),
                csv_field(&rejection.source_record_id),
                csv_field(&rejection.reason)
            ));
        }
        output
    }
}

fn csv_field(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

/// Import a frozen ChEMBL 37 API subset. The input file's SHA-256 identifies the run,
/// so importing the same snapshot twice reuses its completed run instead of duplicating rows.
pub fn import_snapshot(
    database: &mut Database,
    snapshot: &Value,
    snapshot_sha256: &str,
) -> Result<ImportReport, ImportError> {
    if snapshot.get("release").and_then(Value::as_str) != Some("37")
        || snapshot
            .pointer("/api_status/chembl_db_version")
            .and_then(Value::as_str)
            != Some("ChEMBL_37")
    {
        return Err(ImportError::WrongRelease);
    }
    for name in [
        "molecules",
        "molecule_synonyms",
        "targets",
        "activities",
        "assays",
        "documents",
    ] {
        if !snapshot.get(name).is_some_and(Value::is_array) {
            return Err(ImportError::MissingArray(name));
        }
    }

    let connection = database.connection_mut();
    let source_snapshot_id = ensure_source_snapshot(connection, snapshot)?;
    let transform_id = format!("{TRANSFORM_VERSION}:{snapshot_sha256}");
    if let Some(run_id) = connection
        .query_row(
            "SELECT id FROM import_runs WHERE snapshot_id = ?1 AND transform_version = ?2 AND status = 'completed'",
            params![source_snapshot_id, transform_id],
            |row| row.get(0),
        )
        .optional()?
    {
        return Ok(ImportReport {
            run_id: Some(run_id),
            idempotent_noop: true,
            ..ImportReport::default()
        });
    }

    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let run_id = create_import_run(&transaction, source_snapshot_id, &transform_id)?;
    let mut report = ImportReport {
        run_id: Some(run_id),
        ..ImportReport::default()
    };
    let mut reference_ids = HashMap::new();
    let mut assay_by_id = HashMap::new();
    for assay in array(snapshot, "assays")? {
        if let Some(id) = text(assay.get("assay_chembl_id")) {
            assay_by_id.insert(id.to_owned(), assay.clone());
        }
    }
    for document in array(snapshot, "documents")? {
        if let Some(source_id) = text(document.get("document_chembl_id")) {
            insert_raw_record(&transaction, run_id, "document", source_id, document)?;
            report.documents += 1;
            if let Some(reference_id) = insert_reference(&transaction, document)? {
                reference_ids.insert(source_id.to_owned(), reference_id);
            }
        } else {
            report
                .rejected
                .push(reject("documents", "", "missing document_chembl_id"));
        }
    }
    for assay in array(snapshot, "assays")? {
        if let Some(source_id) = text(assay.get("assay_chembl_id")) {
            insert_raw_record(&transaction, run_id, "assay", source_id, assay)?;
            report.assays += 1;
        } else {
            report
                .rejected
                .push(reject("assays", "", "missing assay_chembl_id"));
        }
    }
    for molecule in array(snapshot, "molecules")? {
        let Some(source_id) = text(molecule.get("molecule_chembl_id")) else {
            report
                .rejected
                .push(reject("molecules", "", "missing molecule_chembl_id"));
            continue;
        };
        let name = text(molecule.get("pref_name"));
        transaction.execute(
            "INSERT INTO compounds (id, preferred_name) VALUES (?1, ?2) ON CONFLICT(id) DO NOTHING",
            params![source_id, name],
        )?;
        insert_compound_identifier(&transaction, source_id, "ChEMBL", source_id)?;
        insert_raw_record(&transaction, run_id, "molecule", source_id, molecule)?;

        if let Some(structures) = molecule.get("molecule_structures") {
            for (namespace, field) in [
                ("InChIKey", "standard_inchi_key"),
                ("SMILES", "canonical_smiles"),
            ] {
                if let Some(identifier) = text(structures.get(field)) {
                    insert_compound_identifier(&transaction, source_id, namespace, identifier)?;
                }
            }
        }
        report.molecules += 1;
    }
    for synonym in array(snapshot, "molecule_synonyms")? {
        let Some(molecule_id) = text(synonym.get("molecule_chembl_id")) else {
            report.rejected.push(reject(
                "molecule_synonyms",
                "",
                "missing molecule_chembl_id",
            ));
            continue;
        };
        let Some(alias) = text(synonym.get("molecule_synonym")) else {
            report.rejected.push(reject(
                "molecule_synonyms",
                molecule_id,
                "missing molecule_synonym",
            ));
            continue;
        };
        let synonym_type = text(synonym.get("syn_type"));
        transaction.execute(
            "INSERT OR IGNORE INTO compound_synonyms (compound_id, synonym, source, language) VALUES (?1, ?2, ?3, NULL)",
            params![molecule_id, alias, synonym_type],
        )?;
        report.synonyms += 1;
    }
    for target in array(snapshot, "targets")? {
        let Some(source_id) = text(target.get("target_chembl_id")) else {
            report
                .rejected
                .push(reject("targets", "", "missing target_chembl_id"));
            continue;
        };
        transaction.execute(
            "INSERT INTO targets (id, preferred_name, target_type, organism) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(id) DO NOTHING",
            params![source_id, text(target.get("pref_name")), text(target.get("target_type")), text(target.get("organism"))],
        )?;
        insert_target_identifier(&transaction, source_id, "ChEMBL", source_id)?;
        insert_raw_record(&transaction, run_id, "target", source_id, target)?;

        if let Some(components) = target.get("target_components").and_then(Value::as_array) {
            for component in components {
                if let Some(accession) = text(component.get("accession")) {
                    insert_target_identifier(&transaction, source_id, "UniProt", accession)?;
                }
                if let Some(synonyms) = component
                    .get("target_component_synonyms")
                    .and_then(Value::as_array)
                {
                    for component_synonym in synonyms {
                        let is_gene =
                            text(component_synonym.get("syn_type")) == Some("GENE_SYMBOL");
                        let Some(symbol) = text(component_synonym.get("component_synonym")) else {
                            continue;
                        };
                        if !is_gene {
                            continue;
                        }
                        let gene_id = format!(
                            "{}:{symbol}",
                            text(target.get("organism")).unwrap_or("unknown")
                        );
                        transaction.execute(
                            "INSERT INTO genes (id, symbol, organism) VALUES (?1, ?2, ?3) ON CONFLICT(id) DO NOTHING",
                            params![gene_id, symbol, text(target.get("organism"))],
                        )?;
                        transaction.execute(
                            "INSERT OR IGNORE INTO target_genes (target_id, gene_id, relation_type) VALUES (?1, ?2, 'target_component')",
                            params![source_id, gene_id],
                        )?;
                    }
                }
                if let Some(xrefs) = component
                    .get("target_component_xrefs")
                    .and_then(Value::as_array)
                {
                    for xref in xrefs {
                        let src = text(xref.get("xref_src_db")).unwrap_or("");
                        let namespace = if src.to_ascii_lowercase().contains("iuphar")
                            || src.to_ascii_lowercase().contains("guide to pharmacology")
                        {
                            Some("IUPHAR")
                        } else {
                            None
                        };
                        if let (Some(namespace), Some(identifier)) =
                            (namespace, text(xref.get("xref_id")))
                        {
                            insert_target_identifier(
                                &transaction,
                                source_id,
                                namespace,
                                identifier,
                            )?;
                        }
                    }
                }
            }
        }
        report.targets += 1;
    }

    for activity in array(snapshot, "activities")? {
        let Some(source_id) = activity.get("activity_id").map(source_scalar) else {
            report
                .rejected
                .push(reject("activities", "", "missing activity_id"));
            continue;
        };
        let Some(molecule_id) = text(activity.get("molecule_chembl_id")) else {
            report.rejected.push(reject(
                "activities",
                &source_id,
                "missing molecule_chembl_id",
            ));
            continue;
        };
        let Some(target_id) = text(activity.get("target_chembl_id")) else {
            report
                .rejected
                .push(reject("activities", &source_id, "missing target_chembl_id"));
            continue;
        };
        let Some(metric) = text(activity.get("type")) else {
            report.rejected.push(reject(
                "activities",
                &source_id,
                "missing original activity type",
            ));
            continue;
        };
        if activity
            .get("value")
            .is_some_and(|value| !value.is_null() && !value.is_string() && !value.is_number())
        {
            report.rejected.push(reject(
                "activities",
                &source_id,
                "original value is not a scalar",
            ));
            continue;
        }
        let potential_duplicate = match parse_flag(activity.get("potential_duplicate")) {
            Ok(value) => value,
            Err(()) => {
                report.rejected.push(reject(
                    "activities",
                    &source_id,
                    "potential_duplicate must be 0, 1, or null",
                ));
                continue;
            }
        };
        let standard_flag = match parse_flag(activity.get("standard_flag")) {
            Ok(value) => value,
            Err(()) => {
                report.rejected.push(reject(
                    "activities",
                    &source_id,
                    "standard_flag must be 0, 1, or null",
                ));
                continue;
            }
        };
        let original_value = activity
            .get("value")
            .filter(|v| !v.is_null())
            .map(source_scalar)
            .or_else(|| text(activity.get("text_value")).map(str::to_owned));
        if !exists(&transaction, "compounds", molecule_id)?
            || !exists(&transaction, "targets", target_id)?
        {
            report.rejected.push(reject(
                "activities",
                &source_id,
                "compound or target is absent from the seed snapshot",
            ));
            continue;
        }

        let assay_id = text(activity.get("assay_chembl_id"));
        let assay = assay_id.and_then(|id| assay_by_id.get(id));
        let conditions = assay.map(|record| {
            let mut details = serde_json::Map::new();
            for field in [
                "assay_description",
                "assay_cell_type",
                "assay_subcellular_fraction",
                "bao_format",
                "bao_label",
                "assay_strain",
                "assay_variant_accession",
                "assay_variant_mutation",
            ] {
                if let Some(value) = record.get(field).filter(|v| !v.is_null()) {
                    details.insert(field.to_owned(), value.clone());
                }
            }
            Value::Object(details).to_string()
        });
        let document_id = text(activity.get("document_chembl_id"));
        let reference_id = document_id.and_then(|id| reference_ids.get(id).copied());
        let relation = text(activity.get("relation"));
        let is_interval = relation == Some("interval");
        let original_value_column = if is_interval {
            None
        } else {
            original_value.clone()
        };
        let lower_bound = if is_interval {
            original_value.clone()
        } else {
            None
        };
        let upper_bound = if is_interval {
            text(activity.get("upper_value"))
        } else {
            None
        };
        if is_interval && upper_bound.is_none() {
            report.rejected.push(reject(
                "activities",
                &source_id,
                "interval relation is missing upper_value",
            ));
            continue;
        }
        let raw_id = insert_raw_record(&transaction, run_id, "activity", &source_id, activity)?;
        let source_record_key = format!("ChEMBL:37:{source_id}");
        transaction.execute(
            "INSERT INTO observations (
                compound_id, target_id, original_value, original_lower_bound, original_upper_bound,
                original_unit, qualifier, metric, assay_type, species, tissue, conditions, detection_method,
                source_kind, reference_id, source_record_id, data_validity_comment, potential_duplicate,
                activity_comment, source_standard_value, source_standard_units, source_standard_type,
                source_standard_relation, source_standard_flag, source_record_key
             ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, NULL,
                'experimental', ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23
             ) ON CONFLICT(source_record_key) DO UPDATE SET
                compound_id = excluded.compound_id,
                target_id = excluded.target_id,
                original_value = excluded.original_value,
                original_lower_bound = excluded.original_lower_bound,
                original_upper_bound = excluded.original_upper_bound,
                original_unit = excluded.original_unit,
                qualifier = excluded.qualifier,
                metric = excluded.metric,
                assay_type = excluded.assay_type,
                species = excluded.species,
                tissue = excluded.tissue,
                conditions = excluded.conditions,
                reference_id = excluded.reference_id,
                source_record_id = excluded.source_record_id,
                data_validity_comment = excluded.data_validity_comment,
                potential_duplicate = excluded.potential_duplicate,
                activity_comment = excluded.activity_comment,
                source_standard_value = excluded.source_standard_value,
                source_standard_units = excluded.source_standard_units,
                source_standard_type = excluded.source_standard_type,
                source_standard_relation = excluded.source_standard_relation,
                source_standard_flag = excluded.source_standard_flag",
            params![
                molecule_id,
                target_id,
                original_value_column,
                lower_bound,
                upper_bound,
                text(activity.get("units")),
                relation,
                metric,
                assay.and_then(|record| text(record.get("assay_type"))).or_else(|| text(activity.get("assay_type"))),
                assay
                    .and_then(|record| text(record.get("assay_organism")))
                    .or_else(|| text(activity.get("target_organism"))),
                assay.and_then(|record| text(record.get("assay_tissue"))),
                conditions,
                reference_id,
                raw_id,
                text(activity.get("data_validity_comment")),
                potential_duplicate,
                text(activity.get("activity_comment")),
                activity.get("standard_value").filter(|v| !v.is_null()).map(source_scalar),
                text(activity.get("standard_units")),
                text(activity.get("standard_type")),
                text(activity.get("standard_relation")),
                standard_flag,
                source_record_key,
            ],
        )?;
        report.activities += 1;
    }

    let records_seen = array(snapshot, "molecules")?.len()
        + array(snapshot, "molecule_synonyms")?.len()
        + array(snapshot, "targets")?.len()
        + array(snapshot, "activities")?.len()
        + array(snapshot, "assays")?.len()
        + array(snapshot, "documents")?.len();
    transaction.execute(
        "UPDATE import_runs SET completed_at = CURRENT_TIMESTAMP, status = 'completed', records_seen = ?1, records_imported = ?2 WHERE id = ?3",
        params![records_seen as i64, (report.molecules + report.synonyms + report.targets + report.assays + report.documents + report.activities) as i64, run_id],
    )?;
    transaction.commit()?;
    Ok(report)
}

fn ensure_source_snapshot(
    connection: &Connection,
    snapshot: &Value,
) -> Result<i64, rusqlite::Error> {
    connection.execute(
        "INSERT INTO source_snapshots (source_name, source_version, released_at, source_license, source_url) VALUES ('ChEMBL', '37', ?1, 'CC BY-SA 3.0', ?2) ON CONFLICT(source_name, source_version) DO NOTHING",
        params![text(snapshot.get("release_date")), text(snapshot.get("source_api"))],
    )?;
    connection.query_row(
        "SELECT id FROM source_snapshots WHERE source_name = 'ChEMBL' AND source_version = '37'",
        [],
        |row| row.get(0),
    )
}

fn create_import_run(
    connection: &Connection,
    snapshot_id: i64,
    transform_id: &str,
) -> Result<i64, rusqlite::Error> {
    connection.execute(
        "INSERT INTO import_runs (snapshot_id, status, software_version, transform_version) VALUES (?1, 'running', '0.1.0', ?2)",
        params![snapshot_id, transform_id],
    )?;
    Ok(connection.last_insert_rowid())
}

fn insert_raw_record(
    connection: &Connection,
    run_id: i64,
    dataset: &str,
    source_id: &str,
    record: &Value,
) -> Result<i64, rusqlite::Error> {
    let payload = record.to_string();
    let digest = format!("{:x}", Sha256::digest(payload.as_bytes()));
    let key = format!("{dataset}:{source_id}");
    connection.execute(
        "INSERT INTO raw_source_records (import_run_id, source_record_id, raw_payload, payload_sha256) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(import_run_id, source_record_id) DO NOTHING",
        params![run_id, key, payload, digest],
    )?;
    connection.query_row(
        "SELECT id FROM raw_source_records WHERE import_run_id = ?1 AND source_record_id = ?2",
        params![run_id, key],
        |row| row.get(0),
    )
}

fn insert_reference(
    connection: &Connection,
    document: &Value,
) -> Result<Option<i64>, rusqlite::Error> {
    let doi = text(document.get("doi"));
    let pmid = document
        .get("pubmed_id")
        .filter(|v| !v.is_null())
        .map(source_scalar);
    if doi.is_none() && pmid.is_none() {
        return Ok(None);
    }
    connection.execute(
        "INSERT OR IGNORE INTO literature_references (doi, pmid, title) VALUES (?1, ?2, ?3)",
        params![doi, pmid, text(document.get("title"))],
    )?;
    if let Some(doi) = doi {
        return connection
            .query_row(
                "SELECT id FROM literature_references WHERE doi = ?1",
                [doi],
                |row| row.get(0),
            )
            .map(Some);
    }
    let pmid = pmid.unwrap();
    connection
        .query_row(
            "SELECT id FROM literature_references WHERE pmid = ?1",
            [pmid],
            |row| row.get(0),
        )
        .map(Some)
}

fn insert_compound_identifier(
    connection: &Connection,
    compound_id: &str,
    namespace: &str,
    identifier: &str,
) -> Result<(), rusqlite::Error> {
    connection.execute(
        "INSERT OR IGNORE INTO compound_identifiers (compound_id, namespace, identifier, is_primary) VALUES (?1, ?2, ?3, ?4)",
        params![compound_id, namespace, identifier, i64::from(namespace == "ChEMBL")],
    )?;
    Ok(())
}

fn insert_target_identifier(
    connection: &Connection,
    target_id: &str,
    namespace: &str,
    identifier: &str,
) -> Result<(), rusqlite::Error> {
    connection.execute(
        "INSERT OR IGNORE INTO target_identifiers (target_id, namespace, identifier) VALUES (?1, ?2, ?3)",
        params![target_id, namespace, identifier],
    )?;
    Ok(())
}

fn exists(connection: &Connection, table: &str, id: &str) -> Result<bool, rusqlite::Error> {
    let sql = match table {
        "compounds" => "SELECT EXISTS(SELECT 1 FROM compounds WHERE id = ?1)",
        "targets" => "SELECT EXISTS(SELECT 1 FROM targets WHERE id = ?1)",
        _ => unreachable!("only fixed internal table names are passed"),
    };
    connection.query_row(sql, [id], |row| row.get(0))
}

fn array<'a>(snapshot: &'a Value, key: &'static str) -> Result<&'a [Value], ImportError> {
    snapshot
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or(ImportError::MissingArray(key))
}

fn text(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
}

fn source_scalar(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Number(_) | Value::Bool(_) => value.to_string(),
        _ => value.to_string(),
    }
}

fn parse_flag(value: Option<&Value>) -> Result<Option<i64>, ()> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(number)) => match number.as_i64() {
            Some(flag @ (0 | 1)) => Ok(Some(flag)),
            _ => Err(()),
        },
        _ => Err(()),
    }
}

fn reject(dataset: &str, source_record_id: &str, reason: &str) -> Rejection {
    Rejection {
        dataset: dataset.to_owned(),
        source_record_id: source_record_id.to_owned(),
        reason: reason.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;
    use serde_json::json;

    // This deliberately small synthetic payload is isolated to importer tests.
    fn fixture() -> Value {
        json!({
            "release": "37",
            "release_date": "2026-05-01",
            "source_api": "https://www.ebi.ac.uk/chembl/api/data/",
            "api_status": {"chembl_db_version": "ChEMBL_37", "chembl_release_date": "2026-05-01"},
            "molecules": [{
                "molecule_chembl_id": "CHEMBL716",
                "pref_name": "QUETIAPINE",
                "molecule_structures": {"standard_inchi_key": "TESTKEY", "canonical_smiles": "C"}
            }],
            "molecule_synonyms": [{"molecule_chembl_id": "CHEMBL716", "molecule_synonym": "Example name", "syn_type": "TRADE_NAME"}],
            "targets": [{
                "target_chembl_id": "CHEMBL231",
                "pref_name": "Histamine H1 receptor",
                "target_type": "SINGLE PROTEIN",
                "organism": "Homo sapiens",
                "target_components": [{
                    "accession": "P35367",
                    "target_component_synonyms": [{"component_synonym": "HRH1", "syn_type": "GENE_SYMBOL"}],
                    "target_component_xrefs": [{"xref_id": "123", "xref_src_db": "IUPHAR/BPS Guide to PHARMACOLOGY"}]
                }]
            }],
            "activities": [{
                "activity_id": 437386,
                "molecule_chembl_id": "CHEMBL716",
                "target_chembl_id": "CHEMBL231",
                "assay_chembl_id": "CHEMBL691615",
                "document_chembl_id": "CHEMBL1149193",
                "type": "Ki",
                "value": "19.0",
                "units": "nM",
                "relation": "=",
                "assay_type": "B",
                "potential_duplicate": 1,
                "data_validity_comment": "Potential author error",
                "standard_value": "19.0",
                "standard_units": "nM",
                "standard_type": "Ki",
                "standard_relation": "=",
                "standard_flag": 1
            }],
            "assays": [{"assay_chembl_id": "CHEMBL691615", "assay_type": "B", "assay_organism": "Homo sapiens", "assay_description": "Binding assay"}],
            "documents": [{"document_chembl_id": "CHEMBL1149193", "doi": "10.1021/jm030480f", "pubmed_id": 14998318, "title": "Fixture publication"}]
        })
    }

    #[test]
    fn import_is_idempotent_and_preserves_original_evidence_and_provenance() {
        let mut database = Database::open_in_memory().unwrap();
        let snapshot = fixture();
        let first = import_snapshot(&mut database, &snapshot, "fixture-sha256").unwrap();
        assert_eq!(first.activities, 1);
        assert!(!first.idempotent_noop);

        let count: i64 = database
            .connection_mut()
            .query_row("SELECT COUNT(*) FROM observations", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);

        let changed_transform =
            import_snapshot(&mut database, &snapshot, "new-transform-hash").unwrap();
        assert!(!changed_transform.idempotent_noop);
        let count: i64 = database
            .connection_mut()
            .query_row("SELECT COUNT(*) FROM observations", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
        let row: (String, String, String, String, i64, String, String) = database.connection_mut().query_row(
            "SELECT o.original_value, o.original_unit, o.qualifier, rs.source_record_id, o.potential_duplicate, o.data_validity_comment, r.doi FROM observations o JOIN raw_source_records rs ON rs.id=o.source_record_id LEFT JOIN literature_references r ON r.id=o.reference_id",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?)),
        ).unwrap();
        assert_eq!(
            row,
            (
                "19.0".into(),
                "nM".into(),
                "=".into(),
                "activity:437386".into(),
                1,
                "Potential author error".into(),
                "10.1021/jm030480f".into()
            )
        );

        let second = import_snapshot(&mut database, &snapshot, "fixture-sha256").unwrap();
        assert!(second.idempotent_noop);
        let count: i64 = database
            .connection_mut()
            .query_row("SELECT COUNT(*) FROM observations", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn malformed_activity_is_logged_without_discarding_valid_rows() {
        let mut database = Database::open_in_memory().unwrap();
        let mut snapshot = fixture();
        snapshot["activities"]
            .as_array_mut()
            .unwrap()
            .push(json!({"activity_id": 999}));
        let mut invalid_flag = fixture()["activities"][0].clone();
        invalid_flag["activity_id"] = json!(999_001);
        invalid_flag["potential_duplicate"] = json!(2);
        snapshot["activities"]
            .as_array_mut()
            .unwrap()
            .push(invalid_flag);
        let report = import_snapshot(&mut database, &snapshot, "different-fixture").unwrap();
        assert_eq!(report.activities, 1);
        assert_eq!(report.rejected.len(), 2);
        assert!(
            report
                .rejection_csv()
                .contains("missing molecule_chembl_id")
        );
        assert!(
            report
                .rejection_csv()
                .contains("potential_duplicate must be 0, 1, or null")
        );
    }

    #[test]
    fn source_record_without_a_measurement_stays_null_and_is_not_dropped() {
        let mut database = Database::open_in_memory().unwrap();
        let mut snapshot = fixture();
        snapshot["activities"].as_array_mut().unwrap().push(json!({
            "activity_id": 437387,
            "molecule_chembl_id": "CHEMBL716",
            "target_chembl_id": "CHEMBL231",
            "type": "Selectivity",
            "value": null,
            "text_value": null,
            "units": null,
            "relation": null,
            "activity_comment": "Active"
        }));
        let report = import_snapshot(&mut database, &snapshot, "null-value-fixture").unwrap();
        assert_eq!(report.activities, 2);

        let row: (Option<String>, Option<String>) = database
            .connection_mut()
            .query_row(
                "SELECT original_value, activity_comment FROM observations WHERE metric = 'Selectivity'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(row, (None, Some("Active".into())));
    }

    #[test]
    fn source_qualifier_is_preserved_without_becoming_an_exact_value() {
        let mut database = Database::open_in_memory().unwrap();
        let mut snapshot = fixture();
        snapshot["activities"][0]["relation"] = json!("<");
        snapshot["activities"][0]["value"] = json!("10");
        let report = import_snapshot(&mut database, &snapshot, "qualified-fixture").unwrap();
        assert_eq!(report.activities, 1);

        let row: (String, String) = database
            .connection_mut()
            .query_row(
                "SELECT original_value, qualifier FROM observations",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(row, ("10".into(), "<".into()));
    }

    #[test]
    fn activity_target_organism_fills_missing_assay_organism() {
        let mut database = Database::open_in_memory().unwrap();
        let mut snapshot = fixture();
        snapshot["assays"][0]["assay_organism"] = Value::Null;
        snapshot["activities"][0]["target_organism"] = json!("Homo sapiens");

        import_snapshot(&mut database, &snapshot, "organism-fallback-fixture").unwrap();

        let species: Option<String> = database
            .connection_mut()
            .query_row("SELECT species FROM observations", [], |row| row.get(0))
            .unwrap();
        assert_eq!(species.as_deref(), Some("Homo sapiens"));
    }

    #[test]
    fn refuses_unpinned_snapshot_release() {
        let mut database = Database::open_in_memory().unwrap();
        let mut snapshot = fixture();
        snapshot["release"] = json!("38");
        assert!(matches!(
            import_snapshot(&mut database, &snapshot, "x"),
            Err(ImportError::WrongRelease)
        ));
    }
}
