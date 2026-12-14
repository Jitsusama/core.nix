//! The bound on what is held past the bound: it bites only once the
//! node has settled, and what it lets go first.

use super::*;

/// The most starts held past the bound.
const MOST: usize = crate::node::starts::lives::PAST_MOST;

/// A book read back from a file of the most starts it may hold past
/// its bound and one, and a bound of newer ones: each the person's,
/// a millisecond after the one before from [`NOW`], landed on
/// kestrel under the hold [`crowd`] names.
fn read_back_long() -> (tempfile::TempDir, Starts) {
    read_back_long_after(&[])
}

/// `asked` as the book writes it once it landed on `machine` as
/// `held`.
pub(super) fn landed(asked: Kept, machine: &str, held: &str) -> Kept {
    Kept {
        machine: Some(machine.to_owned()),
        held: Some(held.to_owned()),
        ..asked
    }
}

/// A book read back as [`read_back_long`] reads one, from a file
/// that holds the lines `first` before the rest.
fn read_back_long_after(first: &[Kept]) -> (tempfile::TempDir, Starts) {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("starts.jsonl");
    let mut lines = String::new();
    for one in first {
        lines.push_str(&serde_json::to_string(one).expect("a line"));
        lines.push('\n');
    }
    for one in 0..=MOST + KEPT_MOST {
        let at = NOW + i64::try_from(one).expect("fits");
        let line = serde_json::json!({"at": at, "by": "Person",
                                      "machine": "kestrel", "held": crowd(one)});
        lines.push_str(&line.to_string());
        lines.push('\n');
    }
    std::fs::write(&file, lines).expect("a book");
    let starts = Starts::at(file);
    (dir, starts)
}

// What is held past the bound is bounded too, far past any count
// of living holds, once the node has settled: read back from a
// long file nothing goes, since nothing is named yet, and then
// the holds started or named longest ago go, down to an eighth
// under the most.
#[test]
fn the_starts_held_past_the_bound_are_bounded_too() {
    let (_dir, starts) = read_back_long();
    let most = MOST;
    assert_eq!(past(&starts).len(), most + 1, "read back whole");
    let oldest = [("kestrel", "h-0")];
    assert_eq!(lives(&starts, &oldest, LATER), 0, "none while it settles");
    let gone = lives(&starts, &oldest, LATER + HOUR);
    assert_eq!(gone, most / 8 + 1, "to an eighth under the most");
    assert_eq!(past(&starts).len(), most - most / 8);
    let named = starts.named();
    let held = |one: usize| named.of("kestrel", &crowd(one)).is_some();
    assert!(held(0), "the oldest start, named a moment ago, stays");
    assert!(!held(1), "the oldest unnamed goes");
    assert!(!held(most / 8 + 1), "as do the next, an eighth and one");
    assert!(held(most / 8 + 2), "and no more than those");
}

// A naming is dropped with the last line of its hold, so the namings
// never outnumber the lines: with every hold of a long book named,
// those the bound on what is held past it lets go are named no more
// at the next judgement.
#[test]
fn a_naming_goes_with_the_last_line_of_its_hold() {
    let (_dir, starts) = read_back_long();
    let all: Vec<String> = (0..=MOST + KEPT_MOST).map(crowd).collect();
    let claims: Vec<(&str, &str)> = all.iter().map(|held| ("kestrel", &**held)).collect();
    lives(&starts, &claims, LATER);
    let gone = lives(&starts, &claims, LATER + HOUR);
    assert_eq!(gone, MOST / 8 + 1, "over the most, some go though named");
    lives(&starts, &[], LATER + HOUR + 1);
    let lines = holds(&starts) + past(&starts).len();
    assert_eq!(namings(&starts), lines, "a naming for each line, no more");
}

// The bound on what is held past the bound spares a start whose hold
// has an older start within it, however long ago it was started: let
// go, the older one would be read as the hold's newest again, and
// the agent's starter the person's start un-named would be named.
#[test]
fn the_most_held_past_the_bound_spares_a_start_with_an_older_one_within() {
    let older = landed(ospreys(NOW), LIVE.0, LIVE.1);
    let newer = landed(persons("Nets Dried", NOW - DAY), LIVE.0, LIVE.1);
    let (_dir, starts) = read_back_long_after(&[older, newer]);
    assert_eq!(past(&starts).len(), MOST + 3, "read back whole");
    lives(&starts, &[], LATER);
    let gone = lives(&starts, &[], LATER + HOUR);
    assert_eq!(gone, MOST / 8 + 3, "to an eighth under the most");
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        [None, Some("Nets Dried".to_owned()), None, None],
        "the person's start, dated before every other held so, stays"
    );
}

