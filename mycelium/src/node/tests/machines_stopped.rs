//! The tests of the person's stop of agents' starts, said where they
//! work, reaching the machines that machine's links reach: each is stopped
//! with it, one that links while it stands is stopped as it links, and
//! their resume lets go the machines it stopped and no other.
//!
//! The person stops agents starting sessions by one word at the node
//! of the machine they work at. Until 10 December 2026 that word
//! stopped that machine's starts alone: whatever stopped every room
//! had to ask each by name, and again each time one linked, and
//! nothing kept which rooms the person had stopped by name before.

use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::carried::{asks_to_carry, carried, handed, heard, said};
use super::*;

#[path = "stopped_by_agents.rs"]
mod by_agents;
#[path = "stop_read_back.rs"]
mod read_back;

/// The node of skiff, where the person works, its asker judged the
/// person, keeping its starts' stop and what is beside it in a
/// state folder under `dir`, as a node started there again would
/// read them, and the book of the machines it made in `dir` too.
pub(super) fn works_here(dir: &Path) -> Shared<Memory> {
    let state = dir.join("state");
    fs::create_dir_all(&state).expect("its state folder is made");
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let given = Given {
        runs: run::Given::at(&state),
        book: Book::at(dir.join("made.jsonl")).of_realm("work"),
        ..bare(dir.join("steer"), None)
    };
    let node = (membership.hello(), dir.join("node"));
    let mut shared = Shared::of(Memory::default(), node, given, to_dial).0;
    shared.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    shared
}

/// A link to wren that says it carries an ask of an agents' machine's
/// starts and a stop's record.
pub(super) fn carries() -> Value {
    json!({"Carry": {"machine": "wren", "reopens": true, "starts_of": true, "stops": true}})
}

/// `shared` as its node serves the person's own login: this process,
/// told by a stand-in for `/proc` as a shell in the person's
/// terminal.
pub(super) fn persons(shared: &Shared<Memory>) -> Shared<Memory> {
    let procs = shared.node.with_file_name("persons-proc");
    let own = procs.join(std::process::id().to_string());
    fs::create_dir_all(&own).expect("its folder is made");
    fs::write(own.join("status"), "Name:\tsh\nPPid:\t1\n").expect("its status is written");
    fs::write(
        own.join("cgroup"),
        "0::/user.slice/user-1000.slice/user@1000.service/session.slice/kitty.scope\n",
    )
    .expect("its group is written");
    let mut person = shared.clone();
    person.processes = Arc::new(Processes::Folder(procs));
    person
}

/// What the node answers the person's own login asking `act` of the
/// starts agents ask of it, whole but for the later names, which
/// are held to say what the earlier say and taken out
/// ([`stop_names::said_twice`]).
pub(super) async fn answered(person: &Shared<Memory>, act: &str) -> Value {
    let mut answer = stop_names::answered_whole(person, act).await;
    stop_names::said_twice(&mut answer);
    answer
}

/// What the node answers the person's own login asking `act` of the
/// starts agents ask of it, of its own starts: the machines it names beside
/// them are taken out, which [`lists`] reads, and with them the word that
/// says they may be too few.
pub(super) async fn starts(person: &Shared<Memory>, act: &str) -> Value {
    let mut answer = answered(person, act).await;
    if let Some(own) = (answer.pointer_mut("/Ok/Starts")).and_then(Value::as_object_mut) {
        own.remove("rooms");
        own.remove("rooms_short");
    }
    answer
}

