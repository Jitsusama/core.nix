//! What an armed node does by its look, in cases: which line has it
//! ask to stop a machine, how seldom it asks, and that an asking
//! stops only a make of its own book where the machine's own record,
//! said now, and what the node holds of it say nothing is there.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use tokio::time::Instant;

use crate::balance::{Act, Would};
use crate::declared::Kept;
use crate::facts::{self, Readiness};
use crate::made::Book;
use crate::node::stops_starts::acts::{ASKED_AGAIN_AFTER, Acting, Ended, due, due_to};
use crate::node::stops_starts::armed::{May, Outside};
use crate::node::stops_starts::{DRY, Line, ToEmpty};
use crate::node::tests::rests::under_its_limits;
use crate::node::tests::{holding_skiff, made_by};
use crate::node::{Processes, Shared};
use crate::store::Store as _;
use crate::store::memory::Memory;

/// A look's line by skiff's node, the one to act and to empty or
/// neither, whose watch would do `act` with `machine`.
pub(super) fn line(acts: bool, act: Act, machine: Option<&str>) -> Line {
    Line {
        at: "2026-12-16T09:00:00Z".to_owned(),
        machine: "skiff".to_owned(),
        word: DRY,
        acts,
        listening: false,
        yields_to: None,
        to_empty: ToEmpty {
            empties: acts,
            yields_to: None,
        },
        unknown: Vec::new(),
        unknown_more: 0,
        would: Some(Would {
            act,
            machine: machine.map(str::to_owned),
            since: "2026-12-16T08:40:00Z".to_owned(),
            abreast: Vec::new(),
        }),
        turned: false,
        stays: Vec::new(),
    }
}

/// The machines `names` as an arming file names them.
pub(super) fn may(names: &[&str]) -> May {
    names.iter().map(|&one| (one.to_owned(), None)).collect()
}

// A look has an armed node ask to stop a machine only where the
// node is the one to act, its watch would stop a machine, not empty
// it nor start one, and root's file names that machine: a node that
// stands back, a machine nobody armed it for and its own machine
// are each asked nothing.
#[test]
fn a_look_asks_to_stop_only_a_machine_the_node_is_armed_for() {
    let armed = may(&["osprey", "skiff"]);
    let stop = line(true, Act::Stop, Some("osprey"));
    assert_eq!(due(&stop, &armed), Some("osprey"), "one it is armed for");
    assert_eq!(due(&stop, &may(&["kestrel"])), None, "one it isn't");
    assert_eq!(due(&stop, &may(&[])), None, "armed for none");
    let stands_back = line(false, Act::Stop, Some("osprey"));
    assert_eq!(due(&stands_back, &armed), None, "not the one to act");
    for act in [Act::Empty, Act::Start] {
        let other = line(true, act, Some("osprey"));
        assert_eq!(due(&other, &armed), None, "its watch would {act:?}");
    }
    assert_eq!(
        due(&line(true, Act::Stop, None), &armed),
        None,
        "its watch names no machine"
    );
    assert_eq!(
        due(&line(true, Act::Stop, Some("skiff")), &armed),
        None,
        "its own machine"
    );
    let nothing = Line {
        would: None,
        ..line(true, Act::Stop, None)
    };
    assert_eq!(due(&nothing, &armed), None, "its watch would do nothing");
}

// One machine is asked at a time, and none again inside twenty
// minutes of its last asking's end, so a machine kept up or one its
// provider refused is asked no oftener than its watch first held it.
#[test]
fn one_machine_is_asked_at_a_time_and_none_again_inside_twenty_minutes() {
    let acting = Acting::default();
    let began = Instant::now();
    assert!(acting.begin("osprey", began), "the first asking begins");
    assert!(
        !acting.begin("kestrel", began),
        "none begins while one is under way"
    );
    assert!(
        !acting.begin("osprey", began),
        "nor the same machine's again"
    );
    acting.end("osprey", began);
    assert!(
        !acting.begin("osprey", began + ASKED_AGAIN_AFTER - Duration::from_secs(1)),
        "the machine isn't asked again inside twenty minutes of its asking's end"
    );
    assert!(
        acting.begin("kestrel", began + Duration::from_secs(60)),
        "another machine is, once the first asking ended"
    );
    acting.end("kestrel", began + Duration::from_secs(90));
    assert!(
        acting.begin("osprey", began + ASKED_AGAIN_AFTER),
        "and the first again twenty minutes on"
    );
}

