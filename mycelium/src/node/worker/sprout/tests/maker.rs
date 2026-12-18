//! A lane sprouted on the machine that made this one: asked of that
//! machine with no repository, strict, and what stays refused.

use super::super::super::super::Shared;
use super::beside::{skiff_beside_machines, sprouts};
use super::ended::asks_socket;
use super::named::declares_a_worker;
use super::*;
use crate::declared::Kind;
use crate::facts::Attended;
use crate::placement::FenceKind;

/// Skiff as a worker that reads kestrel for itself as the machine
/// that made it ([`skiff_beside_machines`]), where kestrel is one of
/// the person's own: its node says a person works there, its record
/// declares no worker and no way to cut a tree, and its agent fence
/// opens a forge skiff's opens none of.
pub(in crate::node::worker) fn skiff_made_by_a_persons(
    dir: &Path,
) -> (Shared<Memory>, PathBuf, PathBuf) {
    let (skiff, given, book) = skiff_beside_machines(dir);
    declares_a_worker(&skiff);
    let mut kestrel = (skiff.store.machines().into_iter())
        .find(|one| one.name == "kestrel")
        .expect("kestrel's record");
    kestrel.attended = Attended::ByAPerson;
    let said = kestrel.declared.as_mut().expect("it declares");
    said.costs_money = false;
    said.trees = None;
    let fences = said.fence.as_mut().expect("its fences");
    let agents = fences.get_mut(&Kind::Fence).expect("its agent fence");
    agents.forges.insert("forge".to_owned());
    skiff
        .store
        .put_machine(&kestrel)
        .expect("its record is kept");
    (skiff, given, book)
}

// The machine that made a worker is no worker beside it, whatever
// this node reads of it: a refusal that says which machines a sprout
// could name names it among none.
#[tokio::test]
async fn the_machine_that_made_this_one_is_among_no_machines_a_sprout_could_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
    let _tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let asked = json!({"words": ["hello"], "on": "gull", "zone": "areas/rows"});
    let refused = sprouts(&skiff, asked).await.expect_err("no record of gull");
    assert!(
        refused.contains("it could be tern") && !refused.contains("kestrel"),
        "the machines it could be are tern alone, never the one that made skiff: {refused}"
    );
    assert!(
        kestrel.lock().expect("what kestrel was asked").is_empty(),
        "the machine that made skiff is asked nothing"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

// A machine only kept as having made this one, where this node reads
// none for itself as its maker, as one that declares no worker reads
// none, is its home and named by no sprout, with a zone or none.
#[tokio::test]
async fn a_machine_only_kept_as_having_made_this_one_is_refused_as_its_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // Skiff as its fixture stands declares no worker.
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
    for asked in [
        json!({"words": ["hello"], "on": "kestrel"}),
        json!({"words": ["hello"], "on": "kestrel", "zone": "none"}),
    ] {
        let refused = sprouts(&skiff, asked.clone()).await.expect_err("its home");
        assert!(
            refused.contains("it made skiff, whose home it is"),
            "{asked}: refused as the machine that made skiff, its home: {refused}"
        );
    }
    assert!(
        kestrel.lock().expect("what kestrel was asked").is_empty(),
        "the machine that made skiff is asked nothing"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

/// The one start `asked` holds, as the machine it was asked of took it.
fn the_one(asked: &Mutex<Vec<Start>>) -> Start {
    let asked = asked.lock().expect("what it was asked").clone();
    let [start] = asked.as_slice() else {
        panic!("it is asked one start: {asked:?}");
    };
    start.clone()
}

// A cell begins a cell wherever it runs. A session on a worker named
// the machine that made it and was refused, since that machine is its
// home and no worker beside it. It is asked of that machine as the
// one start its end of the link takes of a worker: a sprout's own
// command, strict, in a folder of the sprout's own, with no zone, no
// carry and no machine made, whether it names no zone or the word
// for no repository. Strict, where a lane on a worker declares the
// agent fence: a person's things are there, and its agent fence opens
// what the asking worker's doesn't.
#[tokio::test]
async fn a_session_sprouts_a_lane_with_no_repository_on_the_machine_that_made_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
    let words = "Count what began at home";
    for asked in [
        json!({"words": [words], "on": "kestrel"}),
        json!({"words": [words], "on": "kestrel", "zone": "none"}),
    ] {
        kestrel.lock().expect("what kestrel was asked").clear();
        let sprouted = sprouts(&skiff, asked.clone())
            .await
            .expect("it sprouts on the machine that made skiff");
        assert_eq!(
            (sprouted.machine.as_str(), sprouted.held.as_str()),
            ("kestrel", "0f0f0f0f"),
            "where kestrel says it began, asked as {asked}"
        );
        let start = the_one(&kestrel);
        let own = start.folder.as_deref().and_then(crate::sprout::own_id);
        assert!(
            own.is_some() && start.zone.is_none(),
            "in a folder of the sprout's own, with no zone to cut a tree for: {start:?}"
        );
        assert!(
            start.strict && !start.may_cost && !start.carries,
            "strict, making no machine and carrying nothing: {start:?}"
        );
        assert_eq!(
            start.work.fence.as_ref().map(|fence| fence.kind),
            Some(FenceKind::Strict),
            "declaring strict, as a lane does where a person's things are: {start:?}"
        );
        assert!(
            crate::sprout::is_a_sprouts(&start.command),
            "a sprout's own command, word for word: {start:?}"
        );
        let told = |word: &&String| word.contains(words) && word.contains("4UHC5Q");
        assert!(
            start.command.iter().any(|word| told(&word)),
            "its first words carry the words and who sprouted it: {start:?}"
        );
    }
    assert!(!given.exists(), "nothing was started on skiff");
    let book = fs::read_to_string(book).expect("a book");
    let line: Value = book
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["held"] == json!("0f0f0f0f"))
        .expect("the book keeps its start");
    assert_eq!(
        (&line["machine"], &line["by"], &line["started_by"]),
        (
            &json!("kestrel"),
            &json!({"Agent": "strict"}),
            &json!("4UHC5Q")
        ),
        "counted toward its cell, as landed on kestrel: {line}"
    );
    assert_eq!(
        line["sprouted_from"], "5e551011",
        "the book names the hold it was sprouted from: {line}"
    );
}

