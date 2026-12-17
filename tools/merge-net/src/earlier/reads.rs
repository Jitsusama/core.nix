//! What `needs` reads of an earlier commit of a head's change: whose
//! run names what moved for the head, whether that commit lent the
//! run, and, where it lends its second step and not the run, which
//! file sent `needs` past the lend.

use super::judged;
use crate::ready;
use crate::state::short;

/// What `needs` at a head reads of an earlier commit of its change.
#[derive(Debug, PartialEq, Eq)]
pub enum Pass {
    /// This commit's run speaks for the head as it stands, as `ready`
    /// takes one: main hasn't moved the change's files, or the crates
    /// beside them, since.
    Speaks(String),
    /// This commit lends the head its second step, and its run with
    /// it: the head is read what that run named as moved.
    Lends(String),
    /// This commit lends the head its second step and not its run:
    /// each file main's moves reach that the step isn't lent across,
    /// one at least.
    Withholds(String, Vec<String>),
}

impl Pass {
    /// What `needs` at `head` says where a commit lends it its second
    /// step and not its `needs`: which file main's moves reach that
    /// the step isn't lent across, the first of them and how many
    /// more, so whoever reads a `needs` that evaluates at a head lent
    /// a step knows which file sent it there. The file is one main's
    /// moves reach, not one main moved: the list holds a file of the
    /// change alone that names a path main took away, and code of a
    /// crate the change has a file in. It ends on what its asker can
    /// do: `ready`'s own ask is refused the evaluation, so `needs` is
    /// asked at the head; any other ask goes on to evaluate, and is
    /// told to let it, since an ask stopped to be asked again
    /// evaluates twice.
    pub fn withheld(&self, head: &str, by_ready: bool) -> Option<String> {
        let Self::Withholds(lender, beyond) = self else {
            return None;
        };
        let (first, rest) = beyond.split_first()?;
        let more = match rest.len() {
            0 => String::new(),
            count => format!(" and {count} more"),
        };
        let head = short(head);
        let next = if by_ready {
            format!(
                "what moved is evaluated at {head}, which `ready` never starts: ask \
                 `merge-net needs` at the head, then `ready` again"
            )
        } else {
            format!("this ask evaluates what moved at {head}: let it answer, then ask `ready`")
        };
        Some(format!(
            "merge-net: {head} is lent {lender}'s second step and not its `needs`: what \
             origin's main moved since that head's base reaches {first}{more}, which the \
             step isn't lent across, so {next}",
            lender = short(lender),
            first = ready::plainly(first)
        ))
    }
}

/// What `needs` at `commit` reads of an earlier commit of its change
/// on `main` ([`read`]), so that a rebased head reads what a run that
/// passed already named rather than evaluating again. It says
/// nothing: what is withheld is said by `needs`, and only where it
/// goes on to evaluate or to refuse (`needs.rs`).
pub fn pass(commit: &str, main: &str) -> Option<Pass> {
    let on_main = |base: &str| {
        crate::gits::git()
            .args(["merge-base", "--is-ancestor", base, main])
            .status()
            .is_ok_and(|status| status.success())
    };
    read(&judged(commit, main, &on_main).ok()?.before)
}

/// What `needs` reads for a head judged `before`. The commit whose
/// passed run names what moved is the one that lets the head merge
/// as it stands; or, where main has since moved files of the change,
/// the one whose second step `ready` lends the head across each of
/// them (`ready/writers/lent.rs`): the head's change holds no file
/// that one's doesn't, and what main's moves reach of it is pages
/// and notes the lend already answers for. Main's moves reaching any
/// other file of the change, or code of a crate it has a file in,
/// leave `needs` to be asked of the head, with each such file.
pub(crate) fn read(before: &ready::Before) -> Option<Pass> {
    if let Some(checked) = before.speaker() {
        return Some(Pass::Speaks(checked.to_owned()));
    }
    let ready::Before::Shares(lender, shared) = before else {
        return None;
    };
    let beyond = ready::writers::lent::beyond(lender, shared)?;
    Some(if beyond.is_empty() {
        Pass::Lends(lender.clone())
    } else {
        Pass::Withholds(lender.clone(), beyond)
    })
}
