//! How an armed node cordons a machine before it empties it, in
//! cases: which look cordons one and that it moves no session then,
//! that the emptying waits for the machine to say no heavy run in
//! hand, that one machine is cordoned at a time, what the node's
//! record says of it, and that the cordon comes off where the
//! verdict turns, the arming goes, the machine says it is kept,
//! or it is stopped, and at nothing else; and that a machine a look
//! would stop where it stands is cordoned three minutes first.

use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;
use serde_json::json;
use tokio::time::Instant;

use super::acts::{line, may, osprey, skiff_beside_osprey, skiff_that_made_osprey};
use super::empties::{cordoned, emptied_with, kept_lines, looks, only_kept_line, program};
use super::read;
use crate::balance::{Act, HELD_FROM, Verdict};
use crate::facts;
use crate::node::Shared;
use crate::node::stops_starts::acts::{ASKED_AGAIN_AFTER, Acting};
use crate::node::stops_starts::armed::May;
use crate::node::stops_starts::cordons::STANDS_FIRST;
use crate::node::stops_starts::empties::{Hands, With};
use crate::node::stops_starts::{LOOKS_EVERY, Line, Looking};
use crate::store::Store as _;
use crate::store::memory::Memory;

/// Osprey as it says itself `ago` seconds before now, declaring
/// something of itself as a machine made for agents does, its
/// harness with `running` heavy runs in hand, and taking skiff's
/// node as the one that empties it.
fn says(running: u32, ago: i64) -> facts::Machine {
    facts::Machine {
        emptied_by: Some("skiff".to_owned()),
        ..names_none(running, ago)
    }
}

/// As [`says`], osprey taking no node as the one that empties it.
fn names_none(running: u32, ago: i64) -> facts::Machine {
    facts::Machine {
        declared: Some(crate::declared::Declared::default()),
        ..osprey(Some(0), running, ago)
    }
}

/// Has `skiff`'s store hold osprey's record as `said`, a worker of
/// its own still: a record put marks its machine as it says itself.
fn heard_as(skiff: &Shared<Memory>, said: &facts::Machine) {
    skiff.store.put_machine(said).expect("osprey is kept");
    skiff.store.mark_worker("osprey", true);
}

/// A look's line by skiff's node, the one to act, whose watch would
/// do nothing, the verdict `turned` or not.
fn nothing(turned: bool) -> Line {
    Line {
        would: None,
        turned,
        ..line(true, Act::Stop, None)
    }
}

/// What one look of `skiff`'s node does of cordons by `line`, armed
/// as `may` says, emptying `with` the program and landing on tern,
/// its lines kept in `folder`: the machine it is to empty and where
/// to, or none.
async fn looked(
    skiff: &Shared<Memory>,
    line: &Line,
    (may, with): (&May, &With),
    hands: &Hands,
    folder: &Path,
) -> Option<(String, Option<String>)> {
    let lands = ["tern".to_owned()];
    let emptying = (&lands[..], Some(with.clone()));
    let asked = skiff.cordons_by(line, may, emptying, hands, folder).await;
    asked.map(|asked| (asked.machine, asked.to))
}

/// The machines `skiff`'s record says its node cordons, as a
/// measure made now would say them, its node having looked.
fn said_cordoned(skiff: &Shared<Memory>) -> Vec<String> {
    skiff.stops_starts.lay(Some(Timestamp::now()));
    let said = skiff.stops_starts.said().expect("a node that looked");
    said.cordons
}

