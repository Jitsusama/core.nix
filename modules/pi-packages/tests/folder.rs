//! A package that is one folder of a repository holding more: only the
//! folder's files are installed, only a commit that moves the folder is a
//! new version, and a package whose repository moved into such a folder
//! keeps the place every reader was given.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use common::{Fixture, git};
use pi_packages::config::{Config, Package};
use pi_packages::follows::Names;
use pi_packages::run::{self, Done, Outcome, Pace};
use pi_packages::version::Place;
use serde_json::{Value, json};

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

    /// A larger repository holding the fixture's package under
    /// [`INSIDE`] as its files alone, with none of its history: as one
    /// repository's tree is laid into a folder of another.
    fn copying(fixture: &Fixture) -> Self {
        let dir = fixture.upstream.with_file_name("larger");
        let inside = dir.join(INSIDE);
        fs::create_dir_all(&inside).expect("the larger repository");
        git(&dir, &["init", "--quiet"]);
        let tree = format!("--work-tree={}", inside.display());
        git(&fixture.upstream, &[&tree, "checkout", "HEAD", "--", "."]);
        let larger = Self { dir };
        larger.change_outside("its own, with the package's files");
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
fn a_folder_that_follows_a_ref_takes_what_the_ref_names_of_it() {
    // The ref is the holding repository's, and names its commits: the
    // version is still the last of them to move the folder.
    const JUDGED: &str = "refs/judged/main";
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let package = larger.package().following(JUDGED).expect("a ref to follow");
    let config = settings(&fixture, package);
    git(&larger.dir, &["update-ref", JUDGED, &larger.head()]);
    update(&config);
    let judged = larger.change_inside("judged");
    git(&larger.dir, &["update-ref", JUDGED, &judged]);
    let unjudged = larger.change_inside("not yet judged");

    let first = update(&config);
    let outside = larger.change_outside("judged with the rest");
    git(&larger.dir, &["update-ref", JUDGED, &outside]);
    let second = update(&config);

    assert_eq!(
        moved_to(&first),
        judged,
        "the folder's version is another than the one its ref named"
    );
    assert_eq!(
        moved_to(&second),
        unjudged,
        "a ref past the folder's last move named some other version"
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
fn a_package_that_stays_past_its_ref_is_made_again_at_what_it_keeps_when_turned() {
    // Left as it was it would stay laid as the settings no longer say;
    // made again it takes no commit it didn't hold.
    const JUDGED: &str = "refs/judged/main";
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let judged = larger.head();
    git(&larger.dir, &["update-ref", JUDGED, &judged]);
    let kept = larger.change_inside("past its ref");
    let whole = Package::new(&larger.url(), "main").expect("a package");
    let key = whole.key.to_string_lossy().into_owned();
    let folder = larger
        .package()
        .kept_at(&key)
        .and_then(|package| package.following(JUDGED))
        .expect("a package");
    let as_whole = settings(&fixture, whole);
    let as_folder = settings(&fixture, folder);
    let current = place(&as_whole).current();
    update(&as_whole);

    let turned = update(&as_folder);
    let after = update(&as_folder);

    assert_eq!(
        turned.done,
        Done::Relaid {
            commit: kept.clone()
        },
        "a turned package that stays wasn't made again at the commit it keeps"
    );
    assert!(
        !current.join(".git").exists() && current.join("extension.ts").is_file(),
        "it is still laid as the whole"
    );
    assert_eq!(
        after.done,
        Done::Stays {
            commit: kept,
            names: Some(Names::Behind(judged)),
        },
        "made again, it no longer stays where it was"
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
fn a_follower_turned_to_a_repository_without_its_history_takes_what_the_ref_names() {
    // What is installed is a commit of the repository it left, which
    // the one it turned to never held, so no step back can be told of
    // it: what the ref names there is the next version.
    const JUDGED: &str = "refs/judged/main";
    let fixture = Fixture::new();
    git(&fixture.upstream, &["update-ref", JUDGED, "HEAD"]);
    let whole = fixture.config.packages[0].clone().following(JUDGED);
    let before = settings(&fixture, whole.expect("a ref to follow"));
    let left = moved_to(&update(&before)).to_owned();
    let larger = Larger::copying(&fixture);
    let judged = larger.head();
    git(&larger.dir, &["update-ref", JUDGED, &judged]);
    larger.change_inside("not yet judged");
    let key = before.packages[0].key.to_string_lossy().into_owned();
    let turned = larger
        .package()
        .kept_at(&key)
        .and_then(|package| package.following(JUDGED))
        .expect("a package");
    let after = settings(&fixture, turned);

    let taken = run::update_one(&after, &after.packages[0], SystemTime::now(), None);

    assert_eq!(
        taken.map(|outcome| outcome.done),
        Ok(Done::Moved {
            from: Some(left),
            to: judged
        }),
        "a follower turned to a repository without its history took no version there"
    );
    assert!(
        place(&after).current().join("extension.ts").is_file(),
        "the version it turned to holds no extension at its top"
    );
}

#[test]
fn a_follower_turned_where_its_ref_names_nothing_yet_keeps_what_it_has() {
    // The version it has is the repository's it left, which can't be
    // laid as a folder of the one it turned to.
    const JUDGED: &str = "refs/judged/main";
    let fixture = Fixture::new();
    git(&fixture.upstream, &["update-ref", JUDGED, "HEAD"]);
    let whole = fixture.config.packages[0].clone().following(JUDGED);
    let before = settings(&fixture, whole.expect("a ref to follow"));
    let left = moved_to(&update(&before)).to_owned();
    let larger = Larger::copying(&fixture);
    let key = before.packages[0].key.to_string_lossy().into_owned();
    let turned = larger
        .package()
        .kept_at(&key)
        .and_then(|package| package.following(JUDGED))
        .expect("a package");
    let after = settings(&fixture, turned);

    let kept = run::update_one(&after, &after.packages[0], SystemTime::now(), None);

    assert_eq!(
        kept.map(|outcome| outcome.done),
        Ok(Done::Stays {
            commit: left.clone(),
            names: None
        }),
        "a follower turned where its ref names nothing didn't stay as it was"
    );
    assert_eq!(
        place(&after).current_commit(),
        Some(left),
        "what it had installed moved"
    );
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
    // (names.nix): one the program alone refused would cost every
    // package its update, since it refuses the whole of its settings.
    // Both are held to the one list, so neither takes a spelling in it
    // the other refuses (checks.nix, `a-source-names-its-repository`).
    // The module tells a package by its source: fetched from it, and
    // kept under it, so a source is refused where either is.
    let spellings: Value =
        serde_json::from_str(include_str!("repositories.json")).expect("the spellings");
    let said = |kind: &str| -> Vec<String> {
        spellings[kind]
            .as_array()
            .unwrap_or_else(|| panic!("no {kind} spellings"))
            .iter()
            .map(|repository| repository.as_str().expect("a spelling").to_owned())
            .collect()
    };
    let (refused, unnamed, taken) = (said("refused"), said("unnamed"), said("taken"));
    assert!(
        refused.len() > 1 && unnamed.len() > 1 && taken.len() > 1,
        "the list of spellings is all but empty, so the case proves nothing"
    );
    let fetched = |source: &str| Package::new(&format!("https://{source}"), "main");
    let told = |source: &str| fetched(source).and_then(|package| package.kept_at(source));
    for source in refused {
        assert!(
            fetched(&source).is_err(),
            "{source:?} was taken as a repository"
        );
    }
    for source in unnamed {
        assert!(told(&source).is_err(), "{source:?} was taken as a source");
    }
    for source in taken {
        assert!(fetched(&source).is_ok(), "{source:?} was refused");
        assert!(told(&source).is_ok(), "{source:?} was refused as a source");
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
