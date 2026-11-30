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
//!
//! rules-here runs the tree's own rules outside a sandbox, as anyone
//! working in the tree would, where its checks run them sandboxed: a run
//! on a lent builder runs them in the builder's account.

use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// Where rules-here is in a tree.
const SCRIPT: &str = "tools/rules-here/rules-here.sh";

/// What rules-here exits with when a rule failed. It exits so too when
/// its own shell fails under `set -e`, so a run is a rule's failure only
/// when it also names a rule that failed ([`FAILED_RULE`]).
const FAILED: i32 = 1;

/// How rules-here names each rule that failed: `✕ <rule> failed`.
const FAILED_RULE: (&str, &str) = ("✕ ", " failed");

/// How long rules-here may run before it's stopped and passed over: it
/// takes about a minute, more on a fresh builder that first fetches the
/// rules' programs, and one held up on the network mustn't hold the build.
const LONGEST: Duration = Duration::from_secs(600);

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
    let names_a_failure = said.lines().any(|line| {
        line.strip_prefix(FAILED_RULE.0)
            .is_some_and(|rest| rest.ends_with(FAILED_RULE.1))
    });
    match code {
        Some(0) => Ruled::Kept,
        Some(FAILED) if names_a_failure => Ruled::Broken(said.trim_end().to_owned()),
        Some(code) => Ruled::Unrun(format!("it exited {code}: {}", said.trim())),
        None => Ruled::Unrun("a signal ended it".to_owned()),
    }
}

/// Where rules-here's run stands.
enum Hearing {
    /// Nothing runs: the run builds nothing, or the tree has no rules-here.
    Unbegun,
    /// It runs in process group `group`, its end coming on `ended`.
    Running {
        group: u32,
        began: Instant,
        ended: Receiver<Ruled>,
    },
    /// It was heard, so this is what every later asking is told.
    Heard(Result<(), String>),
}

/// rules-here's run beside the evaluation, until it's heard. Asked from
/// the build's thread and the evaluation's alike, it's waited for once.
/// One never heard is stopped when this goes, so nothing it began outlives
/// the run that began it.
pub struct Rules(Mutex<Hearing>);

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
            return Self(Mutex::new(Hearing::Unbegun));
        }
        // A group of its own, so stopping it stops the nix it runs too.
        let child = Command::new(shell)
            .arg(script)
            .current_dir(root)
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        let child = match child {
            Ok(child) => child,
            Err(error) => {
                let why = format!("it couldn't be started: {error}");
                unrun(&why);
                return Self(Mutex::new(Hearing::Heard(Ok(()))));
            }
        };
        let group = child.id();
        let (end, ended) = mpsc::channel();
        thread::spawn(move || {
            let _ = end.send(match child.wait_with_output() {
                Ok(output) => {
                    let said = format!(
                        "{}{}",
                        String::from_utf8_lossy(&output.stdout),
                        String::from_utf8_lossy(&output.stderr)
                    );
                    ruled(output.status.code(), &said)
                }
                Err(error) => Ruled::Unrun(format!("it couldn't be waited for: {error}")),
            });
        });
        let began = Instant::now();
        Self(Mutex::new(Hearing::Running {
            group,
            began,
            ended,
        }))
    }

    /// Waits for rules-here, the first time it's asked, for at most
    /// [`LONGEST`] from its start: a rule that failed is the run's failure,
    /// with what rules-here said of it, and rules it couldn't run are said
    /// and passed over, since their checks still build.
    pub fn heard(&self) -> Result<(), String> {
        self.heard_within(LONGEST)
    }

    /// [`Rules::heard`], waiting at most `longest` from rules-here's start.
    fn heard_within(&self, longest: Duration) -> Result<(), String> {
        let mut hearing = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let answer = match &*hearing {
            Hearing::Unbegun => return Ok(()),
            Hearing::Heard(answer) => return answer.clone(),
            Hearing::Running {
                group,
                began,
                ended,
            } => match ended.recv_timeout(longest.saturating_sub(began.elapsed())) {
                Ok(Ruled::Kept) => {
                    eprintln!("changed-checks: every rule rules-here runs passed");
                    Ok(())
                }
                Ok(Ruled::Broken(said)) => Err(format!(
                    "a repository rule failed, so nothing was built:\n{said}"
                )),
                Ok(Ruled::Unrun(why)) => {
                    unrun(&why);
                    Ok(())
                }
                Err(RecvTimeoutError::Timeout) => {
                    stop(*group);
                    unrun(&format!("it ran past {} ms", longest.as_millis()));
                    Ok(())
                }
                Err(RecvTimeoutError::Disconnected) => {
                    unrun("its thread ended unheard");
                    Ok(())
                }
            },
        };
        *hearing = Hearing::Heard(answer.clone());
        answer
    }
}

impl Drop for Rules {
    fn drop(&mut self) {
        let hearing = self.0.get_mut().unwrap_or_else(PoisonError::into_inner);
        if let Hearing::Running { group, ended, .. } = hearing
            && ended.try_recv().is_err()
        {
            stop(*group);
        }
    }
}

/// Says the rules weren't run, and why, since their checks build instead.
fn unrun(why: &str) {
    eprintln!("changed-checks: rules-here didn't run, so their checks build with the rest: {why}");
}

