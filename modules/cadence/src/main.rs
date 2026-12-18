//! cadence watches the delivery cycle from outside every session, so it
//! stays watched when the session keeping it fast dies, parks or loses its
//! model. Each `cadence tick`, run by a timer, reads the cycle's raw
//! records (core's merges, every switch update-to-main made,
//! the runs nix-offload sent, the net's round, the machine's pressure and
//! memory), writes the last hour's card to `card.txt` in its state folder,
//! and asks the watcher, by its mesh address, a question for each target
//! newly missed. It sends the card itself into no session: sent whole, it
//! filled the orchestrator's turn with lines no one there could act on
//! (the orchestrator, 29 November). When the watcher leaves a question unanswered for
//! twenty minutes, or is gone for ten, it asks that orchestrator instead,
//! once. Given no watcher, it writes the card alone.
//!
//! Given `--restart`, each tick first revives, before anything that needs
//! the network: every orchestrator (each `--revive`, and any that
//! hears its own orchestration's group or that others name as theirs) and
//! every session of one whose pi died is started again on its own log, its window put back, and the
//! orchestrator told (revive.rs says which are left down).
//!
//! Given an orchestrator, each tick also wakes any session of an orchestrator's
//! idle twenty minutes with a next step, and tells the orchestrator of one
//! idle two hours, once for each idle spell and once a day only for a
//! step it was asked of (idle.rs), unless a pause
//! holds, as it holds the timer's hour (paused.rs), and
//! tells it and the unit's owner (by `--owner`, else the watcher) of any of
//! the account's units restarting in a loop, failed, or a daemon whose
//! socket reads signed out or doesn't answer, once for each spell
//! (units.rs). `cadence units [--at SECONDS]` says what that watch reads
//! and would tell, sending nothing; at a moment past, from the journal.
//! A machine gone down while it holds work is told Joel by a notice, and
//! the orchestrator by a finding (watch/down.rs; its journal and down.json).
//!
//! `cadence day`, run each evening by a timer of its own, reads the day
//! just ended against the days before it and sends the orchestrator its note
//! (daily.rs). Each finding goes in its ledger and to the owner its key's
//! prefix names, or to the watcher (findings.rs).
//!
//! `cadence axes`, typed by Joel, shows the ten axes he holds the machine
//! to, each against its bar with its owner, and `cadence axes <axis>`
//! steps into one (axes.rs). `cadence axes --served WORDS` prints them as
//! the launcher's Spec rows, for cadence-spec to serve (axes/spec.rs).
//!
//! `cadence review`, run each Friday evening by a timer, sends the week's
//! noise and blind spots to the addresses it's given (axes/review.rs).
//!
//! `cadence fan-out`, run each ten minutes by a timer, tells a lead
//! when something outside its sessions slows the sessions fanned out
//! under it: a room over, a seat not seated, an answer waited on
//! (`fan_out.rs`).
//!
//! `cadence --help`, and each command's, say what each takes
//! (commands.rs).
//!
//! Long because the tick's order, each record read before the next is
//! written, is the one thing every command shares, and its cases sit
//! beside it.

mod asking;
mod axes;
mod broke;
mod builders;
mod card;
mod clone;
mod commands;
mod daily;
mod day;
mod elsewhere;
mod fan_out;
mod findings;
mod gate;
mod health;
mod holders;
mod hour;
mod idle;
mod judge;
mod landed;
mod looks;
mod machine;
mod mesh;
mod net;
mod owe;
mod paused;
mod prebuild;
mod record;
mod records;
mod reverted;
mod revive;
mod said;
mod speed;
mod start;
mod stats;
mod unasked;
mod units;
mod unrun;
mod watch;
mod whole;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsString;
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use terminal_kit::{Context, Exit, Failure};

use whole::write_whole;

use asking::{State, To};
use mesh::{Mesh, Message};
use net::Round;
use watch::{Landing, Snapshot, down};

/// Cadence's own folder in the account's state folder, by name.
const OWN: &str = "cadence";
/// The address cadence's questions come from, which the measure of
/// claims of his rule reads its own asks back by.
const FROM: &str = "CADENCE";
/// Where a question of cadence's says its answer goes. No peer goes by
/// CADENCE, and since 30 November the mesh refuses a send to it, so the
/// answer goes to cadence's keeper, `KEEPER`. Cadence reads each by its
/// re from what the session sends, whoever it goes to: an alarm's ends
/// its watch, and a wake's counts as answered in collaboration.
const ANSWERS_GO: &str = "Send it to CFHSBM, cadence's keeper, with re set: cadence reads \
                          it by its re, whoever it goes to.";
/// Who keeps cadence: answers for its own measures and those no owner
/// takes, hears the cells' cause lines, and is asked when the loop's red
/// lines don't fall. Named here alone, so an address that moves is
/// changed in one place: the hour's own two went on naming holders
/// before. 1JQPPC kept it until its session ended; WCJQSG gave it to
/// CGFUHT on 28 November (4de8e8f7), whose ramus CFHSBM keeps it since
/// 18 December (CFHSBM 713eda93).
const KEEPER: &str = "CFHSBM";
/// The keepers before, whose addresses cells still send their cause
/// lines to, so those are heard as the keeper's own.
const KEEPERS_BEFORE: [&str; 2] = ["1JQPPC", "CGFUHT"];
/// Core's repository, which cadence keeps a bare clone of to read merges.
const CORE: &str = "https://github.com/Jitsusama/core.nix";
/// How far back the records are read, so the hour and the six hours a
/// merge may wait in are both covered.
const DAY: i64 = 86_400;