/// Holds that the node's list comes to name `machines`, each as its
/// stop stands with it: asked until it does, since an agents' machine's
/// answer is taken on a task of its own, and failing at once where the list
/// names no machine at all.
pub(super) async fn lists(person: &Shared<Memory>, machines: &Value) {
    let until = tokio::time::Instant::now() + PATIENCE;
    loop {
        let answer = answered(person, "list").await;
        let named = &answer["Ok"]["Starts"]["rooms"];
        assert!(
            !named.is_null(),
            "the list names each room the stop has to do with: {answer}"
        );
        if named == machines {
            return;
        }
        assert!(
            tokio::time::Instant::now() < until,
            "the list names each room as it stands: {named}, not {machines}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Wren, as the list names it standing so.
pub(super) fn wren(stands: &str) -> Value {
    json!([{"machine": "wren", "stands": stands}])
}

/// Wren, as the list names it standing so after an ask of it that
/// ended in the word `ended`.
pub(super) fn wren_ended(stands: &str, ended: &str) -> Value {
    json!([{"machine": "wren", "stands": stands, "ended": ended}])
}

/// How the node says its own starts stand.
pub(super) fn stand(stopped: bool) -> Value {
    json!({"Ok": {"Starts": {"stopped": stopped, "newest": []}}})
}

/// The next ask the link is handed, which must be ask `ask`, to
/// `act` wren's starts; wren's link answers that they `stand` so.
pub(super) async fn asked_and_answers(
    (lines, writing): &mut (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf),
    (ask, act): (u64, &str),
    stand: &str,
) {
    assert_eq!(
        heard(lines).await,
        json!({"ask": ask, "asked": {"StartsOf": act}}),
        "the link that reaches wren is handed it"
    );
    let there = json!({"Ok": {"StartsOf": {"machine": "wren", "ended": {stand: {"newest": []}}}}});
    said(writing, &json!({"ask": ask, "reply": there})).await;
}

/// Wren's link asked to stop its starts with this machine's, as the
/// stop said here reaches it: it says they are allowed, is asked to
/// stop them and says they are stopped. The two are asks `first` and
/// the one after.
pub(super) async fn stopped_with_ours(
    link: &mut (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf),
    first: u64,
) {
    asked_and_answers(link, (first, "list"), "allowed").await;
    asked_and_answers(link, (first + 1, "stop"), "stopped").await;
}

/// The next ask the link is handed, which must be ask `ask`, to
/// list wren's starts; wren's link answers something other than how
/// they stand, so the node can't tell whether they are stopped.
async fn asked_and_tells_nothing(
    (lines, writing): &mut (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf),
    ask: u64,
) {
    assert_eq!(
        heard(lines).await,
        json!({"ask": ask, "asked": {"StartsOf": "list"}}),
        "the link that reaches wren is handed it"
    );
    said(writing, &json!({"ask": ask, "reply": stand(false)})).await;
}

/// Holds that the next thing the link is handed is ask `ask` and is
/// what the person asks of wren by name now, a stop's record
/// dropped: so the node asked wren nothing of its starts meanwhile.
async fn asked_nothing_before(
    shared: &Shared<Memory>,
    (lines, _): &mut (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf),
    ask: u64,
) {
    let asked = json!({"Stops": {"machine": "wren", "act": {"drop": "stop-1"}}});
    let mut asking = std::pin::pin!(asks_to_carry(shared, &asked));
    assert_eq!(
        handed(lines, &mut asking).await,
        json!({"ask": ask, "asked": {"Stops": {"drop": "stop-1"}}}),
        "wren was asked nothing of its starts before this"
    );
}

#[tokio::test]
async fn the_persons_stop_where_they_work_stops_each_machine_a_link_reaches_till_their_resume() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    assert_eq!(starts(&person, "resume").await, stand(false));
    asked_and_answers(&mut link, (2, "resume"), "allowed").await;
    // Let go once: a second resume owes the machine nothing.
    assert_eq!(starts(&person, "resume").await, stand(false));
    asked_nothing_before(&shared, &mut link, 3).await;
}

#[tokio::test]
async fn a_machine_found_stopped_is_left_stopped_at_the_persons_resume() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    // The person stopped it by name before, or another word did:
    // this stop did not, so its resume is not this machine's.
    asked_and_answers(&mut link, (0, "list"), "stopped").await;
    assert_eq!(starts(&person, "resume").await, stand(false));
    asked_nothing_before(&shared, &mut link, 1).await;
}

#[tokio::test]
async fn a_machine_that_links_while_the_stop_stands_is_stopped_as_it_links() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    assert_eq!(starts(&person, "stop").await, stand(true));
    let mut link = carried(&shared, &carries()).await;
    stopped_with_ours(&mut link, 0).await;
    // And the same link is asked no second time, whatever else links.
    let _other = carried(
        &shared,
        &json!({"Carry": {"machine": "tern", "reopens": true}}),
    )
    .await;
    asked_nothing_before(&shared, &mut link, 2).await;
}

