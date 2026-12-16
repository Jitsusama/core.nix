//! What the book owes a hold that lives: its newest start, past the
//! bound, for as long as the rule in the module above says.

use crate::declared::Kind;
use crate::node::starts::{CELL_AN_HOUR, HOUR, KEPT_MOST, Kept, Starts, WRITTEN_MOST};
use crate::wire::{By, Maker};

mod began;
mod bounded;
mod ended;
mod first_session;
mod listed;
mod names;
mod slept;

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

// A cell started in the morning runs all day, and the node takes
// thousands of starts meanwhile: the line that says who asked for
// it, what it is called, who may end it and what it sprouted from
// is held past the bound, beside it, for as long as a session
// names its hold.
#[test]
fn the_start_of_a_hold_a_session_names_outlasts_the_books_bound() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    crowded(&starts);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    assert_eq!(holds(&starts), KEPT_MOST, "beside the bound, not within");
    // Judged twice a day, as a node that never slept a day through
    // is, so each judgement past the first hour may let a start go.
    for half in 0..14 {
        lives(&starts, &[LIVE], LATER + half * (DAY / 2));
    }
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        ospreys_words(),
        "a week on, while a session names its hold"
    );
    assert_eq!(starts.landed_on(LIVE.1).as_deref(), Some(LIVE.0));
    assert_eq!(past(&starts), [LIVE.1], "and it alone is held so");
}

// A hold no session names is kept a day from its start and no
// longer: a link that is down says nothing of what lives on its
// far side, and a room gone for good must keep no line for ever.
#[test]
fn a_hold_no_session_names_goes_a_day_after_it_was_started() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[], LATER);
    lives(&starts, &[], NOW + DAY - 1);
    assert_eq!(
        said_of(&starts, GONE.0, GONE.1),
        ospreys_words(),
        "within the day"
    );
    lives(&starts, &[], NOW + DAY);
    assert_eq!(said_of(&starts, GONE.0, GONE.1), NOTHING, "a day on");
    assert!(past(&starts).is_empty(), "nothing is held past the bound");
}

// The day runs from when a session last named the hold, so a cell
// that ran for days is kept a day past its end.
#[test]
fn a_hold_is_kept_a_day_from_when_a_session_last_named_it() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    crowded(&starts);
    lives(&starts, &[LIVE], NOW + 3 * DAY);
    lives(&starts, &[], NOW + 4 * DAY - 1);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    lives(&starts, &[], NOW + 4 * DAY);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), NOTHING, "a day on");
}

// A judgement can come up short, as where a presence is read
// while it is written: a hold named a minute ago is kept, though
// its start is days old and went past the bound only since.
#[test]
fn one_judgement_that_misses_a_hold_loses_no_line() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    let then = NOW + 3 * DAY;
    lives(&starts, &[LIVE], then);
    crowded_at(&starts, then + HOUR);
    lives(&starts, &[], then + 2 * HOUR);
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        ospreys_words(),
        "missed once, two hours after it was named"
    );
    lives(&starts, &[LIVE], then + 2 * HOUR + 60_000);
    lives(&starts, &[], then + DAY + HOUR);
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        ospreys_words(),
        "and the day runs from when it was named again"
    );
}

// A node started again knows of no naming before it, and each
// link needs a while to say what lives on its machine: nothing
// goes in its first hour. A hold nobody names by then gets no new
// day for the restart, or a node started daily would keep every
// line for ever.
#[test]
fn a_node_started_again_lets_nothing_go_for_an_hour_and_gives_no_new_day() {
    let (dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW), GONE.0, GONE.1);
    crowded(&starts);
    drop(starts);
    let again = Starts::at(dir.path().join("starts.jsonl"));
    let up = NOW + 3 * DAY;
    lives(&again, &[], up);
    lives(&again, &[], up + HOUR - 1);
    for (machine, held) in [LIVE, GONE] {
        assert_eq!(
            said_of(&again, machine, held),
            ospreys_words(),
            "read back past the bound, and kept while the links come up"
        );
    }
    lives(&again, &[LIVE], up + HOUR);
    assert_eq!(said_of(&again, LIVE.0, LIVE.1), ospreys_words());
    assert_eq!(said_of(&again, GONE.0, GONE.1), NOTHING, "no new day");
}

