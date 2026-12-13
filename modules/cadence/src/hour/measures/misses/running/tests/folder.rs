//! How a core change to the harness's folder is judged from end to end,
//! over histories of the test's own: by the harness installed and the
//! mirror it installs from, whatever the last switch carries, in both of
//! the mirror's states, the harness's own repository and core's.

use std::path::Path;

use super::*;
use crate::axes::landings::mirror::tests::{git, merged};

/// The pi host's program, which a change to waits on the hosts: only the
/// test that gives the hosts itself changes it, so none reads this
/// machine's.
const PROGRAM: [(&str, &str); 2] = [
    (
        "harness/scripts/pi-host.mjs",
        "import { a } from \"../host/a.ts\";\n",
    ),
    ("harness/host/a.ts", "export const a = 1;\n"),
];

fn change(repo: &str, number: u64) -> Named {
    Named {
        repo: repo.into(),
        number,
    }
}

/// Core's checkout and the harness's mirror, and the revision each runs
/// at: the last switch's, where one can be read, and the install's.
fn machine(
    core: (&Path, Option<&str>),
    mirror: (&Path, &str),
) -> (Checkouts, BTreeMap<String, String>) {
    let repos = Checkouts::from([
        ("core".to_owned(), core.0.to_owned()),
        ("harness".to_owned(), mirror.0.to_owned()),
    ]);
    let mut revs = BTreeMap::from([("harness".to_owned(), mirror.1.to_owned())]);
    if let Some(switched) = core.1 {
        revs.insert("core".to_owned(), switched.to_owned());
    }
    (repos, revs)
}

/// What `unrun_at` holds of `changes`, core's checkout at `core` running
/// at `switched` and the harness installed at `installed` from `mirror`,
/// judged with nothing kept from a judging before.
fn held(
    changes: &[Named],
    core: (&Path, &str),
    mirror: (&Path, &str),
) -> BTreeMap<Named, &'static str> {
    let kept = tempfile::tempdir().expect("a scratch folder");
    let (repos, revs) = machine((core.0, Some(core.1)), mirror);
    let changes = changes.iter().cloned().collect();
    unrun_at(&changes, &repos, "", &revs, kept.path())
}

/// Why a judging holds each of `changes`, as [`held`] judges them, on
/// a machine running the pi `hosts` and no conversation, and
/// the first installs it keeps, having kept `firsts` from the hour
/// before: the judging is given the hosts, so it reads none of this
/// machine's.
fn held_with(
    (hosts, firsts): (&[Host], &[(&str, i64)]),
    changes: &[Named],
    core: (&Path, Option<&str>),
    mirror: (&Path, &str),
) -> (Vec<Option<&'static str>>, BTreeMap<String, i64>) {
    let kept = tempfile::tempdir().expect("a scratch folder");
    let (repos, revs) = machine(core, mirror);
    let judging = Judging {
        repos: &repos,
        switches: "",
        revs: &revs,
        folder: kept.path(),
        firsts: firsts
            .iter()
            .map(|(key, at)| ((*key).to_owned(), *at))
            .collect(),
        now_firsts: std::cell::RefCell::default(),
        in_core: std::cell::OnceCell::new(),
        installed_in_core: std::cell::OnceCell::new(),
        hosts: std::cell::OnceCell::from(Some(hosts.to_vec())),
        talks: std::cell::OnceCell::from(Some(Vec::new())),
        services: std::cell::OnceCell::new(),
    };
    // Each change is asked of its own repository, as the hour asks it.
    let whys = changes
        .iter()
        .map(|change| judging.why(change, &repos[&change.repo].to_string_lossy()))
        .collect();
    (whys, judging.now_firsts.into_inner())
}

