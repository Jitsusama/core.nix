//! The checks long to build, which a gate evaluates first and begins
//! building while it evaluates the rest.
//!
//! A gate's build began once every ordinary check was evaluated and
//! compared, whichever checks it then built. On 16 December a gate that
//! moved mycelium's crate took 926.4 s, the build 610.9 s of them: it
//! began 315 s in, once 853 checks were evaluated, and the run ended
//! when it did. What that build waited on longest was a handful of
//! checks: in the gates of that day cargo took 373 s at the median to
//! lint the crate, 336 s to type-check it for a Mac and 299 s to build
//! the package, which the cases on niri then wait for. Each of those
//! checks is among the cheapest to evaluate, so a gate knew what they
//! came to minutes before it began them.
//!
//! So the tree names its checks long to build, a line each in
//! `tools/changed-checks/built-first.txt`, and an evaluation the change
//! reaches any of them in takes those first, in chunks of their own,
//! one for each place it evaluates at once. Once they are evaluated a
//! gate compares them with the base's and begins building those that
//! moved, while the rest evaluate; what the rest moved is built by a
//! second build, once they are compared, as every check was. The two
//! builds come to one: it passed where both did, and took from when the
//! first began until both had ended.
//!
//! Only a gate whose base is had before its tree is evaluated begins a
//! build so, since a check is built only where it moved from the base:
//! one whose base is got beside its tree (`beside.rs`) builds as it did.
//! Nothing here changes which checks are built or how a build is
//! judged. The list is a hint, read from the tree as it stands: a name
//! the flake has no check of is passed over, and a tree with no list
//! evaluates and builds as it did.
//!
//! A build once begun is waited for to its end, so a run whose other
//! checks then fail to evaluate ends only once the first build has,
//! as one whose VM tests failed beside its build always did: nothing
//! here stops a build under way.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::thread::ScopedJoinHandle;
use std::time::{Duration, Instant};

use crate::building::{Built, Unbuilt};
use crate::checks::{self, Comparison, Derivations, WEIGHT};
use crate::left;

/// The list of the checks long to build, as the tree keeps it.
const LIST: &str = "tools/changed-checks/built-first.txt";

/// The checks the list in the tree at `root` names, none where the
/// tree holds no list that reads as text.
pub fn listed(root: &str) -> Vec<String> {
    // A tree from before the list holds none, and one whose list can't
    // be read loses only the earlier start: every check that moved is
    // still built and judged, by the one build that began them all.
    fs::read_to_string(Path::new(root).join(LIST))
        .map(|text| left::named(&text))
        .unwrap_or_default()
}

/// `names` with those `listed` names before the rest, each of the two
/// in the order given, and how many those are.
pub fn first(names: Vec<String>, listed: &[String]) -> (Vec<String>, usize) {
    let listed: BTreeSet<&String> = listed.iter().collect();
    let (mut first, rest): (Vec<String>, Vec<String>) =
        names.into_iter().partition(|name| listed.contains(name));
    let count = first.len();
    first.extend(rest);
    (first, count)
}

/// The checks taken first, cut into a chunk for each of the `at_once`
/// places an evaluation has, so all of them are under way from its
/// start and the last ends as soon as may be. A chunk weighs no more
/// than any other may.
pub fn cut(names: &[String], at_once: usize) -> Vec<&[String]> {
    let each = names.len().div_ceil(at_once.max(1)).clamp(1, WEIGHT);
    names.chunks(each).collect()
}

/// A build under way on a thread of the run's.
pub type Build<'scope> = ScopedJoinHandle<'scope, Result<Built, Unbuilt>>;

/// Names those of the checks given that a run is to build.
type Owed<'a> = &'a (dyn Fn(&[&str]) -> Vec<String> + Sync);

/// Begins a build of the checks named, from the base's derivations and
/// the tree's.
type Begins<'a, 'scope> =
    &'a (dyn Fn(Vec<String>, &Derivations, &Derivations) -> Build<'scope> + Sync);

/// The checks evaluated first, and the build of those that moved,
/// with when it began, where any did.
struct First<'scope> {
    names: BTreeSet<String>,
    build: Option<(Instant, Build<'scope>)>,
}

/// The builds a gate begins beside its tree's evaluation: one of the
/// checks evaluated first, as soon as they are, and one of the rest.
pub struct Beside<'a, 'scope> {
    /// The base's derivations, where they were had before the tree's
    /// evaluation began and the run builds beside it.
    base: Option<&'a Derivations>,
    unbuilt: Owed<'a>,
    begins: Begins<'a, 'scope>,
    first: Mutex<Option<First<'scope>>>,
}

