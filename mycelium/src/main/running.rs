//! `mycelium run`: what it takes, which socket a run is asked of or
//! whether it runs here (`run_there`), a run asked at a commit, which
//! the one machine it names lays before it runs the command there
//! (`mycelium::run::at_commit`), a run fed its asker's input, and a
//! stranger's run, asked only where a machine says the words one
//! goes through (`mycelium::run::stranger`); and what it ends with
//! where it couldn't run or was turned away, how one asking went,
//! and the asking again of a run a machine's queue turned away.

use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use mycelium::client::Client;
use mycelium::node;
use mycelium::placement::{Need, Work};
use mycelium::run::{at_commit, stranger};
use mycelium::wire::{Request, Response, Run};

use super::asking::Asked;
use super::{asked_once, here, read_reply, run_below, run_once, said_within_home, taken};

#[derive(clap::Args)]
pub(super) struct Running {
    /// What the machine must be, as for `place`.
    #[command(flatten)]
    pub(super) work: Asked,
    /// The folder it runs in, found as for `start`. An agent's run a
    /// launcher there runs as another account is refused one that
    /// machine hasn't.
    #[arg(long)]
    pub(super) folder: Option<PathBuf>,
    /// Feeds the command this command's own standard input, read
    /// whole before anything is asked: 16777216 bytes at most, and a
    /// longer one is refused with nothing asked. The command reads
    /// its end once every byte came; a run sent fewer than its ask
    /// said is stopped and says so, never left to read an early end.
    /// It is asked once, and of no other machine after one turned it
    /// away. A node from before the option starts nothing, and this
    /// command says so. Nothing else of the run changes: its folder
    /// is found as without it. Without it, a run reads nothing.
    #[arg(long)]
    pub(super) input: bool,
    /// Runs the command at a commit: the one machine named with
    /// `--need machine=NAME` lays commit ID of the repository it
    /// declares as REPOSITORY in a folder made for this run, and the
    /// command begins there, strictly fenced whoever asks. ID is the
    /// commit's whole id, 40 or 64 small hex digits. What the run
    /// leaves there is kept for a day, eight runs to a machine, and
    /// its last line says where. The machine fetches from where its
    /// own configuration says and touches no folder a session works
    /// in. A node from before the option starts nothing, and this
    /// command says so.
    #[arg(long, value_name = "REPOSITORY@ID", conflicts_with_all = ["folder", "input"])]
    pub(super) commit: Option<String>,
    /// Says the code the command runs is not the person's own, as a
    /// change another person wrote is. The machine that runs it puts
    /// it through the words its strict fence declares for such a
    /// run, strictly fenced whoever asks, and one that declares none
    /// refuses it. It is asked only where a machine its node lists
    /// says those words, so a node from before the option is asked
    /// no run, and this command says which machine says none.
    #[arg(long)]
    pub(super) stranger: bool,
    #[command(flatten)]
    pub(super) laying: super::laying::Outlives,
    /// The command and its arguments, after `--`.
    #[arg(last = true, required = true)]
    pub(super) command: Vec<String>,
}

/// Why the run `asked` is asked of no node, where it is a stranger's
/// and none is asked: the node at `socket` lists no machine that
/// says the words one goes through, of the machine the run names or
/// of any where it names none (`stranger::unasked`). A node from
/// before the word reads past it on a run and lists no such
/// machine, so it is asked no run it would run as the person's own.
/// A session's run asked of a worker socket `below` it is that
/// socket's to refuse, which reads no word it doesn't know.
pub(super) fn unasked_a_strangers(
    socket: &Path,
    below: Option<&Path>,
    asked: &Running,
) -> io::Result<Option<String>> {
    if !asked.stranger || (below.is_some() && sessions_machine(asked).is_some()) {
        return Ok(None);
    }
    match read_reply(Client::connect(socket)?.ask(&Request::Machines)?)? {
        Ok(Response::Machines(machines)) => {
            let named = stranger::named(&asked.work.needs);
            Ok(stranger::unasked(&machines, named))
        }
        Ok(other) => Err(io::Error::other(format!("the node answered {other:?}"))),
        Err(why) => Ok(Some(why)),
    }
}

