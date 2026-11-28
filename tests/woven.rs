//! The realm's ties woven into networks for ten thousand cells, each tied
//! to about eight others as the map draws them at most, within a time of
//! its own, since the node weaves them each time it makes its network
//! records. Each says how long it took:
//!
//! ```sh
//! nix develop -c cargo test --release --test woven -- --nocapture
//! ```

use std::collections::{BTreeMap, HashMap};
use std::time::{Duration, Instant};

use mycelium::networks::woven::{Kept, Tie, Woven, weave};

/// How many cells each stream of work holds.
const STREAM: usize = 16;

/// How many streams of work the realm holds at the most measured: ten
/// thousand cells.
const STREAMS: usize = 625;

/// How many cells the realm holds at the most measured.
const CELLS: usize = STREAMS * STREAM;

/// How many times each weaving is timed, the fastest taken, so a busy
/// moment on the builder slows only one.
const TIMINGS: usize = 5;

/// The most ten thousand cells may take to weave, at their fastest. A
/// debug build on a Mac took 335 ms (2026-11-28), and a loaded builder
/// takes longer.
const WITHIN: Duration = Duration::from_secs(5);

/// How many times longer ten thousand cells may take than a thousand.
/// Weaving grows with the ties and the levels a little faster than the
/// cells: a debug build on a Mac took 11.4 times as long (2026-11-28).
/// Work growing with their square takes about a hundred, which this
/// tells.
const TIMES: u32 = 40;

/// The most streams of work one network holds.
const MOST_STREAMS: usize = 8;

#[test]
fn ten_thousand_cells_weave_their_networks_within_the_bar() {
    let (few, many) = (ties(STREAMS / 10, |_| true), ties(STREAMS, |_| true));
    let (mut took_few, mut took_many) = (Duration::MAX, Duration::MAX);
    let mut woven = Vec::new();
    for _ in 0..TIMINGS {
        took_few = took_few.min(timed(&few).0);
        let (took, made) = timed(&many);
        took_many = took_many.min(took);
        woven = made;
    }
    println!(
        "{} ties of {CELLS} cells woven in {took_many:?} into {} networks; \
         a tenth of them in {took_few:?}",
        many.len(),
        woven.len()
    );
    assert!(
        took_many <= WITHIN,
        "{CELLS} cells took {took_many:?}, past {WITHIN:?}"
    );
    assert!(
        took_many <= took_few * TIMES,
        "{CELLS} cells took {took_many:?}, past {TIMES} times a tenth's {took_few:?}"
    );
    // Louvain joins groups smaller than about the root of twice the
    // realm's ties, so neighbouring streams weave as one: four to a
    // network on a Mac (2026-11-28).
    let largest = woven.iter().map(|network| network.cells.len()).max();
    assert!(
        largest <= Some(MOST_STREAMS * STREAM),
        "each network holds {MOST_STREAMS} streams of work at most: the largest {largest:?} cells"
    );
    assert!(
        woven.iter().all(|network| network.cells.len() >= 2),
        "each network holds two cells or more"
    );
    assert_eq!(
        woven
            .iter()
            .map(|network| network.cells.len())
            .sum::<usize>(),
        CELLS,
        "and every cell is in one"
    );
}

#[test]
fn ten_thousand_cells_weave_again_as_their_work_moves_keeping_their_names() {
    let (first, kept) = weave(&ties(STREAMS, |_| true), &Kept::default());
    // One stream in ten ends, its cells gone and its neighbours no longer
    // tied across it.
    let moved = ties(STREAMS, |stream| stream % 10 != 0);
    let mut took = Duration::MAX;
    let mut again = Vec::new();
    for _ in 0..TIMINGS {
        let begun = Instant::now();
        let (woven, _) = weave(&moved, &kept);
        took = took.min(begun.elapsed());
        again = woven;
    }
    println!(
        "{} cells woven again from where they were in {took:?}, into {} networks",
        again
            .iter()
            .map(|network| network.cells.len())
            .sum::<usize>(),
        again.len()
    );
    assert!(
        took <= WITHIN,
        "{CELLS} cells took {took:?}, past {WITHIN:?}"
    );
    let was: HashMap<&str, &str> = first
        .iter()
        .flat_map(|network| {
            network
                .cells
                .iter()
                .map(|cell| (cell.as_str(), network.name.as_str()))
        })
        .collect();
    let kept_theirs = again
        .iter()
        .filter(|network| most_were(network, &was) == Some(network.name.as_str()))
        .count();
    assert!(
        kept_theirs * 10 >= again.len() * 9,
        "nine in ten networks keep the name most of their cells were under: {kept_theirs} of {}",
        again.len()
    );
}

/// The name most of `network`'s cells were woven under, as `was` says.
fn most_were<'a>(network: &Woven, was: &HashMap<&str, &'a str>) -> Option<&'a str> {
    let mut held: BTreeMap<&str, usize> = BTreeMap::new();
    for cell in &network.cells {
        if let Some(name) = was.get(cell.as_str()) {
            *held.entry(name).or_default() += 1;
        }
    }
    held.into_iter()
        .max_by(|one, other| one.1.cmp(&other.1).then_with(|| other.0.cmp(one.0)))
        .map(|(name, _)| name)
}

/// How long `ties` took to weave from nothing kept, and what they wove.
fn timed(ties: &[Tie]) -> (Duration, Vec<Woven>) {
    let begun = Instant::now();
    let (woven, _) = weave(ties, &Kept::default());
    (begun.elapsed(), woven)
}

/// Ties among `streams` streams of work of [`STREAM`] cells, those
/// `working` says go on, each cell tied to the three after it in its
/// stream, more strongly the nearer, and to one cell of the next stream
/// weakly, so about eight a cell.
fn ties(streams: usize, working: impl Fn(usize) -> bool) -> Vec<Tie> {
    let name = |cell: usize| format!("CELL{cell:05}");
    let mut ties = Vec::new();
    for stream in (0..streams).filter(|stream| working(*stream)) {
        for at in 0..STREAM {
            let cell = stream * STREAM + at;
            for step in 1..=3 {
                let other = stream * STREAM + (at + step) % STREAM;
                ties.push(Tie {
                    ends: [name(cell), name(other)],
                    weight: f64::from(4 - u8::try_from(step).expect("a step")),
                });
            }
            let next = (stream + 1) % streams;
            if working(next) {
                ties.push(Tie {
                    ends: [name(cell), name(next * STREAM + at)],
                    weight: 0.25,
                });
            }
        }
    }
    ties
}
