//! Git as cadence runs it, unattended on a timer: it never asks anyone
//! for a password or a passphrase. A remote wanting one fails at once,
//! saying so, rather than opening a prompt on Joel's desktop, where a
//! user unit's environment can name a graphical askpass for every program.
//!
//! And git that looks for a repository no higher than cadence's own
//! folder. Most of cadence's reads run git inside the clone it keeps
//! there; where no clone stands yet, or one git won't take, git looks in
//! the folders above, and a `.git` a session's command laid beside the
//! clone is then the repository asked. The units name that ceiling in
//! their environment; a cadence typed by hand has none but this.
//!
//! The ceiling holds git started below cadence's folder, as every read
//! is. It doesn't hold git started in that folder itself: git always
//! looks in the folder it is started in, whatever ceiling it is told.
//! And none is named, with no word said, where the folder's path holds a
//! colon, which git reads as the end of one ceiling: git then keeps only
//! the ceiling it was started with.

use std::env;
use std::ffi::OsString;
use std::process::{Command, Stdio};

/// What tells git the folders it may look no higher than.
const CEILING: &str = "GIT_CEILING_DIRECTORIES";

/// What tells git and ssh where to ask, each left unset, so nothing is
/// asked; the config another git passes its children, so none comes in
/// from whoever started cadence; and what names a repository, its stores
/// or its programs over the folder git is run on, as a git hook or a
/// rebase sets them for whatever it starts: a cadence run by hand from
/// one would else fetch into that repository.
const UNSET: [&str; 14] = [
    "GIT_ASKPASS",
    "SSH_ASKPASS",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_NAMESPACE",
    "GIT_TEMPLATE_DIR",
    "GIT_SSH_COMMAND",
    "GIT_EXEC_PATH",
];

/// Git, ready for its arguments, set never to ask: no terminal prompt, no
/// askpass from the environment or from any config, ssh never asking
/// either, and nothing to read from; and looking for a repository no
/// higher than cadence's own folder ([`ceiling`]).
pub fn git() -> Command {
    git_by(|name| env::var_os(name))
}

/// [`git`], reading the environment by `var`.
fn git_by(var: impl Fn(&str) -> Option<OsString>) -> Command {
    let mut git = Command::new("git");
    git.args(["-c", "core.askPass="])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("SSH_ASKPASS_REQUIRE", "never")
        .stdin(Stdio::null());
    for name in UNSET {
        git.env_remove(name);
    }
    if let Some(ceiling) = ceiling(&var) {
        git.env(CEILING, ceiling);
    }
    git
}

