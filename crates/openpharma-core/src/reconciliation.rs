use std::collections::{BTreeMap, HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::Value;
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::database::Database;

const TRANSFORM: &str = "compound-reconciliation-v1";

#[derive(Debug, Error)]
pub enum ReconciliationError {
    #[error("evidence bundle is missing {0}")]
    Missing(&'static str),
    #[error("unsupported evidence source: {0}")]
    UnsupportedSource(String),
    #[error("invalid compound relationship type: {0}")]
    InvalidRelationship(String),
    #[error("invalid relationship direction: {0}")]
    InvalidDirection(String),
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
}

#[derive(Debug, Default)]
pub struct ReconciliationReport {
    pub idempotent_noop: bool,
    pub compounds_seen: usize,
    pub compounds_added: usize,
    pub exact_identity_reconciliations: usize,
    pub relationships_added: usize,
    pub rejected: Vec<String>,
}

const SOURCES: &[(&str, &str, &str)] = &[
    ("ChEMBL", "CC BY-SA 3.0", "https://www.ebi.ac.uk/chembl/"),
    ("ChEBI", "CC BY 4.0", "https://www.ebi.ac.uk/chebi/"),
    (
        "PubMed",
        "PMID/DOI identifiers only; article terms remain source-specific",
        "https://pubmed.ncbi.nlm.nih.gov/",
    ),
];

/// Imports versioned chemical identity records and source-backed, typed relationships.
/// Full InChIKey equality may reconcile an external identifier; connectivity-block matches
/// are reported for review and never merge compounds or create relationships automatically.
pub fn import_evidence(
    database: &mut Database,
    bundle: &Value,
    bundle_sha256: &str,
) -> Result<ReconciliationReport, ReconciliationError> {
    let captured_at =
        text(bundle.get("captured_at")).ok_or(ReconciliationError::Missing("captured_at"))?;
    let versions = bundle
        .get("source_versions")
        .and_then(Value::as_object)
        .ok_or(ReconciliationError::Missing("source_versions"))?;
    let compounds = bundle
        .get("compounds")
        .and_then(Value::as_array)
        .ok_or(ReconciliationError::Missing("compounds"))?;
    let relationships = bundle
        .get("relationships")
        .and_then(Value::as_array)
        .ok_or(ReconciliationError::Missing("relationships"))?;
    let conn = database.connection_mut();

    let mut source_snapshot_ids = HashMap::new();
    let mut source_runs = HashMap::new();
    let mut all_imported = true;
    for (source, license, url) in SOURCES {
        let version =
            text(versions.get(*source)).ok_or(ReconciliationError::Missing("source version"))?;
        conn.execute("INSERT INTO source_snapshots(source_name,source_version,released_at,source_license,source_url) VALUES(?1,?2,?3,?4,?5) ON CONFLICT(source_name,source_version) DO NOTHING",params![source,version,captured_at,license,url])?;
        let snapshot_id: i64 = conn.query_row(
            "SELECT id FROM source_snapshots WHERE source_name=?1 AND source_version=?2",
            params![source, version],
            |r| r.get(0),
        )?;
        source_snapshot_ids.insert((*source).to_owned(), snapshot_id);
        let transform = format!("{TRANSFORM}:{bundle_sha256}");
        let prior: Option<i64> = conn.query_row("SELECT id FROM import_runs WHERE snapshot_id=?1 AND transform_version=?2 AND status='completed'",params![snapshot_id,transform],|r|r.get(0)).optional()?;
        if let Some(run_id) = prior {
            source_runs.insert((*source).to_owned(), run_id);
        } else {
            all_imported = false;
        }
    }
    if all_imported {
        return Ok(ReconciliationReport {
            idempotent_noop: true,
            compounds_seen: compounds.len(),
            ..Default::default()
        });
    }

    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut run_ids = HashMap::new();
    for (source, _, _) in SOURCES {
        if let Some(id) = source_runs.get(*source) {
            run_ids.insert((*source).to_owned(), *id);
            continue;
        }
        let snapshot_id = source_snapshot_ids[*source];
        let transform = format!("{TRANSFORM}:{bundle_sha256}");
        tx.execute("INSERT INTO import_runs(snapshot_id,status,software_version,transform_version) VALUES(?1,'running','0.1.0',?2)",params![snapshot_id,transform])?;
        run_ids.insert((*source).to_owned(), tx.last_insert_rowid());
    }
    let mut report = ReconciliationReport {
        compounds_seen: compounds.len(),
        ..Default::default()
    };
    let mut mapped = HashMap::<(String, String), String>::new();
    for item in compounds {
        let Some(source) = text(item.get("source")) else {
            report
                .rejected
                .push("compound record missing source".into());
            continue;
        };
        let Some(run_id) = run_ids.get(source).copied() else {
            return Err(ReconciliationError::UnsupportedSource(source.into()));
        };
        let (Some(source_id), Some(local_id)) =
            (text(item.get("source_id")), text(item.get("local_id")))
        else {
            report
                .rejected
                .push("compound record missing source_id or local_id".into());
            continue;
        };
        let name = text(item.get("name"));
        let inchi_key = text(item.pointer("/record/molecule_structures/standard_inchi_key"))
            .or_else(|| text(item.pointer("/record/default_structure/standard_inchi_key")))
            .or_else(|| text(item.get("inchi_key")));
        let source_record_id = format!("compound:{source_id}");
        let raw = item.get("record").cloned().unwrap_or_else(|| item.clone());
        let raw_id = insert_raw(&tx, run_id, &source_record_id, &raw)?;
        let by_external: Option<String> = tx
            .query_row(
                "SELECT compound_id FROM compound_identifiers WHERE namespace=?1 AND identifier=?2",
                params![source, source_id],
                |r| r.get(0),
            )
            .optional()?;
        let by_structure: Option<String> = if let Some(key) = inchi_key {
            tx.query_row("SELECT compound_id FROM compound_identifiers WHERE namespace='InChIKey' AND identifier=?1",[key],|r|r.get(0)).optional()?
        } else {
            None
        };
        if by_external.is_some() && by_structure.is_some() && by_external != by_structure {
            report.rejected.push(format!(
                "{source} ID {source_id} conflicts with an exact InChIKey match; left unresolved"
            ));
            continue;
        }
        let compound_id = by_external
            .or_else(|| by_structure.clone())
            .unwrap_or_else(|| local_id.to_owned());
        if by_structure.is_some()
            && !item
                .get("local_id")
                .and_then(Value::as_str)
                .is_some_and(|v| v == compound_id)
        {
            report.exact_identity_reconciliations += 1;
        }
        let existed: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM compounds WHERE id=?1)",
            [&compound_id],
            |r| r.get(0),
        )?;
        tx.execute("INSERT INTO compounds(id,preferred_name) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET preferred_name=COALESCE(compounds.preferred_name,excluded.preferred_name)",params![compound_id,name])?;
        tx.execute("INSERT OR IGNORE INTO compound_identifiers(compound_id,namespace,identifier,is_primary) VALUES(?1,?2,?3,0)",params![compound_id,source,source_id])?;
        if let Some(key) = inchi_key {
            tx.execute("INSERT OR IGNORE INTO compound_identifiers(compound_id,namespace,identifier,is_primary) VALUES(?1,'InChIKey',?2,0)",params![compound_id,key])?;
        }
        if !existed {
            report.compounds_added += 1;
        }
        mapped.insert((source.into(), source_id.into()), compound_id.clone());
        if let Some(synonyms) = item.get("synonyms").and_then(Value::as_array) {
            for synonym in synonyms
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                tx.execute("INSERT OR IGNORE INTO compound_synonyms(compound_id,synonym,source) VALUES(?1,?2,?3)",params![compound_id,synonym,source])?;
            }
        }
        let _ = raw_id;
    }

    for (index, item) in relationships.iter().enumerate() {
        let (
            Some(source),
            Some(source_record),
            Some(subject_source),
            Some(subject_id),
            Some(object_source),
            Some(object_id),
            Some(kind),
            Some(direction),
        ) = (
            text(item.get("source")),
            text(item.get("source_record_id")),
            text(item.get("subject_source")),
            text(item.get("subject_id")),
            text(item.get("object_source")),
            text(item.get("object_id")),
            text(item.get("relationship_type")),
            text(item.get("direction")),
        )
        else {
            report
                .rejected
                .push(format!("relationship record {index} is malformed"));
            continue;
        };
        if ![
            "salt",
            "parent_form",
            "enantiomer",
            "racemate",
            "prodrug",
            "metabolite",
        ]
        .contains(&kind)
        {
            return Err(ReconciliationError::InvalidRelationship(kind.into()));
        }
        if !["subject_to_object", "symmetric"].contains(&direction) {
            return Err(ReconciliationError::InvalidDirection(direction.into()));
        }
        let Some(run_id) = run_ids.get(source).copied() else {
            return Err(ReconciliationError::UnsupportedSource(source.into()));
        };
        let subject = resolve_id(&tx, &mapped, subject_source, subject_id)?;
        let object = resolve_id(&tx, &mapped, object_source, object_id)?;
        let Some(subject) = subject else {
            report.rejected.push(format!(
                "relationship {source_record} has unresolved subject {subject_source}:{subject_id}"
            ));
            continue;
        };
        let Some(object) = object else {
            report.rejected.push(format!(
                "relationship {source_record} has unresolved object {object_source}:{object_id}"
            ));
            continue;
        };
        if subject == object {
            report.rejected.push(format!(
                "relationship {source_record} resolves both ends to one compound"
            ));
            continue;
        }
        let raw_id_name = format!("relationship:{source_record}:{index}");
        let raw_payload = item.get("record").cloned().unwrap_or_else(|| item.clone());
        let _raw_id = insert_raw(&tx, run_id, &raw_id_name, &raw_payload)?;
        let duplicate: bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM compound_relationships cr JOIN raw_source_records rs ON rs.id=cr.source_record_id JOIN import_runs ir ON ir.id=rs.import_run_id JOIN source_snapshots ss ON ss.id=ir.snapshot_id WHERE cr.subject_compound_id=?1 AND cr.object_compound_id=?2 AND cr.relationship_type=?3 AND rs.source_record_id=?4 AND ss.source_name=?5 AND ss.source_version=?6)",params![subject,object,kind,raw_id_name,source,text(versions.get(source))],|r|r.get(0))?;
        if duplicate {
            continue;
        }
        let reference = if let Some(ref_obj) = item.get("reference") {
            insert_reference(&tx, ref_obj)?
        } else {
            None
        };
        tx.execute("INSERT OR IGNORE INTO compound_relationships(subject_compound_id,object_compound_id,relationship_type,direction,source_record_id,reference_id) VALUES(?1,?2,?3,?4,(SELECT id FROM raw_source_records WHERE import_run_id=?5 AND source_record_id=?6),?7)",params![subject,object,kind,direction,run_id,raw_id_name,reference])?;
        if tx.changes() > 0 {
            report.relationships_added += 1;
        }
    }
    for (source, _, _) in SOURCES {
        let records_seen = if source == &"ChEMBL" {
            compounds
                .iter()
                .filter(|v| text(v.get("source")) == Some(source))
                .count()
        } else if source == &"ChEBI" {
            compounds
                .iter()
                .filter(|v| text(v.get("source")) == Some(source))
                .count()
        } else {
            relationships
                .iter()
                .filter(|v| text(v.get("source")) == Some(source))
                .count()
        };
        tx.execute("UPDATE import_runs SET completed_at=CURRENT_TIMESTAMP,status='completed',records_seen=?1,records_imported=?1 WHERE id=?2",params![records_seen as i64,run_ids[*source]])?;
    }
    tx.commit()?;
    Ok(report)
}

