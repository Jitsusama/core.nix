//! What a node knows of the goings elsewhere, for telling of lost
//! lanes ([`super::lost`]): the order it knew them in, and when it
//! first knew each session gone.

use std::collections::{HashMap, HashSet};

use crate::node::ended::lost::stub;
use crate::record::Session;

/// The goings elsewhere this node knows, each until [`UNLISTED_FOR`]
/// looks have lacked it: of each machine's latest going of a
/// session, the time its last word said and the look at which this
/// node first knew it gone.
///
/// It is what tells a word from before a going from one after it
/// where two machines' clocks differ. A store keeps one word of a
/// session, so a lane's word on the machine it was carried to stands
/// here only once the word of the machine it left was let go, and
/// this node knows that earlier going at an earlier look. Until 8
/// December 2026 the two words' own times were all that was read, so
/// a lane carried from a machine whose clock ran ahead and lost
/// where it landed read as carried on from there, or as moved on
/// where the older word stood again, and its starter was never told.
/// A node that first knows both goings at one look, as one just
/// started does, still has the two times alone.
///
/// The looks are counted, never timed, and a going is kept though a
/// look's list lacks it: as it landed on 8 December the order was
/// this machine's clock at each look and a going missing from one
/// look was known anew at the next, so a clock set back here, or one
/// machine's goings unread for a look, read a true carry on as from
/// before, and its starter was told of a loss where it left. Until
/// the mend after that one a going was still forgotten by this
/// machine's clock, eight days from when it was first known and
/// listed or not, so one look under a clock days ahead forgot the
/// order of them all.
#[derive(Debug, Default)]
pub(super) struct Goings {
    /// How many looks have taken goings in.
    looks: u64,
    /// By the going's machine and session: what its last word said
    /// of when, the look this node first knew it at, and the last
    /// look whose list held it, by which it is forgotten.
    known: HashMap<(String, String), (jiff::Timestamp, u64, u64)>,
}

/// How many looks may lack a going, or when a session was first
/// known gone, before it is forgotten: eight days of them at a look
/// a minute, past the week a store keeps what a session last said as
/// it went. Looks are counted, since this machine's clock may be set
/// anywhere, and none counts against what a list still holds.
const UNLISTED_FOR: u64 = 11_520;

impl Goings {
    /// Takes in `gone` as one more look: a going new to this node,
    /// or one whose machine now says another time than it did, is
    /// known from this look. One the list lacks is kept, since a
    /// list that read short lacks what still went, until
    /// [`UNLISTED_FOR`] looks have lacked it; one whose time reads as
    /// none is forgotten. A stub that went says nothing of where its
    /// session did.
    pub(super) fn take(&mut self, gone: &[Session]) {
        self.looks += 1;
        let looks = self.looks;
        for one in gone.iter().filter(|one| !stub(one)) {
            let key = (one.machine.clone(), one.id.clone());
            let Ok(said) = one.at.parse::<jiff::Timestamp>() else {
                self.known.remove(&key);
                continue;
            };
            match self.known.get_mut(&key) {
                Some((was, _, listed)) if *was == said => *listed = looks,
                _ => {
                    self.known.insert(key, (said, looks, looks));
                }
            }
        }
        self.known
            .retain(|_, (_, _, listed)| looks - *listed < UNLISTED_FOR);
    }

    /// Whether `other`, a word of the session `gone` under another
    /// machine, is from before `gone` went: no later, by its own
    /// machine's clock, than a going from that machine this node
    /// knew at an earlier look than it knew `gone`. Such a word was
    /// written before the lane stood where it went from, so it shows
    /// where the lane was, never where it went. A look's list holds
    /// one going of a machine and session, the latest, so the going
    /// known for `other`'s machine is the one `other` is a word of or
    /// a later one, and a word no later than it is no later than
    /// either.
    pub(super) fn before(&self, gone: &Session, other: &Session) -> bool {
        let known = |one: &Session| {
            let key = (one.machine.clone(), one.id.clone());
            self.known.get(&key).map(|(said, first, _)| (*said, *first))
        };
        let (Some((_, since)), Some((last, earlier))) = (known(gone), known(other)) else {
            return false;
        };
        let written = other.at.parse::<jiff::Timestamp>();
        written.is_ok_and(|written| written <= last) && earlier < since
    }
}

/// When this node first knew each session elsewhere gone, each kept
/// until [`UNLISTED_FOR`] looks have lacked it: a link says a session
/// ended and keeps what it last said, never when it took it away.
///
/// Until the mend after 8 December 2026's it was made anew from each
/// look's list. A list may read short, and a store that can't list
/// what went answers an empty one, so after one such look every
/// going of the week was first known gone at the next: settled ten
/// minutes on and within the day again, and a loss told days before
/// was told again. And a lane lost, brought back and lost again
/// between two looks kept when it first went, past the day a loss is
/// told within, so its second loss was told to nobody.
#[derive(Debug, Default)]
pub(super) struct Noticed {
    /// How many looks there have been.
    looks: u64,
    /// By the session's machine and id: when this node first knew it
    /// gone, the time its machine then said of it, as it was written,
    /// and the last look whose list held it.
    since: HashMap<(String, String), (jiff::Timestamp, String, u64)>,
    /// Those of them whose id a session listed with its presence
    /// emptied went by at the last look ([`Self::shown_again`]).
    hid: HashSet<(String, String)>,
    /// Those of them a cell here was told of
    /// ([`Self::told_hid`]).
    told: HashSet<(String, String)>,
}