struct Args {
    watcher: Option<String>,
    orchestrator: Option<String>,
    restart: Option<String>,
    orchestrators: Vec<String>,
    skip: Vec<String>,
    owners: BTreeMap<String, String>,
    /// The realms whose other machines' updates are read.
    realms: Vec<String>,
}

fn main() -> ExitCode {
    terminal_kit::main(&commands::help(), env!("CARGO_PKG_VERSION"), asked)
}

/// Runs the command its first word names; the kit has refused any other.
fn asked(context: &Context) -> Result<(), Failure> {
    let Some((command, rest)) = context.args.split_first() else {
        return Err(Failure::new(Exit::Usage, "cadence takes a command")
            .because("it does only what one asks")
            .try_this("cadence --help"));
    };
    let rest = rest.iter().cloned();
    match command.as_str() {
        "tick" => run(&ticking(rest)?).map_err(failed),
        "idle" => idle::run(rest),
        "day" => day(rest),
        "units" => units_now(rest),
        "axes" => axes::run(rest, &context.out),
        "review" => axes::review::run(rest),
        "owe" => owe::run(rest, now_ms() / 1000),
        "hour" => hour::run(rest),
        "landed" => landed::run(context, rest),
        "fan-out" => fan_out::run(rest),
        _ => Err(Failure::new(Exit::Usage, "cadence takes its command first")
            .because(format!("{command} came before it"))
            .try_this("cadence --help")),
    }
}

/// A command asked wrongly, pointing at its own help.
fn wrongly(command: &str, what: impl Into<String>) -> Failure {
    Failure::new(Exit::Usage, what).try_this(format!("cadence {command} --help"))
}

/// A command that couldn't do what it was asked, saying why.
fn failed(err: impl Display) -> Failure {
    Failure::new(Exit::Failed, err.to_string())
}

/// Reads what `cadence tick` was asked.
fn ticking(mut args: impl Iterator<Item = String>) -> Result<Args, Failure> {
    let mut parsed = Args {
        watcher: None,
        orchestrator: None,
        restart: None,
        orchestrators: Vec::new(),
        skip: Vec::new(),
        owners: BTreeMap::new(),
        realms: Vec::new(),
    };
    while let Some(flag) = args.next() {
        let value = args.next();
        match (flag.as_str(), value) {
            ("--watcher", Some(v)) => parsed.watcher = Some(v),
            ("--orchestrator", Some(v)) => parsed.orchestrator = Some(v),
            ("--restart", Some(v)) => parsed.restart = Some(v),
            ("--revive", Some(v)) => parsed.orchestrators.push(v),
            ("--skip", Some(v)) => parsed.skip.push(v),
            ("--realm", Some(v)) => parsed.realms.push(v),
            ("--owner", Some(v)) if v.contains('=') => {
                parsed.owners.extend(hour::measures::owner_line(&v));
            }
            _ => {
                return Err(wrongly(
                    "tick",
                    format!("{flag} isn't a flag it takes, or has no value"),
                ));
            }
        }
    }
    Ok(parsed)
}

/// Says what the unit watch reads and would tell now, or at `--at`
/// from the journal alone, sending nothing and keeping nothing.
fn units_now(mut args: impl Iterator<Item = String>) -> Result<(), Failure> {
    let at = match (args.next().as_deref(), args.next()) {
        (None, _) => None,
        (Some("--at"), Some(v)) if v.parse::<i64>().is_ok() => v.parse().ok(),
        _ => return Err(wrongly("units", "--at takes a number of seconds")),
    };
    let now = now_ms() / 1000;
    let runtime = env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let read = units::read(at.unwrap_or(now), at.is_none(), runtime.as_deref());
    let tells = units::due(
        &read,
        &mut units::Told::default(),
        at.unwrap_or(now),
        units::last_error,
        clock,
    );
    println!(
        "{} restarts in fifteen minutes, {}, {} units failed, {} daemons asked",
        read.restarts.len(),
        units::retries_said(&read, at.unwrap_or(now)),
        read.failed.len(),
        read.daemons.len()
    );
    for tell in &tells {
        println!("{}", tell.text);
    }
    Ok(())
}

/// Reads the day just ended and tells whom it was asked to.
fn day(args: impl Iterator<Item = String>) -> Result<(), Failure> {
    let told = day_told(args).map_err(|why| wrongly("day", why))?;
    folders()
        .and_then(|(_, state_home, folder)| {
            daily::run(&folder, &state_home, &told, now_ms() / 1000)
        })
        .map_err(failed)
}

