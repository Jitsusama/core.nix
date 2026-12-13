//! A package that follows a ref: the commit the ref names is the one
//! swapped in, whatever its branch has taken since, and nothing off the
//! branch's own line, behind what is installed or named by another ref
//! is ever taken for it.

mod common;

use std::fs;
use std::time::SystemTime;

use common::{Fixture, git};
use pi_packages::config::{Config, Package};
use pi_packages::follows;
use pi_packages::run::{self, Done, Outcome, Pace};
use serde_json::{Value, json};

/// The ref the package follows.
const JUDGED: &str = "refs/judged/main";

/// The fixture's settings with its package following [`JUDGED`], beside
/// the same neighbour, which follows nothing.
fn following(fixture: &Fixture) -> Config {
    let mut config = fixture.config.clone();
    config.packages[0] = config.packages[0]
        .clone()
        .following(JUDGED)
        .expect("a ref to follow");
    config
}

fn head(fixture: &Fixture) -> String {
    git(&fixture.upstream, &["rev-parse", "HEAD"])
}

/// Have `name` say `commit` in the package's repository.
fn point(fixture: &Fixture, name: &str, commit: &str) {
    git(&fixture.upstream, &["update-ref", name, commit]);
}

fn update(config: &Config) -> Result<Outcome, String> {
    run::update_one(config, &config.packages[0], SystemTime::now(), None)
}

/// A commit a merge brought onto the branch, and the merge: the commit
/// is one the branch holds and never stood at.
fn merged_in(fixture: &Fixture) -> (String, String) {
    git(&fixture.upstream, &["checkout", "--quiet", "-b", "aside"]);
    fs::write(fixture.upstream.join("aside.txt"), "aside\n").expect("a file of its own");
    fixture.commit("aside");
    let aside = head(fixture);
    git(&fixture.upstream, &["checkout", "--quiet", "main"]);
    fixture.change("meanwhile");
    git(
        &fixture.upstream,
        &["merge", "--quiet", "--no-ff", "-m", "bring it in", "aside"],
    );
    (aside, head(fixture))
}

#[test]
fn the_commit_its_ref_names_is_swapped_in_though_the_branch_moved_past_it() {
    let fixture = Fixture::new();
    let config = following(&fixture);
    let first = head(&fixture);
    point(&fixture, JUDGED, &first);
    let installed = update(&config).expect("an update");
    fixture.change("second");
    let judged = head(&fixture);
    fixture.change("third");
    point(&fixture, JUDGED, &judged);

    let outcome = update(&config).expect("an update");

    assert_eq!(
        installed.done,
        Done::Moved {
            from: None,
            to: first.clone()
        },
        "the first install took another commit than the ref named"
    );
    assert_eq!(
        outcome.done,
        Done::Moved {
            from: Some(first),
            to: judged.clone()
        },
        "the update took another commit than the ref named"
    );
    assert_eq!(
        fixture.place().current_commit(),
        Some(judged),
        "current is elsewhere than the ref"
    );
}

#[test]
fn a_branch_that_moves_while_its_ref_stands_swaps_nothing() {
    let fixture = Fixture::new();
    let config = following(&fixture);
    let judged = head(&fixture);
    point(&fixture, JUDGED, &judged);
    update(&config).expect("an update");
    fixture.change("second");
    let built = fixture.versions();

    let outcome = update(&config).expect("an update");

    assert_eq!(
        outcome.done,
        Done::Current { commit: judged },
        "the branch's move swapped a commit in that the ref never named"
    );
    assert_eq!(fixture.versions(), built, "an unjudged commit was built");
}

#[test]
fn a_ref_behind_what_is_installed_moves_nothing_and_is_said() {
    let fixture = Fixture::new();
    let config = following(&fixture);
    let first = head(&fixture);
    point(&fixture, JUDGED, &first);
    fixture.update();
    fixture.advance("second");
    let second = head(&fixture);
    let built = fixture.versions();

    let outcome = update(&config).expect("an update");

    assert_eq!(
        outcome.done,
        Done::Stays {
            commit: second.clone(),
            names: Some(first),
        },
        "what is installed past its ref wasn't said to stay"
    );
    assert_eq!(
        fixture.place().current_commit(),
        Some(second),
        "an update stepped back to its ref"
    );
    assert_eq!(fixture.versions(), built, "a step back was built");
}

