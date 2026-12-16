//! What a join asks of its machine's node and reads of what answers.

use super::*;

#[test]
fn a_session_has_ended_only_when_the_node_lists_it_ended_and_unparked() {
    let held = Target::Held("5e55".to_owned());
    let ended = serde_json::json!({"state": "ended", "title": "Harbour work"});
    assert_eq!(
        still(&[session(&ended)], "skiff", &held),
        Still::Ended("Harbour work".to_owned()),
        "an ended session is named by its title"
    );
    assert_eq!(
        still(
            &[session(&serde_json::json!({"state": "ended"}))],
            "skiff",
            &held
        ),
        Still::Ended("5e55".to_owned()),
        "or else by its id"
    );
    let parked = serde_json::json!({"state": "ended", "presence": {"state": "parked"}});
    assert_eq!(
        still(&[session(&parked)], "skiff", &held),
        Still::Runs("5e55".to_owned()),
        "a parked session starts again as it is joined"
    );
    let unreachable = serde_json::json!({"state": "unreachable"});
    assert_eq!(
        still(&[session(&unreachable)], "skiff", &held),
        Still::Runs("5e55".to_owned()),
        "a session out of reach may run"
    );
    assert_eq!(
        still(&[session(&ended)], "tern", &held),
        Still::Unknown,
        "a session of another machine isn't this one"
    );
    assert_eq!(still(&[], "skiff", &held), Still::Unknown, "nor is none");
    let hosted = serde_json::json!({
        "state": "ended", "held": null, "host": "h", "conversation": "c"
    });
    assert_eq!(
        still(
            &[session(&hosted)],
            "skiff",
            &Target::Hosted {
                host: "h".to_owned(),
                conversation: "c".to_owned()
            }
        ),
        Still::Ended("c".to_owned()),
        "a hosted conversation is found by its host and id"
    );
}

