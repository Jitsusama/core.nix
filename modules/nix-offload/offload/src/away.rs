//! A machine that sends its builds away builds none of an agent's where
//! it was asked: its cargo goes to a lent builder or to the program the
//! machine names, or is refused aloud, and `there --here-when-idle`
//! builds nothing here.
//!
//! A machine someone sits at, once its lender is taken away, has no
//! builder standing, and until 18 December no builder read as leave to
//! build here. From 02:30 to 03:30 UTC that day an agent's clippy, a
//! crate's 859 tests and its debug builds, each asked through `nix-offload
//! cargo` on such a machine, all ran on it: 495 processor seconds in the
//! hour, the largest single piece of its load, each saying only that it
//! ran here in its turn, or nothing. On 25 November a suite that found no
//! lent builder had compiled there at a load of 238.
//!
//! The machine says so itself, with a file, as one that builds for itself
//! does (`changed/itself.rs`), since no code can tell a machine a person
//! sits at from one nobody does. The file holds what only the machine
//! knows: the program a commit's run is handed to, where it has one, and
//! what a refused run is told to do instead. It's read from an absolute
//! folder alone, so no tree can hold one that says so for the machine.
//!
//! What a caller types still builds here, and says so: `there --here`,
//! and cargo with `NIX_OFFLOAD_CARGO=here`, for a build that must touch
//! this machine's hardware.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;
use terminal_kit::{Exit, Failure};

/// The file under XDG's config folder whose being there says this
/// machine sends its builds away, as the home module writes it.
pub const NAMED: &str = "nix-offload/sends-away";

/// How many letters of the machine's words a refusal says.
const SAID: usize = 300;

/// What a machine's own file names, as the home module writes one in
/// JSON: this file's, and the one of a machine that holds sessions
/// (`changed/sessions.rs`).
pub struct Named(Value);

impl Named {
    /// What `file` names, which is nothing where it can't be read as
    /// what the home module writes: what its being there says, it still
    /// says.
    pub fn of(file: &Path) -> Self {
        // A file that is there and can't be read names nothing, and the
        // machine still is what the file's being there says.
        let said = fs::read_to_string(file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self(said)
    }

    /// Whether `file` was read as what the home module writes, and not
    /// as one that names nothing for being unread or written otherwise.
    pub fn written(&self) -> bool {
        self.0.is_object()
    }

    /// The word it names as `name`, or none where it names none there.
    pub fn word(&self, name: &str) -> Option<&str> {
        self.0
            .get(name)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|word| !word.is_empty())
    }

    /// Each word it names as `name`, where it names a list of them
    /// there, or the one where it names one.
    pub fn each(&self, name: &str) -> Vec<&str> {
        let listed = self.0.get(name).and_then(Value::as_array);
        listed.map_or_else(
            || self.word(name).into_iter().collect(),
            |listed| listed.iter().filter_map(Value::as_str).collect(),
        )
    }

    /// The machine's words it names as `name`, which are said to a
    /// person, so they're cut to a line of what prints.
    pub fn words(&self, name: &str) -> Option<String> {
        self.word(name).map(|words| {
            words
                .chars()
                .map(|letter| if letter.is_control() { ' ' } else { letter })
                .take(SAID)
                .collect()
        })
    }
}

/// What a machine that sends its builds away says of where they go.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Away {
    /// The program a commit's run is handed to, as `PROGRAM run ORIGIN
    /// COMMIT FOLDER WORD...`: it runs the words in FOLDER of a checkout
    /// of COMMIT, fetched from ORIGIN, on a machine elsewhere, and ends
    /// as they did, or with one of the three codes `cargo/handed.rs`
    /// reads where they never ran or their end never came home.
    pub through: Option<PathBuf>,
    /// What a refused run is told to do instead, in the machine's words.
    pub says: Option<String>,
}

/// What this machine says of sending its builds away, as XDG's config
/// folder, `config`, holds it, or nothing where it doesn't say so. A
/// folder that isn't absolute says nothing, as for a machine that builds
/// for itself. A file that is there and can't be read as what the home
/// module writes still says so, naming no program and no words: a
/// machine that said it sends its builds away mustn't build here for a
/// file gone wrong.
pub fn sends_away(config: &Path) -> Option<Away> {
    if !config.is_absolute() {
        return None;
    }
    let file = config.join(NAMED);
    // The name is asked for, not what it leads to: the home module lays
    // the file as a link into the store, and one whose end is gone, or
    // that can't be followed, is still the machine having said so. Only a
    // name that isn't there says nothing, as one under a path part that
    // is no folder isn't, on a machine that never laid the file.
    let absent = |error: io::Error| {
        matches!(
            error.kind(),
            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
        )
    };
    if fs::symlink_metadata(&file).is_err_and(absent) {
        return None;
    }
    let named = Named::of(&file);
    Some(Away {
        through: named
            .word("through")
            .map(PathBuf::from)
            .filter(|program| program.is_absolute()),
        says: named.words("says"),
    })
}

/// What a caller types to build here all the same, said in every refusal
/// so the one way round is the one that says so.
pub const TYPED: &str = "NIX_OFFLOAD_CARGO=here runs here a build that must touch this \
                         machine's hardware";

