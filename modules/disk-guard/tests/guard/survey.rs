use crate::discover::{CARGO_TAG, checkout, dir, file};
use disk_guard::activity::Process;
use disk_guard::band::Band;
use disk_guard::clock::Awake;
use disk_guard::config::Config;
use disk_guard::logs::{KEEP, LIMIT};
use disk_guard::plan::Class;
use disk_guard::replaced::Uses;
use disk_guard::shared::Ledgers;
use disk_guard::sizes::Sizes;
use disk_guard::snapshots::Boot;
use disk_guard::survey::{Action, LedgerNotes, Offer, World, survey};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

const BOOT: Boot = Boot {
    wall: 0.0,
    ticks: 100.0,
};

pub fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
}

pub fn config(sources: &str) -> Config {
    Config::parse(&format!(
        r#"{{ "version": 1, "scope": "user", "sources": {{ {sources} }} }}"#
    ))
    .unwrap()
}

pub fn offers(
    config: &Config,
    processes: &[Process],
    finished: &dyn Fn(&Path) -> bool,
) -> Vec<Offer> {
    offers_after(config, processes, finished, &BTreeMap::new())
}

fn offers_after(
    config: &Config,
    processes: &[Process],
    finished: &dyn Fn(&Path) -> bool,
    ran: &BTreeMap<String, f64>,
) -> Vec<Offer> {
    offers_using(config, processes, finished, ran, &Uses::default())
}

pub fn offers_using(
    config: &Config,
    processes: &[Process],
    finished: &dyn Fn(&Path) -> bool,
    ran: &BTreeMap<String, f64>,
    uses: &Uses,
) -> Vec<Offer> {
    surveyed(
        config,
        processes,
        finished,
        ran,
        uses,
        (now(), Sizes::default()),
    )
    .0
}

/// What a survey offers now, of builds `uses` says were heard, after the
/// machine was awake and asleep as `awake` saw it.
pub fn offers_awake(config: &Config, uses: &Uses, awake: &Awake) -> Vec<Offer> {
    let none = BTreeMap::new();
    surveyed_pinned(
        config,
        &[],
        &|_| false,
        &|_| false,
        &none,
        uses,
        (now(), Sizes::default(), awake),
    )
    .0
}

/// What a survey offers at `at`, in wall seconds.
fn offers_at(config: &Config, at: f64) -> Vec<Offer> {
    offers_sized(config, at, Sizes::default()).0
}

/// What a survey offers at `at` after earlier ones sized what `sizes`
/// holds, and what it leaves sized for the next.
pub fn offers_sized(config: &Config, at: f64, sizes: Sizes) -> (Vec<Offer>, Sizes) {
    let none = BTreeMap::new();
    let (found, _, sizes) = surveyed(
        config,
        &[],
        &|_| false,
        &none,
        &Uses::default(),
        (at, sizes),
    );
    (found, sizes)
}

/// What a survey at `at` offers after earlier ones sized what `sizes`
/// holds, how many times it walked a root for targets and installs, and
/// what it leaves sized for the next.
pub fn surveyed(
    config: &Config,
    processes: &[Process],
    finished: &dyn Fn(&Path) -> bool,
    ran: &BTreeMap<String, f64>,
    uses: &Uses,
    (at, sizes): (f64, Sizes),
) -> (Vec<Offer>, usize, Sizes) {
    surveyed_pinned(
        config,
        processes,
        finished,
        &|_| false,
        ran,
        uses,
        (at, sizes, &Awake::default()),
    )
}

/// As `surveyed`, with the checkouts `pinned` says are snapshots a broker
/// pinned at a commit, and the machine awake as `awake` saw it.
pub fn surveyed_pinned(
    config: &Config,
    processes: &[Process],
    finished: &dyn Fn(&Path) -> bool,
    pinned: &dyn Fn(&Path) -> bool,
    ran: &BTreeMap<String, f64>,
    uses: &Uses,
    (at, sizes, awake): (f64, Sizes, &Awake),
) -> (Vec<Offer>, usize, Sizes) {
    let (found, walked, sizes, _) = surveyed_asking(
        config,
        processes,
        finished,
        pinned,
        ran,
        uses,
        (at, sizes, awake, &|| false, None),
    );
    (found, walked, sizes)
}

