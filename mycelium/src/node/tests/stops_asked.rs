//! The tests of a stop's record asked where the person works: the
//! node there hands the ask to the link that reaches the machine now, for
//! the person and for no agent in a fence, dials nothing and waits for no
//! link, and tells each way the ask ends apart. What that machine's node
//! does with it is beside ([`super::stops`]), and so is what an agent shown
//! unfenced has kept and dropped ([`super::machines_stopped::by_agents`]).

use super::carried::{asks_to_carry, carried, handed, heard, node, said};
use super::stops::WORDS;
use super::*;
use crate::declared::Kind;

/// The node of the machine the person works at, its asker judged as
/// `by`.
pub(super) fn home(dir: &Path, by: By) -> Shared<Memory> {
    home_asked_by(dir, by, false)
}

/// The node of the machine the person works at, its asker judged as
/// `by`, and shown unfenced by the second reading where `unfenced`.
pub(super) fn home_asked_by(dir: &Path, by: By, unfenced: bool) -> Shared<Memory> {
    let mut shared = node(dir);
    shared.vouched = Some(Arc::new(Vouched {
        by,
        charged: None,
        unfenced: unfenced.then(|| vec![("s-osprey".to_owned(), Value::Null)]),
        sprouted_from: None,
    }));
    shared
}

/// What a refusal says of an agent the second reading doesn't show
/// unfenced.
pub(super) const NOT_SHOWN: &str = "the agent that asks isn't shown unfenced, by each session \
                                    claiming it and by the kernel";

#[tokio::test]
async fn a_stop_asked_of_a_machine_goes_to_the_link_that_is_up_and_from_no_agent_in_a_fence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = home(dir.path(), By::Person);
    let newer = json!({"Carry": {"machine": "wren", "reopens": true, "stops": true}});
    let (mut lines, mut writing) = carried(&shared, &newer).await;
    let record = json!({"id": "stop-1", "shadow": false, "words": WORDS});
    for (ask, act, ended) in [
        (0, json!({"keep": record}), "kept"),
        (1, json!({"drop": "stop-1"}), "dropped"),
    ] {
        let asked = json!({"Stops": {"machine": "wren", "act": act}});
        let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
        assert_eq!(
            handed(&mut lines, &mut asking).await,
            json!({"ask": ask, "asked": {"Stops": act}}),
            "a link that says it carries a stop's record is handed it as it was asked"
        );
        let there = json!({"Ok": {"Stops": {"machine": "wren", "ended": ended}}});
        said(&mut writing, &json!({"ask": ask, "reply": there.clone()})).await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(there),
            "and its asker hears how it ended there"
        );
    }
    // What the machine refused is said as refused, in its words.
    let asked = json!({"Stops": {"machine": "wren", "act": {"drop": "stop-1"}}});
    let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
    let _ = handed(&mut lines, &mut asking).await;
    said(
        &mut writing,
        &json!({"ask": 2, "reply": {"Err": "wren keeps none for this end"}}),
    )
    .await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, asking).await,
        Ok(
            json!({"Ok": {"Stops": {"machine": "wren", "ended": {"refused": {
                "why": "wren keeps none for this end"
            }}}}})
        ),
    );
    // The asker's finding, 10 December 2026: what asks reads
    // `refused` as the room having answered, so in reach. What this
    // node refuses with no link tried is said apart from it.
    let asked = json!({"Stops": {"machine": "wren", "act": {"drop": "../stop-1"}}});
    let unasked = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("what no room keeps was handed on: {handed}"),
        unasked = asks_to_carry(&shared, &asked) => unasked,
    };
    assert_eq!(
        unasked,
        json!({"Ok": {"Stops": {"machine": "wren", "ended": {"unasked": {
            "why": crate::stop_kept::NO_ID
        }}}}}),
        "an id no file is named by is refused here, and says nothing of the room"
    );
    // The ask of an agent that isn't shown unfenced crosses no link,
    // nor a strictly fenced agent's, whatever is shown of it.
    for (judged, shown, why) in [
        (Kind::Fence, false, NOT_SHOWN),
        (Kind::None, false, NOT_SHOWN),
        (Kind::Strict, true, "this asks as a strictly fenced agent"),
    ] {
        let agent = home_asked_by(dir.path(), By::Agent(judged), shown);
        let (mut lines, _writing) = carried(&agent, &newer).await;
        let asked = json!({"Stops": {"machine": "wren", "act": {"keep": record}}});
        let refused = tokio::select! {
            biased;
            handed = heard(&mut lines) => panic!("an agent's ask was handed on: {handed}"),
            refused = asks_to_carry(&agent, &asked) => refused,
        };
        assert_eq!(
            refused,
            json!({"Ok": {"Stops": {"machine": "wren", "ended": {"unasked": {"why": format!(
                "only the person or an unfenced agent has a stop's record kept or dropped \
                 on a machine, and {why}; ask from a session begun outside every fence"
            )}}}}}),
            "an agent the judge names {judged} is refused, and wren asked nothing"
        );
    }
}

#[tokio::test]
async fn a_stop_asked_of_a_machine_no_link_reaches_is_unreached_and_dials_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = home(dir.path(), By::Person);
    let before = crate::lines::said().len();
    let asked = json!({"Stops": {"machine": "wren", "act": {"drop": "stop-1"}}});
    let answered = tokio::time::timeout(PATIENCE, asks_to_carry(&shared, &asked)).await;
    assert_eq!(
        answered,
        Ok(
            json!({"Ok": {"Stops": {"machine": "wren", "ended": {"unreached": {
                "why": "no link reaches wren now"
            }}}}})
        ),
        "answered at once: whoever asked holds the stop, and asks again"
    );
    let said: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    assert!(
        !said.iter().any(|line| line.contains("dial")),
        "and no link is dialled for it: {said:?}"
    );
}

