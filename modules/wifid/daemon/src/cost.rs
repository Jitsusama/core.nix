//! What each change of access point made during a call cost: how long the
//! card's traffic stopped for it. wifid keeps a card on its point through
//! a call unless its link fades (calling.rs), but a card still changes
//! point then, and without the time each change took, whether roaming
//! costs a call nothing can't be judged.
//!
//! A card changes point in five ways, each heard so:
//!
//! - wifid's chooser moves it, for how its point carried (moves.rs), and
//! - a card on a call gives way from a fading link (fading.rs): both ask
//!   the main loop to move the card (`Ask::Roam`), saying which they are.
//! - Joel moves it from the launcher, or joins a network there (acts.rs),
//!   each asked of the main loop as well. A network he leaves or forgets
//!   is no change of point: the card goes off the air as he asked, with
//!   no point to reach (`Costs::left`). Nor is the radio going off, by
//!   the launcher, a switch or a key (`Costs::radio_off`).
//! - Its access point asks it to, by a BSS transition request, which
//!   wpa_supplicant heeds itself or wifid heeds by a move of its own
//!   (transition.rs), heard as `BSSTransitionRequested`.
//! - wpa_supplicant moves it on its own, heard only as the card's steps
//!   and the point it's at (`Air::card_changed`).
//!
//! Each of the first four marks the card's next change with its way for
//! `MARKED`, and a change no mark names is wpa_supplicant's own. wifid's
//! own asks are marked before they go, as the card can leave its point
//! before the ask returns, and the mark is taken back where the ask is
//! refused (`Costs::unasked`), putting back the one it replaced, so it
//! names no change it didn't ask for. A point's ask is marked as it's
//! heard, heeded or not. A mark is taken only by the change it names: a
//! landing that changes nothing, as a rekey's, leaves it waiting.
//!
//! A change runs from the card's first step off its point
//! (`arrive::has_left`), as wpa_supplicant says it, to its join landing,
//! on the clock arrive.rs times a move's time off the air by. One
//! wpa_supplicant says as done at once, a new point with no step between,
//! is timed from the ask where wifid asked it, and otherwise not at all.
//! A card that leaves its point and joins it again on its own hasn't
//! changed point, so only one marked says it came back.
//!
//! Only a change begun while a call is on is said, once, at info level,
//! in the journal. One that hasn't landed when the call ends says so with
//! how long it had been gone then, and one not landed `GIVES_UP` after it
//! left, or whose card goes, is said not to have landed and followed no
//! further. That's judged as wpa_supplicant next says anything, so the
//! line can come a little after the call ends or the time runs out, but
//! says how long it had been gone at that moment.
//!
//! Long because its cases, over half of it, stay beside the private
//! steps they prove, as every module in wifid keeps them.

use std::collections::{HashMap, HashSet};

use tokio::sync::watch;
use tokio::time::{Duration, Instant};

use crate::arrive;
use crate::calling::Calling;

/// How long a mark names the card's next change. wifid's own move leaves
/// within a second of its ask, or once a look it waits on ends, which it
/// gives 8 s (arrive.rs); wpa_supplicant heeds a transition request as
/// soon as it's said.
const MARKED: Duration = Duration::from_secs(10);

/// How long a change is followed before it's said not to have landed. A
/// failed move took 18 s to land somewhere (2026-11-16), and arrive.rs
/// follows a move as long.
const GIVES_UP: Duration = Duration::from_secs(30);

/// How long before the kernel says the radio went off a card's first step
/// off its point is still the radio's. Both come from one switch, said on
/// two sockets one loop reads, so they're expected well inside it.
const RADIO_SAID: Duration = Duration::from_secs(2);

/// Which way a card came to change access point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// wifid's chooser moved it, for how its point carried.
    Chosen,
    /// It gave way from a fading link during a call.
    Fading,
    /// Joel moved it, or joined a network, from the launcher.
    Joel,
    /// Its access point asked it to move, by a BSS transition request.
    Steered,
    /// wpa_supplicant moved it on its own.
    Own,
}

impl Way {
    /// What the journal says of it, after the change itself.
    fn said(self) -> &'static str {
        match self {
            Way::Chosen => "as wifid chose",
            Way::Fading => "giving way from a fading link",
            Way::Joel => "as Joel asked",
            Way::Steered => "as its access point asked",
            Way::Own => "on wpa_supplicant's own",
        }
    }
}

/// How long a card's traffic stopped for a change that landed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gap {
    /// From its first step off its point to its join landing.
    Off(Duration),
    /// From wifid's ask to its landing, no step between heard: it was off
    /// the air no longer.
    AtMost(Duration),
    /// Not known: wpa_supplicant said it there at once, and nobody asked.
    Unseen,
}

