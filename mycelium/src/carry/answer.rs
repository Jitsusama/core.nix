//! The last wait of a carry: until each session it started on the
//! other machine runs there, and what it says of one that never did.

use std::collections::BTreeSet;

use super::{
    Arrived, BACK_HERE, Crossed, Hands, Watched, named, of_sessions, owed_said, parked, runs,
    session_id,
};
use crate::link::dial::quoted;
use crate::record::{Session, State};

/// Waits until each of `arrived` runs on `to`, as the node there says
/// it: its own session, busy or idle there. A start that landed only
/// holds the arrival, which may still fail before pi takes the session
/// up, so until then the session runs nowhere. Those that never run
/// are named, each with where to see why: its start, joined by words
/// quoted for a shell, then escaped for the log as the far node chose
/// them, while it may still be held, and the node log there, which
/// alone says once the hold went, as it does with a pi that ended there
/// or an arrival that exited. One with no record there at all may still
/// be arriving, its trees slower than the wait, as nothing here tells a
/// held start that lives from one that went, so it is said to be maybe
/// arriving, with how to look again, though the carry still fails, as
/// it can't say the session runs. One seen running on any
/// look has run there, so a link to `to` that drops between looks, which
/// reads each of its sessions out of reach, doesn't fail it after; one
/// out of reach and never seen running is named as one whose running
/// can't be told, not as one that ended. One parked there under the
/// hold its start made has run there too, though another machine's link
/// lists it as ended, since only a pi that took the session up parks it,
/// and that hold keeps it to wake; a park under any other hold, or none,
/// is left from before and says nothing of this start, so it is said as
/// one with no record there, maybe still arriving. A look that
/// fails, as at a node too busy to answer, is one more wait, judged by
/// the last look that read, and said in the end where the last look
/// failed. A wait cut short as `here`'s node stops says only that, as
/// nothing follows from it of the starts. It names that node by its
/// machine's name. With nothing started there, there is nothing to
/// look for. Once each has run, it answers how many of them were
/// parked there, never seen running.
///
/// A start there runs once its work has reached it, so the wait is for
/// nothing only while nothing of `quest` moves toward `to`: it begins
/// again whenever a look finds it moved ([`Crossed`]), saying to
/// `waiting` what has yet to cross, and one that fails says what still
/// had. It begins again only while a start may still come up: once
/// every start not seen to run has a pi that ended there ([`died`]),
/// nothing that crosses is waited for, and the wait it has left runs
/// out.
///
/// Where `to` was asked each start first, `watched` is each done
/// file the carry started from with the sessions it told, and a wait
/// that fails, or that the stop of `here`'s node cuts short, says
/// which of those files `to` never said it holds, of the starts
/// still silent ([`unheld`]).
pub(super) fn answered(
    hands: &mut impl Hands,
    (quest, here, to): (&str, &str, &str),
    (arrived, watched): (&[Arrived], Option<Watched<'_>>),
    waiting: &mut impl FnMut(String),
) -> Result<usize, String> {
    if arrived.is_empty() {
        return Ok(0);
    }
    let mut running: BTreeSet<&str> = BTreeSet::new();
    let mut parks: BTreeSet<&str> = BTreeSet::new();
    let mut there: Vec<Session> = Vec::new();
    let mut crossed = Crossed::default();
    loop {
        let unread = match hands.sessions() {
            Ok(looked) => {
                there = looked;
                None
            }
            Err(error) => Some(error),
        };
        for one in arrived {
            let Some(there) = record_there(&there, to, one) else {
                continue;
            };
            if runs(there) {
                running.insert(one.session.as_str());
            } else if parked(there, None) && there.held.as_deref() == Some(one.held.as_str()) {
                parks.insert(one.session.as_str());
            }
        }
        let silent: Vec<&Arrived> = arrived
            .iter()
            .filter(|one| {
                !running.contains(one.session.as_str()) && !parks.contains(one.session.as_str())
            })
            .collect();
        if silent.is_empty() {
            return Ok(parks.difference(&running).count());
        }
        let (moved, say) = crossed.look(hands.owed(quest, to));
        // A start whose pi has ended there waits for nothing that crosses.
        let awaited = silent
            .iter()
            .any(|one| !died(one, record_there(&there, to, one)));
        if moved && awaited {
            hands.wait_afresh();
        }
        // Nor is it said to be waited for, where no start waits.
        if let Some(owed) = crossed.last.filter(|_| say && awaited) {
            waiting(format!(
                "{} still to reach {to}, which a session started there may wait for",
                owed_said(quest, owed)
            ));
        }
        if !hands.wait() {
            // A start whose arrival still runs there is only slow.
            let arriving = still_arriving(hands, to, &silent, &there);
            if !arriving.is_empty() {
                hands.wait_afresh();
                if hands.wait() {
                    waiting(format!(
                        "{} still arriving on {to}, as {to}'s node says of its own holds, so \
                         the wait to see each run there begins again",
                        arriving.join(", ")
                    ));
                    continue;
                }
            }
            if hands.stopped() {
                let addresses: Vec<&str> = silent.iter().map(|one| one.address.as_str()).collect();
                let unheld = unheld(hands, (quest, here, to), watched, &silent);
                return Err(format!(
                    "{} started on {to}, but {here}'s node stopped before it could see them run, \
                     so look with `mycelium sessions` once it is back{unheld}",
                    addresses.join(", ")
                ));
            }
            let each: Vec<String> = silent
                .iter()
                .map(|one| never_ran(one, record_there(&there, to, one), to))
                .collect();
            let unread = unread
                .map(|error| format!("; the last look at what runs failed: {error}"))
                .unwrap_or_default();
            let owed = crossed.ended_said(quest, to);
            let unheld = unheld(hands, (quest, here, to), watched, &silent);
            return Err(format!(
                "{}{unread}{owed}{unheld}; a carry asked again carries only the quest's \
                 trees and won't say whether they run, so look with `mycelium sessions`",
                each.join("; ")
            ));
        }
    }
}

/// What is said, in the carry's line and as a log line too, of the done
/// files among `done` that `to`, asked each start first, hasn't said it
/// holds as a wait for its starts ends, for the starts still `silent`
/// alone: which, that an arrival on `to` may have nothing whole to begin
/// from, and how a person takes up again on `here` one of `sessions`, which
/// this carry told, once it has ended there. What `to` holds is the
/// ledger's word as last kept, which a start seen to run there has outrun,
/// so one that runs is offered no way back, which would run it on two
/// machines; and of the rest it is no proof, so it is said as what may be.
/// The quest's own work is no session's and its start is never seen to run,
/// so its done file is named wherever it is owed. Where what `to` holds
/// can't be told, that is said, with why. Nothing where it holds each. Led
/// by `; `, to follow why the wait failed.
pub(super) fn unheld(
    hands: &mut impl Hands,
    (quest, here, to): (&str, &str, &str),
    watched: Option<Watched<'_>>,
    silent: &[&Arrived],
) -> String {
    let Some((done, sessions)) = watched else {
        return String::new();
    };
    let still = |id: &String| id == quest || silent.iter().any(|one| one.session == *id);
    let each = || done.iter().map(|one| one.session.clone()).collect();
    let (owed, untold): (Vec<String>, _) = match hands.done_owed(quest, to, done) {
        Ok(owed) => (owed, None),
        Err(why) => (each(), Some(why)),
    };
    let owed: Vec<String> = owed.into_iter().filter(still).collect();
    if owed.is_empty() {
        return String::new();
    }
    let names = named(&owed, quest, sessions);
    let ids = of_sessions(owed.iter(), sessions);
    let back = if ids.is_empty() {
        String::new()
    } else {
        format!(
            "; should it never run, take up again where it ended a session that has ended \
             on {here}, with {BACK_HERE}, by its id: {ids}"
        )
    };
    let why = match untold {
        Some(why) => format!("whether {to} holds the done file of {names} can't be told ({why})"),
        None => {
            format!("{to} hasn't said it holds the done file of {names} as it stands on {here}")
        }
    };
    let said = format!("{why}, so its arrival on {to} may have nothing whole to begin from{back}");
    hands.note(&said);
    format!("; {said}")
}

/// How the no of a machine's node ends, asked whether an arrival began
/// no session there, where a hold of its own whose holder runs is that
/// arrival's or names its session: the words that node says it in, and
/// those a carry waiting to see that start run reads it by.
pub(crate) const HOLD_RUNS: &str = "running, is its arrival's or names it";

/// The addresses of those of `silent`, started on `to` and not seen
/// to run there, whose arrival `to`'s node says still runs: its no,
/// asked whether the arrival began no session ([`Hands::arrival_said`]),
/// ends as one of a hold that runs does ([`HOLD_RUNS`]). It is that
/// node's reading of its own holds, never the arrival's words, and any
/// other answer is none of these. They are asked as a wait for them
/// runs out, and of none once the node these hands are of has stopped,
/// since a stopped node puts no ask to a link. One whose pi ended
/// there ([`died`]) is asked after by none: its arrival ended with it.
fn still_arriving<'a>(
    hands: &mut impl Hands,
    to: &str,
    silent: &[&'a Arrived],
    there: &[Session],
) -> Vec<&'a str> {
    if hands.stopped() {
        return Vec::new();
    }
    silent
        .iter()
        .filter(|one| !died(one, record_there(there, to, one)))
        .filter(|one| (hands.arrival_said(to, one)).is_some_and(|no| no.ends_with(HOLD_RUNS)))
        .map(|one| one.address.as_str())
        .collect()
}

