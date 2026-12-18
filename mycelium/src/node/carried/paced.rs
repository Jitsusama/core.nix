//! How often an agent's carries may close one session and have it run
//! again where it was before the next carry of it waits. The node
//! notes each failed carry such a session left for, and asks the
//! count as it judges an agent's carry, and of each session the look
//! ahead of an agent's order would bring; this only counts.
//!
//! A carry is counted by when it began, which the node knows of each
//! one it brings a session back from, a stopped run's among them.
//! One that took the hour to fail is so counted for nothing, and
//! could close its session no oftener than that. The node notes a
//! return for each session that left for a failed carry, ahead of
//! the word it leaves for it, and takes the note back in three
//! places: as the carry failed it said no word of the session; or,
//! its wait for the session over, it takes its word back or finds
//! it gone, and the session's done file still stands; or it asks
//! the session's start and is refused, though the word of that
//! start stands. That carry is then counted for nothing. Else the
//! note stays: where a hold still named the session as the node's
//! wait ended, where the word couldn't be taken back, and where
//! the done file was gone by then, as a harness sets one aside
//! when it opens the session's log. The session's own holder may
//! yet run it on that word, or has, and whether it does or not the
//! carry is counted for its hour. A done file that stands is read
//! as a word nothing ran the session on, which rests on the
//! harness and on nothing read here.
//!
//! What is counted is kept in the node's memory alone, so a node
//! started again has counted nothing: an agent then has its most
//! again within the hour. Whatever starts a node again, as a switch
//! of its machine's system may, so starts every count there from
//! nothing. A node stopped between a note and its word so leaves no
//! note: where its record keeps the failure as told to nobody, the
//! node started again does of the carry what its failing did, and
//! notes the return as it does.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use jiff::{RoundMode, SignedDuration, Timestamp, TimestampRound, Unit};

use crate::acts::TELLS;

/// The most failed carries of one session, begun within [`WITHIN`],
/// that a return may be noted of before an agent's next carry of
/// it waits ([`Returns::again`]). Each such carry closes the session,
/// and it comes back by a start no limit on new work counts or by its
/// own holder, which asks no start at all, so an agent ordering the
/// same carry over and over would close and open one session without
/// end.
pub(in crate::node) const MOST: usize = 3;

/// How far back [`Returns::again`] counts the carries a return of a
/// session is noted of, by when each began.
pub(in crate::node) const WITHIN: SignedDuration = SignedDuration::from_hours(1);

/// When each failed carry began that a return of a session is noted
/// of, by the session's id and in the order they began: four at
/// most of each, the one begun first let go as a fifth is noted.
/// [`Returns::again`] counts the [`MOST`] begun last of those, and
/// the one before them is counted in the place of one of them
/// taken back ([`Returns::forget`]); a note taken back brings none
/// let go into the count again. So what is held is at most four times
/// for each session a return was noted of since the node started,
/// one whose every note was taken back among them with none, and
/// nothing of any other. No most is set on those sessions: each is
/// one that stood here, and a most that a round of more sessions
/// than it could get past would pace none of them.
#[derive(Debug, Default)]
pub(in crate::node) struct Returns(Mutex<BTreeMap<String, Vec<Timestamp>>>);

impl Returns {
    /// Notes a return of `session` from a failed carry of it that
    /// began at `began`: that it runs here again, or may on the word
    /// the node leaves. The node notes it of each session
    /// that left for the carry, ahead of the word it leaves for it:
    /// once the word stands the session's own holder may have it run
    /// again, and a carry asked of it then must find it counted.
    /// Each is kept by when its carry began, whatever order they
    /// are noted in: a look does what an older carry is owed
    /// whenever it finds it owed, and one begun earlier and noted
    /// later must put none begun after it behind the count.
    pub(in crate::node) fn note(&self, session: &str, began: Timestamp) {
        let mut returns = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let carries = returns.entry(session.to_owned()).or_default();
        let after = carries.partition_point(|one| *one <= began);
        carries.insert(after, began);
        if carries.len() > MOST + 1 {
            carries.remove(0);
        }
    }

    /// Takes back the note of `session`'s carry that began at
    /// `began` ([`Self::note`]), as the node does where it said no
    /// word of the session, where the word stands no more beside a
    /// done file that does, and where its own start of the session
    /// was refused: that carry is
    /// then counted for nothing, and the one its note put behind the
    /// [`MOST`] counts as it did before where the node still keeps
    /// it. One noted by nothing is left as it is.
    pub(in crate::node) fn forget(&self, session: &str, began: Timestamp) {
        let mut returns = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(carries) = returns.get_mut(session) else {
            return;
        };
        if let Some(noted) = carries.iter().rposition(|one| *one == began) {
            carries.remove(noted);
        }
    }

