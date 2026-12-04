//! Which of a red candidate's riders building them apart blames.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use super::*;

/// A gate's words, as changed-checks and nix say them, naming `built` as
/// changed and each of `failed` a derivation whose builder failed.
fn words(built: &[&str], failed: &[&str]) -> String {
    let rows = built.iter().map(|check| format!("changed  {check}\n"));
    let errors = failed.iter().map(|name| {
        format!(
            "{name}> error: {name} broke after 1799ms\n\
             error: Cannot build '/nix/store/2pglmw1knj57yvg0rm4w-{name}.drv'.\n       \
             Reason: builder failed with exit code 1.\n"
        )
    });
    std::iter::once("kind     check\n".to_owned())
        .chain(rows)
        .chain(errors)
        .chain(["\u{2715} a check the change touched failed\n".to_owned()])
        .collect()
}

/// Builders whose build fails `check` at each of the `failing` commits,
/// and at each of the `flaking` the first time only, and passes it
/// elsewhere, keeping what each build was asked. Each check's derivation
/// is named as the check is, unless the lookup is `unread`, when it
/// answers none, as a failed evaluation does.
#[derive(Default)]
struct Builders {
    check: String,
    failing: Vec<String>,
    flaking: Vec<String>,
    unread: bool,
    asked: Vec<(String, Vec<String>, String)>,
}

impl Lent for Builders {
    fn build(
        &mut self,
        _: &Path,
        flake: &str,
        _: &Path,
        checks: &[&str],
        commit: &str,
    ) -> (Option<i32>, String) {
        let checks = checks.iter().map(|check| (*check).to_owned()).collect();
        let first = !self.asked.iter().any(|(_, _, asked)| asked == commit);
        self.asked
            .push((flake.to_owned(), checks, commit.to_owned()));
        let flakes = first && self.flaking.iter().any(|flaking| flaking == commit);
        if flakes || self.failing.iter().any(|failing| failing == commit) {
            (Some(1), words(&[], &[&self.check]))
        } else {
            (Some(0), String::new())
        }
    }

    fn named(&self, _: &Path, _: &str, checks: &[String]) -> Option<BTreeMap<String, String>> {
        (!self.unread).then(|| {
            checks
                .iter()
                .map(|check| (check.clone(), check.clone()))
                .collect()
        })
    }

    fn needs(&self, _: &Path, _: &str, _: &[String]) -> Option<BTreeSet<String>> {
        Some(BTreeSet::new())
    }
}

/// A rider whose head is `head`.
fn rider(head: &str) -> Merging {
    Merging {
        number: 1,
        head: head.to_owned(),
        subject: format!("Merge pull request #1 from someone/{head}"),
        title: format!("Change {head}"),
        author: None,
    }
}

/// The commit a rider whose head is `head` makes merged alone.
fn alone_at(head: &str) -> String {
    format!("alone-{head}")
}

/// A checkout where merging any of `conflicting` conflicts, and any other
/// rider merges as `alone_at` names it, keeping every command it ran.
struct Checkout {
    conflicting: Vec<String>,
    ran: RefCell<Vec<Vec<String>>>,
    at: RefCell<String>,
}

impl Checkout {
    fn new(conflicting: &[&str]) -> Self {
        Self {
            conflicting: conflicting.iter().map(|head| (*head).to_owned()).collect(),
            ran: RefCell::default(),
            at: RefCell::default(),
        }
    }

    fn git(&self, arguments: &[&str]) -> Result<String, String> {
        self.ran
            .borrow_mut()
            .push(arguments.iter().map(|word| (*word).to_owned()).collect());
        match arguments {
            ["merge", .., head]
                if self
                    .conflicting
                    .iter()
                    .any(|conflicting| conflicting == head) =>
            {
                Err("CONFLICT".to_owned())
            }
            ["merge", "--abort"] | ["checkout", ..] => Ok(String::new()),
            ["merge", .., head] => {
                *self.at.borrow_mut() = alone_at(head);
                Ok(String::new())
            }
            ["rev-parse", "HEAD"] => Ok(self.at.borrow().clone()),
            _ => Err(format!("unexpected git {arguments:?}")),
        }
    }
}

/// What building a red candidate's riders apart is given.
struct Case<'a> {
    /// Its name, which names its folder.
    name: &'a str,
    /// What the candidate's gate said.
    said: &'a str,
    /// The riders.
    riding: &'a [Merging],
    /// The riders, or `base`, whose build fails the check each time.
    failing: &'a [&'a str],
    /// The riders whose build fails it the first time only.
    flaking: &'a [&'a str],
    /// Every test main's quarantine lists.
    listed: Result<BTreeSet<String>, String>,
    /// Whether looking up which check a derivation is fails.
    unread: bool,
    /// When building apart stops.
    until: Instant,
}