#[test]
fn a_ref_that_names_nothing_yet_keeps_what_is_installed() {
    let fixture = Fixture::new();
    let config = following(&fixture);
    let installed = head(&fixture);
    fixture.update();
    fixture.change("second");
    let built = fixture.versions();

    let outcome = update(&config).expect("an update");

    assert_eq!(
        outcome.done,
        Done::Stays {
            commit: installed,
            names: None,
        },
        "a package whose ref names nothing wasn't said to stay"
    );
    assert_eq!(
        fixture.versions(),
        built,
        "the branch's head was built with no ref to name it"
    );
}

#[test]
fn a_ref_that_names_nothing_yet_installs_nothing() {
    let fixture = Fixture::new();
    let config = following(&fixture);

    let refused = update(&config);

    assert!(
        refused
            .as_ref()
            .is_err_and(|why| why.contains("names no commit") && why.contains(JUDGED)),
        "a package was installed that its ref never named: {refused:?}"
    );
    assert_eq!(
        fixture.place().current_commit(),
        None,
        "the branch's head was installed"
    );
}

#[test]
fn a_branch_whose_name_ends_as_the_ref_does_is_not_taken_for_it() {
    // git reads `refs/judged/main`, where no ref is so named, as the
    // branch `refs/heads/refs/judged/main`.
    let fixture = Fixture::new();
    let config = following(&fixture);
    let installed = head(&fixture);
    fixture.update();
    fixture.change("second");
    let second = head(&fixture);
    point(&fixture, "refs/heads/refs/judged/main", &second);

    let outcome = update(&config).expect("an update");

    assert_eq!(
        outcome.done,
        Done::Stays {
            commit: installed,
            names: None,
        },
        "a branch was read as the ref"
    );
}

#[test]
fn a_ref_off_the_branch_is_refused_and_nothing_moves() {
    let fixture = Fixture::new();
    let config = following(&fixture);
    let first = head(&fixture);
    fixture.update();
    git(&fixture.upstream, &["checkout", "--quiet", "-b", "aside"]);
    fixture.change("aside");
    point(&fixture, JUDGED, &head(&fixture));
    git(&fixture.upstream, &["checkout", "--quiet", "main"]);
    let built = fixture.versions();

    let refused = update(&config);

    assert!(
        refused.as_ref().is_err_and(|why| why.contains("own line")),
        "a commit off main was taken: {refused:?}"
    );
    assert_eq!(
        fixture.place().current_commit(),
        Some(first),
        "current moved to a commit off main"
    );
    assert_eq!(fixture.versions(), built, "a refused commit was built");
}

#[test]
fn a_ref_at_a_commit_a_merge_brought_in_is_refused() {
    // The branch holds the commit and never stood at it: no gate judged
    // main there.
    let fixture = Fixture::new();
    let config = following(&fixture);
    let first = head(&fixture);
    fixture.update();
    let (aside, _merge) = merged_in(&fixture);
    point(&fixture, JUDGED, &aside);

    let refused = update(&config);

    assert!(
        refused.as_ref().is_err_and(|why| why.contains("own line")),
        "a commit main never stood at was taken: {refused:?}"
    );
    assert_eq!(
        fixture.place().current_commit(),
        Some(first),
        "current moved to a commit main never stood at"
    );
}

