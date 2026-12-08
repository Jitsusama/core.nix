//! What an ask to merge does with a draft.
//!
//! GitHub merges no draft, and `ready` refused one for its owner to
//! mark ready and ask again: a second step for something already said,
//! since an ask to merge is its writer's word that the change is
//! finished. So `ready` marks the draft ready for review itself, as it
//! says its yes and no sooner: a head refused for anything else stays
//! the draft it was, which GitHub still won't merge.
//!
//! A draft is left one, and its head refused, in four cases, each of
//! which gives its owner something:
//!
//! - Its title or body says it isn't to merge (`NOT_TO_MERGE`), so a
//!   change marked so isn't landed by an ask that didn't mean it. The
//!   words are read whatever their case and whatever stands between
//!   them but letters, so a mark wrapped over two lines or set in
//!   emphasis reads as one written plainly. A description that only
//!   quotes the words is held too, which is the safe way to be wrong,
//!   and the refusal names the words to take out.
//! - GitHub shows another commit as its head than the one asked of, so
//!   no pull request is marked ready for a commit it doesn't hold.
//! - GitHub doesn't say what its description says, so none is marked
//!   ready unread.
//! - The asker set `MERGE_NET_LEAVES_DRAFTS`, as lock-follows does. It
//!   asks on a timer, hours after it read its pull request as ready,
//!   and is no writer saying a change is finished, so turning its pull
//!   request to a draft still stops its merge.
//!
//! A fenced asker's `gh` may be refused the call that marks a draft
//! ready. The yes is then withheld, with why and the step that marks
//! it.

use std::process::ExitCode;

use crate::pulls::{self, Asked, Pull};
use crate::state::short;

/// The variable that, set to anything, has an ask leave a draft one.
pub const LEAVES: &str = "MERGE_NET_LEAVES_DRAFTS";

/// What `ready` makes of whether a head's pull request is a draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Draft {
    /// None, or no pull request.
    No,
    /// One, by its number, that this ask marks ready for review as it
    /// says its yes.
    Lifts(u64),
    /// One left a draft, with why it goes no further toward main.
    Held(String),
}

/// The words that, in a draft's title or body, say it isn't to merge,
/// as [`plain`] leaves them.
const NOT_TO_MERGE: [&str; 5] = [
    "do not merge",
    "don't merge",
    "dont merge",
    "not to merge",
    "not to be merged",
];

/// `described` in lower case, each run of anything but letters, digits
/// and apostrophes one space: what a mark reads as however it is
/// wrapped, set in emphasis or joined by dashes.
fn plain(described: &str) -> String {
    let lower = described.to_lowercase().replace('\u{2019}', "'");
    let spaced: String = lower
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '\'' {
                c
            } else {
                ' '
            }
        })
        .collect();
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The words of `described`, a pull request's title and body, that say
/// it isn't to merge, if any do, as whole words.
fn held_by(described: &str) -> Option<&'static str> {
    let described = format!(" {} ", plain(described));
    NOT_TO_MERGE
        .into_iter()
        .find(|words| described.contains(&format!(" {words} ")))
}

/// What an ask is made with: the commit asked of, whether the asker
/// has drafts left as they are, and what GitHub says a pull request's
/// title and body are.
struct Asks<'a> {
    commit: &'a str,
    leaves: bool,
    described: &'a dyn Fn(&Pull) -> Result<String, String>,
}

/// What becomes of the draft `pull` at an ask to merge it: marked
/// ready as the yes is said, unless one of the four cases this file
/// opens with leaves it a draft.
fn of(pull: &Pull, asks: &Asks) -> Draft {
    let number = pull.number;
    let again = "ask merge-net ready again";
    if asks.leaves {
        return Draft::Held(format!(
            "#{number} is a draft, which GitHub won't merge, and this ask leaves a draft one, \
             as {LEAVES} tells it to; mark it ready for review, then {again}"
        ));
    }
    if pull.head != asks.commit {
        let asked = short(asks.commit);
        return Draft::Held(format!(
            "#{number} is a draft whose head on GitHub is {}, not {asked}, the commit asked \
             of, so merge-net leaves it one; once GitHub shows {asked} as its head, {again}",
            short(&pull.head)
        ));
    }
    let described = match (asks.described)(pull) {
        Ok(described) => described,
        Err(why) => {
            return Draft::Held(format!(
                "#{number} is a draft, and GitHub couldn't be asked whether its description \
                 says it isn't to merge, so it is left one: {why}; {again}"
            ));
        }
    };
    match held_by(&described) {
        Some(words) => Draft::Held(format!(
            "#{number} is a draft whose description says \"{words}\", so merge-net leaves it \
             one and doesn't say it may merge; take those words out once it may, then {again}"
        )),
        None => Draft::Lifts(number),
    }
}

