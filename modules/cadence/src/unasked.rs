//! Git as cadence runs it, unattended on a timer: it never asks anyone
//! for a password or a passphrase. A remote wanting one fails at once,
//! saying so, rather than opening a prompt on Joel's desktop, where a
//! user unit's environment can name a graphical askpass for every program.

use std::process::{Command, Stdio};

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
/// either, and nothing to read from.
pub fn git() -> Command {
    let mut git = Command::new("git");
    git.args(["-c", "core.askPass="])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("SSH_ASKPASS_REQUIRE", "never")
        .stdin(Stdio::null());
    for name in UNSET {
        git.env_remove(name);
    }
    git
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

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
    }
}
