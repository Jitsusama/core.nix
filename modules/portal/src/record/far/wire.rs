//! The asks a far record is read by, and what the node says to
//! each: who reads a record this way is told its entries, and
//! never the node's own lines.
//!
//! The ask is one line on a connection of its own, since a
//! connection that opens with the daemon interface's hello is
//! answered that interface alone. The node answers that it is
//! reading, or refuses in a sentence of its own, and then says the
//! reader's bytes a piece a line until it says how that ended. An
//! answer the node cut at a bound of its own, or one that stops with
//! no ending said, is asked on after the last entry read whole: what
//! came after the last line break is no line then, and is dropped.
//!
//! A reader has no word for one entry by its id, and has one for
//! the entries written before an entry. So each entry heard is
//! kept by the one written before it, whatever it holds and
//! whichever branch it is of, and one of them is asked for again
//! as the one written before the next (`one`).
//!
//! A node's refusal is the error, in the node's words and nothing
//! added, so who shows it says what the node said. A session on
//! another machine is asked of that machine by the node, over a link
//! it dialled, and a node that can't send the ask says why itself:
//! it waits half a minute on the link first, so its first word is
//! waited on here for longer than that.
//!
//! Each wait is for a whole line of the node's, counted from a
//! clock read when the wait begins (node/waited.rs, by which every
//! ask of the node waits). The socket's own wait starts
//! again at each read, and a read ends early at any signal the
//! program handles, as it does at each byte that ends no line: left
//! to the socket, a node that hangs would be waited on for as long
//! as a terminal went on being resized, or a byte came now and
//! then.

