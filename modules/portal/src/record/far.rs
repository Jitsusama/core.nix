//! A session's page read from the realm's node: where the session's
//! log is on no disk of this machine, the node is asked for its
//! entries on its socket, and says them as the reader on the machine
//! that holds the log says them, each entry as the line of JSON pi's
//! log keeps it as (mycelium's PROTOCOL.md, Entries). The page is
//! given the same entries a log here would give it, so it reads the
//! same from either.
//!
//! How the node is asked, and what it says, is read by itself
//! (`wire`), and the page is given the entries that tells. Whoever
//! shows the page is handed it at each piece that changed
//! its lines, so a long record is read as it comes: a log of tens
//! of megabytes crosses a link in pieces over many seconds, and a
//! screen that waited for the last of them would stand empty.
//!
//! The record is asked for from its newest, and the talk before
//! that behind it (`newest`). A node from before the words that
//! ask so says the whole log from its first entry, which is read
//! as it comes, over a last line that says why its newest is
//! last.
//!
//! Once the whole record is read the node is asked to follow it,
//! and says each entry as the log gains it (`follows`). A node
//! that follows nothing is asked every other second, as it was.
//!
//! The reader says one log: the logs a session rolled over from are
//! not said, so a log that names one starts the page later than the
//! talk did, and the page says so first.

use std::io;
use std::path::Path;
use std::time::Duration;

use self::follows::Follows;
use self::newest::{Earlier, Wants};
use self::wire::{Asked, FIRST, QUIET, Told, Wire};
use super::Page;
use crate::wrote;

mod follows;
mod newest;
mod talk;
mod wire;

pub(super) use self::talk::Afar;

/// One session's record as the node says its entries: asked for
/// from its newest, and after the last entry read from then on.
pub struct Far {
    wire: Wire,
    page: Page,
    /// Whether the log said rolled over from one that isn't said.
    later: bool,
    /// The entries the page was given, in the order given, while
    /// they may be its newest alone: the page is made again from
    /// them once those before them are read.
    given: Option<Vec<String>>,
    earlier: Option<Earlier>,
    /// How many times running the node gave no block of the talk
    /// before the entries read.
    stumbles: usize,
    follows: Follows,
}

/// What is done with the page at each piece of an answer that
/// changed its lines, by whoever shows it. Its error ends the read.
pub type Shows<'shown> = dyn FnMut(&Page) -> io::Result<()> + 'shown;

impl Far {
    /// Asks the node at `socket` for the newest of the record of
    /// `session`, and hands `shows` the page those are. Where the
    /// node says the whole record, it is asked again after each
    /// answer it cut short until one ends, and `shows` is handed
    /// the page as it comes.
    ///
    /// # Errors
    ///
    /// The node refused, in its words; it couldn't be asked; it
    /// stopped answering before it said any more of the record; or
    /// `shows` failed, with its error.
    pub fn of(socket: &Path, session: &str, shows: &mut Shows<'_>) -> io::Result<Self> {
        Self::within(socket, session, (FIRST, QUIET), shows)
    }

    /// As `of`, waiting on the node for as long as `waits` says.
    fn within(
        socket: &Path,
        session: &str,
        waits: (Duration, Duration),
        shows: &mut Shows<'_>,
    ) -> io::Result<Self> {
        let wire = Wire {
            socket: socket.to_owned(),
            session: session.to_owned(),
            last: None,
            waits,
            lean: false,
        };
        let mut far = Self {
            wire,
            page: Page::default(),
            later: false,
            given: Some(Vec::new()),
            earlier: None,
            stumbles: 0,
            follows: Follows::default(),
        };
        let mut from = None;
        let (mut asked, _) = far.asks(Wants::Newest, shows)?;
        if far.wire.lean {
            return Ok(far);
        }
        // A reader from before the words that ask for less ends on
        // them having said nothing: it is asked as it always was.
        if asked.failed.is_some() && far.wire.last.is_none() {
            (asked, _) = far.asks(Wants::Gained, shows)?;
        }
        loop {
            if let Some(failed) = asked.failed {
                return Err(io::Error::other(failed));
            }
            if asked.whole {
                far.read();
                return Ok(far);
            }
            // An answer cut short that read on is asked on from
            // there; one that read nothing more would be again.
            if far.wire.last == from {
                let hung = "the node stopped before the end of the session's entries";
                return Err(io::Error::other(hung));
            }
            from.clone_from(&far.wire.last);
            (asked, _) = far.asks(Wants::Gained, shows)?;
        }
    }

    /// Asks the node for a block of the entries before those read,
    /// where any is, and for what the record gained since the last
    /// entry read, and says whether that changed the page's lines.
    /// Where the node follows the record, what it gained is heard
    /// and not asked for.
    ///
    /// # Errors
    ///
    /// As `of`. The page keeps what it read, and asking again asks
    /// after the last entry it read whole.
    pub fn more(&mut self) -> io::Result<bool> {
        // What the record gained is asked for whether or not the
        // block came: a node that fails on the talk before would
        // else stop the page following its session.
        let joined = self.back();
        let turned = self.stumbled(joined.is_err());
        if let Some(heard) = self.follows() {
            return Ok(joined? || turned || heard);
        }
        let (asked, changed) = self.asks(Wants::Gained, &mut |_| Ok(()))?;
        if let Some(failed) = asked.failed {
            return Err(io::Error::other(failed));
        }
        Ok(joined? || turned || changed)
    }

