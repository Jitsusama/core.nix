//! A rename as it is shaped, marked, worded and judged on the machine
//! it is asked on, with no link: what a link says and hears of one is
//! the exchange's own to prove.

use std::cell::Cell;
use std::fs;
use std::path::Path;

use serde_json::json;

use super::asked::{Asked, Node, Renamed, rename};
use super::marks::{Mark, Marks};
use super::mentions::renamed_in;
use super::named::names_older_alone;
use super::refused::{Why, refused};
use super::{renames, shown, twin, was_of};
use crate::facts::{self, Readiness, Sources, TakesHyph};
use crate::record::Session;
use crate::share::exchange::Places;

const WAS: &str = "QEST-20261218-RENAME";
const QUEST: &str = "HYPH-20261218-RENAME";

#[test]
fn a_hypha_is_given_the_id_of_its_own_day_and_tag_and_no_other() {
    assert_eq!(
        (twin(WAS).as_deref(), was_of(QUEST).as_deref()),
        (Some(QUEST), Some(WAS)),
        "wanted the id given and the id had, each from the other"
    );
    let unshaped = [QUEST, "QEST-20261218-rename", "QEST-2026-RENAME", "../QEST"];
    for id in unshaped {
        assert_eq!(twin(id), None, "wanted no id given to {id}");
    }
    for id in [WAS, "HYPH-20261218-RENAME/..", "HYPH-1-RENAME"] {
        assert_eq!(was_of(id), None, "wanted no older id of {id}");
    }
    assert!(renames(WAS, QUEST), "wanted the rename to its own twin");
    let others = [
        (WAS, "HYPH-20261218-RENAMF"),
        (WAS, "HYPH-20261219-RENAME"),
        (WAS, WAS),
        (QUEST, QUEST),
        (QUEST, WAS),
    ];
    for (was, quest) in others {
        assert!(!renames(was, quest), "wanted no rename of {was} to {quest}");
    }
}

#[test]
fn an_id_shaped_as_no_hyphas_is_said_cut_and_with_no_line_of_its_own() {
    let long = format!("a\nkestrel: ok{}", "x".repeat(200));
    let said = shown(&long);
    assert!(
        said.starts_with("a\\nkestrel: ok") && !said.contains('\n'),
        "wanted its newline escaped: {said}"
    );
    assert_eq!(
        said.len(),
        65,
        "wanted its first 64 letters, one escaped to two: {said}"
    );
}

#[test]
fn an_id_is_rewritten_only_where_it_stands_whole() {
    let text = format!(
        "id: {WAS}\nsee {WAS}, ({WAS}) and quests/{WAS}/README.md\n\
         not X{WAS}, {WAS}2 or {WAS}Z\n{WAS}"
    );
    let wanted = format!(
        "id: {QUEST}\nsee {QUEST}, ({QUEST}) and quests/{QUEST}/README.md\n\
         not X{WAS}, {WAS}2 or {WAS}Z\n{QUEST}"
    );
    assert_eq!(
        renamed_in(&text, WAS, QUEST),
        (wanted, 5),
        "wanted each whole mention rewritten and counted, and no part of a longer word"
    );
    assert_eq!(
        renamed_in("nothing of it\n", WAS, QUEST),
        ("nothing of it\n".to_owned(), 0),
        "wanted a text that never says it left as it is"
    );
}

