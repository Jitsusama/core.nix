//! When a kept pass stands for a candidate, case by case, each against a
//! repository, a state folder and a folder of nix-offload's passes of its
//! own, read through the same git, records and `needs` lines the train
//! reads on a machine.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::super::landing::Landing;
use super::super::splitting::Splitting;
use super::super::tests::{change, git_in, merging, root};
use super::super::{Rider, Run, after_landing, board, cut, fell_folder, folder};
use super::{Kept, Stood, said, stood};
use crate::gated::{self, Named, Said};
use crate::rules::heard::named_by_git;

/// The list of areas the stand-in main holds.
const LIST: &str = "boot: modules/boot/* => vm-boot-*\n";

/// A train's world: a repository whose main holds the list of areas, the
/// net's state folder, and nix-offload's folder of passes.
struct World {
    root: PathBuf,
    repo: PathBuf,
    passed: PathBuf,
    /// Main's first commit.
    main: String,
    /// What the merge-net asked was built from: main's list alone.
    built: String,
    /// The name git gives main's list.
    list: String,
}

impl World {
    fn named(name: &str) -> Self {
        let root = root(&format!("stood-{name}"));
        let repo = root.join("repo");
        let passed = root.join("offload-passed");
        let list_folder = repo.join("tools/merge-net");
        fs::create_dir_all(&list_folder).unwrap();
        fs::create_dir_all(&passed).unwrap();
        git_in(&repo, &["init", "--quiet", "-b", "main"]).unwrap();
        fs::write(list_folder.join("must-run.txt"), LIST).unwrap();
        fs::write(repo.join("shared"), "main\n").unwrap();
        git_in(&repo, &["add", "."]).unwrap();
        git_in(&repo, &["commit", "--quiet", "-m", "base"]).unwrap();
        let main = git_in(&repo, &["rev-parse", "HEAD"]).unwrap();
        let list = git_in(&repo, &["rev-parse", "main:tools/merge-net/must-run.txt"]).unwrap();
        Self {
            built: format!("{list} must-run.txt\n"),
            root,
            repo,
            passed,
            main,
            list,
        }
    }

