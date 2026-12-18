//! What a worker socket takes of the command's acts, and the words
//! that refuse one it doesn't.
//!
//! On a machine whose node runs as another account a session has no
//! node socket: it asks through the worker socket its node named to
//! it, which takes some acts whole, some in one shape alone and most
//! not at all. An act that socket doesn't take would be asked of a
//! node's socket the session is never to have, and fail on no node
//! answering there, which tells it nothing of what to do. So it is
//! refused before anything is asked, in words that say whose the node
//! is and what works from where the asker stands.
//!
//! Every act is said here by a `match` that names each arm, down to
//! the acts below one where they differ, so one added later doesn't
//! build until it is said too.

use std::io;
use std::path::Path;
use std::process::ExitCode;

use clap::CommandFactory as _;
use mycelium::place;
use mycelium::wire::{Entries, NO_SUCH_ASK};

use super::{
    Action, Attaching, Command, ForgeAct, Holds, LendAct, ReceptorAct, ReceptorsAsked, Tree,
    holder_of, holds_asked,
};

/// The one share a worker socket takes, in its backticks, so that
/// the table of calls the sources name reads it as one.
const SHARE: &str = "`mycelium share QUEST`";

/// The one carry a worker socket takes, written as [`SHARE`] is.
const CARRY: &str = "`mycelium carry QUEST --to MACHINE --itself --why WHY`";

/// The one run a worker socket takes, written as [`SHARE`] is.
const RUN: &str = "`mycelium run --need machine=MACHINE -- COMMAND`";

/// The one send a worker socket takes, written as [`SHARE`] is.
const SEND: &str = "`mycelium send --from NAME --text TEXT GROUPS`";

/// The one ask of starts a worker socket takes, written as
/// [`SHARE`] is.
const STARTS: &str = "`mycelium starts ACT MACHINE`";

/// What becomes of an act where the socket a process was told is a
/// worker socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Taken {
    /// A read the worker socket answers, asked of it where the
    /// process is held in the realm it asks of.
    Read,
    /// Asked of the worker socket whatever stands where the node's
    /// socket would: what a session begins through it, the update
    /// it asks of the machine it runs on, and the reads of cells and
    /// of the networks drawn of them.
    Begun,
    /// Of the holds: asked of the worker socket by the arms `run`
    /// reads a tree by, or refused there in words of its own.
    Held,
    /// A line said as the session of the hold the process runs in,
    /// asked of the worker socket where a read is.
    Sent,
    /// Taken in one shape alone, the call this names whole, in its
    /// backticks.
    Only(&'static str),
    /// A node's alone, asked by the account that runs the node.
    Nodes,
    /// The person's words, kept by the node they spoke through.
    Said,
    /// Asks no node, or does its work where none answers.
    Apart,
}

