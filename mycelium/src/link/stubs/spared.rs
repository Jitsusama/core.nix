//! When a link's other end is told no stub of a machine, though a
//! session lives there: while that end links the machine itself, for
//! a hold after it stops ([`Spared`]), and as the link opens, until
//! that end has said which machines it links ([`Opening`]).

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use tokio::time::Instant;

/// How long a machine the other end of a link linked itself is held
/// as one it links still ([`Spared`]): as long as a worker's home
/// holds a session's end, and five times the four seconds that were
/// the longest a link between two rooms was read to stay down on 7
/// December 2026. Longer leaves an end that let a machine's own word
/// go, as when that machine's node takes a build, knowing none of its
/// sessions for as long. It is sized by those gaps and not by that
/// hold of an end, which it equals: neither waits on the other. Nor
/// does it cover a node slow to start again, whose sessions say
/// their presence again 31 seconds after they went: an end that
/// links it is told its sessions as they return and has them ended
/// as it says it links their machine, once, as before there was a
/// hold.
pub const SPARED_FOR: Duration = Duration::from_secs(20);

/// The machines a link's other end is told no stub of, as ones it
/// links itself ([`super::chosen`]), each with when a choosing first
/// found it one no longer, if one has.
///
/// A machine stops being one as the other end says it links it no
/// longer, or as more of its sessions are held here than one worker
/// tells another, and either may turn back a moment on: two machines that
/// dial each other lost their link and made it again every few seconds,
/// each saying the other gone and back, and a machine at its most crosses
/// it as a session starts or ends. Each turn told the other end every
/// session of that machine, or ended each there again, some 240 of each a
/// minute to one machine. So one spared stays spared until every choosing
/// for [`SPARED_FOR`] found it no such machine, and one found such again
/// meanwhile cost nothing either way, its time starting over the next it is
/// found none. One told is spared by the first choosing that finds it
/// linked, as ever.
///
/// What that costs: an end that truly links a machine no longer is
/// told its sessions that much later. Until then it knows them by
/// that machine's own word, out of reach, which is what it knew
/// before too, since a stub of a session it holds by its machine's
/// own word waits there unkept; only where that word was let go
/// meanwhile does it know nothing of them for as long as the hold.
///
/// Nothing else bounds the hold while its link stands: a machine
/// found such again inside every [`SPARED_FOR`] is told of here for
/// as long as that lasts by no stub, and no line of the log says
/// so. It is kept with the link, in memory, so a link made again
/// holds none, and is told no stub until the end says what it links
/// ([`Opening`]). Where the end says it links a machine by turns,
/// the end hears of it by its own word at each. Where it crosses
/// what one worker tells another and back so often, the end links
/// it throughout and goes without those of its sessions that machine
/// doesn't tell it itself: none where both say they tell `many`,
/// each then telling the other [`super::MOST`], and those past
/// [`super::MOST_FROM`] with an older end.
#[derive(Debug, Default)]
pub struct Spared(BTreeMap<String, Option<Instant>>);

impl Spared {
    /// The machines held at `now` as ones the other end links
    /// itself: each the last choosing spared, and each one before it
    /// did that none has found such since, for less than
    /// [`SPARED_FOR`].
    pub fn held(&self, now: Instant) -> BTreeSet<String> {
        let stands = |since: &Option<Instant>| {
            since.is_none_or(|since| now.duration_since(since) < SPARED_FOR)
        };
        (self.0.iter())
            .filter(|(_, since)| stands(since))
            .map(|(machine, _)| machine.clone())
            .collect()
    }

    /// Keeps what a choosing made at `now` found: `linked`, the
    /// machines it spared as ones the other end links itself. Each
    /// spared before and found such no longer is held from when a
    /// choosing first found it so, and let go once that is
    /// [`SPARED_FOR`] past, which the choosing at `now` told it by
    /// ([`Self::held`]).
    pub fn keep(&mut self, linked: BTreeSet<String>, now: Instant) {
        self.0.retain(|machine, since| {
            linked.contains(machine) || now.duration_since(*since.get_or_insert(now)) < SPARED_FOR
        });
        self.0
            .extend(linked.into_iter().map(|machine| (machine, None)));
    }

    /// Whether a machine held is due to be let go at `now`, its
    /// sessions told: nothing moves in presence then, so a look asks.
    pub fn due(&self, now: Instant) -> bool {
        (self.0.values().flatten()).any(|since| now.duration_since(*since) >= SPARED_FOR)
    }
}

/// How many looks an end that said it says its machine is waited on
/// to say anything behind its Have, before it is told stubs unheard
/// ([`Opening`]). An end says its machine as its link opens, behind
/// its Have, so this is met only by one that says nothing more at
/// all: a fail-safe, and not the road a stub goes by.
pub const AWAITS_LOOKS: u8 = 5;

/// Whether a link that just opened still waits to tell its other end
/// any stub, that end having yet to say its machine, and with it the
/// machines it links itself.
///
/// Home's node told a worker whose link was made again a stub of
/// every session living on another machine, in the pass made as the
/// link opened, and the worker's word that it links those machines
/// itself came a frame later: each stub was refused there, as one of
/// a session the worker held by its machine's own word, and ended
/// again here, some 350 of each a link made again. So the stubs wait
/// for that word, whatever it says, and nothing else of the link
/// does. An end says its machine right behind its Have, so one that
/// says anything else there is waited on no longer: it says its
/// machine when it likes, as an end of a test does, and is told as
/// it was before there was a wait.
#[derive(Debug, Default)]
pub struct Opening {
    /// Whether the other end's Have was heard on this link.
    had: bool,
    /// Whether the other end has said its machine on this link, or
    /// anything else behind its Have.
    heard: bool,
    /// Whether a pass left the stubs untold for this wait.
    held: bool,
    /// How many looks came by while they were.
    looks: u8,
}

impl Opening {
    /// Whether the stubs are left untold at this pass, where `says`
    /// tells whether the other end says its machine at all: until it
    /// has, or said something else behind its Have, or
    /// [`AWAITS_LOOKS`] looks came by.
    pub fn holds(&mut self, says: bool) -> bool {
        self.held = says && !self.heard && self.looks < AWAITS_LOOKS;
        self.held
    }

    /// Notes that the other end said its machine, and answers
    /// whether stubs waited on that: they are told now.
    pub fn hears(&mut self) -> bool {
        self.heard = true;
        std::mem::take(&mut self.held)
    }

    /// Notes a frame the other end said, its Have where `have`, and
    /// answers whether stubs waited on what it says behind that:
    /// they are told now. A frame said ahead of its Have, as each it
    /// says of who is gone is, says nothing of its machine to come.
    pub fn hears_behind(&mut self, have: bool) -> bool {
        let behind = self.had && !have;
        self.had |= have;
        behind && self.hears()
    }

    /// Counts a look, and answers whether the stubs waited as long
    /// as they are let: they are told now, unheard.
    pub fn waited_out(&mut self) -> bool {
        if self.held {
            self.looks += 1;
            self.held = self.looks < AWAITS_LOOKS;
            return !self.held;
        }
        false
    }
}
