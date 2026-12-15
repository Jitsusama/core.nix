//! A fed run placed on a machine this node dialled is fed across the
//! link: the same bytes reach the command there, both nodes keep the
//! count, and an asker or a link that goes before the input's end
//! stops the command there, which reads no end. One placed on a
//! machine that dialled this node, whose link here carries no input,
//! is refused in words that name which machine dialled which.

use super::super::carried::{carried, heard, node};
use super::*;

/// The folder each machine of [`linked_to_kestrel`] keeps in `dir`,
/// by its socket.
fn socket_of(dir: &Path, machine: &str) -> PathBuf {
    dir.join(machine).join("work.sock")
}

// Where the cell is on a machine this node dialled, the input
// crosses the link a piece at a time: 4 MiB and more through `cat`
// on kestrel, asked of skiff, come back the same, so no end of the
// link and neither node waits to write while it has something to
// read. Each node keeps the count in its own record, and no byte.
#[tokio::test]
async fn a_fed_run_placed_on_a_machine_this_node_dialled_is_fed_across_the_link_and_kept_by_both() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (near_socket, nodes) = linked_to_kestrel(dir.path(), true).await;
    let input = input_of(4 * 1024 * 1024 + 3);
    let long = input.len() as u64;
    let came = fed_through(
        near_socket,
        fed_run_of("kestrel", "cat", long),
        input.clone(),
    )
    .await
    .expect("it runs on kestrel");
    let err = String::from_utf8_lossy(&came.err);
    assert_eq!(came.ended, Some(Ran::Exited(0)), "it read its end: {err}");
    assert_eq!(came.out.len(), input.len(), "every byte came back: {err}");
    assert!(came.out == input, "and each as it was sent");
    for machine in ["skiff", "kestrel"] {
        let (record, lines) = kept(&socket_of(dir.path(), machine), 2).await;
        assert_eq!(
            lines[0]["input"],
            json!(long),
            "{machine}'s start says how many bytes its ask said: {}",
            lines[0]
        );
        assert_eq!(
            lines[1]["input"],
            json!(long),
            "{machine}'s end says how many went on: {}",
            lines[1]
        );
        assert!(
            record.len() < 4096,
            "{machine}'s record holds the count and never the bytes: {} bytes of record",
            record.len()
        );
    }
    stop(nodes).await;
}

// An asker that hangs up on its own node before its input ended
// stops the command on the other machine, as one that hangs up
// stops any run there, and the command reads no end. It hangs up
// only once the command said it read what was sent, so the piece
// had crossed and kestrel's record says how much.
#[tokio::test]
async fn an_asker_that_hangs_up_before_its_input_ended_stops_the_command_on_the_other_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (near_socket, nodes) = linked_to_kestrel(dir.path(), true).await;
    let read_its_end = dir.path().join("read-its-end");
    let script = says_got_then_reads_on(&read_its_end);
    let ask = json!({"Run": fed_run_of("kestrel", &script, 10)});
    let said = said_of(&near_socket, (ask, "kestrel"), |asker| {
        asker.feeds(b"four");
        assert_eq!(asker.hears(), Some(got()), "the piece reached the command");
        // Its writing half alone, so what the node says is still read.
        (asker.says.shutdown(std::net::Shutdown::Write)).expect("it hangs up");
    });
    assert_eq!(said.await, Vec::<Value>::new(), "it is told nothing more");
    let (_, lines) = kept(&socket_of(dir.path(), "kestrel"), 2).await;
    assert_eq!(
        lines[1]["ended"],
        json!({"Stopped": "its asker let go"}),
        "kestrel keeps the run as stopped: {}",
        lines[1]
    );
    assert_eq!(
        lines[1]["input"],
        json!(4),
        "with how much of its input had reached the command: {}",
        lines[1]
    );
    assert!(
        !read_its_end.exists(),
        "the command read an end its asker never said"
    );
    stop(nodes).await;
}

