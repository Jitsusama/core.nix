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
//! that failed and not the folder, which both start in. Nor is the
//! command it held ever an arrival that lands parked
//! (`carry::parked_arrival`), though it names the same session: that
//! lays the session where it lands, and run again would lay it over
//! what its session wrote there since. Any other
//! start that fails parks its program as before, the record keeping
//! the command named, which a key or a message tries again.
//!
//! At each such failure, and at no other time, it keeps what it
//! tried beside its record ([`unstarted`]), the program and never the
//! words, and its window's line says the program, the error and
//! where that is kept. A start of a command named for it that
//! succeeds takes what was kept away.
//!
//! A start that leaves its program parked is said in the journal
//! too, after what it tried is kept, since a hold may have no window
//! and nothing points a reader at the file: the program, the folder
//! it would have begun in and the system's error, and both tries
//! where it fell back and that failed as well. It is said once: a
//! wake that fails the same way adds nothing, one that would read
//! otherwise is said, and so is the first failure after a start
//! that succeeded, which is a new outage. A fall-back that starts
//! is said on the log and kept, and not there.

use std::io;

use tokio::process::Child;

use super::starting::entering;
use super::{Holding, Launcher, PARKED_WAKES, Record, Shown};
use crate::hold::journal::{HeldBefore, StartFailed};
use crate::hold::outcome::unstarted::{self, AsHeld, Failed, Named, Unstarted};
use crate::hold::{hands, turn};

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

    /// What became of this start, `first` being how the start of
    /// `command` went: the program it started, or the line its
    /// windows are told as it parks. A start that failed is kept
    /// ([`unstarted`]); where it may fall back, `command` and
    /// `record` go back to the command held before and `start` is
    /// asked to start that, `shown` being told so where it did.
    pub(super) fn started(
        self,
        first: io::Result<Child>,
        command: &mut Vec<String>,
        (record, shown): (&Record, &Shown),
        start: impl FnOnce(&[String]) -> io::Result<Child>,
    ) -> Result<Child, Vec<u8>> {
        let (dir, id) = (self.holding.dir, self.holding.id);
        let error = match first {
            Ok(child) => {
                if self.by.is_some() {
                    unstarted::forget(dir, id);
                }
                return Ok(child);
            }
            Err(error) => error,
        };
        let mut tried = self.tried(command, &error);
        if !self.falls_back(command, tried.failed) {
            let kept = self.keeps(&tried);
            self.journals(record, &tried, None);
            let (program, error) = (&tried.program, &tried.error);
            return Err(lines(&[
                &format!("It couldn't start {program} again: {error}."),
                &kept.map_or_else(String::new, |kept| {
                    format!("What it tried is kept in {kept}.")
                }),
                PARKED_WAKES,
            ]));
        }
        command.clone_from(&self.held);
        record.changes(|kept| kept.held.command.clone_from(command));
        let (program, error) = (tried.program.clone(), tried.error.clone());
        let named = format!("It couldn't start {program} as it was named: {error}.");
        match start(command) {
            Ok(child) => {
                tried.as_held = Some(AsHeld::Started);
                let kept = self.keeps(&tried);
                let kept = kept.map_or_else(String::new, |kept| {
                    format!("; what it tried is kept in {kept}")
                });
                said!(
                    "mycelium: {} couldn't start {program} as it was named, so it starts as \
                     it was held before{kept}: {error}",
                    id.as_bytes().escape_ascii(),
                );
                let falls = format!("It starts as it was held before{kept}.");
                shown.show(&lines(&[&named, &falls]));
                Ok(child)
            }
            Err(second) => {
                tried.as_held = Some(AsHeld::Unstarted);
                let kept = self.keeps(&tried);
                let held = self.tried(command, &second);
                self.journals(record, &tried, Some(&held));
                Err(lines(&[
                    &named,
                    &format!(
                        "It couldn't start {} as it was held before: {}.",
                        held.program, held.error
                    ),
                    &kept.map_or_else(String::new, |kept| {
                        format!("What it tried is kept in {kept}.")
                    }),
                    PARKED_WAKES,
                ]))
            }
        }
    }

    /// Whether a start of `command` in which `failed` failed falls
    /// back to the command held before: one named for it that is
    /// another command, of a program the system wouldn't run, where
    /// the two name one session, so nothing new begins. Never to an
    /// arrival that lands parked (`carry::parked_arrival`), which
    /// names that session and yet lays it anew.
    fn falls_back(&self, command: &[String], failed: Failed) -> bool {
        let session = turn::resumed(&self.held);
        self.by.is_some()
            && failed == Failed::Program
            && self.held != command
            && session.is_some()
            && session == turn::resumed(command)
            && crate::carry::parked_arrival(&self.held).is_none()
    }

    /// What a start of `command` that failed with `error` tried, as
    /// it is kept and said: the first of the words it started, the
    /// launcher's among them, and how many they were, less those it
    /// hands its session in no word ([`hands`]).
    fn tried(&self, command: &[String], error: &io::Error) -> Unstarted {
        let holding = self.holding;
        let through = self.launcher.through(holding.id, holding.through);
        let shown = hands::apart(command).shown;
        let words = through.len() + shown.len();
        let program = through.first().or_else(|| shown.first());
        let folder = entering(holding.folder, error);
        let build = std::env::current_exe().ok();
        Unstarted {
            id: holding.id.to_owned(),
            at: jiff::Timestamp::now().to_string(),
            named: self.by,
            program: program.cloned().unwrap_or_default(),
            words: u32::try_from(words).unwrap_or(u32::MAX),
            error: error.to_string(),
            errno: folder.as_ref().unwrap_or(error).raw_os_error(),
            failed: if folder.is_some() {
                Failed::Folder
            } else {
                Failed::Program
            },
            build: build.map(|build| build.display().to_string()),
            as_held: None,
        }
        .plain()
    }

    /// Says in the journal the start that failed as `tried`, and
    /// with it the try at the command held before that failed as
    /// `held`, where one was made: once, by what `record` remembers
    /// was last said of a start that failed ([`Record::fails_anew`]).
    fn journals(&self, record: &Record, tried: &Unstarted, held: Option<&Unstarted>) {
        let holding = self.holding;
        let failed = StartFailed {
            id: holding.id.to_owned(),
            realm: holding.realm.to_owned(),
            folder: holding.folder.display().to_string(),
            program: tried.program.clone(),
            error: systems_words(tried),
            errno: tried.errno,
            failed: tried.failed,
            as_held: held.map(|held| HeldBefore {
                program: held.program.clone(),
                error: systems_words(held),
            }),
        };
        if record.fails_anew(&failed.line()) {
            holding.journal.start_failed(&failed);
        }
    }

    /// Keeps `tried` beside the hold's record, answering where, or
    /// none where it couldn't be kept, which the log says.
    fn keeps(&self, tried: &Unstarted) -> Option<String> {
        let (dir, id) = (self.holding.dir, self.holding.id);
        let kept = unstarted::path(dir, id).display().to_string();
        match unstarted::keep(dir, tried) {
            Ok(()) => Some(kept),
            Err(error) => {
                said!(
                    "mycelium: {} couldn't start, and what it tried couldn't be kept in \
                     {kept}: {error}",
                    id.as_bytes().escape_ascii(),
                );
                None
            }
        }
    }
}

