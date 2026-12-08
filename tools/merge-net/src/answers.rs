//! What `ready` answered, kept a line each in `answers.jsonl` under the
//! net's state folder, so a day's runs again can be counted by the files
//! that caused them. Only the session asking saw an answer before: on 12
//! November they were counted from every session's log, 44 holds and 35
//! runs again by 07:00, 8 of the holds on flake.nix.
//!
//! A line is `{at, head, verdict, files}`: when, in seconds since the
//! epoch; the head asked about; `ok` or `regate`; and the files the
//! answer turned on. For a run again, those main moved under the change;
//! for `ok`, the change's own. Lines kept before 7 December may say
//! `hold`, with the files an earlier gate shared: `ready` held a head
//! for another's gate until then. A run again says `why` besides, what main moved: `lists`, only
//! lists each change adds to, whose own checks run again; or `files`,
//! files its checks read, so changed-checks runs again over it. Lines
//! kept before 18 November have no `why`. An answer that turns on no
//! file, a head off main or one never run, isn't kept, so a change
//! edited after its pass is never counted here. A run again is kept only
//! by the ask that sends a head on main to run: the one that starts its
//! run, or leaves it to its author. A start that got no answer keeps
//! one too, since it may be taken yet. An ask that finds that run going
//! or failed, or that hears nothing of whether one goes, keeps none
//! (`rerun::Offered`), where until 7 December every ask kept one. A head
//! behind main keeps none, since the head that takes main in keeps the
//! one line its change counts: where `ready` takes main in itself, the
//! ask that did keeps it for the head it made (`ready/brought.rs`).
//! Until 7 December a head that boarded the
//! merge train kept one too.
//!
//! A run again over a pass main's moves left stale says `unweighed`
//! too: the name of the cause those moves weren't weighed at the
//! merge for in its place (`Cause` in `ready/carried.rs`), as
//! `builds-none` or `vm-test`. Two of those causes are the machine's
//! and aren't said to the writer, so until 8 December nothing kept
//! them and none could be counted. It is a name and not what the
//! writer is told, which names files and holds git's and nix's own
//! words. Lines kept before then have none, and nor has a head whose
//! ask sent no run: one behind main whose tree was left as it was.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// Which way `ready` answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// It may merge.
    Ok,
    /// It runs changed-checks again, or a list's own check, as `Rerun`
    /// says.
    Regate(Rerun),
}

/// Why a change that passed earlier runs again: main moved files it
/// shares since. On 17 November most of these turned on the checks'
/// descriptions alone, then one table, a minute's check, where a file
/// changed-checks reads costs a whole run; a day's count of them can't
/// tell the two apart without it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rerun {
    /// Main moved only lists each change adds to, so their own checks run.
    Lists,
    /// Main moved a file its checks read, so changed-checks runs again
    /// over it.
    Files,
}

impl Verdict {
    fn said(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Regate(_) => "regate",
        }
    }
}

impl Rerun {
    fn said(self) -> &'static str {
        match self {
            Self::Lists => "lists",
            Self::Files => "files",
        }
    }
}

/// The line kept for an answer of `verdict` on `head` at `at`, with
/// `unweighed` where one is given: the name of the cause what main
/// moved wasn't weighed at the merge for, which only a run again
/// over files is kept with (`keep_unweighed`).
pub fn line(
    at: u64,
    head: &str,
    verdict: Verdict,
    files: &[String],
    unweighed: Option<&str>,
) -> String {
    let mut said = serde_json::json!({
        "at": at,
        "head": head,
        "verdict": verdict.said(),
        "files": files,
    });
    if let Verdict::Regate(rerun) = verdict {
        said["why"] = rerun.said().into();
    }
    if let Some(unweighed) = unweighed {
        said["unweighed"] = unweighed.into();
    }
    format!("{said}\n")
}

/// Keep an answer of `verdict` on `head`, saying so when it can't be,
/// since the answer stands either way: the session asking was told it.
pub fn keep(head: &str, verdict: Verdict, files: &[String]) {
    keep_line(head, verdict, files, None);
}

/// Keep a run again of `head` over a pass main's moves in `files` left
/// stale, with the name of the cause those moves weren't weighed at
/// the merge for.
pub fn keep_unweighed(head: &str, files: &[String], unweighed: &'static str) {
    keep_line(head, Verdict::Regate(Rerun::Files), files, Some(unweighed));
}

/// [`keep`], with what a run again says of the merge's weighing.
fn keep_line(head: &str, verdict: Verdict, files: &[String], unweighed: Option<&'static str>) {
    let root = crate::state::State::from_env().root;
    let kept = line(crate::state::now(), head, verdict, files, unweighed);
    if let Err(error) = keep_in(&root, &kept) {
        eprintln!(
            "merge-net: this answer wasn't kept in {}: {error}",
            root.display()
        );
    }
}

/// Append `line` to `answers.jsonl` in `root`, in one write, so answers
/// given at once in two trees never run into each other.
fn keep_in(root: &Path, line: &str) -> io::Result<()> {
    fs::create_dir_all(root)?;
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("answers.jsonl"))?
        .write_all(line.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_answer_is_kept_a_line_after_the_last() {
        let root = std::env::temp_dir().join(format!("merge-net-answers-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let passed = line(5, "abc", Verdict::Ok, &["flake.nix".to_owned()], None);
        let ran = line(6, "def", Verdict::Regate(Rerun::Files), &[], None);
        keep_in(&root, &passed).unwrap();
        keep_in(&root, &ran).unwrap();
        let kept = fs::read_to_string(root.join("answers.jsonl")).unwrap_or_default();
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            kept,
            passed.clone() + &ran,
            "the answers weren't kept in turn"
        );
        assert_eq!(
            passed, "{\"at\":5,\"files\":[\"flake.nix\"],\"head\":\"abc\",\"verdict\":\"ok\"}\n",
            "an answer was kept in another shape"
        );
    }

    #[test]
    fn a_run_again_says_whether_main_moved_only_lists_or_files_its_checks_read() {
        let said = |rerun| {
            let kept = line(
                7,
                "abc",
                Verdict::Regate(rerun),
                &["a.nix".to_owned()],
                None,
            );
            serde_json::from_str::<serde_json::Value>(&kept).unwrap_or_default()
        };
        assert_eq!(
            said(Rerun::Lists)["why"],
            "lists",
            "a run again as main moved only lists didn't say so"
        );
        assert_eq!(
            said(Rerun::Files)["why"],
            "files",
            "a run again as main moved files its checks read didn't say so"
        );
        assert_eq!(
            said(Rerun::Files)["verdict"],
            "regate",
            "a run again wasn't kept as the verdict cadence counts"
        );
    }

    #[test]
    fn a_run_again_keeps_the_name_of_why_the_merge_wasnt_weighed_where_one_is_given() {
        let said = |unweighed| {
            let ran = Verdict::Regate(Rerun::Files);
            let kept = line(8, "abc", ran, &["a.rs".to_owned()], unweighed);
            serde_json::from_str::<serde_json::Value>(&kept).unwrap_or_default()
        };
        let ran = said(Some("builds-none"));
        assert_eq!(
            ran["unweighed"], "builds-none",
            "a run again over a stale pass didn't keep why the merge wasn't weighed"
        );
        assert_eq!(
            (ran["verdict"].as_str(), ran["why"].as_str()),
            (Some("regate"), Some("files")),
            "the line's verdict or its why changed with the cause kept beside them"
        );
        assert!(
            said(None).get("unweighed").is_none(),
            "a run again given no cause said one"
        );
    }
}
