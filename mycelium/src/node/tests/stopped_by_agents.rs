//! The tests of what an agent shown unfenced has done at a machine
//! the person's own machine made: its starts stopped, listed and
//! resumed by name, and a stop's record kept and dropped there, as
//! the person has them, and no stop the person laid lifted by it.
//!
//! A cell that runs outside every fence had none of it: the node
//! where the person works took these asks from the person's own
//! login alone, so a cell that had to hold a machine's starts asked
//! the person to. What it undoes is held to what an agent's word
//! did, by the node's own record of whose word each was.

use super::*;
use crate::declared::Kind;

/// A link to wren and what the node hands it.
type Link = (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf);

/// `shared`'s node as it serves an agent the judge names in the
/// agent's fence and the second reading shows unfenced.
fn unfenced(shared: &Shared<Memory>) -> Shared<Memory> {
    let mut agent = shared.clone();
    agent.vouched = Some(Arc::new(Vouched {
        by: By::Agent(Kind::Fence),
        charged: None,
        unfenced: Some(vec![("s-osprey".to_owned(), Value::Null)]),
        sprouted_from: None,
    }));
    agent
}

/// How an ask of wren's starts ended, as its asker hears it.
fn starts_ended(how: &Value) -> Value {
    json!({"Ok": {"StartsOf": {"machine": "wren", "ended": how}}})
}

/// How an ask of a stop's record on wren ended, as its asker hears
/// it.
fn record_ended(how: &Value) -> Value {
    json!({"Ok": {"Stops": {"machine": "wren", "ended": how}}})
}

/// What `who` hears asking `act` of wren's starts by name, where
/// the link is handed each of `asks` in turn, its number and its
/// act, and wren answers each that its starts stand as it says.
async fn starts_cross(
    who: &Shared<Memory>,
    link: &mut Link,
    act: &str,
    asks: &[(u64, &str, &str)],
) -> Value {
    asked_crosses(who, link, &of_wren(act), asks).await
}

/// What `who` hears asking `asked` of wren's starts, where the link
/// is handed each of `asks` in turn, its number and its act, and
/// wren answers each that its starts stand as it says.
async fn asked_crosses(
    who: &Shared<Memory>,
    link: &mut Link,
    asked: &Value,
    asks: &[(u64, &str, &str)],
) -> Value {
    let mut asking = std::pin::pin!(asks_to_carry(who, asked));
    for &(ask, act, stand) in asks {
        assert_eq!(
            handed(&mut link.0, &mut asking).await,
            json!({"ask": ask, "asked": {"StartsOf": act}}),
            "the link that reaches wren is handed it"
        );
        let there = starts_ended(&json!({stand: {"newest": []}}));
        said(&mut link.1, &json!({"ask": ask, "reply": there})).await;
    }
    tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("the ask is answered in time")
}

/// What `who` hears asking `act` of a stop's record on wren, where
/// the link is handed it as ask `ask` and wren answers that it
/// `ended` so.
async fn record_crosses(
    who: &Shared<Memory>,
    link: &mut Link,
    (ask, act): (u64, &Value),
    ended: &str,
) -> Value {
    let asked = json!({"Stops": {"machine": "wren", "act": act}});
    let mut asking = std::pin::pin!(asks_to_carry(who, &asked));
    assert_eq!(
        handed(&mut link.0, &mut asking).await,
        json!({"ask": ask, "asked": {"Stops": act}}),
        "the link that reaches wren is handed it as it was asked"
    );
    let there = record_ended(&json!(ended));
    said(&mut link.1, &json!({"ask": ask, "reply": there})).await;
    tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("the ask is answered in time")
}

/// What `who` hears asking `asked` where the node takes it to no
/// link: the link is handed nothing.
async fn crosses_no_link(who: &Shared<Memory>, link: &mut Link, asked: &Value) -> Value {
    tokio::select! {
        biased;
        handed = heard(&mut link.0) => panic!("what the node refuses was handed on: {handed}"),
        refused = asks_to_carry(who, asked) => refused,
    }
}

