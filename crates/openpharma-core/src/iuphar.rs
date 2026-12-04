use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::database::Database;

const TRANSFORM_VERSION: &str = "iuphar-normalized-snapshot-v1";

#[derive(Debug, Error)]
pub enum IupharImportError {
    #[error("snapshot must declare a non-empty IUPHAR release")]
    MissingRelease,
    #[error("snapshot is missing an array: {0}")]
    MissingArray(&'static str),
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
}

#[derive(Debug, Default)]
pub struct IupharImportReport {
    pub run_id: Option<i64>,
    pub idempotent_noop: bool,
    pub targets: usize,
    pub synonyms: usize,
    pub genes: usize,
    pub endogenous_ligands: usize,
    pub observations: usize,
    pub rejected: Vec<String>,
}

/// Imports the documented normalized JSON snapshot. It can be captured from authenticated
/// GtoPdb API/download responses without storing credentials in the repository.
pub fn import_snapshot(
    database: &mut Database,
    snapshot: &Value,
    snapshot_sha256: &str,
) -> Result<IupharImportReport, IupharImportError> {
    let release = text(snapshot.get("release")).ok_or(IupharImportError::MissingRelease)?;
    let targets = snapshot
        .get("targets")
        .and_then(Value::as_array)
        .ok_or(IupharImportError::MissingArray("targets"))?;
    let connection = database.connection_mut();
    connection.execute(
        "INSERT INTO source_snapshots (source_name, source_version, released_at, source_license, source_url) VALUES ('IUPHAR/BPS Guide to PHARMACOLOGY', ?1, ?2, 'ODbL-1.0; CC-BY-SA-4.0', 'https://www.guidetopharmacology.org/') ON CONFLICT(source_name, source_version) DO NOTHING",
        params![release, text(snapshot.get("released_at"))],
    )?;
    let snapshot_id: i64 = connection.query_row(
        "SELECT id FROM source_snapshots WHERE source_name='IUPHAR/BPS Guide to PHARMACOLOGY' AND source_version=?1",
        [release], |row| row.get(0)
    )?;
    let transform_id = format!("{TRANSFORM_VERSION}:{snapshot_sha256}");
    if let Some(run_id) = connection.query_row(
        "SELECT id FROM import_runs WHERE snapshot_id=?1 AND transform_version=?2 AND status='completed'",
        params![snapshot_id, transform_id], |row| row.get(0)
    ).optional()? {
        return Ok(IupharImportReport { run_id: Some(run_id), idempotent_noop: true, ..Default::default() });
    }
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    transaction.execute(
        "INSERT INTO import_runs (snapshot_id, status, software_version, transform_version) VALUES (?1, 'running', '0.1.0', ?2)",
        params![snapshot_id, transform_id],
    )?;
    let run_id = transaction.last_insert_rowid();
    let mut report = IupharImportReport {
        run_id: Some(run_id),
        ..Default::default()
    };
    let mut seen = 0usize;
    for target in targets {
        seen += 1;
        let Some(iuphar_id) = text(target.get("iuphar_id")) else {
            report.rejected.push("target missing iuphar_id".into());
            continue;
        };
        let Some(uniprot) = text(target.get("uniprot_id")) else {
            report
                .rejected
                .push(format!("target {iuphar_id} missing uniprot_id"));
            continue;
        };
        let Some(name) = text(target.get("name")) else {
            report
                .rejected
                .push(format!("target {iuphar_id} missing name"));
            continue;
        };
        let raw = json!({"target": target});
        let raw_id = insert_raw(&transaction, run_id, &format!("target:{iuphar_id}"), &raw)?;
        let existing: Option<String> = transaction.query_row(
            "SELECT target_id FROM target_identifiers WHERE namespace='UniProt' AND identifier=?1",
            [uniprot], |row| row.get(0)
        ).optional()?;
        let target_id = existing.unwrap_or_else(|| format!("IUPHAR:{iuphar_id}"));
        transaction.execute(
            "INSERT INTO targets (id, preferred_name, target_type, organism) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(id) DO UPDATE SET preferred_name=COALESCE(targets.preferred_name, excluded.preferred_name), target_type=COALESCE(targets.target_type, excluded.target_type), organism=COALESCE(targets.organism, excluded.organism)",
            params![target_id, name, text(target.get("target_type")), text(target.get("organism"))],
        )?;
        transaction.execute(
            "INSERT OR IGNORE INTO target_identifiers (target_id, namespace, identifier) VALUES (?1, 'UniProt', ?2)",
            params![target_id, uniprot],
        )?;
        transaction.execute(
            "INSERT OR IGNORE INTO target_identifiers (target_id, namespace, identifier) VALUES (?1, 'IUPHAR', ?2)",
            params![target_id, iuphar_id],
        )?;
        transaction.execute(
            "INSERT INTO target_source_annotations (target_id, source_record_id, official_name, family_name, subtype_name) VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT(target_id, source_record_id) DO NOTHING",
            params![target_id, raw_id, name, text(target.get("family")), text(target.get("subtype"))],
        )?;
        report.targets += 1;
        if let Some(synonyms) = target.get("synonyms").and_then(Value::as_array) {
            for synonym in synonyms
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                transaction.execute("INSERT OR IGNORE INTO target_synonyms (target_id, synonym, source_record_id) VALUES (?1, ?2, ?3)", params![target_id, synonym, raw_id])?;
                report.synonyms += 1;
            }
        }
        if let Some(symbol) = text(target.get("gene_symbol")) {
            let gene_id = text(target.get("gene_id"))
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    format!(
                        "{}:{symbol}",
                        text(target.get("organism")).unwrap_or("unknown")
                    )
                });
            transaction.execute("INSERT INTO genes (id, symbol, organism) VALUES (?1, ?2, ?3) ON CONFLICT(id) DO UPDATE SET symbol=COALESCE(genes.symbol, excluded.symbol), organism=COALESCE(genes.organism, excluded.organism)", params![gene_id, symbol, text(target.get("organism"))])?;
            if let Some(hgnc_id) = text(target.get("hgnc_id")) {
                transaction.execute("INSERT OR IGNORE INTO gene_identifiers (gene_id, namespace, identifier) VALUES (?1, 'HGNC', ?2)", params![gene_id, hgnc_id])?;
            }
            transaction.execute("INSERT OR IGNORE INTO target_genes (target_id, gene_id, relation_type) VALUES (?1, ?2, 'encodes')", params![target_id, gene_id])?;
            report.genes += 1;
        }
        if let Some(ligands) = target.get("endogenous_ligands").and_then(Value::as_array) {
            for ligand in ligands {
                let Some(ligand_name) = text(ligand.get("name")) else {
                    report.rejected.push(format!(
                        "endogenous ligand for target {iuphar_id} missing name"
                    ));
                    continue;
                };
                let ligand_id = text(ligand.get("iuphar_id"));
                let ligand_raw = insert_raw(
                    &transaction,
                    run_id,
                    &format!("ligand:{}:{}", iuphar_id, ligand_id.unwrap_or(ligand_name)),
                    ligand,
                )?;
                transaction.execute("INSERT OR IGNORE INTO target_endogenous_ligands (target_id, source_ligand_id, preferred_name, relationship_type, source_record_id) VALUES (?1, ?2, ?3, ?4, ?5)", params![target_id, ligand_id, ligand_name, text(ligand.get("relationship_type")), ligand_raw])?;
                report.endogenous_ligands += 1;
            }
        }
        if let Some(affinities) = target.get("affinities").and_then(Value::as_array) {
            for affinity in affinities {
                seen += 1;
                let source_id = text(affinity.get("source_id"));
                let (Some(source_id), Some(compound_id), Some(metric)) = (
                    source_id,
                    text(affinity.get("compound_id")),
                    text(affinity.get("metric")),
                ) else {
                    report.rejected.push(format!(
                        "affinity for target {iuphar_id} missing source_id, compound_id, or metric"
                    ));
                    continue;
                };
                let compound_exists: bool = transaction.query_row(
                    "SELECT EXISTS(SELECT 1 FROM compounds WHERE id=?1)",
                    [compound_id],
                    |row| row.get(0),
                )?;
                if !compound_exists {
                    report.rejected.push(format!(
                        "affinity {source_id} references unknown compound {compound_id}"
                    ));
                    continue;
                }
                let value = text(affinity.get("value"));
                let unit = text(affinity.get("unit"));
                let qualifier = text(affinity.get("qualifier"));
                if value.is_none() && qualifier != Some("interval") {
                    report
                        .rejected
                        .push(format!("affinity {source_id} missing value"));
                    continue;
                }
                let aff_raw = insert_raw(
                    &transaction,
                    run_id,
                    &format!("affinity:{source_id}"),
                    affinity,
                )?;
                let reference_id = insert_reference(&transaction, affinity)?;
                let key = format!("IUPHAR:{release}:{source_id}");
                transaction.execute("INSERT OR IGNORE INTO observations (compound_id,target_id,original_value,original_lower_bound,original_upper_bound,original_unit,qualifier,metric,assay_type,species,conditions,source_kind,reference_id,source_record_id,source_record_key) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,'experimental',?12,?13,?14)", params![compound_id,target_id,value,text(affinity.get("lower_bound")),text(affinity.get("upper_bound")),unit,qualifier,metric,text(affinity.get("assay_type")),text(affinity.get("species")),affinity.get("conditions").map(Value::to_string),reference_id,aff_raw,key])?;
                report.observations += 1;
            }
        }
    }
    transaction.execute("UPDATE import_runs SET completed_at=CURRENT_TIMESTAMP,status='completed',records_seen=?1,records_imported=?2 WHERE id=?3", params![seen as i64, (report.targets+report.synonyms+report.genes+report.endogenous_ligands+report.observations) as i64, run_id])?;
    transaction.commit()?;
    Ok(report)
}

