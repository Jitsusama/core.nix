//! A window joined back, as this node is asked it at its own socket
//! ([`crate::wire::Request::JoinBack`]): by a window here, which the
//! node asks the machine that dialled their link to join; and by the
//! end of a link this node dialled, for a window on the machine at
//! its far end, which the node joins by a stream of its own.
//!
//! A window on a machine whose link another machine dialled reaches
//! nothing by the words its node gives, since nothing there dials
//! out. The dialler can: whatever lets its link's dial in lets in a
//! second stream by the same way, as a bulk stream goes. So the
//! dialler's node starts two commands with the output of each the
//! other's input and carries no byte itself: on the window's machine,
//! by its link key, the one that joins the window that waits
//! (`attach --back TOKEN`), and beside the holder the one that joins
//! the session for a terminal elsewhere (`attach --piped ID`), here
//! or on a machine this node dials. A node's one thread stalls too
//! long for a keystroke's pace, so nothing typed rides the link.
//!
//! The stream reaches a session's terminal. So a node asks for one
//! only at the word of the person or an agent shown unfenced, and
//! starts one only for the end of a link it dialled, which runs in
//! the node's own process as no session does, of a session it reads
//! as held where the ask says, over a way whose machine said the
//! window's name by a key this run
//! ([`super::super::given::Ways::bulk_to`]). What the window types
//! then goes to that session alone: the window takes the stream of
//! the machine it asked and no other's ([`crate::hold::back`]).

use std::io;
use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::AsyncReadExt as _;
use tokio::process::{Child, Command};

use super::super::Shared;
use super::super::ended::asked_there::uses;
use super::super::stood::plain;
use crate::link::dial::bulk::{Asked, Through};
use crate::link::starts::Unsent;
use crate::store::Store;
use crate::wire::join_back::{DIALLED, UNHELD, from_before};
use crate::wire::{JoinBack, Reply, Request, Response};

/// The most streams a node carries windows by at once: past it one
/// more is refused in words, so no machine's asks fill this one with
/// processes.
const MOST: usize = 32;

/// How many streams this node carries now.
static CARRIED: AtomicUsize = AtomicUsize::new(0);

/// How long the command at one end of a stream is waited on once the
/// other has ended, before it is stopped: it reads its input's end
/// and goes by itself, and SSH finds a dead connection within 45
/// seconds.
const ENDS_WITHIN: Duration = Duration::from_secs(60);

/// How much of what a stream's way said on its error output is kept
/// to say in the log as it ends.
const SAID_MOST: u64 = 2048;

/// Whether `asked` is an ask this file answers, each made of another
/// machine over the link that reaches it now: what sessions use
/// there, or a window to join back.
pub(in crate::node) const fn is_one(asked: &Request) -> bool {
    matches!(asked, Request::UsesOn(_) | Request::JoinBack(_))
}

/// What says `asked`, one of this file's ([`is_one`]), is answered
/// apart from every ask answered without waiting.
pub(in crate::node) const fn by(asked: &Request) -> &'static str {
    match asked {
        Request::JoinBack(_) => "a window is joined back by `joined_or_used`",
        _ => uses::ANSWERED_BY,
    }
}

/// A command to run: its program, and the words it is run with.
type Words = (String, Vec<String>);

/// The command that asks the machine `asked` reaches to run its
/// `mycelium` in `realm` as `attach` with `word` and `value`: the
/// words a bulk stream to it is asked in, which are a link's own,
/// with the ask said otherwise. Over SSH that is the ask a pinned
/// key reads, so the machine there holds it to this machine's name.
/// A provider's program runs it as a plain login, which proves no
/// name: so it carries none where `keyed`, where the far end takes
/// a stream by the name a key proved alone.
pub(in crate::node) fn asked_as(
    asked: Asked,
    realm: &str,
    [word, value]: [&str; 2],
    keyed: bool,
) -> Option<Words> {
    let attach = ["--realm", realm, "attach", word, value].map(str::to_owned);
    match asked.through {
        Through::Ssh => {
            // All but `bulk --realm REALM`, which names the ask.
            let mut words = asked.words;
            words.truncate(words.len().checked_sub(3)?);
            words.extend(attach);
            Some(("ssh".to_owned(), words))
        }
        Through::Program(_) if keyed => None,
        Through::Program(program) => {
            let run = ["run", asked.destination.as_str(), "--", "mycelium"].map(str::to_owned);
            Some((program, run.into_iter().chain(attach).collect()))
        }
    }
}

/// Starts `near` and `far` with what each says the other's input,
/// through two pipes of the system's that nothing here reads. What
/// `near` says on its error output is kept to be read; `far`'s goes
/// nowhere. Each is stopped when what this answers is dropped.
pub(in crate::node) fn piped_together(near: Words, far: Words) -> io::Result<(Child, Child)> {
    let (far_reads, near_says) = io::pipe()?;
    let (near_reads, far_says) = io::pipe()?;
    let started = |(program, words): Words, input: io::PipeReader, output: io::PipeWriter| {
        let mut command = Command::new(program);
        command.args(words).stdin(input).stdout(output);
        command.kill_on_drop(true);
        command
    };
    let mut near = started(near, near_reads, near_says);
    let mut far = started(far, far_reads, far_says);
    // Each command keeps its ends of the pipes until it is dropped,
    // and neither end of a stream reads the other's going while this
    // node holds one open: so they go as this returns.
    let near = near.stderr(Stdio::piped()).spawn()?;
    let far = far.stderr(Stdio::null()).spawn()?;
    Ok((near, far))
}