    pub fn page(&self) -> &Page {
        &self.page
    }

    /// Asks once for `wants`, and gives the page what the node
    /// tells until the answer ends or stops, handing `shows` the
    /// page at each piece that changed its lines. Says how the ask
    /// ended, and whether the page's lines changed.
    fn asks(&mut self, wants: Wants, shows: &mut Shows<'_>) -> io::Result<(Asked, bool)> {
        let mut answer = self.wire.asks(wants)?;
        // Whether the piece being told changed the page's lines,
        // and whether any piece did.
        let (mut changed, mut any) = (false, false);
        while let Some(told) = self.wire.hears(&mut answer)? {
            match told {
                Told::Caught { first, earlier } => {
                    if let (Wants::Newest, Some(first)) = (&answer.wants, first) {
                        self.begun(first, earlier);
                        changed |= earlier;
                    }
                }
                Told::Entry(entry) => changed |= self.takes(entry),
                Told::Piece if changed => {
                    (changed, any) = (false, true);
                    shows(&self.page)?;
                }
                Told::Piece => {}
            }
        }
        Ok((answer.asked, any))
    }

    /// Gives the page `entry`, the newest the record gained, and
    /// keeps it while it may be among the newest alone. Says
    /// whether the page's lines changed.
    fn takes(&mut self, entry: String) -> bool {
        let changed = self.gains(&entry);
        self.keeps(entry) || changed
    }

