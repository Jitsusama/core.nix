//! The last wait of a carry: until each session it started on the
//! other machine runs there, and what it says of one that never did.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::time::Duration;

use serde_json::Value;

use super::{
    Arose, Arrived, BACK_HERE, Crossed, Failed, Hands, Saying, Seen, Sighting, Step, Stood,
    Watched, named, of_sessions, owed_said, parked, parts, plural, runs, session_id,
};
use crate::link::dial::quoted;
use crate::record::{Session, State};

/// How long a carry waiting to see its starts run leaves between two
/// asks of the node of the machine they went to, whether the arrival
/// of each start not seen to run began no session there: an arrival
/// that refuses what it was handed ends within seconds, and its
/// session runs on neither machine until its carry fails. What it
/// gives: such a session waits ten seconds and not the wait's whole
/// length, for one ask a start in ten seconds of that node.
const ASKED_EVERY: Duration = Duration::from_secs(10);

/// What a carry's hands answer for the yes of a machine's node,
/// asked whether an arrival began no session there
/// ([`Hands::arrival_said`]). No no of that node's reaches a carry
/// in these words: a no that says them is handed on as nothing.
pub(crate) const BEGAN_NONE: &str = "its arrival began no session";

/// Why a carry's wait to see its starts run failed, and where that
/// arose, where the wait can tell.
pub(super) struct Unseen {
    /// What is said of each start never seen to run.
    why: String,
    /// On the machine they went to, where its node said an arrival
    /// began no session; nothing of any other failure.
    arose: Option<Arose>,
}

impl From<String> for Unseen {
    fn from(why: String) -> Self {
        Self { why, arose: None }
    }
}

/// How a carry's hands ask, through the node they are of, the node
/// of the machine a session went to whether its arrival began no
/// session there, given that machine, the session and the hold its
/// start was answered with: that node's no, in its words, its yes as
/// [`BEGAN_NONE`], or nothing.
type Said = Box<dyn Fn(&str, &str, &str) -> Option<String> + Send>;

/// How they ask that node to end the hold an arrival runs in, given
/// that machine, the address its session goes by and the hold its
/// start was answered with: nothing once it ended, or why it didn't.
type Ends = Box<dyn Fn(&str, &str, &str) -> Result<(), String> + Send>;

/// How they ask the node they are of for a word of its own, given
/// what the word is of: a machine or a hypha.
type Word = Box<dyn Fn(&str) -> bool + Send>;

/// What a carry's hands ask of an arrival where it runs: the node's
/// own, which alone has a link's end to ask by. Beside it, what
/// they ask that node of itself, which alone keeps it.
pub struct Arriving {
    /// Whether it began no session there ([`Hands::arrival_said`]).
    pub said: Said,
    /// That it be ended there ([`Hands::end_arrival`]).
    pub end: Ends,
    /// Whether the machine named lands a session parked, by what
    /// that machine told this node ([`Hands::lands_parked`]).
    pub lands_parked: Word,
    /// Whether what no session of the hypha named carried went
    /// already, by the run this node asked ([`Hands::rest_went`]).
    pub rest_went: Word,
}

