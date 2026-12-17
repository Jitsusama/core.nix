//! The command line: back-up, which home.nix's hourly job runs, and
//! restore, which a person runs. It takes the shape every command of ours
//! does (docs/commands.md) through the terminal kit: its help, usage that
//! says what to try, failures with named exits, and each answer as text
//! or JSON.
//!
//! A run says what it did in one line on stdout, waiting first for any
//! backup already running to end. It ends done when it did what it was
//! asked; refused, 77, when a heavy bundle waits for Joel to be away or a
//! restore was refused; try-again, 75, when it left the hour to another
//! backup; failed when a backup was refused or couldn't publish, or
//! something broke; config when its settings can't be used; and usage
//! when the line can't be run as given.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use terminal_kit::{Context, Ending, Environment, Exit, Failure, Help};

use crate::away;
use crate::backup::{Outcome, describe};
use crate::chain::{Limits, Plugins, open_chain};
use crate::error::{Error, Result};
use crate::places::Places;
use crate::presence::Presence;
use crate::publish::Remote;
use crate::records::Sources;
use crate::repository::Repository;
use crate::restore::{Asked, Restored, describe_restore, restore};
use crate::run::Tools;
use crate::scratch::Scratch;
use crate::settings::Settings;
use crate::system::{Clocks, local_time, short_hostname, stamp};

mod lock;
use lock::{locked, locked_once_free};

/// How long a run waits before each try again at a remote out of reach, in
/// minutes, the last kept for any retry past them. The first is for a
/// machine just woken, whose network is back in a minute or two; the rest
/// spread the tries over the hour, since on 15 November four tries within
/// ten minutes all met the same busy uplink and were each dropped with a
/// 408. Together they wait 52 minutes, so a run asked for four retries ends
/// before the next hour's starts.
const RETRY_MINUTES: [u64; 4] = [2, 5, 15, 30];

/// How long a run waits before its retry'th try again, counting from 1.
fn retry_wait(retry: u32) -> Duration {
    let step = usize::try_from(retry.saturating_sub(1)).unwrap_or(usize::MAX);
    let minutes = RETRY_MINUTES[step.min(RETRY_MINUTES.len() - 1)];
    Duration::from_secs(minutes * 60)
}

/// How a run ends when nothing failed and not everything went up: a
/// bundle too heavy for one push is held back until Joel is away, which
/// the table calls refused, not done on purpose, and the unit counts a
/// success (home.nix). Its notice takes it for a run that reached the
/// remote and landed nothing heavy, never for a backup that works again,
/// and says so on the desktop once nothing has landed for two hours
/// (notice.sh); what waits is said in the run's line.
pub const WAITS_FOR_AWAY: Exit = Exit::Refused;

/// How a run ends when it did nothing, since another backup was still
/// running once it had waited `ANOTHER_ENDS_WITHIN` and held the lock,
/// which the table calls try-again. Nothing failed and nothing landed,
/// so the unit counts it a success and its notice says nothing of it
/// until nothing has landed for two hours (notice.sh), where done reads
/// as a backup that landed and anything else as one that failed.
pub const LEFT_TO_ANOTHER: Exit = Exit::TryAgain;

/// How long a run nobody asked for by hand waits for another backup to
/// end. A backup with nothing heavy takes seconds, so this outwaits one;
/// what holds the lock longer is a run by hand, sending a checkpoint or
/// left at a YubiKey's prompt, and the unit's two hours are for a run's
/// own tries, not for sitting behind that.
const ANOTHER_ENDS_WITHIN: Duration = Duration::from_mins(10);

/// How often a run waiting for another backup to end looks again.
const ANOTHER_LOOKED_AT_EVERY: Duration = Duration::from_secs(1);

/// What it does, by the first word.
const COMMANDS: [&str; 2] = ["back-up", "restore"];

