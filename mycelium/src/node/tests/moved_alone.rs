//! A judgement of the sessions makes again only those that moved. A
//! session is made from its presence, the hold found of it and what
//! the book of starts names it, and is then compared with the one
//! held. Each judgement did both for every presence, whichever had
//! moved, and a judgement is asked at every write of any session's
//! presence: on a home with five hundred of them that was most of
//! what its node did. One that stands as it was made is neither made
//! nor compared again, and each thing that shapes one makes it again
//! when it moves alone.

use super::said_held::holds;
use super::told_lost::started;
use super::*;

/// When each presence here says it was written.
const AT: &str = "2026-12-08T17:00:00Z";

/// What skiff's session `id` says: addressed `address`, titled
/// `title`, the process `pid`.
fn says(id: &str, address: &str, title: &str, pid: u32) -> Value {
    json!({"session": id, "addresses": [address], "groups": [], "busy": false,
           "state": "listening", "title": title, "at": AT, "owner": {"pid": pid}})
}

/// What skiff's second session says, titled `title`.
fn second(title: &str) -> Value {
    says("s-2", "OAR002", title, 7002)
}

/// Stands three sessions of skiff's in `store`: `s-1` to `s-3`,
/// addressed OAR001 to OAR003, the processes 7001 to 7003.
fn three(store: &Memory) {
    store.start_here("s-1", says("s-1", "OAR001", "Rowing", 7001), true);
    store.start_here("s-2", second("Rowing"), true);
    store.start_here("s-3", says("s-3", "OAR003", "Rowing", 7003), true);
}

/// Skiff's node over `dir`, its sessions in `store` judged once and
/// nothing counted yet.
fn judged(dir: &Path, store: &Memory) -> Shared<Memory> {
    let skiff = started(dir, store);
    judged_tally::taken();
    skiff
}

/// Has `skiff` judge its sessions again: how many it made from their
/// presences, and how many it gave the state to compare.
pub(super) fn judged_again(skiff: &Shared<Memory>) -> (usize, usize) {
    judged_tally::taken();
    skiff.read_sessions();
    judged_tally::taken()
}

/// The session `id` as `skiff` holds it.
pub(super) fn held_as(skiff: &Shared<Memory>, id: &str) -> Session {
    let sessions = skiff.lock().state.sessions();
    let found = sessions.into_iter().find(|session| session.id == id);
    found.expect("a session held by that id")
}

// K205V7's sample of a home's node, 8 December 2026: a judgement of
// the sessions was 6.5% of all it did, three quarters of that making
// a session of each of 502 presences, naming it by the book and
// comparing it with the one held, at every write of any of them.
#[tokio::test]
async fn a_judgement_makes_and_compares_only_the_session_whose_presence_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let skiff = judged(dir.path(), &store);
    assert_eq!(judged_again(&skiff), (0, 0), "nothing moved");

    store.start_here("s-2", second("Bailing"), true);
    assert_eq!(judged_again(&skiff), (1, 1), "one of the three moved");
    let title = held_as(&skiff, "s-2").title;
    assert_eq!(title.as_deref(), Some("Bailing"), "and is held as it says");
    assert_eq!(judged_again(&skiff), (0, 0), "and then stands");
}

// Each thing that shapes a session makes it again where it moves
// alone, and no other session with it. First its presence's body: one
// its store reads as a body of its own is made and compared, and
// found the same. The store here reads so every presence written,
// though it says what it said; the one a node runs on hands back the
// body it held for a presence laid again as it stood, which stands.
#[tokio::test]
async fn a_presence_read_as_another_body_is_made_again_though_it_says_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let skiff = judged(dir.path(), &store);
    let before = held_as(&skiff, "s-2");

    store.start_here("s-2", second("Rowing"), true);
    assert_eq!(judged_again(&skiff), (1, 1), "its body is another");
    assert_eq!(held_as(&skiff, "s-2"), before, "which says the same");
}

// Whether it lives: its process ends and its presence stands as it
// was written.
#[tokio::test]
async fn a_session_whose_process_ended_is_made_again_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let skiff = judged(dir.path(), &store);
    assert_ne!(
        held_as(&skiff, "s-2").state,
        SessionState::Ended,
        "it lives"
    );

    store.ended(7002);
    assert_eq!(judged_again(&skiff), (1, 1), "its process ended");
    assert_eq!(
        held_as(&skiff, "s-2").state,
        SessionState::Ended,
        "so it ended"
    );
}

