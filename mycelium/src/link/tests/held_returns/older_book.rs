//! An end that asks its node which holds its book names a cell as
//! starting, against a node from before that ask.

use super::started_elsewhere::{Book, book_node, hearing_kestrel, listed};
use super::*;

// An end may run against a node older than the ask, as a machine's
// does between a take of the one and of the other. That node answers
// as it answers any request it can't read, and the presence crosses
// all the same, with no list beside it: read once the refusal is
// taken and a keep has asked and been refused again.
#[tokio::test(start_paused = true)]
async fn a_node_older_than_the_ask_of_its_books_holds_holds_back_no_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let (_book, naming) = watch::channel(Book::Older);
    let (asked, _asks) = mpsc::unbounded_channel();
    book_node(&node, naming, asked);
    let (skiff, _ends) = hearing_kestrel(dir.path(), node);

    until(&skiff, |store| !store.presences().is_empty()).await;
    tokio::time::sleep(KEEP_EVERY + PATIENCE).await;
    assert!(
        !skiff.presences().is_empty(),
        "its presence stands through what its node refused"
    );
    assert!(
        listed(&skiff).is_null(),
        "with no list its node couldn't say"
    );
}
