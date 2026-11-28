//! Which of a red candidate's riders building them apart blames.

use std::cell::RefCell;
use std::collections::BTreeMap;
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
/// and passes it elsewhere, keeping what each build was asked.
#[derive(Default)]
struct Builders {
    check: String,
    failing: Vec<String>,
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
        self.asked
            .push((flake.to_owned(), checks, commit.to_owned()));
        if self.failing.iter().any(|failing| failing == commit) {
            (Some(1), words(&[], &[&self.check]))
        } else {
            (Some(0), String::new())
        }
    }

    fn named(&self, _: &Path, _: &str, _: &[String]) -> BTreeMap<String, String> {
        BTreeMap::new()
    }
}

/// A rider whose head is `head`.
fn rider(head: &str) -> Merging {
    Merging {
        number: 1,
        head: head.to_owned(),
        subject: format!("Merge pull request #1 from someone/{head}"),
        title: format!("Change {head}"),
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

/// Build `riding` apart, each failing `check` merged alone where it's in
/// `failing`, the candidate's gate having said `said`, in `checkout`: what
/// was found, and what each build was asked.
fn found(
    name: &str,
    said: &str,
    riding: &[Merging],
    failing: &[&str],
    checkout: &Checkout,
) -> (Found, Vec<(String, Vec<String>, String)>) {
    let root = std::env::temp_dir().join(format!("merge-net-apart-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let log = root.join("candidate.log");
    fs::write(&log, said).unwrap();
    let riders = Riders {
        checkout: &root,
        base: "base",
        candidate: "candidate",
        log: &log,
        riding,
    };
    let mut builders = Builders {
        check: "the-site-reads-live".to_owned(),
        failing: failing.iter().map(|head| alone_at(head)).collect(),
        asked: Vec::new(),
    };
    let git = |arguments: &[&str]| checkout.git(arguments);
    let found = find(&root, &riders, &git, &mut builders);
    fs::remove_dir_all(&root).unwrap();
    (found, builders.asked)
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
            alone_at(head),
        )
    };
    assert_eq!(
        asked,
        [at("a1"), at("b2"), at("c3")],
        "each rider wasn't built alone, with only the check the candidate failed"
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
        3,
        "a rider wasn't merged onto a fresh checkout"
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
    assert_eq!(asked.len(), 2, "a rider whose merge conflicted was built");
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
    let cases = [
        ("two", words(&["a"], &["a"]), &three[..2]),
        ("unnamed", words(&["a"], &[]), &three[..]),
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
