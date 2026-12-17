//! What the kinds a watch is sent are made of, read once for all of
//! them until the node tells of a change to it: the teams, which
//! their own records and the model of the cells and the networks are
//! made of, and the sessions that model is made of, with how each
//! stands, which the cells and the networks share. A message kept or
//! a weaving moved changes none of it, so what is shared stands
//! through both.

use super::*;

/// Has KELP01 say `title` in `store` and `shared` read it, which
/// tells every watch of the sessions, the cells and the networks.
pub(super) fn kelp_says(shared: &Shared<Memory>, store: &Memory, title: &str) {
    let said = json!({"session": "s-kelp", "addresses": ["KELP01"], "groups": [],
           "busy": true, "state": "working", "title": title,
           "at": jiff::Timestamp::now().to_string()});
    store.start_here("s-kelp", said, true);
    shared.read_sessions();
}

// A read of a busy node, 8 December: a quarter of it built the
// records its watches are sent, every kind at each telling, and the
// teams were made three times for one telling: for their own
// records, and again for the cells' and for the networks', each
// making reading every session and every quest.
#[tokio::test]
async fn the_teams_are_made_once_for_the_kinds_built_at_one_telling() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let asked = |kind: &str| daemon::Holds::records(&shared, kind).expect("its records");
    kelp_says(&shared, &store, "Counts the Kelp");
    let before = TEAMS_MADE.get();
    let made = || TEAMS_MADE.get() - before;
    let teams = asked(team::KIND);
    cells_and_networks(&shared, 0);
    assert_eq!(
        made(),
        1,
        "one making serves the teams, the cells and the networks"
    );
    assert_eq!(asked(team::KIND), teams, "which says the same to each");
    cells_and_networks(&shared, 0);
    assert_eq!(made(), 1, "and stands until something is told");
    kelp_says(&shared, &store, "Counts the Kelp Again");
    cells_and_networks(&shared, 0);
    let told = asked(team::KIND);
    assert_eq!(
        made(),
        2,
        "once more at the next telling, whichever kind is built first"
    );
    // A get or a list is no watch: it is told of nothing, so it
    // reads what the node holds as it asks, and shares none of it.
    let read = daemon::Holds::read_records(&shared, team::KIND);
    assert_eq!(read, Some(told), "a get reads the same");
    assert_eq!(made(), 3, "made anew for it");
}

// The same read: the sessions the model is made of, every one with
// how it stands and the teams made of them, were read once for the
// cells and again for the networks at each telling, and the second
// reading compared whole with the first to find it the same.
#[tokio::test]
async fn the_models_sessions_are_read_once_for_the_cells_and_the_networks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    kelp_says(&shared, &store, "Counts the Kelp");
    let before = MODEL_READ.get();
    let read = || MODEL_READ.get() - before;
    let models = MODELS_MADE.get();
    let (cells, _, made) = cells_and_networks(&shared, models);
    assert_eq!((read(), made), (1, 1), "one reading and one model for both");
    assert_eq!(
        cells["cell:KELP01"].value()["title"],
        json!("Counts the Kelp"),
        "made of what the node held once it told of it"
    );
    cells_and_networks(&shared, models);
    assert_eq!(read(), 1, "which stands until something is told");
    kelp_says(&shared, &store, "Counts the Kelp Again");
    let (cells, _, made) = cells_and_networks(&shared, models);
    assert_eq!((read(), made), (2, 2), "and is read once more then");
    assert_eq!(
        cells["cell:KELP01"].value()["title"],
        json!("Counts the Kelp Again"),
        "so nothing told is missed"
    );
}