// Council 000068: the key and the node's answer were waited for in
// no order, so a key pressed as the node said its session had ended
// went unheard two times in three, and the window closed with its
// join's code where the person had closed it themselves. A key is
// heard first. Asked over and over, since one try alone passes by
// chance.
#[tokio::test(start_paused = true)]
async fn a_key_pressed_as_the_node_answers_is_heard_before_the_answer() {
    for _ in 0..32 {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            presses_at: Some((6, Key::CtrlC)),
            prompt: true,
            ends_at: Some(6),
            ..Scripted::ending(&[(7, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(
            ended.expect("it ends"),
            INTERRUPTED,
            "the key closes it, not the node's word: {:?}",
            joining.said
        );
    }
}

// Council 000068: a key heard while the node was asked ended the
// window's wait at once, yet the command went on waiting: the ask
// ran on a thread the runtime waits for as it ends, so a node that
// took an ask and answered nothing held a window the person had
// closed for as long as the ask may take. The ask is left behind:
// once the runtime has ended, the node's end of it still waits to
// answer, where one waited out reads as closed.
#[test]
fn an_ask_the_node_leaves_unanswered_is_not_waited_out_as_the_command_ends() {
    use std::io::{BufRead as _, BufReader, Read as _};
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("work.sock");
    let listens = std::os::unix::net::UnixListener::bind(&node).expect("a node's socket");
    let (took, taken) = oneshot::channel();
    std::thread::spawn(move || {
        let (asking, _) = listens.accept().expect("the ask arrives");
        let mut asked = BufReader::new(asking);
        let mut line = String::new();
        asked.read_line(&mut line).expect("the ask is read");
        let _ = took.send(asked.into_inner());
    });
    let mut over = Over {
        words: Vec::new(),
        node,
        on: "skiff".to_owned(),
        target: Target::Held("5e55".to_owned()),
        closes: Vec::new(),
        windows: None,
        watches_again: Waits::default().most,
        returns_within: Waits::default().most,
        reached: None,
        takes: Takes::AtEachTry,
        told: None,
        unstarted: None,
        account: rustix::process::geteuid().as_raw(),
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");

    let mut asking = runtime.block_on(async {
        tokio::select! {
            biased;
            still = over.still() => panic!("the node answered nothing, yet: {still:?}"),
            asking = taken => asking.expect("the node took the ask"),
        }
    });
    // As the command ends once a key has closed its window.
    drop(runtime);

    asking
        .set_nonblocking(true)
        .expect("the node's end answers at once");
    let mut more = [0_u8; 1];
    assert_eq!(
        asking.read(&mut more).map_err(|error| error.kind()),
        Err(io::ErrorKind::WouldBlock),
        "the ask still waits for its answer: nothing waited it out"
    );
}

// Our council on the change that judged a socket by its folder
// (000103 of 9 December 2026): a folder says nothing of what is
// connected to in it. The system says the account the far end of
// each connection runs as, and a join takes the words that reach
// its session of none but its own account's; whether its session
// still runs is read there as ever. No test can answer as another
// account, so this one has the join hold itself to be another.
#[test]
fn a_join_takes_no_words_of_what_answers_as_another_account_than_its_own() {
    use std::io::{BufRead as _, BufReader, Write as _};
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("work.sock");
    let listens = std::os::unix::net::UnixListener::bind(&node).expect("a node's socket");
    let served = [
        [
            "mycelium", "--realm", "work", "attach", "--on", "skiff", "5e55",
        ]
        .as_slice(),
        ["--", "ssh", "-p", "2200", "-t", "--", "skiff", "mycelium"].as_slice(),
        ["--realm", "work", "attach", "5e55"].as_slice(),
    ]
    .concat();
    let listed = serde_json::json!({"Ok": {"Sessions": [{
        "id": "0e50",
        "address": "HARBOR",
        "machine": "skiff",
        "title": "Harbour work",
        "groups": [],
        "state": "idle",
        "held": "5e55",
        "at": "2026-11-16T10:00:00Z",
        "attach": served,
    }]}})
    .to_string();
    std::thread::spawn(move || {
        for asking in listens.incoming().map_while(Result::ok) {
            let mut asked = String::new();
            let _ = BufReader::new(&asking).read_line(&mut asked);
            let _ = writeln!(&asking, "{listed}");
        }
    });
    let this = rustix::process::geteuid().as_raw();
    let joining_as = |account: u32| Over {
        words: Vec::new(),
        node: node.clone(),
        on: "skiff".to_owned(),
        target: Target::Held("5e55".to_owned()),
        closes: Vec::new(),
        windows: None,
        watches_again: Waits::default().most,
        returns_within: Waits::default().most,
        reached: None,
        takes: Takes::AtEachTry,
        told: None,
        unstarted: None,
        account,
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");

    let mut own = joining_as(this);
    let still = runtime.block_on(own.still());
    assert!(
        matches!(still, Still::Runs(_)),
        "its session is read as running: {still:?}"
    );
    assert!(
        own.reached.is_some(),
        "and the words of a node of its own account are taken"
    );

    let mut another = joining_as(this.wrapping_add(1));
    let still = runtime.block_on(another.still());
    assert!(
        matches!(still, Still::Runs(_)),
        "whether its session runs is read of any account's: {still:?}"
    );
    assert_eq!(
        another.reached, None,
        "and no words are taken of what answers as another account"
    );
}

// Our councils on the watch a join with a window makes again
// (000122 to 000124) found nothing held how a watch for a hold's
// session ends where no node is there, where one hangs up
// unanswered and where one answers otherwise than by watching.
// The first two are a node that went, which is watched again;
// the last serves no watch, and is asked no more that try.
#[tokio::test]
async fn a_watch_for_a_session_says_whether_its_node_went_or_serves_no_watch() {
    use std::io::{BufRead as _, BufReader, Write as _};
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("work.sock");
    let target = Target::Held("5e55".to_owned());
    assert!(
        matches!(listed_in(&node, "skiff", &target).await, Learnt::Went),
        "no socket is there: the node went"
    );

    let listens = std::os::unix::net::UnixListener::bind(&node).expect("a node's socket");
    let (refused, kept) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        // The first watch asked is hung up unanswered; the second
        // is refused in a node's words and kept open.
        let (unanswered, _) = listens.accept().expect("a watch is asked");
        drop(unanswered);
        let (second, _) = listens.accept().expect("a watch is asked again");
        let mut asked = BufReader::new(second);
        let mut line = String::new();
        asked.read_line(&mut line).expect("the ask is read");
        let mut answering = asked.into_inner();
        answering
            .write_all(b"{\"Err\":\"no such ask\"}\n")
            .expect("the node refuses");
        let _ = refused.send(answering);
    });
    assert!(
        matches!(listed_in(&node, "skiff", &target).await, Learnt::Went),
        "the node hung up unanswered: it went"
    );
    assert!(
        matches!(listed_in(&node, "skiff", &target).await, Learnt::Unserved),
        "the node answered otherwise than by watching: it serves none"
    );
    drop(kept);
}

// The same councils: the part more a join waits before it
// watches a node again that went had no test. Whatever sets it,
// it is less than the wait itself, so a join asks again within
// twice the wait; it is the same each time one process asks; and
// of a thirty-second wait it is whole seconds.
#[test]
fn the_part_more_a_join_waits_to_watch_again_is_less_than_the_wait() {
    for again in [Duration::from_secs(30), Duration::from_millis(150)] {
        let (once, twice) = (spread(again), spread(again));
        assert!(once < again, "less than the wait of {again:?}");
        assert_eq!(once, twice, "the same each time");
    }
    assert_eq!(spread(Duration::ZERO), Duration::ZERO, "none of no wait");
    assert_eq!(
        spread(Duration::from_secs(30)).subsec_nanos(),
        0,
        "whole seconds of thirty"
    );
}