/// What the day is told by its flags. A `--rank` that names no rank or
/// covers nothing is said and passed over, so one bad rank in Joel's
/// order can't stop the day judging anything; it keeps its number, so
/// the ranks after it are said as he numbered them.
fn day_told(mut args: impl Iterator<Item = String>) -> Result<daily::Told, String> {
    let mut told = daily::Told::default();
    while let Some(flag) = args.next() {
        match (flag.as_str(), args.next()) {
            ("--orchestrator", Some(v)) => told.orchestrator = Some(v),
            ("--watcher", Some(v)) => told.watcher = Some(v),
            ("--owner", Some(v)) if v.contains('=') => {
                told.owners.extend(hour::measures::owner_line(&v));
            }
            // Each a rank of Joel's order, highest first, as given.
            ("--rank", Some(v)) => {
                let rank = findings::order::Rank::parse(&v).unwrap_or_else(|| {
                    eprintln!(
                        "cadence day: --rank {v} names no rank or covers nothing, so it \
                         ranks nothing"
                    );
                    findings::order::Rank::passed_over(&v)
                });
                told.order.push(rank);
            }
            _ => return Err(format!("{flag} isn't a flag it takes, or has no value")),
        }
    }
    Ok(told)
}

/// The account's state folder as `var`, the environment, names it:
/// `XDG_STATE_HOME`, or else `.local/state` in `HOME`; none where it
/// names neither. Cadence's own folder is [`OWN`] in it, and git is told
/// to look no higher than that ([`unasked::git`]), so the two read the
/// environment the one way.
///
/// An `XDG_STATE_HOME` that is empty or no absolute path is read as not
/// set, as the XDG base directory specification has it, and a `HOME`
/// that is no absolute path names no state folder. Taken as given,
/// either put cadence's folder under wherever cadence was started,
/// inside whatever repository that was, and named a folder git can't be
/// held below, as a ceiling is an absolute path.
fn state_home_by(var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let absolute = |name: &str| {
        var(name)
            .map(PathBuf::from)
            .filter(|named| named.is_absolute())
    };
    absolute("XDG_STATE_HOME").or_else(|| absolute("HOME").map(|home| home.join(".local/state")))
}

/// The account's home, its state folder, and cadence's own in it.
fn folders() -> io::Result<(PathBuf, PathBuf, PathBuf)> {
    let var = |name: &str| env::var_os(name);
    let home = PathBuf::from(var("HOME").ok_or_else(|| io::Error::other("no HOME"))?);
    let state_home =
        state_home_by(var).ok_or_else(|| io::Error::other("no HOME that is an absolute path"))?;
    let folder = state_home.join(OWN);
    fs::create_dir_all(&folder)?;
    Ok((home, state_home, folder))
}

fn run(args: &Args) -> io::Result<()> {
    let (home, state_home, folder) = folders()?;
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    let now = now_ms() / 1000;
    let data_home =
        env::var_os("XDG_DATA_HOME").map_or_else(|| home.join(".local/share"), PathBuf::from);
    let quests = data_home.join("pi/agentic-harness.pi/quest-workflow/quests");
    if let (Some(restart), Some(orchestrator)) = (&args.restart, &args.orchestrator) {
        let reviving = start::Reviving {
            orchestrator: orchestrator.clone(),
            watcher: args.watcher.clone(),
            orchestrators: args.orchestrators.clone(),
            skip: args.skip.clone(),
            restart: restart.clone(),
            quests: quests.clone(),
        };
        let send = |to: &str, intent: &str, text: String| mesh.send(&message(to, intent, text));
        // Reviving doesn't wait on the card: a fetch that fails mustn't
        // leave a died orchestrator down.
        // It says what it does in the journal as it does it.
        if let Err(err) = start::revive(&reviving, &mesh, &folder, now, &send) {
            eprintln!("cadence: reviving: {err}");
        }
    }
    if args.orchestrator.is_some() {
        // Like reviving, this doesn't wait on the card, and a line that
        // can't be sent mustn't keep the card from being written.
        let logs = env::var_os("PI_CODING_AGENT_DIR")
            .map_or_else(|| home.join(".pi/agent"), PathBuf::from)
            .join("sessions");
        let config = hour::config_home(&home, env::var_os("XDG_CONFIG_HOME"));
        idle::wake(&mesh, &config, &logs, &quests, &folder, now);
    }
    let journals = units::journal::tick(&folder, now, |asked| {
        let out = Command::new("journalctl")
            .args(asked)
            .output()
            .map_err(|err| format!("journalctl couldn't be run: {err}"))?;
        units::journal::answered(asked, out.status.code(), &out.stdout, &out.stderr)
    });
    if let Some(orchestrator) = &args.orchestrator
        && let Err(err) = tell_units(&mesh, &folder, orchestrator, args, &journals.restarts, now)
    {
        eprintln!("cadence: telling of broken units: {err}");
    }
    // Read once a tick for each use, within a deadline.
    let realms = &args.realms;
    let machines = down::machines(realms);
    if let Some(to) = &args.orchestrator
        && let Err(err) = down::run(&mesh, &folder, to, &args.owners, realms, &machines, now)
    {
        eprintln!("cadence: telling of machines down: {err}");
    }
    if let Some(watcher) = &args.watcher
        && let Err(err) = tell_reverted(&mesh, &state_home.join("net"), &folder, watcher, now)
    {
        eprintln!("cadence: telling of reverts: {err}");
    }
    // A clone that can't be kept ends the tick here as it did, once the
    // tell has gone with no main known.
    let core = kept_told_then_fetched(
        &mesh,
        &state_home,
        &folder,
        CORE,
        switcher(args).as_deref(),
        args.watcher.as_deref(),
        now,
    )?;
    let mut snapshot = gather(&core, &state_home, &mesh, args, &machines, &journals, now)?;
    let card = card::card(&snapshot, clock);
    write_whole(&folder.join("card.txt"), &card)?;

    let (Some(watcher), Some(orchestrator)) = (&args.watcher, &args.orchestrator) else {
        return Ok(());
    };
    let path = folder.join("state.json");
    let mut state: State = fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    for by in state.askers().map(str::to_owned).collect::<BTreeSet<_>>() {
        let answers = mesh.sent_by(&by).into_iter().filter_map(|m| m.re).collect();
        snapshot.answered_by.insert(by, answers);
    }
    for question in asking::tick(&snapshot, &mut state) {
        let (to, by) = question.to.addressed(&snapshot, watcher, orchestrator);
        let text = match question.to {
            To::Watcher | To::Switcher | To::Holder | To::Machine => {
                asked_to_answer(&question.text)
            }
            To::Orchestrator => question.text.clone(),
        };
        let message = message(to, question.to.intent(), text);
        mesh.send(&message)?;
        if let Some(key) = &question.key {
            state.asked_as(key, &message.id, now, &question.text, by);
        }
    }
    write_whole(&path, &serde_json::to_string_pretty(&state)?)
}

