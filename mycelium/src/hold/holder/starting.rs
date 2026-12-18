//! How a holder makes each start of its program: the command it
//! runs, the words it runs through, the folder it begins in and what
//! it is told, and what is said of one that didn't start.

use std::fs;
use std::io;
use std::path::Path;

use super::super::environment::keeping_path;
use super::super::{GONE_SAID, PARKED_SAID, REACHED_SAID, turn};
use super::{Files, Holding, WINDOW_VARIABLES, Woke, agents, agents_proxy, began};
use crate::hold;

/// Why `folder` can't be entered, where that is why a program that was
/// to start in it didn't, as the system's `error` of that start has it:
/// only a failure of the kind the folder itself gives is laid to it.
pub(super) fn entering(folder: &Path, error: &io::Error) -> Option<io::Error> {
    // A folder is entered where what it holds can be looked up in it.
    let entering = fs::metadata(folder.join(".")).err()?;
    (entering.kind() == error.kind()).then_some(entering)
}

/// Why a program that was to start in `folder` didn't, by the system's
/// `error`: where it is the folder that can't be entered, as a worker
/// login's home can't by the account its node holds as, said as that,
/// with the folder and how a start names another, since the system's
/// own words name neither. The folder is its asker's word, so it is
/// said escaped and within quotes, in one line that ends in these
/// words, and whoever reads it may stand on another machine or be
/// starting a parked program again. Only a failure the folder gives
/// is laid to it ([`entering`]); any other is said as it was.
pub(super) fn not_started(folder: &Path, error: io::Error) -> io::Error {
    let Some(entering) = entering(folder, &error) else {
        return error;
    };
    let folder = folder.display().to_string();
    io::Error::new(
        entering.kind(),
        format!(
            "it starts in \"{}\", which the account holding it can't enter ({entering}); \
             a start names another folder with --folder",
            folder.escape_debug()
        ),
    )
}

/// How `command` starts, as `holding` says and inside the words
/// `through`, its holding's as they read for this start
/// ([`hold::launcher::Launcher::through`]), told its wake, next-command
/// and steers files, and whether nobody is sure to watch it, by what
/// `woke` it if anything did. What `command` hands its session
/// through `env` is set in the program's environment and named in no
/// word it starts by ([`hold::hands`]).
pub(super) fn starting(
    holding: &Holding<'_>,
    through: &[String],
    command: &[String],
    files: &Files,
    woke: Option<Woke>,
) -> io::Result<tokio::process::Command> {
    // Only the node gives a start words to run through, and its words
    // end in the person's login shell: a terminal's hold has none.
    let by_the_node = !holding.through.is_empty();
    let unwatched = began::said(by_the_node, woke, turn::resumed(command).is_some());
    let hands = hold::hands::apart(command);
    let words: Vec<&String> = through.iter().chain(&hands.shown).collect();
    let Some((program, arguments)) = words.split_first() else {
        return Err(io::Error::other("there is nothing to start"));
    };
    // The person's environment goes first, so what the holder says and
    // takes away below is its own whatever that environment holds.
    let person = holding.environment.now();
    let proxy = agents_proxy(&person, std::env::var("XDG_RUNTIME_DIR").ok().as_deref());
    let mut command = tokio::process::Command::new(program);
    // A holder standing in its folder already, as one told to start
    // exactly where the node judged does, lets its program begin where it
    // stands, never finding the folder again by a name that may lead
    // elsewhere by then.
    if std::env::current_dir().ok().as_deref() != Some(holding.folder) {
        command.current_dir(holding.folder);
    }
    command
        .args(arguments)
        .envs(keeping_path(person, std::env::var("PATH").ok().as_deref()))
        // After the person's, as `env` sets them over whatever it finds.
        .envs(hands.handed.iter().map(|(name, value)| (name, value)))
        .env("MYCELIUM_REALM", holding.realm)
        .env(hold::HELD_SAID, holding.id)
        .env(hold::WAKE_SAID, &files.waking)
        .env(hold::AGAIN_SAID, &files.naming)
        .env("MYCELIUM_STEERS", &files.steering)
        .env(GONE_SAID, &files.gone)
        .env(PARKED_SAID, &files.parked)
        .env(REACHED_SAID, &files.reached);
    // Only the mark its node wrote says a run of this hold began with
    // no tree, never what the person's environment holds.
    if files.stood.try_exists().unwrap_or(false) {
        command.env(hold::stood::STOOD_SAID, "1");
    } else {
        command.env_remove(hold::stood::STOOD_SAID);
    }
    for variable in WINDOW_VARIABLES {
        command.env_remove(variable);
    }
    let said = agents(proxy.as_deref(), by_the_node);
    for (variable, value) in said.into_iter().chain([unwatched]) {
        match value {
            Some(value) => command.env(variable, value),
            None => command.env_remove(variable),
        };
    }
    Ok(command)
}