#[test]
fn a_head_its_repository_says_to_read_as_another_commit_adds_nothing_to_the_line() {
    // A mirror takes every ref, the ones under refs/replace too, by
    // which a repository says «read this commit as that one». Read so,
    // the branch's head would have whatever first parent its stand-in
    // was given, and a commit the branch never stood at would be on
    // its line.
    let fixture = Fixture::new();
    let config = following(&fixture);
    let first = head(&fixture);
    point(&fixture, JUDGED, &first);
    update(&config).expect("an update");
    git(&fixture.upstream, &["checkout", "--quiet", "-b", "aside"]);
    fixture.change("aside");
    let aside = head(&fixture);
    git(&fixture.upstream, &["checkout", "--quiet", "main"]);
    fixture.change("second");
    let second = head(&fixture);
    let tree = format!("{second}^{{tree}}");
    let stand_in = git(
        &fixture.upstream,
        &["commit-tree", &tree, "-p", &aside, "-m", "a stand-in"],
    );
    git(&fixture.upstream, &["replace", &second, &stand_in]);
    point(&fixture, JUDGED, &aside);

    let refused = update(&config);

    assert!(
        refused.as_ref().is_err_and(|why| why.contains("own line")),
        "a commit the branch never stood at was taken by its head's stand-in: {refused:?}"
    );
    assert_eq!(
        fixture.place().current_commit(),
        Some(first),
        "current moved to a commit the branch never stood at"
    );
}

#[test]
fn a_first_install_takes_what_its_ref_names_and_not_the_branchs_head() {
    let fixture = Fixture::new();
    let config = following(&fixture);
    let judged = head(&fixture);
    point(&fixture, JUDGED, &judged);
    fixture.change("second");

    let outcome = update(&config).expect("an update");

    assert_eq!(
        outcome.done,
        Done::Moved {
            from: None,
            to: judged.clone()
        },
        "a first install took another commit than its ref named"
    );
    assert_eq!(
        fixture.versions(),
        vec![judged],
        "a first install built more than what its ref named"
    );
}

#[test]
fn a_first_install_whose_ref_is_off_the_branch_installs_nothing() {
    let fixture = Fixture::new();
    let config = following(&fixture);
    git(&fixture.upstream, &["checkout", "--quiet", "-b", "aside"]);
    fixture.change("aside");
    point(&fixture, JUDGED, &head(&fixture));
    git(&fixture.upstream, &["checkout", "--quiet", "main"]);

    let refused = update(&config);

    assert!(
        refused.as_ref().is_err_and(|why| why.contains("own line")),
        "a first install took a commit off main: {refused:?}"
    );
    assert_eq!(
        fixture.place().current_commit(),
        None,
        "a commit off main was installed"
    );
}

#[test]
fn a_ref_at_a_merge_on_the_branch_is_taken() {
    let fixture = Fixture::new();
    let config = following(&fixture);
    fixture.update();
    let (_aside, merge) = merged_in(&fixture);
    point(&fixture, JUDGED, &merge);
    fixture.change("past it");

    update(&config).expect("an update");

    assert_eq!(
        fixture.place().current_commit(),
        Some(merge),
        "a landing's merge the ref named wasn't taken"
    );
}

#[test]
fn a_commit_named_by_hand_is_taken_over_the_ref() {
    let fixture = Fixture::new();
    let config = following(&fixture);
    let first = head(&fixture);
    point(&fixture, JUDGED, &first);
    update(&config).expect("an update");
    fixture.change("second");
    let cleared = head(&fixture);
    let key = config.packages[0].key.clone();

    let (_, named) = run::update_at(&config, SystemTime::now(), Pace::Now, &key, &cleared)
        .expect("the package has that key");
    let after = update(&config).expect("an update");

    assert_eq!(
        named.map(|outcome| outcome.done),
        Ok(Done::Moved {
            from: Some(first.clone()),
            to: cleared.clone()
        }),
        "a commit named by hand wasn't taken while a ref is followed"
    );
    assert_eq!(
        after.done,
        Done::Stays {
            commit: cleared,
            names: Some(first),
        },
        "the next update stepped back from the commit named by hand"
    );
    assert_eq!(
        fixture.neighbour().current_commit(),
        None,
        "a commit named for the package that follows a ref moved its neighbour"
    );
}

#[test]
fn a_package_told_no_ref_takes_its_branchs_head_whatever_a_ref_says() {
    let fixture = Fixture::new();
    let first = head(&fixture);
    point(&fixture, JUDGED, &first);
    fixture.change("second");
    let second = head(&fixture);

    fixture.update();

    assert_eq!(
        fixture.place().current_commit(),
        Some(second),
        "a package that follows no ref was held to one"
    );
}