/// The net's holds from the `hold.json` in its folder `net`, said on
/// stderr where they went unread, so the journal dates each tick that
/// couldn't say whether main was held.
fn net_holds(net: &Path) -> records::NetHolds {
    let path = net.join("hold.json");
    let holds = records::NetHolds::read_from(&path, fs::read_to_string(&path));
    if let Some(why) = holds.unread() {
        eprintln!("cadence: the net's holds went unread: {why}");
    }
    holds
}

/// Who switches the machine: the owner of `cadence day`'s `switch.`
/// findings, as `--owner` names it, is asked of the tick's alarms only a
/// switch answers too.
fn switcher(args: &Args) -> Option<String> {
    findings::owner_of("switch.", &args.owners)
}

/// Tells each merge's owner that the net reverted it, that its Mac
/// checks went uncompared (unrun.rs), or that main is red on it with
/// nothing reverted (broke.rs), remembering in `reverted.json` which were
/// told.
fn tell_reverted(
    mesh: &Mesh,
    net: &Path,
    folder: &Path,
    watcher: &str,
    now: i64,
) -> io::Result<()> {
    let path = folder.join("reverted.json");
    let mut told = reverted::Told::read(&path)?;
    let findings = net.join("findings");
    let reverts = reverted::reverts(&findings, now - 3600);
    let unrun = unrun::unrun(&findings, now - 3600);
    let landings =
        fs::read_to_string(mesh.root.join("mesh-workflow/landings.json")).unwrap_or_default();
    let mut failed = None;
    let mut tells = reverted::due(&reverts, &landings, &mut told, now);
    tells.extend(unrun::due(&unrun, &landings, &mut told, now));
    let red = broke::breaks(&findings, now - 3600);
    tells.extend(broke::due(&red, &landings, &mut told, now));
    for tell in tells {
        // The owner is told as a finding, which it acts on in its next
        // turn, but for a red main, which no one mends while its breaker
        // sits idle, so that is asked; the watcher is asked, since only
        // it can find the owner.
        let sent = match &tell.to {
            Some(owner) if tell.asks => mesh.send(&message(owner, "question", tell.text)),
            Some(owner) => mesh.send(&message(owner, "finding", tell.text)),
            None => mesh.send(&message(watcher, "question", tell.text)),
        };
        if let Err(err) = sent {
            // Not told, so the next tick tells it again. The keys don't
            // overlap, since an unrun merge's starts "mac:" and a break's
            // "red:".
            told.reverts.remove(&tell.key);
            told.unrun.remove(&tell.key);
            told.broke.remove(&tell.key);
            failed = Some(err);
        }
    }
    write_whole(&path, &serde_json::to_string_pretty(&told)?)?;
    failed.map_or(Ok(()), Err)
}

