//! A session's talk read from the realm's node: where the session's
//! log is on no disk of this machine, the node is asked for its
//! entries on its socket, and says them as the reader on the machine
//! that holds the log says them, each entry as the line of JSON pi's
//! log keeps it as (mycelium's PROTOCOL.md, Entries). The talk is
//! made of the same entries a log here would give, so it reads the
//! same from either (`talk`).
//!
//! How the node is asked, and what it says, is read by itself
//! (`wire`). The record is asked for from its newest (`newest`), and
//! the talk before that as the log whole (`whole`). The node is asked to
//! follow it, and says each entry as the log gains it (`follows`);
//! one that follows nothing is asked every other second. An entry
//! a node said lean is asked for again by itself, whole (`one`).
//!
//! A page had a reader of its own here, which took a node's lines
//! as they came and made the page of them. It read a whole log
//! from a node that knew no word for less, and walked the branch
//! shown a second way: a page is made of what a talk says now, as
//! everything else that shows a session is.

mod follows;
mod newest;
mod one;
mod talk;
mod whole;
mod wire;

pub(super) use self::talk::Afar;

#[cfg(test)]
pub(super) mod tests {
    use std::fs;
    use std::io::{self, BufRead, BufReader, Write};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::sync::mpsc::{self, Receiver};
    use std::thread;
    use std::time::Duration;

    use serde_json::{Value, json};

    use super::newest::NEWEST;
    use super::newest::tests::answer;
    use super::wire::bytes;
    use super::*;
    use crate::record::Page;
    use crate::record::talk::{Before, Came, Entry, Gained, Part, Said, Stretch, Talk, Writing};
    use crate::record::tests::said;
    use crate::wrote::{Folder, replied, typed};

    /// A node standing in on a socket of one test's own: it answers
    /// each ask in turn with the lines given for it and hangs up,
    /// and keeps what it was asked.
    pub(in crate::record::far) struct Node {
        folder: Folder,
        asked: Receiver<Value>,
    }

    impl Node {
        pub(in crate::record::far) fn of(test: &str, answers: Vec<Vec<String>>) -> Self {
            let folder = Folder::of(test);
            let listener = UnixListener::bind(folder.0.join("node")).expect("a socket is bound");
            let (tell, asked) = mpsc::channel();
            thread::spawn(move || {
                for answer in answers {
                    let Ok((mut client, _)) = listener.accept() else {
                        return;
                    };
                    let mut ask = String::new();
                    let heard = client.try_clone().expect("the connection, to read");
                    let _ = BufReader::new(heard).read_line(&mut ask);
                    // A test that has ended hears nothing more.
                    let _ = tell.send(serde_json::from_str(&ask).unwrap_or_default());
                    for line in answer {
                        match &*line {
                            PAUSE => thread::sleep(PAUSED),
                            DRIP => drips(&mut client),
                            line => drop(writeln!(client, "{line}")),
                        }
                    }
                }
            });
            Self { folder, asked }
        }

        pub(in crate::record::far) fn socket(&self) -> PathBuf {
            self.folder.0.join("node")
        }

        /// What each ask so far asked for, less the session.
        pub(in crate::record::far) fn asked(&self) -> Vec<Value> {
            let less = |mut ask: Value| {
                let asked = ask["Entries"].as_object_mut();
                asked.and_then(|asked| asked.remove("session"));
                ask["Entries"].take()
            };
            self.asked.try_iter().map(less).collect()
        }

        /// The entry each ask so far named to be answered after.
        pub(in crate::record::far) fn after(&self) -> Vec<Option<String>> {
            let after = |ask: Value| ask["after"].as_str().map(str::to_owned);
            self.asked().into_iter().map(after).collect()
        }
    }

    /// The node's first line of an answer it gives.
    pub(in crate::record::far) fn entering() -> String {
        json!({"Ok": {"Entering": {"machine": "kestrel"}}}).to_string()
    }

    /// A piece of the reader's output, as the node says one: in
    /// base64, three bytes as four letters and the last padded.
    pub(in crate::record::far) fn out(piece: &str) -> String {
        const LETTERS: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut said = String::new();
        for three in piece.as_bytes().chunks(3) {
            let held = three
                .iter()
                .fold(0_usize, |held, byte| held << 8 | usize::from(*byte));
            let held = held << (8 * (3 - three.len()));
            for at in 0..4 {
                let letter = LETTERS[held >> (18 - 6 * at) & 63];
                said.push(if at <= three.len() {
                    char::from(letter)
                } else {
                    '='
                });
            }
        }
        json!({ "Out": said }).to_string()
    }