#[test]
fn a_mark_stands_as_moving_until_the_moves_are_made_and_for_good_after() {
    let dir = tempfile::tempdir().expect("a state folder");
    let marks = Marks::of(dir.path());
    let stands = || marks.stands(QUEST).expect("the mark read");
    assert_eq!(stands(), Mark::None, "wanted no mark before a rename");
    assert!(
        marks.standing().expect("none listed").is_empty(),
        "wanted none standing where the folder isn't there"
    );
    let owing = Mark::Moving { mentions: true };
    assert_eq!(
        marks.begin(QUEST, true).expect("begun"),
        owing,
        "wanted the moves marked as under way, owing the files' rewriting"
    );
    assert_eq!(
        marks.begin(QUEST, false).expect("begun again"),
        owing,
        "wanted a mark that stands left as it is, owing what it owed"
    );
    marks.rewritten(QUEST).expect("marked rewritten");
    assert_eq!(
        stands(),
        Mark::Moving { mentions: false },
        "wanted the rewriting owed no longer, and the moves still under way"
    );
    let standing = marks.standing().expect("listed");
    assert_eq!(
        (standing.moving.len(), standing.done.len()),
        (1, 0),
        "wanted the one mark listed as moving: {standing:?}"
    );
    marks.finish(QUEST).expect("finished");
    marks
        .finish(QUEST)
        .expect("finished again, as after a stop");
    assert_eq!(stands(), Mark::Done, "wanted the mark standing for good");
    assert_eq!(
        marks.begin(QUEST, true).expect("begun once made"),
        Mark::Done,
        "wanted a rename made never begun again"
    );
    let standing = marks.standing().expect("listed");
    assert!(
        standing.moving.is_empty() && standing.done.contains(QUEST),
        "wanted the one mark listed as made: {standing:?}"
    );
    assert_eq!(
        marks.stands("../given").expect("no mark read"),
        Mark::None,
        "wanted no mark looked for under a name that is no id"
    );
    assert!(
        marks.begin("../given", false).is_err() && marks.finish(WAS).is_err(),
        "wanted no mark laid for a name that is no id, and none finished that never began"
    );
}

#[test]
fn a_hypha_the_configuration_names_by_its_older_id_alone_is_said_with_where() {
    let older = format!("QEST-20261101-OTHERS\tflake.nix\n{WAS}\thome/standing.nix:12\n");
    assert_eq!(
        names_older_alone(&older, WAS, QUEST).as_deref(),
        Some("home/standing.nix:12"),
        "wanted where the older id is named"
    );
    let both = format!("{older}{QUEST}\thome/standing.nix:13\n");
    assert_eq!(
        names_older_alone(&both, WAS, QUEST),
        None,
        "wanted a hypha named by both ids let through"
    );
    assert_eq!(
        names_older_alone("QEST-20261101-OTHERS\tflake.nix\n", WAS, QUEST),
        None,
        "wanted a hypha the list never names let through"
    );
    assert_eq!(
        names_older_alone(&format!("{WAS}\n"), WAS, QUEST).as_deref(),
        Some(""),
        "wanted a line with no tab to name the id nowhere that can be said"
    );
}

/// Each way a rename is refused, said of machines and sessions named
/// as long as a name gets.
fn each_why<'a>(long: &'a str, session: &'a str) -> [Why<'a>; 12] {
    [
        Why::Unshaped,
        Why::Made { by: long },
        Why::Unkept,
        Why::Both,
        Why::Ended,
        Why::Waits { on: Some(long) },
        Why::Waits { on: None },
        Why::Older { sharer: long },
        Why::Lived {
            session,
            on: long,
            more: 0,
        },
        Why::Lived {
            session,
            on: long,
            more: 1000,
        },
        Why::Named { place: session },
        Why::Unanswered,
    ]
}

#[test]
fn each_refusal_opens_on_the_machine_stays_one_short_line_and_ends_on_what_works() {
    let long = "m".repeat(34);
    let session = "s\n".repeat(40);
    for why in each_why(&long, &session) {
        let said = refused(&long, WAS, why);
        assert!(
            said.starts_with(&long) && !said.contains('\n'),
            "wanted {why:?} said in one line that opens on the machine: {said}"
        );
        assert!(
            said.chars().count() < 240,
            "wanted {why:?} said in under 240 letters, not {}: {said}",
            said.chars().count()
        );
    }
    assert_eq!(
        refused("kestrel", "harbour", Why::Unshaped),
        "kestrel renames only a hypha's id under QEST, which harbour isn't: `mycelium hyphae \
         list` names each hypha here by its id.",
        "wanted a word that is no id said back, with the call that lists the ids"
    );
    assert_eq!(
        refused("kestrel", WAS, Why::Unanswered),
        format!(
            "kestrel's node doesn't answer, so who shares {WAS} and who lives on it can't be \
             read, and nothing is renamed: say `mycelium rename {WAS}` again once it does."
        ),
        "wanted a silent node said with the call that works once it answers"
    );
    assert_eq!(
        refused(
            "kestrel",
            WAS,
            Why::Lived {
                session: "MOOR01",
                on: "tern",
                more: 2
            }
        ),
        format!(
            "kestrel leaves {WAS} as it is: MOOR01 lives on it on tern with 2 more, and a \
             rename takes their folders. Say it again once none does."
        ),
        "wanted the sessions that live on it said by one name and a count"
    );
}

