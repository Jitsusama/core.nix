//! How a machine takes one node's word that it empties it, in
//! cases: which node it takes and how long it keeps it, which
//! machines root's file lets it take beside its maker, what a node
//! that empties says in its machine's record, and what its look's
//! line says of who empties.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tokio::time::Instant;

use super::acts::{line, may, osprey, skiff_that_made_osprey};
use super::armed::{folder, lay, me, mode};
use super::empties::{looks, program};
use super::{at, looked, saying, when};
use crate::balance::Act;
use crate::facts::{HEARD_WITHIN, Heard, Machine};
use crate::node::Shared;
use crate::node::stops_starts::armed::May;
use crate::node::stops_starts::emptied_by::{EMPTIERS_AT, Emptiers, Taken, emptiers_as};
use crate::node::stops_starts::empties::Hands;
use crate::node::stops_starts::{LOOKS_EVERY, Line, ToEmpty};
use crate::store::memory::Memory;

/// The machine `name` as osprey's store holds it: its node saying
/// it looked `minute` minutes after three, that root armed it and
/// that it empties the machines `empties`, and its record saying
/// `made_by` made it, or that no machine did.
fn asking(name: &str, minute: u64, empties: &[&str], made_by: Option<&str>) -> Machine {
    let word = json!({"looked": at(minute), "armed": true, "empties": empties});
    let mut machine = saying(name, Some(word));
    machine.made_by = made_by.map(str::to_owned);
    machine
}

/// Which node osprey, made by heron, takes at each of its readings
/// a minute apart, from `began`: `each` gives, for a reading's
/// minute, the machines its store holds then.
fn taken_at_each(
    taken: &mut Taken,
    minutes: std::ops::Range<u64>,
    each: impl Fn(u64) -> Vec<Machine>,
    began: Instant,
) -> Vec<Option<String>> {
    minutes
        .map(|minute| {
            let now = began + LOOKS_EVERY * u32::try_from(minute).expect("a few readings");
            taken.take(("osprey", Some("heron")), &each(minute), now)
        })
        .collect()
}

/// `name`, as the node a machine takes or none.
fn by(name: Option<&str>) -> Option<String> {
    name.map(str::to_owned)
}

/// What a machine holds of one node at a reading's minute.
type Says = fn(u64) -> Machine;

// Two nodes that don't hear each other each judge themselves the
// one to empty, and both reach the machine. So the machine takes
// one: none while a node that asks is met and not yet seen to
// change, and then the one on a machine some machine made before
// the one on a machine no machine made, whatever their names.
#[test]
fn a_machine_two_nodes_ask_to_empty_takes_one_a_paid_node_before_the_persons_own() {
    let both = |minute: u64| {
        vec![
            asking("heron", minute, &["osprey"], None),
            asking("wren", minute, &["osprey"], Some("heron")),
        ]
    };
    let mut taken = Taken::default();
    assert_eq!(
        taken_at_each(&mut taken, 0..3, both, Instant::now()),
        [None, by(Some("wren")), by(Some("wren"))],
        "wanted none taken while both are met and unseen to change, and then wren, on a \
         machine heron made, before heron, which no machine made"
    );
}

// The machine keeps the node it took for as long as that node asks
// and is heard, though one that would have gone before it asks too:
// an emptying under way is one node's from its first carry to its
// last. It lets go once that node names it no more, and takes the
// next that asks.
#[test]
fn a_machine_keeps_its_emptier_until_that_names_it_no_more() {
    let each = |minute: u64| {
        let herons: &[&str] = if minute < 5 { &["osprey"] } else { &[] };
        let mut held = vec![asking("heron", minute, herons, None)];
        if minute >= 2 {
            held.push(asking("wren", minute, &["osprey"], Some("heron")));
        }
        held
    };
    let mut taken = Taken::default();
    assert_eq!(
        taken_at_each(&mut taken, 0..7, each, Instant::now()),
        [
            None,
            by(Some("heron")),
            by(Some("heron")),
            by(Some("heron")),
            by(Some("heron")),
            by(Some("wren")),
            by(Some("wren"))
        ],
        "wanted heron kept while it asks, though wren asks from the third reading and \
         would go before it, and wren taken once heron names osprey no more"
    );
}

