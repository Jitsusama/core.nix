//! How an armed node starts machines between its looks, in cases:
//! which readings have it ask, how many machines at once, how long
//! a start it asked counts against the next, that a stop just
//! ended holds back no start, and that a look's own start waits on
//! those asked so.

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::json;
use tokio::time::Instant;

use super::acts::{asked, line, may, osprey, outside, skiff_beside_osprey};
use super::empties::{looks, only_kept_line};
use super::read;
use crate::balance::{Act, Pack, Verdict};
use crate::node::stops_starts::acts::{ASKED_AGAIN_AFTER, Acting};
use crate::node::stops_starts::armed::May;
use crate::node::stops_starts::needs::{Asks, NEED_SAID, Need, due_at_need, settled};
use crate::node::stops_starts::starts::{SETTLES_WITHIN, Starting, keep_stopped, stopped};
use crate::node::tests::rests::lacking;

/// `names`, each its own.
fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&one| one.to_owned()).collect()
}

/// A pack of two machines that says `verdict` and is `more`
/// machines' worth short.
fn pack(verdict: Verdict, more: Option<usize>) -> Pack {
    Pack {
        machines: 2,
        verdict: Some(verdict),
        more,
        ..Pack::default()
    }
}

/// Osprey as root's file arms a node for it, made beside the book.
fn armed_for_osprey() -> May {
    [("osprey".to_owned(), Some(outside()))]
        .into_iter()
        .collect()
}

