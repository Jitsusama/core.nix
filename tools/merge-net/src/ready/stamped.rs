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
//! A later ask that refuses the same head writes a no over the yes
//! GitHub holds ([`refused`]), so a rule isn't met by a head `ready`
//! has since refused. It reads first and writes only over a yes, so
//! a head never said yes to gains no mark for being refused.
//!
//! What the status doesn't say:
//!
//! - That the yes still holds. A main that moved after it leaves it
//!   written, as does a refusal whose no couldn't be written or that
//!   was said where no status is sent from. The merge asks `ready`
//!   again first.
//! - That a no was a judgement of the head. An ask on a machine that
//!   holds no pass of the head refuses it for that, and writes over a
//!   yes a machine that held one said. Asking again where the pass is
//!   kept writes the yes back.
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

/// What `gh` is asked, to write `answer`, a yes or a no, on the
/// commit `full` of the repository `slug`: `read` is where main
/// stood when it was said, where the ask read one.
fn mark(slug: &str, full: &str, answer: bool, read: Option<&str>) -> Vec<String> {
    let main = read.map_or_else(String::new, |main| {
        format!(", with main at {}", short(main))
    });
    let (state, said) = if answer {
        ("success", "ready said yes to")
    } else {
        ("failure", "ready has since said no to")
    };
    [
        "api",
        "--method",
        "POST",
        &format!("repos/{slug}/statuses/{full}"),
        "-f",
        &format!("state={state}"),
        "-f",
        &format!("context={CONTEXT}"),
        "-f",
        &format!("description={said} {}{main}", short(full)),
    ]
    .map(str::to_owned)
    .to_vec()
}

/// [`mark`], of a yes.
fn stamp(slug: &str, full: &str, read: Option<&str>) -> Vec<String> {
    mark(slug, full, true, read)
}