// A node that empties and falls silent is let go three minutes
// after its word last changed, so a machine is not held for a node
// that died, and the next node that asks takes what is left.
#[test]
fn a_machine_lets_go_of_an_emptier_unheard_for_three_minutes() {
    let began = Instant::now();
    let each = |minute: u64| {
        vec![
            asking("heron", minute.min(1), &["osprey"], None),
            asking("wren", minute, &["osprey"], Some("heron")),
        ]
    };
    let mut taken = Taken::default();
    let first = taken.take(("osprey", Some("heron")), &each(0)[..1], began);
    assert_eq!(first, None, "heron alone, met at this reading");
    let second = taken.take(
        ("osprey", Some("heron")),
        &each(1)[..1],
        began + LOOKS_EVERY,
    );
    assert_eq!(second, by(Some("heron")), "heron, seen to change");
    let short = began + LOOKS_EVERY + HEARD_WITHIN - std::time::Duration::from_secs(1);
    assert_eq!(
        taken.take(("osprey", Some("heron")), &each(2), began + LOOKS_EVERY * 2),
        by(Some("heron")),
        "wanted heron kept beside wren, met at this reading"
    );
    assert_eq!(
        taken.take(("osprey", Some("heron")), &each(3), short),
        by(Some("heron")),
        "wanted heron kept a second short of three minutes after its word last changed"
    );
    assert_eq!(
        taken.take(("osprey", Some("heron")), &each(4), short + LOOKS_EVERY),
        by(Some("wren")),
        "wanted heron let go once its word had stood three minutes, and wren taken"
    );
}

// While it holds none, a machine takes none at a reading where a
// node that asks is met and not yet seen to change: that one may
// go before the one it hears.
#[test]
fn a_machine_takes_none_while_a_node_that_asks_is_unknown() {
    let each = |minute: u64| {
        let mut held = vec![asking("heron", minute, &["osprey"], None)];
        if minute >= 1 {
            held.push(asking("wren", minute, &["osprey"], Some("heron")));
        }
        held
    };
    let mut taken = Taken::default();
    assert_eq!(
        taken_at_each(&mut taken, 0..3, each, Instant::now()),
        [None, None, by(Some("wren"))],
        "wanted none taken at the reading that hears heron and first meets wren"
    );
}

// The word holds nodes back, so a machine believes it only of a
// node that could be its emptier: one that says root armed it and
// names this machine, on the machine that made this one or on a
// machine that one made. A machine that reads no maker is the
// person's own, and takes none.
#[test]
fn a_machine_takes_only_an_armed_node_that_names_it_on_its_maker_or_a_machine_that_made() {
    let none: [(&str, Says); 5] = [
        ("a node that only looks", |minute| {
            let word = json!({"looked": at(minute), "armed": false, "empties": ["osprey"]});
            saying("heron", Some(word))
        }),
        ("a node that names another machine", |minute| {
            asking("heron", minute, &["kestrel"], None)
        }),
        ("a node on a machine that isn't its maker", |minute| {
            asking("tern", minute, &["osprey"], None)
        }),
        ("a node on a machine another machine made", |minute| {
            asking("wren", minute, &["osprey"], Some("tern"))
        }),
        ("its own node", |minute| {
            asking("osprey", minute, &["osprey"], Some("heron"))
        }),
    ];
    for (what, one) in none {
        let mut taken = Taken::default();
        assert_eq!(
            taken_at_each(&mut taken, 0..3, |minute| vec![one(minute)], Instant::now()),
            [None, None, None],
            "wanted osprey, made by heron, to take none of {what}"
        );
    }
    let mut taken = Taken::default();
    let began = Instant::now();
    for minute in 0..3 {
        let now = began + LOOKS_EVERY * u32::try_from(minute).expect("a few readings");
        let asks = [asking("heron", minute, &["osprey"], None)];
        assert_eq!(
            taken.take(("osprey", None), &asks, now),
            None,
            "wanted a machine that reads no maker to take none, at minute {minute}"
        );
    }
}

/// A folder under `dir` held as root's would be, and the file in it
/// that would name a machine's emptiers, not yet laid.
fn emptiers_file(dir: &Path) -> PathBuf {
    folder(dir).with_file_name("emptied-by")
}

/// The machines `names`, as the file of emptiers names them.
fn named(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|&one| one.to_owned()).collect()
}

// No file names none, and so does no folder and a file that says
// its word alone: a machine nobody's root named an emptier for
// takes its maker's node and no other, and nothing is amiss.
#[test]
fn no_file_of_emptiers_and_one_that_says_its_word_alone_name_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let nowhere = dir.path().join("mycelium").join("emptied-by");
    assert_eq!(emptiers_as(&nowhere, me()), Ok(named(&[])), "no folder");
    let file = emptiers_file(dir.path());
    assert_eq!(emptiers_as(&file, me()), Ok(named(&[])), "no file");
    for said in ["emptied-by\n", "emptied-by"] {
        lay(&file, said);
        assert_eq!(
            emptiers_as(&file, me()),
            Ok(named(&[])),
            "wanted the file {said:?} taken, and to name none"
        );
    }
}

