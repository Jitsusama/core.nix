//! A turn an ask made as a session took, given back: a turn is held
//! for as long as its ask is answered and no longer, so the turn of
//! an answer let go is the next ask's.

use super::as_session::{AS_SESSIONS_BUSY, asked_as, began};
use super::*;

// With the four reads asked as sessions taken a fifth is refused,
// and once one of the four is let go its turn is the next ask's.
// The reader sleeps past the case's end, so nothing but the answer
// let go frees a turn.
#[tokio::test]
async fn a_read_asked_as_a_session_let_go_gives_its_turn_to_the_next() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "sleep 30", &entry("e1"));
    began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
    let read = || asked_as(&node, "s-osprey-01", json!({"session": "s-tern-02"}));
    let mut answering = VecDeque::new();
    for nth in 1..=4 {
        let mut said = read().await;
        let first = next(&mut said).await;
        assert_eq!(first, entering(), "wanted read {nth} of the four answered");
        answering.push_back(said);
    }
    let mut fifth = read().await;
    assert_eq!(
        next(&mut fifth).await,
        json!({"Err": AS_SESSIONS_BUSY}),
        "wanted a fifth read refused while the four are answered"
    );

    drop(answering.pop_front());

    // Asked again every few milliseconds: nothing says a turn is
    // free.
    let taken = async {
        while next(&mut read().await).await != entering() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    (tokio::time::timeout(PATIENCE, taken).await)
        .expect("wanted the turn a read let go taken by the next read");
}