/// The machine `asked` names where it is a run a machine's session
/// asks of the machine beside its own: one that needs that machine
/// and at most the cores it says, would rather nothing, may not
/// wait, says no time it lasts and names no folder, which is all a
/// node takes of a run on its worker socket. What it tolerates goes
/// with it ([`counted`]).
pub(super) fn sessions_machine(asked: &Running) -> Option<String> {
    let work = &asked.work;
    let plain =
        work.prefers.is_empty() && !work.may_wait && work.lasts.is_none() && asked.folder.is_none();
    match work.needs.as_slice() {
        [Need::Machine(machine)]
        | [Need::Machine(machine), Need::Cores(_)]
        | [Need::Cores(_), Need::Machine(machine)]
            if plain =>
        {
            Some(machine.clone())
        }
        _ => None,
    }
}

/// `ask`, a run as a worker socket takes one, saying the cores
/// `work` needs and each taint it tolerates: one that says neither
/// writes neither key, so a node from before them reads it as it
/// did, and one from before them refuses a run that says either
/// rather than run it counted as it was not asked.
pub(super) fn counted(mut ask: serde_json::Value, work: &Asked) -> serde_json::Value {
    let cores = work.needs.iter().find_map(|need| match need {
        Need::Cores(cores) => Some(*cores),
        _ => None,
    });
    if let Some(cores) = cores {
        ask["cores"] = serde_json::json!(cores);
    }
    if !work.tolerates.is_empty() {
        ask["tolerates"] = serde_json::json!(work.tolerates);
    }
    ask
}

/// The run `asked` on `machine` a session asks of its worker socket,
/// with what it says of cores and taints ([`counted`]), said a
/// stranger's where it is one.
pub(super) fn below(machine: &str, asked: &Running) -> serde_json::Value {
    let ask = serde_json::json!({"on": machine, "command": asked.command});
    marked(counted(ask, &asked.work), asked.stranger)
}

/// `ask`, a run as a worker socket takes one, said a stranger's
/// where it is one: any other writes no such key.
fn marked(mut ask: serde_json::Value, stranger: bool) -> serde_json::Value {
    if stranger {
        ask["stranger"] = serde_json::json!(true);
    }
    ask
}

/// Asks for the run `asked` at the commit `at` names, once, writing
/// what it writes as it comes, and ends as it ended: a run at a
/// commit names its one machine, so no other is asked after it. A
/// session with a worker socket `below` it asks that socket, as it
/// asks any run of a machine it names ([`sessions_machine`]): the
/// machine, the commit and the command, which is all that socket
/// takes of one. Any other asks the node at `socket`. A node from
/// before the word is said as that by either road.
pub(super) fn run_at_commit(
    socket: &Path,
    below: Option<&Path>,
    asked: Running,
    at: &str,
) -> io::Result<ExitCode> {
    let unasked = |why: String| {
        tell!("mycelium: {why}");
        Ok(ExitCode::from(DIDNT_RUN))
    };
    if let Some(worker) = below
        && let Some(machine) = sessions_machine(&asked)
    {
        return match at_commit::asked_below(&machine, at, &asked.command) {
            Ok(ask) => {
                let ask = marked(counted(ask, &asked.work), asked.stranger);
                run_below(worker, &ask, ("mycelium", "took a run at a commit"))
            }
            Err(why) => unasked(why),
        };
    }
    let stranger = asked.stranger.into();
    let run = match at_commit::asked(asked.work.into(), at, asked.command) {
        Ok(run) => Run { stranger, ..run },
        Err(why) => return unasked(why),
    };
    let says = |said: String| {
        tell!("mycelium: {}", at_commit::refused(taken::run_refused(said)));
    };
    let code = run_where_taken(run.work.clone(), |_| run_once(socket, &run), says)?;
    Ok(ExitCode::from(code))
}

