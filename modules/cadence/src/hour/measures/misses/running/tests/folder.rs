//! How a core change to the harness's folder is judged from end to end,
//! over histories of the test's own: by the harness installed and the
//! mirror it installs from, whatever the last switch carries, in both of
//! the mirror's states, the harness's own repository and core's.

use std::path::Path;

use super::*;
use crate::axes::landings::mirror::tests::{git, merged};

/// The pi host's program, which a change to would wait on the hosts, and
/// so on what this machine runs: no change here touches it.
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

/// What `unrun_at` holds of `changes`, core's checkout at `core` running
/// at `switched` and the harness installed at `installed` from `mirror`,
/// judged with nothing kept from a judging before.
fn held(
    changes: &[Named],
    core: (&Path, &str),
    mirror: (&Path, &str),
) -> BTreeMap<Named, &'static str> {
    let kept = tempfile::tempdir().expect("a scratch folder");
    let repos = Checkouts::from([
        ("core".to_owned(), core.0.to_owned()),
        ("harness".to_owned(), mirror.0.to_owned()),
    ]);
    let revs = BTreeMap::from([
        ("core".to_owned(), core.1.to_owned()),
        ("harness".to_owned(), mirror.1.to_owned()),
    ]);
    let changes = changes.iter().cloned().collect();
    unrun_at(&changes, &repos, "", &revs, kept.path())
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
}

#[test]
fn a_mirror_that_isnt_cores_yet_holds_a_core_change_as_the_hours_own() {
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
        BTreeMap::from([(change("core", 1), NOT_FETCHED)]),
        "a core change the harness's mirror doesn't hold yet ran, was asked of its owner, \
         or was asked of core's checkout, which has no revision of the install's"
    );
    assert!(
        NOT_FETCHED.starts_with(UNSEEN),
        "a change waiting on a fetch was its owner's to mend"
    );
    // A change of the harness's own repository is found by its number
    // there, and never in a mirror that is core's, whose #1 is core's.
    let old = [change("harness", 1)];
    assert_eq!(
        held(&old, (&core, &merges[1]), (&own, &olds[0])),
        BTreeMap::new(),
        "a change of the harness's own repository wasn't found in its own mirror"
    );
    assert_eq!(
        held(&old, (&core, &merges[1]), (&core, &merges[1])),
        BTreeMap::from([(change("harness", 1), UNFOUND)]),
        "an old harness change was read as core's change of the same number"
    );
}
