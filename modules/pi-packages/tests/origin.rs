//! Where a kept mirror says it was last fetched from, which is how an
//! update tells a package whose repository moved from one that stayed:
//! read as the mirror was set it, from the mirror's own settings, and
//! the same repository however its url is spelled.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use common::{Fixture, git};
use pi_packages::environment::{build_env, run as run_in};
use pi_packages::run::{self, Done};

/// What the account's own git says in `dir`: the git the program runs,
/// in the environment the program runs it in, so it reads the settings
/// kept in the fixture's home as the program's does.
fn accounts_git(fixture: &Fixture, dir: &Path, args: &[&str]) -> String {
    run_in(&fixture.config.git, args, dir, &build_env(&fixture.config))
        .unwrap_or_else(|why| panic!("{why}"))
}

/// The fixture's home, where the account's git settings are kept.
fn home(fixture: &Fixture) -> PathBuf {
    fixture
        .config
        .env
        .iter()
        .find(|(key, _)| key == "HOME")
        .map(|(_, home)| PathBuf::from(home))
        .expect("a home")
}

#[test]
fn a_url_the_accounts_git_rewrites_is_not_taken_for_a_turn() {
    // An account's git may send a url elsewhere (`insteadOf`), and git
    // answers a remote's url as rewritten. That is no other repository:
    // the mirror is set the url the package says, at its clone and
    // after, and is read as it was set.
    let fixture = Fixture::new();
    let said = fixture.config.packages[0].url.clone();
    let first = git(&fixture.upstream, &["rev-parse", "HEAD"]);
    let away = fixture.upstream.with_file_name("away");
    fs::rename(&fixture.upstream, &away).expect("the repository is kept elsewhere");
    let sent = format!("file://{}", away.display());
    fs::write(
        home(&fixture).join(".gitconfig"),
        format!("[url \"{sent}\"]\n\tinsteadOf = {said}\n"),
    )
    .expect("the account's git settings");

    // The clone, and then a fetch, go through the rewrite.
    let cloned = fixture.update();
    assert!(
        matches!(&cloned.done, Done::Moved { to, .. } if *to == first),
        "the clone through the rewrite installed nothing: {cloned:?}"
    );
    let mirror = fixture.place().mirror();
    assert_eq!(
        accounts_git(&fixture, &mirror, &["remote", "get-url", "origin"]),
        sent,
        "git did not rewrite the url, so the case proves nothing"
    );
    assert_eq!(
        accounts_git(
            &fixture,
            &mirror,
            &["config", "--local", "--get", "remote.origin.url"]
        ),
        said,
        "the clone set the mirror the url as rewritten"
    );
    let fetched = fixture.update();
    assert_eq!(
        fetched.done,
        Done::Current {
            commit: first.clone()
        },
        "a fetch through the rewrite moved the package"
    );
    assert_eq!(
        fetched.unfetched, None,
        "a fetch through the rewrite failed"
    );

    // A fetch that fails is where a turn and the same repository part.
    fs::rename(&away, away.with_file_name("gone")).expect("the repository goes away");
    let unfetched = fixture.update();

    assert_eq!(
        unfetched.done,
        Done::Current { commit: first },
        "a rewritten url was taken for another repository"
    );
    assert!(
        unfetched.unfetched.is_some(),
        "a fetch from a repository that is gone was not said to fail"
    );
}

#[test]
fn an_origin_the_accounts_settings_name_is_not_the_mirrors() {
    // git reads a remote's url from every scope unless told the
    // mirror's own. An account whose settings give a remote named
    // origin a url has said nothing of this mirror, which was last
    // fetched from where its own settings say.
    let fixture = Fixture::new();
    fixture.update();
    let first = git(&fixture.upstream, &["rev-parse", "HEAD"]);
    let elsewhere = format!(
        "file://{}",
        fixture.upstream.with_file_name("elsewhere").display()
    );
    let mirror = fixture.place().mirror();
    git(&mirror, &["config", "--unset", "remote.origin.url"]);
    fs::write(
        home(&fixture).join(".gitconfig"),
        format!("[remote \"origin\"]\n\turl = {elsewhere}\n"),
    )
    .expect("the account's git settings");
    assert_eq!(
        accounts_git(&fixture, &mirror, &["config", "--get", "remote.origin.url"]),
        elsewhere,
        "git read no url from the account's settings, so the case proves nothing"
    );

    let why = run::update_one(
        &fixture.config,
        &fixture.config.packages[0],
        SystemTime::now(),
        None,
    )
    .expect_err("an update of a mirror that names no origin");

    assert!(
        why.contains("could not be asked where it was last fetched from")
            && why.contains(&*mirror.to_string_lossy()),
        "{why}"
    );
    assert!(
        !why.contains(&elsewhere),
        "the account's url was read as the mirror's: {why}"
    );
    assert_eq!(
        fixture.place().current_commit().as_deref(),
        Some(&*first),
        "current moved"
    );
}

#[test]
fn a_repository_said_another_way_is_no_turn() {
    // A slash after the url, or `.git`, names the same host and path
    // (config.rs, `repository`), as the module takes them for one
    // (home.nix, `hostAndPath`). A package whose settings respell its
    // url has not moved: a fetch that fails leaves it on what it has,
    // as any fetch that fails does, and the update goes on.
    let mut fixture = Fixture::new();
    fixture.update();
    let first = git(&fixture.upstream, &["rev-parse", "HEAD"]);
    let said = fixture.config.packages[0].url.clone();
    fixture.config.packages[0].url = format!("{said}/");
    let gone = fixture.upstream.with_file_name("gone");
    fs::rename(&fixture.upstream, &gone).expect("the repository goes away");

    let unfetched = fixture.update();

    assert_eq!(
        unfetched.done,
        Done::Current {
            commit: first.clone()
        },
        "a respelled url was taken for another repository"
    );
    assert!(
        unfetched.unfetched.is_some(),
        "a fetch from a repository that is gone was not said to fail"
    );

    // Once it is fetched under the new spelling the mirror is set it.
    fs::rename(&gone, &fixture.upstream).expect("the repository is back");
    let fetched = fixture.update();
    assert_eq!(fetched.done, Done::Current { commit: first });
    assert_eq!(fetched.unfetched, None, "the fetch failed");
    assert_eq!(
        git(
            &fixture.place().mirror(),
            &["config", "--local", "--get", "remote.origin.url"]
        ),
        format!("{said}/"),
        "the mirror was not set the url as it is now said"
    );

    // And it moves on from there as any package does: what lands in
    // the repository is fetched under the new spelling and swapped in
    // beside the version it had, the neighbour no update here named
    // left with none.
    let moved = fixture.advance("second");
    assert_eq!(fixture.versions().len(), 2, "{moved:?}");
    assert_eq!(
        fixture.neighbour().current_commit(),
        None,
        "the neighbour was given a version"
    );
}