/// What `ready` says where GitHub couldn't be asked, for `why`, whether
/// `commit`'s pull request is a draft.
fn unasked(commit: &str, why: &str) -> String {
    format!(
        "GitHub couldn't be asked whether {}'s pull request is a draft, so that isn't said \
         here; GitHub merges no draft all the same: {why}",
        short(commit)
    )
}

/// What `gh` is asked for the title and body of the pull request
/// `number` of the repository `slug`, as one text.
fn view<'a>(slug: &'a str, number: &'a str) -> [&'a str; 9] {
    let said = ".title + \"\\n\" + .body";
    [
        "pr",
        "view",
        number,
        "--repo",
        slug,
        "--json",
        "title,body",
        "--jq",
        said,
    ]
}

/// What `gh` is asked to mark the pull request `number` of the
/// repository `slug` ready for review.
fn mark<'a>(slug: &'a str, number: &'a str) -> [&'a str; 5] {
    ["pr", "ready", number, "--repo", slug]
}

/// Whether `commit`'s pull request is a draft, and what this ask makes
/// of one (`of`); `Err` with what its writer is told when GitHub can't
/// say whether it is. The pull request is the one a review's findings
/// are read by (`pulls::of_head`): asked by the tree's `branch` alone,
/// `ready` asked of another change's head said this branch's draft of
/// it, and from a tree on no branch said none.
pub fn asked(branch: &str, commit: &str) -> Result<Draft, String> {
    let (slug, asked) = pulls::of_head(branch, commit);
    let asks = Asks {
        commit,
        leaves: std::env::var_os(LEAVES).is_some(),
        described: &|pull| pulls::gh(&view(&slug, &pull.number.to_string())),
    };
    as_draft(asked, &asks)
}

/// What [`asked`] makes of what GitHub was `asked` of the commit.
fn as_draft(asked: Asked, asks: &Asks) -> Result<Draft, String> {
    match asked {
        Ok(Some(pull)) => match pull.draft {
            Some(true) => Ok(of(&pull, asks)),
            Some(false) => Ok(Draft::No),
            // Taken as no draft, it passed one with no word.
            None => Err(unasked(
                asks.commit,
                &format!(
                    "GitHub's answer gave #{} no draft state that reads",
                    pull.number
                ),
            )),
        },
        Ok(None) => Ok(Draft::No),
        Err(why) => Err(unasked(asks.commit, &why)),
    }
}

/// Mark the draft `number` of origin's repository ready for review:
/// the line that says so, or why it is still a draft.
fn lift(number: u64) -> Result<String, String> {
    let marked = pulls::origin()
        .and_then(|slug| pulls::gh(&mark(&slug, &number.to_string())))
        .map(drop);
    lifted(number, marked)
}

/// What is said of the draft `number` once GitHub was asked to mark it
/// ready, as `marked` says it went.
fn lifted(number: u64, marked: Result<(), String>) -> Result<String, String> {
    match marked {
        Ok(()) => Ok(format!(
            "#{number} was a draft, and merge-net marked it ready for review: an ask to \
             merge it is its writer's word that it is finished"
        )),
        Err(why) => Err(format!(
            "#{number} is a draft, which GitHub won't merge, and it couldn't be marked ready \
             for review: {why}; mark it ready, as review_offer ready does, then ask merge-net \
             ready again"
        )),
    }
}

/// That the head's pull request is no draft as its yes is said: none
/// to begin with, or one this ask marked ready. Saying a yes takes
/// one (`stands::merges`), and only [`Lift::then`] makes one, so no
/// path to a yes leaves the draft a draft.
#[derive(Debug)]
pub struct Marked(());

/// The draft an ask marks ready for review as it says its yes, where
/// the head's pull request is one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lift(pub Option<u64>);

impl Lift {
    /// What `say`, which says the yes, answers once the draft is marked
    /// ready; a refusal, and no yes, where GitHub didn't mark it.
    pub fn then(self, say: &dyn Fn(Marked) -> ExitCode) -> ExitCode {
        self.then_with(&lift, &|said| eprintln!("merge-net: {said}"), say)
    }

