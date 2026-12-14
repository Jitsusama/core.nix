//! Joel's own command for the safe word: which stops stand, and resuming
//! them.
//!
//! `pineapple`, or `pineapple stops`, says each stop standing: its id,
//! whether it is still in shadow, what it reaches, who said it and where.
//! After them it says what a stop on everything that stands no longer
//! holds still, what a stop paused here that couldn't be read, and
//! what may stand on another machine with no stop standing here for
//! it: a machine the daemon's notes say is still
//! owed a stop's resume or its end, and what of the stops given to
//! other machines went unread.
//! `pineapple resume <scope>` resumes the stops a scope names: `all`, a
//! stop's id, or one of its reaches as `stops` shows it, such as
//! `pr:owner/name#12` or `quest:ID`. Each record is marked resumed, never
//! removed, and the harness stops acting on it within a minute.
//!
//! Only Joel resumes, so `resume` refuses to run under pi: in an agent's
//! shell, under the host, or from a window's own `!`. Joel runs it at a
//! terminal of his own; the launcher's Resume asks `pineapple serve`,
//! which takes it only from his shell (src/serve.rs).
//!
//! `pineapple stop all` is Joel's own stop on everything, for a time no
//! agent may run, as through a demo, and is refused under pi too. Beside
//! the stop's record it pauses what the machine's pause plan names
//! (src/pause), here and on the machines named. Where it goes on to ask
//! mycelium it notes, as soon as it has taken its steps here and ahead
//! of what it asks, whether agents' timers and work here are stopped
//! and frozen. Then it says all of it in one line, and names each
//! session as it parks, for a minute, and any still mid-turn after it.
//! Resuming it, by `pineapple resume all` or the launcher's Resume,
//! undoes what it paused.
//!
//! `pineapple serve` is that daemon, as its service runs it: it serves
//! the stops, alerts and resume requests as Needs You's rows on its
//! socket, and knocks as each first appears. The harness
//! also refuses an agent's call to it before it starts, saying why; this
//! is the refusal a model can't argue with, since it is the program's.

use std::fs::File;
use std::io::{self, Write as _};
use std::os::fd::AsFd as _;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use pineapple::pause;
use pineapple::resume::{self, Standing};
use pineapple::serve::{self as serving, Serving};
use pineapple::vocabulary::Words;
use serde_json::{Value, json};
use terminal_kit::layout::{hung, spaced};
use terminal_kit::{Exit, Failure, Format, Help, flags};

/// How many parents up a process looks for pi, far past any real tree.
const DEEPEST: usize = 64;

/// How long each step of a stop is given, so one machine that doesn't
/// answer can't hold the rest up.
const STEP: Duration = Duration::from_secs(6);

/// How long a stop waits for its note that it holds here to be taken,
/// so an output that takes it within this has it before the stop's
/// records are synced and mycelium is asked, and one that takes
/// nothing holds the syncs and the asks back no longer.
const NOTED: Duration = Duration::from_secs(1);

/// How long a stop watches its sessions park.
const PARKING: Duration = Duration::from_secs(60);

/// How often it looks for one parked.
const LOOKED: Duration = Duration::from_millis(500);

/// The variables pi sets in every shell it starts.
const PI_SAYS: [&str; 3] = ["PI_SESSION_ID", "PI_BASH_CALL", "PI_HOST_CONVERSATION"];