impl<'a, 'scope> Beside<'a, 'scope> {
    /// The builds of a run that judges what moved from `base`, where it
    /// has one already, names what it is to build of the checks that
    /// moved with `unbuilt`, and begins a build with `begins`.
    pub fn of(
        base: Option<&'a Derivations>,
        unbuilt: Owed<'a>,
        begins: Begins<'a, 'scope>,
    ) -> Self {
        Self {
            base,
            unbuilt,
            begins,
            first: Mutex::new(None),
        }
    }

    /// `names` as the tree at `root` has them evaluated: the checks it
    /// lists as long to build first, and how many those are. None is
    /// first where no build of them could begin, for want of a base.
    pub fn leading(&self, root: &str, names: Vec<String>) -> (Vec<String>, usize) {
        match self.base {
            Some(_) => first(names, &listed(root)),
            None => (names, 0),
        }
    }

    /// Begin building those of the checks evaluated first, `had`, that
    /// moved from the base, unless one of them no longer evaluates: the
    /// run is then broken, and builds nothing.
    pub fn first(&self, had: Derivations) {
        let Some(base) = self.base else { return };
        let theirs: Derivations = base
            .iter()
            .filter(|(name, _)| had.contains_key(*name))
            .map(|(name, path)| (name.clone(), path.clone()))
            .collect();
        let moved = checks::compare(&theirs, &had);
        let targets = if moved.broken.is_empty() {
            (self.unbuilt)(&moved.to_build(false))
        } else {
            Vec::new()
        };
        let build = (!targets.is_empty()).then(|| {
            eprintln!(
                "changed-checks: builds {} now, while the other checks evaluate, as the tree \
                 lists them long to build",
                targets.join(", ")
            );
            (Instant::now(), (self.begins)(targets, base, &had))
        });
        let names = had.into_keys().collect();
        let first = First { names, build };
        *self.first.lock().unwrap_or_else(PoisonError::into_inner) = Some(first);
    }

    /// Begin building what `moved` of the checks not evaluated first,
    /// now that every one is compared, `before` being the base's
    /// derivations and `after` the tree's, and give the run's builds.
    /// A comparison with a check that no longer evaluates begins none.
    pub fn rest(
        self,
        moved: &Comparison,
        (before, after): (&Derivations, &Derivations),
    ) -> Begun<'scope> {
        let first = self
            .first
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        let (led, first) = first.map_or_else(Default::default, |first| (first.names, first.build));
        let targets = if moved.broken.is_empty() {
            let rest: Vec<&str> = moved.to_build(false);
            let rest: Vec<&str> = rest
                .into_iter()
                .filter(|name| !led.contains(*name))
                .collect();
            (self.unbuilt)(&rest)
        } else {
            Vec::new()
        };
        let rest =
            (!targets.is_empty()).then(|| (Instant::now(), (self.begins)(targets, before, after)));
        Begun { first, rest }
    }
}

