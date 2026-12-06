//! What a run builds and where: the checks a change moved, VM tests whole,
//! what main quarantines, and the doors, builders and machine a run goes to.

use std::fs;
use std::process::Output;

use super::{BASE, BUILT, NAMED, StandIn, WORKING, text};

#[test]
fn asked_only_to_name_them_it_names_each_check_the_change_moved_and_builds_nothing() {
    let stand_in = StandIn::new("names");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);

    let ran = stand_in.run(&["--system", "x86_64-linux", "--name-only"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        text(&ran.stdout),
        "KIND     CHECK\nadded    new\nchanged  a\nchanged  vm-x\nremoved  gone\n"
    );
    assert!(
        text(&ran.stderr).contains("checks at 0123456789ab with the working tree"),
        "the run didn't say it checks the base with the working tree: {}",
        text(&ran.stderr)
    );
    assert_eq!(stand_in.built(), "");
}

#[test]
fn by_default_or_asked_it_builds_what_was_added_and_changed_but_the_vm_tests() {
    // A named check proves nothing until it's built: #1373 merged naming
    // checks it never built.
    for (label, arguments) in [
        ("builds-unasked", &["--system", "x86_64-linux"][..]),
        (
            "builds",
            &["--system", "x86_64-linux", "--build", "--no-vm"][..],
        ),
    ] {
        let stand_in = StandIn::new(label);
        stand_in.checks("base", BASE);
        stand_in.checks("working", WORKING);

        let ran = stand_in.run(arguments);

        assert!(ran.status.success(), "{arguments:?}: {}", text(&ran.stderr));
        let repo = stand_in.path("repo");
        let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
        assert_eq!(
            stand_in.built(),
            format!("{NAMED} {flake}.new {flake}.a\n"),
            "{arguments:?}"
        );
        let runs = stand_in.runs();
        assert_eq!(runs.len(), 1, "one run logged: {runs:?}");
        assert_eq!(runs[0]["built"]["checks"], 2, "{}", runs[0]);
        assert_eq!(runs[0]["built"]["passed"], true, "{}", runs[0]);
    }
}

// A run that builds VM tests whole says how many before it sends them,
// and that the gate before a merge doesn't ask for them; one that leaves
// them out says nothing of them.
#[test]
fn building_vm_tests_whole_says_how_many_and_what_the_gate_needs() {
    for (label, arguments, said) in [
        (
            "with-vm",
            &["--system", "x86_64-linux", "--build"][..],
            true,
        ),
        ("without-vm", &["--system", "x86_64-linux"][..], false),
    ] {
        let stand_in = StandIn::new(label);
        stand_in.checks("base", BASE);
        stand_in.checks("working", WORKING);

        let ran = stand_in.run(arguments);

        assert!(ran.status.success(), "{label}: {}", text(&ran.stderr));
        assert_eq!(
            text(&ran.stderr).contains("building 1 VM test whole, as --build asks"),
            said,
            "{label}: {}",
            text(&ran.stderr)
        );
        assert_eq!(
            text(&ran.stderr).contains("needs only those `merge-net needs` names"),
            said,
            "{label}"
        );
    }
}