#[tokio::test]
async fn a_machine_stopped_with_the_stop_is_stopped_again_where_it_links_anew_allowed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    lists(&person, &wren("stopped")).await;
    // Its node is made again, or what it kept of its stop is lost:
    // it links anew, and its last answer holds for that link no
    // more. It says its starts are allowed and is stopped again.
    drop(link);
    let mut again = carried(&shared, &carries()).await;
    stopped_with_ours(&mut again, 0).await;
    lists(&person, &wren("stopped")).await;
    asked_nothing_before(&shared, &mut again, 2).await;
}

#[tokio::test]
async fn the_list_names_a_machine_that_links_anew_as_asked_until_it_answers_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    lists(&person, &wren("stopped")).await;
    drop(link);
    let mut again = carried(&shared, &carries()).await;
    // What it said through the link it left says nothing of how it
    // stands now: the list names it as asked, not as stopped.
    lists(&person, &wren("asking")).await;
    asked_and_answers(&mut again, (0, "list"), "stopped").await;
    lists(&person, &wren("stopped")).await;
}

#[tokio::test]
async fn a_machine_out_of_reach_at_the_resume_is_let_go_as_it_links_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    drop(link);
    assert_eq!(starts(&person, "resume").await, stand(false));
    let mut again = carried(&shared, &carries()).await;
    asked_and_answers(&mut again, (0, "resume"), "allowed").await;
}

#[tokio::test]
async fn a_machine_the_person_resumed_by_name_stays_resumed_as_it_links_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    // The person lets wren alone start again, by name, while the
    // stop stands where they work.
    let by_name = json!({"StartsOf": {"machine": "wren", "act": "resume"}});
    let mut asking = std::pin::pin!(asks_to_carry(&shared, &by_name));
    assert_eq!(
        handed(&mut link.0, &mut asking).await,
        json!({"ask": 2, "asked": {"StartsOf": "resume"}}),
    );
    let there =
        json!({"Ok": {"StartsOf": {"machine": "wren", "ended": {"allowed": {"newest": []}}}}});
    said(&mut link.1, &json!({"ask": 2, "reply": there.clone()})).await;
    assert_eq!(tokio::time::timeout(PATIENCE, asking).await, Ok(there));
    drop(link);
    let mut again = carried(&shared, &carries()).await;
    asked_nothing_before(&shared, &mut again, 0).await;
    // Nor does the resume said where they work ask it anything: it
    // stopped nothing there that still stands.
    assert_eq!(starts(&person, "resume").await, stand(false));
    asked_nothing_before(&shared, &mut again, 1).await;
}

#[tokio::test]
async fn a_machine_the_person_stopped_by_name_stays_stopped_at_their_resume() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    // Stopped by name too, while the stop stands where they work:
    // from then it is the person's by name, and the resume said
    // where they work leaves it stopped.
    let by_name = json!({"StartsOf": {"machine": "wren", "act": "stop"}});
    let mut asking = std::pin::pin!(asks_to_carry(&shared, &by_name));
    assert_eq!(
        handed(&mut link.0, &mut asking).await,
        json!({"ask": 2, "asked": {"StartsOf": "stop"}}),
    );
    let there =
        json!({"Ok": {"StartsOf": {"machine": "wren", "ended": {"stopped": {"newest": []}}}}});
    said(&mut link.1, &json!({"ask": 2, "reply": there.clone()})).await;
    assert_eq!(tokio::time::timeout(PATIENCE, asking).await, Ok(there));
    assert_eq!(starts(&person, "resume").await, stand(false));
    asked_nothing_before(&shared, &mut link, 3).await;
}

#[tokio::test]
async fn a_stop_said_twice_asks_a_machine_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    asked_nothing_before(&shared, &mut link, 2).await;
}

#[tokio::test]
async fn a_machine_whose_answer_told_nothing_is_asked_once_however_many_others_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    asked_and_tells_nothing(&mut link, 0).await;
    // Another machine's link takes its asks while the stop stands:
    // that machine is asked, and wren, whose link is the one it was
    // asked through already, is asked nothing more.
    let finch =
        json!({"Carry": {"machine": "finch", "reopens": true, "starts_of": true, "stops": true}});
    let (mut others, _writing) = carried(&shared, &finch).await;
    assert_eq!(
        heard(&mut others).await,
        json!({"ask": 0, "asked": {"StartsOf": "list"}}),
        "the link that reaches finch is handed it"
    );
    asked_nothing_before(&shared, &mut link, 1).await;
}

