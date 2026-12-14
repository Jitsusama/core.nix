//! What a carry says, step by step, of the machine it carries from.
//!
//! A carry's lines are read by whoever ordered it, who may stand on
//! another machine, where "here" is their own. So each line that
//! speaks of the machine carried from says it by its name, the one
//! the carry is handed as where it runs. Every case carries from
//! osprey with its line held whole, so a line that names another
//! machine, or none, fails.

use super::*;

/// Osprey's two sessions of HARBOR, one busy and one parked since
/// this boot, with all else as [`realm`] has it.
fn osprey() -> Realm {
    let parked = json!({"state": "parked", "owner": {"bootId": "this-boot"}});
    Realm {
        sessions: vec![
            session("BUSY01", "osprey", QUEST, "busy", &json!({})),
            session("NAPS02", "osprey", QUEST, "ended", &parked),
        ],
        ..realm()
    }
}

/// Carries HARBOR from osprey to tern in `realm` as `asked`, with
/// each line said.
fn carried_as(realm: &mut Realm, asked: Asked) -> (Result<Carried, Failed>, Vec<Value>) {
    let mut lines = Vec::new();
    let mut say = |line: &Value| lines.push(line.clone());
    let done = carry(realm, QUEST, "osprey", "tern", asked, &mut say);
    (done, lines)
}

/// What the line of `lines` at `step` that stood as `state` said.
fn said_at(lines: &[Value], step: &str, state: &str) -> String {
    let at = |line: &&Value| line["step"] == step && line["state"] == state;
    let said = lines.iter().find(at).and_then(|line| line["said"].as_str());
    said.unwrap_or_else(|| panic!("a line at {step} {state}: {lines:?}"))
        .to_owned()
}

/// Osprey's session BUSY01 asking to carry itself, for load.
const ITSELF: Asked = Asked::Itself {
    session: "s-busy01",
    why: "osprey is short of memory",
};

#[test]
fn a_carry_says_where_it_finds_sessions_and_waits_for_them_to_end_by_name() {
    let (done, lines) = carried_as(&mut osprey(), Asked::Person);
    done.unwrap_or_else(|_| panic!("it is carried: {}", last_said(&lines)));
    assert_eq!(
        said_at(&lines, "find", "doing"),
        format!("finding {QUEST}'s sessions on osprey"),
        "where it looks for sessions is the machine carried from"
    );
    assert_eq!(
        said_at(&lines, "close", "doing"),
        "waiting for the sessions on osprey to end",
        "where it waits for them to end is the machine carried from"
    );
    assert_eq!(
        said_at(&lines, "close", "done"),
        "the sessions on osprey have ended",
        "where they ended is the machine carried from"
    );
}

#[test]
fn a_carry_of_a_quest_no_session_runs_says_where_none_runs_and_none_ran_by_name() {
    let mut none = Realm {
        sessions: Vec::new(),
        ..realm()
    };
    let (done, lines) = carried_as(&mut none, Asked::Person);
    done.unwrap_or_else(|_| panic!("what it left is carried: {}", last_said(&lines)));
    assert_eq!(
        said_at(&lines, "find", "done"),
        format!("no session runs {QUEST} on osprey; what it left goes as it is"),
        "where no session runs it is the machine carried from"
    );
    assert_eq!(
        said_at(&lines, "close", "skipped"),
        "no session ran on osprey",
        "where none ran is the machine carried from"
    );
}

#[test]
fn a_session_that_carries_itself_says_where_one_other_stays_by_name() {
    let (done, lines) = carried_as(&mut osprey(), ITSELF);
    done.unwrap_or_else(|_| panic!("it is handed on: {}", last_said(&lines)));
    assert_eq!(
        said_at(&lines, "find", "done"),
        format!(
            "BUSY01 for {QUEST}, going to tern; NAPS02 stays on osprey, as a session carries \
             only itself"
        ),
        "where the other stays is the machine carried from"
    );
}

#[test]
fn a_session_that_carries_itself_says_where_two_others_stay_by_name() {
    let mut three = osprey();
    let idle = session("QUIET3", "osprey", QUEST, "idle", &json!({}));
    three.sessions.push(idle);
    let (done, lines) = carried_as(&mut three, ITSELF);
    done.unwrap_or_else(|_| panic!("it is handed on: {}", last_said(&lines)));
    assert_eq!(
        said_at(&lines, "find", "done"),
        format!(
            "BUSY01 for {QUEST}, going to tern; NAPS02, QUIET3 stay on osprey, as a session \
             carries only itself"
        ),
        "where the others stay is the machine carried from"
    );
}

#[test]
fn a_session_that_runs_no_quest_there_is_refused_by_the_machines_name() {
    let stranger = Asked::Itself {
        session: "s-nobody",
        why: "osprey is short of memory",
    };
    let (done, lines) = carried_as(&mut osprey(), stranger);
    let failed = Err(Failed { step: Step::Find });
    assert_eq!(done, failed, "it fails as it finds: {lines:?}");
    assert_eq!(
        last_said(&lines),
        format!("session s-nobody doesn't run {QUEST} on osprey, so it can't carry itself"),
        "where it doesn't run the quest is the machine carried from"
    );
}

#[test]
fn an_ordered_carry_no_session_proves_is_refused_by_the_machines_name() {
    let mut none = Realm {
        sessions: Vec::new(),
        by: Some("WCJQSG".to_owned()),
        ..realm()
    };
    let asked = Asked::Ordered("it needs the camera");
    let (done, lines) = carried_as(&mut none, asked);
    let failed = Err(Failed { step: Step::Find });
    assert_eq!(done, failed, "it fails as it finds: {lines:?}");
    assert_eq!(
        last_said(&lines),
        format!(
            "no session runs {QUEST} on osprey, so the node can't prove who orchestrates it: \
             only the person carries what it left"
        ),
        "where no session runs it is the machine carried from"
    );
}

#[test]
fn a_session_that_carried_and_still_runs_is_said_by_the_machines_name() {
    let mut unended = Realm {
        ends: false,
        ..osprey()
    };
    let (done, lines) = carried_as(&mut unended, Asked::Person);
    let failed = Err(Failed { step: Step::Close });
    assert_eq!(
        done, failed,
        "it fails as it waits for them to end: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        "BUSY01 carried but still runs on osprey; close it from its window",
        "where it still runs is the machine carried from"
    );
}

// The handover holds no done file and no session was told, so the
// gather finds nothing that hasn't started.
#[test]
fn a_gather_that_finds_nothing_to_carry_says_so_by_the_machines_name() {
    let named = (QUEST, "osprey", "tern");
    let gathered = crate::carry::gathered(&mut realm(), named, (&[], false), &mut |_| {});
    assert_eq!(
        gathered,
        Err(format!(
            "nothing of {QUEST} was on osprey to carry that hadn't started already"
        )),
        "where nothing was to carry is the machine carried from"
    );
}
