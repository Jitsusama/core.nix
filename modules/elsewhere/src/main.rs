//! Runs an agent's heavy job on whichever machine of the realm mycelium
//! places it, so one laptop doesn't carry the realm's work alone.
//!
//! On 15 November one machine's processor stayed over for hours while
//! another in its realm had room: agents' commands, test suites and model
//! checks, took 5.3 of its cores, and its builds a quarter of one. Builds
//! already go elsewhere through nix-offload; this is the same for the
//! commands that aren't builds.
//!
//! A job is sent only by its kind, opted in by name in the settings
//! (src/settings.rs): a kind names the programs its jobs may start, a
//! setup that puts them on the far machine's path, and what's brought
//! back. `elsewhere run KIND -- COMMAND` asks `mycelium place` where the
//! kind's work fits (src/room.rs), so one score weighs every machine's
//! load, and either becomes the command here or sends it by mycelium
//! alone (src/far.rs): its tracked files through the quest's handover,
//! the job through `mycelium run`, which fences an agent's run where it
//! lands. Its output and its code pass through untouched, so a caller
//! can't tell where it ran but by the line it says on stderr. When to run
//! a job is its caller's business, such as night-shift's turn; where is
//! this one's.
//!
//! A job that nothing is sent away for runs here, saying why: with no
//! quest named to carry it, or where mycelium places it here or on a
//! machine it may not send to, fits it nowhere or can't say. One placed
//! on a machine it may send to goes there or is refused, saying why, and
//! is never made here instead, whether it's outside a repository, past
//! what a shared folder carries, or not run far by mycelium, as it
//! refuses an agent's run on a machine that declares no way to fence one.
//! Placement sent it away because this machine was the worse place for
//! it, and whoever let it start on that word never gave it a turn here:
//! from 30 November to 2 December 2026, 56 checks placed on another
//! machine, which couldn't write them there, were made on the machine
//! they were sent from, unasked. `--here` makes it here.
//!
//! `where` says where a kind is placed, whoever asks and under whatever
//! quest: what lets a sent job start out of turn asks it from outside the
//! job's shell, and itself counts none sent whose session names no quest.
//! So of all that keeps a job from going, only a quest left unnamed is
//! settled before placement; anything else a caller couldn't know of is
//! refused once it's placed. Interrupted, `mycelium run` stops the far
//! job too.

mod commands;
mod far;
mod room;
mod settings;

use room::{Place, Why};
use serde_json::json;
use settings::{Kind, Settings};
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use terminal_kit::layout::{self, Row};
use terminal_kit::{Context, Exit, Failure, flags};

fn main() -> ExitCode {
    terminal_kit::main(&commands::help(), env!("CARGO_PKG_VERSION"), |context| {
        let args = &context.args;
        match args.first().map(String::as_str) {
            None | Some("kinds" | "kind") if args.len() <= 1 => kinds(context, &settings()?),
            None | Some("kinds" | "kind") => {
                Err(commands::wrongly(args, "kinds takes no more words"))
            }
            Some("where") if args.len() == 2 => {
                let settings = settings()?;
                let kind = named(&settings, &args[1])?;
                place_view(
                    context,
                    &args[1],
                    kind,
                    &place(&settings, kind, false, false),
                )
            }
            Some("where") => Err(commands::wrongly(args, "where takes one kind")),
            Some("run") => run(context, &settings()?),
            Some(other) => Err(flags::unknown("command", other, &["run", "where", "kinds"])
                .try_this("elsewhere --help")),
        }
    })
}

