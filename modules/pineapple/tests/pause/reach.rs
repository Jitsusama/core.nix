//! What a stop says of another machine that refuses it, that mycelium
//! never reached or whose link dropped part way, and which of them its
//! resume goes on trying; and of mycelium refusing it here in words while
//! it ends well, or answering a stop or a resume of agents' starts
//! without saying they stand as asked.

use std::fs;
use std::path::PathBuf;

use pineapple::pause::{self, Plan, Took};
use serde_json::Value;

use super::realms::{MIDDLE_OPEN, READ, Read};
use super::{
    DROPPED, FORKS, Machine, NEVER_RAN, asked_with, json, machine, plan, resumed, scratch, tend,
};

/// Stops `stop-all-1` with the Mac answering as `mac` sets up, resumes
/// it with the Mac answering the same, and answers what the stop and the
/// resume each said, with the fake machine and its state folder.
fn stopped_and_resumed(
    name: &str,
    mac: impl Fn(&mut Machine),
) -> (PathBuf, Machine, String, String) {
    stopped_then(name, &mac, |_| {})
}

/// As [`stopped_and_resumed`], with the Mac's answers changed as `then`
/// says before its resume.
fn stopped_then(
    name: &str,
    mac: impl Fn(&mut Machine),
    then: impl Fn(&mut Machine),
) -> (PathBuf, Machine, String, String) {
    let state = scratch(name);
    let mut here = machine();
    mac(&mut here);
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let sessions = pause::sessions(&plan(), &pause::recorded(&took), &mut here);
    let stopping = pause::said("stopping", &took, sessions);
    resumed(&state, 2);
    here.asked.clear();
    then(&mut here);
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let resuming = pause::said("resuming", &took, None);
    (state, here, stopping, resuming)
}

