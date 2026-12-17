//! The checks a tree lists as long to build: a gate evaluates them
//! first and builds those that moved while it evaluates the rest.

use std::fs;

use super::beside::{came_to_pass, ended};
use super::{BASE, NAMED, StandIn, WORKING, text};

/// What a gate before a merge is given: it builds, and no VM test.
const GATE: [&str; 4] = ["--system", "x86_64-linux", "--build", "--no-vm"];

/// Have the tree of `stand_in` list `names`, a line each, as long to
/// build.
fn listed(stand_in: &StandIn, names: &str) {
    let folder = stand_in.path("repo/tools/changed-checks");
    fs::create_dir_all(&folder).expect("made");
    fs::write(folder.join("built-first.txt"), names).expect("written");
}

/// A build of these checks of the tree of `stand_in`, as the stand-in
/// records it.
fn build_of(stand_in: &StandIn, names: &[&str]) -> String {
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    let words: Vec<String> = names.iter().map(|name| format!("{flake}.{name}")).collect();
    format!("{NAMED} {}\n", words.join(" "))
}

// On 16 December a gate that moved mycelium's crate began its build
// 315 s in, once 853 checks were evaluated, and ended when the build
// did, 611 s later: the checks that build waited on longest had been
// evaluated minutes before.
#[test]
fn a_check_listed_long_to_build_is_built_while_the_rest_evaluate() {
    let stand_in = StandIn::new("leading");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    listed(&stand_in, "# Long to build.\na\n");
    // The chunk of the checks not listed, which names `new`, is held.
    fs::write(stand_in.path("holds"), "\"new\"").expect("written");

    let started = stand_in.started(&GATE, &[]);
    let begun = came_to_pass(|| stand_in.built() == build_of(&stand_in, &["a"]));
    fs::write(stand_in.path("let-go"), "").expect("written");
    let ran = ended(started).expect("the run ended");

    assert!(
        begun,
        "the listed check's build didn't begin while the rest evaluated: {:?}",
        stand_in.built()
    );
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        text(&ran.stdout),
        "KIND     CHECK\nadded    new\nchanged  a\nchanged  vm-x\nremoved  gone\n",
        "the checks are named as they were"
    );
    assert_eq!(
        stand_in.built(),
        build_of(&stand_in, &["a"]) + &build_of(&stand_in, &["new"]),
        "the rest wasn't built by a build of its own, without the check built first"
    );
    assert!(
        text(&ran.stderr).contains("builds a now, while the other checks evaluate"),
        "the run didn't say what it built first: {}",
        text(&ran.stderr)
    );
    let built = &stand_in.runs()[0]["built"];
    assert_eq!(
        (&built["checks"], &built["passed"]),
        (&2.into(), &true.into()),
        "the two builds weren't noted as one: {built}"
    );
}

#[test]
fn a_check_built_first_that_fails_fails_the_run_and_the_rest_is_built_too() {
    let stand_in = StandIn::new("leading-fails");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    listed(&stand_in, "a\n");
    fs::write(stand_in.path("failing"), "a\n").expect("written");

    let ran = stand_in.run(&GATE);

    assert_eq!(ran.status.code(), Some(1), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains("a check the change touched failed"),
        "{}",
        text(&ran.stderr)
    );
    assert!(
        stand_in.built().contains(&build_of(&stand_in, &["new"])),
        "the rest wasn't built beside a first build that failed: {:?}",
        stand_in.built()
    );
    assert_eq!(stand_in.runs()[0]["built"]["passed"], false);
}

#[test]
fn a_listed_check_the_change_moved_nothing_of_begins_no_build() {
    let stand_in = StandIn::new("leading-unmoved");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    listed(&stand_in, "b\nno-such-check\n");

    let ran = stand_in.run(&GATE);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        stand_in.built(),
        build_of(&stand_in, &["new", "a"]),
        "a run whose listed check didn't move built other than in one build"
    );
}

#[test]
fn a_listed_check_that_no_longer_evaluates_builds_nothing_first() {
    let stand_in = StandIn::new("leading-broken");
    stand_in.checks("base", BASE);
    stand_in.checks(
        "working",
        r#"{"a": null, "b": "b.drv", "new": "n.drv", "vm-x": "v.drv"}"#,
    );
    listed(&stand_in, "a\n");

    let ran = stand_in.run(&GATE);

    assert_eq!(ran.status.code(), Some(1), "{}", text(&ran.stderr));
    assert_eq!(
        stand_in.built(),
        "",
        "a run with a broken check built something"
    );
}

// A check is built only where it moved from the base, so nothing is
// built first while the base is still being got beside the tree.
#[test]
fn a_base_got_beside_its_tree_has_every_check_built_by_one_build() {
    let stand_in = StandIn::new("leading-beside");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    listed(&stand_in, "a\n");
    // A builder made for the run, as nix-offload tells a run of one.
    let meminfo = stand_in.path("meminfo");
    fs::write(&meminfo, "MemAvailable: 67108864 kB\n").expect("written");
    let told = [
        ("CHANGED_CHECKS_HERE", "1"),
        ("CHANGED_CHECKS_CORES", "8"),
        (
            "CHANGED_CHECKS_MEMINFO",
            meminfo.to_str().expect("a path as text"),
        ),
    ];

    let ran = stand_in.run_told(&GATE, &told);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains("evaluates the base beside the tree's other checks"),
        "the base didn't go beside its tree: {}",
        text(&ran.stderr)
    );
    assert_eq!(
        stand_in.built(),
        build_of(&stand_in, &["new", "a"]),
        "a run whose base went beside its tree built in more than one build"
    );
}
