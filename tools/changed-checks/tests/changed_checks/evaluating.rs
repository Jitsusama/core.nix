//! How a run evaluates: from the derivations it evaluated, past what passed
//! at its commit, in chunks beside its builds, and the base and a clean
//! tree kept by their commit.

use std::fs;
use std::path::Path;

use super::{BASE, BUILT, NAMED, StandIn, WORKING, evaluated, text};

#[test]
fn it_builds_each_check_from_the_derivation_it_evaluated_rather_than_evaluating_again() {
    // An evaluator holds its heap until its last build ends, so building
    // from the flake again held gigabytes through every VM test.
    let stand_in = StandIn::new("derivations");
    let new = stand_in.path("n.drv");
    fs::write(&new, "").expect("a derivation");
    let missing = stand_in.path("a2.drv");
    stand_in.checks("base", BASE);
    stand_in.checks(
        "working",
        &format!(
            r#"{{"a": "{}", "b": "b.drv", "new": "{}", "vm-x": "v2.drv"}}"#,
            missing.display(),
            new.display()
        ),
    );

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!("{NAMED} {}^* {flake}.a\n", new.display()),
        "a derivation collected since its evaluation is built from the flake"
    );
    // Only a file that is there is asked after.
    assert_eq!(
        fs::read_to_string(stand_in.path("validity-asked")).expect("the store was asked"),
        format!("--print-invalid -- {}\n", new.display()),
        "the store was asked of a derivation with no file, or more than once"
    );
}

// On 6 December a train's gate ended red with no build failed: Nix said
// it didn't know how to build a check's derivation, built the other 151
// of 152, and ended "failed to obtain derivation of" it. A file in the
// store's folder isn't a path the store holds: the store says which it
// holds, and asked to build one it doesn't, Nix can't.
#[test]
fn a_derivation_whose_file_is_there_but_the_store_doesnt_hold_is_built_from_the_flake() {
    let stand_in = StandIn::new("unheld");
    let held = stand_in.path("n.drv");
    let unheld = stand_in.path("a2.drv");
    let gone = stand_in.path("c.drv");
    fs::write(&held, "").expect("a derivation");
    fs::write(&unheld, "").expect("a derivation");
    fs::write(stand_in.path("invalid"), format!("{}\n", unheld.display())).expect("written");
    stand_in.checks("base", BASE);
    stand_in.checks(
        "working",
        &format!(
            r#"{{"a": "{}", "b": "b.drv", "c": "{}", "new": "{}", "vm-x": "v2.drv"}}"#,
            unheld.display(),
            gone.display(),
            held.display()
        ),
    );

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!("{NAMED} {flake}.c {}^* {flake}.a\n", held.display()),
        "a derivation the store doesn't hold was asked of Nix, which can't obtain it"
    );
    assert!(
        text(&ran.stderr).contains(&format!(
            "changed-checks: a's derivation {} is a file the store says it doesn't hold, so a \
             is built from the flake",
            unheld.display()
        )),
        "the run didn't say which derivation the store didn't hold: {}",
        text(&ran.stderr)
    );
    assert!(
        !text(&ran.stderr).contains("error:"),
        "what the store said of a path it doesn't hold reached the run's log, where a \
         reader of a red takes a line beginning so for the build's: {}",
        text(&ran.stderr)
    );
    // The store is asked once, of the files that are there together,
    // after a `--` that ends its options.
    let asked = fs::read_to_string(stand_in.path("validity-asked")).expect("the store was asked");
    assert!(
        asked.lines().count() == 1
            && asked.starts_with("--print-invalid -- ")
            && asked.contains(&held.display().to_string())
            && asked.contains(&unheld.display().to_string()),
        "the store wasn't asked once of both files that are there: {asked}"
    );
}

