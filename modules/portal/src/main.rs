//! portal [--realm REALM] [--socket PATH] [CELL...]
//!
//! Opens one cell of the mycelium in this terminal: the cell's own
//! terminal the full width, and one line under it (lib.rs says what the
//! window is). CELL is a cell's address, or words only its name holds.
//! With no cell named it opens the first that needs Joel, and where
//! none does the first the finder lists, with the finder over it, so
//! the launcher's row for it (home.nix) opens on something to do.
//! The node is asked which cell that is and what joins it, over its
//! socket, and watched for as long as the window is open, so the line's
//! counts are the node's own and nothing is polled.
//!
//! It ends when Joel closes it, with `:q` or `ZZ` once Shift+Escape has
//! stopped the typing into the cell, or when the join ends by itself, as
//! it does when the cell's session ends. Closing it leaves the cell
//! running: its holder keeps it.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::mpsc;

use portal::cells;
use portal::finder;
use portal::node::{self, Named};
use portal::reach::Reach;
use portal::theme::Theme;
use portal::window::{self, Ended, Opens, Told};
use terminal_kit::failure::shell_word;
use terminal_kit::{Context, Exit, Failure, Help, flags, ink};

/// The options it takes, beside the ones every command does.
const OPTIONS: [&str; 2] = ["--realm", "--socket"];

/// What `portal --help` says.
fn help() -> Help {
    Help::new("portal", "opens one cell of the mycelium in this terminal")
        .example(
            "portal",
            "the first cell that needs you, or the finder where none does",
        )
        .example("portal U30BT9", "the cell of that address")
        .example(
            "portal gate room",
            "the one cell whose name holds both words",
        )
        .argument(
            "[<cell>...]",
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
    /// The cell it names, or none where it leaves the choice to what
    /// needs Joel.
    cell: Option<String>,
    named: Named,
}

/// The cell and the node the line names.
///
/// # Errors
///
/// Asked wrongly, 64, for an option it doesn't take or one with no
/// value.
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
    let folder = |name: &str| named(std::env::var_os(name));
    Ok(Asked {
        cell: (!words.is_empty()).then(|| words.join(" ")),
        named: Named {
            socket,
            realm: realm.or_else(|| std::env::var("MYCELIUM_REALM").ok()),
            runtime: runtime(folder, || cache_folder(Command::new("getconf"))),
            state: folder("XDG_STATE_HOME")
                .or_else(|| folder("HOME").map(|home| home.join(".local/state"))),
        },
    })
}

/// The folder a variable names: none where it is set to nothing, which
/// would otherwise put the node's socket under the folder portal was
/// typed in.
fn named(variable: Option<OsString>) -> Option<PathBuf> {
    variable
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
}

/// The runtime folder, as mycelium finds it (its PROTOCOL.md, The
/// Socket): the one the agents are told, else the login's, else the
/// account's cache folder where `cache` finds one.
fn runtime(
    folder: impl Fn(&str) -> Option<PathBuf>,
    cache: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    folder("AGENTS_RUNTIME_DIR")
        .or_else(|| folder("XDG_RUNTIME_DIR"))
        .or_else(cache)
}

/// The account's cache folder as a Mac names it, which is the runtime
/// folder there where no variable names one; none anywhere else, where
/// `getconf` knows no such name.
fn cache_folder(mut getconf: Command) -> Option<PathBuf> {
    // No answer is no folder: the failure then says nothing names one.
    let said = getconf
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
    let socket = asked.named.socket.clone();
    let node = asked.named.node()?;
    let (tell, told) = mpsc::channel();
    let watch = tell.clone();
    let held = node::cells(&node, move |heard| {
        // A window that has closed hears nothing more.
        let _ = watch.send(Told::Node(heard));
    })?;
    let reach = Reach { node, socket };
    let (cell, words, finds) = match &asked.cell {
        Some(named) => {
            let cell = cells::found(&held, named)?;
            let words = reach.words(&cell)?;
            (cell, words, false)
        }
        None => finder::opening(&cells::sessions(&held), |cell| reach.words(cell))?,
    };
    let opens = Opens {
        cell,
        words,
        held,
        theme: Theme::read(ink::theme(&context.environment).as_ref(), &context.out),
        reach,
        finds,
    };
    // The cell the window showed last is the one its end is said of.
    let (address, ended) = window::run(opens, &tell, &told);
    let ended = ended.map_err(|why| {
        Failure::new(
            Exit::Failed,
            format!("the window on {address} couldn't be held"),
        )
        .because(why.to_string())
    })?;
    if let Some(note) = ended_as(ended, &address)? {
        // Said the kit's way, which lets no control in a cell's name
        // reach the terminal; a note that can't be written is left
        // unsaid, since the window has already gone as it should.
        let _ = context.tell("stopped", "muted", &note);
    }
    Ok(())
}