/// Keeps core's clone in `folder` cadence's own ([`Core::kept_from`], made
/// from `origin` where none stands), then tells the `watcher`'s side of
/// the prebuild from it ([`tell_prebuild`]), and only then fetches it
/// ([`Core::fetch`]), giving the clone, or why it couldn't be kept. The
/// order is the point, both ways. The tell once read main in the clone's
/// folder ahead of the tick's sweep, so that read obeyed whatever a
/// session had laid in the clone since the last tick. And the fetch waits
/// for the tell: a prebuild failing is told with no main at all, and a
/// fetch that stalls mustn't hold that back, so main for the tell is a
/// tick old. A tell that fails is said to the journal and doesn't stop
/// the tick; a clone that can't be kept is told of with no main known.
///
/// What the tell still waits on is the keeping: the wait for the clone's
/// lock, and on a machine with no clone yet the making of one, which is
/// origin's whole history over the same link. Telling ahead of that asks
/// whether a clone stands before anything swept it, which is the clone's
/// own to say ([`clone::kept`]).
///
/// The clone is swept unless another holds its lock past the wait, when
/// it is read as it stands; the tell and the fetch read that one too.
/// The fetch follows the sweep by the tell's length, and what is laid in
/// the clone in between is obeyed, as in any gap between a sweep and
/// git's run.
fn kept_told_then_fetched(
    mesh: &Mesh,
    state_home: &Path,
    folder: &Path,
    origin: &str,
    switcher: Option<&str>,
    watcher: Option<&str>,
    now: i64,
) -> io::Result<Core> {
    let core = Core::kept_from(folder, origin);
    if let Some(watcher) = watcher
        && let Err(err) = tell_prebuild(
            mesh,
            state_home,
            folder,
            core.as_ref().ok(),
            switcher,
            watcher,
            now,
        )
    {
        eprintln!("cadence: telling of the prebuild: {err}");
    }
    let core = core?;
    core.fetch(origin);
    Ok(core)
}

/// Tells whoever switches the machine, as a finding, of a spell of
/// prebuilds failing, or asks the watcher to pass it on when no one is
/// named, remembering in [`prebuild::TOLD`] which spells were told. No record
/// written is no prebuild loop, so nothing to tell. Main is read from
/// `core`, the clone as this tick kept it ([`kept_told_then_fetched`])
/// and the last tick fetched it; with none, as where the clone couldn't be kept,
/// main isn't known, and the clone standing in `folder` is left unread,
/// as nothing swept it.
fn tell_prebuild(
    mesh: &Mesh,
    state_home: &Path,
    folder: &Path,
    core: Option<&Core>,
    switcher: Option<&str>,
    watcher: &str,
    now: i64,
) -> io::Result<()> {
    let written = match fs::read_to_string(state_home.join(prebuild::FILE)) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        read => read.map_err(|err| err.to_string()),
    };
    let path = folder.join(prebuild::TOLD);
    // A torn record would silence every spell for good, the failure this
    // tells of, so it's set aside under the tick's time, a copy for each
    // tear, and read as none told: at worst the spell under way is told
    // again.
    let mut told = match prebuild::Told::read(&path) {
        Err(err) if err.kind() == io::ErrorKind::InvalidData => {
            let aside = folder.join(format!("{}.torn-{now}", prebuild::TOLD));
            eprintln!(
                "cadence: {} isn't JSON of its shape, so it's set aside as {} and read as none told",
                path.display(),
                aside.display()
            );
            fs::rename(&path, aside)?;
            prebuild::Told::default()
        }
        read => read?,
    };
    let written = written.as_deref().map_err(String::as_str);
    let main = written
        .ok()
        .and_then(prebuild::built)
        .and_then(|built| core_main(core?, &built));
    let Some(tell) = prebuild::due(written, main.as_ref(), &mut told, now) else {
        return Ok(());
    };
    let sent = match switcher {
        Some(owner) => mesh.send(&message(owner, "finding", tell.text)),
        None => mesh.send(&message(
            watcher,
            "question",
            format!(
                "{} No one switches this machine by --owner switch.=, so pass it on.",
                tell.text
            ),
        )),
    };
    if sent.is_err() {
        // Not told, so the next tick tells it again.
        told.spells.remove(&tell.key);
    }
    write_whole(&path, &serde_json::to_string_pretty(&told)?)?;
    sent
}

/// Core's main as `core`, cadence's own clone, last fetched it, a tick
/// ago at most, once it stands past `built`, the tip the newest build was
/// of: none while main is that tip, or the clone doesn't hold it as
/// main's ancestor, as when it lags the loop, can't fetch, or is given a
/// tip it doesn't know. Its time is when main first moved past the
/// build, the oldest commit on main's
/// first-parent line the build lacks, so merges landing after it don't
/// put the clock back.
///
/// The clone is named as the repository itself ([`Core::git`]), never
/// entered: git run in its folder took whatever stood there or above it
/// for the repository, and read the account's config besides.
fn core_main(core: &Core, built: &str) -> Option<prebuild::Main> {
    // With a clone git can't read, or a tip the clone doesn't hold, main
    // isn't known to stand past the build, and the prebuild's staleness
    // waits for it.
    let commit = format!("{built}^{{commit}}");
    let built = core
        .git(&[
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            &commit,
        ])
        .ok()?;
    let built = built.trim();
    let out = core
        .git(&["rev-parse", "--verify", "--quiet", "refs/heads/main"])
        .ok()?;
    let tip = out.trim();
    if tip == built {
        return None;
    }
    // Exit 1 says the build's tip isn't main's ancestor, as on a branch
    // main never took; either way main isn't past it.
    core.git(&["merge-base", "--is-ancestor", built, "refs/heads/main"])
        .ok()?;
    let lacked = format!("{built}..refs/heads/main");
    let times = core
        .git(&[
            "log",
            "--first-parent",
            "--reverse",
            "--format=%ct",
            &lacked,
        ])
        .ok()?;
    Some(prebuild::Main {
        tip: tip.to_owned(),
        at: times.lines().next()?.parse().ok()?,
    })
}

