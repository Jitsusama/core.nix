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
//! The person's own login is answered, as for a recall: of a
//! session the record shows on no other machine by this machine's
//! reader, and of one it shows on another by that machine's, asked
//! over the link that reaches it, whichever of the two dialled it
//! ([`crate::link::starts::Asks::entries`]); what that machine
//! says is sent on as it comes, under the turn and the time an
//! answer read here has. The end of
//! a link is answered for the machine at the link's other end
//! where the node reads that machine as its maker, and only of
//! this machine's own sessions ([`Shared::entries_for`]): a link's
//! end asks so for each ask its frame brings it. A few are
//! answered at once
//! for each of the two and the next is refused, never held to
//! wait ([`HERE_AT_ONCE`], [`AFAR_AT_ONCE`]).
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
//!
//! An ask may follow ([`Entries::follow`]): the reader is handed
//! the word and is what stays, and the node answers it under the
//! bounds any ask has, so a follow is one answer among many that
//! its asker asks again. While the node has sent such an asker
//! nothing for [`QUIET_EVERY`] it says so ([`Entered::Quiet`]),
//! since a session that writes nothing and an answer that died
//! look the same otherwise. A follow that reaches its time having
//! been sent no entry is cut, never failed, since its session
//! wrote none ([`cut`]). Follows take turns of their own
//! ([`FOLLOWS_HERE_AT_ONCE`], [`FOLLOWS_AFAR_AT_ONCE`]), since
//! each holds one for as long as an ask is answered.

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
use crate::wire::{Entered, Entries, EntriesFor, Reply, Request, Response};

/// How many asks for entries this node answers at once.
pub const HERE_AT_ONCE: usize = 4;

/// What an ask past [`HERE_AT_ONCE`] is refused with, at once.
fn here_busy() -> String {
    format!(
        "{HERE_AT_ONCE} asks for a session's entries are being answered here already, the \
         most at once: ask again once one has ended"
    )
}

/// How many asks for entries made over links this node answers at
/// once, of their own and apart from [`HERE_AT_ONCE`]: the machine
/// that made this one asks for the few sessions the person reads,
/// so more than these are no maker's doing, and each runs a reader
/// over a whole log.
pub const AFAR_AT_ONCE: usize = 4;

/// What an ask over a link past [`AFAR_AT_ONCE`] is refused with,
/// at once.
fn afar_busy() -> String {
    format!(
        "{AFAR_AT_ONCE} asks for a session's entries made over links are being answered \
         here already, the most at once: ask again once one has ended"
    )
}

/// How many asks that follow this node answers at once, of their
/// own and apart from [`HERE_AT_ONCE`]: a follow holds its turn
/// for as long as an ask is answered, so counted with the rest a
/// few pages left open would have every read refused.
pub const FOLLOWS_HERE_AT_ONCE: usize = 8;

/// What an ask that follows past [`FOLLOWS_HERE_AT_ONCE`] is
/// refused with, at once: its asker reads without the word, which
/// takes a turn of the others.
fn follows_here_busy() -> String {
    format!(
        "{FOLLOWS_HERE_AT_ONCE} asks to follow a session's entries are being answered here \
         already, the most at once: ask without following, and follow again once one has ended"
    )
}

/// How many asks that follow made over links this node answers at
/// once, apart from [`AFAR_AT_ONCE`] as [`FOLLOWS_HERE_AT_ONCE`] is
/// from [`HERE_AT_ONCE`].
pub const FOLLOWS_AFAR_AT_ONCE: usize = 8;

/// What an ask that follows made over a link past
/// [`FOLLOWS_AFAR_AT_ONCE`] is refused with, at once.
fn follows_afar_busy() -> String {
    format!(
        "{FOLLOWS_AFAR_AT_ONCE} asks to follow a session's entries made over links are being \
         answered here already, the most at once: ask without following, and follow again \
         once one has ended"
    )
}

/// How long the node sends an ask that follows nothing before it
/// says so ([`Entered::Quiet`]), and how long after that it says
/// so again. The node's tests wait none of it out, as with
/// [`LONGEST`].
pub const QUIET_EVERY: Duration = Duration::from_secs(15);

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

