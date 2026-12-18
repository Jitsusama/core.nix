//! One package's versions: its mirror, the build of a commit into a
//! folder of its own, the swap of `current` onto it, and the removal of
//! versions nothing uses any more.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use serde_json::Value;

use crate::check;
use crate::config::{Config, Package, repository};
use crate::environment::run;
use crate::{inuse, jiti, loaded};

/// How pnpm installs a version: as pi installs a git package, production
/// dependencies only and peers left to pi, and besides that with this
/// machine's pnpm whatever one the package names, and every dependency's
/// build run, whatever its manifest allows. The lockfile is followed
/// where it agrees with these and not refused where it doesn't, as pi's
/// own install does: a package whose lockfile was written with peers
/// installed still installs. The pnpm a package names is never fetched,
/// under pnpm 10's name for that and pnpm 11's (`pm-on-fail`): a fetched
/// pnpm is a prebuilt binary NixOS won't run without nix-ld.
///
/// Every dependency goes in pnpm's global virtual store, so a package at
/// one version and with the same dependencies has one real path whatever
/// version of ours holds it. Node keeps an ES module for as long as the
/// process runs, keyed by that path: with a folder of its own in each
/// version, a pi that took 16 installs held 16 copies of the MCP SDK and
/// zod among 170 modules each, 163 MB of a 574 MB heap on 10 November.
const INSTALL: [&str; 10] = [
    "install",
    "--prod",
    "--config.auto-install-peers=false",
    "--config.strict-peer-dependencies=false",
    "--config.strict-dep-builds=false",
    "--config.manage-package-manager-versions=false",
    "--config.pm-on-fail=ignore",
    "--config.package-manager-strict=false",
    "--config.dangerously-allow-all-builds=true",
    "--config.enable-global-virtual-store=true",
];

/// Where one package's mirror, versions and `current` are.
#[derive(Debug, Clone)]
pub struct Place {
    pub dir: PathBuf,
}

impl Place {
    #[must_use]
    pub fn of(config: &Config, package: &Package) -> Self {
        Self {
            dir: config.root.join(&package.key),
        }
    }

    /// The link pi is given.
    #[must_use]
    pub fn current(&self) -> PathBuf {
        self.dir.join("current")
    }

    #[must_use]
    pub fn mirror(&self) -> PathBuf {
        self.dir.join("mirror.git")
    }

    #[must_use]
    pub fn versions(&self) -> PathBuf {
        self.dir.join("versions")
    }

    /// Where versions were kept while they were called releases, a word
    /// that names giving a tree back here. Only read, so each goes once
    /// nothing uses it, and running sessions keep theirs until then.
    #[must_use]
    pub fn former_versions(&self) -> PathBuf {
        self.dir.join("releases")
    }

    /// What each running pi says it loaded (loaded.rs).
    #[must_use]
    pub fn loaded(&self) -> PathBuf {
        self.dir.join("loaded")
    }

    /// When each version `current` left was retired, as a file's time.
    #[must_use]
    pub fn retired(&self) -> PathBuf {
        self.dir.join("retired")
    }

    /// The commit `current` points at, when it points at one: its
    /// folder's name, less what a rebuild of the same commit adds.
    #[must_use]
    pub fn current_commit(&self) -> Option<String> {
        let folder = self.current_folder()?;
        let commit = folder
            .split_once(REBUILT)
            .map_or(folder.as_str(), |(commit, _)| commit);
        Some(commit.to_owned())
    }

    /// The name of the version folder `current` points at.
    #[must_use]
    pub fn current_folder(&self) -> Option<String> {
        let target = fs::read_link(self.current()).ok()?;
        target.file_name()?.to_str().map(str::to_owned)
    }
}

/// What separates a commit from the time its version was built again, in
/// the folder of a rebuild (see [`rebuild`]).
const REBUILT: char = '+';

/// Whether the version at `dir` was made as the settings no longer say:
/// the whole repository where the package is now a folder of it, or a
/// folder's files where it is now the whole. A whole version is a clone
/// and holds a repository, and a folder's holds none ([`lay`]). A commit
/// names a version whichever it was made as, so without this a package
/// turned at a commit it already has would keep what it had. One folder
/// turned to another of the same repository is not seen: it is laid at
/// the new folder's next move.
#[must_use]
pub fn laid_otherwise(package: &Package, dir: &Path) -> bool {
    dir.is_dir() && dir.join(".git").exists() == package.folder.is_some()
}

