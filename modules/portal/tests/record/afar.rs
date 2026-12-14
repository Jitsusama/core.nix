//! The program asked for a session with no log on this machine,
//! which it asks of the node at the socket it's named. A socket
//! of the test's own stands in for the node, answering as
//! mycelium's PROTOCOL.md has a node answer an ask for entries:
//! no node is run.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixListener;
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;
use test_pace::Timed;

use super::{BEGUN, Folder, PATIENCE, Running, asked, journal, recorded, terminal};

/// What a stand-in node is given as a line to say nothing more of
/// an answer and not hang up, for longer than any case waits.
const HOLD: &str = "hold";

/// What a stand-in node says, each answer a line each: to each
/// ask for a record's newest entries or for what it gained, in
/// turn; to each ask for the entries before those read, in turn;
/// and to each ask to follow the record, in turn. It tells the
/// three apart as a node does, by the words `before` and
/// `follow`, since which comes first is the program's to choose:
/// a talk's read asks to follow once nothing else is asked of it.
#[derive(Default)]
struct Answers {
    asked: Vec<Vec<String>>,
    before: Vec<Vec<String>>,
    followed: Vec<Vec<String>>,
}

impl Answers {
    /// Answers that say the pieces of a record given for its
    /// newest entries, for each ask for the entries before, and
    /// for each ask to follow, and that each ended.
    fn of(newest: &[&str], before: &[&[&str]], followed: &[&[&str]]) -> Self {
        let said = |answers: &[&[&str]]| answers.iter().map(|pieces| saying(pieces)).collect();
        Self {
            asked: vec![saying(newest)],
            before: said(before),
            followed: said(followed),
        }
    }

    /// Answers to each ask for a record's newest entries as they
    /// are given, and none to any other.
    fn to(asked: Vec<Vec<String>>) -> Self {
        let (before, followed) = (Vec::new(), Vec::new());
        Self {
            asked,
            before,
            followed,
        }
    }
}

/// The program asked for `s1`, which has no log under `folder`,
/// with a node standing in at a socket there: it answers each ask
/// with the lines `answers` holds next for its kind and hangs up,
/// and hangs up at once on one it holds none for.
fn afar(folder: &Folder, answers: Answers) -> Command {
    let socket = folder.0.join("node");
    let listener = UnixListener::bind(&socket).expect("a socket is bound");
    let (mut said, mut before) = (answers.asked.into_iter(), answers.before.into_iter());
    let mut followed = answers.followed.into_iter();
    thread::spawn(move || {
        for asker in listener.incoming() {
            let Ok(mut asker) = asker else {
                return;
            };
            let heard = asker.try_clone().expect("the connection, to read");
            let mut ask = String::new();
            let _ = BufReader::new(heard).read_line(&mut ask);
            let answer = if ask.contains("\"follow\":true") {
                followed.next()
            } else if ask.contains("\"before\":") {
                before.next()
            } else {
                said.next()
            };
            // An answer that holds is said beside the next.
            thread::spawn(move || {
                for line in answer.into_iter().flatten() {
                    if line == HOLD {
                        thread::sleep(PATIENCE * 3);
                    }
                    // A program that has ended hears nothing more.
                    let _ = writeln!(asker, "{line}");
                }
            });
        }
    });
    let mut asked = asked(folder, "s1");
    asked.arg("--socket").arg(&socket);
    asked
}

/// A piece of the reader's output as the node says one, in base64:
/// each of these is one entry as the harness's reader says it, a
/// line, `{"type":"entry","entry":{…}}`. The first is e1, a message
/// of the user's that reads «Run the gate»; the second e2, the
/// assistant's after it, «It passed.».
const TYPED: &str = "\
    eyJ0eXBlIjoiZW50cnkiLCJlbnRyeSI6eyJ0eXBlIjoibWVzc2FnZSIsImlkIjoiZTEiLCJtZXNzYWdl\
    Ijp7InJvbGUiOiJ1c2VyIiwiY29udGVudCI6IlJ1biB0aGUgZ2F0ZSJ9fX0K";