#[test]
fn the_refusal_for_a_sharer_no_hello_of_which_reads_a_rename_is_one_short_line() {
    let long = "m".repeat(34);
    let said = refused(&long, WAS, Why::Unread { sharer: &long });
    assert!(
        said.starts_with(&long) && !said.contains('\n') && said.chars().count() < 240,
        "wanted one line under 240 letters that opens on the machine, not {}: {said}",
        said.chars().count()
    );
    assert_eq!(
        refused("kestrel", WAS, Why::Unread { sharer: "skiff" }),
        format!(
            "kestrel leaves {WAS} as it is: skiff shares it, and no hello of its here reads a \
             rename. Run `mycelium update skiff`, then say it again."
        ),
        "wanted the sharer named with the call that has its node read one"
    );
}

/// A session of the mesh at `address` on `machine`, standing as
/// `state` says, on the hypha `quest`.
fn session(address: &str, machine: &str, state: &str, quest: &str) -> Session {
    let said = json!({
        "id": format!("03c7d045-d583-7000-8000-0000000{address}"),
        "address": address,
        "machine": machine,
        "groups": [],
        "state": state,
        "quest": quest,
        "at": "2026-11-15T15:50:00Z",
    });
    serde_json::from_value(said).expect("a session")
}

/// A machine named `name` that a link reaches, whose node reads an
/// id under the newer word or not.
fn machine(name: &str, state: Readiness, takes: TakesHyph) -> facts::Machine {
    let mut machine = facts::measure(name, &Sources::here());
    machine.state = state;
    machine.takes_hyph = takes;
    machine
}

#[test]
fn what_a_node_says_is_read_for_older_machines_and_the_sessions_that_live_on_the_hypha() {
    let machines = [
        machine("kestrel", Readiness::Ready, TakesHyph::Read),
        machine("skiff", Readiness::Ready, TakesHyph::Unread),
        machine("tern", Readiness::Unreachable, TakesHyph::Unread),
    ];
    let sessions = [
        session("MOOR01", "tern", "idle", WAS),
        session("MOOR02", "kestrel", "busy", WAS),
        session("MOOR03", "kestrel", "ended", WAS),
        session("MOOR04", "kestrel", "busy", "QEST-20261101-OTHERS"),
    ];
    let heard = Node::heard(&machines, &sessions, WAS);
    assert_eq!(
        heard.older.iter().collect::<Vec<_>>(),
        ["skiff"],
        "wanted only a machine a link reaches that reads no newer id"
    );
    let lives = [("MOOR01", "tern"), ("MOOR02", "kestrel")]
        .map(|(address, machine)| (address.to_owned(), machine.to_owned()));
    assert_eq!(
        heard.lives, lives,
        "wanted each session that lives on the hypha, busy or idle, with its machine"
    );
    assert_eq!(
        heard.reached.iter().collect::<Vec<_>>(),
        ["kestrel", "skiff"],
        "wanted each machine a link reaches, whatever its node reads"
    );
}

/// Kestrel's folders under `dir`, its realm settled.
fn places(dir: &Path) -> Places {
    let places = Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state: dir.join("state"),
    };
    crate::place::settle_realm(&places.state, "work").expect("its realm recorded");
    places
}

/// Writes `text` at `path` under `root`, with the folders above it.
fn put(root: &Path, path: &str, text: &str) {
    let at = root.join(path);
    if let Some(above) = at.parent() {
        fs::create_dir_all(above).expect("the folders above it made");
    }
    fs::write(&at, text).unwrap_or_else(|error| panic!("{} written: {error}", at.display()));
}