// The bound on what is held past the bound takes a start dated over
// an hour ahead as long ago, as the day does: its hold ranks by when
// it was last named alone, so a clock that ran ahead for a minute
// keeps no line ahead of the holds named since.
#[test]
fn a_start_dated_far_ahead_is_let_go_by_when_its_hold_was_named() {
    let ahead = landed(asked(By::Person, NOW + 30 * DAY), "kestrel", "h-ahead");
    let (_dir, starts) = read_back_long_after(&[ahead]);
    let all: Vec<String> = (0..=MOST + KEPT_MOST).map(crowd).collect();
    let claims: Vec<(&str, &str)> = all.iter().map(|held| ("kestrel", &**held)).collect();
    lives(&starts, &[("kestrel", "h-ahead")], LATER);
    let gone = lives(&starts, &claims, LATER + HOUR);
    assert_eq!(gone, MOST / 8 + 2, "to an eighth under the most");
    let named = starts.named();
    let ahead = named.of("kestrel", "h-ahead");
    assert!(ahead.is_none(), "named an hour before the rest, it goes");
}

// What the bound on what is held past the bound lets go leaves the
// file at the next start kept, whatever the file's size: left there,
// a node started again would read each back, hold it for its hour
// and say a second time that it let them go.
#[test]
fn what_the_most_held_past_the_bound_lets_go_leaves_the_file_too() {
    let (dir, starts) = read_back_long();
    lives(&starts, &[], LATER);
    let gone = lives(&starts, &[], LATER + HOUR);
    assert_eq!(gone, MOST / 8 + 1, "to an eighth under the most");
    // Our council 000125 (F5): a node judges at every change of
    // presence, so judgements that let nothing go fall between the
    // one that did and the next start kept.
    let between = lives(&starts, &[], LATER + HOUR + 1);
    assert_eq!(between, 0, "nothing more goes");
    let more = asked(By::Person, LATER + HOUR);
    started(&starts, more, "kestrel", "h-more");
    let again = Starts::at(dir.path().join("starts.jsonl"));
    let held = past(&again).len();
    assert_eq!(held, MOST - MOST / 8 + 1, "read back without them");
    lives(&again, &[], LATER + HOUR);
    let gone = lives(&again, &[], LATER + 2 * HOUR);
    assert_eq!(gone, 0, "so none is let go a second time");
    // Once only: the start kept after that adds its line to the file as
    // it stands, a line no book wrote there among them.
    let file = dir.path().join("starts.jsonl");
    let mut marked = std::fs::read_to_string(&file).expect("the book");
    marked.push_str("left as it stands\n");
    std::fs::write(&file, marked).expect("the file is marked");
    let after = asked(By::Person, LATER + HOUR + 1);
    started(&starts, after, "kestrel", "h-after");
    let written = std::fs::read_to_string(&file).expect("the book");
    assert!(written.contains("left as it stands"), "written whole once");
    assert!(written.contains("h-after"), "and the start is added");
}

// Our council 000125 (F6): every book the most was tested on held
// starts dated within the day, so a most that counted before the
// day's dead had gone passed every test, and would let living
// holds' lines go in their place and say more went than did. The
// day's dead go first, unsaid, and the most counts what they leave.
#[test]
fn the_days_dead_go_before_the_most_counts_what_is_held() {
    let dead = landed(ospreys(NOW - 2 * DAY), "tern", "h-dead");
    let (_dir, starts) = read_back_long_after(&[dead]);
    assert_eq!(past(&starts).len(), MOST + 2, "read back whole");
    lives(&starts, &[], LATER);
    let gone = lives(&starts, &[], LATER + HOUR);
    assert_eq!(gone, MOST / 8 + 1, "the dead one isn't counted among them");
    assert_eq!(said_of(&starts, "tern", "h-dead"), NOTHING, "and is gone");
}