/// An answer to an ask for entries, begun.
struct Begun {
    /// The machine whose reader reads them.
    machine: String,
    /// Where what that reader says comes, a piece each, and then
    /// how it ended.
    said: mpsc::Receiver<Entered>,
    /// The turn an ask made of another machine holds here until its
    /// answer is let go; a reader here holds its own.
    turn: Option<tokio::sync::OwnedSemaphorePermit>,
}

/// Why `asked` is none a reader is handed: a name in it is no id,
/// or its page is out of shape ([`unpaged`]).
fn unasked(asked: &Entries) -> Result<(), String> {
    if !recall::plain(&asked.session) {
        return Err(format!(
            "a session is named by its id, of letters, digits, - and _, {} at most",
            recall::ID_LONGEST
        ));
    }
    for (entry, which) in [(&asked.after, "after"), (&asked.before, "before")] {
        if entry.as_ref().is_some_and(|id| !recall::plain(id)) {
            return Err(format!(
                "the entry to read {which} is named by its id, of letters, digits, - and _, \
                 {} at most",
                recall::ID_LONGEST
            ));
        }
    }
    unpaged(asked)
}

/// The most of a log's last entries one ask says it wants
/// ([`Entries::last`]): a page a portal shows at once, and few
/// enough that a reader which holds them all to count them holds
/// little.
pub const LAST_MOST: u32 = 2000;

/// Why the page `asked` says it wants is none: how many of the
/// last entries is no count from one to [`LAST_MOST`]; it names an
/// entry to read before and no count, which would ask for all a
/// log held before it; it names one and follows, where what is
/// written next comes after that entry and so is never in the page;
/// or it names one and an entry to read on after, where a page is
/// counted back from the one and so begins after none.
fn unpaged(asked: &Entries) -> Result<(), String> {
    if asked
        .last
        .is_some_and(|last| !(1..=LAST_MOST).contains(&last))
    {
        return Err(format!(
            "an ask for the last of a session's entries says how many, from 1 to {LAST_MOST}"
        ));
    }
    if asked.before.is_none() {
        return Ok(());
    }
    if asked.last.is_none() {
        return Err(
            "an ask for the entries before one says how many of the last it wants".to_owned(),
        );
    }
    if asked.follow {
        return Err(
            "an ask for the entries before one follows nothing: what is written next comes \
             after it"
                .to_owned(),
        );
    }
    if asked.after.is_some() {
        return Err(
            "an ask for the entries before one reads on after none: its page is counted \
             back from that one"
                .to_owned(),
        );
    }
    Ok(())
}

/// How the answer to `asked` that the node ended at `bound`, a
/// bound of its own said whole, ends: cut after `last`, the last
/// entry sent whole. Where none was, an ask that follows nothing
/// failed; one that follows is cut after the entry it named, or
/// naming none where it named none, since a session that wrote
/// nothing is no failure and its asker asks again by this word
/// alone. A line the node was sending then is cut short, which its
/// asker drops.
fn cut(last: Option<String>, asked: &Entries, bound: &str) -> Entered {
    let named = || asked.after.clone().filter(|_| asked.follow);
    match last.or_else(named) {
        Some(after) => Entered::Cut {
            after: Some(after),
            why: format!("{bound}: ask again after this entry"),
        },
        None if asked.follow => Entered::Cut {
            after: None,
            why: format!("{bound}: ask again"),
        },
        None => Entered::Failed(format!("{bound}, and the reader had said no entry whole")),
    }
}

/// The bound an ask's time is, said whole.
fn late() -> String {
    format!(
        "an ask for entries is answered for {} seconds at most",
        LONGEST.as_secs()
    )
}

/// Why an answer is left before its reader has ended.
enum Left {
    /// The ask's time is up ([`LONGEST`]).
    Late,
    /// Its asker let go.
    Gone,
}

impl Left {
    /// How the answer to `asked` ends for it, `last` the last entry
    /// sent whole: cut at its time, or with nothing where there is
    /// nobody to tell.
    fn ended(self, last: Option<String>, asked: &Entries) -> Option<Entered> {
        match self {
            Self::Late => Some(cut(last, asked, &late())),
            Self::Gone => None,
        }
    }
}

