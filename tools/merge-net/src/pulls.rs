//! A change's pull request as GitHub lists it: its number and head, and
//! whether it's a draft. GitHub merges no draft, and what `ready` does
//! with one is `ready/draft.rs`'s to say. A review
//! round's findings are kept by the pull request's number
//! (`earlier/critical.rs`), which `numbered` finds for a commit.
//!
//! GitHub is asked through `gh` and its own login, each call given two
//! minutes. A call that fails says nothing either way: on 26 November a
//! failed `gh` call read as a closed pull request cost two open changes
//! another ask each.

use std::process::Command;

use serde_json::Value;

/// An open pull request into main from one of the repository's own
/// branches.
#[derive(Debug)]
pub struct Pull {
    pub number: u64,
    pub head: String,
    /// Whether it's a draft, which GitHub won't merge; none where
    /// GitHub's answer gave no draft state that reads, which only the
    /// draft's own ask says: read as a failure of the whole answer, it
    /// held the head where a review's findings are read by the number.
    pub draft: Option<bool>,
}

/// What GitHub says of a change's open pull request: the one it found, or
/// none open, or why it couldn't be asked, which says nothing either way.
pub type Asked = Result<Option<Pull>, String>;

/// The open pull request from `branch` of the repository `slug`.
fn pull_of(slug: &str, branch: &str) -> Asked {
    let out = gh(&[
        "pr",
        "list",
        "--repo",
        slug,
        "--head",
        branch,
        "--state",
        "open",
        "--json",
        "number,headRefOid,headRepositoryOwner,baseRefName,isDraft",
    ])?;
    pull_in(&out, slug.split('/').next().unwrap_or_default())
}

/// The pull request of `owner`'s own in GitHub's list `listed` for a
/// branch. A fork's pull request may name a branch of the same name;
/// only the repository's own are the change's, and only one into main, as
/// GitHub merges a pull request into its own base.
fn pull_in(listed: &str, owner: &str) -> Asked {
    let pulls = listed_of(listed)?;
    pulls
        .iter()
        .find(|pull| {
            pull["headRepositoryOwner"]["login"].as_str() == Some(owner)
                && pull["baseRefName"].as_str() == Some("main")
        })
        .map(|pull| {
            Ok(Pull {
                number: field(pull["number"].as_u64(), "number")?,
                head: field(pull["headRefOid"].as_str(), "head")?.to_owned(),
                draft: pull["isDraft"].as_bool(),
            })
        })
        .transpose()
}

/// What GitHub's answer gave of a pull request as its `named` field,
/// or that it gave none that reads. A number that didn't read was
/// taken as no pull request at all, with no word, though GitHub had
/// failed to say.
fn field<T>(read: Option<T>, named: &str) -> Result<T, String> {
    read.ok_or_else(|| format!("GitHub's answer gave a pull request no {named} that reads"))
}

/// The open pull request into main of the repository `slug` whose head is
/// `head`, found by its commit. A tree on a local branch with no pull
/// request may still be at a commit that heads one, as #6757's was at
/// 16:05 on 26 November.
fn pull_at(slug: &str, head: &str) -> Asked {
    match gh(&["api", &format!("repos/{slug}/commits/{head}/pulls")]) {
        Ok(out) => pull_at_in(&out, slug.split('/').next().unwrap_or_default(), head),
        Err(why) if holds_no_commit(&why) => Ok(None),
        Err(why) => Err(why),
    }
}

/// Whether `gh`'s failure `why` is GitHub saying it holds no such commit,
/// which no pull request can head, rather than GitHub failing to answer.
fn holds_no_commit(why: &str) -> bool {
    why.contains("No commit found for SHA") || why.contains("(HTTP 422)")
}