// A link that drops while a run is fed stops the command on the
// other machine, which reads no end. The link drops here as skiff's
// node stops, once the command said it read what had crossed.
#[tokio::test]
async fn a_link_that_drops_while_a_run_is_fed_stops_the_command_which_reads_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (near_socket, [near, far]) = linked_to_kestrel(dir.path(), true).await;
    let read_its_end = dir.path().join("read-its-end");
    let script = says_got_then_reads_on(&read_its_end);
    let ask = json!({"Run": fed_run_of("kestrel", &script, 10)});
    let (reached, crossed) = tokio::sync::oneshot::channel();
    let (looked, looking) = std::sync::mpsc::channel::<()>();
    let said = said_of(&near_socket, (ask, "kestrel"), move |asker| {
        asker.feeds(b"four");
        assert_eq!(asker.hears(), Some(got()), "the piece reached the command");
        // The case stops skiff's node on this word, and what that
        // node says as it stops is none of this case's to read.
        let _ = reached.send(());
        // Half the patience its wait holds it for: where the case
        // never looks, the asker goes on and ends, so what the case
        // says of why it never looked is what a failure reads.
        let _ = looking.recv_timeout(PATIENCE / 2);
        // Skiff's node has stopped by now, so the far end of this
        // socket may have closed first: a Mac answers a shutdown
        // then as not connected, where Linux answers nothing. The
        // asker has let go either way, and what its system answers
        // is nothing this crate could change, so it is held to none.
        let _ = asker.says.shutdown(std::net::Shutdown::Both);
    });
    let looks = async {
        tokio::time::timeout(PATIENCE, crossed)
            .await
            .expect("the piece crosses in time")
            .expect("the asker says so");
        let (stop_near, near) = near;
        drop(stop_near);
        let stopped = tokio::time::timeout(PATIENCE, near).await;
        assert!(
            matches!(stopped, Ok(Ok(Ok(())))),
            "skiff's node stops, and its link with it: {stopped:?}"
        );
        let (_, lines) = kept(&socket_of(dir.path(), "kestrel"), 2).await;
        assert_eq!(
            lines[1]["ended"],
            json!({"Stopped": "its asker let go"}),
            "kestrel keeps the run as stopped: {}",
            lines[1]
        );
        assert!(
            !read_its_end.exists(),
            "the command read an end nobody said"
        );
        let _ = looked.send(());
    };
    tokio::join!(said, looks);
    let (stop_far, far) = far;
    drop(stop_far);
    let stopped = tokio::time::timeout(PATIENCE, far).await;
    assert!(
        matches!(stopped, Ok(Ok(Ok(())))),
        "kestrel's node stops cleanly: {stopped:?}"
    );
}

// The node's end of a link another machine dialled answers a fed run
// itself where that link's process didn't say it carries a run's
// input, in words that name neither machine. What the node makes of
// them for the run's asker names both: the one that dialled, and
// this one as where the link's process runs. Whoever keeps each goes
// by which is which, and the link is handed nothing of the run. The
// run is asked as the node asks one it placed on tern, by no socket:
// no case here has a realm that places a run on a machine that
// dialled in.
#[tokio::test]
async fn a_fed_run_for_a_machine_whose_link_here_carries_no_input_names_who_dialled_whom() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let older = json!({"Carry": {
        "machine": "tern", "reopens": true, "hyphae": true, "senses": true, "runs": true,
    }});
    let (mut lines, _writing) = carried(&shared, &older).await;
    let run = fed_run_of("tern", "cat", 3);
    let (_feeder, pieces) = fed::pieces();
    let asking = run_asked::afar(&shared.asks, ("tern", "skiff"), run, Some(pieces));
    let answered = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link that carries no input was handed {handed}"),
        answered = asking => answered.map(drop),
    };
    assert_eq!(
        answered,
        Err(format!(
            "the link tern dialled to skiff is run on skiff by a build from before one fed a \
             run over a link another machine dialled, so nothing was started and none of its \
             input was sent: what mends it is what starts tern's link on skiff running a \
             build that feeds such a run, which is for whoever keeps skiff to bring about; a \
             link that sees its build replaced ends by itself and tern dials again unasked, \
             and where this is still answered then, tern dialling skiff again is for whoever \
             keeps tern; asking the run again changes nothing until then: {}",
            crate::acts::TELLS
        )),
        "the asker reads tern as the machine that dialled and skiff as where its link runs"
    );
}