#[test]
fn a_core_change_to_the_harness_runs_by_the_install_whatever_the_switch_carries() {
    let root = tempfile::tempdir().expect("a scratch folder");
    // Core's #1 moves the harness alone, #2 the rest, and #3 both.
    let (core, merges) = merged(
        root.path(),
        "core",
        &PROGRAM,
        &[
            &["harness/docs/a.md"],
            &["docs/b.md"],
            &["harness/docs/c.md", "docs/c.md"],
        ],
    );
    let before = git(&core, &["rev-parse", &format!("{}^1", merges[0])]);
    let head = merges[2].as_str();
    let all = [change("core", 1), change("core", 2), change("core", 3)];
    // The mirror is core's, fetched whole, so it holds what core's does.
    assert_eq!(
        held(&all, (&core, head), (&core, &before)),
        BTreeMap::from([
            (change("core", 1), NOT_CARRIED),
            (change("core", 3), NOT_CARRIED),
        ]),
        "a core change to the harness ran by the switch, which brings a session none of it, \
         or one beside the harness waited on the install"
    );
    assert_eq!(
        held(&all, (&core, head), (&core, &merges[0])),
        BTreeMap::from([(change("core", 3), NOT_CARRIED)]),
        "a change the install carries was held, or one past it ran"
    );
    assert_eq!(
        held(&all, (&core, head), (&core, head)),
        BTreeMap::new(),
        "a change the switch and the install both carry was held"
    );
    assert_eq!(
        held(&all, (&core, &before), (&core, head)),
        BTreeMap::from([
            (change("core", 2), "the last switch doesn't carry it"),
            (change("core", 3), "the last switch doesn't carry it"),
        ]),
        "a change to the harness alone waited on a switch, or one to the rest of core ran \
         by the install"
    );
    // An install git can't say whose it is, is asked nothing more of.
    assert_eq!(
        held(&all, (&core, head), (&root.path().join("nowhere"), head)),
        BTreeMap::from([
            (change("core", 1), REV_UNREAD),
            (change("core", 3), REV_UNREAD),
        ]),
        "a core change to the harness was judged on by a mirror git couldn't read"
    );
}

/// The program's path, which no test drove whole: a core change to a
/// file the pi host's program loads waits on each host started before
/// the install that carries it, the program followed from the harness's
/// folder in the mirror, and the install asked of the mirror, which lags
/// core's checkout by a fetch.
#[test]
fn a_core_change_to_the_hosts_program_waits_on_the_hosts_by_the_install() {
    let root = tempfile::tempdir().expect("a scratch folder");
    // Core's #1 moves a file the program loads, #2 one it doesn't, and
    // #3, which the mirror hasn't fetched, another.
    let (core, merges) = merged(
        root.path(),
        "core",
        &PROGRAM,
        &[
            &["harness/host/a.ts"],
            &["harness/docs/z.md"],
            &["harness/host/c.ts"],
        ],
    );
    git(&core, &["branch", "fetched", &merges[1]]);
    let mirror = root.path().join("pi/mirror.git");
    std::fs::create_dir_all(&mirror).expect("the mirror's folder");
    git(&mirror, &["init", "-q", "--bare", "-b", "main"]);
    let from = core.to_string_lossy();
    git(&mirror, &["fetch", "-q", &from, "fetched:main"]);
    // pi-packages' link to the version installed, made as the test runs.
    let installed = merges[1].as_str();
    std::os::unix::fs::symlink(
        format!("versions/{installed}"),
        root.path().join("pi/current"),
    )
    .expect("the install's link");
    let now = jiff::Timestamp::now().as_second();
    let all = [change("core", 1), change("core", 2), change("core", 3)];
    let at = (core.as_path(), Some(merges[2].as_str()));
    let (whys, firsts) = held_with(
        (&[host(None, Some(now - 3600))], &[]),
        &all,
        at,
        (&mirror, installed),
    );
    assert_eq!(
        whys,
        [
            Some("a pi host or conversation runs the harness from before it"),
            None,
            Some(NOT_FETCHED),
        ],
        "a core change to the hosts' program didn't wait on a host started before its \
         install, one to a file the program doesn't load did, as where the program is \
         followed from core's own top, or one the mirror lacks was asked of core's checkout"
    );
    assert!(
        firsts.contains_key("core #1"),
        "the install that first carried a core change wasn't kept as core's: {firsts:?}"
    );
    let (whys, _) = held_with(
        (&[host(None, Some(now + 3600))], &[]),
        &all[..1],
        at,
        (&mirror, installed),
    );
    assert_eq!(
        whys,
        [None],
        "a core change to the hosts' program waited on a host started since its install"
    );
}