#[test]
fn a_machine_that_refuses_is_named_with_why_and_resumed_until_it_can_be() {
    let (state, here, stopping, resuming) = stopped_and_resumed("refused", |mac| {
        mac.refusing = Some("machine=mac");
    });
    assert_eq!(
        stopping,
        "stopping 2 sessions on here; mac couldn't stop there: refused here, \
         so its agents may run on",
        "Joel is told which machine refused and why, and only its sessions are left out"
    );
    assert_eq!(
        resuming,
        "resuming every session on here; mac couldn't resume there: refused here, \
         tried again each minute",
        "a refusal may have come after the stop ran there, so its resume is kept: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_the_stop_never_ran_on_is_resumed_once_and_let_go() {
    let (state, mut here, stopping, resuming) = stopped_and_resumed("never-ran", |mac| {
        mac.unreached = Some("machine=mac");
    });
    assert_eq!(
        stopping,
        format!(
            "stopping 2 sessions on here; mac couldn't stop there: {NEVER_RAN}, \
             so its agents run on"
        ),
        "Joel is told the stop never reached the Mac"
    );
    assert_eq!(
        (resuming.as_str(), asked_with(&here, "machine=mac").len()),
        ("resuming every session on here", 1),
        "its resume is tried once, and says nothing of the Mac when that never runs either"
    );
    here.asked.clear();
    tend(&state, 2 + 60_000, &mut here);
    assert!(
        asked_with(&here, "machine=mac").is_empty() && pause::left(&state).is_empty(),
        "nor is it tried again each minute: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_whose_link_drops_once_the_stop_began_is_resumed_until_it_can_be() {
    let (state, _, stopping, resuming) = stopped_then(
        "dropped",
        |mac| mac.dropped = Some("machine=mac"),
        |mac| {
            mac.dropped = None;
            mac.unreached = Some("machine=mac");
        },
    );
    assert_eq!(
        stopping,
        format!(
            "stopping 2 sessions on here; mac couldn't stop there: {DROPPED}, \
             so its agents may run on"
        ),
        "the stop may have taken there, though mycelium ended as for one never run"
    );
    assert_eq!(
        resuming,
        format!(
            "resuming every session on here; mac couldn't resume there: {NEVER_RAN}, \
             tried again each minute"
        ),
        "so its resume is never given up on, even where mycelium can't run it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn each_machine_is_kept_as_asked_before_it_is_asked() {
    let state = scratch("asked-first");
    let mut here = Machine {
        peek: Some(state.join("paused/stop-all-1.json")),
        ..machine()
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let peeked: Value =
        serde_json::from_str(here.peeked.as_deref().unwrap_or_default()).unwrap_or_default();
    assert_eq!(
        peeked["machines"][0]["asked"],
        Value::Bool(true),
        "a stop cut off as it asks the Mac still resumes it: {peeked}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_that_cannot_note_whom_it_reached_still_stops_and_resumes_each() {
    let state = scratch("unnoted");
    let mut here = Machine {
        unreached: Some("machine=mac"),
        block: Some(state.join("paused/stop-all-1.new")),
        ..machine()
    };
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here)
        .expect("a stop that froze everything isn't failed by its last note");
    assert!(
        took[0]
            .failed
            .iter()
            .any(|why| why.starts_with("couldn't note which machines it reached")),
        "Joel is told the note failed: {:?}",
        took[0].failed
    );
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        paused["machines"][0]["asked"],
        Value::Bool(true),
        "the note from before the asks stands, so the Mac is resumed until it can be: {paused}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_in_two_realms_says_which_its_stop_never_reached() {
    let took = |machine: &str, realm: Option<&str>, failed: Vec<String>| Took {
        machine: machine.to_owned(),
        recorded: failed.is_empty(),
        reached: failed.is_empty(),
        failed,
        realm: realm.map(str::to_owned),
    };
    let both = [
        took("here", None, vec![]),
        took("mac", Some("work"), vec![]),
        took(
            "mac",
            Some("personal"),
            vec![format!("couldn't stop there: {NEVER_RAN}")],
        ),
    ];
    assert_eq!(
        pause::said("stopping", &both, Some(2)),
        format!(
            "stopping 2 sessions on here and mac; mac in personal couldn't stop there: \
             {NEVER_RAN}, so its agents run on"
        ),
        "Joel is told which of the Mac's realms runs on, not that the whole Mac does"
    );
}

#[test]
fn what_a_far_machine_says_or_calls_itself_reaches_joels_line_plain() {
    let (_, _, stopping, resuming) = stopped_and_resumed("forged", |mac| {
        mac.refusing = Some("machine=mac");
        mac.refusal = Some("refused\r\u{1b}[2K\u{202e}there\n<3>forged");
    });
    assert_eq!(
        (stopping.as_str(), resuming.as_str()),
        (
            "stopping 2 sessions on here; mac couldn't stop there: refused there, so its \
             agents may run on",
            "resuming every session on here; mac couldn't resume there: refused there, \
             tried again each minute"
        ),
        "why a machine refused is one plain line, without the sequence that would wipe \
         it from a terminal, and nothing after its first"
    );

    let took = [
        Took {
            machine: "mac\n<3>forged".to_owned(),
            recorded: true,
            reached: true,
            failed: vec![],
            realm: None,
        },
        Took {
            machine: "far\u{2066}".to_owned(),
            recorded: false,
            reached: false,
            failed: vec!["couldn't stop there: nowhere".to_owned()],
            realm: Some("work\u{1b}[2K".to_owned()),
        },
    ];
    assert_eq!(
        pause::said("stopping", &took, Some(1)),
        "stopping 1 session on mac <3>forged; far in work [2K couldn't stop there: \
         nowhere, so its agents run on",
        "nor can a machine's name or realm break the line or turn it around"
    );

    let long = "\u{e9}".repeat(pause::SAID_MOST);
    let many: Vec<Took> = (0..40)
        .map(|machine| Took {
            machine: format!("{machine}{long}"),
            recorded: false,
            reached: false,
            failed: vec![format!("couldn't stop there: {long}")],
            realm: None,
        })
        .collect();
    let line = pause::said("stopping", &many, None);
    assert!(
        line.chars().count() <= pause::LINE_MOST + 5 && line.ends_with("so its agents run on"),
        "forty machines with long names keep the line under journald's bound, and its \
         end: {} characters",
        line.chars().count()
    );
}

/// Stops `stop-all-1` with the Mac taking it, resumes it, and answers the
/// Mac's resume as `answer` sets the Mac up to, with what the stop kept
/// of the Mac as `kept` says.
fn resumed_answering(
    name: &str,
    kept: impl Fn(&mut Value),
    answer: impl Fn(&mut Machine),
) -> (PathBuf, Machine, String) {
    let state = scratch(name);
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let path = state.join("paused/stop-all-1.json");
    let mut paused = json(&path);
    kept(&mut paused["machines"][0]);
    fs::write(&path, paused.to_string()).expect("rewritten");
    resumed(&state, 2);
    answer(&mut here);
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let said = pause::said("resuming", &took, None);
    (state, here, said)
}

/// Clears what a stop kept saying it asked the machine, as stops before
/// it was kept did.
fn kept_before(mac: &mut Value) {
    mac.as_object_mut().expect("a machine kept").remove("asked");
}

#[test]
fn a_machine_that_took_the_stop_is_resumed_until_it_can_be() {
    let (state, mut here, said) =
        resumed_answering("took-it", |_| {}, |mac| mac.unreached = Some("machine=mac"));
    assert_eq!(
        said,
        format!(
            "resuming every session on here; mac couldn't resume there: {NEVER_RAN}, \
             tried again each minute"
        ),
        "a machine whose agents the stop holds is never given up on"
    );
    here.asked.clear();
    here.unreached = None;
    tend(&state, 2 + 60_000, &mut here);
    assert_eq!(
        asked_with(&here, "machine=mac").len(),
        1,
        "its resume is asked again after a minute: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_kept_before_stops_said_they_asked_is_let_go_once_it_never_ran() {
    let (state, mut here, said) = resumed_answering("kept-before", kept_before, |mac| {
        mac.unreached = Some("machine=mac");
    });
    assert_eq!(
        said, "resuming every session on here",
        "a machine kept by an older stop, whose resume mycelium never ran, isn't named"
    );
    here.asked.clear();
    tend(&state, 2 + 60_000, &mut here);
    assert!(
        asked_with(&here, "machine=mac").is_empty() && pause::left(&state).is_empty(),
        "nor tried again each minute: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_a_stop_kept_twice_is_one_machine_asked_where_either_naming_was() {
    let mac = |asked: bool| serde_json::json!({"machine": "mac", "realm": null, "asked": asked});
    for (name, asked, held) in [
        ("twice-first", [true, false], true),
        ("twice-last", [false, true], true),
        ("twice-both", [true, true], true),
        ("twice-neither", [false, false], false),
    ] {
        let state = scratch(name);
        let mut here = machine();
        pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        // As a pineapple that told no two namings apart kept it.
        let path = state.join("paused/stop-all-1.json");
        let mut paused = json(&path);
        paused["machines"] = asked.iter().map(|asked| mac(*asked)).collect();
        fs::write(&path, paused.to_string()).expect("rewritten");
        resumed(&state, 2);
        let mut before = pause::left(&state);
        before.retain(|one| one.contains("mac"));
        here.asked.clear();
        here.unreached = Some("machine=mac");
        pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
        let after = json(&path);
        let kept = held.then(|| after["machines"].clone());
        assert_eq!(
            (
                before,
                asked_with(&here, "machine=mac").len(),
                kept,
                after["undone"].is_null()
            ),
            (
                vec!["mac not yet resumed".to_owned()],
                1,
                held.then(|| serde_json::json!([mac(true)])),
                held
            ),
            "a machine a stop kept twice is said once as not yet resumed and its \
             resume asked once; where mycelium never ran it there, it is kept, once and \
             as asked, if either naming says the stop asked it, whichever came first, \
             and let go with the pause undone if neither does: {name} {after}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_machine_kept_before_stops_said_they_asked_is_kept_while_its_resume_may_have_run() {
    let (state, mut here, said) = resumed_answering("kept-before-refused", kept_before, |mac| {
        mac.refusing = Some("machine=mac");
    });
    assert_eq!(
        said,
        "resuming every session on here; mac couldn't resume there: refused here, \
         tried again each minute",
        "a resume that ran and failed there leaves the Mac to try again"
    );
    here.asked.clear();
    here.refusing = None;
    tend(&state, 2 + 60_000, &mut here);
    assert_eq!(
        asked_with(&here, "machine=mac").len(),
        1,
        "and it is tried after a minute: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

/// A plan joining `realms` and naming no other machine.
pub(super) fn joining(realms: &[&str]) -> Plan {
    Plan {
        machines: vec![],
        realms: realms.iter().map(|realm| (*realm).to_owned()).collect(),
        ..plan()
    }
}

#[test]
fn a_realm_whose_mycelium_answers_without_sessions_is_told_as_unlisted() {
    let state = scratch("realm-refuses");
    let mut here = machine();
    let realms = joining(&["work", "refuses", "bare"]);
    let took = pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let sessions = pause::sessions(&realms, &pause::recorded(&took), &mut here);
    let line = pause::said("stopping", &took, sessions);
    let refused = "couldn't list the sessions in refuses: who asks couldn't be told: gone";
    let bare = "couldn't list the sessions in bare: mycelium answered without a list of sessions";
    assert!(
        line.starts_with("stopping every session on ")
            && line.contains(refused)
            && line.contains(bare),
        "a refusal mycelium prints, ending 0, and an answer with no list are each a realm \
         that couldn't be listed, never one running nothing: {line}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_refusal_of_agents_starts_that_ends_well_is_still_told() {
    let state = scratch("starts-refused");
    let mut here = machine();
    let realms = joining(&["work", "refuses", "odd", "mute"]);
    let took = pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let line = pause::said("stopping", &took, None);
    for told in [
        "couldn't refuse agents' starts in refuses: \
         the starts' stop couldn't be changed: read-only",
        r#"couldn't refuse agents' starts in odd: {"why":"odd"}"#,
        "couldn't refuse agents' starts in mute: mycelium answered nothing",
    ] {
        assert!(
            line.contains(told),
            "a refusal mycelium prints, in words or not, and an answer saying nothing are \
             told, not read as starts refused: {line}"
        );
    }
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        paused["starts"],
        serde_json::json!(["work", "mute"]),
        "a realm whose node said it refused nothing has nothing to let go, while one \
         whose answer said nothing may have been refused"
    );
    resumed(&state, 2);
    pause::settle(&realms, &state, "here", 2, &mut here).expect("settles");
    assert!(
        pause::left(&state).is_empty(),
        "so its resume, the node refusing it too, still ends"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_mycelium_refuses_in_words_is_tried_again_alone() {
    let state = scratch("starts-stuck");
    let mut here = machine();
    let realms = joining(&["work", "stuck"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    let took = pause::settle(&realms, &state, "here", 2, &mut here).expect("settles");
    let line = pause::said("resuming", &took, None);
    assert!(
        line.contains(
            "couldn't let agents start in stuck: the starts' stop couldn't be changed: \
             read-only, tried again each minute"
        ),
        "a resume mycelium refuses, though it ends 0, is told: {line}"
    );
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert!(
        paused["starts"] == serde_json::json!(["stuck"])
            && paused["undone"].is_null()
            && paused["retry_at"].as_u64() == Some(2 + 60_000),
        "and left to be tried again, the realm let go kept out of it: {paused}"
    );
    assert_eq!(
        pause::left(&state),
        vec!["agents' starts refused".to_owned()],
        "so Joel is told what is left"
    );
    here.asked.clear();
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let again = pause::tend(&realms, &state, "here", 2 + 60_000, &mut here).expect("tends");
    assert_eq!(
        asked_with(&here, "mycelium starts"),
        vec!["mycelium starts resume --realm stuck".to_owned()],
        "a minute on, only the refused realm is asked again: {:?}",
        here.asked
    );
    assert_eq!(
        again
            .took
            .iter()
            .map(|(stop, took)| (stop.as_str(), took.len()))
            .collect::<Vec<_>>(),
        [("stop-all-1", 1)],
        "and the tend names the stop whose resume it tried, so each stop's is told apart"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_of_starts_mycelium_doesnt_say_took_is_told_and_kept_to_be_let_go() {
    let state = scratch("starts-unsaid");
    let mut here = machine();
    let realms = joining(&["work", "open", "done"]);
    let took = pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let line = pause::said("stopping", &took, None);
    for told in [
        "couldn't refuse agents' starts in open: mycelium says agents may still start",
        "couldn't refuse agents' starts in done: mycelium answered without how they \
         stand: {\"Ok\":\"Done\"}",
    ] {
        assert!(
            line.contains(told),
            "a stop mycelium takes, and answers without saying the starts stand refused, \
             isn't read as done: {line}"
        );
    }
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        paused["starts"],
        serde_json::json!(["work", "open", "done"]),
        "the node took each, so a hold that lands all the same is kept to be let go"
    );
    resumed(&state, 2);
    let took = pause::settle(&realms, &state, "here", 2, &mut here).expect("settles");
    let line = pause::said("resuming", &took, None);
    assert!(
        line.contains(
            "couldn't let agents start in done: mycelium answered without how they stand: \
             {\"Ok\":\"Done\"}, tried again each minute"
        ) && !line.contains("in open"),
        "a resume answered without how they stand isn't read as done either, while the \
         realm that says agents may start ends at once: {line}"
    );
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert!(
        paused["starts"] == serde_json::json!(["done"])
            && paused["retry_at"].as_u64() == Some(2 + 60_000),
        "and it is left to be tried again, alone: {paused}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_that_leaves_starts_refused_is_tried_again() {
    let state = scratch("starts-held");
    let mut here = machine();
    let realms = joining(&["work", "held"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    let took = pause::settle(&realms, &state, "here", 2, &mut here).expect("settles");
    let line = pause::said("resuming", &took, None);
    assert!(
        line.contains(
            "couldn't let agents start in held: mycelium says they are still refused, \
             tried again each minute"
        ),
        "a resume mycelium takes and answers with the starts still refused is told: {line}"
    );
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        (&paused["starts"], paused["undone"].is_null()),
        (&serde_json::json!(["held"]), true),
        "and left to be tried again: {paused}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_refusal_that_follows_a_hold_that_landed_keeps_its_realm_to_be_let_go() {
    let state = scratch("starts-landed");
    let mut here = machine();
    let realms = joining(&["lands", "refuses"]);
    let took = pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let line = pause::said("stopping", &took, None);
    assert!(
        !line.contains("in lands")
            && line.contains("couldn't refuse agents' starts in refuses: the starts' stop"),
        "starts that stand refused after a refusal are a stop that took, untold here as \
         there, while a hold that never landed is told: {line}"
    );
    assert_eq!(
        (
            asked_with(&here, "starts list --realm lands").len(),
            asked_with(&here, "starts list --realm refuses").len()
        ),
        (2, 2),
        "the list is asked once more of a realm that refused: {:?}",
        here.asked
    );
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        paused["starts"],
        serde_json::json!(["lands"]),
        "a hold the list says landed is kept, where one it doesn't is forgotten: {paused}"
    );
    resumed(&state, 2);
    pause::settle(&realms, &state, "here", 2, &mut here).expect("settles");
    assert!(
        here.held.is_empty() && pause::left(&state).is_empty(),
        "so its resume lets it go, and ends"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_refusal_is_told_by_its_start_alone() {
    let state = scratch("starts-wordy");
    let mut here = machine();
    let realms = joining(&["wordy"]);
    let took = pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let line = pause::said("stopping", &took, None);
    let start = "this asks from app-pi-0123456789abcdef0123456789abcdef0.scope, an agent's, so it";
    assert_eq!(start.chars().count(), 80, "the first 80 characters of why");
    for told in [
        format!("couldn't list the sessions in wordy: {start} ..., so"),
        format!("couldn't refuse agents' starts in wordy: {start} ..."),
    ] {
        assert!(
            line.contains(&told) && !line.contains("can't stop"),
            "a refusal's words are cut as any answer told is, to a start that says its \
             cause, marked as cut: {line}"
        );
    }
    let _ = fs::remove_dir_all(&state);
}

/// Stops `stop-all-1` in the realm `reads`, whose mycelium answers each
/// act on its starts as `says` has it, and answers the realms kept to be
/// let go, what the stop said failed and each list or stop it asked.
fn stopped_reading(name: &str, says: &[(&'static str, &[&str])]) -> (Value, Vec<String>, usize) {
    let state = scratch(name);
    let mut here = machine();
    for (act, answers) in says {
        let answers = answers.iter().map(|one| (*one).to_owned()).collect();
        here.says.insert(*act, answers);
    }
    let realms = joining(&["reads"]);
    let took = pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let kept = json(&state.join("paused/stop-all-1.json"))["starts"].clone();
    let _ = fs::remove_dir_all(&state);
    let asked = asked_with(&here, "mycelium starts").len();
    (kept, took[0].failed.clone(), asked)
}

#[test]
fn each_answer_to_a_stop_of_starts_is_read_here_as_the_table_says() {
    for (name, answer, here, _) in READ {
        let (kept, failed, _) = stopped_reading(&format!("reads-{name}"), &[("stop", &[answer])]);
        let read = match (kept == serde_json::json!(["reads"]), failed.is_empty()) {
            (true, true) => Some(Read::Stand),
            (true, false) => Some(Read::Untold),
            (false, false) => Some(Read::Refused),
            (false, true) => None,
        };
        assert_eq!(
            read,
            Some(*here),
            "a stop of starts answered {answer:?} kept {kept} and said {failed:?}"
        );
        let (kept, _, asked) = stopped_reading(&format!("lists-{name}"), &[("list", &[answer])]);
        let refused = kept == serde_json::json!([]) && asked == 1;
        assert_eq!(
            refused,
            *here == Read::Stand,
            "a list of starts answered {answer:?} is read as already refused only where it \
             says so: kept {kept} after {asked} asks"
        );
    }
}

#[test]
fn an_answer_is_told_on_one_line_and_marked_where_it_was_cut() {
    let odd = format!(r#"{{"Err":{{"why":"{}"}}}}"#, "x".repeat(100));
    let fits = format!(r#"{{"Err":"{}"}}"#, "y".repeat(80));
    let what = "couldn't refuse agents' starts in reads";
    for (name, answer, told) in [
        ("blank", " \n", "mycelium answered nothing".to_owned()),
        (
            "pretty",
            "{\n\t\"Ok\": \"Done\"\r\n}",
            "mycelium answered without how they stand: { \"Ok\": \"Done\" }".to_owned(),
        ),
        (
            "odd",
            odd.as_str(),
            format!(r#"{{"why":"{} ..."#, "x".repeat(72)),
        ),
        ("fits", fits.as_str(), "y".repeat(80)),
    ] {
        let (_, failed, _) = stopped_reading(&format!("told-{name}"), &[("stop", &[answer])]);
        assert_eq!(
            failed,
            vec![format!("{what}: {told}")],
            "an answer of {answer:?} is told on one line, whole where it fits in 80 \
             characters and marked where it was cut"
        );
    }
}

const OPEN: &str = r#"{"Ok":{"Starts":{"stopped":false,"newest":[]}}}"#;
const HELD: &str = r#"{"Ok":{"Starts":{"stopped":true,"newest":[]}}}"#;
const NOT_JOELS: &str = concat!(
    r#"{"Err":"this asks from a.scope, an agent's, so it can't stop, resume or "#,
    r#"list agents' starts: only the person's own login does"}"#,
);

#[test]
fn a_refusal_where_the_list_never_said_how_starts_stood_is_forgotten_unasked() {
    let told = "couldn't refuse agents' starts in reads: this asks from a.scope, an agent's, so \
                it can't stop, resume or list agents' sta ..., and mycelium didn't say how \
                they stood before, so the resume leaves them as they are";
    for (name, list) in [("refused", NOT_JOELS), ("mute", "")] {
        let (kept, failed, asked) = stopped_reading(
            &format!("starts-unlisted-{name}"),
            &[("list", &[list, HELD]), ("stop", &[NOT_JOELS])],
        );
        assert_eq!(
            (kept, failed, asked),
            (serde_json::json!([]), vec![told.to_owned()], 2),
            "a node that refuses a list as it does a hold, as where no person's login asks, \
             leaves its resume nothing to ask, and a list that says refused only after \
             isn't taken for this stop's hold, which may be Joel's own"
        );
    }
}

#[test]
fn a_refusal_after_a_list_that_said_open_oddly_has_the_list_asked_once_more() {
    let refusal = r#"{"Err":"the starts' stop couldn't be changed: read-only"}"#;
    let (kept, failed, asked) = stopped_reading(
        "starts-middle-open",
        &[("list", &[MIDDLE_OPEN]), ("stop", &[refusal])],
    );
    assert_eq!(
        (kept, failed, asked),
        (
            serde_json::json!([]),
            vec![
                "couldn't refuse agents' starts in reads: the starts' stop couldn't be \
                 changed: read-only"
                    .to_owned()
            ],
            3
        ),
        "a list read here as open, which the script another machine runs reads as not \
         saying, has the list asked once more after a refusal, and the hold forgotten \
         as it is there"
    );
}

#[test]
fn a_refusal_the_list_no_longer_speaks_to_is_kept_and_told_so() {
    let refusal = r#"{"Err":"the starts' stop couldn't be changed: read-only"}"#;
    let (kept, failed, asked) = stopped_reading(
        "starts-list-fades",
        &[("list", &[OPEN, ""]), ("stop", &[refusal])],
    );
    assert_eq!(
        (kept, failed, asked),
        (
            serde_json::json!(["reads"]),
            vec![
                "couldn't refuse agents' starts in reads: the starts' stop couldn't be \
                 changed: read-only, and mycelium no longer says how they stand, so they \
                 are let go at the resume"
                    .to_owned()
            ],
            3
        ),
        "only a list that says the starts stand open shows a refused hold never landed: one \
         that stops saying keeps the realm, since a hold forgotten outlasts its resume untold"
    );
}