// Our council 000162's read of the cut above: what the kinds share
// stood only while every count the node tells by did, so on a node
// that talks a message kept or a weaving moved between two of the
// three builds began another telling, and the teams were made and
// the sessions read again though no session, quest or carry moved.
#[tokio::test]
async fn a_message_kept_between_two_builds_begins_no_other_telling() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let asked = |kind: &str| daemon::Holds::records(&shared, kind).expect("its records");
    kelp_says(&shared, &store, "Counts the Kelp");
    let (teams, read) = (TEAMS_MADE.get(), MODEL_READ.get());
    asked(team::KIND);
    shared.said.messages_moved();
    let cells = asked(cell::KIND);
    shared.said.woven_moved(false);
    asked(network::KIND);
    assert_eq!(
        (TEAMS_MADE.get() - teams, MODEL_READ.get() - read),
        (1, 1),
        "one making of the teams and one reading of the sessions for the three"
    );
    assert_eq!(
        cells["cell:KELP01"].value()["title"],
        json!("Counts the Kelp"),
        "made of what the node held once it told of it"
    );
}

// The same council: a reading found the same as the last making's by
// comparing every session was not kept as the very one, so the next
// kind built at that telling compared every session again.
#[tokio::test]
async fn a_reading_found_the_same_is_kept_as_the_very_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _store, models) = skiff_asked_of_both(dir.path());
    // The sessions told of, each as it was: a judgement that found
    // one changed and changed back.
    shared.said.sessions_moved();
    let read = MODEL_READ.get();
    let (_, _, made) = cells_and_networks(&shared, models);
    assert_eq!(
        (MODEL_READ.get() - read, made),
        (1, 0),
        "read once more, and no model made of the same"
    );
    assert!(
        the_reading_kept_is_the_one_shared(&shared),
        "kept as the very reading, which the next kind built knows by sight"
    );
}

/// Whether the reading the last making is kept by is the very one
/// the kinds built now share, so one of them built next knows it
/// without comparing a session.
fn the_reading_kept_is_the_one_shared(shared: &Shared<Memory>) -> bool {
    let telling = shared.telling();
    let last = shared.made_once.last.lock().expect("unpoisoned");
    let kept = last.as_ref().map(|made| &made.of.from);
    kept.zip(telling.model.get())
        .is_some_and(|(kept, shared)| Arc::ptr_eq(kept, shared))
}

/// Has TERN01 say it answers to REEF01, at work or idle, and
/// `shared` read it: REEF01's team, of that one member.
fn tern_answers_to_reef(shared: &Shared<Memory>, store: &Memory, works: bool) {
    let state = if works { "working" } else { "idle" };
    let said = json!({"session": "s-tern", "addresses": ["TERN01"], "groups": [],
           "busy": works, "state": state, "orchestratedBy": "REEF01",
           "at": jiff::Timestamp::now().to_string()});
    store.start_here("s-tern", said, true);
    shared.read_sessions();
}

// The first case above holds no team, so what it says of the teams'
// records it says of none (our council 000162). Here one stands,
// and what the kinds share of it is the team as the node told of
// it.
#[tokio::test]
async fn the_teams_shared_are_the_teams_as_the_node_told_of_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let asked = |kind: &str| daemon::Holds::records(&shared, kind).expect("its records");
    let counts = |teams: &BTreeMap<String, daemon::Record>| {
        let team = teams.get("team:REEF01")?;
        Some(team.value()["counts"].clone())
    };
    tern_answers_to_reef(&shared, &store, true);
    let teams = asked(team::KIND);
    assert!(
        counts(&teams).is_some(),
        "a team stands: {:?}",
        teams.keys().collect::<Vec<_>>()
    );
    cells_and_networks(&shared, 0);
    assert_eq!(asked(team::KIND), teams, "the same to each kind built");
    tern_answers_to_reef(&shared, &store, false);
    cells_and_networks(&shared, 0);
    let told = asked(team::KIND);
    assert_ne!(
        counts(&told),
        counts(&teams),
        "and as it stands at the next telling, whichever kind is built first"
    );
    let read = daemon::Holds::read_records(&shared, team::KIND);
    assert_eq!(read, Some(told), "which a get reads the same");
}