// Each check main quarantines is built alone, by a build of its own,
// six beside each other. The store is asked once a run all the same:
// on 30 November one gate had five such checks, and a store refuses
// connections just when many runs are live.
#[test]
fn the_store_is_asked_once_a_run_however_many_checks_are_built_alone() {
    let stand_in = kept_as_files("once", &["new"]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());

    // A store that answers: the one it doesn't hold is built from the
    // flake, by the build that is its own, which alone says so.
    fs::write(stand_in.path("invalid"), format!("{}\n", new.display())).expect("written");
    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        stand_in.built(),
        format!("{BUILT} {}^*\n{NAMED} {flake}.new\n", changed.display()),
        "a check built alone wasn't built by what the store said of its derivation"
    );
    assert_eq!(
        stand_in.asks(),
        1,
        "the store was asked once a build, not once a run"
    );
    assert_eq!(
        text(&ran.stderr).matches("new's derivation").count(),
        1,
        "what the store said of new wasn't said by its own build alone: {}",
        text(&ran.stderr)
    );

    // A store that can't be asked: one ask, one line, each file at its word.
    fs::write(stand_in.path("store-down"), "").expect("written");
    for left in ["validity-asked", "built"] {
        fs::remove_file(stand_in.path(left)).expect("removed");
    }
    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let said = text(&ran.stderr);
    assert_eq!(
        stand_in.built(),
        format!(
            "{BUILT} {}^*\n{BUILT} {}^*\n",
            changed.display(),
            new.display()
        ),
        "a store that couldn't be asked didn't leave each file at its word: {said}"
    );
    assert_eq!(
        stand_in.asks(),
        1,
        "a store that couldn't be asked was asked again"
    );
    assert!(
        said.matches("couldn't be asked").count() == 1 && said.contains("the 2 derivations"),
        "that the store couldn't be asked wasn't said once, of every derivation: {said}"
    );
}

