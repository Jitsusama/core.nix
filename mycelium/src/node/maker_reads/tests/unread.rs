//! What a made machine's node asks its maker of a source its own
//! receptor reads: each unit no line said here told, and none of
//! those its receptor's lines did tell.
//!
//! IFMKPP's finding b6260067: a worker machine's reader of changes
//! reads the hosts its sign-in reaches, refuses every unit of any
//! other on a line of its own journal, and says itself `reading` all
//! the same. A node that took that say asked its maker of the whole
//! source no more, so the units its reader refused were told by
//! nobody. A reader of Slack that reads channels alone says itself
//! `reading` likewise (IFMKPP's finding f9c58ef0), and the rule names
//! no source, which the case of Slack pins.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use super::*;
use crate::declared::Declared;
use crate::node::sensing::Cell;
use crate::receptor::{Counts, Record, Source, State};
use crate::sense::Open;
use crate::share::exchange::Places;

/// A change of a repository the reader here reads.
const READ: &str = "changes/git.example/jsama/tern/12";

/// A change of a repository the reader here refuses every unit of.
const REFUSED: &str = "changes/git.example/jsama/osprey/7";

/// A channel of Slack the reader of Slack here tells.
const CHANNEL: &str = "slack/harbour/channels/C0123ABCD";

/// What waits on a person in Slack, which no reader here reads.
const WAITS: &str = "slack/harbour/mentions/U0123ABCD";

/// How often the reader here says it reads, in seconds.
const EVERY: u32 = 60;

/// Skiff's node in `dir`, a worker machine that reads wren for itself
/// as the machine that made it.
pub(super) fn made_by_wren(dir: &Path) -> Shared<Memory> {
    let state = dir.join("state");
    fs::create_dir_all(&state).expect("its state is made");
    fs::write(state.join("made-by"), "wren").expect("its maker is kept");
    let places = Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state,
    };
    let processes = Processes::Folder("/nowhere/proc".into());
    let mut skiff = holding_skiff(dir, Memory::default(), Some(places), processes);
    let a_workers = Declared {
        costs_money: true,
        ..Declared::default()
    };
    let declared = dir.join("declared.json");
    fs::write(&declared, serde_json::to_vec(&a_workers).expect("JSON"))
        .expect("this machine's declaration is written");
    skiff.declared = declared;
    assert_eq!(
        skiff.reads_its_maker().as_deref(),
        Ok("wren"),
        "it reads wren as its maker"
    );
    skiff
}

/// The cell at `address` as one that senses each of `units`.
pub(super) fn cell(address: &str, units: &[&str]) -> Cell {
    let wanting: Vec<Value> = units
        .iter()
        .enumerate()
        .map(|(at, unit)| json!({"id": format!("sense@{at}"), "kind": "sense", "said": unit}))
        .collect();
    let asked = crate::sense::asked(&json!({"wanting": wanting}));
    assert_eq!(asked.taken.len(), units.len(), "each sense is sound");
    Cell {
        address: address.to_owned(),
        taken: asked.taken,
        ..Cell::default()
    }
}

/// Has the cell AAAAAA of `skiff` sense each of `units`.
fn senses(skiff: &Shared<Memory>, units: &[&str]) {
    let cells = BTreeMap::from([("aaaaaa".to_owned(), cell("AAAAAA", units))]);
    let _ = (skiff.sensing).keep(cells, jiff::Timestamp::now().as_millisecond());
}

/// A line of what the change `unit` holds.
pub(super) fn line(unit: &str) -> Value {
    json!({"unit": unit, "fields": {"draft": "yes"}})
}

/// Has the reader of `skiff`, which runs as the worker's account, say
/// what `unit` holds, as it does through the worker socket.
async fn reader_says(skiff: &Shared<Memory>, unit: &str) {
    reader_says_of(skiff, "changes", line(unit)).await;
}

/// Has the reader of `source` of `skiff`, which runs as the worker's
/// account, say `line`, as it does through the worker socket.
async fn reader_says_of(skiff: &Shared<Memory>, source: &str, line: Value) {
    let found = skiff.lanes_found(source.to_owned(), vec![line]);
    let found = found.await.expect("the line is taken");
    let Response::Found {
        refused, unwanted, ..
    } = found
    else {
        panic!("a line is taken or refused: {found:?}")
    };
    assert_eq!((refused, unwanted), (0, 0), "a cell here senses it");
}

