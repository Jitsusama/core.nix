//! update-to-main's command (src/lib.rs says what it's for).
//!
//! - `update-to-main serve --config FILE`: root's daemon, on the config's
//!   socket.
//! - `update-to-main ask [--at INPUT=COMMIT]... [--socket FILE]`: asks for
//!   an update and prints each line as it comes, as JSON. With `--at`, the
//!   followed input INPUT is built at COMMIT, by its full id, rather than
//!   at its main's head, and an input of an input is named by its path, as
//!   core/mycelium; each commit must be on its main, signed, and past
//!   what its lock pins and the machine last followed, and holds still
//!   judge it. `--at self=COMMIT` builds the flake's own repository at
//!   COMMIT rather than its main's head, once main is shown to hold it, so
//!   a switch builds the very commit a build made ahead of it was.
//!   Otherwise it's as `ask`. It exits 0 when the machine runs main
//!   or already did, 1 when the update failed, 77 when it was refused and
//!   69 when the daemon couldn't be asked or stopped answering.
//! - `update-to-main stop [--socket FILE]`: stops the update the daemon is
//!   fetching or building, one a hold was given for too, and prints what
//!   it did. A switch runs on.
//! - `update-to-main pause|resume [--socket FILE]`: refuses the
//!   follower's updates, stopping one it alone asked for, until resumed,
//!   while a person's ask still updates; and `update-to-main
//!   hold|lift COMMIT [--socket FILE]` refuses any main holding the
//!   commit, by its full id, until lifted (src/held.rs). Each prints what
//!   holds now, and exits 0, or 77 when the daemon refused the ask.
//! - `update-to-main follow [--config FILE] [--every SECONDS]`: an
//!   account's service that asks whenever main moves (src/follow.rs), and
//!   at least every SECONDS, 600 unless given. Once the system's path
//!   holds another update-to-main, it starts that one in its place, in the
//!   same process. A config it can't read it waits out, looking again
//!   every half minute, since a switch writes a newer one's config first.
//! - `update-to-main clear --system PATH [--config FILE] [--held SECONDS]`:
//!   whether the follower's switch to PATH may go now (`busy::clear`):
//!   0 when it may, 75 with why when it would wait.
//! - `update-to-main job FOLDER`: a job the daemon starts in an account's
//!   login session on a Mac, running the command written in FOLDER
//!   (src/session.rs). Root reads how the command ended from the folder;
//!   the job itself ends 0, or 1 when its command didn't.
//!
//! Each takes the terminal kit's shape, its help its own (`help()`).

use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use terminal_kit::{Exit, Failure, Help};
use update_to_main::config::Config;
use update_to_main::follow::{self, Answer, Follower, Look};
use update_to_main::follows::Followed;
use update_to_main::line::Line;
use update_to_main::tell::Told;
use update_to_main::{ask, busy, paused, serve, session};

/// Where the daemon listens unless the config says otherwise, so an asker
/// needn't be told.
const SOCKET: &str = if cfg!(target_os = "macos") {
    "/var/run/update-to-main.sock"
} else {
    "/run/update-to-main/ask.sock"
};

/// Where the module writes the config, which a follower reads too.
const CONFIG: &str = "/etc/update-to-main/config.json";

/// How often a follower asks at least, for a main it can't read cheaply.
const FOLLOW_EVERY: u64 = 600;

/// Where `--socket` says the daemon is, as each asking command takes it.
fn socketed(help: Help) -> Help {
    help.option("--socket FILE", "the daemon's, unless the usual")
        .exit(Exit::Unavailable, "the daemon couldn't be asked")
}

/// A command that asks the daemon to hold or let go, as `--help` says it.
fn holding(name: &str, about: &str, example: &str) -> Help {
    socketed(
        Help::new(name, about)
            .example(
                &format!("update-to-main {example}"),
                "and says what holds now",
            )
            .exit(Exit::Refused, "the daemon refused the ask"),
    )
}