/// A change wholly inside the harness's folder waits on no switch, so
/// one the hour can't read, as after a boot into an older generation,
/// doesn't hold it.
#[test]
fn a_core_change_to_the_harness_alone_runs_by_the_install_with_no_switch_read() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (core, merges) = merged(
        root.path(),
        "core",
        &PROGRAM,
        &[
            &["harness/docs/a.md"],
            &["docs/b.md"],
            &["harness/docs/c.md", "docs/c.md"],
        ],
    );
    let all = [change("core", 1), change("core", 2), change("core", 3)];
    let (whys, _) = held_with((&[], &[]), &all, (&core, None), (&core, &merges[2]));
    let unseen = Some("cadence can't see what runs here");
    assert_eq!(
        whys,
        [None, unseen, unseen],
        "a change to the harness alone waited on a switch the hour couldn't read, or one \
         to the rest of core ran without it"
    );
}

#[test]
fn an_install_that_isnt_cores_yet_holds_a_change_as_the_hours_own() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (core, merges) = merged(
        root.path(),
        "core",
        &PROGRAM,
        &[&["harness/docs/a.md"], &["docs/b.md"]],
    );
    // The harness's own repository, whose #1 is another change than core's.
    let (own, olds) = merged(
        root.path(),
        "own",
        &[
            (
                "scripts/pi-host.mjs",
                "import { a } from \"../host/a.ts\";\n",
            ),
            ("host/a.ts", "export const a = 1;\n"),
        ],
        &[&["docs/x.md"]],
    );
    let all = [change("core", 1), change("core", 2)];
    assert_eq!(
        held(&all, (&core, &merges[1]), (&own, &olds[0])),
        BTreeMap::from([(change("core", 1), NOT_TURNED)]),
        "a core change the harness can't install yet, from its own repository, ran, was \
         said to wait on a fetch, or was asked of core's checkout, which has no revision \
         of the install's"
    );
    // A change of the harness's own repository is found by its number
    // there, and never in a mirror that is core's, whose #1 is core's.
    let old = [change("harness", 1)];
    assert_eq!(
        held(&old, (&core, &merges[1]), (&own, &olds[0])),
        BTreeMap::new(),
        "a change of the harness's own repository wasn't found in its own mirror"
    );
    // The mirror once pi-packages fetches core into it: its main is
    // core's, and it holds the old history still, which the install is a
    // commit of until a version from core builds.
    let mirror = root.path().join("pi/mirror.git");
    std::fs::create_dir_all(&mirror).expect("the mirror's folder");
    git(&mirror, &["init", "-q", "--bare", "-b", "main"]);
    git(
        &mirror,
        &["fetch", "-q", &core.to_string_lossy(), "main:main"],
    );
    git(
        &mirror,
        &["fetch", "-q", &own.to_string_lossy(), "main:old"],
    );
    let both = [change("core", 1), change("harness", 1)];
    assert_eq!(
        held(&both, (&core, &merges[1]), (&mirror, &olds[0])),
        BTreeMap::from([
            (change("core", 1), NOT_TURNED),
            (change("harness", 1), NOT_TURNED),
        ]),
        "a core change was said to wait on a fetch, or an old harness change read as \
         core's of the same number, where the mirror's main turned and the install hasn't"
    );
}

