//! A package that is one folder of a repository holding more: only the
//! folder's files are installed, only a commit that moves the folder is a
//! new version, and a package whose repository moved into such a folder
//! keeps the place every reader was given.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use common::{Fixture, git};
use pi_packages::config::{Config, Package};
use pi_packages::run::{self, Done, Outcome, Pace};
use pi_packages::version::Place;
use serde_json::json;

/// The folder of the larger repository that holds the package.
const INSIDE: &str = "inside";

/// A larger repository the fixture's package was brought into, history
/// and all, under [`INSIDE`], beside a file of the repository's own: as
/// one repository is merged into a folder of another.
struct Larger {
    dir: PathBuf,
}

impl Larger {
    fn holding(fixture: &Fixture) -> Self {
        let dir = fixture.upstream.with_file_name("larger");
        fs::create_dir_all(&dir).expect("the larger repository");
        git(&dir, &["init", "--quiet"]);
        let larger = Self { dir };
        larger.change_outside("its own");
        let package = fixture.upstream.to_string_lossy().into_owned();
        git(&larger.dir, &["fetch", "--quiet", &package, "main"]);
        git(
            &larger.dir,
            &[
                "merge",
                "--quiet",
                "-s",
                "ours",
                "--no-commit",
                "--allow-unrelated-histories",
                "FETCH_HEAD",
            ],
        );
        let under = format!("--prefix={INSIDE}/");
        git(&larger.dir, &["read-tree", &under, "-u", "FETCH_HEAD"]);
        git(&larger.dir, &["commit", "--quiet", "-m", "bring it in"]);
        larger
    }

    fn url(&self) -> String {
        format!("file://{}", self.dir.display())
    }

    fn head(&self) -> String {
        git(&self.dir, &["rev-parse", "HEAD"])
    }

    fn commit(&self, message: &str) -> String {
        git(&self.dir, &["add", "-A"]);
        git(&self.dir, &["commit", "--quiet", "-m", message]);
        self.head()
    }

    /// Commit a change to the repository's own file, outside the package.
    fn change_outside(&self, message: &str) -> String {
        fs::write(self.dir.join("outside.txt"), format!("{message}\n")).expect("its own file");
        self.commit(message)
    }

    /// Commit a change to the package's extension.
    fn change_inside(&self, message: &str) -> String {
        fs::write(
            self.dir.join(INSIDE).join("extension.ts"),
            format!("// {message}\n"),
        )
        .expect("the package's file");
        self.commit(message)
    }

    /// The package as that folder of this repository.
    fn package(&self) -> Package {
        Package::new(&self.url(), "main")
            .and_then(|package| package.of_folder(INSIDE))
            .expect("a package")
    }
}

/// The fixture's settings with `package` in its package's stead, beside
/// the same neighbour.
fn settings(fixture: &Fixture, package: Package) -> Config {
    let mut config = fixture.config.clone();
    config.packages[0] = package;
    config
}

fn update(config: &Config) -> Outcome {
    run::update_one(config, &config.packages[0], SystemTime::now(), None).expect("an update")
}

fn place(config: &Config) -> Place {
    Place::of(config, &config.packages[0])
}

/// The versions a package has, by their folders' names.
fn versions(config: &Config) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(place(config).versions())
        .expect("versions")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    found.sort();
    found
}

/// The commit an update moved `current` to.
fn moved_to(outcome: &Outcome) -> &str {
    match &outcome.done {
        Done::Moved { to, .. } => to,
        other => panic!("nothing moved: {other:?}"),
    }
}

#[test]
fn only_the_folders_files_are_installed() {
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let config = settings(&fixture, larger.package());

    update(&config);

    let current = place(&config).current();
    assert!(current.join("package.json").is_file(), "no manifest");
    assert!(current.join("extension.ts").is_file(), "no extension");
    assert!(
        current
            .join("node_modules/dep/build/Release/dep.node")
            .is_file(),
        "its dependencies were not installed and built"
    );
    assert!(
        !current.join("outside.txt").exists(),
        "the repository's own file came too"
    );
    assert!(
        !current.join(INSIDE).exists(),
        "the folder came as a folder"
    );
    assert!(
        !current.join(".git").exists(),
        "a version holds a repository"
    );
}