/// What it says of itself, set as help and read by the check.
pub fn help() -> Help {
    Help::new(
        "quest-backup",
        "backs up the hyphae's records as a chain of sealed git bundles, and restores one",
    )
    .group()
    // Each command reads only the options its help lists (`line`), so
    // the kit holds each to them: one that only the other reads is
    // refused rather than read and dropped.
    .lists_every_option()
    .subcommand(
        sub(
            "back-up",
            "commits the records and publishes what's new, as its timer does each hour",
        )
        .example("quest-backup back-up", "backs up what changed")
        .example(
            "quest-backup back-up --now",
            "sends what waits for Joel to be away too",
        )
        .option(
            "--retries N",
            "try a remote out of reach N times more, waiting longer each time",
        )
        .option(
            "--now",
            "send a bundle that waits for Joel to be away, though he is at the machine",
        )
        .option(
            "--yubikey",
            "carry the chain on with a YubiKey, asking for its PIN and a touch",
        )
        .exit(
            Exit::Failed,
            "the backup was refused, couldn't publish or broke",
        )
        .exit(
            LEFT_TO_ANOTHER,
            "another backup was still running, and has the hour",
        )
        .exit(WAITS_FOR_AWAY, "a heavy bundle waits for Joel to be away"),
    )
    .subcommand(
        sub(
            "restore",
            "merges a machine's chain into the stores pi reads",
        )
        .example(
            "quest-backup restore --from laptop --dry-run",
            "what laptop's chain would bring",
        )
        .example(
            "quest-backup restore --from laptop --quest QEST-20260924-AAAAAA --replace",
            "that hypha, over the one here",
        )
        .option("--from MACHINE", "the machine whose chain to restore")
        .option(
            "--quest QUEST",
            "restore only this hypha, or each one named",
        )
        .option("--replace", "replace the local hyphae it names")
        .option("-n, --dry-run", "say what it would do")
        .option("--snapshot FOLDER", "where the stores as they were go")
        .option(
            "--yubikey",
            "open the chain with a YubiKey alone, asking for its PIN and a touch",
        )
        .exit(Exit::Failed, "the chain couldn't be opened or merged")
        .exit(Exit::Refused, "the restore was refused"),
    )
    .example("quest-backup back-up --now", "back up, whoever is there")
    .example(
        "quest-backup restore --from laptop --dry-run",
        "what laptop's chain would bring",
    )
}

/// A subcommand, reading the settings as each does.
fn sub(name: &str, about: &str) -> Help {
    Help::new(name, about)
        .option(
            "--config FILE",
            "its settings, in place of those $QUEST_BACKUP_CONFIG names",
        )
        .exit(Exit::Usage, "the line can't be run as given")
        .exit(Exit::Config, "its settings can't be read or used")
}

/// What a line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    BackUp {
        yubikey: bool,
        retries: u32,
        now: bool,
    },
    Restore {
        source: String,
        quests: Vec<String>,
        replace: bool,
        dry_run: bool,
        snapshot: Option<PathBuf>,
        yubikey: bool,
    },
}

/// A command line read: where its settings are, and what it asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    config: PathBuf,
    command: Command,
}

fn usage(what: impl Into<String>) -> Failure {
    Failure::new(Exit::Usage, what).try_this("quest-backup --help")
}

/// The variable the quest-backup on PATH names the account's settings in,
/// read where a line names none. The settings ride there rather than on
/// the line, since nothing outside the kit can tell where a line's words
/// end: appended, a `--config` took the place of one typed before it and
/// of a value left off the line's end.
pub const SETTINGS_NAMED_IN: &str = "QUEST_BACKUP_CONFIG";

