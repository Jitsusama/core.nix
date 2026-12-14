//! A run's input: its asker's standard input, carried to the command.
//!
//! A run asked with input names its command in [`Fed`], beside how
//! many bytes follow, and no command of its own: a node or a link's
//! end from before the word reads past it and is left a run that
//! names no command, which every node refuses before anything runs
//! ([`NAMES_NO_COMMAND`]), so none starts a command with its input
//! dropped. The bytes follow the ask in pieces ([`Feed`]) of
//! [`super::PIECE`] at most, and then their end is said. The step
//! that runs the command takes each only once the one before went on
//! to it, so the command's own pipe is all that holds more than a
//! piece there. That end alone closes the command's standard input: a run
//! whose input came short, long or not at all is stopped, never left
//! to read an end its asker didn't say. Every step a run crosses
//! holds what it takes to the count its ask said ([`Counted`]) and to
//! [`INPUT_MOST`].
//!
//! Nothing here waits to write while it has something to read: a
//! command is fed while what it says is handed on, so one that
//! answers as it reads stalls nothing.

use std::collections::BTreeSet;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt as _;
use tokio::sync::mpsc;

use super::{Folder, PIECE, Shell};
use crate::placement::Work;
use crate::wire::{By, Ran, Run};

/// The most bytes of input one run is fed.
pub const INPUT_MOST: u64 = 16 * 1024 * 1024;

/// The most bytes a line that carries a piece is read to on a socket:
/// a whole piece in base64, and room for the few words around it. No
/// other line of a node's socket is read to a most.
pub const LINE_MOST: usize = PIECE.div_ceil(3) * 4 + 64;

/// What a node answers a run that names no command. A node from
/// before [`Fed`] answers it to a fed run, having read past the word.
pub const NAMES_NO_COMMAND: &str = "nothing to run: name a command";

/// The command of a run that is fed its asker's input, and how many
/// bytes of it follow the ask. A word of it this build doesn't know
/// would change what the run is, so it is refused, never read past.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fed {
    /// The command and its arguments, as a run's own are where it
    /// isn't fed.
    pub command: Vec<String>,
    /// How many bytes of input follow, before their end is said.
    pub bytes: u64,
}

/// A line that follows a fed run's ask: a piece of its input, or that
/// the input ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Feed {
    /// Bytes of the input, [`super::PIECE`] at most, in base64.
    Piece(String),
    /// The input ended: the command reads end of file.
    End,
}

/// What stopped a run whose input wasn't as its ask said ends with:
/// nothing made here feeds a run so, and no ask of its asker's mends
/// it.
const UNMENDED: &str = crate::acts::TELLS;

/// How much of a run's input one step has taken, held to the count
/// its ask said.
#[derive(Debug)]
pub struct Counted {
    said: u64,
    taken: u64,
}

impl Counted {
    /// The count of a run asked as `fed` says, with nothing taken yet.
    ///
    /// # Errors
    ///
    /// When it says more bytes follow than a run is fed.
    pub fn of(fed: &Fed) -> Result<Self, String> {
        if fed.bytes > INPUT_MOST {
            return Err(format!(
                "its input is {} bytes, and a run is fed {INPUT_MOST} at most, so nothing was \
                 started: {UNMENDED}",
                fed.bytes
            ));
        }
        Ok(Self {
            said: fed.bytes,
            taken: 0,
        })
    }

    /// How many bytes its ask said follow.
    #[must_use]
    pub fn said(&self) -> u64 {
        self.said
    }

    /// The bytes `feed` carries, or nothing where it says the input
    /// ended, as it may only once every byte its ask said has come.
    ///
    /// # Errors
    ///
    /// When a piece isn't base64, is empty or is longer than one
    /// carries, when the input runs past what its ask said, and when
    /// it is said to end short of that: why the run is stopped.
    pub fn takes(&mut self, feed: Feed) -> Result<Option<Vec<u8>>, String> {
        let (said, taken) = (self.said, self.taken);
        let piece = match feed {
            Feed::End if taken == said => return Ok(None),
            Feed::End => {
                return Err(format!(
                    "the run was stopped: its input was said to end at {taken} bytes, short \
                     of the {said} its ask said: {UNMENDED}"
                ));
            }
            Feed::Piece(piece) => piece,
        };
        let bytes = STANDARD.decode(piece).map_err(|_| {
            format!("the run was stopped: a piece of its input isn't base64: {UNMENDED}")
        })?;
        if bytes.is_empty() || bytes.len() > PIECE {
            return Err(format!(
                "the run was stopped: a piece of its input is {} bytes, and one carries \
                 from 1 to {PIECE}: {UNMENDED}",
                bytes.len()
            ));
        }
        self.taken += bytes.len() as u64;
        if self.taken > said {
            return Err(format!(
                "the run was stopped: its input ran past the {said} bytes its ask said: \
                 {UNMENDED}"
            ));
        }
        Ok(Some(bytes))
    }
}