/// Asks the node to run `command` where placement says `work` should go,
/// writing what it writes as it comes, and ends as it ended, or as
/// [`run_where_taken`] says where a machine turned it away. A worker machine's
/// session can't open the node's own socket, so a run that is a
/// session's ([`sessions_machine`]) asks the worker socket its node told it
/// for the realm it is held in, `below` ([`run_below`]); any other asks
/// `socket`, a refusal there said as [`taken::run_refused`] reads it.
/// A session's run that names the machine that socket says this is,
/// and is a command a child gives whole ([`here::a_childs`]), is run
/// here as this command's own child and asked of no node
/// ([`here::run_here`]).
pub(super) fn run_there(
    socket: &Path,
    below: Option<&Path>,
    asked: Running,
) -> io::Result<ExitCode> {
    if let Some(why) = unasked_a_strangers(socket, below, &asked)? {
        tell!("mycelium: {why}");
        return Ok(ExitCode::from(DIDNT_RUN));
    }
    let stranger = asked.stranger;
    if let Some(at) = asked.commit.clone() {
        return run_at_commit(socket, below, asked, &at);
    }
    if let Some(worker) = below
        && let Some(machine) = sessions_machine(&asked)
    {
        if asked.input {
            tell!("mycelium: {}", mycelium::run::fed::not_by_a_worker_socket());
            return Ok(ExitCode::from(DIDNT_RUN));
        }
        if here::a_childs(&asked) && here::machine_below(worker).as_deref() == Some(&*machine) {
            return here::run_here(asked.command);
        }
        let ask = self::below(&machine, &asked);
        return run_below(worker, &ask, ("mycelium", "took a run"));
    }
    let folder = said_within_home(asked.folder)?;
    let command = asked.command;
    if asked.input {
        return run_fed(socket, asked.work.into(), folder, (command, stranger));
    }
    let ask = |work: &Work| {
        let run = mycelium::run::asked(work.clone(), folder.clone(), command.clone());
        run_once(
            socket,
            &Run {
                stranger: stranger.into(),
                ..run
            },
        )
    };
    let code = run_where_taken(asked.work.into(), ask, taken::tells_run)?;
    Ok(ExitCode::from(code))
}

/// Asks the node for a run of `command`, as `run_there` asks one,
/// fed this command's standard input, which it reads whole first: one
/// longer than a run is fed is refused with nothing asked. It is
/// asked once, since its asker's input is read once: a run a machine
/// turned away ends so (`TURNED_AWAY`), for its asker to ask again,
/// as does one sent nowhere only for cores or memory busy now. It
/// is said a `stranger`'s where it is one.
pub(super) fn run_fed(
    socket: &Path,
    work: Work,
    folder: Option<PathBuf>,
    (command, stranger): (Vec<String>, bool),
) -> io::Result<ExitCode> {
    use mycelium::run::fed;
    let input = match fed::whole(io::stdin().lock())? {
        Ok(input) => input,
        Err(why) => {
            tell!("mycelium: {why}");
            return Ok(ExitCode::from(DIDNT_RUN));
        }
    };
    // Work that needs nothing is asked for once, whatever answers:
    // the run itself is asked with all its work needs.
    let once = Work {
        needs: Vec::new(),
        ..work.clone()
    };
    let run = fed::asked(work, folder, command, input.len() as u64);
    let stranger = stranger.into();
    let run = Request::Run(Run { stranger, ..run });
    let mut input = Some(input);
    let ask = |_: &Work| asked_once(socket, &run, input.take());
    let code = run_where_taken(once, ask, |said| {
        tell!("mycelium: {}", fed::refused(taken::run_refused(said)));
    })?;
    Ok(ExitCode::from(code))
}

/// What `mycelium run` ends with when its command couldn't run, as SSH
/// does.
pub(super) const DIDNT_RUN: u8 = 255;

/// What a run ends with when the machine it was sent to turned it away,
/// as a machine's queue does a run past its cores (sysexits'
/// `EX_TEMPFAIL`), and so what `mycelium run` ends with once every
/// machine that could take it has, or where the node sent it nowhere
/// only for cores taken now ([`node::CORES_TAKEN_NOW`]) or memory held
/// now ([`node::MEMORY_HELD_NOW`]).
pub(super) const TURNED_AWAY: u8 = 75;

