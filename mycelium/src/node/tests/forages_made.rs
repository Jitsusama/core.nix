//! The cells a node makes for its forages, asked for again and
//! again. The forages' keeper asks at each word a session says, so
//! the cells made stand while nothing they are made of moved, and
//! each thing they are made of, moved alone after they were made,
//! shows in the cells asked for next.

use super::said_held::holds;
use super::told_lost::started;
use super::*;

/// The quest each session here works on, unless it says another.
const REEF: &str = "QEST-20261115-REEF01";

/// What skiff's session `id` says: addressed `address`, the process
/// `pid`, working on the quest of the reef.
fn says(id: &str, address: &str, pid: u32) -> Value {
    json!({"session": id, "addresses": [address], "groups": [], "busy": false,
           "state": "listening", "title": "Rowing", "quest": REEF,
           "at": "2026-12-16T13:00:00Z", "owner": {"pid": pid}})
}

/// Skiff's node over `dir`, three sessions of its own in `store`
/// judged once, the second held as `h-2`.
fn judged(dir: &Path, store: &Memory) -> Shared<Memory> {
    holds(dir, "h-2", 7002, &["pi"]);
    store.start_here("s-1", says("s-1", "OAR001", 7001), true);
    store.start_here("s-2", says("s-2", "OAR002", 7002), true);
    store.start_here("s-3", says("s-3", "OAR003", 7003), true);
    started(dir, store)
}

/// The cell of each of skiff's three sessions, as its forages are
/// asked for now, in the order of their addresses.
fn cells(skiff: &Shared<Memory>) -> [forage::Cell; 3] {
    let cells = forage_cells(&skiff.lock(), &skiff.machine, &skiff.starts);
    let cells = cells.as_slice().to_vec();
    cells.try_into().expect("a cell for each of the three")
}

/// Has skiff's second session say `word` as `said`, and all else as
/// it first said it, once the cells were made of what it said
/// before; then skiff judges its sessions and the cells are asked
/// for again.
fn second_says(
    skiff: &Shared<Memory>,
    store: &Memory,
    word: &str,
    said: Value,
) -> [forage::Cell; 3] {
    drop(cells(skiff));
    let mut body = says("s-2", "OAR002", 7002);
    body[word] = said;
    store.start_here("s-2", body, true);
    skiff.read_sessions();
    cells(skiff)
}

// The keeper asks at every word a session says, and nearly every
// such word is one no cell is made of.
#[tokio::test]
async fn the_cells_are_the_ones_made_before_while_nothing_they_are_made_of_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    let asked = || forage_cells(&skiff.lock(), &skiff.machine, &skiff.starts);
    let (first, again) = (asked(), asked());
    assert_eq!(first.len(), 3, "a cell for each session");
    assert_eq!(
        again.as_ptr(),
        first.as_ptr(),
        "asked for twice with nothing moved, they are the very cells made the first time"
    );
    let mut body = says("s-2", "OAR002", 7002);
    body["step"] = json!("reading");
    body["usage"] = json!({"turns": {"today": 3}});
    body["at"] = json!("2026-12-16T13:00:05Z");
    store.start_here("s-2", body, true);
    skiff.read_sessions();
    let after = asked();
    assert_eq!(
        after.as_ptr(),
        first.as_ptr(),
        "a session said words no cell is made of, so they are those cells still"
    );
}

#[tokio::test]
async fn a_cell_follows_what_its_session_says_of_its_joins_and_where_it_came_from() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    let [_, second, _] = cells(&skiff);
    assert_eq!(
        (second.serves.len(), second.relies.len(), &second.started_by),
        (0, 0, &None),
        "it says no join and no starter at first"
    );
    let join = json!([{"cell": "TERN01", "need": "a tow", "since": "2026-11-16T09:00:00Z"}]);
    let [_, second, _] = second_says(&skiff, &store, "serves", join.clone());
    let needs = |joins: &[forage::Join]| -> Vec<String> {
        joins.iter().map(|join| join.need.clone()).collect()
    };
    assert_eq!(
        (needs(&second.serves), needs(&second.relies)),
        (vec!["a tow".to_owned()], Vec::new()),
        "a need it took, said after its cell was made, is in the cell made next"
    );
    let [_, second, _] = second_says(&skiff, &store, "relies", join);
    assert_eq!(
        (second.serves.len(), second.relies.len()),
        (0, 1),
        "and so is a need it handed on, the one it took said no more"
    );
    let lineage = json!({"split_from": "OAR009", "split_into": ["OAR007"]});
    let [_, second, _] = second_says(&skiff, &store, "lineage", lineage);
    assert_eq!(
        (second.split_from.as_deref(), second.split_into),
        (Some("OAR009"), vec!["OAR007".to_owned()]),
        "and the cells it says it split from and into"
    );
    let [_, second, _] = second_says(&skiff, &store, "orchestratedBy", json!("TERN01"));
    assert_eq!(
        (second.started_by.as_deref(), second.started_by_book),
        (Some("TERN01"), false),
        "and the orchestrator it names, where the book names no starter of it"
    );
}

