//! What a machine's own node says its agents take of it and what holds
//! its disk, read from that machine's record as the node of this one
//! holds it: `agents_slice`, the agents' slice as the kernel counts it
//! there (`at`, `cpu_usec`, `memory_bytes`), and `disk_uses`, the parts
//! of its disk its machine measured (`at`, `whole`, `parts` of `name` and
//! `bytes`). Each crosses a link with the rest of the record, so
//! nothing here asks another machine anything.
//!
//! The slice's processor time is a count from when the slice began, so
//! how busy it keeps processors is made of two readings and what each
//! says of when it was made, as a cell's is (`uses.rs`). Its memory is
//! said from the first. A machine no link reaches says nothing of now,
//! so what was kept of it goes with its reach.

use std::collections::HashMap;

use serde_json::Value;

use crate::clock;
use crate::node_cost;
use crate::spoken::Spoken;
use crate::survey::{self, Slice};

/// The longest two readings of a slice may be apart, by its node's
/// clock, and still make a rate, in milliseconds: a node measures its
/// machine each minute, and over much longer what the slice takes now
/// would be said as its average since.
const SPAN_MOST_MS: i64 = 300_000;

/// One reading of a machine's agents' slice, as its node said it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sliced {
    /// When the node read it, by its own clock, in milliseconds.
    at: i64,
    /// Processor time used since the slice began, in microseconds.
    cpu_usec: Option<u64>,
    /// Memory held now, in bytes.
    memory: u64,
}

impl Sliced {
    /// The reading a machine's record bears; none where it bears none,
    /// one with no time it was read at or no memory, or one the
    /// record's own measure has left behind by more than the span a
    /// rate is made over: a node that goes on measuring its machine and
    /// reads its slice no more says one of then, never of now.
    fn said(machine: &Value) -> Option<Self> {
        let slice = &machine["agents_slice"];
        let at = slice["at"]
            .as_str()
            .and_then(|_| clock::ms_of(&slice["at"]))?;
        let measured = clock::ms_of(&machine["measured_at"]);
        if measured.is_some_and(|measured| measured.saturating_sub(at) > SPAN_MOST_MS) {
            return None;
        }
        Some(Self {
            at,
            cpu_usec: slice["cpu_usec"].as_u64(),
            memory: slice["memory_bytes"].as_u64()?,
        })
    }

    /// The processors the slice kept busy between `before` and this, as
    /// cores; none where the two make no rate: read at one moment or
    /// too far apart, or a count that fell, which began again.
    fn cores_since(&self, before: &Self) -> Option<f64> {
        let apart = self.at.checked_sub(before.at)?;
        let used = self.cpu_usec?.checked_sub(before.cpu_usec?)?;
        let span = u32::try_from(apart)
            .ok()
            .filter(|_| apart > 0 && apart <= SPAN_MOST_MS)?;
        // Microseconds of processor over milliseconds of clock.
        let used = u32::try_from(used / 1000).ok()?;
        Some(f64::from(used) / f64::from(span))
    }
}

/// Each machine's last reading of its slice and the one before it, by
/// the machine's name.
#[derive(Debug, Default)]
pub struct Slices(HashMap<String, (Sliced, Option<Sliced>)>);

impl Slices {
    /// Takes what the node's `machines` say now: a reading made at
    /// another moment than the last kept follows it, and a machine no
    /// more listed, out of reach or saying none keeps nothing.
    pub fn hear<'a>(&mut self, machines: impl Iterator<Item = &'a Value>) {
        let mut heard = HashMap::new();
        for machine in machines.filter(|machine| survey::reached(machine)) {
            let Some(said) = Sliced::said(machine) else {
                continue;
            };
            let name = survey::name_of(machine).to_owned();
            let kept = match self.0.remove(&name) {
                Some((last, _)) if last.at != said.at => (said, Some(last)),
                Some((_, before)) => (said, before),
                None => (said, None),
            };
            heard.insert(name, kept);
        }
        self.0 = heard;
    }

    /// What each machine's slice takes, by its name: its memory, and
    /// the processors it keeps busy once two readings say them.
    pub fn said(&self) -> impl Iterator<Item = (String, Slice)> + '_ {
        self.0.iter().map(|(name, (last, before))| {
            let cores = before.as_ref().and_then(|before| last.cores_since(before));
            let memory = last.memory;
            (name.clone(), Slice { cores, memory })
        })
    }
}