    fn kept(&self) -> Kept<'_> {
        Kept {
            root: &self.root,
            checkout: &self.repo,
            passed: Some(self.passed.clone()),
            built: &self.built,
        }
    }

    fn git(&self, arguments: &[&str]) -> String {
        git_in(&self.repo, arguments).unwrap()
    }

    /// A change of `file` to `words` on `from`: its head.
    fn change(&self, from: &str, file: &str, words: &str) -> String {
        change(&self.repo, from, file, words)
    }

    /// The candidate the train cuts on `base` from `riders`, and the
    /// heads it merged.
    fn candidate(&self, base: &str, riders: &[&str]) -> (String, Vec<String>) {
        let mergings: Vec<_> = riders
            .iter()
            .zip(1..)
            .map(|(head, number)| merging(head, number))
            .collect();
        let git = |arguments: &[&str]| git_in(&self.repo, arguments);
        let done = cut(&git, base, &mergings).unwrap();
        assert!(done.conflicted.is_empty(), "a rider conflicted: {done:?}");
        (self.git(&["rev-parse", "HEAD"]), done.merged)
    }

    fn tree(&self, commit: &str) -> String {
        self.git(&["rev-parse", &format!("{commit}^{{tree}}")])
    }

    /// Keep, as nix-offload does, a gate that built what it named at
    /// `commit` and a pass of each of the whole checks `tests`.
    fn passes(&self, commit: &str, tests: &[&str]) {
        fs::write(self.passed.join(commit), record(&built_gate(), tests)).unwrap();
    }

    /// Keep a `needs` asked at `commit` that named `tests` to run whole,
    /// answered by `program` from main's list.
    fn heard_by(&self, commit: &str, tests: &[&str], program: &str) {
        self.heard_from(commit, tests, program, &self.list);
    }

    /// Keep a `needs` asked at `commit` that named `tests` to run whole,
    /// answered by `program` from the list git names `list`.
    fn heard_from(&self, commit: &str, tests: &[&str], program: &str, list: &str) {
        let named = Named {
            whole: tests.iter().map(|test| (*test).to_owned()).collect(),
            subtests: Vec::new(),
        };
        let said = Said {
            list: Some(list),
            by: Some(program),
            named: Some(&named),
        };
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.root.join("needs.jsonl"))
            .unwrap()
            .write_all(gated::line(10, commit, 1, gated::Asked::Gate, said).as_bytes())
            .unwrap();
    }

    /// Keep a `needs` asked at `commit`, answered by the merge-net
    /// asked, that named `tests` to run whole.
    fn heard(&self, commit: &str, tests: &[&str]) {
        self.heard_by(commit, tests, &named_by_git(&self.built).unwrap());
    }

    /// A rider on main that changed `file`, with the whole pass `ready`
    /// takes kept at its head: its gate, its `needs`, and each of the
    /// two VM tests that named.
    fn passed_rider(&self, file: &str) -> String {
        let head = self.change(&self.main, file, "theirs\n");
        self.passes(&head, &["vm-a", "vm-b"]);
        self.heard(&head, &["vm-a", "vm-b"]);
        head
    }

    /// What stands for the candidate of `riders` cut on `base`.
    fn stood(&self, base: &str, riders: &[&str]) -> Option<Stood> {
        let (candidate, merged) = self.candidate(base, riders);
        stood(&self.kept(), base, &candidate, &merged)
    }

    fn clear(self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

/// The line nix-offload keeps for a changed-checks run that built what
/// it named.
fn built_gate() -> String {
    format!(
        "{}\n",
        json!({ "dir": null, "printed": "changed  vm-a\n", "run": ["--system", "x86_64-linux"] })
    )
}

/// A record of `gate` and a pass of each of the whole checks `tests`.
fn record(gate: &str, tests: &[&str]) -> String {
    let checks: Vec<String> = tests
        .iter()
        .map(|test| json!({ "check": format!("checks.x86_64-linux.{test}"), "dir": null }))
        .map(|check| format!("{check}\n"))
        .collect();
    format!("{gate}{}", checks.concat())
}

// The common train: one rider whose head already holds main's tip, so
// the merge the train makes holds that head's tree.
#[test]
fn a_candidate_holding_the_tree_a_rider_passed_at_lands_on_that_pass() {
    let world = World::named("equal");
    let head = world.passed_rider("apart");
    let (candidate, merged) = world.candidate(&world.main, &[&head]);
    assert_ne!(candidate, head, "the candidate is the train's own merge");
    let stands = stood(&world.kept(), &world.main, &candidate, &merged);
    assert_eq!(
        stands,
        Some(Stood {
            tree: world.tree(&head),
            commit: head.clone(),
        }),
        "a candidate whose tree is the tree its rider passed at wasn't landed on that pass"
    );
    let said = said(&candidate, &stands.unwrap());
    for part in [
        candidate.as_str(),
        world.tree(&head).as_str(),
        head.as_str(),
        "with no run",
    ] {
        assert!(
            said.contains(part),
            "the train's word lacks {part:?}: {said}"
        );
    }
    world.clear();
}

#[test]
fn a_candidate_a_file_apart_from_the_tree_that_passed_runs() {
    let world = World::named("a-file-apart");
    let head = world.passed_rider("apart");
    // Main moves one file beside the rider, none of its own.
    let moved = world.change(&world.main, "beside", "mains\n");
    let (candidate, merged) = world.candidate(&moved, &[&head]);
    let apart = world.git(&["diff", "--name-only", &head, &candidate]);
    assert_eq!(apart, "beside", "the trees aren't one file apart: {apart}");
    assert_eq!(
        stood(&world.kept(), &moved, &candidate, &merged),
        None,
        "a pass stood for a candidate one file apart from the tree it was kept at"
    );
    // The same pass stands once the candidate's tree is its own.
    assert!(
        world.stood(&world.main, &[&head]).is_some(),
        "the pass a file kept from standing doesn't stand for its own tree either"
    );
    world.clear();
}

#[test]
fn a_pass_short_one_vm_test_needs_named_runs() {
    let world = World::named("short-a-test");
    let head = world.change(&world.main, "apart", "theirs\n");
    world.heard(&head, &["vm-a", "vm-b"]);
    world.passes(&head, &["vm-a"]);
    assert_eq!(
        world.stood(&world.main, &[&head]),
        None,
        "a pass stood though a VM test needs named has no pass kept at its commit"
    );
    // Subtests of it sent with words pass no test named whole.
    let sent = json!({
        "dir": null,
        "subtests": "subtests { check = \"vm-b\"; words = [ \"a\" ]; }",
    });
    let short = format!("{}{sent}\n", record(&built_gate(), &["vm-a"]));
    fs::write(world.passed.join(&head), short).unwrap();
    assert_eq!(
        world.stood(&world.main, &[&head]),
        None,
        "a pass stood on one subtest of a VM test needs named whole"
    );
    world.passes(&head, &["vm-a", "vm-b"]);
    assert!(
        world.stood(&world.main, &[&head]).is_some(),
        "a pass with every VM test needs named kept didn't stand"
    );
    world.clear();
}

#[test]
fn two_riders_whose_join_is_neither_ones_tree_run() {
    let world = World::named("two-riders");
    let (one, other) = (world.passed_rider("one"), world.passed_rider("other"));
    assert_eq!(
        world.stood(&world.main, &[&one, &other]),
        None,
        "a pass stood for a join of two riders that holds neither one's tree"
    );
    // Only the join of them all counts: a rider that holds the other
    // and main's tip passed at the join's own tree.
    let both = world.change(&one, "other", "theirs\n");
    world.passes(&both, &["vm-a", "vm-b"]);
    world.heard(&both, &["vm-a", "vm-b"]);
    assert_eq!(
        world.stood(&world.main, &[&one, &both]),
        Some(Stood {
            tree: world.tree(&both),
            commit: both.clone(),
        }),
        "the pass at the rider holding every other didn't stand for their join"
    );
    world.clear();
}

#[test]
fn a_rider_that_fell_at_its_head_runs() {
    let world = World::named("fell");
    let head = world.passed_rider("apart");
    fs::create_dir_all(fell_folder(&world.root)).unwrap();
    fs::write(fell_folder(&world.root).join(&head), "it failed alone\n").unwrap();
    assert_eq!(
        world.stood(&world.main, &[&head]),
        None,
        "a pass stood for a rider that fell off the train at its head"
    );
    // Nor does the pass of a commit that fell stand for a rider pushed
    // again with the same tree.
    world.git(&["checkout", "--quiet", "--detach", &head]);
    world.git(&["commit", "--quiet", "--allow-empty", "-m", "again"]);
    let again = world.git(&["rev-parse", "HEAD"]);
    assert_eq!(
        world.stood(&world.main, &[&again]),
        None,
        "the pass of a commit that fell off the train stood for a rider holding its tree"
    );
    fs::remove_file(fell_folder(&world.root).join(&head)).unwrap();
    assert_eq!(
        world
            .stood(&world.main, &[&again])
            .map(|stood| stood.commit),
        Some(head.clone()),
        "the pass of a commit that never fell didn't stand for a rider holding its tree"
    );
    assert!(
        world.stood(&world.main, &[&head]).is_some(),
        "a rider that never fell didn't land on its pass"
    );
    world.clear();
}

// A rider that fell runs again alone, whatever else holds its tree.
#[test]
fn a_rider_that_fell_runs_though_another_commit_holds_the_tree() {
    let world = World::named("fell-beside");
    let head = world.change(&world.main, "apart", "theirs\n");
    let (gated, _) = world.candidate(&world.main, &[&head]);
    world.git(&["branch", "gated", &gated]);
    world.passes(&gated, &[]);
    world.heard(&gated, &[]);
    world.git(&["checkout", "--quiet", "--detach", &head]);
    world.git(&["commit", "--quiet", "--allow-empty", "-m", "again"]);
    let again = world.git(&["rev-parse", "HEAD"]);
    assert_eq!(
        world
            .stood(&world.main, &[&again])
            .map(|stood| stood.commit),
        Some(gated),
        "the pass of a commit holding the rider's tree didn't stand for it"
    );
    fs::create_dir_all(fell_folder(&world.root)).unwrap();
    fs::write(fell_folder(&world.root).join(&again), "it failed alone\n").unwrap();
    assert_eq!(
        world.stood(&world.main, &[&again]),
        None,
        "a rider that fell at its head landed on another commit's pass"
    );
    world.clear();
}

// The rules for which VM tests run may have moved on main since needs
// answered, as `ready` holds a head to (`rules/heard.rs`).
#[test]
fn a_needs_answered_from_a_list_main_names_more_than_runs() {
    let world = World::named("older-list");
    // The rider touches a file main's list names the boot tests for.
    fs::create_dir_all(world.repo.join("modules/boot")).unwrap();
    let head = world.change(&world.main, "modules/boot/splash", "theirs\n");
    world.passes(&head, &[]);
    // A list from before main named that area, held by git as a file's
    // text is.
    fs::write(
        world.root.join("older"),
        "disk: modules/disk/* => vm-disk-*\n",
    )
    .unwrap();
    let older = world.root.join("older").display().to_string();
    let older = world.git(&["hash-object", "-w", &older]);
    let program = named_by_git(&world.built).unwrap();
    world.heard_from(&head, &[], &program, &older);
    assert_eq!(
        world.stood(&world.main, &[&head]),
        None,
        "a pass stood on a needs answered from a list main names more than, for its files"
    );
    world.heard(&head, &[]);
    assert!(
        world.stood(&world.main, &[&head]).is_some(),
        "a needs answered from main's own list didn't stand"
    );
    world.clear();
}

#[test]
fn a_pass_another_merge_net_than_mains_answered_runs() {
    let world = World::named("another-program");
    let head = world.change(&world.main, "apart", "theirs\n");
    world.passes(&head, &["vm-a"]);
    world.heard_by(&head, &["vm-a"], &"0".repeat(40));
    assert_eq!(
        world.stood(&world.main, &[&head]),
        None,
        "a pass stood on a needs another merge-net answered"
    );
    world.heard(&head, &["vm-a"]);
    assert!(
        world.stood(&world.main, &[&head]).is_some(),
        "a needs asked again of this merge-net didn't stand"
    );
    // A merge-net main no longer builds answers by rules main has left.
    let (candidate, merged) = world.candidate(&world.main, &[&head]);
    let older = Kept {
        built: "0000000000000000000000000000000000000000 must-run.txt\n",
        ..world.kept()
    };
    world.heard_by(&head, &["vm-a"], &named_by_git(older.built).unwrap());
    assert_eq!(
        stood(&older, &world.main, &candidate, &merged),
        None,
        "a merge-net main doesn't build landed a candidate with no run"
    );
    world.clear();
}

#[test]
fn a_commit_no_gate_built_at_or_needs_wasnt_asked_at_runs() {
    let world = World::named("ungated");
    let head = world.change(&world.main, "apart", "theirs\n");
    world.heard(&head, &[]);
    assert_eq!(
        world.stood(&world.main, &[&head]),
        None,
        "a pass stood where no gate was kept"
    );
    // A run that only named what moved built nothing.
    let named = json!({ "dir": null, "printed": "", "run": ["--name-only"] });
    fs::write(world.passed.join(&head), format!("{named}\n")).unwrap();
    assert_eq!(
        world.stood(&world.main, &[&head]),
        None,
        "a pass stood on a run that built nothing"
    );
    // A run against a base main doesn't hold named less than a merge
    // onto main moves.
    let stacked = json!({ "dir": null, "printed": "", "run": ["--base", head] });
    fs::write(world.passed.join(&head), format!("{stacked}\n")).unwrap();
    assert_eq!(
        world.stood(&world.main, &[&head]),
        None,
        "a pass stood on a run against a base main doesn't hold"
    );
    world.passes(&head, &[]);
    assert!(
        world.stood(&world.main, &[&head]).is_some(),
        "a gate and a needs that named no test didn't stand"
    );
    let unheard = world.change(&world.main, "unheard", "theirs\n");
    world.passes(&unheard, &[]);
    assert_eq!(
        world.stood(&world.main, &[&unheard]),
        None,
        "a pass stood where needs was never asked"
    );
    world.clear();
}

// A join gated by its own commit on another machine, its record brought
// here, stands as a rider's head does.
#[test]
fn a_pass_brought_for_a_commit_holding_the_joins_tree_stands() {
    let world = World::named("brought");
    let one = world.change(&world.main, "one", "theirs\n");
    let other = world.change(&world.main, "other", "theirs\n");
    // Joined the other way round, so it is a commit of its own, and kept
    // on a branch of its own as the train cuts its own again.
    let (gated, _) = world.candidate(&world.main, &[&other, &one]);
    world.git(&["branch", "gated", &gated]);
    let brought = world.root.join("passed-elsewhere");
    fs::create_dir_all(&brought).unwrap();
    fs::write(brought.join(&gated), record(&built_gate(), &["vm-a"])).unwrap();
    world.heard(&gated, &["vm-a"]);
    let (candidate, merged) = world.candidate(&world.main, &[&one, &other]);
    assert_ne!(
        candidate, gated,
        "the join gated elsewhere is the train's own"
    );
    assert_eq!(
        stood(&world.kept(), &world.main, &candidate, &merged),
        Some(Stood {
            tree: world.tree(&candidate),
            commit: gated,
        }),
        "a pass brought for a commit holding the join's tree didn't stand for it"
    );
    world.clear();
}

// The record's seconds are what the train's runs cost, so a landing on
// a kept pass keeps none, and names the pass it landed on.
#[test]
fn a_landing_on_a_kept_pass_keeps_no_seconds_and_names_the_tree_and_the_commit() {
    let root = root("stood-record");
    let landed = |stood: Option<&Stood>, head: &str, landed: &str| -> Value {
        let rider = Rider {
            head: head.to_owned(),
            branch: format!("jitsusama/{head}"),
            at: 10,
            shares: false,
            tell: None,
        };
        board(&root, &rider).unwrap();
        let (mergings, merged) = ([merging(head, 1)], [head.to_owned()]);
        // Begun in the epoch's first second, so a run of its own took
        // seconds.
        let run = Run::of(&mergings, &merged, 1).on(stood);
        after_landing(
            &root,
            Landing::Landed(landed.to_owned()),
            &run,
            &mut Splitting::default(),
        );
        let kept = fs::read_to_string(folder(&root).join("landed.jsonl")).unwrap();
        serde_json::from_str(kept.lines().last().unwrap()).unwrap()
    };
    let stood = Stood {
        tree: "7".repeat(40),
        commit: "c".repeat(40),
    };
    let line = landed(Some(&stood), "a1", "m1");
    assert_eq!(
        (
            &line["seconds"],
            &line["tree"],
            &line["stood"],
            &line["heads"]
        ),
        (
            &json!(0),
            &json!(stood.tree),
            &json!(stood.commit),
            &json!(["a1"])
        ),
        "a landing on a kept pass didn't keep a run of no seconds naming its tree and the \
         commit whose pass stood: {line}"
    );
    let line = landed(None, "b2", "m2");
    assert!(
        line["seconds"].as_u64().is_some_and(|seconds| seconds > 0)
            && line.get("tree").is_none()
            && line.get("stood").is_none(),
        "a landing on a run of its own kept no seconds, or named a pass: {line}"
    );
    fs::remove_dir_all(&root).unwrap();
}
