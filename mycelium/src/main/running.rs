//! `mycelium run`: what it takes, a run asked at a commit, which
//! the one machine it names lays before it runs the command there
//! (`mycelium::run::at_commit`), a run fed its asker's input, and a
//! stranger's run, asked only where a machine says the words one
//! goes through (`mycelium::run::stranger`).

use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use mycelium::client::Client;
use mycelium::placement::Work;
use mycelium::run::{at_commit, stranger};
use mycelium::wire::{Request, Response, Run};

use super::asking::Asked;
use super::{
    DIDNT_RUN, asked_once, read_reply, run_below, run_once, run_where_taken, sessions_machine,
    taken,
};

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

/// The run of `command` on `machine` a session asks of its worker
/// socket, said a stranger's where it is one.
pub(super) fn below(machine: &str, command: &[String], stranger: bool) -> serde_json::Value {
    marked(
        serde_json::json!({"on": machine, "command": command}),
        stranger,
    )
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
                let ask = marked(ask, asked.stranger);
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