#[test]
fn a_dependency_installed_here_is_the_one_installed_copy() {
    // A folder's version shares a neighbour as a whole one does: the
    // neighbour is installed under the name the package depends on.
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let config = settings(&fixture, larger.package());
    let neighbour = fixture.neighbour();
    let its_version = neighbour.versions().join("abc");
    fs::create_dir_all(&its_version).expect("the neighbour's version");
    fs::write(
        its_version.join("package.json"),
        r#"{"name":"dep","version":"2.0.0","main":"index.js"}"#,
    )
    .expect("its manifest");
    fs::write(its_version.join("index.js"), "module.exports = 2;\n").expect("its code");
    std::os::unix::fs::symlink(Path::new("versions/abc"), neighbour.current())
        .expect("its current");

    update(&config);

    let link = place(&config).current().join("node_modules/dep");
    assert_eq!(
        fs::read_link(&link).ok(),
        Some(neighbour.current()),
        "dep is pnpm's copy, not the neighbour's current"
    );
}

#[test]
fn it_is_kept_under_the_repository_and_then_the_folder() {
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let config = settings(&fixture, larger.package());
    let whole = Package::new(&larger.url(), "main").expect("a package");

    update(&config);

    let kept = place(&config).dir;
    assert_eq!(kept, config.root.join(&whole.key).join(INSIDE));
    assert!(kept.join("mirror.git").is_dir(), "no mirror beside it");
}

#[test]
fn a_change_outside_the_folder_is_no_new_version() {
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let config = settings(&fixture, larger.package());
    let brought = larger.head();
    update(&config);

    larger.change_outside("the repository moves on");
    let outcome = update(&config);

    assert!(
        matches!(&outcome.done, Done::Current { commit } if *commit == brought),
        "{outcome:?}"
    );
    assert_eq!(place(&config).current_commit().as_deref(), Some(&*brought));
}

#[test]
fn a_change_inside_the_folder_is_the_next_version() {
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let config = settings(&fixture, larger.package());
    update(&config);

    let changed = larger.change_inside("the package moves on");
    larger.change_outside("and the repository past it");
    let outcome = update(&config);

    assert_eq!(moved_to(&outcome), changed);
    let extension =
        fs::read_to_string(place(&config).current().join("extension.ts")).expect("the extension");
    assert_eq!(extension, "// the package moves on\n");
}

#[test]
fn a_merge_names_the_version_not_the_commit_it_merged() {
    // A writer's commit carries the writer's time and sits off main's
    // line, so a version named by it could fall behind the one before.
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let config = settings(&fixture, larger.package());
    update(&config);

    git(&larger.dir, &["switch", "--quiet", "-c", "writer"]);
    let written = larger.change_inside("a writer's change");
    git(&larger.dir, &["switch", "--quiet", "main"]);
    larger.change_outside("main moves meanwhile");
    git(
        &larger.dir,
        &["merge", "--quiet", "--no-ff", "-m", "merge it", "writer"],
    );
    let merged = larger.head();
    larger.change_outside("and past the merge");
    let outcome = update(&config);

    assert_ne!(merged, written);
    assert_eq!(moved_to(&outcome), merged);
}

#[test]
fn a_named_commit_past_the_folders_last_move_is_the_version_installed() {
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let config = settings(&fixture, larger.package());
    let brought = larger.head();
    update(&config);

    let past = larger.change_outside("the repository moves on");
    let key = config.packages[0].key.clone();
    let (_, outcome) = run::update_at(&config, SystemTime::now(), Pace::Now, &key, &past)
        .expect("the package has that key");
    let outcome = outcome.expect("an update");

    assert!(
        matches!(&outcome.done, Done::Current { commit } if *commit == brought),
        "{outcome:?}"
    );
}