#[tokio::test]
async fn a_machine_whose_answer_told_nothing_is_asked_again_at_the_persons_next_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    asked_and_tells_nothing(&mut link, 0).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 1).await;
}

#[tokio::test]
async fn a_node_started_again_lets_go_at_the_resume_the_worker_machine_the_one_before_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = works_here(dir.path());
    let mut link = carried(&before, &carries()).await;
    assert_eq!(starts(&persons(&before), "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    // The first node ends: its link is gone, it asks no machine as one
    // links any more, and nothing of it is held.
    drop(link);
    before.machines_stopped.unwatched();
    drop(before);
    // Another node on the same state folder, as after a restart: the
    // stop stands, and which machine it reached is read back.
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut again = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "list").await, stand(true));
    assert_eq!(starts(&person, "resume").await, stand(false));
    asked_and_answers(&mut again, (0, "resume"), "allowed").await;
}

#[tokio::test]
async fn the_persons_stop_is_answered_whatever_a_machine_answers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    // An agents' machine whose link answers nothing at all.
    let _link = carried(&shared, &carries()).await;
    for (act, stopped) in [("stop", true), ("list", true), ("resume", false)] {
        assert_eq!(
            starts(&person, act).await,
            stand(stopped),
            "the node says how its own starts stand, and waits for no room"
        );
    }
}

// The stop's own answer is the first the person reads: it names
// each machine the stop goes on to before any has answered, so none is
// taken as stopped for being left out.
#[tokio::test]
async fn the_stops_own_answer_names_each_machine_it_asks_in_the_order_of_their_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let _wren = carried(&shared, &carries()).await;
    let finch =
        json!({"Carry": {"machine": "finch", "reopens": true, "starts_of": true, "stops": true}});
    let _finch = carried(&shared, &finch).await;
    // Neither has answered, and the person's answer waits on none:
    // it says the stop is on its way to each.
    assert_eq!(
        answered(&person, "stop").await,
        json!({"Ok": {"Starts": {"stopped": true, "newest": [], "rooms": [
            {"machine": "finch", "stands": "asking"},
            {"machine": "wren", "stands": "asking"},
        ]}}}),
    );
}

// `stopped`: the machine said its starts were allowed, was asked to stop
// them and said they are stopped, so it is this node's to resume.
#[tokio::test]
async fn the_list_names_a_machine_stopped_with_the_stop() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    lists(&person, &wren("stopped")).await;
}

// `left`: the machine stood stopped already by another word, which the
// person's resume here won't undo, so it is told apart from one
// this stop stopped.
#[tokio::test]
async fn the_list_names_a_machine_found_stopped_as_left_to_its_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    asked_and_answers(&mut link, (0, "list"), "stopped").await;
    lists(&person, &wren("left")).await;
}

// `untold`: an answer that says nothing of the machine's starts leaves them
// not known stopped, and the person is told so, with the word the ask ended
// in, and never left to read silence as a stop.
#[tokio::test]
async fn the_list_names_a_machine_whose_answer_told_nothing_as_not_known_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    asked_and_tells_nothing(&mut link, 0).await;
    lists(&person, &wren_ended("untold", "unknown")).await;
}

// A machine the links reach that this one didn't make refuses the
// ask. It is named all the same, as not known stopped, since agents
// there may start sessions whatever was said here.
#[tokio::test]
async fn the_list_names_a_machine_that_takes_no_word_from_here_as_not_known_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let (mut lines, mut writing) = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    assert_eq!(
        heard(&mut lines).await,
        json!({"ask": 0, "asked": {"StartsOf": "list"}}),
        "the link that reaches wren is handed it"
    );
    // The person's other machine, say: this one didn't make it.
    let ended = json!({"not-its-maker": {"why": "skiff didn't make wren"}});
    let there = json!({"Ok": {"StartsOf": {"machine": "wren", "ended": ended}}});
    said(&mut writing, &json!({"ask": 0, "reply": there})).await;
    // The word the ask ended with is named, and never the why the
    // machine gave, which stays in the log.
    lists(&person, &wren_ended("untold", "not-its-maker")).await;
}

