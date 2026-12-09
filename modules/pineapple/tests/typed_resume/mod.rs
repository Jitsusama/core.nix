//! What a resume Joel typed says on its one line, run as the command
//! out of pi's reach: what it read of the stops and marks beside the
//! one it resumed, and of the pauses left where no plan could be read.
//!
//! Run from an agent's shell each case checks only that the resume is
//! refused and the stop left standing, and says so.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::{agents_run_this, pineapple, record, scratch};

#[test]
fn it_resumes_what_a_scope_names_out_of_pis_reach() {
    let state = scratch("resumed");
    let missed = pineapple(&state, &["resume", "pr:example/other#1"], false);
    let Some(out) = typed_resume_says(&state, "the scoped resume") else {
        return;
    };
    assert!(
        !missed.status.success(),
        "a scope naming nothing resumes nothing: {missed:?}"
    );
    assert_eq!(
        record(&state)["resumed"]["by"],
        "joel",
        "marked, not removed"
    );
    assert_eq!(
        out, "resumed slack:C1:1.0; agents carry on within a minute\n",
        "one line, saying every agent carries on where no stop is left standing"
    );
    let left = pineapple(&state, &["stops"], false);
    assert!(
        String::from_utf8_lossy(&left.stdout).contains("no stop stands"),
        "nothing stands after: {left:?}"
    );
}

/// What a resume of pr:example/shop#12 says under `state`, typed out of
/// pi's reach; none where this case runs within it, which is checked to
/// refuse and leave the stop standing.
fn typed_resume_says(state: &Path, case: &str) -> Option<String> {
    let under_pi = agents_run_this(case);
    let said = pineapple(state, &["resume", "pr:example/shop#12"], false);
    if under_pi {
        // An agent running this case is under pi, or where only agents
        // and services run, whatever it clears.
        assert_eq!(said.status.code(), Some(77), "refused under pi: {said:?}");
        assert_eq!(
            record(state)["resumed"],
            Value::Null,
            "the stop still stands"
        );
        return None;
    }
    assert!(said.status.success(), "resumes: {said:?}");
    Some(String::from_utf8_lossy(&said.stdout).into_owned())
}

#[test]
fn a_typed_resume_counts_the_narrower_stops_left_standing_in_its_close() {
    let state = scratch("resumed-beside");
    fs::write(
        state.join("pineapple/stops/slack-C2-2.0.json"),
        json!({
            "id": "slack:C2:2.0",
            "shadow": false,
            "said_by": "U0OTHER001",
            "where": "https://example.slack.com/archives/C2/p2",
            "reaches": ["pr:example/shop#13"],
            "resumed": null,
        })
        .to_string(),
    )
    .expect("a second stop is written");
    let Some(out) = typed_resume_says(&state, "the resume beside a narrower stop") else {
        return;
    };
    assert_eq!(
        out,
        "resumed slack:C1:1.0; 1 other stop still stands, so what it names stays stopped; \
         any other agents carry on within a minute\n",
        "the command reads what stands beside what it resumed, and says so"
    );
}

#[test]
fn a_typed_resume_under_a_stop_on_everything_says_agents_stay_stopped() {
    let state = scratch("resumed-under-everything");
    fs::write(
        state.join("pineapple/stops/slack-C2-2.0.json"),
        json!({
            "id": "slack:C2:2.0",
            "shadow": false,
            "said_by": "U0OTHER001",
            "where": "https://example.slack.com/archives/C2/p2",
            "reaches": ["everything"],
            "resumed": null,
        })
        .to_string(),
    )
    .expect("a stop on everything is written");
    let Some(out) = typed_resume_says(&state, "the resume under a stop on everything") else {
        return;
    };
    assert_eq!(
        out,
        "resumed slack:C1:1.0; slack:C2:2.0 still stands, so agents stay stopped at least \
         until it is resumed too\n",
        "the command hands the line the stop on everything it read standing after the \
         resume, so no agent is said to carry on under it"
    );
}

#[test]
fn a_typed_resume_names_what_it_couldnt_read_beside_what_it_resumed() {
    let state = scratch("resumed-beside-unread");
    let unread = state.join("pineapple/stops/folder.json");
    fs::create_dir_all(&unread).expect("a folder in a record's place");
    let Some(out) = typed_resume_says(&state, "the resume beside a record unread") else {
        return;
    };
    assert_eq!(
        out,
        format!(
            "resumed slack:C1:1.0; a stop that couldn't be read here may stand still ({}: \
             Is a directory (os error 21)), so agents may stay stopped\n",
            unread.display()
        ),
        "the command hands the line what went unread, by its path"
    );
}

