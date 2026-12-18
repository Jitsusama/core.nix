//! The tests of an agents' machine's starts stopped, resumed or listed from
//! where the person works: the node there hands the ask to the link that
//! reaches that machine now, for the person and for no agent in a
//! fence, and that machine's node does it at the word of the machine
//! that made it and of nobody else. What an agent shown unfenced has
//! done is beside ([`super::machines_stopped::by_agents`]).
//!
//! The person stops agents starting sessions by a word said at the
//! node of the machine they work at, taken only from their own login.
//! An agents' machine has no such login, so agents on a machine went on
//! starting sessions there whatever the person had said where they work.

// The moves a node holds, asked by the end of its link with a
// machine it made.
mod moves_for;

use super::carried::{asks_to_carry, carried, handed, heard, said};
use super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::stops_asked::{NOT_SHOWN, home, home_asked_by};
use super::*;
use crate::declared::Kind;

/// A link to wren that says it carries an ask of an agents' machine's
/// starts.
fn carries() -> Value {
    json!({"Carry": {"machine": "wren", "reopens": true, "starts_of": true}})
}

/// An ask of wren's starts, as a client says it where the person
/// works.
fn of_wren(act: &str) -> Value {
    json!({"StartsOf": {"machine": "wren", "act": act}})
}

/// How an ask of wren's starts ended, as its asker hears it.
fn ended(how: &Value) -> Value {
    json!({"Ok": {"StartsOf": {"machine": "wren", "ended": how}}})
}

/// Skiff, an agents' machine [`MAKER`] made that no person works on, asked
/// by the end of a link, with its book of starts.
fn skiff_a_machine(dir: &Path) -> Shared<Memory> {
    let (mut machine, _) = a_machine(dir, Keeps::AsAWorker, false);
    machine.starts = Arc::new(starts::Starts::at(dir.join("starts.jsonl")));
    machine
}

/// How skiff says an ask of its starts ended, said as `said` says at
/// its socket: `ended` as JSON, or why it answered none.
async fn asked_of_starts(machine: &Shared<Memory>, said: Value) -> Result<Value, String> {
    let asked =
        serde_json::from_value(json!({"StartsOf": said})).map_err(|error| error.to_string());
    match answered(machine, asked).await {
        Answer::Ok(answer) => {
            let answer = serde_json::to_value(answer).expect("an answer is JSON");
            assert_eq!(answer["StartsOf"]["machine"], "skiff", "it names the room");
            Ok(answer["StartsOf"]["ended"].clone())
        }
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// The lines this test's thread said of an agents' machine's starts since
/// line `before`.
fn said_of_starts(before: usize) -> Vec<String> {
    let said = crate::lines::said().into_iter().skip(before);
    said.filter(|line| line.starts_with("starts ")).collect()
}

#[tokio::test]
async fn a_machines_starts_asked_where_the_person_works_cross_the_link_for_no_agent_in_a_fence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = home(dir.path(), By::Person);
    let (mut lines, mut writing) = carried(&shared, &carries()).await;
    for (ask, act, how) in [
        (0, "stop", json!({"stopped": {"newest": []}})),
        (1, "list", json!({"stopped": {"newest": []}})),
        (2, "resume", json!({"allowed": {"newest": []}})),
    ] {
        let asked = of_wren(act);
        let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
        assert_eq!(
            handed(&mut lines, &mut asking).await,
            json!({"ask": ask, "asked": {"StartsOf": act}}),
            "a link that says it carries an ask of a room's starts is handed it"
        );
        let there = ended(&how);
        said(&mut writing, &json!({"ask": ask, "reply": there.clone()})).await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(there),
            "and its asker hears how the room's starts stand"
        );
    }
    // What the machine refused is said as refused, in its words.
    let asked = of_wren("stop");
    let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
    let _ = handed(&mut lines, &mut asking).await;
    said(
        &mut writing,
        &json!({"ask": 3, "reply": {"Err": "wren's node couldn't be asked"}}),
    )
    .await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, asking).await,
        Ok(ended(
            &json!({"refused": {"why": "wren's node couldn't be asked"}})
        )),
    );
    // The ask of an agent that isn't shown unfenced crosses no link,
    // a list among them: it names the folders of the sessions begun
    // there. Nor does a strictly fenced agent's, whatever is shown.
    for (judged, shown, why) in [
        (Kind::Fence, false, NOT_SHOWN),
        (Kind::None, false, NOT_SHOWN),
        (Kind::Strict, true, "this asks as a strictly fenced agent"),
    ] {
        let agent = home_asked_by(dir.path(), By::Agent(judged), shown);
        let (mut lines, _writing) = carried(&agent, &carries()).await;
        for act in ["stop", "resume", "list"] {
            let asked = of_wren(act);
            let refused = tokio::select! {
                biased;
                handed = heard(&mut lines) => panic!("an agent's ask was handed on: {handed}"),
                refused = asks_to_carry(&agent, &asked) => refused,
            };
            assert_eq!(
                refused,
                ended(&json!({"unasked": {"why": format!(
                    "only the person or an unfenced agent has a machine's starts stopped, \
                     resumed or listed, and {why}; ask from a session begun outside every \
                     fence"
                )}})),
                "an agent the judge names {judged} is refused, and wren asked nothing"
            );
        }
    }
}