/// Every branch and tag of a repository, into a mirror's own of the same
/// name, as a mirror fetches its origin.
const EVERY_REF: &str = "+refs/*:refs/*";

/// The variables that name pnpm's store, which the module sets.
const STORE: [&str; 2] = ["npm_config_store_dir", "pnpm_config_store_dir"];

/// Whether a version's dependencies resolve outside the root, when the
/// settings put pnpm's store under it: a version installed before its
/// store moved there, whose links still lead into the account's store,
/// which an agent's fenced commands may write. A dependency's folder is
/// read one level down `node_modules`, and one more inside a scope.
#[must_use]
pub fn links_elsewhere(config: &Config, version: &Path) -> bool {
    let store_under_root = config.env.iter().any(|(key, value)| {
        STORE.contains(&key.as_str()) && Path::new(value).starts_with(&config.root)
    });
    if !store_under_root {
        return false;
    }
    let root = fs::canonicalize(&config.root).unwrap_or_else(|_| config.root.clone());
    let modules = version.join("node_modules");
    let mut links = Vec::new();
    for entry in fs::read_dir(&modules).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if name.starts_with('.') {
            continue;
        }
        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if name.starts_with('@') && is_folder {
            links.extend(
                fs::read_dir(&path)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|inner| inner.path()),
            );
        } else {
            links.push(path);
        }
    }
    // A link that no longer resolves counts as elsewhere too: its target
    // lay in a store a fenced command may write, which may have emptied it
    // to keep the version from being rebuilt.
    links.iter().any(|link| {
        fs::symlink_metadata(link).is_ok_and(|found| found.file_type().is_symlink())
            && fs::canonicalize(link).map_or(true, |real| !real.starts_with(&root))
    })
}

/// Bring the mirror up to date and say the commit its branch is at.
///
/// # Errors
///
/// Says why the mirror could not be made or read; a fetch that fails
/// is not one, since the mirror still knows the last commit it saw,
/// unless what it saw is another repository's: a package turned to a
/// repository that has yet to be fetched once is not updated at all.
pub fn fetch(
    config: &Config,
    package: &Package,
    place: &Place,
    env: &[(String, String)],
) -> Result<(String, Option<String>), String> {
    fs::create_dir_all(&place.dir).map_err(|error| format!("{}: {error}", place.dir.display()))?;
    let mirror = place.mirror();
    let mut unfetched = None;
    if mirror.exists() {
        // A package whose repository moved keeps its mirror, which is
        // pointed where the package is fetched from now once that has
        // been fetched, and not before: until then its branches are
        // the repository's it left, and say nothing of this one. What
        // it held of the old repository stays reachable where the new
        // one holds that history, as one merged in whole does. The url
        // is read as the mirror was set it: `git remote get-url` says
        // it as an account's `insteadOf` rewrites it, which would read
        // as a move on every run, and stop an update whose fetch failed.
        // It is read from the mirror's own settings alone (`--local`),
        // so a url an account's settings give a remote of that name is
        // never taken for the mirror's. A url that names the same host
        // and path another way is the same repository, not a move.
        //
        // git is told the mirror is the repository (`GIT_DIR`) and
        // never left to find one: a mirror that is no repository, as
        // one emptied by hand is, would otherwise be read, fetched
        // into and set as whatever repository holds the folders above
        // it. Told so, git refuses in its own words.
        let told: Vec<(String, String)> = env
            .iter()
            .cloned()
            .chain([("GIT_DIR".to_owned(), mirror.to_string_lossy().into_owned())])
            .collect();
        let in_mirror = |args: &[&str]| run(&config.git, args, &mirror, &told);
        // A mirror that names no origin answers nothing (`--default`),
        // which is told from git failing to read it.
        let last = in_mirror(&[
            "config",
            "--local",
            "--default",
            "",
            "--get",
            "remote.origin.url",
        ])
        .map_err(|why| {
            format!(
                "{} could not be asked where it was last fetched from, \
                 so nothing was fetched or built: {why}",
                mirror.display()
            )
        })?;
        // One that names none is held as a moved one is: what it holds
        // is trusted for nothing until the package's repository has
        // been fetched into it, which sets it its origin again, so it
        // mends by the next update that reaches the repository.
        let moved = last.is_empty() || repository(&last) != repository(&package.url);
        let fetched = in_mirror(&["fetch", "--quiet", "--prune", &package.url, EVERY_REF]);
        match fetched {
            Ok(_) if last != package.url => {
                in_mirror(&["config", "--local", "remote.origin.url", &package.url])?;
            }
            Ok(_) => {}
            Err(why) if moved => {
                let holds = if last.is_empty() {
                    "the mirror names no repository it was fetched from".to_owned()
                } else {
                    format!("the mirror still holds {last}")
                };
                return Err(format!(
                    "{} has not been fetched yet, and {holds}, \
                     so nothing was built: {why}",
                    package.url
                ));
            }
            Err(why) => unfetched = Some(why),
        }
    } else {
        let into = mirror.to_string_lossy().into_owned();
        run(
            &config.git,
            &["clone", "--quiet", "--mirror", &package.url, &into],
            &place.dir,
            env,
        )?;
    }
    let branch = format!("refs/heads/{}^{{commit}}", package.branch);
    let commit = run(
        &config.git,
        &["rev-parse", "--verify", "--quiet", &branch],
        &mirror,
        env,
    )
    .map_err(|_| format!("{} has no branch {}", package.url, package.branch))?;
    Ok((commit, unfetched))
}

