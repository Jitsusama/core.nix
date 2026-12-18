//! A fed run's input across a link its asker's node dialled, so
//! what is pasted into a cell on another machine reaches it wherever
//! the cell is. The asking end says a piece only against the other
//! end's word that it takes one, the first too, so an end from before
//! the word, and a run the far node refuses, are sent none of the
//! input; the end that runs it takes a piece only in turn, writes
//! each to its node, and hangs up on that node, no end said, where
//! the link drops.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::*;
use crate::acts::TELLS;
use crate::link::asks::feeding::feeding;
use crate::run::fed::{self, Feed};

mod let_go;
mod unfed;
mod untaken;

/// A run of `cat` fed `bytes` bytes, as a node says one across a
/// link: its command beside its count, and none of its own.
fn fed_run(bytes: u64) -> Run {
    let plain = a_run();
    fed::asked(plain.work, None, vec!["cat".to_owned()], bytes)
}

/// A piece carrying `bytes`.
fn piece(bytes: &[u8]) -> Feed {
    Feed::Piece(STANDARD.encode(bytes))
}

/// Every frame skiff's end said up to the third of three steers
/// asked of tern through `asks`, each asked once the one before it
/// is heard. The link takes what waits on it in no order, and a
/// piece reaches it by a task of its own, so one that was on its way
/// as the first steer was asked may follow that steer: it is heard
/// before the third.
async fn heard_to_a_steer(asks: &starts::Asks, lines: &mut FarLines) -> Vec<Frame> {
    let mut heard = Vec::new();
    for _ in 0..3 {
        let steer = steer::Steer {
            address: "20KSI7".to_owned(),
            body: serde_json::Map::new(),
            checked: false,
        };
        let steering = tokio::spawn({
            let asks = asks.clone();
            async move { asks.steer("tern", steer).await }
        });
        heard.extend(heard_until(lines, |frame| matches!(frame, Frame::Steer { .. })).await);
        steering.abort();
    }
    heard
}

/// How many pieces of a run's input `heard` holds.
fn pieces_in(heard: &[Frame]) -> usize {
    let fed = |frame: &&Frame| matches!(frame, Frame::Feed { .. });
    heard.iter().filter(fed).count()
}

/// A fed run asked of tern through `asks`, its input `fed` a piece
/// at a time and then its end: its number once tern's end hears it,
/// every frame said up to a steer asked after it, and where what the
/// run says comes out.
async fn fed_run_tern_hears(
    asks: &starts::Asks,
    lines: &mut FarLines,
    fed: Vec<&'static [u8]>,
) -> (u64, Vec<Frame>, mpsc::Receiver<Ran>) {
    let (feeder, pieces) = fed::pieces();
    let long = fed.iter().map(|piece| piece.len() as u64).sum();
    tokio::spawn(async move {
        for piece in fed {
            // A run that ended takes no more.
            if feeder.send(Some(piece.to_vec())).await.is_err() {
                return;
            }
        }
        let _ = feeder.send(None).await;
    });
    let said = asks
        .run_fed("tern", fed_run(long), Some(pieces))
        .await
        .expect("the run is sent");
    let heard = heard_to_a_steer(asks, lines).await;
    let ran = heard.iter().find_map(|frame| match frame {
        Frame::Run { ask, .. } => Some(*ask),
        _ => None,
    });
    (ran.expect("the run crosses"), heard, said)
}

/// A fed run of `bytes` asked of tern through `asks`, its input the
/// case's own to give: its number once tern's end hears it, where
/// its asker gives each piece, and where what the run says comes
/// out.
async fn fed_run_its_case_feeds(
    asks: &starts::Asks,
    lines: &mut FarLines,
    bytes: u64,
) -> (u64, mpsc::Sender<Option<Vec<u8>>>, mpsc::Receiver<Ran>) {
    let (feeder, pieces) = fed::pieces();
    let asked = asks.run_fed("tern", fed_run(bytes), Some(pieces)).await;
    let said = asked.expect("the run is sent");
    let heard = heard_until(lines, |frame| matches!(frame, Frame::Run { .. })).await;
    match heard.last() {
        Some(Frame::Run { ask, .. }) => (*ask, feeder, said),
        _ => panic!("the run crosses: {heard:?}"),
    }
}