/// Skiff's node linked to a kestrel whose node is the case's own:
/// skiff's socket, its node, and the socket kestrel's end of the
/// link hands a run to, which answers only what the case does.
async fn linked_to_a_kestrel_the_case_answers(dir: &Path) -> (PathBuf, Running, UnixListener) {
    let far_socket = socket_of(dir, "kestrel");
    let near_socket = socket_of(dir, "skiff");
    fs::create_dir_all(dir.join("kestrel")).expect("kestrel's folder is made");
    let kestrels = UnixListener::bind(&far_socket).expect("kestrel's socket is held");
    let near_store = Memory::default();
    let dial = Piped {
        machine: "kestrel",
        store: Memory::default(),
        socket: far_socket,
        held: dir.join("held"),
        proven: true,
        asks_back: false,
        shares: None,
    };
    let near = super::super::node(&near_store, "skiff", vec![dial], None, &near_socket);
    known_to(&near_store, "kestrel").await;
    asks_as_person(&near_socket);
    (near_socket, near, kestrels)
}

/// How far ahead of its asker's standing still a wait on kestrel's
/// end runs out ([`FAR_PATIENCE`]).
const AHEAD: Duration = Duration::from_secs(3);

/// How long kestrel's end of the link is waited on for what a case
/// wants of it next, [`AHEAD`] short of the [`PATIENCE`] the case's
/// asker may stand still ([`while_it_comes`]). The asker stands
/// still on a word of the far end's only from after the moment
/// this wait is counted from, so where that word never comes this
/// wait runs out first on the clock: its words, which name what was
/// wanted, are the ones a failure reads, ahead of the asker's,
/// which say only that it stood still. That is a margin and no
/// proof of order: the two waits share the case's one thread, and
/// one held past both moments may print the asker's words first. A
/// patience that leaves this wait no longer than the margin refuses
/// to build, since a wait of nothing would fail each case at once.
const FAR_PATIENCE: Duration = match PATIENCE.checked_sub(AHEAD) {
    Some(left) if left.as_nanos() > AHEAD.as_nanos() => left,
    _ => panic!("PATIENCE leaves kestrel's end no wait ahead of its asker's"),
};

/// The moment a wait on kestrel's end runs out, and what the case
/// did as it took it, for the words that wait fails by.
#[derive(Clone, Copy)]
struct Until {
    /// When the wait runs out.
    at: tokio::time::Instant,
    /// What the case did as it took the moment, which the wait is
    /// counted from.
    since: &'static str,
}

/// When a wait on kestrel's end counted from now runs out
/// ([`FAR_PATIENCE`]), now being where `since` says the case is.
fn far_by(since: &'static str) -> Until {
    let at = tokio::time::Instant::now() + FAR_PATIENCE;
    Until { at, since }
}

/// Where a case takes the moment its first waits on kestrel's end
/// run out: before its asker is begun.
const ASKER_BEGUN: &str = "where the case began its asker";

/// Waits on an asker's thread for the word the case's far end sends
/// at `word` once `what` is so. Two waits run out ahead of this one:
/// the far end's own ([`FAR_PATIENCE`]), which says what it lacked,
/// and the one that holds the asker ([`while_it_comes`]), which says
/// it stood still. Either fails the case, which lets its far end
/// go, so this hears the word's sender gone and ends the thread by
/// pointing at what was printed before it. Its own clock is past
/// both and binds nothing: it ends a thread nothing else would.
fn waits_on_the_far_end(word: &std::sync::mpsc::Receiver<()>, what: &str) {
    use std::sync::mpsc::RecvTimeoutError;

    let within = PATIENCE * 2;
    match word.recv_timeout(within) {
        Ok(()) => {}
        Err(RecvTimeoutError::Disconnected) => panic!(
            "wanted {what}, and the case let its far end go first: what failed it is \
             printed before these words"
        ),
        Err(RecvTimeoutError::Timeout) => panic!(
            "wanted {what}, and its far end sent no word of it in {within:?}, though \
             no wait ahead of this one failed the case"
        ),
    }
}

/// The next line kestrel's end of the link says to the node the case
/// stands in for, `what` the case wants of it, waited on until `by`.
/// A hang-up, a read that failed and an end that had not said it by
/// then each fail in their own words. One moment may bound several
/// lines in turn, so the words of the last say how long from what
/// it was counted and not that the end said nothing in that time.
async fn line_said(
    lines: &mut tokio::io::Lines<BufReader<tokio::net::UnixStream>>,
    what: &str,
    by: Until,
) -> String {
    let Ok(read) = tokio::time::timeout_at(by.at, lines.next_line()).await else {
        panic!(
            "wanted {what}, and kestrel's end had not said it in {FAR_PATIENCE:?} from {}",
            by.since
        );
    };
    match read {
        Ok(Some(line)) => line,
        Ok(None) => panic!("wanted {what}, and kestrel's end hung up"),
        Err(why) => panic!("wanted {what}, and the read of it failed: {why}"),
    }
}

