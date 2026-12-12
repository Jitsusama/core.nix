//! What an ask to merge does with a draft.
//!
//! GitHub merges no draft, and `ready` refused one for its owner to
//! mark ready and ask again: a second step for something already said,
//! since an ask to merge is its writer's word that the change is
//! finished. So `ready` marks the draft ready for review itself, as it
//! says its yes and no sooner: a head refused for anything else stays
//! the draft it was, which GitHub still won't merge.
//!
//! A draft is left one, and its head refused, in five cases, each of
//! which gives its owner something:
//!
//! - Its title or body says it isn't to merge (`NOT_TO_MERGE`), so a
//!   change marked so isn't landed by an ask that didn't mean it. The
//!   words are read whatever their case and whatever stands between
//!   them but letters, so a mark wrapped over two lines, set in
//!   emphasis or put in quotes reads as one written plainly. A
//!   description that only quotes the words is held too, which is the
//!   safe way to be wrong, and the refusal names the words to take
//!   out, and whether the title or the description holds them. Three
//!   marks (`IN_A_TITLE`) are read in the title alone: a
//!   body says "wip" or "not to land" of other things than itself. A
//!   body that says so of itself is marked ready all the same, which
//!   is the trade: the ask is its writer's word.
//! - Someone turned it back into a draft after it was ready for
//!   review. That is how a person stops a change, and an ask to merge
//!   doesn't undo it, whoever asks: a lock-follows installed before it
//!   learned to say so (below) asks through main's merge-net with no
//!   word of its own, and is stopped here. Who turned it back isn't
//!   weighed: lock-follows and its owner may share a login. The
//!   refusal names no command that marks it ready: a session that
//!   reads it would run one, and undo a person's stop.
//! - GitHub shows another commit as its head than the one asked of, so
//!   no pull request is marked ready for a commit it doesn't hold.
//! - GitHub doesn't say what it is, so none is marked ready unread.
//! - The asker set `MERGE_NET_LEAVES_DRAFTS`, as lock-follows does. It
//!   asks on a timer, hours after it read its pull request as ready,
//!   and is no writer saying a change is finished, so turning its pull
//!   request to a draft still stops its merge.
//!
//! A draft is judged twice: where the head's own steps are read, so a
//! held one is refused before anything builds, and again as the yes is
//! said, since a weighing takes minutes and its owner may have pushed,
//! written "do not merge" or turned it back meanwhile. GitHub's answer
//! is one read, so its parts are of one moment. Where no pull request
//! is found at the commit by then, since it was pushed to or closed,
//! no yes is said either: the ask began as one to merge that draft.
//!
//! A fenced asker's `gh` may be refused the call that marks a draft
//! ready. The yes is then withheld, with why and the step that marks
//! it.

use std::process::ExitCode;

use serde_json::Value;

use crate::pulls::{self, Asked, Pull};
use crate::state::short;

/// The variable that, set to anything, has an ask leave a draft one.
pub const LEAVES: &str = "MERGE_NET_LEAVES_DRAFTS";

/// What `ready` makes of whether a head's pull request is a draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Draft {
    /// No pull request is found at the commit: none, or one whose head
    /// is another commit.
    No,
    /// A pull request at the commit, by its number, that is no draft.
    Ready(u64),
    /// One, by its number, that this ask marks ready for review as it
    /// says its yes.
    Lifts(u64),
    /// One left a draft, with why it goes no further toward main.
    Held(String),
}

/// The words that, in a draft's title or body, say it isn't to merge,
/// as [`plain`] leaves them.
const NOT_TO_MERGE: [&str; 7] = [
    "do not merge",
    "don't merge",
    "dont merge",
    "not to merge",
    "not to be merged",
    "do not land",
    "don't land",
];

/// The words that say so in a draft's title alone, as [`plain`] leaves
/// them. In a body they are ordinary prose, and a round on 8 December
/// found them holding drafts that only spoke of other work.
const IN_A_TITLE: [&str; 3] = ["wip", "work in progress", "not to land"];