// The hold found of it: a holder here comes to hold its process.
#[tokio::test]
async fn a_session_newly_held_is_made_again_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let skiff = judged(dir.path(), &store);
    assert_eq!(held_as(&skiff, "s-2").held, None, "held by nothing");

    holds(dir.path(), "w2", 7002, &["pi"]);
    assert_eq!(judged_again(&skiff), (1, 1), "a hold is found of it");
    let held = held_as(&skiff, "s-2").held;
    assert_eq!(held.as_deref(), Some("w2"), "so it is held as that");

    holds(dir.path(), "w3", 7003, &["pi"]);
    assert_eq!(judged_again(&skiff), (1, 1), "and then of another alone");
}

// What the book of starts names it: its line comes to name its
// starter, its presence and its hold as they were.
#[tokio::test]
async fn a_session_the_book_newly_names_is_made_again_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    holds(dir.path(), "w2", 7002, &["pi"]);
    let skiff = judged(dir.path(), &store);
    assert_eq!(held_as(&skiff, "s-2").started_by, None, "started by none");

    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001"});
    let asked: starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = skiff.starts.admit(asked).expect("it may start");
    let landed = ("skiff".to_owned(), "w2".to_owned());
    skiff.starts.keep(admitted, Ok(landed), 0);
    assert_eq!(judged_again(&skiff), (1, 1), "the book names its hold");
    let starter = held_as(&skiff, "s-2").started_by;
    assert_eq!(
        starter.as_deref(),
        Some("OAR001"),
        "so it names its starter"
    );
}

// The machine it runs on, and since when that is out of reach. No
// store moves either and leaves the body as it was, since a presence
// says both, so each is moved as a store moves it.
#[tokio::test]
async fn a_session_elsewhere_that_moves_or_falls_out_of_reach_is_made_again_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let far = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                     "state": "idle", "at": AT});
    store.start_elsewhere("0e51", "tern", far.clone());
    let skiff = judged(dir.path(), &store);
    assert_eq!(held_as(&skiff, "0e51").machine, "tern", "it runs on tern");

    store.start_elsewhere("0e51", "wren", far);
    assert_eq!(judged_again(&skiff), (1, 1), "it runs on another");
    assert_eq!(held_as(&skiff, "0e51").machine, "wren", "and is held there");

    let since = jiff::Timestamp::now().as_millisecond() - 60_000;
    store.miss_unreachable("0e51", "wren", since, None);
    assert_eq!(judged_again(&skiff), (1, 1), "no link reaches it");
    let state = held_as(&skiff, "0e51").state;
    assert_eq!(state, SessionState::Unreachable, "so it is out of reach");
}

// Since when a session's machine is out of reach is the store's mark,
// laid in the copy this machine keeps of its presence, and no key of
// the record's own says it. So a reader of a session finds it under
// the record's `presence`, in the store's own name and unit.
#[tokio::test]
async fn a_session_elsewhere_out_of_reach_says_since_when_under_its_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let far = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                     "state": "idle", "at": AT});
    store.start_elsewhere("0e51", "tern", far);
    let skiff = judged(dir.path(), &store);
    let said = || serde_json::to_value(held_as(&skiff, "0e51")).expect("a record is said");
    let record = said();
    assert_eq!(
        record["presence"]["session"],
        json!("0e51"),
        "a session elsewhere says the presence it wrote"
    );
    assert_eq!(
        record["presence"].get("unreachableSince"),
        None,
        "and in reach bears no mark under it"
    );

    // A minute after its presence says it was written.
    let since: i64 = 1_796_749_260_000;
    store.miss_unreachable("0e51", "tern", since, None);
    skiff.read_sessions();
    let record = said();
    assert_eq!(
        record["state"],
        json!("unreachable"),
        "its record says it is out of reach"
    );
    assert_eq!(
        record["presence"]["unreachableSince"],
        json!(since),
        "and says since when under its presence, in milliseconds since the epoch"
    );
}