/// What `update-to-main --help` says, and each command's own.
fn help() -> Help {
    Help::new("update-to-main", "updates this machine to its main")
        .example("update-to-main ask", "updates now, saying each step")
        .example("update-to-main stop", "stops the update under way")
        .subcommand(socketed(
            Help::new("ask", "asks for an update, saying each step")
                .example("update-to-main ask", "at main's head")
                .example(
                    "update-to-main ask --at core=COMMIT",
                    "one input at a commit on its main",
                )
                .example(
                    "update-to-main ask --at core=COMMIT --at core/mycelium=COMMIT",
                    "core and its own mycelium each at a commit",
                )
                .example(
                    "update-to-main ask --at self=COMMIT --at core=COMMIT",
                    "main itself and core each at a commit",
                )
                .example(
                    "update-to-main ask --at self=COMMIT --at system=PATH",
                    "switches to PATH, which a trusted builder says it built at main's COMMIT",
                )
                .option(
                    "--at INPUT=COMMIT",
                    "builds INPUT, or main itself as self, at COMMIT, once each",
                )
                .option(
                    "--at system=PATH",
                    "switches to PATH, signed by a trusted builder, building nothing; \
                     named beside self alone",
                )
                .exit(Exit::Failed, "the update failed")
                .exit(Exit::Refused, "the update was refused"),
        ))
        .subcommand(socketed(
            Help::new("stop", "stops the update being fetched or built")
                .example("update-to-main stop", "a switch under way runs on"),
        ))
        .subcommand(holding(
            "pause",
            "refuses the follower's updates until resumed",
            "pause",
        ))
        .subcommand(holding(
            "resume",
            "lets the follower update again",
            "resume",
        ))
        .subcommand(
            holding("hold", "refuses any main holding a commit", "hold COMMIT")
                .argument("<commit>", "its full id"),
        )
        .subcommand(
            holding("lift", "lets a held commit through again", "lift COMMIT")
                .argument("<commit>", "its full id"),
        )
        .subcommand(
            Help::new("serve", "root's daemon, on the config's socket")
                .example("update-to-main serve --config FILE", "as its unit runs it")
                .option("--config FILE", "what it serves by")
                .exit(Exit::Failed, "it couldn't serve")
                .exit(Exit::Config, "its config couldn't be read"),
        )
        .subcommand(
            Help::new("follow", "asks for an update whenever main moves")
                .example("update-to-main follow", "as an account's service")
                .option("--config FILE", "the system's, unless given")
                .option("--every SECONDS", "asks at least this often, 600")
                .exit(
                    Exit::Failed,
                    "a newer update-to-main couldn't start in its place",
                ),
        )
        .subcommand(
            Help::new("clear", "whether the follower's switch may go now")
                .example("update-to-main clear --system PATH", "before its copy")
                .option("--system PATH", "the system that would switch")
                .option("--config FILE", "the system's, unless given")
                .option("--held SECONDS", "how long it has waited, 0")
                .exit(Exit::TryAgain, "the switch would wait; said why")
                .exit(Exit::Config, "its config couldn't be read"),
        )
        .subcommand(
            Help::new("job", "runs a command in a Mac's login session")
                .example("update-to-main job FOLDER", "as launchd starts it")
                .argument("<folder>", "the command, and where it ends")
                .exit(Exit::Failed, "its command didn't succeed")
                .unlisted(),
        )
}

/// The words a command was given that it doesn't take.
fn unasked(command: &str) -> Failure {
    Failure::new(
        Exit::Usage,
        format!("update-to-main {command} doesn't take those words"),
    )
    .try_this(format!("update-to-main {command} --help"))
}

/// Why the daemon couldn't be asked, as the kit says a failure.
fn unanswered(socket: &Path, e: &std::io::Error) -> Failure {
    let failure = Failure::new(Exit::Unavailable, "the daemon couldn't be asked");
    match ask::unanswered(socket, e) {
        Line::Refused { why, .. } => failure.because(why),
        _ => failure.because(e.to_string()),
    }
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        run(&context.args)
    })
}

