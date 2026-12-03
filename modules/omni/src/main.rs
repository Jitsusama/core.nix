//! omni: one command over every command of ours, so Joel learns one way
//! in rather than a hundred names (docs/commands.md, One Command).
//!
//! ```text
//! omni                          this help: every part, noun and action
//! omni status                   how the whole system stands, as system status says
//! omni <part>                   the part's nouns
//! omni <part> <noun> ...        the noun, reached through its part
//! omni <noun>                   its actions, or the command it runs whole
//! omni <noun> <action> [words]  the action's command, given the words after it
//! ```
//!
//! It routes and replaces nothing: routes.json, core's table, names the
//! command each part, noun and action runs, and omni becomes that command
//! with every word after the action, so its terminal, signals, answers
//! and exit are the command's own. resolve.rs reads where a line goes
//! before the kit does; commands.rs builds the help and answers the rest.

mod commands;
mod resolve;
mod table;
#[cfg(test)]
mod testing;

use std::ffi::OsString;
use std::io;
use std::os::unix::process::CommandExt as _;
use std::process::{Command, ExitCode};

use terminal_kit::{Environment, Exit, Failure, Help};

use crate::commands::Answer;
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
    let help = commands::help_for(&table, &typed);
    // A word that isn't text goes to the kit, which refuses it as asked
    // wrongly rather than letting it reach a command.
    let args: Option<Vec<String>> = typed
        .into_iter()
        .map(|arg| arg.into_string().ok())
        .collect();
    let environment = Environment::here();
    let (plan, spelt) = args.map_or((Plan::Kit, Vec::new()), |args| {
        resolve::plan_typed(&table, &help, &args, &environment)
    });
    // A planned run's kit reads the line spelt, so it meets `end` where a
    // cut was typed for it; the kit's own line it reads, cuts and all, as
    // typed.
    let spelt = spelt.into_iter().map(OsString::from).collect();
    match plan {
        Plan::Kit => terminal_kit::main(&help, VERSION, |context| {
            match commands::answer(&table, &help, context)? {
                Answer::Say(text) => said(context.say(&text)),
                Answer::Run(words) => Err(become_it(&words)),
            }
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

/// Text said, a reader that stopped early, as `head` does, ending it.
fn said(written: io::Result<()>) -> Result<(), Failure> {
    written.or_else(|error| match error.kind() {
        io::ErrorKind::BrokenPipe => Ok(()),
        _ => {
            Err(Failure::new(Exit::Failed, "omni couldn't write its answer")
                .because(error.to_string()))
        }
    })
}

/// Becomes the command `words` name, returning only when it can't start.
fn become_it(words: &[String]) -> Failure {
    let Some((program, rest)) = words.split_first() else {
        return Failure::new(Exit::Bug, "omni was given no command to run");
    };
    let error = Command::new(program).args(rest).exec();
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