/// The settings, or none where no file is written yet.
fn settings() -> Result<Settings, Failure> {
    let var = |name| std::env::var(name).ok();
    let Some(file) = settings::file(var("XDG_CONFIG_HOME").as_deref(), var("HOME").as_deref())
    else {
        return Ok(Settings::default());
    };
    match fs::read_to_string(&file) {
        Ok(text) => settings::read(&text).map_err(|problem| {
            Failure::new(Exit::Config, format!("can't read {}", file.display()))
                .because(problem)
                .try_this("jitsusama.elsewhere in the machine's home-manager settings")
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(error) => Err(
            Failure::new(Exit::Config, format!("can't read {}", file.display()))
                .because(error.to_string()),
        ),
    }
}

fn named<'a>(settings: &'a Settings, name: &str) -> Result<&'a Kind, Failure> {
    settings.kinds.get(name).ok_or_else(|| {
        Failure::new(Exit::NotFound, format!("no kind of job is called {name}"))
            .because(if settings.kinds.is_empty() {
                "the settings name none".to_owned()
            } else {
                format!("the settings name {}", names(settings))
            })
            .try_this("elsewhere kinds")
    })
}

fn names(settings: &Settings) -> String {
    settings
        .kinds
        .keys()
        .cloned()
        .collect::<Vec<_>>()
        .join(", ")
}

/// This machine's name, as mycelium calls it: the host's, short.
fn here() -> String {
    // std links libc, so this comes from it.
    unsafe extern "C" {
        fn gethostname(name: *mut u8, len: usize) -> i32;
    }
    let mut buffer = [0u8; 256];
    // SAFETY: the buffer is as long as the length given, and gethostname
    // writes no further.
    if unsafe { gethostname(buffer.as_mut_ptr(), buffer.len()) } != 0 {
        return String::new();
    }
    let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    let name = String::from_utf8_lossy(&buffer[..end]);
    name.split('.').next().unwrap_or_default().to_owned()
}

/// Where a job of `kind` goes now: here when told to `stay`, the first
/// machine when told to `send`, otherwise wherever mycelium places it.
fn place(settings: &Settings, kind: &Kind, stay: bool, send: bool) -> Place {
    let told = |machine: Option<&String>| Place {
        machine: machine.cloned(),
        why: Why::Told,
    };
    if stay {
        return told(None);
    }
    // What it made couldn't come home, so it's made here, where it lands
    // as it's made, rather than refused.
    if let Some(odd) = kind.odd_brings_back() {
        return Place {
            machine: None,
            why: Why::CantComeHome(odd.to_owned()),
        };
    }
    if send && let Some(first) = settings.machines.first() {
        return told(Some(first));
    }
    let mut ask = Command::new(&settings.mycelium);
    ask.args(room::asking(
        &kind.needs,
        &holding(settings),
        kind.lasts.as_deref(),
    ));
    if let Some(realm) = &settings.realm {
        ask.args(["--realm", realm]);
    }
    let heard = ask
        .output()
        .map_err(|error| format!("{} didn't start: {error}", settings.mycelium))
        .and_then(|output| room::placement(&String::from_utf8_lossy(&output.stdout)));
    match heard {
        Ok(placement) => room::decide(&here(), &placement, &settings.machines),
        Err(problem) => Place {
            machine: None,
            why: Why::NotHeard(problem),
        },
    }
}

/// The quest whose handover carries a job from here: this session's, as
/// `PI_QUEST` names it, where that is a quest's id and nothing more.
fn quest() -> Option<String> {
    std::env::var("PI_QUEST")
        .ok()
        .filter(|quest| far::plain_quest(quest))
}

/// Whether this session names no quest at all: `PI_QUEST` unset or empty.
/// One it names wrongly isn't this, since its caller still counts it sent.
fn questless() -> bool {
    std::env::var_os("PI_QUEST").is_none_or(|quest| quest.is_empty())
}

/// The machines it may send to that already hold some of this session's
/// quest, as mycelium's ledger of it says: none with no quest, or where no
/// ledger is read.
fn holding(settings: &Settings) -> Vec<String> {
    let (Some(quest), Some(ledgers)) = (quest(), &settings.ledgers) else {
        return Vec::new();
    };
    fs::read_to_string(ledgers.join(format!("{quest}.json"))).map_or_else(
        |_| Vec::new(),
        |text| room::holders(&text, &settings.machines),
    )
}