// A get or a list of the cells or the networks is told of nothing
// either: each reads the sessions as it asks, and says what the
// watches were sent while nothing moved.
#[tokio::test]
async fn a_get_of_the_cells_or_the_networks_shares_no_telling() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    kelp_says(&shared, &store, "Counts the Kelp");
    let (cells, networks, _) = cells_and_networks(&shared, 0);
    let read = MODEL_READ.get();
    let got = |kind: &str| daemon::Holds::read_records(&shared, kind);
    assert_eq!(
        (got(cell::KIND), got(network::KIND)),
        (Some(cells), Some(networks)),
        "a get reads what the watches were sent"
    );
    assert_eq!(
        MODEL_READ.get() - read,
        2,
        "each reading the sessions as it asks"
    );
}

// What the kinds share stands while the counts of what is shared
// do. Every case above moves the sessions'; this moves the two of
// the cells sessions carried here arrived with, which the model's
// sessions go by: KELP01's session is carried in from kestrel as
// DRIFT1, and then carried in again.
#[tokio::test]
async fn a_cell_arrived_or_a_carry_noted_begins_another_telling() {
    const QUEST: &str = "QEST-20261115-HARBOUR";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let (mut shared, _store, _) = skiff_asked_of_both(dir.path());
    let handover = scratch.path().join(QUEST).join("handover/kestrel");
    fs::create_dir_all(&handover).expect("a handover");
    let brought = json!({"session": "s-kelp", "cell": "DRIFT1", "ties": []});
    fs::write(handover.join("s-kelp.cell.json"), brought.to_string()).expect("written");
    shared.scratch = Some(scratch.path().to_owned());
    let carried = || arrival::Carried {
        quest: QUEST.to_owned(),
        from: "kestrel".to_owned(),
        at: jiff::Timestamp::now().as_millisecond(),
    };
    let cells = || {
        let (cells, _, _) = cells_and_networks(&shared, 0);
        cells.into_keys().collect::<Vec<_>>()
    };
    shared.arrivals.carried("s-kelp", carried());
    let before = cells();
    assert!(
        before.contains(&"cell:KELP01".to_owned()),
        "its own cell until the one it arrived with is read: {before:?}"
    );
    shared.read_arrivals();
    let arrived = cells();
    assert!(
        arrived.contains(&"cell:DRIFT1".to_owned()),
        "the cell it arrived with once that is read: {arrived:?}"
    );
    shared.arrivals.carried("s-kelp", carried());
    let again = cells();
    assert!(
        again.contains(&"cell:KELP01".to_owned()),
        "and its own once its carry is noted again: {again:?}"
    );
}

// The cell a session arrived with is kept a day after the session
// last ran here, and it named whatever address any machine said under
// that session's id (our round 000061 F14): a session carried on is
// said by the next machine under its own id, so one said there at the
// address of a cell of this machine's had that cell told as the cell
// brought. KELP01's session arrives as DRIFT1 and is then said by
// kestrel, at TERN01.
#[tokio::test]
async fn a_session_elsewhere_under_a_kept_cells_id_renames_no_cell_of_this_machine() {
    const QUEST: &str = "QEST-20261115-HARBOUR";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let (mut shared, store, _) = skiff_asked_of_both(dir.path());
    let handover = scratch.path().join(QUEST).join("handover/kestrel");
    fs::create_dir_all(&handover).expect("a handover");
    let brought = json!({"session": "s-kelp", "cell": "DRIFT1", "ties": []});
    fs::write(handover.join("s-kelp.cell.json"), brought.to_string()).expect("written");
    shared.scratch = Some(scratch.path().to_owned());
    let carried = arrival::Carried {
        quest: QUEST.to_owned(),
        from: "kestrel".to_owned(),
        at: jiff::Timestamp::now().as_millisecond(),
    };
    shared.arrivals.carried("s-kelp", carried);
    shared.read_arrivals();
    assert_eq!(
        shared.who().get("KELP01").map(String::as_str),
        Some("DRIFT1"),
        "the session that arrived is the cell it brought while it lives here"
    );
    let said = json!({"session": "s-kelp", "addresses": ["TERN01"], "groups": [],
           "busy": true, "state": "working",
           "at": jiff::Timestamp::now().to_string()});
    store.start_elsewhere("s-kelp", "kestrel", said);
    shared.read_sessions();
    assert_eq!(
        shared.who().get("TERN01").map(String::as_str),
        Some("TERN01"),
        "a cell of this machine's is named by no session said elsewhere"
    );
}

