//! The realm's ties woven into networks for ten thousand cells, each tied
//! to about eight others as the map draws them at most, within a time of
//! its own, since the node weaves them each time it makes its network
//! records. Each says how long it took:
//!
//! ```sh
//! nix develop -c cargo test --release --test woven -- --nocapture
//! ```

use std::collections::HashMap;
use std::time::{Duration, Instant};

use mycelium::networks::woven::{Tie, Woven, weave};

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

/// The streams of work ended in turn, each from the whole realm: its
/// first two and two from within it.
const ENDED: [usize; 4] = [0, 1, 2, 300];

/// How many cells are woven among other streams as each of [`ENDED`]
/// ends (6 December 2026).
const MOVED: [usize; 4] = [CELLS - STREAM, 0, CELLS - STREAM, CELLS - STREAM];

/// The most streams of work one network holds.
const MOST_STREAMS: usize = 8;

#[test]
fn ten_thousand_cells_weave_their_networks_within_the_bar() {
    let (few, many) = (ties(STREAMS / 10), ties(STREAMS));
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

// A weaving reads nothing but its ties, so nothing holds a cell where
// it was: where streams of work are tied to each other about as closely
// as a weaving joins them, one stream ending can group every other cell
// otherwise, and another ending moves none. PROTOCOL.md says that cost
// in these numbers, and this holds them, so a weaving that moves more
// or less than it says is noticed.
#[test]
fn ten_thousand_cells_weave_again_as_a_stream_of_work_ends() {
    let told = ties(STREAMS);
    let (first, whole) = timed(&told);
    assert!(
        whole
            .iter()
            .all(|network| network.cells[0].eq_ignore_ascii_case(&network.name)),
        "each named for its first cell"
    );
    let before = together(&whole);
    // The slowest of the weavings is held, each being of other ties.
    let (mut took, mut moved) = (first, Vec::new());
    for ended in ENDED {
        let gone = |cell: &str| stream_of(cell) == ended;
        let left: Vec<Tie> = (told.iter())
            .filter(|tie| !tie.ends.iter().any(|end| gone(end)))
            .cloned()
            .collect();
        let (once, again) = timed(&left);
        took = took.max(once);
        let after = together(&again);
        // A cell moved where those it is woven with, the ended stream's
        // aside, are others than before.
        let stayed = |cell: &str| {
            let with = |woven: &HashMap<String, Vec<String>>| -> Vec<String> {
                let all = woven.get(cell).cloned().unwrap_or_default();
                all.into_iter().filter(|other| !gone(other)).collect()
            };
            with(&before) == with(&after)
        };
        let cells = (0..CELLS).map(name).filter(|cell| !gone(cell));
        moved.push(cells.filter(|cell| !stayed(cell)).count());
    }
    println!(
        "{CELLS} cells woven again in {took:?} at the slowest as a stream ended: \
         {moved:?} moved as streams {ENDED:?} did"
    );
    assert!(
        took <= WITHIN,
        "{CELLS} cells took {took:?}, past {WITHIN:?}"
    );
    assert_eq!(
        moved, MOVED,
        "how many cells are woven among other streams as each of streams {ENDED:?} \
         ends: PROTOCOL.md says these numbers of a weaving, so where a weaving is \
         meant to move others, measure them again and say them there"
    );
}

/// The cells each cell of `woven` is woven with, itself among them, in
/// order, by the cell.
fn together(woven: &[Woven]) -> HashMap<String, Vec<String>> {
    let mut together = HashMap::new();
    for network in woven {
        let mut cells = network.cells.clone();
        cells.sort();
        for cell in &network.cells {
            together.insert(cell.clone(), cells.clone());
        }
    }
    together
}

/// The name of the cell numbered `cell`.
fn name(cell: usize) -> String {
    format!("CELL{cell:05}")
}

/// The stream of work the cell named `cell` is of.
fn stream_of(cell: &str) -> usize {
    let numbered: usize = cell
        .trim_start_matches("CELL")
        .parse()
        .expect("a cell's number");
    numbered / STREAM
}

/// How long `ties` took to weave, and what they wove.
fn timed(ties: &[Tie]) -> (Duration, Vec<Woven>) {
    let begun = Instant::now();
    let woven = weave(ties);
    (begun.elapsed(), woven)
}

/// Ties among `streams` streams of work of [`STREAM`] cells, each cell
/// tied to the three after it in its stream, more strongly the nearer,
/// and to one cell of the next stream weakly, so about eight a cell.
fn ties(streams: usize) -> Vec<Tie> {
    let mut ties = Vec::new();
    for stream in 0..streams {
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
            ties.push(Tie {
                ends: [name(cell), name(next * STREAM + at)],
                weight: 0.25,
            });
        }
    }
    ties
}
