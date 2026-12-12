//! The yes, written where GitHub shows it.
//!
//! A yes was kept on the asking machine alone (`answers.jsonl`), so
//! nothing GitHub holds told a head `ready` said yes to from one
//! merged with no ask: the pair that reddened main on 7 December
//! landed by a merge no `ready` was asked for (`stands.rs`). So the
//! yes is also written on the head as a commit status, named
//! [`CONTEXT`], with the main read when it was said. A rule on main
//! can then ask for that status before GitHub merges a head.
//!
//! A write that fails takes no yes away: it is said, with why, and
//! the head merges as before wherever no rule asks for the status.
//! Two askers write none: one whose origin isn't the repository
//! merge-net watches, and one who watches a repository that isn't at
//! GitHub, are never sent. One inside the harness's fence writes
//! through its GitHub door, which carries this one status and no
//! other (`modules/pi/github-door/src/judge.rs`), so the words
//! sent here are the ones that door must let by.
//!
//! What the status doesn't say:
//!
//! - That the yes still holds. A main that moved after it, or a
//!   later ask that refused the same head, leaves it written, so a
//!   rule is met by a head `ready` has since refused. The merge asks
//!   `ready` again first.
//! - That `ready` wrote it. GitHub takes it from any login that may
//!   push, so whoever can ask `ready` can write it with no ask.
//! - What was weighed. A yes that built nothing at the merge, as a
//!   Mac's does, is written in the same words.

use crate::pulls;
use crate::state::short;

/// The name the status is written under.
pub const CONTEXT: &str = "merge-net/ready";

/// How long GitHub is given to take the write, in seconds: the yes is
/// said and kept by then, and its asker's merge waits on the ask's
/// end, which `stands.rs` keeps short.
const WITHIN: u32 = 20;

/// What `gh` is asked, to write the yes on the commit `full` of the
/// repository `slug`: `read` is where main stood when it was said,
/// where the ask read one.
fn stamp(slug: &str, full: &str, read: Option<&str>) -> Vec<String> {
    let main = read.map_or_else(String::new, |main| {
        format!(", with main at {}", short(main))
    });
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
        &format!("description=ready said yes to {}{main}", short(full)),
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
             the yes stands without it, and a rule on main that asks for that status \
             would hold the merge"
        ),
    }
}

/// Why no status is written from a checkout whose origin is `slug`
/// by a merge-net that watches `watched`, or nothing where one is: a
/// status is GitHub's, and the yes is of the watched repository.
fn elsewhere(slug: &str, watched: &str) -> Option<String> {
    if !watched.contains("github.com") {
        return Some(format!(
            "the repository merge-net watches ({watched}) isn't at GitHub, which alone \
             holds a commit status"
        ));
    }
    (!slug.eq_ignore_ascii_case(&pulls::slug_of(watched)))
        .then(|| format!("origin here is {slug}, not the repository merge-net watches ({watched})"))
}

/// [`written`], from a checkout whose origin is `origin` by a
/// merge-net that watches `watched`, GitHub asked by `gh`.
fn written_by(
    origin: Result<String, String>,
    watched: &str,
    (head, read): (&str, Option<&str>),
    gh: &dyn Fn(&[&str]) -> Result<String, String>,
) -> String {
    let wrote = origin.and_then(|slug| {
        if let Some(why) = elsewhere(&slug, watched) {
            return Err(why);
        }
        let asked = stamp(&slug, head, read);
        let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
        gh(&asked).map(drop)
    });
    said(head, wrote)
}

/// Write the yes on the commit `head`, by its whole name, at GitHub,
/// with the main `read` when it was said where the ask read one, and
/// say how that went.
pub fn written(head: &str, read: Option<&str>) -> String {
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    written_by(pulls::origin(), &watched, (head, read), &|asked| {
        pulls::gh_within(WITHIN, asked)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
    const MAIN: &str = "fedcba9876543210fedcba9876543210fedcba98";
    const WATCHED: &str = "https://github.com/owner/name";

    /// The harness's GitHub door carries a status of these three
    /// fields and refuses any other, a fourth among them
    /// (`modules/pi/github-door/src/judge/tests.rs` holds the same
    /// words): a field added here is let by there in the same change.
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
                "description=ready said yes to 0123456789ab, with main at fedcba987654",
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
    fn a_yes_github_wouldnt_hold_is_said_with_why_and_stands() {
        assert_eq!(
            said(HEAD, Ok(())),
            "the yes is written on 0123456789ab as the commit status merge-net/ready",
            "a yes GitHub holds wasn't said as written, by its head and the status's name"
        );
        let refused = said(HEAD, Err("gh api: HTTP 403".to_owned()));
        assert!(
            refused.starts_with("the yes couldn't be written on 0123456789ab")
                && refused.contains(": gh api: HTTP 403; the yes stands without it")
                && refused.ends_with("would hold the merge"),
            "a refused write didn't say its head, why, that the yes stands and what a \
             rule would make of it: {refused}"
        );
    }

    /// What `written_by` says of [`HEAD`] with [`MAIN`] read, from a
    /// checkout whose origin is `origin` by a merge-net watching
    /// `watched`, and each call `gh` was asked, which answers `gh`.
    fn asked_of(
        origin: Result<&str, &str>,
        watched: &str,
        gh: Result<&str, &str>,
    ) -> (String, Vec<Vec<String>>) {
        let asked = RefCell::new(Vec::new());
        let said = written_by(
            origin.map(str::to_owned).map_err(str::to_owned),
            watched,
            (HEAD, Some(MAIN)),
            &|call| {
                asked
                    .borrow_mut()
                    .push(call.iter().map(|&word| word.to_owned()).collect());
                gh.map(str::to_owned).map_err(str::to_owned)
            },
        );
        (said, asked.into_inner())
    }

    #[test]
    fn the_write_is_asked_once_of_the_watched_repository_for_the_head_and_its_main() {
        let (said, asked) = asked_of(Ok("Owner/Name"), WATCHED, Ok(""));
        assert_eq!(
            asked,
            [stamp("Owner/Name", HEAD, Some(MAIN))],
            "a yes from the watched repository's checkout didn't ask GitHub once, for \
             the head it was said of and the main read"
        );
        assert!(
            said.starts_with("the yes is written on 0123456789ab"),
            "a write GitHub took wasn't said as written: {said}"
        );
        let (said, asked) = asked_of(Ok("owner/name"), WATCHED, Err("gh api: HTTP 403"));
        assert!(
            asked.len() == 1 && said.contains(": gh api: HTTP 403; the yes stands"),
            "a write GitHub refused wasn't asked once, or was said without why: {said}"
        );
    }

    #[test]
    fn no_write_is_asked_from_another_repository_or_of_one_not_at_github() {
        for (origin, watched, why) in [
            (Ok("fork/name"), WATCHED, "origin here is fork/name, not"),
            (Ok("folder/origin"), "/tmp/folder/origin", "isn't at GitHub"),
            (Err("no origin"), WATCHED, ": no origin; "),
        ] {
            let (said, asked) = asked_of(origin, watched, Ok(""));
            assert!(
                asked.is_empty() && said.contains("couldn't be written") && said.contains(why),
                "a yes of origin {origin:?} with {watched} watched asked GitHub \
                 ({asked:?}) or didn't say why none was written: {said}"
            );
        }
    }
}