/// The part of a disk that is whatever its machine measured none of: said
/// last, and never as a floor, since it is what is left of the disk.
const REST: &str = "rest";

/// What holds a machine's disk, as its node last said it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskUses {
    /// Each part by the node's name for it and its bytes, the largest
    /// first and the rest last.
    pub parts: Vec<(String, u64)>,
    /// Whether it was measured whole: a measure cut short counted a
    /// floor of each part.
    pub whole: bool,
}

impl DiskUses {
    /// What a machine's record says holds its disk; none where it says
    /// none, no part, or it in a shape this doesn't know.
    #[must_use]
    pub fn said(machine: &Value) -> Option<Self> {
        let uses = &machine["disk_uses"];
        let whole = uses["whole"].as_bool()?;
        let part =
            |part: &Value| Some((part["name"].as_str()?.to_owned(), part["bytes"].as_u64()?));
        let parts: Option<Vec<(String, u64)>> =
            uses["parts"].as_array()?.iter().map(part).collect();
        let mut parts = parts.filter(|parts| !parts.is_empty())?;
        parts.sort_by(|(one, held), (other, holds)| {
            let last = (one == REST).cmp(&(other == REST));
            last.then(holds.cmp(held)).then(one.cmp(other))
        });
        Some(Self { parts, whole })
    }

    /// Each part in words, "work trees 369 GB", in its order: one of a
    /// measure cut short wears the plus, the rest apart.
    #[must_use]
    pub fn worded(&self, spoken: &Spoken) -> Vec<String> {
        let parts = self.parts.iter();
        parts.map(|part| self.word(spoken, part)).collect()
    }

    /// The part that holds the most of the disk, in words, the rest
    /// among them: the first said is only the largest part measured,
    /// and what is left of a disk can hold more than any of those.
    #[must_use]
    pub fn most(&self, spoken: &Spoken) -> Option<String> {
        let most = self.parts.iter().max_by_key(|(_, bytes)| *bytes)?;
        Some(self.word(spoken, most))
    }

