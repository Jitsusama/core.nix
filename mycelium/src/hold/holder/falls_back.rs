//! What a holder does when a start of its parked program fails: it
//! keeps what it tried, and falls back to the command it held.
//!
//! A parked program starts again with the command named for it, and
//! a naming is anybody's word: a node may name a bare `pi` for a
//! hold whose own command reaches pi through its launcher. A holder
//! that drops the command that ran for the one that can't leaves its
//! session down until a hand names the first again. So where a start
//! of a command named for its hold fails, the holder starts the
//! command its record held before the naming, puts its record back
//! to it, and parks saying why only where that fails too: a bad
//! naming costs a session an older start and not its life.
//!
//! It falls back only where that begins nothing new: where the
//! command it held names the very session the one named does
//! ([`turn::resumed`]), since a first command run again would begin
//! its session's work a second time, and where it is the program
//! that failed and not the folder, which both start in. Any other
//! start that fails parks its program as before, the record keeping
//! the command named, which a key or a message tries again.
//!
//! At each such failure, and at no other time, it keeps what it
//! tried beside its record ([`unstarted`]), the program and never the
//! words, and its window's line says the program, the error and
//! where that is kept. A start of a command named for it that
//! succeeds takes what was kept away.

use std::io;

use super::{Holding, Launcher};
use crate::hold::outcome::unstarted::{Failed, Named, Unstarted};

/// A start a holder makes of its parked program: which naming gave
/// its command, if one did, and the command its record held before.
pub(super) struct Naming<'a> {
    holding: &'a Holding<'a>,
    launcher: &'a Launcher,
    by: Option<Named>,
    held: Vec<String>,
}

impl<'a> Naming<'a> {
    /// The start of whichever of `named` stands, the one named for
    /// it, the one its program named and the one its node resumes it
    /// by, in the order a holder chooses among them, over `held`, the
    /// command its record keeps.
    pub(super) fn of(
        holding: &'a Holding<'a>,
        launcher: &'a Launcher,
        named: [&Option<Vec<String>>; 3],
        held: &[String],
    ) -> Self {
        let by = match named {
            [Some(_), _, _] => Some(Named::Next),
            [None, Some(_), _] => Some(Named::Again),
            [None, None, Some(_)] => Some(Named::Resume),
            [None, None, None] => None,
        };
        Self {
            holding,
            launcher,
            by,
            held: held.to_vec(),
        }
    }

    /// Whether a start of `command` in which `failed` failed falls
    /// back to the command held before: one named for it that is
    /// another command, of a program the system wouldn't run, where
    /// the two name one session, so nothing new begins.
    fn falls_back(&self, command: &[String], failed: Failed) -> bool {
        let _ = (command, failed, &self.held);
        false
    }

