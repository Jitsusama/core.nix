//! An act a session asks by its name on the worker socket, in place
//! of a command: asked of the machine that made this one, or through
//! it of a machine this node can name no other way, as the act's
//! name, its machine and the session's address alone, and what stays
//! refused.
//!
//! The person's words, 11 December 2026: "we need to support running
//! commands across machines connected to the mycelium. not being
//! able to keeps important shit from happening. just had to manually
//! run a command on my macbook as root to unblock a cell from being
//! able to use it". A machine declares such a command as an act and
//! runs it for whoever a run is taken from, and a session on a worker
//! machine could ask none: its worker socket read a command and no
//! act, and `mycelium act` asked the node's own socket, which it
//! never has.

use super::super::super::sprout::tests::maker::skiff_made_by_a_persons;
use super::*;
use crate::acts;
use crate::wire::{Act, Acting};

/// An act the person's machines declare.
const ACT: &str = "restarts-file-events";

/// The act [`ACT`] on `machine`, as the worker socket reads one.
fn act_on(machine: &str) -> Value {
    json!({"on": machine, "act": ACT})
}

/// The act [`ACT`] on `machine` as it crosses a link for the session
/// that asks in these cases: its name, its machine and that
/// session's address, as a strictly fenced agent's, and nothing else.
fn crossing_to(machine: &str) -> Run {
    let act = Act {
        name: ACT.to_owned(),
        on: machine.to_owned(),
        with: None,
        fed: None,
        kept: false,
    };
    let mut run = act.run();
    run.by = Some(By::Agent(Kind::Strict));
    run.act = Some(Box::new(Acting {
        name: ACT.to_owned(),
        asker: Some("4UHC5Q".to_owned()),
        with: None,
    }));
    run
}

/// The lines of `machine`'s record of runs.
fn kept_by(machine: &Shared<Memory>) -> Vec<Value> {
    let kept = fs::read_to_string(&machine.runs.journal).expect("the record of runs");
    kept.lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

// The machine that made this one runs the act as it declares it,
// for whoever a run is taken from. It is asked as the act's name
// and its machine with the address of the session that asks, which
// this node proved, as a strictly fenced agent's: no command, no
// quest and no folder crosses, since nothing of an asker's reaches
// what an act runs. The record of runs keeps it by its name.
#[tokio::test]
async fn a_session_asks_an_act_of_the_machine_that_made_its_own_by_its_name_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let said = vec![Ran::Out("d29rZQo=".to_owned()), Ran::Exited(0)];
    let kestrel = skiff.asks.running_as("kestrel", said);
    let tern = skiff.asks.running_as("tern", Vec::new());
    let before = crate::lines::said().len();
    let mut asking = asks(&skiff, act_on("kestrel"));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "kestrel"}}})),
        "where it runs, as the node's own socket answers an act"
    );
    assert_eq!(asking.next().await, Some(json!({"Out": "d29rZQo="})));
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    assert_eq!(asking.next().await, None, "the connection ends with it");
    assert_eq!(
        asked_of(&kestrel),
        [crossing_to("kestrel")],
        "kestrel is asked the act once, by its name and machine with the session's \
         address, as a strictly fenced agent's, and by no other word"
    );
    assert!(asked_of(&tern).is_empty(), "no machine beside is asked");
    let asks_it =
        format!("4UHC5Q in 5e551011 asks the act {ACT} on kestrel, which made skiff, for {QUEST}");
    let said = &crate::lines::said()[before..];
    assert!(
        said.contains(&asks_it),
        "the log says who asked which act, where and for which quest: {said:?}"
    );
    let kept = kept_by(&skiff);
    let [begun, ended] = kept.as_slice() else {
        panic!("the record of runs keeps its start and its end: {kept:?}");
    };
    assert_eq!(
        (&begun["act"], &begun["asker"], &begun["command"]),
        (&json!(ACT), &json!("4UHC5Q"), &Value::Null),
        "kept by its name with the address that asked, and no command: {begun}"
    );
    assert_eq!(
        (
            &begun["from"],
            &begun["on"],
            &begun["by"],
            &begun["sessions"]
        ),
        (
            &json!("skiff"),
            &json!("kestrel"),
            &json!({"Agent": "strict"}),
            &json!(["01a1"])
        ),
        "as asked here of kestrel by its session, a strictly fenced agent's: {begun}"
    );
    assert_eq!(
        (&ended["run"], &ended["ended"]),
        (&begun["run"], &json!({"Exited": 0})),
        "and how it ended: {ended}"
    );
}