#[tokio::test]
async fn a_stop_asked_through_a_build_from_before_the_ask_is_too_old() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = home(dir.path(), By::Person);
    // This machine's own link process is from before the ask.
    let older = json!({"Carry": {"machine": "tern", "reopens": true, "stays": true}});
    let (mut lines, _writing) = carried(&shared, &older).await;
    let asked = json!({"Stops": {"machine": "tern", "act": {"drop": "stop-1"}}});
    let answered = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        answered = asks_to_carry(&shared, &asked) => answered,
    };
    assert_eq!(
        answered,
        json!({"Ok": {"Stops": {"machine": "tern", "ended": {"too-old": {
            "why": "tern's link here is too old to carry a stop's record"
        }}}}}),
        "the node answers the ask itself, and writes the link nothing"
    );
    // The machine's end of the link, or the machine's node, is.
    let newer = json!({"Carry": {"machine": "wren", "reopens": true, "stops": true}});
    let (mut lines, mut writing) = carried(&shared, &newer).await;
    // Each says whose build it is first: what asks keeps only the
    // start of the line.
    for (ask, said_there, why) in [
        (
            0,
            "wren's mycelium is too old to keep or drop a stop's record",
            "wren's mycelium is too old to keep or drop a stop's record",
        ),
        (
            1,
            "not a request: unknown variant `Stops`, expected one of",
            "wren's node is from before the ask (not a request: unknown variant `Stops`, \
             expected one of)",
        ),
    ] {
        let asked = json!({"Stops": {"machine": "wren", "act": {"drop": "stop-1"}}});
        let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
        let _ = handed(&mut lines, &mut asking).await;
        said(
            &mut writing,
            &json!({"ask": ask, "reply": {"Err": said_there}}),
        )
        .await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(json!({"Ok": {"Stops": {"machine": "wren", "ended": {"too-old": {"why": why}}}}})),
            "said apart from a refusal, so whoever asked falls back"
        );
    }
}

#[tokio::test]
async fn a_stop_put_to_a_link_that_drops_before_it_answers_is_unknown() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = home(dir.path(), By::Person);
    let newer = json!({"Carry": {"machine": "wren", "reopens": true, "stops": true}});
    let (mut lines, writing) = carried(&shared, &newer).await;
    let asked = json!({"Stops": {"machine": "wren", "act": {"keep": {"id": "stop-1"}}}});
    let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
    let _ = handed(&mut lines, &mut asking).await;
    // The link goes with the ask on it, answered or not there.
    drop((lines, writing));
    assert_eq!(
        tokio::time::timeout(PATIENCE, asking).await,
        Ok(
            json!({"Ok": {"Stops": {"machine": "wren", "ended": {"unknown": {"why":
                "the link to wren dropped before it answered; it went to the link, so it may \
                 still end there"
            }}}}})
        ),
        "said apart from one no link took: it may have been kept there, so whoever \
         asked owes the room its drop"
    );
}

// What the machine answers that is no ending of the ask says nothing of its
// record, which may be kept by then: said `refused`, whoever asked would
// read it as a record left as it was.
#[tokio::test]
async fn a_stop_answered_by_what_is_no_ending_of_it_is_unknown_and_never_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = home(dir.path(), By::Person);
    let newer = json!({"Carry": {"machine": "wren", "reopens": true, "stops": true}});
    let (mut lines, mut writing) = carried(&shared, &newer).await;
    let asked = json!({"Stops": {"machine": "wren", "act": {"keep": {"id": "stop-1"}}}});
    let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
    let _ = handed(&mut lines, &mut asking).await;
    said(&mut writing, &json!({"ask": 0, "reply": {"Ok": "Present"}})).await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, asking).await,
        Ok(
            json!({"Ok": {"Stops": {"machine": "wren", "ended": {"unknown": {"why":
                "wren answered something other than how a stop's record ended, so its \
                 record may be kept or dropped or as it was"
            }}}}})
        ),
        "whoever asked asks again, and owes the room its resume until it is answered"
    );
}

// Whatever else is asked of a machine at rest dials it first and
// waits for its link. A stop does neither: a machine at rest has
// nothing on it for a stop to hold, a stop said for every machine would
// dial every machine at rest at once, and whoever asked asks again.
#[tokio::test(start_paused = true)]
async fn a_stop_asked_of_a_machine_at_rest_dials_it_not_and_waits_for_no_link() {
    use crate::link::at_rest::AtRest;
    use crate::link::starts::{Asks, Unsent};
    use crate::stop_kept::Act;

    let at_rest = AtRest::default();
    at_rest.ask("wren", "nothing is on it, and a room beside names it");
    at_rest.taken("wren", 7).expect("wren is at rest");
    let asks = Asks::default().resting(at_rest.clone());

    let began = tokio::time::Instant::now();
    let ended = asks.stops("wren", Act::Drop("stop-1".to_owned())).await;
    assert_eq!(
        ended,
        Err(Unsent {
            why: "no link reaches wren now".to_owned(),
            sent: false,
        }),
        "answered as of any machine no link reaches, and as an ask that went nowhere"
    );
    assert!(
        at_rest.of_machine("wren").is_some(),
        "wren is at rest still: the ask dialled nothing"
    );
    assert_eq!(began.elapsed(), Duration::ZERO, "and it waited for no link");
}