/// What refuses input longer than a run is fed, read no further than
/// a byte past the most, before anything is asked or started.
#[must_use]
pub fn past() -> String {
    format!(
        "its input is past {INPUT_MOST} bytes, and a run is fed {INPUT_MOST} at most, so \
         nothing was asked and nothing started: feed it in runs of {INPUT_MOST} bytes or fewer"
    )
}

/// What a run asked with input says where `whose` node is from before
/// the word: it refused a run that named no command, having read past
/// [`Fed`], before anything ran.
#[must_use]
pub fn from_before(whose: &str) -> String {
    format!(
        "{whose} node is older than --input, so nothing was started and none of its input \
         was sent: no call of mycelium's feeds a run there until that node runs a newer \
         build: {UNMENDED}"
    )
}

/// What a run asked with input is told where the end of the link
/// reaching `machine` didn't say it carries a run's input: its hello
/// is from before the word, and it was asked nothing.
#[must_use]
pub fn from_an_older_end(machine: &str) -> String {
    format!(
        "{machine}'s end of the link is older than --input, so nothing was started and none \
         of its input was sent: no call of mycelium's feeds a run there until {machine} runs \
         a newer build: {UNMENDED}"
    )
}

/// What a run that says it is fed is answered where it is asked of
/// `machine` with no input to feed it. Nothing made here asks a run
/// so, and the end that ran it would wait on input that never came.
#[must_use]
pub fn asked_with_no_input(machine: &str) -> String {
    format!(
        "a run that says it is fed was asked of {machine} with no input to feed it, so \
         nothing was asked of {machine} and nothing started: {UNMENDED}"
    )
}

/// What a run that doesn't say it is fed is answered where it is
/// asked of `machine` with input to feed it. Nothing made here asks
/// a run so, and it names no command to read that input.
#[must_use]
pub fn asked_with_input_unfed(machine: &str) -> String {
    format!(
        "a run that does not say it is fed was asked of {machine} with input to feed it, so \
         nothing was asked of {machine} and nothing started: {UNMENDED}"
    )
}

/// How a run to be asked of another machine and the input it came
/// with disagree. Only this node's own code can make either, so each
/// is answered where it is asked ([`Self::refused`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unmatched {
    /// The run says it is fed and came with no input.
    NoInput,
    /// The run doesn't say it is fed and came with input.
    NotFed,
}

/// The most machines a refusal of one kind is said of by name in the
/// log while the process runs ([`Unmatched::refused`]).
pub const MACHINES_SAID: usize = 16;

/// The most bytes of a machine's name such a line says, and that are
/// kept of it.
pub const NAME_SAID: usize = 64;

/// The machines each kind of refusal was said of in this process's
/// log ([`Unmatched::refused`]), each by the bytes of its name that
/// were said, and the one the closing line was said at: 17 a kind
/// at most, so 34, kept in memory alone until the process ends.
static SAID_OF: Mutex<BTreeSet<(Unmatched, String)>> = Mutex::new(BTreeSet::new());

impl Unmatched {
    /// How a run that says it is fed where `fed`, come with input
    /// where `input`, disagrees with it: none where they agree.
    #[must_use]
    pub const fn of(fed: bool, input: bool) -> Option<Self> {
        match (fed, input) {
            (true, false) => Some(Self::NoInput),
            (false, true) => Some(Self::NotFed),
            (true, true) | (false, false) => None,
        }
    }