    /// One part in words, a floor where its measure was cut short.
    fn word(&self, spoken: &Spoken, (name, bytes): &(String, u64)) -> String {
        let size = spoken.bytes(*bytes);
        let size = if self.whole || name == REST {
            size
        } else {
            node_cost::floor(&size)
        };
        let part = match name.as_str() {
            "trees" => spoken.word("agents:footprint/partTrees"),
            "logs" => spoken.word("agents:footprint/partLogs"),
            "store" => spoken.word("agents:footprint/partStore"),
            REST => spoken.word("agents:footprint/partRest"),
            other => other.to_owned(),
        };
        spoken.say(
            "agents:footprint/partHeld",
            &[("part", &part), ("size", &size)],
        )
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn machine(at: &str, cpu_usec: u64) -> Value {
        json!({"name": "heron", "state": "ready", "agents_slice": {
            "at": at, "cpu_usec": cpu_usec, "memory_bytes": 14_200_000_000_u64,
        }})
    }

    fn heard(readings: &[Value]) -> Option<Slice> {
        let mut slices = Slices::default();
        for reading in readings {
            slices.hear(std::iter::once(reading));
        }
        slices.said().map(|(_, slice)| slice).next()
    }

    #[test]
    fn a_far_slice_says_its_memory_at_once_and_its_cores_from_two_readings() {
        let first = machine("2026-12-14T12:00:00Z", 1_000_000);
        let memory = 14_200_000_000;
        assert_eq!(
            heard(std::slice::from_ref(&first)),
            Some(Slice {
                cores: None,
                memory
            }),
            "one reading says the memory in hand and no rate"
        );
        assert_eq!(
            heard(&[first.clone(), first.clone()]),
            Some(Slice {
                cores: None,
                memory
            }),
            "the same reading heard twice is one reading"
        );
        let minute = machine("2026-12-14T12:01:00Z", 127_000_000);
        assert_eq!(
            heard(&[first.clone(), minute.clone()]),
            Some(Slice {
                cores: Some(2.1),
                memory
            }),
            "126 seconds of processor in 60 of clock is 2.1 cores"
        );
        assert_eq!(
            heard(&[first.clone(), minute.clone(), minute]),
            Some(Slice {
                cores: Some(2.1),
                memory
            }),
            "and stands while the node says the same reading again"
        );
        let late = machine("2026-12-14T12:10:00Z", 127_000_000);
        assert_eq!(
            heard(&[first.clone(), late]),
            Some(Slice {
                cores: None,
                memory
            }),
            "two too far apart would say an average, so say none"
        );
        let fell = machine("2026-12-14T12:01:00Z", 5);
        assert_eq!(
            heard(&[first.clone(), fell]),
            Some(Slice {
                cores: None,
                memory
            }),
            "a count that fell began again, and is never said as nought"
        );
        let lost = json!({"name": "heron", "state": "unreachable",
            "agents_slice": first["agents_slice"]});
        assert_eq!(
            heard(&[first.clone(), lost]),
            None,
            "one out of reach says nothing of now"
        );
        let bare = json!({"name": "heron", "state": "ready"});
        assert_eq!(heard(&[first, bare]), None, "nor one whose node says none");
    }

    #[test]
    fn a_slice_its_record_has_left_behind_is_never_said_as_now() {
        let mut stale = machine("2026-12-14T11:50:00Z", 1);
        stale["measured_at"] = json!("2026-12-14T11:56:00Z");
        let mut slices = Slices::default();
        slices.hear(std::iter::once(&stale));
        assert_eq!(
            slices.said().count(),
            0,
            "a reading its record's measure left six minutes behind isn't one of now"
        );
        stale["measured_at"] = json!("2026-12-14T11:54:00Z");
        slices.hear(std::iter::once(&stale));
        assert_eq!(slices.said().count(), 1, "one four minutes behind still is");
    }

    #[test]
    fn what_holds_a_disk_is_said_largest_first_the_rest_last_and_a_cut_measure_as_floors() {
        let spoken = crate::spoken::spoken();
        let uses = |whole: bool| {
            json!({"disk_uses": {"at": "2026-12-14T12:00:00Z", "whole": whole, "parts": [
                {"name": "rest", "bytes": 500_000_000_000_u64},
                {"name": "logs", "bytes": 56_000_000_000_u64},
                {"name": "trees", "bytes": 369_000_000_000_u64},
                {"name": "store", "bytes": 134_000_000_000_u64},
                {"name": "caches", "bytes": 1_000_000_000_u64},
            ]}})
        };
        let said = |whole| DiskUses::said(&uses(whole)).map(|uses| uses.worded(&spoken));
        let most = DiskUses::said(&uses(true)).and_then(|uses| uses.most(&spoken));
        assert_eq!(
            most.as_deref(),
            Some("the rest 500 GB"),
            "what holds the most is the rest, where it outweighs each part measured"
        );
        assert_eq!(
            said(true).expect("a measure said"),
            [
                "work trees 369 GB",
                "the store 134 GB",
                "session logs 56.0 GB",
                "caches 1.00 GB",
                "the rest 500 GB",
            ],
            "the largest first, the rest last, and a part unknown here by its node's name"
        );
        assert_eq!(
            said(false).expect("a cut measure said"),
            [
                "work trees 369+ GB",
                "the store 134+ GB",
                "session logs 56.0+ GB",
                "caches 1.00+ GB",
                "the rest 500 GB",
            ],
            "a measure cut short counted floors, and the rest is what is left"
        );
        for unknown in [
            json!({}),
            json!({"disk_uses": null}),
            json!({"disk_uses": {"whole": true, "parts": []}}),
            json!({"disk_uses": {"parts": [{"name": "trees", "bytes": 1}]}}),
            json!({"disk_uses": {"whole": true, "parts": [{"name": "trees"}]}}),
        ] {
            assert_eq!(
                DiskUses::said(&unknown),
                None,
                "{unknown} says none to word"
            );
        }
    }
}