// This machine's sessions were folded whole before any other's (our
// round 000062 F3, F9, F14, F19), so one here that listed the own
// address of a cell elsewhere took that name, whatever it held. Only
// a holder here unseats a holder elsewhere among a subject's fits, so
// that cell stayed a fit and read as never heard. REEF01 declares no
// subject and lists GULL01, which kestrel's session goes by.
#[tokio::test]
async fn a_session_here_that_holds_no_subject_takes_no_own_address_of_a_cell_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let at = jiff::Timestamp::now().to_string();
    let lists = json!({"session": "s-reef", "addresses": ["REEF01", "GULL01"], "groups": [],
           "busy": true, "state": "working", "at": at});
    store.start_here("s-reef", lists, true);
    let gull = json!({"session": "s-gull", "addresses": ["GULL01"], "groups": [],
           "busy": true, "state": "working", "subjects": ["harbour:tides"], "at": at});
    store.start_elsewhere("s-gull", "kestrel", gull);
    shared.read_sessions();
    assert_eq!(
        shared.who().get("GULL01").map(String::as_str),
        Some("GULL01"),
        "a cell elsewhere keeps its own address from one here that holds nothing"
    );
}

// A session elsewhere whose own address is a name a holder here lists
// names no cell here, so no name it lists is folded to it. TERN01
// declares a subject and lists GULL02, which kestrel's session goes
// by, listing SPARE1.
#[tokio::test]
async fn no_name_folds_to_a_session_elsewhere_at_a_name_a_holder_here_lists() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let at = jiff::Timestamp::now().to_string();
    let holds = json!({"session": "s-tern", "addresses": ["TERN01", "GULL02"], "groups": [],
           "busy": true, "state": "working", "subjects": ["harbour:tides"], "at": at});
    store.start_here("s-tern", holds, true);
    let gull = json!({"session": "s-gull", "addresses": ["GULL02", "SPARE1"], "groups": [],
           "busy": true, "state": "working", "at": at});
    store.start_elsewhere("s-gull", "kestrel", gull);
    shared.read_sessions();
    let who = shared.who();
    assert_eq!(
        who.get("GULL02").map(String::as_str),
        Some("TERN01"),
        "a name a holder here lists is its own"
    );
    assert_eq!(
        who.get("SPARE1"),
        None,
        "and no name folds to the session there"
    );
}

// A session whose time can't be read is said heard as its record is
// made, which no count says. What is made of one is shared by the
// kinds one word wakes, as any is, and by no build a later word
// wakes, whatever that word is of: it is heard anew at each. TERN01
// answers to REEF01 here, so the teams' making reads its time as
// the model's reading does.
#[tokio::test]
async fn a_session_with_no_readable_time_is_shared_until_the_next_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let asked = |kind: &str| daemon::Holds::records(&shared, kind).expect("its records");
    let said = json!({"session": "s-tern", "addresses": ["TERN01"], "groups": [],
           "busy": true, "state": "working", "orchestratedBy": "REEF01",
           "at": "no time at all"});
    store.start_here("s-tern", said, true);
    shared.read_sessions();
    let (teams, read) = (TEAMS_MADE.get(), MODEL_READ.get());
    let moved = || (TEAMS_MADE.get() - teams, MODEL_READ.get() - read);
    for kind in [team::KIND, cell::KIND, network::KIND] {
        asked(kind);
    }
    assert_eq!(
        moved(),
        (1, 1),
        "one making and one reading for the kinds one word wakes"
    );
    shared.said.messages_moved();
    asked(team::KIND);
    assert_eq!(
        moved(),
        (2, 1),
        "the teams made anew at a later word, whatever it is of"
    );
    shared.said.messages_moved();
    asked(cell::KIND);
    assert_eq!(moved(), (3, 2), "and the sessions read anew at the next");
}

