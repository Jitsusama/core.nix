//! A machine whose run did an act it said itself wasn't for it is
//! known to take the run: asked it at once from then on, beside its
//! lot's acts, until a run there fails, in whichever realm and
//! whether or not an act was asked before it, one that never ran
//! there included. One whose run failed is never known so, nor one
//! the act was left to the run for by anything but the machine's own
//! answer; and an act that fails, another machine's run, or a run
//! that couldn't start here, forgets none.

use std::fs;

use pineapple::pause::Plan;
use pineapple::pause::carry::{AGAIN_MS, Carrier};
use serde_json::{Value, json};

use super::super::carry::{heard, keep};
use super::super::{Machine, NEVER_RAN, asked_with, machine, scratch};
use super::all::UNSTARTED;
use super::{LATER, NAME, OLDER_HERE, look, naming, runs_on};

/// Keeps `record` under `name` with what it reaches changed to
/// `reaches`, so the next look gives it again.
fn changed(state: &std::path::Path, name: &str, record: &Value, reaches: &str) {
    let mut record = record.clone();
    record["reaches"] = json!([reaches]);
    keep(state, name, &record);
}

/// What a case's fake refuses, and what it says as it does.
type Refused = Option<(&'static str, &'static str)>;

/// How many gives failed at a look, and how many acts each of two
/// realms asked of the Mac by a case's end.
type Counted = (usize, usize, usize);

/// How many times `machine` was asked to keep a copy by its node.
fn acts_of(here: &Machine, machine: &str) -> usize {
    asked_with(here, &format!("mycelium stops keep -- {machine} ")).len()
}

/// A plan that joins `realms` and names no machine.
fn joining(realms: &[&str]) -> Plan {
    Plan {
        realms: realms.iter().map(|one| (*one).to_owned()).collect(),
        ..naming(&[])
    }
}

/// How many times the Mac was asked to keep a copy by its node in
/// `realm`.
fn acts_in(here: &Machine, realm: &str) -> usize {
    let act = format!("mycelium stops keep --realm {realm} -- mac ");
    asked_with(here, &act).len()
}

#[test]
fn a_machine_whose_run_did_an_act_is_asked_its_run_at_once_until_a_run_there_fails() {
    let state = scratch("node-takers");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    // The stop as it stands at each look, changed so each gives it again.
    let changed = |reaches: &str| changed(&state, NAME, &record, reaches);
    let acts_of_mac = |here: &Machine| acts_of(here, "mac");

    look(&mut carrier, &named, &state, 0, &mut here);
    assert_eq!(
        (
            here.batches.clone(),
            acts_of_mac(&here),
            runs_on(&here, "mac")
        ),
        (vec![2, 1], 1, 1),
        "not yet known to take a run, the Mac is asked the act beside the room, and \
         its run after"
    );

    changed("pr:owner/name#13");
    look(&mut carrier, &named, &state, 5_000, &mut here);
    assert_eq!(
        (
            here.batches[2..].to_vec(),
            acts_of_mac(&here),
            runs_on(&here, "mac")
        ),
        (vec![2], 1, 2),
        "its run having done the act, it is asked the run beside the room's act, with \
         no act of its own and nothing after"
    );

    here.refusing = Some("run --need machine=mac");
    changed("pr:owner/name#14");
    let failed = look(&mut carrier, &named, &state, 10_000, &mut here);
    assert_eq!(
        (
            failed[1].failed.as_deref(),
            here.batches[3..].to_vec(),
            acts_of_mac(&here)
        ),
        (Some("refused here"), vec![2], 1),
        "a run that fails there is told as it failed, still asked beside the room's act"
    );

    here.refusing = None;
    look(&mut carrier, &named, &state, 10_000 + AGAIN_MS, &mut here);
    assert_eq!(
        (
            here.batches[4..].to_vec(),
            acts_of_mac(&here),
            runs_on(&here, "mac")
        ),
        (vec![1, 1], 2, 4),
        "and it is known to take a run no longer: a minute on, its node is asked \
         first again"
    );

    fs::remove_file(state.join(format!("stops/{NAME}.json"))).expect("forgotten here");
    look(&mut carrier, &named, &state, 15_000 + AGAIN_MS, &mut here);
    assert_eq!(
        (
            here.batches[6..].to_vec(),
            acts_of_mac(&here),
            runs_on(&here, "mac")
        ),
        (vec![2], 2, 5),
        "known again by that run, it is asked the stop's end by a run too, beside \
         the room's act and with none of its own"
    );
    assert_eq!(
        (acts_of(&here, "room"), runs_on(&here, "room")),
        (4, 0),
        "and the room was asked its node at each give of the stop and at its end, \
         and no run at any: {:?}",
        here.asked
    );
}

