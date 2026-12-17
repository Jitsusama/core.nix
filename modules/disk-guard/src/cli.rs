//! The command line: the two daemons, and the commands that answer and
//! exit. It takes the shape every command of ours does (docs/commands.md)
//! from the terminal kit, which reads the shared flags, answers help and
//! says a failure; the guard's own options are read here by hand, since
//! there are few of them and a parser crate would be most of the binary's
//! dependencies.
//!
//! What a command answers is in `reads` (status, journal, plan, explain),
//! what it changes in `acts` (keep, unkeep, clear, footprint, thaw), and
//! the daemons in `daemons`, each changing for its own reason.

mod accounting;
pub use accounting::{
    Beside as AccountBeside, answer as account_answer, answer_beside as account_answer_beside,
    kept_files as account_kept_files, owed_at_a_glance, swapped_at_a_glance, uncounted,
    used_at_a_glance,
};
mod acts;
mod budgets;
mod short;
pub(crate) use acts::shell_path;
#[cfg(target_os = "linux")]
pub use acts::thaw_over;
mod daemons;
mod entries;
mod keeps;
mod reads;
mod store;
mod unread;
mod written;

use crate::band::Band;
use crate::config::{Config, Scope};
use crate::units::{Size, Span};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use terminal_kit::{Context, Exit, Failure, Help, flags};

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    User {
        config: Option<PathBuf>,
        state: Option<PathBuf>,
    },
    System {
        config: Option<PathBuf>,
        state: Option<PathBuf>,
    },
    Status,
    Plan {
        config: Option<PathBuf>,
        band: Option<Band>,
        pretend_free: Option<Size>,
        /// Survey every source again rather than read the daemon's last.
        fresh: bool,
    },
    Journal {
        since: Option<Span>,
    },
    CheckConfig {
        file: PathBuf,
    },
    Thaw,
    Explain {
        path: PathBuf,
        config: Option<PathBuf>,
    },
    /// Every folder kept, or the keep covering one.
    Keeps {
        path: Option<PathBuf>,
    },
    /// Never offer what's in a folder, for a reason of Joel's.
    Keep {
        path: PathBuf,
        reason: String,
    },
    Unkeep {
        path: PathBuf,
    },
    /// Clear what the guard would take of a folder now, without waiting.
    Clear {
        path: PathBuf,
    },
    /// What the files under each path take on the disk, which the
    /// machine's guard reads.
    Footprint {
        paths: Vec<PathBuf>,
    },
    /// Where the bytes of the disk a path is on are, `/` when none is
    /// named, its classes counted afresh first when asked.
    Account {
        path: Option<PathBuf>,
        count: bool,
    },
}

/// Where the commands find things, worked out once from the environment.
#[derive(Clone, Debug, PartialEq)]
pub struct Env {
    /// The user daemon's config.
    pub config: PathBuf,
    /// The user daemon's memory and journal.
    pub state: PathBuf,
    /// The user daemon's status file.
    pub status: PathBuf,
    /// The folder the user daemon keeps what need only last until the
    /// next boot in, where that folder is held in memory.
    pub boot: Option<PathBuf>,
    pub system_config: PathBuf,
    /// The system daemon's memory and journal, in a folder any account may
    /// pass through to read the journal alone.
    pub system_state: PathBuf,
    pub system_status: PathBuf,
    pub system_socket: PathBuf,
    /// Where processes are read from: `/proc`.
    pub processes: PathBuf,
}

/// The commands, as they're typed.
const COMMANDS: [&str; 12] = [
    "status",
    "plan",
    "journal",
    "explain",
    "keeps",
    "clear",
    "footprint",
    "account",
    "thaw",
    "check-config",
    "user",
    "system",
];

/// The bands `--band` takes, as they're typed, said when it's given another.
const BANDS: [&str; 4] = ["healthy", "filling", "nearly-full", "critically-full"];

