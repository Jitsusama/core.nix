//! A fed run asked of a machine over a link that machine dialled:
//! its input goes from the node to the link's process a piece a
//! line, each only against that process's word that it takes one,
//! and a link from before that word is handed none.

use super::*;

use crate::run::fed::Feed;

mod not_base64;
mod unfed;
mod untaken;

/// What a link says it carries that carries a run and a run's input.
fn feeding() -> Carries {
    Carries::of([(Newer::Run, true), (Newer::Feeds, true)])
}

/// What a link says it carries that carries a run and is from
/// before the word that it carries a run's input.
fn before_the_word() -> Carries {
    Carries::of([(Newer::Run, true)])
}

/// A run fed three bytes through `cat`, as a node asks it of
/// another machine.
fn a_fed_run() -> Run {
    crate::run::fed::asked(a_run().work, None, vec!["cat".to_owned()], 3)
}

/// What the asker of a run hears of it once its link answered.
type Asking = tokio::task::JoinHandle<Result<mpsc::Receiver<Ran>, String>>;

/// Asks tern to run [`a_fed_run`] through `asks`, fed `pieces`, and
/// answers the number the node handed it to `link` under, which the
/// link hasn't answered, and its asker waiting on that answer.
async fn fed_handed(
    asks: &Asks,
    link: &mut Link,
    pieces: crate::run::fed::Pieces,
) -> (u64, Asking) {
    let asking = tokio::spawn({
        let asks = asks.clone();
        async move { asks.run_fed("tern", a_fed_run(), Some(pieces)).await }
    });
    let crossed = link.heard().await;
    let Ok(ToLink::Handed(handed)) = serde_json::from_str(&crossed) else {
        panic!("the node handed what isn't an ask: {crossed}");
    };
    let Handed {
        ask,
        asked: Carried::Run(run),
        ..
    } = *handed
    else {
        panic!("the node handed what isn't a run: {crossed}");
    };
    assert_eq!(
        run.fed.map(|fed| (fed.command, fed.bytes)),
        Some((vec!["cat".to_owned()], 3)),
        "the run crosses saying what it is fed: {crossed}"
    );
    (ask, asking)
}

/// The link answers the run the node handed it as `ask` that tern
/// runs it, and what the run says is what `asking` hears.
async fn answered_running(link: &mut Link, ask: u64, asking: Asking) -> mpsc::Receiver<Ran> {
    let machine = "tern".to_owned();
    let reply = Ok(Response::Running { machine });
    link.say(&FromLink::Answered(Answered { ask, reply })).await;
    asking
        .await
        .expect("the asker runs")
        .expect("the link runs it")
}

/// Asks tern to run [`a_fed_run`] through `asks`, fed `pieces`, and
/// answers the number the node handed it to `link` under, once the
/// link said it runs, and what it says.
async fn fed_running(
    asks: &Asks,
    link: &mut Link,
    pieces: crate::run::fed::Pieces,
) -> (u64, mpsc::Receiver<Ran>) {
    let (ask, asking) = fed_handed(asks, link, pieces).await;
    (ask, answered_running(link, ask, asking).await)
}