#[test]
fn a_typed_resume_names_the_stops_whose_refused_starts_it_doesnt_let_go() {
    let state = scratch("resumed-refused-here");
    for mark in ["slack-C1-1.0.stopped", "slack-C1-1.0.stopped-work"] {
        fs::write(state.join("pineapple/stops").join(mark), "").expect("a mark is written");
    }
    let Some(out) = typed_resume_says(&state, "the resume of a stop given this machine") else {
        return;
    };
    assert_eq!(
        out,
        "resumed slack:C1:1.0; agents' starts refused here by slack:C1:1.0 and \
         slack:C1:1.0 (in work) aren't let go by this resume, only by one where the stop \
         was said or by mycelium starts resume, with --realm for a realm named; other \
         agents carry on within a minute\n",
        "the command reads the marks beside the record in the stops' folder it resumed in"
    );
}

#[test]
fn a_typed_resume_of_a_live_stop_says_agents_carry_on() {
    let state = scratch("resumed-live");
    let mut live = record(&state);
    live["shadow"] = json!(false);
    fs::write(
        state.join("pineapple/stops/slack-C1-1.0.json"),
        live.to_string(),
    )
    .expect("the stop is made live");
    let Some(out) = typed_resume_says(&state, "the resume of a live stop") else {
        return;
    };
    assert_eq!(
        out, "resumed slack:C1:1.0; agents carry on within a minute\n",
        "a live stop, once resumed, isn't counted among those that stand beside"
    );
}

#[test]
fn a_typed_resume_with_no_plan_says_why_what_is_left_is_the_daemons() {
    let state = scratch("resumed-unplanned");
    paused(&state);
    let Some(out) = typed_resume_says(&state, "the resume with no plan read") else {
        return;
    };
    assert_eq!(
        out,
        format!(
            "resumed slack:C1:1.0; still work-1.scope frozen, left to the daemon where \
             it read a plan, as none could be read here ({}: No such file or directory \
             (os error 2)); other agents carry on within a minute\n",
            state.join("no-plan.json").display()
        ),
        "the command hands the line why it read no plan, and what a pause resumed \
         elsewhere still holds"
    );
}

/// Leaves under `state` what a stop on everything paused here and no
/// one undid: a unit frozen.
fn paused(state: &Path) {
    fs::create_dir_all(state.join("pineapple/paused")).expect("a folder of pauses");
    fs::write(
        state.join("pineapple/paused/stop-all-1.json"),
        json!({"id": "stop-all-1", "undone": null, "froze": ["work-1.scope"]}).to_string(),
    )
    .expect("a pause is written");
}

#[test]
fn a_typed_resume_with_no_plan_leaves_joels_stop_on_everything_standing() {
    let state = scratch("resumed-unplanned-everything");
    let stop = state.join("pineapple/stops/stop-all-1.json");
    fs::write(
        &stop,
        json!({"id": "stop-all-1", "shadow": false, "said_by": "joel", "where": "here",
            "reaches": ["everything"], "resumed": null})
        .to_string(),
    )
    .expect("Joel's stop on everything is written");
    paused(&state);
    let case = "the resume under Joel's stop on everything with no plan";
    let under_pi = agents_run_this(case);
    let said = pineapple(&state, &["resume", "all"], false);
    let kept: Value =
        serde_json::from_str(&fs::read_to_string(&stop).expect("kept")).expect("json");
    assert_eq!(
        (
            said.status.success(),
            &kept["resumed"],
            &record(&state)["resumed"]
        ),
        (false, &Value::Null, &Value::Null),
        "no stop is marked resumed where what Joel's own paused can't be undone: {said:?}"
    );
    let why = String::from_utf8_lossy(&said.stderr);
    assert!(
        if under_pi {
            said.status.code() == Some(77)
        } else {
            said.status.code() == Some(78)
                && why.contains("this machine has no pause plan")
                && why.contains("no-plan.json")
        },
        "out of pi's reach it is the missing plan that refuses it, named with its \
         file; under pi it is refused as any resume is: {said:?}"
    );
}