/// The commit that names the version `commit` holds: itself, or for a
/// package that is a folder of its repository, the last commit on
/// `commit`'s own line to move that folder, so a commit that only moves
/// the rest of the repository is no new version. Read along first
/// parents: a writer's commit that a merge brought in sits off the line
/// and carries the writer's time, and named by it a version could fall
/// behind the one before. That holds for a commit on the branch's own
/// line, which a landing's merge is; one named from off it is read along
/// its own first parents, and the next update names the same files by
/// the merge that brought them in.
///
/// # Errors
///
/// Says so when the folder was never on that line.
pub fn named_by(
    config: &Config,
    package: &Package,
    place: &Place,
    commit: &str,
    env: &[(String, String)],
) -> Result<String, String> {
    let Some(folder) = &package.folder else {
        return Ok(commit.to_owned());
    };
    // The folder is a path and never a pattern, here as where it is laid.
    let mut env = env.to_vec();
    env.push(("GIT_LITERAL_PATHSPECS".to_owned(), "1".to_owned()));
    let mirror = place.mirror();
    let moved = run(
        &config.git,
        &["rev-list", "-1", "--first-parent", commit, "--", folder],
        &mirror,
        &env,
    )?;
    // The commit that took the folder away moved it too, and so did one
    // that put a file or a link where it was.
    let held = format!("{moved}:{folder}");
    let is_folder = !moved.is_empty()
        && run(&config.git, &["cat-file", "-t", &held], &mirror, &env)
            .is_ok_and(|kind| kind == "tree");
    if !is_folder {
        return Err(format!(
            "{} has no folder {folder} on {}'s line, so nothing was built",
            package.url, package.branch
        ));
    }
    Ok(moved)
}

/// Whether `mirror` holds `commit`, as a commit.
///
/// # Errors
///
/// Says that git could not be run or gave no answer, neither of which
/// says the mirror lacks it: git ends 1 for a commit it doesn't hold,
/// and otherwise for a mirror it can't read, which is said with how it
/// ended and its own words.
fn holds(
    config: &Config,
    mirror: &Path,
    commit: &str,
    env: &[(String, String)],
) -> Result<bool, String> {
    let known = format!("{commit}^{{commit}}");
    let asked = ["rev-parse", "--verify", "--quiet", &known];
    let unsaid = format!("say whether its mirror holds {commit}");
    answered(config, mirror, &asked, &unsaid, env)
}

/// Git's yes or no in `mirror` to what is `asked`: it ends 0 for yes
/// and 1 for no.
///
/// # Errors
///
/// Says that git could not be run; or that it could not do `unsaid`,
/// with how it ended and its own words.
fn answered(
    config: &Config,
    mirror: &Path,
    asked: &[&str],
    unsaid: &str,
    env: &[(String, String)],
) -> Result<bool, String> {
    let git = config.git.display();
    let said = Command::new(&config.git)
        .args(asked)
        .current_dir(mirror)
        .env_clear()
        .envs(env.iter().map(|(key, value)| (key, value)))
        .output()
        .map_err(|error| format!("{git}: {error}"))?;
    match said.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        ended => Err(format!(
            "{git} could not {unsaid} (it ended {}): {}",
            ended.map_or_else(|| "by a signal".to_owned(), |code| code.to_string()),
            String::from_utf8_lossy(&said.stderr).trim()
        )),
    }
}

