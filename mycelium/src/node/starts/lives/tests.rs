//! What the book owes a hold that lives: its newest start, past the
//! bound, for as long as the rule in the module above says. The
//! cases are the modules below, a file each, and what they share
//! is here.

use crate::declared::Kind;
use crate::node::starts::{CELL_AN_HOUR, HOUR, KEPT_MOST, Kept, Starts, WRITTEN_MOST};
use crate::wire::{By, Maker};

mod arriving;
mod began;
mod bounded;
mod ended;
mod first_session;
mod listed;
mod lived;
mod names;
mod newest;
mod slept;
mod still_ran;
mod taken;
mod written;

const NOW: i64 = 1_800_000_000_000;

/// A day, in milliseconds.
const DAY: i64 = 24 * HOUR;

/// Two hours past [`NOW`], when a start made then counts toward no
/// hour's number.
const LATER: i64 = NOW + 2 * HOUR;

/// A hold on tern a session still names, and one none does.
const LIVE: (&str, &str) = ("tern", "h-live");
const GONE: (&str, &str) = ("tern", "h-gone");

/// The book in a folder of its own.
fn book() -> (tempfile::TempDir, Starts) {
    let dir = tempfile::tempdir().expect("a folder");
    let starts = Starts::at(dir.path().join("starts.jsonl"));
    (dir, starts)
}

/// A start asked at `at` by `by`, saying nothing else.
fn asked(by: By, at: i64) -> Kept {
    let said = serde_json::json!({"work": {}, "command": ["pi"]});
    let start = serde_json::from_value(said).expect("a start");
    Kept::asked(at, by, &start)
}

/// OSPREY's start at `at` of a cell TERN01 asked for, called
/// "Nets Mended", sprouted from the hold `h-root`.
fn ospreys(at: i64) -> Kept {
    Kept {
        started_by: Some("OSPREY".to_owned()),
        title: Some("Nets Mended".to_owned()),
        made_by: Some(Maker::Cell("TERN01".to_owned())),
        sprouted_from: Some("h-root".to_owned()),
        ..asked(By::Agent(Kind::Fence), at)
    }
}

/// Keeps `asked` as started on `machine`, held as `held`.
fn started(starts: &Starts, asked: Kept, machine: &str, held: &str) {
    let admitted = starts.admit(asked).expect("it may start");
    starts.keep(admitted, Ok((machine.to_owned(), held.to_owned())), 0);
}

/// The hold of the `one`th start [`crowded`] keeps.
fn crowd(one: usize) -> String {
    format!("h-{one}")
}

/// Keeps as many of the person's starts at `at` as the book holds
/// at its bound, each landed on kestrel under a hold of its own,
/// which [`crowd`] names.
fn crowded_at(starts: &Starts, at: i64) {
    crowds(starts, 0..KEPT_MOST, at);
}

/// Keeps the person's starts at `at` that [`crowd`] names `ones`.
fn crowds(starts: &Starts, ones: std::ops::Range<usize>, at: i64) {
    for one in ones {
        started(starts, asked(By::Person, at), "kestrel", &crowd(one));
    }
}

/// The person's start at `at` of a cell called `title`.
fn persons(title: &str, at: i64) -> Kept {
    Kept {
        title: Some(title.to_owned()),
        ..asked(By::Person, at)
    }
}

/// Keeps the person's starts as [`crowded_at`] does, at [`LATER`].
fn crowded(starts: &Starts) {
    crowded_at(starts, LATER);
}

/// Tells `starts` the holds sessions name at `now`, each a machine
/// and a held id there, and answers how many starts it let go for
/// holding too many. The one place these tests say it, so they
/// stand on the code from before the book was told.
fn lives(starts: &Starts, claims: &[(&str, &str)], now: i64) -> usize {
    starts.lives(claims.iter().copied(), now)
}

/// The held id of each start `starts` holds past its bound, told
/// here alone, as [`lives`] is.
fn past(starts: &Starts) -> Vec<String> {
    let book = starts.lock();
    let held = book.past.kept.keys();
    held.map(|(_, held)| held.clone()).collect()
}

/// How many namings `starts` keeps, told here alone, as [`lives`]
/// is.
fn namings(starts: &Starts) -> usize {
    starts.lock().past.named.len()
}

/// The held id of each start `starts` holds within its bound, oldest
/// first.
fn within(starts: &Starts) -> Vec<Option<String>> {
    let newest = starts.newest(KEPT_MOST).into_iter();
    newest.map(|one| one.held).collect()
}

/// How many starts `starts` holds within its bound.
fn holds(starts: &Starts) -> usize {
    starts.lock().kept.len()
}

/// What the book says of the hold `held` on `machine`: who its
/// asker said asked for it, what it is called, who started it and
/// the hold it sprouted from.
fn said_of(starts: &Starts, machine: &str, held: &str) -> [Option<String>; 4] {
    let naming = starts
        .named()
        .of(machine, held)
        .cloned()
        .unwrap_or_default();
    let maker = naming.made_by.map(|maker| match maker {
        Maker::Cell(cell) => cell,
        Maker::Person => "person".to_owned(),
    });
    [
        maker,
        naming.title,
        starts.starters().of(machine, held).map(str::to_owned),
        starts.sprouted(machine).get(held).cloned(),
    ]
}

/// What [`said_of`] says of a hold [`ospreys`] start landed on.
fn ospreys_words() -> [Option<String>; 4] {
    ["TERN01", "Nets Mended", "OSPREY", "h-root"].map(|word| Some(word.to_owned()))
}

/// What [`said_of`] says of a hold the book has no line of.
const NOTHING: [Option<String>; 4] = [None, None, None, None];
