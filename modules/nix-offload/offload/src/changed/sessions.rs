//! A machine that holds sessions evaluates no changed-checks run where
//! it was asked, though it builds for itself: the run is turned away
//! aloud, with the machine's own words of where such a run goes. One
//! that sends its runs away says the same words to a run no builder
//! took, and either refuses changed-checks `--here`.
//!
//! A machine that builds for itself was taken to be one nobody works at
//! (`itself.rs`). One in the cloud holds sessions all the same, each at
//! work for a person: on 18 December a machine holding 74 of them read
//! 0.84 of its processors busy and a load of 99.5 while two sessions'
//! runs evaluated on it at once, at 15.8 and 19.9 processors, each
//! saying only that the machine builds for itself. Its four turns
//! (`turns.rs`) bound how many evaluate at once and not what one costs
//! the sessions beside it.
//!
//! The machine says so itself, with a file, as one that builds for
//! itself does. Whether it holds sessions changes while it is up, as a
//! placer fills it or keeps it for runs alone, so the file may name
//! marks, each a path whose being there says the machine holds none
//! now: only the machine knows who lays them. It's read from an absolute
//! folder alone, so no tree can hold one that says so for the machine.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::away::Named;

/// The file under XDG's config folder whose being there says this
/// machine holds sessions, as the home module writes it.
pub const NAMED: &str = "nix-offload/holds-sessions";

/// Where a run turned away is told to go by a machine that names
/// nowhere.
const ELSEWHERE: &str = "push its commit and run it on a machine that holds none";

/// What a machine that holds sessions says of the runs it turns away.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// What a run turned away is told to do instead, in the machine's
    /// words.
    pub says: Option<String>,
    /// Its file, where that isn't read as the home module writes it:
    /// one that can't be read names no mark and no words, and a mark it
    /// names by no whole path frees nothing. Said to a run turned away,
    /// whole, since nothing else says why a mark laid frees nothing or
    /// which file to open.
    pub misread: Option<PathBuf>,
}

/// What this machine says of holding sessions, as XDG's config folder,
/// `config`, holds it, or nothing where it doesn't say so or a mark its
/// file names is there, which says it holds none now. A folder that
/// isn't absolute says nothing, as for a machine that builds for itself.
/// A file that is there and can't be read as what the home module
/// writes still says so, naming no mark and no words, and a mark that
/// is no whole path frees nothing: a machine that said it holds
/// sessions mustn't evaluate beside them for a file gone wrong. Either
/// is said to the run turned away, with the file whole.
pub fn holds_sessions(config: &Path) -> Option<Held> {
    if !config.is_absolute() {
        return None;
    }
    let file = config.join(NAMED);
    // Only a file that isn't there says nothing: a link that leads
    // nowhere, as the home module's is once its store path is gone, and
    // a file that can't be asked after, are files gone wrong.
    if matches!(file.symlink_metadata(), Err(error) if error.kind() == ErrorKind::NotFound) {
        return None;
    }
    let named = Named::of(&file);
    let marks = named.each("unless");
    let holds_none = marks
        .iter()
        .any(|mark| whole(mark) && Path::new(mark).exists());
    let misread = !named.written() || marks.iter().any(|mark| !whole(mark));
    (!holds_none).then(|| Held {
        says: named.words("says"),
        misread: misread.then_some(file),
    })
}

/// Whether `mark` is a whole path, the only kind that frees a machine:
/// a name alone would be looked for wherever the run stands.
fn whole(mark: &str) -> bool {
    Path::new(mark).is_absolute()
}