// Nothing is kept of a presence that is gone: what a judgement keeps
// is what it made of the presences it read, so a home that has seen
// ten thousand sessions holds what it made of those that stand.
#[tokio::test]
async fn a_judgement_keeps_nothing_of_a_presence_that_is_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let far = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                     "state": "idle", "at": AT});
    store.start_elsewhere("0e51", "tern", far);
    let skiff = judged(dir.path(), &store);
    assert_eq!(judged_tally::kept(), 4, "what it made of each is kept");

    store.remove_presence("0e51", "tern").expect("it goes");
    assert_eq!(judged_again(&skiff), (0, 0), "none of the rest moved");
    assert_eq!(judged_tally::kept(), 3, "and nothing is kept of it");
    let sessions = skiff.lock().state.sessions();
    let left: Vec<&str> = sessions.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(left, ["s-1", "s-2", "s-3"], "nor is it held");
}

// Whatever else set the sessions since a judgement kept what it made,
// the next gives the state every session, as each did before any was
// kept, so what it holds is what this judgement read.
#[tokio::test]
async fn a_judgement_after_the_sessions_were_set_by_another_hand_sets_them_all() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let skiff = judged(dir.path(), &store);

    skiff.lock().state.set_sessions(Vec::new());
    assert_eq!(judged_again(&skiff), (0, 3), "none made, each compared");
    assert_eq!(skiff.lock().state.sessions().len(), 3, "and each is held");
    assert_eq!(judged_again(&skiff), (0, 0), "and then they stand");
}

/// Has the hold `id` in `dir`'s held folder joined by `windows`, the
/// rest of its record as it was.
fn joined_by(dir: &Path, id: &str, windows: &Value) {
    let path = dir.join("held").join(format!("{id}.json"));
    let said = fs::read(&path).expect("its record");
    let mut record: Value = serde_json::from_slice(&said).expect("a record");
    record["windows"] = windows.clone();
    let record = serde_json::to_vec(&record).expect("a record");
    fs::write(path, record).expect("its record written");
}

// The window that last joined its hold: one joins it and then leaves,
// its presence and its hold's id as they were.
#[tokio::test]
async fn a_session_whose_hold_a_window_joins_or_leaves_is_made_again_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    holds(dir.path(), "w2", 7002, &["pi"]);
    let skiff = judged(dir.path(), &store);
    assert_eq!(held_as(&skiff, "s-2").window, None, "no window joined it");

    joined_by(dir.path(), "w2", &json!([{"terminal": "kitty", "id": "7"}]));
    assert_eq!(judged_again(&skiff), (1, 1), "a window joined its hold");
    let window = held_as(&skiff, "s-2").window.map(|window| window.id);
    assert_eq!(window.as_deref(), Some("7"), "so it is held in that");

    joined_by(dir.path(), "w2", &json!([]));
    assert_eq!(judged_again(&skiff), (1, 1), "and then left it");
    assert_eq!(held_as(&skiff, "s-2").window, None, "so it is in none");
}

// Another window joins its hold in place of the last, and a second
// joins beside one: it is made again by which window joined last,
// not by whether one joined, and a window leaving leaves it held.
// Another joining in place of the first, the last as it was, makes
// nothing again: the last alone is what a session says of them.
#[tokio::test]
async fn a_session_whose_hold_another_window_joins_is_made_again_and_stays_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    holds(dir.path(), "w2", 7002, &["pi"]);
    joined_by(dir.path(), "w2", &json!([{"terminal": "kitty", "id": "7"}]));
    let skiff = judged(dir.path(), &store);
    let window = |skiff: &Shared<Memory>| held_as(skiff, "s-2").window.map(|window| window.id);
    assert_eq!(window(&skiff).as_deref(), Some("7"), "held in the one");

    joined_by(dir.path(), "w2", &json!([{"terminal": "kitty", "id": "8"}]));
    assert_eq!(judged_again(&skiff), (1, 1), "another joined in its place");
    assert_eq!(window(&skiff).as_deref(), Some("8"), "so it is in that");

    let both = json!([{"terminal": "kitty", "id": "8"}, {"terminal": "kitty", "id": "9"}]);
    joined_by(dir.path(), "w2", &both);
    assert_eq!(judged_again(&skiff), (1, 1), "a second joined beside it");
    assert_eq!(window(&skiff).as_deref(), Some("9"), "the last to join");
    let other = json!([{"terminal": "kitty", "id": "6"}, {"terminal": "kitty", "id": "9"}]);
    joined_by(dir.path(), "w2", &other);
    assert_eq!(judged_again(&skiff), (0, 0), "the last stands, so it does");
    assert_eq!(window(&skiff).as_deref(), Some("9"), "in the last yet");
    joined_by(dir.path(), "w2", &json!([{"terminal": "kitty", "id": "8"}]));
    assert_eq!(judged_again(&skiff), (1, 1), "and the second left");
    assert_eq!(window(&skiff).as_deref(), Some("8"), "so the first again");

    joined_by(dir.path(), "w2", &json!([]));
    assert_eq!(judged_again(&skiff), (1, 1), "and then left it");
    let held = held_as(&skiff, "s-2");
    assert_eq!(
        (held.held.as_deref(), held.window),
        (Some("w2"), None),
        "so it is in none, and held as it was"
    );
}

