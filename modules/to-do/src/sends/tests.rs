//! Cases of sends.rs: the ask the node is sent, what its answers are
//! read as, and a done refused sent again, said late and said reached.

use std::os::unix::net::UnixListener;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

/// A done on `Q:a` of the session SKIFF1's saying `raised`, given at
/// 03:31 UTC on 14 December 2026.
fn done(raised: u64) -> Done {
    Done {
        key: "Q:a".to_owned(),
        of: "SKIFF1/s-skiff".to_owned(),
        address: "SKIFF1".to_owned(),
        raised,
        at: 1_797_219_060_000,
    }
}

/// What a test holds of a [`Sends`]: the time it reads, which a test
/// moves; every done its hand was given; whether its hand hands over;
/// how often it woke the loop, and how often it had by each send; and
/// how long each send takes, by the time a test reads.
pub(crate) struct Stood {
    pub(crate) sends: Arc<Sends>,
    now: Arc<Mutex<Instant>>,
    pub(crate) given: Arc<Mutex<Vec<Done>>>,
    hands: Arc<Mutex<Result<(), String>>>,
    woken: Arc<AtomicUsize>,
    woken_by: Arc<Mutex<Vec<usize>>>,
    takes: Arc<Mutex<Duration>>,
}

impl Stood {
    /// One whose hand refuses in the node's words `why`.
    pub(crate) fn refusing(why: &str) -> Stood {
        let now = Arc::new(Mutex::new(Instant::now()));
        let given = Arc::new(Mutex::new(Vec::new()));
        let hands = Arc::new(Mutex::new(Err(why.to_owned())));
        let woken = Arc::new(AtomicUsize::new(0));
        let woken_by = Arc::new(Mutex::new(Vec::new()));
        let takes = Arc::new(Mutex::new(Duration::ZERO));
        let (seen, answer, count, read) = (
            Arc::clone(&given),
            Arc::clone(&hands),
            Arc::clone(&woken),
            Arc::clone(&now),
        );
        let (counted, by, long, moved) = (
            Arc::clone(&woken),
            Arc::clone(&woken_by),
            Arc::clone(&takes),
            Arc::clone(&now),
        );
        let hand: Hand = Box::new(move |done| {
            seen.lock().expect("the given").push(done.clone());
            (by.lock().expect("the wakes")).push(counted.load(Ordering::SeqCst));
            *moved.lock().expect("the time") += *long.lock().expect("how long");
            answer.lock().expect("the answer").clone()
        });
        let wake: Wake = Box::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
        });
        let clock: Clock = Box::new(move || *read.lock().expect("the time"));
        Stood {
            sends: Sends::new(hand, wake, clock),
            now,
            given,
            hands,
            woken,
            woken_by,
            takes,
        }
    }

    /// Moves the time on by `seconds` and takes a turn, giving what the
    /// journal is told.
    pub(crate) fn turned_after(&self, seconds: u64) -> Vec<String> {
        *self.now.lock().expect("the time") += Duration::from_secs(seconds);
        self.sends.turn().1
    }

    /// How many dones the hand was given, and how often the loop woke.
    pub(crate) fn counted(&self) -> (usize, usize) {
        let given = self.given.lock().expect("the given").len();
        (given, self.woken.load(Ordering::SeqCst))
    }
}

#[test]
fn the_node_is_asked_to_steer_the_session_with_an_answer_of_done_to_its_to_do() {
    assert_eq!(
        steer_of(&done(2)),
        json!({"id": 2, "ask": "steer", "address": "SKIFF1", "steer": {
            "act": "answer", "want": "to-do:Q:a", "from": "joel", "value": "done",
            "at": "2026-12-14T03:31:00.000Z", "raised": 2}}),
        "the session's address, the to-do's key, when he gave it and which saying"
    );
    assert_eq!(
        steer_of(&done(0))["steer"].get("raised"),
        None,
        "a session that gives no count is sent none"
    );
}

