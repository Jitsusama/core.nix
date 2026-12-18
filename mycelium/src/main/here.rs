//! `mycelium run` naming the machine its asker is on, asked by a
//! session on a worker machine: the command runs there as this
//! command's own child, and its node is asked no run.
//!
//! A worker machine's node runs nothing on its own machine for a
//! session it holds: it refuses such a run, told that its session
//! runs a command there itself, and counts it among what a session
//! there is refused that one on a machine made for the person is
//! given, which names its own machine and has the command run. A
//! refusal cost its asker a turn. So where a run is a command and
//! nothing a child can't give ([`a_childs`]), and the machine it
//! names is the one its worker socket says this is
//! ([`machine_below`]), this command is that child's parent: it runs
//! in the folder the command stands in, with its environment, in
//! whatever fence holds the session, and what it writes, how it ends
//! and how it is stopped are as a run's on another machine. No run
//! is recorded for it, since no node ran one.
//!
//! Anything else is asked of the node as it was, and refused there
//! as it was: a run that says cores, which a machine's door counts;
//! one at a commit, which a machine lays; a stranger's, which a
//! machine fences by its own words; one laid, which outlives its
//! asker and is asked after by name; one fed its asker's input; and
//! any run where the socket lists no machines, so this road adds no
//! way for a run to fail.

use std::io::{self, BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::ExitCode;

use mycelium::follow::ANSWERS_WITHIN;
use mycelium::placement::Need;
use mycelium::wire::{By, Request};
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::mpsc;

use super::{DIDNT_RUN, Running, run_said, runtime};

/// What names the session a command runs for, which a run here keeps
/// as this command has it.
const SESSION: &str = "PI_SESSION_ID";

/// Whether a child of this command gives the run `asked` whole: a
/// command, and no cores for a machine's door to count, no commit
/// for a machine to lay, no word that its code is a stranger's, no
/// input and no laying.
pub(super) fn a_childs(asked: &Running) -> bool {
    let counted = |need: &Need| matches!(need, Need::Cores(_));
    let more = asked.input || asked.stranger || asked.commit.is_some() || asked.laying.lay;
    !(more || asked.work.needs.iter().any(counted))
}

/// The machine this command runs on, as the worker socket at `worker`
/// says it: the first of the realm's machines its node lists there,
/// which is that node's own. Nothing where the socket lists none: it
/// can't be reached, refuses the ask, hangs up, takes longer than
/// [`ANSWERS_WITHIN`] over any piece of its answer, or says what is
/// no such list. Only that name is read of the answer, so a record
/// this build couldn't read whole still says it.
pub(super) fn machine_below(worker: &Path) -> Option<String> {
    let mut asking = UnixStream::connect(worker).ok()?;
    asking.set_read_timeout(Some(ANSWERS_WITHIN)).ok()?;
    asking.set_write_timeout(Some(ANSWERS_WITHIN)).ok()?;
    let mut ask = serde_json::to_string(&Request::Machines).ok()?;
    ask.push('\n');
    asking.write_all(ask.as_bytes()).ok()?;
    let mut answer = String::new();
    BufReader::new(&asking).read_line(&mut answer).ok()?;
    let said: serde_json::Value = serde_json::from_str(&answer).ok()?;
    said["Ok"]["Machines"][0]["name"]
        .as_str()
        .map(str::to_owned)
}

/// Runs `command` here, in the folder this command stands in and
/// with its environment, nothing on its input, writing what it
/// writes as it comes, and ends as it ended, as a run a node runs
/// does ([`mycelium::run::here`]): with its own code, as 128 and the
/// signal that ended it, or with [`DIDNT_RUN`], saying why, where
/// it couldn't start. Asked to stop, by an interrupt, a terminate or
/// a hangup, this stops it and all it started in its process group,
/// killing what outlives that by a run's grace, and then ends as 128
/// and that signal.
pub(super) fn run_here(command: Vec<String>) -> io::Result<ExitCode> {
    let folder = std::env::current_dir()?;
    let session = std::env::var(SESSION).ok();
    let code = runtime()?.block_on(async {
        let mut terminate = signal(SignalKind::terminate())?;
        let mut hangup = signal(SignalKind::hangup())?;
        let mut interrupt = signal(SignalKind::interrupt())?;
        let (says, mut said) = mpsc::channel(mycelium::run::BACKLOG);
        let run = mycelium::run::here(command, folder, session, By::Person, says);
        let run = tokio::spawn(run);
        let stopped = loop {
            let ran = tokio::select! {
                ran = said.recv() => ran,
                _ = terminate.recv() => break SignalKind::terminate(),
                _ = hangup.recv() => break SignalKind::hangup(),
                _ = interrupt.recv() => break SignalKind::interrupt(),
            };
            let Some(ran) = ran else {
                // It says how it ended before it lets go, so one that
                // let go without is a run whose task failed.
                run.await.map_err(io::Error::other)?;
                return Ok(DIDNT_RUN);
            };
            if let Some(code) = run_said(Some(ran))? {
                return Ok(code);
            }
        };
        // Letting go of what it says stops it, as a reader that lets
        // go of a run on another machine does.
        drop(said);
        run.await.map_err(io::Error::other)?;
        Ok::<_, io::Error>(u8::try_from(128 + stopped.as_raw_value()).unwrap_or(DIDNT_RUN))
    })?;
    Ok(ExitCode::from(code))
}
