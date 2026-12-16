//! How a whole node holds up as its realm grows to thousands of live
//! cells: the node a machine takes, run as its own process over a home
//! of its own, with stand-in cells that are real to it and call no
//! model, a recorded day's traffic played to them scaled to their
//! number, and each part's time and memory read against a bound a
//! person or a cell would feel.
//!
//! The other benches time one part alone against a made-up answer.
//! This one stands the parts up together, since what breaks first at
//! thousands of cells is where two of them meet. For each size asked:
//!
//! - a home is laid in a temporary folder: every cell's presence, as a
//!   harness writes one and sized as live ones are, the quest each
//!   works on, and the messages a node of that size would hold as it
//!   starts;
//! - the node is started there, in a realm of its own that nothing
//!   crosses into, and timed until it answers;
//! - every cell opens the watch a session keeps, hearing every group;
//! - for `--hold` seconds the day's traffic is written into the mesh's
//!   folders as sessions write it and presences change as live ones
//!   do, while the views a person reads and the lists a need is routed
//!   by are asked again and again;
//! - the node is stopped, and each measure is said beside its bound.
//!
//! What it does not exercise is said with every run ([`bounds::LEFT`]):
//! it is one machine's node, with no link to another, and its cells
//! are files and watches, with no harness behind them.
//!
//! ```sh
//! nix develop -c cargo bench --bench grown -- \
//!   --cells 500,2000,15000 --hold 3600 --out grown.json
//! ```

mod bounds;
mod cells;
mod day;
mod hearing;
mod home;
mod views;

use std::error::Error;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use clap::Parser;

use bounds::{Measure, Step};
use day::Day;

/// What to measure.
#[derive(Parser)]
struct Asked {
    /// How many cells each realm measured holds, apart by commas.
    #[arg(long, value_delimiter = ',', default_value = "500")]
    cells: Vec<usize>,
    /// For how many seconds each realm is held under the day's traffic.
    #[arg(long, default_value_t = 60)]
    hold: u64,
    /// Where the result is written whole, as JSON, beside the table
    /// printed.
    #[arg(long)]
    out: Option<PathBuf>,
    /// The `mycelium` to run, if not the one built beside this.
    #[arg(long)]
    mycelium: Option<PathBuf>,
    /// Where each realm's home is made, if not the system's temporary
    /// folder: a short path, since the node's socket goes beneath it.
    #[arg(long)]
    folder: Option<PathBuf>,
    /// A day of the mesh as counts alone, as JSON, if not the day
    /// written into this bench ([`Day::recorded`]).
    #[arg(long)]
    day: Option<PathBuf>,
    /// How many threads the cells' watches are read on.
    #[arg(long, default_value_t = 8)]
    readers: usize,
    /// Keep each realm's home once measured, and say where it is.
    #[arg(long)]
    keep: bool,
    /// Given by `cargo bench` to every bench, and taken for nothing.
    #[arg(long, hide = true)]
    bench: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let asked = Asked::parse();
    if asked.cells.contains(&0) || asked.hold == 0 || asked.readers == 0 {
        return Err("cells, hold and readers must each be at least 1".into());
    }
    let mycelium = asked
        .mycelium
        .clone()
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_mycelium")));
    let day = match &asked.day {
        Some(file) => Day::read(file)?,
        None => Day::recorded(),
    };
    // Every cell's watch is a file open here, as it is in the node,
    // which raises its own limit the same way.
    if let Err(error) = mycelium::open_files::raise() {
        println!("open files: the soft limit stays, as {error}");
    }
    let mut steps = Vec::new();
    for &cells in &asked.cells {
        println!("{cells} cells: {}", bounds::load());
        // A size that can't be held at all is the first thing that
        // failed there, and is counted as one, not lost with the run.
        let step = measured(&asked, &mycelium, &day, cells).unwrap_or_else(|why| Step {
            cells,
            measures: vec![
                Measure::said("rig", "the realm could not be held", 1.0, "")
                    .within(
                        0.0,
                        "a realm that can't be held has no part inside its bound",
                    )
                    .noted(why.to_string()),
            ],
        });
        step.print();
        let failed = step.failed();
        steps.push(step);
        // Written after each size, so a later one that ends the run
        // loses nothing measured before it.
        if let Some(out) = &asked.out {
            bounds::write(out, &mycelium, &day, asked.hold, &steps)?;
        }
        if failed {
            break;
        }
    }
    bounds::print_count(&steps, asked.hold);
    if let Some(out) = &asked.out {
        println!("written whole to {}", out.display());
    }
    Ok(())
}

/// One realm of `cells` cells, laid, started, held and stopped.
fn measured(
    asked: &Asked,
    mycelium: &std::path::Path,
    day: &Day,
    cells: usize,
) -> Result<Step, Box<dyn Error>> {
    let mut measures = Vec::new();
    let laying = Instant::now();
    let home = home::Home::laid(asked.folder.as_deref())?;
    let mut realm = cells::Realm::laid(&home, cells, day)?;
    measures.push(Measure::said(
        "rig",
        "home laid",
        laying.elapsed().as_secs_f64(),
        "s",
    ));

    let node = home::Node::started(&home, mycelium, cells)?;
    measures.push(node.took_to_answer());

    let start = Instant::now();
    let hearing = hearing::Hearing::begun(&home.socket(), &realm, asked.readers, start)?;
    measures.extend(hearing.opened(cells)?);

    let done = Arc::new(AtomicBool::new(false));
    let viewing = {
        let (home, mycelium, done) = (home.clone(), mycelium.to_path_buf(), Arc::clone(&done));
        let (network, cell) = (cells::Realm::busiest(), realm.address(cells / 2));
        thread::spawn(move || views::asked_until(&home, &mycelium, &network, &cell, &done))
    };
    let sampling = {
        let (pid, done) = (node.pid(), Arc::clone(&done));
        thread::spawn(move || home::sampled_until(pid, &done))
    };
    let hold = Duration::from_secs(asked.hold);
    let played = day::played(&mut realm, day, hold, start, &hearing);
    // What was written last is given a while to be heard before the
    // count of what was lost is read. The views and the sampling end
    // with the hold, however it ended.
    let ended = played.map(|played| {
        let lost = hearing.settled(&played, Duration::from_secs(10));
        (played, lost)
    });
    done.store(true, Ordering::Relaxed);
    let (played, lost) = ended?;
    measures.extend(played.measures(asked.hold));
    measures.extend(hearing.measures(&played, lost));
    measures.extend(
        sampling
            .join()
            .map_err(|_| "the node's sampling panicked")?
            .measures(),
    );
    measures.extend(viewing.join().map_err(|_| "the views panicked")?);
    measures.push(node.stopped()?);
    drop(hearing);
    if asked.keep {
        println!("kept: {}", home.kept().display());
    }
    Ok(Step { cells, measures })
}