#[test]
fn a_folder_the_branch_lacks_installs_nothing() {
    // One that never was, and a file where a folder is meant.
    for lacked in ["absent", "outside.txt"] {
        let fixture = Fixture::new();
        let larger = Larger::holding(&fixture);
        let package = Package::new(&larger.url(), "main")
            .and_then(|package| package.of_folder(lacked))
            .expect("a package");
        let config = settings(&fixture, package);

        let why = run::update_one(&config, &config.packages[0], SystemTime::now(), None)
            .expect_err("an update of nothing");

        assert!(
            why.contains(&format!("has no folder {lacked}")),
            "{lacked}: {why}"
        );
        assert!(
            !place(&config).current().exists(),
            "{lacked}: something was installed"
        );
    }
}

#[test]
fn a_folder_the_branch_lost_leaves_what_is_installed() {
    // The commit that takes a folder away moves it too, so it would name
    // a version with nothing to lay.
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let config = settings(&fixture, larger.package());
    let brought = larger.head();
    update(&config);

    fs::remove_dir_all(larger.dir.join(INSIDE)).expect("the folder goes");
    larger.commit("take it away");
    let why = run::update_one(&config, &config.packages[0], SystemTime::now(), None)
        .expect_err("an update of nothing");

    assert!(why.contains("has no folder inside"), "{why}");
    assert_eq!(place(&config).current_commit().as_deref(), Some(&*brought));
    assert_eq!(versions(&config), [brought]);
}

#[test]
fn a_lock_a_killed_git_left_stops_no_later_build() {
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let config = settings(&fixture, larger.package());
    let kept = place(&config).dir;
    fs::create_dir_all(&kept).expect("the package's place");
    fs::write(kept.join(".laying.index.lock"), "").expect("a lock left behind");

    let outcome = update(&config);

    assert_eq!(moved_to(&outcome), larger.head());
    assert!(
        !kept.join(".laying.index.lock").exists(),
        "the lock is still there"
    );
    assert!(
        !kept.join(".laying.index").exists(),
        "an index was left beside the versions"
    );
}

#[test]
fn a_package_turned_at_a_commit_it_has_is_made_again() {
    // A commit names a version whether it was made whole or from a
    // folder, so a turn at the same commit has a version of that name.
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let brought = larger.head();
    let whole = Package::new(&larger.url(), "main").expect("a package");
    let key = whole.key.to_string_lossy().into_owned();
    let folder = larger.package().kept_at(&key).expect("a package");
    let as_whole = settings(&fixture, whole);
    let as_folder = settings(&fixture, folder);
    let current = place(&as_whole).current();
    update(&as_whole);
    assert!(
        current.join(".git").exists(),
        "the whole holds no repository"
    );

    let turned = update(&as_folder);

    assert_eq!(
        turned.done,
        Done::Relaid {
            commit: brought.clone()
        }
    );
    assert!(!current.join(".git").exists(), "it is still the whole");
    assert!(
        current.join("extension.ts").is_file(),
        "the folder's files are not at its top"
    );
    assert!(
        matches!(update(&as_folder).done, Done::Current { .. }),
        "it was made a second time"
    );

    let back = update(&as_whole);

    assert_eq!(back.done, Done::Relaid { commit: brought });
    assert!(
        current.join(INSIDE).join("extension.ts").is_file(),
        "it is still the folder"
    );
}