/// A stand-in whose changed check `a` and new check `new` are kept as
/// files, `a2.drv` and `n.drv`, main quarantining each of `alone`.
pub(super) fn kept_as_files(test: &str, alone: &[&str]) -> StandIn {
    let stand_in = StandIn::new(test);
    for file in ["n.drv", "a2.drv"] {
        fs::write(stand_in.path(file), "").expect("a derivation");
    }
    stand_in.checks("base", BASE);
    stand_in.checks(
        "working",
        &format!(
            r#"{{"a": "{}", "b": "b.drv", "new": "{}", "vm-x": "v2.drv"}}"#,
            stand_in.path("a2.drv").display(),
            stand_in.path("n.drv").display()
        ),
    );
    let held: Vec<String> = alone
        .iter()
        .map(|test| format!(r#"{{"test": "{test}", "reason": "r", "owner_pr": 7}}"#))
        .collect();
    fs::write(
        stand_in.path("quarantine.json"),
        format!("[{}]", held.join(",")),
    )
    .expect("written");
    stand_in
}

// A run whose checks are all quarantined has no build before those made
// beside each other, so they meet at the ask, none having asked yet.
#[test]
fn builds_made_beside_each_other_that_meet_at_the_ask_ask_once_between_them() {
    let stand_in = kept_as_files("meet-at-the-ask", &["new", "a"]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    // The store dwells on its answer, so each is at the ask in that
    // time, and neither build ends well unless the other was under way
    // beside it.
    for told in ["store-slow", "builds-meet"] {
        fs::write(stand_in.path(told), "").expect("written");
    }
    fs::write(stand_in.path("invalid"), format!("{}\n", new.display())).expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let mut built: Vec<String> = stand_in.built().lines().map(str::to_owned).collect();
    built.sort();
    assert_eq!(
        built,
        [
            format!("{NAMED} {flake}.new"),
            format!("{BUILT} {}^*", changed.display())
        ],
        "each wasn't built by what the store said of its derivation"
    );
    assert_eq!(stand_in.asks(), 1, "builds that met at the ask each asked");

    fs::write(stand_in.path("store-down"), "").expect("written");
    for left in ["validity-asked", "builds-met"] {
        fs::remove_file(stand_in.path(left)).expect("removed");
    }
    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        stand_in.asks(),
        1,
        "a store that couldn't be asked was asked again"
    );
    assert_eq!(
        text(&ran.stderr).matches("couldn't be asked").count(),
        1,
        "that the store couldn't be asked was said by each build: {}",
        text(&ran.stderr)
    );
}

// The store is asked when the first build here starts, and a check
// built alone is built after that build ends, minutes on. A derivation
// only evaluated has no root, and a store that collects beside a build
// removes it: handed to Nix by its path then, the build fails with no
// test named, and the gate reads red with no build failed.
#[test]
fn a_derivation_collected_since_the_store_was_asked_is_built_from_the_flake() {
    let stand_in = kept_as_files("collected", &["new"]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    fs::write(stand_in.path("collected"), format!("{}\n", new.display())).expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!("{BUILT} {}^*\n{NAMED} {flake}.new\n", changed.display()),
        "a derivation gone since the store was asked was handed to Nix by its path"
    );
    let said = text(&ran.stderr);
    assert!(
        said.contains(&no_file_there("new")),
        "that new's derivation was gone wasn't said: {said}"
    );
}

/// The line a build says of the checks it builds from the flake for
/// their derivations being no files, `named`.
pub(super) fn no_file_there(named: &str) -> String {
    format!(
        "changed-checks: built from the flake, as no file is where their derivations are \
         written: {named}\n"
    )
}

// A derivation kept from an earlier run of the same tree may have been
// collected before this run asks anything: its check is built from the
// flake, and that is said as it is of one collected since, so a run
// that takes minutes and an evaluator more than the last says why. A
// link where the file was is no file either: the store follows one,
// and would answer of what it points at.
#[test]
fn a_derivation_whose_file_isnt_there_is_said_to_be_built_from_the_flake() {
    let stand_in = kept_as_files("no-file", &[]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    fs::remove_file(&new).expect("removed");
    fs::remove_file(&changed).expect("removed");
    std::os::unix::fs::symlink(stand_in.path("bin/nix"), &changed).expect("a link");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!("{NAMED} {flake}.new {flake}.a\n"),
        "a derivation that is no file was handed to Nix by its path"
    );
    let said = text(&ran.stderr);
    assert!(
        said.contains(&no_file_there("new, a")),
        "that neither derivation was a file wasn't said: {said}"
    );
    assert_eq!(stand_in.asks(), 0, "the store was asked of what is no file");
}

// The store's folder comes from what the run is told, never from how
// most of its derivations are written: told an empty one, a run whose
// derivations are all in one folder takes that folder for no store's,
// builds each from the flake and asks the store of none. That the
// folder is then `/nix/store`, and no other, is the unit case's to
// hold (`the_stores_folder_is_the_one_named_and_nix_store_where_none_is`):
// this passes for any folder but the stand-in's.
#[test]
fn a_run_told_an_empty_stores_folder_takes_none_from_where_its_derivations_are() {
    let stand_in = kept_as_files("default-store", &[]);

    let ran = stand_in.run_told(
        &["--system", "x86_64-linux", "--build", "--no-vm"],
        &[("NIX_STORE_DIR", "")],
    );

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!("{NAMED} {flake}.new {flake}.a\n"),
        "a derivation outside /nix/store was built from its file: {said}"
    );
    assert!(
        said.contains("aren't written as paths in the store's folder: new, a\n"),
        "the checks passed over weren't named: {said}"
    );
    assert_eq!(
        stand_in.asks(),
        0,
        "the store was asked of a path not its own"
    );
}

/// Make `stand_in` a machine with a lent builder standing, its tree
/// clean and pushed, so a build is sent there.
pub(super) fn lent_a_builder(stand_in: &StandIn) {
    let offload = stand_in.path("offload");
    fs::create_dir_all(&offload).expect("its folder");
    fs::write(offload.join("machines-with-standing"), "").expect("written");
    let lent = "ssh-ng://lent?compress=true&ssh-key=/the/key\n";
    fs::write(offload.join("store"), lent).expect("written");
    for step in ["clean", "pushed"] {
        fs::write(stand_in.path(step), "").expect("written");
    }
}

// What is said of a check is said by the build that builds it. Here
// the lent builder takes the blocking build and no builder takes the
// next, so the check built alone is the first built here: its build
// asks the store of every derivation, and says nothing of the check
// the lent builder built.
#[test]
fn a_build_here_says_nothing_of_a_check_the_lent_builder_built() {
    let stand_in = kept_as_files("lent-then-here", &["new"]);
    lent_a_builder(&stand_in);
    fs::write(stand_in.path("sends-once"), "").expect("written");
    let both = format!(
        "{}\n{}\n",
        stand_in.path("n.drv").display(),
        stand_in.path("a2.drv").display()
    );
    fs::write(stand_in.path("invalid"), both).expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    // The tree is its commit here, so the flake's word names it.
    let repo = stand_in.path("repo");
    let flake = format!(
        "git+file://{}?rev=fedcba9876543210fedc#checks.x86_64-linux",
        repo.display()
    );
    let built = stand_in.built();
    assert!(
        built.lines().count() == 1 && built.ends_with(&format!(" {flake}.new\n")),
        "the check no builder took wasn't the one build made here: {built}"
    );
    assert!(
        said.contains("new's derivation") && !said.contains("a's derivation"),
        "a build here spoke of a check it didn't build, or not of its own: {said}"
    );
}

// A run the lent builder takes builds nothing here, so it has nothing
// to ask this machine's store, and no 20 s to wait on it for.
#[test]
fn a_run_the_lent_builder_takes_asks_this_machines_store_nothing() {
    let stand_in = kept_as_files("lent-asks-nothing", &[]);
    lent_a_builder(&stand_in);

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert!(
        stand_in.path("sent").exists() && stand_in.built().is_empty(),
        "the run wasn't built on the lent builder: {}",
        text(&ran.stderr)
    );
    assert!(
        !stand_in.path("validity-asked").exists(),
        "a run that built nothing here asked this machine's store"
    );
}

#[test]
fn a_check_main_quarantines_is_built_alone_and_its_failure_blocks_nothing() {
    let stand_in = StandIn::new("quarantined");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(
        stand_in.path("quarantine.json"),
        r#"[{"test": "new", "reason": "failed then passed at abc", "owner_pr": 7}]"#,
    )
    .expect("written");
    fs::write(stand_in.path("failing"), "new\n").expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains(
            "new failed, but main quarantines it (failed then passed at abc; #7 owns it), \
             so it blocks nothing"
        ),
        "{}",
        text(&ran.stderr)
    );
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!("{NAMED} {flake}.a\n{NAMED} {flake}.new\n"),
        "the quarantined check wasn't built alone, after the rest"
    );
    assert_eq!(stand_in.runs()[0]["built"]["passed"], true);

    // A check main doesn't quarantine still fails the run.
    fs::write(stand_in.path("failing"), "a\n").expect("written");
    let _ = fs::remove_file(stand_in.path("built"));
    let ran = stand_in.run(&["--system", "x86_64-linux"]);
    assert!(!ran.status.success(), "{}", text(&ran.stderr));
}

