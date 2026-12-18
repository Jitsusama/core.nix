//! His keys to a cell, said to the node of the machine he sits at.
//! A session on another machine may ask for something on his screen
//! (a page opened in his browser), and the node here allows that
//! only while he is at that session's cell: which nothing told it,
//! since his keys go from this window to the cell and past the
//! node. So of a key the window hands a cell it says which cell and
//! where that cell's session runs, on a connection of its own and
//! in the node's plain wire, which opens with no hello.
//!
//! The node answers how long it holds the word, and nothing more is
//! said of that cell until then; after it, only the next key he
//! hands the cell says another. Nothing is said by a clock, so a
//! window he has left tells the node nothing. A node that refuses
//! the word or gives no answer is said to the journal once, until
//! it next takes one, and is asked no oftener than it last asked
//! for.
//!
//! The node takes the word as his only from the portal's own
//! program, which it reads of the process at the other end of the
//! connection: so it is said from this process, and by no program
//! run for it.

use std::collections::HashMap;
use std::io::{self, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{Node, waited};

/// How many seconds a word is held for where no answer has said.
const AGAIN: u64 = 5;

/// The longest an answer is taken to hold a word for, in seconds:
/// one that says longer is read as this, so no slip of a node's
/// quiets a window for the rest of its day.
const LONGEST: u64 = 3600;

/// How long the node is given to answer a word.
const WITHIN: Duration = Duration::from_secs(2);

/// The most bytes of an answer read: the node's is one short line.
const ANSWER: usize = 4096;

/// What the journal is told where the thread that says each word
/// has gone, and nothing says one.
const GONE: &str = "the thread that tells the node has gone";

/// A key of his that went to a cell: which cell, and the machine
/// its session runs on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Went {
    pub address: String,
    pub machine: String,
}

/// The word that says `went` to the node, in its plain wire.
fn word(went: &Went) -> Value {
    json!({"Keyed": {"address": went.address, "machine": went.machine}})
}

/// How many seconds the node holds a word for, read from the line
/// it answered one with.
///
/// # Errors
///
/// The node's own words where it refused the word, or what its
/// line was where that is neither.
fn again(line: &str) -> Result<u64, String> {
    let said: Value = serde_json::from_str(line).unwrap_or_default();
    if let Some(why) = said["Err"].as_str() {
        return Err(why.to_owned());
    }
    let seconds = said["Ok"]["Keyed"]["again_s"].as_u64();
    seconds.ok_or_else(|| format!("it answered no seconds to hold the word for: {line}"))
}

/// Says `went` to the node listening at `socket`, on a connection
/// of its own, and gives how many seconds it holds the word for.
///
/// # Errors
///
/// Why it took none: it couldn't be reached, hung up, gave no
/// answer `within` that long, or refused the word in its own.
fn ask(socket: &Path, went: &Went, within: Duration) -> Result<u64, String> {
    let answered = || -> io::Result<Option<String>> {
        let mut node = UnixStream::connect(socket)?;
        node.set_write_timeout(Some(within))?;
        writeln!(node, "{}", word(went))?;
        waited::line(&mut BufReader::new(node), within, ANSWER)
    };
    match answered() {
        Ok(Some(line)) => again(&line),
        Ok(None) => Err("the node hung up".to_owned()),
        Err(why) => Err(why.to_string()),
    }
}

/// When a word is next said of each cell, and what the node last
/// did with one.
#[derive(Debug)]
struct Rate {
    /// Until when nothing more is said of each cell.
    held: HashMap<String, Instant>,
    /// How long the node last said it holds a word for.
    again: Duration,
    /// Whether the node took no word the last time it was said one.
    failing: bool,
    /// Why it took none, until the journal is told.
    unsaid: Option<String>,
}

impl Default for Rate {
    fn default() -> Self {
        Self {
            held: HashMap::new(),
            again: Duration::from_secs(AGAIN),
            failing: false,
            unsaid: None,
        }
    }
}

impl Rate {
    /// Whether a key that went to the cell at `address` at `now` is
    /// one to say: none was said of that cell, or the time the last
    /// is held for is up. One that is holds the cell from then for
    /// as long as the node last said, so the keys he presses while
    /// the node is being told say nothing more.
    fn due(&mut self, address: &str, now: Instant) -> bool {
        // A cell whose time is up is forgotten, so what is kept is
        // no more than the cells he typed to in the last while.
        self.held.retain(|_, until| *until > now);
        if self.held.contains_key(address) {
            return false;
        }
        self.held.insert(address.to_owned(), now + self.again);
        true
    }