/// Whether the mirror holds `older` as `newer` itself or one of its
/// ancestors: a named commit on its branch's line, or what is installed at
/// or behind it. A commit the mirror lacks reaches nothing, and nothing
/// reaches it: a mirror keeps what its repository dropped only until git
/// prunes it.
///
/// # Errors
///
/// Says why git could not be run, or could not weigh the two.
pub fn reaches(
    config: &Config,
    place: &Place,
    older: &str,
    newer: &str,
    env: &[(String, String)],
) -> Result<bool, String> {
    let mirror = place.mirror();
    if !holds(config, &mirror, older, env)? || !holds(config, &mirror, newer, env)? {
        return Ok(false);
    }
    let asked = ["merge-base", "--is-ancestor", older, newer];
    let unsaid = format!("weigh {older} against {newer}");
    answered(config, &mirror, &asked, &unsaid, env)
}

/// Build `commit` into its version folder and check it whole, leaving
/// nothing behind when it fails.
///
/// # Errors
///
/// Says what the build or the check found.
pub fn build(
    config: &Config,
    package: &Package,
    place: &Place,
    commit: &str,
    env: &[(String, String)],
) -> Result<PathBuf, String> {
    build_as(config, package, place, commit, commit, env)
}

/// Build `commit` again, into a folder of its own named for the commit
/// and `now`, or the first second after it no folder is named for, for
/// a version whose dependencies resolve where they no longer should
/// ([`links_elsewhere`]) or that was made as the settings no longer say
/// ([`laid_otherwise`]). The version it replaces is left
/// where it is, for the pis that run it, until a sweep finds nothing does.
/// Says the new folder and its name, which [`swap`] takes.
///
/// # Errors
///
/// Says what the build or the check found.
pub fn rebuild(
    config: &Config,
    package: &Package,
    place: &Place,
    commit: &str,
    now: SystemTime,
    env: &[(String, String)],
) -> Result<(PathBuf, String), String> {
    let mut seconds = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let name = loop {
        let name = format!("{commit}{REBUILT}{seconds}");
        if !place.versions().join(&name).exists() {
            break name;
        }
        seconds += 1;
    };
    let built = build_as(config, package, place, commit, &name, env)?;
    Ok((built, name))
}

fn build_as(
    config: &Config,
    package: &Package,
    place: &Place,
    commit: &str,
    name: &str,
    env: &[(String, String)],
) -> Result<PathBuf, String> {
    let version = place.versions().join(name);
    if version.is_dir() {
        return Ok(version);
    }
    fs::create_dir_all(place.versions())
        .map_err(|error| format!("{}: {error}", place.versions().display()))?;
    let building = place.versions().join(format!(".{name}.building"));
    if building.exists() {
        fs::remove_dir_all(&building)
            .map_err(|error| format!("{}: {error}", building.display()))?;
    }
    let built = build_into(config, package, place, commit, &building, env);
    if let Err(why) = built {
        // Nothing half-built is kept: the next run starts over.
        let _ = fs::remove_dir_all(&building);
        return Err(why);
    }
    fs::rename(&building, &version).map_err(|error| format!("{}: {error}", version.display()))?;
    Ok(version)
}

fn build_into(
    config: &Config,
    package: &Package,
    place: &Place,
    commit: &str,
    building: &Path,
    env: &[(String, String)],
) -> Result<(), String> {
    match &package.folder {
        Some(folder) => lay(config, place, commit, folder, building, env)?,
        None => clone(config, package, place, commit, building, env)?,
    }
    if building.join("package.json").is_file() {
        run(&config.pnpm, &INSTALL, building, env)?;
        share_neighbours(config, package, building)?;
    }
    let found = check::problems(building, &config.node, env)?;
    if found.is_empty() {
        Ok(())
    } else {
        Err(found.join("; "))
    }
}

/// Check `commit` out whole into `building`, a clone sharing the
/// mirror's objects that names the package's own repository as its
/// origin.
fn clone(
    config: &Config,
    package: &Package,
    place: &Place,
    commit: &str,
    building: &Path,
    env: &[(String, String)],
) -> Result<(), String> {
    let mirror = place.mirror().to_string_lossy().into_owned();
    let into = building.to_string_lossy().into_owned();
    run(
        &config.git,
        &[
            "clone",
            "--quiet",
            "--shared",
            "--no-checkout",
            &mirror,
            &into,
        ],
        &place.dir,
        env,
    )?;
    run(
        &config.git,
        &["checkout", "--quiet", "--detach", commit],
        building,
        env,
    )?;
    run(
        &config.git,
        &["remote", "set-url", "origin", &package.url],
        building,
        env,
    )?;
    Ok(())
}