/// The hypha recorded and shared at `places`, its README and one
/// attachment naming its id, with a file in its scratch.
fn kept(places: &Places) {
    put(
        &places.quests,
        &format!("{WAS}/README.md"),
        &format!("---\nid: {WAS}\nstatus: active\n---\n# Kept\n\nSee {WAS}.\n"),
    );
    put(
        &places.quests,
        &format!("{WAS}/attachments/note.md"),
        &format!("of {WAS}\n"),
    );
    put(&places.scratch, &format!("{WAS}/notes/plan.md"), "plan\n");
    let held = places.ledgers().hold(WAS).expect("its ledger held");
    held.keep().expect("the hypha shared");
}

/// A rename of the hypha asked on kestrel at `places`, of a node
/// that says `node`.
fn asked_of(places: &Places, named: Option<&str>, node: Result<Node, String>) -> Renamed {
    asked_on(places, WAS, named, node).expect("the hypha renamed")
}

/// What a rename of `was` asked on kestrel at `places` answers, of a
/// node that says `node`.
fn asked_on(
    places: &Places,
    was: &str,
    named: Option<&str>,
    node: Result<Node, String>,
) -> Result<Renamed, String> {
    let asked = Asked {
        places,
        machine: "kestrel",
        was,
        named,
    };
    rename(&asked, || node)
}

/// What refuses a rename of the hypha asked on kestrel at `places`,
/// of a node that says `node`.
fn refusal(places: &Places, named: Option<&str>, node: Result<Node, String>) -> String {
    asked_on(places, WAS, named, node).expect_err("the rename refused")
}

/// Whether nothing of the hypha moved at `places`: its record,
/// scratch and ledger under the id it had, and no mark of a rename.
fn unmoved(places: &Places) -> bool {
    let marks = Marks::of(&places.state).standing().expect("marks read");
    places.quests.join(WAS).join("README.md").is_file()
        && places.scratch.join(WAS).is_dir()
        && places.ledgers().shares(WAS)
        && !places.stands(QUEST)
        && marks.is_empty()
}

#[test]
fn a_rename_asked_moves_the_record_scratch_and_ledger_and_rewrites_what_the_files_say() {
    let dir = tempfile::tempdir().expect("a machine");
    let places = places(dir.path());
    kept(&places);
    let renamed = asked_of(&places, None, Ok(Node::default()));
    let said = format!(
        "{WAS} is {QUEST} on kestrel: 3 mentions rewritten in 2 files. Each machine that \
         shares it takes the rename at its link's next look, and a call that names {WAS} \
         finds it."
    );
    let wanted = Renamed {
        quest: QUEST.to_owned(),
        was: WAS.to_owned(),
        mentions: 3,
        files: 2,
        said,
    };
    assert_eq!(renamed, wanted, "wanted the answer of a rename made");
    let read = |path: &str| fs::read_to_string(places.quests.join(QUEST).join(path)).ok();
    assert_eq!(
        read("README.md"),
        Some(format!(
            "---\nid: {QUEST}\nstatus: active\n---\n# Kept\n\nSee {QUEST}.\n"
        )),
        "wanted the README under the id given, saying that id"
    );
    assert_eq!(
        read("attachments/note.md"),
        Some(format!("of {QUEST}\n")),
        "wanted the attachment rewritten too"
    );
    assert!(
        places.scratch.join(QUEST).join("notes/plan.md").is_file(),
        "wanted the scratch under the id given"
    );
    let ledgers = places.ledgers();
    assert!(
        ledgers.shares(QUEST) && !ledgers.shares(WAS) && !places.stands(WAS),
        "wanted the hypha shared under the id given and nothing kept under the id it had"
    );
    assert_eq!(
        places.renaming(QUEST).expect("its mark read"),
        Mark::Done,
        "wanted the mark that its moves are made"
    );
    assert!(
        !places.state.join("before-share").exists(),
        "wanted no file set aside as deleted"
    );

    let again = asked_of(&places, None, Err("no node".to_owned()));
    let said = format!(
        "{WAS} is {QUEST} on kestrel already. Each machine that shares it takes the rename \
         at its link's next look, and a call that names {WAS} finds it."
    );
    assert_eq!(
        (again.said, again.mentions, again.files),
        (said, 0, 0),
        "wanted a rename asked again answered as made already, with no node asked"
    );
}