// Stop and wait, the first piece too. A piece crosses for each word
// that the other end takes one, and none without it, so a keep or a
// steer crosses between any two and one piece at most is on its way.
#[tokio::test]
async fn a_fed_runs_input_crosses_one_piece_for_each_word_that_one_is_taken_and_none_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let hello = realm("tern").hello();
    let (mut lines, mut far_writing) = skiff_asking_tern_as(dir.path(), hello, &asks).await;
    let input: Vec<&[u8]> = vec![b"one", b"two"];
    let (ask, heard, _said) = fed_run_tern_hears(&asks, &mut lines, input).await;
    assert_eq!(
        pieces_in(&heard),
        0,
        "no piece crosses before tern's end said it takes one: {heard:?}"
    );
    for feed in [piece(b"one"), piece(b"two"), Feed::End] {
        says(&mut far_writing, &[Frame::FeedTaken { ask }]).await;
        let crossed = heard_until(&mut lines, |frame| matches!(frame, Frame::Feed { .. })).await;
        assert_eq!(
            crossed.last(),
            Some(&Frame::Feed { ask, feed }),
            "the piece that crosses for the word is the next its asker gave"
        );
        let after = heard_to_a_steer(&asks, &mut lines).await;
        assert_eq!(
            pieces_in(&after),
            0,
            "and no second piece crosses for the one word: {after:?}"
        );
    }
    says(&mut far_writing, &[Frame::FeedTaken { ask }]).await;
    let heard = heard_to_a_steer(&asks, &mut lines).await;
    assert_eq!(
        pieces_in(&heard),
        0,
        "nothing crosses after the input's end: {heard:?}"
    );
}

// An end from before the word is asked nothing of a fed run. It
// would read no piece, log the first as a kind it doesn't know and
// carry on, the run left waiting on input that never came; so only
// its hello guards it.
#[tokio::test]
async fn an_end_from_before_the_word_is_asked_nothing_of_a_fed_run_and_its_asker_is_told_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let older = Hello {
        feeds: false,
        ..realm("tern").hello()
    };
    let (mut lines, _far_writing) = skiff_asking_tern_as(dir.path(), older, &asks).await;
    let (_feeder, pieces) = fed::pieces();
    let refused = asks.run_fed("tern", fed_run(3), Some(pieces)).await;
    assert_eq!(
        refused.map(drop),
        Err(format!(
            "tern's end of the link is older than --input, so nothing was started and none \
             of its input was sent: no call of mycelium's feeds a run there until tern runs \
             a newer build: {TELLS}"
        )),
        "its asker is told which end is older, and that nothing went"
    );
    let heard = heard_to_a_steer(&asks, &mut lines).await;
    let of_it = |frame: &&Frame| matches!(frame, Frame::Run { .. } | Frame::Feed { .. });
    assert_eq!(
        heard.iter().filter(of_it).count(),
        0,
        "no frame left for it: {heard:?}"
    );
}

// A run that says it is fed and comes with no input is asked of no
// end: the end that ran it would wait on input nothing here sends,
// so its asker is answered before a frame leaves. A run asked
// plainly is handed no input, so one that says it is fed is
// answered the same.
#[tokio::test]
async fn a_run_that_says_it_is_fed_and_comes_with_no_input_is_asked_of_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let hello = realm("tern").hello();
    let (mut lines, _far_writing) = skiff_asking_tern_as(dir.path(), hello, &asks).await;
    for refused in [
        asks.run_fed("tern", fed_run(3), None).await,
        asks.run("tern", fed_run(3)).await,
    ] {
        assert_eq!(
            refused.map(drop),
            Err(format!(
                "a run that says it is fed was asked of tern with no input to feed it, so \
                 nothing was asked of tern and nothing started: {TELLS}"
            )),
            "its asker is told that it came with no input, and that nothing went"
        );
    }
    let heard = heard_to_a_steer(&asks, &mut lines).await;
    let of_it = |frame: &&Frame| matches!(frame, Frame::Run { .. } | Frame::Feed { .. });
    assert_eq!(
        heard.iter().filter(of_it).count(),
        0,
        "no frame left for it: {heard:?}"
    );
}

// A run the far end answers as refused ends before that end ever
// said it takes a piece, so none of its input was sent, and a word
// that one is taken, come late, sends none either.
#[tokio::test]
async fn a_fed_run_the_far_end_refuses_was_sent_none_of_its_input() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let hello = realm("tern").hello();
    let (mut lines, mut far_writing) = skiff_asking_tern_as(dir.path(), hello, &asks).await;
    let input: Vec<&[u8]> = vec![b"one"];
    let (ask, before, said) = fed_run_tern_hears(&asks, &mut lines, input).await;
    tern_fails(
        &mut far_writing,
        (ask, said),
        "tern refused the run: no room",
    )
    .await;
    says(&mut far_writing, &[Frame::FeedTaken { ask }]).await;
    let after = heard_to_a_steer(&asks, &mut lines).await;
    assert_eq!(
        pieces_in(&before) + pieces_in(&after),
        0,
        "none of its input crossed: {before:?}, {after:?}"
    );
}