impl Away {
    /// The refusal of `run`, such as `cargo test`, for `why`, with what
    /// to do `then` where the run itself can be put right, the machine's
    /// own words of where to go instead, and what a caller types to
    /// build here all the same.
    pub fn refuses(&self, run: &str, why: &str, then: Option<&str>) -> Failure {
        let mut told =
            String::from("this machine sends its builds away, so none runs here unasked");
        for words in [then, self.says.as_deref(), Some(TYPED)]
            .into_iter()
            .flatten()
        {
            told.push_str("; ");
            told.push_str(words);
        }
        Failure::new(Exit::Refused, format!("{run} wasn't run, since {why}")).because(told)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(text: Option<&str>) -> tempfile::TempDir {
        let config = tempfile::tempdir().expect("a config folder");
        if let Some(text) = text {
            let file = config.path().join(NAMED);
            fs::create_dir_all(file.parent().expect("its folder")).expect("its folder is made");
            fs::write(file, text).expect("the file is written");
        }
        config
    }

    #[test]
    fn a_machine_with_no_file_doesnt_send_its_builds_away() {
        assert_eq!(sends_away(config(None).path()), None);
    }

    #[test]
    fn the_file_names_the_program_and_the_machines_words() {
        let config = config(Some(
            r#"{"through":"/run/a/hand-over","says":"start the work's session on a cloud machine"}"#,
        ));
        assert_eq!(
            sends_away(config.path()),
            Some(Away {
                through: Some(PathBuf::from("/run/a/hand-over")),
                says: Some("start the work's session on a cloud machine".to_owned()),
            })
        );
    }

    #[test]
    fn a_file_that_names_nothing_still_says_so() {
        for text in [
            "{}",
            r#"{"through":null,"says":""}"#,
            "",
            "not what is written",
        ] {
            assert_eq!(
                sends_away(config(Some(text)).path()),
                Some(Away::default()),
                "a file holding {text:?} didn't say the machine sends its builds away"
            );
        }
    }

    #[test]
    fn a_link_whose_end_is_gone_still_says_so() {
        // The home module lays the file as a link into the store, so the
        // file gone wrong a machine is likeliest to meet is one whose
        // store path is gone, which read as a machine that never said so.
        let config = config(None);
        let file = config.path().join(NAMED);
        fs::create_dir_all(file.parent().expect("its folder")).expect("its folder is made");
        std::os::unix::fs::symlink(config.path().join("gone"), &file).expect("a link");
        assert_eq!(sends_away(config.path()), Some(Away::default()));
    }

    #[test]
    fn a_name_under_what_is_no_folder_says_nothing() {
        // A machine that never laid the file, whose config path runs
        // through a plain file, never said it sends its builds away.
        let config = config(None);
        fs::write(config.path().join("nix-offload"), "").expect("a plain file");
        assert_eq!(sends_away(config.path()), None);
    }

    #[test]
    fn a_program_named_by_no_whole_path_is_none() {
        // A name alone would be found on the path, which a tree's dev
        // shell sets.
        let config = config(Some(r#"{"through":"hand-over"}"#));
        assert_eq!(sends_away(config.path()), Some(Away::default()));
    }

    #[test]
    fn a_folder_that_isnt_absolute_says_nothing() {
        // With no home it's read from wherever the run stands, which is
        // a tree a commit can put the file in.
        let config = config(Some("{}"));
        let folder = config.path().file_name().expect("the folder's name");
        let under = config.path().parent().expect("the folder it's in");
        let said = std::process::Command::new(std::env::current_exe().expect("this test"))
            .current_dir(under)
            .env("NIX_OFFLOAD_AWAY_READ_FROM", folder)
            .args([
                "--exact",
                "away::tests::read_from_a_relative_folder",
                "--nocapture",
            ])
            .output()
            .expect("the test runs again");
        assert!(
            String::from_utf8_lossy(&said.stdout).contains("read: None"),
            "a relative folder holding the file said the machine sends its builds away: {}",
            String::from_utf8_lossy(&said.stdout)
        );
    }

    /// Run again by the test above, in the folder the config is in, to
    /// read it by a path that isn't absolute.
    #[test]
    fn read_from_a_relative_folder() {
        if let Some(folder) = std::env::var_os("NIX_OFFLOAD_AWAY_READ_FROM") {
            println!("read: {:?}", sends_away(Path::new(&folder)));
        }
    }

    #[test]
    fn the_machines_words_are_cut_to_a_line_of_what_prints() {
        let long = "a".repeat(SAID + 50);
        let config = config(Some(&format!(r#"{{"says":"go\nthere\u001b[2J {long}"}}"#)));
        let says = sends_away(config.path())
            .and_then(|away| away.says)
            .expect("its words");
        assert_eq!(says.chars().count(), SAID, "its words weren't cut");
        assert!(
            says.starts_with("go there [2J a"),
            "a control character was said: {says:?}"
        );
    }

    #[test]
    fn a_refusal_says_why_what_to_do_where_to_go_and_what_is_typed_to_build_here() {
        let away = Away {
            through: None,
            says: Some("start the work's session on a cloud machine".to_owned()),
        };
        let refused = away.refuses(
            "cargo test",
            "its commit is on no branch of its remote",
            Some("push it and ask again"),
        );
        assert_eq!(refused.code(), 77, "a refusal didn't end as one");
        assert!(!refused.said, "the refusal would be said by nothing");
        assert_eq!(
            refused.what,
            "cargo test wasn't run, since its commit is on no branch of its remote"
        );
        assert_eq!(
            refused.why.as_deref(),
            Some(
                "this machine sends its builds away, so none runs here unasked; push it and \
                 ask again; start the work's session on a cloud machine; NIX_OFFLOAD_CARGO=here \
                 runs here a build that must touch this machine's hardware"
            )
        );
    }

    #[test]
    fn a_refusal_with_nothing_to_put_right_names_only_the_typed_way() {
        let refused = Away::default().refuses("cargo fix", "it changes files where it runs", None);
        assert_eq!(
            refused.why.as_deref(),
            Some(
                "this machine sends its builds away, so none runs here unasked; \
                 NIX_OFFLOAD_CARGO=here runs here a build that must touch this machine's \
                 hardware"
            )
        );
    }
}