// `by-name`: a word the person said of one machine while the stop stood is
// theirs, and neither the stop nor its resume asks that machine again, so
// the list says whose word it stands by.
#[tokio::test]
async fn the_list_names_a_machine_the_person_said_a_word_of_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    let by_name = json!({"StartsOf": {"machine": "wren", "act": "resume"}});
    let mut asking = std::pin::pin!(asks_to_carry(&shared, &by_name));
    assert_eq!(
        handed(&mut link.0, &mut asking).await,
        json!({"ask": 2, "asked": {"StartsOf": "resume"}}),
    );
    let there =
        json!({"Ok": {"StartsOf": {"machine": "wren", "ended": {"allowed": {"newest": []}}}}});
    said(&mut link.1, &json!({"ask": 2, "reply": there.clone()})).await;
    assert_eq!(tokio::time::timeout(PATIENCE, asking).await, Ok(there));
    lists(&person, &wren("by-name")).await;
}

// `stopped-still`: once the stop is resumed, an agents' machine this node
// stopped stays named until it says its starts are allowed, so the person
// sees which machines their resume hasn't reached.
#[tokio::test]
async fn the_list_names_a_machine_the_resume_has_not_reached_as_stopped_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    assert_eq!(starts(&person, "resume").await, stand(false));
    // Asked to start again and not answered yet: stopped still.
    lists(&person, &wren("stopped-still")).await;
    assert_eq!(
        heard(&mut link.0).await,
        json!({"ask": 2, "asked": {"StartsOf": "resume"}}),
        "the link that reaches wren is handed it"
    );
    // And answered by what says nothing of its starts: stopped
    // still, with the word that ask ended in.
    said(&mut link.1, &json!({"ask": 2, "reply": stand(false)})).await;
    lists(&person, &wren_ended("stopped-still", "unknown")).await;
}