/// The command these words name, run.
fn run(args: &[String]) -> Result<(), Failure> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["serve", "--config", file] => {
            let config = Config::read(&PathBuf::from(file)).map_err(|e| {
                Failure::new(Exit::Config, "its config couldn't be read").because(e)
            })?;
            serve::serve(config)
                .map_err(|e| Failure::new(Exit::Failed, "it couldn't serve").because(e))
        }
        ["ask", rest @ ..] => {
            let (socket, at) = ask_args(rest)?;
            asked(socket, &at)
        }
        ["stop"] => stopped(Path::new(SOCKET)),
        ["stop", "--socket", file] => stopped(Path::new(file)),
        [how @ ("pause" | "resume")] => held(Path::new(SOCKET), how),
        [how @ ("pause" | "resume"), "--socket", file] => held(Path::new(file), how),
        [how @ ("hold" | "lift")] | [how @ ("hold" | "lift"), "--socket", _] => Err(Failure::new(
            Exit::Usage,
            format!("update-to-main {how} needs a commit"),
        )
        .try_this(format!("update-to-main {how} --help"))),
        [how @ ("hold" | "lift"), commit] => held(Path::new(SOCKET), &format!("{how} {commit}")),
        [how @ ("hold" | "lift"), commit, "--socket", file] => {
            held(Path::new(file), &format!("{how} {commit}"))
        }
        ["follow", rest @ ..] => {
            let (config, every) = follow_args(rest).ok_or_else(|| unasked("follow"))?;
            followed(&config, Duration::from_secs(every))
        }
        ["clear", rest @ ..] => {
            let (config, system, held) = clear_args(rest).ok_or_else(|| unasked("clear"))?;
            cleared(&config, &system, Duration::from_secs(held))
        }
        ["job", folder] => match session::job(Path::new(folder)) {
            0 => Ok(()),
            status => Err(Failure::new(
                Exit::Failed,
                format!("the job's command ended {status}"),
            )),
        },
        [command, ..] => Err(unasked(command)),
        [] => Err(Failure::new(Exit::Usage, "update-to-main needs a command")
            .try_this("update-to-main --help")),
    }
}

/// Each followed input an ask names, with the commit it's built at.
type Pins<'a> = Vec<(&'a str, &'a str)>;

/// Where `ask` asks, and the input and commit each of its `--at`s names,
/// from the words after it. A socket is named at most once.
fn ask_args<'a>(mut rest: &[&'a str]) -> Result<(&'a Path, Pins<'a>), Failure> {
    let (mut socket, mut at) = (None, Vec::new());
    loop {
        match rest {
            [] => return Ok((socket.unwrap_or(Path::new(SOCKET)), at)),
            ["--at", pair, more @ ..] => {
                at.push(at_args(pair)?);
                rest = more;
            }
            ["--socket", file, more @ ..] if socket.is_none() => {
                (socket, rest) = (Some(Path::new(*file)), more);
            }
            _ => return Err(unasked("ask")),
        }
    }
}

fn follow_args(mut rest: &[&str]) -> Option<(PathBuf, u64)> {
    let (mut config, mut every) = (PathBuf::from(CONFIG), FOLLOW_EVERY);
    loop {
        match rest {
            [] => return Some((config, every)),
            ["--config", file, more @ ..] => (config, rest) = (PathBuf::from(file), more),
            ["--every", seconds, more @ ..] => (every, rest) = (seconds.parse().ok()?, more),
            _ => return None,
        }
    }
}

/// The config, the system and the seconds held that `clear` names, from
/// the words after it; the system must be named.
fn clear_args(mut rest: &[&str]) -> Option<(PathBuf, PathBuf, u64)> {
    let (mut config, mut system, mut held) = (PathBuf::from(CONFIG), None, 0);
    loop {
        match rest {
            [] => return Some((config, system?, held)),
            ["--config", file, more @ ..] => (config, rest) = (PathBuf::from(file), more),
            ["--system", path, more @ ..] => (system, rest) = (Some(PathBuf::from(path)), more),
            ["--held", seconds, more @ ..] => (held, rest) = (seconds.parse().ok()?, more),
            _ => return None,
        }
    }
}

