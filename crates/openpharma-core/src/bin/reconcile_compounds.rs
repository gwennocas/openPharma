use std::{env, error::Error, fs, path::PathBuf};

use openpharma_core::{database::Database, reconciliation};
use serde_json::Value;
use sha2::{Digest, Sha256};

fn main() -> Result<(), Box<dyn Error>> {
    let mut evidence_path = None;
    let mut database_path = None;
    let mut report_path = PathBuf::from("docs/reconciliation-report.md");
    let mut rejection_path = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--evidence" => evidence_path = args.next().map(PathBuf::from),
            "--database" => database_path = args.next().map(PathBuf::from),
            "--report" => {
                report_path = args
                    .next()
                    .map(PathBuf::from)
                    .ok_or("missing path for --report")?
            }
            "--rejections" => rejection_path = args.next().map(PathBuf::from),
            "--help" | "-h" => {
                println!(
                    "Usage: reconcile-compounds --evidence <evidence.json> --database <openpharma.sqlite> [--report <reconciliation-report.md>] [--rejections <rejections.json>]"
                );
                return Ok(());
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    let evidence_path = evidence_path.ok_or("--evidence is required")?;
    let database_path = database_path.ok_or("--database is required")?;
    let bytes = fs::read(evidence_path)?;
    let bundle: Value = serde_json::from_slice(&bytes)?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    let mut database = Database::open(database_path)?;
    let result = reconciliation::import_evidence(&mut database, &bundle, &digest)?;
    if let Some(path) = rejection_path {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_vec_pretty(&result.rejected)?)?;
    }
    let report = reconciliation::generate_report(&mut database)?;
    if let Some(parent) = report_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&report_path, report)?;
    println!(
        "Compound reconciliation{}: {} source compounds, {} new compounds, {} exact-identity reconciliations, {} typed relationships, {} unresolved records. Report: {}",
        if result.idempotent_noop {
            " (evidence already imported)"
        } else {
            ""
        },
        result.compounds_seen,
        result.compounds_added,
        result.exact_identity_reconciliations,
        result.relationships_added,
        result.rejected.len(),
        report_path.display()
    );
    for rejection in result.rejected {
        eprintln!("Review needed: {rejection}");
    }
    Ok(())
}
