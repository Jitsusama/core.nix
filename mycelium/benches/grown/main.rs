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
//! Asked how many cells a machine holds (`--a-machine`), the realm is
//! spread instead as thousands of cells would be ([`spread`]): a
//! worker's node for each machine, linked to the person's, the cells
//! speaking on their worker's socket.
//!
//! What it does not exercise is said with every run: alone it is one
//! machine's node with no link to another, spread it is every node on
//! the one machine with no network between them, and either way its
//! cells are files, connections and watches with no harness behind
//! them.
//!
//! ```sh
//! nix develop -c cargo bench --bench grown -- \
//!   --cells 500,2000,15000 --hold 3600 --out grown.json
//! ```

mod bounds;
mod cells;
mod crossed;
mod day;
mod hearing;
mod home;
mod passing;
mod spread;
mod views;
mod workers;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use clap::Parser;

use bounds::{Measure, Step};
use day::Day;

/// What a size with a measure past its bound does to the rest.
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum Past {
    /// It is the last measured: the count is known by then.
    Ends,
    /// The sizes after it are measured too, to read what else gives
    /// way above the count.
    Goes,
}

/// What a cell on a person's machine asks its watch for.
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum Watches {
    /// Every session with its messages, as each asked before a watch
    /// could ask for less: the measure a harness older than that
    /// leaves a node with.
    Sessions,
    /// Its messages alone, as a session by itself asks
    /// (`harness/lib/mesh/node-messages.ts`).
    Messages,
}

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
    /// Spread the realm over workers' machines, this many cells to
    /// each, every one linked to the person's node, which then holds
    /// no cell of its own. With none, every cell is on the person's.
    #[arg(long)]
    a_machine: Option<usize>,
    /// With `--a-machine`, how many of the workers named next after it
    /// each worker's node links itself, as machines made beside each
    /// other do. With none a worker links the person's node alone,
    /// and every word between two workers crosses that node.
    #[arg(long, default_value_t = 0, requires = "a_machine")]
    beside: usize,
    /// With `--beside`, how each worker's node is given the workers
    /// it dials: as lines of a file of SSH links, as a fleet's workers
    /// are given each other, or as a provider's program, as a maker
    /// is given its workers and no machine of a fleet another.
    #[arg(long, value_enum, default_value_t = spread::By::Lines, requires = "a_machine")]
    beside_by: spread::By,
    /// With `--a-machine`, how many cells come each minute for each
    /// thousand held, each on a worker and gone a minute later, as
    /// sessions start and end. With none no cell comes or goes while
    /// a realm is held.
    #[arg(long, default_value_t = 0.0, requires = "a_machine")]
    passing: f64,
    /// Have every cell on the person's machine keep a feed of sessions
    /// beside its watch, as a conversation a host holds does. With
    /// none each keeps its watch alone, as a session by itself does.
    #[arg(long)]
    hosted: bool,
    /// What each cell on the person's machine asks its watch for.
    #[arg(long, value_enum, default_value_t = Watches::Messages)]
    watches: Watches,
    /// How many threads the cells' watches are read on.
    #[arg(long, default_value_t = 8)]
    readers: usize,
    /// What a size with a measure past its bound does to the sizes
    /// asked after it.
    #[arg(long, value_enum, default_value_t = Past::Ends)]
    past: Past,
    /// Keep each realm's home once measured, and say where it is.
    #[arg(long)]
    keep: bool,
    /// Given by `cargo bench` to every bench, and taken for nothing.
    #[arg(long, hide = true)]
    bench: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let asked = Asked::parse();
    if asked.cells.contains(&0)
        || asked.hold == 0
        || asked.readers == 0
        || asked.a_machine == Some(0)
    {
        return Err("cells, hold, readers and a machine's cells must each be at least 1".into());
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
            bounds::write(out, &mycelium, &day, asked.hold, asked.a_machine, &steps)?;
        }
        if failed && asked.past == Past::Ends {
            break;
        }
    }
    bounds::print_count(&steps, asked.hold, asked.a_machine.is_some());
    if let Some(out) = &asked.out {
        println!("written whole to {}", out.display());
    }
    Ok(())
}

/// One realm of `cells` cells, laid, started, held and stopped: alone
/// on the person's machine, or spread over workers where a machine's
/// cells are asked.
fn measured(
    asked: &Asked,
    mycelium: &Path,
    day: &Day,
    cells: usize,
) -> Result<Step, Box<dyn Error>> {
    let mut measures = Vec::new();
    let Some(each) = asked.a_machine else {
        let laying = Instant::now();
        let home = home::Home::laid(asked.folder.as_deref())?;
        let mut realm = cells::Realm::laid(&home, cells, day)?;
        measures.push(Measure::said(
            "rig",
            "home laid",
            laying.elapsed().as_secs_f64(),
            "s",
        ));
        let node = home::Node::started(&home, mycelium, home::MACHINE, &home.serves()?, cells)?;
        measures.push(node.took_to_answer());
        let person = Person {
            home: &home,
            node: node.pid(),
            others: None,
        };
        measures.extend(held(asked, mycelium, day, &person, &mut realm)?);
        measures.push(node.stopped()?);
        return Ok(Step { cells, measures });
    };
    let (spread, started) = spread::Spread::started(
        asked.folder.as_deref(),
        mycelium,
        cells.div_ceil(each),
        (asked.beside, asked.beside_by),
    )?;
    measures.extend(started);
    let over = over_links(asked, mycelium, day, &spread, cells);
    // A realm that could not be held, or lost a link, is gone with
    // its homes once this returns: what its nodes said is kept first.
    if let Some(out) = &asked.out
        && (over.is_err() || spread.any_ended())
    {
        let folder = out.with_extension(format!("{cells}.logs"));
        match spread.logs_kept(&folder) {
            Ok(()) => println!("its nodes' logs are kept in {}", folder.display()),
            Err(error) => println!("its nodes' logs are not kept, as {error}"),
        }
    }
    measures.extend(over?);
    measures.push(spread.stopped()?);
    Ok(Step { cells, measures })
}