/// What a survey at `at` offers after earlier ones sized what `sizes`
/// holds, asking `stop` as it walks, and what it leaves sized for the next.
pub fn offers_stopping(
    config: &Config,
    at: f64,
    sizes: Sizes,
    stop: &dyn Fn() -> bool,
) -> (Vec<Offer>, Sizes) {
    let none = BTreeMap::new();
    let (found, _, sizes, _) = surveyed_asking(
        config,
        &[],
        &|_| false,
        &|_| false,
        &none,
        &Uses::default(),
        (at, sizes, &Awake::default(), stop, None),
    );
    (found, sizes)
}

/// What a survey offers when each root is walked only within `only`.
pub fn offers_within(config: &Config, only: &[PathBuf]) -> Vec<Offer> {
    let none = BTreeMap::new();
    let (found, ..) = surveyed_asking(
        config,
        &[],
        &|_| false,
        &|_| false,
        &none,
        &Uses::default(),
        (
            now(),
            Sizes::default(),
            &Awake::default(),
            &|| false,
            Some(only),
        ),
    );
    found
}

/// As `surveyed_pinned`, asking `stop` as it walks, within `only` when
/// given, with what the survey noted of mycelium's ledgers.
pub fn surveyed_asking(
    config: &Config,
    processes: &[Process],
    finished: &dyn Fn(&Path) -> bool,
    pinned: &dyn Fn(&Path) -> bool,
    ran: &BTreeMap<String, f64>,
    uses: &Uses,
    (at, sizes, awake, stop, only): (f64, Sizes, &Awake, &dyn Fn() -> bool, Option<&[PathBuf]>),
) -> (Vec<Offer>, usize, Sizes, LedgerNotes) {
    // As the daemon does before each survey.
    let mut sizes = sizes;
    sizes.began(at);
    let mut finished = |dir: &Path| finished(dir);
    let said = BTreeMap::new();
    let mut world = World {
        processes,
        me: std::process::id(),
        uid: unsafe { libc::geteuid() },
        home: None,
        boot: BOOT,
        awake,
        now: at,
        finished: &mut finished,
        pinned,
        ran,
        said: &said,
        uses,
        kept: Vec::new(),
        ledger_notes: std::cell::RefCell::default(),
        counted: std::cell::RefCell::default(),
        sizes: std::cell::RefCell::new(sizes),
        walked: 0,
        only,
        marks: &mut disk_guard::marks::Marks::default(),
        stop,
    };
    let mut found = survey(config, &mut world);
    found.sort_by(|a, b| a.candidate.path.cmp(&b.candidate.path));
    let (walked, notes) = (world.walked, world.ledger_notes.take());
    // As the daemon does after each whole survey a stop didn't cut short.
    let mut sizes = world.sizes.take();
    if !stop() {
        sizes.ended();
    }
    (found, walked, sizes, notes)
}

pub fn find<'a>(offers: &'a [Offer], path: &Path) -> &'a Offer {
    offers
        .iter()
        .find(|offer| offer.candidate.path == path)
        .unwrap_or_else(|| {
            let paths: Vec<_> = offers.iter().map(|offer| &offer.candidate.path).collect();
            panic!("{} isn't offered among {paths:?}", path.display())
        })
}

pub fn real(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap()
}

/// A checkout with a built target and an install beside it.
pub fn src(root: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let app = checkout(root, "app", ".");
    let target = dir(&app.join("target"));
    file(&target.join("CACHEDIR.TAG"), CARGO_TAG);
    file(
        &target.join("debug/deps/libapp-0123456789abcdef.rlib"),
        "rlib",
    );
    file(&app.join("package.json"), "{}");
    file(&app.join("package-lock.json"), "{}");
    let modules = dir(&app.join("node_modules/left-pad"));
    (app, target, modules.parent().unwrap().to_owned())
}