/// Lay the files `folder` holds at `commit` into `building`, and nothing
/// else: no repository, since one there would be the larger repository's,
/// whose top is not the package's. What reads a version's history asks
/// the mirror beside the versions.
fn lay(
    config: &Config,
    place: &Place,
    commit: &str,
    folder: &str,
    building: &Path,
    env: &[(String, String)],
) -> Result<(), String> {
    fs::create_dir_all(building).map_err(|error| format!("{}: {error}", building.display()))?;
    // An index of its own, beside the versions and never in one: the
    // mirror is bare and keeps none, and one build runs at a time.
    let index = place.dir.join(".laying.index");
    // Git writes an index through a lock beside it, and one killed as it
    // wrote leaves that lock, which the next git would stop at. The
    // package's own lock is held, so no other lay owns either.
    let clear = || {
        let _ = fs::remove_file(&index);
        let _ = fs::remove_file(place.dir.join(".laying.index.lock"));
    };
    clear();
    let mut env = env.to_vec();
    for (name, path) in [
        ("GIT_DIR", place.mirror()),
        ("GIT_INDEX_FILE", index.clone()),
        ("GIT_WORK_TREE", building.to_path_buf()),
    ] {
        env.push((name.to_owned(), path.to_string_lossy().into_owned()));
    }
    let tree = format!("{commit}:{folder}");
    let laid = run(&config.git, &["read-tree", &tree], &place.dir, &env)
        .and_then(|_| run(&config.git, &["checkout-index", "--all"], &place.dir, &env));
    clear();
    laid.map(|_| ())
}

/// Point each dependency that names another package installed here at
/// that package's `current`, in place of the copy pnpm put in, so a
/// session loads the one copy rather than two. One package pinned another
/// at an older commit, and every session loaded 134 of its modules twice,
/// the older beside the newer. A neighbour with no `current` yet leaves
/// pnpm's copy, and so does a pi-packages from before this, so a package
/// may depend on a neighbour whichever lands first.
fn share_neighbours(config: &Config, package: &Package, building: &Path) -> Result<(), String> {
    let Some(manifest) = manifest_of(building) else {
        return Ok(());
    };
    let Some(dependencies) = manifest["dependencies"].as_object() else {
        return Ok(());
    };
    for neighbour in config
        .packages
        .iter()
        .filter(|other| other.key != package.key)
    {
        let current = Place::of(config, neighbour).current();
        let Some(name) =
            manifest_of(&current).and_then(|found| found["name"].as_str().map(str::to_owned))
        else {
            continue;
        };
        if !dependencies.contains_key(&name) {
            continue;
        }
        let link = building.join("node_modules").join(&name);
        let shown = |error: std::io::Error| format!("{}: {error}", link.display());
        match fs::symlink_metadata(&link) {
            Ok(found) if found.is_dir() => fs::remove_dir_all(&link).map_err(shown)?,
            Ok(_) => fs::remove_file(&link).map_err(shown)?,
            Err(_) => {
                // Nothing there: a scoped name's folder may not exist yet.
                if let Some(parent) = link.parent() {
                    fs::create_dir_all(parent).map_err(shown)?;
                }
            }
        }
        symlink(&current, &link).map_err(shown)?;
    }
    Ok(())
}

/// A folder's package.json, when it has one that reads.
fn manifest_of(dir: &Path) -> Option<Value> {
    let text = fs::read_to_string(dir.join("package.json")).ok()?;
    serde_json::from_str(&text).ok()
}

/// Point `current` at `target`, the link's own words (`versions` and a
/// version's folder, or for a swap turned back what the link said
/// before it), by renaming a new link over it, so a reader finds the
/// old version or the new and never neither, and start the clock on
/// the version it left.
///
/// # Errors
///
/// Says which link could not be made or moved.
pub fn swap(place: &Place, target: &Path, now: SystemTime) -> Result<(), String> {
    let left = place.current_folder();
    let staged = place.dir.join(".current.new");
    let _ = fs::remove_file(&staged);
    symlink(target, &staged).map_err(|error| format!("{}: {error}", staged.display()))?;
    fs::rename(&staged, place.current())
        .map_err(|error| format!("{}: {error}", place.current().display()))?;
    let folder = target.file_name().and_then(|name| name.to_str());
    if let Some(left) = left.filter(|left| Some(left.as_str()) != folder) {
        retire(place, &left, now)?;
    }
    Ok(())
}