/// The line that `piece`, a piece of a run's input as base64,
/// crosses to a link on for the run handed it as `ask`.
fn a_piece_of(ask: u64, piece: &str) -> String {
    format!(r#"{{"feed":{ask},"piece":{{"Piece":"{piece}"}}}}"#)
}

/// Has a plain run asked of tern through `asks` twice over, each
/// handed `link` and answered: nothing else was written the link
/// meanwhile, since the next line it heard each time was that run,
/// under the next two numbers after `ask`. Answers what those runs
/// say, since a run whose asker lets go is said so to the link.
async fn nothing_crosses_before_two_runs(
    asks: &Asks,
    link: &mut Link,
    ask: u64,
) -> Vec<mpsc::Receiver<Ran>> {
    let mut kept = Vec::new();
    for next in [ask + 1, ask + 2] {
        let (handed, said) = running(asks, link).await;
        assert_eq!(handed, next, "the next line the link heard was a plain run");
        kept.push(said);
    }
    kept
}

// A link's process from before the word can't read the line a piece
// comes on and would end its connection on it, with every ask and
// lend it carries, so its node answers a fed run itself.
#[tokio::test]
async fn a_fed_run_for_a_link_that_doesnt_say_it_feeds_one_is_answered_here_and_handed_none() {
    let said = serde_json::to_string(&carries("tern", false)).expect("a carry is said");
    assert!(
        said.contains(",\"feeds\":true"),
        "a link that carries a run's input says so: {said}"
    );
    let said = said.replace(",\"feeds\":true", "");
    assert!(
        matches!(
            serde_json::from_str::<Request>(&said),
            Ok(Request::Carry(carry)) if !carry.says(Newer::Feeds)
        ),
        "a link that doesn't say it carries one carries none: {said}"
    );
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, before_the_word()).await;
    let (_feeder, pieces) = crate::run::fed::pieces();
    let refused = tokio::time::timeout(PATIENCE, asks.run_fed("tern", a_fed_run(), Some(pieces)))
        .await
        .expect("the run is answered in time")
        .map(drop);
    assert_eq!(
        refused,
        Err(crate::run::fed::FROM_AN_OLDER_LINK.to_owned()),
        "the node's end of the link answers it, in the words its node reads for it"
    );
    let (handed, _said) = running(&asks, &mut link).await;
    assert_eq!(
        handed, 0,
        "the fed run took no number, so the link was handed nothing of it"
    );
}

// A run that says it is fed and comes with no input has nothing to
// feed it. Handed on, the link's process would make it somewhere
// for input to come, say it takes a piece and wait on one that
// never comes, so what asks it answers it before the node's end of
// any link sees it, and the link is handed none. An ask left with
// no answer ends this by the link's read, whose words name the node.
#[tokio::test]
async fn a_run_that_says_it_is_fed_and_comes_with_no_input_is_answered_here_and_handed_none() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let refused = tokio::select! {
        biased;
        handed = link.heard() => panic!("the link is handed nothing of it: {handed}"),
        refused = asks.run_fed("tern", a_fed_run(), None) => refused.map(drop),
    };
    assert_eq!(
        refused,
        Err(format!(
            "a run that says it is fed was asked of tern with no input to feed it, so nothing \
             was asked of tern and nothing started: {}",
            crate::acts::TELLS
        )),
        "its asker is told that it came with no input, and that nothing went"
    );
    let (handed, _said) = running(&asks, &mut link).await;
    assert_eq!(
        handed, 0,
        "the fed run took no number, so the link was handed nothing of it"
    );
}

// One piece at most is on its way to the link's process: the node
// says the first only once the link says it takes one, and each
// after it only against that word again.
#[tokio::test]
async fn a_fed_run_crosses_to_a_link_that_feeds_one_and_each_piece_only_against_its_word() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (feeder, pieces) = crate::run::fed::pieces();
    let (ask, _said) = fed_running(&asks, &mut link, pieces).await;
    feeder
        .send(Some(b"abc".to_vec()))
        .await
        .expect("the node keeps its asker's piece");
    let _first = nothing_crosses_before_two_runs(&asks, &mut link, ask).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    assert_eq!(
        link.heard().await,
        format!(r#"{{"feed":{ask},"piece":{{"Piece":"YWJj"}}}}"#),
        "the piece crosses once the link said it takes one"
    );
    feeder
        .send(None)
        .await
        .expect("the node keeps its asker's end");
    let _second = nothing_crosses_before_two_runs(&asks, &mut link, ask + 2).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    assert_eq!(
        link.heard().await,
        format!(r#"{{"feed":{ask},"piece":"End"}}"#),
        "the end crosses against the link's next word"
    );
}

// A link that says twice over that it takes a piece of a run that
// ended is said none: the feeding of a run goes as the run does.
#[tokio::test]
async fn a_fed_run_that_ended_is_said_no_piece_more_whatever_its_link_says_it_takes() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (feeder, pieces) = crate::run::fed::pieces();
    let (ask, mut said) = fed_running(&asks, &mut link, pieces).await;
    let ran = Ran::Exited(0);
    link.say(&FromLink::Ran { ask, ran }).await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, said.recv()).await,
        Ok(Some(Ran::Exited(0))),
        "its asker hears it ended"
    );
    // Its asker may have nowhere left to put it.
    let _ = feeder.send(Some(b"abc".to_vec())).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    let _first = nothing_crosses_before_two_runs(&asks, &mut link, ask).await;
}