/// How one asking of a run went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Went {
    /// It was sent to `machine`, and ended there with `code`.
    Ended { machine: String, code: u8 },
    /// The node sent it nowhere, saying why.
    Refused(String),
    /// No node could be asked, so no machine has it: the kind of fault
    /// and its words.
    Unanswered { kind: io::ErrorKind, why: String },
}

/// Asks for a run of `work` by `ask` until a machine takes it, and
/// answers what `mycelium run` ends with, telling `say` each machine
/// that turned it away. A run turned away ([`TURNED_AWAY`]) is asked
/// again, needing another machine than each that did, only where its
/// work needs cores or memory, since only such a run was sent where
/// they were free and goes on only to machines that say them free, and
/// needs no
/// machine by name, since one named has no second. It ends when a run
/// ends any other way, as the machine that ran it or couldn't ended
/// it; and turned away where the node, asked again, answers anything
/// but a machine that hasn't turned it away yet, in the node's words,
/// which may be of no machine at all, or can't be reached to be asked,
/// said with why. A run no machine turned away that the node sends
/// nowhere couldn't run, unless the node's words open by saying that
/// only the cores it needs are taken now ([`node::CORES_TAKEN_NOW`]) or
/// the memory it needs held now ([`node::MEMORY_HELD_NOW`]), which ends
/// it turned away too; and one whose first asking no node
/// could be reached for fails with that. An asking that fails once
/// the node was
/// asked fails with that whatever came before, since a machine may
/// have the run.
pub(super) fn run_where_taken(
    mut work: Work,
    mut ask: impl FnMut(&Work) -> io::Result<Went>,
    mut say: impl FnMut(String),
) -> io::Result<u8> {
    let named = |one: &Need| matches!(one, Need::Machine(_));
    let counted = |one: &Need| matches!(one, Need::Cores(_) | Need::Memory(_));
    let again = work.needs.iter().any(counted) && !work.needs.iter().any(named);
    let mut turned: Vec<String> = Vec::new();
    loop {
        let went = ask(&work)?;
        match went {
            // A node that sends it back where it was turned away is not
            // asked a third time. None is known to: one too old to read
            // the need refuses the whole request, and ends it below.
            Went::Ended { machine, code }
                if again && code == TURNED_AWAY && turned.contains(&machine) =>
            {
                say(format!(
                    "turned away by {}, and the node sent it to {machine} again",
                    turned.join(", ")
                ));
                return Ok(TURNED_AWAY);
            }
            Went::Ended { machine, code } if again && code == TURNED_AWAY => {
                say(format!(
                    "{machine} turned the run away; asking for another machine"
                ));
                work.needs.push(Need::Other(machine.clone()));
                turned.push(machine);
            }
            Went::Ended { code, .. } => return Ok(code),
            // Sent nowhere only for cores taken now, or memory held
            // now, as the node's words open by saying, it may be asked
            // again later, as a run a machine's queue turned away may.
            Went::Refused(why) if turned.is_empty() => {
                let later = [node::CORES_TAKEN_NOW, node::MEMORY_HELD_NOW]
                    .iter()
                    .any(|words| why.starts_with(words));
                say(why);
                return Ok(if later { TURNED_AWAY } else { DIDNT_RUN });
            }
            Went::Refused(why) => {
                say(format!(
                    "turned away by {}; asked again, the node answered: {why}",
                    turned.join(", ")
                ));
                return Ok(TURNED_AWAY);
            }
            Went::Unanswered { kind, why } if turned.is_empty() => {
                return Err(io::Error::new(kind, why));
            }
            // A machine's queue gave it 75, and that is still how it
            // ended: its asker may ask again later, as before any asking
            // again there was. No node was asked, so no machine has it.
            Went::Unanswered { why, .. } => {
                say(format!(
                    "turned away by {}; asked again, the node didn't answer: {why}",
                    turned.join(", ")
                ));
                return Ok(TURNED_AWAY);
            }
        }
    }
}