/// Stops rules-here's process group `group`, and what it began, by the
/// system's own `kill`, since nothing else here signals a process.
fn stop(group: u32) {
    let stopped = Command::new("kill")
        .args(["-s", "TERM", "--", &format!("-{group}")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    if !stopped.is_ok_and(|status| status.success()) {
        eprintln!("changed-checks: rules-here's process group {group} couldn't be stopped");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    /// A tree at `scratch` whose rules-here runs `body`.
    fn tree_whose_rules(scratch: &Scratch, body: &str) -> String {
        let folder = scratch.join("tools/rules-here");
        std::fs::create_dir_all(&folder).expect("rules-here's folder is made");
        std::fs::write(folder.join("rules-here.sh"), body).expect("rules-here is written");
        scratch.to_string_lossy().into_owned()
    }

    #[test]
    fn a_rule_that_fails_ends_the_run_in_its_own_words() {
        let scratch = Scratch::new("rules-broken");
        let root = tree_whose_rules(
            &scratch,
            "echo '✕ every-long-file-says-why failed'\nexit 1\n",
        );
        let rules = Rules::begun_with("/bin/sh", &root, true);
        let said = "a repository rule failed, so nothing was built:\n\
                    ✕ every-long-file-says-why failed";
        assert_eq!(rules.heard(), Err(said.to_owned()));
        assert_eq!(
            rules.heard(),
            Err(said.to_owned()),
            "a rule's failure asked of again wasn't told again"
        );
    }

    #[test]
    fn rules_kept_or_unrun_leave_the_run_to_build_and_are_told_apart() {
        let scratch = Scratch::new("rules-kept");
        let root = tree_whose_rules(&scratch, "echo '7 passed, 0 failed'\n");
        let kept = Rules::begun_with("/bin/sh", &root, true);
        assert_eq!(kept.heard(), Ok(()));
        assert!(
            matches!(&*kept.0.lock().expect("unpoisoned"), Hearing::Heard(Ok(()))),
            "rules that passed weren't kept as heard"
        );
        let root = tree_whose_rules(&scratch, "echo 'no nix here' >&2\nexit 69\n");
        assert_eq!(Rules::begun_with("/bin/sh", &root, true).heard(), Ok(()));
        // Its own shell failing exits 1 too, naming no rule.
        let root = tree_whose_rules(&scratch, "echo 'mktemp: No space left'\nexit 1\n");
        assert_eq!(Rules::begun_with("/bin/sh", &root, true).heard(), Ok(()));
    }

    #[test]
    fn a_run_that_builds_nothing_or_a_tree_without_rules_here_runs_none() {
        let scratch = Scratch::new("rules-none");
        let root = tree_whose_rules(&scratch, "echo '✕ x failed'\nexit 1\n");
        let unbuilt = Rules::begun_with("/bin/sh", &root, false);
        assert!(
            matches!(&*unbuilt.0.lock().expect("unpoisoned"), Hearing::Unbegun),
            "a run building nothing ran the rules"
        );
        assert_eq!(unbuilt.heard(), Ok(()));
        let bare = Scratch::new("rules-bare");
        std::fs::create_dir_all(&*bare).expect("a tree is made");
        let without = Rules::begun_with("/bin/sh", &bare.to_string_lossy(), true);
        assert!(
            matches!(&*without.0.lock().expect("unpoisoned"), Hearing::Unbegun),
            "a tree without rules-here ran something"
        );
    }

    /// Whether process `pid` is gone, waiting up to 10 s for it to go.
    fn gone(pid: &str) -> bool {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let there = Command::new("kill")
                .args(["-s", "0", pid])
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|status| status.success());
            if !there || Instant::now() >= deadline {
                return !there;
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// A tree whose rules-here starts a child that would outlive it, saying
    /// the child's pid in `said` before it waits on it.
    fn lingering(scratch: &Scratch) -> (String, std::path::PathBuf) {
        let said = scratch.join("child");
        let body = format!("sleep 600 &\necho $! > '{}'\nwait\n", said.display());
        (tree_whose_rules(scratch, &body), said)
    }

    /// The pid `said` names, once rules-here has written it.
    fn pid_in(said: &Path) -> String {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let pid = std::fs::read_to_string(said).unwrap_or_default();
            if pid.ends_with('\n') || Instant::now() >= deadline {
                return pid.trim().to_owned();
            }
            thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn rules_never_heard_are_stopped_with_what_they_began() {
        let scratch = Scratch::new("rules-dropped");
        let (root, said) = lingering(&scratch);
        let rules = Rules::begun_with("/bin/sh", &root, true);
        let pid = pid_in(&said);
        assert!(!pid.is_empty(), "rules-here never began its child");
        drop(rules);
        assert!(gone(&pid), "rules-here's child outlived a run never heard");
    }

    #[test]
    fn rules_past_their_time_are_stopped_and_passed_over() {
        let scratch = Scratch::new("rules-slow");
        let (root, said) = lingering(&scratch);
        let rules = Rules::begun_with("/bin/sh", &root, true);
        let pid = pid_in(&said);
        assert!(!pid.is_empty(), "rules-here never began its child");
        assert_eq!(rules.heard_within(Duration::from_millis(200)), Ok(()));
        assert!(gone(&pid), "rules-here past its time wasn't stopped");
    }

    #[test]
    fn each_way_rules_here_ends_is_told_apart() {
        assert_eq!(ruled(Some(0), "ok"), Ruled::Kept);
        assert_eq!(
            ruled(Some(1), "✕ x failed\n"),
            Ruled::Broken("✕ x failed".to_owned())
        );
        assert_eq!(
            ruled(Some(1), "line 40: rc: unbound variable\n"),
            Ruled::Unrun("it exited 1: line 40: rc: unbound variable".to_owned())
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
