//! The cases of `uses_far.rs`: what a node's answer for another
//! machine is read as, and the asker asking each pace while a cell
//! there is shown, one ask out to a machine at a time, no oftener
//! for what shows it going and coming back, and no more once none is.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::mpsc::{self, Sender, SyncSender};

use super::*;

/// The pace a case's asker asks at, and how long a case waits for
/// what must come.
const PACE: Duration = Duration::from_millis(20);
const WAITS: Duration = Duration::from_secs(30);

/// Long enough for an asker that asked when it shouldn't to have been
/// heard, many paces over; one slow to ask can only pass this.
const QUIET: Duration = Duration::from_millis(300);

/// What a node says a session uses, with its processor time at `cpu`.
fn uses(cpu: u64) -> Value {
    json!({
        "at": "2026-12-14T12:00:05Z", "since": "2026-12-14T08:00:00Z",
        "cpu_usec": cpu, "memory_bytes": 2_000_000_000_u64,
        "memory_peak_bytes": 3_500_000_000_u64, "read_bytes": 1,
        "written_bytes": 2, "processes": 19,
    })
}

fn ids(named: &[&str]) -> Vec<String> {
    named.iter().map(|id| (*id).to_owned()).collect()
}

#[test]
fn an_answer_says_each_session_asked_and_one_left_out_has_no_figure_there() {
    let now = Instant::now();
    let reply = json!({"Ok": {"Uses": {
        "s-3": uses(7), "s-5": {"at": 12}, "s-9": uses(1),
    }}});
    let named = ids(&["s-3", "s-4", "s-5"]);
    let heard = answer("heron", &named, Some(&reply), now);
    assert_eq!(heard.machine, "heron", "said by the machine asked");
    assert_eq!(heard.refused, None, "an answer is no refusal");
    let said = heard.said.expect("the node answered");
    let read = |id: &str| match said.get(id) {
        Some(Listed::Used(used)) => Some(used.cpu_usec),
        Some(Listed::Bare | Listed::Misread) | None => None,
    };
    assert_eq!(
        read("s-3"),
        Some(Some(7)),
        "a reading, as a record's is read"
    );
    assert_eq!(
        said.get("s-4"),
        Some(&Listed::Bare),
        "one the machine left out has no figure there, which is not nought"
    );
    assert_eq!(
        said.get("s-5"),
        Some(&Listed::Misread),
        "one in a shape that isn't read here is said so"
    );
    assert_eq!(
        said.get("s-9"),
        None,
        "and one nobody asked of is not taken"
    );
}

#[test]
fn a_refusal_is_kept_in_the_nodes_words_on_one_line_and_no_reply_is_no_answer() {
    let now = Instant::now();
    let why = "heron is reached by no link here now, so nothing there can be asked";
    let refused = answer("heron", &ids(&["s-3"]), Some(&json!({"Err": why})), now);
    assert_eq!(refused.refused.as_deref(), Some(why), "as it was said");
    assert_eq!(refused.failed, None, "and a refusal is no failed ask");
    assert_eq!(refused.said, None, "and it says no session's");
    // The escape is made rather than spelled: commands-agree reads this
    // file as the command's own source, which draws no colour itself.
    let escape = char::from(0x1b);
    let long = format!("heron answered\n{escape}[31m{}", "x".repeat(2 * WORDS_MOST));
    let cut = answer("heron", &ids(&["s-3"]), Some(&json!({"Err": long})), now);
    let cut = cut.refused.expect("a refusal");
    assert!(
        cut.starts_with("heron answered[31mxxx") && cut.chars().count() == WORDS_MOST,
        "words that may be another machine's are held to one line a drawer shows: {cut}"
    );
    let silent = answer("heron", &ids(&["s-3"]), None, now);
    assert_eq!(
        (silent.said, silent.refused, silent.failed),
        (None, None, Some(Failed::Silent)),
        "a node that didn't answer refused nothing"
    );
    let odd = answer("heron", &ids(&["s-3"]), Some(&json!({"Ok": "Noted"})), now);
    assert_eq!(
        (odd.said, odd.refused, odd.failed),
        (None, None, Some(Failed::Misshapen)),
        "nor did one that answered something else, in no shape read here"
    );
}