/// What becomes of `action` at a worker socket.
pub(super) fn of(action: &Action) -> Taken {
    match action {
        Action::Sessions(_)
        | Action::Balance(_)
        | Action::Place { .. }
        | Action::Sensed(_)
        | Action::Senseable(_)
        | Action::Machines { .. }
        | Action::Machine { name: Some(_) }
        | Action::Stood { .. }
        | Action::Stands(_)
        | Action::Health { .. }
        | Action::Hyphae(_)
        | Action::Entries { .. }
        | Action::Messages { .. }
        | Action::Unanswered(_)
        | Action::Vita(_)
        | Action::TakenUp(_)
        | Action::Forage(_) => Taken::Read,
        // The moves are the node's to read, a session's account
        // holding none; the acts timed are read from a folder.
        Action::Timings(asked) if asked.asks_a_node() => Taken::Read,
        Action::Receptors(ReceptorsAsked { act }) => match act {
            // The list of them is read as the cells are.
            ReceptorAct::List { .. } => Taken::Begun,
            // A say is written by the node, since the account's own
            // folder is read by nobody.
            ReceptorAct::Wants(_) | ReceptorAct::Found(_) | ReceptorAct::Say(_) => Taken::Read,
        },
        Action::Sprout(_)
        | Action::Regrow(_)
        | Action::Cells(_)
        | Action::Networks(_)
        | Action::Ran(_)
        | Action::Update { .. }
        | Action::Act(_) => Taken::Begun,
        Action::Share(sharing) => match sharing.to {
            None => Taken::Begun,
            Some(_) => Taken::Only(SHARE),
        },
        Action::Carry { itself, why, .. } => match (itself, why) {
            (true, Some(_)) => Taken::Begun,
            (true, None) | (false, Some(_) | None) => Taken::Only(CARRY),
        },
        Action::Run(asked) => match super::sessions_machine(asked) {
            Some(_) => Taken::Begun,
            None => Taken::Only(RUN),
        },
        // A machine's starts by name are asked of the machine that
        // made this one, which its node does through its link. This
        // machine's own, naming none, are its node's account's.
        Action::Starts { machine, .. } => match machine {
            Some(_) => Taken::Begun,
            None => Taken::Only(STARTS),
        },
        Action::Send(sending) if sending.is_a_sessions_own() => Taken::Sent,
        Action::Send(_) => Taken::Only(SEND),
        Action::Held => Taken::Held,
        Action::Holds(holds) => of_holds(holds),
        Action::Attach(asked) => of_attach(asked),
        Action::Lend { act } => match act {
            LendAct::Serve { .. } => Taken::Nodes,
            // Each marks a file of the account's own.
            LendAct::Cut(_) | LendAct::Uncut(_) => Taken::Apart,
        },
        Action::Forge { act } => match act {
            // It borrows of the node before it pushes.
            ForgeAct::Push { .. } => Taken::Nodes,
            ForgeAct::Serve { .. } => Taken::Apart,
        },
        Action::Said(_) => Taken::Said,
        Action::Bearing(asked) => match asked.act {
            // Laid at the node no machine made, by its own account.
            super::bearing::BearingAct::Lay { .. } => Taken::Nodes,
            // Printed from the file the node shows.
            super::bearing::BearingAct::Show => Taken::Apart,
        },
        Action::Machine { name: None }
        | Action::Link { .. }
        | Action::Shown(_)
        | Action::Business(_)
        | Action::Rests(_)
        | Action::Swarm { .. }
        | Action::HoldOff { .. }
        | Action::Offers(_)
        | Action::Stays { .. }
        | Action::Stops { .. }
        | Action::Take { .. }
        | Action::Follow { .. }
        | Action::Rooms { .. }
        | Action::Made(_)
        | Action::Flows(_)
        | Action::Start(_)
        | Action::Fork(_)
        | Action::Places { .. }
        | Action::Steer { .. }
        | Action::Orchestrates { .. }
        | Action::Rename(_)
        | Action::Watch { .. } => Taken::Nodes,
        // A holder is what `holds add` starts below the session that
        // typed it, the worker socket's name in its environment: it
        // holds with no node, so refused it would add no hold there.
        // The next start of a hold is named in the account's own
        // folder. The placements kept are judged from this machine's
        // own lines, a replay of them asking only what is guarded and
        // going on where nothing answers. The rest ask no node's
        // socket.
        Action::Holder { .. }
        | Action::RunHolder(_)
        | Action::Again { .. }
        | Action::Node(_)
        | Action::Ssh { .. }
        | Action::Unshare(_)
        | Action::Placements(_)
        | Action::Timings(_)
        | Action::Web(_)
        | Action::Claims { .. }
        | Action::Records { .. }
        | Action::KeptPath { .. } => Taken::Apart,
    }
}

/// What becomes of what the words after `holds` ask.
fn of_holds(holds: &Holds) -> Taken {
    match holds_asked(holds) {
        Ok(asked) => match asked {
            Tree::Holds
            | Tree::Held(_)
            | Tree::HoldsKept
            | Tree::End(..)
            | Tree::Carry(_)
            | Tree::EndOwn
            | Tree::AgainOwn { .. }
            | Tree::ParkOwn
            | Tree::FreezeOwn
            | Tree::StoodOwn => Taken::Held,
            // A hold is added, joined and named its next start in
            // the account's own folder, with no node asked.
            Tree::Hold { .. } | Tree::Attach(_) | Tree::Again { .. } => Taken::Apart,
            // No words after `holds` ask these, which are said as
            // the acts that do ask them are.
            Tree::Machines(_) | Tree::Machine(..) => Taken::Read,
            Tree::ThisMachine | Tree::AttachNext => Taken::Nodes,
        },
        // Words that don't fit are told as such, whatever socket
        // they would have asked.
        Err(_) => Taken::Apart,
    }
}