/// The builds a gate began beside its evaluation.
pub struct Begun<'scope> {
    first: Option<(Instant, Build<'scope>)>,
    rest: Option<(Instant, Build<'scope>)>,
}

impl<'scope> Begun<'scope> {
    /// What the builds came to as one, each waited for to its end with
    /// `ended`, or nothing where none began.
    pub fn ended(
        self,
        ended: impl Fn(Build<'scope>) -> Result<Built, Unbuilt>,
    ) -> Option<Result<Built, Unbuilt>> {
        match (self.first, self.rest) {
            (None, None) => None,
            (Some((_, only)), None) | (None, Some((_, only))) => Some(ended(only)),
            (Some((began, first)), Some((later, rest))) => {
                let later = later.saturating_duration_since(began);
                Some(together(ended(first), ended(rest), later))
            }
        }
    }
}

/// A run's two builds as the one it notes and ends by: the `first`, and
/// the `rest`, which began `later` than it. One that broke is why the
/// run broke. One that never began is asked again, unless the other
/// failed: a run that failed is failed whatever a check never begun
/// comes to, as it is where both were one build (`building.rs`).
fn together(
    first: Result<Built, Unbuilt>,
    rest: Result<Built, Unbuilt>,
    later: Duration,
) -> Result<Built, Unbuilt> {
    match (first, rest) {
        (Err(Unbuilt::Broke(why)), _) | (_, Err(Unbuilt::Broke(why))) => Err(Unbuilt::Broke(why)),
        (Ok(first), Ok(rest)) => Ok(joined(first, rest, later)),
        (Ok(built), Err(never)) | (Err(never), Ok(built)) => {
            if built.sent.passed {
                Err(never)
            } else {
                Ok(built)
            }
        }
        (Err(never), Err(_)) => Err(never),
    }
}

/// Two builds that ended as one: the checks of both, the time from the
/// first's start until both had ended, and passed where both did.
fn joined(mut first: Built, rest: Built, later: Duration) -> Built {
    first.checks += rest.checks;
    first.took = first.took.max(later + rest.took);
    first.sent.passed &= rest.sent.passed;
    first.sent.there |= rest.sent.there;
    // Each build there sent its own, so the run sent them both.
    first.sent.bytes = match (first.sent.bytes, rest.sent.bytes) {
        (Some(one), Some(other)) => Some(one + other),
        (one, other) => one.or(other),
    };
    first.sent.failed.extend(rest.sent.failed);
    first.sent.uncompared |= rest.sent.uncompared;
    first
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;
    use crate::there::Sent;

    fn built(checks: usize, seconds: u64, passed: bool) -> Built {
        Built {
            checks,
            took: Duration::from_secs(seconds),
            sent: Sent {
                passed,
                there: false,
                bytes: None,
                failed: BTreeSet::new(),
                uncompared: false,
            },
        }
    }

    fn never() -> Unbuilt {
        Unbuilt::Unbegun {
            checks: 1,
            waited: Duration::ZERO,
        }
    }

    #[test]
    fn two_builds_are_noted_as_one_from_the_firsts_start_to_the_last_end() {
        let later = Duration::from_secs(100);

        let long = together(Ok(built(2, 300, true)), Ok(built(5, 50, true)), later);
        let long = long.expect("both builds ended");
        assert_eq!((long.checks, long.took.as_secs()), (7, 300));
        assert!(
            long.sent.passed,
            "two builds that passed came to one that failed"
        );

        let short = together(Ok(built(2, 30, true)), Ok(built(5, 50, false)), later);
        let short = short.expect("both builds ended");
        assert_eq!(short.took.as_secs(), 150, "the rest ended last");
        assert!(
            !short.sent.passed,
            "a build that failed passed beside one that didn't"
        );
    }

    #[test]
    fn a_build_never_begun_is_asked_again_unless_the_other_failed() {
        let later = Duration::ZERO;

        let asked = together(Ok(built(2, 30, true)), Err(never()), later);
        assert!(
            matches!(asked, Err(Unbuilt::Unbegun { .. })),
            "a run half built passed"
        );
        let failed = together(Err(never()), Ok(built(5, 50, false)), later);
        assert!(
            failed.is_ok_and(|built| !built.sent.passed),
            "a failure was asked again"
        );
        let broke = together(Err(never()), Err(Unbuilt::Broke("why".to_owned())), later);
        assert_eq!(broke.err(), Some(Unbuilt::Broke("why".to_owned())));
    }

    fn named(names: &[&str]) -> Vec<String> {
        names.iter().map(|&name| name.to_owned()).collect()
    }

    #[test]
    fn a_tree_names_its_checks_long_to_build_a_line_each() {
        let tree = Scratch::new("ahead-listed");
        let list = tree.join(LIST);
        fs::create_dir_all(list.parent().expect("the list's folder")).expect("made");
        fs::write(&list, "# Measured on a day.\nslow\n\n  slower  \n").expect("written");

        let root = tree.to_string_lossy();
        assert_eq!(listed(&root), named(&["slow", "slower"]));
    }

    #[test]
    fn a_tree_with_no_list_names_none() {
        let tree = Scratch::new("ahead-unlisted");

        assert_eq!(listed(&tree.to_string_lossy()), Vec::<String>::new());
    }

    #[test]
    fn the_listed_checks_come_first_and_neither_group_is_reordered() {
        let names = named(&["a", "slow", "b", "slower", "c"]);
        let listed = named(&["slower", "slow", "elsewhere"]);

        let (ordered, count) = first(names, &listed);

        assert_eq!(ordered, named(&["slow", "slower", "a", "b", "c"]));
        assert_eq!(count, 2, "a listed name the evaluation lacks was counted");
    }

    #[test]
    fn the_first_are_cut_into_a_chunk_for_each_place() {
        let names = named(&["a", "b", "c", "d", "e"]);
        let sizes = |at_once| -> Vec<usize> {
            cut(&names, at_once)
                .iter()
                .map(|chunk| chunk.len())
                .collect()
        };

        assert_eq!(sizes(8), [1, 1, 1, 1, 1], "fewer checks than places");
        assert_eq!(sizes(2), [3, 2], "more checks than places");
        assert_eq!(sizes(0), [5], "no place counted is one");
        assert!(cut(&[], 8).is_empty(), "no check made a chunk");
    }

    #[test]
    fn a_chunk_of_the_first_weighs_no_more_than_any_other() {
        let names: Vec<String> = (0..=WEIGHT * 2).map(|at| format!("check-{at}")).collect();

        let chunks = cut(&names, 1);

        let sizes: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
        assert_eq!(sizes, [WEIGHT, WEIGHT, 1], "each chunk's checks");
    }
}