    /// Gives the page `entry`, the newest read, and says whether
    /// its lines changed.
    fn gains(&mut self, entry: &str) -> bool {
        let mut changed = false;
        if !self.later && wrote::rolled_from(entry).is_some() {
            self.later = true;
            self.page.starts_later();
            changed = true;
        }
        self.page.take(entry) || changed
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::io::BufRead;
    use std::os::unix::net::UnixListener;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;

    use serde_json::json;

    use std::io::{BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::path::PathBuf;

    use serde_json::Value;

    use super::newest::NEWEST;
    use super::wire::bytes;
    use super::*;
    use crate::record::MISSING;
    use crate::record::tests::said;
    use crate::wrote::{Folder, replied, rolled, typed};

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

    /// The record of `s1` as the node at `socket` says it, shown to
    /// no one as it comes, and asked for what it gains: a follow
    /// has cases of its own (`follows`).
    pub(in crate::record::far) fn read(socket: &Path) -> io::Result<Far> {
        Far::of(socket, "s1", &mut |_| Ok(())).map(Far::unfollowed)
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
    fn a_record_the_node_says_is_read_whole_and_then_what_it_gained() {
        let header = json!({"type": "header", "header": {"type": "session", "id": "s1"}});
        let (one, two) = (entry(&typed("e1", "One")), entry(&replied("e2", "Two")));
        let caught = json!({"type": "caught-up", "last": "e2"});
        // A line of the reader's goes over as many pieces as hold it.
        let (start, end) = one.split_at(30);
        let first = [
            entering(),
            out(&format!("{header}\n{start}")),
            out(&format!("{end}{two}{caught}\n")),
            ENDED.to_owned(),
        ];
        // A reader that doesn't hold the entry named says the log
        // from its start, and each entry is taken once.
        let three = entry(&typed("e3", "Three"));
        let second = [entering(), out(&format!("{one}{two}{three}")), ENDED.into()];
        let node = Node::of("record-far-whole", vec![first.to_vec(), second.to_vec()]);
        let mut far = read(&node.socket()).expect("the node says the record");
        assert_eq!(said(far.page()), ["Person e1: One", "Model e2: Two"]);
        let asked = node.asked.try_recv().expect("it was asked");
        let newest = json!({"session": "s1", "lean": true, "last": NEWEST});
        assert_eq!(asked, json!({ "Entries": newest }), "its newest first");
        assert_eq!(far.more().ok(), Some(true), "an entry gained");
        // A node that named no first entry said the whole log, and
        // is asked for no less from then on.
        assert_eq!(node.asked(), [json!({"after": "e2"})], "after the last");
        let held = ["Person e1: One", "Model e2: Two", "Person e3: Three"];
        assert_eq!(said(far.page()), held, "what it gained, after the rest");
    }

    #[test]
    fn an_answer_cut_short_is_asked_on_after_the_last_entry_read_whole() {
        let lines = [
            entry(&typed("e1", "One")),
            entry(&replied("e2", "Two")),
            entry(&typed("e3", "Three")),
        ];
        let half = |line: &str| line[..20].to_owned();
        let cut = json!({"Cut": {"after": "e1", "why": "32 MiB an answer: ask again"}});
        let answers = vec![
            // The node cut the reader at a bound of its own.
            vec![
                entering(),
                out(&(lines[0].clone() + &half(&lines[1]))),
                cut.to_string(),
            ],
            // The node went with no ending said.
            vec![entering(), out(&(lines[1].clone() + &half(&lines[2])))],
            vec![entering(), out(&lines[2]), ENDED.to_owned()],
        ];
        let node = Node::of("record-far-cut", answers);
        let far = read(&node.socket()).expect("the node says the record");
        let held = ["Person e1: One", "Model e2: Two", "Person e3: Three"];
        assert_eq!(said(far.page()), held, "half a line is no line");
        let (one, two) = (Some("e1".to_owned()), Some("e2".to_owned()));
        assert_eq!(node.after(), [None, one, two], "each asked on from there");
    }

    #[test]
    fn a_node_that_gives_none_of_a_record_says_why_in_its_own_words() {
        let refusal = "that session runs on kestrel: kestrel didn't answer within 30s";
        let failed = "this machine's reader of entries ended badly (1)";
        let answers = vec![
            vec![json!({ "Err": refusal }).to_string()],
            // A reader that fails having said nothing is asked once
            // more, as one from before the newest was asked for.
            vec![entering(), json!({ "Failed": failed }).to_string()],
            vec![entering(), json!({ "Failed": failed }).to_string()],
            vec![entering()],
            vec!["{\"id\":1,\"ok\":true}".to_owned()],
            vec![],
            vec![entering(), json!({"Out": "no base64!"}).to_string()],
        ];
        let node = Node::of("record-far-refused", answers);
        let why = |socket: &Path| {
            let read = read(socket).map(|far| said(far.page()));
            read.expect_err("no record is read").to_string()
        };
        assert_eq!(
            why(&node.socket()),
            refusal,
            "a refusal, as the node said it"
        );
        assert_eq!(why(&node.socket()), failed, "a reader that failed");
        let stopped = "the node stopped before the end of the session's entries";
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
        let node = Node::of("record-far-waits", vec![slow_to_start, quiet_after]);
        // The first line is given a minute, which no loaded machine
        // takes to wake a thread, and each after it a third of the
        // pause, three drips long: the seconds the error names tell
        // the two apart.
        let read = || {
            let waits = (Duration::from_secs(60), PAUSED / 3);
            let far = Far::within(&node.socket(), "s1", waits, &mut |_| Ok(()));
            far.map(|far| said(far.page()))
        };
        // The node holds an ask for another machine's session before
        // it says a word, and what it says then is read.
        let waited = read().expect("its first word is waited on");
        assert_eq!(waited, ["Person e1: One"]);
        // Once it has begun the shorter wait is the one that runs,
        // and runs out on a node that says bytes and no line.
        let stopped = read().expect_err("it went quiet").to_string();
        let nothing = format!(
            "the node at {} said nothing for 0 s",
            node.socket().display()
        );
        assert_eq!(stopped, nothing);
    }

    #[test]
    fn a_record_is_shown_at_each_piece_of_it_and_no_further_once_that_fails() {
        let (one, two) = (entry(&typed("e1", "One")), entry(&replied("e2", "Two")));
        // A piece that ends no line changes no line, and shows none.
        let (start, end) = two.split_at(30);
        // Nor does one that tells of no entry.
        let caught = json!({"type": "caught-up", "last": "e2"});
        let answer = vec![
            entering(),
            out(&one),
            out(start),
            out(end),
            out(&format!("{caught}\n")),
            ENDED.to_owned(),
        ];
        let node = Node::of("record-far-shown", vec![answer.clone(), answer]);
        let mut shown = Vec::new();
        let far = Far::of(&node.socket(), "s1", &mut |page| {
            shown.push(said(page).len());
            Ok(())
        });
        assert!(far.is_ok(), "the node says the record");
        assert_eq!(shown, [1, 2], "the page, each time it gained a line");
        // A terminal that takes no more ends the read where it is.
        let mut asked = 0;
        let gone = Far::of(&node.socket(), "s1", &mut |_| {
            asked += 1;
            Err(io::ErrorKind::BrokenPipe.into())
        });
        let why = gone.err().map(|why| why.kind());
        assert_eq!((why, asked), (Some(io::ErrorKind::BrokenPipe), 1));
    }

    #[test]
    fn a_log_that_rolled_over_starts_its_page_later_since_one_log_is_said() {
        let lines = [
            entry(&typed("e3", "Three")),
            entry(&rolled("r1", "/logs/2026-12-09T10-00-00-000Z_s0.jsonl")),
            entry(&replied("e4", "Four")),
        ];
        let answer = vec![entering(), out(&lines.concat()), ENDED.to_owned()];
        let node = Node::of("record-far-rolled", vec![answer]);
        let far = read(&node.socket()).expect("the node says the record");
        let missing = format!("Missing : {MISSING}");
        let held = [&missing, "Person e3: Three", "Model e4: Four"];
        assert_eq!(said(far.page()), held);
    }
}