const REPLIED: &str = "\
    eyJ0eXBlIjoiZW50cnkiLCJlbnRyeSI6eyJ0eXBlIjoibWVzc2FnZSIsImlkIjoiZTIiLCJwYXJlbnRJ\
    ZCI6ImUxIiwibWVzc2FnZSI6eyJyb2xlIjoiYXNzaXN0YW50IiwiY29udGVudCI6W3sidHlwZSI6InRl\
    eHQiLCJ0ZXh0IjoiSXQgcGFzc2VkLiJ9XX19fQo=";

/// Where a reader that knows the words that ask for less says it
/// is caught up, a line as the node says one, in base64: having
/// said e2 alone with an entry before it, and having said e1, the
/// log's first.
const NEWEST: &str = "\
    eyJ0eXBlIjoiY2F1Z2h0LXVwIiwibGFzdCI6ImUyIiwiZmlyc3QiOiJlMiIsImVhcmxpZXIiOnRydWV9\
    Cg==";
const FIRST: &str = "\
    eyJ0eXBlIjoiY2F1Z2h0LXVwIiwibGFzdCI6ImUxIiwiZmlyc3QiOiJlMSIsImVhcmxpZXIiOmZhbHNl\
    fQo=";

/// A talk of three, as the node says the two before its newest:
/// e1 once more, which here comes after e0, a message of the
/// user's that reads «Open the door»; and where the reader is
/// caught up having said e1 with one before it, and e0, the first.
const ASKED: &str = "\
    eyJ0eXBlIjoiZW50cnkiLCJlbnRyeSI6eyJ0eXBlIjoibWVzc2FnZSIsImlkIjoiZTEiLCJwYXJlbnRJ\
    ZCI6ImUwIiwibWVzc2FnZSI6eyJyb2xlIjoidXNlciIsImNvbnRlbnQiOiJSdW4gdGhlIGdhdGUifX19\
    Cg==";
const OPENED: &str = "\
    eyJ0eXBlIjoiZW50cnkiLCJlbnRyeSI6eyJ0eXBlIjoibWVzc2FnZSIsImlkIjoiZTAiLCJtZXNzYWdl\
    Ijp7InJvbGUiOiJ1c2VyIiwiY29udGVudCI6Ik9wZW4gdGhlIGRvb3IifX19Cg==";
const MIDDLE: &str = "\
    eyJ0eXBlIjoiY2F1Z2h0LXVwIiwibGFzdCI6ImUxIiwiZmlyc3QiOiJlMSIsImVhcmxpZXIiOnRydWV9\
    Cg==";
const OPENING: &str = "\
    eyJ0eXBlIjoiY2F1Z2h0LXVwIiwibGFzdCI6ImUwIiwiZmlyc3QiOiJlMCIsImVhcmxpZXIiOmZhbHNl\
    fQo=";

/// A node's answer that says `pieces` of a record and that it
/// ended, which one whose last piece is [`HOLD`] never comes to.
fn saying(pieces: &[&str]) -> Vec<String> {
    let entering = json!({"Ok": {"Entering": {"machine": "kestrel"}}}).to_string();
    let said = pieces.iter().map(|piece| match *piece {
        HOLD => HOLD.to_owned(),
        piece => json!({ "Out": piece }).to_string(),
    });
    let mut answer: Vec<String> = std::iter::once(entering).chain(said).collect();
    answer.push("\"Ended\"".to_owned());
    answer
}

/// A node's answer that refuses an ask, saying `why`.
fn refusing(why: &str) -> Vec<String> {
    vec![json!({"Err": why}).to_string()]
}

