//! Whose a change behind one of code-health's medians is. Code-health
//! gives each to the owner of the folders that hold most of its files,
//! since nothing a repository keeps says who wrote a change: every
//! commit bears one address. So the hour asked a folder's keeper what
//! made a change wide or slow that another session wrote: of ten asked
//! at 11:10 UTC on 15 December, five answered that it wasn't theirs. The
//! mesh does say: a landing's notes name the session whose change it
//! was (`to_see::writers`). A change core merged, which code-health
//! names by its merge, is here its writer's where the notes say one,
//! and stays its folders' owner's where they don't: one landed further
//! back than [`BACK`], one a session that merges for others merged and
//! named no writer of, and one of any repository but core, whose merges
//! this reads no log of. A session merges for others by its own word:
//! one that never said a change it merged was another's is taken to
//! have written what the mesh says it merged.
//!
//! That is so of how long a change waited to merge, which its writer
//! and its gate can shorten. How wide the middle change is, is no one
//! writer's to move: asked of each writer at 19:10 UTC on 15 December,
//! seventeen sessions answered within two minutes, a whole turn each,
//! of one figure. Its changes are asked of the measure's keeper alone,
//! whole, the widest behind it ([`of_its_keeper`]).

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::to_see;
use crate::hour::owing::{OF_ITS_KEEPER, OF_WRITERS};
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
/// medians given to the session the mesh under `state_home` says wrote
/// it, of those landed in the two days before `now`, as [`by_writer`]
/// says; `core_log` is core main's log as the hour reads it, a line for
/// each commit. An hour that names no such change is `health` as it
/// was, with the mesh unopened. With the mesh unread it is `health` as
/// it was, said in the journal: each change is then asked of its
/// folders' owner, as before. The changes behind the median of files
/// are first made their measure's keeper's ([`of_its_keeper`]), which
/// reads no mesh, so they are no writer's and open none.
#[must_use]
pub fn read(health: &str, core_log: &str, state_home: &Path, now: i64) -> String {
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    read_by(health, core_log, || to_see::writers::read(&mesh, now, BACK))
}

/// [`read`] with the mesh's `writers` asked for by the caller's own
/// reader, which is called only for an hour that names a change behind
/// a median, and then once.
fn read_by(
    health: &str,
    core_log: &str,
    writers: impl FnOnce() -> Result<BTreeMap<String, String>, String>,
) -> String {
    let health = of_its_keeper(health);
    if !names_a_change(&health) {
        return health;
    }
    match writers() {
        Ok(writers) => by_writer(&health, core_log, &writers),
        Err(why) => {
            eprintln!(
                "cadence: the mesh's landing notes weren't read, so each slow change behind \
                 the median of minutes to merge is asked of its folders' owner and not its \
                 writer: {why}"
            );
            health
        }
    }
}

/// `health` with the changes behind the median of files a change
/// touched made their measure's alone. Code-health gives each to the
/// owner of the folders that hold most of it, up to twenty an owner,
/// that owner's widest first; here every owner's become the measure's
/// own `files`, widest first, and its `by_owner` is left empty. Two as
/// wide are said in the order of their own words, which open with the
/// change's commit, and not of their folders' owners' names, the
/// thing this makes no matter. With no entry under an owner the hour
/// says a measure's own files, the first three, with no owner beside
/// them, and asks its one owner of the whole under the measure's own
/// key, an ask that waits for the figure and is due in a week
/// (`owing`). A title's own mark, which would part a line from an
/// owner, is taken out where the hour says each line
/// (`measures::clean`), for this measure and every other. A measure
/// that names no change, and a `health` that doesn't read as an hour,
/// are as they were.
fn of_its_keeper(health: &str) -> String {
    let Ok(mut read) = serde_json::from_str::<Value>(health) else {
        return health.to_owned();
    };
    let mut kept = false;
    let measures = read.get_mut("measures").and_then(Value::as_array_mut);
    for measure in measures.into_iter().flatten() {
        if measure["measure"].as_str() != Some(OF_ITS_KEEPER) {
            continue;
        }
        let entries = |owner: &Value| owner.as_array().cloned().unwrap_or_default();
        let owners = measure["by_owner"].as_object();
        let mut widest: Vec<String> = owners
            .into_iter()
            .flat_map(|owners| owners.values().flat_map(entries))
            .filter_map(|entry| Some(entry.as_str()?.to_owned()))
            .collect();
        if widest.is_empty() {
            continue;
        }
        widest.sort_by(|one, other| {
            width(other)
                .total_cmp(&width(one))
                .then_with(|| one.cmp(other))
        });
        measure["files"] = json!(widest);
        measure["by_owner"] = json!({});
        kept = true;
    }
    if kept {
        read.to_string()
    } else {
        health.to_owned()
    }
}

