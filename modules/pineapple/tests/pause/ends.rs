//! What the journal is told, through a tend of the stand-in machine,
//! once what a stop couldn't hold is held again, and the looks that say
//! nothing of it. The tending's own cases build their looks by hand, so
//! these hold it to what a real look leaves unlooked at, and to what
//! two stops asking in one look leave of a realm's starts.

use std::fs;
use std::path::Path;

use pineapple::pause::{self, Plan, Tending};

use super::reach::joining;
use super::standing::{Blocked, tended};
use super::{FORKS, Machine, machine, plan, running, scratch};

const FROZEN_AGAIN: &str = "none of agents' work systemd lists as running is left unfrozen";
const TIMERS_STOPPED: &str = "none of agents' timers is left running";
const OPEN: &str = r#"{"Ok":{"Starts":{"stopped":false,"newest":[]}}}"#;
const HELD: &str = r#"{"Ok":{"Starts":{"stopped":true,"newest":[]}}}"#;
const REFUSAL: &str = r#"{"Err":"the starts' stop couldn't be changed: read-only"}"#;

/// What the journal is told of a look at `at`.
fn told(
    tending: &mut Tending,
    plan: &Plan,
    state: &Path,
    at: u64,
    here: &mut Machine,
) -> Vec<String> {
    tending.lines(&tended(plan, state, at, here), at)
}

#[test]
fn a_look_that_couldnt_list_agents_work_says_nothing_of_a_freeze_it_didnt_show() {
    for (name, refusal) in [
        ("ends-unlisted", None),
        ("ends-unanswered", Some("no answer in 6 s")),
    ] {
        let state = scratch(name);
        let mut here = machine();
        pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        let mut tending = Tending::default();
        here.units.push(running("work-9-9.scope", "jobs.slice"));
        here.stuck.push("work-9-9.scope");
        let unfrozen = told(&mut tending, &plan(), &state, 2, &mut here);
        assert!(
            unfrozen.len() == 1 && unfrozen[0].starts_with("<4>couldn't freeze work-9-9.scope; "),
            "work that won't freeze is told: {unfrozen:?}"
        );
        here.stuck.clear();
        here.refusal = refusal;
        here.refusing = Some("list-units --type=service,scope");
        let unlisted = told(&mut tending, &plan(), &state, 4, &mut here);
        assert!(
            unlisted.len() == 1 && unlisted[0].starts_with("<4>couldn't list agents' work: "),
            "a look that couldn't list agents' work says so, and not that none is left \
             unfrozen, which it didn't show: {unlisted:?}"
        );
        here.refusal = None;
        here.refusing = None;
        assert_eq!(
            told(&mut tending, &plan(), &state, 6, &mut here),
            [FROZEN_AGAIN, "agents' work is listed again"],
            "the look that lists and freezes it says both"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_look_that_couldnt_note_whats_new_says_nothing_of_timers_it_may_have_left() {
    let state = scratch("ends-unnoted");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let mut tending = Tending::default();
    here.timers.push("pain-hear.timer".to_owned());
    here.refusing = Some("--user stop");
    let unstopped = told(&mut tending, &plan(), &state, 2, &mut here);
    assert!(
        unstopped.len() == 1
            && unstopped[0].starts_with("<4>couldn't stop agents' timers pain-hear.timer: "),
        "a timer systemd won't stop is told: {unstopped:?}"
    );
    here.refusing = None;
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    let unnoted = told(&mut tending, &plan(), &state, 4, &mut here);
    assert!(
        unnoted.len() == 1
            && unnoted[0].starts_with(
                "<4>couldn't note agents' work or timers started since the stop, so they \
                 run on"
            ),
        "a look that couldn't write down what is new says so, and not that no timer is \
         left running, as one it couldn't note would be: {unnoted:?}"
    );
    fs::remove_dir(&way).expect("the way cleared");
    assert_eq!(
        told(&mut tending, &plan(), &state, 6, &mut here),
        [
            "paused agents' work started since: work-9-9.scope",
            TIMERS_STOPPED,
            "none of agents' work or timers started since the stop is left unnoted"
        ],
        "the look that notes it says both"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn an_ask_that_couldnt_keep_a_realm_says_nothing_of_starts_it_didnt_ask() {
    let state = scratch("ends-unkept");
    let realms = joining(&["late"]);
    let mut here = Blocked {
        machine: machine(),
        way: state.join("paused/stop-all-1.new"),
        at: "never asked",
    };
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here.machine).expect("stops");
    let mut tending = Tending::default();
    let mut told = |here: &mut Blocked, at: u64| {
        let _held = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let look = pause::tend(&realms, &state, "here", at, here).expect("tends");
        tending.lines(&look, at)
    };
    let open = told(&mut here, 60_001);
    assert!(
        open.len() == 1 && open[0].contains("agents may start there through the stop"),
        "starts a node won't refuse are told as open: {open:?}"
    );
    // The record takes the note that starts are asked, and nothing
    // after the realms are listed.
    here.at = "starts list";
    let unkept = told(&mut here, 120_002);
    assert!(
        unkept.len() == 1
            && unkept[0].starts_with("<4>couldn't note that agents' starts are asked refused"),
        "an ask that listed the realm open and couldn't keep it says so, and not that \
         its starts stand refused, which it never asked: {unkept:?}"
    );
    fs::remove_dir(&here.way).expect("the way cleared");
    here.at = "never asked";
    here.machine.late_takes = true;
    assert_eq!(
        told(&mut here, 180_003),
        [
            "refused agents' starts again in late, open while a stop stands",
            "what a stop notes of agents' starts can be written again"
        ],
        "the ask that keeps and refuses it says so, and that the record takes a write"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn two_stops_asking_in_one_look_tell_a_realm_as_the_later_ask_left_it() {
    for (name, holds, refused) in [
        ("ends-failed-first", [REFUSAL, HELD], true),
        ("ends-refused-first", [HELD, REFUSAL], false),
    ] {
        let state = scratch(name);
        let mut here = machine();
        let realms = joining(&["reads"]);
        pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        pause::stop(&realms, &state, "stop-all-2", "here", 2, &mut here).expect("stops again");
        // Something lets the realm's starts go before each stop's ask,
        // and its node takes one hold of the two.
        here.says.insert("list", vec![OPEN.to_owned()]);
        here.says.insert("stop", holds.map(str::to_owned).to_vec());
        let look = tended(&realms, &state, 60_003, &mut here);
        let failing: Vec<&str> = look.unheld.iter().map(|one| one.what.as_str()).collect();
        assert_eq!(
            (look.stood.len(), look.refused.len(), failing.len()),
            (2, usize::from(refused), usize::from(!refused)),
            "both stops ask in the one look, and the realm is answered as the later ask \
             left it, refused or open and never both: {:?} {failing:?}",
            look.refused
        );
        let said = Tending::default().lines(&look, 60_003);
        let last = if refused {
            "refused agents' starts again in reads, open while a stop stands"
        } else {
            "<4>"
        };
        assert!(
            said.len() == 1
                && said[0].starts_with(last)
                && said[0].contains("agents may start there through the stop") != refused,
            "so the journal's one line on it is its last word: {said:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}