/// Says whether a switch to `system` the follower asked for may go now
/// (`busy::clear`), having waited `held`: done when it may, and not now,
/// with why, when it would wait.
fn cleared(file: &Path, system: &Path, held: Duration) -> Result<(), Failure> {
    let config = Config::read(file)
        .map_err(|e| Failure::new(Exit::Config, "its config couldn't be read").because(e))?;
    match busy::clear(&config.refuse_while, system, held) {
        None => Ok(()),
        Some(why) => Err(Failure::new(Exit::TryAgain, "the switch would wait").because(why)),
    }
}

/// Keeps what the machine `runs` in `file` for the next follower, when it
/// changed since what was `kept`. Not keeping it costs the next follower
/// only a minute's asks while the machine is loaded, so a write that fails
/// is told once and tried again only when what it runs changes, rather
/// than told at every look while the fault lasts.
fn keep_runs(file: Option<&Path>, runs: Option<&follow::Runs>, kept: &mut Option<follow::Runs>) {
    if let Some(file) = file
        && let Some(runs) = runs
        && kept.as_ref() != Some(runs)
    {
        match follow::keep_runs(file, runs) {
            Ok(()) => *kept = Some(runs.clone()),
            Err(why) => {
                eprintln!("update-to-main: couldn't keep what the machine runs: {why}");
                *kept = Some(runs.clone());
            }
        }
    }
}

/// Where the pause the follower told is kept for the next one, and what
/// was last kept there.
struct ToldFile {
    file: Option<PathBuf>,
    kept: Option<Told>,
}

impl ToldFile {
    /// The file beside the one for what the machine runs, read.
    fn beside(runs_file: Option<&Path>) -> Self {
        let file = runs_file.map(follow::told_file);
        let kept = file.as_deref().and_then(follow::kept_told);
        Self { file, kept }
    }

    /// Keeps the pause `told`, when it changed since what was kept. Not
    /// keeping it costs the next follower one notice told again, so a
    /// write that fails is said once and tried again only when what was
    /// told changes.
    fn keep(&mut self, told: Option<Told>) {
        if let Some(file) = &self.file
            && self.kept != told
        {
            if let Err(why) = follow::keep_told(file, told.as_ref()) {
                eprintln!("update-to-main: couldn't keep the pause it told: {why}");
            }
            self.kept = told;
        }
    }
}