impl Noticed {
    /// Knows anew, from `now`, each going whose id `hides` answers
    /// for no longer though it did at the last look: one a session
    /// listed with its presence emptied went by, and goes by no
    /// more. While such a file stands the store takes no other
    /// machine's word of the id but that of one the file says it
    /// was relayed from, so a word that the session stands
    /// elsewhere can land only once the file went: the going
    /// settles again from there, and is told within a day of it, as
    /// it was while such a file counted as the session standing.
    /// A look asks this before [`Self::since`], and says after it
    /// which goings are hid now ([`Self::hid_by`]).
    pub(super) fn shown_again(&mut self, hides: &dyn Fn(&str) -> bool, now: jiff::Timestamp) {
        let Self { since, hid, .. } = self;
        hid.retain(|key| {
            if hides(&key.1) {
                return true;
            }
            if let Some((since, _, _)) = since.get_mut(key) {
                *since = now;
            }
            false
        });
    }

    /// Keeps which of the goings known are hid at this look: each
    /// whose id `hides` answers for ([`Self::shown_again`]), but
    /// one told ([`Self::told_hid`]).
    pub(super) fn hid_by(&mut self, hides: &dyn Fn(&str) -> bool) {
        let Self {
            since, hid, told, ..
        } = self;
        told.retain(|key| since.contains_key(key));
        let hides = |key: &&(String, String)| hides(&key.1) && !told.contains(*key);
        *hid = since.keys().filter(hides).cloned().collect();
    }

    /// The going of `id` from `machine` was told to a cell here,
    /// hid then or not. Its clock is left as it is from here,
    /// whether what hides it stands, comes to stand or goes: it is
    /// told, so nothing waits to land for it, and a clock begun
    /// again would outlast the day a telling is kept and tell it
    /// twice. Until 11 December 2026 only a going hid as this was
    /// said of it was kept so, and it was said of one passed on as
    /// ended alone: one told on another word, and hid later, began
    /// its clock again.
    /// A going of that id known anew is no such going
    /// ([`Self::since`]), and one this keeps no going for is let
    /// go at the next look ([`Self::hid_by`]).
    pub(super) fn told_hid(&mut self, machine: &str, id: &str) {
        let key = (machine.to_owned(), id.to_owned());
        self.hid.remove(&key);
        self.told.insert(key);
    }

    /// Whether a cell here was told of the going of `id` from
    /// `machine` this keeps ([`Self::told_hid`]).
    pub(super) fn told(&self, machine: &str, id: &str) -> bool {
        self.told.contains(&(machine.to_owned(), id.to_owned()))
    }

