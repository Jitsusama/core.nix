//! portal [--realm REALM] [--socket PATH] CELL...
//!
//! Opens one cell of the mycelium in this terminal: the cell's own
//! terminal the full width, and one line under it (lib.rs says what the
//! window is). CELL is a cell's address, or words only its name holds.
//! The node is asked which cell that is and what joins it, over its
//! socket, and watched for as long as the window is open, so the line's
//! counts are the node's own and nothing is polled.
//!
//! It ends when Joel closes it, with `:q` or `ZZ` once Shift+Escape has
//! stopped the typing into the cell, or when the join ends by itself, as
//! it does when the cell's session ends. Closing it leaves the cell
//! running: its holder keeps it.

use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::mpsc;

use portal::cells;
use portal::node::{self, Named};
use portal::theme::Theme;
use portal::window::{self, Ended, Opens, Told};
use terminal_kit::failure::shell_word;
use terminal_kit::{Context, Exit, Failure, Help, flags, ink};

/// The options it takes, beside the ones every command does.
const OPTIONS: [&str; 2] = ["--realm", "--socket"];

/// What `portal --help` says.
fn help() -> Help {
    Help::new("portal", "opens one cell of the mycelium in this terminal")
        .example("portal U30BT9", "the cell of that address")
        .example(
            "portal gate room",
            "the one cell whose name holds both words",
        )
        .argument(
            "<cell>...",
            "a cell's address, or words only its name holds",
        )
        .option(
            "--realm REALM",
            "the realm whose node is asked, or MYCELIUM_REALM's",
        )
        .option(
            "--socket PATH",
            "the node's socket, if not where the realm's goes",
        )
        .exit(
            Exit::Failed,
            "the join ended badly, or the terminal couldn't be drawn on",
        )
        .exit(
            Exit::NotFound,
            "no cell answers to that, or it has nothing to join",
        )
        .exit(
            Exit::Unavailable,
            "the node, or the cell's machine, isn't answering",
        )
        .exit(Exit::Bug, "portal itself broke, and said where")
        .exit(Exit::Config, "nothing says which realm's node to ask")
        .exit(Exit::Interrupted, "a signal stopped it; the cell runs on")
}

/// What the line asks for.
struct Asked {
    cell: String,
    named: Named,
}

/// The cell and the node the line names.
///
/// # Errors
///
/// Asked wrongly, 64, for an option it doesn't take, one with no value,
/// or no cell at all.
fn asked(args: &[String]) -> Result<Asked, Failure> {
    let mut words = Vec::new();
    let (mut realm, mut socket) = (None, None);
    let mut args = args.iter();
    let valued = |option: &str, value: Option<&String>| {
        value.cloned().ok_or_else(|| {
            Failure::new(Exit::Usage, format!("{option} takes a value")).try_this("portal --help")
        })
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--realm" => realm = Some(valued(arg, args.next())?),
            "--socket" => socket = Some(valued(arg, args.next())?),
            "--" => words.extend(args.by_ref().cloned()),
            option if option.starts_with('-') && option.len() > 1 => {
                return Err(flags::no_option("portal", option, &OPTIONS));
            }
            _ => words.push(arg.clone()),
        }
    }
    if words.is_empty() {
        return Err(Failure::new(Exit::Usage, "portal takes a cell to open")
            .because("it opens one cell, named by its address or by words of its name")
            .try_this("mycelium cells"));
    }
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from);
    Ok(Asked {
        cell: words.join(" "),
        named: Named {
            socket,
            realm: realm.or_else(|| std::env::var("MYCELIUM_REALM").ok()),
            runtime: folder("AGENTS_RUNTIME_DIR")
                .or_else(|| folder("XDG_RUNTIME_DIR"))
                .or_else(cache_folder),
            state: folder("XDG_STATE_HOME")
                .or_else(|| folder("HOME").map(|home| home.join(".local/state"))),
        },
    })
}

/// The account's cache folder as a Mac names it, which is the runtime
/// folder there, where no variable names one (mycelium's PROTOCOL.md,
/// The Socket); none anywhere else, where `getconf` knows no such name.
fn cache_folder() -> Option<PathBuf> {
    // No answer is no folder: the failure then says nothing names one.
    let said = Command::new("getconf")
        .arg("DARWIN_USER_CACHE_DIR")
        .output()
        .ok()
        .filter(|said| said.status.success())?;
    // A folder that isn't text names nothing a socket could be under.
    let folder = String::from_utf8(said.stdout).ok()?;
    Some(folder.trim())
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
}