fn resolve_id(
    tx: &rusqlite::Transaction<'_>,
    mapped: &HashMap<(String, String), String>,
    source: &str,
    id: &str,
) -> Result<Option<String>, rusqlite::Error> {
    if let Some(found) = mapped.get(&(source.into(), id.into())) {
        return Ok(Some(found.clone()));
    }
    tx.query_row(
        "SELECT compound_id FROM compound_identifiers WHERE namespace=?1 AND identifier=?2",
        params![source, id],
        |r| r.get(0),
    )
    .optional()
}

fn insert_raw(
    conn: &Connection,
    run_id: i64,
    source_id: &str,
    payload: &Value,
) -> Result<i64, rusqlite::Error> {
    let raw = payload.to_string();
    let digest = format!("{:x}", Sha256::digest(raw.as_bytes()));
    conn.execute("INSERT OR IGNORE INTO raw_source_records(import_run_id,source_record_id,raw_payload,payload_sha256) VALUES(?1,?2,?3,?4)",params![run_id,source_id,raw,digest])?;
    conn.query_row(
        "SELECT id FROM raw_source_records WHERE import_run_id=?1 AND source_record_id=?2",
        params![run_id, source_id],
        |r| r.get(0),
    )
}

fn insert_reference(conn: &Connection, item: &Value) -> Result<Option<i64>, rusqlite::Error> {
    let doi = text(item.get("doi")).map(|d| {
        d.trim()
            .to_ascii_lowercase()
            .trim_start_matches("https://doi.org/")
            .to_owned()
    });
    let pmid = text(item.get("pmid")).map(|p| p.trim().to_owned());
    if doi.is_none() && pmid.is_none() {
        return Ok(None);
    }
    if let Some(doi) = doi {
        if let Some(id) = conn
            .query_row(
                "SELECT id FROM literature_references WHERE doi=?1",
                [&doi],
                |r| r.get(0),
            )
            .optional()?
        {
            return Ok(Some(id));
        };
        if let Some(pmid) = pmid {
            if let Some((id, existing_doi)) = conn
                .query_row(
                    "SELECT id,doi FROM literature_references WHERE pmid=?1",
                    [&pmid],
                    |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?)),
                )
                .optional()?
            {
                if existing_doi.is_none() {
                    conn.execute(
                        "UPDATE literature_references SET doi=?1 WHERE id=?2",
                        params![doi, id],
                    )?;
                    return Ok(Some(id));
                }
                conn.execute("INSERT INTO literature_references(doi) VALUES(?1)", [&doi])?;
                return Ok(Some(conn.last_insert_rowid()));
            }
            conn.execute(
                "INSERT INTO literature_references(doi,pmid) VALUES(?1,?2)",
                params![doi, pmid],
            )?;
        } else {
            conn.execute("INSERT INTO literature_references(doi) VALUES(?1)", [&doi])?;
        }
        return Ok(Some(conn.last_insert_rowid()));
    }
    let pmid = pmid.unwrap();
    if let Some(id) = conn
        .query_row(
            "SELECT id FROM literature_references WHERE pmid=?1",
            [&pmid],
            |r| r.get(0),
        )
        .optional()?
    {
        return Ok(Some(id));
    }
    conn.execute("INSERT INTO literature_references(pmid) VALUES(?1)", [pmid])?;
    Ok(Some(conn.last_insert_rowid()))
}