// Input that stops short of its end has no end said for it across
// the link: said one, the far command would take half an input for
// the whole and say nothing of it. No other case fails where the
// asking end says an end as its asker's pieces stop. The run is
// kept asked here, so it is the pieces stopping, and not the run
// let go, that says nothing.
#[tokio::test]
async fn input_that_stops_short_of_its_end_has_no_end_said_for_it_across_the_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let hello = realm("tern").hello();
    let (mut lines, mut far_writing) = skiff_asking_tern_as(dir.path(), hello, &asks).await;
    let (ask, feeder, _said) = fed_run_its_case_feeds(&asks, &mut lines, 6).await;
    // The pieces' channel holds one and nothing is in it yet, so this
    // first is kept at once, unless the link let the pieces' end go.
    let gave = feeder.try_send(Some(b"one".to_vec()));
    gave.expect("the link keeps the pieces' end, so the first piece is kept at once");
    says(&mut far_writing, &[Frame::FeedTaken { ask }]).await;
    let crossed = heard_until(&mut lines, |frame| matches!(frame, Frame::Feed { .. })).await;
    let one = Frame::Feed {
        ask,
        feed: piece(b"one"),
    };
    assert_eq!(crossed.last(), Some(&one), "the piece its asker gave");

    // Its asker gives no more, three bytes still owed, and tern's
    // end says it takes another.
    drop(feeder);
    says(&mut far_writing, &[Frame::FeedTaken { ask }]).await;
    let after = heard_to_a_steer(&asks, &mut lines).await;
    assert_eq!(
        pieces_in(&after),
        0,
        "no end is said that its asker never said, and no piece: {after:?}"
    );
}

// The far end's word that a piece is taken, said twice while the
// asker has given no piece, sends one piece: what feeds the run had
// taken the first word and waited on its asker, and the second buys
// nothing. A link this machine dialled feeds a run by the same
// turns as the node's end of one the other machine dialled.
#[tokio::test]
async fn a_word_that_a_piece_is_taken_said_twice_before_its_asker_gives_one_sends_one_piece() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let hello = realm("tern").hello();
    let (mut lines, mut far_writing) = skiff_asking_tern_as(dir.path(), hello, &asks).await;
    let (ask, feeder, _said) = fed_run_its_case_feeds(&asks, &mut lines, 6).await;
    for _ in 0..2 {
        says(&mut far_writing, &[Frame::FeedTaken { ask }]).await;
        // Skiff's end has read the word by the time these cross. Its
        // asker has given no piece yet and is still there, so a piece
        // or an end that crosses here is of the link's own making.
        let before = heard_to_a_steer(&asks, &mut lines).await;
        assert_eq!(
            pieces_in(&before),
            0,
            "no piece and no end crosses of the link's own making while its asker is \
             silent: {before:?}"
        );
    }
    // The pieces' channel holds one and nothing is in it yet, so the
    // first is kept at once, unless the link let the pieces' end go.
    // The second is kept only once what feeds the run has taken the
    // first out, so it is given in a bound: a first left untaken
    // fails here, and hangs nothing.
    let gave = feeder.try_send(Some(b"one".to_vec()));
    gave.expect("the link keeps the pieces' end, so the first piece is kept at once");
    let gave = tokio::time::timeout(PATIENCE, feeder.send(Some(b"two".to_vec()))).await;
    let gave = gave.expect("the first piece is taken out in time, so the second is kept");
    gave.expect("the link keeps the pieces' end while the second piece waits");
    let crossed = heard_to_a_steer(&asks, &mut lines).await;
    let one = Frame::Feed {
        ask,
        feed: piece(b"one"),
    };
    let fed = |frame: &&Frame| matches!(frame, Frame::Feed { .. });
    assert_eq!(
        crossed.iter().filter(fed).collect::<Vec<_>>(),
        [&one],
        "one piece crosses for the word said twice, and the next waits: {crossed:?}"
    );
    says(&mut far_writing, &[Frame::FeedTaken { ask }]).await;
    let crossed = heard_until(&mut lines, |frame| matches!(frame, Frame::Feed { .. })).await;
    let two = Frame::Feed {
        ask,
        feed: piece(b"two"),
    };
    assert_eq!(
        crossed.last(),
        Some(&two),
        "the next crosses against the word said after the first went"
    );
}