#[test]
fn a_session_with_no_log_here_is_asked_of_the_node_and_written_on_as_it_says_more() {
    let folder = Folder::of("afar");
    // A node that follows nothing says what the record gained to
    // an ask to follow, and that the answer ended.
    let answers = Answers::of(&[TYPED], &[], &[&[REPLIED]]);
    let mut running = Running::start(afar(&folder, answers));
    running.until("Run the gate");
    running.until("It passed.");
}

#[test]
fn a_record_read_from_its_newest_is_written_again_whole_once_the_talk_before_is_read() {
    let folder = Folder::of("newest");
    // The newest entry, then the one before it, and nothing gained.
    let answers = Answers::of(&[REPLIED, NEWEST], &[&[TYPED, FIRST]], &[&[]]);
    let mut running = Running::on_a_terminal(afar(&folder, answers), 139);
    running.until("Run the gate");
    let before = running.written.join("\n");
    let (owed, newest) = (before.find("still being read"), before.find("It passed."));
    assert!(
        owed.is_some() && owed < newest,
        "its newest first, under what is owed: {before:?}"
    );
    running.written.clear();
    running.until("It passed.");
    let whole = running.written.join("\n");
    assert!(
        !whole.contains("still being read"),
        "nothing owed: {whole:?}"
    );
    // A pipe keeps what it is written, and is written the whole.
    let folder = Folder::of("newest-piped");
    let answers = Answers::of(&[REPLIED, NEWEST], &[&[TYPED, FIRST]], &[&[]]);
    let mut piped = Running::start(afar(&folder, answers));
    piped.until("It passed.");
    let owed = |row: &String| row.contains("still being read");
    let any = piped.written.iter().any(owed);
    assert!(!any, "a pipe was told more is owed: {:?}", piped.written);
    let whole = piped.written.join("\n");
    let at = |words: &str| whole.find(words).unwrap_or(usize::MAX);
    let first = at("Run the gate") < at("It passed.");
    assert!(first, "written from the talk's first word: {whole:?}");
}

#[test]
fn a_talk_before_that_a_node_goes_on_giving_none_of_is_said_so_first_until_it_is_given() {
    let folder = Folder::of("stalled");
    // The newest entry with two before it, which the node hangs
    // up on three asks for and then says, one an ask. It hangs up
    // on every ask to follow the record, and says the record
    // gained nothing as often as it is asked, so that the talk
    // before is all it gives none of.
    let mut answers = Answers::of(&[REPLIED, NEWEST], &[], &[]);
    let (hung_up, given) = (Vec::new, saying(&[ASKED, MIDDLE]));
    let first = saying(&[OPENED, OPENING]);
    answers.before = vec![hung_up(), hung_up(), hung_up(), given, first];
    answers.asked.extend(vec![saying(&[]); 8]);
    let heard = journal(&folder);
    let began = Instant::now();
    let mut running = Running::on_a_terminal(afar(&folder, answers), 139);
    running.until("It passed.");
    running.until("couldn't be read, and is asked for again");
    // Said at the third miss and no sooner: the talk's read asks
    // again after a second, and then after two.
    let took = began.elapsed();
    let third = Duration::from_secs(3);
    assert!(took >= third, "said before a third miss: {took:?}");
    let written = running.written.join("\n");
    let (owed, unread) = (written.find("still being read"), written.find("couldn't"));
    assert!(
        owed.is_some() && owed < unread,
        "said to be read still until it wasn't: {written:?}"
    );
    // Asked again, the node gives it, and the page is written
    // once it is whole: no sooner, now the node answers.
    running.written.clear();
    running.until("Open the door");
    running.until("Run the gate");
    running.until("It passed.");
    let whole = running.written.join("\n");
    let owed = whole.contains("couldn't be read") || whole.contains("still being read");
    assert!(!owed, "a whole page says more is owed: {whole:?}");
    // Why the node gave none of the talk before is said to the
    // journal the once, as it says the same each time, and ends
    // no page.
    let (entries, words) = recorded(&heard, 5);
    let said = ["asked", "page", "newest", "refused", "whole"];
    assert_eq!(words, said, "what came of it: {entries:?}");
}