/// How a change during a call ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// It landed on `to`, or on a point wifid can't name where that's
    /// `None`, its traffic stopped for `gap`.
    Landed { to: Option<String>, gap: Gap },
    /// It hadn't landed when the call ended, gone so long by then.
    CallEnded { gone: Duration },
    /// It hadn't landed when wifid stopped following it, gone so long by
    /// then.
    GaveUp { gone: Duration },
}

/// A change of access point a card made during a call, and what it cost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub card: String,
    /// The point it left, as 02:00:00:00:01:00.
    pub from: String,
    pub way: Way,
    pub end: End,
}

impl Moved {
    /// The journal's line for it.
    pub fn said(&self) -> String {
        let Moved {
            card,
            from,
            way,
            end,
        } = self;
        let way = way.said();
        match end {
            End::Landed { to, gap } => {
                let gap = match gap {
                    Gap::Off(off) => format!("off the air {} ms", off.as_millis()),
                    Gap::AtMost(off) => format!(
                        "off the air at most the {} ms since it was asked, as no step between \
                         was heard",
                        off.as_millis()
                    ),
                    Gap::Unseen => {
                        "its time off the air unseen, as wpa_supplicant said it there at once"
                            .to_owned()
                    }
                };
                match to {
                    Some(to) if to.eq_ignore_ascii_case(from) => {
                        format!("{card} left {from} during a call, {way}, and came back, {gap}")
                    }
                    Some(to) => {
                        format!("{card} moved from {from} to {to} during a call, {way}, {gap}")
                    }
                    None => format!(
                        "{card} moved from {from} to an access point wifid can't name during a \
                         call, {way}, {gap}"
                    ),
                }
            }
            End::CallEnded { gone } => format!(
                "{card} left {from} during a call, {way}, and hadn't landed when the call ended, \
                 {} ms later",
                gone.as_millis()
            ),
            End::GaveUp { gone } => format!(
                "{card} left {from} during a call, {way}, and hadn't landed when wifid stopped \
                 following it, {} ms later",
                gone.as_millis()
            ),
        }
    }
}

/// A card's change under way: the point it left, which way, when it left
/// it, and whether a call was on then.
struct Away {
    from: String,
    way: Way,
    left: Instant,
    in_call: bool,
}

impl Away {
    /// How the change ends where it hasn't landed by `now`, as `call`
    /// stands: the call over first, or followed too long, whichever came
    /// first.
    fn unlanded(&self, call: &Calling, now: Instant) -> Option<End> {
        let gone = |at: Instant| at.saturating_duration_since(self.left);
        let ended = if call.on(now) {
            None
        } else {
            Some(call.ended(now).unwrap_or(now))
        };
        if let Some(ended) = ended.filter(|ended| gone(*ended) <= GIVES_UP) {
            return Some(End::CallEnded { gone: gone(ended) });
        }
        (gone(now) > GIVES_UP).then_some(End::GaveUp { gone: GIVES_UP })
    }

    fn into_moved(self, card: &str, end: End) -> Moved {
        Moved {
            card: card.to_owned(),
            from: self.from,
            way: self.way,
            end,
        }
    }
}

/// The way a card's next change was asked, when, and the way and time of
/// the mark it replaced, put back where this one's ask is refused. The
/// main loop takes asks one at a time, each refused or not before the
/// next, so only the last mark's own can need putting back, and a mark
/// keeps no more than that one: asks without number grow nothing.
struct Mark {
    way: Way,
    at: Instant,
    before: Option<(Way, Instant)>,
}

/// A card Joel is taking off the air: when he asked, and the mark its
/// leave set aside, put back where the card won't go.
struct Off {
    at: Instant,
    held: Option<Mark>,
}

/// Each card's change under way, the way its next is marked, and the
/// point it last landed on, by the card's name.
pub struct Costs {
    /// Whether Joel's on a call, as his session says.
    calling: watch::Receiver<Calling>,
    marked: HashMap<String, Mark>,
    away: HashMap<String, Away>,
    on: HashMap<String, String>,
    /// The cards Joel is taking off the air, from when he asked, whose
    /// first step off their point begins no change. One that takes no
    /// step within `GIVES_UP`, as one already off, is let go.
    off: HashMap<String, Off>,
    /// The cards that went off the air as Joel asked, whose steps begin
    /// no change until they next land.
    dropped: HashSet<String>,
}

impl Costs {
    pub fn new(calling: watch::Receiver<Calling>) -> Costs {
        Costs {
            calling,
            marked: HashMap::new(),
            away: HashMap::new(),
            on: HashMap::new(),
            off: HashMap::new(),
            dropped: HashSet::new(),
        }
    }

    /// Takes in that the card was asked to change point this way at `now`,
    /// so a change it begins within `MARKED` is taken as this one.
    pub fn asked(&mut self, card: &str, way: Way, now: Instant) {
        let before = self
            .marked
            .remove(card)
            .filter(|mark| now.saturating_duration_since(mark.at) <= MARKED)
            .map(|mark| (mark.way, mark.at));
        let mark = Mark {
            way,
            at: now,
            before,
        };
        self.marked.insert(card.to_owned(), mark);
    }