/// How the window's end is the command's: closing it is no failure, nor
/// is a join that ends as a session's end or its release ends one, and
/// every other end says what happened, with the join's own last words
/// where it failed, since the screen it said them on has gone. An end
/// that is no failure but that Joel didn't ask for gives a line to say,
/// so a window that goes by itself never goes without a word.
fn ended_as(ended: Ended, address: &str) -> Result<Option<String>, Failure> {
    let cell = shell_word(address);
    match ended {
        Ended::Left | Ended::Went { code: Some(0), .. } => Ok(None),
        // What holds a session ends its joins with 3 as it lets the
        // session go, as a pi host does when its conversation goes back
        // to plain pi, which is no failure of anyone's.
        Ended::Went { code: Some(3), .. } => Ok(Some(format!(
            "{address}'s join ended with 3, as a session let go ends one"
        ))),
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
        ended_as(ended, "GATE01").map_or_else(|failure| failure.code(), |_| Exit::Done.code())
    }

    #[test]
    fn closing_it_and_a_session_s_own_end_are_no_failure() {
        for ended in [Ended::Left, went(Some(0), ""), went(Some(3), "released")] {
            assert_eq!(code(ended.clone()), Exit::Done.code(), "{ended:?}");
        }
    }

    #[test]
    fn a_join_its_host_released_says_so_and_a_window_joel_closed_says_nothing() {
        let note = ended_as(went(Some(3), ""), "GATE01").expect("a release is no failure");
        assert!(
            note.as_deref()
                .is_some_and(|note| note.contains("GATE01") && note.contains("ended with 3")),
            "a window that went by itself went without a word: {note:?}"
        );
        for ended in [Ended::Left, went(Some(0), "")] {
            assert_eq!(ended_as(ended, "GATE01").expect("no failure"), None);
        }
    }

    #[test]
    fn a_variable_set_to_nothing_names_no_folder() {
        assert_eq!(named(Some(OsString::new())), None);
        assert_eq!(named(None), None);
        assert_eq!(
            named(Some(OsString::from("/run/user/1000"))),
            Some(PathBuf::from("/run/user/1000"))
        );
    }

    #[test]
    fn the_runtime_folder_is_the_agents_then_the_login_s_then_the_cache_folder() {
        let named = |set: &'static [(&'static str, &'static str)]| {
            move |name: &str| {
                let found = set.iter().find(|(named, _)| *named == name);
                found.map(|(_, folder)| PathBuf::from(folder))
            }
        };
        let cache = || Some(PathBuf::from("/cache"));
        let both = [
            ("XDG_RUNTIME_DIR", "/login"),
            ("AGENTS_RUNTIME_DIR", "/agents"),
        ];
        let both: &'static [(&str, &str)] = Box::leak(Box::new(both));
        assert_eq!(runtime(named(both), cache), Some(PathBuf::from("/agents")));
        assert_eq!(
            runtime(named(&both[..1]), cache),
            Some(PathBuf::from("/login"))
        );
        assert_eq!(runtime(named(&[]), cache), Some(PathBuf::from("/cache")));
        assert_eq!(runtime(named(&[]), || None), None);
    }

    #[test]
    fn the_cache_folder_is_what_getconf_says_of_a_mac_s_and_none_where_it_says_none() {
        // A shell stands in for getconf, and answers only to the name
        // it is asked, which it reads as its own.
        let stand_in = |script: &str| {
            let mut shell = Command::new("sh");
            shell.args(["-c", script]);
            shell
        };
        let says = "[ \"$0\" = DARWIN_USER_CACHE_DIR ] && echo /var/folders/xy/C/";
        assert_eq!(
            cache_folder(stand_in(says)),
            Some(PathBuf::from("/var/folders/xy/C/"))
        );
        assert_eq!(
            cache_folder(stand_in("echo unknown name >&2; exit 1")),
            None
        );
        assert_eq!(cache_folder(stand_in("true")), None);
        assert_eq!(cache_folder(Command::new("no-such-program-as-this")), None);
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
