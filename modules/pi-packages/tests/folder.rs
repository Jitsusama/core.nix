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
    let fixture = Fixture::new();
    let larger = Larger::holding(&fixture);
    let absent = Package::new(&larger.url(), "main")
        .and_then(|package| package.of_folder("absent"))
        .expect("a package");
    let config = settings(&fixture, absent);

    let why = run::update_one(&config, &config.packages[0], SystemTime::now(), None)
        .expect_err("an update of nothing");

    assert!(why.contains("absent"), "{why}");
    assert!(
        !place(&config).current().exists(),
        "something was installed"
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
    // The version it left stays, which a step back needs.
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
    assert_eq!(
        fixture.neighbour().current_commit(),
        None,
        "its neighbour was installed"
    );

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
fn a_folder_outside_the_repository_is_refused() {
    for folder in ["../elsewhere", "/etc", "inside/../..", ""] {
        let found = Package::new("https://example.com/someone/larger", "main")
            .and_then(|package| package.of_folder(folder));
        assert!(found.is_err(), "{folder:?} was taken");
    }
}