// A store that couldn't be asked has said nothing of any derivation, so
// each file is taken at its word, as it was before the store was asked
// at all. Building them all from the flake would put every check of a
// gate in one evaluator, past the chunks and the memory guard an
// evaluation is held to; on 5 December a room's store let 23 runs in a
// row not connect.
#[test]
fn a_store_that_cant_be_asked_leaves_each_file_at_its_word_and_says_why_once() {
    let stand_in = StandIn::new("unasked");
    let new = stand_in.path("n.drv");
    let changed = stand_in.path("a2.drv");
    fs::write(&new, "").expect("a derivation");
    fs::write(&changed, "").expect("a derivation");
    fs::write(stand_in.path("store-down"), "").expect("written");
    stand_in.checks("base", BASE);
    stand_in.checks(
        "working",
        &format!(
            r#"{{"a": "{}", "b": "b.drv", "new": "{}", "vm-x": "v2.drv"}}"#,
            changed.display(),
            new.display()
        ),
    );

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        stand_in.built(),
        format!("{BUILT} {}^* {}^*\n", new.display(), changed.display()),
        "a store that couldn't be asked was taken to hold none of the derivations"
    );
    let said = text(&ran.stderr);
    assert!(
        said.contains(
            "changed-checks: the store couldn't be asked which of the 2 derivations kept as \
             files it holds, so each built here is built from its file: nix-store said: \
             cannot connect to socket at '/nix/var/nix/daemon-socket/socket': No such file \
             or directory"
        ),
        "the run didn't say the store couldn't be asked, and why: {said}"
    );
    assert_eq!(
        said.matches("couldn't be asked").count(),
        1,
        "it was said more than once: {said}"
    );
    assert!(
        !said.contains("doesn't hold") && !said.contains("error:"),
        "a derivation was blamed for a store that never answered, or the store's own line \
         reached a log read for lines beginning so: {said}"
    );
    assert_eq!(
        fs::read_to_string(stand_in.path("validity-asked"))
            .expect("the store was asked")
            .lines()
            .count(),
        1,
        "a store that couldn't be asked was asked again"
    );
}

// A check's derivation is a word the flake chooses. Given to nix-store
// bare, one beginning `-` is an option: nix-store 2.35.6 took
// `--option cores 1` among the paths it was asked of.
#[test]
fn a_derivation_that_is_a_flags_word_never_reaches_nix_store() {
    let stand_in = StandIn::new("flag");
    let tree = stand_in.path("tree");
    fs::create_dir_all(&tree).expect("a tree");
    fs::write(tree.join("--option"), "").expect("a file named as a flag");
    fs::write(tree.join("relative.drv"), "").expect("a file named from the tree");
    stand_in.checks("base", BASE);
    stand_in.checks(
        "working",
        r#"{"a": "--option", "b": "b.drv", "new": "relative.drv", "vm-x": "v2.drv"}"#,
    );

    let ran = stand_in.run_from(&tree, &["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert!(
        !stand_in.path("flags-taken").exists(),
        "nix-store took a word the flake chose as an option: {}",
        fs::read_to_string(stand_in.path("flags-taken")).unwrap_or_default()
    );
    assert!(
        !stand_in.path("validity-asked").exists(),
        "the store was asked of a word that is no path of its own: {}",
        fs::read_to_string(stand_in.path("validity-asked")).unwrap_or_default()
    );
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!("{NAMED} {flake}.new {flake}.a\n"),
        "a derivation named from the run's folder was built as a file of the store's"
    );
}

// A file's name can hold an escape, which said in the run's log would
// reach the terminal of whoever reads it. A line's end in one could
// never be said: the store's answer is read a line a path. So the name
// here is one the store names whole, and the log is read for it.
#[test]
fn a_derivation_whose_name_holds_an_escape_is_never_said() {
    let stand_in = StandIn::new("escape");
    let planted = stand_in.path("n\u{1b}[2Jplanted.drv");
    fs::write(&planted, "").expect("a file whose name holds an escape");
    fs::write(stand_in.path("invalid"), format!("{}\n", planted.display())).expect("written");
    stand_in.checks("base", BASE);
    stand_in.checks(
        "working",
        &serde_json::json!({"a": "a2.drv", "b": "b.drv", "new": planted, "vm-x": "v2.drv"})
            .to_string(),
    );

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert!(
        !text(&ran.stderr).contains('\u{1b}') && !text(&ran.stderr).contains("planted"),
        "a derivation's name with an escape in it was said in the log: {:?}",
        text(&ran.stderr)
    );
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!("{NAMED} {flake}.new {flake}.a\n"),
        "a derivation whose name holds an escape was built from its file"
    );
}