/// The system's own words for why the start kept as `tried` failed:
/// those of its number where it gave one, since what is kept of a
/// folder that failed says the folder and a way round it about them,
/// which the journal's line says in words of its own.
fn systems_words(tried: &Unstarted) -> String {
    tried.errno.map_or_else(
        || tried.error.clone(),
        |errno| io::Error::from_raw_os_error(errno).to_string(),
    )
}

/// `sentences`, those that say something, as one line a window is
/// told between the lines its program draws.
fn lines(sentences: &[&str]) -> Vec<u8> {
    let said: Vec<&str> = (sentences.iter().copied())
        .filter(|sentence| !sentence.is_empty())
        .collect();
    format!("\r\n{}\r\n", said.join(" ")).into_bytes()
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

    // An arrival that lands
    // parked names the session its hold's next start resumes, as a
    // command held must for a holder to fall back to it, and running
    // it a second time would arrive over a session laid already. So
    // however its next start was named, a hold never falls back to
    // one.
    #[test]
    fn a_hold_never_falls_back_to_an_arrival_that_lands_parked() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let one = crate::carry::Done {
            session: "s-1".to_owned(),
            started_before: None,
        };
        let ordered = crate::carry::Ordered {
            by: "7WRKR1".to_owned(),
            why: "tern is short of memory".to_owned(),
        };
        let (quest, from) = ("QEST-20261112-HARBOR", "tern");
        let parked = crate::carry::parked_arriving(quest, from, "skiff", &one, &ordered)
            .expect("a cell's order, with its reason, rides a parked arrival")
            .command;
        assert_eq!(
            turn::resumed(&parked).as_deref(),
            Some("s-1"),
            "the arrival names the session it lands, by which its hold is found"
        );
        assert!(
            turn::resumes(&parked, "s-1") && turn::names(&parked, "s-1"),
            "as each reader of a hold's command reads it"
        );
        let held: Vec<&str> = parked.iter().map(String::as_str).collect();
        let by_id = words(&["pi", "--session", "s-1"]);
        let by_path = words(&["pi", "--session", "/s/2026-12-18T00-00-00-000Z_s-1.jsonl"]);
        for by in [Named::Next, Named::Again, Named::Resume] {
            for named in [&by_id, &by_path] {
                let fell = of_a_start(root.path(), &[], (Some(by), &held), |naming| {
                    naming.falls_back(named, Failed::Program)
                });
                assert!(!fell, "named {by:?} as {named:?}, it arrives a second time");
            }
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
