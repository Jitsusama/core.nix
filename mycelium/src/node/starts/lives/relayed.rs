//! How the holds a machine's relayed starts began ended, as the book
//! says them to that machine and is told them of another.
//!
//! A start relayed here from another machine began its hold here, so
//! this book alone is told how that hold ended ([`super::ended`]).
//! The node that relayed the start counted it and keeps its line, and
//! reads nothing of this book. So this book says the ends of the
//! holds one machine's relayed starts began here to the end of the
//! link with that machine ([`Starts::relayed_ended`]), and that
//! machine's book is told them and keeps each by the start it
//! counted ([`Starts::ended_from`]).
//!
//! What is said is read of the newest start of each hold on this
//! machine, as an end is kept. It is said whole each time it is
//! asked, the newest starts first and no more than the wire's bound
//! ([`MOST`]), with how many more stand unsaid: the book keeps no
//! word of what it said before, and a book told an end it keeps
//! already changes nothing.

use std::collections::BTreeMap;

use super::ended::{Ended, takes};
use super::landed;
use crate::node::starts::{Kept, Starts};
use crate::wire::relayed_ended::{Answered, HoldEnded, MOST};

impl Starts {
    /// What the book says of the holds on `here` whose newest start
    /// `from` relayed: how each that says an end ended, the newest
    /// start first and [`MOST`] at the most, with how many more say
    /// one; and how many say none yet and are named by no session,
    /// with when the newest of those was asked. A hold a session
    /// named is told of by that session's own end, and counts as
    /// neither, and so does one whose start the book refused.
    #[must_use]
    pub(in crate::node) fn relayed_ended(&self, here: &str, from: &str) -> Answered {
        let book = self.lock();
        let mut newest: BTreeMap<&str, &Kept> = BTreeMap::new();
        for start in book.lines() {
            if let Some((_, held)) = landed(start).filter(|(on, _)| *on == here) {
                newest.insert(held, start);
            }
        }
        let relayed = |start: &Kept| start.relayed_from.as_deref() == Some(from);
        let mut ended = Vec::new();
        let (mut unsettled, mut at) = (0_u64, None);
        for (held, start) in newest.into_iter().filter(|(_, start)| relayed(start)) {
            if let Some(Ended {
                after_ms,
                exit,
                signal,
            }) = start.ended
            {
                let held = held.to_owned();
                ended.push((
                    start.at,
                    HoldEnded {
                        held,
                        after_ms,
                        exit,
                        signal,
                    },
                ));
            } else if takes(start) {
                unsettled += 1;
                at = at.max(Some(start.at));
            }
        }
        ended.sort_by(|(one, _), (other, _)| other.cmp(one));
        let cut = ended.len().saturating_sub(MOST) as u64;
        ended.truncate(MOST);
        Answered {
            ended: ended.into_iter().map(|(_, one)| one).collect(),
            cut: Some(cut).filter(|cut| *cut > 0),
            unsettled,
            at,
        }
    }

    /// Tells the book how holds on `from` ended, as that machine's
    /// node said them: each is kept as an end of one of this node's
    /// own holds is ([`Starts::ended`]), on the newest start the book
    /// holds of that hold on `from`, where that start keeps no
    /// session and says no end yet. None is held for a start still
    /// landing, as an end of this node's own hold is: what a machine
    /// says is said whole each time, so an end told before its start
    /// landed is told again. How many starts say an end from now,
    /// and how many of those the book's file took no line of.
    pub(in crate::node) fn ended_from(&self, from: &str, ended: &[HoldEnded]) -> (usize, usize) {
        let mut book = self.lock();
        let (mut kept, mut unwritten) = (0, 0);
        for one in ended {
            let hold = (from.to_owned(), one.held.clone());
            let ended = Ended {
                after_ms: one.after_ms,
                exit: one.exit,
                signal: one.signal,
            };
            if let Some(written) = self.says_ended(&mut book, hold, ended) {
                kept += 1;
                unwritten += usize::from(!written);
            }
        }
        (kept, unwritten)
    }
}
