//! GitHub's own word on whether a head's pull request merges as it
//! stands, asked as the yes is said.
//!
//! `ready` judges a merge by what git here makes of main and the
//! head. GitHub makes its own, and the two have differed: on 16
//! December #13105 had ready's yes and GitHub answered the merge with
//! a 405 for conflicts, where git here made one tree of the two with
//! none. So GitHub is asked, once everything else has passed, and a
//! head it calls conflicting is refused with the step that mends it.
//!
//! GitHub works the answer out only when asked, and says it doesn't
//! know until it has. It is asked a second time a few seconds on, and
//! where it still hasn't said, or couldn't be asked at all, the yes
//! is said without its word and the head is told so: a refusal there
//! would refuse every head GitHub was slow over. A fenced asker's
//! door may refuse the question, which is told the same way. An asker
//! whose origin isn't the repository merge-net watches asks nothing,
//! as it writes no yes there (`tools/merge-net/src/ready/stamped.rs`).
//!
//! The answer is of the moment it is read. A main that moves after
//! the yes may still leave the head one GitHub won't merge.

use std::process::ExitCode;
use std::time::Duration;

use serde_json::Value;

use super::super::stamped;
use crate::pulls;
use crate::state::short;

/// How long GitHub is given for each asking, in seconds, the yes
/// waiting on it.
const WITHIN: u32 = 20;

/// How long GitHub is left to work its answer out before it is asked
/// the second time.
const RESTS: Duration = Duration::from_secs(4);

/// What GitHub is asked, in one query: the pull requests the commit
/// heads, each with whether it is open, what it merges into and
/// whether it merges as it stands.
const ASKED: &str = "query($owner: String!, $name: String!, $oid: GitObjectID!) { \
    repository(owner: $owner, name: $name) { object(oid: $oid) { ... on Commit { \
    associatedPullRequests(first: 20) { nodes { \
    number state baseRefName headRefOid mergeable } } } } } }";

/// What GitHub says of a head's open pull request into main.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Said {
    /// No open pull request into main has the commit as its head.
    None,
    /// The one of this number merges as it stands.
    Merges(u64),
    /// The one of this number doesn't: GitHub finds a conflict.
    Conflicts(u64),
    /// GitHub hasn't worked out whether the one of this number does.
    Unknown(u64),
}

/// What `gh` is asked of the commit `head` of the repository `slug`
/// ([`ASKED`]).
fn asking(slug: &str, head: &str) -> Result<Vec<String>, String> {
    let (owner, name) = slug
        .split_once('/')
        .ok_or_else(|| format!("origin names no repository of GitHub's: {slug}"))?;
    let given = [
        format!("query={ASKED}"),
        format!("owner={owner}"),
        format!("name={name}"),
        format!("oid={head}"),
    ];
    Ok(["api", "graphql"]
        .map(str::to_owned)
        .into_iter()
        .chain(given.into_iter().flat_map(|word| ["-f".to_owned(), word]))
        .collect())
}

/// What GitHub's `answer` to [`ASKED`] says of the open pull request
/// into main that `head` heads; `Err` where it holds no list of them,
/// so an answer that says nothing isn't read as none found.
fn said(answer: &str, head: &str) -> Result<Said, String> {
    let answer: Value = serde_json::from_str(answer)
        .map_err(|error| format!("GitHub's answer couldn't be read: {error}"))?;
    let pulls = &answer["data"]["repository"]["object"]["associatedPullRequests"]["nodes"];
    let pulls = pulls
        .as_array()
        .ok_or("GitHub's answer held no list of the commit's pull requests")?;
    let ours = pulls.iter().find_map(|pull| {
        let open = pull["state"].as_str() == Some("OPEN")
            && pull["baseRefName"].as_str() == Some("main")
            && pull["headRefOid"].as_str() == Some(head);
        pull["number"]
            .as_u64()
            .filter(|_| open)
            .map(|number| match pull["mergeable"].as_str() {
                Some("MERGEABLE") => Said::Merges(number),
                Some("CONFLICTING") => Said::Conflicts(number),
                _ => Said::Unknown(number),
            })
    });
    Ok(ours.unwrap_or(Said::None))
}