pub fn written_ago(path: &Path, seconds: f64) {
    use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, utimensat};
    let at = Timespec {
        tv_sec: crate::whole_seconds(now() - seconds),
        tv_nsec: 0,
    };
    let times = Timestamps {
        last_access: at,
        last_modification: at,
    };
    utimensat(CWD, path, &times, AtFlags::SYMLINK_NOFOLLOW).unwrap();
}

pub const DAY: f64 = 86_400.0;

#[test]
fn caches_are_offered_whole_or_by_entry_with_their_rank_and_band() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let npm = dir(&home.join(".npm/_cacache/index-v5"));
    file(&npm.join("x"), "index");
    let go = dir(&home.join(".cache/go-build"));
    let entry = go.join("ab").join(format!("{}-d", "ab".repeat(32)));
    file(&entry, "output");
    file(&go.join("README"), "go");
    let config = config(&format!(
        r#""npm": {{ "kind": "cache", "path": "{}", "rank": 3 }},
           "go": {{ "kind": "cache", "path": "{}", "protocol": "go-build", "rank": 1, "from": "filling" }},
           "gone": {{ "kind": "cache", "path": "{}" }}"#,
        home.join(".npm/_cacache").display(),
        go.display(),
        home.join(".cache/missing").display()
    ));
    let found = offers(&config, &[], &|_| false);
    assert_eq!(found.len(), 2);
    let whole = find(&found, &home.join(".npm/_cacache"));
    assert_eq!(
        whole.candidate.class,
        Class::Cache {
            rank: 3,
            from: Band::NearlyFull
        }
    );
    assert_eq!(
        whole.action,
        Action::Entry {
            root: home.join(".npm")
        }
    );
    assert!(whole.candidate.size >= 5);
    let by_entry = find(&found, &entry);
    assert_eq!(
        by_entry.candidate.class,
        Class::Cache {
            rank: 1,
            from: Band::Filling
        }
    );
    assert_eq!(by_entry.action, Action::CacheEntry { root: go.clone() });
}

#[test]
fn temp_leftovers_trash_and_scratch_are_offered() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let temp = dir(&home.join("tmp"));
    let leftover = dir(&temp.join("tmp.Ab3dE9fGh1"));
    file(&leftover.join("f"), "x");
    let living = dir(&temp.join("tmp.Zz9yX8wV7u"));
    let trash = dir(&home.join("Trash"));
    file(&trash.join("files/old.txt"), "old");
    file(
        &trash.join("info/old.txt.trashinfo"),
        "[Trash Info]\nPath=/x\nDeletionDate=2020-01-01T00:00:00\n",
    );
    let scratch = dir(&home.join("scratch"));
    let run = dir(&scratch.join("run-1"));
    file(&run.join("out"), "x");
    let config = config(&format!(
        r#""temp": {{ "kind": "temp", "path": "{}" }},
           "trash": {{ "kind": "trash", "path": "{}" }},
           "scratch": {{ "kind": "scratch", "path": "{}", "healthy": "30d" }}"#,
        temp.display(),
        trash.display(),
        scratch.display()
    ));
    let shell = Process {
        pid: 77,
        env: vec![(OsString::from("TMPDIR"), living.clone().into_os_string())],
        readable: true,
        ..Default::default()
    };
    let found = offers(&config, &[shell], &|_| false);
    let offered = find(&found, &leftover);
    assert_eq!(offered.candidate.class, Class::Temp);
    assert_eq!(offered.action, Action::Entry { root: temp.clone() });
    assert!(
        !found.iter().any(|offer| offer.candidate.path == living),
        "a shell's TMPDIR"
    );
    let trashed = find(&found, &trash.join("files/old.txt"));
    assert_eq!(trashed.candidate.class, Class::Trash);
    assert_eq!(
        trashed.action,
        Action::Trash {
            trash: trash.clone()
        }
    );
    let scratched = find(&found, &run);
    assert_eq!(
        scratched.candidate.class,
        Class::Scratch {
            healthy: Some(30.0 * 86_400.0)
        }
    );
    assert_eq!(
        scratched.action,
        Action::Entry {
            root: scratch.clone()
        }
    );
}

