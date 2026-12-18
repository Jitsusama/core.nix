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
use crate::facts::{self, Readiness, RunsListed};
use crate::node::stops_starts::acts::{ASKED_AGAIN_AFTER, Acting};
use crate::node::stops_starts::armed::May;
use crate::node::stops_starts::needs::{
    Asks, FORGOTTEN_AFTER, NEED_SAID, Need, due_at_need, settled, words,
};
use crate::node::stops_starts::starts::{SETTLES_WITHIN, Starting, keep_stopped, stopped};
use crate::node::tests::rests::lacking;
use crate::store::Store as _;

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

/// A pack that says one more by placers whose lists name `listed`
/// machines and are `short` of as many: what is asked for at once.
pub(super) fn at_once(short: u32, listed: u32) -> Pack {
    let held = json!({
        "runs": short, "cores": 8, "machines_short": short, "listed": listed,
        "said_by": ["heron"]
    });
    Pack {
        unplaced: Some(serde_json::from_value(held).expect("what is held unplaced")),
        ..pack(Verdict::OneMore, usize::try_from(short).ok())
    }
}

/// Heron, a machine a link reaches whose placer lists `machines`.
pub(super) fn lists(machines: &[&str]) -> facts::Machine {
    let mut heron = osprey(Some(0), 0, 0);
    "heron".clone_into(&mut heron.name);
    heron.runs_listed = Some(Box::new(RunsListed {
        machines: names(machines),
        lets_go: None,
    }));
    heron
}

/// Osprey as root's file arms a node for it, made beside the book.
fn armed_for_osprey() -> May {
    [("osprey".to_owned(), Some(outside()))]
        .into_iter()
        .collect()
}