#[test]
fn only_what_a_machine_says_of_itself_makes_it_known_to_take_a_run() {
    let older = "mycelium: too-old: this machine's node is from before the ask (exit status: 76)";
    // The machine named, what the fake refuses and how, and how many
    // acts two gives ask of it.
    let cases: [(&str, &str, Refused, usize); 3] = [
        ("node-takers-no-folder", "bare", None, 1),
        (
            "node-takers-older-way",
            "old",
            Some(("mycelium stops keep -- old ", older)),
            2,
        ),
        (
            "node-takers-older-here",
            "bare",
            Some(("mycelium stops ", OLDER_HERE)),
            2,
        ),
    ];
    for (folder, name, refused, acts) in cases {
        let state = scratch(folder);
        let record = heard("slack:C1:1.000000");
        keep(&state, NAME, &record);
        let named = naming(&[name]);
        let mut here = Machine {
            refusing: refused.map(|(asked, _)| asked),
            refusal: refused.map(|(_, said)| said),
            ..machine()
        };
        let mut carrier = Carrier::default();

        look(&mut carrier, &named, &state, 0, &mut here);
        changed(&state, NAME, &record, "pr:owner/name#13");
        look(&mut carrier, &named, &state, 5_000, &mut here);

        assert_eq!(
            (acts_of(&here, name), runs_on(&here, name)),
            (acts, 2),
            "a machine told no folder is asked its run at once the second time; one \
             the act never reached, something on the way or the client here being \
             from before it, has said nothing of itself, and its node is asked \
             again ({folder}): {:?}",
            here.asked
        );
    }
}

#[test]
fn a_run_that_couldnt_start_here_leaves_its_machine_known_to_take_a_run() {
    let state = scratch("node-takers-unstarted");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &naming(&[]), &state, 0, &mut here);

    here.refusing = Some("run --need machine=mac");
    here.refusal = Some(UNSTARTED);
    changed(&state, NAME, &record, "pr:owner/name#13");
    let unsent = look(&mut carrier, &naming(&[]), &state, 5_000, &mut here);
    here.refusing = None;
    look(
        &mut carrier,
        &naming(&[]),
        &state,
        5_000 + AGAIN_MS,
        &mut here,
    );

    assert_eq!(
        (
            unsent[0].failed.as_deref(),
            acts_of(&here, "mac"),
            runs_on(&here, "mac")
        ),
        (Some(UNSTARTED), 1, 3),
        "nothing was sent, so nothing was learnt of the machine: once the stop's \
         minute is out it is asked its run at once, and no act"
    );
}

#[test]
fn a_machine_is_known_in_the_realm_it_was_asked_in_and_forgotten_in_every_realm() {
    let state = scratch("node-takers-realms");
    let (first, second) = (heard("slack:C1:1.000000"), heard("slack:C2:2.000000"));
    let mut here = machine();
    let mut carrier = Carrier::default();

    keep(&state, NAME, &first);
    look(&mut carrier, &joining(&["work"]), &state, 0, &mut here);
    keep(&state, LATER, &second);
    look(
        &mut carrier,
        &joining(&["other", "work"]),
        &state,
        5_000,
        &mut here,
    );
    assert_eq!(
        (acts_in(&here, "work"), acts_in(&here, "other")),
        (1, 1),
        "known to take a run in one realm, a machine of that name reached in \
         another is asked its node first: {:?}",
        here.asked
    );

    here.refusing = Some("--need machine=mac");
    changed(&state, LATER, &second, "pr:owner/name#13");
    look(
        &mut carrier,
        &joining(&["other", "work"]),
        &state,
        10_000,
        &mut here,
    );
    here.refusing = None;
    changed(&state, NAME, &first, "pr:owner/name#14");
    let later = 10_000 + AGAIN_MS;
    look(
        &mut carrier,
        &joining(&["other", "work"]),
        &state,
        later,
        &mut here,
    );
    assert_eq!(
        (acts_in(&here, "work"), acts_in(&here, "other")),
        (2, 2),
        "a run that failed there in one realm has its node asked first again in \
         each, the realm it was first known in too: {:?}",
        here.asked
    );
}