// The watch says to empty a machine whatever runs it has in hand.
// The node that acts on it cordons the machine at that look and
// moves nothing: the program isn't run, the provider isn't asked,
// and a line says the cordon began.
#[tokio::test]
async fn a_look_that_would_empty_a_machine_cordons_it_and_moves_no_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &says(0, 0), "exit 0");
    let folder = looks(dir.path());
    let with = program(dir.path(), "exit 0");
    let hands = Hands::default();
    let empty = line(true, Act::Empty, Some("osprey"));
    let armed = may(&["osprey"]);
    assert_eq!(
        looked(&skiff, &empty, (&armed, &with), &hands, &folder).await,
        None,
        "no emptying begins at the look that cordons, though it says none in hand"
    );
    assert!(cordoned(&skiff), "new work is turned from the machine");
    assert_eq!(emptied_with(dir.path()), None, "the program isn't run");
    let kept = only_kept_line(&folder);
    assert_eq!(
        (
            &kept["machine"],
            &kept["word"],
            &kept["cordon"],
            &kept["began"]
        ),
        (
            &json!("skiff"),
            &json!("armed"),
            &json!("osprey"),
            &json!(true)
        ),
        "a line says whose node cordoned which machine: {kept}"
    );
    assert_eq!(
        super::acts::asked(dir.path()),
        None,
        "its provider is asked nothing by a cordon"
    );
    assert_eq!(
        said_cordoned(&skiff),
        ["osprey"],
        "its machine's record says the machine it cordons"
    );
}

// A machine cordoned is emptied at a later look, once its own
// record, said now, says no heavy run in hand: one with runs waits,
// one not heard of late waits, and the watch need not name it at
// that look. One emptying is begun and no second beside it.
#[tokio::test]
async fn a_machine_cordoned_is_emptied_only_once_it_says_no_heavy_run_in_hand() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &says(2, 0), "exit 0");
    let folder = looks(dir.path());
    let with = program(dir.path(), "exit 0");
    let hands = Hands::default();
    let armed = may(&["osprey"]);
    let held = (&armed, &with);
    let empty = line(true, Act::Empty, Some("osprey"));
    assert_eq!(looked(&skiff, &empty, held, &hands, &folder).await, None);
    assert!(cordoned(&skiff), "cordoned with two runs in hand");
    assert_eq!(
        looked(&skiff, &empty, held, &hands, &folder).await,
        None,
        "a machine with heavy runs in hand is emptied"
    );
    heard_as(&skiff, &says(0, 300));
    assert_eq!(
        looked(&skiff, &nothing(false), held, &hands, &folder).await,
        None,
        "a machine whose record was said five minutes ago is emptied on it"
    );
    heard_as(&skiff, &says(0, 0));
    assert_eq!(
        looked(&skiff, &nothing(false), held, &hands, &folder).await,
        Some(("osprey".to_owned(), Some("tern".to_owned()))),
        "a machine cordoned that says none in hand isn't emptied onto tern, at a look \
         where its watch holds nothing"
    );
    assert_eq!(
        looked(&skiff, &empty, held, &hands, &folder).await,
        None,
        "a second emptying begins beside the first"
    );
    assert!(cordoned(&skiff), "cordoned through it all");
    assert_eq!(emptied_with(dir.path()), None, "the look runs no program");
}

// DU4LUY's ruling on the turn: a watch that holds nothing, as one
// short of readings does, and one fewer held of another machine are
// no turn, so the cordon stays through both, as it does where the
// reading says another machine is kept; and while one machine
// is cordoned the node cordons no other, since leaving one part
// emptied to begin on another moves sessions for nothing.
#[tokio::test]
async fn a_cordon_stays_where_the_watch_holds_nothing_or_names_another_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &says(2, 0), "exit 0");
    let folder = looks(dir.path());
    let with = program(dir.path(), "exit 0");
    let hands = Hands::default();
    let armed = may(&["kestrel", "osprey"]);
    let held = (&armed, &with);
    let empty = line(true, Act::Empty, Some("osprey"));
    assert_eq!(looked(&skiff, &empty, held, &hands, &folder).await, None);
    for later in [
        nothing(false),
        line(true, Act::Empty, Some("kestrel")),
        line(true, Act::Stop, Some("kestrel")),
        line(false, Act::Empty, Some("osprey")),
        Line {
            stays: vec!["tern".to_owned()],
            ..nothing(false)
        },
    ] {
        assert_eq!(looked(&skiff, &later, held, &hands, &folder).await, None);
        assert_eq!(
            skiff.demand.cordoned(),
            ["osprey"],
            "osprey alone is cordoned after a look whose watch would {:?}",
            later.would
        );
    }
    assert_eq!(
        kept_lines(&folder).len(),
        1,
        "and no line is kept but the one of the cordon's beginning"
    );
    assert_eq!(said_cordoned(&skiff), ["osprey"]);
}