/// Osprey as it says itself `ago` seconds before now: in reach, its
/// node holding `holds` programs running, its harness with `running`
/// heavy runs in hand.
pub(super) fn osprey(holds: Option<u32>, running: u32, ago: i64) -> facts::Machine {
    let mut machine = facts::measure("osprey", &facts::Sources::nowhere());
    machine.state = Readiness::Ready;
    machine.holds = holds;
    machine.measured_at = (Timestamp::now() - SignedDuration::from_secs(ago)).to_string();
    under_its_limits(machine, 0, running, false)
}

/// `said`, saying too that it is kept.
fn says_kept(mut said: facts::Machine) -> facts::Machine {
    said.declared.get_or_insert_default().kept = Kept::Yes;
    said
}

/// Skiff's node holding the book of one machine it made for TERN01,
/// osprey, a worker of its own that says itself as `said`; its
/// provider is a stand-in under `dir` that keeps what it was asked
/// in `asked` and ends as `ends` says.
pub(super) fn skiff_that_made_osprey(
    dir: &Path,
    said: &facts::Machine,
    ends: &str,
) -> Shared<Memory> {
    let skiff = skiff_beside_osprey(dir, said, ends);
    let until = Timestamp::now() + SignedDuration::from_hours(1);
    let mut made = made_by(&skiff.providers[0], "osprey", until);
    made.asker = Some("TERN01".to_owned());
    skiff.book.made(&made).expect("the make is booked");
    skiff
}

/// Skiff's node, whose book holds no make, with osprey a worker of
/// its own that says itself as `said`; the one provider it asks is
/// a stand-in under `dir` that keeps what it was asked in `asked`
/// and ends as `ends` says.
pub(super) fn skiff_beside_osprey(dir: &Path, said: &facts::Machine, ends: &str) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into());
    let mut skiff = holding_skiff(dir, Memory::default(), None, processes);
    skiff.store.put_machine(said).expect("osprey is kept");
    skiff.store.mark_worker("osprey", true);
    let provider = dir.join("provider");
    crate::stand_in::program(
        &provider,
        &format!(
            "#!/bin/sh\necho \"$1 $2 $MYCELIUM_ASKER\" >> '{asked}'\n{ends}\n",
            asked = dir.join("asked").display()
        ),
    );
    skiff.book = Book::at(dir.join("made.jsonl")).of_realm("work");
    skiff.providers = Arc::from(vec![provider.display().to_string()]);
    skiff
}

/// What an arming file says of osprey where the book doesn't hold
/// it.
pub(super) fn outside() -> Outside {
    Outside {
        place: "osprey-vm".to_owned(),
        asker: "TERN02".to_owned(),
    }
}

/// What skiff's provider was asked, none where it was asked nothing.
pub(super) fn asked(dir: &Path) -> Option<String> {
    fs::read_to_string(dir.join("asked")).ok()
}

// A make of the node's own book that says, now, that nothing is on
// it is stopped: its provider is asked to stop its place, for whom
// it was made.
#[tokio::test]
async fn a_make_that_says_nothing_is_on_it_is_stopped_by_its_provider() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    assert_eq!(
        skiff.keeps_up("osprey", Timestamp::now()),
        Vec::<String>::new(),
        "nothing keeps it up"
    );
    assert_eq!(
        skiff.stop_held_nothing("osprey", None).await,
        Ended::Stopped
    );
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("stop osprey-place TERN01\n"),
        "its provider is asked to stop its place, told whom it was made for"
    );
}

// What is there, or unknown, leaves a machine up and its provider
// unasked: a program its node holds, a count its node doesn't say, a
// heavy run in hand, a record said too long ago, a machine that is
// no worker of this node's, and a machine that says it is kept: an
// asking is judged as it is made, so one a look chose, or emptied,
// before the machine said so stops nothing.
#[tokio::test]
async fn a_machine_with_anything_on_it_or_unknown_of_it_is_left_up() {
    for (said, keeps, worker) in [
        (osprey(Some(2), 0, 0), "holds", true),
        (osprey(None, 0, 0), "holds", true),
        (osprey(Some(0), 1, 0), "runs", true),
        (osprey(Some(0), 0, 120), "old", true),
        (osprey(Some(0), 0, 600), "unheard", true),
        (osprey(Some(0), 0, 0), "lasting", false),
        (says_kept(osprey(Some(0), 0, 0)), "kept", true),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_that_made_osprey(dir.path(), &said, "exit 0");
        skiff.store.mark_worker("osprey", worker);
        let ended = skiff.stop_held_nothing("osprey", None).await;
        assert!(
            matches!(&ended, Ended::Kept(kept) if kept.iter().any(|one| one == keeps)),
            "it is kept by {keeps}: {ended:?}"
        );
        assert_eq!(asked(dir.path()), None, "its provider is asked nothing");
    }
}