#[test]
fn core_dumps_and_builds_no_nix_runs_are_offered_and_a_running_build_is_not() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let root = real(root.path());
    let cores = dir(&root.join("coredump"));
    let dump = cores.join(format!(
        "core.app.1000.{}.4242.1700000000000000.zst",
        "ab".repeat(16)
    ));
    file(&dump, "a dump");
    let builds = dir(&root.join("builds"));
    // Nix makes a build's folder private; one opened to others was kept.
    let private = |path: &Path| {
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    };
    let abandoned = dir(&builds.join("nix-4243-1"));
    file(&abandoned.join("out"), "half built");
    private(&abandoned);
    let running = dir(&builds.join("nix-4244-1"));
    private(&running);
    let boot = dir(&root.join("boot"));
    let config = Config::parse(&format!(
        r#"{{ "version": 1, "scope": "system", "boot": "{}", "sources": {{
             "cores": {{ "kind": "coredumps", "path": "{}" }},
             "builds": {{ "kind": "nix-builds", "path": "{}" }} }} }}"#,
        boot.display(),
        cores.display(),
        builds.display()
    ))
    .unwrap();
    // The worker that made the running build, started before it.
    let worker = Process {
        pid: 4244,
        exe: Some(PathBuf::from("/run/current-system/sw/bin/nix-daemon")),
        cmdline: vec![OsString::from("nix-daemon")],
        readable: true,
        ..Default::default()
    };
    let found = offers(&config, &[worker], &|_| false);
    let paths: Vec<&Path> = found
        .iter()
        .map(|offer| offer.candidate.path.as_path())
        .collect();
    assert_eq!(
        paths,
        [abandoned.as_path(), dump.as_path()],
        "the running build was offered, or the others weren't"
    );
    let offered = find(&found, &dump);
    assert_eq!(offered.candidate.class, Class::Coredump);
    assert_eq!(
        offered.action,
        Action::Entry {
            root: cores.clone()
        }
    );
    let offered = find(&found, &abandoned);
    assert_eq!(offered.candidate.class, Class::NixBuild);
    assert_eq!(
        offered.action,
        Action::Entry {
            root: builds.clone()
        }
    );
}

#[test]
fn what_a_killed_git_left_staged_is_offered_once_no_git_works_there() {
    // One large repository held 70 folders a fetch stages its packs in, 9.8
    // GiB, left by fetches killed on the way; git removes them only as it
    // exits, and never looks for them again.
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let git = dir(&home.join("big/git"));
    let staged = dir(&git.join("objects/tmp_objdir-packfile-uri-x1Yz2W"));
    file(&staged.join("pack-1.pack"), "a pack");
    let pack = git.join("objects/pack/tmp_pack_Qw3Er4");
    file(&pack, "half a pack");
    file(&git.join("objects/pack/pack-1234.pack"), "a pack");
    let config = config(&format!(
        r#""big": {{ "kind": "git", "repos": ["{}"] }}"#,
        git.display()
    ));
    let found = offers(&config, &[], &|_| false);
    let paths: Vec<&Path> = found
        .iter()
        .map(|offer| offer.candidate.path.as_path())
        .collect();
    assert_eq!(paths, [pack.as_path(), staged.as_path()]);
    for offer in &found {
        assert_eq!(offer.candidate.class, Class::GitTemporary);
        assert_eq!(
            offer.action,
            Action::Entry {
                root: git.join("objects")
            }
        );
    }
    let fetch = Process {
        uid: unsafe { libc::geteuid() },
        exe: Some(PathBuf::from("/nix/store/abc-git/bin/git")),
        cmdline: vec![OsString::from("git")],
        cwd: Some(git.clone()),
        readable: true,
        ..Default::default()
    };
    assert_eq!(offers(&config, &[fetch], &|_| false), []);
}