// The cordon comes off where the verdict turns, the watch holding
// one more or that the machines stay as they are, where root's
// file names the machine no more, and where the look's reading says
// the machine is kept by its own word, though its watch holds one
// fewer still and root's file names it: such a machine is none to
// empty or to stop. Each holds whether or not the node is the one
// to act at that look: the machine takes work as any again, it
// waits for no stop, a line says why, and the node's record says it
// no more.
#[tokio::test]
async fn a_cordon_comes_off_where_the_verdict_turns_or_the_arming_names_it_no_more() {
    let (turns, gone, kept) = (
        "its watch holds one fewer no longer",
        "root's file names it no more",
        "it is kept by its own word",
    );
    for (turned, names, acts, stays, why) in [
        (true, "osprey", true, None, turns),
        (true, "osprey", false, None, turns),
        (false, "kestrel", true, None, gone),
        (false, "osprey", true, Some("osprey"), kept),
        (false, "osprey", false, Some("osprey"), kept),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_that_made_osprey(dir.path(), &says(2, 0), "exit 0");
        let folder = looks(dir.path());
        let with = program(dir.path(), "exit 0");
        let hands = Hands::default();
        let armed = may(&["osprey"]);
        let empty = line(true, Act::Empty, Some("osprey"));
        assert_eq!(
            looked(&skiff, &empty, (&armed, &with), &hands, &folder).await,
            None
        );
        assert!(cordoned(&skiff), "cordoned first");
        hands.emptied.add("osprey", Instant::now());
        let later = Line {
            acts,
            stays: stays.map(str::to_owned).into_iter().collect(),
            ..nothing(turned)
        };
        let armed = may(&[names]);
        assert_eq!(
            looked(&skiff, &later, (&armed, &with), &hands, &folder).await,
            None
        );
        assert_eq!(
            skiff.demand.cordoned(),
            [""; 0],
            "the cordon stays where {why}"
        );
        assert!(
            !hands.emptied.holds("osprey"),
            "and it waits for a stop still"
        );
        let kept = kept_lines(&folder).pop().expect("a line");
        assert_eq!(
            (&kept["cordon"], &kept["ended"], kept.get("began")),
            (&json!("osprey"), &json!(why), None),
            "a line says the cordon ended and why: {kept}"
        );
        assert_eq!(
            said_cordoned(&skiff),
            [""; 0],
            "its record says none cordoned"
        );
    }
}

// A machine that isn't this node's to stop is never cordoned to be
// stopped, nor one that keeps copies to be emptied, which is no
// node's to stop or to empty: work turned from a machine the node
// could not go on with would be turned from it for nothing. A line
// says why, and it is judged again no oftener than an emptying is
// begun.
#[tokio::test]
async fn a_machine_not_the_nodes_to_stop_is_not_cordoned() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &says(0, 0), "exit 0");
    let folder = looks(dir.path());
    let with = program(dir.path(), "exit 0");
    let hands = Hands::default();
    let armed = may(&["osprey"]);
    let empty = line(true, Act::Empty, Some("osprey"));
    skiff.store.tell_copies(Some("osprey"));
    for look in ["first", "second"] {
        assert_eq!(
            looked(&skiff, &empty, (&armed, &with), &hands, &folder).await,
            None
        );
        assert_eq!(skiff.demand.cordoned(), [""; 0], "at the {look} look");
    }
    let kept = only_kept_line(&folder);
    assert!(
        kept["empty"] == json!("osprey") && kept["ended"]["not_ours"].is_string(),
        "one line says it isn't the node's to empty, and no second a look later: {kept}"
    );
    skiff.store.tell_copies(None);
    for look in ["first", "second"] {
        let at = (folder.as_path(), Instant::now());
        assert!(
            !skiff.stood_aside("osprey", None, &hands, at).await,
            "a machine not its to stop is asked stopped at the {look} look that would"
        );
        assert_eq!(skiff.demand.cordoned(), [""; 0], "at the {look} look");
    }
    let kept = kept_lines(&folder);
    assert!(
        kept.len() == 2 && kept[1]["stop"] == json!("osprey"),
        "one line more says its stop isn't the node's to ask, and no third: {kept:?}"
    );
    assert!(
        kept[1]["ended"]["not_ours"].is_string(),
        "and why: {kept:?}"
    );
}