/// What it says of itself, set as help and read by the check.
fn help() -> Help {
    Help::new(
        "pineapple",
        "lists the safe word's stops, and resumes them, for you alone, never an agent",
    )
    .example("pineapple", "the stops standing, the same as stops")
    .example("pineapple resume all", "resumes every stop")
    .example(
        "pineapple stop all",
        "stops every agent here and on the machines named",
    )
    .subcommand(
        Help::new("stops", "the stops standing, with what each reaches")
            .example("pineapple stops --json", "the same as pineapple.stops/1"),
    )
    .subcommand(
        Help::new(
            "resume",
            "resumes the stops a scope names; refused under pi",
        )
        .argument(
            "<scope>",
            "all, a stop's id, or a reach such as repo:owner/name",
        )
        .example(
            "pineapple resume pr:example/shop#12",
            "resumes the stop on that pull request",
        ),
    )
    .subcommand(
        Help::new(
            "stop",
            "stops every agent, as before a demo, until you resume; refused under pi",
        )
        .argument(
            "all",
            "every agent, here and on the machines the pause plan names",
        )
        .example(
            "pineapple stop all",
            "stops them, naming each session as it parks",
        ),
    )
    .subcommand(
        Help::new(
            "serve",
            "the daemon showing stops in the launcher, as its service runs it",
        )
        .option(
            "--socket PATH",
            "where it listens, unless systemd hands it one",
        )
        .option(
            "--vocabulary PATH",
            "the launcher's words.json, for its rows' words",
        )
        .option(
            "--notify-send PATH",
            "the program it knocks with; none, no notice",
        )
        .option(
            "--busctl PATH",
            "closes a notice once its stop is resumed or left",
        )
        .option(
            "--every MS",
            "how often it looks for a change; 2 s unless given",
        )
        .example(
            "pineapple serve --socket /run/user/1000/daemons/pineapple.sock",
            "serves until stopped",
        ),
    )
    .exit(
        Exit::Refused,
        "run under pi, where only Joel may stop all or resume",
    )
    .exit(Exit::Config, "stop all finds no pause plan on this machine")
    .exit(Exit::NotFound, "no stop standing is named by the scope")
    .exit(Exit::BadInput, "serve's vocabulary can't be read")
}

fn main() -> ExitCode {
    let help = help();
    let commands = help.command_names();
    terminal_kit::main(&help, env!("CARGO_PKG_VERSION"), |context| {
        let args: Vec<&str> = context.args.iter().map(String::as_str).collect();
        match args.as_slice() {
            [] | ["stops"] => stops(context),
            ["resume", scope] => resume(context, scope),
            ["stop", "all"] => stop_all(context),
            ["stop", ..] => Err(Failure::new(Exit::Usage, "stop takes all")
                .because("Joel's own stop is on everything")
                .try_this("pineapple stop all")),
            ["serve", rest @ ..] => serve(rest),
            ["resume"] => Err(Failure::new(Exit::Usage, "resume takes a scope")
                .because("it resumes only the stops the scope names")
                .try_this("pineapple stops")),
            ["stops" | "resume", extra, ..] => Err(Failure::new(
                Exit::Usage,
                format!("{extra} isn't taken here"),
            )
            .try_this("pineapple --help")),
            [word, ..] => Err(flags::unknown("command", word, &commands)),
        }
    })
}

fn state() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map_or_else(
            || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state"),
            PathBuf::from,
        )
        .join("pineapple")
}

fn folder() -> PathBuf {
    state().join("stops")
}

/// The machine's pause plan, which its config writes, or why there's
/// none: the file it would be read from, and why it wasn't.
fn plan() -> Result<pause::Plan, String> {
    let path = std::env::var_os("PINEAPPLE_PAUSE").map_or_else(
        || {
            std::env::var_os("XDG_CONFIG_HOME")
                .map_or_else(
                    || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"),
                    PathBuf::from,
                )
                .join("pineapple/pause.json")
        },
        PathBuf::from,
    );
    std::fs::read_to_string(&path)
        .map_err(|error| error.to_string())
        .and_then(|text| pause::Plan::from_json(&text))
        .map(|mut plan| {
            // A mycelium the config names but the machine lacks is none,
            // so a stop says plainly that it reached no other machine.
            plan.mycelium = plan.mycelium.filter(|path| path.exists());
            plan
        })
        .map_err(|why| format!("{}: {why}", path.to_string_lossy()))
}

/// That this machine has no pause plan, and `why`, as [`plan`] says it.
fn unplanned(why: String) -> Failure {
    Failure::new(Exit::Config, "this machine has no pause plan").because(why)
}

/// This machine's name, as its kernel says it, and where that
/// can't be read or is blank the words that stand for it. A kernel
/// never given a name says `(none)`, which is taken as its name.
fn host() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|name| name.trim().to_owned())
        .ok()
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| pause::THIS_MACHINE.to_owned())
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