#[test]
fn only_a_run_that_fails_there_forgets_a_machine_whichever_realm_it_failed_in() {
    let unreached = "mycelium: unreached: no link reaches mac now (exit status: 69)";
    // What fails, given the Mac in another realm than it is known
    // in, and how, with how many gives failed at that look and how
    // many acts each realm asks of the Mac by the end, the one it
    // is known in first. Both stops are given in the other realm,
    // the first having been given in the one alone: a give that
    // fails there holds the second back with it, but for a run that
    // couldn't start here, which holds back its own stop alone.
    let cases: [(&str, &str, Option<&'static str>, Counted); 3] = [
        (
            "node-takers-act-elsewhere",
            "mycelium stops keep --realm other -- mac ",
            Some(unreached),
            (1, 1, 2),
        ),
        (
            "node-takers-run-elsewhere",
            "mycelium run --realm other --need machine=mac",
            None,
            (1, 2, 2),
        ),
        (
            "node-takers-unsent-elsewhere",
            "mycelium run --realm other --need machine=mac",
            Some(UNSTARTED),
            (2, 1, 3),
        ),
    ];
    for (folder, refusing, refusal, counted) in cases {
        let state = scratch(folder);
        let (first, second) = (heard("slack:C1:1.000000"), heard("slack:C2:2.000000"));
        let mut here = machine();
        let mut carrier = Carrier::default();
        keep(&state, NAME, &first);
        look(&mut carrier, &joining(&["work"]), &state, 0, &mut here);

        keep(&state, LATER, &second);
        here.refusing = Some(refusing);
        here.refusal = refusal;
        let both = joining(&["other", "work"]);
        let failed = look(&mut carrier, &both, &state, 5_000, &mut here);
        here.refusing = None;
        changed(&state, NAME, &first, "pr:owner/name#13");
        look(&mut carrier, &both, &state, 5_000 + AGAIN_MS, &mut here);

        assert_eq!(
            (
                failed.iter().filter(|one| one.failed.is_some()).count(),
                acts_in(&here, "work"),
                acts_in(&here, "other")
            ),
            counted,
            "an act that fails in another realm says nothing of the machine's runs, \
             so it is asked its run at once where it is known, as after a run \
             that couldn't start here; a run that fails there, asked after its \
             act, has its node asked first again in each. Counted are the gives \
             that failed at that look, two where a run couldn't start here, which \
             holds back its own stop alone, then the acts asked in the realm the \
             machine is known in and in the other ({folder}): {:?}",
            here.asked
        );
    }
}

#[test]
fn a_run_that_never_ran_there_forgets_its_machine_as_any_that_failed() {
    let state = scratch("node-takers-asleep");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &naming(&[]), &state, 0, &mut here);

    here.unreached = Some("run --need machine=mac");
    changed(&state, NAME, &record, "pr:owner/name#13");
    let asleep = look(&mut carrier, &naming(&[]), &state, 5_000, &mut here);
    here.unreached = None;
    changed(&state, NAME, &record, "pr:owner/name#14");
    look(
        &mut carrier,
        &naming(&[]),
        &state,
        5_000 + AGAIN_MS,
        &mut here,
    );

    assert_eq!(
        (
            asleep[0].failed.as_deref(),
            acts_of(&here, "mac"),
            runs_on(&here, "mac")
        ),
        (Some(NEVER_RAN), 2, 3),
        "as a laptop asleep: its run asked at once never ran there, and once it \
         is back its node is asked first again, then its run"
    );
}

#[test]
fn a_run_that_couldnt_start_here_after_an_act_makes_no_machine_known_to_take_a_run() {
    let state = scratch("node-takers-unstarted-first");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let mut here = Machine {
        refusing: Some("run --need machine=mac"),
        refusal: Some(UNSTARTED),
        ..machine()
    };
    let mut carrier = Carrier::default();
    look(&mut carrier, &naming(&[]), &state, 0, &mut here);
    here.refusing = None;
    look(&mut carrier, &naming(&[]), &state, AGAIN_MS, &mut here);

    assert_eq!(
        (acts_of(&here, "mac"), runs_on(&here, "mac")),
        (2, 2),
        "no run did the act, so the machine is not known to take one: its node \
         is asked first again: {:?}",
        here.asked
    );
}

#[test]
fn a_machines_failed_run_forgets_no_other_machine() {
    let state = scratch("node-takers-others");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["bare"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);

    here.refusing = Some("run --need machine=bare");
    changed(&state, NAME, &record, "pr:owner/name#13");
    look(&mut carrier, &named, &state, 5_000, &mut here);
    here.refusing = None;
    changed(&state, NAME, &record, "pr:owner/name#14");
    look(&mut carrier, &named, &state, 5_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (
            acts_of(&here, "bare"),
            acts_of(&here, "mac"),
            runs_on(&here, "mac")
        ),
        (2, 1, 3),
        "the one whose run failed is asked its node first again, and the Mac, \
         known beside it, its run at once each time: {:?}",
        here.asked
    );
}

#[test]
fn a_machine_whose_run_fails_after_its_node_left_it_the_act_is_asked_its_node_first_again() {
    let state = scratch("node-takers-never");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["bare"]);
    let mut here = Machine {
        refusing: Some("run --need machine=bare"),
        ..machine()
    };
    let mut carrier = Carrier::default();
    let said = "refused here\nits node, asked first, said mycelium: no-folder: bare's node \
                keeps no stops folder (exit status: 78)";

    let mut told = Vec::new();
    for at in [0, AGAIN_MS] {
        let gives = look(&mut carrier, &named, &state, at, &mut here);
        told.push(gives[0].failed.clone());
    }

    assert_eq!(
        told,
        [Some(said.to_owned()), Some(said.to_owned())],
        "each time with what its node said: a run that failed makes no machine one \
         known to take the run, which is asked no act"
    );
    assert_eq!(
        asked_with(&here, "mycelium stops keep -- bare ").len(),
        2,
        "its node is asked first at each give: {:?}",
        here.asked
    );
}