/// Follows main until the system's path holds another update-to-main,
/// which it then starts in its place. The config is read again each time,
/// since a switch may change it, and one it can't read is waited out
/// rather than ended on: a switch writes a newer update-to-main's config
/// before the system's path holds it, and a follower that ended there
/// waited 30 seconds to start again, long enough for the switch to stop
/// it for good (switch 1036 on 18 November).
fn followed(file: &Path, every: Duration) -> Result<(), Failure> {
    let started = std::env::current_exe().and_then(fs::canonicalize).ok();
    // What the machine runs carries over from the follower before, so a
    // switch, a login or a boot doesn't bring back a minute's asks a
    // loaded machine refuses for what it runs.
    let runs_file = follow::runs_file();
    if runs_file.is_none() {
        eprintln!(
            "update-to-main: no home to keep what the machine runs in, so a follower started \
             again asks a loaded machine each minute until an ask ends, and tells a pause again"
        );
    }
    let mut kept = runs_file.as_deref().and_then(follow::kept_runs);
    let mut told_file = ToldFile::beside(runs_file.as_deref());
    let mut follower = Follower::knowing(kept.clone()).having_told(told_file.kept.clone());
    let mut unreadable = None;
    let mut unread = None;
    let mut unanswered = None;
    let mut built_elsewhere = Elsewhere::default();
    let mut seen = None;
    loop {
        let config = match Config::read(file) {
            Ok(config) => {
                unreadable = None;
                config
            }
            Err(e) => {
                if let Some(program) =
                    follow::newer(Config::program_in(file).as_deref(), started.as_deref())
                {
                    return started_in_place(&program);
                }
                // Said once until it changes, since a switch may take a
                // while to give the system its newer update-to-main.
                if unreadable.as_ref() != Some(&e) {
                    eprintln!("update-to-main: its config couldn't be read, so it waits: {e}");
                    unreadable = Some(e);
                }
                thread::sleep(follow::LOOK_EVERY);
                continue;
            }
        };
        if let Some(program) = follow::newer(config.program.as_deref(), started.as_deref()) {
            return started_in_place(&program);
        }
        follower.hosted(config.hosted.is_some());
        follower.only_asked(config.only_asked());
        follower.saw_system(follow::system(&config.profile));
        // Read each look, since a notice still to give is tried again
        // though main's heads can't be read, and a switch drops a pause's.
        follower.saw_profile(&config.profile, Instant::now());
        match follow::heads(&config, seen.as_ref()) {
            Ok(heads) => {
                unread = None;
                seen = Some(heads.clone());
                let ended = fs::read_to_string(&config.ended).unwrap_or_default();
                follower.saw_ended(&heads, &ended);
                follower.saw(follow::someone_here(), Instant::now());
                let elsewhere = config.built_elsewhere.is_some();
                let asking = match follower.look(&heads, &ended, Instant::now(), every, elsewhere) {
                    Some(look @ Look::Ask) => {
                        match built_elsewhere.asking(&config, &heads, follower.runs_heads(), look) {
                            Looked::Asks(at, asking) => Some((at, asking)),
                            Looked::Held | Looked::Nothing => None,
                        }
                    }
                    Some(look @ Look::Ahead) => {
                        if !paused::before_ahead(&config, &mut follower, &heads) {
                            built_elsewhere.ahead(&config, &mut follower, &heads, look);
                        }
                        None
                    }
                    None => None,
                };
                // Asked at the heads its system was built at, which may be
                // behind the look's (`follow::built_at`); a refusal is held
                // at the look's, where the command would be run again, and
                // one behind them by its path too, which the command names
                // again at each landing.
                if let Some((at, asking)) = asking {
                    say_asking(&at, &asking);
                    let system = asking.system().map(str::to_owned);
                    // Said like an answer's own ending, since otherwise an
                    // ask that never reached the daemon leaves no trace;
                    // once until it changes, since it's asked every minute.
                    let (ending, reached) = match heard(&config, &heads, asking) {
                        Ok(ending) => {
                            unanswered = None;
                            (ending, true)
                        }
                        Err(e) => {
                            let line = ask::unanswered(&config.socket, &e);
                            if unanswered.as_ref() != Some(&line) {
                                println!("{}", line.json());
                                unanswered = Some(line.clone());
                            }
                            (line, false)
                        }
                    };
                    if let Some(system) = &system {
                        built_elsewhere.answered(&heads, &at, system, reached.then_some(&ending));
                    }
                    answered(&config, &mut follower, heads, &at, &ending);
                }
                // Kept after any look, since someone else's update changes
                // what the machine runs too.
                keep_runs(runs_file.as_deref(), follower.runs(), &mut kept);
            }
            // Said once until it changes, since the host may be away a while.
            Err(why) if unread.as_ref() != Some(&why) => {
                eprintln!("update-to-main: {why}");
                unread = Some(why);
            }
            Err(_) => {}
        }
        // Each look, whether or not main's heads could be read or
        // anything asked, since a notice that couldn't be given is tried
        // again though nothing asks, and giving it needs no network.
        tell_any(&config, &mut follower, &mut told_file);
        thread::sleep(follow::LOOK_EVERY);
    }
}