fn insert_raw(
    connection: &Connection,
    run_id: i64,
    id: &str,
    payload: &Value,
) -> Result<i64, rusqlite::Error> {
    let raw = payload.to_string();
    let digest = format!("{:x}", Sha256::digest(raw.as_bytes()));
    connection.execute("INSERT OR IGNORE INTO raw_source_records (import_run_id,source_record_id,raw_payload,payload_sha256) VALUES (?1,?2,?3,?4)", params![run_id,id,raw,digest])?;
    connection.query_row(
        "SELECT id FROM raw_source_records WHERE import_run_id=?1 AND source_record_id=?2",
        params![run_id, id],
        |row| row.get(0),
    )
}

fn insert_reference(
    connection: &Connection,
    record: &Value,
) -> Result<Option<i64>, rusqlite::Error> {
    let doi = text(record.get("doi")).map(normalize_doi);
    let pmid = text(record.get("pmid")).map(|v| {
        v.trim()
            .strip_prefix("PMID:")
            .unwrap_or(v.trim())
            .to_owned()
    });
    if doi.is_none() && pmid.is_none() {
        return Ok(None);
    }
    connection.execute(
        "INSERT OR IGNORE INTO literature_references (doi,pmid,title) VALUES (?1,?2,?3)",
        params![doi, pmid, text(record.get("title"))],
    )?;
    if let Some(doi) = doi {
        return connection
            .query_row(
                "SELECT id FROM literature_references WHERE doi=?1",
                [doi],
                |r| r.get(0),
            )
            .map(Some);
    }
    connection
        .query_row(
            "SELECT id FROM literature_references WHERE pmid=?1",
            [pmid.unwrap()],
            |r| r.get(0),
        )
        .map(Some)
}