// A real derivation's path is the store's folder, one name and `.drv`.
// A flake can write another word: nix-store 2.35.6 failed the whole ask
// for one path outside its store, asked of `/nix/store//x.drv` or
// `/nix/store/./x.drv` it named `/nix/store/x.drv`, which matches no
// word asked, and asked of a file within a path it holds it answered
// for that path. None may cost the other derivations their answer,
// however many of a flake's words are written so: here most are, in
// one folder, which a store's folder taken from the words would be.
#[test]
fn a_word_outside_the_stores_folder_or_spelled_otherwise_costs_no_other_its_answer() {
    let stand_in = StandIn::new("shape");
    // A folder outside the store, a stand-in's so that it goes with the
    // case, also when the case fails.
    let elsewhere = StandIn::new("shape-elsewhere");
    fs::create_dir_all(stand_in.path("within")).expect("a folder in the store");
    let held = stand_in.path("n.drv");
    let unheld = stand_in.path("a2.drv");
    let outside = ["c", "f", "g"].map(|name| elsewhere.path(&format!("{name}.drv")));
    let respelled = stand_in.path("./d.drv");
    let within = stand_in.path("within/e.drv");
    for file in [&held, &unheld, &within, &stand_in.path("d.drv")]
        .into_iter()
        .chain(&outside)
    {
        fs::write(file, "").expect("a derivation");
    }
    fs::write(
        stand_in.path("invalid"),
        format!(
            "{}\n{}\n",
            unheld.display(),
            stand_in.path("d.drv").display()
        ),
    )
    .expect("written");
    stand_in.checks("base", BASE);
    stand_in.checks(
        "working",
        &serde_json::json!({
            "a": unheld, "b": "b.drv", "c": outside[0], "d": respelled, "e": within,
            "f": outside[1], "g": outside[2], "new": held, "vm-x": "v2.drv"
        })
        .to_string(),
    );

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!(
            "{NAMED} {flake}.c {flake}.d {flake}.e {flake}.f {flake}.g {}^* {flake}.a\n",
            held.display()
        ),
        "a word that is no path of the store's own cost another derivation its answer, or \
         was built from its file"
    );
    let said = text(&ran.stderr);
    assert!(
        said.contains("a's derivation") && !said.contains("couldn't be asked"),
        "the store's answer of a wasn't heard: {said}"
    );
    // Which checks went to the flake for their word's shape is said by
    // their names, which are held to a name's letters; the words aren't.
    assert!(
        said.contains(
            "changed-checks: built from the flake, as their derivations aren't written as \
             paths in the store's folder: c, d, e, f, g\n"
        ),
        "the checks whose words were passed over weren't named: {said}"
    );
    let asked = fs::read_to_string(stand_in.path("validity-asked")).expect("the store was asked");
    assert_eq!(
        asked,
        format!(
            "--print-invalid -- {} {}\n",
            unheld.display(),
            held.display()
        ),
        "the store wasn't asked once, of the paths of its own alone"
    );
}