/// The open pull request of `owner`'s own into main headed by `head`, in
/// GitHub's answer `listed` for that commit's pull requests, which also
/// names closed ones and those that only hold it.
fn pull_at_in(listed: &str, owner: &str, head: &str) -> Asked {
    let pulls = listed_of(listed)?;
    pulls
        .iter()
        .find(|pull| {
            pull["state"].as_str() == Some("open")
                && pull["head"]["sha"].as_str() == Some(head)
                && pull["head"]["repo"]["owner"]["login"].as_str() == Some(owner)
                && pull["base"]["ref"].as_str() == Some("main")
        })
        .map(|pull| {
            Ok(Pull {
                number: field(pull["number"].as_u64(), "number")?,
                head: head.to_owned(),
                draft: pull["draft"].as_bool(),
            })
        })
        .transpose()
}

/// The pull request from `branch` of the repository `slug` that closed
/// unmerged and left the branch standing at `tip` ([`closed_in`]).
pub fn closed_at(slug: &str, branch: &str, tip: &str) -> Result<Option<u64>, String> {
    let out = gh(&[
        "pr",
        "list",
        "--repo",
        slug,
        "--head",
        branch,
        "--state",
        "all",
        "--json",
        "number,state,headRefOid,headRepositoryOwner",
    ])?;
    closed_in(&out, slug.split('/').next().unwrap_or_default(), tip)
}

/// The pull request of `owner`'s own, in GitHub's list `listed` of every
/// one a branch ever headed, that closed unmerged with `tip` as its
/// head, where none of the branch's is open. A branch pushed since its
/// pull request closed stands at another commit and is a change under
/// way, and one with an open pull request may merge yet.
fn closed_in(listed: &str, owner: &str, tip: &str) -> Result<Option<u64>, String> {
    let mut closed = None;
    for pull in listed_of(listed)? {
        if pull["headRepositoryOwner"]["login"].as_str() != Some(owner) {
            continue;
        }
        match field(pull["state"].as_str(), "state")? {
            "OPEN" => return Ok(None),
            "CLOSED" if pull["headRefOid"].as_str() == Some(tip) => {
                closed = Some(field(pull["number"].as_u64(), "number")?);
            }
            _ => {}
        }
    }
    Ok(closed)
}

/// GitHub's answer `listed` as the list it is, or why it isn't one.
fn listed_of(listed: &str) -> Result<Vec<Value>, String> {
    match serde_json::from_str(listed) {
        Ok(Value::Array(pulls)) => Ok(pulls),
        Ok(_) => Err("GitHub's answer wasn't a list".to_owned()),
        Err(error) => Err(format!("GitHub's answer couldn't be read: {error}")),
    }
}

/// `owner/name` of the repository origin names.
pub fn origin() -> Result<String, String> {
    crate::git(&["remote", "get-url", "origin"]).map(|origin| slug_of(&origin))
}

/// The repository origin names, and the open pull request `commit` is
/// of there (`pull_for`), for what `ready` makes of a draft
/// (`ready/draft.rs`).
pub fn of_head(branch: &str, commit: &str) -> (String, Asked) {
    let slug = origin();
    let asked = slug
        .clone()
        .and_then(|slug| pull_for(&slug, branch, commit));
    (slug.unwrap_or_default(), asked)
}

/// The repository and number of the open pull request `commit` is of:
/// what a review round's findings are kept by (`earlier/critical.rs`).
/// None when there is none; `Err` when GitHub can't say.
pub fn numbered(branch: &str, commit: &str) -> Result<Option<(String, u64)>, String> {
    let slug = origin()?;
    let pull = pull_for(&slug, branch, commit)?;
    Ok(pull.map(|pull| (slug, pull.number)))
}

/// The open pull request of the repository `slug` that `commit` is of,
/// asked by the tree's `branch`, where it is on one, and by the commit
/// (`of_commit`).
fn pull_for(slug: &str, branch: &str, commit: &str) -> Asked {
    let of_branch = if branch.is_empty() {
        None
    } else {
        pull_of(slug, branch)?
    };
    let at = crate::git(&["rev-parse", "HEAD"])?;
    of_commit(of_branch, commit, &at, || pull_at(slug, commit))
}

