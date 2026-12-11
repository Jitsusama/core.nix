//! An update named a commit (`--at`): the commit a reader cleared is the
//! one swapped in, whatever lands on the branch meanwhile, and nothing off
//! the branch's line or behind what is installed is ever taken.

mod common;

use std::path::Path;
use std::process::Command;
use std::time::SystemTime;

use common::Fixture;
use pi_packages::config::Config;
use pi_packages::run::{self, Done, Outcome, Pace};

/// The package alone, with no neighbour an update would try to fetch.
fn alone(fixture: &Fixture) -> Config {
    let mut config = fixture.config.clone();
    config.packages.truncate(1);
    config
}

/// Git in the package's repository, as its author.
fn git(fixture: &Fixture, args: &[&str]) -> String {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=someone",
            "-c",
            "user.email=someone@example.com",
        ])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(&fixture.upstream)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?} failed");
    String::from_utf8(out.stdout)
        .expect("git's words")
        .trim()
        .to_owned()
}

fn head(fixture: &Fixture) -> String {
    git(fixture, &["rev-parse", "HEAD"])
}

/// The package updated to `commit` at once.
fn update_at(config: &Config, commit: &str) -> Result<Outcome, String> {
    let key = config.packages[0].key.clone();
    let (_, outcome) = run::update_at(config, SystemTime::now(), Pace::Now, &key, commit)
        .expect("the package has that key");
    outcome
}

#[test]
fn a_named_commit_is_swapped_in_though_the_branch_moved_past_it() {
    let fixture = Fixture::new();
    let config = alone(&fixture);
    let first = head(&fixture);
    fixture.update();
    fixture.change("second");
    let cleared = head(&fixture);
    fixture.change("third");

    let outcome = update_at(&config, &cleared).expect("an update");

    assert_eq!(
        outcome.done,
        Done::Moved {
            from: Some(first),
            to: cleared.clone()
        },
        "the update took another commit than the one named"
    );
    assert_eq!(fixture.place().current_commit(), Some(cleared));
}

#[test]
fn a_commit_off_the_branch_line_is_refused_and_nothing_moves() {
    let fixture = Fixture::new();
    let config = alone(&fixture);
    let first = head(&fixture);
    fixture.update();
    git(&fixture, &["checkout", "--quiet", "-b", "aside"]);
    fixture.change("aside");
    let aside = head(&fixture);
    git(&fixture, &["checkout", "--quiet", "main"]);
    let built = fixture.versions();

    let refused = update_at(&config, &aside);

    assert!(
        refused.as_ref().is_err_and(|why| why.contains("line")),
        "a commit off main's line was taken: {refused:?}"
    );
    assert_eq!(fixture.place().current_commit(), Some(first));
    assert_eq!(fixture.versions(), built, "a refused commit was built");
}

#[test]
fn a_commit_no_mirror_holds_is_refused() {
    let fixture = Fixture::new();
    let config = alone(&fixture);
    fixture.update();

    let refused = update_at(&config, &"0".repeat(40));

    assert!(
        refused.as_ref().is_err_and(|why| why.contains("line")),
        "a commit nobody made was taken: {refused:?}"
    );
}

#[test]
fn a_commit_behind_what_is_installed_is_refused_and_nothing_moves() {
    let fixture = Fixture::new();
    let config = alone(&fixture);
    let first = head(&fixture);
    fixture.update();
    fixture.advance("second");
    let second = head(&fixture);
    let built = fixture.versions();

    let refused = update_at(&config, &first);

    assert!(
        refused.as_ref().is_err_and(|why| why.contains("behind")),
        "a step back was taken by an update: {refused:?}"
    );
    assert_eq!(fixture.place().current_commit(), Some(second));
    assert_eq!(fixture.versions(), built, "a refused step back was built");
}

#[test]
fn a_named_commit_already_installed_is_left_alone() {
    let fixture = Fixture::new();
    let config = alone(&fixture);
    fixture.update();
    let installed = head(&fixture);
    fixture.change("second");

    let outcome = update_at(&config, &installed).expect("an update");

    assert_eq!(
        outcome.done,
        Done::Current { commit: installed },
        "an update named what is installed moved it"
    );
}

#[test]
fn the_other_packages_are_left_as_they_are() {
    let fixture = Fixture::new();
    fixture.update();
    fixture.change("second");
    let cleared = head(&fixture);

    update_at(&fixture.config, &cleared).expect("an update");

    assert_eq!(fixture.place().current_commit(), Some(cleared));
    assert_eq!(
        fixture.neighbour().current_commit(),
        None,
        "an update named for one package moved another"
    );
}

#[test]
fn a_key_no_package_has_is_none() {
    let fixture = Fixture::new();
    let config = alone(&fixture);
    let commit = head(&fixture);

    let found = run::update_at(
        &config,
        SystemTime::now(),
        Pace::Now,
        Path::new("example.com/nobody"),
        &commit,
    );

    assert!(
        found.is_none(),
        "a key no package has was updated: {found:?}"
    );
}
