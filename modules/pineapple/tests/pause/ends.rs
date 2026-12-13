//! What the journal is told, through a tend of the stand-in machine,
//! once what a stop couldn't hold is held again, and the looks that say
//! nothing of it. The tending's own cases build their looks by hand, so
//! these hold it to what a real look leaves unlooked at, and to what
//! two stops asking in one look leave of a realm's starts.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Plan, Runs, Tending};

use super::reach::joining;
use super::standing::{Blocked, tended};
use super::{FORKS, Machine, asked_with, json, machine, plan, running, scratch};

mod lost;
mod unlisted;
mod unpaused;
mod unread;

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
            unfrozen.len() == 1 && unfrozen[0].starts_with("<4>couldn't freeze work-9-9.scope: "),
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
        unnoted.len() == 2
            && unnoted[0]
                == "stopped agents' timers the stop had noted, found running: pain-hear.timer"
            && unnoted[1].starts_with(
                "<4>couldn't note agents' work or timers started since the stop, so they \
                 run on"
            ),
        "a look that couldn't write down what is new says so beside the timer it had \
         noted and now stopped, in words that don't say it was started again, as it \
         wasn't, and not that no timer is left running, as one it couldn't note would \
         be: {unnoted:?}"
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

/// Each answer a node gives in turn, or the start of each line told.
type Each = &'static [&'static str];

#[test]
fn two_stops_asking_in_one_look_never_tell_a_realm_as_refused_and_as_open() {
    const AGAIN: &str = "refused agents' starts again in reads, open while a stop stands";
    const UNREFUSED: &str = "<4>couldn't refuse agents' starts in reads: ";
    const UNLISTED: &str = "<4>couldn't list agents' starts in reads: ";
    // Something lets the realm's starts go before each stop's ask.
    let cases: [(&str, Each, Each, Each); 7] = [
        // Its node takes the second hold of the two, or the first.
        ("ends-failed-first", &[OPEN], &[REFUSAL, HELD], &[AGAIN]),
        (
            "ends-refused-first",
            &[OPEN],
            &[HELD, REFUSAL],
            &[UNREFUSED],
        ),
        // The first hold lands after its node answered that agents may
        // still start, as the second stop's list shows.
        ("ends-listed-after", &[OPEN, HELD], &[OPEN], &[AGAIN]),
        // Neither hold lands that the look sees: the second list shows
        // the realm open yet, which is no word that it stands refused,
        // and each stop's ask says why its hold didn't land.
        (
            "ends-open-twice",
            &[OPEN],
            &[OPEN, REFUSAL],
            &[UNREFUSED, UNREFUSED],
        ),
        // Its node refuses the first hold and a hold lands after, as the
        // second stop's list shows: no ask of the look keeps the realm,
        // so it isn't told as refused by a stop.
        (
            "ends-anothers-after",
            &[OPEN, OPEN, HELD],
            &[REFUSAL],
            &[UNREFUSED],
        ),
        // The second stop's list isn't answered, after a hold the node
        // took or one it refused.
        (
            "ends-unlisted-after",
            &[OPEN, REFUSAL],
            &[HELD],
            &[AGAIN, UNLISTED],
        ),
        (
            "ends-unlisted-open",
            &[OPEN, OPEN, REFUSAL],
            &[REFUSAL],
            &[UNREFUSED, UNLISTED],
        ),
    ];
    for (name, lists, holds, says) in cases {
        let state = scratch(name);
        let mut here = machine();
        let realms = joining(&["reads"]);
        pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        pause::stop(&realms, &state, "stop-all-2", "here", 2, &mut here).expect("stops again");
        let said = |answers: &[&str]| answers.iter().map(|one| (*one).to_owned()).collect();
        here.says.insert("list", said(lists));
        here.says.insert("stop", said(holds));
        let look = tended(&realms, &state, 60_003, &mut here);
        let told = Tending::default().lines(&look, 60_003);
        assert!(
            look.stood.len() == 2
                && told.len() == says.len()
                && told
                    .iter()
                    .zip(says)
                    .all(|(line, says)| line.starts_with(says)),
            "both stops ask in the one look, and the journal says of the realm only \
             {says:?}: {told:?}"
        );
        let asks = |of: &str| asked_with(&here, &format!("mycelium starts {of}")).len();
        assert!(
            asks("list") >= lists.len() && asks("stop") >= holds.len(),
            "each answer the row gives its node is one an ask of the look read, so the \
             later stop's ask is among them: {:?}",
            here.asked
        );
        let kept = ["stop-all-1", "stop-all-2"].iter().any(|id| {
            let starts = &json(&state.join(format!("paused/{id}.json")))["starts"];
            starts
                .as_array()
                .is_some_and(|all| all.contains(&"reads".into()))
        });
        assert!(
            kept || !says.contains(&AGAIN),
            "starts told as refused again are some stop's to let go at its resume"
        );
        let open = told
            .iter()
            .any(|line| line.contains("agents may start there"));
        assert_eq!(
            open,
            says.contains(&UNREFUSED),
            "a line that starts weren't refused says agents may start there, and no \
             other line does: {told:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

/// The stand-in machine, with a folder put in the way of a stop's
/// record as mycelium is asked to list agents' starts for the `nth`
/// time, so a stop asked after another's ask is the one that can't
/// write.
struct Unwritten {
    machine: Machine,
    way: PathBuf,
    nth: usize,
}

impl Runs for Unwritten {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        if args.join(" ").starts_with("starts list") {
            self.nth = self.nth.saturating_sub(1);
            if self.nth == 0 {
                fs::create_dir_all(&self.way).expect("a folder in the record's way");
            }
        }
        self.machine.run(program, args)
    }
}

#[test]
fn a_realm_a_stop_lists_open_and_cant_keep_isnt_told_as_refused() {
    let cases: [(&str, &str, usize, Each); 2] = [
        // Something lets the realm's starts go before each stop's ask:
        // the first refuses them, and the second's record takes nothing
        // once it has listed them.
        ("ends-unkept-after", "stop-all-2", 2, &[OPEN]),
        // The first's record takes nothing once it has listed them, and
        // the second's list shows them refused, by another's hold.
        ("ends-unkept-before", "stop-all-1", 1, &[OPEN, HELD]),
    ];
    for (name, unwritten, nth, lists) in cases {
        let state = scratch(name);
        let mut machine = machine();
        let realms = joining(&["reads"]);
        pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut machine).expect("stops");
        pause::stop(&realms, &state, "stop-all-2", "here", 2, &mut machine).expect("stops again");
        // The stop whose record takes nothing names no realm, as one
        // whose node refused its hold does: a realm it named would be
        // asked refused all the same.
        let record = state.join(format!("paused/{unwritten}.json"));
        let mut names_none = json(&record);
        names_none["starts"] = serde_json::json!([]);
        fs::write(&record, names_none.to_string()).expect("a record naming no realm");
        let lists = lists.iter().map(|one| (*one).to_owned()).collect();
        machine.says.insert("list", lists);
        machine.says.insert("stop", vec![HELD.to_owned()]);
        let mut here = Unwritten {
            machine,
            way: state.join(format!("paused/{unwritten}.new")),
            nth,
        };
        let look = {
            let _held = FORKS
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            pause::tend(&realms, &state, "here", 60_003, &mut here).expect("tends")
        };
        let told = Tending::default().lines(&look, 60_003);
        assert!(
            look.stood.len() == 2
                && told.len() == 1
                && told[0].starts_with("<4>couldn't note that agents' starts are asked refused"),
            "starts an ask listed open and left unasked aren't told as refused again, \
             which the look didn't do and may not be how they stand: {told:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}
