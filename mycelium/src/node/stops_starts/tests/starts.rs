//! How an armed node starts a machine its watch would start, in
//! cases: which machines it keeps as stopped and where, which of
//! them a look has it start, how seldom, which machine another
//! stopped it may start too, that it starts none cordoned outright,
//! and that an asking starts a machine at its place for whom it was
//! made and keeps how it ended.

use std::fs;
use std::time::Duration;

use jiff::Timestamp;
use serde_json::json;
use tokio::time::Instant;

use super::acts::{asked, line, may, osprey, outside, skiff_beside_osprey, skiff_that_made_osprey};
use super::empties::{looks, only_kept_line};
use crate::balance::Act;
use crate::declared::{Effect, Taint};
use crate::facts::{self, Readiness};
use crate::node::stops_starts::acts::{ASKED_AGAIN_AFTER, Acting};
use crate::node::stops_starts::starts::{
    Begun, By, SETTLES_WITHIN, STOPPED, STOPPED_MOST, Started, Starting, due_start, forget_stopped,
    keep_stopped, stopped, to_start,
};
use crate::placement::CORDONED;
use crate::store::Store as _;

/// `names`, each its own.
pub(super) fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&one| one.to_owned()).collect()
}

/// What a provider says of a machine it stopped.
const TERMINATED: &str = "osprey-place is TERMINATED";

/// The machine `name` as skiff's node keeps it where its own way in
/// said, since `ago` seconds before `now`, that it is stopped, in
/// the words `by`.
pub(super) fn stopped_since(name: &str, (now, ago): (Timestamp, i64), by: &str) -> facts::Machine {
    let mut said = osprey(Some(0), 0, ago + 600);
    said.name = name.to_owned();
    said.state = Readiness::Stopped;
    said.stopped = Some(facts::Stopped {
        since: now.as_second() - ago,
        said: now.as_second() + 60,
        by: by.to_owned(),
    });
    said
}

/// One asking to start osprey, made whole for `skiff` as a look
/// begins it, with what root's file says of the machine and `by`
/// on whose word it is stopped, its line kept in `folder`:
/// answers what the look holds of its askings and of its starts.
async fn asked_started(
    skiff: &crate::node::Shared<crate::store::memory::Memory>,
    folder: &std::path::Path,
    by: By,
) -> (Acting, Started) {
    let (asking, started) = (Acting::default(), Started::default());
    assert!(asking.begin("osprey", Instant::now()), "its asking begins");
    let asked_of = ("osprey".to_owned(), Some(outside()), by);
    let held = (asking.clone(), started.clone());
    (skiff.clone())
        .asks_start(asked_of, held, folder.to_owned())
        .await;
    (asking, started)
}