/// Why a job goes where it goes, in words.
fn because(place: &Place) -> String {
    let here = here();
    match &place.why {
        Why::PlacedHere => format!("mycelium placed it on {here}"),
        Why::Placed => match &place.machine {
            Some(machine) => format!("mycelium placed it on {machine}"),
            None => "mycelium placed it".to_owned(),
        },
        Why::NotAllowed(machine) => {
            format!("mycelium placed it on {machine}, which it may not send to")
        }
        Why::Refused(misses) => format!("mycelium fits it nowhere: {misses}"),
        Why::NoMachines => "it may send to no machine".to_owned(),
        Why::NotHeard(problem) => format!("mycelium couldn't say: {problem}"),
        Why::Told => "as told".to_owned(),
        Why::CantComeHome(path) => {
            format!("its brings_back names {path}, which isn't a plain place in the job's folder")
        }
    }
}

fn kinds(context: &Context, settings: &Settings) -> Result<(), Failure> {
    let answer = json!({
        "schema": "elsewhere.kinds/1",
        "machines": settings.machines,
        "kinds": settings.kinds.iter().map(|(name, kind)| json!({
            "name": name,
            "description": kind.description,
            "programs": kind.programs,
        })).collect::<Vec<_>>(),
    });
    if context.format().is_json() {
        return context.answer(&answer).map_err(|error| written(&error));
    }
    if settings.kinds.is_empty() {
        println!("{}", context.out.voice("no kind of job is opted in"));
        return Ok(());
    }
    let rows: Vec<Row> = settings
        .kinds
        .iter()
        .map(|(name, kind)| {
            Row::named(name)
                .holding(&kind.description)
                .side(kind.programs.join(" · "))
        })
        .collect();
    let mut lines = vec![context.out.title(&format!(
        "sent to {}",
        if settings.machines.is_empty() {
            "no machine".to_owned()
        } else {
            settings.machines.join(" · ")
        }
    ))];
    lines.push(String::new());
    lines.extend(layout::list(&rows, &context.out, context.room));
    println!("{}", lines.join("\n"));
    Ok(())
}

fn place_view(context: &Context, name: &str, kind: &Kind, place: &Place) -> Result<(), Failure> {
    let answer = json!({
        "schema": "elsewhere.where/1",
        "kind": name,
        "machine": place.machine,
        "here": place.machine.is_none(),
        "because": place.why.word(),
        "programs": kind.programs,
    });
    if context.format().is_json() {
        return context.answer(&answer).map_err(|error| written(&error));
    }
    let goes = place.machine.clone().unwrap_or_else(|| "here".to_owned());
    let row = Row::named(name).holding(because(place)).side(goes);
    println!(
        "{}",
        layout::list(&[row], &context.out, context.room).join("\n")
    );
    Ok(())
}

fn written(error: &std::io::Error) -> Failure {
    Failure::new(Exit::Failed, "couldn't write the answer").because(error.to_string())
}

/// What `run` was asked.
#[derive(Debug, PartialEq)]
struct Asked {
    kind: String,
    here: bool,
    there: bool,
    command: Vec<String>,
}

fn parse(args: &[String]) -> Result<Asked, Failure> {
    let wrongly = |problem: &str| commands::wrongly(args, problem);
    let split = args
        .iter()
        .position(|arg| arg == "--")
        .ok_or_else(|| wrongly("elsewhere run takes the job's command after --"))?;
    let command = args[split + 1..].to_vec();
    if command.is_empty() {
        return Err(wrongly("no command after --"));
    }
    let mut asked = Asked {
        kind: String::new(),
        here: false,
        there: false,
        command,
    };
    for word in &args[1..split] {
        match word.as_str() {
            "--here" => asked.here = true,
            "--there" => asked.there = true,
            option if option.starts_with('-') => {
                return Err(flags::unknown("option", option, &["--here", "--there"])
                    .try_this("elsewhere run --help"));
            }
            kind if asked.kind.is_empty() => kind.clone_into(&mut asked.kind),
            extra => {
                return Err(wrongly(&format!(
                    "run takes one kind, not {} and {extra}",
                    asked.kind
                )));
            }
        }
    }
    if asked.kind.is_empty() {
        return Err(wrongly("run takes the job's kind before --"));
    }
    if asked.here && asked.there {
        return Err(wrongly("run takes --here or --there, not both"));
    }
    Ok(asked)
}

