//! A session's page read from the realm's node: where the session's
//! log is on no disk of this machine, the node is asked for its
//! entries on its socket, and says them as the reader on the machine
//! that holds the log says them, each entry as the line of JSON pi's
//! log keeps it as (mycelium's PROTOCOL.md, Entries). The page is
//! given the same entries a log here would give it, so it reads the
//! same from either.
//!
//! The ask is one line on a connection of its own, since a
//! connection that opens with the daemon interface's hello is
//! answered that interface alone. The node answers that it is
//! reading, or refuses in a sentence of its own, and then says the
//! reader's bytes a piece a line until it says how that ended. An
//! answer the node cut at a bound of its own, or one that stops with
//! no ending said, is asked on after the last entry read whole: what
//! came after the last line break is no line then, and is dropped.
//! Whoever shows the page is handed it at each piece that changed
//! its lines, so a long record is read as it comes: a log of tens
//! of megabytes crosses a link in pieces over many seconds, and a
//! screen that waited for the last of them would stand empty.
//!
//! A node's refusal is the error, in the node's words and nothing
//! added, so who shows it says what the node said. A session on
//! another machine is asked of that machine by the node, over a link
//! it dialled, and a node that can't send the ask says why itself:
//! it waits half a minute on the link first, so its first word is
//! waited on here for longer than that.
//!
//! The record is asked for from its newest, and the talk before
//! that behind it (`newest`). A node from before the words that
//! ask so says the whole log from its first entry, which is read
//! as it comes, over a last line that says why its newest is
//! last.
//!
//! Each wait is for a whole line of the node's, counted from a
//! clock read when the wait begins (node/waited.rs, by which every
//! ask of the node waits). The socket's own wait starts
//! again at each read, and a read ends early at any signal the
//! program handles, as it does at each byte that ends no line: left
//! to the socket, a node that hangs would be waited on for as long
//! as the terminal went on being resized, or a byte came now and
//! then.
//!
//! Once the whole record is read the node is asked to follow it,
//! and says each entry as the log gains it (`follows`). A node
//! that follows nothing is asked every other second, as it was.
//!
//! The reader says one log: the logs a session rolled over from are
//! not said, so a log that names one starts the page later than the
//! talk did, and the page says so first.