/// What kestrel's end of the link says to the node the case stands
/// in for at `kestrels`, once it asked that node a fed run: the lines
/// after its ask and, by the socket under them, where the case
/// answers. Held open and unanswered, they keep that run standing.
/// Its reaching that node and its ask are waited on in turn until
/// `by`, the one moment for both: the asker stands still on either
/// from where it was begun, so a moment each would let the second
/// run out after the asker's.
async fn asked_a_fed_run(
    kestrels: &UnixListener,
    by: Until,
) -> tokio::io::Lines<BufReader<tokio::net::UnixStream>> {
    use tokio::io::AsyncBufReadExt as _;

    let Ok(asked) = tokio::time::timeout_at(by.at, kestrels.accept()).await else {
        panic!(
            "wanted kestrel's end to reach its node, and it did not in {FAR_PATIENCE:?} from {}",
            by.since
        );
    };
    let (asked, _) = asked.expect("it connects");
    let mut lines = BufReader::new(asked).lines();
    let line = line_said(&mut lines, "the run's ask", by).await;
    let run: Value = serde_json::from_str(&line)
        .unwrap_or_else(|why| panic!("wanted the run's ask in JSON, and {line:?} is none: {why}"));
    assert!(
        run["Run"]["fed"].is_object(),
        "kestrel's node is asked the fed run: {run}"
    );
    lines
}

/// Holds that the next line kestrel's end of the link says to the
/// node the case stands in for is the `which` piece, `given` as its
/// asker gave it, waited on until `by`.
async fn handed_on(
    lines: &mut tokio::io::Lines<BufReader<tokio::net::UnixStream>>,
    which: &str,
    given: &[u8],
    by: Until,
) {
    let line = line_said(lines, &format!("the {which} piece handed on"), by).await;
    let piece: Value = serde_json::from_str(&line).unwrap_or_else(|why| {
        panic!("wanted the {which} piece in JSON, and {line:?} is none: {why}")
    });
    assert_eq!(
        piece,
        json!({"Piece": STANDARD.encode(given)}),
        "wanted the {which} piece its asker gave handed to kestrel's node, in its turn"
    );
}

// A record ends with the bytes that went on from its node, and a
// piece goes on to a link this node dialled only against the far
// end's word that it takes one. Kestrel's node here is a socket the
// case holds, which reads the run's ask and answers nothing, so
// kestrel's end of the link never says that word: the piece its
// asker gave waits at skiff's node, and the record its asker's
// hang-up ends counts none of it.
#[tokio::test]
async fn a_piece_no_far_end_said_it_takes_is_none_of_the_count_a_record_ends_with() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (near_socket, near, kestrels) = linked_to_a_kestrel_the_case_answers(dir.path()).await;
    let ask = json!({"Run": fed_run_of("kestrel", "cat", 10)});
    let (handed, hands) = std::sync::mpsc::channel::<()>();
    let said = said_of(&near_socket, (ask, "kestrel"), move |asker| {
        // Only once kestrel's node was handed the run, so its end
        // of the link could have said it takes a piece.
        waits_on_the_far_end(&hands, "kestrel's node handed the run");
        asker.feeds(b"four");
        (asker.says.shutdown(std::net::Shutdown::Write)).expect("it hangs up");
    });
    // Taken before the asker is begun, which the join below does.
    let by = far_by(ASKER_BEGUN);
    let holds = async {
        let lines = asked_a_fed_run(&kestrels, by).await;
        handed.send(()).expect("the asker waits on this");
        // Held open and unanswered until the case ends.
        lines
    };
    let (said, _unanswered) = tokio::join!(said, holds);
    assert_eq!(said, Vec::<Value>::new(), "it is told nothing more");
    let (_, lines) = kept(&near_socket, 2).await;
    assert_eq!(
        lines[0]["input"],
        json!(10),
        "skiff's start says how many bytes its ask said: {}",
        lines[0]
    );
    assert_eq!(
        lines[1]["ended"],
        json!({"Stopped": "its asker let go"}),
        "skiff keeps the run as stopped: {}",
        lines[1]
    );
    assert_eq!(
        lines[1]["input"],
        json!(0),
        "a piece that waited on the far end's word went on to no link: {}",
        lines[1]
    );
    let (stop_near, near) = near;
    drop(stop_near);
    let stopped = tokio::time::timeout(PATIENCE, near).await;
    assert!(
        matches!(stopped, Ok(Ok(Ok(())))),
        "skiff's node stops cleanly: {stopped:?}"
    );
}