/// Joel's stop on everything: where it goes on to ask mycelium, a note
/// as soon as it has taken its steps here, of whether agents here are
/// held; then its record and what it pauses, said in one line, then
/// each session named as it parks, for a minute at most.
fn stop_all(context: &terminal_kit::Context) -> Result<(), Failure> {
    if let Some(why) = under_pi() {
        return Err(Failure::new(Exit::Refused, "only Joel stops every agent")
            .because(why)
            .try_this("run it at a terminal of your own"));
    }
    if let Some(id) = pause::stands(&state()) {
        // The id is its record's, which another machine may have
        // written: said as the list of stops lays out a stop's words.
        let id = spaced(&id);
        return context
            .say(&format!(
                "a stop on everything already stands, by {id}; pineapple resume all ends it\n"
            ))
            .map_err(|error| couldnt_write(&error));
    }
    let plan = plan().map_err(unplanned)?;
    let at = now();
    let id = pause::id(at);
    let mut runs = pause::System { limit: STEP };
    let mut here = |failed: &[String]| {
        if let Some(line) = pause::here_first(&plan, &host(), failed) {
            let (mark, role) = if failed.is_empty() {
                ("done", "success")
            } else {
                ("caution", "warning")
            };
            note_apart(context, mark, role, &line);
        }
    };
    let took = pause::stop_told(&plan, &state(), &id, &host(), at, &mut runs, &mut here).map_err(
        |error| {
            Failure::new(Exit::Failed, pause::unwritten(&state(), &id)).because(error.to_string())
        },
    )?;
    let sessions = pause::sessions(&plan, &pause::recorded(&took), &mut runs);
    context
        .say(&format!("{}\n", pause::said("stopping", &took, sessions)))
        .map_err(|error| couldnt_write(&error))?;
    // Only this machine's parking is written here; another's parks there.
    let host = host();
    let here = pause::session_ids(&plan, &[host.as_str()], &mut runs);
    let named = watch_parking(context, &id, here.as_deref());
    let parked = named.len();
    let left = here.map_or(0, |ids| {
        ids.iter().filter(|one| !named.contains(one)).count()
    });
    let last = pause::last(parked, left, &host, &took);
    context.say(&last).map_err(|error| couldnt_write(&error))
}

/// Notes `words` on the error stream, drawn as the kit's `tell` draws a
/// note, waiting on the stream no longer than [`NOTED`]. A stop notes
/// while it holds the pause folder, with its records not yet synced
/// and mycelium not yet asked, and an output that takes nothing, as a
/// terminal whose output is held does, would hold all three for as
/// long. So a thread of its own writes the note,
/// which the stop waits on for [`NOTED`] and then leaves: it ends with
/// the command where the stream never takes it. It writes to a handle
/// of its own on the stream, since one left writing under the stream's
/// lock would hold the command's end, which takes that lock. A note the
/// stream refuses, or whose handle or thread the machine does, is
/// passed over. One left behind may land after the stop's own line on
/// a stream the two share, or cut where the command ends first. And a
/// terminal set to stop what writes to it from the background stops
/// the command whole at its note, folder held, until it is brought
/// forward: the wait bounds a stream that takes nothing, never one
/// that answers with a signal.
fn note_apart(context: &terminal_kit::Context, mark: &str, role: &str, words: &str) {
    let pen = &context.err;
    let drawn = format!(
        "{}{}\n",
        pen.marked(mark, role),
        pen.role("text", &hung(&spaced(words), pen.lead(), context.err_room))
    );
    let Ok(mut stream) = io::stderr().as_fd().try_clone_to_owned().map(File::from) else {
        return;
    };
    let (written, wrote) = mpsc::channel();
    // Refused a thread, what it would have run is dropped, its end of
    // the channel with it, and nothing is waited on.
    let _ = std::thread::Builder::new().spawn(move || {
        let _ = stream.write_all(drawn.as_bytes());
        let _ = written.send(());
    });
    let _ = wrote.recv_timeout(NOTED);
}

