//! The net's own yes, written on a head it made before it merges it.
//!
//! Since 12 December 2026 a rule on main lets GitHub merge a head only
//! where it bears the commit status `ready` writes with its yes
//! (`ready/stamped.rs`). The net asks no `ready` of what it lands: it
//! cuts the change itself, a test listed as quarantined and nothing
//! more, and runs that change's checks before it merges. So its heads
//! bore no status, and from that day GitHub refused each one. By
//! 18 December three quarantines had stood open and unmerged, their
//! tests listed nowhere.
//!
//! So the net writes that status itself, as a pass, before it asks for
//! the merge, and its words say whose yes it is: the net's own, for the
//! branch it pushed, made on the main it names. It is written on one
//! commit alone, the one a [`Made`] names, which `land` (`world.rs`)
//! made and pushed in the same land, and the merge is then asked for
//! that commit by name. No commit handed to the net is written on:
//! a `Made` is kept beside `land`, which alone can make one.
//!
//! What this lets by the rule is a head no `ready` weighed. What stands
//! behind the net's yes is what `land` did: the change's checks passed
//! on the commit it cut, or failed only as main's did before it, and
//! main's newest head was then merged in with no check run again. Its
//! words name main otherwise than `ready`'s do, so a `ready` asked of
//! such a head reads no main from them and weighs the head whole
//! (`ready/pull/still.rs`).
//!
//! A write that fails stops no merge. Where no rule asks for the status
//! the merge goes as it did; where one does, GitHub's refusal is said
//! with why the yes wasn't written beside it.

use crate::ready::stamped::CONTEXT;
use crate::state::short;
use crate::world::Made;

/// The most letters GitHub keeps of a status's description.
const DESCRIBED: usize = 140;

/// How the words of the net's own yes open, as no yes of `ready`'s does.
const WHOSE: &str = "the net's own: ";

/// Whether the newest status under [`CONTEXT`] in `listed`, GitHub's
/// list of a commit's statuses, newest first, is a yes in the net's
/// own words, so a `ready` asked of that head says whose yes it found
/// (`ready/stamped.rs`). A list that doesn't read holds none.
pub fn own(listed: &str) -> bool {
    let Ok(statuses) = serde_json::from_str::<serde_json::Value>(listed) else {
        return false;
    };
    let named = |status: &&serde_json::Value| status["context"] == CONTEXT;
    statuses
        .as_array()
        .and_then(|all| all.iter().find(named))
        .is_some_and(|newest| {
            let words = newest["description"].as_str().unwrap_or_default();
            newest["state"] == "success" && words.starts_with(WHOSE)
        })
}

/// What `gh` is asked, to write the net's own yes on the commit `made`
/// names, in the repository `slug`: a pass under the name `ready`
/// writes, saying it is the net's, for which branch and on which main.
/// A branch's name too long for GitHub's description loses its end.
fn asked(slug: &str, made: &Made) -> Vec<String> {
    let whose = WHOSE;
    let main = format!(", made on main {}", short(made.main()));
    let room = DESCRIBED.saturating_sub(whose.chars().count() + main.chars().count());
    let branch: String = made.branch().chars().take(room).collect();
    [
        "api",
        "--method",
        "POST",
        &format!("repos/{slug}/statuses/{}", made.sha()),
        "-f",
        "state=success",
        "-f",
        &format!("context={CONTEXT}"),
        "-f",
        &format!("description={whose}{branch}{main}"),
    ]
    .map(str::to_owned)
    .to_vec()
}

/// Whether GitHub refused a merge only because it hadn't yet seen the
/// pushed commit as the PR's head.
fn head_not_seen(why: &str) -> bool {
    why.contains("Head branch was modified")
}