// A record's count is of the bytes that went on from its node, and
// a piece goes on to a link this node dialled the moment the far end
// said it takes one: it is counted then, whatever becomes of it past
// the link. Kestrel's node here is the case's own, which answers the
// run as running, so kestrel's end of the link says that word, and
// reads each piece that end hands it and starts no command. Its
// asker gives a second piece only once the first was handed on, so
// a count made once for a run and not for each piece would say
// four: the record its asker's hang-up ends counts eight. The case
// that feeds a run across the link whole fails by such a count as
// well, among all it holds; this one holds the count alone, so its
// name says what broke.
#[tokio::test]
async fn each_piece_the_far_end_said_it_takes_is_counted_as_it_goes_on_to_the_link() {
    use tokio::io::AsyncWriteExt as _;

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (near_socket, near, kestrels) = linked_to_a_kestrel_the_case_answers(dir.path()).await;
    let ask = json!({"Run": fed_run_of("kestrel", "cat", 10)});
    let (went_on, goes_on) = std::sync::mpsc::channel::<()>();
    let said = said_of(&near_socket, (ask, "kestrel"), move |asker| {
        for (which, piece) in [("first", b"four"), ("second", b"more")] {
            asker.feeds(piece);
            // Only once kestrel's node was handed the piece, so it had
            // gone on from skiff's node to the link.
            waits_on_the_far_end(
                &goes_on,
                &format!("kestrel's node handed the {which} piece"),
            );
        }
        (asker.says.shutdown(std::net::Shutdown::Write)).expect("it hangs up");
    });
    // The run's ask and its first piece are waited on until the one
    // moment, taken before the asker is begun, which the join below
    // does; the second piece until one taken before the asker hears
    // that the first went on. So each wait here is counted from
    // before its asker stood still on it.
    let by = far_by(ASKER_BEGUN);
    let holds = async {
        let mut lines = asked_a_fed_run(&kestrels, by).await;
        let running = json!({"Ok": {"Running": {"machine": "kestrel"}}});
        let answers = lines.get_mut().get_mut();
        let answered = answers.write_all(format!("{running}\n").as_bytes()).await;
        assert!(
            answered.is_ok(),
            "wanted the run answered as running: {answered:?}"
        );
        let tells = |which: &str| {
            let told = went_on.send(());
            assert!(
                told.is_ok(),
                "wanted the asker waiting to hear the {which} piece went on, and it is gone"
            );
        };
        handed_on(&mut lines, "first", b"four", by).await;
        let by = far_by("where the first piece went on");
        tells("first");
        handed_on(&mut lines, "second", b"more", by).await;
        tells("second");
        // Held open, with no piece more read, until the case ends.
        lines
    };
    let (said, _unread) = tokio::join!(said, holds);
    assert_eq!(said, Vec::<Value>::new(), "it is told nothing more");
    let (_, lines) = kept(&near_socket, 2).await;
    let [_, ended] = lines.as_slice() else {
        panic!("wanted two lines of the one run, its start and its end: {lines:?}")
    };
    assert_eq!(
        ended["ended"],
        json!({"Stopped": "its asker let go"}),
        "skiff keeps the run as stopped: {ended}"
    );
    assert_eq!(
        ended["input"],
        json!(8),
        "wanted each piece that went on to the link counted, four bytes and four: {ended}"
    );
    let (stop_near, near) = near;
    drop(stop_near);
    let stopped = tokio::time::timeout(PATIENCE, near).await;
    assert!(
        matches!(stopped, Ok(Ok(Ok(())))),
        "skiff's node stops cleanly: {stopped:?}"
    );
}