// Root's file names the machines whose node this machine takes as
// its emptier beside its maker's: its word on the first line, then
// a machine's name a line, the last line ended or not.
#[test]
fn roots_file_of_emptiers_names_a_machine_a_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = emptiers_file(dir.path());
    for said in ["emptied-by\nwren\nheron\n", "emptied-by\nwren\nheron"] {
        lay(&file, said);
        assert_eq!(
            emptiers_as(&file, me()),
            Ok(named(&["heron", "wren"])),
            "wanted the file {said:?} to name heron and wren"
        );
    }
}

// The file grants a program on another machine the carry of this
// machine's sessions, so it is taken whole or not at all: another
// word, a blank line, a line that could be no machine's name or
// more names than eight is a file not taken, which names none.
#[test]
fn a_file_of_emptiers_that_reads_otherwise_is_not_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = emptiers_file(dir.path());
    let nine: Vec<String> = (1..=9).map(|one| format!("heron{one}")).collect();
    let nine = format!("emptied-by\n{}\n", nine.join("\n"));
    let untaken = [
        "",
        "armed\nheron\n",
        "emptied-by heron\n",
        "emptied-by\n\nheron\n",
        "emptied-by\nheron\n\n",
        "emptied-by\nheron wren\n",
        "emptied-by\n# heron\n",
        "emptied-by\nHeron!\n",
        nine.as_str(),
    ];
    for said in untaken {
        lay(&file, said);
        let read = emptiers_as(&file, me());
        assert!(
            read.is_err(),
            "wanted the file {said:?} not taken, and it read as {read:?}"
        );
    }
}

// A session that could write the file could name its own machine's
// node an emptier. So it is taken only as root's: owned by root, as
// its folder is, and written by no other, as the file that arms a
// node is.
#[test]
fn a_file_of_emptiers_another_may_write_is_not_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = emptiers_file(dir.path());
    lay(&file, "emptied-by\nheron\n");
    assert_eq!(
        emptiers_as(&file, me()),
        Ok(named(&["heron"])),
        "its owner's"
    );
    let anothers = emptiers_as(&file, me() + 1);
    assert!(
        anothers.as_ref().is_err_and(|why| why.contains("owns")),
        "wanted a file another user owns not taken: {anothers:?}"
    );
    mode(&file, 0o664);
    let written = emptiers_as(&file, me());
    assert!(
        written
            .as_ref()
            .is_err_and(|why| why.contains("may write it")),
        "wanted a file its group may write not taken: {written:?}"
    );
    mode(&file, 0o644);
    mode(file.parent().expect("its folder"), 0o777);
    let within = emptiers_as(&file, me());
    assert!(
        within
            .as_ref()
            .is_err_and(|why| why.contains("may write its folder")),
        "wanted a file in a folder anyone may write not taken: {within:?}"
    );
}

// The node's log says which emptiers its machine takes as it first
// reads them and as that changes, never at each reading: a machine
// reads the file many times a minute. A file not taken names none,
// and the log says why.
#[test]
fn its_log_is_told_which_emptiers_it_takes_once_as_that_changes() {
    let mut emptiers = Emptiers::default();
    let none = format!(
        "takes only its maker's node as its emptier: no file of root's at {EMPTIERS_AT} \
         names another machine"
    );
    assert_eq!(
        emptiers.take(Ok(named(&[]))),
        (named(&[]), Some(none.clone())),
        "wanted its first reading said, though it names none"
    );
    assert_eq!(
        emptiers.take(Ok(named(&[]))),
        (named(&[]), None),
        "wanted nothing said at a reading that names what the last did"
    );
    let both = format!(
        "takes as its emptier its maker's node or the node of a machine root's file at \
         {EMPTIERS_AT} names: heron, wren"
    );
    assert_eq!(
        emptiers.take(Ok(named(&["wren", "heron"]))),
        (named(&["heron", "wren"]), Some(both)),
        "wanted the machines the file names said once it names some"
    );
    let untaken = format!(
        "takes only its maker's node as its emptier: the file at {EMPTIERS_AT} isn't \
         taken: its group or anyone may write it"
    );
    assert_eq!(
        emptiers.take(Err("its group or anyone may write it".to_owned())),
        (named(&[]), Some(untaken)),
        "wanted a file not taken to name none, and the log told why"
    );
    assert_eq!(
        emptiers.take(Err("its group or anyone may write it".to_owned())),
        (named(&[]), None),
        "wanted that said once too"
    );
    assert_eq!(
        emptiers.take(Ok(named(&[]))),
        (named(&[]), Some(none)),
        "wanted the log told once the file is gone"
    );
}

