use std::{env, error::Error, fs, path::PathBuf};

use openpharma_core::{database::Database, ddi};

fn main() -> Result<(), Box<dyn Error>> {
    let mut snapshot_path = None;
    let mut database_path = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--snapshot" => snapshot_path = args.next().map(PathBuf::from),
            "--database" => database_path = args.next().map(PathBuf::from),
            "--help" | "-h" => {
                println!(
                    "Usage: import-ddi --snapshot <openfda-label-facts.json> --database <openpharma.sqlite>"
                );
                return Ok(());
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    let snapshot_path = snapshot_path.ok_or("--snapshot is required")?;
    let database_path = database_path.ok_or("--database is required")?;
    let snapshot: serde_json::Value = serde_json::from_slice(&fs::read(&snapshot_path)?)?;
    let digest = ddi::snapshot_sha256(&snapshot);
    let mut database = Database::open(database_path)?;
    let report = ddi::import_snapshot(&mut database, &snapshot, &digest)?;
    if report.idempotent_noop {
        println!(
            "DDI label snapshot already imported (run {}). No interactions added.",
            report.run_id.unwrap_or_default()
        );
    } else {
        println!(
            "openFDA interaction import run {}: {} label records seen, {} imported, {} interactions.",
            report.run_id.unwrap_or_default(),
            report.records_seen,
            report.records_imported,
            report.interactions
        );
    }
    Ok(())
}