#[test]
fn orphaned_snapshots_and_finished_workspaces_are_offered() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let snapshots = dir(&home.join("snapshots"));
    let orphan = dir(&snapshots.join("repo_1_4242"));
    dir(&snapshots.join("repo_1_77"));
    let quests = dir(&home.join("quests"));
    file(
        &quests.join("QEST-20200101-ABCDEF/README.md"),
        "---\nid: QEST-20200101-ABCDEF\nstatus: concluded\nupdated: 2020-01-01\n---\n# Done\n",
    );
    let workspaces = dir(&home.join("workspaces"));
    let workspace = dir(&workspaces.join("QEST-20200101-ABCDEF"));
    file(&workspace.join("notes"), "x");
    let config = config(&format!(
        r#""snapshots": {{ "kind": "snapshots", "path": "{}", "pattern": "^[a-z]+_\\d+_(?P<pid>\\d+)$", "command": "snapd" }},
           "workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}" }}"#,
        snapshots.display(),
        workspaces.display(),
        quests.display()
    ));
    let snapd = Process {
        pid: 77,
        exe: Some(PathBuf::from("/usr/bin/snapd")),
        cmdline: vec![OsString::from("snapd")],
        readable: true,
        ..Default::default()
    };
    let found = offers(&config, &[snapd], &|_| false);
    let orphaned = find(&found, &orphan);
    assert_eq!(orphaned.candidate.class, Class::Snapshot);
    assert_eq!(
        orphaned.action,
        Action::Entry {
            root: snapshots.clone()
        }
    );
    assert!(
        !found
            .iter()
            .any(|offer| offer.candidate.path == snapshots.join("repo_1_77"))
    );
    let done = find(&found, &workspace);
    assert_eq!(done.candidate.class, Class::Workspace);
    assert_eq!(
        done.action,
        Action::Workspace {
            root: workspaces.clone(),
            ledgers: Ledgers {
                folders: Vec::new(),
                quest: "QEST-20200101-ABCDEF".to_owned(),
            },
        }
    );
}

// A quest at work keeps its scratch, but a browser's profile in its tmp/
// belongs to the browser, which made it for one run: once an hour passes
// with nothing written to it, that run is over. Its other entries stay.
#[test]
fn a_browser_profile_in_a_quest_at_works_scratch_is_spent_once_at_rest() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let quests = dir(&home.join("quests"));
    file(
        &quests.join("QEST-20200101-ABCDEF/README.md"),
        "---\nid: QEST-20200101-ABCDEF\nstatus: active\nupdated: 2020-01-01\n---\n# At work\n",
    );
    let workspaces = dir(&home.join("workspaces"));
    let tmp = dir(&workspaces.join("QEST-20200101-ABCDEF/tmp"));
    let profile = dir(&tmp.join("fc-chrome-V2kUKp/Default"));
    let profile = profile.parent().unwrap().to_owned();
    file(&profile.join("Local State"), "{}");
    file(&tmp.join("livewide3/notes"), "x");
    let config = config(&format!(
        r#""workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}" }}"#,
        workspaces.display(),
        quests.display()
    ));
    assert_eq!(offers_at(&config, now()), [], "written to just now");
    let found = offers_at(&config, now() + 3_601.0);
    assert_eq!(found.len(), 1, "{found:?}");
    let spent = find(&found, &profile);
    assert_eq!(spent.candidate.class, Class::Temp);
    assert!(spent.candidate.spent);
    assert_eq!(spent.action, Action::Entry { root: tmp.clone() });
}

