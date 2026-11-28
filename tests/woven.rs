//! The realm's ties woven into networks for ten thousand cells, each tied
//! to about eight others as the map draws them at most, within a time of
//! its own, since the node weaves them each time it makes its network
//! records. Each says how long it took:
//!
//! ```sh
//! nix develop -c cargo test --release --test woven -- --nocapture
//! ```

use std::time::{Duration, Instant};

use mycelium::networks::woven::{Kept, Tie, weave};

/// How many cells the realm holds at the most measured.
const CELLS: usize = 10_000;

/// How many cells each stream of work holds.
const STREAM: usize = 16;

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

#[test]
fn ten_thousand_cells_weave_their_networks_within_the_bar() {
    let (few, many) = (ties(CELLS / 10), ties(CELLS));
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
    let streams = CELLS / STREAM;
    // Louvain joins groups smaller than about the root of twice the
    // realm's ties, so neighbouring streams weave as one: four to a
    // network on a Mac (2026-11-28).
    assert!(
        (streams / 8..=streams).contains(&woven.len()),
        "{} networks of {streams} streams of work: each holds one to eight",
        woven.len()
    );
    assert!(
        woven.iter().all(|network| network.cells.len() >= 2),
        "each network holds two cells or more"
    );
}

#[test]
fn ten_thousand_cells_weave_again_from_where_they_were_within_the_bar() {
    let many = ties(CELLS);
    let (first, kept) = weave(&many, &Kept::default());
    let mut took = Duration::MAX;
    let mut again = Vec::new();
    for _ in 0..TIMINGS {
        let begun = Instant::now();
        let (woven, _) = weave(&many, &kept);
        took = took.min(begun.elapsed());
        again = woven;
    }
    println!("{CELLS} cells woven again from where they were in {took:?}");
    assert!(
        took <= WITHIN,
        "{CELLS} cells took {took:?}, past {WITHIN:?}"
    );
    let named = |woven: &[mycelium::networks::woven::Woven]| -> usize {
        woven
            .iter()
            .filter(|network| first.iter().any(|was| was.name == network.name))
            .count()
    };
    assert!(
        named(&again) * 10 >= first.len() * 9,
        "nine in ten networks keep their names: {} of {}",
        named(&again),
        first.len()
    );
}

/// How long `ties` took to weave from nothing kept, and what they wove.
fn timed(ties: &[Tie]) -> (Duration, Vec<mycelium::networks::woven::Woven>) {
    let begun = Instant::now();
    let (woven, _) = weave(ties, &Kept::default());
    (begun.elapsed(), woven)
}

/// Ties among `cells` cells in streams of work of [`STREAM`], each cell
/// tied to the three after it in its stream, more strongly the nearer,
/// and to one cell of the next stream weakly, so about eight a cell.
fn ties(cells: usize) -> Vec<Tie> {
    let name = |cell: usize| format!("CELL{cell:05}");
    let mut ties = Vec::new();
    for cell in 0..cells {
        let (stream, at) = (cell / STREAM, cell % STREAM);
        for step in 1..=3 {
            let other = stream * STREAM + (at + step) % STREAM;
            ties.push(Tie {
                ends: [name(cell), name(other)],
                weight: f64::from(4 - u8::try_from(step).expect("a step")),
            });
        }
        let next = ((stream + 1) * STREAM + at) % cells;
        ties.push(Tie {
            ends: [name(cell), name(next)],
            weight: 0.25,
        });
    }
    ties
}