// Checks main quarantines are built beside each other, each alone, so a
// gate waits on the longest of them rather than on all of them in turn: on
// 30 November one built five in turn for 27 of its 39 minutes.
#[test]
fn checks_main_quarantines_are_built_beside_each_other_each_alone() {
    let stand_in = StandIn::new("quarantined-beside");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(
        stand_in.path("quarantine.json"),
        r#"[{"test": "new", "reason": "r", "owner_pr": 7},
            {"test": "a", "reason": "r", "owner_pr": 8}]"#,
    )
    .expect("written");
    fs::write(stand_in.path("failing"), "new\na\n").expect("written");
    fs::write(stand_in.path("builds-meet"), "").expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    // A build that waited for another in vain fails, which quarantine
    // excuses, so what it said is read too.
    assert!(
        stand_in.path("builds-met").exists() && !text(&ran.stderr).contains("built in turn"),
        "the quarantined checks were built in turn, not beside each other: {}",
        text(&ran.stderr)
    );
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    let mut built: Vec<String> = stand_in.built().lines().map(str::to_owned).collect();
    built.sort();
    assert_eq!(
        built,
        [format!("{NAMED} {flake}.a"), format!("{NAMED} {flake}.new")],
        "each quarantined check wasn't built once, alone"
    );
    // Each is said, in the order the run named them, however they ended.
    let said = text(&ran.stderr);
    let excused: Vec<Option<usize>> = [("new", 7), ("a", 8)]
        .iter()
        .map(|(name, owner)| {
            said.find(&format!(
                "{name} failed, but main quarantines it (r; #{owner} owns it), so it blocks nothing"
            ))
        })
        .collect();
    assert!(
        matches!(excused[..], [Some(new), Some(a)] if new < a),
        "the excuses weren't each said, new's before a's: {said}"
    );
}