/// `described` in lower case, each run of anything but letters, digits
/// and an apostrophe within a word one space: what a mark reads as
/// however it is wrapped, set in emphasis, put in quotes or joined by
/// dashes.
fn plain(described: &str) -> String {
    let lower: Vec<char> = described
        .to_lowercase()
        .replace('\u{2019}', "'")
        .chars()
        .collect();
    let within = |at: usize| {
        let lettered = |at: Option<usize>| {
            at.and_then(|at| lower.get(at))
                .is_some_and(|c| c.is_alphanumeric())
        };
        lettered(at.checked_sub(1)) && lettered(at.checked_add(1))
    };
    let spaced: String = lower
        .iter()
        .enumerate()
        .map(|(at, &c)| {
            if c.is_alphanumeric() || (c == '\'' && within(at)) {
                c
            } else {
                ' '
            }
        })
        .collect();
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The words of `described`, a pull request's title on its first line
/// and its body after, that say it isn't to merge, if any do, as whole
/// words, with which of the two holds them.
fn held_by(described: &str) -> Option<(&'static str, &'static str)> {
    let spaced = |text: &str| format!(" {} ", plain(text));
    let says = |text: &str, words: &str| text.contains(&format!(" {words} "));
    let whole = spaced(described);
    let title = spaced(described.lines().next().unwrap_or_default());
    let titled = |words: &&str| says(&title, words);
    NOT_TO_MERGE
        .into_iter()
        .chain(IN_A_TITLE)
        .find(titled)
        .map(|words| ("title", words))
        .or_else(|| {
            NOT_TO_MERGE
                .into_iter()
                .find(|words| says(&whole, words))
                .map(|words| ("description", words))
        })
}

/// What GitHub says of a pull request as its draft is judged, from
/// one answer.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Seen {
    /// Its title and body, as one text.
    described: String,
    /// Whether it is a draft still.
    draft: bool,
    /// The commit it heads.
    head: String,
    /// Who last turned it back into a draft and when, where anyone
    /// did.
    turned: Option<String>,
}

/// What an ask is made with: the commit asked of, whether the asker
/// has drafts left as they are, and what GitHub says of a pull
/// request.
struct Asks<'a> {
    commit: &'a str,
    leaves: bool,
    seen: &'a dyn Fn(&Pull) -> Result<Seen, String>,
}

/// What becomes of the draft `pull` at an ask to merge it: marked
/// ready as the yes is said, unless one of the five cases this file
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
    let asked = short(asks.commit);
    let elsewhere = |head: &str| {
        Draft::Held(format!(
            "#{number} is a draft whose head on GitHub is {head}, not {asked}, the commit \
             asked of, so merge-net leaves it one; if {head} is a later push, ask \
             merge-net ready of it from a tree that holds it, and if {asked} is yet to be \
             pushed, push it and {again}",
            head = short(head)
        ))
    };
    if pull.head != asks.commit {
        return elsewhere(&pull.head);
    }
    let seen = match (asks.seen)(pull) {
        Ok(seen) => seen,
        Err(why) => {
            return Draft::Held(format!(
                "#{number} is a draft, and GitHub couldn't be asked what it holds, whether \
                 it was turned back or whether its description says it isn't to merge, so \
                 it is left one: {why}; {again}"
            ));
        }
    };
    if !seen.draft {
        // Marked ready and pushed to since it was listed, it is no
        // longer the commit's.
        return if seen.head == asks.commit {
            Draft::Ready(number)
        } else {
            Draft::No
        };
    }
    if seen.head != asks.commit {
        return elsewhere(&seen.head);
    }
    if let Some(turned) = seen.turned {
        return Draft::Held(format!(
            "#{number} was turned back into a draft {turned}, which is how a person stops \
             a change, so merge-net leaves it one and an ask to merge doesn't undo that; \
             once whoever turned it back has marked it ready for review again, {again}"
        ));
    }
    match held_by(&seen.described) {
        Some((place, words)) => Draft::Held(format!(
            "#{number} is a draft whose {place} says \"{words}\", so merge-net leaves it \
             one and doesn't say it may merge; take those words out once it may, then {again}"
        )),
        None => Draft::Lifts(number),
    }
}