/// Waits out the stream `near` and `far` carry and answers what
/// `near` said on its error output, made fit for a log's line: once
/// either ends the other reads its input's end and goes, and one
/// that hasn't [`ENDS_WITHIN`] is stopped.
pub(in crate::node) async fn carried((mut near, mut far): (Child, Child)) -> String {
    let saying = near.stderr.take();
    let said = tokio::spawn(async move {
        let mut said = Vec::new();
        if let Some(mut saying) = saying {
            let _ = (&mut saying).take(SAID_MOST).read_to_end(&mut said).await;
            // Read on and kept no more, so a way that says much
            // never waits on a pipe nobody reads.
            let _ = tokio::io::copy(&mut saying, &mut tokio::io::sink()).await;
        }
        String::from_utf8_lossy(&said).trim().to_owned()
    });
    tokio::select! {
        _ = near.wait() => {}
        _ = far.wait() => {}
    }
    let both = async { tokio::join!(near.wait(), far.wait()) };
    let _ = tokio::time::timeout(ENDS_WITHIN, both).await;
    // Dropped here, which stops one that still runs.
    drop((near, far));
    plain(&said.await.unwrap_or_default())
}

impl<S: Store> Shared<S> {
    /// Answers `asked`, one of this file's asks ([`is_one`]).
    pub(in crate::node) async fn joined_or_used(&self, asked: Request) -> Reply {
        match asked {
            Request::UsesOn(on) => self.uses_on(&on).await,
            Request::JoinBack(join) if join.from.is_some() => self.joins_back(&join).await,
            Request::JoinBack(join) => self.asks_back(join).await,
            _ => Err(by(&asked).to_owned()),
        }
    }

    /// Asks the machine that dialled the link reaching `join`'s
    /// machine to join back the window here that it names, and
    /// answers that it is, naming that machine: the one the window
    /// takes a stream of.
    ///
    /// # Errors
    ///
    /// In words that end on a way that works: where an agent in a
    /// fence asks, the ask's words are shaped as other than what
    /// they name, its session is held here, no link reaches its
    /// machine now, this node dials that machine itself, or that
    /// machine starts no stream.
    async fn asks_back(&self, join: JoinBack) -> Reply {
        let (here, machine, held) = (&self.machine, join.machine.clone(), join.held.clone());
        if !join.shaped() {
            return Err(format!(
                "{here} joins a window back only by a machine's name, a hold's id and a \
                 window's token, and was given words shaped as none of them; join it by the \
                 words `mycelium sessions` gives"
            ));
        }
        if machine == *here {
            return Err(format!(
                "{machine} is this machine, which joins what it holds itself: `mycelium attach \
                 {held}` joins it"
            ));
        }
        if self.run.ways.bulk_to(&machine, &self.realm).is_some() {
            return Err(format!(
                "{machine}{DIALLED}, so no window need be joined back; join it by the words \
                 `mycelium sessions` gives"
            ));
        }
        if !self.asks.reached().contains(&machine) {
            return Err(format!(
                "{machine} is reached by no link here now, so nothing joins a window back; \
                 open it again once `mycelium machines` says a link reaches it"
            ));
        }
        // The stream types into a session of the person's on another
        // machine, which no fence there would let an agent here do.
        self.person_or_unfenced("a window joined back").await?;
        match self.asks.join_back(&machine, join).await {
            Ok(Ok(Response::JoiningBack { .. })) => Ok(Response::JoiningBack { from: machine }),
            Ok(Ok(_)) => Err(format!(
                "{machine} answered an ask to join a window back with an answer to something \
                 else; open the window again"
            )),
            // This machine's own word of a build from before the ask.
            Ok(Err(why)) if from_before(&machine, &why) => Err(format!(
                "{}; join it by the words `mycelium sessions` gives until both run a build \
                 that carries it",
                plain(&why)
            )),
            Ok(Err(why)) => Err(plain(&why)),
            Err(Unsent { why, .. }) => Err(format!(
                "{machine} joined no window back, so join it by the words `mycelium sessions` \
                 gives. It said: {}",
                plain(&why)
            )),
        }
    }