/// The pull request `commit` is of, from the one the tree's branch is,
/// `of_branch`, and the one `heading` finds the commit to head. The
/// branch's own counts when the commit is its head. Otherwise the tree
/// is on another change's branch, or on none, and the one the commit
/// heads counts: rounds -000082 and -000086 found `ready` asked of
/// another change's head read the branch's findings. With neither, the
/// branch's still counts for the commit the tree is `at`, as it must
/// through a push GitHub doesn't show yet, and for no other commit.
fn of_commit(
    of_branch: Option<Pull>,
    commit: &str,
    at: &str,
    heading: impl FnOnce() -> Asked,
) -> Asked {
    match of_branch {
        Some(pull) if pull.head == commit => Ok(Some(pull)),
        other => Ok(heading()?.or(other.filter(|_| at == commit))),
    }
}

/// `owner/name` of the repository at `url`.
pub fn slug_of(url: &str) -> String {
    // An ssh origin names its host before a colon, git@github.com:owner/repo.
    let path = url.rsplit_once(':').map_or(url, |(_, path)| path);
    path.trim_end_matches('/')
        .trim_end_matches(".git")
        .rsplit('/')
        .take(2)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("/")
}

/// What `gh` says, or why it failed, given two minutes, as a stalled
/// call would otherwise hold `ready` for as long as it stalls.
pub fn gh(arguments: &[&str]) -> Result<String, String> {
    gh_within(120, arguments)
}

/// [`gh`], given `seconds` and no longer, for a call nothing waits on
/// the answer of.
pub fn gh_within(seconds: u32, arguments: &[&str]) -> Result<String, String> {
    let ran = Command::new("timeout")
        .arg(seconds.to_string())
        .arg("gh")
        .args(arguments)
        .output()
        .map_err(|error| {
            format!("running timeout, which gives gh its time limit, on this PATH: {error}")
        })?;
    if ran.status.success() {
        Ok(String::from_utf8_lossy(&ran.stdout).trim().to_owned())
    } else {
        Err(failed(
            arguments.first().copied().unwrap_or_default(),
            seconds,
            ran.status.code(),
            &String::from_utf8_lossy(&ran.stderr),
        ))
    }
}