use std::io::{self, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
use terminal_kit::layout::cut;

use self::follows::Follows;
use self::newest::{Earlier, Wants};
use super::Page;
use crate::node::waited::line;
use crate::wrote;

mod follows;
mod newest;

/// How long the node may say no whole line in the middle of an
/// answer before it's taken to have stopped: it says a reader's
/// bytes as they come and ends an answer itself at five minutes,
/// so half a minute with no line is a node or a link that hangs,
/// on a loaded machine too.
const QUIET: Duration = Duration::from_secs(30);

/// How long the node may take to say the first line of an answer.
/// An ask for a session on another machine it holds for thirty
/// seconds while the link takes it, and refuses in words of its own
/// where the link doesn't (mycelium's PROTOCOL.md, Entries). A wait
/// no longer than the node's would end beside it, and say that the
/// node said nothing in place of what the node was about to say.
const FIRST: Duration = Duration::from_secs(40);

/// The most squares of an answer that is none which the error says.
const SAID: usize = 120;

/// The longest line of the node's own that is read: a piece is at
/// most 65536 of the reader's bytes, some 88,000 letters as it's
/// said, so a line past a mebibyte is none a node says.
const LINE: usize = 1024 * 1024;

/// The most of the reader's bytes held with no line break in them:
/// the node itself holds a reader's line to 65 MiB and fails the
/// ask past it, so more than that is none a node passes on.
const HELD: usize = 66 * 1024 * 1024;

/// One session's record as the node says its entries: asked for
/// from its newest, and after the last entry read from then on.
pub struct Far {
    socket: PathBuf,
    session: String,
    /// The last entry read whole, which the next ask names.
    last: Option<String>,
    page: Page,
    /// Whether the log said rolled over from one that isn't said.
    later: bool,
    /// How long the node is waited on for an answer's first word,
    /// and for each word after it.
    waits: (Duration, Duration),
    /// Whether the reader answers an ask for lean entries.
    lean: bool,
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

/// How one ask ended.
#[derive(Default)]
struct Asked {
    /// Whether the node said the reader ended, having said all.
    whole: bool,
    /// Whether the page's lines changed.
    changed: bool,
    /// Why the reader gave no more, where the node said it failed.
    failed: Option<String>,
    /// The earliest entry said, where the answer names it, and
    /// whether the log holds any before it.
    first: Option<String>,
    earlier: bool,
    /// The entries said, where they are ones before the page's.
    block: Vec<String>,
}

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
        let mut far = Self {
            socket: socket.to_owned(),
            session: session.to_owned(),
            last: None,
            page: Page::default(),
            later: false,
            waits,
            lean: false,
            given: Some(Vec::new()),
            earlier: None,
            stumbles: 0,
            follows: Follows::default(),
        };
        let mut from = None;
        let mut asked = far.asks(&Wants::Newest, shows)?;
        if far.lean {
            return Ok(far);
        }
        // A reader from before the words that ask for less ends on
        // them having said nothing: it is asked as it always was.
        if asked.failed.is_some() && far.last.is_none() {
            asked = far.asks(&Wants::Gained, shows)?;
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
            if far.last == from {
                let hung = "the node stopped before the end of the session's entries";
                return Err(io::Error::other(hung));
            }
            from.clone_from(&far.last);
            asked = far.asks(&Wants::Gained, shows)?;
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
        let asked = self.asks(&Wants::Gained, &mut |_| Ok(()))?;
        if let Some(failed) = asked.failed {
            return Err(io::Error::other(failed));
        }
        Ok(joined? || turned || asked.changed)
    }

    pub fn page(&self) -> &Page {
        &self.page
    }

    /// Asks once for `wants`, and takes what the node says until
    /// the answer ends or stops, handing `shows` the page at each
    /// piece that changed its lines.
    fn asks(&mut self, wants: &Wants, shows: &mut Shows<'_>) -> io::Result<Asked> {
        let at = self.socket.display().to_string();
        let unasked = |why: io::Error| {
            let unasked = format!("the node at {at} couldn't be asked: {why}");
            io::Error::new(why.kind(), unasked)
        };
        let (first, quiet) = self.waits;
        let stopped = |waited: Duration| {
            let at = &at;
            move |why: io::Error| {
                let timed = matches!(
                    why.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                );
                let stopped = if timed {
                    format!("the node at {at} said nothing for {} s", waited.as_secs())
                } else {
                    format!("the node at {at} stopped answering: {why}")
                };
                io::Error::new(why.kind(), stopped)
            }
        };
        let mut node = UnixStream::connect(&self.socket).map_err(unasked)?;
        writeln!(node, "{}", self.ask(wants)).map_err(unasked)?;
        let mut node = BufReader::new(node);
        let Some(opened) = line(&mut node, first, LINE).map_err(stopped(first))? else {
            let hung = format!("the node at {at} hung up on an ask for a session's entries");
            return Err(io::Error::other(hung));
        };
        let answer: Value = serde_json::from_str(&opened).unwrap_or_default();
        if let Some(refused) = answer["Err"].as_str() {
            return Err(io::Error::other(refused.to_owned()));
        }
        if !answer["Ok"]["Entering"].is_object() {
            let unanswered = format!(
                "the node answered an ask for a session's entries with {:?}",
                cut(&opened, SAID)
            );
            return Err(io::Error::other(unanswered));
        }
        let (mut held, mut asked) = (Vec::new(), Asked::default());
        while let Some(said) = line(&mut node, quiet, LINE).map_err(stopped(quiet))? {
            let entered: Value = serde_json::from_str(&said).unwrap_or_default();
            if let Some(piece) = entered["Out"].as_str() {
                let Some(piece) = bytes(piece) else {
                    let odd = "the node said a piece of the entries that is no base64";
                    return Err(io::Error::other(odd));
                };
                held.extend(piece);
                if self.takes(&mut held, wants, &mut asked) {
                    asked.changed = true;
                    shows(&self.page)?;
                }
                if held.len() > HELD {
                    let endless = "the node said more than a line of a session's log holds \
                        with no line break";
                    return Err(io::Error::other(endless));
                }
            } else if entered == "Ended" {
                asked.whole = true;
                break;
            } else if let Some(after) = entered["Cut"]["after"].as_str() {
                // A block of the talk before is cut at an entry older
                // than every one read: what the record gains is still
                // asked for after its newest.
                if !matches!(wants, Wants::Before(_)) {
                    self.last = Some(after.to_owned());
                }
                break;
            } else if let Some(failed) = entered["Failed"].as_str() {
                asked.failed = Some(failed.to_owned());
                break;
            }
            // What a later node says that isn't known here is passed
            // over, as a line of the reader's that is no entry is.
        }
        Ok(asked)
    }

    /// Takes each whole line of the reader's that `held` holds, and
    /// leaves what follows the last line break to be added to. Says
    /// whether the page's lines changed, which entries before those
    /// it shows never do: they are kept in `asked` as they are.
    fn takes(&mut self, held: &mut Vec<u8>, wants: &Wants, asked: &mut Asked) -> bool {
        let Some(end) = held.iter().rposition(|byte| *byte == b'\n') else {
            return false;
        };
        let whole: Vec<u8> = held.drain(..=end).collect();
        let mut changed = false;
        for line in whole.split(|byte| *byte == b'\n') {
            let Ok(said) = serde_json::from_slice::<Value>(line) else {
                continue;
            };
            // Where it is caught up to it says where what it said
            // begins, once it knows the words that ask for less.
            if said["type"] == "caught-up" {
                asked.first = said["first"].as_str().map(str::to_owned);
                asked.earlier = said["earlier"] == true;
                if let (Wants::Newest, Some(first)) = (wants, &asked.first) {
                    self.begun(first.clone(), asked.earlier);
                    changed |= asked.earlier;
                }
            }
            // That and the log's first line are no entry.
            let entry = &said["entry"];
            if !entry["id"].is_string() {
                continue;
            }
            let entry = entry.to_string();
            if matches!(wants, Wants::Before(_)) {
                asked.block.push(entry);
                continue;
            }
            changed |= self.gains(&entry);
            changed |= self.keeps(entry);
        }
        changed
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
        changed |= self.page.take(entry);
        let read: Value = serde_json::from_str(entry).unwrap_or_default();
        if let Some(id) = read["id"].as_str() {
            self.last = Some(id.to_owned());
        }
        changed
    }
}

/// The bytes `said` is the base64 of, in the alphabet the node says
/// a piece in, padded or not. None where it is no base64. Written
/// here since it's a dozen lines, and a crate for it would be one
/// more of another's to vouch for.
fn bytes(said: &str) -> Option<Vec<u8>> {
    let said = said.trim_end_matches('=').as_bytes();
    let mut bytes = Vec::with_capacity(said.len() / 4 * 3 + 3);
    let (mut held, mut bits) = (0_u32, 0_u32);
    for letter in said {
        let six = match letter {
            b'A'..=b'Z' => letter - b'A',
            b'a'..=b'z' => letter - b'a' + 26,
            b'0'..=b'9' => letter - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        // Only the bits not yet given as a byte are kept, so the
        // shift never loses one that is.
        held = (held << 6 | u32::from(six)) & 0x3fff;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((held >> bits).to_le_bytes()[0]);
        }
    }
    Some(bytes)
}

#[cfg(test)]
pub(super) mod tests {
    use std::io::BufRead;
    use std::os::unix::net::UnixListener;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;

    use serde_json::json;

    use super::newest::NEWEST;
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
        fn after(&self) -> Vec<Option<String>> {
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
        let answer = vec![
            entering(),
            out(&one),
            out(start),
            out(end),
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