#[test]
fn a_node_that_steers_hands_it_over_and_one_that_refuses_or_hangs_up_says_why() {
    let folder = tempfile::tempdir().expect("a folder");
    let socket = folder.path().join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a socket");
    let answers = [
        r#"{"id": 1, "hello": {}}
{"id": 2, "steered": {"machine": "harbour"}}"#,
        r#"{"id": 2, "error": {"code": "unsteered", "message": "harbour is\tout of reachWORDS"}}"#,
        r#"{"id": 1, "hello": {}}"#,
    ]
    .map(|answer| answer.replace("WORDS", &"x".repeat(300)));
    let node = thread::spawn(move || {
        let mut asked = Vec::new();
        for answer in answers {
            let (stream, _) = listener.accept().expect("an asker");
            let mut lines = BufReader::new(stream.try_clone().expect("its other end")).lines();
            let _hello = lines.next();
            asked.push(lines.next().expect("an ask").expect("its line"));
            writeln!(&stream, "{answer}").expect("the answer written");
        }
        // The last asker is answered nothing, its line held open.
        let silent = listener.accept().expect("the last asker");
        (asked, silent)
    });
    let ask = steer_of(&done(1));
    let mut heard: Vec<_> = (0..3).map(|_| steered(&socket, &ask, PATIENCE)).collect();
    heard.push(steered(&socket, &ask, Duration::from_millis(50)));
    assert_eq!(
        heard,
        [
            Ok(()),
            Err(format!(
                "the node said \"harbour is out of reach{}\"",
                "x".repeat(177)
            )),
            Err("the node hung up before answering".to_owned()),
            Err("the node gave no answer in time".to_owned())
        ],
        "steered; the node's own words, cut at 200 and then blanked; that it hung up; \
         and that it answered nothing in the time it was given"
    );
    let (asked, _silent) = node.join().expect("the node's thread");
    let whole = ask.to_string();
    assert!(
        asked.iter().all(|line| *line == whole),
        "each time it was asked the steer whole, after the hello: {asked:?}"
    );
}

#[test]
fn a_done_refused_is_sent_again_said_late_after_a_minute_and_said_reached() {
    let stood = Stood::refusing("the node said \"harbour is out of reach\"");
    assert_eq!(stood.sends.owe(done(1)), None, "the first lets none go");
    let told = stood.turned_after(0);
    assert_eq!(
        told,
        [
            "<4>a done given on \"Q:a\" hasn't reached the session SKIFF1, which says that \
          to-do on another machine: the node said \"harbour is out of reach\". It is sent \
          again by itself, at once when the node says that session again and else after \
          5 s, then twice as long each time up to 300 s; its row is back after 60 s while \
          it stays unsent"
        ],
        "the journal hears of the first send refused, and why as the hand says it"
    );
    assert_eq!(
        (stood.turned_after(4), stood.counted()),
        (Vec::new(), (1, 0)),
        "not sent again inside its first wait"
    );
    assert_eq!(
        (stood.turned_after(1), stood.counted(), stood.sends.late()),
        (Vec::new(), (2, 0), Vec::new()),
        "sent again once it is over, the journal told no more, and not yet late"
    );
    stood.turned_after(54);
    assert_eq!(
        (stood.turned_after(1), stood.sends.late(), stood.counted().1),
        (
            Vec::new(),
            vec![("Q:a".to_owned(), "SKIFF1/s-skiff".to_owned())],
            1
        ),
        "a minute after he gave it, it is late and the loop is woken to say so"
    );
    assert_eq!(
        (stood.turned_after(1), stood.counted().1),
        (Vec::new(), 1),
        "and woken no more while it stays late"
    );
    *stood.hands.lock().expect("the answer") = Ok(());
    let sent = stood.counted().0;
    stood.sends.reached("SKIFF1");
    assert_eq!(
        (stood.turned_after(5), stood.sends.late(), stood.counted()),
        (
            vec![format!(
                "<6>the done given on \"Q:a\" reached the inbox of the session SKIFF1 on \
                 send {}",
                sent + 1
            )],
            Vec::new(),
            (sent + 1, 2)
        ),
        "its session said again, it is sent, handed over, late no longer and said so"
    );
    assert_eq!(
        (stood.turned_after(600), stood.counted()),
        (Vec::new(), (sent + 1, 2)),
        "and one handed over is sent no more"
    );
}

#[test]
fn which_are_late_is_weighed_after_each_send_and_not_once_all_are_sent() {
    let stood = Stood::refusing("harbour is out of reach");
    *stood.takes.lock().expect("how long a send takes") = Duration::from_secs(61);
    let other = Done {
        key: "Q:b".to_owned(),
        ..done(1)
    };
    assert_eq!(
        (stood.sends.owe(done(1)), stood.sends.owe(other)),
        (None, None),
        "two are owed and neither let go"
    );
    stood.turned_after(0);
    assert_eq!(
        *stood.woken_by.lock().expect("the wakes"),
        [0, 1],
        "the first send took past a minute, so the loop was woken to say both late \
         before the second was sent"
    );
}

#[test]
fn the_one_let_go_past_the_most_is_told_the_journal_whole() {
    assert_eq!(
        let_go(&done(1)),
        "<4>more than 64 dones wait to reach their sessions, so the one given longest ago, \
         on \"Q:a\" for the session SKIFF1, was let go and its to-do waits again: its row \
         is back, and a done there sends it anew",
        "which done, whose, and what he can do about it"
    );
}