/// Has the hold `id` in `dir`'s held folder count `joined` terminals
/// joined to it, and say `since` as when the last left, the rest of
/// its record as it was.
fn counting(dir: &Path, id: &str, joined: u32, since: Option<&str>) {
    let path = dir.join("held").join(format!("{id}.json"));
    let said = fs::read(&path).expect("its record");
    let mut record: Value = serde_json::from_slice(&said).expect("a record");
    record["joined"] = joined.into();
    record["unjoined_since"] = since.into();
    let record = serde_json::to_vec(&record).expect("a record");
    fs::write(path, record).expect("its record written");
}

// Joel, 9 December 2026: two sessions of his held on other machines
// lost their windows, and nothing said which they were. `window` names
// only a window that said which it is, which one joined from another
// machine doesn't, so a session with nobody on it and one with a
// window open elsewhere said the same.
#[tokio::test]
async fn a_session_says_how_many_terminals_its_hold_counts_and_is_made_again_as_that_moves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    holds(dir.path(), "w2", 7002, &["pi"]);
    let skiff = judged(dir.path(), &store);
    let says = |skiff: &Shared<Memory>, id: &str| {
        let said = serde_json::to_value(held_as(skiff, id)).expect("a record");
        (
            said.get("joined").cloned(),
            said.get("unjoined_since").cloned(),
        )
    };
    assert_eq!(
        says(&skiff, "s-2"),
        (None, None),
        "a hold from before the count"
    );

    counting(dir.path(), "w2", 0, Some(AT));
    assert_eq!(
        judged_again(&skiff),
        (1, 1),
        "its hold counts nobody joined"
    );
    assert_eq!(
        says(&skiff, "s-2"),
        (Some(json!(0)), Some(json!(AT))),
        "so it says none is, and since when"
    );
    assert_eq!(
        says(&skiff, "s-1"),
        (None, None),
        "one no holder keeps says neither"
    );

    counting(dir.path(), "w2", 2, None);
    assert_eq!(
        judged_again(&skiff),
        (1, 1),
        "two joined it, saying no window"
    );
    assert_eq!(
        says(&skiff, "s-2"),
        (Some(json!(2)), None),
        "so it says two"
    );

    counting(dir.path(), "w2", 1, Some(AT));
    assert_eq!(judged_again(&skiff), (1, 1), "one left");
    assert_eq!(
        says(&skiff, "s-2"),
        (Some(json!(1)), None),
        "a time is said only while none is joined"
    );
    assert_eq!(judged_again(&skiff), (0, 0), "and then it stands");
}

// The link that reached a session elsewhere goes: the words that
// joined it were that link's, so it is made again and nothing joins
// it. The link here goes once it has taken a run.
#[tokio::test]
async fn a_session_elsewhere_whose_link_goes_is_made_again_and_joined_by_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let far = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                     "state": "idle", "at": AT, "heldAs": "5e55aa01"});
    store.start_elsewhere("0e51", "heron", far);
    let skiff = judged(dir.path(), &store);
    let taken = skiff.asks.taking_a_run("heron");
    assert_eq!(judged_again(&skiff), (1, 1), "its link came");
    assert!(held_as(&skiff, "0e51").attach.is_some(), "so words join it");

    let ran = skiff.asks.run("heron", run_of("heron", "true")).await;
    assert!(ran.is_ok(), "the link takes a run: {:?}", ran.err());
    let took = tokio::time::timeout(PATIENCE, taken).await;
    assert!(matches!(took, Ok(Ok(_))), "which it is handed");
    let gone = async {
        while skiff.asks.there("heron").is_some() {
            tokio::task::yield_now().await;
        }
    };
    (tokio::time::timeout(PATIENCE, gone).await).expect("and then it goes");
    assert_eq!(judged_again(&skiff), (1, 1), "its link went");
    assert_eq!(held_as(&skiff, "0e51").attach, None, "so nothing joins it");
    assert_eq!(judged_again(&skiff), (0, 0), "and it stands so");
}