/// What the follower asks at heads it would ask at.
enum Asking {
    /// The heads, built as the daemon builds them, as when no command for
    /// a system built elsewhere is set.
    Built,
    /// Main's commit and the system the command brought in.
    Elsewhere(Vec<(String, String)>),
}

impl Asking {
    /// The system built elsewhere this asks for, if any.
    fn system(&self) -> Option<&str> {
        let Asking::Elsewhere(at) = self else {
            return None;
        };
        at.iter()
            .find(|(name, _)| name == update_to_main::update::SYSTEM)
            .map(|(_, path)| path.as_str())
    }
}

/// What the follower knows of systems built elsewhere between its looks:
/// why it last asked nothing, said once until it changes, the system the
/// daemon last refused, held back a while, and how long its command held.
#[derive(Default)]
struct Elsewhere {
    unbuilt: Option<String>,
    refused: follow::Refused,
    held: follow::HeldAtTheAsk,
}

impl Elsewhere {
    /// Keeps how an ask at a look at `heads`, for `system` built at `at`,
    /// ended, where the daemon gave `ending`: only an ending it gave holds
    /// a system back, since one it never heard judged nothing. One behind
    /// the heads is held by its path too, since the command names it again
    /// at each landing.
    fn answered(&mut self, heads: &Followed, at: &Followed, system: &str, ending: Option<&Line>) {
        let now = Instant::now();
        self.refused.answered(heads, system, ending, now);
        if at != heads {
            self.refused.answered_behind(system, ending, now);
        }
    }

    /// Has a system built elsewhere at `heads` while a switch spaces the
    /// next ask, once at each heads, so the ask that follows finds it
    /// built; what it would ask is said and dropped until then. The
    /// command is told `look`, the follower's look ahead, so it may bring
    /// nothing in until the ask, which counts the heads as looked at
    /// ahead and is said once.
    fn ahead(&mut self, config: &Config, follower: &mut Follower, heads: &Followed, look: Look) {
        match self.asking(config, heads, follower.runs_heads(), look) {
            Looked::Asks(at, had) => {
                if follower.had_ahead(heads, &at) {
                    println!(
                        "{}",
                        update_to_main::stamped(&follow::had_ahead_at(&at, had.system()))
                    );
                }
            }
            Looked::Held => {
                if follower.held_ahead(heads) {
                    println!("{}", update_to_main::stamped(&follow::held_ahead_at(heads)));
                }
            }
            Looked::Nothing => {}
        }
    }

    /// What the follower asks at `heads`, and the heads it asks at, by
    /// the config's command for a system built elsewhere where it has
    /// one, or none while that command names no system there, so nothing
    /// is ever built here in its place. The system the command names is
    /// asked for at the heads it says it was built at, which may be
    /// behind `heads` (`follow::built_at`), unless they're `runs`, the
    /// heads the machine runs, or its last ask behind them is held back.
    /// While a system refused at these heads is held back the command
    /// isn't run, so its door isn't asked again either. The command is
    /// told `look`, and what it said is judged by the look
    /// (`Look::answer`).
    fn asking(
        &mut self,
        config: &Config,
        heads: &Followed,
        runs: Option<&Followed>,
        look: Look,
    ) -> Looked {
        let Some(said) = config.built_elsewhere.as_deref() else {
            return Looked::Asks(heads.clone(), Asking::Built);
        };
        let why = if let Some(why) = self.refused.holding(heads, Instant::now()) {
            why
        } else if !heads.contains_key(follow::MAIN) {
            follow::no_main()
        } else {
            let said = follow::built_elsewhere(said, heads, follow::BUILT_ELSEWHERE_WITHIN, look);
            match self.held.heard(look.answer(said), config) {
                Answer::Named(path) => match follow::built_at(heads, Path::new(&path), runs) {
                    Ok(built) => {
                        let held = if built == *heads {
                            None
                        } else {
                            self.refused.holding_behind(&path, Instant::now())
                        };
                        let waited = self.held.for_how_long(look, Instant::now());
                        match (held, follow::with_system(&built, &path, waited)) {
                            (Some(why), _) => why,
                            (None, Some(at)) => {
                                self.unbuilt = None;
                                self.held.asked(look);
                                return Looked::Asks(built, Asking::Elsewhere(at));
                            }
                            (None, None) => follow::no_main(),
                        }
                    }
                    Err(why) => why,
                },
                Answer::Held => {
                    self.unbuilt = None;
                    return Looked::Held;
                }
                Answer::Holds(why) | Answer::Unbuilt(why) => why,
            }
        };
        if self.unbuilt.as_ref() != Some(&why) {
            println!(
                "{}",
                update_to_main::stamped(&format!("asking nothing: {why}"))
            );
            self.unbuilt = Some(why);
        }
        Looked::Nothing
    }
}