    /// When an agent may next ask a carry of `session`, as from `now`,
    /// where a return of it is noted of [`MOST`] failed carries that
    /// began within [`WITHIN`] before `now`: once the earliest of
    /// those began that long ago, said as the whole minute at
    /// or after that, so an asker told a minute asks at it and is
    /// let. After a fourth such carry, as the node's own carry to
    /// ease its machine may bring one, it is the second that the wait
    /// is counted from. None where it came back from fewer, so the
    /// carry goes ahead. A carry noted as begun after `now`, as a
    /// clock set back leaves one, counts until an hour past its
    /// date, for as long as it is one of the last [`MOST`] kept of
    /// the session: kept by when it began, it is put behind those
    /// by no carry begun before it, however many are noted after.
    /// No note is let go as it goes out of the hour, so after a
    /// clock set back each is younger by as far as it went, and one
    /// that had gone out counts again where it is one of the last
    /// [`MOST`] and that puts it within the hour. Where the clock
    /// goes back so far that the wait is over a day long, the
    /// minute [`refusal`] says names no day and comes round before
    /// it ends, so an asker at it is held and told the same minute.
    /// It answers none too where the hour past the earliest, or the
    /// whole minute at or after it, is past the last [`Timestamp`]
    /// there is: the carry goes ahead.
    #[must_use]
    pub(in crate::node) fn again(&self, session: &str, now: Timestamp) -> Option<Timestamp> {
        let returns = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let noted = returns.get(session)?;
        let last = &noted[noted.len().saturating_sub(MOST)..];
        let counted = last.iter().filter(|began| within(**began, now));
        if counted.clone().count() < MOST {
            return None;
        }
        let lifts = counted.min()?.checked_add(WITHIN).ok()?;
        let to_the_minute = TimestampRound::new()
            .smallest(Unit::Minute)
            .mode(RoundMode::Ceil);
        lifts.round(to_the_minute).ok()
    }
}

/// Whether `began` is less than [`WITHIN`] before `now`, or after it.
fn within(began: Timestamp, now: Timestamp) -> bool {
    now.duration_since(began) < WITHIN
}

/// Who asks a carry the count may hold ([`refusal`]), each told in
/// words of its own, since what each may do next differs.
#[derive(Clone, Copy, Debug)]
pub(in crate::node) enum Asks {
    /// A session, as an agent, of itself.
    Own,
    /// An agent that orchestrates the session's quest, by an order.
    Order,
    /// A program on the machine that made this one, of its session.
    Program,
}

/// Why the carry `asks` of the session going by `address`, closed and
/// run again on the machine `here`, said by that name, waits until
/// `again` ([`Returns::again`]), and what its asker does: no
/// call of an agent's or a program's lifts the wait, so it asks
/// again then, and where the session must move sooner its
/// orchestrator is told. A session that asks of itself is told to
/// tell its own; who orders may have none above it and a program is
/// no session, so each of those ends on who is told by whoever
/// meets it ([`TELLS`]). The minute is said in UTC with its
/// `Z`, since a session may be read on from a machine in another
/// zone, and with no day, so a wait that ends past midnight reads
/// as an earlier time than now, and the minute of one over a day
/// long, as a clock set back may leave, comes round before it ends.
#[must_use]
pub(in crate::node) fn refusal(
    asks: Asks,
    (here, address): (&str, &str),
    again: Timestamp,
) -> String {
    let clock = again.strftime("%H:%MZ");
    let closed = format!(
        "{address} was closed and run again on {here} by {MOST} failed carries begun within \
         the hour"
    );
    match asks {
        Asks::Own => format!(
            "{closed}, so an agent's carry of it waits until {clock}: ask it again then. \
             Nothing you ask lifts that wait: where it must move sooner, tell your \
             orchestrator, as a finding"
        ),
        Asks::Order => format!(
            "{closed}, so an agent's order to carry it waits until {clock}: order it again \
             then. Nothing an agent asks lifts that wait: where it must move sooner, {TELLS}"
        ),
        Asks::Program => format!(
            "{closed}, so a program's carry of its seat waits until {clock}: ask it again \
             then. Nothing a program asks lifts that wait: where the seat must move sooner, \
             {TELLS}"
        ),
    }
}
