use std::{env, time::Instant};

use openpharma_core::{database::Database, graph};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let database_path = args
        .next()
        .unwrap_or_else(|| "data/openpharma.sqlite".into());
    let database = Database::open(database_path)?;
    for (node_type, node_id) in [("compound", "CHEMBL716"), ("target", "CHEMBL231")] {
        for limit in [25, 50, 100, 250, 500] {
            let mut times = Vec::with_capacity(11);
            let mut result_size = (0, 0);
            let mut truncated = false;
            for _ in 0..11 {
                let start = Instant::now();
                let neighborhood =
                    graph::get_neighborhood(&database, node_type, node_id, 2, &[], limit)?;
                times.push(start.elapsed().as_micros());
                result_size = (neighborhood.nodes.len(), neighborhood.edges.len());
                truncated = neighborhood.truncated;
            }
            times.sort_unstable();
            println!(
                "{node_type}:{node_id} depth=2 limit={limit} nodes={} edges={} truncated={truncated} runs=11 p50={}us p95={}us max={}us",
                result_size.0, result_size.1, times[5], times[9], times[10]
            );
        }
    }
    Ok(())
}