// A machine a look would stop where it stands, nothing being on it,
// is cordoned at that look and asked nothing: its stop is asked no
// sooner than three minutes on, so the record the stop is judged by
// was measured after every placer heard of the cordon, and a run
// laid on it meanwhile keeps it up. It is not emptied meanwhile,
// unless its watch comes to say so. Stopped and cordoned no more,
// it is cordoned anew before it is stopped again.
#[tokio::test]
async fn a_machine_a_look_would_stop_is_cordoned_three_minutes_before_it_is_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &says(0, 0), "exit 0");
    let folder = looks(dir.path());
    let with = program(dir.path(), "exit 0");
    let hands = Hands::default();
    let armed = may(&["osprey"]);
    let began = Instant::now();
    let short = STANDS_FIRST.saturating_sub(Duration::from_secs(1));
    for (after, stood) in [
        (Duration::ZERO, false),
        (short, false),
        (STANDS_FIRST, true),
    ] {
        let at = (folder.as_path(), began + after);
        assert_eq!(
            skiff.stood_aside("osprey", None, &hands, at).await,
            stood,
            "{after:?} after the look that first would stop it"
        );
        assert!(cordoned(&skiff), "new work is turned from it {after:?} on");
    }
    let kept = only_kept_line(&folder);
    assert!(
        kept["cordon"] == json!("osprey") && kept["began"] == json!(true),
        "one line says the cordon began, and no other: {kept}"
    );
    assert_eq!(
        super::acts::asked(dir.path()),
        None,
        "its provider is asked nothing by a cordon"
    );
    let held = (&armed, &with);
    assert_eq!(
        looked(&skiff, &nothing(false), held, &hands, &folder).await,
        None,
        "a machine cordoned to be stopped where it stands is emptied"
    );
    let empty = line(true, Act::Empty, Some("osprey"));
    assert_eq!(
        looked(&skiff, &empty, held, &hands, &folder).await,
        Some(("osprey".to_owned(), Some("tern".to_owned()))),
        "one its watch would empty since, a session come to it, isn't emptied"
    );
    let asked = ("osprey".to_owned(), None);
    (skiff.clone())
        .asks_stop(asked, hands.stopping.clone(), folder.clone())
        .await;
    assert!(!cordoned(&skiff), "stopped, it is cordoned still");
    let later = began + ASKED_AGAIN_AFTER + STANDS_FIRST;
    assert!(
        !skiff
            .stood_aside("osprey", None, &hands, (&folder, later))
            .await,
        "its stop is asked again on the cordon that came off as it was stopped"
    );
    assert!(cordoned(&skiff), "it is cordoned anew before its next stop");
}

// A look's instant trails its tick by what the look read first,
// which differs look to look, so the third look after the one that
// cordoned comes a little under three minutes on as often as a
// little over. Its stop is asked at that look either way: held to
// three whole minutes, one that came milliseconds short waited a
// look more, a minute of a machine nothing is on at each stop. The
// second look on is still too soon.
#[tokio::test]
async fn a_stop_is_asked_at_the_third_look_on_though_it_comes_a_little_early() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &says(0, 0), "exit 0");
    let folder = looks(dir.path());
    let hands = Hands::default();
    let began = Instant::now();
    let early = Duration::from_millis(20);
    let late = Duration::from_secs(2);
    for (look, after, stood) in [
        ("that first would stop it", Duration::ZERO, false),
        ("second on, come late", 2 * LOOKS_EVERY + late, false),
        (
            "third on, come early",
            (3 * LOOKS_EVERY).saturating_sub(early),
            true,
        ),
    ] {
        let at = (folder.as_path(), began + after);
        assert_eq!(
            skiff.stood_aside("osprey", None, &hands, at).await,
            stood,
            "at the look {look}, {after:?} after the cordon"
        );
    }
}

