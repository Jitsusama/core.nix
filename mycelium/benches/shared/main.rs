//! How much memory the ledgers of a home's shared hyphae hold in a
//! node: read as a start reads them, looked at by a link to each
//! worker while files change, and at rest after. See `README.md`.
//!
//! ```sh
//! nix develop -c cargo bench --bench shared -- --links 35 --changes 2000
//! ```

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use clap::Parser;
use mycelium::share::ledger::Ledgers;

use counting::{HELD, PEAK, thread_time};
use links::{Changed, Home, Link};
use shape::Row;

#[path = "../../tests/realm/counting.rs"]
mod counting;
mod home;
mod laid;
mod links;
mod shape;

/// What to measure.
#[derive(Parser)]
struct Asked {
    /// How many workers a link is held to, each looking at every
    /// hypha: at most as many as the ledgers name.
    #[arg(long, default_value_t = 35)]
    links: usize,
    /// How many files change at home while the links look.
    #[arg(long, default_value_t = 2000)]
    changes: usize,
    /// How many of them change between two looks.
    #[arg(long, default_value_t = 4)]
    each: usize,
    /// How long a link waits between two looks, in milliseconds.
    #[arg(long, default_value_t = 20)]
    pace: u64,
    /// How long the links look on once nothing changes, in seconds.
    #[arg(long, default_value_t = 10)]
    rest: u64,
    /// Another home's shape, a line a ledger, in place of the one
    /// recorded.
    #[arg(long)]
    shape: Option<PathBuf>,
    /// Lays the home's ledgers in this folder and ends: asked by the
    /// bench of itself, so what laying them held is another
    /// process's.
    #[arg(long, hide = true)]
    lay: Option<PathBuf>,
    /// Given by `cargo bench` to every bench, and taken for nothing.
    #[arg(long, hide = true)]
    bench: bool,
}