// A link may say it takes a piece just as its run ends, so the node
// reads that word and the end before it turns to the piece the
// word asked for. The run it was for no longer stands by then: the
// piece is written to no link, and where its asker's input came is
// let go.
#[tokio::test]
async fn a_piece_asked_for_just_before_its_run_ended_crosses_to_no_link() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (feeder, pieces) = crate::run::fed::pieces();
    let (ask, mut said) = fed_running(&asks, &mut link, pieces).await;
    feeder
        .send(Some(b"abc".to_vec()))
        .await
        .expect("the node keeps its asker's piece");
    // Both lines wait for the node before it reads either.
    link.say(&FromLink::Fed { fed: ask }).await;
    let ran = Ran::Exited(0);
    link.say(&FromLink::Ran { ask, ran }).await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, said.recv()).await,
        Ok(Some(Ran::Exited(0))),
        "its asker hears it ended"
    );
    assert_eq!(
        tokio::time::timeout(PATIENCE, feeder.closed()).await,
        Ok(()),
        "where its asker's input came is let go once the run ended"
    );
    let _first = nothing_crosses_before_two_runs(&asks, &mut link, ask).await;
}

// A link's process that dies under a run that is fed, having asked
// for a piece its node hasn't said yet, ends the node's end of its
// connection. The run's asker is told it was let go. What fed the
// link waits on its asker's next piece by then, and goes with the
// link all the same: where the input came is let go though its
// asker says no piece more, so nothing reads on for a run that is
// gone.
#[tokio::test]
async fn a_link_that_drops_under_a_fed_run_lets_its_asker_and_its_input_go_with_no_piece_more() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (feeder, pieces) = crate::run::fed::pieces();
    let (ask, mut said) = fed_running(&asks, &mut link, pieces).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    drop(link);
    assert_eq!(
        all_said(&mut said).await,
        [Ran::let_go("tern")],
        "its asker is told the run was let go, and nothing else of it"
    );
    assert_eq!(
        tokio::time::timeout(PATIENCE, feeder.closed()).await,
        Ok(()),
        "where its asker's input came is let go as the link drops, with no piece said"
    );
}

// A fed run that ends while its link awaits a piece its asker
// hasn't given is fed no more: what fed it waits on its asker by
// then, and goes with the run all the same, so where the input
// came is let go though its asker says no piece more. What feeds
// a run hears its turns end while it waits on a piece: one that
// waited on the piece alone would keep the input, and this would
// wait out its patience.
#[tokio::test]
async fn a_fed_run_that_ends_as_its_link_awaits_a_piece_lets_its_input_go_with_no_piece_more() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (feeder, pieces) = crate::run::fed::pieces();
    let (ask, mut said) = fed_running(&asks, &mut link, pieces).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    // The node has read the word by the time it hands these.
    let _first = nothing_crosses_before_two_runs(&asks, &mut link, ask).await;
    let ended = Ran::Exited(0);
    let ran = ended.clone();
    link.say(&FromLink::Ran { ask, ran }).await;
    let heard = tokio::time::timeout(PATIENCE, said.recv()).await;
    assert_eq!(heard, Ok(Some(ended)), "its asker hears the run ended");
    let let_go = tokio::time::timeout(PATIENCE, feeder.closed()).await;
    assert_eq!(
        let_go,
        Ok(()),
        "where its asker's input came is let go as the run ends, with no piece said"
    );
}

