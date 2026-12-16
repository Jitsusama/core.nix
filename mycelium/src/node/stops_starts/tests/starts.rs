//! How an armed node starts a machine its watch would start, in
//! cases: which machines it keeps as stopped and where, which of
//! them a look has it start, how seldom, and that an asking starts
//! a machine at its place for whom it was made and keeps how it
//! ended.

use std::fs;
use std::time::Duration;

use jiff::Timestamp;
use serde_json::json;
use tokio::time::Instant;

use super::acts::{asked, line, may, osprey, outside, skiff_beside_osprey, skiff_that_made_osprey};
use super::empties::{kept_line, looks};
use crate::balance::Act;
use crate::facts::{self, Readiness};
use crate::node::stops_starts::acts::Acting;
use crate::node::stops_starts::starts::{
    Begun, SETTLES_WITHIN, STOPPED, STOPPED_MOST, Started, Starting, due_start, forget_stopped,
    keep_stopped, stopped,
};
use crate::store::Store as _;

/// `names`, each its own.
fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&one| one.to_owned()).collect()
}

// The machines a node stopped are a file of its looks' folder, a
// name a line, the last stopped last and each once: no file is
// none, a line that could be no machine's name is passed over, and
// a link in the file's place is read as nothing it kept.
#[test]
fn the_machines_a_node_stopped_are_kept_in_a_file_the_last_stopped_last() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = looks(dir.path());
    assert_eq!(stopped(&folder).ok(), Some(Vec::new()), "no file");
    for one in ["osprey", "kestrel", "osprey"] {
        keep_stopped(&folder, one).expect("it is kept");
    }
    assert_eq!(
        fs::read_to_string(folder.join(STOPPED)).ok().as_deref(),
        Some("kestrel\nosprey\n"),
        "a name a line, one stopped again moved last"
    );
    assert!(
        keep_stopped(&folder, "no machine").is_err(),
        "what could be no machine's name isn't kept"
    );
    let wren = names(&["wren"]);
    assert_eq!(forget_stopped(&folder, &wren).ok(), Some(false));
    let kestrel = names(&["kestrel"]);
    assert_eq!(forget_stopped(&folder, &kestrel).ok(), Some(true));
    assert_eq!(stopped(&folder).ok(), Some(names(&["osprey"])));
    fs::write(folder.join(STOPPED), "osprey\nno machine\n\nosprey\ntern\n").expect("the file");
    assert_eq!(
        stopped(&folder).ok(),
        Some(names(&["osprey", "tern"])),
        "each line that could be a name, once"
    );
    for count in 0..STOPPED_MOST + 2 {
        keep_stopped(&folder, &format!("wren-{count}")).expect("it is kept");
    }
    let kept = stopped(&folder).expect("the file reads");
    assert_eq!(kept.len(), STOPPED_MOST, "no more than it may hold");
    assert_eq!(
        kept.first().map(String::as_str),
        Some("wren-2"),
        "the first stopped let go"
    );
    fs::remove_file(folder.join(STOPPED)).expect("the file goes");
    fs::write(dir.path().join("elsewhere"), "osprey\n").expect("a file elsewhere");
    std::os::unix::fs::symlink(dir.path().join("elsewhere"), folder.join(STOPPED))
        .expect("a link in its place");
    assert!(stopped(&folder).is_err(), "a link isn't followed");
}

// A look has an armed node start a machine only where the node is
// the one to act and its watch would start one: the last machine it
// stopped that root's file names still, that doesn't say itself now
// and that may be asked. Its own machine, one nobody armed it for
// and a watch that would stop or empty start nothing.
#[test]
fn a_look_starts_the_last_machine_it_stopped_that_it_is_armed_for() {
    let armed = may(&["osprey", "kestrel", "skiff"]);
    let start = line(true, Act::Start, None);
    let kept = names(&["kestrel", "osprey"]);
    let any = |_: &str| true;
    assert_eq!(
        due_start(&start, &armed, &kept, &[], any).as_deref(),
        Some("osprey"),
        "the last it stopped"
    );
    assert_eq!(
        due_start(&start, &armed, &kept, &names(&["osprey"]), any).as_deref(),
        Some("kestrel"),
        "one that says itself now is passed over"
    );
    assert_eq!(
        due_start(&start, &may(&["kestrel"]), &kept, &[], any).as_deref(),
        Some("kestrel"),
        "as is one it is armed for no more"
    );
    assert_eq!(
        due_start(&start, &armed, &kept, &[], |one| one != "osprey").as_deref(),
        Some("kestrel"),
        "and one that may not be asked now"
    );
    assert_eq!(
        due_start(&start, &armed, &[], &[], any),
        None,
        "it stopped none"
    );
    assert_eq!(
        due_start(&start, &armed, &names(&["skiff"]), &[], any),
        None,
        "its own machine"
    );
    let stands_back = line(false, Act::Start, None);
    assert_eq!(
        due_start(&stands_back, &armed, &kept, &[], any),
        None,
        "not the one to act"
    );
    for act in [Act::Stop, Act::Empty] {
        let other = line(true, act, Some("tern"));
        assert_eq!(
            due_start(&other, &armed, &kept, &[], any),
            None,
            "its watch would {act:?}"
        );
    }
}

