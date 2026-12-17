//! Whether a VM test's pass kept at an earlier commit of the same
//! change stands at the head.
//!
//! `ready` asked for each VM test's pass at the head alone: round 2
//! of #8124 found a pass at an earlier commit read for a rebased
//! head, whose tests never ran on what merged. On 17 December a
//! change whose two VM tests had passed whole took main in, as
//! `ready` told it to once main's list named more tests for its
//! files (#13742), and both ran whole again, 45 minutes, with nix
//! never asked whether main had moved what either is built from.
//!
//! Nix says exactly what a VM test is built from (`carried.rs`). A
//! test whose derivation at the head is the very one at an earlier
//! commit is the same build, so its pass there is a pass of what the
//! head builds, and stands. Where they differ it doesn't, and the
//! test is owed at the head, as it is where nix refuses to say or
//! gives fewer derivations than it was asked for. A nix that was
//! stopped, killed or never ran says nothing of the tests: each it
//! was asked of stays owed, nix is asked of no commit after it, and
//! what it left to do is said last, after the refusal that names
//! every test still owed. The no that ends on learnt nothing of the
//! head only where nix's silence is all it stands on: a test no
//! earlier commit keeps a pass of, or one whose pass doesn't stand,
//! is owed whatever nix says next, and that no judges the head.
//!
//! A kept line is a pass by more than the derivation. A whole check's
//! line may be a failure main's quarantine list excused when it was
//! kept (`passes.rs`), so a pass stands only for a test that list
//! names no subtest of, at the earlier commit's base on main, that it
//! doesn't name now. That reads the list at two commits and not at
//! each main between them, so an entry laid and lifted between the
//! two is not seen. A pass by subtests was made by the subtests'
//! runner as that commit held it, which the whole check's derivation
//! doesn't hold.
//!
//! Only a test with no pass at the head is asked of, one main's
//! quarantine list names whole aside, which holds nothing. Each is
//! asked of once, at the earlier commit whose record was written
//! last among those that keep its pass, which need not be the newest
//! commit: its whole check where `needs` named it whole, and subtests
//! of it too where it named those. A pass at another commit is not
//! looked for once that one doesn't stand, which costs a run and
//! never a merge. The earlier commits are those a `needs` answer is
//! carried from (`carried_of` in `main.rs`), among the commits a
//! record was kept for in the last day, so another change's pass is
//! never read, whatever nix would say of it. A commit nix-offload
//! replayed the change as is read as any other of them.
//!
//! What asks git, the records and nix of this machine is `here.rs`,
//! and what nix said is kept by `kept.rs`.

use std::path::Path;

use serde_json::Value;

use super::{Timed, Uncarried, at_both, cut, memory_to, moved, parts};
use crate::earlier::same::same_change;
use crate::gated::Named;
use crate::quarantine::subtests_of;
use crate::ready::passes::{owed, passed_some, passed_whole};
use crate::state::short;

pub(super) mod here;
pub(super) mod kept;

pub use here::each_passed;

/// The derivation of each test asked of at an earlier commit, then of
/// each at the head, in the tests' order.
pub(super) type Built = (Vec<String>, Vec<String>);

/// What says how nix builds the tests named at an earlier commit and
/// at the head, a derivation for each at both, or why it didn't say.
pub(super) type Builds<'a> = &'a dyn Fn(&str, &[&str]) -> Result<Built, Uncarried>;

/// What says main's quarantine list as the base of an earlier commit
/// held it, or why it didn't read.
pub(super) type Listed<'a> = &'a dyn Fn(&str) -> Result<Value, String>;

/// What says whether a pass kept before the head stands at it.
pub(super) struct Asks<'a> {
    /// The earlier commits of the head's change, the one whose record
    /// was written last first, asked for only once a test is owed at
    /// the head.
    pub earlier: &'a dyn Fn() -> Vec<String>,
    /// Each record of what passed at a commit.
    pub kept: &'a dyn Fn(&str) -> Vec<String>,
    /// Main's quarantine list as the base of an earlier commit held
    /// it.
    pub listed: Listed<'a>,
    /// How nix builds the tests named at an earlier commit and at the
    /// head.
    pub built: Builds<'a>,
    /// Says a line to whoever asked.
    pub say: &'a dyn Fn(&str),
}

