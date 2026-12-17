//! The fence a sprout asks for at the node's own socket: the strict
//! one alone, and only of an agent's sprout, whose start then
//! declares it, so the node begins it as a strict agent's whatever
//! fence its asker runs in. Any other fence is refused in the words
//! a worker socket refuses it in, whoever asks, and the person's own
//! sprout that asks for the strict one is refused too, since the
//! node begins the person's starts in no fence: each refusal is
//! answered and said in one line of the log. Each ask is read from
//! JSON, as the socket reads one, and skiff is asked by whom the
//! case says.

use super::*;
use crate::declared::Kind;

/// What skiff says of a sprout asking for a fence that is not the
/// strict one, whole.
const NO_LOOSER: &str = "skiff starts a sprout in the strict fence or in its asker's, never a \
                         looser one, so nothing was started: ask again with --fence strict or \
                         without the option";

/// What skiff says of the person's own sprout asking for the strict
/// fence, whole.
const NOT_THE_PERSONS: &str = "skiff starts the person's own sprout in no fence, so one that \
                               asks for the strict fence was started nowhere: ask again \
                               without --fence, or ask from a cell's session, whose sprout it \
                               starts strictly";

/// A sprout on skiff that begins with no repository, saying `fence`
/// where one is given, read as the node's own socket reads it.
fn asking_for(dir: &Path, fence: Option<&str>) -> Sprout {
    let mut asked = serde_json::to_value(sprout_on_skiff(dir)).expect("a sprout is JSON");
    asked["folder"] = json!("none");
    if let Some(fence) = fence {
        asked["fence"] = json!(fence);
    }
    serde_json::from_value(asked).expect("a sprout may say the fence it asks for")
}

/// Why skiff, asked by `by`, refuses the sprout that asks for
/// `fence`, and what its log says of it.
async fn refused_and_said(by: By, fence: &'static str) -> (String, String) {
    let asked = |dir: &Path| asking_for(dir, Some(fence));
    let (answered, said) = answered_and_said(by, asked).await;
    let Answer::Err(why) = answered else {
        panic!("a sprout of {by:?} asking for the fence {fence:?} is refused: {answered:?}");
    };
    (why, said)
}

// The node begins the person's own starts in no fence, so it can't
// begin his sprout strictly: one that asks for the strict fence is
// refused and told so, never begun looser than it asked.
#[tokio::test]
async fn the_persons_own_sprout_that_asks_for_the_strict_fence_is_refused_and_says_one_line() {
    let (why, said) = refused_and_said(By::Person, "strict").await;
    assert_eq!(
        why, NOT_THE_PERSONS,
        "he is told the node starts his own in no fence, and what to ask"
    );
    assert_eq!(
        said,
        format!("a sprout is refused at the node's socket: {NOT_THE_PERSONS}\n"),
        "the log says one line of it, the socket and those words"
    );
}

// A word that could loosen a lane is no word a sprout says, at this
// socket as at a worker's, so the person and an agent are each told
// the one fence a sprout asks for, in the same words.
#[tokio::test]
async fn a_sprout_that_asks_for_a_fence_other_than_the_strict_one_is_refused_whoever_asks() {
    for by in [By::Person, By::Agent(Kind::Fence)] {
        for other in ["fence", "none", ""] {
            let (why, said) = refused_and_said(by, other).await;
            assert_eq!(
                why, NO_LOOSER,
                "{by:?} asking for {other:?} is told the one fence a sprout asks for"
            );
            assert_eq!(
                said,
                format!("a sprout is refused at the node's socket: {NO_LOOSER}\n"),
                "the log says one line of {by:?} asking for {other:?}"
            );
        }
    }
}

/// Who skiff's book of starts says asked its newest start, once
/// skiff, asked by an agent in the agent fence, has answered a
/// sprout from the cell HARBOR that says `fence` where one is given.
async fn booked_as_asked_by(fence: Option<&str>) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Agent(Kind::Fence));
    let asked = Sprout {
        from: Some("HARBOR".to_owned()),
        ..asking_for(dir.path(), fence)
    };
    let sprouting = skiff.sprouted_within(asked, Duration::from_millis(20));
    let answered = tokio::time::timeout(PATIENCE, sprouting).await;
    assert!(
        answered.is_ok(),
        "skiff answers the sprout within the case's patience, saying {fence:?}"
    );
    begins_again::booked_last(dir.path())["by"].clone()
}

// An agent's sprout that asks for the strict fence declares it on
// its start, and the node raises who asks a start to the fence it
// declares: the book keeps it as a strict agent's, where the same
// sprout saying nothing is kept as its asker's.
#[tokio::test]
async fn an_agents_sprout_that_asks_for_the_strict_fence_is_booked_as_a_strict_agents() {
    assert_eq!(
        booked_as_asked_by(None).await,
        json!({"Agent": "fence"}),
        "a sprout that asks for no fence is begun as its asker's"
    );
    assert_eq!(
        booked_as_asked_by(Some("strict")).await,
        json!({"Agent": "strict"}),
        "one that asks for the strict fence is begun as a strict agent's"
    );
}