    /// Takes what the node `answered` a word of the cell at
    /// `address` at `now`: the cell is held from then for as long
    /// as it said, or as it last said where it took none. Why it
    /// took none is kept for the journal only where the word before
    /// was taken, so a node that refuses every one is said once.
    fn heard(&mut self, address: &str, answered: Result<u64, String>, now: Instant) {
        match answered {
            Ok(seconds) => {
                self.again = Duration::from_secs(seconds.clamp(1, LONGEST));
                self.failing = false;
            }
            Err(why) => {
                if !self.failing {
                    self.unsaid = Some(why);
                }
                self.failing = true;
            }
        }
        self.held.insert(address.to_owned(), now + self.again);
    }

    /// Why the node took no word, where the journal hasn't been
    /// told since it last took one.
    fn unsaid(&mut self) -> Option<String> {
        self.unsaid.take()
    }
}

/// Says each word handed to `asked` to the node at `socket`, in
/// turn, and has `rate` keep what the node answered each: until
/// nothing is left that hands one on, as a window's end leaves it.
fn tells(asked: &Receiver<Went>, rate: &Mutex<Rate>, socket: &Path) {
    for went in asked {
        let answered = ask(socket, &went, WITHIN);
        // A thread that broke holding it keeps nothing more.
        let Ok(mut rate) = rate.lock() else { return };
        rate.heard(&went.address, answered, Instant::now());
    }
}

/// Where a window says his keys to a cell, and how often.
#[derive(Clone, Debug)]
pub struct Keyed {
    /// Where a word is handed to the thread that says it.
    asks: Sender<Went>,
    /// When each cell is next said, kept with that thread.
    rate: Arc<Mutex<Rate>>,
}

impl Keyed {
    /// One that says each word to `node` on a thread of its own, so
    /// a node slow to answer holds no key back.
    #[must_use]
    pub fn telling(node: Node) -> Self {
        let (asks, asked) = mpsc::channel::<Went>();
        let keyed = Self::to(asks);
        let rate = Arc::clone(&keyed.rate);
        thread::spawn(move || tells(&asked, &rate, &node.socket));
        keyed
    }

    /// One that hands each word to `asks` and says none itself, as
    /// a test hears what a window would say.
    #[must_use]
    pub fn to(asks: Sender<Went>) -> Self {
        let rate = Arc::new(Mutex::new(Rate::default()));
        Self { asks, rate }
    }