/// What `ready` says where GitHub couldn't be asked, for `why`, whether
/// the head's pull request is a draft, as its own steps are read. As
/// the yes is said the same failure refuses, in other words
/// ([`Lift::then`]).
pub fn unasked(why: &str) -> String {
    format!(
        "GitHub couldn't be asked whether the head's pull request is a draft, so that isn't \
         said here; GitHub merges no draft all the same: {why}"
    )
}

/// What GitHub is asked of a pull request, in one query: its title,
/// body, draft state and head, and the last time it was turned back
/// into a draft.
const SEEN: &str = "query($owner: String!, $name: String!, $number: Int!) { \
    repository(owner: $owner, name: $name) { pullRequest(number: $number) { \
    title body isDraft headRefOid \
    timelineItems(itemTypes: [CONVERT_TO_DRAFT_EVENT], last: 1) { \
    nodes { ... on ConvertToDraftEvent { createdAt actor { login } } } } } } }";

/// What `gh` is asked to see the pull request `number` of the
/// repository `slug` ([`SEEN`]).
fn view(slug: &str, number: u64) -> Result<Vec<String>, String> {
    let (owner, name) = slug
        .split_once('/')
        .ok_or_else(|| format!("origin names no repository of GitHub's: {slug}"))?;
    Ok(vec![
        "api".to_owned(),
        "graphql".to_owned(),
        "-f".to_owned(),
        format!("query={SEEN}"),
        "-f".to_owned(),
        format!("owner={owner}"),
        "-f".to_owned(),
        format!("name={name}"),
        "-F".to_owned(),
        format!("number={number}"),
    ])
}

/// What GitHub's `answer` to [`SEEN`] says of the pull request; `Err`
/// where any part of it is missing, a body that is no text among
/// them, so nothing unread is taken as said. GitHub gives a pull
/// request with no description an empty body, never none.
fn seen(answer: &str) -> Result<Seen, String> {
    let answer: Value = serde_json::from_str(answer)
        .map_err(|error| format!("GitHub's answer couldn't be read: {error}"))?;
    let pull = &answer["data"]["repository"]["pullRequest"];
    let (Some(title), Some(body), Some(draft), Some(head), Some(turns)) = (
        pull["title"].as_str(),
        pull["body"].as_str(),
        pull["isDraft"].as_bool(),
        pull["headRefOid"].as_str(),
        pull["timelineItems"]["nodes"].as_array(),
    ) else {
        return Err(
            "GitHub's answer lacked the pull request's title, body, draft state, head or \
             whether it was turned back into a draft"
                .to_owned(),
        );
    };
    let turned = turns.last().map(|turn| {
        let who = turn["actor"]["login"].as_str().unwrap_or("someone");
        let when = turn["createdAt"]
            .as_str()
            .unwrap_or("a time GitHub didn't give");
        format!("by {who} at {when}")
    });
    Ok(Seen {
        described: format!("{title}\n{body}"),
        draft,
        head: head.to_owned(),
        turned,
    })
}

/// What `gh` is asked to mark the pull request `number` of the
/// repository `slug` ready for review.
fn mark<'a>(slug: &'a str, number: &'a str) -> [&'a str; 5] {
    ["pr", "ready", number, "--repo", slug]
}