/// Names each session as the harness writes it parked for the stop `id`,
/// until every one of `sessions` has, or a minute has passed, and
/// answers those that parked.
fn watch_parking(
    context: &terminal_kit::Context,
    id: &str,
    sessions: Option<&[String]>,
) -> Vec<String> {
    let began = std::time::Instant::now();
    let mut named: Vec<String> = Vec::new();
    loop {
        for line in pineapple::record::read(&state().join("parked.jsonl")) {
            let Some(session) = line["session"].as_str() else {
                continue;
            };
            if line["stop"] == id && !named.iter().any(|one| one == session) {
                named.push(session.to_owned());
                // A session's name is whatever it was given, so what would
                // move Joel's terminal is left out of it.
                let shown: String = session.chars().filter(|c| !c.is_control()).collect();
                // A line not written to a closed terminal is no reason to
                // stop watching; the stop stands either way.
                let _ = context.say(&format!("  parked {shown}\n"));
            }
        }
        let all = sessions.is_some_and(|ids| ids.iter().all(|one| named.contains(one)));
        if all || began.elapsed() >= PARKING {
            return named;
        }
        std::thread::sleep(LOOKED);
    }
}

/// The daemon, from its flags, which serves until it's stopped.
fn serve(rest: &[&str]) -> Result<(), Failure> {
    const FLAGS: [&str; 5] = [
        "--socket",
        "--vocabulary",
        "--notify-send",
        "--busctl",
        "--every",
    ];
    let mut socket = None;
    let mut vocabulary = None;
    let mut notify = None;
    let mut busctl = None;
    let mut every = serving::EVERY;
    let mut args = rest.iter();
    while let Some(flag) = args.next() {
        let needs = || {
            Failure::new(Exit::Usage, format!("{flag} takes a value"))
                .try_this("pineapple serve --help")
        };
        match *flag {
            "--socket" => socket = Some(PathBuf::from(args.next().ok_or_else(needs)?)),
            "--vocabulary" => vocabulary = Some(PathBuf::from(args.next().ok_or_else(needs)?)),
            "--notify-send" => notify = Some(PathBuf::from(args.next().ok_or_else(needs)?)),
            "--busctl" => busctl = Some(PathBuf::from(args.next().ok_or_else(needs)?)),
            "--every" => {
                every = args
                    .next()
                    .and_then(|given| given.parse().ok())
                    .map(Duration::from_millis)
                    .ok_or_else(needs)?;
            }
            other => return Err(flags::unknown("option", other, &FLAGS)),
        }
    }
    let socket = socket
        .or_else(|| {
            std::env::var_os("XDG_RUNTIME_DIR")
                .map(|runtime| PathBuf::from(runtime).join("daemons/pineapple.sock"))
        })
        .ok_or_else(|| {
            Failure::new(
                Exit::Usage,
                "no --socket and no XDG_RUNTIME_DIR to listen in",
            )
        })?;
    let words = match vocabulary {
        None => Words::default(),
        Some(path) => std::fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|text| Words::from_vocabulary(&text).map_err(|error| error.to_string()))
            .map_err(|why| {
                Failure::new(Exit::BadInput, "couldn't read the vocabulary")
                    .because(format!("{}: {why}", path.display()))
            })?,
    };
    serving::serve(Serving {
        socket,
        state: state(),
        words,
        notify,
        busctl,
        every,
        // A machine with no plan serves on, refusing only Pause All Agents.
        pause: plan().ok(),
        host: host(),
    })
    .map_err(|error| Failure::new(Exit::Failed, "couldn't serve").because(error.to_string()))
}

fn stops(context: &terminal_kit::Context) -> Result<(), Failure> {
    // One read answers both the stops standing and what went unread
    // beside them, so no record is left out of one and read by the other.
    // What is said after them is read after it, by reads of its own
    // of the stops, of what they paused and of the daemon's notes, so
    // it may be a moment newer than the list above it: a stop resumed
    // between the two is listed as standing and said after as one
    // that doesn't read so, until the list is asked again.
    let (standing, unread) = resume::read(&folder());
    // A record that couldn't be read is among none of those standing,
    // and may stand: it is said after them, and after it what a stop
    // on everything that stands no longer holds still, what a stop
    // paused here that couldn't be read, and what may stand on other
    // machines with no stop standing here for it, which the list
    // would otherwise pass over in silence.
    let may_stand = may_stand(&unread);
    let beyond: Vec<String> = pause::typed::unfinished(&state())
        .into_iter()
        .chain(pause::typed::elsewhere(&state()))
        .collect();
    let stands = match (standing.is_empty(), &may_stand) {
        (true, None) if beyond.is_empty() => "no stop stands\n".to_owned(),
        // None here, and what follows says what is held still.
        (true, None) => "no stop stands here\n".to_owned(),
        (true, Some(_)) => "no stop that could be read stands\n".to_owned(),
        (false, _) => listed(&standing),
    };
    let beside: Vec<String> = may_stand.into_iter().chain(beyond).collect();
    let written = match context.format() {
        Format::Text => {
            // Each laid out as the list's own words from outside are.
            let mut said = stands;
            for line in &beside {
                said.push_str(&spaced(line));
                said.push('\n');
            }
            context.say(&said)
        }
        _ => answer_beside(
            context,
            &beside,
            &json!({
                "schema": "pineapple.stops/1",
                "stops": standing.iter().map(|stop| &stop.record).collect::<Vec<_>>(),
            }),
        ),
    };
    written.map_err(|error| couldnt_write(&error))
}