// The store names a path as it spells it, so a name that wasn't asked
// of is of a path asked under a spelling nobody foresaw, and what the
// store said of the paths that were asked isn't known: here it named
// one of them too, which is taken at its word like the other.
#[test]
fn an_answer_naming_a_path_that_wasnt_asked_of_leaves_each_file_at_its_word() {
    let stand_in = StandIn::new("named-also");
    let new = stand_in.path("n.drv");
    let changed = stand_in.path("a2.drv");
    fs::write(&new, "").expect("a derivation");
    fs::write(&changed, "").expect("a derivation");
    fs::write(
        stand_in.path("names-also"),
        format!("{}\n", stand_in.path("another.drv").display()),
    )
    .expect("written");
    fs::write(stand_in.path("invalid"), format!("{}\n", new.display())).expect("written");
    stand_in.checks("base", BASE);
    stand_in.checks(
        "working",
        &serde_json::json!({"a": changed, "b": "b.drv", "new": new, "vm-x": "v2.drv"}).to_string(),
    );

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        stand_in.built(),
        format!("{BUILT} {}^* {}^*\n", new.display(), changed.display()),
        "an answer that named a path not asked of was taken as one"
    );
    let said = text(&ran.stderr);
    assert!(
        said.matches("couldn't be asked").count() == 1
            && said.contains("nix-store named a path it wasn't asked of"),
        "that the store's answer was none wasn't said once: {said}"
    );
}

#[test]
fn a_check_told_it_passed_at_this_commit_isnt_built_again() {
    // A run sent to a builder whose store was new built again what an
    // earlier builder had passed: 631 s, then 1608 s, on 3 November.
    let stand_in = StandIn::new("passed");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("clean"), "").expect("written");
    let arguments = ["--system", "x86_64-linux", "--here"];
    // The tree is its commit here, so the flake's word names it.
    let repo = stand_in.path("repo");
    let flake = format!(
        "git+file://{}?rev=fedcba9876543210fedc#checks.x86_64-linux",
        repo.display()
    );

    let ran = stand_in.run_told(
        &arguments,
        &[("CHANGED_CHECKS_PASSED", "fedcba9876543210fedc a")],
    );

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        text(&ran.stdout),
        "KIND     CHECK\nadded    new\nchanged  a\nchanged  vm-x\nremoved  gone\n",
        "what changed is still named"
    );
    assert!(
        text(&ran.stderr).contains("a passed at fedcba987654 already, so it isn't built again"),
        "{}",
        text(&ran.stderr)
    );
    assert_eq!(stand_in.built(), format!("{BUILT} {flake}.new\n"));

    fs::remove_file(stand_in.path("built")).expect("removed");
    let ran = stand_in.run_told(
        &arguments,
        &[("CHANGED_CHECKS_PASSED", "fedcba9876543210fedc a new")],
    );
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(stand_in.built(), "", "with each passed, nothing is built");

    // Passes at another commit, or told a tree with changes, say nothing
    // of this one. A tree with changes is built as it stands, by a
    // word that names no commit.
    let as_it_stands = format!("git+file://{}#checks.x86_64-linux", repo.display());
    for (label, told) in [
        ("another commit", "0123456789abcdef0123 a new"),
        ("changes", ""),
    ] {
        let (told, flake, asked) = if told.is_empty() {
            fs::remove_file(stand_in.path("clean")).expect("removed");
            ("fedcba9876543210fedc a new", &as_it_stands, NAMED)
        } else {
            (told, &flake, BUILT)
        };
        let ran = stand_in.run_told(&arguments, &[("CHANGED_CHECKS_PASSED", told)]);
        assert!(ran.status.success(), "{label}: {}", text(&ran.stderr));
        assert_eq!(
            stand_in.built(),
            format!("{asked} {flake}.new {flake}.a\n"),
            "{label}"
        );
        fs::remove_file(stand_in.path("built")).expect("removed");
    }
}

#[test]
fn a_check_that_stops_evaluating_fails_the_run_and_nothing_is_built() {
    let stand_in = StandIn::new("broken");
    stand_in.checks("base", BASE);
    stand_in.checks(
        "working",
        r#"{"a": null, "b": "b.drv", "gone": "g.drv", "vm-x": "v.drv"}"#,
    );

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build"]);

    assert_eq!(ran.status.code(), Some(1));
    assert_eq!(text(&ran.stdout), "KIND    CHECK\nbroken  a\n");
    assert_eq!(stand_in.built(), "");
}