// The case of 11 December: the machine whose act unblocks a cell is
// one no link here reaches. The act is asked through the machine
// that made this one, naming the machine it runs on, and that
// machine hands it on or refuses it in its own words, which reach
// the asker as they came. The record of runs keeps the machine it
// went through.
#[tokio::test]
async fn a_session_asks_an_act_of_a_machine_no_link_here_reaches_through_its_maker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.running_as("kestrel", vec![Ran::Exited(0)]);
    let before = crate::lines::said().len();
    let mut asking = asks(&skiff, act_on("gull"));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "gull"}}})),
        "the machine it is asked to run on"
    );
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    assert_eq!(asking.next().await, None, "the connection ends with it");
    assert_eq!(
        asked_of(&kestrel),
        [crossing_to("gull")],
        "kestrel is asked the act once, naming gull, with the session's address, as a \
         strictly fenced agent's, and by no other word"
    );
    let asks_it = format!(
        "4UHC5Q in 5e551011 asks the act {ACT} on gull through kestrel, which made skiff, \
         for {QUEST}"
    );
    let said = &crate::lines::said()[before..];
    assert!(
        said.contains(&asks_it),
        "the log says through which machine: {said:?}"
    );
    let kept = kept_by(&skiff);
    let [begun, ended] = kept.as_slice() else {
        panic!("the record of runs keeps its start and its end: {kept:?}");
    };
    assert_eq!(
        (&begun["act"], &begun["asker"], &begun["command"]),
        (&json!(ACT), &json!("4UHC5Q"), &Value::Null),
        "kept by its name with the address that asked, and no command: {begun}"
    );
    assert_eq!(
        (&begun["on"], &begun["through"], &begun["from"]),
        (&json!("gull"), &json!("kestrel"), &json!("skiff")),
        "as asked here to run on gull, through kestrel: {begun}"
    );
    assert_eq!(
        (&ended["run"], &ended["ended"]),
        (&begun["run"], &json!({"Exited": 0})),
        "and how it ended: {ended}"
    );
}

// An ask says an act or a command, never both, since which was meant
// is not the node's to choose; a name that is none an act goes by
// asks nothing; and an act is asked by no hold that asks no run.
// Each refusal is one line that ends on what works, and nothing is
// asked of any machine or kept.
#[tokio::test]
async fn an_act_asked_with_a_command_or_by_no_name_or_of_a_strict_hold_asks_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.running_as("kestrel", Vec::new());
    let both = json!({"on": "kestrel", "command": ["true"], "act": ACT});
    assert_eq!(
        refused(&skiff, both).await,
        acts::NAMES_A_COMMAND,
        "an act and a command too"
    );
    let unnamed = json!({"on": "kestrel", "act": "Restarts File Events"});
    assert_eq!(
        refused(&skiff, unnamed).await,
        acts::UNNAMED,
        "a name no act goes by"
    );
    let own = refused(&skiff, act_on("skiff")).await;
    assert!(
        own.starts_with("\"skiff\" is no room beside skiff that a run here may name"),
        "its own machine's acts are asked of no worker socket: {own}"
    );
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    let strict = refused(&skiff, act_on("kestrel")).await;
    assert!(
        strict.ends_with("only a hold its node says it started looser than strict asks one"),
        "a strict hold asks no act either: {strict}"
    );
    assert!(
        asked_of(&kestrel).is_empty(),
        "the machine that made skiff is asked nothing"
    );
    assert!(
        !skiff.runs.journal.exists(),
        "and the record of runs keeps none"
    );
}