/// An ask of wren's starts by name.
fn of_wren(act: &str) -> Value {
    json!({"StartsOf": {"machine": "wren", "act": act}})
}

/// An ask of wren's starts by name as the end of the link with
/// tern, a worker machine, hands it on for a session there.
fn of_wren_for_tern(act: &str) -> Value {
    json!({"StartsOf": {"machine": "wren", "act": act, "from": "tern"}})
}

/// A stop's record, to keep on wren under `id`.
fn keep(id: &str) -> Value {
    json!({"keep": {"id": id, "shadow": false, "words": stops::WORDS}})
}

/// What refuses an agent's resume of starts no agent's word stopped.
const NO_AGENTS_STOP: &str = "skiff keeps no agent's word as what stopped wren's starts by \
                              name, so the stop is held as the person's, which no agent \
                              lifts; list them to see how they stand";

/// What refuses an agent's drop of a record no agent's word kept,
/// which names no id: the asker said it, and one may be long.
fn no_agents_record() -> Value {
    record_ended(&json!({"unasked": {"why":
        "skiff keeps no agent's word as what kept that record on wren, so it is held as \
         the person's, which no agent lifts; keep what you need under another id"
    }}))
}

#[tokio::test]
async fn an_agent_shown_unfenced_has_a_machines_starts_stopped_listed_and_resumed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let agent = unfenced(&shared);
    let mut link = carried(&shared, &carries()).await;
    let stopped = starts_ended(&json!({"stopped": {"newest": []}}));
    assert_eq!(
        starts_cross(
            &agent,
            &mut link,
            "stop",
            &[(0, "list", "allowed"), (1, "stop", "stopped")]
        )
        .await,
        stopped,
        "wren's starts, found allowed, are stopped at the agent's word"
    );
    assert_eq!(
        starts_cross(&agent, &mut link, "list", &[(2, "list", "stopped")]).await,
        stopped,
        "and listed to it"
    );
    // Whose word stopped them is kept in the node's own file, so a
    // node started again there takes the agent's resume of them.
    drop(link);
    let again = works_here(dir.path());
    let mut link = carried(&again, &carries()).await;
    assert_eq!(
        starts_cross(
            &unfenced(&again),
            &mut link,
            "resume",
            &[(0, "resume", "allowed")]
        )
        .await,
        starts_ended(&json!({"allowed": {"newest": []}})),
        "what an agent's word stopped an agent's word lets go"
    );
    assert_eq!(
        crosses_no_link(&unfenced(&again), &mut link, &of_wren("resume")).await,
        starts_ended(&json!({"unasked": {"why": NO_AGENTS_STOP}})),
        "and once let go, no agent's stop of them stands to resume"
    );
}

#[tokio::test]
async fn an_agent_resumes_no_starts_the_person_stopped_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let agent = unfenced(&shared);
    let mut link = carried(&shared, &carries()).await;
    let stopped = starts_ended(&json!({"stopped": {"newest": []}}));
    assert_eq!(
        starts_cross(&shared, &mut link, "stop", &[(0, "stop", "stopped")]).await,
        stopped,
        "the person stops wren's starts by name"
    );
    let refused = starts_ended(&json!({"unasked": {"why": NO_AGENTS_STOP}}));
    assert_eq!(
        crosses_no_link(&agent, &mut link, &of_wren("resume")).await,
        refused,
        "an agent's resume of them is taken to no link"
    );
    // An agent's stop over them finds them stopped, so it is kept as
    // no agent's word: the person's stop is the person's to lift.
    assert_eq!(
        starts_cross(
            &agent,
            &mut link,
            "stop",
            &[(1, "list", "stopped"), (2, "stop", "stopped")]
        )
        .await,
        stopped,
        "an agent's stop of starts stopped already is put to the link"
    );
    assert_eq!(
        crosses_no_link(&agent, &mut link, &of_wren("resume")).await,
        refused,
        "and gives the agent no resume of them"
    );
}