/// The line the words after the shared flags ask for, an option given
/// again taking the last and a quest given again adding one. Its settings
/// are `named`, those the environment names, where it names none itself.
fn line(words: &[String], named: Option<PathBuf>) -> std::result::Result<Line, Failure> {
    let Some((command, rest)) = words.split_first() else {
        return Err(usage("it takes back-up or restore"));
    };
    if !COMMANDS.contains(&command.as_str()) {
        return Err(terminal_kit::flags::unknown("command", command, &COMMANDS));
    }
    let (mut config, mut retries, mut source, mut snapshot) = (None, 0, None, None);
    let (mut now, mut yubikey, mut replace, mut dry_run) = (false, false, false, false);
    let mut quests = Vec::new();
    let mut rest = rest.iter();
    while let Some(word) = rest.next() {
        let mut value = || {
            rest.next()
                .map(String::as_str)
                .ok_or_else(|| usage(format!("{word} needs a value")))
        };
        match (command.as_str(), word.as_str()) {
            (_, "--config") => config = Some(PathBuf::from(value()?)),
            (_, "--yubikey") => yubikey = true,
            ("back-up", "--retries") => {
                let given = value()?;
                retries = given.parse().map_err(|_| {
                    usage(format!(
                        "--retries takes a count of at most {}, not {given}",
                        u32::MAX
                    ))
                })?;
            }
            ("back-up", "--now") => now = true,
            ("restore", "--from") => source = Some(value()?.to_owned()),
            ("restore", "--quest") => quests.push(value()?.to_owned()),
            ("restore", "--replace") => replace = true,
            ("restore", "-n" | "--dry-run") => dry_run = true,
            ("restore", "--snapshot") => snapshot = Some(PathBuf::from(value()?)),
            (_, other) => return Err(usage(format!("{command} takes no {other}"))),
        }
    }
    let config = config.or(named).ok_or_else(|| {
        usage(format!("{command} needs --config")).because(format!(
            "${SETTINGS_NAMED_IN} names none: the quest-backup on PATH sets it, from \
             jitsusama.quest-backup"
        ))
    })?;
    let command = if command == "back-up" {
        Command::BackUp {
            yubikey,
            retries,
            now,
        }
    } else {
        Command::Restore {
            source: source.ok_or_else(|| usage("restore needs --from MACHINE"))?,
            quests,
            replace,
            dry_run,
            snapshot,
            yubikey,
        }
    };
    Ok(Line { config, command })
}

/// What a run does to the world, apart from the command line, so a test can
/// stand in for it.
pub trait Backend {
    /// Commit the records and publish them.
    fn back_up(
        &mut self,
        sources: &Sources,
        repo: &Path,
        remote: Option<&Remote>,
        plugins: &Plugins,
    ) -> Result<Outcome>;

    /// Open a machine's chain into a repository.
    fn open_chain(
        &mut self,
        url: &str,
        branch: &str,
        identities: &[PathBuf],
        git_dir: &Path,
        plugins: &Plugins,
    ) -> Result<Repository>;

    /// Wait before trying again.
    fn sleep(&mut self, wait: Duration);
}

/// The world as it is: the tools on the PATH, and real time.
pub struct Live {
    tools: Tools,
}

impl Live {
    pub fn new() -> Live {
        Live {
            tools: Tools::inherited(),
        }
    }
}

impl Default for Live {
    fn default() -> Live {
        Live::new()
    }
}

impl Backend for Live {
    fn back_up(
        &mut self,
        sources: &Sources,
        repo: &Path,
        remote: Option<&Remote>,
        plugins: &Plugins,
    ) -> Result<Outcome> {
        crate::backup::back_up(&self.tools, sources, repo, remote, plugins)
    }

    fn open_chain(
        &mut self,
        url: &str,
        branch: &str,
        identities: &[PathBuf],
        git_dir: &Path,
        plugins: &Plugins,
    ) -> Result<Repository> {
        open_chain(&self.tools, url, branch, identities, git_dir, plugins)
    }

    fn sleep(&mut self, wait: Duration) {
        std::thread::sleep(wait);
    }
}

/// The command's whole run as this process was started: help and the
/// version answered, a back-up or a restore as the line asks, and how it
/// ended written out, for the process to end with.
pub fn main(backend: &mut impl Backend) -> std::process::ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        asked(context, backend)
    })
}

/// The same over a line in an environment, catching how it ends, so a
/// test reads the command's whole surface.
pub fn run_in(environment: &Environment, words: Vec<String>, backend: &mut impl Backend) -> Ending {
    terminal_kit::run(
        &help(),
        env!("CARGO_PKG_VERSION"),
        environment,
        words,
        |context| asked(context, backend),
    )
}

/// Something that stopped a run, said as a failure.
fn broke(error: &Error) -> Failure {
    Failure::new(Exit::Failed, "quest-backup broke").because(error.to_string())
}