#[tokio::test]
async fn the_cells_follow_who_works_on_their_quest_and_who_holds_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    let said = |cells: &[forage::Cell; 3]| {
        let doubles = cells.each_ref().map(|cell| cell.doubles.join(" "));
        let borrows = cells.each_ref().map(|cell| cell.borrows.clone());
        (doubles, borrows)
    };
    let oar = |address: &str| Some(address.to_owned());
    assert_eq!(
        said(&cells(&skiff)),
        (
            ["s-2 s-3", "s-1 s-3", "s-1 s-2"].map(str::to_owned),
            [None, oar("OAR001"), oar("OAR001")]
        ),
        "three work on one quest, and the first holds its purpose"
    );
    let shoal = json!("QEST-20261115-SHOAL1");
    assert_eq!(
        said(&second_says(&skiff, &store, "quest", shoal)),
        (
            ["s-3", "", "s-1"].map(str::to_owned),
            [None, None, oar("OAR001")]
        ),
        "the second works on another quest from now, so it is no double of theirs"
    );
    assert_eq!(
        said(&second_says(&skiff, &store, "state", json!("parked"))),
        (
            ["s-3", "", "s-1"].map(str::to_owned),
            [None, None, oar("OAR001")]
        ),
        "back on their quest and parked, it is no living double of theirs either"
    );
    let subjects = json!(["harbour:tides"]);
    assert_eq!(
        said(&second_says(&skiff, &store, "subjects", subjects)),
        (
            ["s-2 s-3", "s-1 s-3", "s-1 s-2"].map(str::to_owned),
            [oar("OAR002"), None, oar("OAR002")]
        ),
        "living again and declaring a subject, it holds the quest's purpose from now"
    );
}

#[tokio::test]
async fn a_cell_follows_the_book_of_starts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    let [_, second, _] = cells(&skiff);
    assert_eq!(second.started_by, None, "the book names no starter yet");
    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001"});
    let asked: starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = skiff.starts.admit(asked).expect("it may start");
    let landed = ("skiff".to_owned(), "h-2".to_owned());
    skiff.starts.keep(admitted, Ok(landed), 0);
    let [first, second, _] = cells(&skiff);
    assert_eq!(
        (
            second.started_by.as_deref(),
            second.started_by_book,
            second.borrows,
            first.borrows.as_deref(),
        ),
        (Some("OAR001"), true, None, Some("OAR002")),
        "a start kept for its hold since the cells were made, with no session moved, names \
         its starter in the cells made next and has it hold its quest's purpose"
    );
    // A second session claims the hold, so the book can't say which
    // of the two it started.
    let mut third = says("s-3", "OAR003", 7002);
    third["at"] = json!("2026-12-16T13:00:05Z");
    store.start_here("s-3", third, true);
    skiff.read_sessions();
    let [first, second, _] = cells(&skiff);
    assert_eq!(
        (second.started_by, second.started_by_book, first.borrows),
        (None, false, None),
        "once another session claims that hold the book names neither its starter"
    );
}

// A lane a worker beside relayed is counted toward no cell on the
// machine it began on, so its forage there named no starter: the
// lane read itself as started by nobody on the one machine besides
// its asker's whose book keeps who asked. Its forage names the cell
// that line keeps as asking, as the node's listing does. Nothing
// weighs the word, so the lane holds its quest's purpose no sooner
// for it, as one the book counted toward a starter does.
#[tokio::test]
async fn a_cell_follows_the_cell_its_books_line_keeps_as_asking_a_relay() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    let at = jiff::Timestamp::now().as_millisecond();
    let asked = json!({"by": {"cell": "TERN01"}, "at": at, "words": "0a".repeat(32),
                       "asker": "01a1"});
    let line = json!({"at": at, "by": {"Agent": "fence"}, "relayed_from": "tern",
                      "relay_proven": true, "asked": asked});
    let relayed: starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = skiff.starts.admit(relayed).expect("it may start");
    let landed = ("skiff".to_owned(), "h-2".to_owned());

    skiff.starts.keep(admitted, Ok(landed), 0);

    let [first, second, _] = cells(&skiff);
    assert_eq!(
        (
            second.started_by.as_deref(),
            second.started_by_book,
            second.borrows.as_deref(),
            first.borrows,
        ),
        (Some("TERN01"), true, Some("OAR001"), None),
        "wanted the lane's forage to name the cell its line keeps as asking, from the \
         book, and the first of its quest to hold the purpose still"
    );
}