// An asker that hangs up on a fed run while its link awaits a piece
// has the link told the run is let go, and what fed it goes with
// the run: where the input came is let go, so nothing reads on for
// an asker that left. It is held as the case above is, by what
// feeds a run hearing its turns end while it waits on a piece.
#[tokio::test]
async fn a_fed_run_its_asker_lets_go_as_its_link_awaits_a_piece_lets_its_input_go() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (feeder, pieces) = crate::run::fed::pieces();
    let (ask, said) = fed_running(&asks, &mut link, pieces).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    // The node has read the word by the time it hands these.
    let _first = nothing_crosses_before_two_runs(&asks, &mut link, ask).await;
    drop(said);
    let told = link.heard().await;
    assert!(
        matches!(serde_json::from_str(&told), Ok(ToLink::Unrun { unrun }) if unrun == ask),
        "the link is told its asker let the run go: {told}"
    );
    assert_eq!(
        tokio::time::timeout(PATIENCE, feeder.closed()).await,
        Ok(()),
        "where its asker's input came is let go as its asker leaves, with no piece said"
    );
}

// A link says it takes a piece once, and again only as that piece
// leaves it. One that says so twice over while its asker has given
// no piece is said one piece: what feeds it had taken the first
// word and waited on its asker, and the second buys nothing. One
// said again after that piece went is the next turn to its node,
// which can't tell the two apart: the word names no piece.
#[tokio::test]
async fn a_link_that_says_twice_it_takes_a_piece_its_asker_hasnt_given_is_said_one() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (feeder, pieces) = crate::run::fed::pieces();
    let (ask, _said) = fed_running(&asks, &mut link, pieces).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    // The node has read the first word by the time it hands these.
    let _first = nothing_crosses_before_two_runs(&asks, &mut link, ask).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    let _second = nothing_crosses_before_two_runs(&asks, &mut link, ask + 2).await;
    feeder
        .send(Some(b"abc".to_vec()))
        .await
        .expect("the node keeps its asker's piece");
    assert_eq!(
        link.heard().await,
        a_piece_of(ask, "YWJj"),
        "the first piece crosses against the link's word"
    );
    feeder
        .send(Some(b"def".to_vec()))
        .await
        .expect("the node keeps its asker's next piece");
    let _third = nothing_crosses_before_two_runs(&asks, &mut link, ask + 4).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    assert_eq!(
        link.heard().await,
        a_piece_of(ask, "ZGVm"),
        "the next piece crosses only against the word said after the first went"
    );
}

// A run the link's end refuses has none of its input leave its
// node, and the node holds that itself: a link that says it takes
// a piece of a run it hasn't answered is said none, then or once
// it answers, until it says so again.
#[tokio::test]
async fn a_link_that_says_it_takes_a_piece_of_a_run_it_hasnt_answered_is_said_none() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (feeder, pieces) = crate::run::fed::pieces();
    feeder
        .send(Some(b"abc".to_vec()))
        .await
        .expect("its asker's piece waits for the run");
    let (ask, asking) = fed_handed(&asks, &mut link, pieces).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    let _first = nothing_crosses_before_two_runs(&asks, &mut link, ask).await;
    let _said = answered_running(&mut link, ask, asking).await;
    let _second = nothing_crosses_before_two_runs(&asks, &mut link, ask + 2).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    assert_eq!(
        link.heard().await,
        a_piece_of(ask, "YWJj"),
        "the piece crosses against the word the link says once it answered"
    );
}