#[tokio::test]
async fn a_machines_starts_asked_of_a_machine_no_link_reaches_are_unreached_and_dial_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = home(dir.path(), By::Person);
    let before = crate::lines::said().len();
    let answered = tokio::time::timeout(PATIENCE, asks_to_carry(&shared, &of_wren("stop"))).await;
    assert_eq!(
        answered,
        Ok(ended(
            &json!({"unreached": {"why": "no link reaches wren now"}})
        )),
        "answered at once, and said apart from a room that refused"
    );
    let said: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    assert!(
        !said.iter().any(|line| line.contains("dial")),
        "and no link is dialled for it: {said:?}"
    );
}

#[tokio::test]
async fn a_machines_starts_asked_through_a_build_from_before_the_ask_are_too_old() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = home(dir.path(), By::Person);
    // This machine's own link process is from before the ask.
    let older = json!({"Carry": {"machine": "tern", "reopens": true, "stops": true}});
    let (mut lines, _writing) = carried(&shared, &older).await;
    let asked = json!({"StartsOf": {"machine": "tern", "act": "stop"}});
    let answered = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        answered = asks_to_carry(&shared, &asked) => answered,
    };
    assert_eq!(
        answered,
        json!({"Ok": {"StartsOf": {"machine": "tern", "ended": {"too-old": {
            "why": "tern's link here is too old to carry an ask of a room's starts"
        }}}}}),
        "the node answers the ask itself, and writes the link nothing"
    );
    // The machine's end of the link, or the machine's node, is.
    let (mut lines, mut writing) = carried(&shared, &carries()).await;
    for (ask, said_there, why) in [
        (
            0,
            "wren's mycelium is too old to stop, resume or list a room's starts",
            "wren's mycelium is too old to stop, resume or list a room's starts",
        ),
        (
            1,
            "not a request: unknown variant `StartsOf`, expected one of",
            "wren's node is from before the ask (not a request: unknown variant `StartsOf`, \
             expected one of)",
        ),
    ] {
        let asked = of_wren("stop");
        let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
        let _ = handed(&mut lines, &mut asking).await;
        said(
            &mut writing,
            &json!({"ask": ask, "reply": {"Err": said_there}}),
        )
        .await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(ended(&json!({"too-old": {"why": why}}))),
            "said apart from a refusal: the room's build is what stands in the way"
        );
    }
}

#[tokio::test]
async fn a_machines_starts_asked_over_a_link_that_drops_or_answers_amiss_are_unknown() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = home(dir.path(), By::Person);
    let (mut lines, mut writing) = carried(&shared, &carries()).await;
    // Answered by what is no ending of the ask: it says nothing of
    // the machine's starts, which may be stopped by then.
    let asked = of_wren("stop");
    let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
    let _ = handed(&mut lines, &mut asking).await;
    said(&mut writing, &json!({"ask": 0, "reply": {"Ok": "Present"}})).await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, asking).await,
        Ok(ended(&json!({"unknown": {"why":
            "wren answered something other than how its starts stand, so they may be \
             stopped or allowed or as they were"
        }}))),
        "never said refused, which would read as starts left as they were"
    );
    // The link goes with the ask on it, answered or not there.
    let asked = of_wren("resume");
    let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
    let _ = handed(&mut lines, &mut asking).await;
    drop((lines, writing));
    assert_eq!(
        tokio::time::timeout(PATIENCE, asking).await,
        Ok(ended(&json!({"unknown": {"why":
            "the link to wren dropped before it answered; it went to the link, so it may \
             still end there"
        }}))),
        "said apart from one no link took: whoever asked lists the room's starts to see"
    );
}

