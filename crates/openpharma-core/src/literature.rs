use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::{database::Database, details::ObservationDetail};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LiteratureError {
    #[error("reference not found: {0}")]
    NotFound(i64),
    #[error("metadata source identifiers do not match the local reference")]
    IdentifierMismatch,
    #[error("invalid metadata: {0}")]
    Invalid(String),
    #[error("literature query failed: {0}")]
    Database(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct LiteratureMetadata {
    pub doi: Option<String>,
    pub pmid: Option<String>,
    pub title: Option<String>,
    pub authors: Vec<String>,
    pub publication_year: Option<i32>,
    pub journal: Option<String>,
    pub volume: Option<String>,
    pub issue: Option<String>,
    pub pages: Option<String>,
    pub publication_types: Vec<String>,
    pub source_record_id: String,
    pub source_url: String,
    pub retrieved_at: String,
    pub license: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct LiteratureReferenceSummary {
    #[ts(type = "number")]
    pub id: i64,
    pub doi: Option<String>,
    pub pmid: Option<String>,
    pub title: Option<String>,
    pub authors: Vec<String>,
    pub publication_year: Option<i32>,
    pub journal: Option<String>,
    pub publication_types: Vec<String>,
    #[ts(type = "number")]
    pub linked_observation_count: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct LiteratureReferenceDetail {
    pub reference: LiteratureReferenceSummary,
    pub source_name: Option<String>,
    pub source_record_id: Option<String>,
    pub source_url: Option<String>,
    pub retrieved_at: Option<String>,
    pub observations: Vec<ObservationDetail>,
}

/// Parse Europe PMC's REST `resultList.result[0]` record. Abstracts are intentionally not retained.
pub fn parse_europe_pmc_record(
    value: &serde_json::Value,
) -> Result<LiteratureMetadata, LiteratureError> {
    let obj = value
        .as_object()
        .ok_or_else(|| LiteratureError::Invalid("record must be an object".into()))?;
    let get = |key: &str| {
        obj.get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    let nested = |path: &[&str]| {
        path.iter()
            .try_fold(value, |current, key| current.get(*key))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    let doi = get("doi");
    let pmid = get("pmid");
    if doi.is_none() && pmid.is_none() {
        return Err(LiteratureError::Invalid("record has no DOI or PMID".into()));
    }
    let authors = obj
        .get("authorList")
        .and_then(|v| v.get("author"))
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|a| {
                    a.get("fullName")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                })
                .collect()
        })
        .unwrap_or_default();
    let publication_types = obj
        .get("pubTypeList")
        .and_then(|v| v.get("pubType"))
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|v| {
                    v.as_str()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                })
                .collect()
        })
        .unwrap_or_default();
    let year = get("firstPublicationDate")
        .and_then(|d| d.get(..4).and_then(|y| y.parse().ok()))
        .or_else(|| get("pubYear").and_then(|y| y.parse().ok()));
    let record_id = get("id")
        .or_else(|| pmid.clone())
        .ok_or_else(|| LiteratureError::Invalid("record has no source record ID".into()))?;
    let source_url = format!(
        "https://europepmc.org/article/MED/{}",
        pmid.as_deref().unwrap_or(&record_id)
    );
    Ok(LiteratureMetadata {
        doi,
        pmid,
        title: get("title"),
        authors,
        publication_year: year,
        journal: nested(&["journalInfo", "journal", "title"]).or_else(|| get("journalTitle")),
        volume: nested(&["journalInfo", "volume"]).or_else(|| get("journalVolume")),
        issue: nested(&["journalInfo", "issue"]).or_else(|| get("issue")),
        pages: get("pageInfo"),
        publication_types,
        source_record_id: record_id,
        source_url,
        retrieved_at: String::new(),
        license: None,
    })
}