// A link's process and its node may be of two builds, and each reads
// the other's line by its letters: the word a link takes a piece by
// is held here as it is written, since every other case reads it
// back through the type that wrote it.
#[test]
fn a_link_says_it_takes_a_piece_of_a_run_in_these_letters() {
    let said = serde_json::to_string(&FromLink::Fed { fed: 7 }).expect("a word is said");
    assert_eq!(said, r#"{"fed":7}"#, "the word as a link writes it");
    let read = serde_json::from_str::<FromLink>(r#"{"fed":7}"#);
    assert!(
        matches!(read, Ok(FromLink::Fed { fed: 7 })),
        "and as a node reads it: {read:?}"
    );
}

/// Hands the link at `writing` a run as `ask`, [`a_fed_run`] where
/// `fed`, and answers what the link asks its end for it with
/// `reply`, which is the next line the link writes its `node`.
/// Answers where the run's input comes at the link's end, where
/// the link gave it one.
async fn handed_a_run(
    (writing, node): (
        &mut tokio::net::unix::OwnedWriteHalf,
        &mut Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    ),
    asked: &mut mpsc::UnboundedReceiver<Ask>,
    (ask, fed): (u64, bool),
    reply: Reply,
) -> (Option<crate::run::fed::Pieces>, mpsc::Sender<Ran>) {
    let run = if fed { a_fed_run() } else { a_run() };
    let handed = ToLink::Handed(Box::new(Handed {
        ask,
        asked: Carried::Run(run),
        within: None,
    }));
    write(writing, &handed).await.expect("the node hands it");
    let Some(Ask {
        asked: Asked::Run(_, ran, pieces),
        answer,
        ..
    }) = tokio::time::timeout(PATIENCE, asked.recv())
        .await
        .expect("the link is asked in time")
    else {
        panic!("the link was asked what isn't a run");
    };
    answer.send(reply.clone()).expect("the link answers");
    let next = from_link(node).await;
    assert!(
        matches!(&next, FromLink::Answered(Answered { ask: of, reply: said })
            if *of == ask && *said == reply),
        "the run's answer crosses before any word of its input: {next:?}"
    );
    (pieces, ran)
}

/// A link's asking of its node in `folder`, once the node answered
/// that it carries.
async fn link_carried(folder: &Path) -> NodeEnd {
    let mut end = link_asking(folder).await;
    let said: Value = serde_json::from_str(&end.first).expect("a line of JSON");
    assert_eq!(
        (&said["Carry"]["machine"], &said["Carry"]["feeds"]),
        (&json!("tern"), &json!(true)),
        "the link says it carries a run's input for tern: {}",
        end.first
    );
    write(&mut end.writing, &Reply::Ok(Response::Carrying))
        .await
        .expect("the node answers");
    end
}

/// What the link's end answers a run it took to ask.
fn on_tern() -> Response {
    let machine = "tern".to_owned();
    Response::Running { machine }
}

/// A link asking its node in `folder`, handed [`a_fed_run`] as 7
/// that its end answered it runs, once the link said it takes the
/// first piece. Answers the link's asking, where the run's input
/// comes at the link's end, and where the run says.
async fn taking_its_first_piece(
    folder: &Path,
) -> (NodeEnd, crate::run::fed::Pieces, mpsc::Sender<Ran>) {
    let mut end = link_carried(folder).await;
    let (pieces, ran) = handed_a_run(
        (&mut end.writing, &mut end.node),
        &mut end.asked,
        (7, true),
        Ok(on_tern()),
    )
    .await;
    let pieces = pieces.expect("the link's end is asked a fed run with where its input comes");
    let takes = from_link(&mut end.node).await;
    assert!(
        matches!(takes, FromLink::Fed { fed: 7 }),
        "the link says it takes the first piece: {takes:?}"
    );
    (end, pieces, ran)
}

// The link's process takes one piece ahead of its end and no more:
// it says it takes the first once that end took the run to ask, and
// the next only once that end took the one before.
#[tokio::test]
async fn a_link_handed_a_fed_run_takes_a_piece_once_its_end_runs_it_and_one_more_as_each_goes() {
    let folder = tempfile::tempdir().expect("a folder");
    let (end, mut pieces, _ran) = taking_its_first_piece(folder.path()).await;
    let NodeEnd {
        mut node,
        mut writing,
        mut asked,
        ..
    } = end;
    let piece = Feed::Piece("YWJj".to_owned());
    write(&mut writing, &ToLink::Feed { feed: 7, piece })
        .await
        .expect("the node says the piece");
    // The piece waits for the link's end, and no word asks another.
    // That word would come by a task of its own, so it may follow
    // the first answer: it is looked for before the second too.
    an_update_is_answered_next(&mut writing, &mut node, &mut asked, 8).await;
    an_update_is_answered_next(&mut writing, &mut node, &mut asked, 9).await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(Some(Some(b"abc".to_vec()))),
        "the link's end takes the piece the node said"
    );
    let takes = from_link(&mut node).await;
    assert!(
        matches!(takes, FromLink::Fed { fed: 7 }),
        "the link says it takes one more once that one went: {takes:?}"
    );
    let piece = Feed::End;
    write(&mut writing, &ToLink::Feed { feed: 7, piece })
        .await
        .expect("the node says the end");
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(Some(None)),
        "the link's end hears the input ended"
    );
    // Its input ended, so the link asks for no more of it.
    an_update_is_answered_next(&mut writing, &mut node, &mut asked, 10).await;
}