fn run(context: &Context, settings: &Settings) -> Result<(), Failure> {
    let args = &context.args;
    let asked = parse(args)?;
    let kind = named(settings, &asked.kind)?;
    let program = Path::new(&asked.command[0])
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    if !kind.programs.contains(&program) {
        return Err(Failure::new(
            Exit::Refused,
            format!("{} jobs don't start {program}", asked.kind),
        )
        .because(format!(
            "its settings let it start {}",
            kind.programs.join(", ")
        )));
    }
    if asked.there && settings.machines.is_empty() {
        return Err(Failure::new(Exit::Config, "there's no machine to send to")
            .try_this("jitsusama.elsewhere.machines in the machine's home-manager settings"));
    }
    // Told to keep it off this machine, it isn't made here instead.
    if asked.there
        && let Some(odd) = kind.odd_brings_back()
    {
        return Err(Failure::new(
            Exit::Config,
            format!(
                "{} can't be sent: what it made couldn't come home",
                asked.kind
            ),
        )
        .because(format!(
            "its brings_back names {odd}, which isn't a plain place in the job's folder"
        ))
        .try_this("the kind's brings_back, or --here"));
    }
    // With no quest named nothing carries it, and nothing let it start as
    // sent, so mycelium isn't asked for a placement only to turn it down.
    if !asked.here && !asked.there && questless() {
        eprintln!("{} runs here: {NO_QUEST}", asked.kind);
        return Err(here_now(&asked.command));
    }
    let place = place(settings, kind, asked.here, asked.there);
    let Some(machine) = &place.machine else {
        if place.why != Why::Told {
            eprintln!("{} runs here: {}", asked.kind, because(&place));
        }
        return Err(here_now(&asked.command));
    };
    eprintln!("{} runs on {machine}: {}", asked.kind, because(&place));
    let unsent = |exit, why: String| {
        Failure::new(
            exit,
            format!("{} couldn't be sent to {machine}", asked.kind),
        )
        .because(why)
    };
    match there(settings, kind, &asked, machine)? {
        Sent::Ended(0) => Ok(()),
        Sent::Ended(code) => Err(Failure::passed(
            code,
            format!("{} ended {code} on {machine}", asked.command[0]),
        )),
        // Placed there or told to send it, it isn't made here instead.
        Sent::Unsent(exit, why) => Err(unsent(exit, why).try_this("--here, to make it here")),
        Sent::Nowhere(why) => Err(unsent(Exit::Refused, why)),
    }
}

/// Becomes the job here, or says why it couldn't.
fn here_now(command: &[String]) -> Failure {
    let error = Command::new(&command[0]).args(&command[1..]).exec();
    Failure::new(Exit::Failed, format!("can't start {}", command[0])).because(error.to_string())
}

/// How a job sent away ended: with its code there, or kept from going,
/// why, and how it ends for it. Another try may pass where it ends
/// unavailable, as mycelium didn't carry it, or not now, as room was
/// short here or the far machine couldn't take its files; refused or
/// configured wrongly, another try meets the same again. Nowhere is
/// one kept from going by what would keep it from being made here too.
enum Sent {
    Ended(u8),
    Unsent(Exit, String),
    Nowhere(String),
}

/// Why a job with no quest named goes nowhere.
const NO_QUEST: &str = "no quest's handover is here to carry it";