/// What becomes of an attach. One through a machine the node's link
/// reaches is the node's to open, and so is the cell that has needed
/// its person longest, which the node alone can name. One of a hold
/// by its id, of a conversation a pi host here holds, or on another
/// machine joins at a socket of the account's own or over SSH, the
/// node only told of it: a held window's own program is such an
/// attach, so refused it would leave that window with nothing to
/// run.
fn of_attach(asked: &Attaching) -> Taken {
    let Attaching {
        id,
        host,
        on,
        through,
        through_here,
        back,
        ..
    } = asked;
    let through = through.is_some() || *through_here;
    let joins = on.is_some() || host.is_some() || !id.is_empty() || back.is_some();
    match (through, joins) {
        (true, true | false) | (false, false) => Taken::Nodes,
        (false, true) => Taken::Apart,
    }
}

/// Whether `action` is one that asks the worker socket this process
/// was told, where it asks one: a read of the realm or of what cells
/// sense, a machine's cells or the networks drawn of them, a sprout
/// below its own hold, a run on a machine beside its own, a session's
/// carry of itself, its share of a quest to no machine by name, the
/// update of the machine it runs on, or a line said as its hold's
/// session.
pub(super) fn asks_worker(action: &Action) -> bool {
    match of(action) {
        Taken::Read | Taken::Begun | Taken::Sent => true,
        Taken::Held | Taken::Only(_) | Taken::Nodes | Taken::Said | Taken::Apart => false,
    }
}

/// Whether `action` is one asked of a worker socket where the process
/// is held in the realm it asks of, and of a node's own socket where
/// it isn't: a read, or a line said as its hold's session.
pub(super) fn read_where_held(action: &Action) -> bool {
    match of(action) {
        Taken::Read | Taken::Sent => true,
        Taken::Begun | Taken::Held | Taken::Only(_) | Taken::Nodes | Taken::Said | Taken::Apart => {
            false
        }
    }
}

/// Why `action` is refused where no socket stands at its realm's
/// place and none was named, so the worker socket told at `worker`
/// is all the process has to ask; or none, where it is asked as
/// before. Nothing is refused unless another account than the
/// asker's holds that socket: where it is the asker's own, the node
/// is its own too and only stopped, and that no node answers is what
/// is true there.
///
/// # Errors
///
/// When this machine's name can't be read.
pub(super) fn refused(action: &Action, worker: &Path) -> io::Result<Option<String>> {
    if !anothers(worker) {
        return Ok(None);
    }
    let taken = of(action);
    if words(taken, "", "", worker).is_none() {
        return Ok(None);
    }
    let machine = place::machine(None, &place::state())?;
    // Read again, and only here: `run` is handed what the words
    // asked and not the words, which a refusal alone says back.
    let typed = Command::command()
        .try_get_matches()
        .map(|typed| word(&typed))
        .unwrap_or_default();
    Ok(words(taken, &typed, &machine, worker))
}

/// Whether another account than the asker's holds the worker socket
/// at `worker`. One whose holder can't be told is not said to be
/// another's: nothing then says the node is.
pub(super) fn anothers(worker: &Path) -> bool {
    let me = rustix::process::geteuid().as_raw();
    holder_of(worker).is_some_and(|holder| holder != me)
}

/// The command's words down to its last sub-command, each as clap
/// names it, with no flag and no value: a command typed by another
/// of its names reads here by its own.
fn word(typed: &clap::ArgMatches) -> String {
    let mut words = Vec::new();
    let mut at = typed;
    while let Some((name, below)) = at.subcommand() {
        words.push(name);
        at = below;
    }
    words.join(" ")
}