/// How many files of behaviour `entry`, a change behind the median of
/// files, says it touched: the figure that opens what follows its
/// title. One that says none is placed after those that do.
fn width(entry: &str) -> f64 {
    let said = entry.rsplit_once(": ").map_or("", |(_, said)| said);
    let figure = said.split(' ').next().unwrap_or_default();
    figure.parse().unwrap_or(0.0)
}

/// Whether `measure`, one of code-health's, is the median whose
/// entries are changes each asked of its writer.
fn of_writers(measure: &Value) -> bool {
    measure["measure"].as_str() == Some(OF_WRITERS)
}

/// Whether `health` names a change behind the median its writers are
/// asked of, under any owner: only such an hour has an entry a writer
/// could be asked of.
fn names_a_change(health: &str) -> bool {
    let Ok(read) = serde_json::from_str::<Value>(health) else {
        return false;
    };
    let names = |measure: &Value| {
        let entries = |owner: &Value| owner.as_array().is_some_and(|all| !all.is_empty());
        let owners = measure["by_owner"].as_object();
        of_writers(measure) && owners.is_some_and(|owners| owners.values().any(entries))
    };
    let measures = read.get("measures").and_then(Value::as_array);
    measures.is_some_and(|measures| measures.iter().any(names))
}

/// `health` with each entry of the median its writers are asked of
/// moved, in its `by_owner`, to the session that wrote it: an entry opens with its
/// merge, `core_log` says which pull request that merged, and `writers`
/// says whose that change was, by the change. An entry stays where it is
/// when any of the three is missing. With nothing to move, or a `health`
/// that doesn't read as an hour, it is `health` as it was.
#[must_use]
pub fn by_writer(health: &str, core_log: &str, writers: &BTreeMap<String, String>) -> String {
    let Ok(mut read) = serde_json::from_str::<Value>(health) else {
        return health.to_owned();
    };
    let merged = merged(core_log);
    let writer = |entry: &str| {
        let change = merged.get(entry.split(' ').next()?)?;
        writers.get(change).map(String::as_str)
    };
    let mut moved = false;
    let measures = read.get_mut("measures").and_then(Value::as_array_mut);
    for measure in measures.into_iter().flatten() {
        if !of_writers(measure) {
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
    use super::super::to_see::tests::{HOUR, MINUTE, TEN, mesh, note, put};
    use super::*;
    use crate::hour::owing::by_owner;

    /// Who the notes say wrote each of `changes`.
    fn wrote(changes: &[(&str, &str)]) -> BTreeMap<String, String> {
        let owned = |&(change, by): &(&str, &str)| (change.to_owned(), by.to_owned());
        changes.iter().map(owned).collect()
    }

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
    fn a_slow_change_behind_its_median_is_asked_of_the_session_that_landed_it() {
        let landed = wrote(&[("core.nix#11", "WRITER1"), ("core.nix#13", "WRITER1")]);
        let written = by_writer(&health(OF_WRITERS), LOG, &landed);
        assert_eq!(
            clean(&written)[0].behind,
            [
                "bbbbbbbbbbbb Slow: 9 files · KEEPER1",
                "aaaaaaaaaaaa Wide: 24 files · WRITER1",
                "cccccccccccc Third: 15 files · WRITER1",
            ],
            "a slow change a landing names the writer of wasn't asked of that writer, \
             one no landing names left its folders' owner, or an owner left with none \
             was still named"
        );
    }

    #[test]
    fn only_the_median_of_minutes_to_merge_is_given_to_writers() {
        let landed = wrote(&[("core.nix#11", "WRITER1")]);
        for measure in ["shared-files", "suppressions", OF_ITS_KEEPER] {
            let health = health(measure);
            assert_eq!(
                by_writer(&health, LOG, &landed),
                health,
                "an entry of {measure}, which no writer is asked of, was moved to a \
                 change's writer because it opens as a merge does"
            );
        }
    }

    #[test]
    fn a_change_no_writer_is_said_of_stays_its_folders_owners() {
        let health = health(OF_WRITERS);
        let stays = [
            ("of another repository", "world#11", LOG),
            ("of a merge the log lacks", "core.nix#14", LOG),
            (
                "of a commit that merged no pull request",
                "core.nix#11",
                "aaaaaaaaaaaa1111 100 Revert \"Merge pull request #11 from Jitsusama/wide\"\n",
            ),
        ];
        for (what, change, log) in stays {
            assert_eq!(
                by_writer(&health, log, &wrote(&[(change, "WRITER1")])),
                health,
                "a writer said {what} moved a change from its folders' owner"
            );
        }
    }

    #[test]
    fn a_writer_is_who_a_lander_says_or_who_merged_it_unless_that_one_merges_for_others() {
        let gated = mesh("GATE01", "core.nix#11", None, true);
        let said = mesh("GATE01", "core.nix#12", Some("none"), false);
        let whose = "WRITER2 landed core.nix#12. For the person: none.";
        let own = mesh("WRITER3", "core.nix#13", None, true);
        let ahead = "WRITER4 landed core.nix#14. For the person: A page.";
        let notes = [
            note(0, "GATE01", &gated),
            note(1, "GATE01", &said),
            note(2, "GATE01", whose),
            note(3, "WRITER3", &own),
            note(4, "WRITER4", ahead),
        ];
        assert_eq!(
            to_see::writers::written(notes, i64::MIN).by,
            wrote(&[
                ("core.nix#12", "WRITER2"),
                ("core.nix#13", "WRITER3"),
                ("core.nix#14", "WRITER4"),
            ]),
            "a gate was said to have written a change it named no writer of, or a writer \
             its gate said, one that merged its own, or one that landed by its own words \
             wasn't"
        );
        let unsaid = [notes[0], notes[1], notes[3]];
        assert_eq!(
            to_see::writers::written(unsaid, i64::MIN).by,
            wrote(&[
                ("core.nix#11", "GATE01"),
                ("core.nix#12", "GATE01"),
                ("core.nix#13", "WRITER3"),
            ]),
            "a session that never said a change it merged was another's wasn't taken to \
             have written what the mesh says it merged"
        );
        assert_eq!(
            to_see::writers::written(notes, TEN + 3 * MINUTE).by,
            wrote(&[("core.nix#13", "WRITER3"), ("core.nix#14", "WRITER4")]),
            "a change landed before the span was said a writer of"
        );
    }

    // A gate that says, in its own name, what a merge of its gave him
    // says no writer by it: the line is the remedy for a landing left
    // unsaid, and named the gate the writer of a change it never wrote
    // (round 000522, F1, F7, F14, F20).
    #[test]
    fn a_gate_that_names_itself_of_a_change_it_merged_says_no_writer() {
        let wide = mesh("GATE01", "core.nix#11", None, true);
        let slow = mesh("GATE01", "core.nix#12", None, true);
        let whose = "WRITER2 landed core.nix#12. For the person: none.";
        let its_own = "GATE01 landed core.nix#11. For the person: none.";
        let notes = [
            note(0, "GATE01", &wide),
            note(1, "GATE01", &slow),
            note(2, "GATE01", whose),
            note(3, "GATE01", its_own),
        ];
        assert_eq!(
            to_see::writers::written(notes, i64::MIN).by,
            wrote(&[("core.nix#12", "WRITER2")]),
            "a gate that said what its own merge gave him was taken to have written it"
        );
        // A session that merges only its own is its writer by the same
        // line, as it is with no line at all.
        let own = mesh("WRITER3", "core.nix#13", None, true);
        let said = "WRITER3 landed core.nix#13. For the person: A page.";
        let later = mesh("WRITER3", "core.nix#15", None, false);
        let notes = [
            note(0, "WRITER3", &own),
            note(1, "WRITER3", said),
            note(2, "WRITER3", &later),
        ];
        assert_eq!(
            to_see::writers::written(notes, i64::MIN).by,
            wrote(&[("core.nix#13", "WRITER3"), ("core.nix#15", "WRITER3")]),
            "a session that named itself of its own merge was taken to merge for others"
        );
    }

    // A session merges for others by its own word alone: a note another
    // session sent ahead of the merge named the writer, and made the
    // merger a gate for every change it merged itself in the days read
    // (round 000522, F2, F15).
    #[test]
    fn a_merger_is_a_gate_only_by_its_own_word_of_anothers_change() {
        let ahead = "WRITER1 landed core.nix#11. For the person: A page.";
        let wide = mesh("MERGER1", "core.nix#11", None, true);
        let slow = mesh("MERGER1", "core.nix#12", None, true);
        let notes = [
            note(0, "WRITER1", ahead),
            note(1, "MERGER1", &wide),
            note(2, "MERGER1", &slow),
        ];
        assert_eq!(
            to_see::writers::written(notes, i64::MIN).by,
            wrote(&[("core.nix#11", "WRITER1"), ("core.nix#12", "MERGER1")]),
            "a writer's own word ahead of a merge made its merger one that merges for \
             others, and left what it merged itself with no writer"
        );
    }

    // A note signed as the mesh's, of a change already merged, joins no
    // one to those who landed it: by one, any session could then say in
    // a second note whose the change was, and be believed (round
    // 000522, F16).
    #[test]
    fn a_second_note_signed_as_the_meshs_lets_no_session_name_a_writer() {
        let merged = mesh("WRITER1", "core.nix#11", None, true);
        let signed = mesh("STRANGE1", "core.nix#11", None, false);
        let named = "VICTIM1 landed core.nix#11. For the person: none.";
        let notes = [
            note(0, "WRITER1", &merged),
            note(1, "STRANGE1", &signed),
            note(2, "STRANGE1", named),
        ];
        assert_eq!(
            to_see::writers::written(notes, i64::MIN).by,
            wrote(&[("core.nix#11", "WRITER1")]),
            "a session that signed a second note as the mesh's named a change's writer"
        );
    }

    // A gate is one by any word of it in the notes read, not only by
    // one inside the span asked of: its word of another's change the
    // day before still leaves a bare merge of today's with no writer.
    #[test]
    fn a_gates_word_before_the_span_still_makes_it_a_gate_inside_it() {
        let before = mesh("GATE01", "core.nix#11", None, true);
        let whose = "WRITER1 landed core.nix#11. For the person: none.";
        let bare = mesh("GATE01", "core.nix#12", None, true);
        let notes = [
            note(0, "GATE01", &before),
            note(1, "GATE01", whose),
            note(30, "GATE01", &bare),
        ];
        assert_eq!(
            to_see::writers::written(notes, TEN + 10 * MINUTE).by,
            wrote(&[]),
            "a gate's word before the span didn't keep it a gate inside the span"
        );
    }

    #[test]
    fn only_an_hour_that_names_a_change_behind_a_median_has_the_mesh_opened() {
        assert!(
            names_a_change(&health("edit-to-merge")),
            "an hour with a change behind a median read as naming none"
        );
        let of_files = health("shared-files");
        let none = [
            of_files.as_str(),
            r#"{"measures":[{"measure":"files-per-change","by_owner":{"KEEPER1":[]}}]}"#,
            r#"{"measures":[{"measure":"files-per-change"}]}"#,
            r#"{"measures":7}"#,
            "[]",
            "not an hour",
        ];
        for hour in none {
            assert!(
                !names_a_change(hour),
                "an hour that names no change behind a median read as naming one: {hour}"
            );
        }
        let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
        assert_eq!(
            read(&of_files, LOG, &dir.path().join("nowhere"), TEN / 1000),
            of_files,
            "an hour that names no change behind a median wasn't handed back as it was"
        );
        // The mesh's reader is called for the hour that names a change
        // and for no other: handed back as it was says neither, since a
        // mesh unread hands the hour back so too (round 000522, F4).
        let asked = std::cell::Cell::new(0);
        let landed = || {
            asked.set(asked.get() + 1);
            Ok(wrote(&[("core.nix#11", "WRITER1")]))
        };
        assert_eq!(
            read_by(&of_files, LOG, landed),
            of_files,
            "an hour that names no change behind a median was written anew"
        );
        assert_eq!(
            asked.get(),
            0,
            "the mesh was opened for an hour that names no change behind a median"
        );
        let moved = read_by(&health("edit-to-merge"), LOG, landed);
        assert_eq!(
            (asked.get(), clean(&moved)[0].behind[2].as_str()),
            (1, "aaaaaaaaaaaa Wide: 24 files · WRITER1"),
            "the mesh wasn't opened once for an hour that names a change behind a \
             median, or its writer wasn't asked of the change"
        );
    }

    // The journal names the sessions taken to merge for others and how
    // many changes that leaves with no writer, where a stray word made
    // a writer a gate for the days read and nothing said so (round
    // 000522, F22); it says nothing where there's no gate.
    #[test]
    fn the_journal_names_the_gates_and_counts_the_changes_left_with_no_writer() {
        let wide = mesh("GATE01", "core.nix#11", None, true);
        let slow = mesh("GATE01", "core.nix#12", None, true);
        let third = mesh("GATE01", "core.nix#13", None, true);
        let whose = "WRITER2 landed core.nix#12. For the person: none.";
        let own = mesh("WRITER3", "core.nix#14", None, true);
        let notes = [
            note(0, "GATE01", &wide),
            note(1, "GATE01", &slow),
            note(2, "GATE01", whose),
            note(3, "GATE01", &third),
            note(4, "WRITER3", &own),
        ];
        let written = to_see::writers::written(notes, i64::MIN);
        assert_eq!(
            (written.gates.as_slice(), written.unsaid),
            (["GATE01".to_owned()].as_slice(), 2),
            "a gate wasn't named once, or the changes it merged and said no writer of \
             weren't counted"
        );
        assert_eq!(
            written.journal().as_deref(),
            Some(
                "cadence: taken to merge for others, by their own word of a change they \
                 merged: GATE01; changes they merged that nothing says the writer of, left \
                 to their folders' owners: 2"
            ),
            "the journal didn't name the gate and count what it left with no writer"
        );
        assert_eq!(
            to_see::writers::written([notes[4]], i64::MIN).journal(),
            None,
            "the journal spoke of gates where no session merges for others"
        );
    }

    /// Code-health's hour with files-per-change past its target in core:
    /// four changes, laid to two folders' owners, each owner's widest
    /// first, one with a title that holds what parts a line from its
    /// owner twice running, and what parts a title from its figure.
    const WIDE: &str = r#"{"measures":[{"repo":"core.nix","measure":"files-per-change",
        "now":9,"target":4,"owner":"KEEPER1","files":["dddddddddddd Fourth: 7 of 9 files"],
        "by_owner":{
        "KEEPER1":["aaaaaaaaaaaa Wide: 24 of 30 files","bbbbbbbbbbbb Slow: 9 of 9 files",
            "dddddddddddd Fourth: 7 of 9 files"],
        "PORTAL1":["cccccccccccc Third · · and: more: 15 of 40 files"]}}]}"#;

    // The middle change's width is no one writer's to move: asked of
    // each writer at 19:10 UTC on 15 December, seventeen sessions
    // answered within two minutes, a whole turn each, of one figure.
    // It is its keeper's, whole, the widest changes behind it.
    #[test]
    fn the_changes_behind_files_per_change_are_asked_of_its_keeper_alone() {
        let asked = std::cell::Cell::new(0);
        let landed = || {
            asked.set(asked.get() + 1);
            Ok(wrote(&[
                ("core.nix#11", "WRITER1"),
                ("core.nix#13", "WRITER1"),
            ]))
        };
        let read = read_by(WIDE, LOG, landed);
        let wide = &clean(&read)[0];
        assert_eq!(
            wide.behind,
            [
                "aaaaaaaaaaaa Wide: 24 of 30 files",
                "cccccccccccc Third and: more: 15 of 40 files",
                "bbbbbbbbbbbb Slow: 9 of 9 files",
            ],
            "the three widest changes behind files-per-change weren't said widest first \
             by the figure after each title, whoever's folders hold them, or one kept \
             what parts a line from an owner"
        );
        assert!(
            by_owner(wide).is_empty() && wide.owner == "KEEPER1",
            "a change behind files-per-change was asked of a session other than the \
             measure's keeper: {:?}",
            by_owner(wide)
        );
        assert_eq!(
            asked.get(),
            0,
            "the mesh was opened for an hour whose only changes are their keeper's"
        );
    }

    #[test]
    fn every_wide_change_is_kept_widest_first_and_one_that_says_no_width_last() {
        let hour = r#"{"measures":[{"measure":"files-per-change","by_owner":{
            "FIRST01":["aaaaaaaaaaaa A title alone","bbbbbbbbbbbb Narrow: 5 of 6 files"],
            "SECOND1":["cccccccccccc Wide: 12 of 17 files","dddddddddddd Old: 9 files",
                "0aaaaaaaaaaa Even: 5 of 8 files"]}}]}"#;
        let kept: Value = serde_json::from_str(&of_its_keeper(hour)).expect("no hour was kept");
        assert_eq!(
            (
                &kept["measures"][0]["files"],
                &kept["measures"][0]["by_owner"]
            ),
            (
                &json!([
                    "cccccccccccc Wide: 12 of 17 files",
                    "dddddddddddd Old: 9 files",
                    "0aaaaaaaaaaa Even: 5 of 8 files",
                    "bbbbbbbbbbbb Narrow: 5 of 6 files",
                    "aaaaaaaaaaaa A title alone",
                ]),
                &json!({}),
            ),
            "each owner's wide changes weren't all made the measure's own, widest first \
             by the figure each opens with, two as wide by their own words and not \
             their folders' owners' names, or an owner was left with one"
        );
        let none = [
            health("shared-files"),
            health(OF_WRITERS),
            r#"{"measures":[{"measure":"files-per-change","by_owner":{"KEEPER1":[]}}]}"#.to_owned(),
            r#"{"measures":[{"measure":"files-per-change","files":["a.rs"]}]}"#.to_owned(),
            "not an hour".to_owned(),
        ];
        for hour in none {
            assert_eq!(
                of_its_keeper(&hour),
                hour,
                "an hour that names no wide change wasn't handed back as it was"
            );
        }
    }

    #[test]
    fn a_slow_change_is_still_its_writers_beside_a_wide_ones_keeper() {
        let measure = |hour: &str| {
            let read: Value = serde_json::from_str(hour).expect("the hour didn't read");
            read["measures"][0].clone()
        };
        let slow = measure(&health("edit-to-merge"));
        let both = json!({ "measures": [slow, measure(WIDE)] }).to_string();
        let landed = || Ok(wrote(&[("core.nix#11", "WRITER1")]));
        let read = clean(&read_by(&both, LOG, landed));
        assert_eq!(
            read[0].behind,
            [
                "bbbbbbbbbbbb Slow: 9 files · KEEPER1",
                "cccccccccccc Third: 15 files · PORTAL1",
                "aaaaaaaaaaaa Wide: 24 files · WRITER1",
            ],
            "a slow change a landing names the writer of wasn't asked of that writer \
             in an hour that also names wide ones"
        );
        assert!(
            by_owner(&read[1]).is_empty() && read[1].behind.len() == 3,
            "the wide changes of an hour that also names slow ones weren't their \
             keeper's alone: {:?}",
            read[1].behind
        );
        // With the mesh unread the slow ones stay their folders' owners',
        // and the wide ones are still their keeper's.
        let unread = clean(&read_by(&both, LOG, || Err("no mesh".to_owned())));
        assert!(
            by_owner(&unread[0]).contains_key("PORTAL1") && by_owner(&unread[1]).is_empty(),
            "with the mesh unread a slow change left its folders' owner, or a wide one \
             went back to one: {:?}",
            unread[1].behind
        );
    }

    #[test]
    fn an_hour_with_nothing_to_move_is_handed_back_as_it_was() {
        let landed = wrote(&[("core.nix#11", "WRITER1")]);
        for unread in ["", "not an hour", r#"{"measures":7}"#, "[]", "7"] {
            assert_eq!(
                by_writer(unread, LOG, &landed),
                unread,
                "an hour that doesn't read wasn't handed back as it was"
            );
        }
        let health = health(OF_WRITERS);
        assert_eq!(
            by_writer(&health, LOG, &BTreeMap::new()),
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
        let health = health(OF_WRITERS);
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
        let health = health(OF_WRITERS);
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