impl<'a> Case<'a> {
    fn new(name: &'a str, said: &'a str, riding: &'a [Merging], failing: &'a [&'a str]) -> Self {
        Self {
            name,
            said,
            riding,
            failing,
            flaking: &[],
            listed: Ok(BTreeSet::new()),
            unread: false,
            until: Instant::now() + MOST_TIME,
        }
    }
}

/// The commit a build of `named`, a rider's head or `base`, is asked at.
fn built_at(named: &str) -> String {
    if named == "base" {
        named.to_owned()
    } else {
        alone_at(named)
    }
}

/// Build `case`'s riders apart in `checkout`: what was found, and what
/// each build was asked.
fn found_in(case: &Case<'_>, checkout: &Checkout) -> (Found, Vec<(String, Vec<String>, String)>) {
    let Case {
        name, said, riding, ..
    } = *case;
    let root = std::env::temp_dir().join(format!("merge-net-apart-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let log = root.join("candidate.log");
    fs::write(&log, said).unwrap();
    let red = flaky::Red {
        checkout: &root,
        base: "base",
        candidate: "candidate",
        log: &log,
    };
    let riders = Riders {
        red: &red,
        riding,
        listed: &case.listed,
        until: case.until,
    };
    let mut builders = Builders {
        check: "the-site-reads-live".to_owned(),
        failing: case.failing.iter().map(|head| built_at(head)).collect(),
        flaking: case.flaking.iter().map(|head| built_at(head)).collect(),
        unread: case.unread,
        asked: Vec::new(),
    };
    let git = |arguments: &[&str]| checkout.git(arguments);
    let found = find(&root, &riders, &git, &mut builders);
    fs::remove_dir_all(&root).unwrap();
    (found, builders.asked)
}

/// Build `riding` apart, each failing the check merged alone where it's
/// in `failing`, the candidate's gate having said `said`, in `checkout`.
fn found(
    name: &str,
    said: &str,
    riding: &[Merging],
    failing: &[&str],
    checkout: &Checkout,
) -> (Found, Vec<(String, Vec<String>, String)>) {
    found_in(&Case::new(name, said, riding, failing), checkout)
}

/// The words of a candidate whose gate failed the-site-reads-live.
fn site_red() -> String {
    words(&["the-site-reads-live", "other"], &["the-site-reads-live"])
}

#[test]
fn the_rider_whose_build_fails_alone_is_blamed_and_the_others_are_not() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let checkout = Checkout::new(&[]);
    let (found, asked) = found("blamed", &site_red(), &riding, &["b2"], &checkout);
    let Found::Breaking(breaking) = found else {
        panic!("a rider failing alone, the others passing, wasn't blamed: {found:?}");
    };
    let heads: Vec<&str> = breaking.iter().map(|(head, _)| head.as_str()).collect();
    assert_eq!(
        heads,
        ["b2"],
        "a rider other than the one failing alone was blamed"
    );
    assert!(
        breaking[0].1.ends_with("candidate-apart-b2.log"),
        "the blamed rider's log isn't named for the candidate and the rider"
    );
    let at = |head: &str| {
        (
            ".".to_owned(),
            vec!["the-site-reads-live".to_owned()],
            built_at(head),
        )
    };
    assert_eq!(
        asked,
        [at("base"), at("a1"), at("b2"), at("b2"), at("c3")],
        "the base and each rider weren't built alone, with only the check the candidate \
         failed, the failing rider twice"
    );
}

/// On 30 November a3019013 failed wifid's package beside the checks built
/// on it, and the package being no check sent eleven riders to halving.
#[test]
fn a_failed_derivation_no_check_is_named_by_is_left_out_of_the_builds() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let said = words(
        &["the-site-reads-live", "other"],
        &["wifid-0.1.0", "the-site-reads-live"],
    );
    let checkout = Checkout::new(&[]);
    let (found, asked) = found("left-out", &said, &riding, &["b2"], &checkout);
    let Found::Breaking(breaking) = found else {
        panic!("a red beside a failed package wasn't built apart: {found:?}");
    };
    assert_eq!(breaking.len(), 1, "not one rider was blamed: {breaking:?}");
    assert_eq!(breaking[0].0, "b2", "the rider failing alone wasn't blamed");
    assert!(
        asked
            .iter()
            .all(|(_, checks, _)| checks == &["the-site-reads-live".to_owned()]),
        "a build asked for more than the check the candidate failed: {asked:?}"
    );
}

/// A lookup that worked names every other check the gate built, so one
/// naming none failed, and a failed derivation it couldn't place may be a
/// check named unlike its attribute, which mustn't be left out unbuilt.
#[test]
fn a_failed_derivation_left_unplaced_by_a_failed_lookup_leaves_the_red_unbuilt() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let said = words(
        &["the-site-reads-live", "other"],
        &["other-renamed", "the-site-reads-live"],
    );
    let checkout = Checkout::new(&[]);
    let case = Case {
        unread: true,
        ..Case::new("unlooked", &said, &riding, &["b2"])
    };
    let (found, asked) = found_in(&case, &checkout);
    let Found::Unfound(why) = found else {
        panic!("a red a failed lookup couldn't place was built apart: {found:?}");
    };
    assert!(
        why.contains("couldn't name"),
        "the red was left unbuilt for another reason: {why}"
    );
    assert!(asked.is_empty(), "a build was asked: {asked:?}");
}