/// A stand-in whose tree's checks read a built path as they are
/// evaluated: every chunk of them where `held` is empty, and else the
/// chunk naming the check `held` gives in quotes.
fn reading_built(test: &str, held: &str) -> StandIn {
    let stand_in = StandIn::new(test);
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("reads-built"), held).expect("written");
    stand_in
}

/// The sides asked with reads of built paths refused, in order.
fn refused(stand_in: &StandIn) -> String {
    fs::read_to_string(stand_in.path("refusing")).unwrap_or_default()
}

const ITS_OWN: &str = "this change has a check read a built path while it is evaluated";
const THE_TRACE: &str = "while calling the 'pathExists' builtin";

// On 7 December one round of the after-merge net spent 1343.6 s
// evaluating while Nix built packages inside the evaluation, for two
// checks that asked whether a package held a file.
#[test]
fn a_change_whose_check_reads_a_built_path_fails_with_nixs_trace_of_it() {
    let stand_in = reading_built("reads-built", "");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build"]);

    assert_eq!(ran.status.code(), Some(1), "{}", text(&ran.stderr));
    let said = text(&ran.stderr);
    assert!(
        said.contains(ITS_OWN)
            && said.contains("look at the built file in the check's build instead"),
        "a change that brought the read wasn't told it is its own: {said}"
    );
    assert_eq!(
        said.matches(THE_TRACE).count(),
        1,
        "the trace that names the read wasn't asked for once: {said}"
    );
    assert_eq!(
        stand_in.built(),
        "",
        "a tree that couldn't be read was built"
    );
}

#[test]
fn a_vm_tests_read_of_a_built_path_fails_the_run_as_any_checks_does() {
    let stand_in = reading_built("reads-built-vm", "\"vm-x\"");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert_eq!(ran.status.code(), Some(1), "{}", text(&ran.stderr));
    let said = text(&ran.stderr);
    assert!(
        said.contains(ITS_OWN) && said.contains(THE_TRACE),
        "a VM test's read of a built path wasn't refused: {said}"
    );
}

// A branch cut before main mended such a read still holds it, and so
// would every branch once one reached main: neither is the change's.
#[test]
fn a_read_the_base_holds_too_is_said_and_its_checks_evaluated_as_before() {
    let stand_in = reading_built("reads-built-at-base", "");
    fs::write(stand_in.path("base-reads-built"), "").expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let said = text(&ran.stderr);
    assert!(
        said.contains("does at the base, so it isn't taken as this change's")
            && said.contains("Take main in if it has mended the read since this base"),
        "a read the base holds wasn't said to be the base's: {said}"
    );
    assert!(
        !said.contains(ITS_OWN) && !said.contains(THE_TRACE),
        "a read the base holds was taken as the change's: {said}"
    );
    assert_ne!(stand_in.built(), "", "what the change moved wasn't built");
}

// The after-merge net names what moved with main's head as its tree: a
// read refused there would stop every round until main was mended.
#[test]
fn a_run_that_only_names_what_moved_refuses_no_read_of_a_built_path() {
    let stand_in = reading_built("reads-built-named", "");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--name-only"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        refused(&stand_in),
        "",
        "a run that builds nothing asked with reads refused"
    );
}

#[test]
fn an_evaluation_refusing_reads_that_fails_otherwise_fails_in_nixs_own_words() {
    let stand_in = StandIn::new("refusing-fails-otherwise");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("tree-chunk-fails"), "").expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build"]);

    assert_eq!(ran.status.code(), Some(1), "{}", text(&ran.stderr));
    let said = text(&ran.stderr);
    assert!(
        said.contains("the tree's chunk was killed") && said.contains("failed: exit status: 1"),
        "what Nix said of an evaluation that failed wasn't passed on: {said}"
    );
    assert!(
        !said.contains(ITS_OWN) && refused(&stand_in) == "working\n",
        "a failure that was no read of a built path was asked of the base: {said}"
    );
}