/// The record on `to`, among `there`, of the session `one` started as.
fn record_there<'a>(there: &'a [Session], to: &str, one: &Arrived) -> Option<&'a Session> {
    there
        .iter()
        .find(|session| session.machine == to && session_id(session) == Some(one.session.as_str()))
}

/// Whether `one`'s pi has ended where it started, its record there
/// being `there`: ended, not parked, under the hold its start made. A
/// park, or an end under another hold, is left from an earlier stay and
/// says nothing of this start.
fn died(one: &Arrived, there: Option<&Session>) -> bool {
    there.is_some_and(|there| {
        !parked(there, None)
            && there.state == State::Ended
            && there.held.as_deref() == Some(one.held.as_str())
    })
}

/// What is said of `one`, started on `to` and never seen to run there
/// within its wait, its record there being `there`: where to see why.
fn never_ran(one: &Arrived, there: Option<&Session>, to: &str) -> String {
    let attach: Vec<String> = one
        .attach
        .iter()
        .map(|word| crate::declared::controls_escaped(&quoted(word)))
        .collect();
    // A park here is under another hold than this start's, or it would
    // have run, so it says nothing of this start; nor does an end under
    // another hold, a pi of an earlier stay there.
    let ended = died(one, there);
    let there = there.filter(|there| !parked(there, None));
    match there.map(|there| there.state) {
        Some(State::Ended) if ended => format!(
            "{} started on {to} but its pi there has ended, its start with it, so {to}'s \
             node log says why",
            one.address
        ),
        Some(State::Unreachable) => format!(
            "{} started on {to}, but {to} is out of reach, so whether it runs there can't \
             be told; once {to} is back, join its start with `{}` to see, or, once it has \
             gone, read {to}'s node log",
            one.address,
            attach.join(" ")
        ),
        _ => format!(
            "{} started on {to} but isn't running there yet, and may still be arriving, as \
             its trees can take longer than this wait, so look again with `mycelium \
             sessions`; join its start with `{}` to see how it goes, or, once it has gone, \
             read {to}'s node log",
            one.address,
            attach.join(" ")
        ),
    }
}
