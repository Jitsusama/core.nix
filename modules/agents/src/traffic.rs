//! Traffic: what a machine's network carries in a day, from the two
//! counts its node says of it since it booted (`booted`: `at`,
//! `received` and `sent`), over the time from its boot to when it was
//! measured. The kernel counts from the boot, so a day's is the mean of
//! every day since and never the last day's alone.
//!
//! A machine says none where its node says no counts (a Mac, one with
//! no default route, a node from before the word), where the node no
//! longer reaches it, and while it has been up under an hour, when a
//! burst would be said as a day of it. The whole's is the sum of the
//! machines that say one, as its queue is of the queues there are: a
//! Mac says none for good, and would leave the sum unsaid for good.

use serde_json::Value;

use crate::clock;
use crate::spoken::Spoken;
use crate::survey;

/// How long a machine must have been up before what its network has
/// carried is said as a day's.
const UP_LEAST_MS: i64 = 60 * 60 * 1000;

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
    let up = survey::measured(machine)?.checked_sub(clock::ms_of(&booted["at"])?)?;
    let span = u128::try_from(up).ok().filter(|_| up >= UP_LEAST_MS)?;
    u64::try_from(u128::from(carried) * DAY_MS / span).ok()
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

    use super::{a_day, among, said};
    use crate::spoken::spoken;

    /// What a case changes of a machine that says all of it.
    type Change = fn(&mut Value);

    /// A machine measured at noon on 14 December that booted so many
    /// hours before and has carried so much since.
    fn up(hours: u32, received: u64, sent: u64) -> Value {
        let at = 1_797_249_600_000_i64 - i64::from(hours) * 3_600_000;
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
            a_day(&up(6, GB, 2 * GB)),
            Some(12 * GB),
            "and 3 GB in six hours is said as the day it would make"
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
            ("up half an hour, a burst and no day's reading", |machine| {
                machine["booted"]["at"] = json!("2026-12-14T11:30:00Z");
            }),
            ("a boot after its measure", |machine| {
                machine["booted"]["at"] = json!("2026-12-15T12:00:00Z");
            }),
        ];
        for (what, change) in cases {
            assert_eq!(but(change), None, "{what}");
        }
        assert_eq!(
            (a_day(&up(1, 1_000, 0)), a_day(&up(0, 1_000, 0))),
            (Some(24_000), None),
            "an hour up is the least a day is said from, and under it none is"
        );
        let most = up(1, u64::MAX, 1);
        assert_eq!(a_day(&most), None, "counts past what a sum holds say none");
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
