//! What the VM tests `needs` named came to at a head, asked of this
//! machine: its git, the records kept here and brought, and nix.
//!
//! The asks were closures made where `ready` holds the tests to a
//! pass (`passes.rs`) and where an earlier pass is weighed, and no
//! case reached either: with every case passing, an earlier pass
//! could be made to stand unasked, nix asked of the head twice, or
//! the machine that asks none changed. They are made here from what
//! a case can hand in, a repository, two folders and a nix, so the
//! cases drive what `ready` runs.
//!
//! Nix is asked only on a machine that builds its own checks, as it
//! is of a head's VM tests at the merge (`overlap.rs`): an evaluation
//! of VM tests holds a gigabyte a test, and elsewhere evaluation
//! leaves the machine (`docs/delivery.md`). The gate was the checks'
//! system alone, while every line said of it named the other. Where
//! nix isn't asked, an earlier pass that might have stood is said,
//! with where it can be asked: dropped without a word, a refusal
//! that says such a pass counts read as one that had weighed it.
//!
//! A nix that said nothing of an earlier pass ended the ask before
//! any test was named, so a writer waited out its limit to be told
//! less than the refusal said at once, and the no was a judged one,
//! written over a yes the host held on the head. The refusal is said
//! first, then what nix left to do, and the no is marked as one that
//! learnt nothing (`stands.rs`), unless a test is owed that nix's
//! silence doesn't explain: that debt is judged.

use std::path::Path;

use serde_json::Value;

use super::super::{Cause, Timed, Uncarried};
use super::{Asks, Built, Left, built_by, earlier_in, kept, left};
use crate::gated::{Heard, Named};
use crate::quarantine;
use crate::ready::merged::{builds_here, stopped_within};
use crate::ready::overlap::builds_itself;
use crate::ready::passes::{Tests, brought, held};
use crate::ready::{recent_in, record_in, record_of};
use crate::state::{State, short};

/// The machine the tests are asked of.
pub(in crate::ready::carried) struct Here<'a> {
    /// The repository the head is in.
    pub repo: &'a Path,
    /// The folder nix-offload keeps what passed at each commit in,
    /// where the account has one.
    pub own: Option<&'a Path>,
    /// The net's state folder.
    pub root: &'a Path,
    /// Nix, told how many seconds it may take.
    pub nix: Timed<'a>,
    /// Why nix isn't asked on this machine, where it isn't.
    pub unasked: Option<&'a str>,
    /// Says a line to whoever asked.
    pub say: &'a dyn Fn(&str),
    /// Marks the no this ask ends on as one that learnt nothing of
    /// the head.
    pub unjudged: &'a dyn Fn(),
}

/// What is said where nix isn't asked of an earlier pass, after the
/// pass it is about.
const UNASKED: &str = "this machine doesn't build its own checks, so nix isn't asked here; ask \
                       merge-net ready of that head on a machine that does, or pass each VM \
                       test there";

/// Why nix isn't asked of an earlier pass on a machine that builds
/// the checks' `system` or not, and `itself` its own checks or not:
/// nothing where it does both.
pub(in crate::ready::carried) fn unasked(system: bool, itself: bool) -> Option<&'static str> {
    (!(system && itself)).then_some(UNASKED)
}

/// What the VM tests the `heard` needs named for the head `of.0`,
/// whose change on the main `of.1` is the files `of.2`, came to at
/// it, here or brought from another machine, saying why where a pass
/// is owed (`passes::held`).
pub fn each_passed(of: (&str, &str, &[String]), heard: &Heard) -> Tests {
    let root = State::from_env().root;
    // Main's list, as `needs` reads it, so a branch can't excuse itself.
    let list = quarantine::at(&crate::git, of.1).unwrap_or_else(|why| {
        eprintln!("merge-net: main's quarantine list doesn't read, so none is excused: {why}");
        Value::Null
    });
    let own = record_of("");
    let here = Here {
        repo: Path::new("."),
        own: own.as_deref(),
        root: &root,
        nix: &stopped_within,
        unasked: unasked(builds_here(), builds_itself()),
        say: &|said| eprintln!("merge-net: {said}"),
        unjudged: &|| crate::ready::stands::unjudged(()),
    };
    passed_by(&here, of, heard, &list)
}