/// Waits, for thirty seconds at the most, until skiff's provider
/// under `dir` was asked something, answering what.
async fn asked_soon(dir: &Path) -> Option<String> {
    for _ in 0..3_000 {
        if let Some(said) = asked(dir) {
            return Some(said);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    None
}

/// Waits, for thirty seconds at the most, until a day's file of
/// `folder` holds a line.
async fn kept_soon(folder: &Path) {
    let holds = |one: fs::DirEntry| {
        one.path().extension().is_some_and(|kind| kind == "jsonl")
            && one.metadata().is_ok_and(|about| about.len() > 0)
    };
    for _ in 0..3_000 {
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

// A look's own start is counted against nothing root's file says
// of the lists, so a look whose reading asks at once for what they
// lack begins none: the readings between looks start for the
// lists, each counted against root's most and the brake.
#[tokio::test]
async fn a_look_starts_none_itself_where_its_reading_asks_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir.path());
    keep_stopped(&folder, "osprey").expect("osprey is kept as stopped");
    let armed = armed_for_osprey();
    let (stopping, mut starting) = (Acting::default(), Starting::default());
    starting.at_once = true;
    let start = line(true, Act::Start, None);
    let held = (&stopping, &mut starting);
    skiff.starts_by(&start, &armed, held, &folder).await;
    assert!(
        stopping.begin("osprey", Instant::now()),
        "the look began no asking of its own"
    );
    assert_eq!(asked(dir.path()), None, "and its provider is asked nothing");
}

// Six machines were lacking for half an hour and one was started:
// a machine started counted as meeting the need once it was
// weighed, though its placer's word stayed as short until it
// listed the machine.
#[test]
fn a_machine_started_for_the_lists_is_settled_only_once_a_list_names_it() {
    let mut short = at_once(3, 12);
    short.weighed = names(&["kestrel", "osprey"]);
    let said = lacking(osprey(Some(0), 0, 0), Some(&[]));
    assert!(
        !settled("osprey", Some(&short), &[said.clone(), lists(&["kestrel"])]),
        "weighed and lacking nothing, and no list names it"
    );
    short.weighed = names(&["kestrel"]);
    assert!(
        settled("osprey", Some(&short), &[lists(&["kestrel", "osprey"])]),
        "a list names it, weighed or not"
    );
    let mut afar = lists(&["osprey"]);
    afar.state = Readiness::Unreachable;
    assert!(
        !settled("osprey", Some(&short), &[said, afar]),
        "the one list that names it is of a machine out of reach"
    );
}

// A machine started for what the lists lack is held against them
// from the second its asking begins until a list names it, and
// for an hour at the most: one asked for another need, and one
// its provider didn't start, never are.
#[test]
fn a_start_for_the_lists_is_held_against_them_until_listed_or_an_hour_on() {
    let (asks, began) = (Asks::default(), Instant::now());
    let never = |_: &str| false;
    assert!(
        asks.begin("osprey", began) && asks.begin("kestrel", began),
        "two are asked"
    );
    asks.for_lists("osprey");
    assert_eq!(
        asks.unlisted(began, never),
        1,
        "the one being asked for the lists, and not the one asked otherwise"
    );
    asks.end("osprey", began, true);
    asks.end("kestrel", began, true);
    let short = began + FORGOTTEN_AFTER - Duration::from_secs(1);
    assert_eq!(asks.unlisted(short, never), 1, "a second short of an hour");
    assert!(asks.begin("wren", began), "a third is asked");
    asks.for_lists("wren");
    asks.end("wren", began, false);
    assert_eq!(
        asks.unlisted(short, never),
        1,
        "one its provider didn't start is held against nothing"
    );
    assert_eq!(
        asks.unlisted(short, |one| one == "osprey"),
        0,
        "a list names it"
    );
    assert!(asks.begin("tern", began), "a fourth is asked");
    asks.for_lists("tern");
    asks.end("tern", began, true);
    assert_eq!(asks.unlisted(short, never), 1, "one started for the lists");
    assert_eq!(
        asks.unlisted(began + FORGOTTEN_AFTER, never),
        0,
        "an hour on"
    );
}

/// How many starts skiff's node, beside osprey that it stopped,
/// has out after two readings together say `short`, a start by a
/// look of its having ended well that second and root's file
/// letting `lists` machines stand started for the lists.
async fn out_after_a_looks_start(
    dir: &Path,
    short: Pack,
    lists: Option<usize>,
) -> (usize, Starting) {
    let skiff = skiff_beside_osprey(dir, &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir);
    keep_stopped(&folder, "osprey").expect("osprey is kept as stopped");
    let armed = armed_for_osprey();
    let (stopping, mut starting) = (Acting::default(), Starting::default());
    starting.started.at(Instant::now());
    starting.lists = lists;
    let mut reading = read(Some(Verdict::OneMore), 0);
    reading.pack = Some(Box::new(short));
    for _ in 0..2 {
        let held = (&stopping, &mut starting);
        skiff.starts_at_need(&reading, &armed, held, &folder).await;
    }
    (starting.asks.out(Instant::now(), |_| false), starting)
}

// What the lists lack is asked started though a look's start ended
// well that second: that start counts as one machine out and one no
// list names, and holds back the rest no longer. The machine so
// started is held against the lists, and where one unlisted is all
// that may stand so nothing is asked.
#[tokio::test]
async fn what_the_lists_lack_is_started_though_a_looks_start_just_ended_well() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (out, starting) = out_after_a_looks_start(dir.path(), at_once(3, 12), Some(8)).await;
    assert_eq!(out, 1, "three short of twelve listed: one more is begun");
    assert_eq!(
        asked_soon(dir.path()).await.as_deref(),
        Some("start osprey-vm TERN02\n"),
        "its provider is asked to start osprey"
    );
    kept_soon(&dir.path().join("stops-and-starts")).await;
    assert_eq!(
        starting.asks.unlisted(Instant::now(), |_| false),
        1,
        "and osprey is held against the lists until one names it"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (out, _) = out_after_a_looks_start(dir.path(), at_once(3, 2), Some(8)).await;
    assert_eq!(
        out, 0,
        "three short of two listed: the look's start is the one that may stand unlisted"
    );
    for (lists, why) in [
        (
            Some(1),
            "root lets one stand started for the lists, and the look's is that one",
        ),
        (None, "root's file arms no start for the lists"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (out, _) = out_after_a_looks_start(dir.path(), at_once(3, 12), lists).await;
        assert_eq!(out, 0, "three short of twelve listed: {why}");
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let short = pack(Verdict::OneMore, Some(3));
    let (out, _) = out_after_a_looks_start(dir.path(), short, Some(8)).await;
    assert_eq!(
        out, 0,
        "three short by no list: a look's start holds the rest ten minutes, as it did"
    );
}

/// Heron's placer's word, said at `minute` minutes after three: it
/// holds `runs` runs and its list is `short` of as many machines.
fn word(minute: u64, runs: u32, short: Option<u32>) -> facts::Unplaced {
    facts::Unplaced {
        said_at: format!("2026-12-18T03:{minute:02}:00Z"),
        runs,
        cores: runs.saturating_mul(8),
        longest_seconds: 1_000,
        machines_short: short,
    }
}

/// `machine` renamed `name`, its placer saying `word`.
fn saying(mut machine: facts::Machine, name: &str, word: facts::Unplaced) -> facts::Machine {
    name.clone_into(&mut machine.name);
    machine.unplaced = Some(Box::new(word));
    machine
}

/// A pack that says one more, one machine's worth, by what the
/// machines `said_by` hold unplaced: no list is short enough to ask
/// at once.
fn held_by(said_by: &[&str]) -> Pack {
    let held = json!({"runs": 1, "cores": 8, "machines_short": 1, "said_by": said_by});
    Pack {
        unplaced: Some(serde_json::from_value(held).expect("what is held unplaced")),
        ..pack(Verdict::OneMore, Some(1))
    }
}

/// Each of `words`, a machine and when its placer's word was said.
fn said(words: &[(&str, &str)]) -> Vec<(String, String)> {
    let own = |&(machine, at): &(&str, &str)| (machine.to_owned(), at.to_owned());
    words.iter().map(own).collect()
}

// A placer's word counts once toward the two readings: a reading
// that sums a word the last one counted held, said at the same
// time, adds nothing, however often it is read, and the next that
// sums none of them is the second. With two placers each word must
// be said anew since the reading counted. A reading that sums no word counts as it ever did,
// the need stands once two said it, and another verdict begins the
// count again and forgets the words counted.
#[test]
fn a_placers_word_counts_once_toward_the_two_readings() {
    let more = pack(Verdict::OneMore, Some(3));
    let first = said(&[("heron", "03:00")]);
    let second = said(&[("heron", "03:02")]);
    let mut need = Need::default();
    assert_eq!(need.read_said(Some(&more), &first), 0, "one reading alone");
    for _ in 0..3 {
        assert_eq!(
            need.read_said(Some(&more), &first),
            0,
            "the same word read again is no second reading"
        );
    }
    assert!(!need.together(), "one word is one reading");
    assert_eq!(
        need.read_said(Some(&more), &second),
        3,
        "the word said anew is the second"
    );
    assert_eq!(
        need.read_said(Some(&more), &second),
        3,
        "and the need stands while it is read again"
    );
    assert_eq!(need.read_said(Some(&pack(Verdict::AsIs, None)), &second), 0);
    assert_eq!(
        need.read_said(Some(&more), &second),
        0,
        "the count began again, and that word is its first"
    );
    assert_eq!(need.read_said(Some(&more), &second), 0, "read again");
    assert_eq!(need.read_said(Some(&more), &[]), 3, "a reading of no word");
    let mut need = Need::default();
    assert_eq!(need.read_said(Some(&more), &[]), 0, "no word, one reading");
    assert_eq!(need.read_said(Some(&more), &[]), 3, "no word, two together");
    let mut need = Need::default();
    let both = |heron, egret| said(&[("heron", heron), ("egret", egret)]);
    assert_eq!(need.read_said(Some(&more), &both("03:00", "03:00")), 0);
    assert_eq!(
        need.read_said(Some(&more), &both("03:00", "03:01")),
        0,
        "heron's word is the one counted, though egret's is new"
    );
    assert_eq!(
        need.read_said(Some(&more), &both("03:00", "03:02")),
        0,
        "and is still, however often egret says its own anew"
    );
    assert_eq!(
        need.read_said(Some(&more), &both("03:03", "03:02")),
        3,
        "each is said anew since the reading counted"
    );
}

// The words a reading sums are those of the machines its pack
// says made the sum, as the machines read hold them, each with
// when it was said: one that holds no run and whose list is short
// of none asks nothing and is left out, and so is a machine the
// pack doesn't name and one that says no word.
#[test]
fn the_words_a_reading_sums_are_those_that_ask() {
    let osprey = || osprey(Some(0), 0, 0);
    let machines = [
        saying(osprey(), "heron", word(0, 0, Some(3))),
        saying(osprey(), "egret", word(1, 2, None)),
        saying(osprey(), "ibis", word(2, 0, Some(0))),
        saying(osprey(), "stork", word(3, 0, None)),
        saying(osprey(), "crane", word(4, 5, Some(5))),
        osprey(),
    ];
    let held = held_by(&["heron", "egret", "ibis", "stork", "osprey"]);
    assert_eq!(
        words(Some(&held), &machines),
        said(&[
            ("heron", "2026-12-18T03:00:00Z"),
            ("egret", "2026-12-18T03:01:00Z")
        ]),
        "a list short of machines and a run held each ask"
    );
    assert_eq!(words(None, &machines), said(&[]), "no pack");
    let wordless = pack(Verdict::OneMore, Some(1));
    assert_eq!(
        words(Some(&wordless), &machines),
        said(&[]),
        "no word summed"
    );
}

// A node starts no machine at need on two readings of one word of
// a placer: with heron's word said once, reading after reading
// asks osprey's provider nothing, and the reading after heron says
// it anew asks its start.
#[tokio::test]
async fn no_machine_is_started_at_need_on_two_readings_of_one_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let heron = |minute| saying(osprey(Some(0), 0, 0), "heron", word(minute, 1, Some(1)));
    skiff.store.put_machine(&heron(0)).expect("heron is kept");
    let folder = looks(dir.path());
    keep_stopped(&folder, "osprey").expect("osprey is kept as stopped");
    let armed = armed_for_osprey();
    let (stopping, mut starting) = (Acting::default(), Starting::default());
    let mut short = read(Some(Verdict::OneMore), 0);
    short.pack = Some(Box::new(held_by(&["heron"])));
    for _ in 0..3 {
        let held = (&stopping, &mut starting);
        skiff.starts_at_need(&short, &armed, held, &folder).await;
    }
    assert_eq!(
        starting.asks.out(Instant::now(), |_| false),
        0,
        "three readings of one word begin no start"
    );
    assert_eq!(asked(dir.path()), None, "and its provider is asked nothing");
    skiff.store.put_machine(&heron(2)).expect("heron is kept");
    let held = (&stopping, &mut starting);
    skiff.starts_at_need(&short, &armed, held, &folder).await;
    assert_eq!(
        asked_soon(dir.path()).await.as_deref(),
        Some("start osprey-vm TERN02\n"),
        "the word said anew is the second reading, and osprey is asked started"
    );
    kept_soon(&folder).await;
}
