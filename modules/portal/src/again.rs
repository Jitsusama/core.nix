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
//!
//! A window does the same of itself where a newer portal is
//! installed and he has been away from it (window/focus.rs). The
//! next is then told so, by a word in its environment, since no
//! terminal says where the focus is as a program starts in it: it
//! is without the focus until its terminal says otherwise, and it
//! says that it began again, so he isn't left to wonder where his
//! marks went. The word also says whose the keys were, so one left
//! typing to its cell is typing to it still: his next key goes
//! where it would have gone.
//!
//! A window left in front with nothing of his reaching it does
//! the same, later, and its terminal had the focus all the while:
//! a second word says so, and the next then has the focus as that
//! one had. It is a word of its own so that a build from before
//! it, started in a newer one's place, still reads the first as
//! it did and gives no key to a cell he didn't give them to.

use std::ffi::OsStr;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use terminal_kit::failure::shell_word;
use terminal_kit::flags::{Colour, Shared};
use terminal_kit::{Exit, Failure};

use crate::called::called;
use crate::newer;
use crate::node::Named;
use crate::pty;

/// How long the programs of the joins this window let go are given
/// to end before the next takes its place: chosen, as long as he
/// wouldn't notice at a `:restart`, and a program hung up on ends
/// in far less.
const LEAVES_WITHIN: Duration = Duration::from_millis(500);

/// The word in a portal's environment that says it took the place
/// of one that began again of itself while he was away from it.
pub const AWAY: &str = "PORTAL_BEGAN_AWAY";

/// The word in a portal's environment that says the one it took
/// the place of had the focus as it began again, he being still:
/// set to anything, and read only beside [`AWAY`].
pub const FRONT: &str = "PORTAL_BEGAN_IN_FRONT";

/// What [`AWAY`] says of whose the keys were: the window's, then
/// the cell's.
const KEYS: [&str; 2] = ["window", "cell"];

/// How a portal came to be started in another's place, which the
/// next is told by [`AWAY`] and [`FRONT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Began {
    /// At his own `:restart`, or not in another's place at all.
    Asked,
    /// Of itself while he was away from it: the keys the cell's
    /// where he left it `typing`, and its terminal in `front`, with
    /// the focus, where it was away only in that nothing of his
    /// had reached it.
    Away { typing: bool, front: bool },
}

impl Began {
    /// What [`AWAY`] says of this to the next, where anything.
    fn word(self) -> Option<&'static str> {
        match self {
            Self::Asked => None,
            Self::Away { typing, .. } => Some(KEYS[usize::from(typing)]),
        }
    }

    /// Whether [`FRONT`] is said to the next.
    fn front(self) -> bool {
        matches!(self, Self::Away { front: true, .. })
    }

    /// What `word` and `front`, as [`AWAY`] and [`FRONT`] hold them
    /// in this one's environment, say of how it began. A word that
    /// names neither is taken as the keys the window's, where
    /// nothing is typed by mistake, and `front` says nothing with
    /// no word beside it.
    #[must_use]
    pub fn read(word: Option<&OsStr>, front: Option<&OsStr>) -> Self {
        word.map_or(Self::Asked, |word| Self::Away {
            typing: word == KEYS[1],
            front: front.is_some(),
        })
    }
}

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

/// A build's name short enough for the line under the bar: the
/// first letters of the folder `program` was installed whole in,
/// which is where one build's files are kept apart from another's.
/// None where it is in no such folder.
#[must_use]
pub fn build(program: &Path) -> Option<String> {
    let whole = program.parent()?.parent()?.file_name()?;
    let name: String = whole.to_string_lossy().chars().take(8).collect();
    (!name.is_empty()).then_some(name)
}

/// `program` as it is run with `options` and the cell at `address`
/// named after them, told how this one `began` it or told nothing:
/// a word that said so to this one is its own, and isn't passed
/// on.
fn next(program: &Path, mut options: Vec<String>, address: &str, began: Began) -> Command {
    // After the words that end a line's options, so an address is
    // never read as one.
    options.extend(["--".to_owned(), address.to_owned()]);
    let mut next = Command::new(program);
    next.args(options).env_remove(AWAY).env_remove(FRONT);
    if let Some(word) = began.word() {
        next.env(AWAY, word);
    }
    if began.front() {
        next.env(FRONT, "1");
    }
    next
}

/// Starts `program` in this one's place, with `options` and the cell
/// at `address` named after them, and told how this one `began` it
/// where that was of itself. Where it starts, nothing comes back:
/// this program is no more. It gives why where it couldn't be
/// started, and how the cell is opened by hand.
#[must_use]
pub fn start(
    program: Option<PathBuf>,
    options: Vec<String>,
    address: &str,
    began: Began,
) -> Failure {
    let refused = |why: String| {
        let name = called();
        Failure::new(Exit::Failed, format!("{name} couldn't be started again"))
            .because(why)
            .try_this(format!("{name} {}", shell_word(address)))
    };
    let Some(program) = program else {
        return refused("nothing says where its program is".to_owned());
    };
    // Asked to run, a program that can't leaves this one's signals
    // as a new program's start, so one plainly gone isn't asked.
    if !program.is_file() {
        return refused(format!("{} is no file", program.display()));
    }
    // Once the next has this one's place nobody is left who knows of
    // the joins this one ran, to see them end (pty.rs).
    pty::left(LEAVES_WITHIN);
    let why = next(&program, options, address, began).exec();
    refused(format!("{} wouldn't run: {why}", program.display()))
}