/// The command line's help, which the kit answers `--help` with.
pub fn help() -> Help {
    Help::new(
        "disk-guard",
        "keeps a disk from filling without breaking a build",
    )
    .example(
        "disk-guard",
        "how full each disk is, and what each guard did",
    )
    .example(
        "disk-guard plan",
        "what a pass would clear now, clearing nothing",
    )
    .example("disk-guard account", "where a full disk's bytes really are")
    .subcommand(
        Help::new(
            "status",
            "each guard's disks, last pass and biggest holders",
        )
        .example("disk-guard status", "the same as bare disk-guard")
        .example("disk-guard status --json", "as disk-guard.status/1")
        .exit(Exit::Unavailable, "no guard is running to ask"),
    )
    .subcommand(plan())
    .subcommand(
        Help::new("journal", "what the guards did, oldest first")
            .example("disk-guard journal", "everything the guards kept")
            .example("disk-guard journal --since 1h", "the last hour")
            .option("--since SPAN", "only what's newer, such as 1h or 2d"),
    )
    .subcommand(
        Help::new("explain", "why a path stays or would go, band by band")
            .example("disk-guard explain ~/src/a/target", "what holds it")
            .argument("<path>", "what to explain")
            .option(CONFIG.0, CONFIG.1)
            .exit(Exit::NotFound, "the path isn't there")
            .exit(Exit::Config, "the config can't be read"),
    )
    .subcommand(keeps())
    // The words a keep was made and let go with before `keeps`, which
    // still answer for whatever typed them, offered nowhere.
    .subcommand(
        Help::new("keep", "never offer what's in a folder, for your reason")
            .example("disk-guard keep ~/vms mine", "never offer ~/vms")
            .argument("<folder>", "what to keep")
            .argument("<why>...", "your reason, said where it's kept")
            .exit(Exit::NotFound, "the folder isn't there")
            .unlisted(),
    )
    .subcommand(
        Help::new("unkeep", "let a kept folder go again")
            .example("disk-guard unkeep ~/vms", "offer ~/vms again")
            .argument("<folder>", "a folder kept")
            .unlisted(),
    )
    .subcommand(clear())
    .subcommand(
        Help::new("footprint", "what files really take on the disk")
            .example("disk-guard footprint ~/vms", "its blocks, not its size")
            .argument("<path>...", "each file or folder")
            .exit(Exit::Failed, "a footprint couldn't be read"),
    )
    .subcommand(accounting::help())
    .subcommand(
        Help::new("thaw", "let every writer the guard froze carry on")
            .example("disk-guard thaw", "every frozen writer runs again")
            .exit(Exit::Failed, "a scope wasn't thawed")
            .exit(Exit::Unavailable, "the service manager isn't answering"),
    )
    .subcommand(
        Help::new("check-config", "whether a file is a config the guard reads")
            .example(
                "disk-guard check-config config.json",
                "read as a guard would",
            )
            .argument("<file>", "the config")
            .exit(Exit::BadInput, "it isn't a config the guard reads"),
    )
    .subcommand(daemon("user", "the account's guard, kept running"))
    .subcommand(daemon(
        "system",
        "the machine's guard, kept running as root",
    ))
    .exit(
        Exit::Failed,
        "it couldn't be done, or a footprint couldn't be read",
    )
    .exit(
        Exit::BadInput,
        "check-config: the file isn't a config the guard reads",
    )
    .exit(Exit::NotFound, "the file or folder named isn't there")
    .exit(Exit::Unavailable, "no guard is running to ask")
    .exit(Exit::TryAgain, "a daemon already runs with that state")
    .exit(
        Exit::Config,
        "the config can't be read, or is the other daemon's",
    )
}

