//! Whose a change behind one of code-health's medians is. Code-health
//! gives each to the owner of the folders that hold most of its files,
//! since nothing a repository keeps says who wrote a change: every
//! commit bears one address. So the hour asked a folder's keeper what
//! made a change wide or slow that another session wrote: of ten asked
//! at 11:10 UTC on 15 December, five answered that it wasn't theirs. The
//! mesh does say: a landing's note names the session whose change it
//! was (`to_see`). A change core merged, which code-health names by its
//! merge, is here its writer's where a landing says one, and stays its
//! folders' owner's where none does: one landed further back than
//! [`BACK`], one whose merger named no writer and said nothing of it,
//! and one of any repository but core, whose merges this reads no log
//! of.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::to_see::{self, Landing};
use crate::hour::owing::{OF_CHANGES, address};
use crate::mesh::Mesh;

/// How far back a landing is read for whose its change was, in seconds:
/// two days. Code-health's read names a day of merges and stands up to
/// twelve hours, until its next, so an hour is asked of changes merged
/// up to a day and a half before it.
const BACK: i64 = 2 * to_see::SINCE;

/// What a landing calls core, before `#` and a change's number.
const CORE: &str = "core.nix";

/// What opens the subject of a pull request's merge, before its number.
const A_PULL: &str = "Merge pull request #";

/// How much of a merge's commit opens code-health's entry for it.
const SHORT: usize = 12;

/// Code-health's hour, `health`, with each change behind one of its
/// medians given to the session the mesh under `state_home` says landed
/// it in the two days before `now`, as [`by_writer`] says; `core_log` is
/// core main's log as the hour reads it, a line for each commit. With
/// the mesh unread it is `health` as it was, said in the journal: each
/// change is then asked of its folders' owner, as before.
#[must_use]
pub fn read(health: &str, core_log: &str, state_home: &Path, now: i64) -> String {
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    match to_see::read_back(&mesh, now, BACK) {
        Ok(landed) => by_writer(health, core_log, &landed),
        Err(why) => {
            eprintln!(
                "cadence: the mesh's landing notes weren't read, so each change behind a \
                 median is asked of its folders' owner and not its writer: {why}"
            );
            health.to_owned()
        }
    }
}

/// `health` with each entry of a median of changes moved, in its
/// `by_owner`, to the session that landed it: an entry opens with its
/// merge, `core_log` says which pull request that merged, and one of
/// `landed` says whose that change was. An entry stays where it is when
/// any of the three is missing, or the landing names no address. With
/// nothing to move, or a `health` that doesn't read, it is `health` as
/// it was.
#[must_use]
pub fn by_writer(health: &str, core_log: &str, landed: &[Landing]) -> String {
    let Ok(mut read) = serde_json::from_str::<Value>(health) else {
        return health.to_owned();
    };
    let merged = merged(core_log);
    let writers: BTreeMap<&str, &str> = landed
        .iter()
        .filter(|landing| address(&landing.by))
        .map(|landing| (landing.change.as_str(), landing.by.as_str()))
        .collect();
    let writer = |entry: &str| {
        let change = merged.get(entry.split(' ').next()?)?;
        writers.get(change.as_str()).copied()
    };
    let mut moved = false;
    for measure in read["measures"].as_array_mut().into_iter().flatten() {
        let of_changes = |name| OF_CHANGES.contains(&name);
        if !measure["measure"].as_str().is_some_and(of_changes) {
            continue;
        }
        let Some(owners) = measure["by_owner"].as_object() else {
            continue;
        };
        let mut whose: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
        for (owner, entries) in owners {
            for entry in entries.as_array().into_iter().flatten() {
                let to = entry.as_str().and_then(writer).unwrap_or(owner);
                moved |= to != owner;
                whose.entry(to).or_default().push(entry);
            }
        }
        measure["by_owner"] = json!(whose);
    }
    if moved {
        read.to_string()
    } else {
        health.to_owned()
    }
}