// Our council 000163: a get's reading found the same as the last
// making's was kept as the very one too, so the build after it,
// which had known its own reading by sight, compared every session
// again. A get's reading is its own, and no build brings it again.
#[tokio::test]
async fn a_get_between_two_builds_leaves_the_reading_they_share_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    kelp_says(&shared, &store, "Counts the Kelp");
    let cells = daemon::Holds::records(&shared, cell::KIND);
    assert_eq!(
        daemon::Holds::read_records(&shared, cell::KIND),
        cells,
        "a get reads what the watch was sent"
    );
    assert!(
        the_reading_kept_is_the_one_shared(&shared),
        "the build's reading stays the one kept, known by the build after it"
    );
}

/// Has KELP01 say `title` in `store` as written at `at`, and `shared`
/// read it.
pub(super) fn kelp_says_at(
    shared: &Shared<Memory>,
    store: &Memory,
    title: &str,
    at: jiff::Timestamp,
) {
    let said = json!({"session": "s-kelp", "addresses": ["KELP01"], "groups": [],
           "busy": true, "state": "working", "title": title, "at": at.to_string()});
    store.start_here("s-kelp", said, true);
    shared.read_sessions();
}

/// Has TERN01 say it works and answers to REEF01 as written at `at`,
/// what it spent today a number of seventeen digits, and `shared`
/// read it.
fn tern_answers_to_reef_at(shared: &Shared<Memory>, store: &Memory, at: jiff::Timestamp) {
    let said = json!({"session": "s-tern", "addresses": ["TERN01"], "groups": [],
           "busy": true, "state": "working", "orchestratedBy": "REEF01",
           "usage": {"pi.cost.usd": {"today": SPENT}},
           "at": at.to_string()});
    store.start_here("s-tern", said, true);
    shared.read_sessions();
}

/// What TERN01 says it spent today: a sum of tenths, which takes
/// every digit a number is written with.
const SPENT: f64 = 0.1 + 0.2;

/// The cells' and the networks' records `shared` gives a get once
/// what it last made is forgotten: a making of what it holds now.
pub(super) fn made_anew(
    shared: &Shared<Memory>,
) -> (
    BTreeMap<String, daemon::Record>,
    BTreeMap<String, daemon::Record>,
) {
    *shared.made_once.last.lock().expect("unpoisoned") = None;
    let asked = |kind: &str| daemon::Holds::read_records(shared, kind).expect("its records");
    (asked(cell::KIND), asked(network::KIND))
}

// The same read of a busy node: a session writes its presence again
// as it works, and where that says nothing new to the networks but
// when it was written, the model of every cell and every network
// was made again for it, though it reads no such time.
#[tokio::test]
async fn a_presence_written_again_that_says_the_same_makes_no_other_model() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    // After every other cell was heard, so a network KELP01 is of
    // is heard when it is.
    let first = jiff::Timestamp::now();
    let again = first + jiff::SignedDuration::from_secs(2);
    kelp_says_at(&shared, &store, "Counts the Kelp", first);
    let models = MODELS_MADE.get();
    let (cells, _, made) = cells_and_networks(&shared, models);
    assert_eq!(made, 1, "a model made of what it said");
    assert_eq!(cells["cell:KELP01"].heard(), first.as_millisecond());
    kelp_says_at(&shared, &store, "Counts the Kelp", again);
    let (cells, networks, made) = cells_and_networks(&shared, models);
    assert_eq!(made, 1, "no other made of the same said again");
    assert_eq!(
        cells["cell:KELP01"].heard(),
        again.as_millisecond(),
        "and its record says when it was heard last"
    );
    assert_eq!(
        cells["cell:KELP01"].value()["heard"],
        json!(again.as_millisecond()),
        "in its bytes too"
    );
    assert!(
        networks
            .values()
            .any(|network| network.heard() == again.as_millisecond()),
        "as does a network it is of"
    );
    assert!(
        the_reading_kept_is_the_one_shared(&shared),
        "and the reading kept is the telling's, so the next build compares none"
    );
}