fn normalize_doi(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .trim_start_matches("https://doi.org/")
        .trim_start_matches("http://doi.org/")
        .trim_start_matches("doi:")
        .to_owned()
}

fn text(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;
    use serde_json::json;

    fn fixture() -> Value {
        json!({"release":"2026.3","released_at":"2026-11-01","targets":[{
            "iuphar_id":"123","uniprot_id":"P35367","name":"Histamine H1 receptor",
            "target_type":"GPCR","organism":"Homo sapiens","family":"Histamine receptors",
            "subtype":"H1 receptor","gene_symbol":"HRH1","gene_id":"ENSG00000196639",
            "hgnc_id":"5182","synonyms":["H1 receptor","Histamine receptor 1"],
            "endogenous_ligands":[{"iuphar_id":"1234","name":"Histamine","relationship_type":"endogenous ligand"}],
            "affinities":[]
        }]})
    }

    #[test]
    fn reconciles_target_by_uniprot_and_imports_annotations_idempotently() {
        let mut db = Database::open_in_memory().unwrap();
        let c = db.connection_mut();
        c.execute(
            "INSERT INTO targets(id,preferred_name) VALUES('CHEMBL231','Histamine H1 receptor')",
            [],
        )
        .unwrap();
        c.execute("INSERT INTO target_identifiers(target_id,namespace,identifier) VALUES('CHEMBL231','UniProt','P35367')",[]).unwrap();
        let snapshot = fixture();
        let first = import_snapshot(&mut db, &snapshot, "fixture").unwrap();
        assert_eq!(first.targets, 1);
        assert!(!first.idempotent_noop);
        let c = db.connection_mut();
        let targets: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM targets WHERE id IN ('CHEMBL231','IUPHAR:123')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(targets, 1);
        let identifiers:i64=c.query_row("SELECT COUNT(*) FROM target_identifiers WHERE target_id='CHEMBL231' AND namespace IN ('UniProt','IUPHAR')",[],|r|r.get(0)).unwrap();
        assert_eq!(identifiers, 2);
        assert_eq!(
            c.query_row("SELECT COUNT(*) FROM target_endogenous_ligands", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap(),
            1
        );
        assert!(
            import_snapshot(&mut db, &snapshot, "fixture")
                .unwrap()
                .idempotent_noop
        );
        let synonyms: i64 = db
            .connection_mut()
            .query_row("SELECT COUNT(*) FROM target_synonyms", [], |r| r.get(0))
            .unwrap();
        assert_eq!(synonyms, 2);
    }

    #[test]
    fn creates_source_only_target_and_rejects_malformed_records() {
        let mut db = Database::open_in_memory().unwrap();
        let mut snapshot = fixture();
        snapshot["targets"]
            .as_array_mut()
            .unwrap()
            .push(json!({"iuphar_id":"bad"}));
        snapshot["targets"]
            .as_array_mut()
            .unwrap()
            .push(json!({"iuphar_id":"456","uniprot_id":"Q99999","name":"Source only target"}));
        let report = import_snapshot(&mut db, &snapshot, "other-fixture").unwrap();
        assert_eq!(report.targets, 2);
        assert_eq!(report.rejected.len(), 1);
        let id: String = db
            .connection_mut()
            .query_row("SELECT id FROM targets WHERE id='IUPHAR:456'", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(id, "IUPHAR:456");
    }

    #[test]
    fn affinity_is_imported_as_a_distinct_source_observation() {
        let mut db = Database::open_in_memory().unwrap();
        db.connection_mut()
            .execute("INSERT INTO compounds(id) VALUES('CHEMBL716')", [])
            .unwrap();
        let mut snapshot = fixture();
        snapshot["targets"][0]["affinities"] = json!([{"source_id":"itf:7","compound_id":"CHEMBL716","metric":"pKi","value":"7.2","unit":null,"qualifier":"~","doi":"https://doi.org/10.1000/Test"}]);
        let report = import_snapshot(&mut db, &snapshot, "affinity-fixture").unwrap();
        assert_eq!(report.observations, 1);
        let row: (String, String, String) = db
            .connection_mut()
            .query_row(
                "SELECT metric,original_value,qualifier FROM observations",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(row, ("pKi".into(), "7.2".into(), "~".into()));
    }
}