/// What skiff's node is handed over one connection of `node`: the
/// lines it is asked, and where it answers.
type Handed = (
    tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    tokio::net::unix::OwnedWriteHalf,
);

/// The connection skiff's end of a link makes to `node`, skiff's
/// node, for a run tern asks, the run's ask read from it.
async fn handed_a_run(node: &tokio::net::UnixListener) -> (Handed, Run) {
    let (stream, _) = tokio::time::timeout(PATIENCE, node.accept())
        .await
        .expect("the run is handed to skiff's node in time")
        .expect("the node takes a connection");
    let (reading, writing) = stream.into_split();
    let mut asked = BufReader::new(reading).lines();
    let line = line_of(&mut asked).await.expect("the node is asked");
    let Ok(crate::wire::Request::Run(run)) = serde_json::from_str(&line) else {
        panic!("the node is asked a run: {line}");
    };
    ((asked, writing), run)
}

/// The next line skiff's end writes to its node, or nothing once it
/// hung up.
async fn line_of(
    asked: &mut tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
) -> Option<String> {
    tokio::time::timeout(PATIENCE, asked.next_line())
        .await
        .expect("skiff's end writes or hangs up in time")
        .expect("the node's connection reads")
}

/// Skiff's node says `said`, one line.
async fn node_says(writing: &mut tokio::net::unix::OwnedWriteHalf, said: &Value) {
    let line = format!("{said}\n");
    writing
        .write_all(line.as_bytes())
        .await
        .expect("the node answers");
}

/// Skiff's end of a link tern's key proved, its node `node`, once
/// tern asked it a fed run as its first ask: tern's side of the link,
/// and what skiff's node was handed.
async fn tern_asks_skiff_a_fed_run(
    dir: &std::path::Path,
) -> (FarLines, WriteHalf<DuplexStream>, Handed, Run) {
    let starting = steering(dir);
    let node = tokio::net::UnixListener::bind(&starting.node).expect("skiff's node listens");
    let (lines, mut far_writing) = skiff_starting(starting, places_in(dir));
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    let run = Frame::Run {
        ask: 1,
        run: fed_run(3),
    };
    let opening = [Frame::Hello(realm("tern").hello()), have, run];
    says(&mut far_writing, &opening).await;
    let (handed, run) = handed_a_run(&node).await;
    (lines, far_writing, handed, run)
}

/// The frames of a fed run's input and its end that `heard` holds.
fn of_the_run(heard: Vec<Frame>) -> Vec<Frame> {
    let of_it = |frame: &Frame| matches!(frame, Frame::FeedTaken { .. } | Frame::Ran { .. });
    heard.into_iter().filter(of_it).collect()
}