/// What `gh` is asked, to read what GitHub holds under [`CONTEXT`] on
/// the commit `full` of the repository `slug`: the state of the
/// newest such status, GitHub listing the newest first, or nothing
/// where the first page of the commit's statuses holds none.
fn standing(slug: &str, full: &str) -> Vec<String> {
    [
        "api",
        &format!("repos/{slug}/commits/{full}/statuses"),
        "--jq",
        &format!("[.[] | select(.context == \"{CONTEXT}\")][0].state // \"\""),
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

/// [`refused`], from a checkout whose origin is `origin` by a
/// merge-net that watches `watched`, GitHub asked by `gh`.
fn refused_by(
    origin: Result<String, String>,
    watched: &str,
    (head, read): (&str, Option<&str>),
    gh: &dyn Fn(&[&str]) -> Result<String, String>,
) -> Option<String> {
    let slug = origin.ok()?;
    if elsewhere(&slug, watched).is_some() {
        return None;
    }
    let ask = |asked: Vec<String>| {
        let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
        gh(&asked)
    };
    let short = short(head);
    match ask(standing(&slug, head)) {
        Ok(state) if state == "success" => Some(match ask(mark(&slug, head, false, read)) {
            Ok(_) => format!(
                "the yes written on {short} as the commit status {CONTEXT} is written \
                 over as a no, since this ask refused the head"
            ),
            Err(why) => format!(
                "the yes written on {short} as the commit status {CONTEXT} still stands \
                 there, though this ask refused the head, since the no couldn't be \
                 written: {why}; a rule on main that asks for that status would let the \
                 merge by"
            ),
        }),
        Ok(_) => None,
        Err(why) => Some(format!(
            "whether a yes stands written on {short} as the commit status {CONTEXT} \
             couldn't be read: {why}; one that does still stands there, though this ask \
             refused the head"
        )),
    }
}

/// Write a no over the yes GitHub holds on the commit `head`, by its
/// whole name, which an ask that read the main `read` has now
/// refused, and say how that went: nothing where GitHub holds no yes
/// there, so a head never said yes to is left unmarked, and nothing
/// from a checkout no status is sent from, which wrote no yes.
pub fn refused(head: &str, read: Option<&str>) -> Option<String> {
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    refused_by(pulls::origin(), &watched, (head, read), &|asked| {
        pulls::gh_within(WITHIN, asked)
    })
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

    /// What `refused_by` says of [`HEAD`] with [`MAIN`] read, from a
    /// checkout whose origin is `origin` by a merge-net watching
    /// [`WATCHED`], and each call `gh` was asked, which answers each
    /// of `answers` in turn.
    fn refused_of(
        origin: Result<&str, &str>,
        watched: &str,
        answers: &[Result<&str, &str>],
    ) -> (Option<String>, Vec<Vec<String>>) {
        let asked = RefCell::new(Vec::new());
        let said = refused_by(
            origin.map(str::to_owned).map_err(str::to_owned),
            watched,
            (HEAD, Some(MAIN)),
            &|call| {
                let at = asked.borrow().len();
                asked
                    .borrow_mut()
                    .push(call.iter().map(|&word| word.to_owned()).collect());
                answers[at].map(str::to_owned).map_err(str::to_owned)
            },
        );
        (said, asked.into_inner())
    }

    #[test]
    fn a_no_is_written_over_a_yes_github_holds_and_over_nothing_else() {
        let (said, asked) = refused_of(Ok("owner/name"), WATCHED, &[Ok("success"), Ok("")]);
        assert_eq!(
            asked,
            [
                standing("owner/name", HEAD),
                mark("owner/name", HEAD, false, Some(MAIN))
            ],
            "a refused head GitHub holds a yes on wasn't read once and then written \
             over once, as a no with the main read"
        );
        assert_eq!(
            mark("owner/name", HEAD, false, Some(MAIN))[5..],
            [
                "state=failure",
                "-f",
                "context=merge-net/ready",
                "-f",
                "description=ready has since said no to 0123456789ab, with main at fedcba987654",
            ],
            "a no wasn't asked to be written as a failure under the name the yes has, \
             saying its head and main"
        );
        assert!(
            said.as_deref()
                .is_some_and(|said| said.starts_with("the yes written on 0123456789ab")
                    && said.contains("is written over as a no")),
            "a yes written over wasn't said so, by its head: {said:?}"
        );
        for held in ["failure", "pending", ""] {
            let (said, asked) = refused_of(Ok("owner/name"), WATCHED, &[Ok(held)]);
            assert_eq!(
                (said, asked),
                (None, vec![standing("owner/name", HEAD)]),
                "a refused head GitHub holds {held:?} on was written on or spoken of, \
                 or wasn't read once"
            );
        }
    }

    #[test]
    fn a_no_that_cant_be_read_or_written_says_the_yes_may_stand_and_none_is_asked_elsewhere() {
        let (said, asked) = refused_of(Ok("owner/name"), WATCHED, &[Err("gh api: HTTP 502")]);
        assert!(
            asked.len() == 1
                && said.as_deref().is_some_and(|said| said
                    .contains("couldn't be read: gh api: HTTP 502; one that does still stands")),
            "a status that couldn't be read was written on, or wasn't said with why and \
             that a yes there still stands: {said:?}"
        );
        let (said, asked) = refused_of(
            Ok("owner/name"),
            WATCHED,
            &[Ok("success"), Err("gh api: HTTP 403")],
        );
        assert!(
            asked.len() == 2
                && said
                    .as_deref()
                    .is_some_and(|said| said.contains("still stands there")
                        && said.contains("couldn't be written: gh api: HTTP 403; a rule on main")
                        && said.ends_with("would let the merge by")),
            "a no GitHub refused wasn't said with why, that the yes still stands and \
             what a rule would make of it: {said:?}"
        );
        for (origin, watched) in [
            (Ok("fork/name"), WATCHED),
            (Ok("folder/origin"), "/tmp/folder/origin"),
            (Err("no origin"), WATCHED),
        ] {
            assert_eq!(
                refused_of(origin, watched, &[]),
                (None, vec![]),
                "a refusal of origin {origin:?} with {watched} watched asked GitHub or \
                 spoke of a yes no such checkout writes"
            );
        }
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