/// A rider that mends a red main has passes where every other fails, so
/// blaming those would drop every rider but the mend.
#[test]
fn a_red_the_base_has_is_left_to_the_halving() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let checkout = Checkout::new(&[]);
    let (found, asked) = found(
        "red-base",
        &site_red(),
        &riding,
        &["base", "a1", "c3"],
        &checkout,
    );
    assert!(
        matches!(found, Found::Unfound(_)),
        "riders were blamed for a red the base has: {found:?}"
    );
    assert_eq!(asked.len(), 1, "riders were built after the base failed");
}

/// One failed build of a rider can be a flake's, so it's built again, and
/// one that then passes says the red may be a flake's, not a break.
#[test]
fn a_rider_is_blamed_only_when_its_build_fails_twice() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let checkout = Checkout::new(&[]);
    let said = site_red();
    let case = Case {
        flaking: &["b2"],
        ..Case::new("flaking", &said, &riding, &[])
    };
    let (found, _) = found_in(&case, &checkout);
    assert!(
        matches!(&found, Found::Unfound(why) if why.contains("flake")),
        "a rider whose build failed once and then passed was blamed: {found:?}"
    );
}

/// A check main's quarantine lists is known to fail by chance, so one
/// rider's build failing it tells nothing; and a list that doesn't read
/// can't say a check isn't on it.
#[test]
fn a_red_in_a_quarantined_check_or_an_unread_list_is_left_to_the_halving_unbuilt() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let listed = BTreeSet::from(["the-site-reads-live".to_owned()]);
    let said = site_red();
    for (name, listed) in [
        ("quarantined", Ok(listed)),
        (
            "unread",
            Err("main's quarantine list at base didn't read".to_owned()),
        ),
    ] {
        let checkout = Checkout::new(&[]);
        let case = Case {
            listed,
            ..Case::new(name, &said, &riding, &["b2"])
        };
        let (found, asked) = found_in(&case, &checkout);
        assert!(
            matches!(found, Found::Unfound(_)),
            "the {name} red was built apart: {found:?}"
        );
        assert!(asked.is_empty(), "the {name} red asked a build: {asked:?}");
    }
}

/// A quarantined check failing beside a real red is known to fail by
/// chance, so it's left out of the builds, and the real red's rider is
/// still found: a quarantined VM test too, which would refuse the red
/// were it counted before it's left out.
#[test]
fn a_quarantined_check_failing_beside_a_real_red_is_left_out_of_the_builds() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let said = words(
        &["the-site-reads-live", "vm-by-chance"],
        &["the-site-reads-live", "vm-by-chance"],
    );
    let checkout = Checkout::new(&[]);
    let case = Case {
        listed: Ok(BTreeSet::from(["vm-by-chance".to_owned()])),
        ..Case::new("beside", &said, &riding, &["b2"])
    };
    let (found, asked) = found_in(&case, &checkout);
    let Found::Breaking(breaking) = found else {
        panic!("the rider breaking the real red wasn't found beside a quarantined one: {found:?}");
    };
    assert_eq!(
        breaking
            .iter()
            .map(|(head, _)| head.as_str())
            .collect::<Vec<_>>(),
        ["b2"],
        "a rider other than the real red's was blamed beside a quarantined check"
    );
    assert!(
        asked
            .iter()
            .all(|(_, checks, _)| checks == &["the-site-reads-live".to_owned()]),
        "the quarantined check was built apart: {asked:?}"
    );
}

/// A check the riders added isn't at the base, so its build there can't
/// say the base passes it; it's left to the halving, saying so, rather
/// than read as no builder taking the base's build.
#[test]
fn a_red_in_a_check_the_riders_added_is_left_to_the_halving_unbuilt() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let said = site_red().replace(
        "changed  the-site-reads-live",
        "added    the-site-reads-live",
    );
    let checkout = Checkout::new(&[]);
    let (found, asked) = found("added", &said, &riding, &["b2"], &checkout);
    assert!(
        matches!(&found, Found::Unfound(why) if why.contains("new with the riders")),
        "a red in an added check wasn't left to the halving as one: {found:?}"
    );
    assert!(
        asked.is_empty(),
        "an added check was built apart: {asked:?}"
    );
}