// A node from before the word hands a link no fed run and reads no
// line that asks for a piece, so a link says that line of a run
// that is fed and of no other. And a run the link's end refused had
// none of its input leave its node: the link asks for no piece of
// it, and lets go where its input would have come.
#[tokio::test]
async fn a_link_asks_for_no_input_of_a_run_that_isnt_fed_nor_of_a_fed_run_its_end_refuses() {
    let folder = tempfile::tempdir().expect("a folder");
    let NodeEnd {
        mut node,
        mut writing,
        mut asked,
        ..
    } = link_carried(folder.path()).await;
    let ends = (&mut writing, &mut node);
    let (pieces, _plain) = handed_a_run(ends, &mut asked, (6, false), Ok(on_tern())).await;
    assert!(
        pieces.is_none(),
        "the link's end is asked a plain run with no input to come"
    );
    an_update_is_answered_next(&mut writing, &mut node, &mut asked, 7).await;
    let refused = Err("tern's end of the link is older than --input".to_owned());
    let ends = (&mut writing, &mut node);
    let (pieces, _ran) = handed_a_run(ends, &mut asked, (8, true), refused).await;
    let mut pieces = pieces.expect("the link's end is asked a fed run with where its input comes");
    an_update_is_answered_next(&mut writing, &mut node, &mut asked, 9).await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(None),
        "where its input would have come is let go, with nothing said on it"
    );
}

// An asker that hangs up lets its run go at the link, and what it
// was fed with it: the link's end hears the input stop short of its
// end, which stops the command there.
#[tokio::test]
async fn a_link_told_a_fed_run_is_let_go_lets_its_input_go_short_of_its_end() {
    let folder = tempfile::tempdir().expect("a folder");
    let (mut end, mut pieces, _ran) = taking_its_first_piece(folder.path()).await;
    write(&mut end.writing, &ToLink::Unrun { unrun: 7 })
        .await
        .expect("the node lets the run go");
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(None),
        "the input stops with no end said"
    );
}

// A node that starts again hangs up on its link's process, under a
// fed run too, with a piece asked for that can no longer come. The
// link's end hears the input stop short of its end, which stops the
// command there, as it does where the run's asker hangs up.
#[tokio::test]
async fn a_link_whose_node_hangs_up_under_a_fed_run_lets_its_input_go_short_of_its_end() {
    let folder = tempfile::tempdir().expect("a folder");
    let (end, mut pieces, _ran) = taking_its_first_piece(folder.path()).await;
    let NodeEnd {
        node,
        writing,
        asked: _asked,
        ..
    } = end;
    drop((writing, node));
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(None),
        "the input stops with no end said once the node's connection ended"
    );
}

/// Bytes that differ along their length, so a piece out of its
/// place, said twice or left out shows.
fn input_of(bytes: usize) -> Vec<u8> {
    (0..bytes)
        .map(|at| u8::try_from(at % 251).expect("under 251"))
        .collect()
}