/// The machine `name` stopped so ([`stopped_since`]) since `ago`
/// seconds before this moment.
fn reads_stopped(name: &str, ago: i64, by: &str) -> facts::Machine {
    stopped_since(name, (Timestamp::now(), ago), by)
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

// A node starts what another stopped too, so one that stopped
// nothing itself, or forgot what it stopped, still starts a machine:
// each machine root's file names whose record reads stopped on its
// provider's word, said by the node's own way in, for twenty
// minutes or more, is one a look may start, after those the node
// stopped itself and the last stopped first. One stopped less than
// twenty minutes ago isn't, so no machine is started inside twenty
// minutes of its stop whoever stopped it; nor is one that runs
// still, whose link rests or that holds the node off, one that says
// itself, one out of reach, or one nobody armed the node for.
#[test]
fn a_look_may_start_a_machine_another_stopped_twenty_minutes_ago_or_more() {
    let now = Timestamp::now();
    let reads_stopped = |name: &str, ago: i64, by: &str| stopped_since(name, (now, ago), by);
    let armed = may(&["osprey", "kestrel", "tern", "wren"]);
    let others = [
        reads_stopped("kestrel", 1_500, TERMINATED),
        reads_stopped("osprey", 3_000, TERMINATED),
    ];
    assert_eq!(
        to_start(&armed, &others, &[], now),
        names(&["osprey", "kestrel"]),
        "each that reads stopped, the first stopped first"
    );
    let kept = names(&["tern", "osprey"]);
    let all = to_start(&armed, &others, &kept, now);
    assert_eq!(
        all,
        names(&["kestrel", "tern", "osprey"]),
        "those the node stopped itself after them, each machine once"
    );
    let start = line(true, Act::Start, None);
    assert_eq!(
        due_start(&start, &armed, &all, &[], |one| one != "osprey").as_deref(),
        Some("tern"),
        "one it stopped itself is asked before one another stopped"
    );
    assert_eq!(
        due_start(&start, &armed, &all, &[], |one| one == "kestrel").as_deref(),
        Some("kestrel"),
        "and one another stopped where none of its own may be asked"
    );
    let twins = [
        reads_stopped("wren", 3_000, TERMINATED),
        reads_stopped("osprey", 3_000, TERMINATED),
    ];
    assert_eq!(
        to_start(&armed, &twins, &[], now),
        names(&["osprey", "wren"]),
        "two stopped in one second, by name"
    );
    assert_eq!(
        to_start(&may(&["kestrel"]), &others, &[], now),
        names(&["kestrel"]),
        "one nobody armed the node for isn't its to start"
    );
    let long = i64::try_from(ASKED_AGAIN_AFTER.as_secs()).expect("twenty minutes");
    assert_eq!(
        to_start(
            &armed,
            &[reads_stopped("osprey", long, TERMINATED)],
            &[],
            now
        ),
        names(&["osprey"]),
        "stopped twenty minutes ago"
    );
    let rests = format!("nothing was on it, {}", crate::link::at_rest::SAID);
    let holds = format!("busy {}", crate::link::membership::HOLD_OFF);
    let mut wordless = reads_stopped("osprey", 3_000, TERMINATED);
    wordless.stopped = None;
    let mut lost = osprey(Some(0), 0, 3_000);
    lost.state = Readiness::Unreachable;
    for (what, one) in [
        (
            "stopped a second short of twenty minutes ago",
            reads_stopped("osprey", long - 1, TERMINATED),
        ),
        (
            "one whose link rests",
            reads_stopped("osprey", 3_000, &rests),
        ),
        (
            "one that holds the node off",
            reads_stopped("osprey", 3_000, &holds),
        ),
        ("one that reads stopped on no word", wordless),
        ("one that says itself", osprey(Some(0), 0, 0)),
        ("one out of reach", lost),
    ] {
        assert_eq!(
            to_start(&armed, &[one], &[], now),
            Vec::<String>::new(),
            "{what} is none to start"
        );
    }
}

/// `machine` as the node holds it with the taint `key` on it, after
/// one that only prefers not, refusing work as hard as `effect`
/// says.
pub(super) fn marked(mut machine: facts::Machine, key: &str, effect: Effect) -> facts::Machine {
    let taint = |key: &str, effect| Taint {
        key: key.to_owned(),
        effect,
        why: "as a hand or the node laid it".to_owned(),
    };
    machine.declared.get_or_insert_with(Default::default).taints =
        vec![taint("person-works", Effect::PreferNot), taint(key, effect)];
    machine
}

// A machine cordoned outright, as one a hand set aside and then
// stopped is, is none to start, whoever stopped it: it would come
// up taking none. One the node's own cordon marks, which only
// prefers not, is started as any is; and so is one that refuses by
// another key, since the node lays such a taint of its own on each
// machine its ways mark as reaching world, and would else start
// none of those.
#[test]
fn a_look_starts_no_machine_cordoned_outright() {
    let now = Timestamp::now();
    let armed = may(&["heron", "kestrel", "osprey", "tern", "wren"]);
    let stopped = |name: &str, key: &str, effect| {
        marked(stopped_since(name, (now, 3_000), TERMINATED), key, effect)
    };
    let others = [
        stopped("heron", "person-rests", Effect::Never),
        stopped("kestrel", CORDONED, Effect::PreferNot),
        stopped("osprey", CORDONED, Effect::Never),
        stopped("tern", CORDONED, Effect::Never),
        stopped("wren", "world", Effect::Never),
    ];
    assert_eq!(
        to_start(&armed, &others, &[], now),
        names(&["heron", "kestrel", "wren"]),
        "of those another stopped, only one cordoned outright is none to start"
    );
    let kept = names(&["tern", "wren"]);
    assert_eq!(
        to_start(&armed, &others, &kept, now),
        names(&["heron", "kestrel", "wren"]),
        "nor is one the node stopped itself, where one it stopped that refuses by \
         another key is"
    );
    assert_eq!(
        to_start(&armed, &others[..2], &names(&["tern"]), now),
        names(&["heron", "kestrel", "tern"]),
        "one it stopped that it holds no record of is: a record alone bars a start"
    );
    let reached = [marked(
        super::machine("tern", None),
        CORDONED,
        Effect::Never,
    )];
    assert_eq!(
        to_start(&armed, &reached, &names(&["tern"]), now),
        names(&[]),
        "one it stopped is barred by its record though that reads other than stopped"
    );
}

// While the node's taints file was never read it can't tell which
// machines a line of it sets aside, and holds every machine from
// work by a taint of its own: one started then would come up and
// take none, so none is, of those another stopped or its own, as
// none is made.
#[test]
fn a_look_starts_none_while_its_taints_file_is_unread() {
    let now = Timestamp::now();
    let armed = may(&["kestrel", "osprey", "tern"]);
    let stopped = |name: &str, effect| {
        let record = stopped_since(name, (now, 3_000), TERMINATED);
        marked(record, "taints-unread", effect)
    };
    let unread = [
        stopped("kestrel", Effect::Never),
        stopped("osprey", Effect::Never),
    ];
    assert_eq!(
        to_start(&armed, &unread, &names(&["tern"]), now),
        names(&[]),
        "neither one another stopped nor one it stopped itself"
    );
    let read = [stopped("kestrel", Effect::PreferNot), unread[1].clone()];
    assert_eq!(
        to_start(&armed, &read[..1], &names(&["tern"]), now),
        names(&["kestrel", "tern"]),
        "the key that only prefers not is no such hold"
    );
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
    let (asking, started) = asked_started(&skiff, &folder, By::Look).await;
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("start osprey-vm TERN02\n"),
        "its provider is asked to start its place, told whom it was made for"
    );
    let line = only_kept_line(&folder);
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
    let (_, started) = asked_started(&skiff, &folder, By::Look).await;
    let line = only_kept_line(&folder);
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
    let ended = skiff.starts("osprey", None, By::Look).await;
    assert!(matches!(ended, Begun::NotOurs(_)), "{ended:?}");
    assert_eq!(asked(dir.path()), None, "its provider is asked nothing");
}