    /// What the asker of such a run is answered, the run to be asked
    /// of `machine`, said first in the log where it is the first of
    /// its kind for that machine since the process started. The
    /// asker names the machine, and nothing here knows yet whether a
    /// link reaches one of that name, so the log is bounded by more
    /// than once a machine: a name is said by its first
    /// [`NAME_SAID`] bytes, [`MACHINES_SAID`] machines a kind are
    /// said by name, the next by one closing line, and those after
    /// it by nothing.
    #[must_use]
    pub fn refused(self, machine: &str) -> String {
        let mut name = crate::take::told::plain(machine);
        let cut = (0..=NAME_SAID.min(name.len()))
            .rev()
            .find(|at| name.is_char_boundary(*at));
        name.truncate(cut.unwrap_or(0));
        let mut said = SAID_OF.lock().unwrap_or_else(PoisonError::into_inner);
        let of_this = said.iter().filter(|(kind, _)| *kind == self).count();
        if of_this <= MACHINES_SAID && said.insert((self, name.clone())) {
            if of_this == MACHINES_SAID {
                said!(
                    "runs asked of more machines were refused here so; no more is said of \
                     them while this process runs"
                );
            } else {
                let how = match self {
                    Self::NoInput => "it says it is fed and came with no input",
                    Self::NotFed => "it does not say it is fed and came with input",
                };
                said!(
                    "a run to be asked of {name} was refused here and nothing was asked of \
                     it: {how}, which only this node's own code can make; said once of {name} \
                     while this process runs"
                );
            }
        }
        drop(said);
        match self {
            Self::NoInput => asked_with_no_input(machine),
            Self::NotFed => asked_with_input_unfed(machine),
        }
    }
}

/// What the node's end of a link another machine dialled answers a
/// fed run where that link's process didn't say it carries a run's
/// input. That process is run by whatever starts the other
/// machine's link here, so its build may be older than this node's,
/// and one already dialled keeps the build it began with. No asker
/// reads these words as they stand: its node says them naming both
/// machines ([`afar`]).
pub const FROM_AN_OLDER_LINK: &str = "the link that machine dialled is run here by a build from \
                                      before one fed a run over such a link";

/// Why the node of `here` sent a fed run to `machine` no further, as
/// its asker reads it: `why`, the link's own words, but where they
/// are those of a link `machine` dialled whose process on `here` is
/// an older build's ([`FROM_AN_OLDER_LINK`]). The node of `here` is
/// new enough, and can't tell what started that process: a line of
/// its authorized keys, a key it doesn't pin or a provider's
/// program, so the words name none of them. They say what mends it
/// and whose each act is: what starts that link on `here` running a
/// build that feeds such a run, after which a link that sees its
/// build replaced ends by itself for `machine` to dial again, and
/// `machine` dialling again where it doesn't.
#[must_use]
pub fn afar(why: String, (machine, here): (&str, &str)) -> String {
    if why != FROM_AN_OLDER_LINK {
        return why;
    }
    format!(
        "the link {machine} dialled to {here} is run on {here} by a build from before one \
         fed a run over a link another machine dialled, so nothing was started and none of \
         its input was sent: what mends it is what starts {machine}'s link on {here} \
         running a build that feeds such a run, which is for whoever keeps {here} to bring \
         about; a link that sees its build replaced ends by itself and {machine} dials \
         again unasked, and where this is still answered then, {machine} dialling {here} \
         again is for whoever keeps {machine}; asking the run again changes nothing until \
         then: {UNMENDED}"
    )
}

/// What the link's end on `here` answers a fed run that a worker
/// machine beside it asks.
#[must_use]
pub fn not_for_a_worker_beside(here: &str) -> String {
    format!(
        "{here} feeds no run that a worker machine beside it asks yet, so nothing was \
         started: {UNMENDED}"
    )
}

/// What stops a fed run a piece of whose input came over a link
/// before the end that runs it said it takes one.
#[must_use]
pub fn out_of_turn() -> String {
    format!(
        "the run was stopped: a piece of its input was sent before the end that runs it said \
         it takes one: {UNMENDED}"
    )
}

/// What stops a fed run asked over a link to `machine` whose end
/// there said no word that it takes a piece of the run's input for
/// as long as a link may be silent, while the link stood. `sent`
/// says whether a piece went before that wait: the run may have
/// acted on one that did.
#[must_use]
pub fn untaken(machine: &str, sent: bool) -> String {
    let waited = crate::link::SILENT_AFTER.as_secs();
    let (stopped, piece) = if sent {
        (
            "before its input ended, and may have acted on what it read till then",
            "the next piece of that input",
        )
    } else {
        ("before any of its input was sent", "a piece of it")
    };
    format!(
        "the run was stopped {stopped}: for {waited} seconds {machine}'s end of the link, \
         which stood, said no word that it takes {piece}: {UNMENDED}"
    )
}