// A machine out of reach is left up too, whatever its last record
// said: nothing says what is on it now.
#[tokio::test]
async fn a_machine_out_of_reach_is_left_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut said = osprey(Some(0), 0, 0);
    said.state = Readiness::Unreachable;
    let skiff = skiff_that_made_osprey(dir.path(), &said, "exit 0");
    let ended = skiff.stop_held_nothing("osprey", None).await;
    assert!(matches!(ended, Ended::Kept(_)), "it is kept: {ended:?}");
    assert_eq!(asked(dir.path()), None, "its provider is asked nothing");
}

// Only a make of this node's own book is its to stop, by a provider
// it still asks and while the make's time isn't up: a machine the
// book doesn't hold, one whose provider the node asks no more and
// one past its time are left up, saying why, and no provider is
// asked.
#[tokio::test]
async fn only_a_standing_make_of_its_own_book_is_a_nodes_to_stop() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let ended = skiff.stop_held_nothing("kestrel", None).await;
    assert!(
        matches!(&ended, Ended::NotOurs(why) if why.contains("no make of it")),
        "a machine its book doesn't hold: {ended:?}"
    );
    skiff.providers = Arc::from(Vec::new());
    let ended = skiff.stop_held_nothing("osprey", None).await;
    assert!(
        matches!(&ended, Ended::NotOurs(why) if why.contains("no longer asks")),
        "a make whose provider it asks no more: {ended:?}"
    );
    assert_eq!(asked(dir.path()), None, "no provider is asked");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let provider = dir.path().join("provider").display().to_string();
    let past = made_by(
        &provider,
        "osprey",
        Timestamp::now() - SignedDuration::from_secs(1),
    );
    skiff.book.made(&past).expect("a later make is booked");
    let ended = skiff.stop_held_nothing("osprey", None).await;
    assert!(
        matches!(&ended, Ended::NotOurs(why) if why.contains("time is up")),
        "a make past its time: {ended:?}"
    );
    assert_eq!(asked(dir.path()), None, "no provider is asked");
}

// A machine the book doesn't hold, as one made beside the node and
// reached by a line of its ways, is stopped as root's file says: at
// the place and for the asker its line names, by the one provider
// the node asks, and only where the machine itself says this node
// made it. A make the book holds is stopped as the book says,
// whatever the file says of it.
#[tokio::test]
async fn a_machine_outside_its_book_is_stopped_as_the_arming_file_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut said = osprey(Some(0), 0, 0);
    said.made_by = Some("skiff".to_owned());
    let mut skiff = skiff_beside_osprey(dir.path(), &said, "exit 0");
    let ended = skiff.stop_held_nothing("osprey", None).await;
    assert!(
        matches!(&ended, Ended::NotOurs(why) if why.contains("says no place of it")),
        "a file that names it alone: {ended:?}"
    );
    assert_eq!(asked(dir.path()), None, "no provider is asked");
    let ended = skiff.stop_held_nothing("osprey", Some(&outside())).await;
    assert_eq!(
        ended,
        Ended::Stopped,
        "a file that says its place and asker"
    );
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("stop osprey-vm TERN02\n"),
        "the node's provider is asked to stop the place, told the asker, the file names"
    );
    let both = [skiff.providers[0].clone(), "/nowhere/lend".to_owned()];
    skiff.providers = Arc::from(both.to_vec());
    let ended = skiff.stop_held_nothing("osprey", Some(&outside())).await;
    assert!(
        matches!(&ended, Ended::NotOurs(why) if why.contains("2 providers")),
        "a node that asks two providers can't tell whose it is: {ended:?}"
    );

    for maker in [None, Some("kestrel")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut said = osprey(Some(0), 0, 0);
        said.made_by = maker.map(str::to_owned);
        let skiff = skiff_beside_osprey(dir.path(), &said, "exit 0");
        let ended = skiff.stop_held_nothing("osprey", Some(&outside())).await;
        assert!(
            matches!(&ended, Ended::NotOurs(why) if why.contains("doesn't say this node")),
            "a machine that says {maker:?} made it: {ended:?}"
        );
        assert_eq!(asked(dir.path()), None, "no provider is asked");
    }

    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let ended = skiff.stop_held_nothing("osprey", Some(&outside())).await;
    assert_eq!(
        ended,
        Ended::Stopped,
        "a make of its book the file says more of"
    );
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("stop osprey-place TERN01\n"),
        "it is stopped as the book says"
    );
}