// Nothing is cordoned by a node that isn't the one to act, by one
// that nothing says how to empty, or for a machine its watch would
// stop or root's file doesn't name: a cordon is laid only by the
// node that would go on to empty.
#[tokio::test]
async fn a_node_that_would_not_go_on_to_empty_cordons_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &says(0, 0), "exit 0");
    let folder = looks(dir.path());
    let with = program(dir.path(), "exit 0");
    let hands = Hands::default();
    let armed = may(&["osprey"]);
    let empty = line(true, Act::Empty, Some("osprey"));
    for (look, names) in [
        (line(false, Act::Empty, Some("osprey")), "osprey"),
        (line(true, Act::Stop, Some("osprey")), "osprey"),
        (line(true, Act::Start, None), "osprey"),
        (line(true, Act::Empty, Some("osprey")), "kestrel"),
    ] {
        let named = may(&[names]);
        assert_eq!(
            looked(&skiff, &look, (&named, &with), &hands, &folder).await,
            None
        );
        assert_eq!(
            skiff.demand.cordoned(),
            [""; 0],
            "armed for {names}, by a look that acts ({}) and would {:?}",
            look.acts,
            look.would
        );
    }
    let lands = ["tern".to_owned()];
    let asked = skiff
        .cordons_by(&empty, &armed, (&lands[..], None), &hands, &folder)
        .await;
    assert!(asked.is_none(), "nothing says how it empties");
    assert_eq!(
        skiff.demand.cordoned(),
        [""; 0],
        "a node that nothing says how to empty cordons none"
    );
}

// A node armed no more lets go of what it cordons: the machine
// takes work as any again and the node's record says it no more.
#[tokio::test]
async fn a_node_armed_no_more_cordons_nothing_and_its_record_says_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &says(2, 0), "exit 0");
    let folder = looks(dir.path());
    let with = program(dir.path(), "exit 0");
    let hands = Hands::default();
    let armed = may(&["osprey"]);
    let empty = line(true, Act::Empty, Some("osprey"));
    assert_eq!(
        looked(&skiff, &empty, (&armed, &with), &hands, &folder).await,
        None
    );
    assert_eq!(said_cordoned(&skiff), ["osprey"], "cordoned first");
    skiff.acts_no_more(&hands);
    assert_eq!(skiff.demand.cordoned(), [""; 0], "the cordon stays");
    assert_eq!(said_cordoned(&skiff), [""; 0], "its record says it still");
}

// A machine cordoned that a look goes on to stop, nothing being on
// it, is cordoned no longer: started again, it takes work as any.
#[tokio::test]
async fn a_machine_cordoned_that_a_look_stops_is_cordoned_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &says(0, 0), "exit 0");
    let folder = looks(dir.path());
    skiff.demand.cordon("osprey", "cordoned at an earlier look");
    (skiff.clone())
        .asks_stop(
            ("osprey".to_owned(), None),
            Acting::default(),
            folder.clone(),
        )
        .await;
    assert_eq!(only_kept_line(&folder)["ended"], json!("stopped"));
    assert_eq!(
        skiff.demand.cordoned(),
        [""; 0],
        "a machine stopped is cordoned still"
    );
}

// A look's line names the machines its reading says are kept, for
// its own acts to read, and none where the reading holds no pack.
// One that refuses work is none of them: a machine being emptied
// may refuse by the cordon's own word, and its cordon stays.
#[test]
fn its_line_names_the_machines_its_reading_says_are_kept() {
    let names =
        |names: &[&str]| -> Vec<String> { names.iter().map(|one| (*one).to_owned()).collect() };
    let mut reading = read(Some(Verdict::OneFewer), 0);
    let pack = reading.pack.as_mut().expect("a pack");
    pack.kept = names(&["osprey", "tern"]);
    pack.refusing = names(&["kestrel"]);
    let (line, _) = Looking::default().look("skiff", &[], reading, Instant::now());
    assert_eq!(
        line.stays,
        ["osprey", "tern"],
        "each machine kept, and none that only refuses work"
    );
    let (line, _) = Looking::default().look("skiff", &[], read(None, 0), Instant::now());
    assert_eq!(line.stays, [""; 0], "none where no pack is read");
}