// Our council 000164: the case above holds no team, and a team's
// record is heard when the latest of its members was, so each
// presence a session answering to an orchestrator writes again
// moves its team's record by that time alone. Most sessions of a
// busy node answer to one.
#[tokio::test]
async fn a_team_members_presence_written_again_makes_no_other_model() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let first = jiff::Timestamp::now();
    let again = first + jiff::SignedDuration::from_secs(2);
    tern_answers_to_reef_at(&shared, &store, first);
    let models = MODELS_MADE.get();
    let (_, networks, made) = cells_and_networks(&shared, models);
    assert_eq!(made, 1, "a model made of what it said");
    let team = "network:orchestration.reef01";
    assert_eq!(
        networks.get(team).map(daemon::Record::heard),
        Some(first.as_millisecond()),
        "its team's network stands: {:?}",
        networks.keys().collect::<Vec<_>>()
    );
    tern_answers_to_reef_at(&shared, &store, again);
    let (cells, networks, made) = cells_and_networks(&shared, models);
    assert_eq!(made, 1, "no other made for its team heard again");
    assert_eq!(cells["cell:TERN01"].heard(), again.as_millisecond());
    assert_eq!(
        networks[team].heard(),
        again.as_millisecond(),
        "and its team's network says when its team was heard"
    );
}

// Our council 000164: a session whose time can't be read is heard
// as each ask finds the clock, and its cell said so only because
// the model was made again at each reading. A get's reading is
// its own, so this holds what a get does too.
#[tokio::test]
async fn a_cell_with_no_readable_time_is_heard_anew_with_no_other_model() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let said = json!({"session": "s-kelp", "addresses": ["KELP01"], "groups": [],
           "busy": true, "state": "working", "at": "no time at all"});
    store.start_here("s-kelp", said, true);
    shared.read_sessions();
    let heard = || {
        let cells = daemon::Holds::read_records(&shared, cell::KIND).expect("its records");
        cells["cell:KELP01"].heard()
    };
    let (first, began) = (heard(), std::time::Instant::now());
    let models = MODELS_MADE.get();
    // Asked until the clock's millisecond has moved, which it does
    // within one; the bound is for a keep that never asks it again.
    let later = loop {
        let now = heard();
        if now != first || began.elapsed() > Duration::from_secs(5) {
            break now;
        }
    };
    assert!(later > first, "heard as the ask finds the clock");
    assert_eq!(MODELS_MADE.get(), models, "and no model is made for it");
}

// What is heard again is the record a making of the same would
// give, byte for byte: the cells', the networks' and, where a team
// stands, the network of its orchestration, heard when its team was.
#[tokio::test]
async fn records_heard_again_are_the_records_a_making_gives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let first = jiff::Timestamp::now();
    tern_answers_to_reef_at(&shared, &store, first);
    kelp_says_at(&shared, &store, "Counts the Kelp", first);
    cells_and_networks(&shared, 0);
    // Twice, so a record heard again is heard again from what that
    // left, and compared once both are done.
    for later in [2, 4] {
        let at = first + jiff::SignedDuration::from_secs(later);
        tern_answers_to_reef_at(&shared, &store, at);
        let (cells, networks, _) = cells_and_networks(&shared, 0);
        assert_eq!(cells["cell:TERN01"].heard(), at.as_millisecond());
        assert_eq!(
            cells["cell:KELP01"].heard(),
            first.as_millisecond(),
            "a cell not heard again says when it was"
        );
        assert_eq!(
            networks["network:orchestration.reef01"].heard(),
            at.as_millisecond(),
            "its team's network heard when its team was"
        );
    }
    let (cells, networks, _) = cells_and_networks(&shared, 0);
    assert_eq!(
        cells["cell:TERN01"].value()["usage"]["cost_today"],
        json!(SPENT),
        "a number of every digit among what is compared"
    );
    let anew = made_anew(&shared);
    assert_eq!((cells, networks), anew, "as a making of the same gives");
}