    /// Takes back the mark `asked` made at `at`, as its ask was refused,
    /// putting back the mark it replaced, and leaving a newer mark as it
    /// is.
    pub fn unasked(&mut self, card: &str, at: Instant) {
        if self.marked.get(card).is_none_or(|mark| mark.at != at) {
            return;
        }
        let before = self.marked.remove(card).and_then(|mark| mark.before);
        if let Some((way, at)) = before {
            let mark = Mark {
                way,
                at,
                before: None,
            };
            self.marked.insert(card.to_owned(), mark);
        }
    }

    /// Takes in that Joel is taking the card off the air at `now`, before
    /// it's asked to go: its first step off its point, and its next
    /// landing, are no change of point, as it went off the air as he
    /// asked. A change already under way runs on, as it began before, and
    /// a card already off the air stays so. The card's mark is set aside,
    /// as the leave ends the join or move it names.
    pub fn left(&mut self, card: &str, now: Instant) {
        if self.dropped.contains(card) {
            return;
        }
        let held = self
            .marked
            .remove(card)
            .or_else(|| self.off.remove(card).and_then(|off| off.held));
        self.off.insert(card.to_owned(), Off { at: now, held });
    }

    /// Takes back `left`, as the card wouldn't go, so its next change of
    /// point is one again, named by the mark the leave set aside.
    pub fn unleft(&mut self, card: &str) {
        if let Some(Off {
            held: Some(mark), ..
        }) = self.off.remove(card)
        {
            self.marked.insert(card.to_owned(), mark);
        }
    }

    /// Takes in that the radio went off at `now`, by Joel's switch, key or
    /// launcher: each card, those named and those Costs has seen, goes off
    /// the air as he asked, and its steps begin no change until it next
    /// lands. The kernel's word of the switch can come after
    /// wpa_supplicant's of the card's first step off, so a change begun
    /// within `RADIO_SAID` is the radio's, said by nobody. One begun
    /// earlier during a call was off the air before the radio, so it's
    /// said as never landed, as a card going says it.
    pub fn radio_off(&mut self, named: Vec<String>, now: Instant) -> Vec<Moved> {
        let mut cards: HashSet<String> = named.into_iter().collect();
        cards.extend(self.on.keys().chain(self.off.keys()).cloned());
        let call = *self.calling.borrow();
        let mut said: Vec<Moved> = self
            .away
            .drain()
            .filter_map(|(card, away)| {
                let gone = now.saturating_duration_since(away.left);
                let said = away.in_call && gone > RADIO_SAID;
                let end = away.unlanded(&call, now).unwrap_or(End::GaveUp { gone });
                let moved = said.then(|| away.into_moved(&card, end));
                cards.insert(card);
                moved
            })
            .collect();
        self.marked.clear();
        self.off.clear();
        self.dropped.extend(cards);
        said.sort_by(|one, other| one.card.cmp(&other.card));
        said
    }

    /// The way the card's change begun at `now` was marked, and when, if
    /// one was within `MARKED`, taking the mark.
    fn mark(&mut self, card: &str, now: Instant) -> Option<(Way, Instant)> {
        self.marked
            .remove(card)
            .filter(|mark| now.saturating_duration_since(mark.at) <= MARKED)
            .map(|mark| (mark.way, mark.at))
    }

    /// Takes in the step wpa_supplicant newly says the card is at, `at`
    /// the point the card was last said at where wifid hears it. A first
    /// step off its point begins a change from the point it last landed
    /// on, or from `at` for one wifid hasn't seen land since it started.
    pub fn stepped(&mut self, card: &str, step: &str, at: Option<&str>, now: Instant) {
        if !arrive::has_left(step) || self.away.contains_key(card) || self.dropped.contains(card) {
            return;
        }
        if self.off.remove(card).is_some() {
            self.dropped.insert(card.to_owned());
            return;
        }
        let from = self.on.get(card).map(String::as_str).or(at);
        let Some(from) = from.map(str::to_owned) else {
            return;
        };
        let way = self.mark(card, now).map_or(Way::Own, |(way, _)| way);
        let in_call = self.calling.borrow().on(now);
        let away = Away {
            from,
            way,
            left: now,
            in_call,
        };
        self.away.insert(card.to_owned(), away);
    }