#[test]
fn producers_are_offered_where_they_free_idle_since_they_last_ran() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let trees = dir(&home.join("trees"));
    let config = config(&format!(
        r#""tec": {{ "kind": "producer", "command": ["/bin/tec", "cache", "gc"],
                    "path": "{0}", "every": "6h", "timeout": "5m" }},
           "fresh": {{ "kind": "producer", "command": ["/bin/fresh"],
                      "path": "{0}", "from": "nearly-full", "timeout": "1m" }}"#,
        trees.display()
    ));
    let ran = [("fresh".to_owned(), now() - 100.0)].into();
    let found = offers_after(&config, &[], &|_| false, &ran);
    assert_eq!(found.len(), 2);
    let tec = find(&found, &PathBuf::from(format!("{}#tec", trees.display())));
    assert_eq!(
        tec.candidate.class,
        Class::Producer {
            every: Some(6.0 * 3600.0),
            from: None
        }
    );
    // It never ran.
    crate::assert_exactly(tec.candidate.idle, f64::INFINITY);
    assert_eq!(tec.candidate.size, 0, "what it frees is measured");
    assert_eq!(
        tec.action,
        Action::Run {
            root: trees.clone(),
            source: "tec".to_owned(),
            argv: vec!["/bin/tec".into(), "cache".into(), "gc".into()],
            timeout: Duration::from_secs(300),
        }
    );
    assert_eq!(tec.device, disk_guard::pool::pool(&trees).unwrap());
    let fresh = find(&found, &PathBuf::from(format!("{}#fresh", trees.display())));
    assert!(
        (fresh.candidate.idle - 100.0).abs() < 5.0,
        "{}",
        fresh.candidate.idle
    );
}

#[test]
fn podmans_prunes_are_offered_where_its_storage_lies() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let storage = dir(&home.join("containers/storage"));
    let config = config(&format!(
        r#""podman": {{ "kind": "podman", "command": "/bin/podman", "path": "{}" }}"#,
        storage.display()
    ));
    let ran = [("podman".to_owned(), now() - 100.0)].into();
    let found = offers_after(&config, &[], &|_| false, &ran);
    assert_eq!(found.len(), 2);
    let named = |suffix: &str| PathBuf::from(format!("{}#{suffix}", storage.display()));
    let dangling = find(&found, &named("podman"));
    assert_eq!(dangling.candidate.class, Class::Podman { unused: false });
    assert!((dangling.candidate.idle - 100.0).abs() < 5.0);
    let argv = |args: &[&str]| -> Vec<String> {
        std::iter::once("/bin/podman")
            .chain(args.iter().copied())
            .map(str::to_owned)
            .collect()
    };
    let run = |source: &str, args: &[&str]| Action::Run {
        root: storage.clone(),
        source: source.to_owned(),
        argv: argv(args),
        timeout: Duration::from_secs(300),
    };
    assert_eq!(
        dangling.action,
        run("podman", &["image", "prune", "--force", "--build-cache"])
    );
    let unused = find(&found, &named("podman:unused"));
    assert_eq!(unused.candidate.class, Class::Podman { unused: true });
    // Its last run is remembered apart from the build cache's, so it never ran.
    crate::assert_exactly(unused.candidate.idle, f64::INFINITY);
    assert_eq!(
        unused.action,
        run("podman:unused", &["image", "prune", "--force", "--all"])
    );
}

#[test]
fn logs_past_their_limit_are_offered_to_be_trimmed() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let logs = dir(&home.join("logs"));
    let sized = |name: &str, len: u64| {
        let path = logs.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        // Sparse, so the test writes nothing.
        fs::File::create(&path).unwrap().set_len(len).unwrap();
        path
    };
    let big = sized("dev/run.log", LIMIT + 1);
    sized("small.log", LIMIT);
    sized("big.txt", LIMIT + 1);
    let config = config(&format!(
        r#""logs": {{ "kind": "logs", "path": "{}" }}"#,
        logs.display()
    ));
    let found = offers(&config, &[], &|_| false);
    assert_eq!(found.len(), 1, "{found:?}");
    let offered = find(&found, &big);
    assert_eq!(offered.candidate.class, Class::Log);
    assert_eq!(
        offered.candidate.size,
        LIMIT + 1 - KEEP,
        "what trimming drops"
    );
    assert_eq!(offered.action, Action::Trim { root: logs.clone() });
}