/// What `skiff`'s record says its node empties, as a measure made
/// now says it: null where it says nothing of emptying.
fn said_emptying(skiff: &Shared<Memory>) -> Value {
    skiff.stops_starts.lay(Some(when(0)));
    let record = serde_json::to_value(skiff.measure()).expect("a record");
    record["stops_and_starts"]["empties"].clone()
}

/// Skiff's node beside osprey, and what its looks keep between
/// them, root's file having it empty with a program under `dir`.
fn skiff_that_empties(dir: &Path) -> (Shared<Memory>, Hands) {
    let skiff = skiff_that_made_osprey(dir, &osprey(Some(0), 0, 0), "exit 0");
    let mut hands = Hands::default();
    hands.how = Some(program(dir, "exit 0"));
    (skiff, hands)
}

/// A look's line by skiff's node, the one to empty or not, whose
/// watch holds nothing.
fn emptier(empties: bool) -> Line {
    Line {
        to_empty: ToEmpty {
            empties,
            yields_to: None,
        },
        would: None,
        ..line(true, Act::Stop, None)
    }
}

// A node says it empties wherever a file of root's has it empty
// machines, armed or not and with none to name, since which node
// empties is judged by who says so: and nothing of emptying where
// no such file stands.
#[tokio::test]
async fn a_node_says_it_empties_only_where_roots_file_has_it_empty() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut hands) = skiff_that_empties(dir.path());
    let folder = looks(dir.path());
    let armed = may(&["osprey"]);
    skiff
        .says_it_empties(&emptier(true), Some(&armed), &hands, &folder)
        .await;
    assert_eq!(
        said_emptying(&skiff),
        json!([]),
        "wanted an armed node that empties to say so, with none to name"
    );
    skiff
        .says_it_empties(&emptier(true), None, &hands, &folder)
        .await;
    assert_eq!(
        said_emptying(&skiff),
        json!([]),
        "wanted a node that only looks to say it empties where root's file has it"
    );
    hands.how = None;
    skiff
        .says_it_empties(&emptier(true), Some(&armed), &hands, &folder)
        .await;
    assert_eq!(
        said_emptying(&skiff),
        Value::Null,
        "wanted a node no file of root's has empty to say nothing of emptying"
    );
}

// The node names a machine from the look that cordons it to be
// emptied, so the machine may take it before any session is moved,
// and no more once its program emptied it and nothing that may be
// needed stayed: from then another node may stop it. It names only
// machines root's file arms it for.
#[tokio::test]
async fn a_node_names_a_machine_from_its_cordon_until_its_program_emptied_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, hands) = skiff_that_empties(dir.path());
    let folder = looks(dir.path());
    let armed: May = may(&["osprey"]);
    for machine in ["osprey", "kestrel"] {
        skiff.demand.cordon(machine, "cordoned at an earlier look");
    }
    skiff
        .says_it_empties(&emptier(true), Some(&armed), &hands, &folder)
        .await;
    assert_eq!(
        said_emptying(&skiff),
        json!(["osprey"]),
        "wanted osprey, cordoned to be emptied, named, and kestrel, which root's file \
         doesn't name, left out"
    );
    hands.emptied.add("osprey", Instant::now());
    skiff
        .says_it_empties(&emptier(true), Some(&armed), &hands, &folder)
        .await;
    assert_eq!(
        said_emptying(&skiff),
        json!([]),
        "wanted osprey named no more once its program emptied it and nothing stayed"
    );
}

