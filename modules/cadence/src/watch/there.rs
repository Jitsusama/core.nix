//! Whether the session keeping the cycle fast is there to answer: by its
//! process where this machine can ask after one, and by its own word on
//! the mesh where it can't, as for a seat in a room.

use crate::hour::put::{mirrored, there};
use crate::mesh::{self, Presence};

/// How long after its last message a watcher with no process here, and
/// no presence that says it's there, still reads as there: two hours,
/// twice the hour between its cards.
pub const SAID_WITHIN: i64 = 2 * 3600;

/// How far ahead of now a message's stamp may read and still count: five
/// minutes of clock drift, as a mirrored presence's time is read.
const AHEAD_AT_MOST: i64 = 5 * 60;

/// Whether the watcher is there at `now`, by its newest `presence` and by
/// when it last sent a message, at `said`. One of the machine `here` is
/// there while parked or while its process runs, as `mesh::alive` reads
/// it, whatever it sent. One mirrored from another machine, as a seat in
/// a room is, has no pid here to ask after, so its word decides: its
/// presence says it's there, as the hour reads one, or, where the mirror
/// went stale, it sent a message within `SAID_WITHIN`; one that says it
/// ended is gone whatever it sent. With no presence at all, what it sent
/// decides alone. Read by its pid alone, a room's watcher was told gone
/// to the orchestrator while it landed changes (5 December 2026). A
/// watcher that went within the two hours still reads as there, and each
/// alarm it leaves unanswered is then said as silent, so none goes
/// unheard.
pub fn watcher(
    presence: Option<&Presence>,
    here: &str,
    said: Option<i64>,
    now: i64,
    process_exists: impl Fn(u32) -> bool,
) -> bool {
    let lately = said.is_some_and(|at| now - at <= SAID_WITHIN && at - now <= AHEAD_AT_MOST);
    match presence {
        Some(p) if mirrored(p, here) => p.state != "ended" && (there(p, now) || lately),
        Some(p) => mesh::alive(Some(p), process_exists),
        None => lately,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DAY;

    const NOW: i64 = 20 * DAY;

    /// A presence in `state`, written `age` seconds before `NOW`, of the
    /// machine `on` if any; each names a pid, as one mirrored from
    /// another machine may, though it's that machine's.
    fn seat(state: &str, age: i64, on: Option<&str>) -> Presence {
        let at = jiff::Timestamp::from_second(NOW - age).expect("a time in range");
        serde_json::from_value(serde_json::json!({
            "session": "s-watcher", "addresses": ["WATCH1"], "state": state,
            "at": at.to_string(), "owner": {"pid": 7}, "machine": on,
        }))
        .expect("a presence is read from its record")
    }

    /// A watcher of this machine's is there by its process or by being
    /// parked, never by what it sent; one in a room by its presence's
    /// word, or by a message sent lately once the mirror went stale, and
    /// not once it says it ended; one with no presence by a message
    /// alone, to the second and not from far ahead.
    #[test]
    fn a_watcher_is_there_by_its_process_here_and_by_its_word_elsewhere() {
        let (runs, dead) = (|_: u32| true, |_: u32| false);
        let lately = Some(NOW - 60);
        let (stale, room) = (DAY, Some("a-room"));
        let read = [
            watcher(Some(&seat("listening", 0, None)), "here", None, NOW, runs),
            watcher(Some(&seat("listening", 0, None)), "here", lately, NOW, dead),
            watcher(Some(&seat("parked", stale, None)), "here", None, NOW, dead),
            watcher(Some(&seat("busy", 60, room)), "here", None, NOW, dead),
            watcher(Some(&seat("busy", stale, room)), "here", None, NOW, runs),
            watcher(Some(&seat("busy", stale, room)), "here", lately, NOW, dead),
            watcher(Some(&seat("ended", 60, room)), "here", lately, NOW, runs),
            watcher(None, "here", Some(NOW - SAID_WITHIN), NOW, runs),
            watcher(None, "here", Some(NOW - SAID_WITHIN - 1), NOW, runs),
            watcher(None, "here", Some(NOW + AHEAD_AT_MOST), NOW, runs),
            watcher(None, "here", Some(NOW + AHEAD_AT_MOST + 1), NOW, runs),
            watcher(None, "here", None, NOW, runs),
        ];
        assert_eq!(
            read,
            [
                true, false, true, true, false, true, false, true, false, true, false, false
            ],
            "a watcher here was read by what it sent or not by its process, one in a room \
             by a pid or not by its word, one ended as there, or a message's edge misread"
        );
    }
}