    #[test]
    fn a_piece_is_read_from_base64_as_the_node_says_it_and_from_nothing_else() {
        let read = |said: &str| bytes(said);
        assert_eq!(read("").as_deref(), Some(&b""[..]), "an empty piece");
        assert_eq!(read("Zg==").as_deref(), Some(&b"f"[..]), "one byte");
        assert_eq!(read("Zm8=").as_deref(), Some(&b"fo"[..]), "two bytes");
        assert_eq!(
            read("Zm9vYmFy").as_deref(),
            Some(&b"foobar"[..]),
            "six bytes"
        );
        assert_eq!(read("/+8=").as_deref(), Some(&[0xff, 0xef][..]), "no text");
        assert_eq!(read("Zm9*"), None, "a letter of no base64");
        // The pieces the cases here say read back as they were said.
        let said = out("a line\nand a half");
        let said: Value = serde_json::from_str(&said).expect("a piece is JSON");
        let read = read(said["Out"].as_str().expect("a piece's letters"));
        assert_eq!(
            read.as_deref(),
            Some(&b"a line\nand a half"[..]),
            "there and back"
        );
    }

    /// An entry as the harness's reader says it, a line.
    pub(in crate::record::far) fn entry(entry: &Value) -> String {
        format!("{}\n", json!({"type": "entry", "entry": entry}))
    }

    pub(in crate::record::far) const ENDED: &str = "\"Ended\"";

    /// A wait on the node no case's machine runs out, however
    /// loaded.
    pub(in crate::record::far) const WAITS: (Duration, Duration) =
        (Duration::from_secs(20), Duration::from_secs(20));

    /// The talk of `s1` as `node` says it, one that follows
    /// nothing asked as often as a case reads.
    pub(in crate::record::far) fn read(node: &Node) -> io::Result<(Afar, Stretch)> {
        Afar::within(&node.socket(), "s1", WAITS, Duration::ZERO)
    }

    /// The ids of `entries`, in their order.
    pub(in crate::record::far) fn ids(entries: &[Entry]) -> String {
        let ids: Vec<&str> = entries.iter().map(|entry| &*entry.id).collect();
        ids.join(" ")
    }

    /// What a stand-in node is given as a line to say nothing for
    /// [`PAUSED`] where it stands.
    pub(in crate::record::far) const PAUSE: &str = "pause";
    const PAUSED: Duration = Duration::from_millis(300);

    /// What it is given as a line to say a byte that ends no line
    /// every [`DRIPPED`], until its asker hangs up or half a minute
    /// has gone: a case that holds a wait to have run out is then
    /// held by no clock but the wait's own, however late a loaded
    /// machine lets its reader begin, and a reader that took each
    /// byte for the node still answering would wait the drip out.
    const DRIP: &str = "drip";
    const DRIPPED: Duration = Duration::from_millis(30);

    /// Says a space every [`DRIPPED`] to `asker`, a thousand times
    /// over or until it hears no more.
    fn drips(asker: &mut UnixStream) {
        for _ in 0..1000 {
            if asker.write_all(b" ").is_err() {
                return;
            }
            thread::sleep(DRIPPED);
        }
    }

    #[test]
    fn a_talk_the_node_says_is_read_from_pieces_that_break_a_line_anywhere() {
        let header = json!({"type": "header", "header": {"type": "session", "id": "s1"}});
        let (one, two) = (entry(&typed("e1", "One")), entry(&replied("e2", "Two")));
        let caught = json!({"type": "caught-up", "last": "e2"});
        // A line of the reader's goes over as many pieces as hold it.
        let (start, end) = one.split_at(30);
        let first = vec![
            entering(),
            out(&format!("{header}\n{start}")),
            out(&format!("{end}{two}{caught}\n")),
            ENDED.to_owned(),
        ];
        let unfollowed = vec![entering(), ENDED.to_owned()];
        let three = entry(&typed("e3", "Three"));
        let node = Node::of(
            "talk-afar-pieces",
            vec![first, unfollowed, answer(&[three])],
        );
        let (mut afar, newest) = read(&node).expect("the node says the talk");
        assert_eq!(ids(&newest.entries), "e1 e2", "each line, once it is whole");
        assert_eq!(newest.before, Before::Nothing, "a log said from its first");
        let nothing = Some(Some(Gained::Entries(Vec::new())));
        assert_eq!(afar.gained().ok(), nothing, "a node that follows nothing");
        let Ok(Some(Gained::Entries(gained))) = afar.gained() else {
            panic!("the node is asked what the talk gained");
        };
        assert_eq!(ids(&gained), "e3", "what it gained");
        // A node that named no first entry said the whole log, and
        // is asked for no less from then on.
        let asked = [
            json!({"lean": true, "last": NEWEST}),
            json!({"after": "e2", "follow": true}),
            json!({"after": "e2"}),
        ];
        assert_eq!(node.asked(), asked, "its newest, then after the last");
    }