// The end that runs a fed run says it takes a piece once its node
// answered the run as running, writes the piece that comes to that
// node as the node reads one at its socket, and says it takes the
// next only then: once for each, and none after the input's end.
#[tokio::test]
async fn a_fed_run_asked_here_takes_a_piece_as_its_node_runs_it_and_another_as_each_is_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far_writing, (mut asked, mut answers), run) =
        tern_asks_skiff_a_fed_run(dir.path()).await;
    assert_eq!(
        run.fed.as_ref().map(|fed| fed.bytes),
        Some(3),
        "the run its node is handed still says what it is fed: {run:?}"
    );
    node_says(
        &mut answers,
        &json!({"Ok": {"Running": {"machine": "skiff"}}}),
    )
    .await;
    let taken = |frame: &Frame| matches!(frame, Frame::FeedTaken { .. });
    let first = heard_until(&mut lines, taken).await;
    assert_eq!(
        of_the_run(first),
        [Frame::FeedTaken { ask: 1 }],
        "it takes the first piece once its node runs the command"
    );
    let abc = Frame::Feed {
        ask: 1,
        feed: piece(b"abc"),
    };
    says(&mut far_writing, &[abc]).await;
    assert_eq!(
        line_of(&mut asked).await.as_deref(),
        Some(r#"{"Piece":"YWJj"}"#),
        "the piece is written to its node as a client of the socket says one"
    );
    let second = heard_until(&mut lines, taken).await;
    assert_eq!(
        of_the_run(second),
        [Frame::FeedTaken { ask: 1 }],
        "it takes the next once that one is written"
    );
    let end = Frame::Feed {
        ask: 1,
        feed: Feed::End,
    };
    says(&mut far_writing, &[end]).await;
    assert_eq!(
        line_of(&mut asked).await.as_deref(),
        Some(r#""End""#),
        "the end is written as it was said"
    );
    node_says(&mut answers, &json!({"Exited": 0})).await;
    let ended = heard_until(&mut lines, |frame| matches!(frame, Frame::Ran { .. })).await;
    assert_eq!(
        of_the_run(ended),
        [Frame::Ran {
            ask: 1,
            ran: Ran::Exited(0)
        }],
        "it takes nothing after the end, and says how the run ended"
    );
}

// A piece said before this end said it takes one would have to wait
// somewhere, and the link's loop waits on no node. It stops the run
// instead: the node is hung up on with no end said, so the command
// reads none, and the asker is told why. The node here hasn't
// answered the run yet, so no word that a piece is taken was said.
#[tokio::test]
async fn a_piece_said_before_this_end_takes_one_stops_the_run_which_is_said_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far_writing, (mut asked, _answers), _) =
        tern_asks_skiff_a_fed_run(dir.path()).await;
    let early = Frame::Feed {
        ask: 1,
        feed: piece(b"abc"),
    };
    says(&mut far_writing, &[early]).await;
    let ended = heard_until(&mut lines, |frame| matches!(frame, Frame::Ran { .. })).await;
    let stopped = format!(
        "the run was stopped: a piece of its input was sent before the end that runs it said \
         it takes one: {TELLS}"
    );
    assert_eq!(
        of_the_run(ended),
        [Frame::Ran {
            ask: 1,
            ran: Ran::Failed(stopped)
        }],
        "the run's asker is told it was stopped and why, and no piece was said taken"
    );
    assert_eq!(
        line_of(&mut asked).await,
        None,
        "its node is hung up on, the piece and an end both unsaid"
    );
}

// A link that drops while a run is fed stops the far command, which
// reads no end. This end hangs up on its node having written what
// it took and no end; a node whose asker hangs up so stops the
// command with its input still open
// (`an_asker_that_hangs_up_before_its_input_ended_stops_the_command_which_reads_no_end`).
#[tokio::test]
async fn a_link_that_drops_while_a_run_is_fed_hangs_up_on_its_node_with_no_end_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far_writing, (mut asked, mut answers), _) =
        tern_asks_skiff_a_fed_run(dir.path()).await;
    node_says(
        &mut answers,
        &json!({"Ok": {"Running": {"machine": "skiff"}}}),
    )
    .await;
    heard_until(&mut lines, |frame| matches!(frame, Frame::FeedTaken { .. })).await;
    let some = Frame::Feed {
        ask: 1,
        feed: piece(b"ab"),
    };
    says(&mut far_writing, &[some]).await;
    assert_eq!(
        line_of(&mut asked).await.as_deref(),
        Some(r#"{"Piece":"YWI="}"#),
        "what crossed before the drop reached its node"
    );
    drop((lines, far_writing));
    assert_eq!(
        line_of(&mut asked).await,
        None,
        "its node is hung up on with no end said"
    );
}

// A machine beside this one is fed no run here yet: its fed run is refused
// before anything is weighed of it, its node handed nothing, and the log
// says which machine asked. The machine that made both is fed its run here,
// so it is counted as a run refused a worker.
#[tokio::test]
async fn a_sibling_worker_machines_fed_run_is_refused_and_this_machines_node_is_handed_nothing() {
    let before = crate::lines::said().len();
    let fed = Run {
        command: Vec::new(),
        fed: fed_run(3).fed,
        ..packed(Some(GIVEN))
    };
    let (failed, handed) = runs_asked_of_skiff(Word::Given, Reached::ByKey, vec![fed]).await;
    assert_eq!(
        failed,
        [format!(
            "skiff feeds no run that a worker machine beside it asks yet, so nothing was \
             started: {TELLS}"
        )],
        "the machine is told that no run of its asking is fed here"
    );
    assert_eq!(handed.len(), 0, "skiff's node is handed none: {handed:?}");
    let said: Vec<String> = (crate::lines::said().into_iter().skip(before))
        .filter(|line| line.contains("a sibling room, asked: it is fed"))
        .collect();
    assert_eq!(
        said,
        ["run: refused a run tern, a sibling room, asked: it is fed its asker's input"],
        "and the log says it once, naming the room"
    );
    assert_eq!(
        crate::unlike::counted_here(),
        ["link:run"],
        "and it is counted on skiff, by what was asked"
    );
}

