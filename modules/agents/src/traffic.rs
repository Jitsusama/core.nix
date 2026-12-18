//! Traffic: what a machine's network carries in a day, from the two
//! counts its node says of it since it booted (`booted`: `at`,
//! `received` and `sent`), over the time from its boot to when it was
//! measured. The kernel counts from the boot, so a day's is the mean of
//! every day since and never the last day's alone; and each count is
//! its interface's own, of the ways out the machine has now, so one
//! made again since the boot, or a way out it took up since, counts
//! from nought and the figure falls short by what went before.
//!
//! A machine says none where its node says no counts (a Mac, one with
//! no default route, a node from before the word), where the node no
//! longer reaches it, and while it has been up under a day, since less
//! would be said as a day it hasn't had: a boot's own burst, times
//! over. The whole's is the sum of the
//! machines that say one, as its queue is of the queues there are: a
//! Mac says none for good, and would leave the sum unsaid for good.

use serde_json::Value;

use crate::clock;
use crate::spoken::Spoken;
use crate::survey;

/// How long a machine must have been up before what its network has
/// carried is said as a day's.
const UP_LEAST_MS: i64 = 24 * 60 * 60 * 1000;

/// A day, which the rate is said by.
const DAY_MS: u128 = 24 * 60 * 60 * 1000;

/// The bytes a day `machine`'s network has carried, received and sent
/// together, since it booted; none where that can't be said (above).
#[must_use]
pub fn a_day(machine: &Value) -> Option<u64> {
    if !survey::reached(machine) {
        return None;
    }
    let booted = &machine["booted"];
    let count = |of: &str| booted[of].as_u64();
    let carried = count("received")?.checked_add(count("sent")?)?;
    // Text alone, as the node writes it: a bare count would be read as
    // milliseconds, whatever it counted.
    let at = Value::from(booted["at"].as_str()?);
    let up = survey::measured(machine)?.checked_sub(clock::ms_of(&at)?)?;
    let span = u128::try_from(up).ok().filter(|_| up >= UP_LEAST_MS)?;
    u64::try_from(u128::from(carried) * DAY_MS / span).ok()
}

/// Why Traffic says no figure of `machine` (`a_day` is none), as the
/// word of `agents:footprint` that says it: its node doesn't reach it,
/// says no count of what it carried, says it up under the day a rate
/// is said by, says no boot that can be read, or its record's own
/// time doesn't say how long it has been up.
#[must_use]
pub fn why(machine: &Value) -> &'static str {
    let booted = &machine["booted"];
    let counted = ["received", "sent"].iter().all(|of| booted[*of].is_u64());
    let at = booted["at"].as_str().map(Value::from);
    let at = at.and_then(|at| clock::ms_of(&at));
    let up = at.and_then(|at| survey::measured(machine)?.checked_sub(at));
    match (at, up) {
        _ if !survey::reached(machine) => "unreached",
        _ if !counted => "trafficUncounted",
        (None, _) => "bootUnread",
        (_, Some(up)) if (0..UP_LEAST_MS).contains(&up) => "trafficYoung",
        // Counts past what a sum holds are no count to say.
        (_, Some(up)) if up >= UP_LEAST_MS => "trafficUncounted",
        // A record with no time of its own, or one from before the
        // boot it says: the boot is read, and how long ago isn't.
        _ => "measureUnsaid",
    }
}

/// Why Up Since says no time of `machine` (`booted` is none), as the
/// word of `agents:footprint` that says it: its node doesn't reach it,
/// says no boot that can be read, or says one after its record's own
/// time.
#[must_use]
pub fn unbooted(machine: &Value) -> &'static str {
    let at = machine["booted"]["at"].as_str().map(Value::from);
    match at.and_then(|at| clock::ms_of(&at)) {
        _ if !survey::reached(machine) => "unreached",
        None => "bootUnread",
        Some(_) => "measureUnsaid",
    }
}