// A machine made beside the book that another stopped is started
// only where its record says this node made it, as it is stopped
// only there: the arming file alone doesn't make it this node's.
// One the node stopped itself was judged so as it was stopped, and
// is started whatever its record says. Its start ends as any does:
// a line of the day's file, and no other start for ten minutes.
#[tokio::test]
async fn a_machine_another_stopped_is_started_only_where_its_record_says_this_node_made_it() {
    for maker in [None, Some("kestrel")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut said = reads_stopped("osprey", 3_000, TERMINATED);
        said.made_by = maker.map(str::to_owned);
        let skiff = skiff_beside_osprey(dir.path(), &said, "exit 0");
        let ended = skiff.starts("osprey", Some(&outside()), By::Provider).await;
        assert!(
            matches!(&ended, Begun::NotOurs(why) if why.contains("doesn't say this node made it")),
            "a record that says {maker:?} made it: {ended:?}"
        );
        assert_eq!(asked(dir.path()), None, "its provider is asked nothing");
        let ended = skiff.starts("osprey", Some(&outside()), By::Look).await;
        assert_eq!(
            ended,
            Begun::Started,
            "one the node stopped itself, its record saying {maker:?} made it"
        );
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut said = reads_stopped("osprey", 3_000, TERMINATED);
    said.made_by = Some("skiff".to_owned());
    let skiff = skiff_beside_osprey(dir.path(), &said, "exit 0");
    let folder = looks(dir.path());
    let (asking, started) = asked_started(&skiff, &folder, By::Provider).await;
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("start osprey-vm TERN02\n"),
        "its provider is asked to start the place, told the asker, root's file names"
    );
    let line = only_kept_line(&folder);
    assert_eq!(
        (&line["start"], &line["ended"]),
        (&json!("osprey"), &json!("started")),
        "its end is kept as any start's: {line}"
    );
    assert_eq!(
        stopped(&folder).ok(),
        Some(Vec::new()),
        "it is kept as none the node stopped"
    );
    let now = Instant::now();
    assert!(
        !started.settled(now) && !asking.begin("osprey", now),
        "no other start begins yet, nor is the machine asked of again"
    );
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
    let ended = skiff.starts("osprey", None, By::Look).await;
    assert!(matches!(ended, Begun::NotOurs(_)), "{ended:?}");
    assert_eq!(asked(dir.path()), None, "it reads ready still");
    said.state = Readiness::Stopped;
    said.stopped = Some(facts::Stopped {
        since: 1_796_180_000,
        said: Timestamp::now().as_second() + 60,
        by: "osprey-place is TERMINATED".to_owned(),
    });
    skiff.store.put_machine(&said).expect("osprey is kept");
    for by in [By::Look, By::Provider] {
        assert_eq!(
            skiff.starts("osprey", None, by).await,
            Begun::Started,
            "a make of the book that reads stopped, stopped by {by:?}"
        );
    }
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("start osprey-place TERN01\n"),
        "its provider is asked once to start its place, told whom it was made for"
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
