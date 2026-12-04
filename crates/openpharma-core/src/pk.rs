use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::database::Database;

const SOURCE_NAME: &str = "openFDA drug labeling";
const TRANSFORM_VERSION: &str = "openfda-label-pk-v1";
const PARAMETERS: &[&str] = &[
    "half_life",
    "steady_state_time",
    "accumulation",
    "tmax",
    "bioavailability_relative",
    "volume_distribution",
    "protein_binding",
    "clearance",
    "renal_clearance_fraction",
    "food_effect",
    "food_effect_cmax",
    "food_effect_auc",
    "cmax_relative",
    "auc_relative",
    "dose_proportionality",
    "metabolic_enzyme",
    "metabolic_pathway",
    "metabolite",
    "dose_recovery_urine",
    "dose_recovery_feces",
    "unchanged_excretion",
];

#[derive(Debug, Error)]
pub enum ImportError {
    #[error("snapshot must identify an openFDA release and contain a records array")]
    InvalidSnapshot,
    #[error("source snapshot has no valid label records")]
    EmptySnapshot,
    #[error("database import failed: {0}")]
    Database(#[from] rusqlite::Error),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ImportReport {
    pub run_id: Option<i64>,
    pub idempotent_noop: bool,
    pub records_seen: usize,
    pub records_imported: usize,
    pub observations: usize,
}

pub fn snapshot_sha256(snapshot: &Value) -> String {
    let bytes = serde_json::to_vec(snapshot).expect("JSON value serialization cannot fail");
    format!("{:x}", Sha256::digest(bytes))
}

/// Import a curated fact-only snapshot from openFDA drug labeling.
/// The source label narrative is intentionally not retained.
pub fn import_snapshot(
    database: &mut Database,
    snapshot: &Value,
    digest: &str,
) -> Result<ImportReport, ImportError> {
    if snapshot.get("source").and_then(Value::as_str) != Some(SOURCE_NAME)
        || snapshot
            .get("snapshotVersion")
            .and_then(Value::as_str)
            .is_none()
        || !snapshot.get("records").is_some_and(Value::is_array)
    {
        return Err(ImportError::InvalidSnapshot);
    }
    let records = snapshot["records"].as_array().expect("checked array");
    if records.is_empty() {
        return Err(ImportError::EmptySnapshot);
    }
    let version = snapshot["snapshotVersion"].as_str().unwrap();
    let license = snapshot
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or("CC0 1.0; subject to record-level third-party exceptions");
    let connection = database.connection_mut();
    connection.execute(
        "INSERT INTO source_snapshots(source_name,source_version,released_at,source_license,source_url) VALUES (?1,?2,?3,?4,?5) ON CONFLICT(source_name,source_version) DO NOTHING",
        params![SOURCE_NAME, version, version, license, snapshot.get("sourceUrl").and_then(Value::as_str)],
    )?;
    let snapshot_id: i64 = connection.query_row(
        "SELECT id FROM source_snapshots WHERE source_name=?1 AND source_version=?2",
        params![SOURCE_NAME, version],
        |row| row.get(0),
    )?;
    let transform = format!("{TRANSFORM_VERSION}:{digest}");
    if let Some(run_id) = connection.query_row(
        "SELECT id FROM import_runs WHERE snapshot_id=?1 AND transform_version=?2 AND status='completed'",
        params![snapshot_id, transform], |row| row.get(0),
    ).optional()? {
        return Ok(ImportReport { run_id: Some(run_id), idempotent_noop: true, ..ImportReport::default() });
    }

    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    transaction.execute(
        "INSERT INTO import_runs(snapshot_id,status,software_version,transform_version,records_seen) VALUES (?1,'running',?2,?3,?4)",
        params![snapshot_id, env!("CARGO_PKG_VERSION"), transform, records.len() as i64],
    )?;
    let run_id = transaction.last_insert_rowid();
    let mut report = ImportReport {
        run_id: Some(run_id),
        records_seen: records.len(),
        ..ImportReport::default()
    };
    for record in records {
        let set_id = record
            .get("setId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let source_document_id = record
            .get("sourceDocumentId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let compound_id = record
            .get("compoundId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let product = record
            .get("productName")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let effective_date = record
            .get("effectiveDate")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let label_version = record
            .get("labelVersion")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let source_url = record
            .get("sourceUrl")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let facts = record.get("facts").and_then(Value::as_array);
        if set_id.len() != 36
            || source_document_id.len() != 36
            || compound_id.is_empty()
            || product.is_empty()
            || effective_date.len() != 8
            || label_version.is_empty()
            || !source_url.starts_with("https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=")
            || !facts.is_some_and(|items| !items.is_empty())
            || transaction.query_row(
                "SELECT EXISTS(SELECT 1 FROM compounds WHERE id=?1)",
                [compound_id],
                |row| row.get::<_, bool>(0),
            )? == false
        {
            continue;
        }

        let metadata = json!({
            "setId": set_id, "labelVersion": label_version, "effectiveDate": effective_date,
            "sourceDocumentId": source_document_id,
            "productName": product, "manufacturer": record.get("manufacturer").and_then(Value::as_str),
            "formulation": record.get("formulation").and_then(Value::as_str), "sourceUrl": source_url,
            "section": "pharmacokinetics", "rawLabelTextStored": false,
        });
        let previous_record = transaction.query_row(
            "SELECT rs.id FROM raw_source_records rs JOIN import_runs previous_run ON previous_run.id=rs.import_run_id WHERE rs.source_record_id=?1 AND previous_run.snapshot_id=?2 ORDER BY rs.id LIMIT 1",
            params![source_document_id, snapshot_id], |row| row.get::<_, i64>(0),
        ).optional()?;
        let source_record_id = if let Some(previous_record) = previous_record {
            transaction.execute(
                "UPDATE raw_source_records SET source_record_id=?1,raw_payload=?2 WHERE id=?3",
                params![set_id, metadata.to_string(), previous_record],
            )?;
            previous_record
        } else {
            transaction.execute(
                "INSERT INTO raw_source_records(import_run_id,source_record_id,raw_payload) VALUES (?1,?2,?3)",
                params![run_id, set_id, metadata.to_string()],
            )?;
            transaction.last_insert_rowid()
        };
        for fact in facts.unwrap() {
            let fact_key = fact.get("key").and_then(Value::as_str).unwrap_or_default();
            let analyte = fact
                .get("analyte")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let parameter = fact
                .get("parameter")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let value = fact
                .get("value")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let qualifier = fact.get("qualifier").and_then(Value::as_str);
            let unit = fact.get("unit").and_then(Value::as_str);
            let context = fact.get("context").cloned().unwrap_or_else(|| json!({}));
            if fact_key.is_empty()
                || analyte.is_empty()
                || value.is_empty()
                || !PARAMETERS.contains(&parameter)
                || !context.is_object()
                || qualifier.is_some_and(|q| !["<", ">", "~", "=", "interval"].contains(&q))
            {
                continue;
            }
            transaction.execute(
                "INSERT INTO pharmacokinetic_observations(compound_id,analyte_name,parameter,original_value,original_unit,qualifier,context_json,source_record_id,source_record_key) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9) ON CONFLICT(source_record_key) DO NOTHING",
                params![compound_id, analyte, parameter, value, unit, qualifier, context.to_string(), source_record_id, format!("openfda:{source_document_id}:pk:{fact_key}")],
            )?;
            report.observations += transaction.changes() as usize;
        }
        report.records_imported += 1;
    }
    if report.records_imported == 0 {
        return Err(ImportError::EmptySnapshot);
    }
    transaction.execute(
        "UPDATE import_runs SET status='completed',completed_at=CURRENT_TIMESTAMP,records_imported=?1 WHERE id=?2",
        params![report.records_imported as i64, run_id],
    )?;
    transaction.commit()?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn setup() -> Database {
        let mut db = Database::open_in_memory().unwrap();
        db.connection_mut()
            .execute(
                "INSERT INTO compounds(id,preferred_name) VALUES('CHEMBL716','Quetiapine')",
                [],
            )
            .unwrap();
        db
    }

    fn snapshot() -> Value {
        json!({
            "source":"openFDA drug labeling", "snapshotVersion":"2026-12-03", "sourceUrl":"https://api.fda.gov/drug/label.json",
            "records":[{"compoundId":"CHEMBL716","sourceDocumentId":"12345678-1234-1234-1234-123456789abc","setId":"aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee","labelVersion":"1","effectiveDate":"20261127","productName":"Quetiapine tablet","formulation":"oral tablet","sourceUrl":"https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee","facts":[{"key":"half-life-adult","analyte":"quetiapine","parameter":"half_life","value":"6","unit":"h","qualifier":"~","context":{"population":"Adults"}}]}]
        })
    }

    #[test]
    fn imports_source_facts_with_context_and_is_idempotent() {
        let mut db = setup();
        let first = import_snapshot(&mut db, &snapshot(), "same-digest").unwrap();
        assert_eq!(first.observations, 1);
        let second = import_snapshot(&mut db, &snapshot(), "same-digest").unwrap();
        assert!(second.idempotent_noop);
        let (value, context, set_id): (String, String, String) = db.connection().query_row(
            "SELECT pk.original_value,pk.context_json,raw.source_record_id FROM pharmacokinetic_observations pk JOIN raw_source_records raw ON raw.id=pk.source_record_id",
            [], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?)),
        ).unwrap();
        assert_eq!(value, "6");
        assert!(context.contains("Adults"));
        assert_eq!(set_id, "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee");
    }

    #[test]
    fn compound_details_expose_source_snapshot_and_label_versions() {
        let mut db = setup();
        import_snapshot(&mut db, &snapshot(), "detail-digest").unwrap();
        let details = crate::details::get_compound_details(&db, "CHEMBL716", 0, 20).unwrap();
        let fact = &details.pharmacokinetics[0];
        assert_eq!(fact.source_snapshot_version, "2026-12-03");
        assert_eq!(fact.label_version.as_deref(), Some("1"));
        assert_eq!(fact.effective_date, "20261127");
        assert!(fact.context_json.contains("Adults"));
        assert!(fact.source_url.contains("dailymed.nlm.nih.gov"));
    }

    #[test]
    fn repairs_legacy_document_id_used_as_dailymed_set_id_without_duplicate_facts() {
        let mut db = setup();
        let mut legacy = snapshot();
        legacy["records"][0]["setId"] = legacy["records"][0]["sourceDocumentId"].clone();
        legacy["records"][0]["sourceUrl"] = json!(
            "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=12345678-1234-1234-1234-123456789abc"
        );
        import_snapshot(&mut db, &legacy, "legacy-digest").unwrap();
        let corrected = snapshot();
        let report = import_snapshot(&mut db, &corrected, "corrected-digest").unwrap();
        assert_eq!(report.observations, 0);
        let (count, source_record_id, source_url): (i64, String, String) = db.connection().query_row(
            "SELECT COUNT(*),raw.source_record_id,json_extract(raw.raw_payload,'$.sourceUrl') FROM pharmacokinetic_observations pk JOIN raw_source_records raw ON raw.id=pk.source_record_id",
            [], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?)),
        ).unwrap();
        assert_eq!(count, 1);
        assert_eq!(source_record_id, "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee");
        assert!(source_url.ends_with("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee"));
    }

    #[test]
    fn refuses_unknown_compounds_and_rejects_unrecognized_parameters() {
        let mut db = setup();
        let mut input = snapshot();
        input["records"][0]["compoundId"] = json!("missing");
        assert!(matches!(
            import_snapshot(&mut db, &input, "unknown"),
            Err(ImportError::EmptySnapshot)
        ));
        let mut input = snapshot();
        input["records"][0]["facts"][0]["parameter"] = json!("dose_recommendation");
        assert_eq!(
            import_snapshot(&mut db, &input, "invalid-param")
                .unwrap()
                .observations,
            0
        );
    }

    #[test]
    fn empty_database_lookup_stays_absent_instead_of_becoming_zero() {
        let db = setup();
        let count: i64 = db
            .connection()
            .query_row(
                "SELECT COUNT(*) FROM pharmacokinetic_observations WHERE compound_id='CHEMBL716'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 0);
    }
}