impl Held {
    /// What a changed-checks run turned away is told: the machine, why,
    /// and last where the run goes, in the machine's own words where it
    /// has some.
    pub fn turns_away(&self) -> String {
        let misread = self.misread.as_ref().map_or_else(String::new, |file| {
            format!(
                ", and its file {} isn't read as the home module writes it, so a mark laid may \
                 free nothing",
                file.display()
            )
        });
        format!(
            "this machine holds sessions, so no changed-checks run is evaluated on it{misread}: {}",
            self.says.as_deref().unwrap_or(ELSEWHERE)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A config folder under `within` whose file holds `text`, where
    /// there is some.
    fn config_in(within: &Path, text: Option<&str>) -> tempfile::TempDir {
        let config = tempfile::tempdir_in(within).expect("a config folder");
        let file = config.path().join(NAMED);
        let folder = file.parent().expect("the file's folder");
        fs::create_dir_all(folder).expect("the file's folder is made");
        if let Some(text) = text {
            fs::write(&file, text).expect("the machine's file is written");
        }
        config
    }

    /// [`config_in`] the temporary folder.
    fn config(text: Option<&str>) -> tempfile::TempDir {
        config_in(&std::env::temp_dir(), text)
    }

    /// What the file says when it names `marks` as the paths that each
    /// say the machine holds no session now.
    fn unless(marks: &[&Path]) -> String {
        serde_json::json!({ "unless": marks, "says": "lay it by the run road" }).to_string()
    }

    #[test]
    fn a_machine_with_no_file_holds_no_sessions() {
        assert_eq!(holds_sessions(config(None).path()), None);
    }

    #[test]
    fn the_machine_holds_sessions_until_a_mark_of_its_is_there() {
        let marks = tempfile::tempdir().expect("a folder for the marks");
        let mark = marks.path().join("runs-only");
        let config = config(Some(&unless(&[&marks.path().join("builds"), &mark])));
        assert_eq!(
            holds_sessions(config.path()),
            Some(Held {
                says: Some("lay it by the run road".to_owned()),
                misread: None,
            }),
            "with no mark laid, the machine didn't say it holds sessions"
        );
        fs::write(&mark, "").expect("the mark is laid");
        assert_eq!(
            holds_sessions(config.path()),
            None,
            "with its mark laid, the machine still said it holds sessions"
        );
        fs::remove_file(&mark).expect("the mark is taken away");
        assert!(
            holds_sessions(config.path()).is_some(),
            "with its mark taken away, the machine held no sessions"
        );
    }

    #[test]
    fn a_file_made_by_hand_may_name_its_one_mark_alone() {
        let marks = tempfile::tempdir().expect("a folder for the mark");
        let named = serde_json::json!({ "unless": marks.path() }).to_string();
        assert_eq!(
            holds_sessions(config(Some(&named)).path()),
            None,
            "a mark named alone, and there, freed nothing"
        );
    }

    #[test]
    fn a_file_that_names_nothing_still_says_so() {
        for text in [
            "{}",
            r#"{"unless":[],"says":""}"#,
            r#"{"unless":null,"says":null}"#,
            r#"{"unless":[7]}"#,
        ] {
            assert_eq!(
                holds_sessions(config(Some(text)).path()),
                Some(Held::default()),
                "a file holding {text:?} didn't say the machine holds sessions"
            );
        }
    }

    /// What a machine says whose file under `config` is there and isn't
    /// read as the home module writes it.
    fn misread(config: &Path) -> Held {
        Held {
            says: None,
            misread: Some(config.join(NAMED)),
        }
    }

    #[test]
    fn a_file_that_cant_be_read_still_says_so_and_names_itself_whole() {
        for text in ["", "not what is written", "[]", "null"] {
            let config = config(Some(text));
            assert_eq!(
                holds_sessions(config.path()),
                Some(misread(config.path())),
                "a file holding {text:?} didn't say the machine holds sessions, or which file \
                 isn't read"
            );
        }
        // A mark laid then frees nothing, and nothing else says why or
        // which file to open.
        assert_eq!(
            misread(Path::new("/home/of/an/account/.config")).turns_away(),
            "this machine holds sessions, so no changed-checks run is evaluated on it, and its \
             file /home/of/an/account/.config/nix-offload/holds-sessions isn't read as the home \
             module writes it, so a mark laid may free nothing: push its commit and run it on a \
             machine that holds none"
        );
    }

    #[test]
    fn a_file_that_is_a_link_to_nothing_still_says_so() {
        let config = config(None);
        let gone = config.path().join("gone-from-the-store");
        std::os::unix::fs::symlink(gone, config.path().join(NAMED)).expect("a link is made");
        assert_eq!(holds_sessions(config.path()), Some(misread(config.path())));
    }

    #[test]
    fn a_file_that_cant_be_asked_after_still_says_so() {
        // Its folder is a file, so asking after it fails, and not as
        // for one that isn't there.
        let config = tempfile::tempdir().expect("a config folder");
        let folder = Path::new(NAMED).parent().expect("the file's folder");
        fs::write(config.path().join(folder), "").expect("a file where the folder goes");
        assert_eq!(holds_sessions(config.path()), Some(misread(config.path())));
    }

    #[test]
    fn a_mark_named_by_no_whole_path_frees_nothing() {
        // A name alone would be looked for wherever the run stands, which
        // is a tree a commit can put the mark in. The home module writes
        // none, so a file made by hand that does is said, as nothing
        // else tells whoever lays the mark why it frees nothing.
        for named in [
            r#"{"unless":"."}"#,
            r#"{"unless":["."]}"#,
            r#"{"unless":[7, ""]}"#,
        ] {
            let config = config(Some(named));
            assert_eq!(
                holds_sessions(config.path()),
                Some(misread(config.path())),
                "a file holding {named} freed the machine by a path that is no whole one, or \
                 didn't say its file isn't as the home module writes it"
            );
        }
    }

    #[test]
    fn a_folder_that_isnt_absolute_says_nothing() {
        // With no home it's read from wherever the run stands, which is
        // a tree a commit can put the file in. The folder is made under
        // the one the tests run in, to be named from there.
        let here = std::env::current_dir().expect("the folder the tests run in");
        let config = config_in(&here, Some("{}"));
        let named = config.path().strip_prefix(&here).expect("a path from here");
        assert!(
            named.join(NAMED).exists(),
            "the file isn't found from the folder the tests run in"
        );
        assert_eq!(holds_sessions(named), None);
        assert_eq!(holds_sessions(config.path()), Some(Held::default()));
    }

    #[test]
    fn a_run_turned_away_is_told_the_machine_why_and_last_where_it_goes() {
        let named = Held {
            says: Some("lay it by the run road".to_owned()),
            misread: None,
        };
        assert_eq!(
            named.turns_away(),
            "this machine holds sessions, so no changed-checks run is evaluated on it: lay it \
             by the run road"
        );
        let unnamed = Held::default().turns_away();
        assert!(
            unnamed.ends_with(": push its commit and run it on a machine that holds none"),
            "a machine that names nowhere gave a run turned away no way to take: {unnamed}"
        );
    }

    #[test]
    fn the_machines_words_are_said_on_one_line() {
        // Cut as the words of a machine that sends its builds away are
        // (`away.rs` holds the cut's own cases).
        let config = config(Some(r#"{"says":"lay it\nby the run road"}"#));
        assert_eq!(
            holds_sessions(config.path()).and_then(|held| held.says),
            Some("lay it by the run road".to_owned())
        );
    }
}
