//! What a change to one presence costs the node, as every link reads
//! presence again on being told of it: one session rewrites its own, each
//! link's watch of the store tells it so, and each reads every presence,
//! as a link does to say again which sessions live here.
//!
//! The store holds `--presences` sessions, each owned by a process of its
//! own as this machine judges it, and `--links` clones of it each watch
//! its changes, as each of a node's links does. Each round rewrites one
//! presence, waits until every watch has told it, then times the reads
//! the links make between them. The median and slowest round are said,
//! with the machine's load as the bench starts.
//!
//! ```sh
//! nix develop -c cargo bench --bench presences -- --presences 200 --links 22
//! ```

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use clap::Parser;
use mycelium::store::folders::{self, Folders};
use mycelium::store::{Change, Changes, Store};
use serde_json::json;

/// How long a watch is waited on to tell a change before the bench gives
/// up on it.
const PATIENCE: Duration = Duration::from_secs(30);

/// What to measure.
#[derive(Parser)]
struct Asked {
    /// How many sessions' presences the store holds.
    #[arg(long, default_value_t = 200)]
    presences: usize,
    /// How many links watch the store and read it at each change.
    #[arg(long, default_value_t = 22)]
    links: usize,
    /// How many presences are rewritten, one a round.
    #[arg(long, default_value_t = 50)]
    rounds: usize,
    /// Given by `cargo bench` to every bench, and taken for nothing.
    #[arg(long, hide = true)]
    bench: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let asked = Asked::parse();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(measure(&asked))
}

async fn measure(asked: &Asked) -> Result<(), Box<dyn Error>> {
    let folder = tempfile::tempdir()?;
    let store = Folders::open(&folder.path().join("mesh"), &folder.path().join("claims"))?;
    let presence = folder.path().join("mesh/presence");
    fs::create_dir_all(&presence)?;
    for n in 0..asked.presences {
        write(&presence, n, 0)?;
    }
    let mut links: Vec<(Folders, Changes)> = (0..asked.links)
        .map(|_| Ok((store.clone(), store.changes()?)))
        .collect::<std::io::Result<_>>()?;
    // As each link reads presence once as it opens.
    for (store, _) in &links {
        store.presences();
    }
    let mut took = Vec::with_capacity(asked.rounds);
    for round in 0..asked.rounds {
        for (_, changes) in &mut links {
            while changes.changes.try_recv().is_ok() {}
        }
        write(&presence, round % asked.presences.max(1), round + 1)?;
        for (_, changes) in &mut links {
            tokio::time::timeout(PATIENCE, async {
                while changes.changes.recv().await != Some(Change::Presence) {}
            })
            .await?;
        }
        let reading = Instant::now();
        for (store, _) in &links {
            store.presences();
        }
        took.push(reading.elapsed());
    }
    took.sort();
    println!("{}", load());
    println!(
        "{:>9} {:>5} {:>6} {:>10} {:>11}",
        "presences", "links", "rounds", "median ms", "slowest ms"
    );
    println!(
        "{:>9} {:>5} {:>6} {:>10.2} {:>11.2}",
        asked.presences,
        asked.links,
        asked.rounds,
        millis(took.get(took.len() / 2).copied().unwrap_or_default()),
        millis(took.last().copied().unwrap_or_default()),
    );
    Ok(())
}

/// Writes session `n`'s presence whole, as a session writes its own, its
/// `round` moving what it says. Each is owned by this bench's own process
/// as it might have started at another tick, so each owner is judged on
/// its own, as each session's process is.
fn write(presence: &Path, n: usize, round: usize) -> std::io::Result<()> {
    let body = json!({
        "session": format!("s-{n:04}"),
        "title": format!("a session's title, round {round}"),
        "owner": {
            "pid": std::process::id(),
            "bootId": folders::boot_id(),
            "startTicks": n,
        },
    });
    let staged = presence.join(format!(".s-{n:04}.tmp"));
    fs::write(&staged, body.to_string())?;
    fs::rename(&staged, presence.join(format!("s-{n:04}.json")))
}

/// `took` in milliseconds.
fn millis(took: Duration) -> f64 {
    took.as_secs_f64() * 1000.0
}

/// The machine's load as this starts, since a figure is only as quiet as
/// the machine was.
fn load() -> String {
    fs::read_to_string("/proc/loadavg").map_or_else(
        |_| "load: unknown".to_owned(),
        |load| format!("load: {}", load.trim()),
    )
}