// Only the newest start of a hold says what it is now: an older
// one goes for room as ever, and one held past the bound goes as
// its hold is started again.
#[test]
fn the_newest_start_of_a_hold_is_the_one_kept() {
    let (_dir, starts) = book();
    let called = |title: &str, at: i64| Kept {
        title: Some(title.to_owned()),
        ..ospreys(at)
    };
    started(&starts, called("Nets Cut", NOW), LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW + 1), LIVE.0, LIVE.1);
    crowds(&starts, 0..KEPT_MOST - 1, LATER);
    assert_eq!(holds(&starts), KEPT_MOST, "the book holds its most");
    assert!(past(&starts).is_empty(), "and isn't held: it isn't newest");
    crowds(&starts, KEPT_MOST - 1..KEPT_MOST, LATER);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    assert_eq!(past(&starts), [LIVE.1], "the newer is, once it goes too");
    started(&starts, called("Nets Dried", LATER), LIVE.0, LIVE.1);
    let named = starts.named();
    let title = named.of(LIVE.0, LIVE.1).and_then(|one| one.title.clone());
    assert_eq!(title.as_deref(), Some("Nets Dried"), "started again");
    assert_eq!(past(&starts), [crowd(0)], "and the one held past it went");
}

// A start dated over an hour ahead counts toward no hour, and
// holds no line either: it is taken as long ago, so only a
// session naming its hold keeps it, and a clock that ran ahead
// for a minute pins nothing for a month.
#[test]
fn a_start_dated_far_ahead_is_kept_only_while_its_hold_is_named() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW + 30 * DAY), LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW + 30 * DAY), GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[LIVE], LATER);
    lives(&starts, &[LIVE], LATER + HOUR);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    assert_eq!(said_of(&starts, GONE.0, GONE.1), NOTHING, "unnamed");
    lives(&starts, &[], LATER + HOUR + DAY - 1);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    lives(&starts, &[], LATER + HOUR + DAY);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), NOTHING, "a day unnamed");
}

// A clock a little ahead is no fault: a start dated within the
// hour ahead is kept as any other, as the hour's count takes it,
// and one dated past it isn't.
#[test]
fn a_start_dated_within_the_hour_ahead_is_kept_unnamed() {
    let (_dir, starts) = book();
    let judged = LATER + HOUR;
    let soon = persons("Nets Dried", judged + HOUR);
    let far = persons("Nets Sold", judged + HOUR + 1);
    started(&starts, soon, LIVE.0, LIVE.1);
    started(&starts, far, GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[], LATER);
    lives(&starts, &[], judged);
    let named = starts.named();
    assert!(named.of(LIVE.0, LIVE.1).is_some(), "an hour ahead");
    assert!(named.of(GONE.0, GONE.1).is_none(), "a millisecond more");
}