/// What [`left`] makes of the tests `needs` named.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Left {
    /// Those that still want a pass at the head.
    pub named: Named,
    /// What a nix that said nothing of an earlier pass left to do:
    /// said last, after the refusal, and the no it ends on judges
    /// nothing of the head.
    pub unsaid: Option<String>,
    /// Where nix left that unsaid, whether a test is owed that its
    /// silence doesn't explain, so the no judges the head all the
    /// same: one no earlier commit keeps a pass of, or one asked of
    /// before it whose pass doesn't stand.
    pub debt: bool,
}

/// The tests of `named` that still want a pass at `head`, whose own
/// `records` and main's quarantine `list` leave some owed: `named`
/// less each whose pass at an earlier commit stands, saying which way
/// each asked of went. Where nix said nothing of some, those stay
/// owed with each not yet asked of, and what it left to do is given
/// beside them, with whether a test is owed besides.
pub(super) fn left(
    head: &str,
    named: &Named,
    records: &[String],
    list: &Value,
    asks: &Asks,
) -> Left {
    let owed = owed(named, records, list);
    let (mut whole, mut subtests) = (owed.whole, owed.subtests);
    let mut left = Left {
        named: named.clone(),
        unsaid: None,
        debt: false,
    };
    if whole.is_empty() && subtests.is_empty() {
        return left;
    }
    let mut debt = false;
    for earlier in (asks.earlier)() {
        if whole.is_empty() && subtests.is_empty() {
            break;
        }
        if earlier == head {
            continue;
        }
        let theirs = (asks.kept)(&earlier);
        let wholly = |test: &String| theirs.iter().any(|record| passed_whole(record, test));
        let partly = |test: &String| theirs.iter().any(|record| passed_some(record, test));
        // A test is asked of at the first commit that keeps its pass,
        // and of no commit after it.
        let (as_whole, others): (Vec<_>, Vec<_>) = whole.into_iter().partition(wholly);
        whole = others;
        let either = |test: &String| wholly(test) || partly(test);
        let (by_part, others): (Vec<_>, Vec<_>) = subtests.into_iter().partition(either);
        subtests = others;
        let passed = as_whole.iter().chain(&by_part);
        let mut tests: Vec<&str> = passed.map(String::as_str).collect();
        tests.sort_unstable();
        tests.dedup();
        // Once nix said nothing, a commit's tests are only taken from
        // those no commit keeps a pass of.
        if tests.is_empty() || left.unsaid.is_some() {
            continue;
        }
        let standing = match stands((head, &earlier), &tests, list, asks) {
            Ok(standing) => standing,
            Err(unsaid) => {
                left.unsaid = Some(unsaid);
                continue;
            }
        };
        debt |= standing.len() < tests.len();
        let stood = |kept: &[String], test: &String| {
            kept.contains(test) && standing.contains(&test.as_str())
        };
        left.named.whole.retain(|test| !stood(&as_whole, test));
        left.named.subtests.retain(|test| !stood(&by_part, test));
    }
    left.debt = left.unsaid.is_some() && (debt || !whole.is_empty() || !subtests.is_empty());
    left
}

/// What every line about an earlier commit calls it.
const CHANGE: &str = "an earlier commit of the same change";