    /// Takes in the card's join landing at `now` on `to`, or a point wifid
    /// can't name, and says the change it ends where one was begun during
    /// a call. One with no step off its point heard, a new point said at
    /// once, is a change only where it's another point than the last, and
    /// only that takes the card's mark.
    pub fn landed(&mut self, card: &str, to: Option<&str>, now: Instant) -> Option<Moved> {
        let was_dropped = self.dropped.remove(card);
        let before = match to {
            Some(to) => self.on.insert(card.to_owned(), to.to_owned()),
            None => self.on.remove(card),
        };
        let call = *self.calling.borrow();
        if let Some(away) = self.away.remove(card) {
            if !away.in_call {
                return None;
            }
            if let Some(end) = away.unlanded(&call, now) {
                return Some(away.into_moved(card, end));
            }
            let back = to.is_some_and(|to| to.eq_ignore_ascii_case(&away.from));
            if back && away.way == Way::Own {
                return None;
            }
            let gap = Gap::Off(now.saturating_duration_since(away.left));
            let to = to.map(str::to_owned);
            return Some(away.into_moved(card, End::Landed { to, gap }));
        }
        // A card Joel took off the air went as he asked, so where it lands
        // next is no change from the point it left. One landing before it
        // went, as a try under way does, is going still. Either ends the
        // join a mark names, as the one Joel asked after leaving.
        if was_dropped || self.off.contains_key(card) {
            self.marked.remove(card);
            return None;
        }
        let (from, to) = (before?, to?);
        if from.eq_ignore_ascii_case(to) || !call.on(now) {
            return None;
        }
        let (way, gap) = match self.mark(card, now) {
            Some((way, at)) => (way, Gap::AtMost(now.saturating_duration_since(at))),
            None => (Way::Own, Gap::Unseen),
        };
        let to = Some(to.to_owned());
        Some(Moved {
            card: card.to_owned(),
            from,
            way,
            end: End::Landed { to, gap },
        })
    }

    /// Says each change begun during a call that hasn't landed by `now`
    /// and won't be followed further, as its call ended or it's been gone
    /// longer than `GIVES_UP`, and forgets it, with where its card last
    /// landed, so its landing later isn't taken as a change of its own. A
    /// change begun outside a call is forgotten so, said by nobody.
    pub fn lapsed(&mut self, now: Instant) -> Vec<Moved> {
        let call = *self.calling.borrow();
        let ended: Vec<(String, Option<End>)> = self
            .away
            .iter()
            .filter_map(|(card, away)| {
                if away.in_call {
                    let end = away.unlanded(&call, now)?;
                    Some((card.clone(), Some(end)))
                } else {
                    let lapsed = now.saturating_duration_since(away.left) > GIVES_UP;
                    lapsed.then(|| (card.clone(), None))
                }
            })
            .collect();
        self.marked
            .retain(|_, mark| now.saturating_duration_since(mark.at) <= MARKED);
        self.off
            .retain(|_, off| now.saturating_duration_since(off.at) <= GIVES_UP);
        let mut said: Vec<Moved> = ended
            .into_iter()
            .filter_map(|(card, end)| {
                self.on.remove(&card);
                let away = self.away.remove(&card)?;
                Some(away.into_moved(&card, end?))
            })
            .collect();
        said.sort_by(|one, other| one.card.cmp(&other.card));
        said
    }

    /// Forgets the card, gone at `now`, saying a change it was on during a
    /// call as one that never landed.
    pub fn forget(&mut self, card: &str, now: Instant) -> Option<Moved> {
        self.marked.remove(card);
        self.on.remove(card);
        self.off.remove(card);
        self.dropped.remove(card);
        let away = self.away.remove(card).filter(|away| away.in_call)?;
        let call = *self.calling.borrow();
        let gone = now.saturating_duration_since(away.left);
        let end = away.unlanded(&call, now).unwrap_or(End::GaveUp { gone });
        Some(away.into_moved(card, end))
    }
}