    /// Joins back the window `join` names, which waits on the machine
    /// at the far end of a link this node dialled, by a stream of
    /// this node's own ([`piped_together`]), and answers that it is,
    /// naming this machine. The stream is carried apart from this
    /// ask, and the log says how it ended. Its dial of the window's
    /// machine waits its turn among the node's dials first.
    ///
    /// # Errors
    ///
    /// In words that open with this machine's name: where another
    /// process than this node's own asks, the ask's words are shaped
    /// as other than what they name, this node reads no session held
    /// so, no way kept reaches a machine named by a key's proof, it
    /// carries [`MOST`] streams already, or a command didn't start.
    async fn joins_back(&self, join: &JoinBack) -> Reply {
        let (here, realm) = (&self.machine, self.realm.as_str());
        let (machine, held) = (&join.machine, &join.held);
        // Any process at this socket can say a window's machine, and
        // only a link's end weighed whether its far end is that one.
        let own = i32::try_from(std::process::id()).ok();
        if self.client.is_none() || self.client != own {
            return Err(format!(
                "{here} joins a window back only at the ask of a link it dialled, and a \
                 process at its socket asked; open the window on the machine it shows on, \
                 whose node asks {here} over its link"
            ));
        }
        let window = join.from.as_deref().filter(|_| join.shaped());
        let Some(window) = window else {
            return Err(format!(
                "{here} joins a window back only by a machine's name, a hold's id and a \
                 window's token, and was given words shaped as none of them"
            ));
        };
        let sessions = self.lock().state.shared_sessions();
        let reads = |one: &std::sync::Arc<crate::record::Session>| {
            one.machine == *machine && one.held.as_deref() == Some(held)
        };
        if !sessions.iter().any(reads) {
            return Err(format!(
                "{here}{UNHELD}{held} on {machine} now; join one that `mycelium sessions` \
                 lists on {machine}"
            ));
        }
        let over = |to: &str, attach: [&str; 2], keyed: bool| {
            let asked = self.run.ways.bulk_to(to, realm).and_then(Result::ok);
            asked
                .and_then(|asked| asked_as(asked, realm, attach, keyed))
                .ok_or_else(|| unborne(here, to, keyed))
        };
        let near = over(window, ["--back", &join.token], true)?;
        let far = if machine == here {
            let own = std::env::current_exe().map_err(|error| {
                format!("{here} couldn't name its own program to join {held} by: {error}")
            })?;
            let words = ["--realm", realm, "attach", "--piped", held].map(str::to_owned);
            (own.to_string_lossy().into_owned(), words.to_vec())
        } else {
            over(machine, ["--piped", held], false)?
        };
        let Some(one) = One::more() else {
            return Err(format!(
                "{here} carries {MOST} windows' streams already, the most it does at once; \
                 open the window again once one of them is closed"
            ));
        };
        // Its dial of the window's machine takes its turn among this
        // node's dials, as a link's does and a bulk stream's.
        let described = format!("the stream that joins a window on {window} back");
        let mut flight = self.bringing.turn(window, &described).await;
        let silent = self.bringing.silent();
        let stream = piped_together(near, far).map_err(|error| {
            format!(
                "{here} couldn't start the stream that joins {held} back, so nothing was \
                 joined; open the window again. It said: {error}"
            )
        })?;
        let (window, machine, held) = (window.to_owned(), machine.clone(), held.clone());
        tokio::spawn(async move {
            let began = tokio::time::Instant::now();
            let carrying = carried(stream);
            tokio::pin!(carrying);
            let said = tokio::select! {
                said = &mut carrying => said,
                () = tokio::time::sleep(silent) => {
                    // Given on as the turn of a dial that says nothing is.
                    flight.gives_on();
                    carrying.await
                }
            };
            drop((one, flight));
            let lasted = began.elapsed().as_secs();
            said!(
                "a window on {window} was joined back to {held} on {machine} for {lasted} s; \
                 the way to {window} said: {said:?}"
            );
        });
        Ok(Response::JoiningBack { from: here.clone() })
    }
}

/// Why `here` asks no stream of `to`: no way kept reaches a machine
/// that said that name by a key, or, where `keyed`, the one that
/// does is a provider's program, which proves no name there. Where
/// `keyed` it is the window's machine that isn't reached, and else
/// the session's.
fn unborne(here: &str, to: &str, keyed: bool) -> String {
    let no_way = format!("{here} reaches {to} by no way a key proved under that name");
    if keyed {
        format!(
            "{no_way}, a provider's program proving none; open the window from a machine \
             {here} dials over SSH"
        )
    } else {
        format!("{no_way}; join it by the words `mycelium sessions` gives")
    }
}

/// One stream counted among those this node carries, until it is
/// dropped.
struct One;

impl One {
    /// Counts one more stream, or answers none where this node
    /// carries [`MOST`] already.
    fn more() -> Option<Self> {
        let mut carried = CARRIED.load(Ordering::SeqCst);
        // Counted by hand: the one call that does it is newer than
        // the oldest Rust this crate builds with.
        while carried < MOST {
            let more = carried + 1;
            match CARRIED.compare_exchange(carried, more, Ordering::SeqCst, Ordering::SeqCst) {
                Ok(_) => return Some(Self),
                Err(now) => carried = now,
            }
        }
        None
    }
}

impl Drop for One {
    fn drop(&mut self) {
        CARRIED.fetch_sub(1, Ordering::SeqCst);
    }
}