#[test]
fn a_version_kept_from_before_a_turn_is_not_taken_for_the_turned_one() {
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let brought = larger.head();
    let whole = Package::new(&larger.url(), "main").expect("a package");
    let key = whole.key.to_string_lossy().into_owned();
    let as_whole = settings(&fixture, whole);
    update(&as_whole);
    let past = larger.change_outside("the repository moves on");
    assert_eq!(moved_to(&update(&as_whole)), past);

    // The folder last moved at the commit the kept version is named for.
    let folder = larger.package().kept_at(&key).expect("a package");
    let outcome = update(&settings(&fixture, folder));

    assert_eq!(moved_to(&outcome), brought);
    let current = place(&as_whole).current();
    assert!(
        !current.join(".git").exists(),
        "current went back to the whole repository as it was"
    );
    assert!(
        current.join("extension.ts").is_file(),
        "the folder's files are not at its top"
    );
}

#[test]
fn a_turned_package_whose_new_repository_is_not_fetched_stays_as_it_was() {
    // The mirror's branches are the old repository's until the new one
    // has been fetched, and say nothing of it.
    let fixture = Fixture::new();
    let old = fixture.place();
    fixture.update();
    let last = old.current_commit().expect("a version before the move");
    let key = fixture.config.packages[0]
        .key
        .to_string_lossy()
        .into_owned();
    let nowhere = format!(
        "file://{}",
        fixture.upstream.with_file_name("nowhere").display()
    );
    // The old package has a folder of this name, which its own history
    // would answer for.
    let moved = Package::new(&nowhere, "main")
        .and_then(|package| package.of_folder("dep"))
        .and_then(|package| package.kept_at(&key))
        .expect("a package");
    let after = settings(&fixture, moved);

    // Twice: the second run finds what the first left.
    for run in ["first", "second"] {
        let why = run::update_one(&after, &after.packages[0], SystemTime::now(), None)
            .expect_err("an update from nowhere");

        assert!(
            why.contains("has not been fetched yet") && why.contains(&nowhere),
            "{run}: {why}"
        );
        assert_eq!(
            old.current_commit().as_deref(),
            Some(&*last),
            "{run}: current moved"
        );
        assert_eq!(
            fixture.versions(),
            std::slice::from_ref(&last),
            "{run}: a version was added"
        );
    }
}