/// A spread realm's cells said to their workers, held by the person's
/// node and then held under the day's traffic, its nodes left
/// running.
fn over_links(
    asked: &Asked,
    mycelium: &Path,
    day: &Day,
    spread: &spread::Spread,
    cells: usize,
) -> Result<Vec<Measure>, Box<dyn Error>> {
    let (mut realm, said) = cells::Realm::spread(spread.sockets(), cells)?;
    let mut measures = vec![said, spread.held(cells)?];
    let person = Person {
        home: spread.home(),
        node: spread.person(),
        others: Some(spread),
    };
    measures.extend(held(asked, mycelium, day, &person, &mut realm)?);
    measures.extend(realm.measures());
    measures.push(spread.told(cells));
    measures.push(spread.took_over());
    measures.push(spread.ended());
    Ok(measures)
}

/// The person's node a realm is held under, and the nodes beside it
/// where the realm is spread.
struct Person<'a> {
    /// The home its node runs over, which the views are asked in.
    home: &'a home::Home,
    /// Its node's process.
    node: u32,
    /// The workers' nodes linked to it.
    others: Option<&'a spread::Spread>,
}

/// Holds `realm` under the day's traffic for the time asked, its nodes
/// started and its cells living: every cell's watch opened, the views
/// asked and the nodes read throughout, and what each came to.
fn held(
    asked: &Asked,
    mycelium: &Path,
    day: &Day,
    person: &Person,
    realm: &mut cells::Realm,
) -> Result<Vec<Measure>, Box<dyn Error>> {
    let (home, cells) = (person.home, realm.len());
    let mut measures = Vec::new();
    let start = Instant::now();
    realm.asks_alone(asked.watches == Watches::Messages);
    let hearing =
        hearing::Hearing::begun(&home.socket(), realm, asked.readers, asked.hosted, start)?;
    measures.extend(hearing.opened(cells)?);

    let done = Arc::new(AtomicBool::new(false));
    let viewing = {
        let (home, mycelium, done) = (home.clone(), mycelium.to_path_buf(), Arc::clone(&done));
        let (network, cell) = (cells::Realm::busiest(), realm.address(cells / 2));
        thread::spawn(move || views::asked_until(&home, &mycelium, &network, &cell, &done))
    };
    let sampling = {
        let (pid, done) = (person.node, Arc::clone(&done));
        thread::spawn(move || home::sampled_until(pid, &done))
    };
    let others = person
        .others
        .map(|spread| spread.sampled_until(Arc::clone(&done)));
    let passing = person
        .others
        .filter(|_| asked.passing > 0.0)
        .map(|spread| passing::until(spread.sockets(), cells, asked.passing, Arc::clone(&done)));
    let crossing = person.others.map(|spread| spread.crossed(mycelium));
    let hold = Duration::from_secs(asked.hold);
    let played = day::played(realm, day, hold, start, &hearing);
    // What was written last is given a while to be heard before the
    // count of what was lost is read. The views and the sampling end
    // with the hold, however it ended.
    let ended = played.map(|played| {
        let lost = hearing.settled(&played, Duration::from_secs(10));
        (played, lost)
    });
    done.store(true, Ordering::Relaxed);
    if let (Some(spread), Some(before)) = (person.others, &crossing) {
        let after = spread.crossed(mycelium);
        measures.extend(crossed::measures(
            before,
            &after,
            spread.machines(),
            asked.beside,
        ));
    }
    let (played, lost) = ended?;
    measures.extend(played.measures(asked.hold));
    measures.extend(hearing.measures(&played, lost, !realm.hears_all()));
    measures.push(hearing.late(&played));
    measures.extend(hearing.feeds());
    measures.extend(
        sampling
            .join()
            .map_err(|_| "the node's sampling panicked")?
            .measures(),
    );
    if let Some(others) = others {
        measures.extend(
            others
                .join()
                .map_err(|_| "the workers' sampling panicked")?,
        );
    }
    if let Some(passing) = passing {
        measures.extend(passing.join().map_err(|_| "the passing cells panicked")??);
    }
    measures.extend(viewing.join().map_err(|_| "the views panicked")?);
    drop(hearing);
    if asked.keep {
        println!("kept: {}", home.kept().display());
    }
    Ok(measures)
}
