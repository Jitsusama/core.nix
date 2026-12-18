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
//! Asked to be one part of several (`--part` of `--parts`), it runs
//! one machine's share of that realm ([`parts`]): the same run started
//! on each machine makes one realm whose links between machines cross
//! a real network, each part saying its own measures, read as one by
//! [`merged`].
//!
//! What it does not exercise is said with every run: alone it is one
//! machine's node with no link to another, spread it is every node on
//! the one machine with no network between them unless it is run as
//! parts, and either way its cells are files, connections and watches
//! with no harness behind them.
//!
//! ```sh
//! nix develop -c cargo bench --bench grown -- \
//!   --cells 500,2000,15000 --hold 3600 --out grown.json
//! ```

mod bounds;
mod busiest;
mod cells;
mod crossed;
mod day;
mod hearing;
mod home;
mod merged;
mod parts;
mod passing;
mod processes;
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

use bounds::{Measure, Shape, Step};
use day::Day;
use parts::Parts;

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
    /// Keep each realm's home once measured, and say where it is,
    /// and with `--out` the end of its nodes' logs beside it.
    #[arg(long)]
    keep: bool,
    /// Run one part of a realm spread over several machines: which,
    /// counted from none, of those `--parts` names. Every part is
    /// asked the same one size and the same hold.
    #[arg(long, requires = "parts", requires = "a_machine")]
    part: Option<usize>,
    /// With `--part`, the file every part is given alike, as JSON:
    /// `peers`, each part's machine, and `ssh`, the program that
    /// reaches one, by its whole path, with its words before the peer.
    #[arg(long, requires = "part")]
    parts: Option<PathBuf>,
    /// With `--part`, where the one command a dial from another
    /// part's machine runs is laid.
    #[arg(long, default_value = "far-link", requires = "part")]
    far_link: PathBuf,
    /// Run nothing: read the results every part of one run wrote
    /// (`--out`), apart by commas, and say them as one realm's, each
    /// measure with every part's figure and the count of them
    /// together. With `--out` the same is written as JSON.
    #[arg(long, value_delimiter = ',', conflicts_with = "part")]
    together: Vec<PathBuf>,
    /// Given by `cargo bench` to every bench, and taken for nothing.
    #[arg(long, hide = true)]
    bench: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let asked = Asked::parse();
    if !asked.together.is_empty() {
        return Ok(merged::said(&asked.together, asked.out.as_deref())?);
    }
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
    let parts = match (&asked.parts, asked.part) {
        // The parts keep step through one realm's start and hold.
        (Some(_), Some(_)) if asked.cells.len() != 1 => {
            return Err("a realm run as parts is of one size: run each size apart".into());
        }
        (Some(file), Some(part)) => {
            let far_link = std::path::absolute(&asked.far_link)?;
            // What the parts must be asked alike to be one realm.
            let agreed = format!(
                "{}-{}-{}-{}-{}-{:016x}",
                asked.cells[0],
                asked.a_machine.unwrap_or_default(),
                asked.hold,
                asked.beside.min(asked.cells[0]),
                asked.passing,
                day.digest()
            );
            Some(Parts::read(file, part, far_link, agreed)?)
        }
        _ => None,
    };
    let mut shape = Shape {
        a_machine: asked.a_machine,
        part: parts.as_ref().map(|parts| (parts.part(), parts.of())),
        begin: None,
    };
    let run = Run {
        asked: &asked,
        mycelium: &mycelium,
        day: &day,
    };
    let mut steps = Vec::new();
    for &cells in &asked.cells {
        println!("{cells} cells: {}", bounds::load());
        // A size that can't be held at all is the first thing that
        // failed there, and is counted as one, not lost with the run.
        let step = measured(&run, parts.as_ref(), cells).unwrap_or_else(|why| Step {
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
        shape.begin = parts.as_ref().and_then(Parts::begun);
        let failed = step.failed();
        steps.push(step);
        // Written after each size, so a later one that ends the run
        // loses nothing measured before it.
        if let Some(out) = &asked.out {
            bounds::write(out, &mycelium, &day, asked.hold, shape, &steps)?;
        }
        if failed && asked.past == Past::Ends {
            break;
        }
    }
    bounds::print_count(&steps, asked.hold, shape);
    if let Some(out) = &asked.out {
        println!("written whole to {}", out.display());
    }
    Ok(())
}

/// What every size of a run is measured with.
struct Run<'a> {
    /// What was asked.
    asked: &'a Asked,
    /// The `mycelium` under test.
    mycelium: &'a Path,
    /// The day played to each realm.
    day: &'a Day,
}

/// Which part of a realm a run is, where the realm is run as parts.
type Part<'a> = Option<&'a Parts>;