/// Has the receptor of changes of `skiff` stand as `state`, its last
/// say `after` seconds on from now.
fn receptor_stands(skiff: &Shared<Memory>, state: State, after: i64) {
    receptor_of(skiff, "changes", state, after);
}

/// Has the receptor of `source` of `skiff` stand as `state`, its last
/// say `after` seconds on from now.
fn receptor_of(skiff: &Shared<Memory>, source: &str, state: State, after: i64) {
    let now = jiff::Timestamp::now();
    let read_at = jiff::Timestamp::from_second(now.as_second() + after).expect("a time");
    let source = Source::of(source).expect("a source");
    let record = Record {
        source,
        realm: skiff.realm.clone(),
        state,
        since: now,
        read_at,
        every: EVERY,
        pid: std::process::id(),
        started: None,
        counts: Counts::default(),
    };
    let mut held = skiff.receptors.lock().expect("the receptors");
    held.insert(source, record);
}

/// The units of changes `skiff` would ask wren of, lowest first.
fn asked_of_wren(skiff: &Shared<Memory>) -> Vec<String> {
    asked_of(skiff, "changes")
}

/// The units of `source` `skiff` would ask wren of, lowest first.
fn asked_of(skiff: &Shared<Memory>, source: &str) -> Vec<String> {
    let (maker, mut asked) = skiff.asked_of_maker().expect("it reads a maker");
    assert_eq!(maker, "wren", "wren is asked");
    asked.remove(source).map_or_else(Vec::new, |to| to.units)
}

/// Has `skiff` take a table, kept under `dir`, that says the source
/// `slack`: a workspace's channels and what waits on a person there.
fn slack_is_said(skiff: &Shared<Memory>, dir: &Path) {
    let folder = dir.join("table");
    fs::create_dir(&folder).expect("its folder is made");
    let file = folder.join("senses.json");
    let text = json!({
        "open": ["slack/harbour"],
        "sources": {"slack": {
            "units": [
                [["harbour"], ["channels"], "id"],
                [["harbour"], ["mentions"], "id"]
            ],
            "fields": {"latest": "stamp"},
        }},
    });
    fs::write(&file, text.to_string()).expect("written");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).expect("its folder shut");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    let (open, why) = Open::read(Some(&file), &declarers);
    assert_eq!(why, None, "the table is taken");
    skiff.sensing.opened(&open);
}

// The finding itself, as the node asks over its link: with a reader
// here that says `reading` and told one change of the two a cell
// senses, having refused the other, wren is still asked of the one it
// refused, and of that one alone.
#[tokio::test]
async fn a_unit_the_reader_here_refused_is_still_asked_of_the_maker() {
    let dir = tempfile::tempdir().expect("a folder");
    let skiff = made_by_wren(dir.path());
    senses(&skiff, &[READ, REFUSED]);
    reader_says(&skiff, READ).await;
    receptor_stands(&skiff, State::Reading, 0);
    let Carried {
        skiff,
        mut hears,
        answering: _answering,
        carrying: _carrying,
    } = carried_to_wren(skiff).await;
    let reading = tokio::spawn(skiff.clone().read_through_maker());

    let asked: Value = serde_json::from_str(&heard(&mut hears).await).expect("it reads");
    let senses = &asked["asked"]["Senses"];
    assert_eq!(
        [&senses["source"], &senses["units"]],
        [&json!("changes"), &json!([REFUSED])],
        "wren is asked of the change the reader here refused, and not of the one it told: \
         {asked}"
    );
    reading.abort();
}

// A receptor that stands as reading, or as quiet, has read a unit only
// once a line of its own said it: until then its maker is asked of
// every unit, as before any reader stood here.
#[tokio::test]
async fn a_unit_no_line_said_here_told_is_asked_of_the_maker_though_a_receptor_reads() {
    for state in [State::Reading, State::Quiet] {
        let dir = tempfile::tempdir().expect("a folder");
        let skiff = made_by_wren(dir.path());
        senses(&skiff, &[READ, REFUSED]);
        receptor_stands(&skiff, state, 0);
        assert_eq!(
            asked_of_wren(&skiff),
            [REFUSED, READ],
            "no line said here yet, the receptor {state:?}: both are asked of wren"
        );
        reader_says(&skiff, READ).await;
        assert_eq!(
            asked_of_wren(&skiff),
            [REFUSED],
            "the one its reader told is asked of wren no more, the receptor {state:?}"
        );
    }
}