// An agent's start that counts within the hour stays within the
// bound while the person's later start of the same hold goes for
// room. The person's is the newest of the hold all the same, and
// it un-names the agent's starter: it is read so while the older
// one is within the bound, by a node started again from a file
// written whole, and once the older has gone for room too.
#[test]
fn a_start_held_past_the_bound_gives_way_to_no_older_one_of_its_hold() {
    let (dir, starts) = book();
    started(&starts, ospreys(LATER), LIVE.0, LIVE.1);
    started(&starts, persons("Nets Dried", LATER), LIVE.0, LIVE.1);
    crowded(&starts);
    let persons_words = [None, Some("Nets Dried".to_owned()), None, None];
    assert_eq!(past(&starts), [crowd(0).as_str(), LIVE.1]);
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        persons_words,
        "while the agent's older start is within the bound"
    );
    starts.lock().written = WRITTEN_MOST;
    started(&starts, asked(By::Person, LATER), "kestrel", "h-more");
    let again = Starts::at(dir.path().join("starts.jsonl"));
    assert_eq!(
        said_of(&again, LIVE.0, LIVE.1),
        persons_words,
        "read back from a file written whole"
    );
    started(
        &starts,
        asked(By::Person, LATER + 2 * HOUR),
        "kestrel",
        "h-last",
    );
    let agents = starts.newest(KEPT_MOST).into_iter();
    let agents = agents.filter(|one| one.started_by.is_some());
    assert_eq!(agents.count(), 0, "the book holds no start of the agent's");
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        persons_words,
        "and took the place of nothing held past the bound"
    );
}

// Every reader of a hold's newest start reads it past the bound:
// where a start was relayed from, which gates an end from afar,
// and the fence it ran its session in.
#[test]
fn a_start_past_the_bound_says_where_it_was_relayed_from_and_its_fence() {
    let (_dir, starts) = book();
    let relayed = Kept {
        relayed_from: Some("tern".to_owned()),
        resumes: Some("s-nets".to_owned()),
        ..ospreys(NOW)
    };
    started(&starts, relayed, "kestrel", "h-relayed");
    crowded(&starts);
    assert_eq!(past(&starts), ["h-relayed"]);
    let from = starts.relayed_from("h-relayed", "kestrel");
    assert_eq!(from.as_deref(), Some("tern"));
    let fence = starts.fence_of("s-nets", "kestrel", &[]);
    assert_eq!(fence, Some(Kind::Fence));
}

// A first judgement made while the clock ran ahead must not leave
// an hour that never ends: the hour runs from the earliest
// judgement there was.
#[test]
fn a_clock_set_back_leaves_no_hour_that_never_ends() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW - 2 * DAY), GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[], NOW + 30 * DAY);
    lives(&starts, &[], LATER);
    assert_eq!(said_of(&starts, GONE.0, GONE.1), ospreys_words());
    lives(&starts, &[], LATER + HOUR);
    assert_eq!(said_of(&starts, GONE.0, GONE.1), NOTHING, "an hour on");
}

// A node can hold more living cells than the book's bound. Each
// keeps its line, and the book takes what it is asked as ever: a
// new start is held and listed, since what is held past the bound
// takes no room within it.
#[test]
fn a_book_full_of_living_holds_takes_starts_as_ever() {
    let (_dir, starts) = book();
    let all: Vec<String> = (0..2 * KEPT_MOST).map(crowd).collect();
    for held in &all {
        started(&starts, asked(By::Person, NOW), "kestrel", held);
    }
    let claims: Vec<(&str, &str)> = all.iter().map(|held| ("kestrel", &**held)).collect();
    lives(&starts, &claims, LATER);
    // Under a day on, so the node settles once only, and each start
    // is over a day old by then: only its naming keeps it.
    lives(&starts, &claims, LATER + DAY - 1);
    let named = starts.named();
    let unnamed = all
        .iter()
        .filter(|held| named.of("kestrel", held).is_none());
    assert_eq!(unnamed.count(), 0, "every living hold keeps its line");
    assert_eq!(past(&starts).len(), KEPT_MOST, "half past the bound");
    let more = asked(By::Person, LATER + 2 * DAY);
    started(&starts, more, "kestrel", "h-more");
    started(&starts, ospreys(LATER + 2 * DAY), "kestrel", "h-agents");
    let newest = starts.newest(KEPT_MOST);
    let held = |one: usize| newest[one].held.clone();
    assert_eq!(held(KEPT_MOST - 1).as_deref(), Some("h-agents"), "taken");
    assert_eq!(held(0), Some(crowd(KEPT_MOST + 2)), "the oldest two went");
    assert_eq!(holds(&starts), KEPT_MOST, "within the bound as ever");
    assert_eq!(past(&starts).len(), KEPT_MOST + 2, "and are held past it");
}