// A session on a worker machine reads a page through the machine
// that made its own, so the worker socket takes the one word such an
// act is asked with, beside its name, and hands it on untouched: the
// machine that declares the act judges it. A word is an act's alone.
#[tokio::test]
async fn a_session_asks_an_act_with_its_one_word_and_a_word_goes_with_no_command() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.running_as("kestrel", vec![Ran::Exited(0)]);
    let word = "https://pages.example/a?b=1";
    let mut with_word = act_on("kestrel");
    with_word["with"] = json!(word);
    let mut asking = asks(&skiff, with_word);
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "kestrel"}}})),
        "an act asked with a word is asked of its machine as one with none is"
    );
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    let asked = asked_of(&kestrel);
    let [crossed] = asked.as_slice() else {
        panic!("kestrel is asked the act once: {asked:?}");
    };
    assert_eq!(
        serde_json::to_value(crossed).expect("JSON")["act"],
        json!({"name": ACT, "asker": "4UHC5Q", "with": word}),
        "the word crosses with the act's name and the session's address, as it was said"
    );
    let beside = json!({"on": "kestrel", "command": ["true"], "with": word});
    assert_eq!(
        refused(&skiff, beside).await,
        "only an act takes a word, and this ask names a command, so nothing is asked: ask \
         a run by its command alone",
        "a word beside a command is refused, never dropped"
    );
    let mut shapeless = act_on("kestrel");
    shapeless["with"] = json!("https://pages.example/a b");
    assert_eq!(
        refused(&skiff, shapeless).await,
        "an act's word is one to 2048 bytes of printable ASCII with no space, quote or \
         backslash, and this ask's is not, so nothing is asked: ask it as `mycelium act \
         NAME --on MACHINE -- WORD`",
        "a word in no shape is refused here, before it crosses a link"
    );
    assert_eq!(
        asked_of(&kestrel).len(),
        1,
        "and neither was asked of kestrel"
    );
}

// A session on a worker machine posts a review through the machine
// that made its own, so the worker socket takes how many bytes of
// input follow an act, beside its name, and then the lines that
// carry them, as the node's own socket does. The count crosses with
// the act for the machine that declares it to hold to its row, by
// the machine that made this one or through it. A command asked
// through this socket is fed nothing still: input is an act's alone
// here.
#[tokio::test]
async fn a_session_feeds_an_act_its_input_and_input_goes_with_no_command() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.running_as("kestrel", Vec::new());
    for (machine, case) in [
        ("kestrel", "the machine that made this one"),
        ("gull", "one asked through it"),
    ] {
        let mut fed = act_on(machine);
        fed["fed"] = json!(8);
        let mut asking = asks(&skiff, fed);
        assert_eq!(
            asking.next().await,
            Some(json!({"Ok": {"Running": {"machine": machine}}})),
            "{case}: an act asked with input is asked of its machine as one with none is"
        );
        let piece = json!({"Piece": "YSByZXZpZXc="}).to_string();
        let lines = format!("{piece}\n\"End\"\n");
        (asking.saying.write_all(lines.as_bytes()).await).expect("its input is said");
        let asked = asked_of(&kestrel);
        let Some(crossed) = asked.last() else {
            panic!("{case}: kestrel is asked the act");
        };
        let crossed = serde_json::to_value(crossed).expect("JSON");
        assert_eq!(
            (&crossed["act"], &crossed["fed"], &crossed["command"]),
            (
                &json!({"name": ACT, "asker": "4UHC5Q"}),
                &json!({"command": [], "bytes": 8}),
                &json!([])
            ),
            "{case}: the count crosses with the act's name and the session's address, \
             and no command with it"
        );
    }
    assert_eq!(asked_of(&kestrel).len(), 2, "each was asked once");
    let beside = json!({"on": "kestrel", "command": ["true"], "fed": 8});
    assert_eq!(
        refused(&skiff, beside).await,
        format!(
            "this run would be asked through a worker socket, which carries no run's \
             input, so nothing was asked and nothing started: no call of mycelium's feeds \
             a run asked through one: {}",
            acts::TELLS
        ),
        "input beside a command is refused, never dropped"
    );
    assert_eq!(
        asked_of(&kestrel).len(),
        2,
        "and kestrel was asked nothing more"
    );
}