// A link's process and its node are two programs, and what one
// writes the other reads: held here end to end, a node's end of a
// link handing a run's input to that link's own process over a
// socket, more than five mebibytes of it, which come at the link's
// end the same and in order, and then their end.
#[tokio::test]
async fn a_runs_input_crosses_whole_to_the_end_of_a_link_its_machine_dialled() {
    let folder = tempfile::tempdir().expect("a folder");
    let NodeEnd {
        first,
        node,
        writing,
        mut asked,
    } = link_asking(folder.path()).await;
    let request: Request = serde_json::from_str(&first).expect("a link's first line");
    let (machine, said) = Carries::asked(&request).expect("the link asks to carry");
    let (machine, asks) = (machine.to_owned(), Asks::default());
    let carrying = tokio::spawn({
        let asks = asks.clone();
        async move {
            let taking = |_| Err("this node takes nothing handed".to_owned());
            to_link(&asks, (&machine, said), node, writing, taking).await;
        }
    });
    let reached = async {
        while asks.there("tern").is_none() {
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(PATIENCE, reached)
        .await
        .expect("the node reaches tern through the link in time");
    let input = input_of(5 * 1024 * 1024 + 3);
    let bytes = u64::try_from(input.len()).expect("a count of bytes");
    let run = crate::run::fed::asked(a_run().work, None, vec!["cat".to_owned()], bytes);
    let (feeder, pieces) = crate::run::fed::pieces();
    let mut asking = tokio::spawn({
        let asks = asks.clone();
        async move { asks.run_fed("tern", run, Some(pieces)).await }
    });
    let at_the_end = async {
        tokio::select! {
            biased;
            asked = asked.recv() => asked,
            answered = &mut asking => {
                let answered = answered.map(|answered| answered.map(drop));
                panic!("the link's end was asked nothing: {answered:?}")
            }
        }
    };
    let Some(Ask {
        asked: Asked::Run(_, _ran, came),
        answer,
        ..
    }) = tokio::time::timeout(PATIENCE, at_the_end)
        .await
        .expect("the link's end is asked in time")
    else {
        panic!("the link's end was asked what isn't a run");
    };
    let mut came = came.expect("the link's end is asked a fed run with where its input comes");
    answer.send(Ok(on_tern())).expect("the link answers");
    let _said = asking
        .await
        .expect("the asker runs")
        .expect("the link runs it");
    let feeding = tokio::spawn({
        let input = input.clone();
        async move {
            for piece in input.chunks(crate::run::PIECE) {
                let kept = feeder.send(Some(piece.to_vec())).await;
                kept.expect("the node keeps its asker's piece");
            }
            feeder
                .send(None)
                .await
                .expect("the node keeps its asker's end");
        }
    });
    let mut read = Vec::with_capacity(input.len());
    let ended = loop {
        let next = tokio::time::timeout(PATIENCE, came.recv()).await;
        match next.expect("the next of its input comes in time") {
            Some(Some(piece)) => read.extend(piece),
            ended => break ended,
        }
    };
    assert_eq!(ended, Some(None), "its end is said after its last piece");
    assert!(
        read == input,
        "the same bytes in the same order: {} came of {}",
        read.len(),
        input.len()
    );
    feeding.await.expect("its asker fed it whole");
    carrying.abort();
}

// A node says a piece only against the link's word that it takes
// one, so the link's process holds one at most. A piece said with
// no word before it would be a second: the link lets its run go,
// and tells its node why for the run's asker, in words that say
// which end spoke out of turn: the node that asked, and not the end
// that runs the run, its link named by the machine it reaches. The
// run's answer names wren here, which a link to tern never says, so
// the words are held to name the link's machine and not the answer's.
#[tokio::test]
async fn a_link_said_a_piece_it_didnt_say_it_takes_lets_its_run_go_and_says_why() {
    let folder = tempfile::tempdir().expect("a folder");
    let NodeEnd {
        mut node,
        mut writing,
        mut asked,
        ..
    } = link_carried(folder.path()).await;
    let (_pieces, ran) = handed_a_run(
        (&mut writing, &mut node),
        &mut asked,
        (7, true),
        Ok(Response::Running {
            machine: "wren".to_owned(),
        }),
    )
    .await;
    let takes = from_link(&mut node).await;
    assert!(
        matches!(takes, FromLink::Fed { fed: 7 }),
        "the link says it takes the first piece: {takes:?}"
    );
    for piece in ["YWJj", "ZGVm"] {
        let piece = Feed::Piece(piece.to_owned());
        write(&mut writing, &ToLink::Feed { feed: 7, piece })
            .await
            .expect("the node says the piece");
    }
    let stopped = from_link(&mut node).await;
    let FromLink::Ran {
        ask: 7,
        ran: Ran::Failed(why),
    } = stopped
    else {
        panic!("the link says the run was stopped: {stopped:?}");
    };
    assert_eq!(
        why,
        format!(
            "the run was stopped: the node of the machine that asked it sent a piece of its \
             input to its link to tern before that link's process said it takes one: {}",
            crate::acts::TELLS
        ),
        "the link tells its node why, naming the machine the link reaches"
    );
    tokio::time::timeout(PATIENCE, ran.closed())
        .await
        .expect("the link's end hears the run let go");
}