#[test]
fn why_an_ask_brought_no_figures_is_said_for_the_journal() {
    let now = Instant::now();
    let named = ids(&["s-3"]);
    let why = |reply: Result<Value, sprout::Unanswered>| {
        let answer = answer("heron", &named, reply.as_ref().ok(), now);
        unread(&reply, &answer)
    };
    assert_eq!(
        why(Ok(json!({"Ok": {"Uses": {}}}))),
        None,
        "an answer is read, whatever it says"
    );
    assert_eq!(
        why(Ok(json!({"Err": "heron answered nothing in time"}))).as_deref(),
        Some("heron answered nothing in time"),
        "a refusal in its own words"
    );
    assert_eq!(
        why(Err(sprout::Unanswered::Silent)).as_deref(),
        Some("this machine's node didn't answer in time"),
        "and an ask nothing answered is not one read again"
    );
    assert_eq!(
        why(Ok(json!({"Ok": "Noted"}))).as_deref(),
        Some("this machine's node answered {\"Ok\":\"Noted\"}"),
        "nor is an answer to something else"
    );
}

// A drawer said another machine's node gave no answer when it was this
// machine's that couldn't be reached, so a healthy machine was blamed.
#[test]
fn an_ask_this_machines_node_failed_says_what_became_of_it_there() {
    let now = Instant::now();
    let named = ids(&["s-3"]);
    let failed = |reply: Result<Value, sprout::Unanswered>| {
        let answer = ended("heron", &named, &reply, now);
        (answer.said.is_some(), answer.refused, answer.failed)
    };
    let gone = std::io::Error::from(std::io::ErrorKind::NotFound);
    assert_eq!(
        [
            failed(Err(sprout::Unanswered::Unreached(gone))),
            failed(Err(sprout::Unanswered::Silent)),
            failed(Ok(json!({"Ok": "Noted"}))),
            failed(Ok(json!({"Ok": {"Uses": {}}}))),
        ],
        [
            (false, None, Some(Failed::Unreached)),
            (false, None, Some(Failed::Silent)),
            (false, None, Some(Failed::Misshapen)),
            (true, None, None),
        ],
        "a node not reached, one silent, an answer in no shape read, and one read"
    );
}

/// A node standing in at a socket of the case's own: each ask made of
/// it is handed on with the connection it came on, which answers
/// nothing until the case does.
fn node(case: &str) -> (PathBuf, mpsc::Receiver<(Value, UnixStream)>) {
    let socket =
        std::env::temp_dir().join(format!("agents-far-{case}-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
    let (asked, asks) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let mut line = String::new();
            let read = stream.try_clone().expect("a stream to read");
            let _ = BufReader::new(read).read_line(&mut line);
            let ask = serde_json::from_str(&line).unwrap_or_default();
            if asked.send((ask, stream)).is_err() {
                return;
            }
        }
    });
    (socket, asks)
}

/// An asker of the node at `socket`, asking of what the case last set
/// shown: what wakes it, what it tells, and its thread.
struct Asker {
    shown: Arc<Mutex<(Shown, Duration)>>,
    wake: SyncSender<()>,
    told: mpsc::Receiver<Said>,
    thread: thread::JoinHandle<()>,
}

impl Asker {
    /// An asker whose hearer stays while `hears` says so.
    fn of(socket: &Path, hears: Arc<AtomicBool>) -> Self {
        let shown = Arc::new(Mutex::new((Shown::new(), PACE)));
        let (wake, woken) = mpsc::sync_channel(1);
        let (tell, told): (Sender<Said>, _) = mpsc::channel();
        let (socket, read) = (socket.to_owned(), Arc::clone(&shown));
        let thread = thread::spawn(move || {
            let read = move || read.lock().expect("what the case set").clone();
            ask_while_shown(&socket, &woken, read, move |said| {
                let _ = tell.send(said);
                hears.load(Ordering::Acquire)
            });
        });
        Self {
            shown,
            wake,
            told,
            thread,
        }
    }