// A session that says another thing to the networks, were it only
// in its presence, is another model: what stands through a presence
// written again is what the networks read of it, and no more.
#[tokio::test]
async fn a_presence_that_says_another_thing_to_the_networks_makes_another_model() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(4);
    let says = |cwd: &str, at: jiff::Timestamp| {
        let said = json!({"session": "s-kelp", "addresses": ["KELP01"], "groups": [],
               "busy": true, "state": "working", "cwd": cwd, "at": at.to_string()});
        store.start_here("s-kelp", said, true);
        shared.read_sessions();
    };
    says("/harbour/oars", at);
    let models = MODELS_MADE.get();
    cells_and_networks(&shared, models);
    says("/harbour/sails", at + jiff::SignedDuration::from_secs(2));
    let (cells, networks, made) = cells_and_networks(&shared, models);
    assert_eq!(made, 2, "made again of what it says now");
    assert_eq!((cells, networks), made_anew(&shared));
}

// Our council 000164: a team says more than when it was heard, and
// a model that stands through a team heard again must not stand
// through one that says another thing. A quest retitled moves its
// team's title with no session's word.
#[tokio::test]
async fn a_team_that_says_another_thing_makes_another_model() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let quests = |title: &str| {
        json!({"quests": [{"id": "QEST-20261115-HARBOR", "address": "HARBOR",
                "orchestrator": null, "status": "active", "sessions": ["s-harbour"]},
               {"id": "QEST-20261115-QUAY01", "address": "QUAY01",
                "orchestrator": null, "status": "active", "title": title,
                "sessions": []}]})
    };
    let led = json!({"orchestratedBy": "QUAY01"});
    let shared = easing_skiff_with(&socket, &["remote"], &led, &quests("Counts the Oars")).await;
    let titled = |networks: &BTreeMap<String, daemon::Record>, title: &str| {
        networks
            .values()
            .any(|network| network.value()["title"] == json!(title))
    };
    let (_, networks, _) = cells_and_networks(&shared, 0);
    assert!(
        titled(&networks, "Counts the Oars"),
        "its team's network goes by its quest's title: {networks:?}"
    );
    let models = MODELS_MADE.get();
    let mut told = shared.served.told("quest").expect("it serves quests");
    told.borrow_and_update();
    serve_quests(&socket, &quests("Mends the Oars"));
    tokio::time::timeout(PATIENCE, told.changed())
        .await
        .expect("its quests are read again in time")
        .expect("its quests are served");
    let (_, networks, made) = cells_and_networks(&shared, models);
    assert_eq!(made, 1, "made again of the team as it says now");
    assert!(titled(&networks, "Mends the Oars"), "and says so");
}

// Our council 000163: every case above tells of a session, a cell or
// a carry, and none of the quests, which the teams are made of too.
// A quests' file served anew begins another telling, though no
// session moved.
#[tokio::test]
async fn the_quests_served_anew_begin_another_telling() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let shared = easing_skiff_with(&socket, &["remote"], &json!({}), &harbour_quests()).await;
    let asked = |kind: &str| daemon::Holds::records(&shared, kind).expect("its records");
    asked(team::KIND);
    let before = TEAMS_MADE.get();
    asked(team::KIND);
    assert_eq!(TEAMS_MADE.get(), before, "kept while nothing is told");
    let mut told = shared.served.told("quest").expect("it serves quests");
    told.borrow_and_update();
    let titled = json!({"quests": [{"id": "QEST-20261115-HARBOR", "address": "HARBOR",
                        "orchestrator": null, "status": "active",
                        "title": "Mends the Oars", "sessions": ["s-harbour"]}]});
    serve_quests(&socket, &titled);
    tokio::time::timeout(PATIENCE, told.changed())
        .await
        .expect("its quests are read again in time")
        .expect("its quests are served");
    asked(team::KIND);
    assert_eq!(
        TEAMS_MADE.get() - before,
        1,
        "made anew of the quests as they stand now"
    );
}
