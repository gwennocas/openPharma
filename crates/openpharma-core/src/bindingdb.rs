use std::io::Read;

use csv::{ReaderBuilder, StringRecord};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::database::Database;

const TRANSFORM_VERSION: &str = "bindingdb-staff-tsv-v2";
const LICENSE: &str = "CC BY 4.0";
const MEASUREMENTS: &[(&str, &str)] = &[
    ("Ki (nM)", "Ki"),
    ("Kd (nM)", "Kd"),
    ("IC50 (nM)", "IC50"),
    ("EC50 (nM)", "EC50"),
    ("kon (M-1-s-1)", "kon"),
    ("koff (s-1)", "koff"),
];

#[derive(Debug, Error)]
pub enum BindingDbImportError {
    #[error("snapshot version must not be empty")]
    MissingRelease,
    #[error("TSV is missing required column: {0}")]
    MissingColumn(&'static str),
    #[error("invalid TSV: {0}")]
    Csv(#[from] csv::Error),
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
    #[error("failed to hash snapshot: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Default)]
pub struct BindingDbImportReport {
    pub run_id: Option<i64>,
    pub idempotent_noop: bool,
    pub records_seen: usize,
    pub records_imported: usize,
    pub observations: usize,
    pub possible_same_measurement_links: usize,
    pub rejected: Vec<String>,
}

/// Imports BindingDB's staff-curated-only TSV and preserves source values verbatim.
pub fn import_tsv<R: Read>(
    database: &mut Database,
    reader: R,
    release: &str,
    snapshot_sha256: &str,
) -> Result<BindingDbImportReport, BindingDbImportError> {
    if release.trim().is_empty() {
        return Err(BindingDbImportError::MissingRelease);
    }
    let mut tsv = ReaderBuilder::new()
        .delimiter(b'\t')
        .flexible(false)
        .from_reader(reader);
    let headers = tsv.headers()?.clone();
    for name in [
        "BindingDB Reactant_set_id",
        "Curation/DataSource",
        "ChEMBL ID of Ligand",
        "Article DOI",
        "PMID",
        "Target Source Organism According to Curator or DataSource",
        "pH",
        "Temp (C)",
        "Date in BindingDB",
        "UniProt (SwissProt) Primary ID of Target Chain 1",
    ] {
        header_index(&headers, name)?;
    }
    for (name, _) in MEASUREMENTS {
        header_index(&headers, name)?;
    }
    let connection = database.connection_mut();
    connection.execute("INSERT INTO source_snapshots (source_name,source_version,released_at,source_license,source_url) VALUES ('BindingDB',?1,'2026-11-29',?2,'https://bindingdb.org/rwd/bind/chemsearch/marvin/Download.jsp') ON CONFLICT(source_name,source_version) DO NOTHING",params![release,LICENSE])?;
    let snapshot_id: i64 = connection.query_row(
        "SELECT id FROM source_snapshots WHERE source_name='BindingDB' AND source_version=?1",
        [release],
        |r| r.get(0),
    )?;
    let transform_id = format!("{TRANSFORM_VERSION}:{snapshot_sha256}");
    let mut report = BindingDbImportReport::default();
    let mut already_run:Option<i64>=connection.query_row("SELECT id FROM import_runs WHERE snapshot_id=?1 AND transform_version=?2 AND status='completed'",params![snapshot_id,transform_id],|r|r.get(0)).optional()?;
    if let Some(run_id) = already_run {
        report.run_id = Some(run_id);
        report.idempotent_noop = true;
        report.possible_same_measurement_links = link_possible_duplicates(connection)?;
        return Ok(report);
    }
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute("INSERT INTO import_runs(snapshot_id,status,software_version,transform_version) VALUES(?1,'running','0.1.0',?2)",params![snapshot_id,transform_id])?;
    let run_id = tx.last_insert_rowid();
    report.run_id = Some(run_id);
    for row in tsv.records() {
        let row = row?;
        report.records_seen += 1;
        match import_row(&tx, run_id, &headers, &row, release, &mut report)? {
            true => report.records_imported += 1,
            false => {}
        }
    }
    tx.execute("UPDATE import_runs SET completed_at=CURRENT_TIMESTAMP,status='completed',records_seen=?1,records_imported=?2 WHERE id=?3",params![report.records_seen as i64,report.records_imported as i64,run_id])?;
    tx.commit()?;
    report.possible_same_measurement_links = link_possible_duplicates(connection)?;
    already_run = Some(run_id);
    report.run_id = already_run;
    Ok(report)
}

fn import_row(
    connection: &Connection,
    run_id: i64,
    headers: &StringRecord,
    row: &StringRecord,
    release: &str,
    report: &mut BindingDbImportReport,
) -> Result<bool, rusqlite::Error> {
    let get = |column: &str| -> Option<&str> {
        headers
            .iter()
            .position(|h| h == column)
            .and_then(|i| row.get(i))
            .map(str::trim)
            .filter(|s| !s.is_empty())
    };
    if get("Curation/DataSource") != Some("Curated from the literature by BindingDB") {
        return Ok(false);
    }
    let (Some(compound_id), Some(uniprot)) = (
        get("ChEMBL ID of Ligand"),
        get("UniProt (SwissProt) Primary ID of Target Chain 1"),
    ) else {
        return Ok(false);
    };
    let target_id: Option<String> = connection
        .query_row(
            "SELECT target_id FROM target_identifiers WHERE namespace='UniProt' AND identifier=?1",
            [uniprot],
            |r| r.get(0),
        )
        .optional()?;
    let compound_exists: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM compounds WHERE id=?1)",
        [compound_id],
        |r| r.get(0),
    )?;
    let Some(target_id) = target_id.filter(|_| compound_exists) else {
        return Ok(false);
    };
    let Some(rsid) = get("BindingDB Reactant_set_id") else {
        report
            .rejected
            .push("matching subset row is missing BindingDB Reactant_set_id".into());
        return Ok(false);
    };
    if get("Number of Protein Chains in Target (>1 implies a multichain complex)")
        .is_some_and(|n| n != "1")
    {
        return Ok(false);
    }
    let source_payload = record_json(headers, row);
    let raw_payload = Value::Object(source_payload).to_string();
    let digest = format!("{:x}", Sha256::digest(raw_payload.as_bytes()));
    let raw_key = format!("bindingdb:{release}:{rsid}");
    connection.execute("INSERT OR IGNORE INTO raw_source_records(import_run_id,source_record_id,raw_payload,payload_sha256) VALUES(?1,?2,?3,?4)",params![run_id,raw_key,raw_payload,digest])?;
    let raw_id: i64 = connection.query_row(
        "SELECT id FROM raw_source_records WHERE import_run_id=?1 AND source_record_id=?2",
        params![run_id, raw_key],
        |r| r.get(0),
    )?;
    let reference_id = insert_reference(connection, get("Article DOI"), get("PMID"))?;
    let mut supported_values = 0;
    let mut malformed_values = 0;
    for (column, metric) in MEASUREMENTS {
        let Some(raw_value) = get(column) else {
            continue;
        };
        let Some((value, qualifier)) = parse_measurement(raw_value) else {
            report.rejected.push(format!(
                "BindingDB record {rsid} has malformed {metric} value"
            ));
            malformed_values += 1;
            continue;
        };
        supported_values += 1;
        let unit = match *metric {
            "Ki" | "Kd" | "IC50" | "EC50" => Some("nM"),
            "kon" => Some("M-1-s-1"),
            "koff" => Some("s-1"),
            _ => None,
        };
        let key = format!("BindingDB:{release}:{rsid}:{metric}");
        let conditions=serde_json::json!({"pH":get("pH"),"temperature":get("Temp (C)"),"curation_date":get("Date in BindingDB")}).to_string();
        let inserted=connection.execute("INSERT OR IGNORE INTO observations(compound_id,target_id,original_value,original_unit,qualifier,metric,species,conditions,source_kind,reference_id,source_record_id,source_record_key) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,'experimental',?9,?10,?11)",params![compound_id,target_id,value,unit,qualifier,metric,get("Target Source Organism According to Curator or DataSource"),conditions,reference_id,raw_id,key])?;
        if inserted > 0 {
            report.observations += 1;
        }
    }
    if supported_values == 0 {
        if malformed_values == 0 {
            report.rejected.push(format!(
                "BindingDB record {rsid} has no supported affinity value"
            ));
        }
        return Ok(false);
    }
    Ok(true)
}

fn link_possible_duplicates(connection: &Connection) -> Result<usize, rusqlite::Error> {
    connection.execute("INSERT OR IGNORE INTO observation_relations(subject_observation_id,object_observation_id,relation_type,created_by) SELECT CASE WHEN b.id<c.id THEN b.id ELSE c.id END,CASE WHEN b.id<c.id THEN c.id ELSE b.id END,'possible_same_measurement','bindingdb-doi-pmid-compound-target-v1' FROM observations b JOIN raw_source_records br ON br.id=b.source_record_id JOIN import_runs bir ON bir.id=br.import_run_id JOIN source_snapshots bs ON bs.id=bir.snapshot_id AND bs.source_name='BindingDB' JOIN observations c ON c.compound_id=b.compound_id AND c.target_id=b.target_id AND c.id<>b.id JOIN raw_source_records cr ON cr.id=c.source_record_id JOIN import_runs cir ON cir.id=cr.import_run_id JOIN source_snapshots cs ON cs.id=cir.snapshot_id AND cs.source_name='ChEMBL' JOIN literature_references rb ON rb.id=b.reference_id JOIN literature_references rc ON rc.id=c.reference_id WHERE (rb.doi IS NOT NULL AND rc.doi IS NOT NULL AND lower(trim(rb.doi))=lower(trim(rc.doi))) OR (rb.pmid IS NOT NULL AND rc.pmid IS NOT NULL AND trim(rb.pmid)=trim(rc.pmid))",[])?;
    connection.query_row("SELECT changes()", [], |r| r.get(0))
}

fn insert_reference(
    connection: &Connection,
    doi: Option<&str>,
    pmid: Option<&str>,
) -> Result<Option<i64>, rusqlite::Error> {
    let doi = doi.map(normalize_doi);
    let pmid = pmid.map(|s| s.trim().trim_start_matches("PMID:").to_owned());
    if doi.is_none() && pmid.is_none() {
        return Ok(None);
    }
    if let Some(doi) = doi {
        if let Some(id) = connection
            .query_row(
                "SELECT id FROM literature_references WHERE doi=?1",
                [&doi],
                |r| r.get(0),
            )
            .optional()?
        {
            return Ok(Some(id));
        }
        if let Some(pmid) = pmid {
            if let Some((id, existing_doi)) = connection
                .query_row(
                    "SELECT id,doi FROM literature_references WHERE pmid=?1",
                    [&pmid],
                    |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?)),
                )
                .optional()?
            {
                if existing_doi.is_none() {
                    connection.execute(
                        "UPDATE literature_references SET doi=?1 WHERE id=?2",
                        params![doi, id],
                    )?;
                    return Ok(Some(id));
                }
                // A DOI/PMID conflict is not silently merged; keep the DOI and retain the
                // conflicting source PMID in the raw source payload.
                connection.execute("INSERT INTO literature_references(doi) VALUES(?1)", [&doi])?;
                return Ok(Some(connection.last_insert_rowid()));
            }
            connection.execute(
                "INSERT INTO literature_references(doi,pmid) VALUES(?1,?2)",
                params![doi, pmid],
            )?;
        } else {
            connection.execute("INSERT INTO literature_references(doi) VALUES(?1)", [&doi])?;
        }
        return Ok(Some(connection.last_insert_rowid()));
    }
    let pmid = pmid.unwrap();
    if let Some(id) = connection
        .query_row(
            "SELECT id FROM literature_references WHERE pmid=?1",
            [&pmid],
            |r| r.get(0),
        )
        .optional()?
    {
        return Ok(Some(id));
    }
    connection.execute("INSERT INTO literature_references(pmid) VALUES(?1)", [pmid])?;
    Ok(Some(connection.last_insert_rowid()))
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
fn parse_measurement(value: &str) -> Option<(String, Option<String>)> {
    let value = value.trim();
    let (qualifier, number) = if let Some(s) = value.strip_prefix("<=") {
        (Some("<="), s)
    } else if let Some(s) = value.strip_prefix(">=") {
        (Some(">="), s)
    } else if let Some(s) = value.strip_prefix('<') {
        (Some("<"), s)
    } else if let Some(s) = value.strip_prefix('>') {
        (Some(">"), s)
    } else if let Some(s) = value.strip_prefix('~') {
        (Some("~"), s)
    } else {
        (None, value)
    };
    let number = number.trim();
    number.parse::<f64>().ok().filter(|n| n.is_finite())?;
    Some((number.into(), qualifier.map(str::to_owned)))
}
fn header_index(headers: &StringRecord, name: &'static str) -> Result<usize, BindingDbImportError> {
    headers
        .iter()
        .position(|h| h == name)
        .ok_or(BindingDbImportError::MissingColumn(name))
}
fn record_json(headers: &StringRecord, row: &StringRecord) -> Map<String, Value> {
    headers
        .iter()
        .zip(row.iter())
        .map(|(h, v)| (h.to_owned(), Value::String(v.to_owned())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;
    use std::io::Cursor;

    fn tsv(rows: &str) -> String {
        let headers = [
            "BindingDB Reactant_set_id",
            "Curation/DataSource",
            "ChEMBL ID of Ligand",
            "Article DOI",
            "PMID",
            "Target Source Organism According to Curator or DataSource",
            "pH",
            "Temp (C)",
            "Date in BindingDB",
            "UniProt (SwissProt) Primary ID of Target Chain 1",
            "Number of Protein Chains in Target (>1 implies a multichain complex)",
            "Ki (nM)",
            "Kd (nM)",
            "IC50 (nM)",
            "EC50 (nM)",
            "kon (M-1-s-1)",
            "koff (s-1)",
        ];
        format!("{}\n{}", headers.join("\t"), rows)
    }
    fn seed(db: &mut Database) {
        let c = db.connection_mut();
        c.execute("INSERT INTO compounds(id) VALUES('CHEMBL716')", [])
            .unwrap();
        c.execute("INSERT INTO targets(id) VALUES('CHEMBL231')", [])
            .unwrap();
        c.execute("INSERT INTO target_identifiers(target_id,namespace,identifier) VALUES('CHEMBL231','UniProt','P35367')",[]).unwrap();
    }
    fn row(rsid: &str, curation: &str, doi: &str, value: &str) -> String {
        format!(
            "{rsid}\t{curation}\tCHEMBL716\t{doi}\t12345\tHomo sapiens\t7.4\t37 C\t2026-11-29\tP35367\t1\t{value}\t\t\t\t\t"
        )
    }

    #[test]
    fn preserves_value_unit_qualifier_and_is_idempotent() {
        let mut db = Database::open_in_memory().unwrap();
        seed(&mut db);
        let text = tsv(&row(
            "7",
            "Curated from the literature by BindingDB",
            "10.1000/test",
            "<= 12",
        ));
        let first = import_tsv(&mut db, Cursor::new(text.as_bytes()), "202612", "digest").unwrap();
        assert_eq!(first.observations, 1);
        let twice = import_tsv(&mut db, Cursor::new(text.as_bytes()), "202612", "digest").unwrap();
        assert!(twice.idempotent_noop);
        let got: (String, String, String, String) = db
            .connection_mut()
            .query_row(
                "SELECT original_value,original_unit,qualifier,metric FROM observations",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .unwrap();
        assert_eq!(got, ("12".into(), "nM".into(), "<=".into(), "Ki".into()));
    }

    #[test]
    fn links_positive_doi_and_pmid_match_but_not_unmatched_pair() {
        let mut db = Database::open_in_memory().unwrap();
        seed(&mut db);
        let c = db.connection_mut();
        c.execute("INSERT INTO source_snapshots(source_name,source_version,source_license,source_url) VALUES('ChEMBL','37','CC BY-SA 3.0','fixture')",[]).unwrap();
        let sid: i64 = c
            .query_row(
                "SELECT id FROM source_snapshots WHERE source_name='ChEMBL'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        c.execute(
            "INSERT INTO import_runs(snapshot_id,status) VALUES(?1,'completed')",
            [sid],
        )
        .unwrap();
        let rid = c.last_insert_rowid();
        c.execute("INSERT INTO raw_source_records(import_run_id,source_record_id,raw_payload) VALUES(?1,'activity:1','{}')",[rid]).unwrap();
        let raw: i64 = c.last_insert_rowid();
        c.execute(
            "INSERT INTO literature_references(doi,pmid) VALUES('10.1000/test','12345')",
            [],
        )
        .unwrap();
        let refid: i64 = c
            .query_row(
                "SELECT id FROM literature_references WHERE doi='10.1000/test'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        c.execute("INSERT INTO observations(compound_id,target_id,original_value,original_unit,metric,source_kind,reference_id,source_record_id,source_record_key) VALUES('CHEMBL716','CHEMBL231','1','nM','Ki','experimental',?1,?2,'chembl:one')",params![refid,raw]).unwrap();
        let text = tsv(&format!(
            "{}\n{}",
            row(
                "7",
                "Curated from the literature by BindingDB",
                "10.1000/test",
                "12"
            ),
            row(
                "8",
                "Curated from the literature by BindingDB",
                "10.2000/other",
                "30"
            )
        ));
        let report =
            import_tsv(&mut db, Cursor::new(text.as_bytes()), "202612", "link-test").unwrap();
        assert_eq!(report.observations, 2);
        assert_eq!(report.possible_same_measurement_links, 1);
        let links: i64 = db
            .connection_mut()
            .query_row("SELECT COUNT(*) FROM observation_relations", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(links, 1);
    }

    #[test]
    fn rejects_malformed_or_nonstaff_rows_without_importing() {
        let mut db = Database::open_in_memory().unwrap();
        seed(&mut db);
        let text = tsv(&format!(
            "{}\n{}",
            row("x", "Curated from ChEMBL", "10.1000/x", "1"),
            row(
                "y",
                "Curated from the literature by BindingDB",
                "10.1000/y",
                "not numeric"
            )
        ));
        let report = import_tsv(
            &mut db,
            Cursor::new(text.as_bytes()),
            "202612",
            "bad-fixture",
        )
        .unwrap();
        assert_eq!(report.observations, 0);
        assert_eq!(report.records_imported, 0);
        assert_eq!(report.rejected.len(), 1);
    }
}
