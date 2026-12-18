//! `mycelium run --lay` and `mycelium ran`: a run laid on the machine
//! that suits it, which outlives this command and its session, and an
//! ask of one laid before by the name its laying answered. Each is
//! asked as a run is: of this machine's node at its own socket, or,
//! from a session whose node runs as another account, at the worker
//! socket that node told it. The hidden `run-holder` is what a node
//! starts to hold one.

use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use mycelium::placement::{Need, Work};
use mycelium::run::fed::NAMES_NO_COMMAND;
use mycelium::run::laid;
use mycelium::wire::{Laid, OfLaid, Run};

use super::{
    DIDNT_RUN, Running, Went, run_below, run_once, run_where_taken, runtime, said_within_home,
    sessions_machine, taken,
};

/// What `mycelium run` takes to lay its run.
#[derive(clap::Args)]
pub(super) struct Outlives {
    /// Lays the run and ends at once: the machine holds it as it
    /// holds a session, so it outlives this command, the session
    /// that asked it and that machine's node starting again. This
    /// prints one line, `{"laid": NAME, "machine", "began_at"}`, and
    /// ends 0 once the machine holds it, or 75 where that machine
    /// holds 256 laid runs that all still run. What the run says is
    /// kept there, its newest 16 MiB; `mycelium ran NAME` reads how
    /// it ended and what it said, from any machine a link reaches it
    /// from. A node from before the option lays nothing. With
    /// `--stranger` the run begins in a scratch made for it alone,
    /// which its machine takes away once it ended, and a node from
    /// before a stranger's run could be laid lays nothing.
    #[arg(long, conflicts_with_all = ["input", "commit"])]
    pub(super) lay: bool,
    /// How many seconds a laid run may run before its machine ends
    /// it: 3600 unless said, 14400 at the most.
    #[arg(long, requires = "lay", value_name = "SECONDS")]
    life: Option<u64>,
    /// A word of your own to lay it under: laid again under the same
    /// word, by the same asker on the same machine, it answers the
    /// first's name and lays nothing, so an answer lost on its way
    /// costs no second run.
    #[arg(long, requires = "lay")]
    word: Option<String>,
}

/// What `mycelium ran` takes.
#[derive(clap::Args)]
pub(super) struct RanAsked {
    /// The run's name, as `mycelium run --lay` answered it.
    name: String,
    /// Waits for it to end before answering, `--within` seconds at
    /// the most, and ends 75 where it still runs then.
    #[arg(long)]
    wait: bool,
    /// How many seconds `--wait` waits: 600 unless said, 14400 at
    /// the most.
    #[arg(long, requires = "wait", value_name = "SECONDS")]
    within: Option<u64>,
    /// Prints what it said and is kept, its output and error as one,
    /// oldest first, in the one line's place, and says on standard
    /// error how many bytes of its start are kept no longer.
    #[arg(long)]
    output: bool,
    /// Ends it first, as its life would. Only who laid it, a session
    /// of the hypha it was laid for, and the person may.
    #[arg(long)]
    end: bool,
}

/// What the hidden `mycelium run-holder` takes.
#[derive(clap::Args)]
pub(super) struct Holding {
    /// The record its node wrote of the run it holds.
    #[arg(long)]
    record: PathBuf,
    /// The run's words, after `--`.
    #[arg(last = true, required = true)]
    words: Vec<String>,
}

/// What the command says where its node read no laying in a run.
const BEFORE_LAYING: &str = "this machine's node is from before a run could be laid, so it \
                             read a run that names no command and nothing was laid: it lays \
                             one once it runs a build that does";

/// What the command says where its node read no laying in a
/// stranger's run, which rides under a key of its own.
const BEFORE_A_STRANGERS: &str = "this machine's node is from before a stranger's run could \
                                  be laid, so it read a run that names no command and nothing \
                                  was laid: ask it without `--lay`, or of a machine whose \
                                  node is newer";

/// What the command says where its node read no ask of a laid run.
const BEFORE_ASKING: &str = "this machine's node is from before a run could be laid, so it \
                             read a run that names no command and nothing was asked: it \
                             answers once it runs a build that lays one";

/// Tells whoever ran the command what was `said` of its run: a
/// refusal a node from before laid runs makes as `before` says it,
/// and any other as `mycelium run` says one.
fn tells(said: String, before: &str) {
    if said.ends_with(NAMES_NO_COMMAND) {
        return mycelium::lines::tell(&format!("mycelium: {before}"));
    }
    taken::tells_run(said);
}