    /// [`Lift::then`], marking with `lift` and telling with `tell`.
    fn then_with(
        self,
        lift: &dyn Fn(u64) -> Result<String, String>,
        tell: &dyn Fn(&str),
        say: &dyn Fn(Marked) -> ExitCode,
    ) -> ExitCode {
        let Some(number) = self.0 else {
            return say(Marked(()));
        };
        match lift(number) {
            Ok(said) => {
                tell(&said);
                say(Marked(()))
            }
            Err(why) => {
                tell(&why);
                ExitCode::FAILURE
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// What `as_draft` makes of an ask about the commit `abc1234`
    /// whose pull request, #7, has the draft state `draft` and the
    /// head `head`, GitHub saying its title and body are `described`,
    /// where the asker has drafts left or not; with how often GitHub
    /// was asked what it says.
    fn asked_of(
        draft: Option<bool>,
        head: &str,
        leaves: bool,
        described: Result<&str, &str>,
    ) -> (Result<Draft, String>, usize) {
        let pull = Pull {
            number: 7,
            head: head.to_owned(),
            draft,
        };
        let count = RefCell::new(0);
        let asks = Asks {
            commit: "abc1234",
            leaves,
            described: &|_| {
                *count.borrow_mut() += 1;
                described.map(str::to_owned).map_err(str::to_owned)
            },
        };
        let made = as_draft(Ok(Some(pull)), &asks);
        (made, count.into_inner())
    }

    #[test]
    fn a_draft_asked_to_merge_is_marked_ready_unless_its_description_says_not_to_merge() {
        let unmarked = [
            "A Title\nwhat it does",
            "A Title\nwe do not merger these, and undo not merged ones",
            "A Title\nnot to merges",
        ];
        let lifts: Vec<_> = unmarked
            .iter()
            .map(|described| asked_of(Some(true), "abc1234", false, Ok(described)))
            .collect();
        assert_eq!(
            lifts,
            vec![(Ok(Draft::Lifts(7)), 1); 3],
            "a draft asked to merge isn't to be marked ready once its description was \
             read, or words that only hold the mark's letters held it"
        );
        let marked = [
            ("DO NOT MERGE: a spike\n", "do not merge"),
            ("A Title\nPlease don't merge until Friday.", "don't merge"),
            ("A Title\nDon\u{2019}t Merge", "don't merge"),
            ("A Title\ndont merge", "dont merge"),
            ("A Title\nnot to merge yet", "not to merge"),
            ("A Title\nIt is not to be merged.", "not to be merged"),
            ("A Title\nthis is **do not**\nmerge", "do not merge"),
            ("do-not-merge: a spike", "do not merge"),
            ("A Title\nDo\tnot  merge", "do not merge"),
            ("A Title\nends: do not merge", "do not merge"),
        ];
        for (described, words) in marked {
            let held = asked_of(Some(true), "abc1234", false, Ok(described));
            assert_eq!(
                held,
                (
                    Ok(Draft::Held(format!(
                        "#7 is a draft whose description says \"{words}\", so merge-net \
                         leaves it one and doesn't say it may merge; take those words out \
                         once it may, then ask merge-net ready again"
                    ))),
                    1
                ),
                "a draft whose description says it isn't to merge, wrapped, in emphasis \
                 or joined by dashes, is to be marked ready, or is held without the words"
            );
        }
    }

    #[test]
    fn a_draft_is_left_one_where_github_shows_another_head_gives_no_description_or_none_is_to_go() {
        let came = [
            asked_of(Some(true), "abc1234", false, Err("gh pr: HTTP 502")),
            asked_of(Some(true), "def5678", false, Ok("A Title\n")),
            asked_of(Some(true), "abc1234", true, Ok("A Title\n")),
        ];
        let held = |said: &str, asked| (Ok(Draft::Held(said.to_owned())), asked);
        assert_eq!(
            came,
            [
                held(
                    "#7 is a draft, and GitHub couldn't be asked whether its description \
                     says it isn't to merge, so it is left one: gh pr: HTTP 502; ask \
                     merge-net ready again",
                    1
                ),
                held(
                    "#7 is a draft whose head on GitHub is def5678, not abc1234, the commit \
                     asked of, so merge-net leaves it one; once GitHub shows abc1234 as its \
                     head, ask merge-net ready again",
                    0
                ),
                held(
                    "#7 is a draft, which GitHub won't merge, and this ask leaves a draft \
                     one, as MERGE_NET_LEAVES_DRAFTS tells it to; mark it ready for review, \
                     then ask merge-net ready again",
                    0
                ),
            ],
            "a draft GitHub didn't describe, one whose head there is another commit, or \
             one asked of by an asker that leaves drafts is to be marked ready, is held \
             without why, or had its description asked for nothing"
        );
    }

    #[test]
    fn a_pull_request_that_is_no_draft_is_asked_nothing_more_and_a_failure_is_kept_with_why() {
        let asks = Asks {
            commit: "0123456789abcdef",
            leaves: false,
            described: &|_| Ok("A Title\n".to_owned()),
        };
        assert_eq!(
            (
                asked_of(Some(false), "abc1234", true, Ok("do not merge")),
                as_draft(Ok(None), &asks),
            ),
            ((Ok(Draft::No), 0), Ok(Draft::No)),
            "a pull request ready for review, or none, was taken for a draft or asked of"
        );
        let (unread, count) = asked_of(None, "abc1234", false, Ok("A Title\n"));
        assert!(
            count == 0
                && unread.as_ref().is_err_and(|said| {
                    said.contains(
                        "GitHub couldn't be asked whether abc1234's pull request is a draft",
                    ) && said.ends_with("GitHub's answer gave #7 no draft state that reads")
                }),
            "a draft state that doesn't read passed as no draft, is to be marked ready, \
             or isn't said: {unread:?}"
        );
        let unasked = as_draft(Err("gh api: HTTP 502".to_owned()), &asks)
            .expect_err("GitHub failing to answer read as an answer");
        assert!(
            unasked.contains("couldn't be asked whether 0123456789ab's pull request is a draft")
                && unasked.ends_with(": gh api: HTTP 502"),
            "a failure to ask doesn't name the commit, or drops why: {unasked}"
        );
    }

    /// What `then_with` answers for the draft `lift`, GitHub marking
    /// it as `marked` says, with each thing done in turn.
    fn then(lift: Lift, marked: Result<(), &str>) -> (ExitCode, Vec<String>) {
        let did = RefCell::new(Vec::new());
        let answer = lift.then_with(
            &|number| {
                did.borrow_mut().push(format!("mark #{number}"));
                lifted(number, marked.map_err(str::to_owned))
            },
            &|said| did.borrow_mut().push(format!("tell: {said}")),
            &|_| {
                did.borrow_mut().push("yes".to_owned());
                ExitCode::SUCCESS
            },
        );
        (answer, did.into_inner())
    }

    #[test]
    fn a_draft_is_marked_ready_as_the_yes_is_said_and_no_yes_is_said_where_it_isnt() {
        let came = [
            then(Lift(None), Ok(())),
            then(Lift(Some(7)), Ok(())),
            then(Lift(Some(7)), Err("gh pr: HTTP 403")),
        ];
        let did = |things: &[&str]| things.iter().map(|&thing| thing.to_owned()).collect();
        assert_eq!(
            came,
            [
                (ExitCode::SUCCESS, did(&["yes"])),
                (
                    ExitCode::SUCCESS,
                    did(&[
                        "mark #7",
                        "tell: #7 was a draft, and merge-net marked it ready for review: an \
                         ask to merge it is its writer's word that it is finished",
                        "yes"
                    ])
                ),
                (
                    ExitCode::FAILURE,
                    did(&[
                        "mark #7",
                        "tell: #7 is a draft, which GitHub won't merge, and it couldn't be \
                         marked ready for review: gh pr: HTTP 403; mark it ready, as \
                         review_offer ready does, then ask merge-net ready again"
                    ])
                ),
            ],
            "a head with no draft wasn't told yes alone, a draft wasn't marked ready and \
             said so before its yes, or one GitHub didn't mark was told yes"
        );
    }

    #[test]
    fn gh_is_asked_for_the_title_and_body_of_the_pull_request_and_to_mark_that_one_ready() {
        assert_eq!(
            (view("o/r", "7").to_vec(), mark("o/r", "7").to_vec()),
            (
                vec![
                    "pr",
                    "view",
                    "7",
                    "--repo",
                    "o/r",
                    "--json",
                    "title,body",
                    "--jq",
                    ".title + \"\\n\" + .body"
                ],
                vec!["pr", "ready", "7", "--repo", "o/r"]
            ),
            "gh isn't asked for the title and body of the numbered pull request of the \
             repository, or to mark that one ready"
        );
    }
}
