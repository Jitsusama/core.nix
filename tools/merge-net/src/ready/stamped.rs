//! The yes, written where GitHub shows it.
//!
//! A yes was kept on the asking machine alone (`answers.jsonl`), so
//! nothing GitHub holds told a head `ready` said yes to from one
//! merged with no ask: the pair that reddened main on 7 December
//! landed by a merge no `ready` was asked for (`stands.rs`). So the
//! yes is also written on the head as a commit status, named
//! [`CONTEXT`], with the main it was weighed against. A rule on main
//! can then ask for that status before GitHub merges a head.
//!
//! Nothing asks for it yet, so a write GitHub refuses takes no yes
//! away: it is said, with why, and the head merges as before. A fenced
//! asker's `gh` may be refused the call, and a head pushed nowhere has
//! no commit there to write on.
//!
//! The status says a yes was said, and not that it still holds: a
//! main that moved after it, or a later ask that refused the same
//! head, leaves it written. The merge asks `ready` again first.

use crate::pulls;
use crate::state::short;

/// The name the status is written under.
pub const CONTEXT: &str = "merge-net/ready";

/// What `gh` is asked, to write the yes on the commit `full` of the
/// repository `slug`: `weighed` is the main it was weighed against,
/// where the ask read one.
fn stamp(slug: &str, full: &str, weighed: Option<&str>) -> Vec<String> {
    let over = weighed.map_or_else(String::new, |main| format!(" over main {}", short(main)));
    [
        "api",
        "--method",
        "POST",
        &format!("repos/{slug}/statuses/{full}"),
        "-f",
        "state=success",
        "-f",
        &format!("context={CONTEXT}"),
        "-f",
        &format!("description=ready said yes to {}{over}", short(full)),
    ]
    .map(str::to_owned)
    .to_vec()
}

/// What is said of the yes on `head` once GitHub was asked to hold
/// it, as `wrote` says that went.
fn said(head: &str, wrote: Result<(), String>) -> String {
    let head = short(head);
    match wrote {
        Ok(()) => format!("the yes is written on {head} as the commit status {CONTEXT}"),
        Err(why) => format!(
            "the yes couldn't be written on {head} as the commit status {CONTEXT}: {why}; \
             nothing on main asks for that status yet, so it merges all the same"
        ),
    }
}

/// Write the yes on `head` at GitHub, weighed against the main
/// `weighed` where the ask read one, and say how that went.
pub fn written(head: &str, weighed: Option<&str>) -> String {
    let wrote = pulls::origin().and_then(|slug| {
        // GitHub writes a status on a commit's whole name alone.
        let full = crate::git(&["rev-parse", "--verify", &format!("{head}^{{commit}}")])?;
        let asked = stamp(&slug, &full, weighed);
        let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
        pulls::gh(&asked).map(drop)
    });
    said(head, wrote)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
    const MAIN: &str = "fedcba9876543210fedcba9876543210fedcba98";

    #[test]
    fn a_yes_is_written_on_the_whole_commit_under_one_name_with_its_main() {
        assert_eq!(
            stamp("owner/name", HEAD, Some(MAIN)),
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
                "description=ready said yes to 0123456789ab over main fedcba987654",
            ],
            "the yes wasn't asked to be written on the commit's whole name, as a pass, \
             under the one name a rule can ask for, or it didn't say its main"
        );
        assert_eq!(
            stamp("owner/name", HEAD, None).last().map(String::as_str),
            Some("description=ready said yes to 0123456789ab"),
            "a yes said with no main read named one all the same, or lost its head"
        );
    }

    #[test]
    fn a_yes_github_wouldnt_hold_is_said_with_why_and_merges_all_the_same() {
        assert_eq!(
            said(HEAD, Ok(())),
            "the yes is written on 0123456789ab as the commit status merge-net/ready",
            "a yes GitHub holds wasn't said as written, by its head and the status's name"
        );
        let refused = said(HEAD, Err("gh api: HTTP 403".to_owned()));
        assert!(
            refused.starts_with("the yes couldn't be written on 0123456789ab")
                && refused.contains(": gh api: HTTP 403; ")
                && refused.ends_with("so it merges all the same"),
            "a refused write didn't say its head, why, and that the head still merges: \
             {refused}"
        );
    }
}
