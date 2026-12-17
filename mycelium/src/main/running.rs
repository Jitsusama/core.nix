//! `mycelium run`: what it takes, and a run asked at a commit, which
//! the one machine it names lays before it runs the command there
//! (`mycelium::run::at_commit`).

use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use mycelium::run::at_commit;

use super::asking::Asked;
use super::{DIDNT_RUN, run_once, run_where_taken, taken};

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
    /// The command and its arguments, after `--`.
    #[arg(last = true, required = true)]
    pub(super) command: Vec<String>,
}

/// Asks the node at `socket` for the run `asked` at the commit `at`
/// names, once, writing what it writes as it comes, and ends as it
/// ended: a run at a commit names its one machine, so no other is
/// asked after it. A session with a worker socket `below` it is told
/// that socket takes no such run, with nothing asked, and a node
/// from before the word is said as that.
pub(super) fn run_at_commit(
    socket: &Path,
    below: bool,
    asked: Running,
    at: &str,
) -> io::Result<ExitCode> {
    let asking = if below {
        Err(at_commit::not_by_a_worker_socket())
    } else {
        at_commit::asked(asked.work.into(), at, asked.command)
    };
    let run = match asking {
        Ok(run) => run,
        Err(why) => {
            tell!("mycelium: {why}");
            return Ok(ExitCode::from(DIDNT_RUN));
        }
    };
    let says = |said: String| {
        tell!("mycelium: {}", at_commit::refused(taken::run_refused(said)));
    };
    let code = run_where_taken(run.work.clone(), |_| run_once(socket, &run), says)?;
    Ok(ExitCode::from(code))
}