/// What paces one answer: when its time is up and, of an ask that
/// follows, when the node next says it has sent nothing.
struct Pace {
    /// Whether the ask follows, and so is said [`Entered::Quiet`].
    follows: bool,
    /// When the ask's time is up.
    by: Instant,
    /// When [`QUIET_EVERY`] has passed since the node last sent
    /// anything, or since the answer began.
    quiet: Instant,
}

impl Pace {
    /// The pace of an answer that begins now, to an ask that
    /// `follows` or doesn't.
    fn begun(follows: bool) -> Self {
        let now = Instant::now();
        Self {
            follows,
            by: now + LONGEST,
            quiet: now + QUIET_EVERY,
        }
    }

    /// Sends `entered` to `said`, and counts the quiet from then.
    async fn tell(&mut self, said: &mpsc::Sender<Entered>, entered: Entered) -> Result<(), Left> {
        tokio::select! {
            biased;
            () = tokio::time::sleep_until(self.by) => return Err(Left::Late),
            sent = said.send(entered) => sent.map_err(|_| Left::Gone)?,
        }
        self.quiet = Instant::now() + QUIET_EVERY;
        Ok(())
    }

    /// What `doing` answers, or why the answer was left first: its
    /// time came, which is looked at before anything, or `said`'s
    /// reader let go. While `doing` goes on, an ask that follows is
    /// told [`Entered::Quiet`] each time [`QUIET_EVERY`] has passed
    /// with nothing sent; `doing` is kept as it stands across each,
    /// so a line half read loses nothing.
    async fn wait<T>(
        &mut self,
        doing: impl Future<Output = T>,
        said: &mpsc::Sender<Entered>,
    ) -> Result<T, Left> {
        tokio::pin!(doing);
        loop {
            tokio::select! {
                biased;
                () = tokio::time::sleep_until(self.by) => return Err(Left::Late),
                () = said.closed() => return Err(Left::Gone),
                done = &mut doing => return Ok(done),
                () = tokio::time::sleep_until(self.quiet), if self.follows => {}
            }
            self.tell(said, Entered::Quiet).await?;
        }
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
/// `said`'s reader lets go, which answers nothing. An ask that
/// follows is told besides each time nothing was sent for a while
/// ([`Pace::wait`]).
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
    let mut pace = Pace::begun(asked.follow);
    let mut output = BufReader::with_capacity(PIECE, output);
    let (mut last, mut bytes) = (None, 0_usize);
    loop {
        let mut line = Vec::new();
        let longest = u64::try_from(LINE_LONGEST).unwrap_or(u64::MAX) + 1;
        let mut within = (&mut output).take(longest);
        let reading = within.read_until(b'\n', &mut line);
        let read = match pace.wait(reading, said).await {
            Ok(read) => read,
            Err(left) => return left.ended(last, asked),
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
            if let Err(left) = pace.tell(said, piece).await {
                return left.ended(last, asked);
            }
        }
        bytes = bytes.saturating_add(line.len());
        let Some(entry) = entry_of(&line) else {
            continue;
        };
        last = Some(entry);
        if bytes >= SAID_MOST {
            let most = format!("an ask for entries is answered {SAID_MOST} bytes at most");
            return Some(cut(last, asked, &most));
        }
    }
    let ended = match pace.wait(child.wait(), said).await {
        Ok(ended) => ended,
        Err(left) => return left.ended(last, asked),
    };
    Some(match ended {
        Ok(ended) if ended.success() => Entered::Ended,
        Ok(ended) => Entered::Failed(format!("{program} ended as {ended}")),
        Err(error) => Entered::Failed(format!("how {program} ended wasn't read: {error}")),
    })
}

impl<S: Store> Shared<S> {
    /// Begins saying the entries `asked` names to the person's own
    /// login alone, judged as a recall's asker is
    /// ([`Shared::persons_own_alone`]): what a reader says, a piece
    /// each, and then how it ended. A session the record shows on
    /// no other machine is read by this machine's reader; one it
    /// shows on another is asked of that machine over the link
    /// that reaches it, whose node judges this one's ask and runs
    /// its own reader. That ask holds one of this node's own turns
    /// ([`HERE_AT_ONCE`]) until its answer is let go, so the
    /// person's login has no more answered across links than here.
    /// An ask that follows takes its turn of the follows' own
    /// instead ([`FOLLOWS_HERE_AT_ONCE`]), here and across links.
    /// Letting what is answered go ends the reader, wherever it
    /// runs.
    ///
    /// # Errors
    ///
    /// From any other asker; where the ask names what is no id
    /// ([`unasked`]); in [`here_busy`]'s words while
    /// [`HERE_AT_ONCE`] are being answered, or in
    /// [`follows_here_busy`]'s of an ask that follows while
    /// [`FOLLOWS_HERE_AT_ONCE`] are; of a session here,
    /// where this node was given no reader; and of one on another
    /// machine, naming that machine and why its link wasn't asked
    /// or didn't answer that it was.
    async fn entries(&self, asked: Entries) -> Result<Begun, String> {
        self.persons_own_alone("read a session's entries").await?;
        unasked(&asked)?;
        let (turns, busy): (_, fn() -> String) = if asked.follow {
            (&self.follows_here, follows_here_busy)
        } else {
            (&self.entries_here, here_busy)
        };
        let Some(machine) = self.runs_elsewhere(&asked.session) else {
            let said = self.read_by(asked, turns, busy)?;
            return Ok(Begun {
                machine: self.machine.clone(),
                said,
                turn: None,
            });
        };
        let Ok(turn) = Arc::clone(turns).try_acquire_owned() else {
            return Err(busy());
        };
        let said = (self.asks.entries(&machine, asked).await)
            .map_err(|why| format!("that session runs on {machine}: {why}"))?;
        Ok(Begun {
            machine,
            said,
            turn: Some(turn),
        })
    }