/// What the log says of a word that the link to `machine` takes a
/// piece of a fed run's input, said before that link answered the
/// run: the word is paid no piece, and the run's wait goes on.
#[must_use]
pub fn taken_early(machine: &str) -> String {
    let waited = crate::link::SILENT_AFTER.as_secs();
    format!(
        "{machine}'s end of the link said it takes a piece of a fed run's input before it \
         answered that run, so that word is dropped and no piece is sent for it: the run's \
         wait for the next such word ends in {waited} seconds if none comes"
    )
}

/// What stops a fed run a piece of whose input the asking machine's
/// node wrote to its link's process before that process said it
/// takes one, for a link that reaches `machine`. The process knows
/// the far machine's name and not its own machine's, so the words
/// name the link by the machine it reaches.
#[must_use]
pub fn out_of_the_nodes_turn(machine: &str) -> String {
    format!(
        "the run was stopped: the node of the machine that asked it sent a piece of its \
         input to its link to {machine} before that link's process said it takes one: \
         {UNMENDED}"
    )
}

/// What stops a fed run a piece of whose input the asking machine's
/// node wrote to its link's process that isn't base64, for a link
/// that reaches `machine`. Pieces before it crossed, so the command
/// may have read them. The process names the link by the machine
/// it reaches, as [`out_of_the_nodes_turn`] does.
#[must_use]
pub fn not_base64_at_a_link(machine: &str) -> String {
    format!(
        "the run was stopped before its input ended, and may have acted on what it read \
         till then: a piece of that input reached the link to {machine} that isn't base64, \
         which only the asking node's own code can make: {UNMENDED}"
    )
}

/// What a run asked with input through a node's worker socket, of
/// one machine by name, is told: that socket carries no run's input.
/// The command knows the socket it would ask through and nothing of
/// who asks, so it speaks of the run and the socket.
#[must_use]
pub fn not_by_a_worker_socket() -> String {
    format!(
        "this run would be asked through a worker socket, which carries no run's input, so \
         nothing was asked and nothing started: no call of mycelium's feeds a run asked \
         through one: {UNMENDED}"
    )
}

/// Why the node sent a fed run nowhere, as `mycelium run --input`
/// says it: `why`, its own words, but where they are those of a node
/// from before the word ([`NAMES_NO_COMMAND`], [`from_before`]).
#[must_use]
pub fn refused(why: String) -> String {
    if why == NAMES_NO_COMMAND {
        from_before("this machine's")
    } else {
        why
    }
}

/// A run of `command` for `work`, as [`super::asked`] says one, fed
/// `bytes` bytes of its asker's input: it names its command beside
/// them and none of its own.
#[must_use]
pub fn asked(work: Work, folder: Option<PathBuf>, command: Vec<String>, bytes: u64) -> Run {
    Run {
        fed: Some(Box::new(Fed { command, bytes })),
        ..super::asked(work, folder, Vec::new())
    }
}

/// All of `input`, read to its end before anything is asked.
///
/// # Errors
///
/// When it can't be read; and, inside, in the words that refuse it,
/// when it is longer than a run is fed ([`INPUT_MOST`]), read no
/// further than one byte past that.
pub fn whole(input: impl Read) -> io::Result<Result<Vec<u8>, String>> {
    let mut all = Vec::new();
    input.take(INPUT_MOST + 1).read_to_end(&mut all)?;
    if all.len() as u64 > INPUT_MOST {
        return Ok(Err(past()));
    }
    Ok(Ok(all))
}

/// Writes `input` to a node at `to` as the lines that follow a fed
/// run's ask: its pieces, then its end.
///
/// # Errors
///
/// When a line isn't written, as to a node that hung up.
pub fn sent(mut to: impl Write, input: &[u8]) -> io::Result<()> {
    for piece in input.chunks(PIECE) {
        said(&mut to, &Feed::Piece(STANDARD.encode(piece)))?;
    }
    said(&mut to, &Feed::End)
}

/// Writes `feed` to `to`, a line.
fn said(to: &mut impl Write, feed: &Feed) -> io::Result<()> {
    let mut line = serde_json::to_vec(feed).map_err(io::Error::other)?;
    line.push(b'\n');
    to.write_all(&line)
}