#[test]
fn an_entry_naming_subtests_excuses_only_a_failure_its_log_names_in_them() {
    let stand_in = StandIn::new("quarantined-subtests");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(
        stand_in.path("quarantine.json"),
        r#"[{"test": "new", "reason": "r", "owner_pr": 7, "subtests": ["test_q"]}]"#,
    )
    .expect("written");
    fs::write(stand_in.path("failing"), "new\n").expect("written");
    let failing_in = |said: &str| {
        fs::write(stand_in.path("failing.said"), said).expect("written");
        stand_in.run(&["--system", "x86_64-linux"])
    };

    let listed = failing_in("vm-test-run-new> FAILED new/new-vm-test.py::test_q - e\n");
    assert!(
        listed.status.success(),
        "a failure in a listed subtest blocked: {}",
        text(&listed.stderr)
    );

    let unlisted = failing_in(
        "vm-test-run-new> FAILED new/new-vm-test.py::test_q - e\n\
         vm-test-run-new> FAILED new/new-vm-test.py::test_r - e\n",
    );
    assert!(
        !unlisted.status.success(),
        "a failure in an unlisted subtest was excused: {}",
        text(&unlisted.stderr)
    );
    assert!(
        text(&unlisted.stderr)
            .contains("new failed in test_r, which main's quarantine doesn't excuse, so it blocks"),
        "{}",
        text(&unlisted.stderr)
    );

    let unnamed = failing_in("error: builder failed\n");
    assert!(
        !unnamed.status.success(),
        "a failure naming no subtest was excused: {}",
        text(&unnamed.stderr)
    );
    assert!(
        text(&unnamed.stderr).contains("new failed in no test its log names"),
        "{}",
        text(&unnamed.stderr)
    );
}

#[test]
fn a_build_here_goes_through_the_standing_door_where_there_is_one() {
    let stand_in = StandIn::new("door");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    let offload = stand_in.path("offload");
    fs::create_dir_all(&offload).expect("its folder");
    fs::write(offload.join("machines-with-standing"), "").expect("written");
    fs::write(stand_in.path("standing.sock"), "").expect("written");
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        stand_in.built(),
        format!(
            "{NAMED} --store unix://{} {flake}.new {flake}.a\n",
            stand_in.path("standing.sock").display()
        ),
        "the build named the builders itself, which Nix heeds only from a trusted account"
    );
    // No derivation here is a file that is there, so nothing is asked.
    assert!(
        !stand_in.path("validity-asked").exists(),
        "the store was asked with no derivation's file to ask of"
    );
}

