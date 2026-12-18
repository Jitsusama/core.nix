//! What a machine does with a shared file when it hears the other end's
//! version of it.
//!
//! The newer version wins whole, a deletion as much as a write. Two
//! written apart are settled here: a journey or a harness log is merged,
//! since both ends add to it all the time, and so is a README differing
//! only in the sessions and trees each machine writes; a deletion gives way to a
//! write, so nothing either end wrote is lost; anything else keeps this
//! end's and puts the other's beside it, for whoever works on the quest
//! to settle, and is said to be.
//!
//! A machine alone counts its own changes of a file. So one that hears
//! another name its own count of a file above the one it holds has lost
//! count of it: its ledger went back, or began anew over files still on
//! its disk. The other's copy reads as the newer and is taken whole,
//! over whatever this machine wrote since; but a file of entries that
//! are only ever added is joined instead, every entry of both kept, a
//! harness log's as the harness keeps them ([`said_above`],
//! [`entries_joined`]). A README is not such a file:
//! a join of two could bring back a status or an item the later text
//! took out, so it is taken as any other file is, which is known wrong
//! where this machine's is the later.

use serde::{Deserialize, Serialize};

use super::tree::{Place, Shared};
use super::version::{Standing, Version};
use super::{journey, log};

/// One end's state of a shared file; by default, a file it never held.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    /// What it holds, by its content's hash, or `None` once deleted.
    pub hash: Option<String>,
    /// Which machines' changes it has seen.
    pub version: Version,
}

/// What to do with this end's file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settled {
    /// Nothing: this end has it, or has something newer the other end
    /// will take.
    Keep,
    /// Take the other end's whole: its content, or its deletion.
    Take,
    /// Merge the two by the file's shape, as [`Merge`] says.
    Merge(Merge),
    /// Keep this end's and put the other's beside it, named for its
    /// machine, and say so.
    Beside,
}

/// How a file written apart on two ends is merged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Merge {
    /// A quest's journey, by entry.
    Journey,
    /// A quest's harness log, by line.
    Log,
    /// A quest's README, by session and tree where nothing else differs;
    /// otherwise kept beside, as any other file.
    Readme,
}

/// What to do with this end's file, `ours`, on hearing `theirs`.
#[must_use]
pub fn settle(shared: &Shared, ours: &State, theirs: &State) -> Settled {
    if ours.hash == theirs.hash {
        return Settled::Keep;
    }
    match ours.version.against(&theirs.version) {
        Standing::Newer => Settled::Keep,
        Standing::Same | Standing::Older => Settled::Take,
        Standing::Apart => match (&ours.hash, &theirs.hash) {
            (None, Some(_)) => Settled::Take,
            (Some(_), None) => Settled::Keep,
            _ => merge_for(shared).map_or(Settled::Beside, Settled::Merge),
        },
    }
}

/// The name the other end's file is put under beside this end's: its own
/// with the machine it came from, which never crosses back.
#[must_use]
pub fn theirs_beside(path: &str, machine: &str) -> String {
    format!("{path}.from-{machine}")
}

/// Whether the other end's `theirs` names the count of `here`, this
/// machine, above the one this machine's `ours` holds of it, both
/// holding `shared` and under two hashes, where `shared` is a file of
/// entries that are only ever added: a quest's journey, its harness log
/// or the journal a machine's sessions keep of a day.
#[must_use]
pub fn said_above(shared: &Shared, here: &str, ours: &State, theirs: &State) -> bool {
    let entries = shared.place == Place::Record
        && (matches!(shared.path.as_str(), "JOURNEY.md" | "harness.log")
            || journey::day_kept_by(&shared.path).is_some());
    let both = ours.hash.is_some() && theirs.hash.is_some() && ours.hash != theirs.hash;
    entries && both && theirs.version.count_of(here) > ours.version.count_of(here)
}

/// The file of entries `shared` ([`said_above`]) that the entries of
/// `ours` and `theirs` make, each kept and none taken out. None where
/// the two can't be joined with nothing lost ([`journey::added`],
/// [`journey::day_joined`]); a harness log is joined whatever it holds,
/// each line being an entry, and keeps the newest of them as the
/// harness does ([`log::merged`]).
#[must_use]
pub fn entries_joined(shared: &Shared, ours: &str, theirs: &str) -> Option<String> {
    match shared.path.as_str() {
        "harness.log" => Some(log::merged(ours, theirs)),
        "JOURNEY.md" => journey::added(None, ours, theirs),
        _ => journey::day_joined(ours, theirs),
    }
}

