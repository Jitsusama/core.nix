//! Which machine a session lands on where its carry rides the word
//! of the machine it leaves.
//!
//! A worker machine takes a hypha on the own word of a worker machine
//! beside it only while it holds fewer than so many on that machine's
//! word ([`HELD_ON_ONE_WORD`]). Past that it refuses the arrival,
//! which it is asked only once the session has written its handover
//! and ended where it ran. The machine left reads nothing of what the
//! other holds, but it keeps a line of each carry it ordered. So it
//! counts, from that record alone, the hyphae it sent each machine on
//! its own word ([`Sent`]), and one function says which machine a
//! session of a hypha lands on by that count ([`lands_on`]): nothing
//! else names one for a carry that rides this machine's word.
//!
//! While the record stands the count falls only as the machine that
//! made this one says a machine was given a hypha counted. The other
//! machine holds a hypha on this one's word after the session it came
//! for has settled there, and nothing tells this machine when it lets
//! one go, so a machine that sent one machine as many as that machine
//! takes sends its next hypha to another.

use std::collections::{BTreeMap, BTreeSet};

use crate::carry::kept::Kept;
use crate::share::exchange::HELD_ON_ONE_WORD;

/// The hyphae a machine's own record says it carried to each machine
/// on its own word, by the machine each went to: a hypha counts once
/// for a machine, however many of its sessions went there.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Sent(BTreeMap<String, BTreeSet<String>>);

impl Sent {
    /// What `kept`, the carries the machine `here` keeps, says it
    /// sent on its own word: each carry from `here` that names a
    /// machine and a hypha, but one to a machine that `given` says
    /// the machine that made `here` said was given that hypha, which
    /// rides that word and none of this machine's.
    #[must_use]
    pub fn of(kept: &[Kept], here: &str, given: impl Fn(&str, &str) -> bool) -> Self {
        let mut sent = Self::default();
        for one in kept {
            let (to, hypha) = (one.said("to"), one.said("quest"));
            let names = one.said("from") == here && !to.is_empty() && !hypha.is_empty();
            if names && !given(to, hypha) {
                sent.rides(to, hypha);
            }
        }
        sent
    }

    /// Notes that `hypha` rides this machine's word to `landing`, as
    /// a carry ordered there does, or anything asked of that machine
    /// ahead of one that it holds the hypha by on the same word.
    pub fn rides(&mut self, landing: &str, hypha: &str) {
        let there = self.0.entry(landing.to_owned()).or_default();
        there.insert(hypha.to_owned());
    }

    /// How many hyphae ride this machine's word to `landing`.
    #[must_use]
    pub fn to(&self, landing: &str) -> usize {
        self.0.get(landing).map_or(0, BTreeSet::len)
    }

    /// Whether `landing` takes a session of `hypha` on this machine's
    /// word: the hypha rides there already, or fewer ride there than
    /// a machine takes on one machine's word.
    fn takes(&self, landing: &str, hypha: &str) -> bool {
        let there = self.0.get(landing);
        there.is_none_or(|there| there.contains(hypha) || there.len() < HELD_ON_ONE_WORD)
    }
}

/// Why a session lands on none of the machines handed: each holds as
/// many hyphae on this machine's word as one takes, and how many of
/// them were handed, none where no machine was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Full(pub usize);