#[test]
fn a_pushed_commit_is_built_on_the_lent_builder_and_anything_else_here() {
    let stand_in = StandIn::new("elsewhere");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    let offload = stand_in.path("offload");
    fs::create_dir_all(&offload).expect("its folder");
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    let standing = offload.join("machines-with-standing");
    let here = format!(
        "{NAMED} --builders @{} {flake}.new {flake}.a\n",
        standing.display()
    );
    // Once the tree is its commit each flake word names it.
    let at = format!(
        "git+file://{}?rev=fedcba9876543210fedc#checks.x86_64-linux",
        repo.display()
    );
    let here_at_its_commit = format!(
        "{BUILT} --builders @{} {at}.new {at}.a\n",
        standing.display()
    );
    let asked = || stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);
    fs::write(&standing, "").expect("written");

    fs::write(offload.join("store"), "").expect("written");
    let ran = asked();
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(stand_in.built(), here, "no builder is lent");

    let lent = "ssh-ng://lent?compress=true&ssh-key=/the/key\n";
    fs::write(offload.join("store"), lent).expect("written");
    let differed = "the working tree differed from its commit when this run compared it";
    for (step, why, built) in [
        ("clean", differed, &here),
        (
            "pushed",
            "origin doesn't have fedcba987654; push it to build there",
            &here_at_its_commit,
        ),
    ] {
        fs::remove_file(stand_in.path("built")).expect("cleared");
        let ran = asked();
        assert!(ran.status.success(), "{}", text(&ran.stderr));
        assert_eq!(&stand_in.built(), built, "{why}");
        assert!(
            text(&ran.stderr).contains(&format!("building here, since {why}")),
            "the run didn't say it built here since {why}: {}",
            text(&ran.stderr)
        );
        fs::write(stand_in.path(step), "").expect("written");
    }

    fs::remove_file(stand_in.path("built")).expect("cleared");
    let ran = asked();
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(stand_in.built(), "", "nothing is built here");
    assert_eq!(
        fs::read_to_string(stand_in.path("sent")).expect("it was sent"),
        "there\n-L\n--keep-going\ngithub:someone/thing/fedcba9876543210fedc\n\
         checks.x86_64-linux.new\nchecks.x86_64-linux.a\n"
    );
    let runs = stand_in.runs();
    let built = &runs.last().expect("the run")["built"];
    assert_eq!(built["lent"], true, "{built}");
    assert_eq!(built["sent"], 4321, "{built}");
    assert_eq!(built["checks"], 2, "{built}");

    // A builder gone before it took the build builds nothing there, and
    // it's built here.
    fs::write(stand_in.path("unsent"), "").expect("written");
    let ran = asked();
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(stand_in.built(), here_at_its_commit, "taken by no builder");
    assert!(
        text(&ran.stderr).contains("since no builder took the build there"),
        "the run didn't say no builder took the build: {}",
        text(&ran.stderr)
    );
    fs::remove_file(stand_in.path("unsent")).expect("cleared");
    fs::remove_file(stand_in.path("built")).expect("cleared");

    // A nix-offload older than `there` refuses it, and it's built here.
    fs::write(stand_in.path("refuses"), "").expect("written");
    let ran = asked();
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(stand_in.built(), here_at_its_commit, "refused there");
    assert!(
        text(&ran.stderr).contains("since nix-offload couldn't take the build there"),
        "the run didn't say nix-offload refused the build: {}",
        text(&ran.stderr)
    );
}

