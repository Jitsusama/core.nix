//! The repository's own rules over the tree, run by rules-here
//! (`tools/rules-here`) beside the evaluation and heard before anything
//! is built.
//!
//! Every rule's check reads the whole tree, so every change moves them,
//! and they were built with the rest, once every check was evaluated: on
//! 30 November a gate ran its whole course only to fail
//! every-long-file-says-why, which rules-here says in about a minute, and
//! the gate after the fix paid it all again. So a run that builds begins
//! rules-here as it begins evaluating, and a rule that fails ends the run
//! before its first build, in the rule's own words. A tree without
//! rules-here, or where it couldn't run, builds as before, the rules'
//! checks among what it builds.

use std::path::Path;
use std::process::Command;
use std::thread::{self, JoinHandle};

/// Where rules-here is in a tree.
const SCRIPT: &str = "tools/rules-here/rules-here.sh";

/// What rules-here exits with when a rule failed; any other failure is
/// its own, leaving the rules unrun.
const FAILED: i32 = 1;

/// How a run of rules-here ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Ruled {
    /// Every rule it ran passed.
    Kept,
    /// A rule failed, as it said.
    Broken(String),
    /// It couldn't run the rules, for the reason given.
    Unrun(String),
}

/// How a run of rules-here that exited `code`, none for a signal, and
/// said `said`, ended.
pub fn ruled(code: Option<i32>, said: &str) -> Ruled {
    match code {
        Some(0) => Ruled::Kept,
        Some(FAILED) => Ruled::Broken(said.trim_end().to_owned()),
        Some(code) => Ruled::Unrun(format!("it exited {code}: {}", said.trim())),
        None => Ruled::Unrun("a signal ended it".to_owned()),
    }
}

/// rules-here's run beside the evaluation, until it's heard.
pub struct Rules(Option<JoinHandle<Ruled>>);

impl Rules {
    /// rules-here begun in the tree at `root`, when the run `builds` and
    /// the tree has it.
    pub fn begun(root: &str, builds: bool) -> Self {
        Self::begun_with("bash", root, builds)
    }

    /// rules-here begun as [`Rules::begun`] says, run by `shell`.
    fn begun_with(shell: &str, root: &str, builds: bool) -> Self {
        let script = Path::new(root).join(SCRIPT);
        if !builds || !script.is_file() {
            return Self(None);
        }
        let mut command = Command::new(shell);
        command.arg(script).current_dir(root);
        Self(Some(thread::spawn(move || match command.output() {
            Ok(output) => {
                let said = format!(
                    "{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
                ruled(output.status.code(), &said)
            }
            Err(error) => Ruled::Unrun(format!("it couldn't be started: {error}")),
        })))
    }

    /// Waits for rules-here, the first time it's asked: a rule that failed
    /// is the run's failure, with what rules-here said of it, and rules it
    /// couldn't run are said and passed over, since their checks still
    /// build.
    pub fn heard(&mut self) -> Result<(), String> {
        let Some(running) = self.0.take() else {
            return Ok(());
        };
        let ended = running
            .join()
            .unwrap_or_else(|_| Ruled::Unrun("its thread panicked".to_owned()));
        match ended {
            Ruled::Kept => {
                eprintln!("changed-checks: every rule rules-here runs passed");
                Ok(())
            }
            Ruled::Broken(said) => Err(format!(
                "a repository rule failed, so nothing was built:\n{said}"
            )),
            Ruled::Unrun(why) => {
                eprintln!(
                    "changed-checks: rules-here didn't run, so the rules' checks build with the \
                     rest: {why}"
                );
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    /// A tree at `scratch` whose rules-here says `said` and exits `code`.
    fn tree_whose_rules(scratch: &Scratch, said: &str, code: i32) -> String {
        let folder = scratch.join("tools/rules-here");
        std::fs::create_dir_all(&folder).expect("rules-here's folder is made");
        let script = format!("printf '%s\\n' '{said}'\nexit {code}\n");
        std::fs::write(folder.join("rules-here.sh"), script).expect("rules-here is written");
        scratch.to_string_lossy().into_owned()
    }

    #[test]
    fn a_rule_that_fails_ends_the_run_in_its_own_words() {
        let scratch = Scratch::new("rules-broken");
        let root = tree_whose_rules(&scratch, "✕ every-long-file-says-why failed", 1);
        let heard = Rules::begun_with("/bin/sh", &root, true).heard();
        assert_eq!(
            heard,
            Err("a repository rule failed, so nothing was built:\n\
                 ✕ every-long-file-says-why failed"
                .to_owned())
        );
    }

    #[test]
    fn rules_kept_or_unrun_leave_the_run_to_build() {
        let scratch = Scratch::new("rules-kept");
        let root = tree_whose_rules(&scratch, "7 passed, 0 failed", 0);
        assert_eq!(Rules::begun_with("/bin/sh", &root, true).heard(), Ok(()));
        let root = tree_whose_rules(&scratch, "✕ couldn't read the rules", 69);
        assert_eq!(Rules::begun_with("/bin/sh", &root, true).heard(), Ok(()));
    }

    #[test]
    fn a_run_that_builds_nothing_or_a_tree_without_rules_here_runs_none() {
        let scratch = Scratch::new("rules-none");
        let root = tree_whose_rules(&scratch, "✕ x failed", 1);
        let mut unbuilt = Rules::begun_with("/bin/sh", &root, false);
        assert!(unbuilt.0.is_none(), "a run building nothing ran the rules");
        assert_eq!(unbuilt.heard(), Ok(()));
        let bare = Scratch::new("rules-bare");
        std::fs::create_dir_all(&*bare).expect("a tree is made");
        let without = Rules::begun_with("/bin/sh", &bare.to_string_lossy(), true);
        assert!(
            without.0.is_none(),
            "a tree without rules-here ran something"
        );
    }

    #[test]
    fn each_way_rules_here_ends_is_told_apart() {
        assert_eq!(ruled(Some(0), "ok"), Ruled::Kept);
        assert_eq!(
            ruled(Some(1), "✕ x failed\n"),
            Ruled::Broken("✕ x failed".to_owned())
        );
        assert_eq!(
            ruled(Some(69), "✕ no nix\n"),
            Ruled::Unrun("it exited 69: ✕ no nix".to_owned())
        );
        assert_eq!(
            ruled(None, ""),
            Ruled::Unrun("a signal ended it".to_owned())
        );
    }
}