/// Tells the orchestrator, and each unit's owner or else the watcher, of
/// the units broken, remembering in `units.json` which spells were told.
fn tell_units(
    mesh: &Mesh,
    folder: &Path,
    orchestrator: &str,
    args: &Args,
    restarts: &str,
    now: i64,
) -> io::Result<()> {
    let path = folder.join("units.json");
    let mut told = units_told(&path)?;
    let runtime = env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let mut read = units::read_from(restarts, now, true, runtime.as_deref());
    let mut failed = None;
    let known = mesh.known();
    units::leave_runs(&mut read.failed, |unit| {
        holders::holds_failed(unit, &args.owners, &known)
    });
    for tell in units::due(&read, &mut told, now, units::last_error, clock) {
        let owner = holders::told(&tell.key, &tell.unit, &args.owners, &known)
            .or_else(|| args.watcher.clone());
        let mut to = vec![orchestrator.to_owned()];
        to.extend(owner.filter(|o| !o.eq_ignore_ascii_case(orchestrator)));
        // A finding: each acts on it in its next turn, and nothing waits
        // on an answer.
        for address in &to {
            if let Err(err) = mesh.send(&message(address, "finding", tell.text.clone())) {
                failed = Some(err);
            }
        }
        if failed.is_some() {
            // Not told, so the next tick tells it again.
            if let Some(spell) = told.spells.get_mut(&tell.key) {
                spell.told = false;
            }
        } else {
            println!("{} (to {})", tell.text, to.join(", "));
        }
    }
    write_whole(&path, &serde_json::to_string_pretty(&told)?)?;
    failed.map_or(Ok(()), Err)
}

/// Core's history, from a bare clone of its own kept beside the card and
/// fetched whole each tick, so it never lags a checkout's own fetching.
struct Core {
    dir: PathBuf,
}

impl Core {
    /// The clone in `folder`, made from `origin` where none stands, kept
    /// cadence's own ([`clone::kept`]) as the hour keeps it: whatever git
    /// would obey there is removed before git is asked anything, and
    /// where no clone stands one is made inside the folder, over whatever
    /// a clone killed part way left. A fence that names the place
    /// read-only leaves an empty folder there on a machine with no clone
    /// yet, and nothing renames over that folder or removes it, which
    /// would take the fence's hold off it for the sessions running.
    fn kept_from(folder: &Path, origin: &str) -> io::Result<Self> {
        let dir = folder.join("core.git");
        clone::kept(&dir, origin)?;
        Ok(Self { dir })
    }

    /// Fetches core's main from `origin` into the clone, or keeps the
    /// history it has ([`fetch_or_keep`]). The fetch names `origin` by its
    /// address: the clone's config names it only for a cadence from
    /// before the sweep, switched back to. Each of its two tries gives up
    /// on a transfer that moves under a kilobyte a second for half a
    /// minute, the hour's fetch's own limit: with none, a transfer that
    /// stalled held the tick, its card with it, until the unit's own end.
    /// A link that never connects is not shown to be ended by it, and is
    /// still the unit's to end.
    fn fetch(&self, origin: &str) {
        let fetch = [
            "-c",
            "http.lowSpeedLimit=1000",
            "-c",
            "http.lowSpeedTime=30",
            "fetch",
            "--quiet",
            origin,
            "+refs/heads/main:refs/heads/main",
        ];
        fetch_or_keep(|| {
            let out = clone::git(&self.dir).args(fetch).output()?;
            printed("git", &["fetch"], &out)
        });
    }

    /// Git on the clone, named as the repository itself as the hour
    /// names it ([`clone::git`]): run in the folder, a clone git won't
    /// take sent it looking in the folders above, to fetch core's main
    /// over whatever repository one of them held.
    fn git(&self, args: &[&str]) -> io::Result<String> {
        printed("git", args, &clone::git(&self.dir).args(args).output()?)
    }

    fn number(&self, args: &[&str]) -> Option<i64> {
        self.git(args).ok()?.trim().parse().ok()
    }

    /// When `rev` was committed, read from the commit alone. `show -s`
    /// would print the same line, but on a merge it first works out the
    /// merge's combined diff and then throws it away: on a large
    /// repository one such read took 184 s and 6.67 GB (J3CCRG's disk
    /// research, 30 November), and main's commits are all merges.
    fn commit_time(&self, rev: &str) -> Option<i64> {
        self.number(&["log", "--no-walk", "--format=%ct", rev])
    }

    /// Each merge to main since `since`, with the first look of the
    /// follower's that built it ([`landings_asked`]).
    fn landings(&self, since: i64, follower: &records::Follower) -> io::Result<Vec<Landing>> {
        landings_asked(|args| self.git(args), since, follower)
    }