#[test]
fn a_survey_within_some_folders_walks_each_root_only_there() {
    // A tree's end surveys only that tree: on 2 December a survey of every
    // source for each session's end read 12 GB to free nothing.
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let (_, ended, _) = src(&root.join("trees/fix-1"));
    let (_, other, _) = src(&root.join("trees/fix-2"));
    let config = config(&format!(
        r#""src": {{ "kind": "cargo", "roots": ["{}/trees"] }}"#,
        root.display()
    ));
    let targets = |only: &[PathBuf]| -> Vec<PathBuf> {
        let mut paths: Vec<_> = offers_within(&config, only)
            .into_iter()
            .map(|offer| offer.candidate.path)
            .filter(|path| path.ends_with("target"))
            .collect();
        paths.sort();
        paths
    };
    assert_eq!(
        targets(&[root.join("trees/fix-1")]),
        vec![ended.clone()],
        "a folder under the root walks only that folder"
    );
    assert_eq!(
        targets(std::slice::from_ref(&root)),
        [ended, other],
        "a root inside a folder is walked whole"
    );
}

#[test]
fn a_clear_surveys_only_the_sources_inside_its_folder_or_holding_it() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = Config::parse(&format!(
        r#"{{ "version": 1, "scope": "user",
             "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
             "sources": {{
               "src": {{ "kind": "cargo", "roots": ["{0}/src", "{0}/trees"] }},
               "trash": {{ "kind": "trash", "path": "{0}/share/Trash" }},
               "go": {{ "kind": "cache", "path": "{0}/cache/go-build" }},
               "merged": {{ "kind": "finished", "remote": "^https://example\\.com/",
                            "command": ["/bin/merged"], "timeout": "20s" }} }} }}"#,
        root.display()
    ))
    .unwrap();
    let names = |folders: &[&str]| -> Vec<String> {
        let folders: Vec<_> = folders.iter().map(|folder| root.join(folder)).collect();
        disk_guard::survey::within(&config, &folders)
            .sources
            .into_keys()
            .collect()
    };
    assert_eq!(
        names(&["trees/fix-1/target"]),
        ["merged", "src"],
        "a folder under one of a source's roots, and what judges a tree finished"
    );
    assert_eq!(
        names(&["cache"]),
        ["go", "merged"],
        "a source inside the folder"
    );
    assert_eq!(
        names(&["share/Trash/files/a.txt", "cache/go-build"]),
        ["go", "merged", "trash"]
    );
    let inside = |folders: &[&str]| -> Vec<String> {
        let folders: Vec<_> = folders.iter().map(|folder| root.join(folder)).collect();
        disk_guard::survey::inside(&config, &folders)
            .sources
            .into_keys()
            .collect()
    };
    assert_eq!(
        inside(&["trees/fix-1", "share/Trash/files/a.txt"]),
        ["merged", "src"],
        "a tree's end surveys no folder of a source's own that holds it"
    );
    assert_eq!(
        inside(&["cache"]),
        ["go", "merged"],
        "but one lying inside it"
    );
}

/// Why a survey offered a producer nothing is read from its folder, each
/// cause told apart: the log's one line is what a person asking why a
/// cleanup hasn't run has to go on. A link to a folder is read through,
/// as the survey reads it, so it isn't said to be no folder.
#[test]
fn why_a_producer_was_offered_nothing_is_read_from_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    fs::create_dir_all(root.join("plain")).unwrap();
    fs::write(root.join("file"), "").unwrap();
    std::os::unix::fs::symlink(root.join("plain"), root.join("link")).unwrap();
    for (folder, why) in [
        ("gone", "its folder gone"),
        ("file", "its path not a folder"),
        ("file/under", "its folder unreadable: "),
        ("link", "its disk unknown"),
        ("plain", "its disk unknown"),
    ] {
        let said = disk_guard::survey::unoffered(&root.join(folder));
        let told = if why.ends_with(": ") {
            said.starts_with(why) && said.len() > why.len()
        } else {
            said == why
        };
        assert!(told, "{folder} was said to be offered nothing for {said:?}");
    }
}
