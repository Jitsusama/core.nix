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
const ANSWERS_GO: &str = "Send it to CGFUHT, cadence's keeper, with re set: cadence reads \
                          it by its re, whoever it goes to.";
/// Who keeps cadence: answers for its own measures and those no owner
/// takes, hears the cells' cause lines, and is asked when the loop's red
/// lines don't fall. 1JQPPC kept it until its session ended; WCJQSG gave it
/// to CGFUHT on 28 November (4de8e8f7).
const KEEPER: &str = "CGFUHT";
/// The keeper before, whose address cells still send their cause lines
/// to, so those are heard as the keeper's own.
const KEEPER_BEFORE: &str = "1JQPPC";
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
    /// follower's that built it.
    fn landings(&self, since: i64, follower: &records::Follower) -> io::Result<Vec<Landing>> {
        let log = self.git(&[
            "log",
            "--first-parent",
            "--merges",
            &format!("--since=@{since}"),
            "--format=%H %ct %P %s",
            "main",
        ])?;
        let mut landings = Vec::new();
        for (mut merge, main, branch) in records::parse_merges(&log) {
            merge.last_commit = self.commit_time(&branch);
            merge.files = self
                .git(&records::changed(&main, &merge.sha))?
                .lines()
                .map(str::to_owned)
                .collect();
            let on = follower
                .looks
                .iter()
                .find(|look| {
                    look.at >= merge.at
                        && self
                            .git(&["merge-base", "--is-ancestor", &merge.sha, &look.core])
                            .is_ok()
                })
                .cloned();
            landings.push(Landing { merge, on });
        }
        Ok(landings)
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
mod tests {
    use std::cell::Cell;
    use std::process::Command;

    use super::*;

    /// Each `--rank` joins Joel's order in the order given, a bad one
    /// covering nothing in its own slot without stopping the day, so the
    /// rank after it keeps its number; a flag the day doesn't take, or
    /// one with no value, still stops it.
    #[test]
    fn the_day_takes_each_rank_in_order_and_a_bad_one_keeps_its_slot() {
        let flags = |all: &[&str]| day_told(all.iter().copied().map(str::to_owned));
        let told = flags(&[
            "--rank",
            "receptors=RECEPT",
            "--rank",
            "nothing covered=",
            "--owner",
            "crashes=ABC123",
            "--rank",
            "keep typing=launcher.,J181AW",
        ])
        .expect("the day's flags are read");
        let ranks: Vec<(&str, usize)> = told
            .order
            .iter()
            .map(|r| (r.name.as_str(), r.covers.len()))
            .collect();
        assert_eq!(
            (ranks, told.owners.len()),
            (
                vec![
                    ("receptors", 1),
                    ("nothing covered=", 0),
                    ("keep typing", 2)
                ],
                1
            ),
            "a rank was dropped or reordered, or a bad one covers something or lost its slot"
        );
        assert!(
            flags(&["--nope", "x"]).is_err() && flags(&["--rank"]).is_err(),
            "a flag the day doesn't take, or one with no value, was passed over"
        );
    }

    /// An owner line naming no address reaches the tick and the day as
    /// it was given, so each can keep its keys out of a wider line as the
    /// hour does; who it names is `findings::owner_of`'s to say, and
    /// that is nobody. One that names a session is split at its first
    /// `=`, as the hour splits it.
    #[test]
    fn an_owner_line_naming_no_address_reaches_the_tick_and_the_day_as_given() {
        let flags = ["hour:apps:=", "crashes= ", "unit:a=b=ABC123"];
        let said = || {
            let each = flags.iter().flat_map(|line| ["--owner", *line]);
            each.map(str::to_owned)
        };
        let day = day_told(said()).expect("the day's flags are read");
        let Ok(tick) = ticking(said()) else {
            panic!("the tick's flags weren't read");
        };
        let named = BTreeMap::from(
            [("hour:apps:", ""), ("crashes", ""), ("unit:a", "b=ABC123")]
                .map(|(prefix, address)| (prefix.to_owned(), address.to_owned())),
        );
        assert_eq!(
            (&day.owners, &tick.owners),
            (&named, &named),
            "a line naming no address was dropped, or one naming a session was lost or \
             split elsewhere than its first `=`"
        );
        assert_eq!(
            ["hour:apps:call fps p10", "crashes:chrome", "unit:a"]
                .map(|key| findings::owner_of(key, &day.owners)),
            [None, None, Some("b=ABC123".to_owned())],
            "a line naming no address named an owner to the day"
        );
    }

    #[test]
    fn an_alarm_says_its_answer_goes_to_cadence_s_keeper() {
        let asked = asked_to_answer("Cadence alarm: hot.");
        assert!(
            asked.starts_with("Cadence alarm: hot. Answer with re"),
            "{asked}"
        );
        assert!(
            asked.ends_with(
                "Send it to CGFUHT, cadence's keeper, with re set: cadence reads it by its re, \
                 whoever it goes to."
            ),
            "{asked}"
        );
        assert!(
            ANSWERS_GO.contains(KEEPER) && !ANSWERS_GO.contains(FROM),
            "answers aren't sent to the keeper, or still to cadence: {ANSWERS_GO}"
        );
    }

    #[test]
    fn a_tick_refuses_a_torn_record_of_reverts_told_and_leaves_it_as_it_is() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let (folder, net) = (root.path().join("cadence"), root.path().join("net"));
        fs::create_dir_all(&folder).expect("cadence's folder");
        let path = folder.join("reverted.json");
        let torn = "{\"reverts\":{\"abc\":";
        fs::write(&path, torn).expect("a torn record");
        let mesh = Mesh {
            root: root.path().join("pi"),
        };
        let told = tell_reverted(&mesh, &net, &folder, "WATCHER", 1_000);
        assert!(
            told.is_err(),
            "a torn record of reverts told was read as none told"
        );
        assert_eq!(
            fs::read_to_string(&path).expect("the record is still there"),
            torn,
            "the tick wrote over a record it couldn't read"
        );
    }

    /// On 7 December main stood red 48 minutes on a check a merge of
    /// cadence's own keeper broke, and no program told its writer.
    #[test]
    fn a_tick_asks_the_breaker_of_a_red_the_net_reverted_nothing_for_once() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let (folder, net) = (root.path().join("cadence"), root.path().join("net"));
        fs::create_dir_all(&folder).expect("cadence's folder");
        fs::create_dir_all(net.join("findings")).expect("the net's findings");
        let mesh = Mesh {
            root: root.path().join("pi"),
        };
        fs::create_dir_all(mesh.root.join("mesh-workflow/messages")).expect("the mesh");
        fs::write(
            mesh.root.join("mesh-workflow/landings.json"),
            r#"{"v":1,"landings":[
                {"address":"WRITER","at":"2026-12-07T00:14:13Z","ref":"core.nix#84690"}
            ]}"#,
        )
        .expect("the landings");
        let green = "9d7ae9508d64c6808c3ceb6e6357143f12a8e4b8";
        let failed = serde_json::json!({
            "kind": "failed", "at": 900, "test": "nothing-names-its-own-look",
            "owner_pr": 84690, "since": green, "failed_at": green,
            "merged_since": [84690], "log": "/logs/look-1.log",
        });
        fs::write(net.join("findings/900-aaaa-look.json"), failed.to_string())
            .expect("the net's finding");
        tell_reverted(&mesh, &net, &folder, "WATCHER", 1_000).expect("told");
        tell_reverted(&mesh, &net, &folder, "WATCHER", 1_060).expect("not told again");
        let sent = mesh.sent_by(FROM);
        assert_eq!(
            sent.iter()
                .map(|m| (m.to.join(" "), m.intent.as_str()))
                .collect::<Vec<_>>(),
            [("@WRITER".to_owned(), "question")],
            "the breaker wasn't asked once, as a question that starts its turn"
        );
        assert!(
            sent[0]
                .text
                .contains("main red on nothing-names-its-own-look and lays it to your #84690")
                && sent[0].text.contains("fix it forward or revert it"),
            "the breaker wasn't told what is red and what to do: {}",
            sent[0].text
        );
    }

    #[test]
    fn a_torn_record_of_prebuilds_told_still_tells_the_spell_and_keeps_each_torn_copy() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let (state, folder) = (root.path().join("state"), root.path().join("cadence"));
        fs::create_dir_all(state.join("integration")).expect("the loop's folder");
        fs::create_dir_all(&folder).expect("cadence's folder");
        let failing = serde_json::json!({
            "tip": "3cea3295cac3d5bb", "rc": 1, "at": "1970-01-01T00:30:00Z",
            "failingSince": "1970-01-01T00:00:00Z", "error": "error: gone"
        });
        fs::write(state.join(prebuild::FILE), failing.to_string()).expect("a build");
        let (torn, torn_again) = ("{\"spells\": {\"1970-01-01T", "{\"spells\":");
        fs::write(folder.join(prebuild::TOLD), torn).expect("a torn record");
        let mesh = Mesh {
            root: root.path().join("pi"),
        };
        fs::create_dir_all(mesh.root.join("mesh-workflow/messages")).expect("the mesh");
        tell_prebuild(&mesh, &state, &folder, None, Some("SWITCHER"), "W", 1_900).expect("told");
        assert_eq!(
            mesh.sent_by(FROM).len(),
            1,
            "the tick that set a torn record aside didn't tell the spell"
        );
        fs::write(folder.join(prebuild::TOLD), torn_again).expect("torn again");
        tell_prebuild(&mesh, &state, &folder, None, Some("SWITCHER"), "W", 2_000).expect("told");
        tell_prebuild(&mesh, &state, &folder, None, Some("SWITCHER"), "W", 2_100)
            .expect("not told a third time");
        assert_eq!(
            mesh.sent_by(FROM).len(),
            2,
            "a second tear silenced the spell, or a whole record didn't hold it"
        );
        for (at, copy) in [(1_900, torn), (2_000, torn_again)] {
            assert_eq!(
                fs::read_to_string(folder.join(format!("{}.torn-{at}", prebuild::TOLD)))
                    .expect("each torn copy"),
                copy,
                "a torn record was written over without a copy of its own"
            );
        }
    }

    #[test]
    fn a_prebuild_failing_goes_to_who_switches_else_the_watcher_and_unsent_is_told_again() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let (state, folder) = (root.path().join("state"), root.path().join("cadence"));
        fs::create_dir_all(state.join("integration")).expect("the loop's folder");
        fs::create_dir_all(&folder).expect("cadence's folder");
        let failing = serde_json::json!({
            "tip": "3cea3295cac3d5bb", "rc": 1, "at": "1970-01-01T00:30:00Z",
            "failingSince": "1970-01-01T00:00:00Z", "error": "error: gone"
        });
        fs::write(state.join(prebuild::FILE), failing.to_string()).expect("a build");
        let mesh = Mesh {
            root: root.path().join("pi"),
        };
        // The messages folder isn't there, so the send fails.
        let unsent = tell_prebuild(&mesh, &state, &folder, None, Some("SWITCHER"), "W", 1_800);
        assert!(unsent.is_err(), "a send that failed was taken as sent");
        fs::create_dir_all(mesh.root.join("mesh-workflow/messages")).expect("the mesh");
        tell_prebuild(&mesh, &state, &folder, None, Some("SWITCHER"), "W", 1_900).expect("told");
        tell_prebuild(&mesh, &state, &folder, None, Some("SWITCHER"), "W", 2_000)
            .expect("not told twice");
        let sent = mesh.sent_by(FROM);
        assert_eq!(
            sent.iter()
                .map(|m| (m.to.join(","), m.intent.as_str()))
                .collect::<Vec<_>>(),
            [("@SWITCHER".to_owned(), "finding")],
            "the spell unsent wasn't told again once, to who switches: {sent:?}"
        );
        fs::remove_file(folder.join(prebuild::TOLD)).expect("forget it");
        tell_prebuild(&mesh, &state, &folder, None, None, "W", 2_100).expect("told");
        let to_watcher = mesh
            .sent_by(FROM)
            .into_iter()
            .find(|m| m.to == ["@W"])
            .expect("a second tell, to the watcher");
        assert!(
            to_watcher.intent == "question" && to_watcher.text.ends_with("so pass it on."),
            "with no one switching, the watcher wasn't asked: {to_watcher:?}"
        );
        fs::remove_file(state.join(prebuild::FILE)).expect("no loop");
        fs::remove_file(folder.join(prebuild::TOLD)).expect("forget it");
        tell_prebuild(&mesh, &state, &folder, None, None, "W", 2_200).expect("no record");
        assert_eq!(
            mesh.sent_by(FROM).len(),
            2,
            "no record was told as a failure"
        );
    }

    #[test]
    fn a_torn_record_of_units_told_is_moved_aside_and_read_as_none_told() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let path = root.path().join("units.json");
        // A second torn record joins the first set aside, never replaces it.
        let mut aside = String::new();
        for torn in ["{\"spells\":{\"a\":", "{\"spells\":5}"] {
            fs::write(&path, torn).expect("a torn record");
            let told = units_told(&path).expect("a torn record read as none told");
            assert!(told.spells.is_empty(), "a torn record was read: {torn}");
            aside.push_str(torn);
            aside.push('\n');
            assert_eq!(
                (
                    path.exists(),
                    fs::read_to_string(path.with_extension("json.torn")).ok()
                ),
                (false, Some(aside.clone())),
                "a torn record wasn't moved aside whole beside any set aside before, so the \
                 tick would refuse it for good or one set aside was lost"
            );
        }
        fs::create_dir(&path).expect("a barred record");
        assert!(
            units_told(&path).is_err(),
            "a barred record of units told was read as none told"
        );
    }

    /// Runs git in `at` with nobody's config, committing at `when`. A
    /// repository named by a hook's environment is unset too, since `-C`
    /// doesn't override it, and this resets and merges.
    fn git_at(at: &Path, when: &str, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(at)
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_OBJECT_DIRECTORY")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "here")
            .env("GIT_AUTHOR_EMAIL", "here@example.org")
            .env("GIT_AUTHOR_DATE", "@1600000000 +0000")
            .env("GIT_COMMITTER_NAME", "here")
            .env("GIT_COMMITTER_EMAIL", "here@example.org")
            .env("GIT_COMMITTER_DATE", when)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    /// Core's clone in `folder` as the tick has it once its tells have
    /// gone: kept, then fetched from `origin`.
    fn fetched_from(folder: &Path, origin: &str) -> io::Result<Core> {
        let core = Core::kept_from(folder, origin)?;
        core.fetch(origin);
        Ok(core)
    }

    // A fence that names the clone's place read-only makes it an empty
    // folder on a machine with no clone yet. The tick clones into the
    // folder as it stands: taken for a clone because it is there, every
    // tick fetched into nothing and core's history was never read.
    #[test]
    fn core_is_cloned_into_a_folder_that_stands_empty_where_its_clone_goes() {
        use std::os::unix::fs::MetadataExt;
        let root = tempfile::tempdir().expect("a scratch folder");
        let when = "@1700000000 +0000";
        let origin = root.path().join("origin");
        fs::create_dir(&origin).expect("the origin's folder");
        git_at(&origin, when, &["init", "-q", "-b", "main"]);
        let commit = ["commit", "-q", "--allow-empty", "-m", "merge"];
        git_at(&origin, when, &commit);
        let tip = git_at(&origin, when, &["rev-parse", "HEAD"]);
        let folder = root.path().join("cadence");
        let dir = folder.join("core.git");
        fs::create_dir_all(&dir).expect("the clone's empty folder");
        let stood = fs::metadata(&dir).expect("the folder stands").ino();
        let core = fetched_from(&folder, &origin.to_string_lossy()).expect("the tick reads core");
        let main = core.git(&["rev-parse", "refs/heads/main"]).ok();
        assert_eq!(
            main.as_deref().map(str::trim),
            Some(tip.as_str()),
            "an empty folder where the clone goes was taken for a clone, so core's main \
             was never read"
        );
        assert_eq!(
            fs::metadata(&dir).expect("the clone stands").ino(),
            stood,
            "the clone was put in place of the folder that stood, which takes a fence's \
             hold off it for the sessions running"
        );
        // A clone that fails leaves its folder standing, empty, for the
        // next tick to clone into: git takes away a folder it made.
        let other = root.path().join("other");
        let nowhere = root.path().join("nowhere");
        assert!(
            fetched_from(&other, &nowhere.to_string_lossy()).is_err(),
            "a clone of nothing was taken as made"
        );
        assert!(
            other.join("core.git").is_dir() && !other.join("core.git").join("HEAD").exists(),
            "a clone that failed took its folder away, or left what reads as a clone"
        );
        // A clone killed part way leaves files and no `HEAD`, which git
        // won't clone into: the tick makes it whole itself, as nothing
        // else would, and reads main by the origin's address.
        fs::remove_file(dir.join("HEAD")).expect("its HEAD taken");
        fs::write(dir.join("left"), "").expect("a stray file");
        git_at(&origin, when, &commit);
        let tip = git_at(&origin, when, &["rev-parse", "HEAD"]);
        let core = fetched_from(&folder, &origin.to_string_lossy())
            .expect("the tick mends a clone left part made");
        let main = core.git(&["rev-parse", "refs/heads/main"]).ok();
        assert_eq!(
            main.as_deref().map(str::trim),
            Some(tip.as_str()),
            "a clone left part made wasn't made whole, so core's main was never read"
        );
        assert!(
            !dir.join("left").exists(),
            "what a clone left part made held was kept in the one made"
        );
        git_at(&origin, when, &commit);
        let tip = git_at(&origin, when, &["rev-parse", "HEAD"]);
        // What a session left in a clone that stands goes at the tick's
        // own start, before its fetch.
        fs::write(dir.join("left"), "").expect("a stray file");
        let core = fetched_from(&folder, &origin.to_string_lossy())
            .expect("the tick reads a clone that stands");
        let main = core.git(&["rev-parse", "refs/heads/main"]).ok();
        assert_eq!(
            main.as_deref().map(str::trim),
            Some(tip.as_str()),
            "a clone that stands wasn't fetched from its origin's address"
        );
        assert!(
            !dir.join("left").exists(),
            "the tick fetched into a clone that stands without sweeping it"
        );
    }

    #[test]
    fn a_merge_s_time_is_read_from_the_commit_without_its_trees() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let dir = root.path();
        let early = "@1700000000 +0000";
        git_at(dir, early, &["init", "-q", "-b", "main"]);
        for (file, branch) in [("a", None), ("b", Some("side")), ("c", None)] {
            if let Some(branch) = branch {
                git_at(dir, early, &["checkout", "-q", "-b", branch]);
            }
            fs::write(dir.join(file), "one\n").expect("a file written");
            git_at(dir, early, &["add", file]);
            git_at(dir, early, &["commit", "-q", "-m", file]);
            if branch.is_some() {
                git_at(dir, early, &["checkout", "-q", "main", "--"]);
                git_at(dir, early, &["reset", "-q", "--hard", "HEAD"]);
            }
        }
        git_at(
            dir,
            "@1700000600 +0000",
            &["merge", "-q", "--no-ff", "-m", "merge", "side"],
        );
        // Only the merge holds a, b and c together, so with its tree gone
        // nothing that diffs the merge against its parents can read it.
        let tree = git_at(dir, early, &["rev-parse", "HEAD^{tree}"]);
        let (folder, file) = tree.split_at(2);
        fs::remove_file(dir.join(".git/objects").join(folder).join(file))
            .expect("the merge's tree is a loose object");
        // The clone is named as the repository itself, as cadence's own
        // bare one is.
        let core = Core {
            dir: dir.join(".git"),
        };
        assert_eq!(
            core.commit_time("HEAD"),
            Some(1_700_000_600),
            "a merge's time wasn't read from the commit alone, so on a large repository each \
             read works out the merge's whole diff first"
        );
    }

    /// A tip no clone holds.
    const UNKNOWN: &str = "ffffffffffffffffffffffffffffffffffffffff";

    /// Cadence's clone in `folder`, bare as its own is, made from an
    /// origin laid beside it under `root`, with the three tips a case
    /// asks of: the one built, at 0, which main moved past at 600 and
    /// again at 1200; a side branch's, which main never took; and main's.
    fn core_past_a_build(root: &Path, folder: &Path) -> (Core, [String; 3]) {
        let dir = root.join("origin");
        fs::create_dir_all(&dir).expect("the origin's folder");
        git_at(&dir, "@1700000000 +0000", &["init", "-q", "-b", "main"]);
        let commit = ["commit", "-q", "--allow-empty", "-m", "merge"];
        git_at(&dir, "@1700000000 +0000", &commit);
        let built = git_at(&dir, "@1700000000 +0000", &["rev-parse", "HEAD"]);
        git_at(&dir, "@1700000300 +0000", &["checkout", "-q", "-b", "side"]);
        git_at(&dir, "@1700000300 +0000", &commit);
        let side = git_at(&dir, "@1700000300 +0000", &["rev-parse", "HEAD"]);
        git_at(&dir, "@1700000300 +0000", &["checkout", "-q", "main"]);
        // A change made at 100 and merged to main at 600: main moved past
        // the build at its merge, never at the change's own time.
        git_at(
            &dir,
            "@1700000100 +0000",
            &["checkout", "-q", "-b", "change"],
        );
        git_at(&dir, "@1700000100 +0000", &commit);
        git_at(&dir, "@1700000100 +0000", &["checkout", "-q", "main"]);
        git_at(
            &dir,
            "@1700000600 +0000",
            &["merge", "-q", "--no-ff", "-m", "merge", "change"],
        );
        git_at(&dir, "@1700001200 +0000", &commit);
        let tip = git_at(&dir, "@1700001200 +0000", &["rev-parse", "HEAD"]);
        fs::create_dir_all(folder).expect("cadence's folder");
        git_at(
            folder,
            "@1700001200 +0000",
            &["clone", "-q", "--bare", &dir.to_string_lossy(), "core.git"],
        );
        let core = Core {
            dir: folder.join("core.git"),
        };
        (core, [built, side, tip])
    }

    #[test]
    fn core_s_main_is_known_from_cadence_s_clone_only_once_it_stands_past_the_build() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let folder = root.path().join("cadence");
        let none = Core {
            dir: folder.join("core.git"),
        };
        assert_eq!(
            core_main(&none, UNKNOWN),
            None,
            "a main was made up with no clone"
        );
        let (core, [built, side, tip]) = core_past_a_build(root.path(), &folder);
        let past = Some(prebuild::Main {
            tip: tip.clone(),
            at: 1_700_000_600,
        });
        assert_eq!(
            core_main(&core, &built),
            past,
            "main's tip, and when it first moved past the build, weren't read from the clone"
        );
        assert_eq!(
            core_main(&core, &built[..12]),
            past,
            "a short tip of an older build wasn't known"
        );
        for (given, why) in [
            (tip.as_str(), "main built"),
            (&tip[..12], "main built, its tip short"),
            (UNKNOWN, "a build newer than the clone has fetched"),
            (side.as_str(), "a build of a branch main never took"),
        ] {
            assert_eq!(core_main(&core, given), None, "{why} read as main past it");
        }
    }

    /// The prebuild loop's state folder under `root`, and a mesh to tell.
    fn a_loop_and_a_mesh(root: &Path) -> (PathBuf, Mesh) {
        let state = root.join("state");
        fs::create_dir_all(state.join("integration")).expect("the loop's folder");
        let mesh = Mesh {
            root: root.join("pi"),
        };
        fs::create_dir_all(mesh.root.join("mesh-workflow/messages")).expect("the mesh");
        (state, mesh)
    }

    /// Writes the loop's record in `state` of a build of `tip` that passed
    /// at `at`.
    fn a_build_passed(state: &Path, tip: &str, at: &str) {
        let record = serde_json::json!({"tip": tip, "rc": 0, "at": at, "failingSince": null});
        fs::write(state.join(prebuild::FILE), record.to_string()).expect("a build");
    }

    /// When main in [`core_past_a_build`] has stood past the build for 90
    /// minutes, long enough to be told.
    const STALE: i64 = 1_700_000_600 + 90 * 60;

    // Through the tell: a build the clone lags is no news, and one main
    // has stood past for 90 minutes is told to who switches, though a
    // merge landed since. The clone it reads is the one it is handed,
    // which the tick kept: it once read whichever stood in cadence's
    // folder, whatever the sweep had done.
    #[test]
    fn the_prebuild_s_tell_reads_main_from_the_clone_it_is_handed_and_no_other() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let (bare, holding) = (root.path().join("cadence"), root.path().join("holding"));
        fs::create_dir_all(&bare).expect("cadence's folder, no clone in it");
        let (core, [built, ..]) = core_past_a_build(root.path(), &holding);
        let (state, mesh) = a_loop_and_a_mesh(root.path());
        for (at, of, folder, handed, why) in [
            (
                "2023-11-14T22:00:00Z",
                UNKNOWN,
                &bare,
                Some(&core),
                "a build the clone lags was news",
            ),
            (
                "2023-11-14T22:13:20Z",
                built.as_str(),
                &holding,
                None,
                "handed no clone, the tell read the one in the folder, which nothing swept",
            ),
        ] {
            a_build_passed(&state, of, at);
            tell_prebuild(&mesh, &state, folder, handed, Some("SWITCHER"), "W", STALE)
                .expect("read");
            let sent = mesh.sent_by(FROM);
            assert!(sent.is_empty(), "{why}: {sent:?}");
        }
        tell_prebuild(
            &mesh,
            &state,
            &bare,
            Some(&core),
            Some("SWITCHER"),
            "W",
            STALE,
        )
        .expect("read");
        let sent = mesh.sent_by(FROM);
        assert!(
            sent.len() == 1
                && sent[0].text.contains("its loop looks stopped")
                && sent[0]
                    .text
                    .contains(&format!("is of core {}", &built[..12])),
            "the build main stood past in the clone handed wasn't told alone, as when the \
             tell reads the folder's own clone, of which there is none here: {sent:?}"
        );
    }

    // The tick's own step. A session can write into the clone between
    // ticks, and the tell read main there before the tick swept it. Here
    // the clone holds a config git refuses the whole repository under: a
    // read ahead of the sweep knows no main and tells nothing, and so does
    // a tell handed no clone. And the origin has moved on since the last
    // fetch: the tell says main as the last tick fetched it, as a fetch
    // ahead of it is one a stalled link holds the tell behind, and the
    // clone given back holds the origin's main, which the card reads.
    #[test]
    fn the_tick_sweeps_core_s_clone_then_tells_of_the_prebuild_then_fetches() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let folder = root.path().join("cadence");
        let (core, [built, _, tip]) = core_past_a_build(root.path(), &folder);
        let laid = "[core]\n\trepositoryformatversion = 99\n";
        fs::write(core.dir.join("config"), laid).expect("a config laid in the clone");
        assert_eq!(
            core_main(&core, &built),
            None,
            "git still reads the clone under the config laid in it, so the case shows nothing"
        );
        let (state, mesh) = a_loop_and_a_mesh(root.path());
        a_build_passed(&state, &built, "2023-11-14T22:13:20Z");
        let origin = root.path().join("origin");
        let landed = ["commit", "-q", "--allow-empty", "-m", "landed since"];
        git_at(&origin, "@1700001800 +0000", &landed);
        let newer = git_at(&origin, "@1700001800 +0000", &["rev-parse", "HEAD"]);
        let kept = kept_told_then_fetched(
            &mesh,
            &state,
            &folder,
            &origin.to_string_lossy(),
            Some("SWITCHER"),
            Some("W"),
            STALE,
        )
        .expect("the clone is kept");
        let sent = mesh.sent_by(FROM);
        assert!(
            sent.len() == 1 && sent[0].text.contains("its loop looks stopped"),
            "the tell read the clone ahead of its sweep, or wasn't handed the clone kept: {sent:?}"
        );
        assert!(
            sent[0]
                .text
                .contains(&format!("core's main {} in", &tip[..12])),
            "the tell said a main other than the last tick's, as when the fetch goes ahead \
             of it: {sent:?}"
        );
        assert_eq!(
            kept.git(&["rev-parse", "refs/heads/main"])
                .expect("main in the clone given back")
                .trim(),
            newer,
            "the clone given back for the tick's reads wasn't fetched once the tell had gone"
        );
    }

    // A clone that can't be kept, as on a machine with no clone yet and
    // no link to core: a prebuild failing is told all the same, with no
    // main, and only then does the tick end on the clone's own error.
    #[test]
    fn a_prebuild_failing_is_told_though_core_s_clone_can_t_be_kept() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let folder = root.path().join("cadence");
        let (state, mesh) = a_loop_and_a_mesh(root.path());
        let record = serde_json::json!({
            "tip": UNKNOWN, "rc": 1, "at": "2023-11-14T23:40:00Z",
            "failingSince": "2023-11-14T22:13:20Z", "error": "error: it broke"
        });
        fs::write(state.join(prebuild::FILE), record.to_string()).expect("a build failing");
        let nowhere = root.path().join("nowhere");
        let kept = kept_told_then_fetched(
            &mesh,
            &state,
            &folder,
            &nowhere.to_string_lossy(),
            Some("SWITCHER"),
            Some("W"),
            STALE,
        );
        assert!(kept.is_err(), "a clone of nothing was taken as kept");
        let sent = mesh.sent_by(FROM);
        assert!(
            sent.len() == 1
                && sent[0]
                    .text
                    .contains("has failed since 2023-11-14T22:13:20Z"),
            "a prebuild failing wasn't told once where the clone couldn't be kept: {sent:?}"
        );
    }

    // NILMP2's finding of 16 December: an agent fence makes the clone's
    // place first as an empty folder, and cadence's folder above it stays
    // writable inside the fence. The prebuild's tell ran git in the
    // clone's folder, and git in a folder that holds no repository takes
    // the first one above: a `.git` laid in cadence's folder was core.
    #[test]
    fn core_s_main_is_never_read_from_a_repository_above_where_its_clone_goes() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let folder = root.path().join("cadence");
        let dir = folder.join("core.git");
        fs::create_dir_all(&dir).expect("the clone's empty folder");
        git_at(&folder, "@1700000000 +0000", &["init", "-q", "-b", "main"]);
        let commit = ["commit", "-q", "--allow-empty", "-m", "laid"];
        git_at(&folder, "@1700000000 +0000", &commit);
        let built = git_at(&folder, "@1700000000 +0000", &["rev-parse", "HEAD"]);
        git_at(&folder, "@1700000600 +0000", &commit);
        assert_eq!(
            core_main(&Core { dir }, &built),
            None,
            "a repository laid above the clone's empty folder was read as core's history"
        );
    }

    #[test]
    fn a_fetch_that_fails_once_is_tried_again() {
        let tries = Cell::new(0);
        let fetched = fetch_or_keep(|| {
            tries.set(tries.get() + 1);
            if tries.get() == 1 {
                Err(io::Error::other("Error in the HTTP2 framing layer"))
            } else {
                Ok(String::new())
            }
        });
        assert!(fetched, "a fetch that failed once wasn't tried again");
        assert_eq!(tries.get(), 2, "the fetch wasn't tried exactly twice");
    }

    #[test]
    fn a_fetch_that_keeps_failing_leaves_the_tick_to_go_on() {
        let tries = Cell::new(0);
        let fetched = fetch_or_keep(|| {
            tries.set(tries.get() + 1);
            Err(io::Error::other("Error in the HTTP2 framing layer"))
        });
        assert!(
            !fetched,
            "a fetch that failed twice was said to have fetched"
        );
        assert_eq!(
            tries.get(),
            2,
            "a failing fetch wasn't given up after two tries"
        );
    }
}
