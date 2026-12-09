//! A rest asked of a machine while something is asked of it over its
//! link: no way takes it, so the link isn't dropped under what it
//! carries.

use super::*;

// VTE40Q on the head that lets links rest (b3aa3ba7): a rest is asked
// on what a look read, and a start placed after that reading lost its
// link under it, since the way that took the rest looked at nothing
// again. What is asked of a machine says so for as long as it is
// unanswered, and a rest asked meanwhile is taken back, said once.
#[test]
fn a_rest_asked_while_something_is_asked_of_the_machine_is_taken_by_no_way() {
    let at_rest = AtRest::default();
    let first = at_rest.asked_of("wren");
    let second = at_rest.asked_of("wren");

    assert!(at_rest.ask("wren", "nothing is on it"), "its rest is asked");
    assert_eq!(at_rest.taken("wren", 7), None, "and taken by no way");
    assert!(!at_rest.rests("wren"), "so it rests not");
    let line = "wren's link is not let rest: something is asked of it now";
    let said = crate::lines::said();
    assert_eq!(
        said.iter().filter(|one| *one == line).count(),
        1,
        "said once: {said:?}"
    );

    drop(first);
    assert!(at_rest.ask("wren", "nothing is on it"), "asked afresh");
    assert_eq!(at_rest.taken("wren", 8), None, "one ask stands yet");
    drop(second);
    assert!(at_rest.ask("wren", "nothing is on it"));
    let rest = at_rest
        .taken("wren", 9)
        .expect("nothing is asked of it now");
    assert_eq!(rest.since, 9);
    assert!(at_rest.rests("wren"), "and it rests");
    assert_eq!(
        at_rest.taken("gull", 9),
        None,
        "a machine nothing was asked of and no rest was asked of takes none"
    );
}

// Council 000019 on the head that keeps a rest honest (F1, F7, F11):
// the count was proved by hand, and nothing put an ask through the
// node's asks, so the one line that says an ask is asked could go,
// or let its word go at once, with every test green.
#[tokio::test]
async fn an_ask_put_to_a_machines_link_keeps_its_rest_untaken_until_it_ends() {
    let at_rest = AtRest::default();
    let asks = crate::link::starts::Asks::default().resting(at_rest.clone());
    // A link reaching wren that takes each ask and answers none.
    let there: crate::link::starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let (mut asked, reaching) = asks.reach("wren", there);
    let (took, mut taken) = tokio::sync::mpsc::unbounded_channel();
    let link = tokio::spawn(async move {
        let mut held = Vec::new();
        while let Some(ask) = asked.recv().await {
            let _ = took.send(());
            held.push(ask);
        }
        drop(reaching);
    });
    let asking = {
        let asks = asks.clone();
        tokio::spawn(async move { asks.stood("wren").await })
    };
    taken.recv().await.expect("the ask reaches its link");

    assert!(at_rest.ask("wren", "nothing is on it"), "its rest is asked");
    assert_eq!(at_rest.taken("wren", 7), None, "and taken by no way");
    assert!(!at_rest.rests("wren"), "under an ask unanswered");

    // The ask let go, as when its asker goes, says so no longer.
    asking.abort();
    let _ended = asking.await;
    assert!(at_rest.ask("wren", "nothing is on it"), "asked afresh");
    let rest = at_rest.taken("wren", 8);
    assert_eq!(rest.map(|rest| rest.since), Some(8), "it is taken");
    link.abort();
}