/// Lays `asked`, a run asked with `--lay`, and ends as its laying
/// did: asked of the worker socket `below` where it is a session's
/// run of one machine by name, and of the node at `socket` otherwise,
/// which is asked again of another machine where one that holds its
/// most turned it away, as any run a machine turned away is. A
/// stranger's is asked only where a machine says the words one
/// goes through, as any stranger's run is, and says so under the
/// key such a laying rides under.
pub(super) fn lay(socket: &Path, below: Option<&Path>, asked: Running) -> io::Result<ExitCode> {
    if let Some(why) = super::running::unasked_a_strangers(socket, below, &asked)? {
        mycelium::lines::tell(&format!("mycelium: {why}"));
        return Ok(ExitCode::from(DIDNT_RUN));
    }
    let stranger = asked.stranger.into();
    let laid = Laid {
        command: asked.command.clone(),
        life: asked.laying.life,
        word: asked.laying.word.clone(),
        stranger,
    };
    let (key, before) = if asked.stranger {
        ("laid_stranger", BEFORE_A_STRANGERS)
    } else {
        ("laid", BEFORE_LAYING)
    };
    if let Some(worker) = below
        && let Some(machine) = sessions_machine(&asked)
    {
        let ask = serde_json::json!({"on": machine, key: laid});
        let ask = super::running::counted(ask, &asked.work);
        return run_below(worker, &ask, ("mycelium", "laid a run"));
    }
    let folder = said_within_home(asked.folder)?;
    let ask = |work: &Work| {
        let run = Run {
            laid: Some(Box::new(laid.clone())),
            stranger,
            ..mycelium::run::asked(work.clone(), folder.clone(), Vec::new())
        };
        run_once(socket, &run)
    };
    let said = |said: String| tells(said, before);
    let code = run_where_taken(asked.work.into(), ask, said)?;
    Ok(ExitCode::from(code))
}

/// Asks of the run `asked` names and ends as the answer says: 0
/// where it ended 0, its own code where it ended otherwise, 3 while
/// it runs, 4 where nothing is kept under the name, 75 where its
/// machine is out of reach or its wait passed, and 255 where it was
/// refused, said with why. It is asked of the worker socket `below`
/// where this is a session's, and of the node at `socket` otherwise.
pub(super) fn ran(socket: &Path, below: Option<&Path>, asked: RanAsked) -> io::Result<ExitCode> {
    let Some((machine, _)) = laid::named(&asked.name) else {
        mycelium::lines::tell(&format!(
            "mycelium: {:?} is no laid run's name, which is its machine, a colon and sixteen \
             small letters, as `mycelium run --lay` answered it",
            asked.name
        ));
        return Ok(ExitCode::from(DIDNT_RUN));
    };
    let machine = machine.to_owned();
    let of = OfLaid {
        within: (asked.wait).then(|| asked.within.unwrap_or(laid::WAIT_UNSAID)),
        name: asked.name,
        output: asked.output,
        end: asked.end,
    };
    if let Some(worker) = below {
        let ask = serde_json::json!({"on": machine, "ran": of});
        return run_below(worker, &ask, ("mycelium", "answered of a laid run"));
    }
    let work = Work {
        needs: vec![Need::Machine(machine)],
        prefers: Vec::new(),
        tolerates: Vec::new(),
        may_wait: false,
        lasts: None,
        fence: None,
    };
    let run = Run {
        ran: Some(Box::new(of)),
        ..mycelium::run::asked(work, None, Vec::new())
    };
    Ok(ExitCode::from(match run_once(socket, &run)? {
        Went::Ended { code, .. } => code,
        Went::Refused(why) => {
            tells(why, BEFORE_ASKING);
            DIDNT_RUN
        }
        Went::Unanswered { kind, why } => return Err(io::Error::new(kind, why)),
    }))
}

/// Holds the laid run `holding` names until it ends, as the node
/// that laid it started this to.
pub(super) fn hold(holding: &Holding) -> io::Result<ExitCode> {
    let (says, stopped) = (laid::holder::says_once, mycelium::stop::stopped());
    runtime()?.block_on(laid::holder::hold(
        &holding.record,
        &holding.words,
        says,
        stopped,
    ))?;
    Ok(ExitCode::SUCCESS)
}