    /// The net's round, read from its state, against main; none when it
    /// tests nothing and has seen main's head.
    fn round(&self, net_state: &str) -> Option<Round> {
        let (head, testing) = records::net_round(net_state)?;
        let merged = self.commit_time(&head)?;
        let behind = self.number(&[
            "rev-list",
            "--count",
            "--first-parent",
            &format!("{head}..main"),
        ])?;
        if !testing && behind == 0 {
            return None;
        }
        Some(Round {
            head,
            merged,
            behind: usize::try_from(behind).ok()?,
            testing,
        })
    }
}

/// Each merge to main since `since`, with the first look of the
/// follower's that built it, asked of `git`, which answers as git on
/// core's clone does. It is asked a set number of times however many
/// merges the day holds: once for the merges, once for the files they
/// changed, once for when their branches were last committed to, and
/// once for each core a look built ([`records::landed_on`]). Asked of
/// each merge in turn, three gits and more a merge, the 745 merges of
/// 16 December cost every tick over 2,200 gits and 14 to 18 s of
/// processor, five minutes apart all day.
fn landings_asked(
    mut git: impl FnMut(&[&str]) -> io::Result<String>,
    since: i64,
    follower: &records::Follower,
) -> io::Result<Vec<Landing>> {
    let since = format!("--since=@{since}");
    let listed = records::parse_merges(&git(&[
        "log",
        "--first-parent",
        "--merges",
        &since,
        "--format=%H %ct %P %s",
        "main",
    ])?);
    let mut files = records::parse_changed(&git(&records::changed_each(&since))?);
    // Each branch's last commit is read alone, as `Core::commit_time`
    // reads one, and with none named log would say HEAD's. The tips
    // are parents of main's own merges, so a log that fails is no
    // ordinary thing and is said: it costs every merge its time.
    let mut tips = vec!["log", "--no-walk=unsorted", "--format=%H %ct"];
    tips.extend(listed.iter().map(|(_, _, branch)| branch.as_str()));
    let times = if listed.is_empty() {
        BTreeMap::new()
    } else {
        match git(&tips) {
            Ok(log) => records::parse_times(&log),
            Err(why) => {
                eprintln!(
                    "cadence: git couldn't say when the day's merged branches were last \
                     committed to ({why}), so this tick reads no merge's time from its \
                     branch's last commit"
                );
                BTreeMap::new()
            }
        }
    };
    let merges = listed
        .into_iter()
        .map(|(mut merge, _, branch)| {
            merge.last_commit = times.get(&branch).copied();
            merge.files = files.remove(&merge.sha).ok_or_else(|| {
                io::Error::other(format!(
                    "git's log of what each merge changed named no merge {}",
                    merge.sha
                ))
            })?;
            Ok(merge)
        })
        .collect::<io::Result<Vec<_>>>()?;
    let on = records::landed_on(&merges, &follower.looks, |core| {
        let without = git(&records::lacked(&since, core)).ok()?;
        Some(without.lines().map(str::to_owned).collect())
    });
    Ok(merges
        .into_iter()
        .zip(on)
        .map(|(merge, on)| Landing { merge, on })
        .collect())
}

fn gather(
    core: &Core,
    state_home: &Path,
    mesh: &Mesh,
    args: &Args,
    machines: &BTreeMap<String, String>,
    journals: &units::journal::Journals,
    now: i64,
) -> io::Result<Snapshot> {
    let mut follower = records::parse_follower(&journals.follows);
    let service = &journals.updates;
    follower.saw(records::parse_looks(service));
    // A switch a reboot cut short writes no done, yet its core runs.
    let booted = fs::read_link("/run/booted-system").unwrap_or_default();
    follower.looks.extend(
        records::boot_time(&fs::read_to_string("/proc/stat").unwrap_or_default())
            .and_then(|at| records::boot_look(service, &booted.to_string_lossy(), at)),
    );
    let landings = core.landings(now - DAY, &follower)?;
    let net = state_home.join("net");
    let round = core.round(&fs::read_to_string(net.join("state.json")).unwrap_or_default());
    let held = fs::read_to_string(net.join("held.json")).unwrap_or_default();
    let budgets = watch::budgets::gather(
        std::env::var_os("XDG_RUNTIME_DIR")
            .as_deref()
            .map(Path::new),
        now,
    );
    let (available_gib, swap_gib) =
        records::memory(&fs::read_to_string("/proc/meminfo").unwrap_or_default());
    let kernel = &journals.kernel;
    let sent = args
        .watcher
        .as_deref()
        .map(|a| mesh.sent_by(a))
        .unwrap_or_default();
    let (watcher_alive, watcher_session, watcher_on) =
        args.watcher.as_deref().map_or((false, None, None), |a| {
            watch::there::gathered(mesh, a, &sent, now)
        });
    let orchestrator = args.orchestrator.as_deref().map(|s| format!("@{s}"));
    Ok(Snapshot {
        now,
        landings,
        follower,
        failing_elsewhere: elsewhere::failing_in(machines),
        listed_elsewhere: down::listed(&args.realms, machines),
        runs: records::parse_runs(
            &fs::read_to_string(state_home.join("nix-offload/there.jsonl")).unwrap_or_default(),
            now - DAY,
        ),
        cpu_avg300: records::avg300(&fs::read_to_string("/proc/pressure/cpu").unwrap_or_default()),
        joel_cpu_avg300: records::account(
            &fs::read_to_string("/proc/self/cgroup").unwrap_or_default(),
        )
        .and_then(|account| {
            ["app.slice", "session.slice"]
                .iter()
                .filter_map(|slice| {
                    let path = format!("{account}/{slice}/cpu.pressure");
                    records::avg300(&fs::read_to_string(path).ok()?)
                })
                .reduce(f64::max)
        }),
        available_gib,
        swap_gib,
        last_oom_kill: records::last_machine_oom_kill(kernel),
        watched: args.watcher.is_some(),
        round,
        net_holds: net_holds(&net),
        net_held: records::net_held(&held),
        net_held_since: watch::held::read(&held),
        budgets_unwatched: budgets.as_ref().err().cloned(),
        asleep: watch::asleep::now(),
        budgets: budgets.unwrap_or_default(),
        net_hung: crate::net::hung(&net.join("findings"), now - 3600),
        net_unwatched: crate::net::unwatched(&net.join("findings"), now - 3600),
        watcher_alive,
        watcher_session,
        watcher_on,
        last_card: sent
            .iter()
            .filter(|m| {
                orchestrator.as_ref().is_some_and(|s| m.to.contains(s))
                    && m.text.starts_with("Card ")
            })
            .filter_map(|m| mesh::stamped_at(&m.id))
            .max()
            .map(|ms| ms / 1000),
        answered: sent.into_iter().filter_map(|m| m.re).collect(),
        switcher: switcher(args),
        answered_by: BTreeMap::new(),
    })
}

