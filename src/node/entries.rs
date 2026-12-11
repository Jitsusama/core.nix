//! A session's entries: the lines of the log it writes, said as
//! data by the reader a machine's configuration names.
//!
//! The person's portal shows a session's history as a page. The
//! node reads no log. It hands the ask to the machine's reader, a
//! program of the harness's that the node's configuration names by
//! its words: the ask goes on its input as one JSON object on one
//! line, and each line it prints is sent on to the asker as it
//! comes, in pieces no longer than a run's
//! ([`crate::run::PIECE`]), each written before the next is taken,
//! so an asker that reads slowly slows the reader. One that takes
//! nothing is hung up on, with no last line, [`LAST_WITHIN`] past
//! the time an ask is answered for, so the turn it held is
//! another's whether or not it ever reads on.
//!
//! Only the person's own login is answered, as for a recall, and
//! only of a session the record shows on no other machine: no
//! link carries entries yet. A few are read at once and the next
//! is refused, never held to wait ([`HERE_AT_ONCE`]).
//!
//! The node holds one of the reader's lines at a time, whole, and
//! reads of it only the id of the entry it carries, so that where
//! it ends the reader at a bound of its own it can say which entry
//! to ask again after ([`Entered::Cut`]). It ends the reader, with
//! all the reader started in its process group, once the asker
//! hangs up, the reader has said a whole entry and [`SAID_MOST`]
//! bytes or more, or [`LONGEST`] has passed. The node asks no
//! reader again and keeps nothing of an ask or of what was said.
//! Its log says that a reader failed and how, and never a session
//! named or a line said.

use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::secret_asks::Group;
use super::{Shared, recall, write};
use crate::run::{BACKLOG, PIECE};
use crate::store::Store;
use crate::wire::{Entered, Entries, Reply, Response};

/// How many asks for entries this node answers at once.
pub const HERE_AT_ONCE: usize = 4;

/// What an ask past [`HERE_AT_ONCE`] is refused with, at once.
fn here_busy() -> String {
    format!(
        "{HERE_AT_ONCE} asks for a session's entries are being answered here already, the \
         most at once: ask again once one has ended"
    )
}

/// The bytes of a reader's lines past which the node ends it at the
/// next entry it has said whole.
#[cfg(not(test))]
pub const SAID_MOST: usize = 32 * 1024 * 1024;

/// A quarter of a mebibyte in the node's tests, which say more.
#[cfg(test)]
pub const SAID_MOST: usize = 256 * 1024;

/// How long one ask is answered for: its reader is ended then.
/// The node's tests wait none of it out: each has it pass on a
/// clock it holds.
pub const LONGEST: Duration = Duration::from_secs(5 * 60);

/// How long past [`LONGEST`] an asker has to take what its answer
/// ends with before the node hangs up on it. Until the change
/// after 10 December 2026 nothing bounded it: an asker that stayed
/// and read nothing kept its turn for as long as it stayed, and
/// four such had every ask after them refused.
pub const LAST_WITHIN: Duration = Duration::from_secs(30);

/// The longest line of a reader's the node holds: the longest a
/// log's line is read as an entry by the harness's reader, and the
/// words the reader wraps it in.
pub const LINE_LONGEST: usize = 65 * 1024 * 1024;

/// What a reader's line holds that the node reads: the entry.
#[derive(Deserialize)]
struct Line {
    #[serde(default)]
    entry: Option<Entry>,
}

/// What an entry holds that the node reads: its id.
#[derive(Deserialize)]
struct Entry {
    #[serde(default)]
    id: Option<String>,
}

/// The id of the entry `line` carries, where it carries one by an
/// id that can name an entry ([`recall::plain`]).
fn entry_of(line: &[u8]) -> Option<String> {
    let line = serde_json::from_slice::<Line>(line).ok()?;
    line.entry?.id.filter(|id| recall::plain(id))
}

/// Why `asked` is none a reader is handed.
fn unasked(asked: &Entries) -> Result<(), String> {
    if !recall::plain(&asked.session) {
        return Err(format!(
            "a session is named by its id, of letters, digits, - and _, {} at most",
            recall::ID_LONGEST
        ));
    }
    match &asked.after {
        Some(after) if !recall::plain(after) => Err(format!(
            "the entry to read after is named by its id, of letters, digits, - and _, {} at most",
            recall::ID_LONGEST
        )),
        _ => Ok(()),
    }
}