/// Sends the job to `machine` by the quest's handover and `mycelium run`,
/// or says why it didn't go.
fn there(settings: &Settings, kind: &Kind, asked: &Asked, machine: &str) -> Result<Sent, Failure> {
    let Some(quest) = quest() else {
        let why = if questless() {
            NO_QUEST
        } else {
            "PI_QUEST names no quest's id, so no handover is here to carry it"
        };
        return Ok(Sent::Unsent(Exit::Config, why.to_owned()));
    };
    let folder = match std::env::current_dir() {
        Ok(folder) => folder,
        Err(error) => return Ok(unfoldered(&error)),
    };
    let gathered = far::root(kind, &folder)
        .and_then(|root| far::gathered(&root, kind).map(|files| (root, files)));
    let (root, files) = match gathered {
        Ok(gathered) => gathered,
        Err(why) => return Ok(Sent::Unsent(Exit::Refused, why)),
    };
    let within = folder
        .strip_prefix(&root)
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let id = format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos())
    );
    let Some(scratches) = far::scratches() else {
        return Ok(Sent::Unsent(
            Exit::Config,
            "neither XDG_CACHE_HOME nor HOME is absolute, so no quest's handover is here"
                .to_owned(),
        ));
    };
    let handover = scratches.join(&quest).join(far::HANDOVER);
    let cleared = far::spent::clear(&scratches, &handover, &here(), std::time::SystemTime::now());
    let gone = cleared.gone;
    if gone > 0 {
        let folders = if gone == 1 { "folder" } else { "folders" };
        eprintln!("cleared {gone} spent job {folders} from {quest}'s handover");
    }
    for (name, error) in &cleared.kept {
        let name = name.escape_debug();
        eprintln!("couldn't clear {name} from {quest}'s handover: {error}");
    }
    if cleared.linked {
        eprintln!("cleared nothing from {quest}'s handover, as it's reached through a link");
    }
    let job = Job {
        handover: handover.join(&id),
        scratch: scratches.join(&quest),
        quest,
        id,
        root,
        files,
        within,
        folder,
    };
    let sent = send(settings, kind, asked, machine, &job);
    // Whatever's left is spent once the job ends here; one that won't go
    // is no reason to fail a job that ran.
    let _ = fs::remove_dir_all(&job.handover);
    sent
}

/// A job on its way: the quest carrying it, its id there, the tree its
/// files are from and its folder within it, the quest's scratch, and
/// where in its handover it's left.
struct Job {
    quest: String,
    scratch: PathBuf,
    id: String,
    root: PathBuf,
    files: Vec<String>,
    within: PathBuf,
    folder: PathBuf,
    handover: PathBuf,
}

/// Leaves the job in the handover, shares the quest, runs the job by
/// mycelium and brings back what it made.
fn send(
    settings: &Settings,
    kind: &Kind,
    asked: &Asked,
    machine: &str,
    job: &Job,
) -> Result<Sent, Failure> {
    let (quest, id) = (job.quest.as_str(), job.id.as_str());
    let paths = job.files.iter().map(String::as_str);
    // Held until the job ends here, so no other run takes it for spent.
    let left = far::spent::owned(&job.handover, &here())
        .and_then(|held| far::left(&job.root, paths, &job.handover).map(|bytes| (held, bytes)));
    let (_held, bytes) = match left {
        Ok(left) => left,
        Err(error) => return Ok(unleft(&error)),
    };
    // Shared to the machine and waited for where both ends' mycelium can;
    // otherwise shared, and the far line waits for the files to cross.
    let within = crosses_within(bytes).to_string();
    let shared = mycelium(
        settings,
        &[
            "share", quest, "--to", machine, "--wait", "--within", &within,
        ],
    ) || mycelium(settings, &["share", quest]);
    if !shared {
        return Ok(Sent::Unsent(
            Exit::Unavailable,
            format!("mycelium couldn't share {quest}"),
        ));
    }
    let script = far::script(
        quest,
        id,
        bytes,
        &settings.scratch,
        &job.within,
        kind,
        &asked.command,
    );
    let need = format!("machine={machine}");
    let mut run = Command::new(&settings.mycelium);
    run.args(["run", "--need", &need]);
    if let Some(realm) = &settings.realm {
        run.args(["--realm", realm]);
    }
    // Started in the quest's scratch, which mycelium finds at the same
    // place under the far home: a strict fence there writes only the
    // folder a command starts in, and refuses to start one in the home.
    run.arg("--folder").arg(&job.scratch);
    let child = run
        .args(["--", "sh", "-c", &script])
        .stdout(std::process::Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => {
            return Ok(Sent::Unsent(
                Exit::Unavailable,
                format!("{} didn't start: {error}", settings.mycelium),
            ));
        }
    };
    let heard = child
        .stdout
        .take()
        .map_or(far::Heard::Nothing, |out| far::relay(out, id));
    let status = child.wait().map_err(|error| {
        Failure::new(Exit::Failed, "lost the far job").because(error.to_string())
    })?;
    let code = ended(status);
    if heard != far::Heard::Started {
        let (exit, why) = heard.unstarted();
        return Ok(Sent::Unsent(
            exit,
            format!("{machine} {why} before it started, ending {code}"),
        ));
    }
    let brought = far::bring_back(
        &job.handover,
        &job.folder,
        &kind.brings_back,
        far::CROSSES_WITHIN,
    );
    let Err(missed) = brought else {
        return Ok(Sent::Ended(code));
    };
    if code != 0 {
        eprintln!(
            "couldn't bring back what it made on {machine}: {}",
            missed.why()
        );
        return Ok(Sent::Ended(code));
    }
    // The job passed but its work never reached the folder, so it isn't
    // done here; made here, it would be.
    let what = match missed {
        far::Missed::Refused(_) => "was refused as it came home",
        far::Missed::Unlanded(_) => "couldn't land here",
        far::Missed::Roomless(_) => "found no room here",
        far::Missed::Lost(_) => "didn't come home",
    };
    Err(
        Failure::new(missed.exit(), format!("what it made on {machine} {what}"))
            .because(missed.why().to_owned())
            .try_this("--here, to make it here"),
    )
}