// A session elsewhere stands with the link that reaches it: the words
// that join it are asked of the links at each judgement and are the
// ones it was made with, so it is neither made nor compared again.
#[tokio::test]
async fn a_session_elsewhere_whose_link_stands_is_neither_made_nor_compared() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let far = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                     "state": "idle", "at": AT, "heldAs": "5e55aa01"});
    store.start_elsewhere("0e51", "heron", far);
    let skiff = judged(dir.path(), &store);
    let _link = skiff.asks.taking_a_run("heron");
    assert_eq!(judged_again(&skiff), (1, 1), "its link came");
    let joined = held_as(&skiff, "0e51").attach;
    assert!(joined.is_some(), "so words join it");

    assert_eq!(judged_again(&skiff), (0, 0), "and it stands with its link");
    assert_eq!(held_as(&skiff, "0e51").attach, joined, "joined as it was");
}

/// What the presence of skiff's ninth session says, titled `title`.
fn ninth(title: &str) -> Value {
    says("s-9", "OAR009", title, 7009)
}

/// The title `skiff` holds its ninth session by.
fn ninth_title(skiff: &Shared<Memory>) -> Option<String> {
    held_as(skiff, "s-9").title
}

// Where two presences say one session the state is given every one,
// so the later is the one held: what stands of each is kept all the
// same, and only the one that moved is made again.
#[tokio::test]
async fn of_two_presences_of_one_session_only_the_one_that_moved_is_made_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_here("k-1", ninth("Rowing"), true);
    store.start_here("k-2", ninth("Bailing"), true);
    let skiff = judged(dir.path(), &store);

    store.start_here("k-2", ninth("Sculling"), true);
    assert_eq!(judged_again(&skiff).0, 1, "the later alone moved");
    let title = ninth_title(&skiff);
    assert_eq!(title.as_deref(), Some("Sculling"), "and is held");

    store.start_here("k-1", ninth("Poling"), true);
    assert_eq!(judged_again(&skiff).0, 1, "the earlier alone moved");
    let title = ninth_title(&skiff);
    assert_eq!(title.as_deref(), Some("Sculling"), "the later still held");
}

// A presence that comes to say a session another says is such a
// second: the state is given both, though the one that stood was not
// made again, so the later stays the one held.
#[tokio::test]
async fn a_presence_that_comes_to_say_a_session_held_leaves_the_later_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_here("k-2", ninth("Bailing"), true);
    let skiff = judged(dir.path(), &store);

    store.start_here("k-1", ninth("Rowing"), true);
    assert_eq!(judged_again(&skiff).0, 1, "the one that came is made");
    let title = ninth_title(&skiff);
    assert_eq!(title.as_deref(), Some("Bailing"), "the later is held");
}

// And once two presences no longer say one session, the judgement
// after gives the state every one too: the session the later of them
// was held as is now the earlier's, whose presence never moved.
#[tokio::test]
async fn once_two_presences_stop_saying_one_session_the_one_left_is_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_here("k-1", ninth("Rowing"), true);
    store.start_here("k-2", ninth("Bailing"), true);
    let skiff = judged(dir.path(), &store);
    let title = ninth_title(&skiff);
    assert_eq!(title.as_deref(), Some("Bailing"), "the later is held");

    store.start_here("k-2", says("s-8", "OAR008", "Bailing", 7008), true);
    assert_eq!(judged_again(&skiff).0, 1, "the one that moved is made");
    let title = ninth_title(&skiff);
    assert_eq!(title.as_deref(), Some("Rowing"), "the one left is held");
}