/// How an ask the node ended at `bound`, a bound of its own said
/// whole, ends: cut after `last`, the last entry sent whole, or
/// failed where none was. A line it was sending then is cut short,
/// which its asker drops.
fn cut(last: Option<String>, bound: &str) -> Entered {
    match last {
        Some(after) => Entered::Cut {
            after,
            why: format!("{bound}: ask again after this entry"),
        },
        None => Entered::Failed(format!("{bound}, and the reader had said no entry whole")),
    }
}

/// Runs the reader, a program and its words, with `asked` on its
/// input, and sends each line it prints to `said` as it comes, a
/// piece at a time ([`follow`]). Answers how it ended, or nothing
/// once `said`'s reader has let go. The reader's input is held open
/// until then, since its closing is how a reader is told its asker
/// left; it is killed then, by its own id and with its process
/// group, however this ends, and waited for, so it leaves no
/// process behind that its group holds.
async fn tell(
    (program, rest): (&String, &[String]),
    asked: &Entries,
    said: &mpsc::Sender<Entered>,
) -> Option<Entered> {
    let spawned = tokio::process::Command::new(program)
        .args(rest)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true)
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(error) => return Some(Entered::Failed(format!("{program} didn't start: {error}"))),
    };
    let group = Group::of(&child);
    let ended = follow(program, &mut child, asked, said).await;
    let _ = child.start_kill();
    drop(group);
    let _ = child.wait().await;
    ended
}