    /// A key of his went to the cell at `address`, whose session
    /// runs on `machine`, at `now`: the node is told where a word
    /// of that cell is due. It gives why the node took no word,
    /// once, for the journal.
    pub fn went(&self, address: &str, machine: &str, now: Instant) -> Option<String> {
        // A thread that broke holding it says nothing more.
        let mut rate = self.rate.lock().ok()?;
        if rate.due(address, now) {
            let (address, machine) = (address.to_owned(), machine.to_owned());
            let went = Went { address, machine };
            if let Err(unsent) = self.asks.send(went) {
                rate.heard(&unsent.0.address, Err(GONE.to_owned()), now);
            }
        }
        rate.unsaid()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::Shutdown;
    use std::os::unix::net::UnixListener;
    use std::sync::mpsc;
    use std::thread;

    use serde_json::json;

    use super::*;
    use crate::wrote::Folder;

    /// The word that he typed into the cell `address`, whose
    /// session runs on `machine`.
    pub(crate) fn went(address: &str, machine: &str) -> Went {
        let (address, machine) = (address.to_owned(), machine.to_owned());
        Went { address, machine }
    }

    #[test]
    fn the_word_names_the_cell_and_the_machine_its_session_runs_on() {
        let said = word(&went("GATE01", "kestrel"));
        let whole = json!({"Keyed": {"address": "GATE01", "machine": "kestrel"}});
        assert_eq!(said, whole, "the word as the node's plain wire takes it");
    }

    #[test]
    fn an_answer_says_how_long_the_word_is_held_or_why_none_was_taken() {
        let held = again(r#"{"Ok":{"Keyed":{"again_s":7}}}"#);
        assert_eq!(held, Ok(7), "the node's own seconds");
        let refused = again(r#"{"Err":"only the portal says his keys"}"#);
        let why = "only the portal says his keys".to_owned();
        assert_eq!(refused, Err(why), "a refusal in the node's words");
        // An answer to something else, one with no seconds and a
        // line that is no answer each say what came, and hold
        // nothing.
        for other in [
            r#"{"Ok":{"Sessions":[]}}"#,
            r#"{"Ok":{"Keyed":{}}}"#,
            r#"{"Ok":{"Keyed":{"again_s":"soon"}}}"#,
            "no",
        ] {
            let why = again(other).expect_err("it said no seconds");
            assert!(why.contains(other), "{other} came to {why:?}");
        }
    }

    #[test]
    fn a_cell_is_said_once_until_the_node_s_time_is_up_and_then_at_its_next_key() {
        let mut rate = Rate::default();
        let first = Instant::now();
        let after = |seconds: u64| first + Duration::from_secs(seconds);
        assert!(rate.due("GATE01", first), "the first key to a cell");
        // While the node is being told, his next keys say nothing.
        assert!(!rate.due("GATE01", after(1)), "a key as the node is told");
        // Another cell is said by itself.
        assert!(rate.due("MIRROR", after(1)), "the first key to another");
        rate.heard("GATE01", Ok(7), after(2));
        assert!(!rate.due("GATE01", after(8)), "a key inside its seconds");
        assert!(rate.due("GATE01", after(9)), "the next key after them");
        // A cell said from then on is held as long as the node last
        // said, and not the five of one that never has.
        rate.heard("GATE01", Ok(7), after(9));
        assert!(rate.due("ROOMS1", after(10)), "a third cell");
        assert!(!rate.due("ROOMS1", after(16)), "held by the last answer");
        assert!(rate.due("ROOMS1", after(17)), "and no longer");
    }

    #[test]
    fn seconds_of_none_or_past_an_hour_are_read_as_one_and_as_an_hour() {
        let mut rate = Rate::default();
        let first = Instant::now();
        let after = |seconds: u64| first + Duration::from_secs(seconds);
        assert!(rate.due("GATE01", first), "the first key");
        // No seconds at all would say every key.
        rate.heard("GATE01", Ok(0), first);
        let short = first + Duration::from_millis(999);
        assert!(!rate.due("GATE01", short), "inside a second of none");
        assert!(rate.due("GATE01", after(1)), "a second after none");
        rate.heard("GATE01", Ok(u64::MAX), after(1));
        assert!(!rate.due("GATE01", after(LONGEST)), "inside the hour");
        assert!(rate.due("GATE01", after(LONGEST + 1)), "the hour up");
    }

    #[test]
    fn a_node_that_takes_no_word_is_said_once_and_asked_no_oftener_than_it_last_said() {
        let mut rate = Rate::default();
        let first = Instant::now();
        let after = |seconds: u64| first + Duration::from_secs(seconds);
        assert_eq!(rate.unsaid(), None, "nothing was said yet");
        assert!(rate.due("GATE01", first), "the first key");
        rate.heard("GATE01", Err("it refused".to_owned()), first);
        assert_eq!(rate.unsaid().as_deref(), Some("it refused"), "why");
        assert_eq!(rate.unsaid(), None, "said once");
        // It is asked again as it would be had it taken the word,
        // by the five seconds of a node that never said its own.
        assert!(!rate.due("GATE01", after(4)), "inside the five");
        assert!(rate.due("GATE01", after(5)), "the next key after them");
        rate.heard("GATE01", Err("it refused again".to_owned()), after(5));
        assert_eq!(rate.unsaid(), None, "a second refusal running");
        // One it takes ends the run, and its seconds are kept by
        // the refusal after.
        assert!(rate.due("GATE01", after(10)), "five after the second");
        rate.heard("GATE01", Ok(9), after(10));
        assert!(rate.due("GATE01", after(19)), "nine after one taken");
        rate.heard("GATE01", Err("it hung up".to_owned()), after(19));
        assert_eq!(rate.unsaid().as_deref(), Some("it hung up"), "a new run");
        assert!(!rate.due("GATE01", after(27)), "held nine by the last");
        assert!(rate.due("GATE01", after(28)), "and no longer");
    }

    /// A node standing in at a socket of `test`'s own: it takes one
    /// connection, says what line it was asked and answers `line`,
    /// or hangs up where there is none. It hangs up by saying no
    /// more and reads on until its asker has gone, so one that
    /// writes a second line is never writing to a socket closed
    /// under it, however the two threads are run.
    pub(crate) fn node(test: &str, line: Option<&'static str>) -> (Folder, mpsc::Receiver<String>) {
        let folder = Folder::of(test);
        let listener = UnixListener::bind(folder.0.join("node")).expect("a socket is bound");
        let (tell, asked) = mpsc::channel();
        thread::spawn(move || {
            let (mut window, _) = listener.accept().expect("it is asked");
            let heard = window.try_clone().expect("the connection, to read");
            let mut heard = BufReader::new(heard);
            let mut ask = String::new();
            let _ = heard.read_line(&mut ask);
            // A test that has ended hears nothing more.
            let _ = tell.send(ask);
            if let Some(line) = line {
                let _ = writeln!(window, "{line}");
            }
            let _ = window.shutdown(Shutdown::Write);
            let _ = io::copy(&mut heard, &mut io::sink());
        });
        (folder, asked)
    }

    #[test]
    fn the_word_is_the_first_line_of_a_connection_of_its_own_and_its_answer_is_read() {
        let long = Duration::from_secs(60);
        let gate = went("GATE01", "kestrel");
        let taken = r#"{"Ok":{"Keyed":{"again_s":9}}}"#;
        let (folder, asked) = node("keyed-taken", Some(taken));
        let held = ask(&folder.0.join("node"), &gate, long);
        assert_eq!(held, Ok(9), "the node's seconds");
        // No hello came before it: the plain wire takes none.
        let line = asked.recv().expect("what the node was asked");
        let said: Value = serde_json::from_str(&line).expect("one line of JSON");
        assert_eq!(said, word(&gate), "the first line it was said");
        let (folder, _asked) = node("keyed-refused", Some(r#"{"Err":"not here"}"#));
        let refused = ask(&folder.0.join("node"), &gate, long);
        assert_eq!(refused, Err("not here".to_owned()), "its refusal");
        let (folder, _asked) = node("keyed-hung-up", None);
        let hung = ask(&folder.0.join("node"), &gate, long);
        assert_eq!(hung, Err("the node hung up".to_owned()), "no answer");
        let nowhere = Folder::of("keyed-nowhere");
        let unheard = ask(&nowhere.0.join("node"), &gate, long);
        let why = unheard.expect_err("nothing listens there");
        assert!(!why.is_empty(), "a node out of reach says why");
    }

    #[test]
    fn each_word_handed_on_is_said_in_turn_and_its_answer_kept_for_its_cell() {
        let taken = r#"{"Ok":{"Keyed":{"again_s":9}}}"#;
        let (folder, heard) = node("keyed-told", Some(taken));
        let (tell, asked) = mpsc::channel();
        let rate = Mutex::new(Rate::default());
        let gate = went("GATE01", "kestrel");
        tell.send(gate.clone()).expect("a word to say");
        // Nothing more hands one on, as once a window has ended.
        drop(tell);
        let before = Instant::now();
        tells(&asked, &rate, &folder.0.join("node"));
        let after = Instant::now();
        let line = heard.recv().expect("what the node was asked");
        let said: Value = serde_json::from_str(&line).expect("one line of JSON");
        assert_eq!(said, word(&gate), "the word it was said");
        // The cell is held from the answer for the node's nine
        // seconds, and not the five of a node that never answered.
        let mut rate = rate.lock().expect("nothing broke holding it");
        let inside = before + Duration::from_secs(8);
        assert!(!rate.due("GATE01", inside), "inside the node's seconds");
        let past = after + Duration::from_secs(9);
        assert!(rate.due("GATE01", past), "the node's seconds up");
    }

    #[test]
    fn a_key_that_went_is_handed_on_where_its_cell_is_due_and_a_thread_gone_is_said() {
        let (tell, told) = mpsc::channel();
        let keyed = Keyed::to(tell);
        let first = Instant::now();
        assert_eq!(keyed.went("GATE01", "kestrel", first), None, "said");
        assert_eq!(keyed.went("GATE01", "kestrel", first), None, "held");
        assert_eq!(keyed.went("MIRROR", "wren", first), None, "another");
        let said: Vec<Went> = told.try_iter().collect();
        let wanted = [went("GATE01", "kestrel"), went("MIRROR", "wren")];
        assert_eq!(said, wanted, "one word a cell");
        // With nothing left to say it, the journal is told why
        // once, and the cell is held as by any word not taken.
        drop(told);
        let later = first + Duration::from_secs(AGAIN);
        let why = "the thread that tells the node has gone";
        let gone = keyed.went("GATE01", "kestrel", later);
        assert_eq!(gone.as_deref(), Some(why), "nothing says it");
        assert_eq!(keyed.went("GATE01", "kestrel", later), None, "said once");
        let again = later + Duration::from_secs(AGAIN);
        assert_eq!(keyed.went("GATE01", "kestrel", again), None, "once a run");
    }
}