// The book's file is written again from what the book holds, so
// what it holds past its bound is written too: a node started
// again after it still says who asked for a living cell.
#[test]
fn a_book_written_again_keeps_what_it_holds_past_its_bound() {
    let (dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    crowded(&starts);
    starts.lock().written = WRITTEN_MOST;
    started(&starts, asked(By::Person, LATER), "kestrel", "h-more");
    let file = dir.path().join("starts.jsonl");
    let written = std::fs::read_to_string(&file).expect("the book");
    assert_eq!(
        written.lines().count(),
        KEPT_MOST + 2,
        "the bound, and the two starts held past it"
    );
    let again = Starts::at(file);
    assert_eq!(said_of(&again, LIVE.0, LIVE.1), ospreys_words());
}

// A session's word grows nothing the book holds: a naming is kept
// only of a hold the book has a line of.
#[test]
fn a_naming_is_kept_only_of_a_hold_the_book_has_a_line_of() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    lives(&starts, &[LIVE, GONE, ("skiff", LIVE.1)], LATER);
    assert_eq!(namings(&starts), 1, "of the one hold it has a line of");
}

// A held id is drawn by chance, so two machines can each hold one
// under the same id. The start read as the newest under it is the
// later one, whichever of the two is held past the bound.
#[test]
fn the_newest_start_under_a_held_id_is_read_across_machines() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), "osprey", "h-twin");
    crowded(&starts);
    started(&starts, asked(By::Person, LATER), "tern", "h-twin");
    let held = past(&starts);
    assert!(held.iter().any(|held| held == "h-twin"), "osprey's is held");
    let landed = starts.landed_on("h-twin");
    assert_eq!(
        landed.as_deref(),
        Some("tern"),
        "the later, within the bound"
    );
    crowds(&starts, KEPT_MOST..2 * KEPT_MOST, LATER + 1);
    let landed = starts.landed_on("h-twin");
    assert_eq!(landed.as_deref(), Some("tern"), "and with both past it");
}

// A start held past the bound stays while an older start of its hold
// is within it, named or not, or the older would be read as the
// newest again: the person's start un-names the agent's for as long
// as the agent's line stands, and goes by the day once that has gone
// for room.
#[test]
fn a_start_past_the_bound_stays_while_an_older_one_of_its_hold_is_within() {
    let (_dir, starts) = book();
    started(&starts, ospreys(LATER), LIVE.0, LIVE.1);
    started(&starts, persons("Nets Dried", LATER), LIVE.0, LIVE.1);
    crowded(&starts);
    // Judged within each day, as a node that never slept a day
    // through is.
    lives(&starts, &[], LATER);
    lives(&starts, &[], LATER + DAY - 1);
    lives(&starts, &[], LATER + 2 * DAY - 2);
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        [None, Some("Nets Dried".to_owned()), None, None],
        "two days unnamed, the agent's start within the bound still"
    );
    let last = asked(By::Person, LATER + 2 * DAY);
    started(&starts, last, "kestrel", "h-last");
    lives(&starts, &[], LATER + 2 * DAY + 1);
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        NOTHING,
        "the agent's gone for room, it goes too"
    );
}