// A provider that refuses leaves the machine up, and the asking's
// end says the provider's own words.
#[tokio::test]
async fn a_stop_its_provider_refuses_leaves_the_machine_up_in_its_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ends = "echo 'osprey-place is not yours to stop' >&2\nexit 1";
    let skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), ends);
    let ended = skiff.stop_held_nothing("osprey", None).await;
    assert!(
        matches!(&ended, Ended::Refused(why) if why.contains("is not yours to stop")),
        "its provider's words: {ended:?}"
    );
}

// An asking's end is kept as a line of its day's file, beside the
// looks', and lets the next asking begin: which machine was asked
// stopped, by whose node, and how it ended.
#[tokio::test]
async fn an_askings_end_is_kept_as_a_line_and_lets_the_next_begin() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(3), 0, 0), "exit 0");
    let folder = dir.path().join("stops-and-starts");
    fs::create_dir(&folder).expect("the folder");
    let acting = Acting::default();
    assert!(acting.begin("osprey", Instant::now()), "the asking begins");
    skiff
        .clone()
        .asks_stop(("osprey".to_owned(), None), acting.clone(), folder.clone())
        .await;
    let day = Timestamp::now().to_zoned(jiff::tz::TimeZone::UTC).date();
    let kept = fs::read_to_string(folder.join(format!("{day}.jsonl"))).expect("the day's file");
    let line: Value = serde_json::from_str(kept.trim()).expect("one line");
    assert_eq!(
        (
            &line["machine"],
            &line["word"],
            &line["stop"],
            &line["ended"]
        ),
        (
            &json!("skiff"),
            &json!("armed"),
            &json!("osprey"),
            &json!({"kept": ["holds"]})
        ),
        "the line says whose node asked, of which machine and how it ended: {line}"
    );
    assert!(
        acting.begin("kestrel", Instant::now()),
        "the next asking may begin"
    );
}

// Who empties is judged apart from who stops and starts, so a look
// empties by the one and stops by the other: a node that stands
// down from stops and is the one to empty is due to empty, and one
// that acts and stands down from emptying is due to stop alone.
#[test]
fn a_look_empties_by_who_empties_and_stops_by_who_acts() {
    let armed = may(&["osprey"]);
    let of = |acts: bool, empties: bool, act: Act| Line {
        acts,
        to_empty: ToEmpty {
            empties,
            yields_to: None,
        },
        ..line(true, act, Some("osprey"))
    };
    assert_eq!(
        due_to(&of(false, true, Act::Empty), &armed, Act::Empty),
        Some("osprey"),
        "wanted a node that empties and doesn't act due to empty"
    );
    assert_eq!(
        due_to(&of(true, false, Act::Empty), &armed, Act::Empty),
        None,
        "wanted a node that acts and doesn't empty due to empty nothing"
    );
    assert_eq!(
        due(&of(true, false, Act::Stop), &armed),
        Some("osprey"),
        "wanted a node that acts and doesn't empty due to stop"
    );
    assert_eq!(
        due(&of(false, true, Act::Stop), &armed),
        None,
        "wanted a node that empties and doesn't act due to stop nothing"
    );
}

// A machine that names another node as its emptier is left up: that
// node alone knows whether its program is done there and whether a
// path that may be needed stayed, and it names the machine until
// both are so. One that names this node is stopped as any is.
#[tokio::test]
async fn a_machine_that_names_another_node_its_emptier_is_left_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut said = osprey(Some(0), 0, 0);
    said.emptied_by = Some("heron".to_owned());
    let skiff = skiff_that_made_osprey(dir.path(), &said, "exit 0");
    let ended = skiff.stop_held_nothing("osprey", None).await;
    assert!(
        matches!(&ended, Ended::Kept(kept) if kept.iter().any(|one| one == "emptied_by")),
        "wanted osprey, which names heron's node its emptier, kept up by that: {ended:?}"
    );
    assert_eq!(asked(dir.path()), None, "its provider is asked nothing");
    said.emptied_by = Some("skiff".to_owned());
    skiff.store.put_machine(&said).expect("osprey is kept");
    skiff.store.mark_worker("osprey", true);
    assert_eq!(
        skiff.stop_held_nothing("osprey", None).await,
        Ended::Stopped,
        "wanted osprey, which names skiff's own node, stopped as any is"
    );
}
