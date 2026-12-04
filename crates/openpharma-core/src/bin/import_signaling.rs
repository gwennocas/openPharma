use std::{env, error::Error, fs, path::PathBuf};

use openpharma_core::{database::Database, signaling};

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
                    "Usage: import-signaling --snapshot <signaling-facts.json> --database <openpharma.sqlite>"
                );
                return Ok(());
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    let snapshot_path = snapshot_path.ok_or("--snapshot is required")?;
    let database_path = database_path.ok_or("--database is required")?;
    let snapshot: serde_json::Value = serde_json::from_slice(&fs::read(snapshot_path)?)?;
    let mut database = Database::open(database_path)?;
    let report = signaling::import_snapshot(&mut database, &snapshot)?;
    if report.idempotent_noop {
        println!("Signaling snapshot already imported; no events added.");
    } else {
        println!(
            "Signaling import: {} pathways, {} targets reconciled by UniProt, {} attributed events.",
            report.pathways_imported, report.targets_resolved, report.edges_imported
        );
    }
    Ok(())
}
