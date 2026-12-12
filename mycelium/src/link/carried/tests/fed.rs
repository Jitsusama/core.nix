//! A fed run asked of a machine over a link that machine dialled:
//! such a link carries no run's input yet, so the node's end of it
//! answers the run itself and the link is handed nothing.

use super::*;

// A lead's ruling of 12 December 2026 (f86dc781): a link a machine
// dialled carries a run's input a head after the link a node dials
// does. Until then a fed run for a machine reached so is answered
// before the link hears of it, so nothing starts there unfed.
#[tokio::test]
async fn a_fed_run_for_a_machine_that_dialled_in_is_answered_here_and_its_link_handed_nothing() {
    let folder = tempfile::tempdir().expect("a folder");
    let NodeEnd {
        node,
        writing,
        mut asked,
        ..
    } = link_asking(folder.path()).await;
    let asks = Asks::default();
    let newest = older_than(&[]);
    let carrying = tokio::spawn({
        let asks = asks.clone();
        async move {
            let taking = |_| Err("this node takes nothing handed".to_owned());
            to_link(&asks, ("tern", newest), node, writing, taking).await;
        }
    });
    let asking = tokio::spawn({
        let asks = asks.clone();
        async move {
            // Asked once the node reaches tern through the link.
            while asks.there("tern").is_none() {
                tokio::task::yield_now().await;
            }
            let (_feeder, pieces) = crate::run::fed::pieces();
            let plain = a_run();
            let fed = crate::run::fed::asked(plain.work, None, vec!["cat".to_owned()], 3);
            asks.run_fed("tern", fed, Some(pieces)).await.map(drop)
        }
    });
    let refused = tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("the run is answered in time")
        .expect("the asker runs");
    assert_eq!(
        refused,
        Err("a link the other machine dialled carries no run's input".to_owned()),
        "the node's end of the link answers it, in the words its node reads"
    );
    assert!(
        asked.try_recv().is_err(),
        "the link was handed a run whose input it can't carry"
    );
    carrying.abort();
}