fn text(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
}

/// Generates a review report from source identifiers and stored, typed relationships.
pub fn generate_report(database: &mut Database) -> Result<String, rusqlite::Error> {
    let conn = database.connection_mut();
    let relationships: Vec<(String, i64)> = {
        let mut s=conn.prepare("SELECT relationship_type,COUNT(*) FROM compound_relationships GROUP BY relationship_type ORDER BY relationship_type")?;
        s.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_, _>>()?
    };
    let mut exact_reconciled = HashSet::new();
    let mut bdb_records=conn.prepare("SELECT raw_payload FROM raw_source_records rs JOIN import_runs ir ON ir.id=rs.import_run_id JOIN source_snapshots ss ON ss.id=ir.snapshot_id WHERE ss.source_name='BindingDB'")?;
    let rows = bdb_records.query_map([], |r| r.get::<_, String>(0))?;
    for row in rows {
        if let Ok(v) = serde_json::from_str::<Value>(&row?) {
            let ext = text(v.get("ChEMBL ID of Ligand"));
            let key = text(v.get("Ligand InChI Key"));
            if let (Some(ext), Some(key)) = (ext, key) {
                let matched:bool=conn.query_row("SELECT EXISTS(SELECT 1 FROM compound_identifiers x JOIN compound_identifiers k ON k.compound_id=x.compound_id WHERE x.namespace='ChEMBL' AND x.identifier=?1 AND k.namespace='InChIKey' AND k.identifier=?2)",params![ext,key],|r|r.get(0))?;
                if matched {
                    exact_reconciled.insert((ext.to_owned(), key.to_owned()));
                }
            }
        }
    }
    let compounds: Vec<(String, String, String)> = {
        let mut s=conn.prepare("SELECT c.id,COALESCE(c.preferred_name,''),ci.identifier FROM compounds c JOIN compound_identifiers ci ON ci.compound_id=c.id WHERE ci.namespace='InChIKey' ORDER BY ci.identifier,c.id")?;
        s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<Result<_, _>>()?
    };
    let mut blocks: BTreeMap<String, Vec<(String, String, String)>> = BTreeMap::new();
    for x in compounds {
        if let Some((block, _)) = x.2.split_once('-') {
            blocks.entry(block.into()).or_default().push(x);
        }
    }
    let mut ambiguous = Vec::new();
    let mut resolved = Vec::new();
    for (block, items) in blocks {
        let keys: std::collections::HashSet<_> = items.iter().map(|x| x.2.as_str()).collect();
        if keys.len() < 2 {
            continue;
        }
        let ids: Vec<_> = items.iter().map(|x| x.0.as_str()).collect();
        let mut has_relation = false;
        for i in 0..ids.len() {
            for j in (i + 1)..ids.len() {
                let found:bool=conn.query_row("SELECT EXISTS(SELECT 1 FROM compound_relationships WHERE (subject_compound_id=?1 AND object_compound_id=?2) OR (subject_compound_id=?2 AND object_compound_id=?1))",params![ids[i],ids[j]],|r|r.get(0))?;
                has_relation |= found;
            }
        }
        if has_relation {
            resolved.push((block, items));
        } else {
            ambiguous.push((block, items));
        }
    }
    let mut out = String::from(
        "# Compound Reconciliation Report\n\nGenerated from the local SQLite database. Identifiers and provenance remain source-specific; no compound rows were automatically fused by a connectivity-block match.\n\n",
    );
    out.push_str(&format!("- Distinct BindingDB compounds reconciled by exact ChEMBL ID and full InChIKey: **{}**\n- Ambiguous connectivity-block groups pending review: **{}**\n\n## Explicit source-backed relationships\n\n",exact_reconciled.len(),ambiguous.len()));
    if relationships.is_empty() {
        out.push_str("No typed relations are recorded.\n")
    } else {
        out.push_str("| Type | Relations |\n| --- | ---: |\n");
        for (kind, count) in relationships {
            out.push_str(&format!("| {kind} | {count} |\n"));
        }
    }
    out.push_str("\n## Ambiguous candidates\n\n");
    if ambiguous.is_empty() {
        out.push_str("None found.\n")
    } else {
        for (block, items) in ambiguous {
            out.push_str(&format!("### Connectivity block `{block}`\n\nDifferent full InChIKeys share this connectivity block, but no source-backed relation is recorded. Keep the records separate pending review.\n\n| Compound ID | Name | Full InChIKey |\n| --- | --- | --- |\n"));
            for (id, name, key) in items {
                out.push_str(&format!(
                    "| {id} | {} | {key} |\n",
                    if name.is_empty() {
                        "(no source name)"
                    } else {
                        &name
                    }
                ));
            }
            out.push('\n');
        }
    }
    out.push_str("## Connectivity groups resolved with explicit relations\n\n");
    if resolved.is_empty() {
        out.push_str("None.\n")
    } else {
        for (block, items) in resolved {
            out.push_str(&format!(
                "- `{block}`: {} records; explicit typed relation(s) retained in the database.\n",
                items.len()
            ));
        }
    }
    out.push_str("\nThis report is a review aid. A shared InChIKey connectivity block is not proof of enantiomerism, salt status, or biological relationship.\n");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;
    use serde_json::json;
    fn bundle() -> Value {
        json!({"captured_at":"2026-12-04","source_versions":{"ChEMBL":"37","ChEBI":"2026-12-04","PubMed":"2026-12-04"},"compounds":[
        {"source":"ChEMBL","source_id":"CHEMBL549","local_id":"CHEMBL549","name":"CITALOPRAM","inchi_key":"WSEQXVZVJXJVFP-UHFFFAOYSA-N","record":{"molecule_structures":{"standard_inchi_key":"WSEQXVZVJXJVFP-UHFFFAOYSA-N"}}},
        {"source":"ChEMBL","source_id":"CHEMBL399730","local_id":"CHEMBL399730","name":"(R)-CITALOPRAM","inchi_key":"WSEQXVZVJXJVFP-HXUWFJFHSA-N","record":{"molecule_structures":{"standard_inchi_key":"WSEQXVZVJXJVFP-HXUWFJFHSA-N"}}},
        {"source":"ChEMBL","source_id":"CHEMBL1508","local_id":"CHEMBL1508","name":"ESCITALOPRAM","inchi_key":"WSEQXVZVJXJVFP-FQEVSTJZSA-N","record":{"molecule_structures":{"standard_inchi_key":"WSEQXVZVJXJVFP-FQEVSTJZSA-N"}}},
        {"source":"ChEMBL","source_id":"CHEMBL3188993","local_id":"CHEMBL3188993","name":"QUETIAPINE FUMARATE","inchi_key":"ZTHJULTYCAQOIJ-WXXKFALUSA-N","record":{"molecule_structures":{"standard_inchi_key":"ZTHJULTYCAQOIJ-WXXKFALUSA-N"}}},
        {"source":"ChEBI","source_id":"CHEBI:188278","local_id":"CHEBI:188278","name":"Norquetiapine","inchi_key":"JLOAJISUHPIQOX-UHFFFAOYSA-N","record":{"default_structure":{"standard_inchi_key":"JLOAJISUHPIQOX-UHFFFAOYSA-N"}}}],"relationships":[
        {"source":"PubMed","source_record_id":"PMID:15160261","subject_source":"ChEMBL","subject_id":"CHEMBL549","object_source":"ChEMBL","object_id":"CHEMBL1508","relationship_type":"racemate","direction":"subject_to_object","reference":{"doi":"10.1007/s00213-004-1865-z","pmid":"15160261"}},
        {"source":"PubMed","source_record_id":"PMID:15160261","subject_source":"ChEMBL","subject_id":"CHEMBL549","object_source":"ChEMBL","object_id":"CHEMBL399730","relationship_type":"racemate","direction":"subject_to_object","reference":{"doi":"10.1007/s00213-004-1865-z","pmid":"15160261"}},
        {"source":"PubMed","source_record_id":"PMID:15160261","subject_source":"ChEMBL","subject_id":"CHEMBL1508","object_source":"ChEMBL","object_id":"CHEMBL399730","relationship_type":"enantiomer","direction":"symmetric","reference":{"doi":"10.1007/s00213-004-1865-z","pmid":"15160261"}},
        {"source":"ChEMBL","source_record_id":"CHEMBL3188993:parent_chembl_id","subject_source":"ChEMBL","subject_id":"CHEMBL3188993","object_source":"ChEMBL","object_id":"CHEMBL716","relationship_type":"salt","direction":"subject_to_object","record":{"parent_chembl_id":"CHEMBL716"}},
        {"source":"PubMed","source_record_id":"PMID:23739636","subject_source":"ChEMBL","subject_id":"CHEMBL716","object_source":"ChEBI","object_id":"CHEBI:188278","relationship_type":"metabolite","direction":"subject_to_object","reference":{"pmid":"23739636"}}]})
    }
    #[test]
    fn imports_source_backed_examples_without_fusing_stereo_and_forms() {
        let mut d = Database::open_in_memory().unwrap();
        let c = d.connection_mut();
        for (id, key, name) in [
            ("CHEMBL716", "URKOMYMAXPYINW-UHFFFAOYSA-N", "QUETIAPINE"),
            ("CHEMBL1508", "WSEQXVZVJXJVFP-FQEVSTJZSA-N", "ESCITALOPRAM"),
        ] {
            c.execute(
                "INSERT INTO compounds(id,preferred_name) VALUES(?1,?2)",
                params![id, name],
            )
            .unwrap();
            c.execute("INSERT INTO compound_identifiers(compound_id,namespace,identifier) VALUES(?1,'ChEMBL',?1)",[id]).unwrap();
            c.execute("INSERT INTO compound_identifiers(compound_id,namespace,identifier) VALUES(?1,'InChIKey',?2)",params![id,key]).unwrap();
        }
        let b = bundle();
        let r = import_evidence(&mut d, &b, "test").unwrap();
        assert_eq!(r.relationships_added, 5);
        assert_eq!(r.compounds_added, 4);
        let count: i64 = d
            .connection_mut()
            .query_row("SELECT COUNT(*) FROM compounds", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 6);
        assert!(import_evidence(&mut d, &b, "test").unwrap().idempotent_noop);
    }
    #[test]
    fn connectivity_block_candidates_are_reported_and_never_merged() {
        let mut d = Database::open_in_memory().unwrap();
        let b = bundle();
        import_evidence(&mut d, &b, "test").unwrap();
        let c = d.connection_mut();
        for (id, key) in [
            ("CHEMBL809", "VGKDLMBJGBXTGI-SJCJKPOMSA-N"),
            ("CHEMBL190573", "VGKDLMBJGBXTGI-UHFFFAOYSA-N"),
        ] {
            c.execute("INSERT INTO compounds(id) VALUES(?1)", [id])
                .unwrap();
            c.execute("INSERT INTO compound_identifiers(compound_id,namespace,identifier) VALUES(?1,'InChIKey',?2)",params![id,key]).unwrap();
        }
        let before: i64 = c
            .query_row("SELECT COUNT(*) FROM compounds", [], |r| r.get(0))
            .unwrap();
        let text = generate_report(&mut d).unwrap();
        let after: i64 = d
            .connection_mut()
            .query_row("SELECT COUNT(*) FROM compounds", [], |r| r.get(0))
            .unwrap();
        assert_eq!(before, after);
        assert!(text.contains("VGKDLMBJGBXTGI"));
        assert!(text.contains("pending review"));
    }
}
