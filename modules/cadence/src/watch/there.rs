//! Whether the session keeping the cycle fast is there to answer: by its
//! process where this machine can ask after one, and by its own word on
//! the mesh where it can't, as for a seat in a room.

use crate::hour::put::{AHEAD_AT_MOST, mirrored, newest, there_within};
use crate::mesh::{self, Presence};

/// How long after it last wrote its presence or sent a message a watcher
/// on another machine still reads as there: two hours, twice the hour
/// between its cards.
pub const SAID_WITHIN: i64 = 2 * 3600;

/// Whether the watcher going by `address` is there at `now`, and the
/// session to start again if it isn't, by `presences` and the `ids` of
/// the messages it sent, each stamped with when. Its presence is picked
/// as the hour picks an owner's, by the time each says and none stamped
/// far ahead, since which machine the one picked names decides how the
/// watcher is judged: picked by its text, a room's stamped far ahead
/// would outrank the one of a watcher running here.
pub fn read<'a>(
    presences: &[Presence],
    address: &str,
    here: &str,
    ids: impl Iterator<Item = &'a str>,
    now: i64,
    process_exists: impl Fn(u32) -> bool,
) -> (bool, Option<String>) {
    let presence = newest(presences, address, now);
    let said: Vec<i64> = ids
        .filter_map(mesh::stamped_at)
        .map(|ms| ms / 1000)
        .collect();
    (
        watcher(presence, here, &said, now, process_exists),
        presence.map(|p| p.session.clone()),
    )
}

/// Whether the watcher is there at `now`, by its newest `presence` and by
/// when it sent each message, in `said`. One of the machine `here` is
/// there while parked or while its process runs, as `mesh::alive` reads
/// it, whatever it sent. One mirrored from another machine, as a seat in
/// a room is, has no pid here to ask after, so its word decides: its
/// presence says it's there and was written within `SAID_WITHIN`, or,
/// where the mirror went stale, it sent a message within `SAID_WITHIN`,
/// none stamped more than `AHEAD_AT_MOST` ahead counted; one that says it
/// ended is gone whatever it sent. With no presence nothing says which
/// machine it is on, so it is gone, as it was read before.
///
/// Read by its pid alone, a room's watcher was told gone to the
/// orchestrator while it landed changes (5 December 2026). The two hours
/// are the watcher's own, not the half day the hour gives an owner: a
/// watcher there sends a card each hour, and one whose machine died
/// would else read as there, with nobody told, for half a day. One that
/// went within the two hours still reads as there, and each alarm it
/// leaves unanswered is then said as silent, so none goes unheard; one
/// parked in a room and silent past them reads as gone, since nothing
/// here tells it from one whose machine died.
fn watcher(
    presence: Option<&Presence>,
    here: &str,
    said: &[i64],
    now: i64,
    process_exists: impl Fn(u32) -> bool,
) -> bool {
    let lately = said
        .iter()
        .any(|at| now - at <= SAID_WITHIN && at - now <= AHEAD_AT_MOST);
    presence.is_some_and(|p| {
        if mirrored(p, here) {
            p.state != "ended" && (there_within(p, now, SAID_WITHIN) || lately)
        } else {
            mesh::alive(Some(p), process_exists)
        }
    })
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

    /// A watcher of this machine's, one naming it or none among them, is
    /// there by its process or by being parked, never by what it sent;
    /// one in a room by its presence's word or a message, each within
    /// two hours to the second and not from far ahead, never by a pid
    /// here, and not once it says it ended; one with no presence is
    /// gone.
    #[test]
    fn a_watcher_is_there_by_its_process_here_and_by_its_word_elsewhere() {
        let (stale, up, no, late) = (DAY, true, false, [NOW - 60]);
        let local = |state: &str, on: Option<&str>| Some(seat(state, stale, on));
        let room = |state: &str, age: i64| Some(seat(state, age, Some("a-room")));
        let is = |presence: Option<Presence>, said: &[i64], runs: bool| {
            watcher(presence.as_ref(), "here", said, NOW, |_| runs)
        };
        let cases = [
            // This machine's: by its process or parked, never by what
            // it sent, one naming this machine or none among them.
            (is(local("listening", None), &[], up), true),
            (is(local("busy", None), &late, no), false),
            (is(local("parked", None), &[], no), true),
            (is(local("busy", Some("here")), &late, no), false),
            (is(local("busy", Some("")), &late, no), false),
            // A room's, by its presence: fresh, two hours old and past
            // them with a pid here, a little ahead and far ahead.
            (is(room("busy", 60), &[], no), true),
            (is(room("parked", 7200), &[], no), true),
            (is(room("busy", 7201), &[], up), false),
            (is(room("listening", -300), &[], no), true),
            (is(room("listening", -301), &[], no), false),
            // A room's, its mirror stale, by a message: sent lately,
            // after it ended, at each edge, and beside one far ahead.
            (is(room("busy", stale), &late, no), true),
            (is(room("ended", 60), &late, up), false),
            (is(room("busy", stale), &[NOW - 7200], no), true),
            (is(room("busy", stale), &[NOW - 7201], no), false),
            (is(room("busy", stale), &[NOW + 300], no), true),
            (is(room("busy", stale), &[NOW + 301], no), false),
            (is(room("busy", stale), &[NOW + DAY, NOW - 60], no), true),
            // One with no presence, whatever it sent.
            (is(None, &late, up), false),
        ];
        for (row, (got, expected)) in cases.into_iter().enumerate() {
            assert_eq!(got, expected, "row {row} of the cases was misread");
        }
    }

    /// The watcher's presence is the newest not stamped far ahead, so a
    /// room's shadow of it, ended and a day ahead, doesn't hide the one
    /// running here; a message's stamp is read from its id, in seconds,
    /// and an id with none is passed over.
    #[test]
    fn the_watcher_is_read_from_its_newest_believable_presence_and_its_ids() {
        let mut shadow = seat("ended", -DAY, Some("a-room"));
        shadow.session = "s-shadow".to_owned();
        let both = [seat("listening", 60, None), shadow];
        let stale = [seat("busy", DAY, Some("a-room"))];
        let id = |at: i64| format!("{}-WATCH1-7-ff", at * 1000);
        let (sent, old) = ([id(NOW - 60), "junk".to_owned()], [id(NOW - DAY)]);
        let reads = |presences: &[Presence], address: &str, ids: &[String], runs: bool| {
            let ids = ids.iter().map(String::as_str);
            read(presences, address, "here", ids, NOW, |_| runs)
        };
        let named = || Some("s-watcher".to_owned());
        assert_eq!(
            [
                reads(&both, "WATCH1", &[], true),
                reads(&stale, "WATCH1", &sent, false),
                reads(&stale, "WATCH1", &old, false),
                reads(&both, "NOBODY", &sent, true),
            ],
            [
                (true, named()),
                (true, named()),
                (false, named()),
                (false, None)
            ],
            "a shadow stamped ahead hid the watcher here, a message's stamp wasn't read \
             from its id or an old one was, or an address no session goes by was there"
        );
    }
}