    /// What a start of `command` that failed with `error` tried, as
    /// it is kept and said: the first of the words it started, the
    /// launcher's among them, and how many they were, less those it
    /// hands its session in no word ([`hands`]).
    fn tried(&self, command: &[String], error: &io::Error) -> Unstarted {
        let _ = (command, error, self.holding, self.launcher);
        Unstarted {
            id: String::new(),
            at: String::new(),
            named: None,
            program: String::new(),
            words: 0,
            error: String::new(),
            errno: None,
            failed: Failed::Program,
            build: None,
            as_held: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::super::starting::not_started;
    use super::super::{Ending, Holding, Launcher};
    use super::*;
    use crate::hold::environment::Given;
    use crate::hold::journal::SystemJournal;

    /// What `asks` reads of a start in `folder` whose command `by`
    /// named over `held`, started through `through`.
    fn of_a_start<T>(
        folder: &Path,
        through: &[String],
        (by, held): (Option<Named>, &[&str]),
        asks: impl FnOnce(&Naming<'_>) -> T,
    ) -> T {
        let held: Vec<String> = held.iter().map(|word| (*word).to_owned()).collect();
        let holding = Holding {
            dir: folder,
            realm: "harbour",
            id: "tried1",
            command: &held,
            through,
            folder,
            environment: &Given(Vec::new()),
            journal: &SystemJournal::at(&folder.join("no-journal")),
            ending: Ending::Unsignalled,
            node: None,
            never_joined: false,
            timed: None,
        };
        let named = Some(vec!["named".to_owned()]);
        let (next, again, resume) = match by {
            Some(Named::Next) => (&named, &None, &None),
            Some(Named::Again) => (&None, &named, &None),
            Some(Named::Resume) => (&None, &None, &named),
            None => (&None, &None, &None),
        };
        let launcher = Launcher::as_begun();
        asks(&Naming::of(
            &holding,
            &launcher,
            [next, again, resume],
            &held,
        ))
    }

    /// A start as a case gives it: which naming gave its command,
    /// the command held before, and what of it failed.
    type Start<'a> = (Option<Named>, &'a [&'a str], Failed);

    fn words(command: &[&str]) -> Vec<String> {
        command.iter().map(|word| (*word).to_owned()).collect()
    }

    // Falling back starts a command a second time, so it is made only
    // where that begins nothing: the command held names the session
    // the named one does. A first command, which names none, would
    // begin its work again, and one naming another session is another
    // session's. A folder that failed fails both, and a command that
    // was not named has nothing before it.
    #[test]
    fn a_hold_falls_back_only_to_a_command_naming_the_same_session() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let held = ["launcher", "pi", "--session", "s-1"];
        let same = ["pi", "--session", "s-1"];
        let (next, again) = (Some(Named::Next), Some(Named::Again));
        let (program, folder) = (Failed::Program, Failed::Folder);
        let other: &[&str] = &["pi", "--session", "s-2"];
        let first: &[&str] = &["pi", "mend the reef"];
        let cases: [(&str, Start<'_>, &[&str], bool); 8] = [
            ("named for it", (next, &held, program), &same, true),
            ("named by itself", (again, &held, program), &same, true),
            (
                "resumed",
                (Some(Named::Resume), &held, program),
                &same,
                true,
            ),
            ("its folder failed", (next, &held, folder), &same, false),
            ("not named", (None, &held, program), &held, false),
            ("named as it was held", (next, &held, program), &held, false),
            ("over another session", (next, other, program), &same, false),
            (
                "over a first command",
                (again, first, program),
                &same,
                false,
            ),
        ];
        for (case, (by, held, failed), named, falls) in cases {
            let fell = of_a_start(root.path(), &[], (by, held), |naming| {
                naming.falls_back(&words(named), failed)
            });
            assert_eq!(fell, falls, "{case}");
        }
    }

    // What is kept names the program a start ran, the launcher's where
    // it starts through one, counts its words and says none of them.
    #[test]
    fn what_a_start_tried_is_its_program_and_a_count_of_its_words() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let command = words(&["pi", "--session", "s-1", "mend the reef"]);
        let unfound = || io::Error::from_raw_os_error(2);
        let through = words(&["/run/launcher", "--login"]);
        let by = (Some(Named::Resume), &["pi"][..]);
        let tried = of_a_start(root.path(), &through, by, |naming| {
            naming.tried(&command, &unfound())
        });
        assert_eq!(
            (tried.program.as_str(), tried.words, tried.named),
            ("/run/launcher", 6, Some(Named::Resume)),
            "wanted: the launcher, six words, named by its node: {tried:?}"
        );
        assert_eq!(
            (tried.failed, tried.errno, tried.as_held),
            (Failed::Program, Some(2), None),
            "{tried:?}"
        );
        assert_eq!(tried.error, unfound().to_string(), "the system's own words");
        let said = serde_json::to_string(&tried).expect("it is said");
        assert!(
            !said.contains("reef") && !said.contains("s-1") && !said.contains("--login"),
            "wanted: none of the words it started: {said}"
        );
        let bare = of_a_start(root.path(), &[], (None, &["pi"]), |naming| {
            naming.tried(&command, &unfound())
        });
        assert_eq!(
            (bare.program.as_str(), bare.words, bare.named),
            ("pi", 4, None),
            "wanted: with no launcher, the command's own program: {bare:?}"
        );
        // A first command hands its session's first words through
        // `env`: the start runs none of them, so none is counted.
        let first = format!("{}mend the reef", crate::sprout::FIRST_TEXT);
        let handing = words(&["env", &first, "pi"]);
        let handed = of_a_start(root.path(), &[], (None, &["pi"]), |naming| {
            naming.tried(&handing, &unfound())
        });
        assert_eq!(
            (handed.program.as_str(), handed.words),
            ("env", 2),
            "wanted: the words it started, less those it handed: {handed:?}"
        );
    }

    // A start in a folder that can't be entered fails as a program
    // that isn't there does, by the same error: what is kept says it
    // was the folder, in the words a first start says of it.
    #[test]
    fn a_folder_that_cant_be_entered_is_kept_as_what_failed() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let gone = root.path().join("gone");
        let error = not_started(&gone, io::Error::from_raw_os_error(2));
        let tried = of_a_start(&gone, &[], (None, &["pi"]), |naming| {
            naming.tried(&words(&["pi"]), &error)
        });
        assert_eq!(
            (tried.failed, tried.errno),
            (Failed::Folder, Some(2)),
            "wanted: the folder, and the system's number for it: {tried:?}"
        );
        assert!(
            tried.error.contains("can't enter") && tried.error.contains("--folder"),
            "wanted: the words that name the folder and a way: {tried:?}"
        );
    }
}