/// What the account's own git says in `dir`: the git the program runs,
/// reading the settings kept in the fixture's home.
fn accounts_git(fixture: &Fixture, dir: &Path, args: &[&str]) -> String {
    let out = Command::new(&fixture.config.git)
        .args(args)
        .current_dir(dir)
        .env_clear()
        .envs(fixture.config.env.iter().map(|(key, value)| (key, value)))
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

#[test]
fn a_url_the_accounts_git_rewrites_is_not_taken_for_a_turn() {
    // An account's git may send a url elsewhere (`insteadOf`), and git
    // answers a remote's url as rewritten. That is no other repository:
    // the mirror is set the url the package says, at its clone and
    // after, and is read as it was set.
    let fixture = Fixture::new();
    let said = fixture.config.packages[0].url.clone();
    let away = fixture.upstream.with_file_name("away");
    fs::rename(&fixture.upstream, &away).expect("the repository is kept elsewhere");
    let sent = format!("file://{}", away.display());
    let home = fixture
        .config
        .env
        .iter()
        .find(|(key, _)| key == "HOME")
        .map(|(_, home)| PathBuf::from(home))
        .expect("a home");
    fs::write(
        home.join(".gitconfig"),
        format!("[url \"{sent}\"]\n\tinsteadOf = {said}\n"),
    )
    .expect("the account's git settings");

    // The clone, and then a fetch, go through the rewrite.
    let first = moved_to(&fixture.update()).to_owned();
    let mirror = fixture.place().mirror();
    assert_eq!(
        accounts_git(&fixture, &mirror, &["remote", "get-url", "origin"]),
        sent,
        "git did not rewrite the url, so the case proves nothing"
    );
    assert_eq!(
        accounts_git(&fixture, &mirror, &["config", "--get", "remote.origin.url"]),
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
fn a_package_whose_repository_moved_keeps_its_place() {
    // Every reader was given the old place's `current`, and a running pi
    // follows that link: a move that kept the place is one more version
    // to them.
    let fixture = Fixture::new();
    let old = fixture.place();
    fixture.update();
    fixture.advance("second");
    let last = old.current_commit().expect("a version before the move");

    let larger = Larger::holding(&fixture);
    let key = fixture.config.packages[0]
        .key
        .to_string_lossy()
        .into_owned();
    let moved = larger.package().kept_at(&key).expect("a package");
    let after = settings(&fixture, moved);
    let outcome = update(&after);

    let brought = larger.head();
    assert_eq!(place(&after).dir, old.dir, "its place moved");
    assert!(
        matches!(&outcome.done, Done::Moved { from, to }
            if from.as_deref() == Some(&*last) && *to == brought),
        "{outcome:?}"
    );
    // The version it left stays, as any version `current` leaves does.
    let mut kept = vec![last, brought];
    kept.sort();
    assert_eq!(fixture.versions(), kept);
    assert!(
        !old.current().join(".git").exists(),
        "the version it turned to is a checkout of the larger repository"
    );
    assert!(
        old.current().join("extension.ts").is_file(),
        "the version it turned to holds no extension at its top"
    );
    let origin = git(&old.mirror(), &["config", "--get", "remote.origin.url"]);
    assert_eq!(origin, larger.url(), "the mirror still fetches the old one");

    // The repository it left is nothing to it now, whatever lands there.
    fixture.change("left behind");
    let next = larger.change_inside("its first change where it lives now");
    assert_eq!(moved_to(&update(&after)), next);
}

#[test]
fn the_settings_say_a_folder_and_a_place() {
    let config = Config::from_json(&json!({
        "root": "/packages",
        "packages": [{
            "url": "https://example.com/someone/larger",
            "folder": "inside/deeper/",
            "key": "example.com/someone/package",
        }],
        "git": "/bin/git",
        "node": "/bin/node",
        "pnpm": "/bin/pnpm",
    }))
    .expect("settings");

    let package = &config.packages[0];
    assert_eq!(package.folder.as_deref(), Some("inside/deeper"));
    assert_eq!(package.key, Path::new("example.com/someone/package"));
}

#[test]
fn a_place_outside_the_root_is_refused() {
    // The place is where the mirror is cloned and the versions swept.
    for key in [
        "../elsewhere",
        "/etc/x",
        "host/..",
        "host",
        "host//path",
        "",
    ] {
        let kept = Package::new("https://example.com/someone/larger", "main")
            .and_then(|package| package.kept_at(key));
        assert!(kept.is_err(), "{key:?} was taken as a place");
        let told = Config::from_json(&json!({
            "root": "/packages",
            "packages": [{"url": "https://example.com/someone/larger", "key": key}],
            "git": "/bin/git",
            "node": "/bin/node",
            "pnpm": "/bin/pnpm",
        }));
        assert!(told.is_err(), "{key:?} was taken from the settings");
    }
}

#[test]
fn a_repository_that_names_no_host_and_path_is_refused() {
    // The module refuses the same spellings as an account is built
    // (home.nix, `hostAndPath`): one the program alone refused would
    // cost every package its update, since it refuses the whole of its
    // settings.
    for url in [
        "https://example.org",
        "https://example.org/",
        "https://example.org/.git.git",
        "https://example.org/..git",
    ] {
        assert!(
            Package::new(url, "main").is_err(),
            "{url:?} was taken as a repository"
        );
    }
    for url in [
        "https://example.org/someone/larger.git",
        "https://example.org/someone/larger/",
    ] {
        assert!(Package::new(url, "main").is_ok(), "{url:?} was refused");
    }
}

#[test]
fn a_folder_outside_the_repository_is_refused() {
    for folder in ["../elsewhere", "/etc", "inside/../..", ""] {
        let found = Package::new("https://example.com/someone/larger", "main")
            .and_then(|package| package.of_folder(folder));
        assert!(found.is_err(), "{folder:?} was taken");
    }
}