/// How a job whose folder can't be told ends: refused, rather than
/// failed, since 1 is the job's own failure and this one never started.
/// A folder that's gone as the job starts goes nowhere, since --here
/// would start the job in the same missing folder; one that's there and
/// can't be named, its parent closed, can still be made here.
fn unfoldered(error: &std::io::Error) -> Sent {
    if error.kind() == std::io::ErrorKind::NotFound {
        return Sent::Nowhere("the folder it was started in is gone".to_owned());
    }
    Sent::Unsent(
        Exit::Refused,
        format!("the folder it's in can't be told: {error}"),
    )
}

/// How a job that couldn't be left in the handover ends: not sent,
/// rather than failed, since 1 is the job's own failure and this one
/// never started. Not now for what another try may not meet: a disk here
/// with no room or that writes nothing, as a landing takes one
/// (`far::lasts`), or a file gone since its tree was gathered, which the
/// next gathering leaves out. Refused for the rest, a file that can't be
/// read or a handover that can't be made. A file that changed as it was
/// read, or a file or a folder on its way that became something else
/// since gathering, is refused among them, though a try may clear it,
/// since it's told by no kind of its own from one that never can go in.
fn unleft(error: &std::io::Error) -> Sent {
    let exit = if far::lasts(error) && error.kind() != std::io::ErrorKind::NotFound {
        Exit::Refused
    } else {
        Exit::TryAgain
    };
    Sent::Unsent(
        exit,
        format!("it couldn't be left in the quest's handover: {error}"),
    )
}

/// How many seconds to wait for a job's files of `bytes` in all to cross,
/// in a few archives, so by their size and not their number: a minute,
/// and a second for each MiB, under a third of the 3.4 MB a second one
/// archive crossed at on 22 November, and never less than mycelium's own
/// 120.
fn crosses_within(bytes: u64) -> u64 {
    (60 + (bytes >> 20)).max(120)
}