#[test]
fn a_package_left_where_it_is_says_what_its_ref_names() {
    let behind = follows::stays("example.com/harness", "0123abcd", JUDGED, Some("89abcdef"));
    let unnamed = follows::stays("example.com/harness", "0123abcd", JUDGED, None);

    assert_eq!(
        behind,
        "example.com/harness: stays at 0123abcd, since refs/judged/main names 89abcdef, \
         which is behind it",
        "a ref behind what is installed is said some other way"
    );
    assert_eq!(
        unnamed,
        "example.com/harness: stays at 0123abcd, since refs/judged/main names no commit yet",
        "a ref that names nothing is said some other way"
    );
}

#[test]
fn a_package_at_what_its_ref_names_says_so_and_a_folder_says_what_it_is_at() {
    // A folder's version goes by the last commit to move the folder,
    // which is seldom the commit its ref names.
    let whole = follows::stands("example.com/harness", "0123abcd", JUDGED, None);
    let folder = follows::stands("example.com/harness", "0123abcd", JUDGED, Some("inside"));

    assert_eq!(
        whole, "example.com/harness: at 0123abcd, which refs/judged/main names",
        "a package at its ref's commit is said some other way"
    );
    assert_eq!(
        folder,
        "example.com/harness: at 0123abcd, the last to move inside under what \
         refs/judged/main names",
        "a folder is said to be at the commit its ref names"
    );
}

#[test]
fn the_settings_say_the_ref_a_package_follows() {
    let told = |package: Value| {
        Config::from_json(&json!({
            "root": "/root", "git": "git", "node": "node", "pnpm": "pnpm",
            "packages": [package],
        }))
        .map(|config| config.packages[0].follows.clone())
    };

    let following =
        told(json!({ "url": "https://example.org/someone/package", "follows": JUDGED }));
    let plain = told(json!({ "url": "https://example.org/someone/package" }));

    assert_eq!(
        following,
        Ok(Some(JUDGED.to_owned())),
        "the settings' ref was not read"
    );
    assert_eq!(plain, Ok(None), "a package told no ref follows one");
}

#[test]
fn a_ref_the_settings_say_as_no_text_is_refused_and_not_read_as_none() {
    // Read as none, the package would take its branch's head.
    let told = |follows: Value| {
        Config::from_json(&json!({
            "root": "/root", "git": "git", "node": "node", "pnpm": "pnpm",
            "packages": [{ "url": "https://example.org/someone/package", "follows": follows }],
        }))
        .map(|config| config.packages[0].follows.clone())
    };

    for follows in [
        json!(7),
        json!([JUDGED]),
        json!({ "ref": JUDGED }),
        json!(true),
    ] {
        let read = told(follows.clone());
        assert!(
            read.as_ref().is_err_and(|why| why.contains("follow")),
            "{follows} was read as {read:?}"
        );
    }
    assert_eq!(
        told(Value::Null),
        Ok(None),
        "a ref said as null was not read as none"
    );
}

#[test]
fn a_ref_is_a_whole_name_under_refs_and_nothing_git_reads_further() {
    // The module refuses the same (names.nix, `followed`), so an account
    // is refused as it is built and not as its update runs.
    let spellings: Value = serde_json::from_str(include_str!("refs.json")).expect("the spellings");
    let said = |kind: &str| -> Vec<String> {
        spellings[kind]
            .as_array()
            .unwrap_or_else(|| panic!("no {kind} spellings"))
            .iter()
            .map(|named| named.as_str().expect("a spelling").to_owned())
            .collect()
    };
    let (refused, taken) = (said("refused"), said("taken"));
    assert!(
        refused.len() > 1 && taken.len() > 1,
        "the list of spellings is all but empty, so the case proves nothing"
    );
    let told = |named: &str| {
        Package::new("https://example.org/someone/package", "main")
            .and_then(|package| package.following(named))
    };

    for named in refused {
        assert!(told(&named).is_err(), "{named:?} was taken as a ref");
    }
    for named in taken {
        assert_eq!(
            told(&named).map(|package| package.follows),
            Ok(Some(named.clone())),
            "{named:?} was refused as a ref"
        );
    }
}