#[test]
fn what_a_record_read_afar_gains_is_written_as_a_node_that_follows_it_says_it() {
    let folder = Folder::of("followed");
    // The node says an entry to the ask to follow and doesn't end
    // its answer, as one that follows the log: an asker that
    // waited for the answer's end would write the entry only then.
    let answers = Answers::of(&[TYPED], &[], &[&[REPLIED, HOLD]]);
    let mut running = Running::start(afar(&folder, answers));
    running.until("Run the gate");
    running.until("It passed.");
}

#[test]
fn a_record_the_node_refuses_stays_on_a_terminal_as_a_page_that_says_why_whole() {
    let folder = Folder::of("refused-shown");
    // Longer than a line into a pipe is cut to.
    let no_reader = "its node was given no reader of entries, ".repeat(7);
    let refusal = format!("kestrel refused the entries: {no_reader}and that is all");
    let answers = Answers::to(vec![refusing(&refusal)]);
    let mut running = Running::on_a_terminal(afar(&folder, answers), 400);
    running.until("this session's record can't be read from here");
    running.until("kestrel refused the entries");
    let whole = running
        .written
        .iter()
        .any(|row| row.contains("and that is all"));
    assert!(whole, "the why was cut: {:?}", running.written);
    // The page is the window's to leave: the program stays under it.
    thread::sleep(Duration::from_millis(300));
    let ended = running.program.try_wait().expect("it is asked after");
    assert_eq!(ended, None, "the page went from under him");
}

/// A link that is down as he opens the record, twice over.
const NO_LINK: &str = "that session runs on kestrel: no link reaches kestrel now";

#[test]
fn a_record_the_node_refused_is_asked_for_again_and_written_once_the_node_says_it() {
    let folder = Folder::of("refused-again");
    // The link is down twice over, and then up.
    let answers = vec![refusing(NO_LINK), refusing(NO_LINK), saying(&[TYPED])];
    let mut running = Running::on_a_terminal(afar(&folder, Answers::to(answers)), 139);
    running.until("no link reaches kestrel now");
    running.until("The node is asked again");
    running.until("Run the gate");
    // The same refusal a second time is what he reads already, and
    // a screen written again at each would be cleared under him.
    let said = |words: &str| {
        let rows = running.written.iter();
        rows.filter(|row| row.contains(words)).count()
    };
    assert_eq!(
        said("no link reaches kestrel now"),
        1,
        "the refusal, once: {:?}",
        running.written
    );
    // The page takes the refusal's place as the one update that
    // clears it, and is begun as no second inside that.
    let updates = running.written.join("\n").matches(BEGUN).count();
    assert_eq!(updates, 1, "the page, once: {:?}", running.written);
}

#[test]
fn a_page_that_stays_ends_once_its_terminal_is_gone_though_nothing_hangs_up_on_it() {
    let folder = Folder::of("refused-gone");
    // The node refuses each ask in the same words, so nothing is
    // written to the terminal that would say it went.
    let answers = Answers::to(vec![refusing("kestrel refused the entries"); 8]);
    gone_under(afar(&folder, answers), "kestrel refused");
    // So it is while the node has yet to say a word of the record.
    let folder = Folder::of("asking-gone");
    let answers = Answers::to(vec![vec![HOLD.to_owned()]]);
    gone_under(afar(&folder, answers), "asking the node");
}