/// A run's input as the step that runs it, or the link that carries
/// it to where it runs, takes it: each piece, then nothing, which
/// says it ended. No more than one waits. It counts the bytes taken
/// from it, since one that waits here went on nowhere.
pub struct Pieces {
    /// Each piece as it comes, then that they ended.
    comes: mpsc::Receiver<Option<Vec<u8>>>,
    /// How many bytes were taken so far.
    taken: Taken,
}

/// The count of the bytes taken from a run's input ([`Pieces`]), for
/// the line that ends its record. Taking the count for that line
/// ends the taking of pieces: what takes them may outlast the line
/// by a turn, and a piece it took then would be fed and in no count.
#[derive(Clone)]
pub struct Taken(Arc<AtomicU64>);

impl Taken {
    /// The mark on a count its record has taken: no piece is counted
    /// past it, and so none is handed on.
    const ENDED: u64 = 1 << 63;

    /// How many bytes were taken, for the line that ends the record.
    /// No piece is taken once this answers ([`Pieces::recv`]), so
    /// the count is of every byte that went on.
    #[must_use]
    pub fn ended(&self) -> u64 {
        self.0.fetch_or(Self::ENDED, Ordering::AcqRel) & !Self::ENDED
    }

    /// Counts `long` bytes more as taken, and answers whether they
    /// were: not where the record has the count already.
    fn counts(&self, long: u64) -> bool {
        // A loop of its own rather than `try_update`, which is newer than
        // the crate's oldest Rust, or `fetch_update`, which is deprecated.
        let count = &self.0;
        let mut was = count.load(Ordering::Acquire);
        while was & Self::ENDED == 0 {
            let more = was + long;
            match count.compare_exchange_weak(was, more, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => return true,
                Err(now) => was = now,
            }
        }
        false
    }
}

impl Pieces {
    /// The next piece, or nothing where the input ended, once one
    /// comes; and nothing at all once no more can. A piece is counted
    /// as it is taken, so one this is dropped before taking is none of
    /// the count. Once the record has the count ([`Taken::ended`])
    /// what comes is handed to nobody, as where no more can, and the
    /// first that comes so shuts the feed: a send after it fails, so
    /// whoever feeds the run hears that it takes no more.
    pub async fn recv(&mut self) -> Option<Option<Vec<u8>>> {
        let piece = self.comes.recv().await?;
        let long = piece.as_ref().map_or(0, |bytes| bytes.len() as u64);
        if self.taken.counts(long) {
            return Some(piece);
        }
        self.comes.close();
        None
    }

    /// The count of the bytes taken, which goes on counting for
    /// whoever holds it until the record takes it.
    #[must_use]
    pub fn taken(&self) -> Taken {
        self.taken.clone()
    }
}

/// The two ends a step's input goes by ([`Pieces`]).
#[must_use]
pub fn pieces() -> (mpsc::Sender<Option<Vec<u8>>>, Pieces) {
    let (goes, comes) = mpsc::channel(1);
    let taken = Taken(Arc::new(AtomicU64::new(0)));
    (goes, Pieces { comes, taken })
}

/// What the plain shell ahead of a login shell runs: it keeps the
/// input aside, on descriptor 3, and leaves nothing on the standard
/// input, so no profile the login shell reads takes a byte of it.
const ASIDE: &str = r#"exec 3<&0 </dev/null; exec "$@""#;

/// What a login shell runs first, once its profile is read: the input
/// kept aside becomes its standard input again.
const BACK: &str = "exec <&3 3<&-; ";

/// The words that run `command` as [`super::words`] says, and, where
/// it is `fed`, so that the profile a login shell reads never sees
/// its input: a plain shell ahead of it keeps the input aside
/// ([`ASIDE`]) and the login shell's own script takes it back before
/// the command runs ([`BACK`]), inside the launcher, which so hands
/// on a standard input and nothing else. A shell reading no profile
/// runs the command with the input as its standard input.
#[must_use]
pub fn words(
    launcher: Vec<String>,
    realm: &str,
    kit: Option<&Path>,
    (command, fed): (Vec<String>, bool),
    shell: Shell<'_>,
) -> Vec<String> {
    let (true, Shell::Login) = (fed, shell) else {
        return super::words(launcher, realm, kit, command, shell);
    };
    let mut login = crate::hold::start::login_run(realm, kit);
    // Its script is the word after its flags. A shell with no such
    // word is run as it is, the input its own.
    let script = login.iter().position(|word| word == "-lc").map(|at| at + 1);
    let mut words = launcher;
    if let Some(script) = script.and_then(|at| login.get_mut(at)) {
        script.insert_str(0, BACK);
        words.extend(["/bin/sh", "-c", ASIDE, "mycelium"].map(str::to_owned));
    }
    words.extend(login);
    words.extend(command);
    words
}