/// `plan`'s help: the one subcommand that pretends.
fn plan() -> Help {
    Help::new("plan", "what a pass would take now, taking nothing")
        .example("disk-guard plan", "what a pass would clear now")
        .example("disk-guard plan --band full", "as if the disk were full")
        .option(CONFIG.0, CONFIG.1)
        .option("--band BAND", "as if the disk were in this band")
        .option("--pretend-free SIZE", "as if this much were free")
        .option("--fresh", "survey every source again")
        .exit(Exit::Config, "the config can't be read")
}

/// `keeps`' help: the folders kept, and what's done to one.
fn keeps() -> Help {
    Help::new("keeps", "the folders never offered, each with your reason")
        .example("disk-guard keeps", "every folder kept, by whom and why")
        .example("disk-guard keeps ~/vms/a", "the keep that covers it")
        .example("disk-guard keeps ~/vms add mine", "never offer ~/vms")
        .argument("<folder>", "a folder kept, or one within it")
        .subcommand(
            // Every word after `add` is the reason, a person's own, so
            // the kit takes no flag from among them: one that reads as a
            // flag is kept as the word it was typed as, and only a first
            // word of `-h` or `--help` asks for help.
            Help::new("add", "never offer what's in it, for your reason")
                .example("disk-guard keeps ~/vms add mine", "never offer ~/vms")
                .argument("<why>...", "your reason, kept as it's typed")
                .exit(Exit::NotFound, "the folder isn't there")
                .keeps_words_as_typed(),
        )
        .subcommand(
            Help::new("remove", "offer what's in it again")
                .example("disk-guard keeps ~/vms remove", "offer ~/vms again")
                .exit(Exit::Failed, "the keep couldn't be let go"),
        )
        .exit(Exit::NotFound, "nothing kept covers that folder")
}

/// `clear`'s help, which asks the running guard.
fn clear() -> Help {
    Help::new("clear", "clear what the guard would take of a folder now")
        .example("disk-guard clear ~/src/a", "its builds and caches")
        .argument("<folder>", "what to clear")
        .exit(Exit::Failed, "it couldn't be cleared")
        .exit(Exit::NotFound, "the folder isn't there")
        .exit(Exit::Unavailable, "no guard is running to ask")
}

impl Env {
    /// Where the daemon of `scope` keeps its state, the folder `named`
    /// by hand or else its own, and with it where it keeps what need
    /// only last until the next boot. An account's guard on its own
    /// state has a folder for that; one whose state is named by hand
    /// keeps everything in the folder named, so one tried beside the
    /// machine's own writes nothing where that one reads. The machine's
    /// guard has none: what lasts a boot is the survey a plan reads, and
    /// no plan reads the machine's. The two are answered together, so
    /// the folder for the boot is never judged by a state already
    /// replaced by its default. One whose state the environment moved
    /// is told from the machine's own by nothing, here as for its
    /// status.
    pub fn kept_by(
        &self,
        scope: crate::config::Scope,
        named: Option<PathBuf>,
    ) -> (PathBuf, Option<PathBuf>) {
        let (own, boot) = match scope {
            crate::config::Scope::User => (&self.state, self.boot.as_ref()),
            crate::config::Scope::System => (&self.system_state, None),
        };
        let boot = boot.filter(|_| named.is_none()).cloned();
        (named.unwrap_or_else(|| own.clone()), boot)
    }