/// Whether `commit`'s pull request is a draft, and what this ask makes
/// of one (`of`); `Err` with why when GitHub can't say whether it is.
/// The pull request is the one a review's findings
/// are read by (`pulls::of_head`): asked by the tree's `branch` alone,
/// `ready` asked of another change's head said this branch's draft of
/// it, and from a tree on no branch said none.
pub fn asked(branch: &str, commit: &str) -> Result<Draft, String> {
    let (slug, asked) = pulls::of_head(branch, commit);
    let asks = Asks {
        commit,
        leaves: std::env::var_os(LEAVES).is_some(),
        seen: &|pull| {
            let view = view(&slug, pull.number)?;
            let view: Vec<&str> = view.iter().map(String::as_str).collect();
            seen(&pulls::gh(&view)?)
        },
    };
    as_draft(asked, &asks)
}

/// What [`asked`] makes of what GitHub was `asked` of the commit.
fn as_draft(asked: Asked, asks: &Asks) -> Result<Draft, String> {
    match asked {
        Ok(Some(pull)) => match pull.draft {
            Some(true) => Ok(of(&pull, asks)),
            Some(false) if pull.head == asks.commit => Ok(Draft::Ready(pull.number)),
            // The tree's branch has one, ready at another commit.
            Some(false) => Ok(Draft::No),
            // Taken as no draft, it passed one with no word.
            None => Err(format!(
                "GitHub's answer gave #{} no draft state that reads",
                pull.number
            )),
        },
        Ok(None) => Ok(Draft::No),
        Err(why) => Err(why),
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

/// That an ask went through the lift's step on its way to a yes: its
/// pull request was no draft where GitHub said, or was one this ask
/// marked ready. Where GitHub couldn't say whether it is a draft the
/// ask goes on, told so (`own.rs`), and GitHub merges no draft all the
/// same. Saying a yes takes one (`stands::merges`), and only
/// [`Lift::then`] makes one, so no yes is said past the step.
#[derive(Debug)]
pub struct Marked(());

/// The draft an ask marks ready for review as it says its yes, where
/// the head's pull request is one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lift(pub Option<u64>);

impl Lift {
    /// What `say`, which says the yes, answers once the draft, judged
    /// again as `own` reads it, is marked ready; a refusal, and no
    /// yes, where it is now left one or GitHub didn't mark it.
    pub fn then(self, own: &dyn super::own::Own, say: &dyn Fn(Marked) -> ExitCode) -> ExitCode {
        let tell = |said: &str| eprintln!("merge-net: {said}");
        self.then_with(own, &lift, &tell, say)
    }

    /// [`Lift::then`], marking with `lift` and telling with `tell`.
    fn then_with(
        self,
        own: &dyn super::own::Own,
        lift: &dyn Fn(u64) -> Result<String, String>,
        tell: &dyn Fn(&str),
        say: &dyn Fn(Marked) -> ExitCode,
    ) -> ExitCode {
        let Some(number) = self.0 else {
            return say(Marked(()));
        };
        let still = match own.drafted() {
            // Marked ready by another hand while this weighed.
            Ok(Draft::Ready(now)) if now == number => return say(Marked(())),
            Ok(Draft::Lifts(now)) if now == number => Ok(()),
            Ok(Draft::Ready(now) | Draft::Lifts(now)) => Err(format!(
                "the commit asked of was #{number}'s head and is now #{now}'s, so neither \
                 is marked ready; ask merge-net ready again"
            )),
            // Read as marked ready, a draft pushed to from the asking
            // tree while this weighed was told yes, unmarked.
            Ok(Draft::No) => Err(format!(
                "#{number} was a draft at the commit asked of, and no pull request is found \
                 at it now: it was pushed to or closed while this ask weighed, so it isn't \
                 marked ready and no yes is said; if it was pushed to, ask merge-net ready \
                 of the head it has now"
            )),
            Ok(Draft::Held(said)) => Err(said),
            // Nothing was learnt of the draft, so no no is written
            // over a yes GitHub holds on its head.
            Err(why) => Err(super::stands::unjudged(format!(
                "#{number} is a draft, and it couldn't be read again before it was marked \
                 ready, so it is left one: {why}; ask merge-net ready again"
            ))),
        };
        match still.and_then(|()| lift(number)) {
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
mod tests;