#[test]
fn a_file_a_machine_keeps_under_its_own_name_is_left_as_that_machine_wrote_it() {
    let dir = tempfile::tempdir().expect("a machine");
    let places = places(dir.path());
    kept(&places);
    let said = format!("of {WAS}\n");
    // A day's journal, a machine's changes and its sessions: each
    // is written by the one machine it names, this one among them.
    // The last is one under an ending no machine's name takes.
    let own = [
        "attachments/journey/2026-12-18-from-tern.md",
        "attachments/journey/2026-12-18-from-kestrel.md",
        "attachments/changes-from-tern.json",
        "attachments/sessions-from-osprey.json",
        "attachments/sessions-from-osprey.json~",
    ];
    // Named nearly so, and no machine's own: nothing stands before
    // the word in one, and no machine's name after it in the other.
    let others = ["attachments/-from-tern.md", "attachments/day-from-.md"];
    for path in own.iter().chain(&others) {
        put(&places.quests, &format!("{WAS}/{path}"), &said);
    }

    let renamed = asked_of(&places, None, Ok(Node::default()));

    assert_eq!(
        (renamed.mentions, renamed.files),
        (5, 4),
        "wanted the README, the note and the two files named nearly so counted, and no \
         file a machine keeps under its own name"
    );
    let read = |path: &str| fs::read_to_string(places.quests.join(QUEST).join(path)).ok();
    for path in own {
        assert_eq!(
            read(path),
            Some(said.clone()),
            "wanted {path} left as its machine wrote it, since that machine alone writes it"
        );
    }
    for path in others {
        assert_eq!(
            read(path),
            Some(format!("of {QUEST}\n")),
            "wanted {path} rewritten, which no machine keeps under its own name"
        );
    }
}

#[test]
fn a_rename_is_refused_with_nothing_moved_where_the_hypha_is_not_this_machines_to_rename() {
    let dir = tempfile::tempdir().expect("a machine");
    let places = places(dir.path());
    let unasked = || Err("a node asked though the rename was refused before".to_owned());
    let refused_as = |why: Why<'_>| refused("kestrel", WAS, why);
    assert_eq!(
        asked_on(&places, "harbour", None, unasked()),
        Err(refused("kestrel", "harbour", Why::Unshaped)),
        "wanted a word that is no id under QEST refused"
    );
    assert_eq!(
        refusal(&places, None, unasked()),
        refused_as(Why::Unkept),
        "wanted a hypha this machine keeps nothing of refused"
    );
    kept(&places);
    put(&places.quests, &format!("{QUEST}/README.md"), "# Another\n");
    assert_eq!(
        refusal(&places, None, unasked()),
        refused_as(Why::Both),
        "wanted a hypha kept under both ids refused: two are never merged"
    );
    fs::remove_dir_all(places.quests.join(QUEST)).expect("the other taken away");
    assert!(unmoved(&places), "wanted nothing moved by either refusal");

    let ended = format!("---\nid: {WAS}\nstatus: concluded\n---\n# Kept\n");
    let active = fs::read_to_string(places.quests.join(WAS).join("README.md")).expect("read");
    put(&places.quests, &format!("{WAS}/README.md"), &ended);
    assert_eq!(
        refusal(&places, None, unasked()),
        refused_as(Why::Ended),
        "wanted a hypha that has ended here refused"
    );
    put(&places.quests, &format!("{WAS}/README.md"), &active);

    let mut held = places.ledgers().hold(WAS).expect("its ledger held");
    held.ledger.aside = true;
    held.ledger.waits_for = Some("skiff".to_owned());
    held.keep().expect("kept as waiting");
    drop(held);
    assert_eq!(
        refusal(&places, None, unasked()),
        refused_as(Why::Waits { on: Some("skiff") }),
        "wanted a record that waits for another machine's copy refused"
    );
    let mut held = places.ledgers().hold(WAS).expect("its ledger held");
    held.ledger.aside = false;
    held.ledger.waits_for = None;
    held.keep().expect("kept as its own");
    drop(held);

    put(&places.state, "made-by", "skiff\n");
    assert_eq!(
        refusal(&places, None, unasked()),
        refused_as(Why::Made { by: "skiff" }),
        "wanted a machine another machine made to rename nothing"
    );
    assert!(unmoved(&places), "wanted nothing moved by any refusal");
}