/// When `machine` booted, in milliseconds since 1970, as its node
/// says it; none of one the node no longer reaches, which may have
/// booted since, of one whose node says no boot, and of a boot after
/// the record's own measure, which Traffic refuses too.
#[must_use]
pub fn booted(machine: &Value) -> Option<i64> {
    let at = machine["booted"]["at"].as_str().map(Value::from)?;
    let before = |at: &i64| survey::measured(machine).is_none_or(|measured| *at <= measured);
    clock::ms_of(&at)
        .filter(|_| survey::reached(machine))
        .filter(before)
}

/// The bytes a day `machines` carry together, summed over those that
/// say any; none where none does.
#[must_use]
pub fn among<'a>(machines: impl IntoIterator<Item = &'a Value>) -> Option<u64> {
    let each = machines.into_iter().filter_map(a_day);
    each.reduce(u64::saturating_add)
}

/// What Traffic says of so many bytes a day ("42.0 GB a day"), and the
/// mark of a figure unread where there are none to say.
#[must_use]
pub fn said(spoken: &Spoken, a_day: Option<u64>) -> String {
    a_day.map_or_else(
        || spoken.unread(),
        |bytes| spoken.say("agents:footprint/aDay", &[("size", &spoken.bytes(bytes))]),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{a_day, among, booted, said, why};
    use crate::spoken::spoken;

    /// What a case changes of a machine that says all of it.
    type Change = fn(&mut Value);

    /// A machine measured at noon on 14 December that booted so many
    /// hours before and has carried so much since.
    fn up(hours: u32, received: u64, sent: u64) -> Value {
        // The hours of December to that noon, less those it has been up.
        let at = 14 * 24 + 12 - hours;
        let at = format!("2026-12-{:02}T{:02}:00:00Z", at / 24, at % 24);
        json!({
            "name": "heron", "state": "ready", "measured_at": "2026-12-14T12:00:00Z",
            "booted": {"at": at, "received": received, "sent": sent},
        })
    }

    #[test]
    fn a_day_is_what_came_and_went_since_the_boot_over_the_days_since() {
        const GB: u64 = 1_000_000_000;
        assert_eq!(
            a_day(&up(48, 60 * GB, 24 * GB)),
            Some(42 * GB),
            "84 GB in two days is 42 GB a day"
        );
        assert_eq!(
            a_day(&up(36, GB, 2 * GB)),
            Some(2 * GB),
            "and 3 GB in a day and a half is 2 GB a day"
        );
        let written = json!({
            "state": "ready", "measured_at": "2026-12-14T12:00:00Z",
            "booted": {"at": "2026-12-13T12:00:00Z", "received": GB, "sent": GB},
        });
        assert_eq!(
            a_day(&written),
            Some(2 * GB),
            "the boot read as the node writes it, a moment in words"
        );
    }

    #[test]
    fn a_boot_is_said_of_a_machine_reached_that_says_it_in_words() {
        let machine = up(48, 0, 0);
        assert_eq!(
            booted(&machine),
            Some(1_797_076_800_000),
            "noon on 12 December, two days before it was measured"
        );
        let mut lost = machine.clone();
        lost["state"] = json!("unreachable");
        let mut counted = machine.clone();
        counted["booted"]["at"] = json!(1_797_076_800_000_i64);
        let mut ahead = machine.clone();
        ahead["booted"]["at"] = json!("2026-12-14T12:00:01Z");
        let mut silent = machine;
        silent["booted"] = Value::Null;
        assert_eq!(
            [&lost, &counted, &ahead, &silent].map(booted),
            [None, None, None, None],
            "none of one the node no longer reaches, which may have booted since, of \
             a bare count, which would be read as milliseconds whatever it counted, \
             of a boot a second after the record's own measure, or of one that says \
             no boot"
        );
    }

    #[test]
    fn a_machine_says_none_where_no_days_traffic_can_be_said_of_it() {
        let whole = up(48, 1_000, 1_000);
        let but = |change: Change| {
            let mut machine = whole.clone();
            change(&mut machine);
            a_day(&machine)
        };
        assert_eq!(a_day(&whole), Some(1_000), "one that says all of it");
        let cases: [(&str, Change); 9] = [
            ("no counts, as a Mac", |machine| {
                machine["booted"] = Value::Null;
            }),
            ("no count of what came", |machine| {
                machine["booted"]["received"] = Value::Null;
            }),
            ("no count of what went", |machine| {
                machine["booted"]["sent"] = Value::Null;
            }),
            ("no moment it booted", |machine| {
                machine["booted"]["at"] = json!("lately");
            }),
            ("no moment it was measured", |machine| {
                machine["measured_at"] = Value::Null;
            }),
            ("out of reach, its counts from before", |machine| {
                machine["state"] = json!("unreachable");
            }),
            ("stopped", |machine| {
                machine["state"] = json!("stopped");
            }),
            (
                "a boot said as a bare count, of who knows what",
                |machine| {
                    machine["booted"]["at"] = json!(1_797_076_800_000_i64);
                },
            ),
            ("a boot after its measure", |machine| {
                machine["booted"]["at"] = json!("2026-12-15T12:00:00Z");
            }),
        ];
        for (what, change) in cases {
            assert_eq!(but(change), None, "{what}");
        }
        assert_eq!(
            (a_day(&up(24, 1_000, 0)), a_day(&up(23, 1_000, 0))),
            (Some(1_000), None),
            "a day up is the least a day is said from, and under it none is"
        );
        let most = up(24, u64::MAX, 1);
        assert_eq!(a_day(&most), None, "counts past what a sum holds say none");
    }

    #[test]
    fn a_machine_with_no_days_traffic_says_which_word_it_waits_on() {
        let cases: [(&str, Change); 7] = [
            ("unreached", |machine| {
                machine["state"] = json!("unreachable");
            }),
            ("trafficUncounted", |machine| {
                machine["booted"]["sent"] = Value::Null;
            }),
            ("trafficUncounted", |machine| {
                machine["booted"]["received"] = json!(u64::MAX);
            }),
            ("trafficYoung", |machine| {
                machine["booted"]["at"] = json!("2026-12-13T13:00:00Z");
            }),
            ("bootUnread", |machine| {
                machine["booted"]["at"] = json!("lately");
            }),
            ("measureUnsaid", |machine| {
                machine["booted"]["at"] = json!("2026-12-15T12:00:00Z");
            }),
            ("measureUnsaid", |machine| {
                machine["measured_at"] = Value::Null;
            }),
        ];
        for (word, change) in cases {
            let mut machine = up(48, 1_000, 1_000);
            change(&mut machine);
            assert_eq!(a_day(&machine), None, "{word}: no day's traffic is said");
            assert_eq!(why(&machine), word, "and its cause is that word");
        }
    }

    #[test]
    fn the_whole_sums_the_machines_that_say_one_and_says_none_with_none() {
        let mac = json!({"name": "tern", "state": "ready", "measured_at": "2026-12-14T12:00:00Z"});
        let (one, other) = (up(24, 1_000, 500), up(24, 0, 250));
        assert_eq!(
            among([&one, &mac, &other]),
            Some(1_750),
            "a machine that says none leaves the sum of those that do"
        );
        assert_eq!(among([&mac]), None, "and none is said where none says any");
        assert_eq!(among(std::iter::empty()), None, "nor of no machine");
    }

    #[test]
    fn traffic_says_a_days_bytes_or_the_mark_of_a_figure_unread() {
        let spoken = spoken();
        assert_eq!(
            (said(&spoken, Some(42_000_000_000)), said(&spoken, None)),
            ("42.0 GB a day".to_owned(), "\u{2026}".to_owned()),
            "a size a day, and the mark where there is none to say"
        );
    }
}
