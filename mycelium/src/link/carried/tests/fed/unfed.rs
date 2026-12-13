//! A run that doesn't say it is fed, asked with input of a machine
//! over a link that machine dialled.

use super::*;

// A run that doesn't say it is fed names no command to read input,
// so one that comes with input was made wrongly. What asks it
// answers it before the node's end of any link sees it, and the
// link is handed none.
#[tokio::test]
async fn a_run_that_doesnt_say_it_is_fed_and_comes_with_input_is_answered_here_and_handed_none() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (_feeder, pieces) = crate::run::fed::pieces();
    let refused = tokio::select! {
        biased;
        handed = link.heard() => panic!("the link is handed nothing of it: {handed}"),
        refused = asks.run_fed("tern", a_run(), Some(pieces)) => refused.map(drop),
    };
    assert_eq!(
        refused,
        Err(format!(
            "a run that does not say it is fed was asked of tern with input to feed it, so \
             nothing was asked of tern and nothing started: {}",
            crate::acts::TELLS
        )),
        "its asker is told that it came with input, and that nothing went"
    );
    let (handed, _said) = running(&asks, &mut link).await;
    assert_eq!(
        handed, 0,
        "the run took no number, so the link was handed nothing of it"
    );
}