use std::collections::{HashMap, VecDeque};
use std::io::{self, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
use terminal_kit::layout::cut;

use super::newest::Wants;
use crate::node::waited::line;
use crate::record::talk::Writing;

/// How long the node may say no whole line in the middle of an
/// answer before it's taken to have stopped: it says a reader's
/// bytes as they come and ends an answer itself at five minutes,
/// so half a minute with no line is a node or a link that hangs,
/// on a loaded machine too.
pub(super) const QUIET: Duration = Duration::from_secs(30);

/// How long the node may take to say the first line of an answer.
/// An ask for a session on another machine it holds for thirty
/// seconds while the link takes it, and refuses in words of its own
/// where the link doesn't (mycelium's PROTOCOL.md, Entries). A wait
/// no longer than the node's would end beside it, and say that the
/// node said nothing in place of what the node was about to say.
pub(super) const FIRST: Duration = Duration::from_secs(40);

/// The most squares of an answer that is none which the error says.
const SAID: usize = 120;

/// The longest line of the node's own that is read: a piece is at
/// most 65536 of the reader's bytes, some 88,000 letters as it's
/// said, so a line past a mebibyte is none a node says.
pub(super) const LINE: usize = 1024 * 1024;

/// The most of the reader's bytes held with no line break in them:
/// the node itself holds a reader's line to 65 MiB and fails the
/// ask past it, so more than that is none a node passes on.
pub(super) const HELD: usize = 66 * 1024 * 1024;

/// Whom a far record is asked of, and how far it is read.
pub(super) struct Wire {
    pub(super) socket: PathBuf,
    pub(super) session: String,
    /// The last entry read whole, which the next ask names.
    pub(super) last: Option<String>,
    /// How long the node is waited on for an answer's first word,
    /// and for each word after it.
    pub(super) waits: (Duration, Duration),
    /// Whether the reader answers an ask for lean entries.
    pub(super) lean: bool,
    /// The entry written after each one heard, by the id of each:
    /// kept as long as the talk is, some ninety bytes an entry,
    /// which is under four megabytes for a log of 45,708 lines
    /// (that many pairs of eight-letter ids, counted 2026-12-16).
    pub(super) next: HashMap<String, String>,
}

/// How one ask ended.
#[derive(Default)]
pub(super) struct Asked {
    /// Whether the node said the reader ended, having said all.
    pub(super) whole: bool,
    /// Why the reader gave no more, where the node said it failed.
    pub(super) failed: Option<String>,
    /// The earliest entry said, where the answer names it, and
    /// whether the log holds any before it.
    pub(super) first: Option<String>,
    pub(super) earlier: bool,
    /// The last entry said whole, which an answer that was cut is
    /// asked on after.
    pub(super) last: Option<String>,
    /// What the reader last said its session writes now, or that
    /// it writes that no more, where it said either.
    pub(super) writing: Option<Writing>,
}

/// An ask the node is answering.
pub(super) struct Answer {
    /// What was asked for, by which what it says is read.
    pub(super) wants: Wants,
    node: BufReader<UnixStream>,
    /// What the reader printed after its last line break.
    held: Vec<u8>,
    /// The entries its last piece told that are still to be given.
    told: VecDeque<String>,
    /// Whether the node said how it ended, or hung up.
    over: bool,
    pub(super) asked: Asked,
}

impl Wire {
    /// The record of `session` as the node at `socket` says it,
    /// none of it read yet, waited on for as long as `waits` says.
    pub(super) fn to(socket: &Path, session: &str, waits: (Duration, Duration)) -> Self {
        Self {
            socket: socket.to_owned(),
            session: session.to_owned(),
            last: None,
            waits,
            lean: false,
            next: HashMap::new(),
        }
    }

    /// Asks the node once for `wants`, and gives its answer once
    /// the node has said that it is reading.
    ///
    /// # Errors
    ///
    /// The node refused, in its words, couldn't be asked, or said
    /// no first word that is one.
    pub(super) fn asks(&self, wants: Wants) -> io::Result<Answer> {
        let at = self.socket.display();
        let unasked = |why: io::Error| {
            let unasked = format!("the node at {at} couldn't be asked: {why}");
            io::Error::new(why.kind(), unasked)
        };
        let first = self.waits.0;
        let mut node = UnixStream::connect(&self.socket).map_err(unasked)?;
        writeln!(node, "{}", self.ask(&wants)).map_err(unasked)?;
        let mut node = BufReader::new(node);
        let Some(opened) = line(&mut node, first, LINE).map_err(self.stopped(first))? else {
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
        let (held, told, asked) = (Vec::new(), VecDeque::new(), Asked::default());
        Ok(Answer {
            wants,
            node,
            held,
            told,
            over: false,
            asked,
        })
    }

    /// The next entry `answer` tells the record gained, as the
    /// line of JSON pi's log keeps it as: none once it ended or
    /// stopped, which `asked` of it then says.
    ///
    /// # Errors
    ///
    /// The node stopped answering, or said what no reader does.
    pub(super) fn hears(&mut self, answer: &mut Answer) -> io::Result<Option<String>> {
        let quiet = self.waits.1;
        loop {
            if let Some(told) = answer.told.pop_front() {
                return Ok(Some(told));
            }
            if answer.held.len() > HELD {
                let endless = "the node said more than a line of a session's log holds \
                    with no line break";
                return Err(io::Error::other(endless));
            }
            if answer.over {
                return Ok(None);
            }
            let said = line(&mut answer.node, quiet, LINE).map_err(self.stopped(quiet))?;
            let Some(said) = said else {
                answer.over = true;
                continue;
            };
            let entered: Value = serde_json::from_str(&said).unwrap_or_default();
            if let Some(piece) = entered["Out"].as_str() {
                let Some(piece) = bytes(piece) else {
                    let odd = "the node said a piece of the entries that is no base64";
                    return Err(io::Error::other(odd));
                };
                answer.held.extend(piece);
                answer.told = self.takes(&mut answer.held, &answer.wants, &mut answer.asked);
            } else if entered == "Ended" {
                (answer.asked.whole, answer.over) = (true, true);
            } else if let Some(after) = entered["Cut"]["after"].as_str() {
                // The talk before is cut at an entry older than
                // every one read: what the record gains is still
                // asked for after its newest.
                if answer.wants.carries() {
                    self.last = Some(after.to_owned());
                }
                answer.over = true;
            } else if let Some(failed) = entered["Failed"].as_str() {
                (answer.asked.failed, answer.over) = (Some(failed.to_owned()), true);
            }
            // What a later node says that isn't known here is passed
            // over, as a line of the reader's that is no entry is.
        }
    }

    /// Takes each whole line of the reader's that `held` holds, and
    /// leaves what follows the last line break to be added to. The
    /// entries they tell are given in their order, and only those
    /// the record gained are read on after. Where the reader says
    /// it is caught up to is kept in `asked`.
    pub(super) fn takes(
        &mut self,
        held: &mut Vec<u8>,
        wants: &Wants,
        asked: &mut Asked,
    ) -> VecDeque<String> {
        let mut told = VecDeque::new();
        let Some(end) = held.iter().rposition(|byte| *byte == b'\n') else {
            return told;
        };
        let whole: Vec<u8> = held.drain(..=end).collect();
        for line in whole.split(|byte| *byte == b'\n') {
            let Ok(said) = serde_json::from_slice::<Value>(line) else {
                continue;
            };
            // Where it is caught up to it says where what it said
            // begins, once it knows the words that ask for less.
            if said["type"] == "caught-up" {
                asked.first = said["first"].as_str().map(str::to_owned);
                asked.earlier = said["earlier"] == true;
            }
            // What its session writes now is no entry either, and
            // the last of it said is all that stands.
            if let Some(writing) = Writing::said(&said) {
                asked.writing = Some(writing);
            }
            // That and the log's first line are no entry.
            let entry = &said["entry"];
            let Some(id) = entry["id"].as_str() else {
                continue;
            };
            // Each is kept by the one written before it: the
            // last this answer said, or the one it was asked on
            // after. One said again was kept as it first came.
            let before = match wants {
                Wants::One(_) => None,
                Wants::Rest(after) => asked.last.as_ref().or(after.as_ref()),
                Wants::Newest | Wants::Gained => self.last.as_ref(),
            };
            if let Some(before) = before {
                self.next.insert(before.clone(), id.to_owned());
            }
            if wants.carries() {
                self.last = Some(id.to_owned());
            }
            asked.last = Some(id.to_owned());
            told.push_back(entry.to_string());
        }
        told
    }

    /// What a wait of `waited` on the node that failed with `why`
    /// is said as.
    fn stopped(&self, waited: Duration) -> impl Fn(io::Error) -> io::Error {
        let at = self.socket.display().to_string();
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
    }
}

/// The bytes `said` is the base64 of, in the alphabet the node says
/// a piece in, padded or not. None where it is no base64. Written
/// here since it's a dozen lines, and a crate for it would be one
/// more of another's to vouch for.
pub(super) fn bytes(said: &str) -> Option<Vec<u8>> {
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