/// Runs `asked` on a terminal that goes once it reads `shown`,
/// and holds that the program ends then.
fn gone_under(mut asked: Command, shown: &'static str) {
    // Eighty across is what a terminal that is gone is read as, so
    // its width never says that it went, and a program that leads
    // no session, as this one, is sent no hang-up as it goes.
    let (mut ours, its) = terminal(80);
    let program = asked.stdout(its).spawn().expect("the program runs");
    drop(asked);
    let mut running = Running {
        program,
        rows: mpsc::channel().1,
        written: Vec::new(),
    };
    // The page is read here, so the terminal is the test's to close.
    let read = thread::spawn(move || {
        let (mut said, mut piece) = (String::new(), [0; 1024]);
        while !said.contains(shown) {
            let read = ours.read(&mut piece).expect("its terminal is read");
            said.push_str(&String::from_utf8_lossy(&piece[..read]));
        }
        ours
    });
    let started = Timed::start();
    while !read.is_finished() {
        assert!(started.within(PATIENCE), "it never read {shown:?}");
        thread::sleep(Duration::from_millis(10));
    }
    drop(read.join().expect("the terminal is given back"));
    running.ended();
}

#[test]
fn a_record_the_node_refuses_ends_it_as_not_found_in_the_node_s_words_alone() {
    let folder = Folder::of("refused");
    let ran = afar(&folder, Answers::to(vec![refusing(NO_LINK)])).output();
    let ran = ran.expect("the program runs");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(66), "how it ended: {said}");
    // The window says the last line the program wrote as its why.
    assert_eq!(said, format!("{NO_LINK}\n"), "what it said");
    assert_eq!(ran.stdout, b"", "it wrote a page of no record");
    // A socket no node listens at is said the same way.
    let nowhere = folder.0.join("nowhere");
    let ran = asked(&folder, "s1").arg("--socket").arg(&nowhere).output();
    let ran = ran.expect("the program runs");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(66), "how it ended: {said}");
    let unasked = format!("the node at {} couldn't be asked", nowhere.display());
    assert!(said.starts_with(&unasked), "what it said: {said:?}");
    assert_eq!(said.lines().count(), 1, "one line: {said:?}");
}

/// What is said of a talk the node answered for and said none of.
const NOTHING: &str = "the node says none of its talk: the machine that ran it holds no log \
    of it, or one with nothing to show yet";

#[test]
fn a_talk_the_node_says_none_of_is_said_so_until_the_node_says_any() {
    let folder = Folder::of("nothing-shown");
    let heard = journal(&folder);
    // The machine that ran it finds no log of it and ends its
    // answer well, and has one by the time it is asked again.
    let answers = vec![saying(&[]), saying(&[TYPED])];
    let mut running = Running::on_a_terminal(afar(&folder, Answers::to(answers)), 139);
    running.until("this session's record can't be read from here");
    running.until("the node says none of its talk");
    running.until("The node is asked again");
    let (entries, words) = recorded(&heard, 2);
    assert_eq!(words, ["asked", "refused"], "no page is told: {entries:?}");
    assert!(entries[1].contains(NOTHING), "why: {entries:?}");
    running.until("Run the gate");
    // Into a pipe it is the one line the program ends on.
    let folder = Folder::of("nothing-piped");
    let ran = afar(&folder, Answers::to(vec![saying(&[])])).output();
    let ran = ran.expect("the program runs");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(66), "how it ended: {said}");
    assert_eq!(said, format!("{NOTHING}\n"), "what it said");
    assert_eq!(ran.stdout, b"", "it wrote a page of no talk");
}

#[test]
fn a_node_that_stops_under_the_words_for_no_talk_is_why_until_it_answers_again() {
    let folder = Folder::of("nothing-stopped");
    // It says none of the talk and follows nothing; the link is
    // down at the next ask, said in another machine's words of
    // two lines; then it says none again, and then some.
    let down = NO_LINK.replace(": ", ":\n");
    let answers = Answers {
        asked: vec![saying(&[]), refusing(&down), saying(&[]), saying(&[TYPED])],
        before: Vec::new(),
        followed: vec![saying(&[])],
    };
    let mut running = Running::on_a_terminal(afar(&folder, answers), 139);
    running.until("the node says none of its talk");
    running.until(NO_LINK);
    running.until("Run the gate");
    let none = running.written.iter();
    let none = none.filter(|row| row.contains("the node says none of its talk"));
    assert_eq!(none.count(), 2, "said again: {:?}", running.written);
}