/// What is said of what a read of the stops left `unread`, among
/// which a stop may stand; nothing where it left nothing.
fn may_stand(unread: &resume::Unread) -> Option<String> {
    pause::typed::first_unread(&folder(), unread).map(|unread| pause::typed::unseen(&unread))
}

/// Answers a program `answer`, and notes `beside` it, in order, what
/// the answer has no word for: what a read of the stops left unread,
/// among which a stop may stand, and, after the list, what a stop
/// that stands no longer holds here still, what one paused here
/// that couldn't be read, and what may stand on other machines. A
/// word for any of them would be a wire word, so each
/// is a note on the error output, ahead of the answer: whoever reads
/// what the program said there hears of it. A note that can't be
/// written fails nothing, the answer least of all.
fn answer_beside(
    context: &terminal_kit::Context,
    beside: &[String],
    answer: &Value,
) -> io::Result<()> {
    for note in beside {
        let _ = context.tell("caution", "warning", note);
    }
    context.answer(answer)
}

/// The stops standing, for Joel's terminal. What a stop names came from
/// whoever said it, so each is laid out as the kit draws words from
/// outside, and none holding the terminal's own escapes can write to his
/// clipboard or draw over another stop.
fn listed(standing: &[Standing]) -> String {
    let field = |record: &Value, key: &str| {
        spaced(record.get(key).and_then(Value::as_str).unwrap_or_default())
    };
    let mut out = String::new();
    for stop in standing {
        let shadow = stop.record.get("shadow").and_then(Value::as_bool) != Some(false);
        out.push_str(&spaced(&stop.id));
        if shadow {
            out.push_str("  (noted only: nothing was stopped)");
        }
        out.push_str("\n  stops ");
        out.push_str(&spaced(&resume::reaches(&stop.record).join(", ")));
        out.push_str("\n  said by ");
        out.push_str(&field(&stop.record, "said_by"));
        out.push_str(", ");
        out.push_str(&field(&stop.record, "where"));
        out.push('\n');
    }
    out
}