// A node that stands down from emptying asks for no machine more,
// and keeps naming the one its program runs on: that emptying is
// left whole, and the machine takes no other node until it ended.
#[tokio::test]
async fn a_node_that_stands_down_names_the_machine_its_program_runs_on_until_it_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, hands) = skiff_that_empties(dir.path());
    let folder = looks(dir.path());
    let armed = may(&["kestrel", "osprey"]);
    for machine in ["osprey", "kestrel"] {
        skiff.demand.cordon(machine, "cordoned at an earlier look");
    }
    assert!(
        hands.emptying.begin("osprey", Instant::now()),
        "its program begins on osprey"
    );
    skiff
        .says_it_empties(&emptier(false), Some(&armed), &hands, &folder)
        .await;
    assert_eq!(
        said_emptying(&skiff),
        json!(["osprey"]),
        "wanted a node that stood down to name osprey, which its program runs on, and \
         not kestrel, which it only cordons"
    );
    hands.emptying.end("osprey", Instant::now());
    skiff
        .says_it_empties(&emptier(false), Some(&armed), &hands, &folder)
        .await;
    assert_eq!(
        said_emptying(&skiff),
        json!([]),
        "wanted none named once its program ended and it is the one to empty no more"
    );
}

// Only the node that emptied a machine knows a path that may be
// needed stayed there: its rows lie in a folder no other node
// reads. So it keeps naming the machine while such a row stands,
// which keeps every other node from stopping it, and names every
// machine it cordons where the rows can't be read.
#[tokio::test]
async fn a_node_keeps_naming_a_machine_a_needed_path_stayed_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, hands) = skiff_that_empties(dir.path());
    let folder = looks(dir.path());
    let armed = may(&["kestrel", "osprey"]);
    let state = folder.join("empties");
    fs::create_dir(&state).expect("the state folder");
    let row = "2026-12-16T09:00:00Z\tosprey\tTERN01\tQEST-1\ttarget/\tstayed: too large\n";
    fs::write(state.join("stayed-needed.tsv"), row).expect("the file");
    hands.emptied.add("osprey", Instant::now());
    skiff
        .says_it_empties(&emptier(false), Some(&armed), &hands, &folder)
        .await;
    assert_eq!(
        said_emptying(&skiff),
        json!(["osprey"]),
        "wanted osprey named while a path that may be needed stays on it, by a node that \
         emptied it and stands down"
    );
    let ended = "2026-12-16T09:30:00Z\tosprey\tTERN01\tQEST-1\ttarget/\tlaid: by a later carry\n";
    fs::write(state.join("stayed-needed.tsv"), format!("{row}{ended}")).expect("the file");
    skiff
        .says_it_empties(&emptier(false), Some(&armed), &hands, &folder)
        .await;
    assert_eq!(
        said_emptying(&skiff),
        json!([]),
        "wanted osprey named no more once a later row ended the path's"
    );
    fs::write(state.join("stayed-needed.tsv"), "half a row\n").expect("the file");
    skiff
        .demand
        .cordon("kestrel", "cordoned at an earlier look");
    skiff
        .says_it_empties(&emptier(false), Some(&armed), &hands, &folder)
        .await;
    assert_eq!(
        said_emptying(&skiff),
        json!(["kestrel"]),
        "wanted every machine it cordons named where the rows of what stayed can't be read"
    );
}

// A look's line says whether its node was the one to empty and
// whom it stood down to for emptyings, beside who acts, so a
// reader of one node's file reads both and takes neither for the
// other: here skiff stops and starts, first by name, and wren, on
// a machine skiff made, empties.
#[test]
fn its_line_says_whether_it_is_the_one_to_empty_and_the_node_it_stands_down_to() {
    let word = |minute: u64| json!({"looked": at(minute), "armed": true, "empties": []});
    let both = |minute: u64| {
        let mut wren = saying("wren", Some(word(minute)));
        wren.heard = Heard::ThisRun;
        wren.made_by = Some("skiff".to_owned());
        vec![wren, saying("skiff", Some(word(minute)))]
    };
    let beside: Vec<Vec<Machine>> = (0..4).map(both).collect();
    let (found, _) = &looked(&beside, Instant::now())[3];
    let kept = serde_json::to_value(found).expect("a line");
    assert_eq!(
        (
            &kept["acts"],
            kept.get("empties"),
            &kept["yields_emptying_to"]
        ),
        (&json!(true), None, &json!("wren")),
        "wanted skiff's line to say it acts and stands down to wren for emptyings: {kept}"
    );
    let alone: Vec<Vec<Machine>> = (0..4)
        .map(|minute| vec![saying("skiff", Some(word(minute)))])
        .collect();
    let (found, _) = &looked(&alone, Instant::now())[3];
    let kept = serde_json::to_value(found).expect("a line");
    assert_eq!(
        (&kept["empties"], kept.get("yields_emptying_to")),
        (&json!(true), None),
        "wanted skiff alone, saying it empties, to be the one and to name none: {kept}"
    );
}