// A commit's derivations are kept by whichever run evaluated it first,
// and `merge-net needs`, which refuses nothing, is often that run.
#[test]
fn a_commit_kept_by_a_run_that_refused_nothing_is_evaluated_again_before_a_merge() {
    let stand_in = reading_built("reads-built-kept", "");
    fs::write(stand_in.path("clean"), "").expect("written");
    let named = stand_in.run(&["--system", "x86_64-linux", "--name-only"]);
    assert!(named.status.success(), "{}", text(&named.stderr));

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build"]);

    assert_eq!(ran.status.code(), Some(1), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains(ITS_OWN),
        "a commit kept by a run that refused nothing wasn't evaluated again: {}",
        text(&ran.stderr)
    );
}

#[test]
fn a_commit_evaluated_with_reads_refused_is_not_evaluated_again() {
    let stand_in = StandIn::new("refused-once");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("clean"), "").expect("written");
    let first = stand_in.run(&["--system", "x86_64-linux", "--build"]);
    assert!(first.status.success(), "{}", text(&first.stderr));
    let once = refused(&stand_in);

    let again = stand_in.run(&["--system", "x86_64-linux", "--build"]);

    assert!(again.status.success(), "{}", text(&again.stderr));
    assert_eq!(
        refused(&stand_in),
        once,
        "a commit evaluated with reads refused was evaluated so again"
    );
}

#[test]
fn a_run_building_no_vm_test_builds_while_it_evaluates_the_vm_tests() {
    // On 11 November the 90 VM tests were 11% of the checks but half of
    // each run's evaluating, and a gate builds none of them, so its build
    // waited minutes on evaluations it never used.
    let stand_in = StandIn::new("beside");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("vm-beside-build"), "").expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        text(&ran.stdout),
        "KIND     CHECK\nadded    new\nchanged  a\nchanged  vm-x\nremoved  gone\n",
        "every check is named, the VM test among them"
    );
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!("{NAMED} {flake}.new {flake}.a\n"),
        "the ordinary checks alone are built"
    );
}

#[test]
fn a_vm_test_that_stops_evaluating_beside_the_build_still_fails_the_run() {
    let stand_in = StandIn::new("beside-broken");
    stand_in.checks("base", BASE);
    stand_in.checks(
        "working",
        r#"{"a": "a2.drv", "b": "b.drv", "new": "n.drv", "vm-x": null}"#,
    );
    fs::write(stand_in.path("vm-beside-build"), "").expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    assert_eq!(ran.status.code(), Some(1), "{}", text(&ran.stderr));
    assert_eq!(
        text(&ran.stdout),
        "KIND     CHECK\nadded    new\nchanged  a\nremoved  gone\nbroken   vm-x\n",
        "the VM test that stopped evaluating is named with the rest"
    );
}