fn resume(context: &terminal_kit::Context, scope: &str) -> Result<(), Failure> {
    if let Some(why) = under_pi() {
        return Err(Failure::new(Exit::Refused, "only Joel resumes a stop")
            .because(why)
            .try_this("run it at a terminal of your own"));
    }
    // The plan is read first: a stop on everything whose pause couldn't be
    // undone is left standing whole, rather than resumed with its agents'
    // work still frozen.
    let (plan, no_plan) = match plan() {
        Ok(plan) => (Some(plan), None),
        Err(why) if pause::stands(&state()).is_some() => return Err(unplanned(why)),
        Err(why) => (None, Some(why)),
    };
    let at = now();
    let resume::Resumed {
        ended: resumed,
        unkept,
        unread,
    } = resume::resume(&folder(), scope, at, "joel").map_err(|error| {
        Failure::new(Exit::Failed, "couldn't mark a stop resumed").because(error.to_string())
    })?;
    // Undone after the records, so what a stop paused is undone even when
    // its record was resumed some other way and its pause left standing.
    // A step the undo couldn't take, a record it couldn't mark undone
    // among them, is said below with the rest and fails nothing: the
    // daemon tries it again. The answer for a program names no step.
    let undone = match plan {
        Some(plan) => {
            let mut runs = pause::System { limit: STEP };
            pause::settle(&plan, &state(), &host(), at, &mut runs).map_err(|error| {
                Failure::new(Exit::Failed, "couldn't undo what a stop paused")
                    .because(error.to_string())
            })?
        }
        None => Vec::new(),
    };
    if resumed.is_empty() && undone.is_empty() {
        let kept = unkept.unwrap_or_else(|| {
            "the resume is still kept, so a stop of yours it names, said in Slack just \
             before it and heard late, stays resumed"
                .to_owned()
        });
        // The stop meant may be one that couldn't be read, which no
        // scope finds: that is said first, of the read the scope was
        // matched against, and listing the stops says it again, whole
        // where a terminal's width shortens its path here. Ahead of
        // it goes what a stop paused here that couldn't be read,
        // which nothing undoes, as listing the stops says too.
        let unread = pause::typed::first_unread(&folder(), &unread);
        let why = pause::typed::unfound_under(&state(), unread.as_deref(), kept);
        return Err(Failure::new(
            Exit::NotFound,
            format!("no stop standing is named by {scope}"),
        )
        .because(why)
        .try_this("pineapple stops"));
    }
    let written = match context.format() {
        Format::Text => {
            // What stops resumed still hold is read where nothing was
            // undone here. With a plan read, the undo above tries again
            // whatever a look's undo left, so that is where no plan
            // could be read, or where Joel's own stop on everything
            // stands still, under which no undo is taken.
            let left = if undone.is_empty() {
                pause::left(&state())
            } else {
                Vec::new()
            };
            let (stands, beside) = pause::typed::after(&state());
            let refused = pause::typed::refused_here(&folder(), &resumed);
            context.say(&pause::typed::line(&pause::typed::Typed {
                resumed: &resumed,
                undone: &undone,
                left: &left,
                unplanned: no_plan.as_deref(),
                refused: &refused,
                stands: stands.as_deref(),
                beside: &beside,
                unkept: unkept.as_deref(),
            }))
        }
        // Beside what the read the scope was matched against left
        // unread: a stop there is among none of those resumed.
        _ => answer_beside(
            context,
            may_stand(&unread).as_slice(),
            &json!({
                "schema": "pineapple.resumed/1",
                "resumed": resumed,
                "unkept": unkept,
            }),
        ),
    };
    written.map_err(|error| couldnt_write(&error))
}

fn couldnt_write(error: &std::io::Error) -> Failure {
    Failure::new(Exit::Failed, "couldn't write the answer").because(error.to_string())
}

/// Why this runs under pi, or none when it doesn't: what pi sets in the
/// shells it starts, the agents' own part of the user's manager, or pi
/// itself among this process's parents, which a shell can't hide.
fn under_pi() -> Option<String> {
    if let Some(var) = PI_SAYS.iter().find(|var| std::env::var_os(var).is_some()) {
        return Some(format!("{var} is set, as pi sets it in its shells"));
    }
    if let Some(why) = std::fs::read_to_string("/proc/self/cgroup")
        .ok()
        .and_then(|cgroup| pause::agents_cgroup(&cgroup))
    {
        return Some(why);
    }
    let mut pid = parent_of("self")?;
    for _ in 0..DEEPEST {
        if pid <= 1 {
            return None;
        }
        if is_pi(pid) {
            return Some(format!("process {pid}, a parent of this one, is pi"));
        }
        pid = parent_of(&pid.to_string())?;
    }
    None
}

fn parent_of(pid: &str) -> Option<u32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The name in parentheses may hold spaces, so read after its end.
    let after = &stat[stat.rfind(')')? + 1..];
    after.split_whitespace().nth(1)?.parse().ok()
}

fn is_pi(pid: u32) -> bool {
    let Ok(cmdline) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
        return false;
    };
    let words: Vec<String> = cmdline
        .split(|byte| *byte == 0)
        .map(|word| String::from_utf8_lossy(word).into_owned())
        .collect();
    let first = words.first().map(String::as_str).unwrap_or_default();
    first.rsplit('/').next() == Some("pi")
        || words
            .iter()
            .take(3)
            .any(|word| word.contains("pi-host") || word.contains("pi-coding-agent"))
}