pub fn search_references(
    db: &Database,
    query: &str,
    year: Option<i32>,
    publication_type: Option<&str>,
) -> Result<Vec<LiteratureReferenceSummary>, LiteratureError> {
    let conn = db.connection();
    let q = format!("%{}%", query.trim());
    let mut stmt = conn.prepare(r#"
      SELECT r.id,r.doi,r.pmid,COALESCE(m.title,r.title),COALESCE(m.authors_json,'[]'),m.publication_year,m.journal,COALESCE(m.publication_types_json,'[]'),
        (SELECT COUNT(*) FROM observations o WHERE o.reference_id=r.id)
      FROM literature_references r LEFT JOIN literature_reference_metadata m ON m.reference_id=r.id
      WHERE (?1='' OR r.doi LIKE ?2 COLLATE NOCASE OR r.pmid LIKE ?2 OR COALESCE(m.title,r.title,'') LIKE ?2 COLLATE NOCASE
        OR COALESCE(m.authors_json,'') LIKE ?2 COLLATE NOCASE OR COALESCE(m.publication_types_json,'') LIKE ?2 COLLATE NOCASE
        OR EXISTS(SELECT 1 FROM observations o JOIN compounds c ON c.id=o.compound_id JOIN targets t ON t.id=o.target_id WHERE o.reference_id=r.id AND (c.preferred_name LIKE ?2 COLLATE NOCASE OR t.preferred_name LIKE ?2 COLLATE NOCASE OR COALESCE(o.activity_comment,'') LIKE ?2 COLLATE NOCASE)))
        AND (?3 IS NULL OR m.publication_year=?3) AND (?4 IS NULL OR EXISTS(SELECT 1 FROM json_each(COALESCE(m.publication_types_json,'[]')) WHERE value=?4))
      ORDER BY CASE WHEN r.pmid=?5 OR r.doi=?5 THEN 0 ELSE 1 END, lower(COALESCE(m.title,r.title,r.doi,r.pmid)),r.id LIMIT 200
    "#).map_err(db_err)?;
    stmt.query_map(
        params![query.trim(), q, year, publication_type, query.trim()],
        |row| {
            let authors: String = row.get(4)?;
            let types: String = row.get(7)?;
            Ok(LiteratureReferenceSummary {
                id: row.get(0)?,
                doi: row.get(1)?,
                pmid: row.get(2)?,
                title: row.get(3)?,
                authors: serde_json::from_str(&authors).unwrap_or_default(),
                publication_year: row.get(5)?,
                journal: row.get(6)?,
                publication_types: serde_json::from_str(&types).unwrap_or_default(),
                linked_observation_count: row.get::<_, i64>(8)?.max(0) as u64,
            })
        },
    )
    .map_err(db_err)?
    .collect::<Result<Vec<_>, _>>()
    .map_err(db_err)
}

pub fn get_reference(db: &Database, id: i64) -> Result<LiteratureReferenceDetail, LiteratureError> {
    let row = db.connection().query_row(r#"SELECT r.id,r.doi,r.pmid,COALESCE(m.title,r.title),COALESCE(m.authors_json,'[]'),m.publication_year,m.journal,COALESCE(m.publication_types_json,'[]'),(SELECT COUNT(*) FROM observations o WHERE o.reference_id=r.id),m.source_name,m.source_record_id,m.source_url,m.retrieved_at FROM literature_references r LEFT JOIN literature_reference_metadata m ON m.reference_id=r.id WHERE r.id=?1"#, [id], |r| {
      let a:String=r.get(4)?;let t:String=r.get(7)?;
      Ok((LiteratureReferenceSummary{id:r.get(0)?,doi:r.get(1)?,pmid:r.get(2)?,title:r.get(3)?,authors:serde_json::from_str(&a).unwrap_or_default(),publication_year:r.get(5)?,journal:r.get(6)?,publication_types:serde_json::from_str(&t).unwrap_or_default(),linked_observation_count:r.get::<_,i64>(8)?.max(0) as u64},r.get(9)?,r.get(10)?,r.get(11)?,r.get(12)?))
    }).optional().map_err(db_err)?.ok_or(LiteratureError::NotFound(id))?;
    let observations = crate::details::get_reference_observations(db, id)
        .map_err(|e| LiteratureError::Database(e.to_string()))?;
    Ok(LiteratureReferenceDetail {
        reference: row.0,
        source_name: row.1,
        source_record_id: row.2,
        source_url: row.3,
        retrieved_at: row.4,
        observations,
    })
}

