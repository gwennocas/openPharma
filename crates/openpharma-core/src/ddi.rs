use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use thiserror::Error;
use ts_rs::TS;

use crate::database::Database;

const SOURCE_NAME: &str = "openFDA drug labeling";
const TRANSFORM_VERSION: &str = "openfda-label-ddi-v1";
const INTERACTION_TYPES: &[&str] = &["pharmacokinetic", "pharmacodynamic"];
const MECHANISM_TYPES: &[&str] = &[
    "enzyme_inhibition",
    "enzyme_induction",
    "pathway_competition",
    "transporter",
    "additive",
    "antagonistic",
    "other",
];
const EVIDENCE_TYPES: &[&str] = &["clinical", "in_vitro", "theoretical", "regulatory_label"];
const AGENT_TYPES: &[&str] = &["drug", "drug_class", "food", "other"];

#[derive(Debug, Error)]
pub enum InteractionImportError {
    #[error("snapshot must identify an openFDA release and contain interaction records")]
    InvalidSnapshot,
    #[error("snapshot contains no valid drug interaction observations")]
    EmptySnapshot,
    #[error("database import failed: {0}")]
    Database(#[from] rusqlite::Error),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct InteractionImportReport {
    pub run_id: Option<i64>,
    pub idempotent_noop: bool,
    pub records_seen: usize,
    pub records_imported: usize,
    pub interactions: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct DrugInteractionDetail {
    pub subject_compound_id: String,
    pub subject_compound_name: Option<String>,
    pub interacting_agent_name: String,
    pub interacting_agent_type: String,
    pub interaction_type: String,
    pub mechanism_type: String,
    pub mechanism: String,
    pub evidence_type: String,
    pub source_classification: Option<String>,
    pub source_severity: Option<String>,
    pub observed_effects_json: String,
    pub context_json: String,
    pub label_section: String,
    pub source: String,
    pub source_record_id: String,
    pub source_url: String,
    pub source_snapshot_version: String,
    pub label_version: Option<String>,
    pub effective_date: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct InteractionPairCheck {
    pub drug_a: String,
    pub drug_b: String,
    pub interactions: Vec<DrugInteractionDetail>,
    pub no_match_in_imported_sources: bool,
}

pub fn snapshot_sha256(snapshot: &Value) -> String {
    let bytes = serde_json::to_vec(snapshot).expect("JSON value serialization cannot fail");
    format!("{:x}", Sha256::digest(bytes))
}

pub fn import_snapshot(
    database: &mut Database,
    snapshot: &Value,
    digest: &str,
) -> Result<InteractionImportReport, InteractionImportError> {
    if snapshot.get("source").and_then(Value::as_str) != Some(SOURCE_NAME)
        || snapshot
            .get("snapshotVersion")
            .and_then(Value::as_str)
            .is_none()
        || !snapshot.get("records").is_some_and(Value::is_array)
    {
        return Err(InteractionImportError::InvalidSnapshot);
    }
    let records = snapshot["records"].as_array().expect("checked array");
    if records.is_empty() {
        return Err(InteractionImportError::EmptySnapshot);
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
        return Ok(InteractionImportReport { run_id: Some(run_id), idempotent_noop: true, ..InteractionImportReport::default() });
    }

    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    transaction.execute(
        "INSERT INTO import_runs(snapshot_id,status,software_version,transform_version,records_seen) VALUES (?1,'running',?2,?3,?4)",
        params![snapshot_id, env!("CARGO_PKG_VERSION"), transform, records.len() as i64],
    )?;
    let run_id = transaction.last_insert_rowid();
    let mut report = InteractionImportReport {
        run_id: Some(run_id),
        records_seen: records.len(),
        ..InteractionImportReport::default()
    };
    for record in records {
        let compound_id = record
            .get("compoundId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let document_id = record
            .get("sourceDocumentId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let set_id = record
            .get("setId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let source_url = record
            .get("sourceUrl")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let version = record
            .get("labelVersion")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let effective_date = record
            .get("effectiveDate")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let interactions = record.get("interactions").and_then(Value::as_array);
        let has_compound = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM compounds WHERE id=?1)",
            [compound_id],
            |row| row.get::<_, bool>(0),
        )?;
        if compound_id.is_empty()
            || document_id.len() != 36
            || set_id.len() != 36
            || version.is_empty()
            || effective_date.len() != 8
            || source_url
                != format!("https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={set_id}")
            || !has_compound
            || !interactions.is_some_and(|items| !items.is_empty())
        {
            continue;
        }

        let metadata = json!({
            "setId": set_id, "sourceDocumentId": document_id, "labelVersion": version,
            "effectiveDate": effective_date, "productName": record.get("productName").and_then(Value::as_str),
            "manufacturer": record.get("manufacturer").and_then(Value::as_str), "sourceUrl": source_url,
            "section": "drug_interactions", "rawLabelTextStored": false,
        });
        transaction.execute(
            "INSERT INTO raw_source_records(import_run_id,source_record_id,raw_payload) VALUES (?1,?2,?3)",
            params![run_id, set_id, metadata.to_string()],
        )?;
        let source_record_id = transaction.last_insert_rowid();
        let mut added_for_record = 0;
        for interaction in interactions.unwrap() {
            let key = interaction
                .get("key")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let agent = interaction
                .get("interactingAgent")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let agent_type = interaction
                .get("interactingAgentType")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let interaction_type = interaction
                .get("interactionType")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let mechanism_type = interaction
                .get("mechanismType")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let mechanism = interaction
                .get("mechanism")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let evidence_type = interaction
                .get("evidenceType")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let section = interaction
                .get("labelSection")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let effects = interaction
                .get("observedEffects")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let context = interaction
                .get("context")
                .cloned()
                .unwrap_or_else(|| json!({}));
            if key.is_empty()
                || agent.is_empty()
                || !AGENT_TYPES.contains(&agent_type)
                || !INTERACTION_TYPES.contains(&interaction_type)
                || !MECHANISM_TYPES.contains(&mechanism_type)
                || mechanism.is_empty()
                || !EVIDENCE_TYPES.contains(&evidence_type)
                || section.is_empty()
                || !effects.is_object()
                || effects.as_object().is_some_and(|values| values.is_empty())
                || !context.is_object()
            {
                continue;
            }
            transaction.execute(
                "INSERT INTO drug_interaction_observations(compound_id,interacting_agent_name,interacting_agent_type,interaction_type,mechanism_type,mechanism,evidence_type,source_classification,source_severity,observed_effects_json,context_json,label_section,source_record_id,source_record_key) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14) ON CONFLICT(source_record_key) DO NOTHING",
                params![compound_id, agent, agent_type, interaction_type, mechanism_type, mechanism, evidence_type,
                    interaction.get("sourceClassification").and_then(Value::as_str),
                    interaction.get("sourceSeverity").and_then(Value::as_str), effects.to_string(), context.to_string(),
                    section, source_record_id, format!("openfda:{document_id}:ddi:{key}")],
            )?;
            let added = transaction.changes() as usize;
            report.interactions += added;
            added_for_record += added;
        }
        if added_for_record > 0 {
            report.records_imported += 1;
        }
    }
    if report.records_imported == 0 {
        return Err(InteractionImportError::EmptySnapshot);
    }
    transaction.execute(
        "UPDATE import_runs SET status='completed',completed_at=CURRENT_TIMESTAMP,records_imported=?1 WHERE id=?2",
        params![report.records_imported as i64, run_id],
    )?;
    transaction.commit()?;
    Ok(report)
}

pub fn get_compound_interactions(
    database: &Database,
    compound_id: &str,
) -> Result<Vec<DrugInteractionDetail>, rusqlite::Error> {
    let connection = database.connection();
    let mut statement = connection.prepare(r#"
        SELECT d.compound_id,c.preferred_name,d.interacting_agent_name,d.interacting_agent_type,
            d.interaction_type,d.mechanism_type,d.mechanism,d.evidence_type,d.source_classification,d.source_severity,
            d.observed_effects_json,d.context_json,d.label_section,ss.source_name,rs.source_record_id,
            json_extract(rs.raw_payload,'$.sourceUrl'),ss.source_version,
            json_extract(rs.raw_payload,'$.labelVersion'),json_extract(rs.raw_payload,'$.effectiveDate')
        FROM drug_interaction_observations d
        JOIN compounds c ON c.id=d.compound_id
        JOIN raw_source_records rs ON rs.id=d.source_record_id
        JOIN import_runs ir ON ir.id=rs.import_run_id
        JOIN source_snapshots ss ON ss.id=ir.snapshot_id
        WHERE d.compound_id=?1
        ORDER BY lower(d.interacting_agent_name),d.interaction_type,d.source_record_key
    "#)?;
    statement
        .query_map([compound_id], |row| {
            Ok(DrugInteractionDetail {
                subject_compound_id: row.get(0)?,
                subject_compound_name: row.get(1)?,
                interacting_agent_name: row.get(2)?,
                interacting_agent_type: row.get(3)?,
                interaction_type: row.get(4)?,
                mechanism_type: row.get(5)?,
                mechanism: row.get(6)?,
                evidence_type: row.get(7)?,
                source_classification: row.get(8)?,
                source_severity: row.get(9)?,
                observed_effects_json: row.get(10)?,
                context_json: row.get(11)?,
                label_section: row.get(12)?,
                source: row.get(13)?,
                source_record_id: row.get(14)?,
                source_url: row.get(15)?,
                source_snapshot_version: row.get(16)?,
                label_version: row.get(17)?,
                effective_date: row.get(18)?,
            })
        })?
        .collect()
}

pub fn check_interaction_pair(
    database: &Database,
    drug_a: &str,
    drug_b: &str,
) -> Result<InteractionPairCheck, rusqlite::Error> {
    let drug_a = drug_a.trim();
    let drug_b = drug_b.trim();
    let mut interactions = Vec::new();
    if !drug_a.is_empty() && !drug_b.is_empty() {
        for (subject, agent) in [(drug_a, drug_b), (drug_b, drug_a)] {
            if let Some((compound_id, _)) = find_compound(database, subject)? {
                for detail in get_compound_interactions(database, &compound_id)? {
                    if detail.interacting_agent_type == "drug"
                        && detail.interacting_agent_name.eq_ignore_ascii_case(agent)
                        && !interactions.iter().any(|existing: &DrugInteractionDetail| {
                            existing.source_record_id == detail.source_record_id
                                && existing.interacting_agent_name == detail.interacting_agent_name
                        })
                    {
                        interactions.push(detail);
                    }
                }
            }
        }
    }
    Ok(InteractionPairCheck {
        drug_a: drug_a.to_owned(),
        drug_b: drug_b.to_owned(),
        no_match_in_imported_sources: interactions.is_empty(),
        interactions,
    })
}

fn find_compound(
    database: &Database,
    query: &str,
) -> Result<Option<(String, Option<String>)>, rusqlite::Error> {
    let connection = database.connection();
    connection.query_row(
        "SELECT c.id,c.preferred_name FROM compounds c WHERE c.id=?1 COLLATE NOCASE OR c.preferred_name=?1 COLLATE NOCASE OR EXISTS (SELECT 1 FROM compound_synonyms s WHERE s.compound_id=c.id AND s.synonym=?1 COLLATE NOCASE) ORDER BY c.id LIMIT 1",
        [query], |row| Ok((row.get(0)?,row.get(1)?)),
    ).optional()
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
            "source": SOURCE_NAME, "snapshotVersion": "2026-12-03", "sourceUrl": "https://api.fda.gov/drug/label.json",
            "records": [{"compoundId":"CHEMBL716","sourceDocumentId":"7be98427-430f-4964-94c0-008e8d714ee5","setId":"8df82f5a-aa0e-4f8c-bae1-2f32ede3d7b6","labelVersion":"20","effectiveDate":"20261127","productName":"Quetiapine Fumarate","sourceUrl":"https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=8df82f5a-aa0e-4f8c-bae1-2f32ede3d7b6","interactions":[
                {"key":"ketoconazole","interactingAgent":"ketoconazole","interactingAgentType":"drug","interactionType":"pharmacokinetic","mechanismType":"enzyme_inhibition","mechanism":"CYP3A4 inhibition","evidenceType":"clinical","sourceClassification":"potent CYP3A4 inhibitor","sourceSeverity":null,"observedEffects":{"auc":{"direction":"increased","value":"6.2","unit":"fold"}},"context":{"population":"not specified in source section"},"labelSection":"12.3 Table 17"},
                {"key":"phenytoin","interactingAgent":"phenytoin","interactingAgentType":"drug","interactionType":"pharmacokinetic","mechanismType":"enzyme_induction","mechanism":"CYP3A4 induction","evidenceType":"clinical","sourceClassification":"CYP3A4 inducer","observedEffects":{"oralClearance":{"direction":"increased","value":"5","unit":"fold"}},"context":{},"labelSection":"12.3 Table 17"}
            ]}]
        })
    }

    #[test]
    fn imports_exact_label_pairs_with_context_and_source_classification() {
        let mut db = setup();
        let first = import_snapshot(&mut db, &snapshot(), "ddi-digest").unwrap();
        assert_eq!(first.interactions, 2);
        let repeated = import_snapshot(&mut db, &snapshot(), "ddi-digest").unwrap();
        assert!(repeated.idempotent_noop);
        let details = get_compound_interactions(&db, "CHEMBL716").unwrap();
        assert_eq!(details.len(), 2);
        assert_eq!(details[0].interacting_agent_name, "ketoconazole");
        assert_eq!(
            details[0].source_classification.as_deref(),
            Some("potent CYP3A4 inhibitor")
        );
        assert_eq!(details[0].source_severity, None);
        assert!(details[0].observed_effects_json.contains("6.2"));
        assert_eq!(details[1].mechanism_type, "enzyme_induction");
        let compound = crate::details::get_compound_details(&db, "CHEMBL716", 0, 20).unwrap();
        assert_eq!(compound.drug_interactions.len(), 2);
        assert_eq!(
            compound.drug_interactions[0].interacting_agent_name,
            "ketoconazole"
        );
    }

    #[test]
    fn pair_check_matches_exact_names_in_either_order_and_reports_unrecorded_pairs_carefully() {
        let mut db = setup();
        import_snapshot(&mut db, &snapshot(), "ddi-digest").unwrap();
        let match_result = check_interaction_pair(&db, "ketoconazole", "QUETIAPINE").unwrap();
        assert_eq!(match_result.interactions.len(), 1);
        assert!(!match_result.no_match_in_imported_sources);
        let missing = check_interaction_pair(&db, "Quetiapine", "sertraline").unwrap();
        assert!(missing.no_match_in_imported_sources);
        assert!(missing.interactions.is_empty());
        let serialized = serde_json::to_string(&missing).unwrap().to_lowercase();
        assert!(!serialized.contains("safe"));
        assert!(!serialized.contains("seguro"));
    }

    #[test]
    fn rejects_unknown_types_and_preserves_missing_severity_as_absent() {
        let mut db = setup();
        let mut invalid = snapshot();
        invalid["records"][0]["interactions"][0]["mechanismType"] = json!("same_receptor");
        invalid["records"][0]["interactions"][1]["mechanismType"] = json!("same_receptor");
        assert_eq!(
            import_snapshot(&mut db, &invalid, "invalid")
                .unwrap_err()
                .to_string(),
            "snapshot contains no valid drug interaction observations"
        );
        let valid = snapshot();
        import_snapshot(&mut db, &valid, "valid").unwrap();
        assert!(
            get_compound_interactions(&db, "CHEMBL716")
                .unwrap()
                .iter()
                .all(|item| item.source_severity.is_none())
        );
    }
}