/// Each pull request `core_log` merged, as a landing names it, by the
/// first of its merge's commit: a line is the commit, when, and its
/// subject.
fn merged(core_log: &str) -> BTreeMap<&str, String> {
    core_log
        .lines()
        .filter_map(|line| {
            let mut words = line.splitn(3, ' ');
            let (merge, _, subject) = (words.next()?, words.next()?, words.next()?);
            let (number, _) = subject.strip_prefix(A_PULL)?.split_once(" from ")?;
            Some((merge.get(..SHORT)?, format!("{CORE}#{number}")))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::clean;
    use super::super::to_see::tests::{HOUR, MINUTE, TEN, landing, mesh, put};
    use super::*;

    /// Core's main with three pull requests merged, newest last.
    const LOG: &str = "aaaaaaaaaaaa1111 100 Merge pull request #11 from Jitsusama/wide\n\
                       bbbbbbbbbbbb2222 200 Merge pull request #12 from Jitsusama/slow\n\
                       cccccccccccc3333 300 Merge pull request #13 from Jitsusama/third\n";

    /// Code-health's hour with `measure` past its target in core: two
    /// changes laid to the keeper and one to the portal's owner.
    fn health(measure: &str) -> String {
        format!(
            r#"{{"measures":[{{"repo":"core.nix","measure":"{measure}","now":9,"target":4,
            "owner":"KEEPER1","files":[],"by_owner":{{
            "KEEPER1":["aaaaaaaaaaaa Wide: 24 files","bbbbbbbbbbbb Slow: 9 files"],
            "PORTAL1":["cccccccccccc Third: 15 files"]}}}}]}}"#
        )
    }

    #[test]
    fn a_change_behind_a_median_is_asked_of_the_session_that_landed_it() {
        let landed = [
            landing(0, "WRITER1", "core.nix#11", None),
            landing(1, "WRITER1", "core.nix#13", Some("A page")),
        ];
        for measure in OF_CHANGES {
            let written = by_writer(&health(measure), LOG, &landed);
            assert_eq!(
                clean(&written)[0].behind,
                [
                    "bbbbbbbbbbbb Slow: 9 files · KEEPER1",
                    "aaaaaaaaaaaa Wide: 24 files · WRITER1",
                    "cccccccccccc Third: 15 files · WRITER1",
                ],
                "a change of {measure} a landing names the writer of wasn't asked of that \
                 writer, one no landing names left its folders' owner, or an owner left \
                 with none was still named"
            );
        }
    }

    #[test]
    fn only_a_median_of_changes_is_given_to_writers() {
        let landed = [landing(0, "WRITER1", "core.nix#11", None)];
        for measure in ["shared-files", "suppressions"] {
            let health = health(measure);
            assert_eq!(
                by_writer(&health, LOG, &landed),
                health,
                "an entry of {measure}, which names a file, was moved to a change's writer \
                 because it opens as a merge does"
            );
        }
    }

    #[test]
    fn a_change_no_landing_names_an_address_for_stays_its_folders_owners() {
        let health = health("files-per-change");
        let stays = [
            (
                "by no address",
                landing(0, "the gate", "core.nix#11", None),
                LOG,
            ),
            (
                "of another repository",
                landing(0, "WRITER1", "world#11", None),
                LOG,
            ),
            (
                "of a merge the log lacks",
                landing(0, "WRITER1", "core.nix#14", None),
                LOG,
            ),
            (
                "of a commit that merged no pull request",
                landing(0, "WRITER1", "core.nix#11", None),
                "aaaaaaaaaaaa1111 100 Revert \"Merge pull request #11 from Jitsusama/wide\"\n",
            ),
        ];
        for (what, landing, log) in stays {
            assert_eq!(
                by_writer(&health, log, &[landing]),
                health,
                "a landing {what} moved a change from its folders' owner"
            );
        }
    }

    #[test]
    fn an_hour_with_nothing_to_move_is_handed_back_as_it_was() {
        let landed = [landing(0, "WRITER1", "core.nix#11", None)];
        for unread in ["", "not an hour", r#"{"measures":7}"#, "[]", "7"] {
            assert_eq!(
                by_writer(unread, LOG, &landed),
                unread,
                "an hour that doesn't read wasn't handed back as it was"
            );
        }
        let health = health("files-per-change");
        assert_eq!(
            by_writer(&health, LOG, &[]),
            health,
            "an hour no landing moves an entry of was written anew"
        );
    }

    #[test]
    fn a_landing_is_read_two_days_back_and_a_mesh_unread_moves_nothing() {
        let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
        let root = &dir.path().join("pi/agentic-harness.pi");
        // Landed forty hours before the hour, and forty-nine, the second
        // spoken of again within the two days.
        let wide = mesh("WRITER1", "core.nix#11", None, true);
        put(root, "2026-12-06", TEN, "WRITER1", &wide);
        let third = mesh("WRITER2", "core.nix#13", None, false);
        put(root, "2026-12-05", TEN - 9 * HOUR, "WRITER2", &third);
        let recap = "WRITER2 landed core.nix#13 yesterday. For the person: none.";
        put(root, "2026-12-06", TEN + HOUR, "WRITER2", recap);
        let now = (TEN + 40 * HOUR) / 1000;
        let health = health("files-per-change");
        assert_eq!(
            clean(&read(&health, LOG, dir.path(), now))[0].behind,
            [
                "bbbbbbbbbbbb Slow: 9 files · KEEPER1",
                "cccccccccccc Third: 15 files · PORTAL1",
                "aaaaaaaaaaaa Wide: 24 files · WRITER1",
            ],
            "a change landed forty hours before the hour wasn't its writer's, or one \
             landed past two days was, as one read as landed anew by a later word of it"
        );
        assert_eq!(
            read(&health, LOG, &dir.path().join("nowhere"), now),
            health,
            "with the mesh unread a change left its folders' owner"
        );
    }

    #[test]
    fn a_change_merged_for_its_writer_is_the_writers_only_once_who_landed_it_says() {
        let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
        let root = &dir.path().join("pi/agentic-harness.pi");
        let now = (TEN + 2 * HOUR) / 1000;
        let health = health("files-per-change");
        // A gate merges two changes and says whose the second was: it
        // merges for others, by its own word. A writer merges its own.
        for (minutes, by, change) in [
            (0, "GATE01", "core.nix#11"),
            (1, "GATE01", "core.nix#12"),
            (3, "WRITER3", "core.nix#13"),
        ] {
            let merge = mesh(by, change, None, true);
            put(root, "2026-12-06", TEN + minutes * MINUTE, by, &merge);
        }
        let slow = "WRITER2 landed core.nix#12. For the person: none.";
        put(root, "2026-12-06", TEN + 2 * MINUTE, "GATE01", slow);
        let unsaid = [
            "aaaaaaaaaaaa Wide: 24 files · KEEPER1",
            "bbbbbbbbbbbb Slow: 9 files · WRITER2",
            "cccccccccccc Third: 15 files · WRITER3",
        ];
        assert_eq!(
            clean(&read(&health, LOG, dir.path(), now))[0].behind,
            unsaid,
            "a change a gate merged and named no writer of left its folders' owner for \
             the gate, which neither wrote it nor keeps its folders; or one whose writer \
             the gate said, or one its writer merged, wasn't asked of that writer"
        );
        let decoy = "DECOY01 landed core.nix#11. For the person: none.";
        put(root, "2026-12-06", TEN + 4 * MINUTE, "STRANGE1", decoy);
        assert_eq!(
            clean(&read(&health, LOG, dir.path(), now))[0].behind,
            unsaid,
            "a session that didn't land a change said whose it was and was believed"
        );
        let wide = "WRITER1 landed core.nix#11. For the person: none.";
        put(root, "2026-12-06", TEN + 5 * MINUTE, "GATE01", wide);
        assert_eq!(
            clean(&read(&health, LOG, dir.path(), now))[0].behind,
            [
                "aaaaaaaaaaaa Wide: 24 files · WRITER1",
                "bbbbbbbbbbbb Slow: 9 files · WRITER2",
                "cccccccccccc Third: 15 files · WRITER3",
            ],
            "a change its gate said the writer of wasn't asked of that writer"
        );
    }
}