/// What a head is told of `said`, GitHub's word on it or why there is
/// none: nothing where it merges or has no pull request, a line where
/// GitHub gave no word, and the refusal where it finds a conflict.
fn told(head: &str, said: Result<Said, String>) -> Result<Option<String>, String> {
    let mends = "take origin's main in by one merge, push, and ask merge-net ready of that head";
    match said {
        Ok(Said::None | Said::Merges(_)) => Ok(None),
        Ok(Said::Conflicts(number)) => Err(format!(
            "GitHub says #{number} doesn't merge as it stands, where git here makes one tree \
             of origin's main and {} with no conflict, so GitHub would refuse the merge: \
             {mends}",
            short(head)
        )),
        Ok(Said::Unknown(number)) => Ok(Some(format!(
            "GitHub hasn't said whether #{number} merges as it stands, asked twice, so the \
             yes is said without its word; if it refuses the merge as a conflict, {mends}"
        ))),
        Err(why) => Ok(Some(format!(
            "GitHub couldn't be asked whether the pull request of {} merges as it stands, \
             so the yes is said without its word: {why}",
            short(head)
        ))),
    }
}

/// [`heard`], from a checkout whose origin is `origin` by a merge-net
/// that watches `watched`, GitHub asked by `gh` and left to work its
/// answer out by `rests`.
fn heard_by(
    origin: Result<String, String>,
    watched: &str,
    head: &str,
    (gh, rests): (&dyn Fn(&[&str]) -> Result<String, String>, &dyn Fn()),
) -> Result<Option<String>, String> {
    let Ok(slug) = origin else {
        return Ok(None);
    };
    if stamped::elsewhere(&slug, watched).is_some() {
        return Ok(None);
    }
    let ask = || {
        let asked = asking(&slug, head)?;
        let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
        said(&gh(&asked)?, head)
    };
    let first = ask();
    let last = if matches!(first, Ok(Said::Unknown(_))) {
        rests();
        ask()
    } else {
        first
    };
    told(head, last)
}

/// What the commit `head`, by its whole name, is told of GitHub's
/// word on its pull request, read now: the refusal where GitHub finds
/// a conflict.
fn heard(head: &str) -> Result<Option<String>, String> {
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    heard_by(
        pulls::origin(),
        &watched,
        head,
        (&|asked| pulls::gh_within(WITHIN, asked), &|| {
            std::thread::sleep(RESTS);
        }),
    )
}