/// What refuses an act that is `taken` so, typed as `word` on
/// `machine`, where the worker socket told is `worker`; none for an
/// act that is asked.
fn words(taken: Taken, word: &str, machine: &str, worker: &Path) -> Option<String> {
    let whose = format!(
        "`mycelium {word}` is asked of a node by the account that runs it, and no node on \
         {machine} runs as the account that asked: its node is another account's, and a \
         session there asks it through the worker socket at {}, which takes no such ask.",
        worker.display()
    );
    match taken {
        Taken::Nodes => Some(format!(
            "{whose} No call of a session's on {machine} does this; it is asked where the \
             node is the asker's own, as on the person's machine, or by whoever keeps \
             {machine}'s node."
        )),
        Taken::Only(call) => Some(format!(
            "{whose} Of this the worker socket takes only: {call}."
        )),
        Taken::Said => Some(format!(
            "`mycelium said` is answered by the node the person spoke through, which keeps \
             their words on its own machine and sends them over no link: {machine}'s node \
             holds none said to its sessions from elsewhere, and its worker socket answers \
             no such ask. No call of a session's on {machine} reads them; they are read on \
             the person's own machine."
        )),
        Taken::Read | Taken::Begun | Taken::Held | Taken::Sent | Taken::Apart => None,
    }
}

/// Prints the entries `asked` as the command's `entries` does, asked
/// of the socket at `reads`: the worker socket this process was told
/// where it is held in `realm`, and else its node's own. Where no
/// node answers there it says first why the worker socket told
/// wasn't asked, `unasked`, as every read that socket takes does.
///
/// # Errors
///
/// What the command's `entries` fails with.
pub(super) fn entries(
    reads: &Path,
    realm: &str,
    asked: Entries,
    unasked: Option<&str>,
) -> io::Result<ExitCode> {
    let ended = super::entries(reads, realm, asked);
    if let Err(error) = &ended {
        super::say_unasked(error, unasked);
    }
    ended
}

/// Whether `why`, what refused an ask for a session's entries, is
/// the word of a node started before it took one: at its own socket
/// that the ask is no request it knows, and at its worker socket
/// that it is no ask of that socket's.
pub(super) fn before_entries(why: &str) -> bool {
    why.starts_with("not a request: unknown variant")
        || why.starts_with(&format!("{NO_SUCH_ASK}: unknown variant"))
}

/// What `mycelium run` says where the socket it asked sent its run
/// nowhere, saying `why`. A socket named by `--socket` is asked
/// whatever it is, and a worker socket asked a run as a node's own
/// socket takes one refuses it in its parser's words, of a field the
/// asker never typed. Those follow what the socket is, and the
/// words end on the one run it takes ([`RUN`]), which a session its
/// node holds asks with no socket named. Any other `why` is said as
/// it came.
pub(super) fn run_refused(why: String) -> String {
    if !why.starts_with(NO_SUCH_ASK) {
        return why;
    }
    format!(
        "the socket asked is a worker socket, and this run was asked of it as a node's own \
         socket takes one, so it ran nowhere ({why}). A worker socket takes a run only from \
         a session its node holds, asked with no socket named, of one machine by name and \
         nothing more: {RUN}"
    )
}

/// Tells whoever ran `mycelium run` what was `said` of it, a
/// refusal read as [`run_refused`] reads one.
pub(super) fn tells_run(said: String) {
    mycelium::lines::tell(&format!("mycelium: {}", run_refused(said)));
}

/// What refuses `mycelium holds kept` to a session on `machine` that
/// has only another account's worker socket to ask ([`anothers`]);
/// where the socket is its own, so is the node, which is asked. Which
/// holds a node keeps is read in a folder that may be its account's
/// alone, so no worker socket answers it. Its words end as an act a
/// node alone does ends ([`words`]), and its command as refused, as
/// that one's does, so one thing is said one way. What it
/// gives: the session is told where they are read and tries no other
/// road, and is sent to tell nobody, since nothing there is wrong.
pub(super) fn holds_kept(machine: &str) -> String {
    format!(
        "which holds a node keeps is the node's to say, and this session reaches only the \
         worker socket its node named to it, which answers no such ask. No call of a \
         session's on {machine} reads them; they are read where the node is the asker's \
         own, as on the person's machine, or by whoever keeps {machine}'s node."
    )
}