// A node started again from a file written whole holds within its
// bound what it held, however many starts are held past it: an
// agent's start that counts within the hour is let go by no older
// line read after it, and the person's later start of its hold, held
// past the bound, un-names it still, for each of two such holds.
#[test]
fn a_book_read_back_holds_within_its_bound_what_it_held() {
    let (dir, starts) = book();
    crowds(&starts, 0..2 * KEPT_MOST + 8, NOW);
    started(&starts, ospreys(LATER), "kestrel", "h-counted");
    started(&starts, ospreys(LATER), LIVE.0, LIVE.1);
    started(&starts, persons("Nets Dried", LATER), LIVE.0, LIVE.1);
    started(&starts, ospreys(LATER), "skiff", "h-second");
    started(&starts, persons("Nets Sold", LATER), "skiff", "h-second");
    crowds(&starts, 3 * KEPT_MOST..4 * KEPT_MOST, LATER);
    assert!(past(&starts).len() > KEPT_MOST, "over a bound held past it");
    starts.lock().written = WRITTEN_MOST;
    started(&starts, asked(By::Person, LATER), "kestrel", "h-more");
    let again = Starts::at(dir.path().join("starts.jsonl"));
    assert_eq!(within(&again), within(&starts), "the same within the bound");
    assert_eq!(past(&again), past(&starts), "and past it");
    for (hold, title) in [(LIVE, "Nets Dried"), (("skiff", "h-second"), "Nets Sold")] {
        assert_eq!(
            said_of(&again, hold.0, hold.1),
            [None, Some(title.to_owned()), None, None],
            "the person's start read as the newest of its hold"
        );
    }
}

// A file written again within the hour a node settles in holds every
// start read back, those of holds long dead too. Once the hour has
// let those go it is written again at the next start kept, and not
// only once it has doubled, or a node started again often would
// write its dead back for ever.
#[test]
fn a_file_written_while_the_node_settles_is_written_again_after() {
    let (dir, starts) = book();
    let file = dir.path().join("starts.jsonl");
    // As a file over its most stands, far from having doubled.
    let stands_over = || {
        let mut book = starts.lock();
        book.written = WRITTEN_MOST + 1;
        book.whole = WRITTEN_MOST;
    };
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW - 2 * DAY), GONE.0, GONE.1);
    // Its day ends between the hour's end and the judgement after.
    let late = ospreys(LATER + HOUR - DAY + 1);
    started(&starts, late, "tern", "h-late");
    crowded(&starts);
    lives(&starts, &[LIVE], LATER);
    starts.lock().written = WRITTEN_MOST;
    started(&starts, asked(By::Person, LATER), "kestrel", "h-more");
    let written = std::fs::read_to_string(&file).expect("the book");
    assert!(written.contains(GONE.1), "written back while it settles");
    stands_over();
    lives(&starts, &[LIVE], LATER + HOUR);
    let last = asked(By::Person, LATER + HOUR);
    started(&starts, last, "kestrel", "h-last");
    let written = std::fs::read_to_string(&file).expect("the book");
    assert!(
        written.contains(LIVE.1),
        "the living hold's start is written"
    );
    assert!(!written.contains(GONE.1), "and the dead hold's no more");
    // A hold that dies later waits for the file to double, or every
    // day's dead would cost a whole writing.
    stands_over();
    lives(&starts, &[LIVE], LATER + 2 * HOUR);
    assert_eq!(said_of(&starts, "tern", "h-late"), NOTHING, "let go since");
    let after = asked(By::Person, LATER + 2 * HOUR);
    started(&starts, after, "kestrel", "h-after");
    let written = std::fs::read_to_string(&file).expect("the book");
    assert!(
        written.contains("h-late"),
        "yet the file isn't written again"
    );
}

// Nor does the first judgement past the hour write the file early
// where it lets nothing go: an older start of a living hold, which
// a writing leaves out, stands in the file still.
#[test]
fn a_judgement_that_lets_nothing_go_writes_no_file_again() {
    let (dir, starts) = book();
    let cut = persons("Nets Cut", NOW);
    started(&starts, cut, LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW + 1), LIVE.0, LIVE.1);
    crowded(&starts);
    lives(&starts, &[LIVE], LATER);
    {
        let mut book = starts.lock();
        book.written = WRITTEN_MOST + 1;
        book.whole = WRITTEN_MOST;
    }
    lives(&starts, &[LIVE], LATER + HOUR);
    started(
        &starts,
        asked(By::Person, LATER + HOUR),
        "kestrel",
        "h-last",
    );
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    let written = std::fs::read_to_string(dir.path().join("starts.jsonl"));
    let written = written.expect("the book");
    assert!(written.contains("Nets Cut"), "the file stands as it was");
}