/// As [`each_passed`], asked of the machine `here` with main's
/// quarantine `list`. Needs may have been asked at an earlier commit
/// of the same change, whose names stand; a pass there ran another
/// tree, and counts only for a test [`left`] takes from those named.
/// Where nix said nothing of such a pass, that is said after the
/// refusal, and the no judges nothing unless a test is owed besides.
pub(in crate::ready::carried) fn passed_by(
    here: &Here,
    of: (&str, &str, &[String]),
    heard: &Heard,
    list: &Value,
) -> Tests {
    let commit = of.0;
    // The commit's record holds what was brought beside this machine's own.
    let kept = |commit: &str| {
        let own = here.own.map(|own| own.join(commit));
        vec![record_in(own.as_deref(), here.root, commit)]
    };
    let records = kept(commit);
    let named = heard.named.as_ref();
    let left = named.map(|named| left_by(here, of, (named, &records), list, &kept));
    let wanted = left.as_ref().map(|left| &left.named);
    let tests = held(commit, wanted, &records, list, here.root).unwrap_or_else(|said| {
        (here.say)(&said);
        Tests::Owed
    });
    if let Some(left) = left
        && let Some(unsaid) = left.unsaid
    {
        (here.say)(&unsaid);
        if !left.debt {
            (here.unjudged)();
        }
    }
    tests
}

/// [`left`], of the head `of.0` whose change on the main `of.1` is
/// the files `of.2`, which keeps the `records` in `named.1` of the
/// tests `named.0`: git says its earlier commits among those a record
/// was kept for in the last day, `kept` what passed at each, git
/// main's quarantine list at each one's base, and [`built_here`] how
/// each test is built.
fn left_by(
    here: &Here,
    of: (&str, &str, &[String]),
    named: (&Named, &[String]),
    list: &Value,
    kept: &dyn Fn(&str) -> Vec<String>,
) -> Left {
    let (head, main, _) = of;
    let git = |asked: &[&str]| crate::git_at(here.repo, asked);
    let earlier = || {
        let brought = brought(here.root, "");
        let folders: Vec<&Path> = here.own.into_iter().chain([brought.as_path()]).collect();
        earlier_in(here.repo, of, &recent_in(&folders))
    };
    let listed = |earlier: &str| -> Result<Value, String> {
        let base = git(&["merge-base", main, earlier])?;
        // A base that holds no list excused nothing.
        Ok(quarantine_list::read(&git, &base)?.map_or(Value::Null, Value::Array))
    };
    let built = |earlier: &str, tests: &[&str]| built_here(here, (earlier, head), tests);
    let asks = Asks {
        earlier: &earlier,
        kept,
        listed: &listed,
        built: &built,
        say: here.say,
    };
    left(head, named.0, named.1, list, &asks)
}

/// How nix builds `tests` at the earlier commit `revs.0` and at the
/// head `revs.1`, on a machine that asks it: as it said when asked
/// before, where that is kept (`kept.rs`), and else as it says now,
/// which is kept. A machine that asks it nothing reads nothing kept
/// either, so it counts no earlier pass.
fn built_here(here: &Here, revs: (&str, &str), tests: &[&str]) -> Result<Built, Uncarried> {
    if let Some(why) = here.unasked {
        return Err(Cause::BuildsNone.turns(why.to_owned()));
    }
    if let Some(built) = kept::read(here.root, revs, tests) {
        return Ok(built);
    }
    let (earlier, head) = revs;
    let names = tests.join(", ");
    (here.say)(&format!(
        "asking nix, here, for the derivations of {names} at {} and at {}, an earlier commit \
         of the same change that keeps a pass of each",
        short(head),
        short(earlier)
    ));
    let top = crate::git_at(here.repo, &["rev-parse", "--show-toplevel"]);
    let built = built_by(here.nix, &top.map_err(Uncarried::owed)?, revs, tests)?;
    if let Err(why) = kept::keep(here.root, revs, tests, &built) {
        (here.say)(&format!(
            "what nix said of {names} at {} wasn't kept, so the next ask of that head asks \
             nix again: {why}",
            short(head)
        ));
    }
    Ok(built)
}
