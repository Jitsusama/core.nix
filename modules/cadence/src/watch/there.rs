//! Whether the session keeping the cycle fast is there to answer: as the
//! hour judges a session reached where it runs on this machine, and by
//! its own word on the mesh where it doesn't, as for a seat in a room.

use std::fs;
use std::path::Path;

use crate::hour::put::{AHEAD_AT_MOST, mirrored, newest, said_at, says_there};
use crate::hour::{measures, reached_here};
use crate::mesh::{self, Mesh, Message, Presence, Rosters};

/// How long after it last wrote its presence or sent a message a watcher
/// on another machine still reads as there: two hours, twice the hour
/// between its cards.
pub const SAID_WITHIN: i64 = 2 * 3600;

/// What a presence says while its session sits idle with a want standing
/// for its person, as the harness writes it: one of its five states,
/// with listening, busy, paused and parked.
const WAITING: &str = "waiting";

/// This machine as a watcher running on it is judged: its name, the boot
/// it is in, when that could be read, what its pi hosts hold, and
/// whether one of them resumes its sessions now, asked only of a
/// watcher that would else read as gone.
pub struct Here<'a> {
    pub name: &'a str,
    pub boot: Option<&'a str>,
    pub rosters: &'a Rosters,
    pub resuming: &'a dyn Fn() -> bool,
}

/// Whether the watcher is there, the session to start again if it isn't,
/// and the machine that session was last on when that isn't this one.
pub type Read = (bool, Option<String>, Option<String>);

/// Whether the watcher going by `address` is there at `now`, and the
/// session to start again if it isn't, by the mesh and this machine as
/// they stand and the messages it `sent`. A boot that can't be read is
/// said in the journal, since a watcher here is then there until it
/// says it ended.
pub fn gathered(mesh: &Mesh, address: &str, sent: &[Message], now: i64) -> Read {
    // A machine that keeps no such file has no boot to judge a watcher
    // by, which is said just below rather than read as a boot of none.
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .ok()
        .map(|b| b.trim().to_owned());
    if boot.is_none() {
        eprintln!(
            "cadence: the boot id couldn't be read, so a watcher on this machine is taken \
             as there unless it said it ended"
        );
    }
    let (name, rosters) = (terminal_kit::environment::machine(), mesh.rostered(now));
    let resuming = || measures::resuming(measures::hosts_started(now).as_deref(), now);
    let here = Here {
        name: &name,
        boot: boot.as_deref(),
        rosters: &rosters,
        resuming: &resuming,
    };
    let ids = sent.iter().map(|m| &*m.id);
    read(&mesh.all(), address, &here, ids, now, |pid| {
        Path::new(&format!("/proc/{pid}")).exists()
    })
}

/// Whether the watcher going by `address` is there at `now`, and the
/// session to start again if it isn't, by `presences` and the `ids` of
/// the messages it sent, each stamped with when. Its presence is picked
/// as the hour picks an owner's, by the time each says and none stamped
/// far ahead, since which machine the one picked names decides how the
/// watcher is judged: picked by its text, a room's stamped far ahead
/// would outrank the one of a watcher running here. The machine is
/// given only for a presence mirrored from another, since the session
/// starts again where its log is, and told without it the orchestrator
/// would start a room's session here.
pub fn read<'a>(
    presences: &[Presence],
    address: &str,
    here: &Here<'_>,
    ids: impl Iterator<Item = &'a str>,
    now: i64,
    process_exists: impl Fn(u32) -> bool,
) -> Read {
    let presence = newest(presences, address, now);
    let said: Vec<i64> = ids
        .filter_map(mesh::stamped_at)
        .map(|ms| ms / 1000)
        .collect();
    (
        watcher(presence, here, &said, now, process_exists),
        presence.map(|p| p.session.clone()),
        presence
            .filter(|p| mirrored(p, here.name))
            .and_then(|p| p.machine.clone()),
    )
}