// An ask is judged by what is within the bound and what is landing
// still, whatever is held past the bound: a cell one start under its
// number with one landing still is refused the next, as admit
// refuses it.
#[test]
fn an_ask_is_judged_by_the_bound_and_what_is_landing() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    crowded(&starts);
    assert_eq!(past(&starts), [LIVE.1], "a start is held past the bound");
    for one in 1..CELL_AN_HOUR {
        let at = LATER + i64::try_from(one).expect("few");
        started(&starts, ospreys(at), "kestrel", "h-osprey");
    }
    let landing = starts.admit(ospreys(LATER + 100));
    assert!(landing.is_ok(), "its last may start, and is landing");
    let more = ospreys(LATER + 200);
    let would = starts.would_refuse(std::slice::from_ref(&more), 0);
    let would = would.map(|(_, why)| why);
    assert!(would.is_some(), "the start landing still counts");
    assert_eq!(would, starts.admit(more).err(), "as admit refuses it");
}

// Of one hold the start held past the bound is the newest, whatever
// the two are dated: an agent's start relayed from tern stays within
// the bound while the person's later start of its hold, asked a
// moment earlier by its clock, goes past it, and that one says the
// hold was relayed from nowhere, which gates an end from afar. An
// older start under the same id on another machine changes nothing.
#[test]
fn a_start_past_the_bound_is_its_holds_newest_whatever_its_date() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), "osprey", "h-split");
    let relayed = Kept {
        relayed_from: Some("tern".to_owned()),
        ..ospreys(LATER)
    };
    started(&starts, relayed, "kestrel", "h-split");
    let after = persons("Nets Dried", LATER - 1);
    started(&starts, after, "kestrel", "h-split");
    let from = starts.relayed_from("h-split", "kestrel");
    assert_eq!(from, None, "the one kept last, with both within the bound");
    crowded(&starts);
    assert_eq!(
        past(&starts),
        [crowd(0).as_str(), "h-split", "h-split"],
        "the person's and osprey's are held past the bound"
    );
    let from = starts.relayed_from("h-split", "kestrel");
    assert_eq!(from, None, "the person's start, relayed from nowhere");
    let landed = starts.landed_on("h-split");
    assert_eq!(landed.as_deref(), Some("kestrel"));
}

// Our council 000125 (F10): which machine relayed a hold's start was
// read of the newest start under its id on any machine, so another
// machine's later start under that id, which a far end may choose,
// left this machine's hold relayed from nowhere and gated every end
// of it from afar. It is read of this machine's hold alone.
#[test]
fn where_a_hold_was_relayed_from_is_read_of_its_own_machine_alone() {
    let (_dir, starts) = book();
    let relayed = Kept {
        relayed_from: Some("tern".to_owned()),
        ..ospreys(NOW)
    };
    started(&starts, relayed, "kestrel", "h-twin");
    started(&starts, ospreys(LATER), "osprey", "h-twin");
    let from = starts.relayed_from("h-twin", "kestrel");
    assert_eq!(from.as_deref(), Some("tern"), "whatever osprey holds");
    crowded(&starts);
    let from = starts.relayed_from("h-twin", "kestrel");
    assert_eq!(from.as_deref(), Some("tern"), "past the bound too");
    let landed = starts.landed_on("h-twin");
    assert_eq!(landed.as_deref(), Some("osprey"), "an end goes as it did");
}

// A naming dated over an hour ahead, as one made before the clock was
// set back, is dropped, as a start dated so is taken as long ago: it
// would else keep its hold's line until the clock caught up.
#[test]
fn a_naming_dated_far_ahead_is_dropped() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    lives(&starts, &[LIVE], LATER);
    assert_eq!(namings(&starts), 1, "named");
    lives(&starts, &[], NOW);
    assert_eq!(namings(&starts), 0, "two hours ahead of the clock now");
}

