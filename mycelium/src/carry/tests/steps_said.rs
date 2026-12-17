//! What a carry says, step by step, of the machine it carries from.
//!
//! A carry's lines are read by whoever ordered it, who may stand on
//! another machine, where "here" is their own. So each line that
//! speaks of the machine carried from says it by its name, the one
//! the carry is handed as where it runs. Every case carries from
//! osprey with its line held whole, so a line that names another
//! machine, or none, fails. Where a line speaks of the machine
//! carried to as well, it says that one by its name too.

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
    let (done, lines) = carried_as(&mut osprey(), Asked::Person(false));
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
    let (done, lines) = carried_as(&mut none, Asked::Person(false));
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
fn a_session_that_runs_another_quest_there_is_refused_by_the_machines_name() {
    let mut beside = osprey();
    let other = session(
        "OTHER4",
        "osprey",
        "QEST-20261107-OTHERS",
        "idle",
        &json!({}),
    );
    beside.sessions.push(other);
    let stranger = Asked::Itself {
        session: "s-other4",
        why: "osprey is short of memory",
    };
    let (done, lines) = carried_as(&mut beside, stranger);
    let failed = Err(Failed { step: Step::Find });
    assert_eq!(done, failed, "it fails as it finds: {lines:?}");
    assert_eq!(
        last_said(&lines),
        format!("session s-other4 doesn't run {QUEST} on osprey, so it can't carry itself"),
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
    let (done, lines) = carried_as(&mut unended, Asked::Person(false));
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

/// How a person takes up again a session that ended, as the lines
/// say it.
const BACK: &str = "`PI_CARRIED_OPEN_HERE=ID pi --session ID`";

/// What a carry of HARBOR from osprey to tern says last in `realm`,
/// having failed at `step`.
fn failed_at(realm: &mut Realm, step: Step) -> String {
    let (done, lines) = carried_as(realm, Asked::Person(false));
    assert_eq!(done, Err(Failed { step }), "where it fails: {lines:?}");
    last_said(&lines)
}

#[test]
fn a_done_file_never_held_says_where_it_stands_and_where_each_session_waits_by_name() {
    let mut owing = osprey();
    owing.done_owed = vec![vec!["s-naps02".to_owned()]];
    assert_eq!(
        failed_at(&mut owing, Step::Share),
        format!(
            "tern hasn't said it holds the done file of NAPS02 as it stands on osprey, so no \
             session was started on tern; each waits in osprey's handover. Carry again, which \
             goes on from what tern holds by then, or take up again where it ended a session \
             that has ended on osprey, with {BACK}, by its id: s-busy01, s-naps02"
        ),
        "where the file stands, whose handover and where one is taken up again is the \
         machine carried from, and where none started the one carried to"
    );
}

#[test]
fn a_machine_that_cant_be_asked_what_it_holds_says_where_each_session_waits_by_name() {
    let mut untold = osprey();
    untold.done_untold = Some("its ledger can't be read: denied".to_owned());
    assert_eq!(
        failed_at(&mut untold, Step::Share),
        format!(
            "whether tern holds the done file of BUSY01, NAPS02, s-gone, the hypha's own work \
             can't be told (its ledger can't be read: denied), so no session was started on \
             tern; each waits in osprey's handover. Carry again, which goes on from what \
             tern holds by then, or take up again where it ended a session that has ended \
             on osprey, with {BACK}, by its id: s-busy01, s-naps02"
        ),
        "whose handover and where one is taken up again is the machine carried from"
    );
}

#[test]
fn a_node_that_stops_as_done_files_are_waited_for_says_each_machine_by_name() {
    let mut stopping = osprey();
    stopping.done_owed = vec![vec!["s-naps02".to_owned()]];
    stopping.node = Node::StopsHolding;
    assert_eq!(
        failed_at(&mut stopping, Step::Share),
        format!(
            "osprey's node stopped before tern said it holds the done file of NAPS02 as it \
             stands, so no session was started on tern; each waits in osprey's handover. \
             Carry again once osprey's node is back, or take up again where it ended a \
             session that has ended on osprey, with {BACK}, by its id: s-busy01, s-naps02"
        ),
        "the node, the handover and where one is taken up again are the machine carried \
         from's, with no word of where beside its name"
    );
}

#[test]
fn a_gift_that_cant_be_said_to_stand_says_where_each_session_waits_by_name() {
    let mut ungiven = osprey();
    ungiven.lent = [("tern".to_owned(), Lent::TakesCarries)].into();
    ungiven.unsaid = Some("tern is no longer given it to write".to_owned());
    assert_eq!(
        failed_at(&mut ungiven, Step::Share),
        format!(
            "{QUEST} is shared with tern, but tern is no longer given it to write, so no \
             session was started on tern; each waits in osprey's handover, and {QUEST} is \
             taken back from tern, which this carry gave it to write. Carry again, which \
             gives tern the hypha to write again and goes on from what it holds by then"
        ),
        "whose handover each waits in is the machine carried from's"
    );
}

// The machine carried to was asked each start first, so what it
// never said it holds is said after the starts, and to the log.
#[test]
fn a_done_file_never_held_by_a_machine_started_first_is_said_by_each_machines_name() {
    let mut beside = osprey();
    beside.far = Far::StartedFirst;
    beside.done_owed = vec![vec!["s-busy01".to_owned(), "s-naps02".to_owned()]];
    beside.silent = ["s-naps02"].map(str::to_owned).into();
    let said = failed_at(&mut beside, Step::Answer);
    let unheld = format!(
        "tern hasn't said it holds the done file of NAPS02 as it stands on osprey, so its \
         arrival on tern may have nothing whole to begin from; should it never run, take up \
         again where it ended a session that has ended on osprey, with {BACK}, by its id: \
         s-naps02"
    );
    assert!(
        said.contains(&format!("; {unheld}; ")),
        "the carry's line says where the file stands and where one is taken up again by the \
         name of the machine carried from, and the arrival's by the one carried to: {said}"
    );
    assert_eq!(
        beside.noted,
        [unheld],
        "and the log's line says the same, and no more"
    );
}

#[test]
fn an_ordered_carry_says_where_a_parked_session_passed_over_stays_by_name() {
    let mut mixed = Realm {
        by: Some("WCJQSG".to_owned()),
        unheld: ["s-busy01", "s-naps02"].map(str::to_owned).into(),
        ..osprey()
    };
    let (done, lines) = carried_as(&mut mixed, Asked::Ordered("it needs the camera"));
    done.unwrap_or_else(|_| panic!("the one that runs is carried: {}", last_said(&lines)));
    assert_eq!(
        said_at(&lines, "find", "done"),
        format!(
            "BUSY01 for {QUEST}, going to tern; NAPS02 parked where {QUEST}'s record alone \
             doesn't hold it, so who orchestrates it can't be told, and it stays on osprey"
        ),
        "where the one passed over stays is the machine carried from"
    );
    mixed.sessions.retain(|one| one.address == "NAPS02");
    let (done, lines) = carried_as(&mut mixed, Asked::Ordered("it needs the camera"));
    let failed = Err(Failed { step: Step::Find });
    assert_eq!(
        done, failed,
        "with none proved it fails as it finds: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        format!(
            "no session runs {QUEST} on osprey, so the node can't prove who orchestrates it: \
             only the person carries what it left (NAPS02 parked where {QUEST}'s record \
             alone doesn't hold it, so who orchestrates it can't be told, and it stays on \
             osprey)"
        ),
        "and a carry refused for it says so by that name too"
    );
}

#[test]
fn a_start_whose_done_file_cant_be_marked_says_where_the_file_is_by_name() {
    let mut unmarked = Realm {
        unmarkable: Some("s-busy01".to_owned()),
        ..osprey()
    };
    assert_eq!(
        failed_at(&mut unmarked, Step::Start),
        "BUSY01 started on tern, but its done file on osprey couldn't be marked started, so \
         move it out of the handover before carrying again: the handover is read-only; \
         BUSY01, NAPS02, s-gone started on tern",
        "where the done file is that couldn't be marked is the machine carried from, and \
         where each started the one carried to"
    );
}

#[test]
fn a_start_left_to_a_carry_that_failed_says_where_it_may_run_again_by_name() {
    let mut worded = Realm {
        worded: vec!["s-naps02".to_owned()],
        ..osprey()
    };
    assert_eq!(
        failed_at(&mut worded, Step::Start),
        "NAPS02 isn't started on tern: a carry of it that failed since this one gathered \
         left word that nothing of it started, so it may run on osprey again; BUSY01, \
         s-gone started on tern; what didn't start stays in the handover, for the person's \
         carry to start",
        "where it may run again is the machine carried from, and where the others started \
         the one carried to"
    );
}

// Both sessions wrote a done file, and the last look at the handover
// left NAPS02's out as one nothing starts from.
#[test]
fn a_done_file_that_starts_nothing_says_where_its_session_ended_by_name() {
    let mut spoiled = Realm {
        spoils: vec![left_out("s-naps02", "it is no file")],
        ..osprey()
    };
    spoiled.write("s-busy01");
    spoiled.write("s-naps02");
    let told = spoiled.sessions.clone();
    let named = (QUEST, "osprey", "tern");
    let gathered = crate::carry::gathered(&mut spoiled, named, (&told, false), &mut |_| {});
    assert_eq!(
        gathered.map(|done| done.len()),
        Err(
            "NAPS02 carried its work, but nothing starts from its done file now, since it \
             is no file: the carry stops rather than be said whole without them, and what \
             else was carried waits in the handover; a person's carry taken again goes on \
             without a session that has ended on osprey, and stops so again while the \
             hypha's own done file starts nothing"
                .to_owned()
        ),
        "where the session ended that a carry taken again goes on without is the machine \
         carried from"
    );
}

// Carried to kite, so a line that says another machine fails. Only
// the quest's own trees are left to carry, and no session starts.
#[test]
fn a_carry_that_starts_no_session_says_where_none_started_by_the_other_machines_name() {
    let mut none = Realm {
        machines: vec!["kite".to_owned()],
        sessions: Vec::new(),
        rest_trees_alone: true,
        ..realm()
    };
    let mut lines = Vec::new();
    let mut say = |line: &Value| lines.push(line.clone());
    let done = carry(
        &mut none,
        QUEST,
        "osprey",
        "kite",
        Asked::Person(false),
        &mut say,
    );
    done.unwrap_or_else(|_| panic!("what it left is carried: {}", last_said(&lines)));
    assert_eq!(
        said_at(&lines, "answer", "skipped"),
        "no session started on kite",
        "where none started is the machine carried to"
    );
}