/// Back up or restore as the line asks.
fn asked(context: &Context, backend: &mut impl Backend) -> std::result::Result<(), Failure> {
    let named = std::env::var_os(SETTINGS_NAMED_IN)
        .filter(|named| !named.is_empty())
        .map(PathBuf::from);
    let line = line(&context.args, named)?;
    let settings = Settings::read(&line.config).map_err(|why| {
        Failure::new(Exit::Config, "its settings can't be read")
            .because(why)
            .try_this("quest-backup, which names the settings jitsusama.quest-backup wrote")
    })?;
    let sources = Sources {
        quests: settings.quests.clone(),
        rules: settings.rules.clone(),
        memory: settings.memory.clone(),
        cleared: settings.cleared.clone(),
        places: Places::here(),
    };
    match &line.command {
        Command::BackUp {
            yubikey,
            retries,
            now,
        } => {
            let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
            let remote = remote_of(&settings, *now, runtime.as_deref()).map_err(|wrong| {
                Failure::new(Exit::Config, "its settings can't be used").because(wrong)
            })?;
            let asking = BackingUp {
                yubikey: *yubikey,
                retries: *retries,
                now: *now,
            };
            run_back_up(
                context,
                &settings,
                &sources,
                remote.as_ref(),
                asking,
                backend,
            )
        }
        Command::Restore {
            source,
            quests,
            replace,
            dry_run,
            snapshot,
            yubikey,
        } => {
            let asked = Asked {
                only: quests.iter().cloned().collect(),
                replace_local: *replace,
                dry_run: *dry_run,
            };
            let restoring = Restoring {
                source,
                asked: &asked,
                snapshot: snapshot.as_deref(),
                yubikey: *yubikey,
            };
            run_restore(context, &settings, &sources, &restoring, backend)
        }
    }
}

/// Where a mark is: a relative one is in the account's runtime folder, which
/// only the session can name, and nowhere in a session that has none or
/// names it by no whole path, as an empty one, which `remote_of` refuses
/// rather than run without the sign.
fn in_runtime_folder(mark: &Path, runtime: Option<&Path>) -> Option<PathBuf> {
    if mark.is_absolute() {
        return Some(mark.to_owned());
    }
    runtime
        .filter(|runtime| runtime.is_absolute())
        .map(|runtime| runtime.join(mark))
}

/// Where a backup publishes, by its settings: nowhere without a remote,
/// or what is wrong with them. Asked to send now, a heavy bundle waits
/// no run at all; a long chain still waits to start again, since that
/// makes the heavy bundle rather than sends one.
fn remote_of(
    settings: &Settings,
    now: bool,
    runtime: Option<&Path>,
) -> std::result::Result<Option<Remote>, &'static str> {
    let Some(url) = settings.remote.as_deref() else {
        return Ok(None);
    };
    if settings.recipients.is_empty() {
        return Err("publishing needs at least one recipient, and the settings name none");
    }
    let mut limits = Limits::default();
    if now {
        limits.heavy_waits_runs = 0;
    }
    let mark = match settings.here.mark.as_deref() {
        None => None,
        Some(mark) => Some(in_runtime_folder(mark, runtime).ok_or(
            "the mark of someone at the machine is relative, and XDG_RUNTIME_DIR names no \
             folder by its whole path for it to be in; give the mark's whole path",
        )?),
    };
    Ok(Some(Remote {
        url: url.to_owned(),
        branch: chain_branch(&settings.machine.clone().unwrap_or_else(short_hostname)),
        recipients: settings.recipients.clone(),
        identities: settings.identities.clone(),
        limits,
        presence: Presence {
            mark,
            seen: settings.here.seen.clone(),
            within: settings.here.within,
            call: settings.here.call.clone(),
            woke: false,
            began: None,
        },
    }))
}

/// What a back-up's line asked of it.
#[derive(Debug, Clone, Copy)]
struct BackingUp {
    yubikey: bool,
    retries: u32,
    now: bool,
}