// A cordon comes off where the verdict turns: the line says so at
// the look its watch first holds one more, or that the machines
// stay as they are, and at no look where it holds one fewer or
// nothing, so a watch short of readings lifts no cordon.
#[test]
fn its_line_says_the_verdict_turned_only_where_one_more_or_as_is_is_held() {
    let turned = |verdict: Option<Verdict>| -> Vec<bool> {
        let mut looking = Looking::default();
        let began = Instant::now();
        (0_u64..)
            .take(HELD_FROM)
            .map(|minute| {
                let now = began + LOOKS_EVERY * u32::try_from(minute).expect("a few looks");
                let (line, _) = looking.look("skiff", &[], read(verdict, minute), now);
                line.turned
            })
            .collect()
    };
    for verdict in [Verdict::OneMore, Verdict::AsIs] {
        let said = turned(Some(verdict));
        assert!(
            !said[HELD_FROM - 2] && said[HELD_FROM - 1],
            "{verdict:?} is a turn once held and not a look before: {said:?}"
        );
    }
    for verdict in [Some(Verdict::OneFewer), None] {
        let said = turned(verdict);
        assert!(
            said.iter().all(|turned| !turned),
            "{verdict:?} is no turn: {said:?}"
        );
    }
}

// Two nodes that don't hear each other both cordon a machine and
// would both empty it. The machine takes one of them, and a node
// begins its emptying only at a look where the machine's own
// record, said now, names it: one that names no node yet, another
// node, or this one in a record said too long ago, waits cordoned.
#[tokio::test]
async fn a_machine_cordoned_is_emptied_only_once_its_own_record_names_this_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &names_none(0, 0), "exit 0");
    let folder = looks(dir.path());
    let with = program(dir.path(), "exit 0");
    let hands = Hands::default();
    let armed = may(&["osprey"]);
    let held = (&armed, &with);
    let empty = line(true, Act::Empty, Some("osprey"));
    assert_eq!(looked(&skiff, &empty, held, &hands, &folder).await, None);
    assert!(cordoned(&skiff), "cordoned at the first look");
    assert_eq!(
        looked(&skiff, &empty, held, &hands, &folder).await,
        None,
        "wanted no emptying of a machine whose record names no node its emptier"
    );
    let by_heron = facts::Machine {
        emptied_by: Some("heron".to_owned()),
        ..names_none(0, 0)
    };
    heard_as(&skiff, &by_heron);
    assert_eq!(
        looked(&skiff, &empty, held, &hands, &folder).await,
        None,
        "wanted no emptying of a machine whose record names heron's node its emptier"
    );
    heard_as(&skiff, &says(0, 300));
    assert_eq!(
        looked(&skiff, &empty, held, &hands, &folder).await,
        None,
        "wanted no emptying by a record that named skiff five minutes ago"
    );
    assert!(cordoned(&skiff), "cordoned through it all");
    heard_as(&skiff, &says(0, 0));
    assert_eq!(
        looked(&skiff, &empty, held, &hands, &folder).await,
        Some(("osprey".to_owned(), Some("tern".to_owned()))),
        "wanted the emptying begun once osprey's record, said now, names skiff"
    );
}

// The node that empties need not be the one that stops: a node on
// a machine paid for by the hour holds no provider's sign-in, and
// empties the machines another node made and will stop. So a
// machine its book holds no make of is cordoned to be emptied, and
// emptied, all the same, where root's file names it.
#[tokio::test]
async fn a_machine_another_node_would_stop_is_cordoned_and_emptied_all_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &says(0, 0), "exit 0");
    let folder = looks(dir.path());
    let with = program(dir.path(), "exit 0");
    let hands = Hands::default();
    let armed = may(&["osprey"]);
    let empty = line(true, Act::Empty, Some("osprey"));
    assert_eq!(
        looked(&skiff, &empty, (&armed, &with), &hands, &folder).await,
        None,
        "the look that cordons begins no emptying"
    );
    assert!(
        cordoned(&skiff),
        "wanted a machine skiff's book holds no make of cordoned to be emptied"
    );
    assert_eq!(
        looked(&skiff, &empty, (&armed, &with), &hands, &folder).await,
        Some(("osprey".to_owned(), Some("tern".to_owned()))),
        "wanted it emptied at the next look, though skiff holds no way to stop it"
    );
}