    /// A made-up session's log as pi writes one, an entry of each
    /// kind a record holds, and what the harness's reader says of
    /// it asked for its newest, lean. The harness keeps the two
    /// side by side and holds the second to be what its reader
    /// says of the first, so a reader that changes what it says
    /// changes what is read here. Each side's cases held shapes
    /// typed from reading the other's source, and a failed call's
    /// two texts ran together on a far page with every case green.
    const LOG: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../harness/tests/lib/internal/logs/contract/session.jsonl"
    ));
    const LEAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../harness/tests/lib/internal/logs/contract/lean.jsonl"
    ));

    /// The newest stretch a talk says first, read as `begin` starts
    /// it.
    fn newest(begin: impl FnOnce(Box<dyn Fn(Said) + Send>) -> Talk) -> Stretch {
        let (tell, said) = mpsc::channel();
        // A case that has ended hears nothing more.
        let _talk = begin(Box::new(move |said| drop(tell.send(said))));
        match said.recv_timeout(WAITS.0) {
            Ok(Said::Newest(newest)) => newest,
            other => panic!("a talk says its newest first, and this said {other:?}"),
        }
    }

    /// What a page draws of a talk's newest `stretch`, a line
    /// each, and under it what a page draws none of and a
    /// session's own screen does: each thought and each picture's
    /// place, by its entry.
    fn drawn(stretch: Stretch) -> Vec<String> {
        let undrawn = |part: &&Part| matches!(part, Part::Thought(_) | Part::Pictured { .. });
        let mut kept = Vec::new();
        for entry in &stretch.entries {
            let parts = entry.parts.iter().filter(undrawn);
            kept.extend(parts.map(|part| format!("{}: {part:?}", entry.id)));
        }
        let mut page = Page::default();
        page.says(Said::Newest(stretch));
        said(&page).into_iter().chain(kept).collect()
    }

    #[test]
    fn a_log_read_here_and_what_the_harness_s_reader_says_of_it_are_one_page() {
        let folder = Folder::of("talk-kept-log");
        let log = folder.0.join("--src--/2026-12-09T12-00-00-000Z_s1.jsonl");
        fs::create_dir_all(log.parent().expect("a log is in a folder")).expect("its folder");
        fs::write(&log, LOG).expect("the log is written");
        let said = vec![entering(), out(LEAN), ENDED.to_owned()];
        let node = Node::of("talk-kept-log-node", vec![said]);
        let (sessions, socket) = (folder.0.clone(), node.socket());
        let here = newest(|heard| Talk::here(sessions, "s1".to_owned(), heard));
        let afar = newest(|heard| Talk::afar(socket, "s1".to_owned(), heard));
        assert_eq!(afar.before, here.before, "what is before each");
        // An entry the harness's reader says it left whole is the
        // entry the log holds, part for part: opening it in place
        // asks for nothing. Each of the rest holds less than the
        // log does, so none is said short that gains nothing.
        let mut whole = 0;
        for entry in &afar.entries {
            let held = here.entries.iter().find(|held| held.id == entry.id);
            let held = held.expect("an entry read afar is one read here");
            if entry.came == Came::Whole {
                assert_eq!(entry, held, "one said whole, and the log's own");
                whole += 1;
            } else {
                assert_ne!(entry.parts, held.parts, "one said short: {}", entry.id);
            }
        }
        // How many of each is the harness's to move: a reader that
        // keeps more says more entries whole, and this holds only
        // that the kept log has both to judge.
        let short = afar.entries.len() - whole;
        assert!(whole > 0 && short > 0, "{whole} whole, {short} short");
        // A lean entry keeps less than the log does of what no
        // page draws: what a call that passed printed, a summary's
        // words, an argument that is no text. What is drawn is one.
        let (afar, here) = (drawn(afar), drawn(here));
        assert!(here.len() > 20, "the log's talk is drawn: {here:?}");
        for (far, near) in afar.iter().zip(&here) {
            assert_eq!(far, near, "a line read afar, and the line read here");
        }
        assert_eq!(afar.len(), here.len(), "as many lines");
    }

    #[test]
    fn what_a_session_writes_is_said_of_a_far_talk_after_the_entry_that_came_with_it() {
        let line = |said: Value| format!("{said}\n");
        let at = "2026-12-18T19:02:37Z";
        let so_far = line(json!({"type": "writing", "at": at, "text": "It pas"}));
        let gone = line(json!({"type": "writing", "at": at, "gone": true}));
        let one = entry(&typed("e1", "Run the gate"));
        let two = entry(&replied("e2", "It passed."));
        let followed = vec![
            entering(),
            out(&so_far),
            out(&format!("{gone}{two}")),
            PAUSE.to_owned(),
        ];
        let node = Node::of("talk-afar-writing", vec![answer(&[one]), followed]);
        let (tell, said) = mpsc::channel();
        // A case that has ended hears nothing more.
        let heard = move |said| drop(tell.send(said));
        let _talk = Talk::afar(node.socket(), "s1".to_owned(), heard);
        let mut told = Vec::new();
        while told.last() != Some(&Said::Writing(Writing::Gone)) {
            let next = said.recv_timeout(WAITS.0);
            told.push(next.expect("the talk says that it is written no more"));
        }
        told.retain(|said| matches!(said, Said::Writing(_) | Said::Gained(_)));
        // However the node's lines came, its entry is said before
        // that the message is written no more, and what was said
        // written before it is the message so far.
        let entry = told.iter().position(|said| matches!(said, Said::Gained(_)));
        assert_eq!(
            entry,
            Some(told.len() - 2),
            "its entry, then gone: {told:?}"
        );
        let so_far = Said::Writing(Writing::SoFar("It pas".to_owned()));
        for before in &told[..told.len() - 2] {
            assert_eq!(before, &so_far, "what it writes: {told:?}");
        }
    }

    #[test]
    fn a_node_that_gives_no_answer_to_read_says_how_in_words() {
        let answers = vec![
            vec![entering()],
            vec!["{\"id\":1,\"ok\":true}".to_owned()],
            vec![],
            vec![entering(), json!({"Out": "no base64!"}).to_string()],
        ];
        let node = Node::of("talk-afar-unanswered", answers);
        let why = |socket: &Path| {
            let read = Afar::within(socket, "s1", WAITS, Duration::ZERO);
            let read = read.map(|(_, newest)| ids(&newest.entries));
            read.expect_err("no talk is read").to_string()
        };
        let stopped = "the node stopped before the end of the session's newest entries";
        assert_eq!(why(&node.socket()), stopped, "a node that went at once");
        let unanswered = why(&node.socket());
        let other = "\\\"ok\\\":true";
        assert!(unanswered.contains(other), "no answer to it: {unanswered}");
        let hung = why(&node.socket());
        assert!(
            hung.ends_with("hung up on an ask for a session's entries"),
            "{hung}"
        );
        let odd = "the node said a piece of the entries that is no base64";
        assert_eq!(why(&node.socket()), odd, "a piece that is none");
        let nowhere = node.folder.0.join("nowhere");
        let unasked = why(&nowhere);
        let at = format!("the node at {} couldn't be asked", nowhere.display());
        assert!(unasked.starts_with(&at), "no node there: {unasked}");
    }

    #[test]
    fn a_node_is_waited_on_longer_for_its_first_word_than_for_each_after_it() {
        // The whole of an answer in one write, so no wait but the
        // one for its first word runs while it comes.
        let whole = [
            entering(),
            out(&entry(&typed("e1", "One"))),
            ENDED.to_owned(),
        ]
        .join("\n");
        let slow_to_start = vec![PAUSE.to_owned(), whole];
        let quiet_after = vec![entering(), DRIP.to_owned()];
        let node = Node::of("talk-afar-waits", vec![slow_to_start, quiet_after]);
        // The first line is given a minute, which no loaded machine
        // takes to wake a thread, and each after it a third of the
        // pause, three drips long: the seconds the error names tell
        // the two apart.
        let read = || {
            let waits = (Duration::from_secs(60), PAUSED / 3);
            let read = Afar::within(&node.socket(), "s1", waits, Duration::ZERO);
            read.map(|(_, newest)| ids(&newest.entries))
        };
        // The node holds an ask for another machine's session before
        // it says a word, and what it says then is read.
        let waited = read().expect("its first word is waited on");
        assert_eq!(waited, "e1", "what it said once it began");
        // Once it has begun the shorter wait is the one that runs,
        // and runs out on a node that says bytes and no line.
        let stopped = read().expect_err("it went quiet").to_string();
        let nothing = format!(
            "the node at {} said nothing for 0 s",
            node.socket().display()
        );
        assert_eq!(stopped, nothing, "which wait ran out");
    }
}