/// Back up, trying a remote out of reach again as many times as asked.
/// It waits for a backup already running to end, then backs up what that
/// one left: a run that did nothing for another's lock ended done, which
/// the unit's notice takes for a backup that landed, and said so on the
/// desktop while `back-up --now` was still sending, or had dropped. Asked
/// to send now it waits as long as that takes, with him there to stop it;
/// otherwise for `ANOTHER_ENDS_WITHIN`, and then leaves the hour to the
/// other with `LEFT_TO_ANOTHER`: an hourly run that sat out its two hours
/// behind a checkpoint going up by hand would be stopped as failed, and
/// a Mac's behind a prompt nobody answers would never end.
///
/// The run asks once whether the machine slept or started since the last
/// (away.rs), and every try of it is told the same: a try minutes later
/// is no further from him sitting down. It also says what the machine's
/// clocks read as it began, so a try after a sleep in the middle of the
/// run reads as woken too (presence.rs).
fn run_back_up(
    context: &Context,
    settings: &Settings,
    sources: &Sources,
    remote: Option<&Remote>,
    asking: BackingUp,
    backend: &mut impl Backend,
) -> std::result::Result<(), Failure> {
    let plugins = if asking.yubikey {
        Plugins::yubikey()
    } else {
        Plugins::none()
    };
    let repo = &settings.repository;
    // A run can count its own tries where systemd can't: its start limit is
    // a window of time, which tries slow to fail would outlast.
    // One lock for every try, held through the waits between them: a run
    // waiting to try again is still the backup that's running, and a lock
    // taken afresh each try was at times still held from the last on macOS.
    let mut lock = locked(repo, false).map_err(|error| broke(&error))?;
    if lock.is_none() {
        say(
            context,
            &format!(
                "{} another backup is running; waiting for it to end",
                stamp()
            ),
        );
        lock = if asking.now {
            locked(repo, true)
        } else {
            locked_once_free(repo, backend)
        }
        .map_err(|error| broke(&error))?;
    }
    let Some(_lock) = lock else {
        say(
            context,
            &format!(
                "{} another backup is still running after {} minutes; this run leaves the hour to it",
                stamp(),
                ANOTHER_ENDS_WITHIN.as_secs() / 60
            ),
        );
        answer(context, &backed_up(None, 0));
        // Its line says so already, and nothing failed, so the journal is
        // given no error's line for it.
        return Err(
            Failure::new(LEFT_TO_ANOTHER, "another backup is still running").said_already(),
        );
    };
    let remote = match remote {
        Some(remote) if remote.presence.known() => {
            let mut remote = remote.clone();
            remote.presence.woke = away::woke(repo).map_err(|error| broke(&error))?;
            remote.presence.began = Clocks::now();
            Some(remote)
        }
        other => other.cloned(),
    };
    let remote = remote.as_ref();
    let mut outcome = Outcome::default();
    let mut tries = 0;
    for retry in 0..=asking.retries {
        if retry > 0 {
            backend.sleep(retry_wait(retry));
        }
        outcome = backend
            .back_up(sources, repo, remote, &plugins)
            .map_err(|error| broke(&error))?;
        tries = retry + 1;
        say(
            context,
            &format!(
                "{} {}{}",
                stamp(),
                try_of(retry, asking.retries),
                describe(&outcome)
            ),
        );
        if !outcome.unreachable {
            break;
        }
    }
    answer(context, &backed_up(Some(&outcome), tries));
    if let Some(why) = &outcome.refused {
        return Err(Failure::new(Exit::Failed, "the backup was refused").because(why));
    }
    if let Some(why) = &outcome.publish_error {
        return Err(Failure::new(Exit::Failed, "the backup couldn't publish").because(why));
    }
    if outcome.waiting_for_away.is_some() {
        // As above: what waits is in the run's line, and nothing failed.
        return Err(
            Failure::new(WAITS_FOR_AWAY, "a heavy bundle waits for Joel to be away").said_already(),
        );
    }
    Ok(())
}

/// What a back-up came to, as JSON's facts: its last try's, or none of
/// one that left the hour to another backup.
fn backed_up(outcome: Option<&Outcome>, tries: u32) -> Value {
    let outcome = outcome.cloned().unwrap_or_default();
    json!({
        "schema": "quest-backup.back-up/1",
        "left_to_another": tries == 0,
        "tries": tries,
        "commit": outcome.commit,
        "sealed": outcome.sealed,
        "pushed": outcome.pushed,
        "pushes": outcome.pushes,
        "pushes_landed": outcome.pushes_landed,
        "push_bytes": outcome.push_bytes,
        "paced_seconds": outcome.paced.as_secs(),
        "waiting_bundles": outcome.waiting_for_away.map(|waiting| waiting.bundles),
        "refused": outcome.refused,
        "publish_error": outcome.publish_error,
    })
}

/// What a restore's line asked of it.
struct Restoring<'a> {
    source: &'a str,
    asked: &'a Asked,
    snapshot: Option<&'a Path>,
    yubikey: bool,
}