/// Waits, for five seconds at the most, until skiff's provider
/// under `dir` was asked something, answering what.
async fn asked_soon(dir: &Path) -> Option<String> {
    for _ in 0..500 {
        if let Some(said) = asked(dir) {
            return Some(said);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    None
}

/// Waits, for five seconds at the most, until a day's file of
/// `folder` holds a line.
async fn kept_soon(folder: &Path) {
    let holds = |one: fs::DirEntry| {
        one.path().extension().is_some_and(|kind| kind == "jsonl")
            && one.metadata().is_ok_and(|about| about.len() > 0)
    };
    for _ in 0..500 {
        let files = fs::read_dir(folder).expect("the folder reads");
        if files.flatten().any(holds) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

// A reading between two looks has a node ask a start only once
// two together said one more: the first says nothing, the second
// says as many machines as the reading is short, one where it
// says no count, and a reading that says another verdict, or none,
// begins the count again.
#[test]
fn a_start_is_asked_once_two_readings_together_say_one_more() {
    assert_eq!(NEED_SAID, 2, "two readings together");
    let mut need = Need::default();
    let more = pack(Verdict::OneMore, None);
    assert_eq!(need.read(Some(&more)), 0, "one reading alone asks nothing");
    assert_eq!(need.read(Some(&more)), 1, "the second asks one machine");
    let three = pack(Verdict::OneMore, Some(3));
    assert_eq!(
        need.read(Some(&three)),
        3,
        "as many as the reading is short"
    );
    let none = pack(Verdict::OneMore, Some(0));
    assert_eq!(need.read(Some(&none)), 1, "never fewer than one");
    assert_eq!(need.read(Some(&pack(Verdict::AsIs, None))), 0, "as is");
    assert_eq!(need.read(Some(&more)), 0, "the count began again");
    assert_eq!(need.read(None), 0, "a reading of no pack");
    assert_eq!(need.read(Some(&more)), 0, "begins it again too");
    assert_eq!(need.read(Some(&pack(Verdict::OneFewer, None))), 0);
    assert_eq!(need.read(Some(&more)), 0, "and so does one fewer");
    assert_eq!(need.read(Some(&more)), 1);
}

// As many machines are asked started as are wanted, the last the
// node stopped first: its own machine, one nobody armed it for,
// one that says itself and one that may not be asked are passed
// over, and no more are named than there are.
#[test]
fn as_many_are_asked_as_are_wanted_the_last_stopped_first() {
    let armed = may(&["osprey", "kestrel", "tern", "skiff"]);
    let all = names(&["wren", "kestrel", "skiff", "tern", "osprey"]);
    let any = |_: &str| true;
    assert_eq!(
        due_at_need("skiff", &armed, &all, &[], 1, any),
        names(&["osprey"]),
        "one wanted: the last stopped"
    );
    assert_eq!(
        due_at_need("skiff", &armed, &all, &[], 2, any),
        names(&["osprey", "tern"]),
        "two wanted: the two last stopped, its own machine passed over"
    );
    assert_eq!(
        due_at_need("skiff", &armed, &all, &[], 9, any),
        names(&["osprey", "tern", "kestrel"]),
        "no more than there are, and none nobody armed it for"
    );
    assert_eq!(
        due_at_need("skiff", &armed, &all, &names(&["osprey"]), 2, any),
        names(&["tern", "kestrel"]),
        "one that says itself is none to start"
    );
    assert_eq!(
        due_at_need("skiff", &armed, &all, &[], 2, |one| one != "tern"),
        names(&["osprey", "kestrel"]),
        "one that may not be asked is passed over"
    );
    assert_eq!(
        due_at_need("skiff", &armed, &all, &[], 0, any),
        Vec::<String>::new(),
        "none wanted"
    );
}

// A start asked at need is out, counted against what the next
// reading wants, from its asking until its machine is weighed and
// lacks nothing, and for ten minutes at the most: several may be
// under way at once, each machine once, and one its provider didn't
// start is asked again no sooner than twenty minutes on.
#[test]
fn a_start_at_need_is_out_until_its_machine_is_weighed_or_ten_minutes_pass() {
    let asks = Asks::default();
    let began = Instant::now();
    let never = |_: &str| false;
    assert_eq!(asks.out(began, never), 0, "none asked yet");
    assert!(asks.begin("osprey", began), "its asking begins");
    assert!(!asks.begin("osprey", began), "one asking of a machine");
    assert!(asks.begin("kestrel", began), "another beside it");
    assert_eq!(asks.out(began, never), 2, "both under way");
    asks.end("osprey", began, true);
    asks.end("kestrel", began, false);
    assert_eq!(
        asks.out(began, never),
        1,
        "one started and not weighed yet; one refused is out no more"
    );
    assert!(
        !asks.begin("osprey", began),
        "the machine started isn't asked again while it is out"
    );
    let short = began + ASKED_AGAIN_AFTER - Duration::from_secs(1);
    assert!(
        !asks.begin("kestrel", short),
        "one refused isn't asked again inside twenty minutes"
    );
    assert_eq!(
        asks.out(began, |one| one == "osprey"),
        0,
        "weighed and lacking nothing, it is out no more"
    );
    assert!(
        asks.begin("osprey", began),
        "and may be asked again where it is stopped again"
    );
    asks.end("osprey", began, true);
    let late = began + SETTLES_WITHIN;
    assert_eq!(
        asks.out(late - Duration::from_secs(1), never),
        1,
        "a second short of ten minutes"
    );
    assert_eq!(asks.out(late, never), 0, "ten minutes on, whatever it says");
    assert!(
        asks.begin("kestrel", began + ASKED_AGAIN_AFTER),
        "twenty minutes on"
    );
}

// A machine started is settled once the reading weighs it among
// those that say their figures and its own record says a session
// there would lack nothing: one not weighed, one weighed that
// doesn't say its figures, one that lacks something and one that
// says nothing of what it lacks are each unsettled.
#[test]
fn a_machine_started_is_settled_once_weighed_and_lacking_nothing() {
    let mut weighs = pack(Verdict::AsIs, None);
    weighs.weighed = names(&["kestrel", "osprey"]);
    let said = lacking(osprey(Some(0), 0, 0), Some(&[]));
    let alone = std::slice::from_ref(&said);
    assert!(
        settled("osprey", Some(&weighs), alone),
        "weighed, and lacking nothing"
    );
    assert!(!settled("osprey", None, alone), "no pack read");
    assert!(
        !settled("osprey", Some(&pack(Verdict::AsIs, None)), alone),
        "not weighed"
    );
    assert!(!settled("osprey", Some(&weighs), &[]), "no record of it");
    let mut silent = weighs.clone();
    silent.unsaid = vec![crate::balance::Unsaid {
        machine: "osprey".to_owned(),
        lacks: vec![crate::balance::Lacks::FreshFacts],
    }];
    assert!(
        !settled("osprey", Some(&silent), alone),
        "weighed, but it doesn't say its figures"
    );
    let unfed = lacking(said.clone(), Some(&["tool-gateway"]));
    assert!(
        !settled("osprey", Some(&weighs), &[unfed]),
        "it lacks a sign-in"
    );
    let unsaid = lacking(said.clone(), None);
    assert!(
        !settled("osprey", Some(&weighs), &[unsaid]),
        "it says nothing of what it lacks"
    );
}

// A stop that ended a second ago holds back no start of its
// machine: the two are asked apart, and only a stop still under
// way keeps a start of that machine from beginning.
#[test]
fn a_stop_just_ended_holds_back_no_start_of_its_machine() {
    let (stopping, asks) = (Acting::default(), Asks::default());
    let now = Instant::now();
    assert!(!stopping.asks("osprey"), "nothing is asked yet");
    assert!(stopping.begin("osprey", now), "its stop begins");
    assert!(stopping.asks("osprey"), "its stop is under way");
    assert!(!stopping.asks("kestrel"), "and no other machine's");
    stopping.end("osprey", now);
    assert!(!stopping.asks("osprey"), "its stop ended");
    assert!(
        !stopping.begin("osprey", now),
        "no second stop inside twenty minutes"
    );
    assert!(
        asks.begin("osprey", now),
        "its start begins the second its stop ended"
    );
}

// A machine the node stopped is asked started between two looks,
// the second reading together that says one more: its provider is
// asked at the place and for the asker root's file says, the end is
// a line of the day's file, the machine is kept as stopped no
// longer, and it is out until it is weighed.
#[tokio::test]
async fn a_machine_it_stopped_is_started_the_second_reading_that_says_one_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir.path());
    keep_stopped(&folder, "osprey").expect("osprey is kept as stopped");
    let armed = armed_for_osprey();
    let (stopping, mut starting) = (Acting::default(), Starting::default());
    let short = read(Some(Verdict::OneMore), 0);
    let held = (&stopping, &mut starting);
    skiff.starts_at_need(&short, &armed, held, &folder).await;
    assert_eq!(asked(dir.path()), None, "one reading alone asks nothing");
    let held = (&stopping, &mut starting);
    skiff.starts_at_need(&short, &armed, held, &folder).await;
    assert_eq!(
        asked_soon(dir.path()).await.as_deref(),
        Some("start osprey-vm TERN02\n"),
        "its provider is asked to start its place, told whom it was made for"
    );
    kept_soon(&folder).await;
    assert_eq!(
        stopped(&folder).ok(),
        Some(Vec::new()),
        "it is kept as stopped no longer"
    );
    let line = only_kept_line(&folder);
    assert_eq!(line["start"], json!("osprey"));
    assert_eq!(line["ended"], json!("started"));
    assert_eq!(
        starting.asks.out(Instant::now(), |_| false),
        1,
        "it is out until it is weighed"
    );
}

// A machine whose stop is still under way is asked nothing at
// need, however many readings say one more.
#[tokio::test]
async fn a_machine_whose_stop_is_under_way_is_not_started_at_need() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir.path());
    keep_stopped(&folder, "osprey").expect("osprey is kept as stopped");
    let armed = armed_for_osprey();
    let (stopping, mut starting) = (Acting::default(), Starting::default());
    assert!(stopping.begin("osprey", Instant::now()), "its stop begins");
    let short = read(Some(Verdict::OneMore), 0);
    for _ in 0..3 {
        let held = (&stopping, &mut starting);
        skiff.starts_at_need(&short, &armed, held, &folder).await;
    }
    assert_eq!(
        starting.asks.out(Instant::now(), |_| false),
        0,
        "no start is begun"
    );
    assert_eq!(asked(dir.path()), None, "and its provider is asked nothing");
}

// A look whose watch holds one more begins no start of its own
// while one asked at need is out: the machine that one started is
// weighed first.
#[tokio::test]
async fn a_looks_own_start_waits_on_those_asked_at_need() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir.path());
    keep_stopped(&folder, "osprey").expect("osprey is kept as stopped");
    let armed = armed_for_osprey();
    let (stopping, mut starting) = (Acting::default(), Starting::default());
    let now = Instant::now();
    assert!(starting.asks.begin("kestrel", now), "one is asked at need");
    starting.asks.end("kestrel", now, true);
    let start = line(true, Act::Start, None);
    let held = (&stopping, &mut starting);
    skiff.starts_by(&start, &armed, held, &folder).await;
    assert!(
        stopping.begin("osprey", Instant::now()),
        "the look began no asking of its own"
    );
    assert_eq!(asked(dir.path()), None, "and its provider is asked nothing");
    assert_eq!(
        stopped(&folder).ok(),
        Some(names(&["osprey"])),
        "the machine stays one it stopped"
    );
}
