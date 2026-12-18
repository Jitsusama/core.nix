//! Cases of sends.rs: the ask the node is sent, what its answers are
//! read as, and a done refused sent again, said late and said reached.

use std::io::{BufRead, BufReader};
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

/// What a test has done while a send is awaited, each once, the last
/// laid first.
pub(crate) type During = Arc<Mutex<Vec<Box<dyn FnOnce() + Send>>>>;

/// What a test holds of a [`Sends`]: the time it reads, which a test
/// moves; every done its hand was given, and the id each send bore;
/// whether its hand hands over;
/// how often it woke the loop, and how often it had by each send; and
/// how long each send takes, by the time a test reads; and what is done
/// while a send is awaited.
pub(crate) struct Stood {
    pub(crate) sends: Arc<Sends>,
    now: Arc<Mutex<Instant>>,
    pub(crate) given: Arc<Mutex<Vec<Done>>>,
    pub(crate) named: Arc<Mutex<Vec<String>>>,
    pub(crate) hands: Arc<Mutex<Result<(), String>>>,
    woken: Arc<AtomicUsize>,
    woken_by: Arc<Mutex<Vec<usize>>>,
    takes: Arc<Mutex<Duration>>,
    pub(crate) during: During,
    said: Arc<Mutex<Vec<String>>>,
}

