//! The portal started again in its own window, as `:restart` starts
//! his editor again. A window runs the program it was opened with
//! until it's closed ([`crate::newer`]), so one an update left
//! behind became the newer only by his closing it, opening another
//! and finding the cell again. Here the program installed now takes
//! this one's place in the same terminal, on the cell the window
//! showed last, with the options its own line gave.
//!
//! The program is the one his login finds as `portal`, every link
//! followed, and where it finds none the one this window runs, as
//! one run from where it was built. It takes this one's place by
//! the system's own call for that, which leaves nothing of this one
//! running and keeps the place it has among the system's programs.
//! That is asked once the window has ended as `:q` ends it, its
//! terminal given back and its join let go: the next takes the
//! terminal anew and joins the cell itself, the keys the window's
//! as any window opens.

use std::ffi::OsStr;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

use terminal_kit::failure::shell_word;
use terminal_kit::flags::{Colour, Shared};
use terminal_kit::{Exit, Failure};

use crate::newer;
use crate::node::Named;

/// The options a line gave beside its cell, as typed again: the ones
/// every command shares, which are taken from a line before its own
/// are read, then its own, `holds` and `waits` saying whether it
/// asked for each. The realm is said whether the line or the login
/// named it, which asks the same node. The form of an answer is left
/// out, the portal giving none.
#[must_use]
pub fn options(shared: &Shared, named: &Named, holds: bool, waits: bool) -> Vec<String> {
    let colour = match shared.colour {
        Colour::Auto => None,
        Colour::Always => Some("always"),
        Colour::Never => Some("never"),
    };
    let asked = [
        ("--verbose", shared.verbose),
        ("--hold", holds),
        ("--wait", waits),
    ];
    let valued = [
        ("--color", colour),
        ("--realm", named.realm.as_deref()),
        ("--socket", named.socket.as_deref()),
    ];
    let asked = asked.into_iter().filter(|(_, given)| *given);
    let valued = valued
        .into_iter()
        .filter_map(|(option, value)| Some([option.to_owned(), value?.to_owned()]));
    asked
        .map(|(option, _)| option.to_owned())
        .chain(valued.flatten())
        .collect()
}

/// The program that takes this one's place: the one installed in
/// `folders`, the login's own list of where programs are looked
/// for, and where none is found there `own`, the one this window
/// runs.
#[must_use]
pub fn program(folders: Option<&OsStr>, own: Option<PathBuf>) -> Option<PathBuf> {
    folders.and_then(newer::installed).or(own)
}

/// Starts `program` in this one's place, with `options` and the cell
/// at `address` named after them. Where it starts, nothing comes
/// back: this program is no more. It gives why where it couldn't be
/// started, and how the cell is opened by hand.
#[must_use]
pub fn start(program: Option<PathBuf>, mut options: Vec<String>, address: &str) -> Failure {
    let refused = |why: String| {
        Failure::new(Exit::Failed, "portal couldn't be started again")
            .because(why)
            .try_this(format!("portal {}", shell_word(address)))
    };
    let Some(program) = program else {
        return refused("nothing says where its program is".to_owned());
    };
    // Asked to run, a program that can't leaves this one's signals
    // as a new program's start, so one plainly gone isn't asked.
    if !program.is_file() {
        return refused(format!("{} is no file", program.display()));
    }
    // After the words that end a line's options, so an address is
    // never read as one.
    options.extend(["--".to_owned(), address.to_owned()]);
    let why = Command::new(&program).args(options).exec();
    refused(format!("{} wouldn't run: {why}", program.display()))
}

/// Starts the program this login finds as `portal`, or where it
/// finds none this one's own, in this one's place ([`start`]).
#[must_use]
pub fn here(options: Vec<String>, address: &str) -> Failure {
    let folders = std::env::var_os("PATH");
    let own = std::env::current_exe().ok();
    start(program(folders.as_deref(), own), options, address)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    use terminal_kit::Exit;
    use terminal_kit::flags::{Colour, Shared};

    use super::{options, program, start};
    use crate::last::State;
    use crate::node::Named;

    #[test]
    fn a_line_s_options_are_typed_again_and_none_it_didn_t_give() {
        let plain = Named::default();
        let none = options(&Shared::default(), &plain, false, false);
        assert_eq!(none, [""; 0], "a line that gave none");
        let shared = Shared {
            verbose: true,
            colour: Colour::Never,
            ..Shared::default()
        };
        let named = Named {
            socket: Some("/run/node.sock".to_owned()),
            realm: Some("harbour".to_owned()),
            ..plain.clone()
        };
        assert_eq!(
            options(&shared, &named, true, true).join(" "),
            "--verbose --hold --wait --color never --realm harbour --socket /run/node.sock"
        );
        let inked = Shared {
            colour: Colour::Always,
            ..Shared::default()
        };
        assert_eq!(
            options(&inked, &plain, false, true).join(" "),
            "--wait --color always"
        );
    }

    #[test]
    fn the_program_installed_is_the_one_started_and_its_own_where_none_is() {
        let state = State::of("again-program");
        let (bin, built) = (state.0.join("bin"), state.0.join("built"));
        fs::create_dir_all(&bin).expect("a folder of programs");
        fs::write(&built, "a program").expect("a program");
        symlink(&built, bin.join("portal")).expect("its link");
        let own = || Some(PathBuf::from("/built/here/portal"));
        let found = program(Some(bin.as_os_str()), own());
        assert_eq!(found, built.canonicalize().ok(), "not the one installed");
        let nowhere = state.0.join("nowhere");
        assert_eq!(program(Some(nowhere.as_os_str()), own()), own());
        assert_eq!(program(None, own()), own(), "with no folders named");
        assert_eq!(program(None, None), None, "one made up");
    }

    #[test]
    fn a_program_that_can_t_be_started_says_why_and_how_the_cell_is_opened() {
        let state = State::of("again-refused");
        let gone = state.0.join("gone/portal");
        let refused = start(Some(gone.clone()), vec!["--hold".to_owned()], "GATE01");
        assert_eq!(refused.exit, Exit::Failed);
        let why = refused.why.unwrap_or_default();
        assert_eq!(why, format!("{} is no file", gone.display()));
        assert_eq!(refused.then.as_deref(), Some("portal GATE01"));
        let unknown = start(None, Vec::new(), "GATE01");
        assert_eq!(
            unknown.why.as_deref(),
            Some("nothing says where its program is")
        );
    }
}