/// Says each change in the journal.
pub fn told(moved: impl IntoIterator<Item = Moved>) {
    for moved in moved {
        println!("<6>{}", moved.said());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESK: &str = "02:00:00:00:a4:00";
    const HALL: &str = "02:00:00:00:a6:00";

    fn ms(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    /// Costs on a card landed on the desk, and what tells them of calls.
    fn on_the_desk(now: Instant) -> (Costs, watch::Sender<Calling>) {
        let (calling, heard) = watch::channel(Calling::default());
        let mut costs = Costs::new(heard);
        assert_eq!(
            costs.landed("wlan0", Some(DESK), now),
            None,
            "a first landing is no change"
        );
        (costs, calling)
    }

    /// Says a call is on, or over, at `now`.
    fn call(calling: &watch::Sender<Calling>, on: bool, now: Instant) {
        calling.send_modify(|calling| {
            calling.told(on, now);
        });
    }

    /// Moves the card from the desk to the hall, asked this way at `now`
    /// where it was, leaving 50 ms later and landing 90 ms after that, the
    /// steps of the move at 17:29:51 on 19 Nov 2026.
    fn moved(costs: &mut Costs, way: Option<Way>, now: Instant) -> Option<Moved> {
        if let Some(way) = way {
            costs.asked("wlan0", way, now);
        }
        for (at, step) in [
            (50, "authenticating"),
            (62, "associating"),
            (72, "associated"),
        ] {
            costs.stepped("wlan0", step, Some(DESK), now + ms(at));
        }
        costs.stepped("wlan0", "4way_handshake", Some(HALL), now + ms(127));
        costs.landed("wlan0", Some(HALL), now + ms(140))
    }

    /// The move from the desk to the hall, made this way, as it landed.
    fn landed(way: Way, gap: Gap) -> Moved {
        Moved {
            card: "wlan0".into(),
            from: DESK.into(),
            way,
            end: End::Landed {
                to: Some(HALL.into()),
                gap,
            },
        }
    }

    #[test]
    fn each_way_a_card_moves_during_a_call_is_said_with_its_time_off_the_air() {
        let ways = [
            (Some(Way::Chosen), Way::Chosen),
            (Some(Way::Fading), Way::Fading),
            (Some(Way::Joel), Way::Joel),
            (Some(Way::Steered), Way::Steered),
            (None, Way::Own),
        ];
        for (asked, way) in ways {
            let now = Instant::now();
            let (mut costs, calling) = on_the_desk(now);
            call(&calling, true, now);

            assert_eq!(
                moved(&mut costs, asked, now),
                Some(landed(way, Gap::Off(ms(90)))),
                "a move {} wasn't timed from its first step away to its landing",
                way.said()
            );
        }
    }

    #[test]
    fn each_way_reads_in_the_journal_with_both_points_and_its_gap() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);

        let said = moved(&mut costs, Some(Way::Fading), now).map(|moved| moved.said());

        assert_eq!(
            said.as_deref(),
            Some(
                "wlan0 moved from 02:00:00:00:a4:00 to 02:00:00:00:a6:00 during a call, giving \
                 way from a fading link, off the air 90 ms"
            ),
            "the line names the card, both points, the way and the gap"
        );
    }

    #[test]
    fn a_move_with_no_call_on_says_nothing() {
        let now = Instant::now();
        let (mut costs, _calling) = on_the_desk(now);

        assert_eq!(
            moved(&mut costs, Some(Way::Chosen), now),
            None,
            "no call was ever on"
        );
        assert_eq!(
            costs.landed("wlan0", Some(DESK), now + ms(500)),
            None,
            "a new point said at once with no call on"
        );
        costs.stepped("wlan0", "scanning", Some(DESK), now + ms(600));
        assert_eq!(
            costs.lapsed(now + GIVES_UP * 2),
            [],
            "one never landed with no call on"
        );
    }

    #[test]
    fn a_move_once_the_call_is_over_says_nothing() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        call(&calling, false, now + ms(1));

        assert_eq!(
            moved(&mut costs, None, now + ms(10)),
            None,
            "the call was over"
        );
    }

    #[test]
    fn a_move_begun_before_a_call_isn_t_the_call_s() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        costs.stepped("wlan0", "associating", Some(DESK), now);
        call(&calling, true, now + ms(5));

        assert_eq!(
            costs.landed("wlan0", Some(HALL), now + ms(40)),
            None,
            "a move begun with no call on was said as the call's"
        );
    }

    #[test]
    fn a_call_lapsing_mid_move_says_once_how_long_the_card_had_been_gone_then() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        // Said on once, 50 ms short of its lapse as the card leaves.
        call(&calling, true, now);
        let leaves = now + crate::calling::LAPSE - ms(50);
        costs.stepped("wlan0", "scanning", Some(DESK), leaves);
        let unlanded = Some(Moved {
            card: "wlan0".into(),
            from: DESK.into(),
            way: Way::Own,
            end: End::CallEnded { gone: ms(50) },
        });

        assert_eq!(costs.lapsed(leaves + ms(40)), [], "the call is still on");
        assert_eq!(
            costs.lapsed(leaves + ms(900)),
            unlanded.into_iter().collect::<Vec<_>>(),
            "gone 50 ms as the call lapsed"
        );
        assert_eq!(
            costs.landed("wlan0", Some(HALL), leaves + ms(1000)),
            None,
            "a change said once is said again as it lands"
        );
    }

    #[test]
    fn a_move_landing_after_its_call_ended_says_it_hadn_t_landed_in_the_call() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.stepped("wlan0", "associating", Some(DESK), now + ms(10));
        call(&calling, false, now + ms(30));

        let said = costs.landed("wlan0", Some(HALL), now + ms(80));

        assert_eq!(
            said.map(|moved| moved.said()).as_deref(),
            Some(
                "wlan0 left 02:00:00:00:a4:00 during a call, on wpa_supplicant's own, and \
                 hadn't landed when the call ended, 20 ms later"
            ),
            "timed to the call's end, not its landing"
        );
    }

    #[test]
    fn a_move_lands_in_its_last_moment_and_is_given_up_a_moment_later() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.stepped("wlan0", "associating", Some(DESK), now);

        assert_eq!(
            costs.lapsed(now + GIVES_UP),
            [],
            "followed to its last moment"
        );
        assert_eq!(
            costs.landed("wlan0", Some(HALL), now + GIVES_UP),
            Some(landed(Way::Own, Gap::Off(GIVES_UP))),
            "a landing in its last moment is a landing"
        );

        costs.stepped("wlan0", "associating", Some(HALL), now + GIVES_UP);
        let gave_up = Moved {
            card: "wlan0".into(),
            from: HALL.into(),
            way: Way::Own,
            end: End::GaveUp { gone: GIVES_UP },
        };

        assert_eq!(
            costs.lapsed(now + GIVES_UP * 2 + ms(1)),
            [gave_up],
            "a moment past it, it's said once never to have landed"
        );
        assert_eq!(
            costs.landed("wlan0", Some(DESK), now + GIVES_UP * 3),
            None,
            "landing after it was given up, it's no change of its own"
        );
    }

    #[test]
    fn a_move_landing_the_moment_it_left_is_no_time_off_the_air() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.stepped("wlan0", "associated", Some(DESK), now);

        assert_eq!(
            costs.landed("wlan0", Some(HALL), now),
            Some(landed(Way::Own, Gap::Off(Duration::ZERO))),
            "landing as it left"
        );
    }

    #[test]
    fn a_new_point_said_at_once_is_timed_from_its_ask_or_not_at_all() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.asked("wlan0", Way::Chosen, now);

        assert_eq!(
            costs.landed("wlan0", Some(HALL), now + ms(120)),
            Some(landed(Way::Chosen, Gap::AtMost(ms(120)))),
            "an asked move said as done is timed from the ask"
        );
        let unseen = Some(Moved {
            card: "wlan0".into(),
            from: HALL.into(),
            way: Way::Own,
            end: End::Landed {
                to: Some(DESK.into()),
                gap: Gap::Unseen,
            },
        });
        assert_eq!(
            costs.landed("wlan0", Some(DESK), now + ms(500)),
            unseen,
            "one nobody asked is said with its gap unseen"
        );
        assert_eq!(
            costs.landed("wlan0", Some("02:00:00:00:A4:00"), now + ms(600)),
            None,
            "the same point said again is no change"
        );
    }

    #[test]
    fn a_mark_names_only_a_change_begun_soon_after_it() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.asked("wlan0", Way::Steered, now);

        // Its first step comes 50 ms in, as the mark's time runs out.
        assert_eq!(
            moved(&mut costs, None, now + MARKED - ms(50)),
            Some(landed(Way::Steered, Gap::Off(ms(90)))),
            "a change begun in time is the mark's, though it lands after"
        );
        let marked = now + ms(20_000);
        costs.asked("wlan0", Way::Chosen, marked);
        costs.stepped("wlan0", "associating", Some(HALL), marked + MARKED + ms(1));

        assert_eq!(
            costs
                .landed("wlan0", Some(DESK), marked + MARKED + ms(31))
                .map(|moved| moved.way),
            Some(Way::Own),
            "a mark past its time names nothing"
        );
    }

    #[test]
    fn a_card_falling_off_and_back_on_its_own_point_changed_nothing() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.stepped("wlan0", "disconnected", Some(DESK), now);

        assert_eq!(
            costs.landed("wlan0", Some(DESK), now + ms(800)),
            None,
            "a card rejoining its own point on its own was said to change point"
        );
    }

    #[test]
    fn a_move_that_missed_and_went_back_says_it_came_back() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.asked("wlan0", Way::Chosen, now);
        costs.stepped("wlan0", "associating", Some(DESK), now + ms(20));
        costs.stepped("wlan0", "disconnected", Some(HALL), now + ms(60));

        let said = costs.landed("wlan0", Some(DESK), now + ms(1300));

        assert_eq!(
            said.map(|moved| moved.said()).as_deref(),
            Some(
                "wlan0 left 02:00:00:00:a4:00 during a call, as wifid chose, and came back, \
                 off the air 1280 ms"
            ),
            "a move sent back to its point cost the call all the same"
        );
    }

    #[test]
    fn a_card_off_no_point_begins_no_change() {
        let now = Instant::now();
        let (calling, heard) = watch::channel(Calling::default());
        let mut costs = Costs::new(heard);
        call(&calling, true, now);
        costs.stepped("wlan0", "associating", None, now);

        assert_eq!(
            costs.landed("wlan0", Some(DESK), now + ms(90)),
            None,
            "a join from no point was said as a change"
        );
    }

    #[test]
    fn a_card_going_mid_move_says_it_never_landed() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.stepped("wlan0", "associating", Some(DESK), now);

        assert_eq!(
            costs.forget("wlan0", now + ms(400)).map(|moved| moved.end),
            Some(End::GaveUp { gone: ms(400) }),
            "gone 400 ms as its card went"
        );
        assert_eq!(costs.forget("wlan0", now + ms(500)), None, "said once");
        assert_eq!(
            costs.landed("wlan0", Some(HALL), now + ms(600)),
            None,
            "a card come back has no point to have changed from"
        );
    }

    #[test]
    fn a_landing_on_a_point_wifid_can_t_name_says_so() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.stepped("wlan0", "associating", Some(DESK), now);

        let said = costs.landed("wlan0", None, now + ms(70));

        assert_eq!(
            said.map(|moved| moved.said()).as_deref(),
            Some(
                "wlan0 moved from 02:00:00:00:a4:00 to an access point wifid can't name during a \
                 call, on wpa_supplicant's own, off the air 70 ms"
            ),
            "the point it reached can't be named"
        );
    }

    #[test]
    fn a_network_joel_leaves_during_a_call_is_no_change_of_point() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.left("wlan0", now);
        costs.stepped("wlan0", "disconnected", Some(DESK), now + ms(20));

        assert_eq!(
            costs.lapsed(now + GIVES_UP + ms(100)),
            Vec::<Moved>::new(),
            "a leave was said as a change that never landed"
        );
        costs.asked("wlan0", Way::Joel, now + GIVES_UP + ms(200));
        assert_eq!(
            costs.landed("wlan0", Some(HALL), now + GIVES_UP + ms(300)),
            None,
            "the join after a leave was said as a move from the point left"
        );
        let again = now + GIVES_UP + ms(400);
        costs.stepped("wlan0", "associating", Some(HALL), again);
        assert_eq!(
            costs
                .landed("wlan0", Some(DESK), again + ms(90))
                .map(|moved| moved.way),
            Some(Way::Own),
            "a change once it landed again went unsaid"
        );
    }

    #[test]
    fn a_leave_the_card_refused_leaves_its_next_change_said() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.left("wlan0", now);
        costs.unleft("wlan0");

        assert_eq!(
            moved(&mut costs, None, now + ms(100)),
            Some(landed(Way::Own, Gap::Off(ms(90)))),
            "a refused leave hid the card's next change"
        );
    }

    #[test]
    fn a_refused_ask_takes_back_its_own_mark_alone() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.asked("wlan0", Way::Chosen, now);
        costs.unasked("wlan0", now);

        assert_eq!(
            moved(&mut costs, None, now + ms(100)).map(|moved| moved.way),
            Some(Way::Own),
            "a refused ask named the change after it"
        );
        let later = now + ms(1000);
        costs.asked("wlan0", Way::Steered, later);
        costs.unasked("wlan0", now);
        assert_eq!(
            costs
                .landed("wlan0", Some(DESK), later + ms(140))
                .map(|moved| moved.way),
            Some(Way::Steered),
            "taking back an older ask took a newer mark"
        );
    }

    #[test]
    fn a_refused_ask_puts_back_the_mark_it_replaced() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.asked("wlan0", Way::Steered, now);
        costs.asked("wlan0", Way::Fading, now + ms(5));
        costs.unasked("wlan0", now + ms(5));

        assert_eq!(
            moved(&mut costs, None, now + ms(10)).map(|moved| moved.way),
            Some(Way::Steered),
            "a refused give-way lost the steered move's mark it replaced"
        );
    }

    #[test]
    fn a_landing_that_changes_nothing_leaves_the_mark_waiting() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.asked("wlan0", Way::Chosen, now);
        // A rekey on its own point: its handshake, then done there again.
        costs.stepped("wlan0", "group_handshake", Some(DESK), now + ms(10));
        assert_eq!(
            costs.landed("wlan0", Some(DESK), now + ms(20)),
            None,
            "a rekey on its own point was said as a change"
        );

        assert_eq!(
            moved(&mut costs, None, now + ms(30)).map(|moved| moved.way),
            Some(Way::Chosen),
            "a rekey's landing took the mark of the move after it"
        );
    }

    #[test]
    fn a_try_landing_before_its_leave_goes_is_no_change() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        // Left mid-try; the try lands on the hall before it's taken off.
        costs.left("wlan0", now);
        assert_eq!(
            costs.landed("wlan0", Some(HALL), now + ms(100)),
            None,
            "a try landing while its card was being taken off was said as a move"
        );
        costs.stepped("wlan0", "disconnected", Some(HALL), now + ms(200));

        assert_eq!(
            costs.lapsed(now + GIVES_UP * 2),
            Vec::<Moved>::new(),
            "the try's landing ended the leave, so taking it off began a change"
        );
        assert_eq!(
            costs.landed("wlan0", Some(DESK), now + GIVES_UP * 3),
            None,
            "the join after the leave was said as a move"
        );
    }

    #[test]
    fn a_leave_said_again_as_its_card_is_taken_off_holds() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.left("wlan0", now);
        // Let go of before its card stepped, then said again as it goes.
        assert_eq!(
            costs.lapsed(now + GIVES_UP + ms(1)),
            [],
            "nothing under way"
        );
        let again = now + GIVES_UP + ms(10);
        costs.left("wlan0", again);
        costs.stepped("wlan0", "disconnected", Some(DESK), again + ms(5));

        assert_eq!(
            costs.lapsed(again + GIVES_UP * 2),
            Vec::<Moved>::new(),
            "a leave said again as the card went was said as a change never landed"
        );
    }

    #[test]
    fn a_refused_leave_puts_back_the_mark_it_set_aside() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.asked("wlan0", Way::Joel, now);
        costs.left("wlan0", now + ms(5));
        costs.unleft("wlan0");

        assert_eq!(
            moved(&mut costs, None, now + ms(10)).map(|moved| moved.way),
            Some(Way::Joel),
            "a refused leave lost the mark of the move Joel asked before it"
        );
    }

    #[test]
    fn a_mark_keeps_no_more_than_the_one_it_replaced() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.asked("wlan0", Way::Steered, now);
        costs.asked("wlan0", Way::Chosen, now + ms(1));
        costs.asked("wlan0", Way::Fading, now + ms(2));
        costs.unasked("wlan0", now + ms(2));
        costs.unasked("wlan0", now + ms(1));

        assert_eq!(
            moved(&mut costs, None, now + ms(10)).map(|moved| moved.way),
            Some(Way::Own),
            "a mark kept the marks before the one it replaced"
        );
    }

    #[test]
    fn the_radio_going_off_is_no_change_however_its_word_comes() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        // wpa_supplicant's word of the card going comes before the
        // kernel's of the switch.
        costs.asked("wlan0", Way::Chosen, now);
        costs.stepped("wlan0", "interface_disabled", Some(DESK), now + ms(10));
        assert_eq!(
            costs.radio_off(Vec::new(), now + ms(15)),
            [],
            "the radio's own step off was said as a change"
        );
        costs.stepped("wlan0", "disconnected", Some(DESK), now + ms(20));

        assert_eq!(
            costs.lapsed(now + GIVES_UP * 2),
            Vec::<Moved>::new(),
            "the radio going off was said as a change never landed"
        );
        assert_eq!(
            costs.landed("wlan0", Some(HALL), now + GIVES_UP * 3),
            None,
            "the join as the radio came back was said as a move"
        );
        let again = now + GIVES_UP * 4;
        costs.stepped("wlan0", "associating", Some(HALL), again);
        assert_eq!(
            costs
                .landed("wlan0", Some(DESK), again + ms(90))
                .map(|moved| moved.way),
            Some(Way::Own),
            "a change once it landed again went unsaid"
        );
    }

    #[test]
    fn a_leave_whose_card_never_steps_lets_go_of_it() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.left("wlan0", now);
        assert_eq!(
            costs.lapsed(now + GIVES_UP + ms(1)),
            [],
            "nothing was under way"
        );

        assert_eq!(
            moved(&mut costs, None, now + GIVES_UP + ms(10)).map(|moved| moved.way),
            Some(Way::Own),
            "a leave that never took the card off hid its change for good"
        );
    }

    #[test]
    fn the_radio_going_off_first_holds_a_card_costs_never_saw_land() {
        let now = Instant::now();
        let (calling, heard) = watch::channel(Calling::default());
        let mut costs = Costs::new(heard);
        call(&calling, true, now);
        // wifid started again, and the kernel's word comes first.
        assert_eq!(
            costs.radio_off(vec!["wlan0".into()], now),
            [],
            "nothing was under way"
        );
        costs.stepped("wlan0", "interface_disabled", Some(DESK), now + ms(10));

        assert_eq!(
            costs.lapsed(now + GIVES_UP * 2),
            Vec::<Moved>::new(),
            "a card the radio took off was said as a change never landed"
        );
    }

    #[test]
    fn a_card_off_the_air_before_the_radio_went_says_it_never_landed() {
        let now = Instant::now();
        let (mut costs, calling) = on_the_desk(now);
        call(&calling, true, now);
        costs.stepped("wlan0", "disconnected", Some(DESK), now);
        let gone = RADIO_SAID + ms(500);
        let ends: Vec<End> = costs
            .radio_off(Vec::new(), now + gone)
            .into_iter()
            .map(|moved| moved.end)
            .collect();

        assert_eq!(
            ends,
            [End::GaveUp { gone }],
            "an outage begun before the radio went off was hidden"
        );
        assert_eq!(
            costs.lapsed(now + GIVES_UP * 2),
            Vec::<Moved>::new(),
            "a change said as the radio went off was said again"
        );
    }
}
