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
//! test is owed at the head, as it is where nix refuses to say. A nix
//! that was stopped, killed or never ran says nothing of the tests,
//! so the ask is made again, and that ends it.
//!
//! Only a test with no pass at the head is asked of, one main's
//! quarantine list names whole aside, which holds nothing. Each is
//! asked of once, at the newest earlier commit that keeps its pass:
//! its whole check where `needs` named it whole, and subtests of it
//! too where it named those. A pass at an older commit is not looked
//! for once the newest doesn't stand, which costs a run and never a
//! merge. The earlier commits are those a `needs` answer is carried
//! from (`carried_of` in `main.rs`), among the commits a record was
//! kept for in the last day, so another change's pass is never read,
//! whatever nix would say of it. A commit nix-offload replayed the
//! change as is read as any other of them. A machine that builds none
//! of its own checks asks nix nothing, as it weighs no merge
//! (`merged.rs`), and no earlier pass stands there.

use std::path::Path;

use serde_json::Value;

use super::{Timed, Uncarried, at_both, cut, memory_to, moved, parts, stopped_within};
use crate::earlier::same::same_change;
use crate::gated::Named;
use crate::ready::merged::builds_here;
use crate::ready::passes::{owed, passed_some, passed_whole};
use crate::state::short;

/// The derivation of each test asked of at an earlier commit, then of
/// each at the head.
pub(super) type Built = (Vec<String>, Vec<String>);

/// What says how nix builds the tests named at an earlier commit and
/// at the head, or why it didn't say.
pub(super) type Builds<'a> = &'a dyn Fn(&str, &[&str]) -> Result<Built, Uncarried>;

/// What says whether a pass kept before the head stands at it.
pub(super) struct Asks<'a> {
    /// The earlier commits of the head's change, newest first, asked
    /// for only once a test is owed at the head.
    pub earlier: &'a dyn Fn() -> Vec<String>,
    /// Each record of what passed at a commit.
    pub kept: &'a dyn Fn(&str) -> Vec<String>,
    /// How nix builds the tests named at an earlier commit and at the
    /// head.
    pub built: Builds<'a>,
    /// Says a line to whoever asked.
    pub say: &'a dyn Fn(&str),
}

/// The tests of `named` that still want a pass at `head`, whose own
/// `records` and main's quarantine `list` leave some owed: `named`
/// less each whose pass at an earlier commit stands, saying which way
/// each asked of went. Where nix said nothing of them, what it left
/// to do, which ends the ask.
pub(super) fn left(
    head: &str,
    named: &Named,
    records: &[String],
    list: &Value,
    asks: &Asks,
) -> Result<Named, String> {
    let owed = owed(named, records, list);
    let (mut whole, mut subtests) = (owed.whole, owed.subtests);
    let mut left = named.clone();
    if whole.is_empty() && subtests.is_empty() {
        return Ok(left);
    }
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
        if tests.is_empty() {
            continue;
        }
        let standing = stands(head, &earlier, &tests, asks)?;
        let stood = |kept: &[String], test: &String| {
            kept.contains(test) && standing.contains(&test.as_str())
        };
        left.whole.retain(|test| !stood(&as_whole, test));
        left.subtests.retain(|test| !stood(&by_part, test));
    }
    Ok(left)
}

/// Those of `tests`, each passed at `earlier`, whose pass there
/// stands at `head`: the ones nix builds at both as one derivation,
/// saying which stand and which don't, and why where nix refused to
/// say. Where nix said nothing of them, what that leaves to do.
fn stands<'a>(
    head: &str,
    earlier: &str,
    tests: &[&'a str],
    asks: &Asks,
) -> Result<Vec<&'a str>, String> {
    let (at, before, names) = (short(head), short(earlier), tests.join(", "));
    let change = "an earlier commit of the same change";
    (asks.say)(&format!(
        "asking nix, here, for the derivations of {names} at {at} and at {before}, {change} \
         that keeps a pass of each"
    ));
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
    let apart = moved(tests, &there, &here);
    let unmoved = |test: &&&str| !apart.contains(test);
    let same: Vec<&str> = tests.iter().filter(unmoved).copied().collect();
    if !same.is_empty() {
        (asks.say)(&format!(
            "nix builds {} at {at} as at {before}, {change}, so the pass kept there stands",
            same.join(", ")
        ));
    }
    if !apart.is_empty() {
        (asks.say)(&format!(
            "nix builds {} otherwise at {at} than at {before}, {change}, so the pass kept \
             there doesn't stand",
            apart.join(", ")
        ));
    }
    Ok(same)
}

/// As [`left`], of the head `of.0` whose change on the main `of.1` is
/// the files `of.2`: git says its earlier commits among those a
/// record was kept for in the last day, nix-offload's records and
/// those brought say what passed at each, and nix how each test is
/// built. A machine that builds none of its own checks asks nix
/// nothing, as it weighs no merge (`merged.rs`), so no earlier pass
/// stands there.
pub fn left_at(
    of: (&str, &str, &[String]),
    named: &Named,
    records: &[String],
    list: &Value,
) -> Result<Named, String> {
    if !builds_here() {
        return Ok(named.clone());
    }
    let head = of.0;
    let earlier = || earlier_in(Path::new("."), of, &crate::ready::recent_records());
    let kept = |commit: &str| vec![crate::ready::record(commit)];
    let built = |earlier: &str, tests: &[&str]| {
        let top = crate::git(&["rev-parse", "--show-toplevel"]).map_err(Uncarried::owed)?;
        built_by(&stopped_within, &top, (earlier, head), tests)
    };
    let asks = Asks {
        earlier: &earlier,
        kept: &kept,
        built: &built,
        say: &|said| eprintln!("merge-net: {said}"),
    };
    left(head, named, records, list, &asks)
}

/// The earlier commits of the change the head `of.0` holds on the
/// main `of.1`, the files `of.2`, in the repo at `repo`, among the
/// `recent` commits a record was kept for, newest first: those a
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