// A lane there is strict whatever its asker's hold runs in, so a hold
// the node says is strict sprouts one too, where beside a worker it
// sprouts nothing: no lane is looser than the one that asked for it.
#[tokio::test]
async fn a_strict_hold_sprouts_on_the_machine_that_made_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    let asked = json!({"words": ["hello"], "on": "kestrel"});
    let sprouted = sprouts(&skiff, asked)
        .await
        .expect("a strict hold sprouts a strict lane there");
    assert_eq!(sprouted.held, "0f0f0f0f", "where kestrel says it began");
    let start = the_one(&kestrel);
    assert_eq!(
        start.work.fence.as_ref().map(|fence| fence.kind),
        Some(FenceKind::Strict),
        "declaring strict, no looser than its asker: {start:?}"
    );
}

// The answer says the fence this node declared for the lane's start,
// so the cell that asked knows what its lane can't reach that its own
// hold can. A lane on the machine that made a worker is declared
// strict whatever its asker's hold runs in, and its answer says so,
// where one beside on a worker says the agent fence. It begins there
// with no repository, which its answer says too, with the folder
// that machine answered it began in.
#[tokio::test]
async fn a_sprout_on_the_machine_that_made_this_one_is_answered_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let _kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
    let asked = json!({"Sprout": {"words": ["Count what began at home"], "on": "kestrel"}});
    assert_eq!(
        asks_socket(&skiff, &asked).await,
        json!({"Ok": {"Sprouted": {
            "machine": "kestrel",
            "held": "0f0f0f0f",
            "address": "K0F0F0",
            "fence": "strict",
            "no_repository": true,
            "folder": "/basin/trees/cut",
        }}}),
        "kestrel, its hold, its session's address, the strict fence declared and no repository"
    );
}

// That machine cuts no tree and holds none of the asking hold's, so a
// lane there names no folder and no zone but the word for none, and
// one no link reaches is asked nothing. Each refusal is short and
// ends on what its asker can do.
#[tokio::test]
async fn a_sprout_on_the_machine_that_made_this_one_is_refused_a_zone_a_folder_or_no_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_made_by_a_persons(dir.path());
    let unreached = json!({"words": ["hello"], "on": "kestrel"});
    let refused = sprouts(&skiff, unreached).await.expect_err("no link");
    assert_eq!(
        refused,
        "no link here reaches kestrel, which made skiff, so 5e551011 sprouts nothing there \
         now: ask again once one does",
        "that no link reaches it, and what to do"
    );
    assert!(
        refused.len() <= 240,
        "a refusal of 240 letters at most: {refused}"
    );
    let kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
    for named in [
        json!({"words": ["hello"], "on": "kestrel", "zone": "areas/rows"}),
        json!({"words": ["hello"], "on": "kestrel", "folder": "rows"}),
        json!({"words": ["hello"], "on": "kestrel", "folder": "none"}),
    ] {
        let refused = sprouts(&skiff, named.clone()).await.expect_err("a tree");
        assert_eq!(
            refused,
            "kestrel made skiff and cuts no tree for a sprout, nor is 5e551011's tree there, \
             so a lane there begins with no repository: ask it there with no folder and no zone",
            "{named}: that it cuts no tree, and what to ask"
        );
        assert!(
            refused.len() <= 240,
            "a refusal of 240 letters at most: {refused}"
        );
    }
    assert!(
        kestrel.lock().expect("what kestrel was asked").is_empty(),
        "the machine that made skiff is asked nothing"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}
