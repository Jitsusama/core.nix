//! A piece of a fed run's input that isn't base64, said to the
//! process of a link the other machine dialled.

use super::*;

// A piece that isn't base64 carries no bytes to give the command,
// and only the asking node's own code can say one. Handed on as the
// input's end, it would have the command take what came before it
// for the whole. So the link lets its run go: its end hears the
// input stop with no end said, which stops the command there, and
// its node is told why for the run's asker, in words that say the
// command may have acted on what it read and name the link by the
// machine it reaches.
#[tokio::test]
async fn a_link_said_a_piece_that_isnt_base64_lets_its_run_go_and_says_why() {
    let folder = tempfile::tempdir().expect("a folder");
    let (mut end, mut pieces, ran) = taking_its_first_piece(folder.path()).await;
    let piece = Feed::Piece("YWJj".to_owned());
    write(&mut end.writing, &ToLink::Feed { feed: 7, piece })
        .await
        .expect("the node says a piece");
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(Some(Some(b"abc".to_vec()))),
        "the link's end takes the piece the node said"
    );
    let takes = from_link(&mut end.node).await;
    assert!(
        matches!(takes, FromLink::Fed { fed: 7 }),
        "the link says it takes one more once that one went: {takes:?}"
    );
    let piece = Feed::Piece("not base64!".to_owned());
    write(&mut end.writing, &ToLink::Feed { feed: 7, piece })
        .await
        .expect("the node says a piece that isn't base64");
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(None),
        "the input stops with no end said"
    );
    let stopped = from_link(&mut end.node).await;
    let wanted = format!(
        "the run was stopped before its input ended, and may have acted on what it read \
         till then: a piece of that input reached the link to tern that isn't base64, \
         which only the asking node's own code can make: {}",
        crate::acts::TELLS
    );
    assert!(
        matches!(&stopped, FromLink::Ran { ask: 7, ran: Ran::Failed(why) } if *why == wanted),
        "the link lets the run go and tells its node why, naming the machine the link \
         reaches: wanted {wanted:?}, was said {stopped:?}"
    );
    tokio::time::timeout(PATIENCE, ran.closed())
        .await
        .expect("the link's end hears the run let go");
}