/// Those of `tests`, each passed at the earlier commit `at.1`, whose
/// pass there stands at the head `at.0`: the ones nix builds at both
/// as one derivation and whose pass main's quarantine `list` excused
/// no failure of ([`unexcused`]), saying which stand and which don't,
/// and why where nix refused to say. Where nix said nothing of them,
/// what that leaves to do.
fn stands<'a>(
    at: (&str, &str),
    tests: &[&'a str],
    list: &Value,
    asks: &Asks,
) -> Result<Vec<&'a str>, String> {
    let (head, earlier) = at;
    let (at, before, names) = (short(head), short(earlier), tests.join(", "));
    let unknown = |why: &str| {
        format!("whether the pass of {names} kept at {before} stands at {at} isn't known: {why}")
    };
    let (there, here) = match (asks.built)(earlier, tests) {
        Ok(built) => built,
        Err(unsaid) if unsaid.again => return Err(unknown(&unsaid.why)),
        Err(unsaid) => {
            (asks.say)(&unknown(&unsaid.why));
            return Ok(Vec::new());
        }
    };
    // Only a derivation for each test at both commits says how each
    // is built: a test a shorter answer leaves out is not built alike.
    if there.len() != tests.len() || here.len() != tests.len() {
        (asks.say)(&unknown(
            "nix gave no derivation for each of them at both commits, so each is owed there",
        ));
        return Ok(Vec::new());
    }
    let apart = moved(tests, &there, &here);
    if !apart.is_empty() {
        (asks.say)(&format!(
            "nix builds {} otherwise at {at} than at {before}, {CHANGE}, so the pass kept \
             there doesn't stand",
            apart.join(", ")
        ));
    }
    let unmoved = |test: &&&str| !apart.contains(test);
    let alike: Vec<&str> = tests.iter().filter(unmoved).copied().collect();
    let same = unexcused(earlier, alike, list, asks);
    if !same.is_empty() {
        (asks.say)(&format!(
            "nix builds {} at {at} as at {before}, {CHANGE}, so the pass kept there stands",
            same.join(", ")
        ));
    }
    Ok(same)
}

/// Those of `alike`, tests the head builds as the commit `earlier`
/// does, whose pass there is no failure main's quarantine list
/// excused: each the list names no subtest of, at that commit's base
/// on main, that `list`, main's as it is now, doesn't name. Why the
/// others don't stand is said, and none stands where the list at that
/// base doesn't read.
fn unexcused<'a>(earlier: &str, alike: Vec<&'a str>, list: &Value, asks: &Asks) -> Vec<&'a str> {
    if alike.is_empty() {
        return alike;
    }
    let before = short(earlier);
    let then = match (asks.listed)(earlier) {
        Ok(then) => then,
        Err(why) => {
            (asks.say)(&format!(
                "whether the pass of {} kept at {before}, {CHANGE}, is a failure main's \
                 quarantine list excused there isn't known, so it doesn't stand: {why}",
                alike.join(", ")
            ));
            return Vec::new();
        }
    };
    let lifted = |test: &&str| !subtests_of(&then, test).is_subset(&subtests_of(list, test));
    let (lifted, same): (Vec<&str>, Vec<&str>) = alike.into_iter().partition(lifted);
    if !lifted.is_empty() {
        (asks.say)(&format!(
            "main's quarantine list named subtests of {} at the base of {before}, {CHANGE}, \
             that it names no longer, and the pass kept there may be a failure in those, \
             excused then, so it doesn't stand",
            lifted.join(", ")
        ));
    }
    same
}

/// The earlier commits of the change the head `of.0` holds on the
/// main `of.1`, the files `of.2`, in the repo at `repo`, among the
/// `recent` commits a record was kept for, in their order: those a
/// `needs` answer is carried from (`carried_of` in `main.rs`).
pub(super) fn earlier_in(
    repo: &Path,
    of: (&str, &str, &[String]),
    recent: &[String],
) -> Vec<String> {
    let (head, main, files) = of;
    let found = same_change(repo, head, main, files, recent, crate::gits::patch_id);
    crate::carried_of(repo, main, head, found)
}

/// How nix builds `tests` at an earlier commit and at the head,
/// `revs`, of the checkout at `top`, as `nix` says: both asked at
/// once, no more nix together than the machine has room for, as at
/// the merge. One that says nothing leaves asking again, or a pass
/// of each test at the head, which asks nix nothing.
pub(super) fn built_by(
    nix: Timed,
    top: &str,
    revs: (&str, &str),
    tests: &[&str],
) -> Result<Built, Uncarried> {
    let (at_once, _) = parts::at_once_with(memory_to(cut(tests)[0].len()));
    let or = format!(
        ", or pass each VM test at {}, which asks nix nothing",
        short(revs.1)
    );
    at_both(nix, top, revs, tests, (at_once, &or))
}
