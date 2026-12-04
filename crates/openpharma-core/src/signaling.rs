use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use thiserror::Error;
use ts_rs::TS;

use crate::database::Database;

const TRANSFORM_VERSION: &str = "curated-signaling-v1";
const EVIDENCE_TYPES: &[&str] = &["curated_target_annotation", "curated_pathway_event"];

#[derive(Debug, Error)]
pub enum SignalingImportError {
    #[error("signaling snapshot is malformed or missing source attribution")]
    InvalidSnapshot,
    #[error(
        "signaling snapshot did not resolve any pathway to an imported target by UniProt accession"
    )]
    NoTargetsResolved,
    #[error("database import failed: {0}")]
    Database(#[from] rusqlite::Error),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SignalingImportReport {
    pub pathways_imported: usize,
    pub targets_resolved: usize,
    pub edges_imported: usize,
    pub idempotent_noop: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SourceDefinition {
    name: String,
    version: String,
    license: String,
    source_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SourceReference {
    name: String,
    record_id: String,
    source_url: String,
    references: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SignalingEdgeInput {
    key: String,
    ordinal: u32,
    branch: String,
    from_entity: String,
    to_entity: String,
    relation: String,
    evidence_type: String,
    tissue: Option<String>,
    context_note: Option<String>,
    source: SourceReference,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PathwayInput {
    key: String,
    target_uniprot: String,
    pathway_name: String,
    ligand_name: Option<String>,
    organism: String,
    tissue: Option<String>,
    context_note: Option<String>,
    scope_note: String,
    edges: Vec<SignalingEdgeInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    snapshot_version: String,
    sources: Vec<SourceDefinition>,
    pathways: Vec<PathwayInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct SignalingEdgeDetail {
    pub ordinal: u32,
    pub branch: String,
    pub from_entity: String,
    pub to_entity: String,
    pub relation: String,
    pub evidence_type: String,
    pub tissue: Option<String>,
    pub context_note: Option<String>,
    pub source: String,
    pub source_record_id: String,
    pub source_url: String,
    pub source_snapshot_version: String,
    pub references: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct SignalingPathwayDetail {
    pub pathway_key: String,
    pub pathway_name: String,
    pub ligand_name: Option<String>,
    pub organism: String,
    pub tissue: Option<String>,
    pub context_note: Option<String>,
    pub scope_note: String,
    pub edges: Vec<SignalingEdgeDetail>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct TargetSignalingCatalogEntry {
    pub target_id: String,
    pub target_name: Option<String>,
    pub pathways: Vec<SignalingPathwayDetail>,
}

pub fn import_snapshot(
    database: &mut Database,
    snapshot_value: &Value,
) -> Result<SignalingImportReport, SignalingImportError> {
    let snapshot: Snapshot = serde_json::from_value(snapshot_value.clone())
        .map_err(|_| SignalingImportError::InvalidSnapshot)?;
    if snapshot.snapshot_version.is_empty()
        || snapshot.sources.is_empty()
        || snapshot.pathways.is_empty()
        || snapshot.sources.iter().any(|s| {
            s.name.is_empty()
                || s.version.is_empty()
                || s.license.is_empty()
                || s.source_url.is_empty()
        })
        || snapshot.pathways.iter().any(|p| {
            p.key.is_empty()
                || p.target_uniprot.is_empty()
                || p.pathway_name.is_empty()
                || p.organism.is_empty()
                || p.scope_note.is_empty()
                || p.edges.is_empty()
        })
    {
        return Err(SignalingImportError::InvalidSnapshot);
    }
    let sources: std::collections::HashMap<&str, &SourceDefinition> = snapshot
        .sources
        .iter()
        .map(|s| (s.name.as_str(), s))
        .collect();
    if sources.len() != snapshot.sources.len() {
        return Err(SignalingImportError::InvalidSnapshot);
    }
    for pathway in &snapshot.pathways {
        let mut edge_keys = std::collections::HashSet::new();
        let mut positions = std::collections::HashSet::new();
        for edge in &pathway.edges {
            if edge.key.is_empty()
                || edge.branch.is_empty()
                || edge.from_entity.is_empty()
                || edge.to_entity.is_empty()
                || edge.relation.is_empty()
                || !EVIDENCE_TYPES.contains(&edge.evidence_type.as_str())
                || !edge_keys.insert(&edge.key)
                || !positions.insert((edge.ordinal, &edge.branch))
                || edge.source.record_id.is_empty()
                || edge.source.source_url.is_empty()
                || edge.source.references.is_empty()
                || edge.source.references.iter().any(String::is_empty)
                || !sources.contains_key(edge.source.name.as_str())
            {
                return Err(SignalingImportError::InvalidSnapshot);
            }
        }
    }
    let canonical = serde_json::to_vec(snapshot_value).expect("JSON value serializes");
    let digest = format!("{:x}", Sha256::digest(canonical));
    let transform = format!("{TRANSFORM_VERSION}:{digest}");
    let connection = database.connection_mut();
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;

    let mut snapshot_ids = std::collections::HashMap::new();
    let mut run_ids = std::collections::HashMap::new();
    for source in &snapshot.sources {
        transaction.execute(
            "INSERT INTO source_snapshots(source_name,source_version,released_at,source_license,source_url) VALUES(?1,?2,?3,?4,?5) ON CONFLICT(source_name,source_version) DO NOTHING",
            params![source.name, source.version, snapshot.snapshot_version, source.license, source.source_url],
        )?;
        let snapshot_id: i64 = transaction.query_row(
            "SELECT id FROM source_snapshots WHERE source_name=?1 AND source_version=?2",
            params![source.name, source.version],
            |row| row.get(0),
        )?;
        if transaction.query_row("SELECT EXISTS(SELECT 1 FROM import_runs WHERE snapshot_id=?1 AND transform_version=?2 AND status='completed')", params![snapshot_id,transform], |row| row.get::<_,bool>(0))? {
            transaction.rollback()?;
            return Ok(SignalingImportReport { idempotent_noop: true, ..Default::default() });
        }
        snapshot_ids.insert(source.name.as_str(), snapshot_id);
        transaction.execute("INSERT INTO import_runs(snapshot_id,status,software_version,transform_version,records_seen) VALUES(?1,'running',?2,?3,0)", params![snapshot_id,env!("CARGO_PKG_VERSION"),transform])?;
        run_ids.insert(source.name.as_str(), transaction.last_insert_rowid());
    }

    let mut report = SignalingImportReport::default();
    for pathway in &snapshot.pathways {
        let target_id: Option<String> = transaction.query_row(
            "SELECT target_id FROM target_identifiers WHERE namespace='UniProt' AND identifier=?1",
            [&pathway.target_uniprot], |row| row.get(0),
        ).optional()?;
        let Some(target_id) = target_id else {
            continue;
        };
        let target_id = target_id;
        transaction.execute(
            "INSERT INTO signaling_pathways(target_id,pathway_key,pathway_name,ligand_name,organism,tissue,context_note,scope_note,source_snapshot_version) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9) ON CONFLICT(target_id,pathway_key) DO UPDATE SET pathway_name=excluded.pathway_name,ligand_name=excluded.ligand_name,organism=excluded.organism,tissue=excluded.tissue,context_note=excluded.context_note,scope_note=excluded.scope_note,source_snapshot_version=excluded.source_snapshot_version",
            params![target_id,pathway.key,pathway.pathway_name,pathway.ligand_name,pathway.organism,pathway.tissue,pathway.context_note,pathway.scope_note,snapshot.snapshot_version],
        )?;
        let pathway_id: i64 = transaction.query_row(
            "SELECT id FROM signaling_pathways WHERE target_id=?1 AND pathway_key=?2",
            params![target_id, pathway.key],
            |row| row.get(0),
        )?;
        let mut imported_edges = 0;
        for edge in &pathway.edges {
            let source_def = sources[edge.source.name.as_str()];
            let run_id = run_ids[edge.source.name.as_str()];
            let metadata = json!({"sourceUrl":edge.source.source_url,"sourceVersion":source_def.version,"references":edge.source.references,"dataOnly":true});
            transaction.execute("INSERT INTO raw_source_records(import_run_id,source_record_id,raw_payload) VALUES(?1,?2,?3) ON CONFLICT(import_run_id,source_record_id) DO NOTHING", params![run_id,edge.source.record_id,metadata.to_string()])?;
            let record_id: i64 = transaction.query_row(
                "SELECT id FROM raw_source_records WHERE import_run_id=?1 AND source_record_id=?2",
                params![run_id, edge.source.record_id],
                |row| row.get(0),
            )?;
            let key = format!("{}:{}", pathway.key, edge.key);
            transaction.execute("INSERT INTO signaling_edges(pathway_id,edge_key,ordinal,branch,from_entity,to_entity,relation,evidence_type,tissue,context_note,reference_ids_json,source_record_id) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12) ON CONFLICT(edge_key) DO UPDATE SET pathway_id=excluded.pathway_id,ordinal=excluded.ordinal,branch=excluded.branch,from_entity=excluded.from_entity,to_entity=excluded.to_entity,relation=excluded.relation,evidence_type=excluded.evidence_type,tissue=excluded.tissue,context_note=excluded.context_note,reference_ids_json=excluded.reference_ids_json,source_record_id=excluded.source_record_id",
                params![pathway_id,key,edge.ordinal,edge.branch,edge.from_entity,edge.to_entity,edge.relation,edge.evidence_type,edge.tissue,edge.context_note,serde_json::to_string(&edge.source.references).expect("references serialize"),record_id])?;
            imported_edges += 1;
            report.edges_imported += 1;
        }
        if imported_edges > 0 {
            report.pathways_imported += 1;
            report.targets_resolved += 1;
        }
    }
    if report.targets_resolved == 0 {
        return Err(SignalingImportError::NoTargetsResolved);
    }
    for source in &snapshot.sources {
        let run_id = run_ids[source.name.as_str()];
        let count: i64 = transaction.query_row(
            "SELECT COUNT(*) FROM raw_source_records WHERE import_run_id=?1",
            [run_id],
            |row| row.get(0),
        )?;
        transaction.execute("UPDATE import_runs SET status='completed',completed_at=CURRENT_TIMESTAMP,records_seen=?1,records_imported=?1 WHERE id=?2", params![count,run_id])?;
    }
    transaction.commit()?;
    Ok(report)
}

pub fn get_target_signaling(
    database: &Database,
    target_id: &str,
) -> Result<Vec<SignalingPathwayDetail>, rusqlite::Error> {
    let mut pathway_stmt = database.connection().prepare("SELECT id,pathway_key,pathway_name,ligand_name,organism,tissue,context_note,scope_note FROM signaling_pathways WHERE target_id=?1 ORDER BY pathway_name,pathway_key")?;
    let pathways = pathway_stmt
        .query_map([target_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                SignalingPathwayDetail {
                    pathway_key: row.get(1)?,
                    pathway_name: row.get(2)?,
                    ligand_name: row.get(3)?,
                    organism: row.get(4)?,
                    tissue: row.get(5)?,
                    context_note: row.get(6)?,
                    scope_note: row.get(7)?,
                    edges: Vec::new(),
                },
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut details = Vec::with_capacity(pathways.len());
    for (pathway_id, mut pathway) in pathways {
        let mut edge_stmt = database.connection().prepare(r#"
            SELECT e.ordinal,e.branch,e.from_entity,e.to_entity,e.relation,e.evidence_type,e.tissue,e.context_note,
                s.source_name,rs.source_record_id,json_extract(rs.raw_payload,'$.sourceUrl'),s.source_version,e.reference_ids_json
            FROM signaling_edges e JOIN raw_source_records rs ON rs.id=e.source_record_id
            JOIN import_runs ir ON ir.id=rs.import_run_id JOIN source_snapshots s ON s.id=ir.snapshot_id
            WHERE e.pathway_id=?1 ORDER BY e.ordinal,e.branch
        "#)?;
        pathway.edges = edge_stmt
            .query_map([pathway_id], |row| {
                let references: String = row.get(12)?;
                let references = serde_json::from_str(&references).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        12,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?;
                Ok(SignalingEdgeDetail {
                    ordinal: row.get(0)?,
                    branch: row.get(1)?,
                    from_entity: row.get(2)?,
                    to_entity: row.get(3)?,
                    relation: row.get(4)?,
                    evidence_type: row.get(5)?,
                    tissue: row.get(6)?,
                    context_note: row.get(7)?,
                    source: row.get(8)?,
                    source_record_id: row.get(9)?,
                    source_url: row.get(10)?,
                    source_snapshot_version: row.get(11)?,
                    references,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        details.push(pathway);
    }
    Ok(details)
}

pub fn get_signaling_catalog(
    database: &Database,
) -> Result<Vec<TargetSignalingCatalogEntry>, rusqlite::Error> {
    let mut target_stmt = database.connection().prepare("SELECT DISTINCT t.id,t.preferred_name FROM signaling_pathways p JOIN targets t ON t.id=p.target_id ORDER BY lower(COALESCE(t.preferred_name,t.id)),t.id")?;
    let targets = target_stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    targets
        .into_iter()
        .map(|(target_id, target_name)| {
            Ok(TargetSignalingCatalogEntry {
                pathways: get_target_signaling(database, &target_id)?,
                target_id,
                target_name,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn setup() -> Database {
        let mut database = Database::open_in_memory().unwrap();
        database.connection_mut().execute("INSERT INTO targets(id,preferred_name,organism) VALUES('CHEMBL231','Histamine H1 receptor','Homo sapiens')", []).unwrap();
        database.connection_mut().execute("INSERT INTO target_identifiers(target_id,namespace,identifier) VALUES('CHEMBL231','UniProt','P35367')", []).unwrap();
        database
    }

    fn fixture() -> Value {
        json!({"snapshotVersion":"curated-review-2026-12-04","sources":[
        {"name":"IUPHAR/BPS Guide to PHARMACOLOGY","version":"reviewed 2026-12-04","license":"ODbL 1.0; contents CC BY-SA 4.0","sourceUrl":"https://www.guidetopharmacology.org/GRAC/ObjectDisplayForward?objectId=262"},
        {"name":"Reactome","version":"reviewed 2026-12-04; release not reported on reviewed page","license":"CC0 1.0","sourceUrl":"https://reactome.org/content/detail/R-HSA-416476"}],
        "pathways":[{"key":"HRH1_GQ_PLC_HUMAN","targetUniprot":"P35367","pathwayName":"Histamine H1 receptor: Gq/11–PLC signaling","ligandName":"Histamine","organism":"Homo sapiens","tissue":null,"contextNote":null,"scopeNote":"Curated cross-source educational synthesis: IUPHAR establishes human H1 receptor coupling; Reactome describes generic human downstream Gq/PLC events. Reactome does not label those events as H1-specific.","edges":[
            {"key":"histamine-h1","ordinal":0,"branch":"main","fromEntity":"Histamine","toEntity":"Histamine H1 receptor","relation":"endogenous ligand activates receptor","evidenceType":"curated_target_annotation","tissue":null,"contextNote":"Tissue and assay context not specified for this family-level statement.","source":{"name":"IUPHAR/BPS Guide to PHARMACOLOGY","recordId":"histamine-family-33","sourceUrl":"https://www.guidetopharmacology.org/GRAC/FamilyIntroductionForward?familyId=33","references":["PMID:9311023"]}},
            {"key":"h1-gq11","ordinal":1,"branch":"main","fromEntity":"Histamine H1 receptor","toEntity":"Gq/G11 family","relation":"primary receptor coupling","evidenceType":"curated_target_annotation","tissue":null,"contextNote":"Human target-level primary transduction; this annotation does not specify a tissue or a ligand-specific bias assay.","source":{"name":"IUPHAR/BPS Guide to PHARMACOLOGY","recordId":"target-262-transduction","sourceUrl":"https://www.guidetopharmacology.org/GRAC/ObjectDisplayForward?objectId=262","references":["PMID:9311023"]}},
            {"key":"gq-plcb","ordinal":2,"branch":"main","fromEntity":"Gq/G11","toEntity":"Phospholipase C beta","relation":"activates","evidenceType":"curated_pathway_event","tissue":null,"contextNote":"Generic human Gq signaling event; linked after the IUPHAR H1 coupling annotation as a cross-source synthesis.","source":{"name":"Reactome","recordId":"R-HSA-416476","sourceUrl":"https://reactome.org/content/detail/R-HSA-416476","references":["PMID:19212139"]}},
            {"key":"plcb-ip3-dag","ordinal":3,"branch":"main","fromEntity":"PIP2","toEntity":"IP3 + DAG","relation":"PLC beta hydrolysis product formation","evidenceType":"curated_pathway_event","tissue":null,"contextNote":"Generic human PLC beta reaction; Reactome stable event R-HSA-114688.","source":{"name":"Reactome","recordId":"R-HSA-114688","sourceUrl":"https://reactome.org/content/detail/R-HSA-114688","references":["PMID:11015615"]}},
            {"key":"ip3-calcium","ordinal":4,"branch":"IP3 branch","fromEntity":"IP3","toEntity":"Calcium released from endoplasmic reticulum stores","relation":"binds IP3 receptor and mobilizes calcium","evidenceType":"curated_pathway_event","tissue":null,"contextNote":"Generic human PLC beta pathway event; downstream context depends on cell expression and conditions.","source":{"name":"Reactome","recordId":"R-HSA-112043","sourceUrl":"https://reactome.org/content/detail/R-HSA-112043","references":["PMID:16183910","PMID:1335363"]}},
            {"key":"dag-pkc","ordinal":4,"branch":"DAG branch","fromEntity":"DAG","toEntity":"Protein kinase C","relation":"activates","evidenceType":"curated_pathway_event","tissue":null,"contextNote":"Generic human PLC beta pathway description; not an H1-specific measured response.","source":{"name":"Reactome","recordId":"R-HSA-112043","sourceUrl":"https://reactome.org/content/detail/R-HSA-112043","references":["PMID:16183910","PMID:1335363"]}}
        ]}]})
    }

    #[test]
    fn imports_only_targets_reconciled_by_uniprot_and_preserves_each_edge_source() {
        let mut database = setup();
        let report = import_snapshot(&mut database, &fixture()).unwrap();
        assert_eq!(report.pathways_imported, 1);
        assert_eq!(report.targets_resolved, 1);
        assert_eq!(report.edges_imported, 6);
        let pathways = get_target_signaling(&database, "CHEMBL231").unwrap();
        assert_eq!(pathways.len(), 1);
        assert_eq!(pathways[0].edges.len(), 6);
        assert_eq!(pathways[0].edges[0].source_record_id, "histamine-family-33");
        assert_eq!(pathways[0].edges[2].source_record_id, "R-HSA-416476");
        assert!(
            pathways[0]
                .edges
                .iter()
                .any(|edge| edge.branch == "IP3 branch")
        );
        assert!(
            pathways[0]
                .edges
                .iter()
                .any(|edge| edge.branch == "DAG branch")
        );
        assert_eq!(pathways[0].edges[2].references, vec!["PMID:19212139"]);
        let target = crate::details::get_target_details(&database, "CHEMBL231", 0, 10).unwrap();
        assert_eq!(target.signaling_pathways.len(), 1);
        assert_eq!(
            get_signaling_catalog(&database).unwrap()[0].target_id,
            "CHEMBL231"
        );
        let repeated = import_snapshot(&mut database, &fixture()).unwrap();
        assert!(repeated.idempotent_noop);
    }

    #[test]
    fn rejects_unattributed_edges_and_does_not_fuzzy_match_targets() {
        let mut database = setup();
        let mut invalid = fixture();
        invalid["pathways"][0]["edges"][2]["source"]["references"] = json!([]);
        assert!(matches!(
            import_snapshot(&mut database, &invalid),
            Err(SignalingImportError::InvalidSnapshot)
        ));
        let mut unresolved = fixture();
        unresolved["pathways"][0]["targetUniprot"] = json!("P00000");
        assert!(matches!(
            import_snapshot(&mut database, &unresolved),
            Err(SignalingImportError::NoTargetsResolved)
        ));
        assert!(
            get_target_signaling(&database, "CHEMBL231")
                .unwrap()
                .is_empty()
        );
    }
}