impl Stood {
    /// One whose hand refuses in the node's words `why`.
    pub(crate) fn refusing(why: &str) -> Stood {
        let now = Arc::new(Mutex::new(Instant::now()));
        let given = Arc::new(Mutex::new(Vec::new()));
        let named = Arc::new(Mutex::new(Vec::new()));
        let ids = Arc::clone(&named);
        let hands = Arc::new(Mutex::new(Err(why.to_owned())));
        let woken = Arc::new(AtomicUsize::new(0));
        let woken_by = Arc::new(Mutex::new(Vec::new()));
        let takes = Arc::new(Mutex::new(Duration::ZERO));
        let during = During::default();
        let awaited = Arc::clone(&during);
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
        let hand: Hand = Box::new(move |done, id| {
            seen.lock().expect("the given").push(done.clone());
            ids.lock().expect("the ids").push(id.to_owned());
            (by.lock().expect("the wakes")).push(counted.load(Ordering::SeqCst));
            *moved.lock().expect("the time") += *long.lock().expect("how long");
            let meanwhile = awaited.lock().expect("what is done meanwhile").pop();
            if let Some(meanwhile) = meanwhile {
                meanwhile();
            }
            answer.lock().expect("the answer").clone()
        });
        let wake: Wake = Box::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
        });
        let clock: Clock = Box::new(move || *read.lock().expect("the time"));
        let said = Arc::new(Mutex::new(Vec::new()));
        let told = Arc::clone(&said);
        let say: Say = Box::new(move |line| told.lock().expect("the lines").push(line.to_owned()));
        Stood {
            sends: Sends::new(hand, (wake, say), clock),
            now,
            given,
            named,
            hands,
            woken,
            woken_by,
            takes,
            during,
            said,
        }
    }

    /// Moves the time on by `seconds` and takes a turn, giving what the
    /// journal is told.
    pub(crate) fn turned_after(&self, seconds: u64) -> Vec<String> {
        self.later(seconds);
        self.sends.turn();
        std::mem::take(&mut *self.said.lock().expect("the lines"))
    }

    /// Moves the time on by `seconds` with no turn taken.
    pub(crate) fn later(&self, seconds: u64) {
        *self.now.lock().expect("the time") += Duration::from_secs(seconds);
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
        steer_of(&done(2), "answer-7-1000001"),
        json!({"id": 2, "ask": "steer", "address": "SKIFF1", "steer": {
            "act": "answer", "want": "to-do:Q:a", "from": "joel", "value": "done",
            "id": "answer-7-1000001", "at": "2026-12-14T03:31:00.000Z", "raised": 2}}),
        "the session's address, the to-do's key, when he gave it, which saying, and the \
         name of the talk its session says how it went on"
    );
    assert_eq!(
        steer_of(&done(0), "answer-7-1000001")["steer"].get("raised"),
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
        r#"{"id": 2, "error": {}}"#,
        r#"{"Err": "an older node"}"#,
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
        // The last asker is answered its hello and nothing more, its
        // line held open.
        let silent = listener.accept().expect("the last asker");
        writeln!(&silent.0, r#"{{"id": 1, "hello": {{}}}}"#).expect("the hello answered");
        (asked, silent)
    });
    let ask = steer_of(&done(1), "answer-7-1000001");
    let mut heard: Vec<_> = (0..5).map(|_| steered(&socket, &ask, PATIENCE)).collect();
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
            Err("the node refused and gave no reason".to_owned()),
            Err(
                "the node couldn't be asked or heard: the daemon doesn't speak the daemon \
                 interface: an older node"
                    .to_owned()
            ),
            Err("the node gave no answer in time".to_owned())
        ],
        "steered; the node's own words, cut at 200 and then blanked; that it hung up; \
         that it gave no reason; that what it said couldn't be heard as an answer; and \
         that it answered nothing in the time it was given"
    );
    let nowhere = steered(&folder.path().join("none.sock"), &ask, PATIENCE);
    assert!(
        nowhere
            .as_ref()
            .is_err_and(|why| why.starts_with("the node couldn't be asked or heard: ")),
        "a node whose socket isn't there couldn't be asked, said with the error: {nowhere:?}"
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
    assert_eq!(
        stood.sends.owe(done(1), false),
        None,
        "the first lets none go"
    );
    let told = stood.turned_after(0);
    assert_eq!(
        told,
        [
            "<4>a done given on \"Q:a\" hasn't reached the session SKIFF1, which says that \
          to-do on another machine: the node said \"harbour is out of reach\". It is sent \
          again by itself, at once when the node says that session again and else after \
          5 s, then twice as long each time up to 300 s; its record says it is owed \
          after 60 s while it stays unsent, its row away"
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
        (
            stood.sends.owe(done(1), false),
            stood.sends.owe(other, false)
        ),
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

#[test]
fn one_let_go_while_the_send_before_it_is_awaited_is_sent_no_more() {
    let stood = Stood::refusing("the node gave no answer in time");
    let other = Done {
        key: "Q:b".to_owned(),
        ..done(1)
    };
    stood.sends.owe(done(1), false);
    stood.sends.owe(other, false);
    let sends = Arc::clone(&stood.sends);
    let put_off: Box<dyn FnOnce() + Send> = Box::new(move || {
        sends.keep(|done| done.key != "Q:b");
    });
    stood
        .during
        .lock()
        .expect("what is done meanwhile")
        .push(put_off);
    stood.turned_after(0);
    let given = stood.given.lock().expect("the given");
    assert_eq!(
        given
            .iter()
            .map(|done| done.key.as_str())
            .collect::<Vec<_>>(),
        ["Q:a"],
        "both were due as the turn began, and the second, let go while the first was \
         awaited, was never sent"
    );
}

#[test]
fn a_node_that_keeps_writing_and_never_answers_is_given_up_on_in_the_time_given() {
    let folder = tempfile::tempdir().expect("a folder");
    for written in ["{\"id\": 1, \"hello\": {}}\n", "{"] {
        let socket = folder.path().join(format!("node-{}.sock", written.len()));
        let listener = UnixListener::bind(&socket).expect("a socket");
        let node = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("an asker");
            // A line, or a piece of one with no end, every few
            // milliseconds for a second and then the answer: only a
            // patience for the whole ask gives up before it.
            for _ in 0..200 {
                if stream.write_all(written.as_bytes()).is_err() {
                    return;
                }
                // Nothing is waited for: the writes only come apart, so
                // that no one read waits out the fifty the ask is given.
                thread::sleep(Duration::from_millis(5));
            }
            let _ = writeln!(
                &stream,
                r#"{{"id": 2, "steered": {{"machine": "harbour"}}}}"#
            );
        });
        assert_eq!(
            steered(
                &socket,
                &steer_of(&done(1), "answer-7-1000001"),
                Duration::from_millis(50)
            ),
            Err("the node gave no answer in time".to_owned()),
            "the patience is for the answer, however many lines come before it and \
             whether or not what comes ends a line: the node wrote {written:?}"
        );
        node.join().expect("the node's thread");
    }
}

#[test]
fn one_given_while_another_is_sent_goes_next_and_each_line_is_said_as_its_send_returns() {
    let stood = Stood::refusing("harbour is out of reach");
    let keyed = |key: &str| Done {
        key: key.to_owned(),
        ..done(1)
    };
    stood.sends.owe(done(1), false);
    stood.turned_after(0);
    stood.later(5);
    stood.sends.owe(keyed("Q:c"), false);
    let (sends, given) = (Arc::clone(&stood.sends), keyed("Q:b"));
    let owes_one: Box<dyn FnOnce() + Send> = Box::new(move || {
        sends.owe(given, false);
    });
    let (said, heard) = (Arc::clone(&stood.said), Arc::new(AtomicUsize::new(0)));
    let counted = Arc::clone(&heard);
    let listens: Box<dyn FnOnce() + Send> = Box::new(move || {
        counted.store(said.lock().expect("the lines").len(), Ordering::SeqCst);
    });
    (stood.during.lock().expect("what is done meanwhile")).extend([listens, owes_one]);
    let told = stood.turned_after(0).len();
    let given = stood.given.lock().expect("the given");
    let keys: Vec<&str> = given.iter().map(|done| done.key.as_str()).collect();
    assert_eq!(
        keys,
        ["Q:a", "Q:c", "Q:b", "Q:a"],
        "one given while the first of the turn was sent goes next, ahead of the one \
         refused before that was due as the turn began"
    );
    assert_eq!(
        (heard.load(Ordering::SeqCst), told),
        (1, 2),
        "and while the second was sent the journal had heard the first's line \
         already: each is said as its send returns, not once the turn ends"
    );
}

#[test]
fn one_handed_over_wakes_the_loop_though_no_turn_weighed_it_late() {
    let stood = Stood::refusing("the node gave no answer in time");
    stood.sends.owe(done(1), false);
    stood.turned_after(0);
    stood.later(61);
    assert_eq!(
        (stood.sends.late().len(), stood.counted().1),
        (1, 0),
        "a telling a minute on reads it late, with no turn taken to weigh it"
    );
    *stood.hands.lock().expect("the answer") = Ok(());
    stood.turned_after(0);
    assert_eq!(
        (stood.sends.late().len(), stood.counted().1),
        (0, 1),
        "handed over, the loop is woken to take its row away again"
    );
}

#[test]
fn a_done_that_ends_unsent_is_told_the_journal_whole() {
    assert_eq!(
        unsent(&done(1)),
        "<6>the done given on \"Q:a\" ended before it was known to reach the session \
         SKIFF1, which says that to-do no longer, or words it otherwise: it is his word \
         no longer, and where that session says the to-do again its row waits on him",
        "which done, whose, and what becomes of it"
    );
}

#[test]
fn why_a_send_failed_is_blanked_where_its_journal_line_is_made() {
    let line = missed(
        &done(1),
        "the node couldn't be asked or heard: no\u{1b}[31m such\nfile",
    );
    assert!(
        line.contains("the node couldn't be asked or heard: no [31m such file. It is sent"),
        "an error's own words reach the journal with nothing unseen in them: {line:?}"
    );
}

#[test]
fn a_telling_that_ends_or_rests_one_said_late_wakes_the_loop_to_tell_again() {
    for rests in [false, true] {
        let stood = Stood::refusing("harbour is out of reach");
        stood.sends.owe(done(1), false);
        stood.turned_after(0);
        stood.later(61);
        let late = stood.sends.late().len();
        if rests {
            stood.sends.rest(|_| true);
        } else {
            stood.sends.keep(|_| false);
        }
        assert_eq!(
            (late, stood.sends.late().len(), stood.counted().1),
            (1, 0, 1),
            "a telling read it late with no turn taken, then let it go or laid it to \
             rest (rests: {rests}): the loop is woken, so the row it told owed is told again"
        );
        stood.sends.rest(|_| rests);
        stood.sends.keep(|_| true);
        assert_eq!(
            stood.counted().1,
            1,
            "and a telling that moves nothing wakes nothing"
        );
    }
}

#[test]
fn each_send_bears_a_name_of_its_own_and_a_done_handed_over_awaits_under_it() {
    assert_eq!(
        minted(1_797_219_060_000, 1),
        "answer-1797219060000-1000001",
        "the launcher's shape for an answer's talk, counted from a million"
    );
    let stood = Stood::refusing("harbour is out of reach");
    stood.sends.owe(done(1), false);
    stood.turned_after(0);
    assert_eq!(
        stood.sends.awaited(),
        [],
        "one the node refused awaits nothing"
    );
    *stood.hands.lock().expect("the answer") = Ok(());
    stood.turned_after(5);
    let named = stood.named.lock().expect("the ids").clone();
    assert_eq!(
        (
            named.len(),
            named.first() == named.last(),
            stood.sends.awaited()
        ),
        (2, false, vec![(done(1), named[1].clone())]),
        "each send is named anew, and the one handed over awaits under its own: {named:?}"
    );
    stood.sends.owe(done(2), false);
    let (sends, ids) = (Arc::clone(&stood.sends), Arc::clone(&stood.named));
    let early = Arc::new(Mutex::new(None));
    let heard = Arc::clone(&early);
    let meanwhile: Box<dyn FnOnce() + Send> = Box::new(move || {
        let id = ids
            .lock()
            .expect("the ids")
            .last()
            .cloned()
            .unwrap_or_default();
        *heard.lock().expect("the word") = sends.answered("SKIFF1", &id);
    });
    stood
        .during
        .lock()
        .expect("what is done meanwhile")
        .push(meanwhile);
    stood.turned_after(0);
    assert_eq!(
        (
            early.lock().expect("the word").clone(),
            stood.sends.owed(),
            stood.sends.awaited()
        ),
        (Some(done(2)), Vec::new(), Vec::new()),
        "a session's word that comes while the node is still asked is taken, and ends it"
    );
}

#[test]
fn a_node_whose_answer_runs_on_with_no_lines_end_is_given_up_on_and_said_so() {
    let folder = tempfile::tempdir().expect("a folder");
    let socket = folder.path().join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a socket");
    let node = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("an asker");
        // Twice the most taken, all at once; the write ends as the asker
        // hangs up on it.
        let _ = stream.write_all(&vec![b'{'; 2 * LINE_MOST]);
    });
    assert_eq!(
        steered(&socket, &steer_of(&done(1), "answer-7-1000001"), PATIENCE),
        Err("the node couldn't be asked or heard: its answer ran on with no line's end".to_owned()),
        "what it writes is taken only so far, though its time isn't out"
    );
    node.join().expect("the node's thread");
}