fn retire(place: &Place, commit: &str, now: SystemTime) -> Result<(), String> {
    fs::create_dir_all(place.retired())
        .map_err(|error| format!("{}: {error}", place.retired().display()))?;
    let marker = place.retired().join(commit);
    let file =
        fs::File::create(&marker).map_err(|error| format!("{}: {error}", marker.display()))?;
    file.set_modified(now)
        .map_err(|error| format!("{}: {error}", marker.display()))
}

/// Remove each version no process uses or runs, but `current` and the
/// version it left last, which a reload just made or a step back needs;
/// and anything a stopped build left. Both the versions' folder and the
/// one they were kept in before are swept, the second going once empty.
/// Says how many went.
///
/// A version goes with the pis running it, not with its age: a cache of
/// code kept past them is only disk.
///
/// A version retired after `first_pi` started, the start of the
/// longest-running pi that says what it loaded of any package, stays too.
/// Node keeps where each module it found lives for as long as the process
/// does, so a pi that resolved through `current` while it led to this
/// version goes on resolving there after it reloads, whichever version
/// it says it runs. In November sweeps removed versions that pis started
/// days before still resolved one package's imports through, so the
/// extension importing it failed to load at their next reload. A version retired
/// before that pi started was never where `current` led for any pi
/// running now.
///
/// What jiti transpiled from a version goes with it, from each of
/// `caches` (jiti.rs): no pi reads an entry by a path that is gone.
///
/// # Errors
///
/// Says which version could not be read or removed.
pub fn sweep(
    place: &Place,
    first_pi: Option<SystemTime>,
    caches: &[PathBuf],
) -> Result<usize, String> {
    // By where `current` leads rather than its commit's name, since one
    // commit can sit in both folders.
    let current = fs::canonicalize(place.current()).ok();
    let mut left = Vec::new();
    for folder in [place.versions(), place.former_versions()] {
        left.extend(versions_left(place, &folder, current.as_deref())?);
    }
    let last = left
        .iter()
        .max_by_key(|version| version.since)
        .map(|version| version.path.clone());
    let said = loaded::read(place);
    let gone: Vec<Left> = left
        .into_iter()
        .filter(|version| {
            let resolved = first_pi.is_some_and(|started| version.since > started);
            !(Some(&version.path) == last.as_ref()
                || resolved
                || inuse::in_use(&version.path, &said))
        })
        .collect();
    // While the files are there to list; an entry left is only disk.
    let paths: Vec<PathBuf> = gone.iter().map(|version| version.path.clone()).collect();
    let _ = jiti::forget(&paths, caches);
    let mut removed = 0;
    for version in gone {
        let path = &version.path;
        fs::remove_dir_all(path).map_err(|error| format!("{}: {error}", path.display()))?;
        let _ = fs::remove_file(place.retired().join(&version.name));
        removed += 1;
    }
    // Not there, or still holding a version something uses: both fine.
    let _ = fs::remove_dir(place.former_versions());
    Ok(removed)
}

/// A version `current` has left, and when it left it.
struct Left {
    name: String,
    path: PathBuf,
    since: SystemTime,
}

/// The versions in `folder` other than `current`, removing what a stopped
/// build left there.
fn versions_left(
    place: &Place,
    folder: &Path,
    current: Option<&Path>,
) -> Result<Vec<Left>, String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Ok(Vec::new());
    };
    let mut left = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if name.starts_with('.') {
            // A build that stopped part way; this run holds the lock, so
            // no build is under way.
            fs::remove_dir_all(&path).map_err(|error| format!("{}: {error}", path.display()))?;
            continue;
        }
        if current.is_some() && fs::canonicalize(&path).ok().as_deref() == current {
            continue;
        }
        let marker = place.retired().join(&name);
        let since = if let Ok(since) = fs::metadata(&marker).and_then(|meta| meta.modified()) {
            since
        } else {
            // Left by something other than a swap: it left when it was
            // last written, as near as can be told.
            let written = fs::metadata(&path)
                .and_then(|meta| meta.modified())
                .map_err(|error| format!("{}: {error}", path.display()))?;
            retire(place, &name, written)?;
            written
        };
        left.push(Left { name, path, since });
    }
    Ok(left)
}