// The end that runs a fed run takes a piece only against its own
// word that it takes one, and a piece spends that word: a piece
// before the first word is out of turn, as one after a piece is
// though the word was said twice before it, and a piece in turn for
// a run that ended is no fault and goes nowhere.
#[test]
fn the_running_end_takes_one_piece_for_each_word_and_none_out_of_turn() {
    let (mut turns, mut taken) = runs::Fed::new();
    assert_eq!(
        turns.hear(piece(b"a")),
        Err(fed::out_of_turn()),
        "a piece before the first word is out of turn"
    );
    assert!(
        fed::out_of_turn().ends_with(TELLS),
        "and what stops its run ends with who to tell: {}",
        fed::out_of_turn()
    );
    turns.took();
    turns.took();
    assert_eq!(
        turns.hear(piece(b"b")),
        Ok(()),
        "a piece against the word is taken"
    );
    assert_eq!(
        taken.try_recv().ok(),
        Some(piece(b"b")),
        "and it alone goes on to be written to the node"
    );
    assert_eq!(
        turns.hear(piece(b"c")),
        Err(fed::out_of_turn()),
        "the word said twice took one piece, so the next is out of turn"
    );
    assert_eq!(
        taken.try_recv().ok(),
        None,
        "a piece out of turn goes nowhere"
    );
    drop(taken);
    turns.took();
    assert_eq!(
        turns.hear(Feed::End),
        Ok(()),
        "a piece in turn for a run that ended is no fault"
    );
}

// What feeds a run reads a word said again ahead of the piece it
// waits on, where both have come by the time it looks, so that word
// buys nothing: read after the piece, it would buy the next. Each
// try waits on what shows and on no turn of the runtime: a word
// that can be said says the last was taken, a piece said says its
// word was spent, and what feeds the run ending says all it will
// ever say is said. So three words that bought two pieces of three
// say the word said again bought nothing. Read in no order, that
// word would buy the third piece about one try in four, since the
// words' end that closes a try is then read in no order either, so
// one try could pass by luck and sixty-four are made.
#[tokio::test]
async fn a_word_said_again_that_comes_with_the_awaited_piece_sends_that_piece_alone() {
    for attempt in 0..64 {
        let (feeder, pieces) = fed::pieces();
        let (turn, turns) = mpsc::channel(1);
        let (says, mut said) = mpsc::unbounded_channel();
        let says = move |feed| says.send(feed).is_ok();
        let feeds = tokio::spawn(feeding(pieces, turns, says));
        turn.try_send(()).expect("the first word is kept");
        let again = tokio::time::timeout(PATIENCE, turn.reserve()).await;
        let again = again
            .unwrap_or_else(|_| panic!("the first word is taken in time (try {attempt})"))
            .unwrap_or_else(|_| panic!("what feeds the run still listens (try {attempt})"));
        // Both are there before what feeds the run looks again.
        again.send(());
        let gave = feeder.try_send(Some(b"one".to_vec()));
        gave.expect("its asker's piece is kept");
        let went = tokio::time::timeout(PATIENCE, said.recv()).await;
        assert_eq!(
            went.ok().flatten(),
            Some(piece(b"one")),
            "the awaited piece goes, in time (try {attempt})"
        );
        let gave = feeder.try_send(Some(b"two".to_vec()));
        gave.expect("its asker's next piece is kept");
        let next = tokio::time::timeout(PATIENCE, turn.send(())).await;
        assert_eq!(
            next.ok(),
            Some(Ok(())),
            "the next word is kept, in time (try {attempt})"
        );
        let went = tokio::time::timeout(PATIENCE, said.recv()).await;
        assert_eq!(
            went.ok().flatten(),
            Some(piece(b"two")),
            "the next piece goes against the next word, in time (try {attempt})"
        );
        let gave = feeder.try_send(Some(b"three".to_vec()));
        gave.expect("its asker's third piece is kept");
        // No word more ends what feeds the run, so what it said by
        // then is all it says.
        drop(turn);
        let ended = tokio::time::timeout(PATIENCE, feeds).await;
        assert!(
            ended.as_ref().is_ok_and(Result::is_ok),
            "what feeds the run ends with its words, in time (try {attempt}): {ended:?}"
        );
        assert_eq!(
            said.try_recv().ok(),
            None,
            "the word that came with the awaited piece bought no piece more: three words \
             were said and two pieces of three went (try {attempt})"
        );
    }
}