/// Runs `words` as [`super::here_without`] does, `whole` or not,
/// `unset` naming the variables it starts without; and, where it has
/// `pieces`, with its standard input fed from them as they come and
/// closed once they say it ended. A run whose pieces stop before
/// saying so is stopped, and says why.
pub async fn here(
    words: Vec<String>,
    folder: impl Into<Folder>,
    told: (Option<String>, Option<PathBuf>),
    by: By,
    (unset, whole): (&[&str], bool),
    pieces: Option<Pieces>,
    ran: mpsc::Sender<Ran>,
) {
    let Some(pieces) = pieces else {
        return super::here_without(words, folder, told, by, unset, whole, ran).await;
    };
    let told = (told.0.as_deref(), told.1.as_deref());
    let started = super::command(&words, folder.into(), told, by, unset).and_then(|mut run| {
        run.stdin(Stdio::piped());
        run.spawn()
    });
    let ended = match started {
        Ok(child) => follow(child, pieces, &ran, whole).await,
        Err(error) => Some(Ran::Failed(format!("it didn't start: {error}"))),
    };
    if let Some(ended) = ended {
        // A reader that let go meanwhile hears nothing.
        let _ = ran.send(ended).await;
    }
}

/// Why a run whose input stopped coming before its end was said is
/// stopped.
const UNSAID: &str = "the run was stopped: its input stopped coming before its end was said";

/// Feeds `child` from `pieces` while handing on what it says to `ran`,
/// as [`super::follow`] does, and answers how it ended, or nothing
/// once `ran`'s reader let go. Neither waits on the other: what it
/// says is handed on while a piece waits to be written, and it is fed
/// while its reader is slow to take what it said.
async fn follow(
    mut child: tokio::process::Child,
    pieces: Pieces,
    ran: &mpsc::Sender<Ran>,
    whole: bool,
) -> Option<Ran> {
    let input = child.stdin.take();
    let (says, mut heard) = mpsc::channel(1);
    let mut feeding = std::pin::pin!(feed(input, pieces));
    let mut fed = false;
    // What it said that its reader has yet to take.
    let mut next: Option<Ran> = None;
    let ended = {
        let mut following = std::pin::pin!(super::follow(child, &says, whole));
        loop {
            tokio::select! {
                ended = &mut following => break ended,
                said = heard.recv(), if next.is_none() => next = said,
                reader = ran.reserve(), if next.is_some() => {
                    let (Ok(reader), Some(said)) = (reader, next.take()) else {
                        // Its reader let go: closing what it says to
                        // stops it, as it stops any run.
                        heard.close();
                        return following.await;
                    };
                    reader.send(said);
                }
                () = ran.closed() => {
                    heard.close();
                    return following.await;
                }
                short = &mut feeding, if !fed => {
                    if let Err(open) = short {
                        // Stopped with its input still open, so it
                        // reads no end its asker didn't say.
                        heard.close();
                        let _ = following.await;
                        drop(open);
                        return Some(Ran::Failed(UNSAID.to_owned()));
                    }
                    fed = true;
                }
            }
        }
    };
    // It ended having said these, which come before how it ended.
    heard.close();
    while let Some(said) = next.take().or_else(|| heard.try_recv().ok()) {
        ran.send(said).await.ok()?;
    }
    ended
}

/// Writes each of `pieces` to `input` as it comes, and closes `input`
/// once they say it ended, so its reader reads end of file. A reader
/// that closed its input early reads no more of them, and the rest
/// are still taken, so nothing behind them waits.
///
/// # Errors
///
/// When they stop coming before saying it ended: `input` is handed
/// back still open, for its holder to keep so until the run is
/// stopped, where one still was.
async fn feed(
    mut input: Option<tokio::process::ChildStdin>,
    mut pieces: Pieces,
) -> Result<(), Option<tokio::process::ChildStdin>> {
    loop {
        let Some(piece) = pieces.recv().await else {
            return Err(input);
        };
        let Some(piece) = piece else { return Ok(()) };
        if let Some(open) = &mut input
            && open.write_all(&piece).await.is_err()
        {
            input = None;
        }
    }
}

#[cfg(test)]
mod tests;
