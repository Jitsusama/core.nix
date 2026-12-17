//! The hyphae a node took up from the workers that began them, read
//! at its socket: which worker began each, when it was taken up,
//! when its ledger here last moved and which sessions name it. A
//! hypha a worker's session made stands on the machine that took it
//! up as its README says, whether any session works on it still or
//! not, and this is what a reader tells the two apart by.

use std::time::{Duration, SystemTime};

use super::shown_alone::home_given;
use super::*;

/// A hypha tern began, which two sessions name.
const TERNS: &str = "QEST-20261216-TERNS1";

/// A hypha kestrel began, shared here no longer, which a carry
/// marked tern as having begun too.
const KESTRELS: &str = "QEST-20261216-KESTR1";

/// A hypha tern began whose taking up failed part way.
const HALF: &str = "QEST-20261216-HALFWY";

/// A hypha shared here that no worker began.
const HERES: &str = "QEST-20261216-HERES1";

/// A time the cases' marks and ledgers are written by, in seconds
/// from the first of 1970: six of an evening, by UTC.
pub(in crate::node) const SIX: u64 = 1_797_444_000;

/// Sets the file at `path` as written `at` seconds after the first
/// of 1970.
fn written_at(path: &Path, at: u64) {
    let file = fs::File::options().write(true).open(path);
    let at = SystemTime::UNIX_EPOCH + Duration::from_secs(at);
    file.and_then(|file| file.set_modified(at))
        .expect("the file's time of writing is set");
}

/// Lays `worker`'s mark of having begun `hypha` under `state`,
/// holding `mark`, as written `at`.
pub(in crate::node) fn marked(state: &Path, worker: &str, hypha: &str, mark: &str, at: u64) {
    let marks = state.join("begun").join(worker);
    fs::create_dir_all(&marks).expect("the worker's marks have a folder");
    fs::write(marks.join(hypha), mark).expect("the mark is laid");
    written_at(&marks.join(hypha), at);
}

/// Lays the file named `name` among the ledgers under `state`, as
/// written `at`.
fn ledger(state: &Path, name: &str, at: u64) {
    let ledgers = state.join("shared");
    fs::create_dir_all(&ledgers).expect("the ledgers have a folder");
    fs::write(ledgers.join(name), "{}\n").expect("the ledger's file is laid");
    written_at(&ledgers.join(name), at);
}

/// The presence of session `session`, by `address`, on `hypha`.
fn on_hypha(session: &str, address: &str, hypha: &str) -> Value {
    json!({"session": session, "addresses": [address], "groups": [], "busy": false,
           "state": "listening", "quest": hypha,
           "at": jiff::Timestamp::now().to_string()})
}

// The owner's ruling: a hypha a worker's session
// made arrives on the machine that takes it up as it stands, and
// what puts it down is a reading, never a write in the hypha. The
// node says what it took up and what it knows of each, and judges
// none of them left behind: that is its reader's to draw.
#[tokio::test]
async fn a_node_says_each_hypha_it_took_up_with_who_began_it_and_who_names_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // The node's socket goes beside its state, in a folder closed
    // to others, which it makes so only where none stands.
    let skiffs = dir.path().join("skiff");
    let closed = fs::DirBuilder::new().mode(0o700).create(&skiffs);
    closed.expect("skiff's folder, closed to others");
    let state = skiffs.join("state");
    marked(&state, "tern", TERNS, "taken\n", SIX + 55 * 60);
    ledger(&state, &format!("{TERNS}.json"), SIX + 70 * 60);
    ledger(&state, &format!("{TERNS}.since"), SIX + 90 * 60);
    marked(&state, "tern", KESTRELS, "taken\n", SIX + 120 * 60);
    marked(&state, "kestrel", KESTRELS, "taken\n", SIX);
    marked(&state, "tern", HALF, "", SIX);
    ledger(&state, &format!("{HERES}.json"), SIX);
    let store = Memory::default();
    let far = on_hypha("s-far", "FAR001", TERNS);
    let stands = store.put_presence("s-far", "tern", &far);
    stands.expect("it stands on tern");
    let mut parked = on_hypha("s-parked", "PARK01", TERNS);
    parked["state"] = json!("parked");
    store.start_here("s-parked", parked, false);
    store.start_here("s-gone", on_hypha("s-gone", "GONE01", TERNS), false);
    store.start_here("s-else", on_hypha("s-else", "ELSE01", HERES), true);
    // It shares hyphae, its ledgers and marks in its own state.
    let places = dir.path().join("places");
    let (skiff, _machines) = home_given(dir.path(), &store, &[], &[], |given| {
        given.sharing = Some(Places {
            quests: places.join("quests"),
            scratch: places.join("scratch"),
            home: places.join("home"),
            state: given.state.clone(),
        });
    });

    let said = skiff.answers("{\"TakenUp\": {}}").await;
    assert_eq!(
        said.pointer("/Ok/TakenUp/quests"),
        Some(&json!({
            KESTRELS: {
                "began_on": "kestrel",
                "taken_up": "2026-12-16T18:00:00Z",
                "last_write": null,
                "named_by": [],
            },
            TERNS: {
                "began_on": "tern",
                "taken_up": "2026-12-16T18:55:00Z",
                "last_write": "2026-12-16T19:30:00Z",
                "named_by": ["FAR001", "PARK01"],
            },
        })),
        "each hypha a worker began that was taken up whole, by the worker whose mark is the \
         oldest, with when its ledger here last moved, none where it is shared no longer, and \
         the sessions that name it, living or parked: {said}"
    );
    let made = said.pointer("/Ok/TakenUp/made").and_then(Value::as_str);
    let whole = made.is_some_and(|made| made.len() == "2026-12-16T18:00:00Z".len());
    let made = made.and_then(|made| made.parse::<jiff::Timestamp>().ok());
    let age = made.map(|made| jiff::Timestamp::now().as_second() - made.as_second());
    assert!(
        whole && age.is_some_and(|age| (0..60).contains(&age)),
        "and when the answer was made, a time in whole seconds: {said}"
    );
}