/// One realm of `cells` cells, laid, started, held and stopped: alone
/// on the person's machine, or spread over workers where a machine's
/// cells are asked, the whole of it or one `part`.
fn measured(run: &Run, part: Part, cells: usize) -> Result<Step, Box<dyn Error>> {
    let (asked, mycelium, day) = (run.asked, run.mycelium, run.day);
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
            node: Some(node.pid()),
            others: None,
        };
        measures.extend(held(run, None, &person, &mut realm)?);
        measures.push(node.stopped()?);
        return Ok(Step { cells, measures });
    };
    let machines = cells.div_ceil(each);
    if let Some(parts) = part.filter(|parts| machines < parts.of()) {
        return Err(format!(
            "{machines} workers can't be run as {} parts: a part would hold none",
            parts.of()
        )
        .into());
    }
    let (spread, started) = spread::Spread::started(
        asked.folder.as_deref(),
        mycelium,
        machines,
        (asked.beside, asked.beside_by),
        part,
    )?;
    measures.extend(started);
    let over = over_links(run, part, &spread, cells);
    // A realm that could not be held, lost a link or runs as parts
    // is gone with its homes once this returns: what its nodes said
    // is kept first.
    if let Some(out) = &asked.out
        && (over.is_err() || spread.any_ended() || asked.keep)
    {
        let folder = out.with_extension(format!("{cells}.logs"));
        match spread.logs_kept(&folder) {
            Ok(()) => println!("its nodes' logs are kept in {}", folder.display()),
            Err(error) => println!("its nodes' logs are not kept, as {error}"),
        }
    }
    // No part stops its nodes while another still reads its hold,
    // and no dial from another part's machine reaches a node stopped.
    if let Some(parts) = part {
        parts.over();
        parts.far_link_gone();
    }
    measures.extend(over?);
    measures.extend(spread.stopped()?);
    Ok(Step { cells, measures })
}

/// A spread realm's cells said to their workers, held by the person's
/// node and then held under the day's traffic, its nodes left
/// running.
fn over_links(
    run: &Run,
    part: Part,
    spread: &spread::Spread,
    cells: usize,
) -> Result<Vec<Measure>, Box<dyn Error>> {
    let (mut realm, said) = cells::Realm::spread(spread.sockets(), cells)?;
    let mut measures = vec![said];
    measures.extend(spread.held(cells)?);
    let person = Person {
        home: spread.home(),
        node: spread.person(),
        others: Some(spread),
    };
    measures.extend(held(run, part, &person, &mut realm)?);
    measures.extend(realm.measures());
    measures.push(spread.told(cells));
    measures.push(spread.took_over());
    measures.extend(spread.ended());
    Ok(measures)
}

/// The person's node a realm is held under, and the nodes beside it
/// where the realm is spread.
struct Person<'a> {
    /// The home its node runs over, which the views are asked in.
    home: &'a home::Home,
    /// Its node's process, none where it runs on another part's
    /// machine.
    node: Option<u32>,
    /// The workers' nodes linked to it.
    others: Option<&'a spread::Spread>,
}

/// Holds `realm` under the day's traffic for the time asked, its nodes
/// started and its cells living: every cell's watch opened, the views
/// asked and the nodes read throughout, and what each came to. As a
/// `part` of a realm, the hold begins when every part's does, and
/// only what runs here is asked and read.
fn held(
    run: &Run,
    part: Part,
    person: &Person,
    realm: &mut cells::Realm,
) -> Result<Vec<Measure>, Box<dyn Error>> {
    let (asked, mycelium, day) = (run.asked, run.mycelium, run.day);
    let (home, cells) = (person.home, realm.len());
    let mut measures = Vec::new();
    let begin = part.map(|parts| parts.begin(cells)).transpose()?;
    let start = begin.map_or_else(Instant::now, |begin| begin.at);
    realm.asks_alone(asked.watches == Watches::Messages);
    let socket = person.node.map(|_| home.socket());
    let hearing =
        hearing::Hearing::begun(socket.as_deref(), realm, asked.readers, asked.hosted, start)?;
    measures.extend(hearing.opened(realm.held_here())?);
    // Nothing is read before the hold every part shares begins.
    if let Some(begin) = begin {
        measures.push(begin.awaited());
    }

    let done = Arc::new(AtomicBool::new(false));
    let viewing = person.node.map(|_| {
        let (home, mycelium, done) = (home.clone(), mycelium.to_path_buf(), Arc::clone(&done));
        let (network, cell) = (cells::Realm::busiest(), realm.address(cells / 2));
        thread::spawn(move || views::asked_until(&home, &mycelium, &network, &cell, &done))
    });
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
        .and_then(|spread| {
            let sockets: Vec<PathBuf> = spread.sockets().into_iter().flatten().collect();
            let numbered = part.map_or((0, 1), |parts| (parts.part(), parts.of()));
            let here = (cells, realm.held_here());
            (!sockets.is_empty())
                .then(|| passing::until(sockets, here, numbered, asked.passing, Arc::clone(&done)))
        });
    let crossing = person.others.map(|spread| spread.crossed(mycelium));
    let hold = Duration::from_secs(asked.hold);
    let played = day::played(realm, day, hold, start, &hearing, begin);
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
        measures.extend(crossed::measures(before, &after, spread.machines()));
    }
    let (played, lost) = ended?;
    measures.extend(played.measures(asked.hold));
    measures.extend(hearing.measures(&played, lost, !realm.hears_all()));
    measures.push(hearing.late(&played));
    measures.push(hearing.early());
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
    if let Some(viewing) = viewing {
        measures.extend(viewing.join().map_err(|_| "the views panicked")?);
    }
    drop(hearing);
    if asked.keep {
        println!("kept: {}", home.kept().display());
    }
    Ok(measures)
}