    /// Begins saying the entries `asked` holds, which the end of a
    /// link says the machine it names asked, over a link its key
    /// proved and as the machine kept as having made this one where
    /// it says each: what this machine's reader says, as the
    /// person's own ask here is answered ([`Self::entries`]). It
    /// asks no machine on.
    ///
    /// What a session wrote is the person's, so it is answered only
    /// the machine this node reads as its maker, judged as a recall
    /// asked over a link is ([`Shared::makers_alone`]), and the log
    /// says once while the node runs that that machine was
    /// answered. These asks take turns of their own
    /// ([`AFAR_AT_ONCE`], and [`FOLLOWS_AFAR_AT_ONCE`] of those
    /// that follow), so whatever says a link's words takes
    /// none from the person's own login here.
    ///
    /// # Errors
    ///
    /// [`recall::ONLY_ITS_MAKER`] from any other asker; what
    /// [`Shared::makers_alone`] refuses its maker's asker with,
    /// where its process isn't known to be the one that connected;
    /// where the ask names what is no id ([`unasked`]) or a session
    /// the record shows on another machine; where this node was
    /// given no reader; or in [`afar_busy`]'s words while
    /// [`AFAR_AT_ONCE`] are being answered, or in
    /// [`follows_afar_busy`]'s of an ask that follows while
    /// [`FOLLOWS_AFAR_AT_ONCE`] are.
    async fn entries_for(&self, asked: EntriesFor) -> Result<mpsc::Receiver<Entered>, String> {
        let EntriesFor {
            from,
            asked,
            proven,
            made,
        } = asked;
        self.makers_alone("entries", (&from, proven && made))
            .await?;
        unasked(&asked)?;
        if let Some(machine) = self.runs_elsewhere(&asked.session) {
            return Err(format!(
                "that session runs on {machine}: a node asked over a link says the entries \
                 of its own machine's sessions alone"
            ));
        }
        let heard = if asked.follow {
            self.read_by(asked, &self.follows_afar, follows_afar_busy)?
        } else {
            self.read_by(asked, &self.entries_afar, afar_busy)?
        };
        self.makers_answered("entries", &from);
        Ok(heard)
    }

    /// The machine the record shows the session `session` on, where
    /// that is another than this one.
    fn runs_elsewhere(&self, session: &str) -> Option<String> {
        (self.lock().state.each_session())
            .find(|one| one.id == session && one.machine != self.machine)
            .map(|one| one.machine.clone())
    }