// What wren tells of a unit is wren's word and no reading made here,
// so a unit only wren told goes on being asked of wren.
#[tokio::test]
async fn a_unit_only_the_maker_told_is_asked_of_the_maker_still() {
    let dir = tempfile::tempdir().expect("a folder");
    let skiff = made_by_wren(dir.path());
    senses(&skiff, &[READ, REFUSED]);
    reader_says(&skiff, READ).await;
    receptor_stands(&skiff, State::Reading, 0);
    let asked = BTreeMap::from([(REFUSED.to_owned(), Kind::Strict)]);
    let told = skiff.take_from_maker("changes", vec![line(REFUSED)], &asked);
    told.await.expect("what wren read is taken");
    assert_eq!(
        asked_of_wren(&skiff),
        [REFUSED],
        "wren's own line of it leaves it wren's to read"
    );
}

// A sense of a repository is read here once a line said here told a
// change of it, and a repository no such line told is asked of wren.
#[tokio::test]
async fn a_unit_is_read_here_where_a_line_said_here_told_one_beneath_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let skiff = made_by_wren(dir.path());
    let (tern, osprey) = (
        "changes/git.example/jsama/tern",
        "changes/git.example/jsama/osprey",
    );
    senses(&skiff, &[tern, osprey]);
    reader_says(&skiff, READ).await;
    receptor_stands(&skiff, State::Reading, 0);
    assert_eq!(
        asked_of_wren(&skiff),
        [osprey],
        "tern's changes are read here, and osprey's are wren's to read"
    );
}

// A reader that runs as the node's own account says what it found at
// the node's own socket, and its line is a reading made here as the
// worker's account's is.
#[tokio::test]
async fn a_unit_a_reader_of_the_nodes_own_account_told_is_read_here_too() {
    let dir = tempfile::tempdir().expect("a folder");
    let skiff = made_by_wren(dir.path());
    senses(&skiff, &[READ, REFUSED]);
    let now = jiff::Timestamp::now().as_millisecond();
    let found = skiff.sensing.tray.found("changes", &[line(READ)], now);
    assert_eq!(found.map(|found| found.moved), Ok(1), "the line is taken");
    receptor_stands(&skiff, State::Reading, 0);
    assert_eq!(
        asked_of_wren(&skiff),
        [REFUSED],
        "the one it told is read here, and the other is wren's to read"
    );
}

// A reader that comes to refuse a unit it once told goes on saying
// `reading`: a unit no line of its told within three of its rounds
// before it last said it read, as late as a receptor may be before it
// reads as failing, is asked of wren again.
#[tokio::test]
async fn a_unit_the_reader_here_told_no_more_is_asked_of_the_maker_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let skiff = made_by_wren(dir.path());
    senses(&skiff, &[READ]);
    reader_says(&skiff, READ).await;
    let rounds = |rounds: i64| rounds * i64::from(EVERY);
    receptor_stands(&skiff, State::Reading, rounds(2));
    assert_eq!(
        asked_of_wren(&skiff),
        [""; 0],
        "told two rounds before the reader's last say, it is read here"
    );
    receptor_stands(&skiff, State::Reading, rounds(4));
    assert_eq!(
        asked_of_wren(&skiff),
        [READ],
        "told four rounds before the reader's last say, it is wren's to read again"
    );
}

// The rule names no source. A reader of Slack that reads channels
// alone says itself `reading` as the reader of changes does, and what
// waits on a person there, which it tells no line of, stays wren's to
// read; the channel is asked of wren until a line said here tells it.
#[tokio::test]
async fn a_unit_of_slack_no_line_said_here_told_is_asked_of_the_maker() {
    let dir = tempfile::tempdir().expect("a folder");
    let skiff = made_by_wren(dir.path());
    slack_is_said(&skiff, dir.path());
    senses(&skiff, &[CHANNEL, WAITS]);
    receptor_of(&skiff, "slack", State::Reading, 0);
    assert_eq!(
        asked_of(&skiff, "slack"),
        [CHANNEL, WAITS],
        "no line said here yet: both are asked of wren"
    );
    let latest = json!({"unit": CHANNEL, "fields": {"latest": "1796497260.000300"}});
    reader_says_of(&skiff, "slack", latest).await;
    assert_eq!(
        asked_of(&skiff, "slack"),
        [WAITS],
        "the channel its reader told is read here, and what waits is wren's to read"
    );
}