/// Merge the pull request `pr` of the repository `slug` at the commit
/// `made` names, the net's own yes written on that commit first, GitHub
/// asked by `gh`. A merge GitHub refuses for not having seen the push
/// yet is asked again after `pause`, three times at most. What a
/// refusal gives is GitHub's words, and after them why the yes wasn't
/// written, where it wasn't.
pub fn merged(
    slug: &str,
    pr: u64,
    made: &Made,
    gh: &dyn Fn(&[&str]) -> Result<String, String>,
    pause: &dyn Fn(),
) -> Result<(), String> {
    let yes = asked(slug, made);
    let yes: Vec<&str> = yes.iter().map(String::as_str).collect();
    let unwritten = gh(&yes).err();
    let pr = pr.to_string();
    let merge = || {
        gh(&[
            "pr",
            "merge",
            &pr,
            "--repo",
            slug,
            "--merge",
            "--match-head-commit",
            made.sha(),
        ])
    };
    let mut merging = merge();
    for _ in 0..3 {
        match &merging {
            Err(why) if head_not_seen(why) => {
                pause();
                merging = merge();
            }
            _ => break,
        }
    }
    merging.map(drop).map_err(|why| match unwritten {
        None => why,
        Some(unwritten) => format!(
            "{why}; and the net's own yes wasn't written on {} as the commit status \
             {CONTEXT}, which a rule on main may ask for: {unwritten}",
            short(made.sha())
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
    const MAIN: &str = "fedcba9876543210fedcba9876543210fedcba98";
    const LAG: &str = "gh failed: GraphQL: Head branch was modified. Review and try the merge \
                       again. (mergePullRequest)";
    const RULE: &str = "gh failed: GraphQL: Repository rule violations found\n\nRequired \
                        status check \"merge-net/ready\" is expected. (mergePullRequest)";

    fn made(branch: &str) -> Made {
        Made::in_a_case(branch, SHA, MAIN)
    }

    /// What `merged` came to and each thing GitHub was asked on the way,
    /// where the write of the yes is answered by `yes` and each merge in
    /// turn by the next of `merges`, the last of them over again.
    fn asked_to_merge(
        yes: Result<(), &str>,
        merges: &[Result<(), &str>],
    ) -> (Result<(), String>, Vec<Vec<String>>, usize) {
        let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
        let paused = Cell::new(0);
        let gh = |asked: &[&str]| {
            let mut calls = calls.borrow_mut();
            calls.push(asked.iter().map(|word| (*word).to_owned()).collect());
            let answer = if asked.first() == Some(&"api") {
                yes
            } else {
                let nth = calls.iter().filter(|call| call[0] == "pr").count();
                merges[(nth - 1).min(merges.len() - 1)]
            };
            answer.map(|()| String::new()).map_err(str::to_owned)
        };
        let came = merged(
            "owner/name",
            41,
            &made("merge-net/quarantine-vm-a"),
            &gh,
            &|| paused.set(paused.get() + 1),
        );
        (came, calls.into_inner(), paused.get())
    }

    fn merge_asked() -> Vec<String> {
        [
            "pr",
            "merge",
            "41",
            "--repo",
            "owner/name",
            "--merge",
            "--match-head-commit",
            SHA,
        ]
        .map(str::to_owned)
        .to_vec()
    }

    #[test]
    fn the_nets_yes_is_a_pass_under_readys_name_that_says_whose_it_is_and_its_main() {
        assert_eq!(
            asked("owner/name", &made("merge-net/quarantine-vm-a")),
            [
                "api",
                "--method",
                "POST",
                "repos/owner/name/statuses/0123456789abcdef0123456789abcdef01234567",
                "-f",
                "state=success",
                "-f",
                "context=merge-net/ready",
                "-f",
                "description=the net's own: merge-net/quarantine-vm-a, made on main fedcba987654",
            ],
            "the net's yes wasn't asked to be written on the commit's whole name, as a \
             pass, under the name the rule asks for, or it didn't say whose yes it is, \
             for which branch and on which main"
        );
        let long = format!("merge-net/quarantine-{}", "a".repeat(200));
        let asked = asked("owner/name", &made(&long));
        let described = asked
            .last()
            .map_or("", |last| last.trim_start_matches("description="));
        assert!(
            described.chars().count() == DESCRIBED
                && described.starts_with("the net's own: merge-net/quarantine-aaa")
                && described.ends_with("a, made on main fedcba987654"),
            "a long branch's yes ran past what GitHub keeps of a description, or lost \
             whose it is or its main to fit: {described}"
        );
        // `ready` reads the main after these words as the one its own yes
        // was said at (`ready/stamped.rs`, `mained`), and lets such a yes
        // stand unweighed where main moved nothing of the head's since.
        assert!(
            !described.contains(", with main at "),
            "the net's yes named its main in the words ready reads its own yes's main \
             from, so a ready asked of the head could let it stand unweighed"
        );
    }

    #[test]
    fn the_yes_is_written_before_the_merge_and_on_the_commit_the_merge_names_alone() {
        let (came, calls, paused) = asked_to_merge(Ok(()), &[Ok(())]);
        assert_eq!(came, Ok(()), "a merge GitHub took wasn't said as merged");
        assert_eq!(
            calls,
            [
                asked("owner/name", &made("merge-net/quarantine-vm-a")),
                merge_asked(),
            ],
            "the net's yes wasn't written once, before the merge was asked for, on the \
             one commit the merge names"
        );
        assert_eq!(paused, 0, "a merge GitHub took at once was waited on");
    }

    #[test]
    fn a_merge_github_refused_before_seeing_the_push_is_asked_again_and_the_yes_is_not() {
        let (came, calls, paused) = asked_to_merge(Ok(()), &[Err(LAG), Err(LAG), Ok(())]);
        assert_eq!(
            came,
            Ok(()),
            "a merge GitHub took once it saw the push didn't merge"
        );
        let merges = calls.iter().filter(|call| **call == merge_asked()).count();
        assert_eq!(
            (calls.len(), merges, paused),
            (4, 3, 2),
            "GitHub's lag after a push wasn't met by the same merge asked again after a \
             pause each time, or the yes was written again: {calls:?}"
        );
        let (came, calls, paused) = asked_to_merge(Ok(()), &[Err(LAG)]);
        assert_eq!(
            (came, calls.len(), paused),
            (Err(LAG.to_owned()), 5, 3),
            "a merge GitHub went on refusing for the push wasn't given up after three \
             more asks, with GitHub's words"
        );
        let moved = "gh failed: GraphQL: Base branch was modified. (mergePullRequest)";
        let (came, calls, _) = asked_to_merge(Ok(()), &[Err(moved)]);
        assert_eq!(
            (came, calls.len()),
            (Err(moved.to_owned()), 2),
            "a moved main, which the net lands onto afresh, was asked again"
        );
    }

    #[test]
    fn a_merge_refused_all_the_same_says_githubs_words_and_an_unwritten_yes_after_them() {
        let (came, calls, _) = asked_to_merge(Ok(()), &[Err(RULE)]);
        assert_eq!(
            (came, calls.len()),
            (Err(RULE.to_owned()), 2),
            "a merge GitHub refused with the yes written didn't give GitHub's words \
             alone, or was asked again"
        );
        let (came, _, _) = asked_to_merge(Err("gh api: HTTP 403"), &[Err(RULE)]);
        assert_eq!(
            came,
            Err(format!(
                "{RULE}; and the net's own yes wasn't written on 0123456789ab as the \
                 commit status merge-net/ready, which a rule on main may ask for: gh api: \
                 HTTP 403"
            )),
            "a refused merge whose yes wasn't written didn't say GitHub's words and \
             then why the yes wasn't written"
        );
        let (came, calls, _) = asked_to_merge(Err("gh api: HTTP 403"), &[Ok(())]);
        assert_eq!(
            (came, calls.len()),
            (Ok(()), 2),
            "a yes GitHub wouldn't hold stopped a merge it took all the same"
        );
    }
}