    /// Runs this machine's reader for `asked` on a turn of `turns`,
    /// which it holds until the reader has ended, and answers what
    /// the reader says, a piece each, and then how it ended.
    ///
    /// # Errors
    ///
    /// Where this node was given no reader, or what `busy` says
    /// while no turn of `turns` is free.
    fn read_by(
        &self,
        asked: Entries,
        turns: &Arc<tokio::sync::Semaphore>,
        busy: fn() -> String,
    ) -> Result<mpsc::Receiver<Entered>, String> {
        if self.entries.is_empty() {
            return Err(
                "this machine's node was given no reader of entries (--entries-with)".to_owned(),
            );
        }
        let Ok(turn) = Arc::clone(turns).try_acquire_owned() else {
            return Err(busy());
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

/// Says the entries a client asks for, writing which machine's
/// reader reads them and then what that reader says as it comes,
/// each line written before the next is taken, so a client that
/// reads slowly slows the reader, a link's end taking no more
/// from another machine's than its window ahead of what this node
/// took. A client that hangs up, or says anything more, ends it;
/// one that has not taken the answer's end [`LAST_WITHIN`] past
/// [`LONGEST`] is hung up on, within a line where one was being
/// written, which frees its turn. The one deadline holds every
/// line of the answer, the first among them: until the change
/// after 11 December 2026 it held all but that one, so a client
/// whose connection held no more as it asked was never hung up on.
/// A refusal is one line of that answer, held to the same deadline:
/// until the change after that one it was written with none, so a
/// client refused whose connection held no more kept the node
/// writing to it for as long as it stayed.
pub(super) async fn hand_on<S: Store>(
    shared: &Shared<S>,
    asked: Entries,
    lines: Asking,
    writing: tokio::net::unix::OwnedWriteHalf,
) {
    say_on(shared.entries(asked).await, lines, writing).await;
}

/// An ask for a session's entries, as a connection puts it.
pub(super) enum Asked {
    /// A client's own ([`hand_on`]).
    Own(Entries),
    /// The end of a link's, for the machine at the link's other end
    /// ([`hand_on_for`]).
    Afar(EntriesFor),
}

impl Asked {
    /// The ask for entries `request` is, where it is one.
    pub(super) fn of(request: &Request) -> Option<Self> {
        match request {
            Request::Entries(asked) => Some(Self::Own(asked.clone())),
            Request::EntriesFor(asked) => Some(Self::Afar(asked.clone())),
            _ => None,
        }
    }

    /// Answers it on the connection it came by, to its end.
    pub(super) async fn hand_on<S: Store>(
        self,
        shared: &Shared<S>,
        lines: Asking,
        writing: tokio::net::unix::OwnedWriteHalf,
    ) {
        match self {
            Self::Own(asked) => hand_on(shared, asked, lines, writing).await,
            Self::Afar(asked) => hand_on_for(shared, asked, lines, writing).await,
        }
    }
}

/// Says the entries the end of a link asks for the machine at its
/// other end ([`Shared::entries_for`]), as [`hand_on`] says those a
/// client asks for: the same lines, the same deadline, and the
/// reader ended as that end hangs up or says more.
async fn hand_on_for<S: Store>(
    shared: &Shared<S>,
    asked: EntriesFor,
    lines: Asking,
    writing: tokio::net::unix::OwnedWriteHalf,
) {
    let begun = shared.entries_for(asked).await.map(|said| Begun {
        machine: shared.machine.clone(),
        said,
        turn: None,
    });
    say_on(begun, lines, writing).await;
}

/// What an asker says on its connection, a line at a time.
type Asking = tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>;

/// Writes the answer to an ask for entries that `begun` holds, as
/// [`hand_on`] says it is written: its refusal, or which machine's
/// reader reads them and then what that reader says. A turn the
/// answer holds is let go as this ends.
async fn say_on(
    begun: Result<Begun, String>,
    mut lines: Asking,
    mut writing: tokio::net::unix::OwnedWriteHalf,
) {
    let by = Instant::now() + LONGEST + LAST_WITHIN;
    let answering = async {
        let (machine, mut said, _turn) = match begun {
            Ok(begun) => (begun.machine, begun.said, begun.turn),
            Err(why) => {
                // A client that hung up hears nothing.
                let _ = write(&mut writing, &Reply::Err(why)).await;
                return;
            }
        };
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