    /// Has `machines` be what is shown, each with its sessions, and
    /// wakes the asker as the shell's line does.
    fn shows(&self, machines: &[(&str, &[&str])]) {
        self.shows_at(machines, PACE);
    }

    /// The same, asked at `pace`.
    fn shows_at(&self, machines: &[(&str, &[&str])], pace: Duration) {
        let shown = machines
            .iter()
            .map(|(machine, named)| ((*machine).to_owned(), ids(named)));
        *self.shown.lock().expect("what the case sets") = (shown.collect(), pace);
        let _ = self.wake.try_send(());
    }
}

/// Answers `stream`, a connection an ask came on, with `reply`.
fn answers(mut stream: UnixStream, reply: &Value) {
    writeln!(stream, "{reply}").expect("the node answers");
}

#[test]
fn a_machine_is_asked_each_pace_while_shown_and_one_ask_is_out_to_it_at_a_time() {
    let (socket, asks) = node("paced");
    let hears = Arc::new(AtomicBool::new(true));
    let asker = Asker::of(&socket, Arc::clone(&hears));
    asker.shows(&[("heron", &["s-3"])]);
    let (first, held) = asks.recv_timeout(WAITS).expect("heron is asked once shown");
    assert_eq!(
        first,
        json!({"UsesOn": {"machine": "heron", "sessions": ["s-3"]}}),
        "the sessions shown there, by the machine's name"
    );
    assert!(
        asks.recv_timeout(QUIET).is_err(),
        "while that ask is out heron isn't asked again, however many paces pass"
    );
    asker.shows(&[("heron", &["s-3"]), ("dory", &["s-9"])]);
    let (beside, _dory) = asks.recv_timeout(WAITS).expect("dory is asked beside it");
    assert_eq!(
        beside["UsesOn"]["machine"], "dory",
        "another machine is asked at once, and waits on no ask out to the first"
    );
    answers(held, &json!({"Ok": {"Uses": {"s-3": uses(7)}}}));
    let (again, _held) = asks.recv_timeout(WAITS).expect("heron is asked again");
    assert_eq!(
        again["UsesOn"]["machine"], "heron",
        "and once its ask ended, it is asked again at the next pace"
    );
    let first = asker.told.recv_timeout(WAITS).expect("the asker tells");
    let paced = |shown: &Shown, pace: &Duration| shown.contains_key("heron") && *pace == PACE;
    assert!(
        matches!(&first, Said::Asked(shown, _, pace) if paced(shown, pace)),
        "which sessions are asked of, and how often, is said ahead of any answer: {first:?}"
    );
    let until = Instant::now() + WAITS;
    let left = || until.saturating_duration_since(Instant::now());
    let mut told = std::iter::from_fn(|| asker.told.recv_timeout(left()).ok());
    let answered = told.find_map(|said| match said {
        Said::Answered(answer) => Some(answer),
        Said::Asked(..) => None,
    });
    let answered = answered.expect("an answer is handed on while the asker lives");
    assert_eq!(
        (answered.machine.as_str(), answered.said.is_some()),
        ("heron", true),
        "and what heron's node answered is handed on as heron's"
    );
    hears.store(false, Ordering::Release);
    asker
        .thread
        .join()
        .expect("the asker ends once its hearer has gone");
    let _ = std::fs::remove_file(socket);
}