// After a start that ended well none begins for ten minutes, so the
// machine started is weighed before another is asked for; and the
// log is told once why the file of machines stopped can't be read.
#[test]
fn no_start_begins_inside_ten_minutes_of_one_that_ended_well() {
    let started = Started::default();
    let began = Instant::now();
    assert!(started.settled(began), "none ended yet");
    started.at(began);
    let short = began + SETTLES_WITHIN - Duration::from_secs(1);
    assert!(!started.settled(short), "a second short of ten minutes");
    assert!(started.settled(began + SETTLES_WITHIN), "ten minutes on");
    let mut starting = Starting::default();
    assert_eq!(starting.read(&Ok(Vec::new())), None);
    let unread = Err("it isn't a plain file".to_owned());
    let said = starting.read(&unread).expect("its log is told why");
    assert!(said.contains("it isn't a plain file"), "{said}");
    assert_eq!(starting.read(&unread), None, "told once");
    assert_eq!(starting.read(&Ok(Vec::new())), None);
    assert!(
        starting.read(&unread).is_some(),
        "and anew once it read between"
    );
}

// A machine made beside the book that the node stopped is started
// by the one provider the node asks, at the place and for the asker
// root's file says: its end is a line of the day's file, the
// machine is kept as stopped no longer, its asking ends and no
// other start begins for ten minutes.
#[tokio::test]
async fn a_machine_made_beside_the_book_is_started_where_the_arming_file_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir.path());
    keep_stopped(&folder, "osprey").expect("osprey is kept as stopped");
    let (asking, started) = (Acting::default(), Started::default());
    assert!(asking.begin("osprey", Instant::now()), "its asking begins");
    let asked_of = ("osprey".to_owned(), Some(outside()));
    let held = (asking.clone(), started.clone());
    skiff
        .clone()
        .asks_start(asked_of, held, folder.clone())
        .await;
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("start osprey-vm TERN02\n"),
        "its provider is asked to start its place, told whom it was made for"
    );
    let line = kept_line(&folder);
    assert_eq!(line["machine"], json!("skiff"));
    assert_eq!(line["word"], json!("armed"));
    assert_eq!(line["start"], json!("osprey"));
    assert_eq!(line["ended"], json!("started"));
    assert_eq!(
        stopped(&folder).ok(),
        Some(Vec::new()),
        "it is kept as stopped no longer"
    );
    assert!(
        !started.settled(Instant::now()),
        "no other start begins yet"
    );
    assert!(
        !asking.begin("osprey", Instant::now()),
        "nor is the machine asked of again inside twenty minutes"
    );
    assert!(asking.begin("kestrel", Instant::now()), "its asking ended");
}

// A machine its provider doesn't start stays one the node stopped,
// its line keeping the provider's words, and holds back no other
// start.
#[tokio::test]
async fn a_machine_its_provider_does_not_start_stays_one_it_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ends = "echo 'no such machine' >&2; exit 3";
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), ends);
    let folder = looks(dir.path());
    keep_stopped(&folder, "osprey").expect("osprey is kept as stopped");
    let (asking, started) = (Acting::default(), Started::default());
    assert!(asking.begin("osprey", Instant::now()), "its asking begins");
    let asked_of = ("osprey".to_owned(), Some(outside()));
    let held = (asking.clone(), started.clone());
    skiff
        .clone()
        .asks_start(asked_of, held, folder.clone())
        .await;
    let line = kept_line(&folder);
    assert_eq!(line["start"], json!("osprey"));
    let refused = line["ended"]["refused"].as_str().unwrap_or_default();
    assert!(refused.contains("no such machine"), "{line}");
    assert_eq!(stopped(&folder).ok(), Some(names(&["osprey"])));
    assert!(started.settled(Instant::now()), "no start ended well");
}

// A machine neither the book nor root's file says how to start is
// not this node's to start, and its provider is asked nothing; nor
// is a make whose time is up.
#[tokio::test]
async fn a_machine_nothing_says_how_to_start_is_left_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let ended = skiff.starts("osprey", None).await;
    assert!(matches!(ended, Begun::NotOurs(_)), "{ended:?}");
    assert_eq!(asked(dir.path()), None, "its provider is asked nothing");
}

// A make of the node's own book is started for whom it was made, by
// the asking every start of it shares, once its record reads
// stopped: while it reads ready still its provider is asked
// nothing, and it is no start that ended well.
#[tokio::test]
async fn a_make_of_the_book_is_started_for_whom_it_was_made() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut said = osprey(Some(0), 0, 600);
    let skiff = skiff_that_made_osprey(dir.path(), &said, "exit 0");
    let ended = skiff.starts("osprey", None).await;
    assert!(matches!(ended, Begun::NotOurs(_)), "{ended:?}");
    assert_eq!(asked(dir.path()), None, "it reads ready still");
    said.state = Readiness::Stopped;
    said.stopped = Some(facts::Stopped {
        since: 1_796_180_000,
        said: Timestamp::now().as_second() + 60,
        by: "osprey-place is TERMINATED".to_owned(),
    });
    skiff.store.put_machine(&said).expect("osprey is kept");
    assert_eq!(skiff.starts("osprey", None).await, Begun::Started);
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("start osprey-place TERN01\n"),
        "its provider is asked to start its place, told whom it was made for"
    );
}

// An asking to stop that ends well keeps the machine as one the
// node stopped, so a later look may start it.
#[tokio::test]
async fn a_machine_stopped_by_a_look_is_kept_as_one_to_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let asking = Acting::default();
    assert!(asking.begin("osprey", Instant::now()), "its asking begins");
    let asked_of = ("osprey".to_owned(), None);
    skiff
        .clone()
        .asks_stop(asked_of, asking, folder.clone())
        .await;
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("stop osprey-place TERN01\n")
    );
    assert_eq!(stopped(&folder).ok(), Some(names(&["osprey"])));
}
