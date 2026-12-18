//! omni: one command over every command of ours, so Joel learns one way
//! in rather than a hundred names (docs/commands.md, One Command).
//!
//! ```text
//! omni                                 its help: status, help and the six parts
//! omni status                          how the whole system stands, as system status says
//! omni <part>                          the part's help: its nouns
//! omni <part> <noun>                   the noun's help: its actions
//! omni <part> <noun> <action> [words]  the action's command, given the words after it
//! omni <noun> ...                      the same, typed without its part, unlisted
//! ```
//!
//! It routes and replaces nothing: routes.json, core's table, names the
//! command each part, noun and action runs, and omni becomes that command
//! with every word after the action, so its terminal, signals, answers
//! and exit are the command's own. resolve.rs reads where a line goes
//! before the kit does; commands.rs builds the help and answers the rest.
//!
//! Tab is answered from that help, up to an action. Past one the words
//! are the command's, so where the table says the command completes,
//! omni becomes it there too, asked what the kit's script asked omni,
//! and answers from its own help where the command can't start.
//!
//! The help of an action, or of a noun run whole, draws the options of
//! the command it runs: asked for as text, omni asks that command what
//! it says of itself first (own.rs), and draws the leaf as its table
//! alone has it where the command says nothing.

mod commands;
mod own;
mod resolve;
mod table;
#[cfg(test)]
mod testing;

use std::ffi::OsString;
use std::io;
use std::os::unix::process::CommandExt as _;
use std::process::{Command, ExitCode};

use terminal_kit::{Environment, Exit, Failure, Help};

use crate::resolve::Plan;
use crate::table::Table;

/// Core's table, built in, so every line omni answers is one its tests read.
const ROUTES: &str = include_str!("../routes.json");

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let table = match Table::read(ROUTES) {
        Ok(table) => table,
        Err(why) => {
            return terminal_kit::main(&handing(&[]), VERSION, |_| {
                Err(Failure::new(Exit::Bug, "omni's table can't be read").because(why))
            });
        }
    };
    let typed: Vec<OsString> = std::env::args_os().skip(1).collect();
    let mut help = commands::help_for(&table, &typed);
    // A word that isn't text goes to the kit, which refuses it as asked
    // wrongly rather than letting it reach a command.
    let args: Option<Vec<String>> = typed
        .iter()
        .map(|arg| arg.clone().into_string().ok())
        .collect();
    // Tab past a route to a command that knows its own names is that
    // command's to answer, asked as omni was. Where it can't start, as
    // on a machine without it, the asking is omni's own again.
    let handed = |args: &Vec<String>| resolve::tab_handed_on(&table, &help, args);
    if let Some(asked) = args.as_ref().and_then(handed) {
        tab_asked_of(&asked);
    }
    let environment = Environment::here();
    let (plan, spelt) = args.map_or((Plan::Kit, Vec::new()), |args| {
        resolve::plan_typed(&table, &help, &args, &environment)
    });
    // A leaf's help draws what the command it runs says of itself, which
    // that command is asked now, by the line as it's read: `omni my se li
    // -h` at a terminal asks what `omni mycelium session list -h` does.
    if plan == Plan::Kit
        && let Some(own) = resolve::help_asked_of(&table, &spelt).and_then(|runs| own::asked(&runs))
    {
        help = commands::help_knowing(&table, &typed, Some(&own));
    }
    // A planned run's kit reads the line spelt, so it meets `end` where a
    // cut was typed for it; the kit's own line it reads, cuts and all, as
    // typed.
    let spelt = spelt.into_iter().map(OsString::from).collect();
    match plan {
        Plan::Kit => terminal_kit::main(&help, VERSION, |context| {
            Err(become_it(&commands::answer(&table, context)?))
        }),
        Plan::Run { words, end } => {
            terminal_kit::main_on(&handing(&[end.as_str()]), VERSION, spelt, |_| {
                Err(become_it(&words))
            })
        }
        Plan::Refuse { flag, end } => {
            terminal_kit::main_on(&handing(&[end.as_str()]), VERSION, spelt, |_| {
                Err(resolve::refusal(&flag))
            })
        }
    }
}

/// omni as the kit runs a line already planned: every word handed on, so
/// the kit reads none, and a `-h` only before `ends`, where resolve.rs
/// has already found none, so the run always reaches its body and ends
/// as the kit ends a failure.
fn handing(ends: &[&str]) -> Help {
    Help::new("omni", commands::ABOUT).hands_words_on(ends)
}

/// Becomes the command `asked` names to answer Tab, returning only
/// where it can't start. Nothing is said of that: omni's own help then
/// answers the asking as it did before the command completed, and the
/// line entered says the command isn't here.
fn tab_asked_of(asked: &[String]) {
    if let Some((program, rest)) = asked.split_first() {
        let _unstarted = Command::new(program).args(rest).exec();
    }
}

/// Becomes the command `words` name, returning only when it can't start.
fn become_it(words: &[String]) -> Failure {
    let Some((program, rest)) = words.split_first() else {
        return Failure::new(Exit::Bug, "omni was given no command to run");
    };
    unstarted(program, &Command::new(program).args(rest).exec())
}

/// Why `program` didn't start, from what the system said of it: one
/// PATH lacks is no failure of omni's, and has an exit of its own.
fn unstarted(program: &str, error: &io::Error) -> Failure {
    if error.kind() == io::ErrorKind::NotFound {
        Failure::new(
            Exit::Unavailable,
            format!("{program} isn't on this machine"),
        )
        .because("omni runs it from PATH, and no program there has that name")
    } else {
        Failure::new(Exit::Failed, format!("omni couldn't start {program}"))
            .because(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, DirBuilder};
    use std::os::unix::fs::DirBuilderExt as _;
    use std::{env, process};

    use super::*;

    #[test]
    fn a_program_that_isnt_there_is_said_so_by_the_system_itself() {
        // A name in a folder this test made anew, which only this
        // account writes into, so nothing is searched for and no program
        // can take this test's place: the system says there is none, and
        // that reaches the answer through the handing over.
        let folder = env::temp_dir().join(format!("omni-{}-holds-nothing", process::id()));
        let _ = fs::remove_dir(&folder);
        DirBuilder::new()
            .mode(0o700)
            .create(&folder)
            .unwrap_or_else(|error| panic!("making {}: {error}", folder.display()));
        let program = folder.join("open-work").to_string_lossy().into_owned();
        let lacked = become_it(&[program.clone(), "show".to_owned()]);
        let _ = fs::remove_dir(&folder);
        assert_eq!(lacked.exit, Exit::Unavailable, "{lacked:?}");
        assert_eq!(lacked.what, format!("{program} isn't on this machine"));
    }

    #[test]
    fn a_program_the_path_lacks_is_said_not_to_be_on_this_machine() {
        // A route may name a program only some accounts carry, as open
        // work's does, and this is its answer on every other: not a
        // failure of omni's, so a script can tell the two apart.
        let lacked = unstarted("open-work", &io::ErrorKind::NotFound.into());
        assert_eq!(lacked.exit, Exit::Unavailable, "{lacked:?}");
        assert_eq!(lacked.what, "open-work isn't on this machine");
        let barred = unstarted("open-work", &io::ErrorKind::PermissionDenied.into());
        assert_eq!(barred.exit, Exit::Failed, "{barred:?}");
        assert_eq!(barred.what, "omni couldn't start open-work");
    }
}