#[test]
fn a_rename_is_refused_by_what_the_node_and_the_configuration_say_before_anything_moves() {
    let dir = tempfile::tempdir().expect("a machine");
    let places = places(dir.path());
    kept(&places);
    let refused_as = |why: Why<'_>| refused("kestrel", WAS, why);
    assert_eq!(
        refusal(&places, None, Err("no node answers".to_owned())),
        refused_as(Why::Unanswered),
        "wanted a rename refused where its node gives no answer"
    );
    let older = |name: &str| Node {
        older: [name.to_owned()].into(),
        ..Node::default()
    };
    assert_eq!(
        asked_of(&places_of_another(dir.path()), None, Ok(older("skiff"))).files,
        2,
        "wanted an older machine that shares nothing of the hypha to refuse nothing"
    );
    places.give("skiff", WAS).expect("the hypha given to skiff");
    assert_eq!(
        refusal(&places, None, Ok(older("skiff"))),
        refused_as(Why::Older { sharer: "skiff" }),
        "wanted a rename refused where a machine given the hypha reads no newer id"
    );
    let lived = Node {
        lives: vec![
            ("MOOR01".to_owned(), "tern".to_owned()),
            ("MOOR02".to_owned(), "kestrel".to_owned()),
        ],
        ..Node::default()
    };
    let why = Why::Lived {
        session: "MOOR01",
        on: "tern",
        more: 1,
    };
    assert_eq!(
        refusal(&places, None, Ok(lived)),
        refused_as(why),
        "wanted a rename refused while a session lives on the hypha"
    );
    let named = format!("{WAS}\thome/standing.nix:12\n");
    assert_eq!(
        refusal(&places, Some(&named), Ok(Node::default())),
        refused_as(Why::Named {
            place: "home/standing.nix:12"
        }),
        "wanted a rename refused where the configuration names the older id alone"
    );
    assert!(unmoved(&places), "wanted nothing moved by any refusal");
    let both = format!("{named}{QUEST}\thome/standing.nix:13\n");
    assert_eq!(
        asked_of(&places, Some(&both), Ok(Node::default())).quest,
        QUEST,
        "wanted the rename made once the configuration names both ids"
    );
}

#[test]
fn a_rename_is_refused_while_no_hello_of_a_sharer_in_reach_reads_one() {
    let dir = tempfile::tempdir().expect("a machine");
    let places = places(dir.path());
    kept(&places);
    places.give("skiff", WAS).expect("the hypha given to skiff");
    let reached = |name: &str| Node {
        reached: [name.to_owned()].into(),
        ..Node::default()
    };
    let unread = refused("kestrel", WAS, Why::Unread { sharer: "skiff" });
    assert_eq!(
        refusal(&places, None, Ok(reached("skiff"))),
        unread,
        "wanted a rename refused where a machine given the hypha, in reach, has no mark"
    );
    (places.hello_read("skiff", true)).expect("a hello of skiff's that reads one kept");
    (places.hello_read("skiff", false)).expect("a hello of skiff's that reads none kept");
    assert_eq!(
        refusal(&places, None, Ok(reached("skiff"))),
        unread,
        "wanted it refused again once a hello of skiff's that reads none took the mark away"
    );
    assert!(unmoved(&places), "wanted nothing moved by either refusal");

    let far = places_of_another(dir.path());
    far.give("skiff", WAS).expect("the hypha given to skiff");
    assert_eq!(
        asked_of(&far, None, Ok(reached("tern"))).quest,
        QUEST,
        "wanted nothing refused for a sharer out of reach, or a machine that shares nothing"
    );
    (places.hello_read("skiff", true)).expect("a hello of skiff's that reads one kept");
    assert_eq!(
        asked_of(&places, None, Ok(reached("skiff"))).quest,
        QUEST,
        "wanted the rename made once a hello of skiff's said it reads one"
    );
}