/// Building apart past its time stops at the next build and leaves the
/// red to the halving, so a slow builder can't hold the train.
#[test]
fn building_apart_past_its_time_is_left_to_the_halving() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let said = site_red();
    let checkout = Checkout::new(&[]);
    let case = Case {
        until: Instant::now(),
        ..Case::new("late", &said, &riding, &["b2"])
    };
    let (found, asked) = found_in(&case, &checkout);
    assert!(
        matches!(&found, Found::Unfound(why) if why.contains("ran past")),
        "building apart past its time went on: {found:?}"
    );
    assert!(
        asked.is_empty(),
        "a build was asked past the time: {asked:?}"
    );
}

/// Each rider's build is its own merge onto the base, as `cut` makes it:
/// one onto the candidate, or onto the last rider, would blame the wrong
/// rider.
#[test]
fn each_rider_is_merged_alone_on_the_candidates_base() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let checkout = Checkout::new(&[]);
    let _ = found("base", &site_red(), &riding, &["b2"], &checkout);
    let ran = checkout.ran.borrow();
    let resets: Vec<&Vec<String>> = ran
        .iter()
        .filter(|command| command.first().is_some_and(|word| word == "checkout"))
        .collect();
    assert_eq!(
        resets.len(),
        4,
        "the base and each rider weren't checked out afresh"
    );
    assert!(
        resets
            .iter()
            .all(|command| command.last().is_some_and(|word| word == "base")),
        "a rider was merged onto something other than the candidate's base: {resets:?}"
    );
    assert!(
        ran.iter()
            .any(|command| command.contains(&"Change b2".to_owned())),
        "a rider merged alone didn't keep its pull request's title"
    );
}

#[test]
fn a_red_every_riders_build_shares_is_left_to_the_halving() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let checkout = Checkout::new(&[]);
    let (found, _) = found(
        "shared",
        &site_red(),
        &riding,
        &["a1", "b2", "c3"],
        &checkout,
    );
    assert!(
        matches!(found, Found::Unfound(_)),
        "a red at the base was blamed on its riders: {found:?}"
    );
}

#[test]
fn a_red_no_rider_breaks_alone_is_left_to_the_halving() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let checkout = Checkout::new(&[]);
    let (found, _) = found("together", &site_red(), &riding, &[], &checkout);
    assert!(
        matches!(found, Found::Unfound(_)),
        "a red only riders together make was blamed on one: {found:?}"
    );
}

#[test]
fn a_rider_conflicting_with_the_base_alone_is_not_built_and_stays_aboard() {
    let riding = [rider("a1"), rider("b2"), rider("c3")];
    let checkout = Checkout::new(&["a1"]);
    let (found, asked) = found("conflict", &site_red(), &riding, &["b2"], &checkout);
    assert_eq!(
        asked.len(),
        4,
        "a rider whose merge conflicted was built, or the base and the others weren't"
    );
    assert!(
        checkout
            .ran
            .borrow()
            .iter()
            .any(|command| command == &["merge", "--abort"]),
        "a conflicting merge wasn't undone"
    );
    let Found::Breaking(breaking) = found else {
        panic!("a conflict kept the breaking rider from being found: {found:?}");
    };
    assert_eq!(breaking.len(), 1);
    assert_eq!(breaking[0].0, "b2");
}

/// None of these is worth a build a rider: halving says them as quickly,
/// or a VM test would hold a builder's VM lane many minutes each.
#[test]
fn a_red_built_apart_badly_is_left_to_the_halving_unbuilt() {
    let three = [rider("a1"), rider("b2"), rider("c3")];
    let many_names: Vec<String> = (0..=MOST_CHECKS).map(|at| format!("check-{at}")).collect();
    let many_failed: Vec<&str> = many_names.iter().map(String::as_str).collect();
    let crowd: Vec<Merging> = (0..=MOST_RIDERS)
        .map(|at| rider(&format!("r{at}")))
        .collect();
    let cases = [
        ("two", words(&["a"], &["a"]), &three[..2]),
        ("crowd", site_red(), &crowd[..]),
        ("unnamed", words(&["a"], &[]), &three[..]),
        ("package", words(&["a"], &["wifid-0.1.0"]), &three[..]),
        (
            "vm",
            words(&["vm-desktop-shell"], &["vm-test-run-vm-desktop-shell"]),
            &three[..],
        ),
        ("many", words(&many_failed, &many_failed), &three[..]),
    ];
    for (name, said, riding) in cases {
        let checkout = Checkout::new(&[]);
        let (found, asked) = found(name, &said, riding, &["b2"], &checkout);
        assert!(
            matches!(found, Found::Unfound(_)),
            "the {name} red was built apart: {found:?}"
        );
        assert!(asked.is_empty(), "the {name} red asked a build: {asked:?}");
    }
}