/// Starts the program this login finds as `portal`, or where it
/// finds none this one's own, in this one's place ([`start`]).
#[must_use]
pub fn here(options: Vec<String>, address: &str, began: Began) -> Failure {
    let folders = std::env::var_os("PATH");
    let own = std::env::current_exe().ok();
    start(program(folders.as_deref(), own), options, address, began)
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    use terminal_kit::Exit;
    use terminal_kit::flags::{Colour, Shared};

    use super::{AWAY, Began, FRONT, build, next, options, program, start};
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
    fn the_next_is_told_it_began_away_only_by_one_that_began_again_of_itself() {
        let program = PathBuf::from("/built/here/portal");
        let told = |began: Began| {
            let next = next(&program, vec!["--hold".to_owned()], "GATE01", began);
            let words: Vec<_> = next.get_args().map(OsStr::to_os_string).collect();
            assert_eq!(words, ["--hold", "--", "GATE01"], "its words");
            let set: Vec<_> = next.get_envs().collect();
            let [(away, word), (front, in_front)] = set[..] else {
                panic!("more or less than the two words are set or taken: {set:?}");
            };
            assert_eq!((away, front), (OsStr::new(AWAY), OsStr::new(FRONT)));
            let said = |value: Option<&OsStr>| value.and_then(OsStr::to_str).map(str::to_owned);
            (said(word), said(in_front))
        };
        let away = |typing, front| told(Began::Away { typing, front });
        assert_eq!(away(false, false), (Some("window".into()), None));
        assert_eq!(away(true, false), (Some("cell".into()), None));
        // One left in front says so beside whose the keys were.
        assert_eq!(away(false, true), (Some("window".into()), Some("1".into())));
        assert_eq!(away(true, true), (Some("cell".into()), Some("1".into())));
        // One he started again himself is at it, whatever the one
        // before was told: both words are taken from what it's given.
        assert_eq!(told(Began::Asked), (None, None), "told by one he started");
    }

    #[test]
    fn the_word_is_read_as_it_was_said_and_one_that_names_neither_gives_no_keys() {
        let away = |typing, front| Began::Away { typing, front };
        let read = |word: &str| Began::read(Some(OsStr::new(word)), None);
        assert_eq!(Began::read(None, None), Began::Asked, "told by no word");
        assert_eq!(read("window"), away(false, false), "the keys the window's");
        assert_eq!(read("cell"), away(true, false), "the keys the cell's");
        // An older word, or one mistyped, never has a key go to a
        // cell he didn't give them to.
        for other in ["1", "", "Cell", "cell "] {
            assert_eq!(read(other), away(false, false), "{other:?} gave the keys");
        }
        // The second word says the focus was the window's, set to
        // anything, and nothing with the first unsaid.
        let front =
            |word: &str, front: &str| Began::read(Some(OsStr::new(word)), Some(OsStr::new(front)));
        assert_eq!(front("window", "1"), away(false, true), "in front");
        assert_eq!(front("cell", ""), away(true, true), "in front, typing");
        let alone = Began::read(None, Some(OsStr::new("1")));
        assert_eq!(alone, Began::Asked, "the second word alone");
    }

    #[test]
    fn a_build_is_named_by_the_folder_it_was_installed_whole_in() {
        let installed = PathBuf::from("/store/0a1b2c3d4e5f-portal-1/bin/portal");
        assert_eq!(build(&installed).as_deref(), Some("0a1b2c3d"));
        let short = PathBuf::from("/opt/bin/portal");
        assert_eq!(build(&short).as_deref(), Some("opt"));
        assert_eq!(build(&PathBuf::from("/bin/portal")), None, "in no folder");
        assert_eq!(build(&PathBuf::from("portal")), None, "a bare name");
    }

    #[test]
    fn a_program_that_can_t_be_started_says_why_and_how_the_cell_is_opened() {
        let state = State::of("again-refused");
        let gone = state.0.join("gone/portal");
        let refused = start(
            Some(gone.clone()),
            vec!["--hold".to_owned()],
            "GATE01",
            Began::Asked,
        );
        assert_eq!(refused.exit, Exit::Failed);
        let why = refused.why.unwrap_or_default();
        assert_eq!(why, format!("{} is no file", gone.display()));
        assert_eq!(refused.then.as_deref(), Some("portal GATE01"));
        let typing = Began::Away {
            typing: true,
            front: false,
        };
        let unknown = start(None, Vec::new(), "GATE01", typing);
        assert_eq!(
            unknown.why.as_deref(),
            Some("nothing says where its program is")
        );
    }

    #[test]
    fn one_that_can_t_be_started_again_is_said_by_the_name_it_was_started_by() {
        let said = |name| {
            let refused =
                crate::called::started_by(name, || start(None, Vec::new(), "GATE01", Began::Asked));
            (refused.what, refused.then.unwrap_or_default())
        };
        let (what, then) = said("ostiole");
        assert_eq!(what, "ostiole couldn't be started again", "what failed");
        assert_eq!(then, "ostiole GATE01", "the line to type");
        let (what, then) = said("portal");
        assert_eq!(what, "portal couldn't be started again", "what failed");
        assert_eq!(then, "portal GATE01", "the line to type");
    }
}