#[tokio::test]
async fn an_agent_resumes_no_starts_by_name_while_the_persons_stop_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let (person, agent) = (persons(&shared), unfenced(&shared));
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(
        starts(&person, "stop").await,
        stand(true),
        "the person's stop said here stands"
    );
    stopped_with_ours(&mut link, 0).await;
    assert_eq!(
        crosses_no_link(&agent, &mut link, &of_wren("resume")).await,
        starts_ended(&json!({"unasked": {"why":
            "skiff's stop of agents' starts, which the person said, stands and reaches wren, \
             and an agent lifts no stop the person laid; ask again once it is resumed"
        }})),
        "the person's stop is lifted on no machine by an agent's word"
    );
}

#[tokio::test]
async fn starts_an_agent_stopped_by_name_are_the_persons_once_the_person_says_a_word_of_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let agent = unfenced(&shared);
    let mut link = carried(&shared, &carries()).await;
    let stopped = starts_ended(&json!({"stopped": {"newest": []}}));
    assert_eq!(
        starts_cross(
            &agent,
            &mut link,
            "stop",
            &[(0, "list", "allowed"), (1, "stop", "stopped")]
        )
        .await,
        stopped,
        "an agent stops wren's starts by name"
    );
    // The person stops them by name too: from then the stop is the
    // person's, and no agent's to lift.
    assert_eq!(
        starts_cross(&shared, &mut link, "stop", &[(2, "stop", "stopped")]).await,
        stopped,
        "and the person stops them by name after it"
    );
    assert_eq!(
        crosses_no_link(&agent, &mut link, &of_wren("resume")).await,
        starts_ended(&json!({"unasked": {"why": NO_AGENTS_STOP}})),
        "the person's word stands over the agent's"
    );
}

#[tokio::test]
async fn a_word_an_agent_says_of_a_machine_by_name_is_said_in_the_log_as_an_agents() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let (person, agent) = (persons(&shared), unfenced(&shared));
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(
        starts(&person, "stop").await,
        stand(true),
        "the person's stop said here stands"
    );
    stopped_with_ours(&mut link, 0).await;
    // Wren's starts are found allowed again, as of a machine begun
    // anew since, and the agent stops them by name.
    let before = crate::lines::said().len();
    assert_eq!(
        starts_cross(
            &agent,
            &mut link,
            "stop",
            &[(2, "list", "allowed"), (3, "stop", "stopped")]
        )
        .await,
        starts_ended(&json!({"stopped": {"newest": []}})),
        "an agent stops by name the starts it finds allowed"
    );
    let said: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    assert!(
        said.iter().any(|line| line
            == "starts of wren are an unfenced agent's by name while skiff's stop stands: \
                neither it nor its resume asks wren anything more"),
        "the log says whose word it was: {said:?}"
    );
}

#[tokio::test]
async fn an_agent_shown_unfenced_has_a_stops_record_kept_and_dropped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let agent = unfenced(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(
        record_crosses(&agent, &mut link, (0, &keep("stop-1")), "kept").await,
        record_ended(&json!("kept")),
        "a record is kept on wren at the agent's word"
    );
    assert_eq!(
        record_crosses(
            &agent,
            &mut link,
            (1, &json!({"drop": "stop-1"})),
            "dropped"
        )
        .await,
        record_ended(&json!("dropped")),
        "and the record an agent's word kept is dropped at an agent's"
    );
    let drop_again = json!({"Stops": {"machine": "wren", "act": {"drop": "stop-1"}}});
    assert_eq!(
        crosses_no_link(&agent, &mut link, &drop_again).await,
        no_agents_record(),
        "once dropped, no agent's record of that id stands to drop"
    );
}

