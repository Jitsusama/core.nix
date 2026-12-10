//! A machine whose run did an act its node left to it is known to take
//! the run: asked it at once from then on, beside its lot's acts, until
//! a run there fails. One whose run failed is never known so.

use pineapple::pause::carry::{AGAIN_MS, Carrier};
use serde_json::json;

use super::super::carry::{heard, keep};
use super::super::{Machine, asked_with, machine, scratch};
use super::{NAME, look, naming, runs_on};

#[test]
fn a_machine_whose_run_did_an_act_is_asked_its_run_at_once_until_a_run_there_fails() {
    let state = scratch("node-takers");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    // The stop as it stands at each look, changed so each gives it again.
    let changed = |reaches: &str| {
        let mut record = record.clone();
        record["reaches"] = json!([reaches]);
        keep(&state, NAME, &record);
    };
    let acts_of_mac = |here: &Machine| asked_with(here, "mycelium stops keep -- mac ").len();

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