/// Opens the window on the cell asked for, and holds it until it ends.
fn open(context: &Context) -> Result<(), Failure> {
    let asked = asked(&context.args)?;
    if !(context.environment.stdin && context.environment.stdout) {
        return Err(Failure::new(Exit::Usage, "portal draws on a terminal")
            .because("its window is the terminal it's typed in, and this isn't one")
            .try_this("mycelium cells"));
    }
    let node = asked.named.node()?;
    let (tell, told) = mpsc::channel();
    let watch = tell.clone();
    let held = node::cells(&node, move |heard| {
        // A window that has closed hears nothing more.
        let _ = watch.send(Told::Node(heard));
    })?;
    let cell = cells::found(&held, &asked.cell)?;
    let session = node::session(&node, &cell.session)?;
    let words = cells::joining(&session, node.realm.as_deref(), &cell)?;
    let address = cell.address.clone();
    let opens = Opens {
        cell,
        words,
        held,
        theme: Theme::read(ink::theme(&context.environment).as_ref(), &context.out),
    };
    let ended = window::run(opens, &tell, &told).map_err(|why| {
        Failure::new(
            Exit::Failed,
            format!("the window on {address} couldn't be held"),
        )
        .because(why.to_string())
    })?;
    ended_as(ended, &address)
}

/// How the window's end is the command's: closing it is no failure, nor
/// is a join that ends as a session's end or its release ends one, and
/// every other end says what happened, with the join's own last words
/// where it failed, since the screen it said them on has gone.
fn ended_as(ended: Ended, address: &str) -> Result<(), Failure> {
    let cell = shell_word(address);
    match ended {
        // A pi host that lets its conversation go back to plain pi ends
        // the join with 3, which is no failure of anyone's.
        Ended::Left
        | Ended::Went {
            code: Some(0 | 3), ..
        } => Ok(()),
        Ended::Stopped => Err(Failure::new(
            Exit::Interrupted,
            format!("a signal stopped the window on {address}"),
        )
        .because("the cell runs on: its holder keeps it")
        .try_this(format!("portal {cell}"))),
        Ended::Lost => Err(Failure::new(
            Exit::Failed,
            format!("the terminal {address} was open in can no longer be read"),
        )
        .because("the cell runs on: its holder keeps it")
        .try_this(format!("portal {cell}"))),
        Ended::Broke => Err(
            Failure::new(Exit::Bug, format!("portal broke with {address} open"))
                .because("one of its threads panicked, and said where as it did")
                .try_this(format!("portal {cell}")),
        ),
        Ended::Went { code: Some(69), .. } => Err(Failure::new(
            Exit::Unavailable,
            format!("{address}'s machine stopped answering"),
        )
        .because("what holds its session there has gone, or can't be reached")
        .try_this("mycelium health")),
        Ended::Went { code, said } => {
            let what = match code {
                Some(code) => format!("the join to {address} ended with {code}"),
                None => format!("the join to {address} was killed by a signal"),
            };
            let failure = Failure::new(Exit::Failed, what);
            let failure = if said.is_empty() {
                failure
            } else {
                failure.because(format!("it last said: {said}"))
            };
            Err(failure.try_this(format!("mycelium cells {cell}")))
        }
    }
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), open)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn went(code: Option<i32>, said: &str) -> Ended {
        Ended::Went {
            code,
            said: said.to_owned(),
        }
    }

    fn code(ended: Ended) -> u8 {
        ended_as(ended, "GATE01").map_or_else(|failure| failure.code(), |()| Exit::Done.code())
    }

    #[test]
    fn closing_it_and_a_session_s_own_end_are_no_failure() {
        for ended in [Ended::Left, went(Some(0), ""), went(Some(3), "released")] {
            assert_eq!(code(ended.clone()), Exit::Done.code(), "{ended:?}");
        }
    }

    #[test]
    fn every_other_end_has_its_own_code_from_the_table() {
        for (ended, exit) in [
            (went(Some(69), ""), Exit::Unavailable),
            (went(Some(7), ""), Exit::Failed),
            (went(None, ""), Exit::Failed),
            (Ended::Stopped, Exit::Interrupted),
            (Ended::Lost, Exit::Failed),
            (Ended::Broke, Exit::Bug),
        ] {
            assert_eq!(code(ended.clone()), exit.code(), "{ended:?}");
        }
    }

    #[test]
    fn a_join_that_failed_is_said_with_its_own_last_words() {
        let failure = ended_as(went(Some(1), "no session answers to c1"), "GATE01")
            .expect_err("a join that ended with 1 is a failure");
        let said = failure.json(false).to_string();
        assert!(
            said.contains("ended with 1")
                && said.contains("it last said: no session answers to c1"),
            "the failure doesn't say why the join ended: {said}"
        );
        let killed = ended_as(went(None, ""), "GATE01").expect_err("a killed join is a failure");
        assert!(
            killed
                .json(false)
                .to_string()
                .contains("killed by a signal"),
            "a join a signal killed isn't said so"
        );
    }
}