#[tokio::test]
async fn an_agent_drops_and_writes_over_no_record_the_person_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let agent = unfenced(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(
        record_crosses(&shared, &mut link, (0, &keep("stop-1")), "kept").await,
        record_ended(&json!("kept")),
        "the person keeps a record on wren"
    );
    let over = json!({"Stops": {"machine": "wren", "act": keep("stop-1")}});
    assert_eq!(
        crosses_no_link(&agent, &mut link, &over).await,
        record_ended(&json!({"unasked": {"why":
            "skiff keeps the person's word as what kept that record on wren, and an agent \
             writes over no stop the person laid; keep it under another id"
        }})),
        "an agent keeps no copy over it, which could say the stop resumed"
    );
    let dropped = json!({"Stops": {"machine": "wren", "act": {"drop": "stop-1"}}});
    assert_eq!(
        crosses_no_link(&agent, &mut link, &dropped).await,
        no_agents_record(),
        "and drops it not"
    );
    // A record an agent kept is the person's once the person keeps
    // one of its id.
    assert_eq!(
        record_crosses(&agent, &mut link, (1, &keep("stop-2")), "kept").await,
        record_ended(&json!("kept")),
        "an agent keeps a record of its own on wren"
    );
    assert_eq!(
        record_crosses(&shared, &mut link, (2, &keep("stop-2")), "kept").await,
        record_ended(&json!("kept")),
        "and the person keeps one of that id over it"
    );
    let dropped = json!({"Stops": {"machine": "wren", "act": {"drop": "stop-2"}}});
    assert_eq!(
        crosses_no_link(&agent, &mut link, &dropped).await,
        no_agents_record(),
        "the person's word stands over the agent's"
    );
}

// A session on a worker machine has no node socket of its own
// account, so its node hands its ask up the link to the machine that
// made it, and the end of that link hands it to this node saying the
// worker it came from. It is taken as an agent's whoever the end
// runs as: it lists first, its word is kept as an agent's, and it
// lifts no stop the person laid.
#[tokio::test]
async fn a_worker_machines_ask_of_a_machines_starts_is_taken_as_an_agents() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let mut link = carried(&shared, &carries()).await;
    let stopped = starts_ended(&json!({"stopped": {"newest": []}}));
    assert_eq!(
        asked_crosses(
            &shared,
            &mut link,
            &of_wren_for_tern("stop"),
            &[(0, "list", "allowed"), (1, "stop", "stopped")]
        )
        .await,
        stopped,
        "wren's starts, found allowed, are stopped for the session on tern"
    );
    assert_eq!(
        asked_crosses(
            &shared,
            &mut link,
            &of_wren_for_tern("resume"),
            &[(2, "resume", "allowed")]
        )
        .await,
        starts_ended(&json!({"allowed": {"newest": []}})),
        "and what its word stopped its word lets go"
    );
    assert_eq!(
        starts_cross(&shared, &mut link, "stop", &[(3, "stop", "stopped")]).await,
        stopped,
        "the person stops wren's starts by name"
    );
    assert_eq!(
        crosses_no_link(&shared, &mut link, &of_wren_for_tern("resume")).await,
        starts_ended(&json!({"unasked": {"why": NO_AGENTS_STOP}})),
        "a stop the person laid is lifted for no session on a worker machine"
    );
}

// What says a worker machine asked is the end of this machine's link
// with it, which hands on only what a worker it dialled asks. An
// asker that says a machine it comes from and isn't proved a
// link's end is taken for none.
#[tokio::test]
async fn a_worker_machines_ask_of_a_machines_starts_is_taken_from_a_links_end_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let mut link = carried(&shared, &carries()).await;
    // As its node reads an asker where no person works, and nothing
    // shows this one a link's end.
    let mut unshown = shared.clone();
    unshown.processes = Arc::new(Processes::Folder(dir.path().join("proc")).unattended());
    for act in ["stop", "list", "resume"] {
        assert_eq!(
            crosses_no_link(&unshown, &mut link, &of_wren_for_tern(act)).await,
            starts_ended(&json!({"refused": {"why":
                "skiff takes a worker machine's ask of another machine's starts only from \
                 the end of its link with that worker, and this asker isn't proved that \
                 end; ask from a session on the worker machine"
            }})),
            "an asker no link's end is refused to {act} them, and wren asked nothing"
        );
    }
}