/// What the model thought after e1, e2 as the node says it: an
/// entry a record's page has no line of.
const THOUGHT: &str = "\
    eyJ0eXBlIjoiZW50cnkiLCJlbnRyeSI6eyJ0eXBlIjoibWVzc2FnZSIsImlkIjoiZTIiLCJwYXJlbnRJ\
    ZCI6ImUxIiwibWVzc2FnZSI6eyJyb2xlIjoiYXNzaXN0YW50IiwiY29udGVudCI6W3sidHlwZSI6InRo\
    aW5raW5nIiwidGhpbmtpbmciOiJXaGljaCBnYXRlPyJ9XX19fQo=";

#[test]
fn a_newest_stretch_with_no_line_isn_t_said_as_none_while_the_talk_before_is_read() {
    let folder = Folder::of("nothing-newest");
    // Into a pipe, which a talk said as none would end.
    let answers = Answers::of(&[THOUGHT, NEWEST], &[&[TYPED, FIRST]], &[]);
    let mut running = Running::start(afar(&folder, answers));
    running.until("Run the gate");
}

#[test]
fn a_record_with_the_talk_before_it_owed_isn_t_told_the_journal_as_read_whole() {
    let folder = Folder::of("journalled-owed");
    let heard = journal(&folder);
    // The node says nothing more of the talk before the newest.
    let answers = Answers::of(&[REPLIED, NEWEST], &[&[HOLD]], &[]);
    let _running = Running::on_a_terminal(afar(&folder, answers), 139);
    let (_, words) = recorded(&heard, 3);
    assert_eq!(words, ["asked", "page", "newest"], "what came of it");
    let soon = heard.set_read_timeout(Some(Duration::from_millis(500)));
    soon.expect("a wait that ends");
    assert_eq!(recorded(&heard, 1).1, [""; 0], "nothing more is said");
}

#[test]
fn how_a_node_gave_a_record_and_that_it_follows_it_is_told_the_journal() {
    let folder = Folder::of("journalled-afar");
    let heard = journal(&folder);
    // The newest entry, the one before it, and a follow the node
    // answers and goes on with.
    let answers = Answers::of(&[REPLIED, NEWEST], &[&[TYPED, FIRST]], &[&[HOLD]]);
    let mut running = Running::on_a_terminal(afar(&folder, answers), 139);
    running.until("Run the gate");
    let (entries, words) = recorded(&heard, 5);
    let said = ["asked", "page", "newest", "whole", "followed"];
    assert_eq!(words, said, "what was said: {entries:?}");
    let of = ", what the node says of it\n";
    assert!(entries[1].contains(of), "what its page was of: {entries:?}");
}

#[test]
fn a_record_a_node_refuses_and_then_gives_is_told_the_journal_so() {
    let folder = Folder::of("journalled-refused");
    let heard = journal(&folder);
    // The link is down twice over, and then the node says a short
    // log whole, with nothing before it, and hangs up on every
    // ask after for what the record gained.
    let answers = vec![refusing(NO_LINK), refusing(NO_LINK), saying(&[TYPED])];
    let mut running = Running::on_a_terminal(afar(&folder, Answers::to(answers)), 139);
    running.until("Run the gate");
    let (entries, words) = recorded(&heard, 5);
    let said = ["asked", "refused", "page", "whole", "refused"];
    assert_eq!(words, said, "a refusal the once: {entries:?}");
    let why = format!(": {NO_LINK}\nPRIORITY=4\n");
    assert!(entries[1].contains(&why), "why, as odd: {entries:?}");
    // A node that stops under its page is said too, in what it
    // said then, by a program that goes on.
    let stopped = !entries[4].contains(NO_LINK);
    assert!(stopped, "why it stopped, in its own words: {entries:?}");
}