/// The machine a session of `hypha` lands on where its carry rides
/// this machine's word: the first of `landings`, in the order handed,
/// that `sent` says the hypha rides to already, or that fewer hyphae
/// ride to than a machine takes on one machine's word
/// ([`HELD_ON_ONE_WORD`]). The naming is
/// noted in `sent`, so the next session named counts it.
///
/// # Errors
///
/// Where none of them takes one hypha more, with how many were
/// handed: the session stays, and no carry is asked of it.
pub fn lands_on<L: AsRef<str>>(
    hypha: &str,
    landings: impl IntoIterator<Item = L>,
    sent: &mut Sent,
) -> Result<String, Full> {
    let mut full = 0;
    for landing in landings {
        let landing = landing.as_ref();
        if sent.takes(landing, hypha) {
            sent.rides(landing, hypha);
            return Ok(landing.to_owned());
        }
        full += 1;
    }
    Err(Full(full))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Full, Sent, lands_on};
    use crate::carry::kept::Kept;
    use crate::share::exchange::HELD_ON_ONE_WORD;

    /// The id of the `nth` hypha of the cases.
    fn hypha(nth: usize) -> String {
        format!("QEST-20261107-H{nth:05}")
    }

    /// What a machine sent that ordered a carry of each of the first
    /// `many` hyphae to `landing` on its own word.
    fn sent(landing: &str, many: usize) -> Sent {
        let mut sent = Sent::default();
        for nth in 0..many {
            sent.rides(landing, &hypha(nth));
        }
        sent
    }

    /// The line skiff keeps of a carry of `session`, of `hypha`,
    /// `from` one machine `to` another.
    fn kept(session: &str, hypha: &str, (from, to): (&str, &str)) -> Kept {
        let at = "2026-11-07T21:00:00Z";
        Kept {
            id: format!("{session}:{at}"),
            at: at.parse().expect("a time"),
            line: json!({
                "at": at, "session": session, "quest": hypha, "from": from, "to": to,
            }),
        }
    }

    #[test]
    fn a_hypha_past_as_many_as_one_machine_takes_lands_on_the_next_machine() {
        let mut sent = sent("heron", HELD_ON_ONE_WORD - 1);
        let last = hypha(HELD_ON_ONE_WORD - 1);
        assert_eq!(
            lands_on(&last, ["heron", "tern"], &mut sent),
            Ok("heron".to_owned()),
            "the last hypha heron takes on skiff's word lands there"
        );
        assert_eq!(
            sent.to("heron"),
            HELD_ON_ONE_WORD,
            "and its naming is counted"
        );
        let next = hypha(HELD_ON_ONE_WORD);
        assert_eq!(
            lands_on(&next, ["heron", "tern"], &mut sent),
            Ok("tern".to_owned()),
            "one hypha more lands on the next machine handed, never on heron"
        );
        assert_eq!(
            (sent.to("heron"), sent.to("tern")),
            (HELD_ON_ONE_WORD, 1),
            "counted where it was named and nowhere else"
        );
    }

    #[test]
    fn a_hypha_with_no_machine_under_the_bound_lands_nowhere_and_is_counted_nowhere() {
        let mut sent = sent("heron", HELD_ON_ONE_WORD);
        let before = sent.clone();
        let next = hypha(HELD_ON_ONE_WORD);
        assert_eq!(
            lands_on(&next, ["heron"], &mut sent),
            Err(Full(1)),
            "the one machine handed takes no hypha more, so the session stays"
        );
        assert_eq!(
            lands_on(&next, ["heron"], &mut sent),
            Err(Full(1)),
            "and asked again it stays again: a naming refused opens nothing"
        );
        assert_eq!(sent, before, "a hypha named nowhere is counted nowhere");
        let none: [&str; 0] = [];
        assert_eq!(
            lands_on(&next, none, &mut sent),
            Err(Full(0)),
            "handed no machine it says so"
        );
    }

    #[test]
    fn a_hypha_that_rides_to_a_machine_already_lands_there_again_at_the_bound() {
        let mut sent = sent("heron", HELD_ON_ONE_WORD);
        assert_eq!(
            lands_on(&hypha(3), ["heron", "tern"], &mut sent),
            Ok("heron".to_owned()),
            "a second session of a hypha heron holds on skiff's word adds none"
        );
        assert_eq!(
            (sent.to("heron"), sent.to("tern")),
            (HELD_ON_ONE_WORD, 0),
            "a hypha counts once for a machine, however many of its sessions go there"
        );
    }

    #[test]
    fn what_was_sent_is_read_from_the_carries_kept_by_machine_and_hypha() {
        let (first, second, third) = (hypha(1), hypha(2), hypha(3));
        let carries = [
            kept("s1", &first, ("skiff", "heron")),
            kept("s2", &first, ("skiff", "heron")),
            kept("s3", &second, ("skiff", "heron")),
            kept("s4", &second, ("skiff", "tern")),
            kept("s5", &third, ("skiff", "heron")),
            kept("s6", &third, ("heron", "skiff")),
            kept("s7", "", ("skiff", "heron")),
            kept("s8", &third, ("skiff", "")),
        ];
        let given = |to: &str, hypha: &str| to == "heron" && hypha == third;
        let sent = Sent::of(&carries, "skiff", given);
        assert_eq!(
            (sent.to("heron"), sent.to("tern"), sent.to("skiff")),
            (2, 1, 0),
            "two sessions of one hypha count once, a carry that came here counts for no \
             machine, one that names no hypha or no machine counts nothing, and a hypha \
             the machine that made skiff said heron was given rides no word of skiff's"
        );
        let mut expected = Sent::default();
        expected.rides("heron", &first);
        expected.rides("heron", &second);
        expected.rides("tern", &second);
        assert_eq!(sent, expected, "each by the machine it went to");
    }
}