    /// Each of `gone` with when this node first knew it gone: `now`
    /// for one new to it, or one whose machine says another time of
    /// it than it did, which is another going; and for one gone
    /// before its first look, when its presence was last written,
    /// else `now`. One a look's list lacks is kept, since a list that
    /// read short lacks what still went, until [`UNLISTED_FOR`] looks
    /// have lacked it. One whose session `stands` again, by its id,
    /// is forgotten and left out: a store keeps what a session last
    /// said as it went for a week, though it came back, so one that
    /// came back and went again under the same time would else be
    /// judged by when it first went.
    pub(super) fn since(
        &mut self,
        gone: Vec<Session>,
        stands: &dyn Fn(&str) -> bool,
        now: jiff::Timestamp,
    ) -> Vec<(Session, jiff::Timestamp)> {
        let first = self.looks == 0;
        self.looks += 1;
        let looks = self.looks;
        self.since.retain(|(_, id), _| !stands(id));
        let mut known = Vec::new();
        for one in gone {
            if stands(&one.id) {
                continue;
            }
            let key = (one.machine.clone(), one.id.clone());
            let since = match self.since.get_mut(&key) {
                Some((since, said, listed)) if *said == one.at => {
                    *listed = looks;
                    *since
                }
                _ => {
                    let written = one.at.parse::<jiff::Timestamp>().ok();
                    let since = written.filter(|_| first).unwrap_or(now);
                    self.told.remove(&key);
                    self.since.insert(key, (since, one.at.clone(), looks));
                    since
                }
            };
            known.push((one, since));
        }
        self.since
            .retain(|_, (_, _, listed)| looks - *listed < UNLISTED_FOR);
        known
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::Noticed;
    use crate::node::ended::tests::session;
    use crate::record::{Session, State};

    /// A time `seconds` after the tests' own.
    fn after(seconds: i64) -> jiff::Timestamp {
        jiff::Timestamp::from_second(1_795_413_600 + seconds).expect("the tests stand in this age")
    }

    /// The session `id`, ended on tern.
    fn went(id: &str) -> Session {
        session(id, "tern", State::Ended, json!({"state": "ended"}))
    }

    /// One look of `noticed` at `now` over `gone`, none of which
    /// stands again, as the look for lost lanes asks it: what is
    /// shown again, what went, then what is hid, by `hides`.
    fn look(noticed: &mut Noticed, gone: Vec<Session>, hides: bool, now: jiff::Timestamp) {
        noticed.shown_again(&|_| hides, now);
        noticed.since(gone, &|_| false, now);
        noticed.hid_by(&|_| hides);
    }

    /// When `noticed` keeps tern's going of `id` as known from.
    fn clock(noticed: &Noticed, id: &str) -> jiff::Timestamp {
        noticed.since[&("tern".to_owned(), id.to_owned())].0
    }

    /// Whether `noticed` keeps tern's going of `id` as told.
    fn told(noticed: &Noticed, id: &str) -> bool {
        noticed.told.contains(&("tern".to_owned(), id.to_owned()))
    }

    #[test]
    fn a_going_told_while_hid_keeps_its_clock_when_shown_again() {
        let gone = || vec![went("0p01"), went("0p02")];
        let mut noticed = Noticed::default();
        look(&mut noticed, gone(), true, after(0));
        let first = clock(&noticed, "0p01");
        noticed.told_hid("tern", "0p01");
        // A look under the file still, at which nothing marks the
        // going told: what was told must stay out of what is hid.
        look(&mut noticed, gone(), true, after(60));
        look(&mut noticed, gone(), false, after(120));
        assert_eq!(
            clock(&noticed, "0p01"),
            first,
            "a going passed on while hid began a clock again"
        );
        assert_eq!(
            clock(&noticed, "0p02"),
            after(120),
            "a going hid and told to nobody kept its clock when shown"
        );
    }

    #[test]
    fn a_going_known_anew_after_it_was_told_is_hid_as_any() {
        let mut noticed = Noticed::default();
        look(&mut noticed, vec![went("0p01")], true, after(0));
        noticed.told_hid("tern", "0p01");
        assert!(
            told(&noticed, "0p01"),
            "passed on while hid, it is kept told"
        );
        // Its machine says another time of it: another going.
        let mut again = went("0p01");
        again.at = after(30).to_string();
        look(&mut noticed, vec![again.clone()], true, after(60));
        assert_eq!(clock(&noticed, "0p01"), after(60));
        look(&mut noticed, vec![again], false, after(120));
        assert_eq!(
            clock(&noticed, "0p01"),
            after(120),
            "a going known anew was kept as the one told before it"
        );
    }

    #[test]
    fn a_going_forgotten_is_kept_as_told_no_longer() {
        let mut noticed = Noticed::default();
        look(&mut noticed, vec![went("0p01")], true, after(0));
        noticed.told_hid("tern", "0p01");
        assert!(
            told(&noticed, "0p01"),
            "passed on while hid, it is kept told"
        );
        // Its session stands again, so its going is forgotten.
        noticed.shown_again(&|_| true, after(60));
        noticed.since(Vec::new(), &|_| true, after(60));
        noticed.hid_by(&|_| true);
        assert!(noticed.told.is_empty(), "{:?}", noticed.told);
    }
    // Our council on these cases (000278, 10 December 2026): each
    // looked once more under the file after the telling, so none
    // held that the telling itself takes the going out of those
    // hid. The file may go by the very next look.
    #[test]
    fn a_going_told_while_hid_keeps_its_clock_though_shown_at_the_next_look() {
        let mut noticed = Noticed::default();
        look(&mut noticed, vec![went("0p01")], true, after(0));
        let first = clock(&noticed, "0p01");
        noticed.told_hid("tern", "0p01");
        look(&mut noticed, vec![went("0p01")], false, after(60));
        assert_eq!(
            clock(&noticed, "0p01"),
            first,
            "a going passed on while hid began a clock again"
        );
    }

    // Our councils on these cases (000276 and 000279, 10 December
    // 2026): a case here held that a going marked with no file
    // going by its id is kept as told by nothing, and that its
    // clock begins again once a file that came to go by its id
    // later went. A going told so, and passed on no more under the
    // file, was then known anew and told a second time, a telling
    // being kept a day. A going told is kept so whether or not a
    // file hid it then.
    #[test]
    fn a_going_told_before_a_file_hid_it_keeps_its_clock_when_shown_again() {
        let mut noticed = Noticed::default();
        look(&mut noticed, vec![went("0p01")], false, after(0));
        let first = clock(&noticed, "0p01");
        noticed.told_hid("tern", "0p01");
        assert!(told(&noticed, "0p01"), "told, it is kept so");
        look(&mut noticed, vec![went("0p01")], true, after(60));
        look(&mut noticed, vec![went("0p01")], false, after(120));
        assert_eq!(
            clock(&noticed, "0p01"),
            first,
            "a going told before a file hid it began a clock again"
        );
    }
}