/// Restore a machine's chain into the stores.
fn run_restore(
    context: &Context,
    settings: &Settings,
    sources: &Sources,
    restoring: &Restoring,
    backend: &mut impl Backend,
) -> std::result::Result<(), Failure> {
    let identities: Vec<PathBuf> = if restoring.yubikey {
        Vec::new()
    } else {
        settings
            .identities
            .iter()
            .filter(|identity| identity.is_file())
            .cloned()
            .collect()
    };
    let plugins = if restoring.yubikey {
        Plugins::yubikey()
    } else {
        Plugins::none()
    };
    let Some(url) = settings.remote.as_deref() else {
        return Err(Failure::new(Exit::Config, "its settings can't be used")
            .because("restoring needs a remote, and the settings name none"));
    };
    if identities.is_empty() && plugins.is_empty() {
        return Err(Failure::new(Exit::Usage, "nothing here can open the chain")
            .because("none of the identities the settings name exists")
            .try_this(format!(
                "quest-backup restore --from {} --yubikey",
                terminal_kit::failure::shell_word(restoring.source)
            )));
    }
    let snapshot = restoring.snapshot.map_or_else(
        || {
            PathBuf::from(sources.places.expand("$XDG_STATE_HOME"))
                .join("quest-backup")
                .join(format!("before-restore-{}", local_time(c"%Y%m%dT%H%M%S")))
        },
        Path::to_owned,
    );
    let restored = {
        // A backup holds the lock through its tries' waits, most of an hour
        // at the longest, so a restore that waits says what it waits for:
        // on stderr, as a wait is, where a pipe and JSON's reader see it.
        let mut lock = locked(&settings.repository, false).map_err(|error| broke(&error))?;
        if lock.is_none() {
            // A stderr that has gone away has nobody left to tell.
            let waiting = context.wait("waiting for a backup that is running").ok();
            lock = locked(&settings.repository, true).map_err(|error| broke(&error))?;
            if let Some(waiting) = waiting {
                let _ = waiting.done("the backup ended");
            }
        }
        let _lock = lock;
        let scratch = Scratch::new().map_err(|error| broke(&error))?;
        backend
            .open_chain(
                url,
                &chain_branch(restoring.source),
                &identities,
                &scratch.join("chain.git"),
                &plugins,
            )
            .and_then(|backup| restore(&backup, sources, &snapshot, restoring.asked))
    };
    match restored {
        Ok(restored) => {
            say(
                context,
                &describe_restore(&restored, restoring.asked.dry_run),
            );
            answer(
                context,
                &restored_as_facts(&restored, restoring.asked.dry_run),
            );
            Ok(())
        }
        Err(Error::Refused(why)) => {
            Err(Failure::new(Exit::Refused, "the restore was refused").because(why))
        }
        Err(error) => Err(broke(&error)),
    }
}

/// What a restore did, or with a dry run would do, as JSON's facts.
fn restored_as_facts(restored: &Restored, dry_run: bool) -> Value {
    json!({
        "schema": "quest-backup.restore/1",
        "dry_run": dry_run,
        "added": restored.added,
        "replaced": restored.replaced,
        "kept": restored.kept,
        "rules": restored.rules,
        "rule_ids": restored.rule_ids,
        "facts": restored.facts,
        "snapshot": restored.snapshot,
    })
}

/// Which try a run's line comes from, out of how many it may make, or
/// nothing for a run that tries once.
fn try_of(retry: u32, retries: u32) -> String {
    if retries == 0 {
        return String::new();
    }
    format!(
        "try {} of {}: ",
        u64::from(retry) + 1,
        u64::from(retries) + 1
    )
}

/// Say a line on stdout, at once, so a log shows it as it happens, to a
/// person: asked for JSON, the facts `answer` gives are the whole answer.
/// A control character is said as a question mark, since a line can carry
/// what the remote's git said, and a terminal or a log read later would
/// obey an escape in it.
fn say(context: &Context, line: &str) {
    if !context.format().is_json() {
        let line: String = line
            .chars()
            .map(|letter| if letter.is_control() { '?' } else { letter })
            .collect();
        // A log that can't be written has nobody left to tell.
        let _ = context.say(&format!("{line}\n"));
    }
}

/// Give a run's facts on stdout, where JSON was asked for.
fn answer(context: &Context, facts: &Value) {
    if context.format().is_json() {
        // As `say`: a pipe that has gone away has nobody left to tell.
        let _ = context.answer(facts);
    }
}

/// The branch a machine's chain is pushed to.
fn chain_branch(machine: &str) -> String {
    format!("age/{machine}")
}

#[cfg(test)]
mod tests;