/// What a look at main's heads came to.
enum Looked {
    /// What to ask, at the heads it asks at.
    Asks(Followed, Asking),
    /// Ahead, the command holds its system back for the ask.
    Held,
    /// Nothing to ask, for a why said once until it changes.
    Nothing,
}

/// Starts the system's newer update-to-main in this one's place, with the
/// same arguments and in the same process, so its service never stands
/// stopped between them for a switch to leave stopped. It returns only
/// when that couldn't be done, as a failure its service starts the newest
/// again after.
fn started_in_place(program: &Path) -> Result<(), Failure> {
    println!("the system holds another update-to-main; starting it in this one's place");
    let e = Command::new(program)
        .args(std::env::args_os().skip(1))
        .exec();
    Err(Failure::new(
        Exit::Failed,
        "the newer update-to-main couldn't start in its place",
    )
    .because(format!("{}: {e}", program.display())))
}

/// Gives the follower how its ask at a look at `heads`, for a system
/// built at `at`, ended, with what the machine runs and last ended
/// afterwards, and says when it now waits for a person.
fn answered(
    config: &Config,
    follower: &mut Follower,
    heads: Followed,
    at: &Followed,
    ending: &Line,
) {
    let ended = fs::read_to_string(&config.ended).unwrap_or_default();
    let system = follow::system(&config.profile);
    // Read again, since an ask may take a quarter of an hour, and a pause
    // isn't told inside a day of a switch someone made meanwhile.
    follower.saw_profile(&config.profile, Instant::now());
    let wall = follow::wall();
    if let Some(why) = follower.answered_at(heads, at, ending, &ended, system, Instant::now(), wall)
    {
        println!("stopped until someone asks by hand: {why}");
    }
}

/// Says what the follower asks at, stamped, since a Mac's log has no time
/// of its own: the heads, as cadence and to-do read the line by them, and
/// after them the system built elsewhere it asks for, if any.
fn say_asking(heads: &Followed, asking: &Asking) {
    println!(
        "{}",
        update_to_main::stamped(&follow::asking_at(heads, asking.system()))
    );
}

/// Asks for an update at `heads` and hears it to its ending, looking at
/// main meanwhile and stopping the update once it has long fetched heads
/// main has moved past (`follow::stale`), so the next ask fetches the new.
fn heard(config: &Config, heads: &Followed, asking: Asking) -> std::io::Result<Line> {
    let (told, lines) = mpsc::channel::<Line>();
    let socket = config.socket.clone();
    let asking = thread::spawn(move || {
        let mut hear = |line: &Line| {
            println!("{}", line.json());
            let _ = told.send(line.clone());
        };
        match asking {
            Asking::Built => ask::follow(&socket, &mut hear),
            Asking::Elsewhere(at) => {
                let pairs: Vec<(&str, &str)> = at
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.as_str()))
                    .collect();
                ask::follow_at(&socket, &pairs, &mut hear)
            }
        }
    });
    let (mut latest, mut since, mut stopped) = (None, Instant::now(), false);
    loop {
        match lines.recv_timeout(follow::LOOK_EVERY) {
            Ok(line) => {
                if latest.as_ref() != Some(&line) {
                    since = Instant::now();
                }
                latest = Some(line);
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if stopped {
                    continue;
                }
                let Ok(now) = follow::heads(config, Some(heads)) else {
                    continue;
                };
                if follow::stale(heads, &now, latest.as_ref(), since.elapsed()) {
                    println!("main moved past the heads this update builds; stopping it");
                    match ask::stop_for_newer(&config.socket) {
                        Ok(line) => println!("{}", line.json()),
                        Err(e) => eprintln!("update-to-main: stopping the update: {e}"),
                    }
                    stopped = true;
                }
            }
        }
    }
    asking
        .join()
        .unwrap_or_else(|_| Err(std::io::Error::other("the ask's thread panicked")))
}