/// Whether `shared` is a quest's journey, the one file of its record.
#[must_use]
pub fn is_journey(shared: &Shared) -> bool {
    shared.place == Place::Record && shared.path == "JOURNEY.md"
}

fn merge_for(shared: &Shared) -> Option<Merge> {
    match (shared.place, shared.path.as_str()) {
        (Place::Record, "JOURNEY.md") => Some(Merge::Journey),
        (Place::Record, "harness.log") => Some(Merge::Log),
        (Place::Record, "README.md") => Some(Merge::Readme),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(path: &str) -> Shared {
        Shared {
            place: Place::Record,
            path: path.to_owned(),
        }
    }

    fn state(hash: Option<&str>, version: &Version) -> State {
        State {
            hash: hash.map(str::to_owned),
            version: version.clone(),
        }
    }

    /// Two versions of one file: changed once on skiff, then here
    /// ahead of there, and there ahead of here.
    fn versions() -> (Version, Version, Version) {
        let shared = Version::default().changed_on("skiff");
        let here = shared.changed_on("skiff");
        let there = shared.changed_on("kestrel");
        (shared, here, there)
    }

    #[test]
    fn only_a_file_of_entries_is_joined_under_a_count_said_above() {
        let ours = state(Some("a"), &Version::default().changed_on("skiff"));
        let above = ours.version.changed_on("skiff").changed_on("kestrel");
        let theirs = state(Some("b"), &above);
        let day = "attachments/journey/2026-12-18-from-tern.md";
        for path in ["JOURNEY.md", "harness.log", day] {
            assert!(
                said_above(&record(path), "skiff", &ours, &theirs),
                "{path} is entries, and skiff's count of it is said above its own"
            );
            assert!(
                !said_above(&record(path), "kestrel", &theirs, &ours),
                "{path}: kestrel's own count is said no higher than it holds"
            );
            let scratch = Shared {
                place: Place::Scratch,
                path: path.to_owned(),
            };
            assert!(
                !said_above(&scratch, "skiff", &ours, &theirs),
                "{path} in a scratch folder is no such file"
            );
        }
        for path in ["README.md", "attachments/notes.md"] {
            assert!(
                !said_above(&record(path), "skiff", &ours, &theirs),
                "{path} is no file of entries"
            );
        }
        let journey = record("JOURNEY.md");
        let (gone, alike) = (state(None, &above), state(Some("a"), &above));
        assert!(
            !said_above(&journey, "skiff", &ours, &gone),
            "a deletion is taken as it was"
        );
        assert!(
            !said_above(&journey, "skiff", &state(None, &ours.version), &theirs),
            "and so is a copy of a file deleted here"
        );
        assert!(
            !said_above(&journey, "skiff", &ours, &alike),
            "one text under two counts is one file"
        );
    }

    // A day's journal is kept in parts, each a file of entries as
    // the day's first is: one read as any other attachment is taken
    // whole under a count said above, and loses the entry written
    // since.
    #[test]
    fn a_later_part_of_a_day_is_a_file_of_entries_as_its_day_is() {
        let ours = state(Some("a"), &Version::default().changed_on("skiff"));
        let above = ours.version.changed_on("skiff").changed_on("kestrel");
        let theirs = state(Some("b"), &above);
        let part = record("attachments/journey/2026-12-18.2-from-tern.md");
        assert!(
            said_above(&part, "skiff", &ours, &theirs),
            "a part is entries, and skiff's count of it is said above its own"
        );
        for nearly in [
            "attachments/journey/2026-12-18.1-from-tern.md",
            "attachments/journey/2026-12-18.02-from-tern.md",
            "attachments/journey/2026-12-18.2x-from-tern.md",
        ] {
            assert!(
                !said_above(&record(nearly), "skiff", &ours, &theirs),
                "{nearly} is no part of a day, and no file of entries"
            );
        }
        let (one, two) = (
            "- **2026-12-18 05:10 -05:00**: one\n",
            "- **2026-12-18 06:25 -05:00**: two\n",
        );
        assert_eq!(
            entries_joined(&part, &format!("{two}{one}"), one),
            Some(format!("{two}{one}")),
            "joined by entry as a day is, an entry both hold said once"
        );
    }

    #[test]
    fn entries_are_joined_by_the_shape_of_their_file() {
        let log = ("2026-12-18T10:00:01Z one\n", "2026-12-18T10:00:02Z two\n");
        assert_eq!(
            entries_joined(&record("harness.log"), log.1, log.0),
            Some(format!("{}{}", log.0, log.1)),
            "a harness log by line, in the order of their times"
        );
        let journey = (
            "# J\n\n- **2026-12-17**: one\n",
            "# J\n\n- **2026-12-18**: two\n",
        );
        assert_eq!(
            entries_joined(&record("JOURNEY.md"), journey.0, journey.1).as_deref(),
            Some("# J\n\n- **2026-12-18**: two\n- **2026-12-17**: one\n"),
            "a journey by entry, newest first"
        );
        let day = record("attachments/journey/2026-12-18-from-skiff.md");
        let (one, two) = (
            "- **2026-12-18 05:10 -05:00**: one\n",
            "- **2026-12-18 06:25 -05:00**: two\n",
        );
        assert_eq!(
            entries_joined(&day, one, two),
            Some(format!("{two}{one}")),
            "a day's journal by entry, newest first by its time"
        );
        assert_eq!(
            entries_joined(&day, "one\n", "two\n"),
            None,
            "and none where text that is no entry would be lost"
        );
    }

    #[test]
    fn a_readme_written_apart_is_merged_by_its_entries() {
        let (_, here, there) = versions();
        assert_eq!(
            settle(
                &record("README.md"),
                &state(Some("a"), &here),
                &state(Some("b"), &there)
            ),
            Settled::Merge(Merge::Readme),
            "a README written apart is merged where only its entries differ"
        );
    }

    #[test]
    fn the_newer_version_wins_whole() {
        let (shared, here, _) = versions();
        let readme = record("README.md");
        assert_eq!(
            settle(
                &readme,
                &state(Some("a"), &shared),
                &state(Some("b"), &here)
            ),
            Settled::Take,
            "a newer version from the other end is taken"
        );
        assert_eq!(
            settle(
                &readme,
                &state(Some("b"), &here),
                &state(Some("a"), &shared)
            ),
            Settled::Keep,
            "an older version from the other end leaves ours"
        );
        assert_eq!(
            settle(&readme, &state(Some("a"), &shared), &state(None, &here)),
            Settled::Take,
            "a newer deletion is taken too"
        );
        assert_eq!(
            settle(
                &readme,
                &state(Some("a"), &here),
                &state(Some("a"), &shared)
            ),
            Settled::Keep,
            "the same content needs nothing whatever the versions"
        );
    }

    #[test]
    fn a_journey_or_log_written_apart_is_merged() {
        let (_, here, there) = versions();
        assert_eq!(
            settle(
                &record("JOURNEY.md"),
                &state(Some("a"), &here),
                &state(Some("b"), &there)
            ),
            Settled::Merge(Merge::Journey),
            "a journey written on both ends is merged by entry"
        );
        assert_eq!(
            settle(
                &record("harness.log"),
                &state(Some("a"), &here),
                &state(Some("b"), &there)
            ),
            Settled::Merge(Merge::Log),
            "a harness log written on both ends is merged by line"
        );
    }

    #[test]
    fn anything_else_written_apart_keeps_both() {
        let (_, here, there) = versions();
        let plan = record("plans/PLAN-20261026-IZH11J.md");
        assert_eq!(
            settle(&plan, &state(Some("a"), &here), &state(Some("b"), &there)),
            Settled::Beside,
            "a document written on both ends keeps ours with theirs beside it"
        );
        assert_eq!(
            settle(&plan, &state(None, &here), &state(Some("b"), &there)),
            Settled::Take,
            "a write on the other end outlasts a deletion here"
        );
        assert_eq!(
            settle(&plan, &state(Some("a"), &here), &state(None, &there)),
            Settled::Keep,
            "a write here outlasts a deletion there"
        );
        assert_eq!(
            theirs_beside("plans/PLAN-20261026-IZH11J.md", "kestrel"),
            "plans/PLAN-20261026-IZH11J.md.from-kestrel",
            "theirs is named for its machine"
        );
    }
}