/// What `say`, which says the yes of `head`, answers once GitHub was
/// asked whether the head's pull request merges as it stands: a
/// refusal, and no yes, where GitHub finds a conflict.
pub fn then(head: &str, say: impl FnOnce() -> ExitCode) -> ExitCode {
    match heard(head) {
        Ok(told) => {
            if let Some(told) = told {
                eprintln!("merge-net: {told}");
            }
            say()
        }
        Err(refused) => {
            eprintln!("merge-net: {refused}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use super::*;

    const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const WATCHED: &str = "https://github.com/owner/name";

    /// GitHub's answer listing `pulls`, each its number, state, base,
    /// head and what GitHub says of its merge.
    fn listing(pulls: &[(u64, &str, &str, &str, Option<&str>)]) -> String {
        let nodes: Vec<Value> = pulls
            .iter()
            .map(|(number, state, base, head, mergeable)| {
                serde_json::json!({
                    "number": number, "state": state, "baseRefName": base,
                    "headRefOid": head, "mergeable": mergeable,
                })
            })
            .collect();
        serde_json::json!({"data": {"repository": {"object": {
            "associatedPullRequests": {"nodes": nodes}}}}})
        .to_string()
    }

    /// What a head is told from a checkout whose origin is `origin`,
    /// GitHub answering each asking in turn with `answers`, the last
    /// again where it is asked once more: that, how often GitHub was
    /// asked, and how often it was left to work.
    fn asked(
        origin: Result<&str, &str>,
        answers: &[Result<String, &str>],
    ) -> (Result<Option<String>, String>, usize, usize) {
        let (calls, rested) = (RefCell::new(Vec::new()), Cell::new(0));
        let gh = |call: &[&str]| {
            calls.borrow_mut().push(call.join(" "));
            let at = (calls.borrow().len() - 1).min(answers.len() - 1);
            answers[at].clone().map_err(str::to_owned)
        };
        let told = heard_by(
            origin.map(str::to_owned).map_err(str::to_owned),
            WATCHED,
            HEAD,
            (&gh, &|| rested.set(rested.get() + 1)),
        );
        let calls = calls.into_inner();
        assert!(
            calls
                .iter()
                .all(|call| call.starts_with("api graphql -f query=")
                    && call.ends_with(&format!("-f owner=owner -f name=name -f oid={HEAD}"))),
            "GitHub wasn't asked of the watched repository's commit: {calls:?}"
        );
        (told, calls.len(), rested.get())
    }

    #[test]
    fn a_pull_request_github_calls_conflicting_is_refused_and_one_that_merges_says_nothing() {
        let other = "b".repeat(40);
        let of = |mergeable| listing(&[(7, "OPEN", "main", HEAD, mergeable)]);
        let (refused, calls, rested) = asked(Ok("owner/name"), &[Ok(of(Some("CONFLICTING")))]);
        let refused = refused.expect_err("a head GitHub finds a conflict in was told yes");
        assert!(
            refused.starts_with("GitHub says #7 doesn't merge as it stands, where git here")
                && refused.ends_with(
                    ": take origin's main in by one merge, push, and ask merge-net ready of \
                     that head"
                ),
            "a head GitHub won't merge isn't told so, or the step that mends it: {refused}"
        );
        assert_eq!(
            (calls, rested),
            (1, 0),
            "GitHub was asked again of a head it had answered for"
        );
        for (pulls, how) in [
            (of(Some("MERGEABLE")), "merges as it stands"),
            (listing(&[]), "has no pull request"),
            (
                listing(&[(7, "CLOSED", "main", HEAD, Some("CONFLICTING"))]),
                "has only a closed pull request",
            ),
            (
                listing(&[(7, "OPEN", "release", HEAD, Some("CONFLICTING"))]),
                "has only a pull request into another branch",
            ),
            (
                listing(&[(7, "OPEN", "main", &other, Some("CONFLICTING"))]),
                "is under another head's pull request",
            ),
        ] {
            assert_eq!(
                asked(Ok("owner/name"), &[Ok(pulls)]),
                (Ok(None), 1, 0),
                "a head that {how} was refused, told something or asked of twice"
            );
        }
    }

    #[test]
    fn a_github_that_hasnt_said_is_asked_once_more_and_then_the_yes_goes_without_its_word() {
        let of = |mergeable| Ok(listing(&[(7, "OPEN", "main", HEAD, mergeable)]));
        let late = asked(
            Ok("owner/name"),
            &[of(Some("UNKNOWN")), of(Some("CONFLICTING"))],
        );
        assert!(
            matches!(&late, (Err(refused), 2, 1) if refused.starts_with("GitHub says #7")),
            "a conflict GitHub said on the second asking wasn't refused: {late:?}"
        );
        assert_eq!(
            asked(Ok("owner/name"), &[of(None), of(Some("MERGEABLE"))]),
            (Ok(None), 2, 1),
            "a head GitHub said merges on the second asking was told something"
        );
        let (unsaid, calls, rested) = asked(Ok("owner/name"), &[of(Some("UNKNOWN"))]);
        let unsaid = unsaid.ok().flatten().unwrap_or_default();
        assert!(
            unsaid.starts_with("GitHub hasn't said whether #7 merges as it stands, asked twice")
                && unsaid.contains("the yes is said without its word")
                && (calls, rested) == (2, 1),
            "a head GitHub never answered for was refused, or not told so: {unsaid}"
        );
        for failed in [Err("gh api: HTTP 403"), Ok("{}".to_owned())] {
            let (unasked, calls, rested) = asked(Ok("owner/name"), &[failed]);
            let unasked = unasked.ok().flatten().unwrap_or_default();
            assert!(
                unasked.starts_with("GitHub couldn't be asked whether the pull request of")
                    && unasked.contains("so the yes is said without its word: ")
                    && (calls, rested) == (1, 0),
                "a GitHub that couldn't be asked refused a head, or was asked again: {unasked}"
            );
        }
    }

    #[test]
    fn nothing_is_asked_from_another_repository_or_with_no_origin() {
        for origin in [Ok("someone/else"), Err("no origin")] {
            assert_eq!(
                asked(origin, &[Err("never asked")]),
                (Ok(None), 0, 0),
                "GitHub was asked from a checkout that isn't the watched repository's"
            );
        }
    }
}