/// Tells the person anything the follower has to tell, counting whether
/// it could be, and keeps the pause told for the follower after this one,
/// which a switch may start at any look.
fn tell_any(config: &Config, follower: &mut Follower, told_file: &mut ToldFile) {
    follower.tell(follow::wall(), |why| told(config, why));
    told_file.keep(follower.told_kept());
}

/// Tells the person why the machine can't update, with the command the
/// module gives, and says in the log when that couldn't be done. False
/// when the command failed, so it's tried again (`tell::Telling`); with
/// no command, the log is all there is, so it counts as told.
fn told(config: &Config, why: &str) -> bool {
    let Some([program, args @ ..]) = config.follower_tells.as_deref() else {
        // Kept in the log, since there's nobody to tell it to.
        println!("{}", update_to_main::stamped(&format!("untold: {why}")));
        return true;
    };
    match Command::new(program)
        .args(args)
        .arg(why)
        .stdin(Stdio::null())
        .status()
    {
        Ok(status) if status.success() => {
            println!("told: {why}");
            true
        }
        Ok(status) => {
            eprintln!(
                "update-to-main: telling that it can't update ended {status}, so untold: {why}"
            );
            false
        }
        Err(e) => {
            eprintln!("update-to-main: telling that it can't update: {e}, so untold: {why}");
            false
        }
    }
}

fn stopped(socket: &Path) -> Result<(), Failure> {
    let line = ask::stop(socket).map_err(|e| unanswered(socket, &e))?;
    println!("{}", line.json());
    Ok(())
}

fn held(socket: &Path, how: &str) -> Result<(), Failure> {
    match ask::once(socket, how) {
        Ok(Line::Refused { why, .. }) if update_to_main::held::says(&why) => {
            println!("{why}");
            Ok(())
        }
        Ok(line) => {
            Err(Failure::new(Exit::Refused, "the daemon refused the ask").because(line.json()))
        }
        Err(e) => Err(unanswered(socket, &e)),
    }
}

/// The input and commit `--at` names, as INPUT=COMMIT.
fn at_args(at: &str) -> Result<(&str, &str), Failure> {
    at.split_once('=')
        .filter(|(input, commit)| !input.is_empty() && !commit.is_empty())
        .ok_or_else(|| {
            Failure::new(Exit::Usage, format!("--at takes INPUT=COMMIT, not {at}"))
                .try_this("update-to-main ask --help")
        })
}

fn asked(socket: &Path, at: &[(&str, &str)]) -> Result<(), Failure> {
    let hear = &mut |line: &Line| println!("{}", line.json());
    let ending = if at.is_empty() {
        ask::ask(socket, hear)
    } else {
        ask::ask_at(socket, at, hear)
    };
    // Each line, the ending's too, is already said on stdout.
    match ending {
        Ok(Line::Done { .. } | Line::Unchanged { .. }) => Ok(()),
        Ok(Line::Failed { .. }) => Err(Failure::new(Exit::Failed, "the update failed")),
        Ok(Line::Refused { .. }) => Err(Failure::new(Exit::Refused, "the update was refused")),
        Ok(_) => Err(Failure::new(
            Exit::Unavailable,
            "the daemon stopped answering before the update ended",
        )),
        Err(e) => Err(unanswered(socket, &e)),
    }
}