/// What a `gh` call that failed is said as: which `call`, and why. One
/// `timeout` ended says so, since it leaves no word of its own; a
/// refusal that held a head on "(gh pr: )" told its asker nothing.
fn failed(call: &str, within: u32, code: Option<i32>, stderr: &str) -> String {
    let why = stderr.trim();
    match (code, why.is_empty()) {
        (Some(124), _) => format!("gh {call}: no answer within {within} seconds"),
        (_, false) => format!("gh {call}: {why}"),
        (Some(code), true) => format!("gh {call}: it ended {code} and said nothing"),
        (None, true) => format!("gh {call}: a signal ended it and it said nothing"),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A branch's pull requests as GitHub lists them, each by its number,
    /// its state, its head and the owner of the repository it is from.
    fn pulls(each: &[(u64, &str, &str, &str)]) -> String {
        let listed: Vec<Value> = each
            .iter()
            .map(|(number, state, head, owner)| {
                json!({
                    "number": number,
                    "state": state,
                    "headRefOid": head,
                    "headRepositoryOwner": {"login": owner},
                })
            })
            .collect();
        Value::Array(listed).to_string()
    }

    #[test]
    fn a_branch_is_ended_only_by_its_own_pull_request_closed_unmerged_where_it_stands() {
        let closed = (7, "CLOSED", "tip", "owner");
        let told = [
            closed_in(&pulls(&[closed]), "owner", "tip"),
            closed_in(
                &pulls(&[(9, "MERGED", "old", "owner"), closed]),
                "owner",
                "tip",
            ),
            closed_in(
                &pulls(&[(8, "OPEN", "tip", "owner"), closed]),
                "owner",
                "tip",
            ),
            closed_in(&pulls(&[closed]), "owner", "pushed-since"),
            closed_in(&pulls(&[(7, "MERGED", "tip", "owner")]), "owner", "tip"),
            closed_in(&pulls(&[(7, "CLOSED", "tip", "a-fork")]), "owner", "tip"),
            closed_in(&pulls(&[]), "owner", "tip"),
        ];
        assert_eq!(
            told,
            [
                Ok(Some(7)),
                Ok(Some(7)),
                Ok(None),
                Ok(None),
                Ok(None),
                Ok(None),
                Ok(None)
            ],
            "a branch wasn't told as ended by its pull request closed unmerged at its \
             head, alone or after an older one merged, or was told so with one open, \
             pushed since, merged, closed from a fork, or with none"
        );
    }

    #[test]
    fn a_branchs_pull_requests_that_dont_read_end_no_branch() {
        assert!(
            closed_in("<html>busy</html>", "owner", "tip").is_err(),
            "an answer that isn't GitHub's list read as no pull request closed"
        );
        let stateless = json!([{
            "number": 7, "headRefOid": "tip", "headRepositoryOwner": {"login": "owner"},
        }]);
        assert!(
            closed_in(&stateless.to_string(), "owner", "tip").is_err(),
            "a pull request whose state didn't read was taken as not open"
        );
    }

    // #6821, open at its head, was read as closed at 16:35 on 26 November
    // when a call to GitHub failed.
    #[test]
    fn an_answer_that_isnt_githubs_list_says_nothing_of_a_pull_request() {
        assert!(
            pull_in("<html>busy</html>", "owner").is_err(),
            "an answer that isn't GitHub's list read as no pull request"
        );
        assert!(
            pull_at_in("{\"message\": \"Server Error\"}", "owner", "abc").is_err(),
            "an error object read as no pull request"
        );
    }

    #[test]
    fn a_change_is_found_by_its_commit_when_its_branch_heads_no_pull_request() {
        let listed = json!([
            {
                "number": 6700,
                "state": "closed",
                "draft": false,
                "head": {"sha": "abc", "ref": "old", "repo": {"owner": {"login": "owner"}}},
                "base": {"ref": "main"},
            },
            {
                "number": 6701,
                "state": "open",
                "draft": false,
                "head": {"sha": "abc", "ref": "fork", "repo": {"owner": {"login": "someone"}}},
                "base": {"ref": "main"},
            },
            {
                "number": 6702,
                "state": "open",
                "draft": false,
                "head": {"sha": "abc", "ref": "side", "repo": {"owner": {"login": "owner"}}},
                "base": {"ref": "another"},
            },
            {
                "number": 6757,
                "state": "open",
                "draft": true,
                "head": {"sha": "abc", "ref": "theirs", "repo": {"owner": {"login": "owner"}}},
                "base": {"ref": "main"},
            },
        ])
        .to_string();
        let pull = pull_at_in(&listed, "owner", "abc")
            .expect("GitHub's list was read")
            .expect("the open pull request headed by the commit");
        assert_eq!(
            (pull.number, pull.head.as_str(), pull.draft),
            (6757, "abc", Some(true)),
            "the commit's own open pull request into main wasn't the one found, as it is"
        );
        assert!(
            pull_at_in(&listed, "owner", "none").unwrap().is_none(),
            "a commit heading no open pull request found one"
        );
    }

    // An ssh origin read as a path named no repository, so ready's draft
    // check asked GitHub of none and let a draft through.
    #[test]
    fn an_origin_names_its_repository_however_its_reached() {
        for url in [
            "https://github.com/Jitsusama/core.nix.git",
            "https://github.com/Jitsusama/core.nix",
            "git@github.com:Jitsusama/core.nix.git",
            "ssh://git@github.com/Jitsusama/core.nix.git",
            "https://github.com/Jitsusama/core.nix.git/",
        ] {
            assert_eq!(slug_of(url), "Jitsusama/core.nix", "{url}");
        }
    }

    #[test]
    fn a_draft_is_read_as_one_from_githubs_list() {
        let listed = |draft: bool| {
            json!([
                {
                    "number": 9,
                    "headRefOid": "fork",
                    "headRepositoryOwner": {"login": "someone"},
                    "baseRefName": "main",
                    "isDraft": false,
                },
                {
                    "number": 5645,
                    "headRefOid": "abc",
                    "headRepositoryOwner": {"login": "owner"},
                    "baseRefName": "main",
                    "isDraft": draft,
                },
            ])
            .to_string()
        };
        let pull = pull_in(&listed(true), "owner")
            .expect("GitHub's list was read")
            .expect("the repository's own pull request");
        assert_eq!(
            (pull.number, pull.head.as_str(), pull.draft),
            (5645, "abc", Some(true)),
            "the repository's own pull request wasn't read as a draft"
        );
        assert_eq!(
            pull_in(&listed(false), "owner").unwrap().unwrap().draft,
            Some(false),
            "a pull request ready for review was read as a draft"
        );
    }

    #[test]
    fn a_pull_request_whose_answer_lacks_a_field_says_nothing_of_it() {
        // A draft state that didn't read was taken as no draft, and a
        // number that didn't as no pull request at all, each with no
        // word, though GitHub had failed to say.
        let by_branch = |pull: Value| pull_in(&json!([pull]).to_string(), "owner");
        let by_commit = |pull: Value| pull_at_in(&json!([pull]).to_string(), "owner", "abc");
        let listed = json!({
            "number": 7,
            "headRefOid": "abc",
            "headRepositoryOwner": {"login": "owner"},
            "baseRefName": "main",
        });
        let at = |number: Value, draft: Value, owner: &str| {
            json!({
                "number": number,
                "state": "open",
                "draft": draft,
                "head": {"sha": "abc", "repo": {"owner": {"login": owner}}},
                "base": {"ref": "main"},
            })
        };
        let draft = |asked: Asked| asked.map(|pull| pull.and_then(|pull| pull.draft));
        assert_eq!(
            (
                draft(by_branch(listed.clone())),
                draft(by_commit(at(json!(7), json!("no"), "owner"))),
            ),
            (Ok(None), Ok(None)),
            "a draft state that doesn't read was read as one that is or isn't a draft"
        );
        assert!(
            by_commit(at(json!("seven"), json!(false), "owner"))
                .is_err_and(|why| why.contains("no number that reads")),
            "a commit's pull request whose number doesn't read was read as none open"
        );
        let mut unnumbered = listed.clone();
        unnumbered["number"] = json!("seven");
        assert!(
            by_branch(unnumbered).is_err_and(|why| why.contains("no number that reads")),
            "a listed pull request whose number doesn't read was read as none open"
        );
        let mut headless = listed.clone();
        headless["headRefOid"] = json!(7);
        assert!(
            by_branch(headless).is_err_and(|why| why.contains("no head that reads")),
            "a listed pull request whose head doesn't read was read as one"
        );
        // Another owner's is no pull request of the change, whatever
        // of it reads.
        let mut a_forks = listed;
        a_forks["headRepositoryOwner"]["login"] = json!("another");
        a_forks["number"] = json!("seven");
        assert!(
            matches!(by_branch(a_forks), Ok(None))
                && matches!(
                    by_commit(at(json!("seven"), json!("no"), "another")),
                    Ok(None)
                ),
            "a fork's pull request whose fields don't read was said, or read as the change's"
        );
    }

    #[test]
    fn a_pull_request_whose_draft_state_doesnt_read_is_still_numbered() {
        // The review's findings are read by the number alone, and a
        // draft state that didn't read held a head there, where asking
        // again cleared nothing, while the draft step said it and
        // passed.
        let listed = json!([{
            "number": 7,
            "headRefOid": "abc",
            "headRepositoryOwner": {"login": "owner"},
            "baseRefName": "main",
        }]);
        let at = json!([{
            "number": 7,
            "state": "open",
            "draft": "no",
            "head": {"sha": "abc", "repo": {"owner": {"login": "owner"}}},
            "base": {"ref": "main"},
        }]);
        let number = |asked: Asked| asked.map(|pull| pull.map(|pull| pull.number));
        assert_eq!(
            (
                number(pull_in(&listed.to_string(), "owner")),
                number(pull_at_in(&at.to_string(), "owner", "abc")),
            ),
            (Ok(Some(7)), Ok(Some(7))),
            "a pull request whose draft state doesn't read gave no number"
        );
    }

    #[test]
    fn a_commit_github_doesnt_hold_heads_no_pull_request_and_a_failure_says_nothing() {
        assert!(
            holds_no_commit("gh api: No commit found for SHA: abc (HTTP 422)"),
            "GitHub saying it holds no such commit read as a failure to answer"
        );
        assert!(
            !holds_no_commit("gh api: HTTP 502: Bad Gateway"),
            "a failure to answer read as GitHub holding no such commit"
        );
    }

    #[test]
    fn a_commits_pull_request_is_the_one_it_heads_before_the_branchs() {
        let pull = |number: u64, head: &str| Pull {
            number,
            head: head.to_owned(),
            draft: Some(false),
        };
        let number = |asked: Asked| asked.map(|pull| pull.map(|pull| pull.number));
        assert_eq!(
            number(of_commit(Some(pull(1, "abc")), "abc", "abc", || Err(
                "asked".to_owned()
            ))),
            Ok(Some(1)),
            "the branch's pull request at the commit wasn't taken, or GitHub was asked again"
        );
        assert_eq!(
            number(of_commit(Some(pull(1, "old")), "abc", "abc", || Ok(Some(
                pull(2, "abc")
            )))),
            Ok(Some(2)),
            "a commit heading another pull request was read as the branch's"
        );
        assert_eq!(
            number(of_commit(Some(pull(1, "old")), "abc", "abc", || Ok(None))),
            Ok(Some(1)),
            "a push GitHub doesn't show yet lost the branch's pull request"
        );
        assert_eq!(
            number(of_commit(Some(pull(1, "old")), "abc", "old", || Ok(None))),
            Ok(None),
            "a commit the tree isn't at was read as the branch's pull request"
        );
        assert_eq!(
            number(of_commit(None, "abc", "abc", || Ok(Some(pull(2, "abc"))))),
            Ok(Some(2)),
            "a tree on no branch didn't find the pull request its commit heads"
        );
        assert_eq!(
            number(of_commit(None, "abc", "abc", || Ok(None))),
            Ok(None),
            "a commit of no pull request was given one"
        );
        assert_eq!(
            number(of_commit(Some(pull(1, "old")), "abc", "abc", || Err(
                "down".to_owned()
            ))),
            Err("down".to_owned()),
            "GitHub failing to say what the commit heads read as the branch's pull request"
        );
    }

    #[test]
    fn a_gh_call_that_failed_says_why_even_when_gh_said_nothing() {
        for (code, stderr, said) in [
            (Some(124), "", "gh pr: no answer within 120 seconds"),
            (Some(1), " HTTP 502\n", "gh pr: HTTP 502"),
            (Some(4), "", "gh pr: it ended 4 and said nothing"),
            (None, "", "gh pr: a signal ended it and it said nothing"),
        ] {
            assert_eq!(
                failed("pr", 120, code, stderr),
                said,
                "a gh call ending {code:?} with {stderr:?} on stderr was said another way"
            );
        }
    }
}