#[tokio::test]
async fn a_machines_starts_are_stopped_and_resumed_at_the_word_its_makers_link_hands_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_a_machine(dir.path());
    let before = crate::lines::said().len();
    let of_skiff = |act: &str| json!({"machine": "skiff", "act": act, "from": MAKER});
    assert_eq!(
        asked_of_starts(&machine, of_skiff("list")).await,
        Ok(json!({"allowed": {"newest": []}})),
        "a list says how they stand"
    );
    assert!(!machine.starts.stopped(), "and changes nothing");
    assert_eq!(
        asked_of_starts(&machine, of_skiff("stop")).await,
        Ok(json!({"stopped": {"newest": []}}))
    );
    assert!(
        machine.starts.stopped(),
        "agents' starts on the room are stopped"
    );
    assert_eq!(
        asked_of_starts(&machine, of_skiff("stop")).await,
        Ok(json!({"stopped": {"newest": []}})),
        "stopped again is stopped still"
    );
    assert_eq!(
        asked_of_starts(&machine, of_skiff("list")).await,
        Ok(json!({"stopped": {"newest": []}}))
    );
    assert_eq!(
        asked_of_starts(&machine, of_skiff("resume")).await,
        Ok(json!({"allowed": {"newest": []}}))
    );
    assert!(!machine.starts.stopped(), "and they are allowed again");
    let by = format!(
        "by pid 31, of an account it doesn't name, in \
         /user.slice/user-1000.slice/session-4.scope, for {MAKER}"
    );
    let said = said_of_starts(before);
    assert_eq!(
        (said.len(), said[2].clone(), said[3].clone()),
        (
            10,
            format!("starts asked of skiff: to stop, {by}"),
            format!("starts of skiff ended: stopped, asked {by}"),
        ),
        "each ask is logged with who asked, as the kernel says, and how it ended: {said:?}"
    );
    assert_eq!(
        (said[8].clone(), said[9].clone()),
        (
            format!("starts asked of skiff: to resume, {by}"),
            format!("starts of skiff ended: allowed, asked {by}"),
        ),
        "{said:?}"
    );
}

#[tokio::test]
async fn a_machines_starts_are_changed_and_listed_for_no_asker_but_its_makers_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_a_machine(dir.path());
    // An asker at the machine's own socket that hands on no machine's word:
    // told where to ask.
    for act in ["stop", "resume", "list"] {
        assert_eq!(
            asked_of_starts(&machine, json!({"machine": "skiff", "act": act})).await,
            Ok(json!({"not-its-maker": {"why": format!(
                "skiff stops, resumes and lists agents' starts asked of it by name only at \
                 the word of the machine that made it, which the end of its link with that \
                 machine hands on: ask at that machine, `mycelium starts {act} skiff`"
            )}})),
        );
    }
    // A machine beside it, by the end of its link.
    for act in ["stop", "list"] {
        assert_eq!(
            asked_of_starts(
                &machine,
                json!({"machine": "skiff", "act": act, "from": BESIDE})
            )
            .await,
            Ok(json!({"not-its-maker": {"why":
                "skiff stops, resumes and lists agents' starts asked of it by name only at \
                 the word of the machine that made it, handed on by the end of its link \
                 with that machine, and this asker isn't believed to hand on that machine's \
                 word"
            }})),
            "a room beside stops no starts here and is told of none"
        );
    }
    assert!(!machine.starts.stopped(), "none of them stopped anything");
    // A stop that stands is lifted for none of them either.
    machine.starts.stop().expect("the person's stop is laid");
    for said in [
        json!({"machine": "skiff", "act": "resume"}),
        json!({"machine": "skiff", "act": "resume", "from": BESIDE}),
    ] {
        let ended = asked_of_starts(&machine, said).await.expect("it answers");
        assert!(ended["not-its-maker"].is_object(), "{ended}");
    }
    assert!(machine.starts.stopped(), "the stop stands");
}

#[tokio::test]
async fn a_links_end_asks_of_its_own_machines_starts_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_a_machine(dir.path());
    let asked = serde_json::from_value(json!({"StartsOf": {
        "machine": "wren", "act": "stop", "from": MAKER
    }}))
    .map_err(|error| error.to_string());
    let Answer::Ok(answer) = answered(&machine, asked).await else {
        panic!("it answers how the ask ended");
    };
    assert_eq!(
        serde_json::to_value(answer).expect("an answer is JSON"),
        json!({"StartsOf": {"machine": "wren", "ended": {"refused": {"why":
            "a link's end asks of its own machine's starts alone, and this names another \
             than skiff"
        }}}}),
        "what a link's end hands on is passed to no third machine"
    );
    assert!(
        !machine.starts.stopped(),
        "and skiff's own stand as they were"
    );
}