    /// The places the XDG base directories, the account and this platform
    /// give.
    pub fn from_environment() -> Env {
        let var = |name: &str| {
            std::env::var_os(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        // SAFETY: geteuid only reads the process's own credentials.
        let uid = unsafe { libc::geteuid() };
        #[cfg(target_os = "macos")]
        let temp = crate::macos::account_temp();
        #[cfg(not(target_os = "macos"))]
        let temp = None;
        Env::for_os(std::env::consts::OS, var, uid, temp)
    }

    /// The places on `os`, as Rust names it, given the environment `var`
    /// reads, the account `uid` and `temp`, the folder a Mac says it
    /// keeps for the account's temporary files. A Mac keeps a daemon's
    /// state in /var/db and what lasts a boot in /var/run, and has no
    /// runtime directory for an account: its own temporary directory,
    /// which launchd gives an agent, lasts until the next boot too. It
    /// is the system's word for that folder before any variable's: a
    /// shell's may be a harness's own, and a command reading by it looks
    /// where no daemon writes.
    pub fn for_os(
        os: &str,
        var: impl Fn(&str) -> Option<PathBuf>,
        uid: u32,
        temp: Option<PathBuf>,
    ) -> Env {
        let home = var("HOME").unwrap_or_else(|| PathBuf::from("/"));
        let config = var("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
        let state = var("XDG_STATE_HOME").unwrap_or_else(|| home.join(".local/state"));
        let mac = os == "macos";
        // Only a Mac names such a folder, and only a whole path names
        // one: a relative one is read from each process's own folder.
        let temp = temp.filter(|folder| mac && folder.is_absolute());
        let runtime = temp.or_else(|| var("XDG_RUNTIME_DIR")).unwrap_or_else(|| {
            if mac {
                var("TMPDIR").unwrap_or_else(|| home.join("Library/Caches"))
            } else {
                PathBuf::from(format!("/run/user/{uid}"))
            }
        });
        let (system_state, system_run) = if mac {
            ("/var/db/disk-guard", "/var/run/disk-guard")
        } else {
            ("/var/lib/disk-guard", "/run/disk-guard")
        };
        Env {
            config: config.join("disk-guard/config.json"),
            state: state.join("disk-guard"),
            status: runtime.join("disk-guard/status.json"),
            // A Mac's are folders on its disk, so nothing is spared a
            // write by being kept there.
            boot: (!mac).then(|| runtime.join("disk-guard")),
            system_config: PathBuf::from("/etc/disk-guard/config.json"),
            system_state: PathBuf::from(system_state),
            system_status: Path::new(system_run).join("status.json"),
            system_socket: Path::new(system_run).join("socket"),
            processes: PathBuf::from("/proc"),
        }
    }
}

/// The flag every command reading a config takes, said once.
const CONFIG: (&str, &str) = ("--config FILE", "read this config, not the daemon's own");

/// A guard's daemon, as its service runs it.
fn daemon(name: &str, about: &str) -> Help {
    Help::new(name, about)
        .example(&format!("disk-guard {name}"), "as its service runs it")
        .option(CONFIG.0, CONFIG.1)
        .option("--state DIR", "where it keeps its state, status and socket")
        .exit(Exit::TryAgain, "a daemon already runs with that state")
        .exit(
            Exit::Config,
            "the config can't be read, or is the other daemon's",
        )
}

/// The command line asked wrongly: what was wrong, and where to read how.
fn asked(what: impl Into<String>) -> Failure {
    Failure::new(Exit::Usage, what).try_this("disk-guard --help")
}

/// The words a shell handed the guard, put as the kit reads them. It
/// takes only text, and refused a folder named in another encoding
/// before the guard read a word, so a keep or a clear couldn't be asked
/// of one by its name. Such a word goes in as the guard's files keep
/// such a path (`state::paths::text`), opened by a NUL, which no word a
/// shell hands over holds: `parse` reads it back by its bytes where it
/// reads a path, and refuses it anywhere else as the kit did.
pub fn arguments(given: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    given
        .into_iter()
        .map(|word| match word.into_string() {
            Ok(word) => OsString::from(word),
            Err(word) => OsString::from(crate::state::paths::text(Path::new(&word))),
        })
        .collect()
}

/// The path a word names, by its bytes where `arguments` put it so.
fn named(word: &str) -> PathBuf {
    crate::state::paths::path(word)
}

/// Refuses a word that isn't UTF-8 where it's read as text, in the
/// kit's own words for one.
fn text(word: &str) -> Result<(), Failure> {
    if !word.starts_with('\0') {
        return Ok(());
    }
    let shown = named(word);
    let shown = shown.to_string_lossy();
    Err(Failure::new(Exit::Usage, "an argument isn't UTF-8 text")
        .because(format!("{shown} can't be read as text")))
}

/// The arguments the kit left after the shared flags, read into a
/// command. Nothing at all asks for the status, the common read.
pub fn parse(args: &[String]) -> Result<Command, Failure> {
    let Some((name, rest)) = args.split_first() else {
        return Ok(Command::Status);
    };
    text(name)?;
    let (rest, why) = if name == "keeps" {
        reason_apart(rest)
    } else {
        (rest, None)
    };
    let mut options = Options::read(rest)?;
    let command = match name.as_str() {
        "user" => Command::User {
            config: options.path("--config"),
            state: options.path("--state"),
        },
        "system" => Command::System {
            config: options.path("--config"),
            state: options.path("--state"),
        },
        "status" => Command::Status,
        "plan" => Command::Plan {
            config: options.path("--config"),
            band: options
                .value("--band")?
                .map(|band| {
                    serde_json::from_value(Value::String(band.clone())).map_err(|_| {
                        asked(format!("{band:?} is not a band"))
                            .because(format!("the bands are {}", flags::or(&BANDS)))
                    })
                })
                .transpose()?,
            pretend_free: options
                .value("--pretend-free")?
                .map(|size| Size::parse(&size).map_err(asked))
                .transpose()?,
            fresh: options.flag("--fresh"),
        },
        "journal" => Command::Journal {
            since: options
                .value("--since")?
                .map(|span| Span::parse(&span).map_err(asked))
                .transpose()?,
        },
        "check-config" => Command::CheckConfig {
            file: options.one("check-config takes one file")?,
        },
        "thaw" => Command::Thaw,
        "keeps" => kept_how(std::mem::take(&mut options.positional), why)?,
        "keep" => {
            let (path, reason) = kept(std::mem::take(&mut options.positional))?;
            Command::Keep { path, reason }
        }
        "unkeep" => Command::Unkeep {
            path: options.one("unkeep takes one path")?,
        },
        "clear" => Command::Clear {
            path: options.one("clear takes one folder")?,
        },
        "footprint" => {
            if options.positional.is_empty() {
                return Err(asked("footprint takes one path or more"));
            }
            let paths = std::mem::take(&mut options.positional)
                .iter()
                .map(|word| named(word))
                .collect();
            Command::Footprint { paths }
        }
        "account" => {
            let path = match std::mem::take(&mut options.positional).as_slice() {
                [] => None,
                [one] => Some(named(one)),
                _ => return Err(asked("account takes one path at most")),
            };
            let count = options.flag("--count");
            Command::Account { path, count }
        }
        "explain" => {
            let config = options.path("--config");
            Command::Explain {
                path: options.one("explain takes one path")?,
                config,
            }
        }
        _ => return Err(flags::unknown("command", name, &COMMANDS).try_this("disk-guard --help")),
    };
    options.finished()?;
    Ok(command)
}

/// `keeps`' words cut after the `add` that follows its folder, and the
/// reason's after it: the kit hands those on, so each is as it was typed
/// and none is read as an option. A `--` opening them is left out, as it
/// was where a reason needed one to begin with a dash.
fn reason_apart(words: &[String]) -> (&[String], Option<&[String]>) {
    let folder = usize::from(words.first().is_some_and(|word| word == "--"));
    if words.get(folder + 1).is_none_or(|word| word != "add") {
        return (words, None);
    }
    let (ours, why) = words.split_at(folder + 2);
    let why = match why.split_first() {
        Some((dashes, rest)) if dashes == "--" => rest,
        _ => why,
    };
    (ours, Some(why))
}

/// What `keeps` is asked: nothing for every keep, a folder for the one
/// covering it, and after the folder what's done to its keep, `why`
/// being the words after `add`.
fn kept_how(words: Vec<String>, why: Option<&[String]>) -> Result<Command, Failure> {
    let mut words = words.into_iter();
    let Some(folder) = words.next().map(|word| named(&word)) else {
        return Ok(Command::Keeps { path: None });
    };
    let rest: Vec<String> = words.collect();
    rest.iter()
        .chain(why.unwrap_or_default())
        .try_for_each(|word| text(word))?;
    match rest.split_first() {
        None => Ok(Command::Keeps { path: Some(folder) }),
        Some((add, _)) if add == "add" => {
            let reason = why.unwrap_or_default().join(" ");
            if reason.trim().is_empty() {
                return Err(asked("keeps FOLDER add needs a reason, after add"));
            }
            Ok(Command::Keep {
                path: folder,
                reason: reason.trim().to_owned(),
            })
        }
        Some((remove, [])) if remove == "remove" => Ok(Command::Unkeep { path: folder }),
        Some((remove, _)) if remove == "remove" => {
            Err(asked("keeps FOLDER remove takes nothing after it"))
        }
        Some((word, _)) => {
            Err(flags::unknown("command", word, &["add", "remove"])
                .try_this("disk-guard keeps --help"))
        }
    }
}

/// A keep's folder and its reason, the words after the folder.
fn kept(words: Vec<String>) -> Result<(PathBuf, String), Failure> {
    let mut words = words.into_iter();
    let path = words
        .next()
        .map(|word| named(&word))
        .ok_or_else(|| asked("keep takes a folder and a reason"))?;
    let reason: Vec<String> = words.collect();
    reason.iter().try_for_each(|word| text(word))?;
    let reason = reason.join(" ");
    if reason.trim().is_empty() {
        return Err(asked("keep needs a reason, after the folder"));
    }
    Ok((path, reason.trim().to_owned()))
}

/// Options as `--name value` and `--flag`, and anything else. After `--`
/// every word is the command's own, as a folder or a reason may begin
/// with a dash.
struct Options {
    named: Vec<(String, Option<String>)>,
    positional: Vec<String>,
}

/// The options that take no value.
const FLAGS: [&str; 2] = ["--fresh", "--count"];

impl Options {
    fn read(args: &[String]) -> Result<Options, Failure> {
        let mut options = Options {
            named: Vec::new(),
            positional: Vec::new(),
        };
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            if arg == "--" {
                options.positional.extend(args.cloned());
                break;
            }
            if !arg.starts_with("--") {
                options.positional.push(arg.clone());
                continue;
            }
            if options.named.iter().any(|(seen, _)| seen == arg) {
                return Err(asked(format!("{arg} is given twice")));
            }
            let value = if FLAGS.contains(&arg.as_str()) {
                None
            } else {
                Some(
                    args.next()
                        .ok_or_else(|| asked(format!("{arg} needs a value")))?
                        .clone(),
                )
            };
            options.named.push((arg.clone(), value));
        }
        Ok(options)
    }

    /// The option named `name` and its value, if it was given.
    fn take(&mut self, name: &str) -> Option<(String, Option<String>)> {
        let at = self.named.iter().position(|(seen, _)| seen == name)?;
        Some(self.named.remove(at))
    }

    /// The value given for `name`, if it was given one, as text.
    fn value(&mut self, name: &str) -> Result<Option<String>, Failure> {
        let value = self.take(name).and_then(|(_, value)| value);
        value.iter().try_for_each(|word| text(word))?;
        Ok(value)
    }

    fn flag(&mut self, name: &str) -> bool {
        self.take(name).is_some()
    }

    fn path(&mut self, name: &str) -> Option<PathBuf> {
        let value = self.take(name).and_then(|(_, value)| value);
        value.map(|word| named(&word))
    }

    /// The one word a command takes, refused in `words` otherwise.
    fn one(&mut self, words: &str) -> Result<PathBuf, Failure> {
        match self.positional.as_slice() {
            [one] => {
                let one = named(one);
                self.positional.clear();
                Ok(one)
            }
            _ => Err(asked(words)),
        }
    }

    /// Refuses whatever the command didn't ask for.
    fn finished(self) -> Result<(), Failure> {
        if let Some((name, _)) = self.named.first() {
            return Err(asked(format!("{name} is not an option here")));
        }
        if let Some(arg) = self.positional.first() {
            text(arg)?;
            return Err(asked(format!("{arg:?} is not expected here")));
        }
        Ok(())
    }
}

/// Runs a command that answers and exits, its answer on `out` in the form
/// `context` asks for and its notes on `err`, or the failure it ends with.
pub fn run(
    command: Command,
    env: &Env,
    context: &Context,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), Failure> {
    match command {
        Command::CheckConfig { file } => check_config(&file, context, out),
        Command::Status => reads::status(env, context, out),
        Command::Journal { since } => reads::journal(env, since, context, out, err),
        Command::Plan {
            config,
            band,
            pretend_free,
            fresh,
        } => reads::plan(
            env,
            config.as_deref(),
            (band, pretend_free),
            fresh,
            context,
            out,
        ),
        Command::Explain { path, config } => {
            reads::explain(env, &path, config.as_deref(), context, out)
        }
        Command::User { config, state } => daemons::daemon(env, Scope::User, config, state, err),
        Command::System { config, state } => {
            daemons::daemon(env, Scope::System, config, state, err)
        }
        Command::Thaw => acts::thaw(context, out, err),
        Command::Keeps { path: None } => keeps::every(env, context, out),
        Command::Keeps { path: Some(path) } => keeps::covering(env, &path, context, out),
        Command::Keep { path, reason } => acts::keep(env, &path, &reason, context, out),
        Command::Unkeep { path } => acts::unkeep(env, &path, context, out),
        Command::Clear { path } => acts::clear(env, &path, context, out),
        Command::Footprint { paths } => acts::footprint(env, &paths, context, out),
        Command::Account { path, count } => {
            let path = path.unwrap_or_else(|| PathBuf::from("/"));
            if count {
                accounting::count(env, &path)?;
            }
            accounting::account(env, &path, context, out)
        }
    }
}

/// Reads a config, saying nothing where it's one the guard reads; a file
/// that isn't there, or isn't one, is the input at fault, not the guard's
/// own config.
fn check_config(file: &Path, context: &Context, out: &mut dyn Write) -> Result<(), Failure> {
    let config = read_config(file).map_err(|failure| {
        let exit = if file.exists() {
            Exit::BadInput
        } else {
            Exit::NotFound
        };
        Failure { exit, ..failure }
    })?;
    if context.format().is_json() {
        let scope = match config.scope {
            Scope::User => "user",
            Scope::System => "system",
        };
        let answer = json!({
            "schema": "disk-guard.check-config/1",
            "file": file.to_string_lossy(),
            "scope": scope,
        });
        return context.answer_to(out, &answer).map_err(failed);
    }
    Ok(())
}

/// The config at `path`, or why it can't be the guard's.
fn read_config(path: &Path) -> Result<Config, Failure> {
    let text = fs::read_to_string(path).map_err(|error| {
        Failure::new(Exit::Config, format!("{} can't be read", path.display()))
            .because(error.to_string())
    })?;
    Config::parse(&text).map_err(|why| {
        Failure::new(
            Exit::Config,
            format!("{} isn't a config the guard reads", path.display()),
        )
        .because(why)
    })
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "it takes the error as `map_err` hands it over, so callers write `map_err(failed)`"
)]
fn failed(error: io::Error) -> Failure {
    Failure::new(Exit::Failed, error.to_string())
}

fn wall() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |since| since.as_secs_f64())
}

/// A path as JSON says it: as text, which the command line's own always
/// are.
fn said_path(path: &Path) -> Value {
    Value::from(path.to_string_lossy().into_owned())
}
