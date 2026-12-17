//! Whether a VM test's pass kept at an earlier commit of the same
//! change stands at the head: the seams it is asked through, which
//! let no such pass stand yet.

use std::path::Path;

use serde_json::Value;

use super::{Timed, Uncarried, stopped_within};
use crate::earlier::same::same_change;
use crate::gated::Named;
use crate::ready::merged::builds_here;

/// The derivation of each test asked of at an earlier commit, then of
/// each at the head.
pub(super) type Built = (Vec<String>, Vec<String>);

/// What says whether a pass kept before the head stands at it.
pub(super) struct Asks<'a> {
    /// The earlier commits of the head's change, newest first, asked
    /// for only once a test is owed at the head.
    pub earlier: &'a dyn Fn() -> Vec<String>,
    /// Each record of what passed at a commit.
    pub kept: &'a dyn Fn(&str) -> Vec<String>,
    /// How nix builds the tests named at an earlier commit and at the
    /// head, or why it didn't say.
    pub built: &'a dyn Fn(&str, &[&str]) -> Result<Built, Uncarried>,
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
    let _ = (head, records, list);
    let _ = (asks.earlier, asks.kept, asks.built, asks.say);
    Ok(named.clone())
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
/// `revs`, of the checkout at `top`, as `nix` says.
pub(super) fn built_by(
    nix: Timed,
    top: &str,
    revs: (&str, &str),
    tests: &[&str],
) -> Result<Built, Uncarried> {
    let _ = (nix, top, revs, tests);
    Ok((Vec::new(), Vec::new()))
}