/// An alarm as the watcher or the switcher is asked it. An answer ends
/// cadence's watch, so it's asked for once handled; a switch outlasting
/// the twenty minutes says why it isn't yet.
fn asked_to_answer(alarm: &str) -> String {
    format!(
        "{alarm} Answer with re set to this question once handled, or to say why it can't be \
         yet: cadence looks for that every five minutes. {ANSWERS_GO}"
    )
}

fn message(to: &str, intent: &str, text: String) -> Message {
    let ms = now_ms();
    let pid = std::process::id();
    // Apart from another process's ids by its pid and the moment's
    // nanoseconds, as the harness's random tail keeps them apart.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    let tail = nanos ^ pid.rotate_left(16);
    Message {
        v: 1,
        id: format!("{ms}-{FROM}-{pid}-{tail:08x}"),
        at: Timestamp::from_millisecond(ms).map_or_else(|_| String::new(), |t| t.to_string()),
        from: FROM.to_owned(),
        to: vec![format!("@{to}")],
        intent: intent.to_owned(),
        text,
        pid,
        re: None,
        supersedes: None,
        ends_hold: false,
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or_default()
}

fn clock(at: i64) -> String {
    Timestamp::from_second(at)
        .map(|t| t.to_zoned(TimeZone::system()).strftime("%H:%M").to_string())
        .unwrap_or_default()
}

/// Runs `program` with `args`, giving what it printed; git never asks
/// anyone for a password, as [`unasked::git`] runs it.
fn command(program: &str, args: &[&str]) -> io::Result<String> {
    let mut run = if program == "git" {
        unasked::git()
    } else {
        Command::new(program)
    };
    printed(program, args, &run.args(args).output()?)
}

/// What `program`, run with `args`, printed, or why it failed.
fn printed(program: &str, args: &[&str], out: &std::process::Output) -> io::Result<String> {
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(io::Error::other(format!(
            "{program} {} failed: {}",
            args.first().unwrap_or(&""),
            String::from_utf8_lossy(&out.stderr).trim()
        )))
    }
}

/// Fetches with `fetch`, once more when it fails, and when both fail says
/// so and keeps the history the clone has, minutes behind: on 11 November
/// one GitHub error ("Error in the HTTP2 framing layer") failed a whole
/// tick, its card and questions with it. Says whether it fetched.
fn fetch_or_keep(fetch: impl Fn() -> io::Result<String>) -> bool {
    let Err(first) = fetch() else {
        return true;
    };
    eprintln!("cadence: fetching core again: {first}");
    match fetch() {
        Ok(_) => true,
        Err(again) => {
            eprintln!("cadence: core's history is from its last fetch: {again}");
            false
        }
    }
}

/// The record of broken units told, at `path`. One barred is refused, as
/// it can't be written either. One torn, or of another shape, is moved
/// aside, appended on a line of its own to `units.json.torn` so an earlier
/// one set aside stays (#6959's round, F169, F182, F186), said on stderr,
/// and read as none told: each spell under way is told once more, rather
/// than none ever again while the record stays refused.
fn units_told(path: &Path) -> io::Result<units::Told> {
    match whole::read_kept(path) {
        Err(err) if err.kind() == io::ErrorKind::InvalidData => {
            let aside = path.with_extension("json.torn");
            let mut torn = fs::read(path)?;
            torn.push(b'\n');
            io::Write::write_all(
                &mut fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&aside)?,
                &torn,
            )?;
            fs::remove_file(path)?;
            eprintln!(
                "cadence: {err}; moved to {}, and each spell under way is told again",
                aside.display()
            );
            Ok(units::Told::default())
        }
        read => read,
    }
}

#[cfg(test)]
mod tests;