/// Core's folder was brought in as the old repository's last main, so an
/// install from core carries every change that repository merged, and a
/// reply naming one waits on nothing but the hosts started before it.
#[test]
fn an_old_harness_change_runs_once_the_install_is_cores() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (core, merges) = merged(root.path(), "core", &PROGRAM, &[&["harness/docs/a.md"]]);
    let mirror = root.path().join("pi/mirror.git");
    std::fs::create_dir_all(&mirror).expect("the mirror's folder");
    git(&mirror, &["init", "-q", "--bare", "-b", "main"]);
    git(
        &mirror,
        &["fetch", "-q", &core.to_string_lossy(), "main:main"],
    );
    let installed = merges[0].as_str();
    std::os::unix::fs::symlink(
        format!("versions/{installed}"),
        root.path().join("pi/current"),
    )
    .expect("the install's link");
    let now = jiff::Timestamp::now().as_second();
    let old = [change("harness", 1)];
    let at = (core.as_path(), Some(installed));
    let (whys, firsts) = held_with(
        (&[host(None, Some(now - 3600))], &[]),
        &old,
        at,
        (&mirror, installed),
    );
    assert_eq!(
        whys,
        [Some(
            "a pi host or conversation runs the harness from before it"
        )],
        "an old harness change, which may have reached the hosts' program, didn't wait on \
         a host started before the harness installed from core"
    );
    assert!(
        firsts.contains_key("harness #1"),
        "the install that first carried an old harness change wasn't kept: {firsts:?}"
    );
    let (whys, _) = held_with(
        (&[host(None, Some(now + 3600))], &[]),
        &old,
        at,
        (&mirror, installed),
    );
    assert_eq!(
        whys,
        [None],
        "an old harness change was held for good where the install, a commit of core's, \
         carries it"
    );
    // An install whose commit the mirror doesn't hold, so git can't say
    // whose it is, neither carries the change nor holds it for good.
    let gone = "0123456789abcdef0123456789abcdef01234567";
    assert_eq!(
        held(&old, (&core, installed), (&mirror, gone)),
        BTreeMap::from([(change("harness", 1), REV_UNREAD)]),
        "an old harness change ran, or was held as one no fetch mends, by an install \
         whose commit the mirror doesn't hold"
    );
}

/// The time an hour kept for an old harness change's first install holds
/// through a move from one of core's commits to another, each carrying
/// it, and is let go where his install left a version of the old
/// repository since, which can't be asked whether it carried it.
#[test]
fn an_old_harness_changes_first_install_is_kept_only_through_cores_versions() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (core, merges) = merged(
        root.path(),
        "core",
        &PROGRAM,
        &[&["harness/docs/a.md"], &["harness/docs/b.md"]],
    );
    let (own, olds) = merged(root.path(), "own", &[("docs/x.md", "")], &[&["docs/y.md"]]);
    let mirror = root.path().join("pi/mirror.git");
    std::fs::create_dir_all(root.path().join("pi/retired")).expect("the marks' folder");
    std::fs::create_dir_all(&mirror).expect("the mirror's folder");
    git(&mirror, &["init", "-q", "--bare", "-b", "main"]);
    git(
        &mirror,
        &["fetch", "-q", &core.to_string_lossy(), "main:main"],
    );
    git(
        &mirror,
        &["fetch", "-q", &own.to_string_lossy(), "main:old"],
    );
    let installed = merges[1].as_str();
    std::os::unix::fs::symlink(
        format!("versions/{installed}"),
        root.path().join("pi/current"),
    )
    .expect("the install's link");
    let now = jiff::Timestamp::now().as_second();
    let old = [change("harness", 1)];
    // A host started an hour ago, since the first install kept, two
    // hours ago, and before his install's last move, as the test runs.
    let judged = || {
        held_with(
            (
                &[host(None, Some(now - 3600))],
                &[("harness #1", now - 7200)],
            ),
            &old,
            (core.as_path(), Some(installed)),
            (&mirror, installed),
        )
    };
    let left = |commit: &str| {
        std::fs::write(root.path().join("pi/retired").join(commit), "").expect("a mark laid");
    };
    left(&merges[0]);
    let (whys, firsts) = judged();
    assert_eq!(
        (whys, firsts.get("harness #1")),
        (vec![None], Some(&(now - 7200))),
        "a first install kept was let go at a move between two of core's commits, so a \
         host started since it was held"
    );
    left(&olds[0]);
    let (whys, firsts) = judged();
    assert!(
        whys == [Some(
            "a pi host or conversation runs the harness from before it"
        )] && firsts.get("harness #1").is_some_and(|at| *at > now - 60),
        "a first install kept through a version of the old repository, which can't be \
         asked whether it carried the change, was trusted: {whys:?}, {firsts:?}"
    );
}