#[test]
fn nothing_is_asked_once_nothing_is_shown_and_the_asker_ends_with_its_hearer() {
    let (socket, asks) = node("stops");
    let hears = Arc::new(AtomicBool::new(true));
    let asker = Asker::of(&socket, Arc::clone(&hears));
    assert!(
        asker.told.recv_timeout(QUIET).is_err(),
        "an asker with nothing shown says and asks nothing"
    );
    asker.shows(&[("heron", &["s-3"])]);
    let (_ask, held) = asks.recv_timeout(WAITS).expect("heron is asked once shown");
    answers(held, &json!({"Ok": {"Uses": {}}}));
    let (_ask, held) = asks
        .recv_timeout(WAITS)
        .expect("and again at the next pace");
    answers(held, &json!({"Ok": {"Uses": {}}}));
    asker.shows(&[]);
    // One more may have been on its way as the view was cleared.
    let straggler = asks.recv_timeout(QUIET).is_ok();
    assert!(
        !straggler || asks.recv_timeout(QUIET).is_err(),
        "once nothing there is shown, the machine is asked no more"
    );
    let said: Vec<Said> = asker.told.try_iter().collect();
    // The straggler's answer may come after it.
    let cleared = |said: &Said| matches!(said, Said::Asked(shown, ..) if shown.is_empty());
    assert!(
        said.iter().rev().take(2).any(cleared),
        "and that none is asked of any more is said, so no cell says it is: {said:?}"
    );
    hears.store(false, Ordering::Release);
    asker.shows(&[("heron", &["s-3"])]);
    asker
        .thread
        .join()
        .expect("the asker ends once its hearer has gone");
    let _ = std::fs::remove_file(socket);
}

#[test]
fn a_machine_is_asked_no_oftener_than_its_pace_though_what_shows_it_came_back() {
    let (socket, asks) = node("slow");
    let hears = Arc::new(AtomicBool::new(true));
    let asker = Asker::of(&socket, Arc::clone(&hears));
    // A pace no case outlasts, as the lens's is to a launcher's turns.
    asker.shows_at(&[("heron", &["s-3"])], WAITS);
    let (_ask, held) = asks.recv_timeout(WAITS).expect("heron is asked once shown");
    answers(held, &json!({"Ok": {"Uses": {}}}));
    asker.shows(&[]);
    asker.shows_at(&[("heron", &["s-3", "s-4"])], WAITS);
    assert!(
        asks.recv_timeout(QUIET).is_err(),
        "shown again inside its pace, the machine is not asked again for that"
    );
    let said: Vec<Said> = asker.told.try_iter().collect();
    let last = said.iter().rev().find_map(|said| match said {
        Said::Asked(shown, ..) => Some(shown.get("heron").map_or(0, Vec::len)),
        Said::Answered(_) => None,
    });
    assert_eq!(
        last,
        Some(2),
        "though which of its sessions are asked of now is said: {said:?}"
    );
    asker.shows(&[("heron", &["s-3"])]);
    let (ask, _held) = asks.recv_timeout(WAITS).expect("heron is asked again");
    assert_eq!(
        ask["UsesOn"]["sessions"],
        json!(["s-3"]),
        "and a page of a cell there asks at its own pace, which has passed"
    );
    hears.store(false, Ordering::Release);
    asker.shows(&[]);
    asker
        .thread
        .join()
        .expect("the asker ends once its hearer has gone");
    let _ = std::fs::remove_file(socket);
}

#[test]
fn the_journal_is_told_a_machines_first_answer_and_each_change_after_it() {
    let (read, unread) = (
        None,
        Some("heron is reached by no link here now".to_owned()),
    );
    let line = |before: Option<&Option<String>>, why: &Option<String>| {
        journalled("heron", before, why.as_deref())
    };
    assert_eq!(
        line(None, &read).as_deref(),
        Some("agents: what sessions use on heron is read"),
        "a far node's first good answer is said once, the only proof of it at home"
    );
    assert_eq!(
        line(Some(&read), &read),
        None,
        "and no answer like the last"
    );
    assert_eq!(
        line(None, &unread).as_deref(),
        Some("agents: what sessions use on heron is unread: heron is reached by no link here now"),
        "a first ask that brought none says why"
    );
    assert_eq!(
        line(Some(&unread), &unread),
        None,
        "once, while it stays so"
    );
    assert_eq!(
        line(Some(&unread), &read).as_deref(),
        Some("agents: what sessions use on heron is read again"),
        "and one read after it wasn't says so"
    );
}