/// Whether the watcher is there at `now`, by its newest `presence` and by
/// when it sent each message, in `said`. One of the machine `here` is
/// there as the hour reads a session reached, whatever it sent: not
/// ended, and running in this boot and held by its host, or parked
/// where it will start again, or, while a pi host here resumes, any
/// not ended, since their pids are dead until their presences are
/// written again and one told gone then would be started a second
/// time beside its host's own resume. One mirrored from another machine, as a
/// seat in a room is, has no pid here to ask after, so its word decides:
/// its presence says a state a watcher is there in and was written
/// within `SAID_WITHIN`, or, where the mirror went stale, it still says
/// one and sent a message within `SAID_WITHIN`, none stamped more than
/// `AHEAD_AT_MOST` ahead counted. Those states are the hour's for a
/// mirrored session and `WAITING`: a watcher with a want standing for
/// its person still answers, and read as gone it would be started a
/// second time while it runs. One that says it ended, that its person
/// paused it, or no state, is gone whatever it sent. With no presence
/// nothing says which machine it is on, so it is gone, as it was read
/// before.
///
/// Read by its pid alone, a room's watcher was told gone to the
/// orchestrator while it landed changes (5 December 2026). The two hours
/// are the watcher's own, not the half day the hour gives an owner: a
/// watcher there sends a card each hour, and one whose machine died
/// would else read as there, with nobody told, for half a day. One that
/// went within the two hours still reads as there, and each alarm it
/// leaves unanswered is then said as silent, so none goes unheard; one
/// parked in a room and silent past them reads as gone, since nothing
/// here tells it from one whose machine died. Read by `mesh::alive`, a
/// watcher here that ended, one whose pid was another boot's and one its
/// host dropped each read as there, with nobody told.
fn watcher(
    presence: Option<&Presence>,
    here: &Here<'_>,
    said: &[i64],
    now: i64,
    process_exists: impl Fn(u32) -> bool,
) -> bool {
    let within = |at: i64| now - at <= SAID_WITHIN && at - now <= AHEAD_AT_MOST;
    let lately = said.iter().any(|&at| within(at));
    presence.is_some_and(|p| {
        if mirrored(p, here.name) {
            let says = says_there(p) || p.state == WAITING;
            says && (said_at(p).is_some_and(within) || lately)
        } else {
            reached_here(p, here.boot, here.rosters, process_exists)
                || (p.state != "ended" && (here.resuming)())
        }
    })
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;
    use crate::DAY;
    use crate::mesh::Hosted;

    const NOW: i64 = 20 * DAY;

    /// A presence in `state`, written `age` seconds before `NOW`, of the
    /// machine `on` if any, its pi started in the boot `now`; each names
    /// a pid, as one mirrored from another machine may, though it's that
    /// machine's.
    fn seat(state: &str, age: i64, on: Option<&str>) -> Presence {
        let at = jiff::Timestamp::from_second(NOW - age).expect("a time in range");
        serde_json::from_value(serde_json::json!({
            "session": "s-watcher", "addresses": ["WATCH1"], "state": state,
            "at": at.to_string(), "owner": {"pid": 7, "bootId": "now"}, "machine": on,
        }))
        .expect("a presence is read from its record")
    }

    /// The same of this machine, long since written, its pi started in
    /// the boot before.
    fn earlier(state: &str) -> Presence {
        let mut made = seat(state, DAY, None);
        made.owner.as_mut().expect("an owner").boot_id = Some("then".to_owned());
        made
    }

    /// A watcher of this machine's, one naming it or none among them, is
    /// there by its process in this boot or parked in it, however fresh
    /// its presence and never by what it sent, and not once it ended or
    /// by a pid or a park of the boot before; one in a room by its
    /// presence's word or a message, each within two hours to the second
    /// and not from far ahead, never by a pid here, waiting on its person
    /// as much as at work, and not once it says it ended, that it is
    /// paused or no state; one with no presence is gone.
    #[test]
    fn a_watcher_is_there_as_reached_here_and_by_its_word_elsewhere() {
        let (stale, up, no, late) = (DAY, true, false, [NOW - 60]);
        let local = |state: &str, on: Option<&str>| Some(seat(state, stale, on));
        let room = |state: &str, age: i64| Some(seat(state, age, Some("a-room")));
        let rosters = Rosters::default();
        let here = Here {
            name: "here",
            boot: Some("now"),
            rosters: &rosters,
            resuming: &|| false,
        };
        let is = |presence: Option<Presence>, said: &[i64], runs: bool| {
            watcher(presence.as_ref(), &here, said, NOW, |_| runs)
        };
        let cases = [
            // This machine's: by its process or parked, never by what
            // it sent, one naming this machine or none among them.
            (is(local("listening", None), &[], up), true),
            (is(local("busy", None), &late, no), false),
            (is(local("parked", None), &[], no), true),
            (is(local("busy", Some("here")), &late, no), false),
            (is(local("busy", Some("")), &late, no), false),
            // Fresh, with no process; ended, its pid alive; and from
            // the boot before, its pid alive or parked.
            (is(Some(seat("busy", 60, None)), &late, no), false),
            (is(Some(seat("busy", 60, Some("here"))), &late, no), false),
            (is(local("ended", None), &late, up), false),
            (is(Some(earlier("busy")), &late, up), false),
            (is(Some(earlier("parked")), &late, up), false),
            // A room's, by its presence: fresh, two hours old and past
            // them with a pid here, a little ahead and far ahead.
            (is(room("busy", 60), &[], no), true),
            (is(room("parked", 7200), &[], no), true),
            (is(room("busy", 7201), &[], up), false),
            (is(room("listening", -300), &[], no), true),
            (is(room("listening", -301), &[], no), false),
            // A room's, its mirror stale, by a message: sent lately,
            // after it ended or with no state said, at each edge, and
            // beside one far ahead, sorted as the mesh gives them.
            (is(room("busy", stale), &late, no), true),
            (is(room("ended", 60), &late, up), false),
            (is(room("", stale), &late, up), false),
            (is(room("busy", stale), &[NOW - 7200], no), true),
            (is(room("busy", stale), &[NOW - 7201], no), false),
            (is(room("busy", stale), &[NOW + 300], no), true),
            (is(room("busy", stale), &[NOW + 301], no), false),
            (is(room("busy", stale), &[NOW - 60, NOW + DAY], no), true),
            // A room's with a want standing for its person, fresh, or
            // stale with a message and without; and one paused.
            (is(room("waiting", 60), &[], no), true),
            (is(room("waiting", stale), &late, no), true),
            (is(room("waiting", stale), &[], up), false),
            (is(room("paused", 60), &late, up), false),
            // One with no presence, whatever it sent.
            (is(None, &late, up), false),
        ];
        for (row, (got, expected)) in cases.into_iter().enumerate() {
            assert_eq!(got, expected, "row {row} of the cases was misread");
        }
    }

    /// A watcher here that a pi host holds is there while the host's
    /// roster holds it, and gone once the host dropped it, though the
    /// host's own process runs on; while a host here resumes, one not
    /// ended is there whatever its roster and pid say, and one that
    /// ended isn't.
    #[test]
    fn a_watcher_its_host_dropped_is_gone_unless_a_host_resumes() {
        let hosted = |state: &str| {
            let mut made = seat(state, 60, None);
            made.hosted = Some(Hosted {
                host: "h".to_owned(),
                conversation: "s-watcher".to_owned(),
            });
            made
        };
        let holding = |held: &[&str]| {
            let held: BTreeSet<String> = held.iter().map(|s| (*s).to_owned()).collect();
            Rosters(BTreeMap::from([("h".to_owned(), Some(held))]))
        };
        let there = |state: &str, held: &[&str], resuming: bool, runs: bool| {
            let rosters = holding(held);
            let here = Here {
                name: "here",
                boot: Some("now"),
                rosters: &rosters,
                resuming: &|| resuming,
            };
            watcher(Some(&hosted(state)), &here, &[NOW - 60], NOW, |_| runs)
        };
        assert_eq!(
            [
                there("busy", &["s-watcher"], false, true),
                there("busy", &[], false, true),
                there("busy", &[], true, false),
                there("ended", &["s-watcher"], true, true),
            ],
            [true, false, true, false],
            "a watcher on its host's roster was gone, one its host dropped was there, one \
             was gone while a host resumed, or one that ended was there then"
        );
    }

    /// The watcher's presence is the newest not stamped far ahead,
    /// whichever is listed first: a room's shadow of it, ended and a day
    /// ahead, doesn't hide the one running here, and one that ended here
    /// doesn't hide the newer one in a room, whose session is then the
    /// one to start again; a message's stamp is read from its id, in
    /// seconds, and an id with none is passed over, alone or beside one.
    #[test]
    fn the_watcher_is_read_from_its_newest_believable_presence_and_its_ids() {
        let mut shadow = seat("ended", -DAY, Some("a-room"));
        shadow.session = "s-shadow".to_owned();
        let both = [shadow, seat("listening", 60, None)];
        let mut moved = seat("busy", 60, Some("a-room"));
        moved.session = "s-room".to_owned();
        let left = [seat("ended", 3600, None), moved];
        let stale = [seat("busy", DAY, Some("a-room"))];
        let id = |at: i64| format!("{}-WATCH1-7-ff", at * 1000);
        let (sent, old) = ([id(NOW - 60), "junk".to_owned()], [id(NOW - DAY)]);
        let junk = ["junk".to_owned()];
        let rosters = Rosters::default();
        let here = Here {
            name: "here",
            boot: Some("now"),
            rosters: &rosters,
            resuming: &|| false,
        };
        let reads = |presences: &[Presence], address: &str, ids: &[String], runs: bool| {
            let ids = ids.iter().map(String::as_str);
            read(presences, address, &here, ids, NOW, |_| runs)
        };
        let named = |there: bool, session: &str, on: Option<&str>| {
            (there, Some(session.to_owned()), on.map(str::to_owned))
        };
        let room = Some("a-room");
        assert_eq!(
            [
                reads(&both, "WATCH1", &[], true),
                reads(&left, "WATCH1", &[], false),
                reads(&stale, "WATCH1", &sent, false),
                reads(&stale, "WATCH1", &old, false),
                reads(&stale, "WATCH1", &junk, false),
                reads(&both, "NOBODY", &sent, true),
            ],
            [
                named(true, "s-watcher", None),
                named(true, "s-room", room),
                named(true, "s-watcher", room),
                named(false, "s-watcher", room),
                named(false, "s-watcher", room),
                (false, None, None)
            ],
            "a shadow stamped ahead or an older presence listed first hid the watcher, a \
             message's stamp wasn't read from its id or an old one was, an id with no \
             stamp counted, an address no session goes by was there, or a room's session \
             was given with no machine or this machine's with one"
        );
    }
}