/// The answer step of a carry: waits until each of `arrived` runs on
/// `to` ([`answered`]), with a wait of its own, and says how many do,
/// or that none was started there. Ahead of that wait it asks the
/// node of `here` to send the scratch parts of each whose done file
/// names any ([`parts::asked`]), and it says how those fare beside
/// how many run, waiting for none: a session is started ahead of its
/// parts, so they fail no carry.
pub(super) fn step<F: FnMut(&Value)>(
    hands: &mut impl Hands,
    (quest, here, to): (&str, &str, &str),
    (arrived, watched): (&[Arrived], Option<Watched<'_>>),
    said: &mut Saying<'_, F>,
) -> Result<(), Failed> {
    said.line(
        Step::Answer,
        Stood::Doing,
        format!("waiting for each session started on {to} to run there"),
    );
    // A close that waited out a long turn leaves the starts there no
    // less to do, so they get a wait of their own.
    hands.wait_afresh();
    let sends = parts::asked(hands, (quest, here, to), arrived);
    let seen = (arrived, watched);
    let answering = answered(
        hands,
        (quest, here, to),
        seen,
        &mut |waiting, sighting| match sighting {
            Some(sighting) => said.sighted(waiting, sighting),
            None => said.line(Step::Answer, Stood::Doing, waiting),
        },
    );
    let parks = match answering {
        Ok(parks) => parks,
        Err(Unseen { why, arose }) => {
            said.line_arisen(Step::Answer, Stood::Failed, why, arose);
            return Err(Failed { step: Step::Answer });
        }
    };
    if arrived.is_empty() {
        said.line(
            Step::Answer,
            Stood::Skipped,
            format!("no session started on {to}"),
        );
    } else {
        let running = plural(arrived.len() - parks, "session");
        let sent = sends.said(hands, (quest, here, to));
        said.line(
            Step::Answer,
            Stood::Done,
            if parks == 0 {
                format!("{running} running on {to}{sent}")
            } else {
                format!("{running} running on {to}, {parks} parked there{sent}")
            },
        );
    }
    Ok(())
}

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
/// Each is said to `waiting` on the look that first reads it so, with
/// its [`Sighting`] ([`sighted`]), in the order they were started: once
/// as running, and before that once as parked, where a look read it
/// parked first.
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
///
/// An arrival that still runs as the wait runs out, and has nothing
/// whole to begin from, is asked ended ([`end_unheld`]). Where one
/// is, the wait fails saying so of it ([`given_back`]), and offers
/// no way back by hand for it: a carry kept failed at this step is
/// the one its node asks after, and starts again where it left once
/// `to`'s node says its arrival began no session.
///
/// An arrival that refuses what it was handed ends within seconds,
/// and its session then runs on neither machine for as long as it
/// is waited for. So `to`'s node is asked after each start not seen
/// to run as the wait goes on too, [`ASKED_EVERY`] apart
/// ([`asked_after`]), and the wait fails at once where it says one's
/// arrival began no session, whatever else still arrives: it says so
/// of that one ([`began_none`]), the rest as starts never seen to
/// run, and that the failure arose on `to`, by which the node of
/// `here` asks `to`'s node after the carry as it keeps the failure.
pub(super) fn answered(
    hands: &mut impl Hands,
    (quest, here, to): (&str, &str, &str),
    (arrived, watched): (&[Arrived], Option<Watched<'_>>),
    waiting: &mut impl FnMut(String, Option<Sighting>),
) -> Result<usize, Unseen> {
    if arrived.is_empty() {
        return Ok(0);
    }
    let mut running: BTreeSet<&str> = BTreeSet::new();
    let mut parks: BTreeSet<&str> = BTreeSet::new();
    let mut there: Vec<Session> = Vec::new();
    let mut crossed = Crossed::default();
    let mut clock = hands.clock();
    let mut asked = clock();
    loop {
        let unread = match hands.sessions() {
            Ok(looked) => {
                there = looked;
                None
            }
            Err(error) => Some(error),
        };
        looked((arrived, &there, to), (&mut running, &mut parks), waiting);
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
            let owed = owed_said(quest, owed);
            let said =
                format!("{owed} still to reach {to}, which a session started there may wait for");
            waiting(said, None);
        }
        let more = hands.wait();
        if more && clock().saturating_duration_since(asked) < ASKED_EVERY {
            continue;
        }
        // A start whose arrival began no session is waited for no
        // longer. One whose arrival still runs there is only slow,
        // but for one with nothing whole to begin from.
        let (arriving, unbegun) = asked_after(hands, to, &silent, &there);
        asked = clock();
        let mut ended = Vec::new();
        if unbegun.is_empty() {
            if more {
                continue;
            }
            let unended;
            (ended, unended) = end_unheld(hands, (quest, to), (watched, &mut there), &arriving);
            if ended.is_empty() && !arriving.is_empty() {
                hands.wait_afresh();
                if hands.wait() {
                    let names: Vec<&str> =
                        arriving.iter().map(|one| one.address.as_str()).collect();
                    let said = format!(
                        "{} still arriving on {to}, as {to}'s node says of its own holds, so \
                         the wait to see each run there begins again{unended}",
                        names.join(", ")
                    );
                    waiting(said, None);
                    continue;
                }
            }
            if ended.is_empty() && hands.stopped() {
                let addresses: Vec<&str> = silent.iter().map(|one| one.address.as_str()).collect();
                let unheld = unheld(hands, (quest, here, to), watched, &silent);
                let stopped = format!(
                    "{} started on {to}, but {here}'s node stopped before it could see them run, \
                     so look with `mycelium sessions` once it is back{unheld}",
                    addresses.join(", ")
                );
                return Err(stopped.into());
            }
        }
        let names = (quest, here, to);
        let waited = (unread, &crossed);
        let back = (&ended[..], &unbegun[..]);
        return Err(unseen(
            hands,
            names,
            (watched, &there),
            (&silent, back),
            waited,
        ));
    }
}

/// Why a wait to see `silent` run on `to` failed, they being started
/// there and never seen to run: of each whose arrival was `ended` at
/// this carry's asking, that it was given back ([`given_back`]); of
/// each whose arrival `to`'s node says is `unbegun`, that
/// ([`began_none`]); and of the rest, where to see why
/// ([`never_ran`]), their record on `to` being among `there`. Those
/// given back or unbegun are said first. After them, that the last
/// look at what runs went `unread`, what of `quest` had yet to cross
/// (`crossed`), and which done files `to` never said it holds
/// ([`unheld`]). It arose on `to` where any is unbegun, as only
/// `to`'s node says that, and that is said of no other failure.
fn unseen(
    hands: &mut impl Hands,
    (quest, here, to): (&str, &str, &str),
    (watched, there): (Option<Watched<'_>>, &[Session]),
    (silent, (ended, unbegun)): (&[&Arrived], (&[&str], &[&Arrived])),
    (unread, crossed): (Option<String>, &Crossed),
) -> Unseen {
    let began_none_of = |one: &Arrived| unbegun.iter().any(|it| it.session == one.session);
    let back = |one: &&Arrived| began_none_of(one) || ended.contains(&one.session.as_str());
    let (back, rest): (Vec<&Arrived>, Vec<&Arrived>) = silent.iter().copied().partition(back);
    let back = back.iter().map(|one| {
        if began_none_of(one) {
            began_none(one, (here, to))
        } else {
            given_back(one, (quest, here, to))
        }
    });
    let each: Vec<String> = back
        .chain((rest.iter()).map(|one| never_ran(one, record_there(there, to, one), to)))
        .collect();
    let unread = unread
        .map(|error| format!("; the last look at what runs failed: {error}"))
        .unwrap_or_default();
    let owed = crossed.ended_said(quest, to);
    let unheld = unheld(hands, (quest, here, to), watched, &rest);
    let why = format!(
        "{}{unread}{owed}{unheld}; a carry asked again carries only the hypha's trees and \
         won't say whether they run, so look with `mycelium sessions`",
        each.join("; ")
    );
    let arose = (!unbegun.is_empty()).then_some(Arose::There);
    Unseen { why, arose }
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

/// How that no ends where the hold's holder is parked: the words that
/// node says it in. A carry reads nothing by them: a no that ends so
/// says its session neither still arrives nor began none, so it ends
/// no arrival and starts none again ([`asked_after`]). Kept beside
/// [`HOLD_RUNS`], so the two ends of one no are worded in one place.
pub(crate) const HOLD_PARKED: &str = "parked, is its arrival's or names it";

/// Asks ended ([`Hands::end_arrival`]) each of `arriving`, whose
/// arrival `to`'s node says still runs, that has nothing whole to
/// begin from: `to`, asked each start first, hasn't said it holds its
/// done file ([`Hands::done_owed`]), and the wait that ran out says
/// nothing of `quest` crossed for its whole length. One whose done
/// file `to` holds is fetching its trees and is ended by none, nor is
/// any where what `to` holds can't be told, or on a machine served
/// its handover at once, which `watched` names nothing of. That node
/// says a hold runs of one whose session began in it too, so what
/// runs is looked at once more, into `there`, and none is ended that
/// the look shows running or parked under its start's hold, nor any
/// where the look fails. Answers the sessions ended, by id, and of
/// each asked and not ended why, led by `; `, to follow what the wait
/// says as it begins again.
fn end_unheld<'a>(
    hands: &mut impl Hands,
    (quest, to): (&str, &str),
    (watched, there): (Option<Watched<'_>>, &mut Vec<Session>),
    arriving: &[&'a Arrived],
) -> (Vec<&'a str>, String) {
    let mut ended = Vec::new();
    let mut unended = String::new();
    let Some((done, _)) = watched.filter(|_| !arriving.is_empty()) else {
        return (ended, unended);
    };
    let owed = hands.done_owed(quest, to, done).unwrap_or_default();
    let mut unheld = (arriving.iter().copied()).filter(|one| owed.contains(&one.session));
    let Some(first) = unheld.next() else {
        return (ended, unended);
    };
    let Ok(looked) = hands.sessions() else {
        return (ended, unended);
    };
    *there = looked;
    for one in std::iter::once(first).chain(unheld) {
        let began = record_there(there, to, one)
            .is_some_and(|there| runs(there) || parked_as_started(there, one));
        if began {
            continue;
        }
        match hands.end_arrival(to, one) {
            Ok(()) => ended.push(one.session.as_str()),
            Err(why) => {
                let _ = write!(
                    unended,
                    "; {to} hasn't said it holds the done file of {}, but its arrival there \
                     wasn't ended: {why}",
                    one.address
                );
            }
        }
    }
    (ended, unended)
}

/// What is said of `one`, whose arrival on `to` this carry asked
/// ended, and was answered that it was: why, and who starts its
/// session again.
fn given_back(one: &Arrived, (quest, here, to): (&str, &str, &str)) -> String {
    format!(
        "{} started on {to}, but {to} never said it holds its done file and nothing of \
         {quest} crossed to it for the length of this wait, so its arrival there had nothing \
         whole to begin from and was ended at {here}'s asking; {here}'s node starts it on \
         {here} again once {to}'s node says that arrival began no session",
        one.address
    )
}

/// What is said of `one`, whose arrival on `to` that machine's node
/// says began no session: who said so, and who starts its session
/// again, which is the node of `here` and never this carry, as the
/// node alone keeps what a start asked there may have left.
fn began_none(one: &Arrived, (here, to): (&str, &str)) -> String {
    format!(
        "{} started on {to}, but {to}'s node says its arrival there began no session, so \
         this wait is over; {here}'s node starts it on {here} again once {to}'s node says \
         so to {here}'s node",
        one.address
    )
}

/// Reads each of `arrived` in `there`, the sessions a look listed,
/// as it stands on `to`: into `running` where it runs there and into
/// `parks` where it is parked under the hold its start made. Each is
/// said to `waiting` on the look that first reads it so
/// ([`sighted`]): once as it runs, and once before that as parked
/// where a look read it parked first.
fn looked<'a>(
    (arrived, there, to): (&'a [Arrived], &[Session], &str),
    (running, parks): (&mut BTreeSet<&'a str>, &mut BTreeSet<&'a str>),
    waiting: &mut impl FnMut(String, Option<Sighting>),
) {
    for one in arrived {
        let Some(there) = record_there(there, to, one) else {
            continue;
        };
        let id = one.session.as_str();
        let first = if runs(there) {
            running.insert(id).then_some(Seen::Running)
        } else if parked_as_started(there, one) {
            (parks.insert(id) && !running.contains(id)).then_some(Seen::Parked)
        } else {
            None
        };
        if let Some(seen) = first {
            let (said, sighting) = sighted(one, there, seen, to);
            waiting(said, Some(sighting));
        }
    }
}

/// What is said of `one` as it is first `seen` on `to`, its record
/// there being `there`, and the sighting that line bears. The time is
/// what the presence listed there says it was written at, as it says
/// it, where that reads as a time: the word of the session's program
/// there, by that machine's clock, and the line says whose it is. A
/// presence that says none is said to say none, and nothing is put in
/// its place, since no clock here saw that program write.
fn sighted(one: &Arrived, there: &Session, seen: Seen, to: &str) -> (String, Sighting) {
    let presence_at = (there.presence.get("at"))
        .and_then(Value::as_str)
        .filter(|at| at.parse::<jiff::Timestamp>().is_ok())
        .map(str::to_owned);
    let by = presence_at.as_ref().map_or_else(
        || "by a presence that says no time it was written at".to_owned(),
        |at| format!("by a presence its program there says it wrote at {at}"),
    );
    let said = format!("{} read {} on {to}, {by}", one.address, seen.word());
    let sighting = Sighting {
        session: one.session.clone(),
        seen,
        presence_at,
    };
    (said, sighting)
}

/// Whether `there`, the record on the machine `one` started on, reads
/// parked under the hold that start made: only a pi that took the
/// session up parks it, and that hold keeps it to wake.
fn parked_as_started(there: &Session, one: &Arrived) -> bool {
    parked(there, None) && there.held.as_deref() == Some(one.held.as_str())
}

/// Those of `silent`, started on `to` and not seen to run there,
/// whose arrival `to`'s node says still runs, and those whose arrival
/// it says began no session, asked that of each
/// ([`Hands::arrival_said`]). One still runs where that node's no
/// ends as one of a hold that runs does ([`HOLD_RUNS`]), and began
/// none where it says yes ([`BEGAN_NONE`]). It is that node's reading
/// of its own holds, never the arrival's words, and any other answer
/// is neither. They are asked as a wait for them goes on and as it
/// runs out, and of none once the node these hands are of has
/// stopped, since a stopped node puts no ask to a link. One whose pi
/// ended there ([`died`]) is asked after by none: its arrival ended
/// with it.
fn asked_after<'a>(
    hands: &mut impl Hands,
    to: &str,
    silent: &[&'a Arrived],
    there: &[Session],
) -> (Vec<&'a Arrived>, Vec<&'a Arrived>) {
    let (mut arriving, mut unbegun) = (Vec::new(), Vec::new());
    if hands.stopped() {
        return (arriving, unbegun);
    }
    for one in silent {
        if died(one, record_there(there, to, one)) {
            continue;
        }
        match hands.arrival_said(to, one) {
            Some(yes) if yes == BEGAN_NONE => unbegun.push(*one),
            Some(no) if no.ends_with(HOLD_RUNS) => arriving.push(*one),
            _ => {}
        }
    }
    (arriving, unbegun)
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