fn main() -> ExitCode {
    let asked = Asked::parse();
    match measured(&asked) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("shared: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Where Linux says how busy the machine is.
const LOAD: &str = "/proc/loadavg";

/// Lays the home, or measures one laid by a process of its own.
fn measured(asked: &Asked) -> io::Result<()> {
    let rows = match &asked.shape {
        Some(path) => shape::read(path)?,
        None => shape::recorded()?,
    };
    // A change is to a file, so a shape of none has nothing to measure.
    if !rows.iter().any(|row| row.files > 0) {
        return Err(io::Error::other("the shape names no ledger of any file"));
    }
    if let Some(state) = &asked.lay {
        return laid::lay(state, &rows);
    }
    // Read before the home is laid: what the table says is Linux's to
    // say, and a machine without it is told so before megabytes are laid.
    let load = fs::read_to_string(LOAD)
        .map_err(|error| io::Error::other(format!("{LOAD}, which Linux alone has: {error}")))?;
    let folder = tempfile::tempdir()?;
    laid_apart(asked, folder.path())?;
    let ledgers = Ledgers::in_state(folder.path());
    let home = Home {
        quests: ledgers.quests()?,
        ledgers,
    };
    let written = bytes_written(folder.path())?;
    println!("load as it begins: {}", load.trim());
    println!(
        "{} ledgers laid, {written} bytes of JSON; the shape says {}",
        home.quests.len(),
        rows.iter().map(|row| row.bytes).sum::<u64>(),
    );
    println!(
        "{:<44} {:>8} {:>8} {:>8} {:>7} {:>7} {:>7}",
        "MiB, and seconds since", "resident", "in use", "between", "threads", "clock", "worked"
    );
    let steps = Steps(Instant::now());
    steps.say("before a ledger is read")?;
    let (before, began) = (HELD.load(Ordering::Relaxed), thread_time());
    for quest in &home.quests {
        home.ledgers.look(quest)?;
    }
    let took = thread_time().saturating_sub(began);
    steps.say("every ledger read, as a start reads them")?;
    let copy = HELD.load(Ordering::Relaxed).saturating_sub(before);
    let tenths = u64::try_from(copy).unwrap_or(u64::MAX) * 10 / written.max(1);
    println!(
        "  one copy of them all: {} MiB in use, {}.{} bytes a byte of JSON, read in {} ms",
        copy / MIB,
        tenths / 10,
        tenths % 10,
        took.as_millis(),
    );
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    runtime.block_on(looked_at(asked, home, &rows, &steps))?;
    println!(
        "the most in use at once: {} MiB",
        PEAK.load(Ordering::Relaxed) / MIB
    );
    Ok(())
}

/// The bytes of a mebibyte.
const MIB: usize = 1024 * 1024;

/// Lays the home's ledgers in `state` by a process of its own, this
/// bench asked to lay and end, so the memory laying them took is
/// none of the process measured.
fn laid_apart(asked: &Asked, state: &Path) -> io::Result<()> {
    let mut laying = Command::new(env::current_exe()?);
    laying.arg("--lay").arg(state);
    if let Some(shape) = &asked.shape {
        laying.arg("--shape").arg(shape);
    }
    if laying.status()?.success() {
        return Ok(());
    }
    Err(io::Error::other("the home's ledgers could not be laid"))
}

/// The bytes of every ledger written whole under `state`.
fn bytes_written(state: &Path) -> io::Result<u64> {
    let mut bytes = 0;
    for entry in fs::read_dir(state.join("shared"))? {
        let entry = entry?;
        if entry.path().extension().is_some_and(|kind| kind == "json") {
            bytes += entry.metadata()?.len();
        }
    }
    Ok(bytes)
}

/// The steps of a measure, since the first of them.
struct Steps(Instant);

impl Steps {
    /// Says one line of the table: the memory resident, the bytes in
    /// use as the allocator counts them, what lies between the two,
    /// the threads, and the seconds since the first step by the
    /// clock and as the processor worked for every thread, as the
    /// process stands now `after` something.
    fn say(&self, after: &str) -> io::Result<()> {
        let status = fs::read_to_string("/proc/self/status")?;
        let field = |name: &str| {
            let line = status.lines().find_map(|line| line.strip_prefix(name));
            let count = line.and_then(|line| line.split_whitespace().next());
            count.and_then(|count| count.parse::<usize>().ok())
        };
        let resident = field("VmRSS:").unwrap_or(0) / 1024;
        let in_use = HELD.load(Ordering::Relaxed) / MIB;
        let worked = rustix::time::clock_gettime(rustix::time::ClockId::ProcessCPUTime);
        println!(
            "{after:<44} {resident:>8} {in_use:>8} {:>8} {:>7} {:>7} {:>7}",
            resident.saturating_sub(in_use),
            field("Threads:").unwrap_or(0),
            self.0.elapsed().as_secs(),
            worked.tv_sec,
        );
        Ok(())
    }
}

/// The links' part: each link's first look, the files changed at
/// home and sent, a quarter of them a line, the links looking on at
/// rest, and the links ended.
async fn looked_at(asked: &Asked, home: Home, rows: &[Row], steps: &Steps) -> io::Result<()> {
    let home = Arc::new(home);
    let pace = Duration::from_millis(asked.pace);
    let none = Arc::new(Vec::new());
    let mut links: Vec<Link> = (0..asked.links.min(laid::FLEET)).map(Link::to).collect();
    let mut moved = turned(&home, &mut links, &none).await?;
    steps.say("each link's first look")?;
    let mut picks = Picks::among(rows);
    let rounds = asked.changes.div_ceil(asked.each.max(1));
    for round in 1..=rounds {
        let changed = Arc::new(changed(&home, &mut picks, asked.each).await?);
        moved += turned(&home, &mut links, &changed).await?;
        tokio::time::sleep(pace).await;
        if round % rounds.div_ceil(4) == 0 || round == rounds {
            steps.say(&format!("{} files changed and sent", round * asked.each))?;
        }
    }
    let rest = Instant::now() + Duration::from_secs(asked.rest);
    while Instant::now() < rest {
        moved += turned(&home, &mut links, &none).await?;
        tokio::time::sleep(pace).await;
    }
    steps.say("at rest, the links looking on")?;
    println!("  ledgers a look found to be another than its last: {moved}");
    drop(links);
    steps.say("the links ended")
}

/// Changes `each` files at home, each of a hypha picked by `picks`,
/// on a thread lent for it, as a link's look that finds them is.
async fn changed(home: &Arc<Home>, picks: &mut Picks, each: usize) -> io::Result<Vec<Changed>> {
    let picked: Vec<(usize, u64)> = (0..each).map(|_| (picks.quest(), picks.next())).collect();
    let home = Arc::clone(home);
    let changing = tokio::task::spawn_blocking(move || {
        let each = picked.into_iter().map(|(quest, pick)| {
            let quest = home.quests.get(quest).map_or("", String::as_str);
            home.changes(quest, pick)
        });
        let found: io::Result<Vec<Option<Changed>>> = each.collect();
        found.map(|found| found.into_iter().flatten().collect())
    });
    changing.await.map_err(io::Error::other)?
}

/// One turn of every link at once, each on a thread lent for it, as
/// a node's links take theirs; it answers how many ledgers their
/// looks found to be another than their last.
async fn turned(
    home: &Arc<Home>,
    links: &mut Vec<Link>,
    changed: &Arc<Vec<Changed>>,
) -> io::Result<usize> {
    let turns: Vec<_> = links
        .drain(..)
        .map(|mut link| {
            let (home, changed) = (Arc::clone(home), Arc::clone(changed));
            tokio::task::spawn_blocking(move || {
                let moved = link.turn(&home, &changed);
                moved.map(|moved| (link, moved))
            })
        })
        .collect();
    let mut moved = 0;
    for turn in turns {
        let (link, found) = turn.await.map_err(io::Error::other)??;
        links.push(link);
        moved += found;
    }
    Ok(moved)
}

/// Which hypha's file changes next: a hypha is picked as often as
/// its ledger's lines are long beside the others', since a ledger's
/// lines are what moved of it; each alike where none has lines. The
/// picks come the same each run.
struct Picks {
    /// Each ledger's lines and those of every ledger before it.
    up_to: Vec<u64>,
    /// The last number drawn.
    drawn: u64,
}

impl Picks {
    /// Picks among the ledgers `rows` name.
    fn among(rows: &[Row]) -> Self {
        let lined = rows.iter().any(|row| row.lines > 0 && row.files > 0);
        let weight = |row: &Row| match (lined, row.files) {
            (_, 0) => 0,
            (true, _) => row.lines,
            (false, _) => 1,
        };
        let mut sum = 0;
        let up_to = rows.iter().map(|row| {
            sum += weight(row);
            sum
        });
        Self {
            up_to: up_to.collect(),
            drawn: 0x5851_f42d_4c95_7f2d,
        }
    }

    /// The next number, by a multiply and an add, its high bits kept.
    fn next(&mut self) -> u64 {
        let stepped = self.drawn.wrapping_mul(6_364_136_223_846_793_005);
        self.drawn = stepped.wrapping_add(1_442_695_040_888_963_407);
        self.drawn >> 24
    }

    /// The ledger whose hypha changes next, by its place in the
    /// shape.
    fn quest(&mut self) -> usize {
        let whole = self.up_to.last().copied().unwrap_or(0);
        let drawn = self.next() % whole.max(1);
        self.up_to.partition_point(|up_to| *up_to <= drawn)
    }
}