/// Another machine's folders beside those under `dir`, keeping the
/// hypha, shared with nobody.
fn places_of_another(dir: &Path) -> Places {
    let places = places(&dir.join("another"));
    kept(&places);
    places
}

// What cut the moves short can name two paths, so it is said last,
// after the call that finishes them.
#[test]
fn moves_cut_short_name_the_call_that_finishes_them_ahead_of_what_failed() {
    let dir = tempfile::tempdir().expect("a machine");
    let places = places(dir.path());
    kept(&places);
    let marks = Marks::of(&places.state);
    marks.begin(QUEST, true).expect("marked as under way");
    marks.rewritten(QUEST).expect("its files rewritten");
    put(
        &places.scratch,
        &format!("{QUEST}/in-the-way"),
        "here first\n",
    );
    let said = asked_on(&places, WAS, None, Ok(Node::default())).expect_err("cut short");
    let opens = format!(
        "kestrel began the rename of {WAS} and was cut short, so neither id is shared until \
         `mycelium rename {WAS}` is said again and finishes it: "
    );
    assert!(
        said.starts_with(&opens) && said.ends_with(WAS),
        "wanted the call that finishes the moves, then what failed and where from: {said}"
    );
}

#[test]
fn a_rename_cut_short_is_finished_by_asking_again_and_judged_by_nothing_more() {
    let dir = tempfile::tempdir().expect("a machine");
    let places = places(dir.path());
    kept(&places);
    // Something in the way of the scratch's move, as a stop there is.
    put(
        &places.scratch,
        &format!("{QUEST}/in-the-way"),
        "here first\n",
    );
    let asked = Cell::new(0);
    let node = || {
        asked.set(asked.get() + 1);
        Ok(Node::default())
    };
    let ask = Asked {
        places: &places,
        machine: "kestrel",
        was: WAS,
        named: None,
    };
    assert_eq!(
        rename(&ask, node),
        Err(refused("kestrel", WAS, Why::Both)),
        "wanted a scratch standing under the id given to refuse the rename whole"
    );
    assert_eq!(asked.get(), 0, "wanted no node asked of a rename refused");
    fs::remove_dir_all(places.scratch.join(QUEST)).expect("taken out of the way");

    // The moves stopped after the record's: its mark stands, owing
    // nothing of the files, and the ledger is set by.
    let marks = Marks::of(&places.state);
    marks.begin(QUEST, true).expect("marked as under way");
    marks.rewritten(QUEST).expect("its files rewritten");
    let held = places.ledgers().hold(WAS).expect("its ledger held");
    places.ledgers().set_by(&held, QUEST).expect("set by");
    drop(held);
    fs::rename(places.quests.join(WAS), places.quests.join(QUEST)).expect("the record moved");
    let ledgers = places.ledgers();
    assert!(
        !ledgers.shares(WAS) && !ledgers.shares(QUEST),
        "wanted no ledger under either id while the folders move"
    );

    let renamed = rename(&ask, node).expect("the rename finished");
    assert_eq!(
        (renamed.quest.as_str(), renamed.mentions, renamed.files),
        (QUEST, 0, 0),
        "wanted the rename finished, counting no file rewritten by this ask"
    );
    assert_eq!(
        asked.get(),
        0,
        "wanted a rename cut short judged by nothing more"
    );
    assert!(
        ledgers.shares(QUEST) && places.scratch.join(QUEST).join("notes/plan.md").is_file(),
        "wanted the ledger laid under the id given and the scratch moved"
    );
    assert!(
        !places.stands(WAS) && marks.stands(QUEST).expect("read") == Mark::Done,
        "wanted nothing left under the id it had, and the moves marked as made"
    );
}