/// The folders git may look no higher than: cadence's own, as `var`, the
/// environment, names it ([`crate::state_home_by`]), ahead of any git was
/// already held to. None where the environment names no state folder,
/// which is an absolute path or none at all, as a ceiling must be, or
/// one git can't be told of: a colon in it would end the ceiling there.
/// Git then keeps whatever ceiling it was started with.
fn ceiling(var: &impl Fn(&str) -> Option<OsString>) -> Option<OsString> {
    let own = crate::state_home_by(var)?.join(crate::OWN);
    if own.to_string_lossy().contains(':') {
        return None;
    }
    let mut all = own.into_os_string();
    if let Some(held) = var(CEILING).filter(|held| !held.is_empty()) {
        all.push(":");
        all.push(held);
    }
    Some(all)
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::fs;
    use std::path::Path;

    use super::*;

    /// An environment naming `state` as the account's state folder and
    /// `held` as the ceiling git was started with.
    fn naming(state: &Path, held: Option<&str>) -> impl Fn(&str) -> Option<OsString> {
        let state = state.as_os_str().to_owned();
        let held = held.map(OsString::from);
        move |name| match name {
            "XDG_STATE_HOME" => Some(state.clone()),
            CEILING => held.clone(),
            _ => None,
        }
    }

    /// Whether `git`, run inside `folder`, finds a repository to answer for.
    fn finds_a_repository(mut git: Command, folder: &Path) -> bool {
        git.arg("-C")
            .arg(folder)
            .args(["rev-parse", "--git-dir"])
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("git runs")
            .status
            .success()
    }

    #[test]
    fn git_looks_for_no_repository_above_cadences_own_folder() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let own = root.path().join(crate::OWN);
        let clone = own.join("core.git");
        fs::create_dir_all(&clone).expect("an empty folder where the clone would stand");
        let laid = Command::new("git")
            .arg("init")
            .arg("--quiet")
            .arg(&own)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .status()
            .expect("git runs");
        assert!(laid.success(), "no repository was laid beside the clone");
        // Named no state folder, git is held to nothing and takes the
        // repository laid above: the fault this guards, so the case shows
        // it can catch one. Whoever runs the case may hold git to a
        // ceiling of their own, as cadence's units do, which is taken off.
        let mut held_to_nothing = git_by(|_| None);
        held_to_nothing.env_remove(CEILING);
        assert!(
            finds_a_repository(held_to_nothing, &clone),
            "the repository laid above the empty clone isn't one git would find"
        );
        assert!(
            !finds_a_repository(git_by(naming(root.path(), None)), &clone),
            "git answered for a repository laid above cadence's clone"
        );
        // The ceiling stops the look above and nothing else: a clone that
        // stands below it still answers, as every read of the card needs.
        let made = Command::new("git")
            .args(["init", "--quiet", "--bare"])
            .arg(&clone)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .status()
            .expect("git runs");
        assert!(made.success(), "no clone was made below the ceiling");
        assert!(
            finds_a_repository(git_by(naming(root.path(), None)), &clone),
            "held to cadence's folder, git no longer finds the clone standing below it"
        );
    }

    #[test]
    fn the_ceiling_is_cadences_own_folder_ahead_of_any_git_was_held_to() {
        let state = Path::new("/state");
        assert_eq!(
            ceiling(&naming(state, None)),
            Some(OsString::from("/state/cadence")),
            "cadence's own folder isn't the ceiling"
        );
        assert_eq!(
            ceiling(&naming(state, Some("/a:/b"))),
            Some(OsString::from("/state/cadence:/a:/b")),
            "a ceiling git was started with is dropped or put first"
        );
        assert_eq!(
            ceiling(&naming(state, Some(""))),
            Some(OsString::from("/state/cadence")),
            "an empty ceiling adds an entry"
        );
        let home = |name: &str| (name == "HOME").then(|| OsString::from("/home/someone"));
        assert_eq!(
            ceiling(&home),
            Some(OsString::from("/home/someone/.local/state/cadence")),
            "with no state folder named, the one in HOME isn't read"
        );
        // `XDG_STATE_HOME= cadence tick`, or a path from wherever it was
        // typed: taken as given, cadence's folder went under that place
        // and no ceiling was named at all.
        for named in ["", "state", "./state"] {
            let unfit = |name: &str| match name {
                "XDG_STATE_HOME" => Some(OsString::from(named)),
                "HOME" => Some(OsString::from("/home/someone")),
                _ => None,
            };
            assert_eq!(
                ceiling(&unfit),
                Some(OsString::from("/home/someone/.local/state/cadence")),
                "a state folder named as {named:?}, no absolute path, isn't read as none named"
            );
        }
    }

    #[test]
    fn no_ceiling_is_named_where_git_could_not_be_told_of_it() {
        assert_eq!(
            ceiling(&|_| None),
            None,
            "a ceiling is named though the environment names no state folder"
        );
        assert_eq!(
            ceiling(&naming(Path::new("state"), Some("/a"))),
            None,
            "a ceiling is named with no state folder but one that is no absolute path"
        );
        let home = |name: &str| (name == "HOME").then(|| OsString::from("home/someone"));
        assert_eq!(
            ceiling(&home),
            None,
            "a path git reads as no ceiling is named as one"
        );
        assert_eq!(
            ceiling(&naming(Path::new("/a:b"), None)),
            None,
            "a colon in the folder's path names two ceilings, neither cadence's"
        );
        let git = git_by(|_| None);
        assert!(
            git.get_envs().all(|(key, _)| key != OsStr::new(CEILING)),
            "with none to name, the ceiling git was started with is written over"
        );
    }

    #[test]
    fn git_never_asks_and_takes_no_askpass_from_anywhere() {
        let git = git();
        let envs: Vec<(&OsStr, Option<&OsStr>)> = git.get_envs().collect();
        let set = |name: &str| {
            envs.iter()
                .find(|(key, _)| *key == OsStr::new(name))
                .map(|(_, value)| *value)
        };
        assert_eq!(
            set("GIT_TERMINAL_PROMPT"),
            Some(Some(OsStr::new("0"))),
            "git may prompt on a terminal"
        );
        assert_eq!(
            set("SSH_ASKPASS_REQUIRE"),
            Some(Some(OsStr::new("never"))),
            "ssh may ask through an askpass"
        );
        for name in UNSET {
            assert_eq!(
                set(name),
                Some(None),
                "{name} comes in from whoever started it"
            );
        }
        // Named here as well as there, so one dropped from the list shows.
        let named = "DIR WORK_TREE INDEX_FILE COMMON_DIR OBJECT_DIRECTORY \
                     ALTERNATE_OBJECT_DIRECTORIES NAMESPACE TEMPLATE_DIR SSH_COMMAND EXEC_PATH";
        for name in named.split(' ').map(|end| format!("GIT_{end}")) {
            let name = name.as_str();
            assert_eq!(
                set(name),
                Some(None),
                "{name} would send git to a repository, a store or a program not asked for"
            );
        }
        let args: Vec<&OsStr> = git.get_args().collect();
        assert_eq!(
            args,
            [OsStr::new("-c"), OsStr::new("core.askPass=")],
            "a config's askpass could still be asked"
        );
        // The cases above give `ceiling` an environment of their own; this
        // one holds that git as cadence starts it reads the real one.
        assert_eq!(
            set(CEILING).flatten().map(OsStr::to_owned),
            ceiling(&|name| env::var_os(name)),
            "git as cadence starts it isn't told the ceiling its own environment names"
        );
    }
}