pub fn save_metadata(
    db: &mut Database,
    id: i64,
    metadata: &LiteratureMetadata,
) -> Result<(), LiteratureError> {
    let (doi, pmid): (Option<String>, Option<String>) = db
        .connection()
        .query_row(
            "SELECT doi,pmid FROM literature_references WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(db_err)?
        .ok_or(LiteratureError::NotFound(id))?;
    if metadata
        .doi
        .as_ref()
        .is_some_and(|v| Some(v.as_str()) != doi.as_deref())
        || metadata
            .pmid
            .as_ref()
            .is_some_and(|v| Some(v.as_str()) != pmid.as_deref())
        || (metadata.doi.is_none() && metadata.pmid.is_none())
    {
        return Err(LiteratureError::IdentifierMismatch);
    }
    if !metadata.source_url.starts_with("https://europepmc.org/")
        || metadata.source_record_id.trim().is_empty()
        || metadata.retrieved_at.trim().is_empty()
    {
        return Err(LiteratureError::Invalid(
            "source URL, record ID, and retrieval time are required".into(),
        ));
    }
    db.connection().execute(r#"INSERT INTO literature_reference_metadata(reference_id,title,authors_json,publication_year,journal,volume,issue,pages,publication_types_json,source_name,source_record_id,source_url,retrieved_at,license) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,'Europe PMC',?10,?11,?12,?13) ON CONFLICT(reference_id) DO UPDATE SET title=excluded.title,authors_json=excluded.authors_json,publication_year=excluded.publication_year,journal=excluded.journal,volume=excluded.volume,issue=excluded.issue,pages=excluded.pages,publication_types_json=excluded.publication_types_json,source_record_id=excluded.source_record_id,source_url=excluded.source_url,retrieved_at=excluded.retrieved_at,license=excluded.license"#,
      params![id,metadata.title,serde_json::to_string(&metadata.authors).map_err(|e|LiteratureError::Invalid(e.to_string()))?,metadata.publication_year,metadata.journal,metadata.volume,metadata.issue,metadata.pages,serde_json::to_string(&metadata.publication_types).map_err(|e|LiteratureError::Invalid(e.to_string()))?,metadata.source_record_id,metadata.source_url,metadata.retrieved_at,metadata.license]).map_err(db_err)?;
    Ok(())
}

fn db_err(e: rusqlite::Error) -> LiteratureError {
    LiteratureError::Database(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Database {
        let mut db = Database::open_in_memory().unwrap();
        let c = db.connection_mut();
        c.execute(
            "INSERT INTO compounds(id,preferred_name) VALUES('C1','Quetiapine')",
            [],
        )
        .unwrap();
        c.execute(
            "INSERT INTO targets(id,preferred_name) VALUES('T1','Histamine H1 receptor')",
            [],
        )
        .unwrap();
        c.execute(
            "INSERT INTO literature_references(doi,pmid) VALUES('10.1000/test','12345')",
            [],
        )
        .unwrap();
        c.execute("INSERT INTO observations(compound_id,target_id,metric,source_kind,reference_id,activity_comment) VALUES('C1','T1','Ki','experimental',1,'competitive binding')",[]).unwrap();
        db
    }

    #[test]
    fn parses_europe_pmc_core_record_without_abstract_and_preserves_missing_fields() {
        let value = serde_json::json!({"id":"12345","pmid":"12345","doi":"10.1000/test","title":"H1 binding","authorList":{"author":[{"fullName":"A Author"}]},"pubYear":"2020","journalInfo":{"journal":{"title":"Journal"},"volume":"12","issue":"3"},"pageInfo":"4-9","pubTypeList":{"pubType":["Journal Article"]},"abstractText":"not retained"});
        let parsed = parse_europe_pmc_record(&value).unwrap();
        assert_eq!(parsed.title.as_deref(), Some("H1 binding"));
        assert_eq!(parsed.authors, vec!["A Author"]);
        assert_eq!(parsed.publication_year, Some(2020));
        assert_eq!(parsed.journal.as_deref(), Some("Journal"));
        assert_eq!(parsed.volume.as_deref(), Some("12"));
        assert_eq!(parsed.issue.as_deref(), Some("3"));
        assert!(
            !serde_json::to_string(&parsed)
                .unwrap()
                .contains("abstractText")
        );
        assert!(parse_europe_pmc_record(&serde_json::json!({"title":"No IDs"})).is_err());
    }

    #[test]
    fn local_search_and_detail_keep_reference_to_observations_and_missing_metadata_absent() {
        let db = fixture();
        let by_pmid = search_references(&db, "12345", None, None).unwrap();
        assert_eq!(by_pmid.len(), 1);
        assert_eq!(by_pmid[0].title, None);
        assert_eq!(
            search_references(&db, "Quetiapine", None, None)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            search_references(&db, "Histamine H1", None, None)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            search_references(&db, "competitive", None, None)
                .unwrap()
                .len(),
            1
        );
        let detail = get_reference(&db, 1).unwrap();
        assert_eq!(detail.observations.len(), 1);
        assert_eq!(detail.reference.linked_observation_count, 1);
        assert_eq!(
            get_reference(&db, 99).unwrap_err(),
            LiteratureError::NotFound(99)
        );
    }

    #[test]
    fn metadata_cache_requires_matching_identifiers_and_is_idempotent() {
        let mut db = fixture();
        let metadata = LiteratureMetadata {
            doi: Some("10.1000/test".into()),
            pmid: Some("12345".into()),
            title: Some("Title".into()),
            authors: vec!["A Author".into()],
            publication_year: Some(2020),
            journal: None,
            volume: None,
            issue: None,
            pages: None,
            publication_types: vec!["Journal Article".into()],
            source_record_id: "12345".into(),
            source_url: "https://europepmc.org/article/MED/12345".into(),
            retrieved_at: "2026-12-04T00:00:00Z".into(),
            license: None,
        };
        save_metadata(&mut db, 1, &metadata).unwrap();
        save_metadata(&mut db, 1, &metadata).unwrap();
        assert_eq!(
            search_references(&db, "Title", Some(2020), Some("Journal Article"))
                .unwrap()
                .len(),
            1
        );
        let mut wrong = metadata.clone();
        wrong.doi = Some("10.1000/other".into());
        assert_eq!(
            save_metadata(&mut db, 1, &wrong).unwrap_err(),
            LiteratureError::IdentifierMismatch
        );
        let detail = get_reference(&db, 1).unwrap();
        assert_eq!(detail.reference.title.as_deref(), Some("Title"));
    }
}