// How an ask ended is kept in memory alone, so a node started again
// names an agents' machine the one before stopped as not known stopped
// until a link reaches it: it never says more than it knows.
#[tokio::test]
async fn a_node_started_again_names_a_machine_out_of_reach_as_not_known_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = works_here(dir.path());
    let mut link = carried(&before, &carries()).await;
    assert_eq!(starts(&persons(&before), "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    // The first node ends: its link is gone, it asks no machine as one
    // links any more, and nothing of it is held.
    drop(link);
    before.machines_stopped.unwatched();
    drop(before);
    // Another node on the same state folder, as after a restart: it
    // reads that the one before asked wren to stop, and not how that
    // ended, and no link reaches wren to ask. The record is read as
    // the node is made, before its first ask: were it read on a
    // task of its own, the first list could name no machine, and `lists`
    // fails at once on that.
    let shared = works_here(dir.path());
    lists(&persons(&shared), &wren_ended("untold", "unreached")).await;
}

// A reader older than the node it asks must not fail the person's
// answer over a word it doesn't know: the answer is read whole and
// said again as it was given.
#[test]
fn an_answer_naming_a_machine_by_a_word_of_tomorrow_is_read_whole_and_said_as_given() {
    // What a later node may answer: a word this build knows none
    // of, and one that is no word at all.
    let answer = json!({"Starts": {"stopped": true, "newest": [], "rooms": [
        {"machine": "finch", "stands": {"frozen": {"since": 7}}},
        {"machine": "wren", "stands": "thawing", "ended": "melted"},
    ]}});
    let read: Response = serde_json::from_value(answer.clone()).expect("the answer is read whole");
    let mut said = serde_json::to_value(&read).expect("it is said again");
    stop_names::said_twice(&mut said);
    assert_eq!(said, answer, "each word is said as it was given");
}

/// Holds that the node's list comes to name no machine: asked until it
/// does, since an agents' machine's answer is taken on a task of its own.
async fn lists_none(person: &Shared<Memory>, stopped: bool) {
    let until = tokio::time::Instant::now() + PATIENCE;
    loop {
        let answer = answered(person, "list").await;
        if answer == stand(stopped) {
            return;
        }
        assert!(
            tokio::time::Instant::now() < until,
            "the list names no room: {answer}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn the_list_names_no_worker_machine_where_no_stop_was_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let _link = carried(&shared, &carries()).await;
    // Letter for letter what a node from before the list named any
    // machine answers.
    assert_eq!(answered(&person, "list").await, stand(false));
    assert_eq!(answered(&person, "resume").await, stand(false));
}

#[tokio::test]
async fn the_list_names_no_worker_machine_once_each_is_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    assert_eq!(starts(&person, "resume").await, stand(false));
    asked_and_answers(&mut link, (2, "resume"), "allowed").await;
    lists_none(&person, false).await;
}

#[test]
fn an_answer_that_names_no_worker_machine_is_read_as_one_from_before_any_was_named() {
    let answer = json!({"Starts": {"stopped": true, "newest": []}});
    let read: Response = serde_json::from_value(answer.clone()).expect("the answer is read");
    assert_eq!(
        serde_json::to_value(&read).expect("it is said again"),
        answer
    );
}

/// Books that the node made `machine` for an agent, by a make that
/// stands a day yet, as its book keeps one it hasn't released.
pub(super) fn made_here(shared: &Shared<Memory>, machine: &str) -> Made {
    let mut made = made_by("/nowhere/lend", machine, a_day_out());
    made.asker = Some("QK4T7Z".to_owned());
    shared.book.made(&made).expect("the make is booked");
    made
}

// An agents' machine this machine made is the node's to stop wherever it
// is: one no link has reached since the stop was said is asked nothing yet,
// so the answer names it as not known stopped, which the log alone
// could not say, having heard nothing of it.
#[tokio::test]
async fn the_list_names_a_machine_made_here_that_no_link_reaches_as_not_known_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    made_here(&shared, "wren");
    assert_eq!(starts(&person, "stop").await, stand(true));
    lists(&person, &wren_ended("untold", "unreached")).await;
    // It links, is asked as any machine is, and reads by its answer.
    let mut link = carried(&shared, &carries()).await;
    stopped_with_ours(&mut link, 0).await;
    lists(&person, &wren("stopped")).await;
}

// The stop's own answer says so too, beside the machines it asks.
#[tokio::test]
async fn the_stops_own_answer_names_a_machine_made_here_that_no_link_reaches() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    made_here(&shared, "finch");
    let _wren = carried(&shared, &carries()).await;
    assert_eq!(
        answered(&person, "stop").await,
        json!({"Ok": {"Starts": {"stopped": true, "newest": [], "rooms": [
            {"machine": "finch", "stands": "untold", "ended": "unreached"},
            {"machine": "wren", "stands": "asking"},
        ]}}}),
    );
}

// No stop stands, so no machine is owed one, made here or not.
#[tokio::test]
async fn the_list_names_no_worker_machine_made_here_where_no_stop_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    made_here(&shared, "wren");
    assert_eq!(answered(&person, "list").await, stand(false));
    // Nor once a stop that never reached it is resumed: it was asked
    // nothing, so it is owed no resume.
    assert_eq!(starts(&person, "stop").await, stand(true));
    assert_eq!(answered(&person, "resume").await, stand(false));
    assert_eq!(answered(&person, "list").await, stand(false));
}

// An agents' machine the node released stands in its book no more.
#[tokio::test]
async fn the_stops_answer_names_no_worker_machine_the_node_released() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let made = made_here(&shared, "wren");
    (shared.book.released(&made, "its work ended")).expect("the release is booked");
    assert_eq!(answered(&person, "stop").await, stand(true));
}

// The person's stop is done and answered whatever the book is: where
// it can't be read the answer names what the links reach, and says
// the names may be too few.
#[tokio::test]
async fn the_persons_stop_is_answered_though_the_book_of_makes_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    fs::create_dir(dir.path().join("made.jsonl")).expect("a folder where the book would be");
    let _wren = carried(&shared, &carries()).await;
    assert_eq!(
        answered(&person, "stop").await,
        json!({"Ok": {"Starts": {"stopped": true, "newest": [], "rooms": [
            {"machine": "wren", "stands": "asking"},
        ], "rooms_short": "book-unread"}}}),
    );
}