// Of two machines' holds under one held id the later dated start is
// the newest, wherever each is held and whichever was kept last, so
// the machine an end goes to never moves as a line goes for room.
#[test]
fn the_later_dated_start_under_a_held_id_is_read_wherever_each_is_held() {
    let (_dir, starts) = book();
    // Asked a millisecond later and kept first, as one that landed
    // sooner is.
    let later = persons("Nets Dried", LATER + 1);
    started(&starts, later, "osprey", "h-twin");
    started(&starts, ospreys(LATER), "tern", "h-twin");
    let landed = || starts.landed_on("h-twin");
    assert_eq!(landed().as_deref(), Some("osprey"), "both within");
    // The person's goes for room while the agent's counts its hour.
    crowded(&starts);
    assert_eq!(past(&starts), [crowd(0).as_str(), "h-twin"]);
    assert_eq!(landed().as_deref(), Some("osprey"), "the later past it");
    crowds(&starts, KEPT_MOST..2 * KEPT_MOST, LATER + 2 * HOUR);
    let twins = past(&starts).into_iter();
    assert_eq!(twins.filter(|held| held == "h-twin").count(), 2);
    assert_eq!(landed().as_deref(), Some("osprey"), "and both past it");
}

// Two machines' starts under one held id dated alike to the
// millisecond are told apart by the machines' names, the one that
// sorts last being the newest, wherever each is held and whichever
// was kept last: so the machine an end goes to doesn't move on a tie
// either, as a line goes for room.
#[test]
fn of_two_starts_under_a_held_id_dated_alike_one_machines_is_read_throughout() {
    let (_dir, starts) = book();
    // Kept first, and its machine's name sorts last.
    let first = persons("Nets Dried", LATER);
    started(&starts, first, "tern", "h-twin");
    started(&starts, ospreys(LATER), "kestrel", "h-twin");
    let landed = || starts.landed_on("h-twin");
    assert_eq!(landed().as_deref(), Some("tern"), "both within");
    // The person's goes for room while the agent's counts its hour.
    crowded(&starts);
    assert_eq!(past(&starts), [crowd(0).as_str(), "h-twin"]);
    assert_eq!(landed().as_deref(), Some("tern"), "one past it");
    crowds(&starts, KEPT_MOST..2 * KEPT_MOST, LATER + 2 * HOUR);
    let twins = past(&starts).into_iter();
    assert_eq!(twins.filter(|held| held == "h-twin").count(), 2);
    assert_eq!(landed().as_deref(), Some("tern"), "and both past it");
}

// Our hand mutant d22, which the read of a hold's relayer reaches no
// more since it reads its own machine's hold alone: between two
// machines' holds of one id each hold stands by its start past the
// bound. A clock set back is the case this stands for, and it does
// happen: the hold's older start, still within the bound, is then
// dated later than its newest, and must not make its machine the one
// an end goes to.
#[test]
fn a_holds_older_start_within_the_bound_doesnt_stand_for_it_between_machines() {
    let (_dir, starts) = book();
    started(&starts, ospreys(LATER), "kestrel", "h-twin");
    let after = persons("Nets Dried", LATER - 2);
    started(&starts, after, "kestrel", "h-twin");
    let between = persons("Hulls Scraped", LATER - 1);
    started(&starts, between, "osprey", "h-twin");
    let landed = || starts.landed_on("h-twin");
    assert_eq!(landed().as_deref(), Some("osprey"), "all within");
    // The person's two go for room while the agent's counts its hour.
    crowded(&starts);
    let twins = past(&starts).into_iter();
    assert_eq!(twins.filter(|held| held == "h-twin").count(), 2);
    assert_eq!(
        landed().as_deref(),
        Some("osprey"),
        "kestrel's hold stands by the person's start, dated before osprey's"
    );
}