/// Whether mycelium, asked `words`, says yes.
fn mycelium(settings: &Settings, words: &[&str]) -> bool {
    let mut ask = Command::new(&settings.mycelium);
    ask.args(words);
    if let Some(realm) = &settings.realm {
        ask.args(["--realm", realm]);
    }
    ask.stdout(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// The code a process ended with, or 128 and the signal that ended it.
fn ended(status: std::process::ExitStatus) -> u8 {
    use std::os::unix::process::ExitStatusExt;
    match (status.code(), status.signal()) {
        (Some(code), _) => u8::try_from(code).unwrap_or(1),
        (None, signal) => 128u8.saturating_add(
            signal
                .and_then(|signal| u8::try_from(signal).ok())
                .unwrap_or(0),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::{Sent, crosses_within, far, unfoldered, unleft};
    use std::io::{Error, ErrorKind};
    use terminal_kit::Exit;

    #[test]
    fn a_job_that_couldn_t_be_left_asks_for_another_try_only_where_one_may_pass() {
        // Each as the archive makes it: the kind kept, the words its own.
        for (kind, ends) in [
            (ErrorKind::StorageFull, Exit::TryAgain),
            (ErrorKind::QuotaExceeded, Exit::TryAgain),
            (ErrorKind::ReadOnlyFilesystem, Exit::TryAgain),
            (ErrorKind::NotFound, Exit::TryAgain),
            (ErrorKind::PermissionDenied, Exit::Refused),
            (ErrorKind::NotADirectory, Exit::Refused),
            (ErrorKind::InvalidData, Exit::Refused),
            (ErrorKind::Other, Exit::Refused),
        ] {
            let Sent::Unsent(exit, why) = unleft(&Error::new(kind, "a.tla can't go in")) else {
                panic!("a job that couldn't be left for {kind:?} was taken as sent");
            };
            assert_eq!(exit, ends, "{kind:?} ended otherwise");
            assert!(
                why.contains("couldn't be left in the quest's handover")
                    && why.contains("a.tla can't go in"),
                "{kind:?} didn't say what kept it from being left: {why}"
            );
        }
    }

    #[test]
    fn a_file_gone_since_its_tree_was_gathered_asks_for_another_try() {
        // Through the handover's own leaving, whose error's kind is all
        // that tells this from a file that can never go in.
        let root = std::env::temp_dir().join(format!("elsewhere-unleft-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let left = far::left(&root, ["gone.tla"], &root.join("job"));
        std::fs::remove_dir_all(&root).unwrap();
        let error = left.expect_err("a file that isn't there was left in the handover");
        assert!(
            error.kind() == ErrorKind::NotFound
                && error.to_string().contains("gone.tla can't go in"),
            "what kept it from being left wasn't the file that's gone: {error}"
        );
        let Sent::Unsent(exit, why) = unleft(&error) else {
            panic!("a job whose file is gone was taken as sent");
        };
        assert_eq!(
            exit,
            Exit::TryAgain,
            "a file gone since gathering, which the next gathering leaves out, didn't ask for \
             another try: {why}"
        );
    }

    #[test]
    fn only_a_folder_that_s_gone_is_refused_with_no_here_to_try() {
        let gone = Error::new(ErrorKind::NotFound, "No such file or directory");
        let Sent::Nowhere(why) = unfoldered(&gone) else {
            panic!("a job whose folder is gone was left to be pointed at --here");
        };
        assert_eq!(
            why, "the folder it was started in is gone",
            "it didn't say so plainly"
        );
        // Any other kind leaves the folder there, so the job can be made
        // in it: the first as a folder whose parent can't be searched is
        // read to be told on a Mac, which no run here has shown.
        for kind in [ErrorKind::PermissionDenied, ErrorKind::Other] {
            let Sent::Unsent(exit, why) = unfoldered(&Error::new(kind, "it's closed")) else {
                panic!("a job whose folder is there, {kind:?}, lost its --here to try");
            };
            assert_eq!(exit, Exit::Refused, "{kind:?} ended otherwise: {why}");
            assert!(
                why.contains("the folder it's in can't be told: it's closed"),
                "{kind:?} didn't say what kept it from going: {why}"
            );
        }
    }

    #[test]
    fn the_wait_for_files_to_cross_grows_with_their_size() {
        assert_eq!(crosses_within(10), 120, "never less than mycelium's own");
        assert_eq!(
            crosses_within(57_530_368),
            120,
            "a repository's copy, as crossed on 22 November"
        );
        assert_eq!(crosses_within(1 << 30), 1084, "the most a share carries");
    }
}