#[test]
fn the_base_is_evaluated_once_and_kept_by_its_commit() {
    let stand_in = StandIn::new("kept");
    stand_in.checks("base", BASE);
    stand_in.checks("working", BASE);
    let first = stand_in.run(&["--system", "x86_64-linux"]);
    assert!(
        first.status.success(),
        "the first run failed: {}",
        text(&first.stderr)
    );
    // Were the base evaluated again, its checks would now all be removed.
    stand_in.checks("base", "{}");

    let ran = stand_in.run(&["--system", "x86_64-linux"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(text(&ran.stdout), "");
    let kept = Path::new("cache/changed-checks/0123456789abcdef0123-x86_64-linux.json");
    assert!(
        stand_in.folder.join(kept).exists(),
        "the base's checks weren't kept at {}",
        stand_in.folder.join(kept).display()
    );
    let runs = stand_in.runs();
    assert_eq!(runs.len(), 2, "both runs logged: {runs:?}");
    assert_eq!(evaluated(&runs[0]), ["base", "tree"], "{}", runs[0]);
    assert_eq!(evaluated(&runs[1]), ["tree"], "{}", runs[1]);
    assert_eq!(runs[1]["base"], "0123456789abcdef0123", "{}", runs[1]);
    assert_eq!(runs[1]["named"], 0, "{}", runs[1]);
    let chunks: Vec<&serde_json::Value> = runs[0]["evaluated"][1]["chunks"]
        .as_array()
        .expect("the tree's chunks")
        .iter()
        .map(|chunk| &chunk["checks"])
        .collect();
    assert_eq!(
        chunks,
        [3, 1],
        "the tree's ordinary checks, then its VM test: {}",
        runs[0]
    );
}

#[test]
fn a_clean_tree_is_kept_by_its_commit() {
    let stand_in = StandIn::new("clean");
    stand_in.checks("base", BASE);
    stand_in.checks("working", BASE);
    fs::write(stand_in.path("clean"), "").expect("written");
    let first = stand_in.run(&["--system", "x86_64-linux"]);
    assert!(
        first.status.success(),
        "the first run failed: {}",
        text(&first.stderr)
    );
    // Were the tree evaluated again, its checks would now all be removed.
    stand_in.checks("working", "{}");

    let ran = stand_in.run(&["--system", "x86_64-linux"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(text(&ran.stdout), "");
    let kept = Path::new("cache/changed-checks/fedcba9876543210fedc-x86_64-linux.json");
    assert!(
        stand_in.folder.join(kept).exists(),
        "the clean tree's checks weren't kept at {}",
        stand_in.folder.join(kept).display()
    );
    let runs = stand_in.runs();
    assert_eq!(evaluated(&runs[0]), ["base", "tree"], "{}", runs[0]);
    assert!(evaluated(&runs[1]).is_empty(), "{}", runs[1]);
}

#[test]
fn a_base_holding_a_tree_kept_at_another_commit_evaluates_nothing() {
    // On 28 November the train landed each candidate on main as a commit of
    // its own holding the candidate's tree, and its next run evaluated that
    // commit again as its base.
    let stand_in = StandIn::new("landed-tree");
    stand_in.checks("base", BASE);
    stand_in.checks("working", BASE);
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(stand_in.path("tree.fedcba9876543210fedc"), "landed").expect("written");
    fs::write(stand_in.path("tree.1a96207100000000000a"), "landed").expect("written");
    let first = stand_in.run(&["--system", "x86_64-linux"]);
    assert!(first.status.success(), "{}", text(&first.stderr));
    // Were the base evaluated, its checks would now all be removed.
    stand_in.checks("base", "{}");

    let ran = stand_in.run(&["--base", "older", "--system", "x86_64-linux"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(text(&ran.stdout), "");
    assert!(
        text(&ran.stderr).contains("1a9620710000 holds the tree landed"),
        "{}",
        text(&ran.stderr)
    );
    let runs = stand_in.runs();
    assert!(evaluated(&runs[1]).is_empty(), "{}", runs[1]);
}

#[test]
fn two_chunks_are_evaluated_at_once() {
    let stand_in = StandIn::new("at-once");
    // Ninety ordinary checks are three chunks: forty, forty and ten.
    let many: serde_json::Map<String, serde_json::Value> = (0..90)
        .map(|at| (format!("check-{at}"), format!("{at}.drv").into()))
        .collect();
    let many = serde_json::to_string(&many).expect("derivations");
    stand_in.checks("base", &many);
    stand_in.checks("working", &many);
    fs::write(stand_in.path("meet"), "").expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(text(&ran.stdout), "");
    let runs = stand_in.runs();
    let chunks: Vec<&serde_json::Value> = runs[0]["evaluated"][0]["chunks"]
        .as_array()
        .expect("the base's chunks")
        .iter()
        .map(|chunk| &chunk["checks"])
        .collect();
    assert_eq!(chunks, [40, 40, 10], "logged in their order: {}", runs[0]);
}