#[test]
fn the_whole_run_goes_elsewhere_where_nix_offload_takes_it_naming_this_system() {
    let stand_in = StandIn::elsewhere("sent-whole");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::create_dir_all(stand_in.path("repo")).expect("the repository");
    fs::write(stand_in.path("clean"), "").expect("written");

    let ran = stand_in.run(&["--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        fs::read_to_string(stand_in.path("changed")).expect("it was sent"),
        format!(
            "{}\nthere\n--changed\n--build\n--no-vm\n--system\nx86_64-linux\n",
            fs::canonicalize(stand_in.path("repo"))
                .expect("the repository")
                .display()
        )
    );
    assert_eq!(stand_in.built(), "", "nothing is built here");
    assert!(stand_in.runs().is_empty(), "nothing is evaluated here");

    // The far side's failure is the run's.
    fs::write(stand_in.path("changed-exit"), "1").expect("written");
    assert_eq!(stand_in.run(&["--build"]).status.code(), Some(1));
}

// Runs no builder took evaluated and built here while the machine looked
// idle, and on 8 November one built openvino here for three hours beside
// Joel's work. Only one asked to runs here.
#[test]
fn it_runs_here_only_when_asked_and_otherwise_says_why_it_went_nowhere() {
    let stand_in = StandIn::elsewhere("kept-here");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::create_dir_all(stand_in.path("repo")).expect("the repository");
    let named = "KIND     CHECK\nadded    new\nchanged  a\nchanged  vm-x\nremoved  gone\n";
    let refused = |ran: &Output, why: &str| {
        let said = text(&ran.stderr);
        assert_eq!(ran.status.code(), Some(75), "{said}");
        assert!(said.contains(why), "{said}");
        assert!(said.contains("so nothing was run here"), "{said}");
        assert!(said.contains("--here runs it on this machine"), "{said}");
        assert_eq!(text(&ran.stdout), "", "nothing was evaluated here");
    };

    // Edits not yet committed aren't sent: the far side checks a commit, so
    // it would pass the last one rather than what's in the working tree.
    let ran = stand_in.run(&["--system", "x86_64-linux"]);
    assert!(!stand_in.path("changed").exists(), "{}", text(&ran.stderr));
    refused(&ran, "uncommitted");
    let ran = stand_in.run(&["--system", "x86_64-linux", "--here"]);
    assert_eq!(text(&ran.stdout), named, "{}", text(&ran.stderr));
    fs::write(stand_in.path("clean"), "").expect("written");

    for arguments in [
        &["--system", "x86_64-linux", "--here"][..],
        &[
            "--system",
            "x86_64-linux",
            "--base",
            "refs/remotes/origin/main",
        ][..],
    ] {
        let _ = fs::remove_file(stand_in.path("changed"));
        let ran = stand_in.run(arguments);
        let sent = stand_in.path("changed").exists();
        let here = arguments.contains(&"--here");
        assert_eq!(sent, !here, "{arguments:?}: {}", text(&ran.stderr));
        if here {
            assert_eq!(text(&ran.stdout), named, "{arguments:?}");
        }
    }

    // A base only this checkout names shares no history the stand-in git
    // knows, so it's refused as asked wrongly, sent nowhere.
    let _ = fs::remove_file(stand_in.path("changed"));
    let ran = stand_in.run(&["--system", "x86_64-linux", "--base", "topic"]);
    assert!(!stand_in.path("changed").exists(), "{}", text(&ran.stderr));

    // Offered and taken nowhere, it isn't run here instead, idle or not.
    fs::write(stand_in.path("changed-exit"), "75").expect("written");
    let ran = stand_in.run(&["--system", "x86_64-linux"]);
    assert!(stand_in.path("changed").exists(), "it was offered first");
    refused(&ran, "no builder took the run");
}

#[test]
fn a_base_origins_main_holds_goes_with_the_run_as_its_commit_and_any_other_stays() {
    // A run comparing with an older commit of main, as one checking what
    // changed since main last passed does, stayed here and evaluated twice,
    // about 4 GB each, at a load of 118 on 30 October.
    let stand_in = StandIn::elsewhere("far-base");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::create_dir_all(stand_in.path("repo")).expect("the repository");
    fs::write(stand_in.path("clean"), "").expect("written");

    let ran = stand_in.run(&["--base", "older", "--system", "x86_64-linux"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let sent = fs::read_to_string(stand_in.path("changed")).expect("it was sent");
    assert!(
        sent.ends_with("there\n--changed\n--base\n1a96207100000000000a\n--system\nx86_64-linux\n"),
        "{sent}"
    );
    assert!(stand_in.runs().is_empty(), "nothing is evaluated here");

    fs::remove_file(stand_in.path("changed")).expect("cleared");
    let ran = stand_in.run(&["--base", "unpushed", "--system", "x86_64-linux"]);

    assert_eq!(ran.status.code(), Some(75), "{}", text(&ran.stderr));
    assert!(!stand_in.path("changed").exists(), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains("origin's main doesn't hold abcdef012345"),
        "{}",
        text(&ran.stderr)
    );
}