/// Hands `child`, the reader `program` started, `asked` on its
/// input, a line, and sends each line it prints to `said`, a piece
/// at a time, until it ends, a bound of the node's is reached or
/// `said`'s reader lets go, which answers nothing.
async fn follow(
    program: &str,
    child: &mut tokio::process::Child,
    asked: &Entries,
    said: &mpsc::Sender<Entered>,
) -> Option<Entered> {
    let (Some(mut input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        return Some(Entered::Failed(format!("{program} was started unheard")));
    };
    let handed = serde_json::to_string(asked).unwrap_or_default();
    // A reader that ended before it took its ask is judged by what
    // it said and how it ended.
    let _ = input.write_all(format!("{handed}\n").as_bytes()).await;
    let by = Instant::now() + LONGEST;
    let late = format!(
        "an ask for entries is answered for {} seconds at most",
        LONGEST.as_secs()
    );
    let mut output = BufReader::with_capacity(PIECE, output);
    let (mut last, mut bytes) = (None, 0_usize);
    loop {
        let mut line = Vec::new();
        let longest = u64::try_from(LINE_LONGEST).unwrap_or(u64::MAX) + 1;
        let mut within = (&mut output).take(longest);
        let read = tokio::select! {
            read = within.read_until(b'\n', &mut line) => read,
            () = tokio::time::sleep_until(by) => return Some(cut(last, &late)),
            () = said.closed() => return None,
        };
        match read {
            Err(error) => {
                return Some(Entered::Failed(format!(
                    "what {program} said wasn't read: {error}"
                )));
            }
            Ok(0) => break,
            Ok(_) if line.len() > LINE_LONGEST => {
                return Some(Entered::Failed(format!(
                    "{program} said a line past {LINE_LONGEST} bytes"
                )));
            }
            // What it wrote last and ended no line with is none.
            Ok(_) if !line.ends_with(b"\n") => break,
            Ok(_) => {}
        }
        for piece in line.chunks(PIECE) {
            let piece = Entered::Out(STANDARD.encode(piece));
            tokio::select! {
                sent = said.send(piece) => sent.ok()?,
                () = tokio::time::sleep_until(by) => return Some(cut(last, &late)),
            }
        }
        bytes = bytes.saturating_add(line.len());
        let Some(entry) = entry_of(&line) else {
            continue;
        };
        last = Some(entry);
        if bytes >= SAID_MOST {
            let most = format!("an ask for entries is answered {SAID_MOST} bytes at most");
            return Some(cut(last, &most));
        }
    }
    let ended = tokio::select! {
        ended = child.wait() => ended,
        () = tokio::time::sleep_until(by) => return Some(cut(last, &late)),
        () = said.closed() => return None,
    };
    Some(match ended {
        Ok(ended) if ended.success() => Entered::Ended,
        Ok(ended) => Entered::Failed(format!("{program} ended as {ended}")),
        Err(error) => Entered::Failed(format!("how {program} ended wasn't read: {error}")),
    })
}

impl<S: Store> Shared<S> {
    /// Begins saying the entries `asked` names, of a session this
    /// machine may hold the log of, to the person's own login
    /// alone, judged as a recall's asker is
    /// ([`Shared::persons_own_alone`]): what its reader says, a
    /// piece each, and then how it ended. Letting what is answered
    /// go ends the reader.
    ///
    /// # Errors
    ///
    /// From any other asker; where the ask names what is no id
    /// ([`unasked`]) or a session the record shows on another
    /// machine; where this node was given no reader; or
    /// in [`here_busy`]'s words while [`HERE_AT_ONCE`] are being
    /// answered.
    async fn entries(&self, asked: Entries) -> Result<mpsc::Receiver<Entered>, String> {
        self.persons_own_alone("read a session's entries").await?;
        unasked(&asked)?;
        let elsewhere = (self.lock().state.each_session())
            .find(|one| one.id == asked.session && one.machine != self.machine)
            .map(|one| one.machine.clone());
        if let Some(machine) = elsewhere {
            return Err(format!(
                "that session runs on {machine}, and no link carries a session's entries yet"
            ));
        }
        if self.entries.is_empty() {
            return Err(
                "this machine's node was given no reader of entries (--entries-with)".to_owned(),
            );
        }
        let Ok(turn) = Arc::clone(&self.entries_here).try_acquire_owned() else {
            return Err(here_busy());
        };
        let (said, heard) = mpsc::channel(BACKLOG);
        let words = Arc::clone(&self.entries);
        tokio::spawn(async move {
            let _turn = turn;
            let Some((program, rest)) = words.split_first() else {
                return;
            };
            let Some(ended) = tell((program, rest), &asked, &said).await else {
                return;
            };
            if let Entered::Failed(why) = &ended {
                said!("a reader of entries failed: {why}");
            }
            // An asker that hung up meanwhile hears nothing.
            let _ = said.send(ended).await;
        });
        Ok(heard)
    }
}

/// Says the entries a client asks for, writing that they are read
/// here and then what the reader says as it goes, each line written
/// before the next is taken, so a client that reads slowly slows the
/// reader. A client that hangs up, or says anything more, ends it;
/// one that has not taken the answer's end [`LAST_WITHIN`] past
/// [`LONGEST`] is hung up on, within a line where one was being
/// written, which frees its turn. The one deadline holds every
/// line of the answer, the first among them: until the change
/// after 11 December 2026 it held all but that one, so a client
/// whose connection held no more as it asked was never hung up on.
pub(super) async fn hand_on<S: Store>(
    shared: &Shared<S>,
    asked: Entries,
    mut lines: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    mut writing: tokio::net::unix::OwnedWriteHalf,
) {
    let mut said = match shared.entries(asked).await {
        Ok(said) => said,
        Err(why) => {
            // A client that hung up hears nothing.
            let _ = write(&mut writing, &Reply::Err(why)).await;
            return;
        }
    };
    let by = Instant::now() + LONGEST + LAST_WITHIN;
    let machine = shared.machine.clone();
    let answering = async {
        if write(&mut writing, &Reply::Ok(Response::Entering { machine }))
            .await
            .is_err()
        {
            return;
        }
        loop {
            let entered = tokio::select! {
                entered = said.recv() => entered.unwrap_or_else(|| {
                    Entered::Failed("the reader's end went unsaid".to_owned())
                }),
                _ = lines.next_line() => return,
            };
            if write(&mut writing, &entered).await.is_err() || entered.ends() {
                return;
            }
        }
    };
    // One deadline over all of it, whichever line the asker left
    // untaken. Returning drops what the reader says, which ends it.
    let _ = tokio::time::timeout_at(by, answering).await;
}
