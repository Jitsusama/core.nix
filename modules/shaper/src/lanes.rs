//! One allocation of the upload between its two lanes: straight over the
//! connection, and inside the VPN.
//!
//! On the connection a VPN is one flow, so whatever its CAKE holds back
//! is sorted there, and nothing past it may queue. Under the connection's
//! rate its HTB gives three classes a rate each: Joel's traffic straight on
//! the connection, over a diffserv4 CAKE; the VPN's outer flow, at V, with
//! the VPN's own CAKE held just under it; and agents' straight on the
//! connection, over a CAKE that shares flow by flow. This says, each
//! second, how the controller's rate is shared between the three, and
//! makes the classes.
//!
//! Joel comes first: he gets what he carries on each lane, a fifth more
//! and a megabit, so his next burst finds room before the next second
//! moves the rates; a fifth alone would take ten seconds to grow from one
//! megabit to six. What his straight lane is given rises at once
//! and falls by a fifth a second, as the VPN's share, which carries his
//! part inside it, already does: a second in which something past the
//! shaper, a router's queue when the controller climbs past the line, gave
//! his upload little would otherwise leave him little the next, and beside
//! agents he'd take seconds to grow back. HTB lends Joel's two classes
//! what the others leave before it lends agents' any, and every class may
//! borrow up to the whole rate: the VPN's own CAKE is what holds it near
//! V, and when that runs ahead of a cut for a moment, its class borrows
//! rather than dropping what's inside the tunnel alike. But while any
//! agent has something waiting, a quarter of the rate is theirs whatever
//! Joel wants: agents are always usable. Agents' model calls go inside
//! the VPN as best effort (shaper.nft says why), so here they count as
//! Joel's, up to `AHEAD_MOST` (`joel_inside`): what's agents' is what they
//! send as bulk.
//!
//! What Joel carries now on both lanes comes first, and the VPN's share
//! is set from it. What his straight lane was given is held past that, as
//! a share of the rate, from agents past their part of the quarter: from
//! those straight on the connection while any wait there, and HTB lends it
//! back to them while he leaves it; otherwise from the VPN's, while they
//! wait. Held from the VPN it sits unused while he's quiet, as the VPN's
//! own CAKE holds its class hard: after four megabits a second straight it
//! falls to his least in about eight seconds, leaving about a second of a
//! ten-megabit line unused, and more after more. That's at a steady rate.
//! The controller climbs only while the line carries three quarters of
//! its rate (src/oneway.rs's `FULL`), so it doesn't while more than a
//! quarter is held unused; held as a share, the hold falls in kbit/s by
//! about a sixth a second while it climbs, and not at all while it climbs
//! fast (`FAST_CLIMB`), so the line goes unused that much longer. Moving
//! his upload into the VPN then finds it kept only what he carried there
//! the second before and his headroom past it, so the lane he left holds
//! back his growth on the one he's on until his need there fills the room
//! or the hold falls: a second when he moves at speed, a few when he
//! starts slowly. But
//! agents' uploads are mostly inside the VPN, where a dip beside them alone
//! would otherwise leave him little more than what he carried. With no
//! agent waiting nothing is held from the VPN, so a lane he left never
//! squeezes it. Waiting is as below, the twenty seconds after the VPN's
//! CAKE last dropped or marked a packet in its bulk tin, where agents'
//! packets go, included, so for those seconds a move into the VPN is held
//! back as though its agents still queued.
//! While the VPN's share falls, it never takes the part of the quarter that
//! agents waiting straight are owed.
//!
//! Agents get what Joel leaves, split evenly between the lanes on which
//! some wait, with three exceptions. The VPN's agents may go short by up
//! to a twentieth of the VPN's whole share, the band it stays still inside,
//! which can be a good part of their half beside his. Agents straight go
//! short, down to their part of the quarter, while the VPN's share stands
//! or falls above what it's asked. And what's held of his straight lane for
//! a few seconds after he stops is only lent to agents straight, or held
//! from the VPN's, while it lasts. Even so a push straight to a builder
//! gets half rather than the sixteenth CAKE's bulk tin gave it, which on
//! 16 November was 346 kbit/s of 5.5 Mb/s. The split isn't by flows: on
//! 16 November at 20:25 agents held 117 flows to the model inside the VPN
//! and a few straight to the builders, so a split by flows gave the
//! builders' copies 8 kbit/s and they failed.
//!
//! While the VPN's flow waits past our queues beside what agents straight
//! send (src/oneway.rs), and they wait, they're held to a share of what
//! they'd get, and that is all their class may borrow. They're owed the
//! whole quarter: where their part of the split, less what's held of
//! Joel's straight lane, comes to less, the VPN asks for what they lack,
//! at most half the quarter, so it comes from the VPN's agents, never from
//! Joel's part in it or what's held of his straight lane. The VPN falls to
//! it at a fifth a second, so for those seconds they may have less, as
//! they may where Joel's hold of his straight lane takes past half the
//! quarter. What waits then is the VPN's own flow, which more room
//! inside it would only feed, while a copy straight to a builder held to
//! half the quarter carried about 130 kB/s of an 11 Mbit/s line on 23
//! November. The VPN's own CAKE keeps it from taking what
//! they give up, so only Joel straight may, who goes first; otherwise it
//! goes unsent and the queue past us drains. It's the one class whose
//! ceiling isn't the whole rate, and only while agents straight wait.
//!
//! A lane's agents wait while they hold a few packets, or for twenty
//! seconds after its CAKE last dropped or marked one: a copy starved to a
//! window of two packets holds too little to count, yet CAKE drops what
//! waits past its target, so a drop says the lane wants more than it gets.
//!
//! The VPN's share rises at once and falls by at most a fifth a second, so
//! a copy's queue emptying between bursts doesn't swing it. It gives up at
//! once only what Joel carries straight now and what agents straight are
//! owed, and a move under a twentieth isn't made at all. It's held as a
//! share, so a rate the controller cuts cuts V with it at once. A rate moved
//! and moved back between two seconds' splits leaves the share as it was,
//! but one still moved at a split stores what that rate gave, capped lower
//! or, as Joel's part is a larger share of less, raised, and it moves from
//! there once the rate comes back; most of the controller's cuts outlast a
//! split. A share raised so is kept as a share rather than in kbit/s: what
//! the VPN doesn't use of it HTB lends the other classes, Joel's first, and
//! it falls a fifth a second, where held in kbit/s a cut would come out of
//! what's held of Joel's straight lane, and agents straight past their part
//! of the quarter, before the VPN. room.rs, which did this for the two
//! bulk tins alone, flipped its two lines about 2,200 times in two days.
//!
//! Long because its tests, over half of it, walk each case of the split:
//! Joel alone, agents on either lane or both, a starved copy, a cut, and
//! the VPN's share falling and rising.

use serde::{Deserialize, Serialize};

use std::collections::VecDeque;

use crate::rate::whole;

/// What Joel gets past what he carried, as a share of it, and in kbit/s,
/// so his next burst finds room.
const HEADROOM: f64 = 1.2;
const JOEL_LEAST: f64 = 1_000.0;
/// The least rate a class is given, in kbit/s: HTB takes none at nothing.
const LEAST_KBIT: u64 = 8;
/// How far under its class's rate the VPN's own CAKE is held, so its
/// queue forms inside the VPN, where its connections can be told apart:
/// the class counts each outer packet's link framing, which the CAKE
/// doesn't.
const VPN_HELD: f64 = 0.95;
/// What a class sends in its turn before its peers have theirs: one
/// full-sized packet, so a class at a small rate takes turns evenly.
const QUANTUM: u32 = 1514;
/// The share of the rate past the nodes agents get, between them, while
/// any waits: whole with no nodes, and with them at most what leaves Joel
/// what he'd have without them.
pub const AGENTS_FLOOR: f64 = 0.25;
/// A lane's agents with more than this many bytes held are waiting.
const WAITING_BYTES: u64 = 3_000;
/// How long a lane's agents wait after their CAKE last dropped or marked
/// one, in seconds. A copy given its half drops seldom, so a lane that
/// waited only in the second of a drop would hand its half back at once
/// and be starved again; twenty seconds keeps the half through a copy's
/// quiet stretches, and costs the VPN at most that long after it ends.
const PRESSED_S: f64 = 20.0;
/// The most the VPN's share, or what Joel's straight lane is held at,
/// falls in a second, as a share of itself; but the VPN gives what Joel
/// carries straight now, agents waiting straight their part of the
/// quarter, and, while its agents alone wait, what's held of his straight
/// lane, at once. What's held of his lane
/// falls by it for each second of a gap, since he was quiet through them;
/// the VPN's share falls by it once however long the gap, as it always
/// has, since a loop that stalled read nothing of its agents meanwhile.
const FALL: f64 = 0.2;
/// A move of the VPN's share under this share of itself isn't made.
const STILL: f64 = 0.05;

/// One lane's agents, as its CAKE shows them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Agents {
    /// Bytes held in the agents' queue.
    pub backlog: u64,
    /// Flows with something held.
    pub flows: u32,
    /// The packets the agents' CAKE has dropped or marked since it was
    /// made, past its target: not those its ACK filter took. None where
    /// a CAKE couldn't be read, so the next count read starts afresh.
    pub dropped: Option<u64>,
}

impl Agents {
    /// Whether the lane's agents wait, given whether their CAKE dropped
    /// or marked one lately, `pressed`.
    fn waiting(self, pressed: bool) -> bool {
        pressed || self.backlog > WAITING_BYTES
    }

    /// The flows a lane's agents are waiting on: none while they don't
    /// wait, and at least one while they do, since CAKE may read none at
    /// the moment it holds a backlog.
    fn waiting_flows(self, pressed: bool) -> u32 {
        if self.waiting(pressed) {
            self.flows.max(1)
        } else {
            0
        }
    }
}

/// What the two lanes carried and hold, read each second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    /// The controller's rate for the upload, in kbit/s.
    pub rate: f64,
    /// What Joel carried straight on the connection, in kbit/s.
    pub joel_straight: f64,
    /// What Joel carried inside the VPN, in kbit/s.
    pub joel_vpn: f64,
    pub agents_straight: Agents,
    pub agents_vpn: Agents,
    /// The share of their split agents straight are held to while the
    /// VPN's flow waits beside what they send (src/tunnel.rs), or none.
    pub agents_held: Option<f64>,
    /// The least lane the VPN needs for the model relay, in kbit/s
    /// (`relay_lane`): nothing while no relay is seen.
    pub relay_lane: f64,
    /// The nodes' floor, in kbit/s (`Nodes::floor`), which the split takes
    /// off the rate before sharing it.
    pub nodes: f64,
}

/// What the controller's hold on agents straight says to the lanes: the
/// share they're held to, or none while it's whole.
pub fn held_to(share: f64) -> Option<f64> {
    (share < 1.0).then_some(share)
}

/// The connection's three classes' rates, in kbit/s, which add up to the
/// controller's rate, or to less while agents straight are held.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Split {
    /// Joel straight on the connection.
    pub joel: f64,
    /// The VPN's outer flow, V.
    pub vpn: f64,
    /// Agents straight on the connection.
    pub agents: f64,
    /// The most agents straight may borrow up to while they're held, in
    /// kbit/s: their own rate, which their class takes as its ceiling.
    /// None lets them borrow the whole rate.
    pub agents_most: Option<f64>,
    /// The mycelium nodes' straight tunnels, at their floor, taken off
    /// the rate before the other three share it (`node_floor`).
    pub nodes: f64,
    /// Whether a change of the classes to this split partly failed, so
    /// what they hold may differ from it in any way, a ceiling included.
    pub unsent: bool,
}

impl Split {
    /// Whether a class's rate moved by more than a hundredth of `rate`
    /// from `was`'s, so the classes are worth changing; always, while
    /// `was` may not be what they hold.
    pub fn moved_from(&self, was: &Self, rate: f64) -> bool {
        let past = |a: f64, b: f64| (a - b).abs() * 100.0 > rate;
        was.unsent
            || past(self.joel, was.joel)
            || past(self.vpn, was.vpn)
            || past(self.agents, was.agents)
            || past(self.nodes, was.nodes)
            || self.agents_most.is_some() != was.agents_most.is_some()
    }

    /// What stands once `tried` was sent in place of this split: all of it
    /// when every command took. Otherwise this split, marked unsent so the
    /// next is sent whatever it holds, with any cap either held, since a
    /// change that partly failed may have left one on agents' class, and
    /// letting agents go must then send the classes too.
    #[must_use]
    pub fn after(self, tried: Self, took: bool) -> Self {
        if took {
            tried
        } else {
            Self {
                agents_most: tried.agents_most.or(self.agents_most),
                unsent: true,
                ..self
            }
        }
    }
}

/// How the upload is shared, for `shaper status`: each class's rate, in
/// kbit/s, and the agents' flows waiting on each lane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Said {
    pub joel: u64,
    pub vpn: u64,
    pub agents: u64,
    pub waiting_vpn: u32,
    pub waiting_direct: u32,
    /// The model relay's part of the VPN's floor, in kbit/s (`relay_kept`),
    /// so a read of the status sees why the VPN's lane stands where it does
    /// (model calls ahead round 6's F56). A status written before the relay
    /// was said reads as none.
    #[serde(default)]
    pub relay: u64,
    /// What the relay sent outside the VPN, in kbit/s.
    #[serde(default)]
    pub relay_direct: u64,
    /// What the split gave the VPN for the relay past Joel's part in it,
    /// in kbit/s (`relay_due`).
    #[serde(default)]
    pub relay_due: u64,
    /// Whether the relay's tin was pressed at the last read (`Relay`).
    #[serde(default)]
    pub relay_pressed: bool,
}

/// What the model relay sent and was kept at the last read, for `shaper
/// status`, which says it beside the lanes (`Relayed::onto`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Relayed {
    /// Its part of the VPN's floor, in kbit/s (`relay_kept`).
    pub kept: f64,
    /// What it sent outside the VPN, in kbit/s.
    pub direct: f64,
    /// Whether its tin was pressed (`Relay::read`).
    pub pressed: bool,
}

impl Relayed {
    /// What the lanes say, `said`, with the relay's own state beside it.
    #[must_use]
    pub fn onto(self, said: Said) -> Said {
        Said {
            relay: whole(self.kept),
            relay_direct: whole(self.direct),
            relay_pressed: self.pressed,
            ..said
        }
    }
}

/// Follows the VPN's share, and what Joel's straight lane is held at,
/// from second to second; a rate of zero forgets both.
#[derive(Clone, Debug, Default)]
pub struct Lanes {
    share: Option<f64>,
    /// Whether the share was last stored under what the VPN kept, for
    /// what's held of Joel's straight lane, so it rises back past the band
    /// it otherwise stays still inside.
    held_back: bool,
    /// What Joel's straight lane was given at the last real second, or with
    /// no agent waiting what's held of it as it falls, as a share of the
    /// rate, as the VPN's is, so a new rate takes it along.
    joel: f64,
    last: Seen,
    /// The seconds split over so far.
    clock: f64,
    /// When each lane's CAKE, straight and inside the VPN, last dropped
    /// or marked one, on `clock`.
    pressed_at: (Option<f64>, Option<f64>),
    /// What each had dropped and marked when last read.
    dropped: (Option<u64>, Option<u64>),
    /// What the last split gave the VPN for the model relay (`relay_due`).
    due: f64,
}

/// Whether a CAKE dropped or marked one between two counts of it. A count
/// that couldn't be read, or a CAKE made again, which counts from
/// nothing, reads as no drop.
fn pressed(was: Option<u64>, now: Option<u64>) -> bool {
    matches!((was, now), (Some(was), Some(now)) if now > was)
}

impl Lanes {
    /// What `split`, the split on the classes, gives each lane, beside the
    /// agents' flows waiting on each as last seen; none before a split.
    pub fn said(&self, split: &Split) -> Option<Said> {
        if split.joel + split.vpn + split.agents <= 0.0 {
            return None;
        }
        Some(Said {
            joel: whole(split.joel),
            vpn: whole(split.vpn),
            agents: whole(split.agents),
            waiting_vpn: self
                .last
                .agents_vpn
                .waiting_flows(self.lately(self.pressed_at.1)),
            waiting_direct: self
                .last
                .agents_straight
                .waiting_flows(self.lately(self.pressed_at.0)),
            relay_due: whole(self.due),
            ..Said::default()
        })
    }

    /// Whether a lane last pressed at `at` did so within `PRESSED_S`.
    fn lately(&self, at: Option<f64>) -> bool {
        at.is_some_and(|at| self.clock - at < PRESSED_S)
    }

    /// The split at a new rate, from what was seen last: the controller
    /// moves its rate between the seconds this is told of the lanes.
    pub fn at(&mut self, rate: f64) -> Split {
        let seen = Seen { rate, ..self.last };
        self.split(&seen, 0.0)
    }

    /// Forget that agents straight were held, so the next split at a new
    /// rate lets them borrow the whole rate again: a link the controller
    /// no longer holds is split only so.
    pub fn let_agents_go(&mut self) {
        self.last.agents_held = None;
    }

    /// The share agents straight were held to in the last split, `at`'s
    /// included, whole while they weren't: what their class holds once
    /// that split is sent.
    pub fn held_share(&self) -> f64 {
        self.last.agents_held.unwrap_or(1.0)
    }

    /// Whether agents straight on the connection wait, as the last split
    /// judged it: what lets the controller hold them for the VPN's wait.
    pub fn agents_wait_straight(&self) -> bool {
        self.last
            .agents_straight
            .waiting(self.lately(self.pressed_at.0))
    }

    /// How the rate is split now, given what was seen `dt` seconds after
    /// the last.
    pub fn split(&mut self, seen: &Seen, dt: f64) -> Split {
        self.last = *seen;
        let (straight, inside) = (seen.agents_straight, seen.agents_vpn);
        // A new rate between seconds reads nothing new, so what was
        // pressed stays.
        if dt > 0.0 {
            self.clock += dt;
            if pressed(self.dropped.0, straight.dropped) {
                self.pressed_at.0 = Some(self.clock);
            }
            if pressed(self.dropped.1, inside.dropped) {
                self.pressed_at.1 = Some(self.clock);
            }
            self.dropped = (straight.dropped, inside.dropped);
        }
        let (beside, within) = (
            straight.waiting(self.lately(self.pressed_at.0)),
            inside.waiting(self.lately(self.pressed_at.1)),
        );
        // The nodes' floor comes off first (`nodes_taken`); the three
        // lanes share what it leaves.
        let joel_needs = need(seen.joel_straight) + need(seen.joel_vpn);
        let nodes = nodes_taken(seen, beside || within);
        let rate = seen.rate - nodes;
        if rate <= 0.0 {
            self.share = None;
            self.held_back = false;
            self.joel = 0.0;
            self.due = 0.0;
            return Split::default();
        }
        // Waiting agents' quarter of the rate past the nodes leaves Joel
        // what he'd have with no nodes: all he needs up to three quarters
        // of the whole rate. With no nodes it is the whole quarter. Taken
        // whole beside them, it came out of him whenever the nodes' floor
        // and his needs filled more than three quarters of the rate
        // (#7591's round 1, F72 and F73); taken from the nodes, it would
        // let agents' own backlog move the tunnels Joel's remote sessions
        // ride (#7675's round 1, F4). The nodes' cap leaves the rate past
        // them at least his needs, so it is never under nothing.
        let joel_whole = joel_needs.min(seen.rate * (1.0 - AGENTS_FLOOR));
        let floor = if beside || within {
            (rate * AGENTS_FLOOR).min(rate - joel_whole).max(0.0)
        } else {
            0.0
        };
        // What Joel carries now on his two lanes shrinks alike when
        // together they'd pass what he may take, so neither is starved for
        // the other.
        let room = rate - floor;
        let now = (need(seen.joel_straight), need(seen.joel_vpn));
        let scale = (room / (now.0 + now.1)).min(1.0);
        let (straight_now, joel_vpn) = (now.0 * scale, now.1 * scale);
        // The VPN's due for the model relay comes next, as Joel's part in
        // it does, and what's left is the agents', evenly between the lanes
        // they wait on. With none waiting it goes to the VPN, whose own CAKE
        // is held to V: the classes beside it borrow what it leaves.
        self.due = relay_due(seen.relay_lane, joel_vpn, room - straight_now - joel_vpn);
        let joel_vpn_due = joel_vpn + self.due;
        let left = rate - straight_now - joel_vpn_due;
        // Held for the VPN's wait beside the VPN's agents, agents straight
        // are owed the whole quarter, `held_floor`, and the VPN asks for
        // what they lack of it, `give_up`, falling to that as it falls:
        // their half of what's left, less all that's held of Joel's straight
        // lane past what he carries, which may come from them. It's at most
        // the half of the quarter its agents had, so Joel's part in the VPN
        // and what's held of his straight lane are bounded by agents' own
        // part, `straight_floor`, as when nothing is held. Asked for more
        // than they lack, it went unsent (carry lane round 2's F3, F11 and
        // F15).
        let extra = self.joel_held(straight_now, rate, dt) - straight_now;
        let held = beside && within && seen.agents_held.is_some();
        let give_up = if held {
            (floor - (left / 2.0 - extra)).clamp(0.0, floor / 2.0)
        } else {
            0.0
        };
        let (to_vpn, straight_floor) = match (beside, within) {
            (true, true) => (left / 2.0 - give_up, floor / 2.0),
            (true, false) => (0.0, floor),
            (false, _) => (left, 0.0),
        };
        let held_floor = if held { floor } else { straight_floor };
        // What's held of Joel's straight lane past what he carries comes
        // from the VPN's agents while they wait, for twenty seconds after
        // their CAKE's last drop or mark too, and none waits straight,
        // never from Joel's part in it or the agents' quarter, and at once,
        // as what he carries straight does. With no agent waiting it isn't
        // held there: the lane he left would squeeze the one he's on. What's
        // held is what his straight lane was given, not what he'd have
        // wanted: busy on both lanes, the room shrank it, and holding more
        // took the VPN down by a third in a second's dip, his lane in it too.
        let from_vpn = if within && !beside {
            extra.min(room - straight_now - joel_vpn).max(0.0)
        } else {
            0.0
        };
        let kept = self
            .hold(joel_vpn_due + to_vpn, joel_vpn_due, rate, dt)
            .min(rate - straight_now - straight_floor);
        let vpn = kept.min(rate - straight_now - from_vpn);
        // What the caps left is what the VPN has, so it falls from there:
        // held above it, it would climb back the next second into the room
        // held for Joel, where its own CAKE would leave it unused. Only a
        // real second is stored: a new rate between seconds asks for more or
        // caps at that rate alone, and kept, a moment's cut would end the
        // VPN's slow fall, the only hold Joel's part in it gets, or come back
        // with the rate into the room held for him straight. A share stored
        // under what the VPN kept rises back past the band it otherwise
        // stays still inside, so it comes back to its own as his hold falls.
        if dt > 0.0 {
            self.share = Some(vpn / rate);
            self.held_back = vpn < kept;
        }
        // With agents waiting straight, what's held of his straight lane
        // comes from them, past their part of the floor: they borrow it back
        // while he leaves it. The first bound keeps agents their whole
        // quarter when the VPN's share stands up to a twentieth under what it
        // was asked, the second agents straight their part of it; neither is
        // under nothing, as Joel's two lanes fit in the room and the VPN is
        // held above.
        let spare =
            (room - straight_now - joel_vpn).min(rate - straight_now - vpn - straight_floor);
        let joel = straight_now + extra.min(spare);
        // Only a real second is stored, as the VPN's share is: a moment at a
        // higher rate gives his lane more, but holding it would let the next
        // dip take it from the VPN at the rate it falls back to. With no
        // agent waiting nothing is held from anyone, and the VPN fills what
        // he leaves, so the hold is stored as it falls rather than as what
        // he carried: agents who start waiting the second after find it.
        if dt > 0.0 {
            let held = if beside || within {
                joel
            } else {
                straight_now + extra
            };
            self.joel = held / rate;
        }
        // Held for the VPN's wait while they wait, agents straight keep a
        // share of their split, never under `held_floor` while the VPN
        // leaves it, and borrow nothing past it. The VPN's own CAKE holds it to V, so
        // only Joel, who borrows first, may send what they give up; else
        // it goes unsent, and the queue past us the VPN's flow waits in
        // drains. A hold climbing back while they don't wait caps nothing,
        // or an upload starting then would get the least a class has.
        let agents = rate - joel - vpn;
        // The share is of what they'd get unheld, not of what the VPN gave
        // up for the quarter, or a hold would give them more than none. What
        // it gave is only what it has fallen by, so a VPN still falling to
        // what it asks takes nothing more from them (carry lane round 2's
        // F5).
        let given = (joel_vpn_due + left / 2.0 - vpn).clamp(0.0, give_up);
        let unheld = (agents - given).max(0.0);
        let agents_most = seen
            .agents_held
            .filter(|_| beside)
            .map(|share| (unheld * share).max(held_floor).min(agents));
        Split {
            joel,
            vpn,
            agents: agents_most.unwrap_or(agents),
            agents_most,
            nodes,
            unsent: false,
        }
    }

    /// What Joel's straight lane is held at, at `rate`, with `given` his
    /// due now: at once when that rises past what it was given at the last
    /// real second, and down by a fifth for each second after, so a gap of
    /// several seconds takes as much as those seconds would have.
    fn joel_held(&self, given: f64, rate: f64, dt: f64) -> f64 {
        let keep = (1.0 - FALL).powf(dt.max(0.0));
        given.max(self.joel * rate * keep)
    }

    /// The VPN's rate, moving towards `wanted` kbit/s: at once when it
    /// rises past a twentieth or Joel's own part, `joel`, passes what's
    /// held; by at most a fifth a second when it falls past a twentieth.
    /// What it keeps is split's to store, after the cap.
    fn hold(&self, wanted: f64, joel: f64, rate: f64, dt: f64) -> f64 {
        let wanted = wanted / rate;
        let share = match self.share {
            Some(held) if joel / rate <= held => {
                let back = self.held_back && wanted > held;
                if (wanted - held).abs() < held * STILL && !back {
                    held
                } else if wanted > held {
                    wanted
                } else {
                    wanted.max(held * (1.0 - FALL * dt.clamp(0.0, 1.0)))
                }
            }
            _ => wanted,
        };
        share * rate
    }
}

/// What Joel needs on a lane past what he carried there, in kbit/s.
/// What the split takes off `seen`'s rate for the nodes' floor, in
/// kbit/s, with agents waiting or not, `waiting`: never past half the
/// rate nor into what Joel needs on his two lanes, and less by what the
/// model relay's least lane past his part in the VPN would lack of the
/// room it leaves past his needs and agents' floor, as agents keep their
/// quarter of what the nodes give back. Taken before the relay's, on 4
/// December from 02:38 the nodes' relinks held their whole floor while
/// the relay's calls went from a 2.1 s median to 5.5 to 7.9, since the
/// VPN's own CAKE is held to its split and can't borrow what the nodes
/// leave. A relay the room already holds moves nothing; the relay is
/// counted up to `RELAY_MOST`, and never takes the nodes under
/// `NODE_KEPT`.
fn nodes_taken(seen: &Seen, waiting: bool) -> f64 {
    let joel_needs = need(seen.joel_straight) + need(seen.joel_vpn);
    let first = seen
        .nodes
        .min(seen.rate / 2.0)
        .min(seen.rate - joel_needs)
        .max(0.0);
    let past = seen.rate - first;
    let (floor, past_agents) = if waiting {
        let joel_whole = joel_needs.min(seen.rate * (1.0 - AGENTS_FLOOR));
        let floor = (past * AGENTS_FLOOR).min(past - joel_whole).max(0.0);
        (floor, 1.0 - AGENTS_FLOOR)
    } else {
        (0.0, 1.0)
    };
    let relay_past = (seen.relay_lane.min(RELAY_MOST) - need(seen.joel_vpn)).max(0.0);
    let lacks = (relay_past - (past - floor - joel_needs).max(0.0)).max(0.0);
    (first - lacks / past_agents).max(first.min(NODE_KEPT))
}

/// The least the relay's lane leaves the nodes' floor, in kbit/s, or their
/// whole floor where it's less: on 29 November, held to about 1 Mbit/s,
/// no run reached a cloud node.
const NODE_KEPT: f64 = 1_500.0;

fn need(carried: f64) -> f64 {
    carried * HEADROOM + JOEL_LEAST
}

/// What the split gives the VPN for the model relay past Joel's part in
/// it, `joel`, in kbit/s: what the relay's least lane, `lane`
/// (`relay_lane`), asks past that part, before what's left is halved
/// between the lanes agents wait on. It is never more than `room`, what
/// Joel's two lanes leave of the room past agents' floor, so neither his
/// straight lane nor agents' quarter shrinks for the relay: only agents'
/// half inside the VPN, and the VPN's slow fall, give way. Split without
/// it, on 28 November from 14:50, the VPN's lane held the relay's floor
/// under what its pressed tin asked, and its calls failed.
fn relay_due(lane: f64, joel: f64, room: f64) -> f64 {
    (lane - joel).min(room).max(0.0)
}

/// The most what goes ahead of bulk lifts the VPN's hold, in kbit/s: the
/// 3 Mbit/s the model relay carried unshaped on 27 November, with Joel's
/// least past it. What fills best effort fills whatever it's given, so a
/// floor that followed what it carried would climb to the whole lane in a
/// few seconds, and no hold could keep the tunnel's queue in the CAKE
/// again (model calls ahead round 1's F16).
const AHEAD_MOST: f64 = 4_000.0;

/// The counter shaper.nft keeps of what the model relay sent inside the
/// VPNs as best effort, in bytes.
pub const RELAY_COUNTER: &str = "relayvpn";

/// The counter shaper.nft keeps of what the model relay sent outside the
/// VPNs, in bytes: the calls it sends direct after one fails inside.
pub const RELAY_DIRECT_COUNTER: &str = "relaydirect";

/// What Joel carried straight, for the split, in kbit/s: what the
/// connection's best effort tin carried, `best`, less what the model
/// relay sent outside the VPN, `direct`, which leaves by that tin too,
/// and then what his video and voice tins carried, `calls`. The relay's
/// direct sends are counted before the tin drops any, so they can read
/// more than best carried; taken from best alone, they never take his
/// call's share.
/// Counted as his, each call the relay sent direct after a failure grew
/// his straight lane and shrank the VPN's, and more of its calls failed:
/// on 28 November at 15:04 the best tin carried 2,103 kbit/s straight
/// with nobody at the machine.
pub fn joel_straight((best, calls): (f64, f64), direct: f64) -> f64 {
    (best - direct.max(0.0)).max(0.0) + calls.max(0.0)
}

/// The least lane the VPN needs for the model relay, in kbit/s: its part
/// of the VPN's floor, `kept` (`relay_kept`), with what the VPN's packets
/// cost past what its CAKE counts, `extra`, as `vpn_held` takes them off
/// the lane, and what the relay sent direct, `direct`, since those are
/// calls the VPN should carry, and they go back inside once it has room.
/// Nothing while no relay is seen, so the split is as it was without one.
pub fn relay_lane(kept: f64, extra: f64, direct: f64) -> f64 {
    let (kept, direct) = (kept.max(0.0), direct.max(0.0));
    if kept + direct <= 0.0 {
        return 0.0;
    }
    (kept + extra.max(0.0)) / VPN_HELD + direct
}

/// What Joel carried inside the VPN, for the split, in kbit/s: what its
/// tins ahead of bulk carried, `ahead`, with the model relay's part of it,
/// `relay`, counted up to `AHEAD_MOST`, as the VPN's floor counts it.
/// Joel's two lanes shrink alike when together they'd pass his room, so
/// a relay counted whole, filling what best effort is given, trimmed his
/// straight lane's headroom: at 20 Mbit/s with agents waiting, the relay
/// carrying 20 left his 5 straight about 3.3 of the 7 he needs (model calls
/// ahead round 6's F46). The relay is counted by shaper.nft, before the
/// VPN's CAKE, whose ACK filter drops some of what it counted, so it never
/// counts past `ahead`.
pub fn joel_inside(ahead: f64, relay: f64) -> f64 {
    let relay = relay.clamp(0.0, ahead);
    ahead - relay + relay.min(AHEAD_MOST)
}

/// What the VPN's own CAKE is held to, in kbit/s: under its lane's rate,
/// at the share the VPN's own hold leaves it, less what the VPN's packets
/// cost the uplink past what its CAKE counts, `extra` (src/cost.rs); but
/// never under what its tins ahead of bulk carried, `carried`, with Joel's
/// headroom past it, up to `AHEAD_MOST`. Those carry Joel's own and agents'
/// model calls (shaper.nft says why), so a hold that misreads the tunnel
/// takes back only bulk until that floor. On 27 November from 14:08 a hold
/// read the air's round trip as a queue in the tunnel and held the VPN at
/// 1 to 2.6 Mbit/s for five minutes, under the 3 Mbit/s the model relay
/// carried; about one model call in five failed from 14:10. Nor is it held
/// under the relay's part, `relay` (`relay_kept`), past that most: on 28
/// November the relay sent 3.0 to 4.6 Mbit/s inside a tunnel losing 5% of
/// its packets with no queue behind them, and a hold at a floor of 4 left
/// its calls dropped. The floor binds on the rate the CAKE is given, after
/// the cost comes off, since that's what its tins are sent at (model calls
/// ahead round 3's F1); and it is never over the lane less that cost, so
/// the VPN with its cost never passes its lane (round 4's F1).
pub fn vpn_held(lane: f64, share: f64, carried: f64, relay: f64, extra: f64) -> f64 {
    let whole = lane * VPN_HELD;
    let floor = ahead_floor(whole, carried, relay).min(whole - extra);
    (whole * share - extra).max(floor).max(0.0)
}

/// The share of its lane at or under which `vpn_held` keeps the VPN's
/// CAKE at its floor, so the VPN's own hold cutting under it lowers
/// nothing (src/tunnel.rs).
pub fn vpn_least(lane: f64, carried: f64, relay: f64, extra: f64) -> f64 {
    let whole = lane * VPN_HELD;
    if whole > 0.0 {
        ((ahead_floor(whole, carried, relay) + extra.max(0.0)) / whole).min(1.0)
    } else {
        0.0
    }
}

/// What the VPN's CAKE is given, in kbit/s, and the share of its lane at or
/// under which its own hold lowers nothing, as each second takes them:
/// `vpn_held` and `vpn_least`, with the relay's part of the floor from
/// what its tin carried and whether it was pressed, `relay` (`Relay`), and
/// what the CAKE was given the step before, `was` (`relay_kept`).
pub fn vpn_given(
    lane: f64,
    share: f64,
    carried: f64,
    (relay, pressed): (f64, bool),
    was: Option<f64>,
    extra: f64,
) -> (f64, f64) {
    let kept = relay_kept(relay, was, pressed);
    let held = vpn_held(lane, share, carried, kept, extra);
    (held, vpn_least(lane, carried, kept, extra))
}

/// The most the model relay's own rate lifts the VPN's floor, in kbit/s:
/// past the 4.6 Mbit/s it sent on 28 November, with some room, and under
/// most of a home uplink, so a relay filling what it's given can pin the
/// hold no higher than this, and the hold still takes back what's above
/// it (model calls ahead round 3's F16).
const RELAY_MOST: f64 = 6_000.0;

/// How far the relay's part of the floor rises in a step while its tin is
/// pressed: a quarter, so a relay asking more is given its most within a
/// few seconds of any floor.
const RELAY_RISE: f64 = 1.25;

/// The room the relay's part of the floor keeps past the most its tin
/// carried while it wasn't pressed. The CAKE charges each packet 80 bytes
/// past the IP bytes its tins and shaper.nft count: a sixteenth at 1,400
/// bytes and a seventh at 600 (model calls ahead round 5's F1). A quarter
/// covers that down to 320-byte packets, so a floor that took a relay's
/// demand isn't pressed again by it.
const RELAY_ROOM: f64 = 1.25;

/// The reads over which the relay's part of the floor keeps the most its
/// tin carried: a relay's rate moves from one second to the next, and a
/// floor that fell with each dip would be pressed at the next rise, and
/// rise and fall by turns (model calls ahead round 5's F4). It falls once
/// the relay has asked less for this many seconds.
const RELAY_HELD: usize = 5;

/// The least share of what the VPN's Best Effort tin carried that the
/// relay sent for the tin to count as its own: under it, what presses the
/// tin is Joel's or another's, and Joel's headroom already lifts the
/// floor for his.
const RELAY_PART: f64 = 0.25;

/// What the VPN's Best Effort tins had dropped or marked when last read,
/// to tell whether the relay's tin was pressed since.
#[derive(Clone, Debug, Default)]
pub struct Relay {
    dropped: Option<u64>,
    /// What the relay's tin carried at each of the last `RELAY_HELD`
    /// reads, in kbit/s.
    carried: VecDeque<f64>,
}

impl Relay {
    /// What the relay's part of the floor follows, in kbit/s, and whether
    /// its tin was pressed since the last read: from what its Best Effort
    /// tins have dropped or marked since they were made, `dropped`, what
    /// shaper.nft counted the relay sending, `relay`, and what the tins
    /// carried, `best`. A press is a drop or a mark, which CAKE makes only
    /// once its queue stands past its target, so it shows a tin asking more
    /// than the CAKE gives whatever its packets' size or what shares it. A
    /// tin the relay sends `RELAY_PART` of is followed whole, since the
    /// relay's calls wait behind all of it; otherwise the relay alone. It
    /// answers the most of that over the last `RELAY_HELD` reads.
    pub fn read(&mut self, dropped: Option<u64>, relay: f64, best: f64) -> (f64, bool) {
        let was = std::mem::replace(&mut self.dropped, dropped);
        // The relay is counted before the CAKE, whose ACK filter drops some
        // of what it counted, so it never counts past what its tin carried.
        let relay = relay.clamp(0.0, best.max(0.0));
        let ours = relay > 0.0 && relay >= best * RELAY_PART;
        let tin = if ours { best } else { relay };
        self.carried.push_back(tin);
        while self.carried.len() > RELAY_HELD {
            self.carried.pop_front();
        }
        let most = self.carried.iter().copied().fold(0.0, f64::max);
        (most, ours && pressed(was, dropped))
    }
}

/// The relay's part of the VPN's floor, in kbit/s, from what its tin
/// carried, `relay`, whether it was pressed, `pressed` (`Relay`), and the
/// rate the VPN's CAKE was given the step before, `was`, never past
/// `RELAY_MOST`. A pressed tin asks for more than it was given, and how
/// much more no count shows, so the floor rises by `RELAY_RISE` a step
/// from what was given, or what the tin carried if more, as at a VPN
/// brought back with nothing given (model calls ahead round 5's F13). Held
/// at what was given, a relay asking more could never lift it while the
/// hold sat at its floor (round 4's F17); taken from the count, which comes
/// before the CAKE's drops, it would creep up by them (round 3's F2), and
/// a ratio of the count to what was given is lost to the CAKE's overhead
/// (round 5's F1). A tin not pressed keeps the most it carried lately
/// with `RELAY_ROOM`, so the floor falls with it within `RELAY_HELD`
/// seconds; and with nothing given before, as at a start, the same (round
/// 4's F20).
pub fn relay_kept(relay: f64, was: Option<f64>, pressed: bool) -> f64 {
    let kept = match was {
        Some(was) if pressed => was.max(relay) * RELAY_RISE,
        _ => relay * RELAY_ROOM,
    };
    kept.clamp(0.0, RELAY_MOST)
}

/// What the VPN's CAKE is never held under, of its `whole`, for what its
/// tins ahead of bulk carried, `carried`, with the relay's part `relay`,
/// in kbit/s: Joel's headroom past what they carried up to `AHEAD_MOST`,
/// or the relay's part (`relay_kept`), whichever is more.
fn ahead_floor(whole: f64, carried: f64, relay: f64) -> f64 {
    need(carried).min(AHEAD_MOST).max(relay.max(0.0)).min(whole)
}

/// Agents' lane's class, under which their CAKE stands.
pub const AGENTS_CLASS: &str = "1:5";

/// The mycelium nodes' class: what they send straight, their tunnels,
/// under a CAKE of its own beside the three lanes the split shares out.
pub const NODE_CLASS: &str = "1:6";

/// The most the nodes' class is assured, in kbit/s. Their tunnels carried
/// 3.8 Mbit/s unshaped at 13:29 on 29 November and 5.1 to 5.7 at 14:48,
/// over 37 sockets. Shared out with agents' uploads by the split, which
/// sizes agents from their own wait, they were held to about 1 Mbit/s at
/// 06:35 that day, and to under 1 at 13:10 while the relay took the rest,
/// and no run reached a cloud node.
const NODE_MOST: u64 = 4_500;

/// The headroom the nodes' floor keeps past what their CAKE carried while
/// it holds nothing, so a tunnel speeding up finds its room before it
/// queues.
const NODE_ROOM: f64 = 1.25;

/// The most the nodes' floor reaches at the connection's `rate`, in
/// kbit/s: `NODE_MOST`, but never over half the rate, so a slow network
/// still leaves Joel and the VPN the rest.
pub fn node_most(rate: u64) -> u64 {
    NODE_MOST.min(rate / 2)
}

/// How much of the nodes' floor goes a second while it's past what they
/// need, so a quiet second between bursts neither hands the VPN all of
/// it back nor takes it away again the next.
const NODE_FALL: f64 = 0.2;

/// What the nodes need of their floor, in kbit/s, up to `most`: all
/// of it while their CAKE drops or marks, `pressed`, and otherwise what
/// it carried, `carried`, with `NODE_ROOM`. Taken off the split whatever
/// the nodes sent, a fixed floor held the VPN's own CAKE, which the split
/// sizes, 4.5 Mbit/s under the rate while the nodes were idle; HTB lends
/// an idle class's rate, but not to a CAKE given a rate of its own.
pub fn node_floor(most: f64, carried: f64, pressed: bool) -> f64 {
    if pressed {
        most
    } else {
        (carried * NODE_ROOM).clamp(0.0, most)
    }
}

/// What the nodes' CAKE has counted: the bytes it sent, and the packets
/// its tins dropped or marked for waiting. An ACK the ack-filter thinned
/// is no wait, and the tins leave it out, as the qdisc's own drops don't.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeQueue {
    pub bytes: u64,
    pub dropped: u64,
}

/// Follows the nodes' CAKE, read each second, for their class's floor.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nodes {
    was: Option<(NodeQueue, f64)>,
    floor: f64,
}

impl Nodes {
    /// The nodes' floor, in kbit/s, at `t` seconds on a connection at
    /// `rate` kbit/s, from their CAKE's counts now, `now`: what they need
    /// (`node_floor`) at once when that's more, and otherwise falling by
    /// `NODE_FALL` a second towards it. A first read, or one at the same
    /// second, keeps the floor as it was; a read that failed keeps it and
    /// forgets the counts, so the next is taken as a first. Counts that
    /// start over read as nothing sent and nothing dropped.
    pub fn floor(&mut self, now: Option<NodeQueue>, t: f64, rate: u64) -> f64 {
        let most = crate::rate::float(node_most(rate));
        let Some(now) = now else {
            self.was = None;
            self.floor = self.floor.min(most);
            return self.floor;
        };
        // A read at the same second keeps the counts it would be measured
        // from, so what it saw is still counted at the next.
        match self.was {
            Some((_, at)) if t <= at => {}
            Some((was, at)) => {
                let sent = crate::rate::float(now.bytes.saturating_sub(was.bytes));
                let carried = sent * 8.0 / 1000.0 / (t - at);
                let needed = node_floor(most, carried, now.dropped > was.dropped);
                let fallen = self.floor * (1.0 - NODE_FALL).powf(t - at);
                self.floor = needed.max(fallen);
                self.was = Some((now, t));
            }
            None => self.was = Some((now, t)),
        }
        self.floor = self.floor.min(most);
        self.floor
    }
}

/// What agents' class is assured at `split`, in kbit/s: HTB sends it
/// this much while it has anything, before any class borrows, whatever
/// its priority.
pub fn agents_assured(split: &Split) -> u64 {
    whole(split.agents).max(LEAST_KBIT)
}

fn cmd(words: &str) -> Vec<String> {
    words.split_whitespace().map(str::to_string).collect()
}

/// The connection's rate on 1:2, and the four classes under it at
/// `split`, the nodes' at its floor, as tc commands that
/// `verb` each class: replace or change. The nodes' class is beside
/// Joel's and the VPN's in priority, since what Joel types into a
/// session elsewhere and the answers lent to him ride it, and like every
/// class it may borrow the whole rate.
fn classes(verb: &str, dev: &str, rate: u64, split: &Split) -> Vec<Vec<String>> {
    let class = |parent: &str, id: &str, (kbit, ceil): (u64, u64), prio: u8| {
        cmd(&format!(
            "tc class {verb} dev {dev} parent {parent} classid {id} htb \
             rate {kbit}kbit ceil {ceil}kbit prio {prio} quantum {QUANTUM}"
        ))
    };
    let kbit = |share: f64| whole(share).max(LEAST_KBIT);
    let agents = agents_assured(split);
    vec![
        class("1:", "1:2", (rate, rate), 0),
        class("1:2", "1:3", (kbit(split.joel), rate), 0),
        class("1:2", "1:4", (kbit(split.vpn), rate), 0),
        class(
            "1:2",
            AGENTS_CLASS,
            (agents, split.agents_most.map_or(rate, kbit)),
            1,
        ),
        class("1:2", NODE_CLASS, (kbit(split.nodes), rate), 0),
    ]
}

/// The lanes under a connection's root HTB, whose default is 1:3: Joel's
/// CAKE keeps CAKE's handle, 2:, so the priority nftables gives a packet
/// names its tin there, as on a VPN, whose CAKE is its root. Agents' bulk,
/// 2:1, is sent to theirs by a filter. HTB puts the VPN's packets, given
/// 1:4, and the nodes', given 1:6, in their classes itself; the nodes'
/// CAKE shares theirs between their tunnels, flow by flow. Every command
/// replaces, and the filter has a handle, so running them again makes
/// nothing twice.
pub fn tree(dev: &str, rate: u64, split: &Split) -> Vec<Vec<String>> {
    let mut all = classes("replace", dev, rate, split);
    all.extend([
        cmd(&format!(
            "tc qdisc replace dev {dev} parent 1:3 handle 2: cake diffserv4 nat ack-filter"
        )),
        cmd(&format!(
            "tc qdisc replace dev {dev} parent 1:4 handle 4: fq_codel"
        )),
        cmd(&format!(
            "tc qdisc replace dev {dev} parent {AGENTS_CLASS} handle 5: cake besteffort nat \
             ack-filter"
        )),
        cmd(&format!(
            "tc qdisc replace dev {dev} parent {NODE_CLASS} handle 6: cake besteffort nat \
             ack-filter"
        )),
        cmd(&format!(
            "tc filter replace dev {dev} parent 1: protocol all prio 1 handle 1 \
             basic match meta(priority eq 0x20001) classid {AGENTS_CLASS}"
        )),
    ]);
    all
}

/// New rates for the connection and its lanes.
pub fn change(dev: &str, rate: u64, split: &Split) -> Vec<Vec<String>> {
    classes("change", dev, rate, split)
}

/// What Joel's CAKE is told: a rate, or none at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cake {
    Unlimited,
    At(u64),
}

/// Tells Joel's CAKE the rate `joel_cake` gives it, or that it has none.
///
/// A CAKE with a rate paces what it sends, so HTB, which may burst past
/// it, now and then finds it holding packets it won't yet give up. The
/// kernel then logs once per queue `htb: cake qdisc 2: is
/// non-work-conserving?`, which is expected: CAKE's own timer sends them.
///
/// While a limit holds the upload, it's the most HTB lets his class
/// borrow, so CAKE keeps diffserv4's priorities while HTB still holds the
/// class to what the agents and the VPN leave. CAKE with no rate of its
/// own can't order its tins by when each is due, and takes turns by
/// weight instead, best effort's twice
/// video's and four times voice's: whenever Joel's class was full, his own
/// uploads over TCP, a file or a push, took two thirds of it from his call.
/// In the call test, with the upload held at 6 Mb/s and an app uploading a
/// file beside the call, his CAKE dropped 1,548 of the video call's
/// datagrams.
///
/// Video is due up to half the connection's rate and voice up to a
/// quarter, so while the others hold over half of it, what goes as video
/// can take all his class has, and what goes best effort gets only what it
/// leaves: an app's UDP other than to 443, and while a call is on all of
/// it, QUIC's too (shaper.nft). His call ahead of his pages is what this is
/// for. A switch restarts the shaper with its queues, and a shaper from
/// before this change, which never tells the CAKE a rate, would keep this
/// one, since a replace changes only what it names. So a shaper stopping
/// on SIGTERM tells each CAKE it has none first (`unshape_joel` in
/// main.rs); only one killed outright leaves the rate, and stopping the
/// shaper and starting it again then builds the queues anew.
pub fn joel_rate(dev: &str, cake: Cake) -> Vec<String> {
    let rate = match cake {
        Cake::Unlimited => "unlimited".to_owned(),
        Cake::At(rate) => format!("bandwidth {rate}kbit"),
    };
    cmd(&format!(
        "tc qdisc change dev {dev} parent 1:3 handle 2: cake {rate}"
    ))
}

/// The rate Joel's CAKE is given: the `classes`' while the upload is held
/// `up` under its ceiling, `most`, and none while nothing limits it. Only
/// a limit fills his class, which is when its tins need ordering; at a
/// rate the connection never reaches, CAKE shapes nothing, yet on the
/// download one at the ceiling dropped most of a call's packets (see
/// `qdisc::unturn`), so a resting upload's CAKE stays unlimited, as it
/// was before it had a rate at all.
pub fn joel_cake(up: u64, most: u64, classes: u64) -> Cake {
    if up < most {
        Cake::At(classes)
    } else {
        Cake::Unlimited
    }
}

/// Takes back a link's lanes and its IFB as a restart left them: every
/// class, queue and filter `qdisc::install` puts on is replaced in place,
/// so a new version's layout lands, but not the two root HTBs. HTB
/// refuses a change to its root, and making one afresh drops everything
/// under it, so a root's own default stays as the old shaper made it.
pub fn adopt(link: &str, ifb: &str, (rate, split): (u64, &Split), down: u64) -> Vec<Vec<String>> {
    let root =
        |c: &Vec<String>| c.get(1).is_some_and(|w| w == "qdisc") && c.iter().any(|w| w == "root");
    crate::qdisc::install(link, ifb, (rate, split), down)
        .into_iter()
        .filter(|c| !root(c))
        .collect()
}

/// Whether a connection's queues, from `tc -j qdisc show dev`, hold the
/// lanes: Joel's CAKE, the VPN's class's queue, agents' CAKE and the
/// nodes'. A shaper from before the nodes' class has none, so its queues
/// are built anew rather than adopted without it.
pub fn laned(json: &str) -> bool {
    lanes_in(json, true)
}

/// Whether a connection's queues hold the lanes as this version or one
/// from before the nodes' class left them: what a link the shaper no
/// longer holds is swept of.
pub fn laned_by_any(json: &str) -> bool {
    lanes_in(json, false)
}

fn lanes_in(json: &str, nodes: bool) -> bool {
    let Ok(serde_json::Value::Array(all)) = serde_json::from_str::<serde_json::Value>(json) else {
        return false;
    };
    let has = |kind: &str, parent: &str| {
        all.iter()
            .any(|q| q["kind"] == kind && q["parent"] == parent)
    };
    all.iter().any(|q| q["kind"] == "htb" && q["root"] == true)
        && has("cake", "1:3")
        && has("fq_codel", "1:4")
        && has("cake", AGENTS_CLASS)
        && (!nodes || has("cake", NODE_CLASS))
}

/// Takes every filter off the queues `json` lists on `dev` but its ingress,
/// so adopting leaves only the filters this version puts on: replacing a
/// queue with one of its own kind keeps whatever filters were under it.
pub fn unfiltered(dev: &str, json: &str) -> Vec<Vec<String>> {
    let Ok(serde_json::Value::Array(all)) = serde_json::from_str::<serde_json::Value>(json) else {
        return Vec::new();
    };
    all.iter()
        .filter_map(|q| q["handle"].as_str())
        .filter(|handle| *handle != "ffff:")
        .map(|handle| cmd(&format!("tc filter del dev {dev} parent {handle}")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = 10_000.0;

    #[test]
    fn the_vpn_s_hold_never_takes_what_is_ahead_of_bulk() {
        let held = vpn_held(10_000.0, 0.25, 2_000.0, 0.0, 0.0);
        assert!(
            (held - 3_400.0).abs() < 1e-9,
            "a hold to a quarter left {held} kbit/s for 2,000 ahead of bulk"
        );
    }

    #[test]
    fn what_fills_best_effort_never_lifts_the_hold_past_its_most() {
        // Best effort that fills what it's given carries about what the
        // CAKE was held to the second before.
        let mut held = vpn_held(RATE, 0.25, 0.0, 0.0, 0.0);
        for _ in 0..30 {
            held = vpn_held(RATE, 0.25, held * 0.98, 0.0, 0.0);
        }
        assert!(
            (held - AHEAD_MOST).abs() < 1e-9,
            "a hold to a quarter of {RATE} climbed to {held} kbit/s, not {AHEAD_MOST}"
        );
    }

    // A relay that fills what it's given presses its tin each second. From
    // the whole lane, a hold to a quarter still brings the CAKE down to the
    // relay's most, each step at or under the last.
    #[test]
    fn a_relay_filling_best_effort_from_the_whole_lane_is_cut_to_its_most() {
        let whole = 20_000.0 * VPN_HELD;
        let mut given = whole;
        for _ in 0..30 {
            let sent = given * 0.94;
            let kept = relay_kept(sent, Some(given), true);
            let next = vpn_held(20_000.0, 0.25, sent, kept, 0.0);
            assert!(
                next <= given + 1e-9,
                "a relay sending {sent:.0} lifted the hold from {given:.0} to {next:.0}"
            );
            given = next;
        }
        assert!(
            near(given, RELAY_MOST),
            "a hold to a quarter of {whole:.0} beside a filling relay stood at {given:.0}"
        );
    }

    #[test]
    fn the_relay_s_part_rises_by_a_quarter_while_its_tin_is_pressed_up_to_its_most() {
        // Read under what was given, as the CAKE's overhead leaves it, or at
        // it: a press rises by a quarter of what was given, or of what the
        // tin carried if more.
        for carried in [3_700.0, 4_000.0] {
            let kept = relay_kept(carried, Some(4_000.0), true);
            assert!(
                near(kept, 5_000.0),
                "a pressed tin carrying {carried} kept {kept}"
            );
        }
        let kept = relay_kept(4_400.0, Some(4_000.0), true);
        assert!(
            near(kept, 5_500.0),
            "a pressed tin past what was given kept {kept}"
        );
        let kept = relay_kept(2_000.0, Some(0.0), true);
        assert!(
            near(kept, 2_500.0),
            "a press after nothing given kept {kept}"
        );
        let kept = relay_kept(9_000.0, Some(9_000.0), true);
        assert!(near(kept, RELAY_MOST), "over its most: {kept}");
        let kept = relay_kept(3_000.0, Some(4_000.0), false);
        assert!(near(kept, 3_750.0), "a tin not pressed kept {kept}");
        let kept = relay_kept(4_600.0, None, true);
        assert!(near(kept, 5_750.0), "with nothing given before: {kept}");
        let kept = relay_kept(-5.0, Some(4_000.0), false);
        assert!(near(kept, 0.0), "under nothing: {kept}");
    }

    #[test]
    fn the_relay_s_tin_is_pressed_by_a_drop_or_mark_while_the_relay_sends_much_of_it() {
        let mut relay = Relay::default();
        let (tin, pressed) = relay.read(Some(5), 3_000.0, 4_000.0);
        assert!(
            near(tin, 4_000.0),
            "the relay's tin, all it carried, read {tin}"
        );
        assert!(!pressed, "the first count of drops");
        let (_, pressed) = relay.read(Some(6), 3_000.0, 4_000.0);
        assert!(pressed, "a drop while the relay sent three quarters");
        let (_, pressed) = relay.read(Some(6), 3_000.0, 4_000.0);
        assert!(!pressed, "no drop since");
        let (_, pressed) = relay.read(Some(9), 500.0, 4_000.0);
        assert!(!pressed, "a drop while the relay sent an eighth");
        let (_, pressed) = relay.read(None, 3_000.0, 4_000.0);
        assert!(!pressed, "a count unread");
        let (_, pressed) = relay.read(Some(10), 3_000.0, 4_000.0);
        assert!(!pressed, "a count after one unread");
    }

    #[test]
    fn the_relay_s_tin_keeps_the_most_it_carried_over_its_last_reads() {
        let mut relay = Relay::default();
        let mut most = Vec::new();
        for carried in [3_000.0, 3_300.0].into_iter().chain([2_700.0; 5]) {
            most.push(relay.read(Some(0), carried, carried).0);
        }
        let want: Vec<f64> = [3_000.0]
            .into_iter()
            .chain([3_300.0; 5])
            .chain([2_700.0])
            .collect();
        assert_eq!(most, want, "the most of the last {RELAY_HELD} reads");
    }

    #[test]
    fn the_vpn_with_its_cost_never_passes_its_lane_at_its_floor() {
        let whole = 6_000.0 * VPN_HELD;
        let held = vpn_held(6_000.0, 0.25, 5_500.0, 5_600.0, 800.0);
        assert!(
            near(held, whole - 800.0),
            "a floor of 5,600 beside a cost of 800 left {held:.0} of {whole:.0}"
        );
        let held = vpn_held(6_000.0, 0.25, 5_500.0, 5_600.0, whole + 100.0);
        assert!(near(held, 0.0), "a cost past the lane left {held:.0}");
    }

    // On 28 November the model relay alone sent up to 4.6 Mbit/s inside
    // the VPN, past `AHEAD_MOST`, while WARP's CAKE was held to 9,310 less
    // 3,866 of cost.
    #[test]
    fn the_vpn_s_hold_never_takes_what_the_relay_sends_after_its_cost() {
        let held = vpn_held(9_800.0, 0.5, 4_800.0, 4_600.0, 3_866.0);
        assert!(
            near(held, 4_600.0),
            "a hold to a half less 3,866 of cost left {held:.0} beside a relay sending 4,600"
        );
        let least = vpn_least(9_800.0, 4_800.0, 4_600.0, 3_866.0);
        assert!(
            near(least * 9_800.0 * VPN_HELD, 4_600.0 + 3_866.0),
            "the hold's least, {least:.3}, isn't where the relay's 4,600 and the cost stand"
        );
    }

    /// What the relay's path does in the loop: what the tunnel loses, which
    /// the relay sends again; what WARP's own packets run past the count on
    /// the whole, in a burst every other second (src/cost.rs); the size of
    /// the relay's packets, which the CAKE charges 80 bytes past; and what
    /// Joel asks of the same tin beside it, in kbit/s.
    #[derive(Clone, Copy, Debug)]
    struct Path {
        loss: f64,
        over: f64,
        packet: f64,
        joel: f64,
    }

    /// One second of the loop.
    struct Second {
        lane: f64,
        given: f64,
        extra: f64,
        least: f64,
        relay: f64,
        pressed: bool,
    }

    /// What a second of the loop sent, which the VPN's lane may follow:
    /// what the shaper read of the relay's tin (`Relay::read`), what the
    /// relay passed and the tin carried, and what the VPN cost, in kbit/s.
    struct Sent {
        read: (f64, bool),
        relay: f64,
        best: f64,
        extra: f64,
    }

    /// The VPN's CAKE followed a second at a time, as each second takes it:
    /// the CAKE passes what it was given less its overhead, Joel's ask in
    /// the tin first up to half of it, and the relay the rest of what it
    /// asks; the tin drops or marks one in each second it was asked for
    /// more than it passed; and shaper.nft counts what passed, in IP bytes.
    struct Loop {
        cost: crate::cost::Cost,
        relayed: Relay,
        given: Option<f64>,
        bytes: (u64, u64),
        dropped: u64,
        second: u32,
    }

    impl Loop {
        fn new() -> Self {
            let mut cost = crate::cost::Cost::default();
            cost.sample(0, 0, 0.0);
            let (relayed, given, bytes, dropped, second) = (Relay::default(), None, (0, 0), 0, 0);
            Self {
                cost,
                relayed,
                given,
                bytes,
                dropped,
                second,
            }
        }

        fn step(&mut self, lane: f64, share: f64, asked: f64, path: Path) -> Second {
            self.step_by(lane, share, asked, path, |_| lane)
        }

        /// A second whose lane `lanes` split at `rate`, with agents waiting
        /// on both lanes, from what the second sent: what the relay asks
        /// past what the CAKE passes it sends direct, by Joel's straight
        /// tins, as it does after a call fails inside.
        fn split_step(
            &mut self,
            lanes: &mut Lanes,
            (rate, share): (f64, f64),
            asked: f64,
            path: Path,
        ) -> Second {
            let was = self.given;
            self.step_by(rate, share, asked, path, |sent| {
                let kept = relay_kept(sent.read.0, was, sent.read.1);
                let direct = (asked - sent.relay).max(0.0);
                let joel = (
                    joel_straight((direct, 0.0), direct),
                    joel_inside(sent.best, sent.relay),
                );
                let seen = Seen {
                    rate,
                    relay_lane: relay_lane(kept, sent.extra, direct),
                    ..seen(joel, (waiting(2), waiting(30)))
                };
                lanes.split(&seen, 1.0).vpn
            })
        }

        /// A second of the loop, its CAKE given what it was the second
        /// before, or all of `first` held under its CAKE at the first,
        /// and its lane what `lane` makes of what the second sent.
        fn step_by(
            &mut self,
            first: f64,
            share: f64,
            asked: f64,
            path: Path,
            lane: impl FnOnce(Sent) -> f64,
        ) -> Second {
            let charge = (path.packet + 80.0) / path.packet;
            let room = self.given.unwrap_or(first * VPN_HELD) / charge;
            let joel = path.joel.min(room / 2.0);
            let relay = asked.min(room - joel);
            let pressed = asked + path.joel > room + 1e-9;
            self.dropped += u64::from(pressed);
            self.second += 1;
            let burst = if self.second.is_multiple_of(2) {
                2.0 * path.over
            } else {
                0.0
            };
            let best = relay + joel;
            self.bytes.0 += whole((best * charge + burst) * 125.0);
            self.bytes.1 += whole(best * charge * 125.0);
            let at = f64::from(self.second);
            let extra = crate::rate::float(self.cost.sample(self.bytes.0, self.bytes.1, at));
            let read = self.relayed.read(Some(self.dropped), relay, best);
            let lane = lane(Sent {
                read,
                relay,
                best,
                extra,
            });
            let (given, least) = vpn_given(lane, share, best, read, self.given, extra);
            self.given = Some(given);
            Second {
                lane,
                given,
                extra,
                least,
                relay,
                pressed,
            }
        }
    }

    // The relay's demand rises, rises past its most, falls and stops, and
    // swings a tenth each way from one second to the next, inside lanes of
    // 20 and 6 Mbit/s, with the tunnel's loss, WARP's bursts, small packets
    // and Joel's own traffic in the tin beside it, the hold at its floor and
    // at its ceiling. The CAKE is never sent past its lane with its cost,
    // nor past the share its hold's least allows. From 8 seconds after the
    // demand moves: the relay passes all it asks at its least, up to its
    // most and the lane less its cost, so the CAKE neither pins nor slides;
    // its tin isn't pressed again where the floor's room covers it, so the
    // floor doesn't rise and fall by turns; and when it asks less, the hold
    // takes back all but its demand with the floor's room (model calls
    // ahead round 4's F17, F13, F20 and F1, and round 5's F1, F2 and F4).
    #[test]
    fn the_vpn_s_cake_follows_the_relay_at_its_floor_and_its_ceiling() {
        let path = |loss, over, packet, joel| Path {
            loss,
            over,
            packet,
            joel,
        };
        let paths = [
            path(0.0, 0.0, 1_400.0, 0.0),
            path(0.05, 0.0, 1_400.0, 0.0),
            path(0.0, 500.0, 600.0, 0.0),
            path(0.05, 500.0, 1_400.0, 800.0),
            path(0.0, 0.0, 600.0, 1_500.0),
        ];
        for (lane, share, path) in [20_000.0, 6_000.0]
            .into_iter()
            .flat_map(|lane| [0.25, 1.0].map(|share| (lane, share)))
            .flat_map(|(lane, share)| paths.map(|path| (lane, share, path)))
        {
            let whole = lane * VPN_HELD;
            let charge = (path.packet + 80.0) / path.packet;
            let mut at = Loop::new();
            for demand in [3_000.0, 5_500.0, 9_000.0, 2_000.0, 0.0] {
                let (low, high) = (demand * 0.9, demand * 1.1);
                for second in 0..20_u32 {
                    let swing = if second.is_multiple_of(2) { low } else { high };
                    let s = at.step(lane, share, swing * (1.0 + path.loss), path);
                    let case = format!(
                        "lane {lane}, share {share}, {path:?}, demand {demand}, second {second}: \
                         given {:.0}, cost {:.0}, relay {:.0}, least {:.3}",
                        s.given, s.extra, s.relay, s.least
                    );
                    assert!(s.given + s.extra <= whole + 1.0, "past its lane: {case}");
                    let allowed = share.max(s.least) * whole;
                    assert!(s.given + s.extra <= allowed + 1.0, "past its least: {case}");
                    if second < 8 {
                        continue;
                    }
                    let cap = RELAY_MOST.min(whole - s.extra) / charge - path.joel;
                    let asked = (low * (1.0 + path.loss)).min(cap);
                    assert!(s.relay >= asked - 1.0, "held under the relay: {case}");
                    let tin = (high * (1.0 + path.loss) + path.joel) * charge;
                    let covered = tin * RELAY_ROOM <= RELAY_MOST.min(whole - s.extra) - 1.0;
                    assert!(!(covered && s.pressed), "pressed again: {case}");
                    let room = (tin * RELAY_ROOM * RELAY_RISE).min(RELAY_MOST);
                    let ahead = need(tin).min(AHEAD_MOST);
                    let most = (whole * share).max(ahead).max(room);
                    assert!(s.given <= most + 1.0, "not taken back: {case}");
                }
            }
        }
    }

    #[test]
    fn the_vpn_s_hold_takes_bulk_back_as_before() {
        let held = vpn_held(10_000.0, 0.25, 0.0, 0.0, 0.0);
        assert!(
            (held - 10_000.0 * VPN_HELD * 0.25).abs() < 1e-9,
            "with nothing ahead of bulk the hold left {held} kbit/s"
        );
    }

    #[test]
    fn what_is_ahead_of_bulk_never_lifts_the_vpn_past_its_lane() {
        let held = vpn_held(4_000.0, 0.25, 3_500.0, 3_500.0, 0.0);
        assert!(
            (held - 4_000.0 * VPN_HELD).abs() < 1e-9,
            "the VPN was held at {held} kbit/s, past its lane of 4,000"
        );
    }

    #[test]
    fn an_unheld_vpn_keeps_its_whole_lane_less_its_cost() {
        let held = vpn_held(10_000.0, 1.0, 3_000.0, 0.0, 500.0);
        assert!(
            (held - (10_000.0 * VPN_HELD - 500.0)).abs() < 1e-9,
            "an unheld VPN costing 500 was held at {held} kbit/s"
        );
    }

    #[test]
    fn the_relay_counts_as_joel_s_inside_the_vpn_up_to_its_most() {
        assert!(
            near(joel_inside(9_000.0, 8_000.0), 1_000.0 + AHEAD_MOST),
            "Joel's 1,000 beside a relay of 8,000 counted {}",
            joel_inside(9_000.0, 8_000.0)
        );
        assert!(
            near(joel_inside(3_000.0, 2_000.0), 3_000.0),
            "a relay under its most counted {} of 3,000",
            joel_inside(3_000.0, 2_000.0)
        );
        assert!(
            near(joel_inside(1_000.0, 1_500.0), 1_000.0),
            "a relay counted past what the tins carried gave {}",
            joel_inside(1_000.0, 1_500.0)
        );
    }

    #[test]
    fn a_busy_relay_leaves_joel_s_straight_lane_its_headroom() {
        // Model calls ahead round 6's F46: on 20 Mbit/s with agents
        // waiting on both lanes, Joel's 5 straight and his two lanes' room
        // of 15 fit beside a relay at its most, so a relay filling 20
        // inside the VPN takes nothing more from his straight lane.
        let rate = 20_000.0;
        let busy = Seen {
            rate,
            ..seen(
                (5_000.0, joel_inside(20_000.0, 20_000.0)),
                (waiting(2), waiting(30)),
            )
        };
        let split = Lanes::default().split(&busy, 1.0);
        assert!(
            adds_up(split, rate),
            "the classes don't add up to the rate: {split:?}"
        );
        assert!(
            near(split.joel, need(5_000.0)),
            "a relay of 20,000 left Joel's straight lane {} of {}",
            split.joel,
            need(5_000.0)
        );
    }

    // On 28 November at 15:04, with agents waiting on both lanes, the
    // connection's best tin carried 2,103 kbit/s straight with nobody at
    // the machine: the relay's calls sent direct after failing inside. The
    // split counted them as Joel's, halved what was left, and gave the VPN
    // 2,967 of 7,200 while the relay's pressed tin asked for more.
    #[test]
    fn the_relay_s_due_comes_before_what_is_left_is_halved() {
        let rate = 7_200.0;
        let relayed = Seen {
            rate,
            relay_lane: 5_000.0,
            ..seen(
                (joel_straight((2_103.0, 0.0), 2_103.0), 1_500.0),
                (waiting(2), waiting(30)),
            )
        };
        let split = Lanes::default().split(&relayed, 1.0);
        assert!(
            adds_up(split, rate),
            "the classes don't add up to the rate: {split:?}"
        );
        assert!(
            split.vpn >= 5_000.0 - 1.0,
            "a relay needing a lane of 5,000 was given {:.0}: {split:?}",
            split.vpn
        );
        assert!(
            split.agents >= rate * AGENTS_FLOOR / 2.0 - 1.0,
            "agents straight were left under their part of the quarter: {split:?}"
        );
    }

    // Joel's own 4,000 straight, beside the relay's 2,103 sent direct by
    // the same tins and a relay needing 5,000 inside: his straight lane is
    // what his own need scales to in the room, as without the relay.
    #[test]
    fn the_relay_s_due_never_takes_joel_s_straight_lane() {
        let rate = 7_200.0;
        let busy = Seen {
            rate,
            relay_lane: 5_000.0,
            ..seen(
                (joel_straight((6_103.0, 0.0), 2_103.0), 1_500.0),
                (waiting(2), waiting(30)),
            )
        };
        let split = Lanes::default().split(&busy, 1.0);
        let room = rate * (1.0 - AGENTS_FLOOR);
        let scaled = need(4_000.0) * room / (need(4_000.0) + need(1_500.0));
        assert!(
            adds_up(split, rate),
            "the classes don't add up to the rate: {split:?}"
        );
        assert!(
            near(split.joel, scaled),
            "Joel's 4,000 straight beside the relay was given {:.0}, not {scaled:.0}",
            split.joel
        );
    }

    // At 7,200 with agents waiting on both lanes, a relay whose calls go
    // direct once its CAKE can't pass them, as on 28 November from 14:50,
    // and whose demand swings from 3,000 to 5,000 a second, with the
    // tunnel's loss, WARP's bursts and Joel's own traffic in the tin or
    // without, the hold at its floor and at its ceiling. From 8 seconds in
    // the relay passes all it asks, up to its most and to what the split
    // may give the VPN past Joel's straight need and agents' part of the
    // quarter straight, less its cost; and the CAKE with its cost never
    // passes its lane. Split without the relay's due, the lane stood at
    // what the split gave Joel inside the VPN and half of what was left,
    // and the floor rose into a cap the lane had already set.
    #[test]
    fn the_vpn_s_lane_follows_the_relay_s_floor_from_the_split() {
        let rate = 7_200.0;
        let paths = [
            Path {
                loss: 0.0,
                over: 0.0,
                packet: 1_400.0,
                joel: 0.0,
            },
            Path {
                loss: 0.05,
                over: 300.0,
                packet: 1_400.0,
                joel: 300.0,
            },
        ];
        for (share, path) in [0.25, 1.0]
            .into_iter()
            .flat_map(|share| paths.map(|path| (share, path)))
        {
            let mut lanes = Lanes::default();
            let mut at = Loop::new();
            for second in 0..20_u32 {
                let ask = if second.is_multiple_of(2) {
                    3_000.0
                } else {
                    5_000.0
                };
                let asked = ask * (1.0 + path.loss);
                let s = at.split_step(&mut lanes, (rate, share), asked, path);
                let case = format!(
                    "share {share}, {path:?}, second {second}: asked {asked:.0}, lane {:.0}, \
                     given {:.0}, cost {:.0}, relay {:.0}",
                    s.lane, s.given, s.extra, s.relay
                );
                let whole = s.lane * VPN_HELD;
                assert!(s.given + s.extra <= whole + 1.0, "past its lane: {case}");
                if second < 8 {
                    continue;
                }
                let most = (rate - need(0.0) - rate * AGENTS_FLOOR / 2.0) * VPN_HELD;
                let charge = (path.packet + 80.0) / path.packet;
                let cap = (RELAY_MOST.min(most) - s.extra) / charge - path.joel;
                assert!(
                    s.relay >= asked.min(cap) - 1.0,
                    "held under the relay: {case}"
                );
            }
        }
    }

    fn waiting(flows: u32) -> Agents {
        Agents {
            backlog: 30_000,
            flows,
            dropped: None,
        }
    }

    /// A copy starved to a window of two packets: it holds too little to
    /// count as waiting, two segments of 1,448 bytes, and its CAKE has
    /// dropped `dropped` so far.
    fn starved(dropped: u64) -> Agents {
        Agents {
            backlog: 2 * 1_448,
            flows: 2,
            dropped: Some(dropped),
        }
    }

    fn seen(joel: (f64, f64), agents: (Agents, Agents)) -> Seen {
        Seen {
            rate: RATE,
            joel_straight: joel.0,
            joel_vpn: joel.1,
            agents_straight: agents.0,
            agents_vpn: agents.1,
            agents_held: None,
            relay_lane: 0.0,
            nodes: 0.0,
        }
    }

    fn near(got: f64, want: f64) -> bool {
        (got - want).abs() < 1.0
    }

    // The relay counted 5,000 sent direct while the best tin carried
    // 3,000 and Joel's call 2,000: his call stays his, and the relay's
    // count never reaches past best effort.
    #[test]
    fn relay_direct_never_takes_joel_s_call() {
        let over = joel_straight((3_000.0, 2_000.0), 5_000.0);
        assert!(near(over, 2_000.0), "Joel's call was taken: {over:.0}");
        let under = joel_straight((3_000.0, 2_000.0), 500.0);
        assert!(near(under, 4_500.0), "Joel was counted {under:.0}");
    }

    fn adds_up(split: Split, rate: f64) -> bool {
        near(split.joel + split.vpn + split.agents, rate)
            && split.joel >= 0.0
            && split.vpn >= 0.0
            && split.agents >= 0.0
    }

    #[test]
    fn a_split_says_each_lane_s_rate_and_the_agents_flows_waiting_on_each() {
        let mut lanes = Lanes::default();
        let split = lanes.split(&seen((200.0, 0.0), (waiting(3), waiting(12))), 1.0);
        let said = lanes.said(&split);
        assert_eq!(
            said,
            Some(Said {
                joel: whole(split.joel),
                vpn: whole(split.vpn),
                agents: whole(split.agents),
                waiting_vpn: 12,
                waiting_direct: 3,
                ..Said::default()
            }),
            "from {split:?}"
        );
    }

    #[test]
    fn agents_holding_too_little_to_wait_are_said_to_wait_on_nothing() {
        let mut lanes = Lanes::default();
        let few = Agents {
            backlog: WAITING_BYTES,
            flows: 4,
            dropped: None,
        };
        let split = lanes.split(&seen((0.0, 0.0), (few, few)), 1.0);
        let said = lanes.said(&split).expect("a split was said");
        assert_eq!(
            (said.waiting_vpn, said.waiting_direct),
            (0, 0),
            "agents under {WAITING_BYTES} bytes were said to wait"
        );
    }

    #[test]
    fn nothing_is_said_before_the_lanes_are_split() {
        assert_eq!(
            Lanes::default().said(&Split::default()),
            None,
            "an unsplit upload was said to have lanes"
        );
    }

    #[test]
    fn joel_alone_leaves_the_vpn_all_but_his_straight_room() {
        let split = Lanes::default().split(&seen((200.0, 500.0), Default::default()), 1.0);
        assert!(
            adds_up(split, RATE),
            "the classes don't add up to the rate: {split:?}"
        );
        assert!(
            near(split.joel, need(200.0)),
            "Joel's straight class held {}",
            split.joel
        );
        assert!(
            near(split.vpn, RATE - need(200.0)),
            "the VPN held {}",
            split.vpn
        );
    }

    #[test]
    fn agents_waiting_inside_the_vpn_alone_get_all_of_it_joel_leaves() {
        let split =
            Lanes::default().split(&seen((0.0, 0.0), (Agents::default(), waiting(30))), 1.0);
        assert!(
            adds_up(split, RATE),
            "the classes don't add up to the rate: {split:?}"
        );
        assert!(
            near(split.agents, 0.0),
            "straight agents held {}",
            split.agents
        );
        assert!(
            near(split.vpn, RATE - JOEL_LEAST),
            "the VPN held {}",
            split.vpn
        );
    }

    #[test]
    fn agents_waiting_straight_alone_get_all_of_it_joel_leaves() {
        let split = Lanes::default().split(&seen((0.0, 0.0), (waiting(4), Agents::default())), 1.0);
        assert!(
            adds_up(split, RATE),
            "the classes don't add up to the rate: {split:?}"
        );
        assert!(
            near(split.agents, RATE - 2.0 * JOEL_LEAST),
            "straight agents held {}",
            split.agents
        );
        assert!(near(split.vpn, JOEL_LEAST), "the VPN held {}", split.vpn);
    }

    #[test]
    fn agents_waiting_on_both_lanes_share_them_evenly_whatever_their_flows() {
        // As on 16 November at 20:25: 117 flows to the model inside the
        // VPN, and two copies straight to the builders.
        let split = Lanes::default().split(&seen((0.0, 0.0), (waiting(2), waiting(117))), 1.0);
        let agents = RATE - 2.0 * JOEL_LEAST;
        assert!(
            adds_up(split, RATE),
            "the classes don't add up to the rate: {split:?}"
        );
        assert!(
            near(split.agents, agents / 2.0),
            "straight agents with 2 flows of 119 held {}",
            split.agents
        );
        assert!(
            near(split.vpn, JOEL_LEAST + agents / 2.0),
            "the VPN held {}",
            split.vpn
        );
    }

    #[test]
    fn a_starved_copy_whose_cake_drops_waits_though_it_holds_little() {
        let mut lanes = Lanes::default();
        let inside = waiting(117);
        lanes.split(&seen((0.0, 0.0), (starved(100), inside)), 1.0);
        let split = lanes.split(&seen((0.0, 0.0), (starved(103), inside)), 1.0);
        let agents = RATE - 2.0 * JOEL_LEAST;
        assert!(
            adds_up(split, RATE),
            "the classes don't add up to the rate: {split:?}"
        );
        // The VPN's share falls a fifth a second, so its half comes later;
        // agents straight get at least what it gives up at once.
        assert!(
            split.agents >= (RATE - JOEL_LEAST) * FALL - 1.0,
            "a dropping copy held {} of {agents}",
            split.agents
        );
        for dropped in 104..120 {
            lanes.split(&seen((0.0, 0.0), (starved(dropped), inside)), 1.0);
        }
        let settled = lanes.split(&seen((0.0, 0.0), (starved(121), inside)), 1.0);
        assert!(
            near(settled.agents, agents / 2.0),
            "a dropping copy settled at {} of {agents}",
            settled.agents
        );
        assert_eq!(
            lanes.said(&settled).map(|s| s.waiting_direct),
            Some(2),
            "the dropping copy's flows weren't said to wait"
        );
    }

    #[test]
    fn a_copy_keeps_its_half_through_a_quiet_stretch_and_then_gives_it_back() {
        let mut lanes = Lanes::default();
        let inside = waiting(117);
        lanes.split(&seen((0.0, 0.0), (starved(100), inside)), 1.0);
        let mut split = Split::default();
        // It drops once, then holds its half without another drop for 19 s.
        for _ in 0..20 {
            split = lanes.split(&seen((0.0, 0.0), (starved(101), inside)), 1.0);
        }
        let agents = RATE - 2.0 * JOEL_LEAST;
        assert!(
            near(split.agents, agents / 2.0),
            "a copy quiet for {} s of {PRESSED_S} held {}",
            19,
            split.agents
        );
        let after = lanes.split(&seen((0.0, 0.0), (starved(101), inside)), 1.0);
        assert!(
            near(after.agents, 0.0),
            "a copy quiet for {PRESSED_S} s still held {}",
            after.agents
        );
    }

    #[test]
    fn agents_inside_the_vpn_whose_cake_drops_wait_though_they_hold_little() {
        let mut lanes = Lanes::default();
        let straight = waiting(4);
        lanes.split(&seen((0.0, 0.0), (straight, starved(100))), 1.0);
        let split = lanes.split(&seen((0.0, 0.0), (straight, starved(101))), 1.0);
        let agents = RATE - 2.0 * JOEL_LEAST;
        assert!(
            near(split.vpn, JOEL_LEAST + agents / 2.0),
            "dropping agents inside the VPN held {}",
            split.vpn
        );
    }

    #[test]
    fn a_count_after_one_that_couldn_t_be_read_is_no_drop() {
        let mut lanes = Lanes::default();
        let inside = waiting(30);
        let unread = Agents {
            dropped: None,
            ..starved(0)
        };
        lanes.split(&seen((0.0, 0.0), (starved(100), inside)), 1.0);
        lanes.split(&seen((0.0, 0.0), (unread, inside)), 1.0);
        let split = lanes.split(&seen((0.0, 0.0), (starved(70_000), inside)), 1.0);
        assert!(
            near(split.agents, 0.0),
            "a count after a missed read held {}",
            split.agents
        );
    }

    #[test]
    fn a_cake_made_again_counting_from_nothing_is_no_drop() {
        let mut lanes = Lanes::default();
        let inside = waiting(30);
        lanes.split(&seen((0.0, 0.0), (starved(70_000), inside)), 1.0);
        let split = lanes.split(&seen((0.0, 0.0), (starved(3), inside)), 1.0);
        assert!(
            near(split.agents, 0.0),
            "a fresh CAKE's count held {}",
            split.agents
        );
    }

    #[test]
    fn a_copy_holding_little_whose_cake_drops_nothing_doesn_t_wait() {
        let mut lanes = Lanes::default();
        lanes.split(&seen((0.0, 0.0), (starved(100), waiting(30))), 1.0);
        let split = lanes.split(&seen((0.0, 0.0), (starved(100), waiting(30))), 1.0);
        assert!(
            near(split.agents, 0.0),
            "an easy copy held {}",
            split.agents
        );
    }

    #[test]
    fn the_first_count_of_drops_is_no_drop() {
        let split = Lanes::default().split(&seen((0.0, 0.0), (starved(70_000), waiting(30))), 1.0);
        assert!(
            near(split.agents, 0.0),
            "drops before the shaper read any held {}",
            split.agents
        );
    }

    #[test]
    fn a_new_rate_between_seconds_keeps_what_was_pressed() {
        let mut lanes = Lanes::default();
        let inside = waiting(30);
        lanes.split(&seen((0.0, 0.0), (starved(100), inside)), 1.0);
        lanes.split(&seen((0.0, 0.0), (starved(105), inside)), 1.0);
        let half = lanes.at(RATE / 2.0);
        assert_eq!(
            lanes.said(&half).map(|s| s.waiting_direct),
            Some(2),
            "a new rate forgot the dropping copy: {half:?}"
        );
        assert!(
            half.agents > 0.0,
            "a new rate gave a dropping copy nothing: {half:?}"
        );
    }

    #[test]
    fn joel_busy_beside_waiting_agents_leaves_them_a_quarter() {
        let split =
            Lanes::default().split(&seen((3_000.0, 8_000.0), (waiting(10), waiting(10))), 1.0);
        assert!(
            adds_up(split, RATE),
            "the classes don't add up to the rate: {split:?}"
        );
        // Joel needs more than the three quarters he may take, so both his
        // parts shrink alike; agents keep their quarter, split evenly by
        // their flows.
        let (joel, wants) = (RATE * (1.0 - AGENTS_FLOOR), need(3_000.0) + need(8_000.0));
        assert!(
            near(split.joel, joel * need(3_000.0) / wants),
            "Joel's straight class held {}",
            split.joel
        );
        assert!(
            near(split.agents, RATE * AGENTS_FLOOR / 2.0),
            "straight agents held {}",
            split.agents
        );
        assert!(
            near(
                split.vpn,
                joel * need(8_000.0) / wants + RATE * AGENTS_FLOOR / 2.0
            ),
            "the VPN held {}",
            split.vpn
        );
    }

    // On 19 November the hidden-queue test's controller climbed to 8,557
    // kbit/s past its router's 8,000, whose queue gave Joel's upload a
    // 33rd of the line for a second. His lane, following that second, fell
    // to 1,259 and took about four seconds to grow back beside 32 agents.
    #[test]
    fn joel_s_lane_falls_by_a_fifth_a_second_and_rises_at_once() {
        let mut lanes = Lanes::default();
        let agents = (waiting(32), Agents::default());
        // Under the three quarters he may take beside waiting agents.
        let busy = lanes.split(&seen((4_000.0, 0.0), agents), 1.0).joel;
        assert!(near(busy, need(4_000.0)), "Joel busy held {busy}");
        let dipped = lanes.split(&seen((200.0, 0.0), agents), 1.0).joel;
        assert!(
            near(dipped, busy * (1.0 - FALL)),
            "a second's dip took Joel's lane from {busy} to {dipped}"
        );
        // That a smaller rate between seconds stores nothing is
        // a_cut_between_seconds_gives_back_what_it_raised's to prove.
        let back = lanes.split(&seen((4_000.0, 0.0), agents), 1.0).joel;
        assert!(
            near(back, need(4_000.0)),
            "didn't rise back at once: {back}"
        );
        let mut joel = back;
        for _ in 0..20 {
            let next = lanes.split(&seen((0.0, 0.0), agents), 1.0).joel;
            let fell = (joel * (1.0 - FALL)).max(need(0.0));
            assert!(near(next, fell), "fell from {joel} to {next}, not {fell}");
            joel = next;
        }
        assert!(
            near(joel, need(0.0)),
            "settled at {joel}, not {}",
            need(0.0)
        );
    }

    #[test]
    fn joel_s_lane_falls_a_fifth_for_each_second_of_a_gap() {
        let mut lanes = Lanes::default();
        let agents = (waiting(32), Agents::default());
        let busy = lanes.split(&seen((4_000.0, 0.0), agents), 1.0).joel;
        let after = lanes.split(&seen((0.0, 0.0), agents), 3.0).joel;
        assert!(
            near(after, busy * (1.0 - FALL).powi(3)),
            "three seconds took Joel's lane from {busy} to {after}"
        );
    }

    // The running shaper never takes its rate under its floor, so this is
    // the type's own promise, as it always was for the VPN's share.
    #[test]
    fn a_rate_of_zero_forgets_what_joel_held() {
        let mut lanes = Lanes::default();
        let agents = (waiting(32), Agents::default());
        lanes.split(&seen((4_000.0, 0.0), agents), 1.0);
        let gone = Seen {
            rate: 0.0,
            ..seen((4_000.0, 0.0), agents)
        };
        lanes.split(&gone, 1.0);
        let after = lanes.split(&seen((0.0, 0.0), agents), 1.0).joel;
        assert!(
            near(after, need(0.0)),
            "a rate of zero still held {after} of Joel's lane"
        );
    }

    #[test]
    fn a_lane_joel_left_doesn_t_squeeze_the_one_he_moved_to() {
        let mut lanes = Lanes::default();
        let agents = (waiting(32), Agents::default());
        lanes.split(&seen((4_000.0, 0.0), agents), 1.0);
        let moved = lanes.split(&seen((0.0, 4_000.0), agents), 1.0);
        assert!(
            adds_up(moved, RATE),
            "the classes don't add up to the rate: {moved:?}"
        );
        assert!(
            near(moved.vpn, need(4_000.0)),
            "the lane he moved to got {} of the {} he needs",
            moved.vpn,
            need(4_000.0)
        );
        // What's held of the lane he left past need(0) comes only from
        // agents straight past their floor.
        let spare = RATE * (1.0 - AGENTS_FLOOR) - need(0.0) - need(4_000.0);
        assert!(
            near(moved.joel, need(0.0) + spare),
            "the lane he left held {}",
            moved.joel
        );
    }

    // Agents' uploads are mostly inside the VPN: on 16 November at 20:25
    // they held 117 flows to the model there. A second's dip beside them
    // alone must leave Joel's straight lane held as beside agents straight,
    // with the VPN's agents keeping their quarter, and the VPN rising back
    // as his hold falls.
    #[test]
    fn joel_s_hold_beside_agents_only_inside_the_vpn_comes_from_them() {
        let mut lanes = Lanes::default();
        let agents = (Agents::default(), waiting(30));
        let busy = lanes.split(&seen((4_000.0, 0.0), agents), 1.0);
        assert!(
            near(busy.joel, need(4_000.0)),
            "Joel busy held {}",
            busy.joel
        );
        let dipped = lanes.split(&seen((200.0, 0.0), agents), 1.0);
        assert!(
            adds_up(dipped, RATE),
            "the classes don't add up to the rate: {dipped:?}"
        );
        assert!(
            near(dipped.joel, busy.joel * (1.0 - FALL)),
            "a second's dip beside agents only inside the VPN took Joel's lane from {} to {}",
            busy.joel,
            dipped.joel
        );
        assert!(
            near(dipped.vpn, RATE - dipped.joel),
            "Joel's hold came from elsewhere than the VPN: {dipped:?}"
        );
        // Past the band its share otherwise stays still inside, a twentieth.
        let mut quiet = dipped;
        for _ in 0..20 {
            quiet = lanes.split(&seen((0.0, 0.0), agents), 1.0);
        }
        assert!(
            near(quiet.vpn, RATE - need(0.0)),
            "the VPN came back to {}, not {}, once Joel's hold fell",
            quiet.vpn,
            RATE - need(0.0)
        );
    }

    // A rate moved between seconds, or a gap of several, holds Joel's lane
    // beside agents only inside the VPN as it does beside agents straight.
    #[test]
    fn joel_s_hold_from_the_vpn_keeps_through_a_new_rate_and_a_gap() {
        let mut lanes = Lanes::default();
        let agents = (Agents::default(), waiting(30));
        let busy = lanes.split(&seen((4_000.0, 0.0), agents), 1.0).joel;
        let dipped = lanes.split(&seen((200.0, 0.0), agents), 1.0).joel;
        // Between three tenths of the rate and 0.34, what's spare binds and
        // the VPN's agents get their quarter exactly, so the hold comes back
        // a smaller share than it was, and stored it would bring less back
        // at the whole rate. Under three tenths Joel's least takes part of
        // their quarter; past 0.34 nothing binds and storing changes
        // nothing. 0.32 sits 200 kbit/s from either edge.
        let cut_rate = RATE * 0.32;
        let cut = lanes.at(cut_rate);
        assert!(
            adds_up(cut, cut_rate) && cut.vpn - need(0.0) >= cut_rate * AGENTS_FLOOR - 1.0,
            "at {cut_rate} kbit/s Joel's hold left the VPN's agents less than their quarter: \
             {cut:?}"
        );
        assert!(
            cut.joel < dipped * 0.32 - 1.0,
            "at {cut_rate} kbit/s what's spare didn't bind Joel's lane, at {}, so storing it \
             would change nothing",
            cut.joel
        );
        let back = lanes.at(RATE);
        assert!(
            near(back.joel, dipped),
            "a smaller rate between seconds left Joel's lane {}, not {dipped}",
            back.joel
        );
        let after = lanes.split(&seen((0.0, 0.0), agents), 3.0).joel;
        assert!(
            near(after, busy * (1.0 - FALL).powi(4)),
            "three seconds took Joel's lane from {dipped} to {after}"
        );
    }

    // What's held of his straight lane can pass what the VPN's agents have
    // past their quarter, as when he moves his upload into the VPN, and then
    // they keep the quarter.
    #[test]
    fn joel_s_hold_from_the_vpn_leaves_its_agents_their_quarter() {
        let mut lanes = Lanes::default();
        let agents = (Agents::default(), waiting(30));
        lanes.split(&seen((20_000.0, 0.0), agents), 1.0);
        let moved = lanes.split(&seen((0.0, 4_000.0), agents), 1.0);
        assert!(
            adds_up(moved, RATE),
            "the classes don't add up to the rate: {moved:?}"
        );
        assert!(
            near(moved.vpn - need(4_000.0), RATE * AGENTS_FLOOR),
            "Joel's hold left the VPN's agents {}, not their {}",
            moved.vpn - need(4_000.0),
            RATE * AGENTS_FLOOR
        );
    }

    // Agents inside the VPN starved to two packets hold too little to
    // count, so only their CAKE's drop says they wait. For the twenty
    // seconds after it a move into the VPN is held back as though they
    // queued; after them nothing is held from the VPN.
    #[test]
    fn a_drop_inside_the_vpn_holds_joel_s_move_back_for_twenty_seconds() {
        let moved_after = |quiet: u32| {
            let mut lanes = Lanes::default();
            lanes.split(
                &seen((20_000.0, 0.0), (Agents::default(), starved(100))),
                1.0,
            );
            lanes.split(
                &seen((20_000.0, 0.0), (Agents::default(), starved(101))),
                1.0,
            );
            for _ in 1..quiet {
                lanes.split(
                    &seen((20_000.0, 0.0), (Agents::default(), starved(101))),
                    1.0,
                );
            }
            lanes.split(
                &seen((0.0, 4_000.0), (Agents::default(), starved(101))),
                1.0,
            )
        };
        let held = moved_after(19);
        assert!(
            near(held.vpn - need(4_000.0), RATE * AGENTS_FLOOR),
            "nineteen seconds after a drop inside the VPN Joel's move left its agents {}, \
             not their {}",
            held.vpn - need(4_000.0),
            RATE * AGENTS_FLOOR
        );
        let free = moved_after(20);
        assert!(
            near(free.vpn, RATE - need(0.0) - free.agents),
            "twenty seconds after a drop inside the VPN Joel's move was still held back: \
             {free:?}"
        );
    }

    // Busy on both lanes, Joel's straight lane gets what's left of the room
    // beside his part in the VPN; a dip holds that, not what he'd have
    // wanted, so the VPN falls no faster than a fifth a second.
    #[test]
    fn a_dip_on_both_lanes_holds_what_joel_s_straight_lane_was_given() {
        let mut lanes = Lanes::default();
        let agents = (Agents::default(), waiting(30));
        let busy = lanes.split(&seen((6_000.0, 4_000.0), agents), 1.0);
        let dipped = lanes.split(&seen((200.0, 200.0), agents), 1.0);
        assert!(
            adds_up(dipped, RATE),
            "the classes don't add up to the rate: {dipped:?}"
        );
        assert!(
            dipped.vpn >= busy.vpn * (1.0 - FALL) - 1.0,
            "a dip took the VPN, Joel's own lane too, from {} to {}",
            busy.vpn,
            dipped.vpn
        );
        assert!(
            near(dipped.joel, busy.joel * (1.0 - FALL)),
            "a dip held Joel's straight lane at {}, not a fifth under the {} it was given",
            dipped.joel,
            busy.joel
        );
    }

    // With no agent waiting nothing is held from anyone, so a dip then
    // leaves the hold falling by a fifth, for agents who start waiting the
    // second after, here inside the VPN, to find.
    #[test]
    fn a_second_with_no_agent_waiting_leaves_joel_s_hold_falling() {
        let mut lanes = Lanes::default();
        let none = (Agents::default(), Agents::default());
        lanes.split(&seen((4_000.0, 0.0), none), 1.0);
        lanes.split(&seen((200.0, 0.0), none), 1.0);
        let found = lanes
            .split(&seen((200.0, 0.0), (Agents::default(), waiting(30))), 1.0)
            .joel;
        let fell = need(4_000.0) * (1.0 - FALL).powi(2);
        assert!(
            near(found, fell),
            "agents waiting the second after a second with none found Joel's lane held at \
             {found}, not {fell}"
        );
    }

    // Held as a share of the rate, what's held of his straight lane from the
    // VPN falls by a fifth of the share each second, so in kbit/s it falls
    // by less while the controller climbs: by about a sixth at its climb,
    // and not at all at its fast climb, where 1.25 times 0.8 is one.
    #[test]
    fn joel_s_hold_from_the_vpn_stays_flat_in_kbit_s_while_the_rate_climbs_fast() {
        let mut lanes = Lanes::default();
        let agents = (Agents::default(), waiting(30));
        let busy = lanes.split(&seen((4_000.0, 0.0), agents), 1.0).joel;
        let mut rate = RATE;
        let mut held = Vec::new();
        for climb in [
            crate::oneway::FAST_CLIMB,
            crate::oneway::FAST_CLIMB,
            crate::oneway::CLIMB,
        ] {
            rate *= climb;
            let quiet = Seen {
                rate,
                ..seen((0.0, 0.0), agents)
            };
            held.push(lanes.split(&quiet, 1.0).joel);
        }
        let at_climb = busy * (1.0 - FALL) * crate::oneway::CLIMB;
        assert!(
            near(held[0], busy) && near(held[1], busy) && near(held[2], at_climb),
            "from {busy} kbit/s, two seconds' fast climb held Joel's lane at {} and {}, and one \
             at the climb at {}, not {busy}, {busy} and {at_climb}",
            held[0],
            held[1],
            held[2]
        );
    }

    // Moved into the VPN, Joel's straight lane is given only his least, so
    // that's what's held of it: a stall in his VPN upload the second after
    // finds the VPN falling no faster than a fifth.
    #[test]
    fn a_dip_after_moving_into_the_vpn_cuts_it_by_at_most_a_fifth() {
        let mut lanes = Lanes::default();
        let agents = (Agents::default(), waiting(30));
        lanes.split(&seen((20_000.0, 0.0), agents), 1.0);
        let moved = lanes.split(&seen((0.0, 8_000.0), agents), 1.0);
        let stalled = lanes.split(&seen((0.0, 2_000.0), agents), 1.0);
        assert!(
            stalled.vpn >= moved.vpn * (1.0 - FALL) - 1.0,
            "a stall the second after Joel moved into the VPN took it from {} to {}",
            moved.vpn,
            stalled.vpn
        );
    }

    // What's held of his straight lane is a share of the rate, as the VPN's
    // is, so a cut takes both down alike rather than the VPN first.
    #[test]
    fn a_cut_takes_joel_s_hold_down_with_the_rate() {
        let fast = 10.0 * RATE;
        let mut lanes = Lanes::default();
        let agents = (Agents::default(), waiting(30));
        let at = |joel| Seen {
            rate: fast,
            ..seen(joel, agents)
        };
        lanes.split(&at((50_000.0, 50_000.0)), 1.0);
        let dipped = lanes.split(&at((200.0, 200.0)), 1.0);
        let cut = lanes.at(fast / 2.0);
        assert!(
            cut.vpn / (fast / 2.0) >= dipped.vpn / fast * (1.0 - FALL),
            "halving the rate took the VPN's share from {} to {}",
            dipped.vpn / fast,
            cut.vpn / (fast / 2.0)
        );
    }

    // Once agents wait straight too, what's held of his straight lane comes
    // from them, who borrow it back, and the VPN keeps its half.
    #[test]
    fn with_agents_straight_too_joel_s_hold_leaves_the_vpn_its_half() {
        let mut lanes = Lanes::default();
        lanes.split(
            &seen((20_000.0, 0.0), (Agents::default(), waiting(30))),
            1.0,
        );
        let both = lanes.split(&seen((0.0, 0.0), (waiting(32), waiting(30))), 1.0);
        let half = (RATE - 2.0 * need(0.0)) / 2.0 + need(0.0);
        assert!(
            near(both.vpn, half),
            "the VPN got {}, not its {half}, with agents waiting straight to hold Joel's lane",
            both.vpn
        );
    }

    // Agents beginning to wait straight take the hold over from the VPN,
    // whose share falls from what it had, not from what it kept for itself.
    #[test]
    fn joel_s_hold_from_the_vpn_passes_to_agents_who_wait_straight() {
        let mut lanes = Lanes::default();
        let inside = (Agents::default(), waiting(30));
        let busy = lanes.split(&seen((4_000.0, 0.0), inside), 1.0).joel;
        lanes.split(&seen((200.0, 0.0), inside), 1.0);
        let both = lanes.split(&seen((0.0, 0.0), (waiting(32), waiting(30))), 1.0);
        let held = busy * (1.0 - FALL).powi(2);
        assert!(
            adds_up(both, RATE),
            "the classes don't add up to the rate: {both:?}"
        );
        assert!(
            near(both.joel, held),
            "agents beginning to wait straight took Joel's lane to {}, not {held}",
            both.joel
        );
    }

    // With no agent waiting, nothing is held from the VPN: the lane Joel
    // left mustn't squeeze the one he moved to.
    #[test]
    fn with_no_agent_waiting_joel_s_hold_takes_nothing_from_the_vpn() {
        let mut lanes = Lanes::default();
        lanes.split(&seen((4_000.0, 0.0), Default::default()), 1.0);
        let moved = lanes.split(&seen((0.0, 4_000.0), Default::default()), 1.0);
        assert!(
            near(moved.vpn, RATE - need(0.0)),
            "the lane he moved to got {}, not the {} his straight lane leaves",
            moved.vpn,
            RATE - need(0.0)
        );
    }

    // The VPN's share falls slowly too, so what both hold could leave the
    // agents waiting straight less than their quarter.
    #[test]
    fn both_holds_leave_agents_straight_their_floor() {
        let mut lanes = Lanes::default();
        lanes.split(&seen((4_000.0, 0.0), (Agents::default(), waiting(30))), 1.0);
        let moved = lanes.split(&seen((0.0, 0.0), (waiting(32), Agents::default())), 1.0);
        assert!(
            adds_up(moved, RATE),
            "the classes don't add up to the rate: {moved:?}"
        );
        assert!(
            moved.agents >= RATE * AGENTS_FLOOR - 1.0,
            "agents straight got {} of their {} with both holds on",
            moved.agents,
            RATE * AGENTS_FLOOR
        );
        assert!(
            moved.joel > need(0.0) + 1.0,
            "Joel's lane kept nothing of its hold: {}",
            moved.joel
        );
    }

    // Joel moving from the VPN to straight leaves the VPN's share falling
    // from what he carried there: it mustn't take agents straight their
    // quarter meanwhile, nor leave Joel under what he carries.
    #[test]
    fn the_vpn_s_fall_leaves_agents_straight_their_floor() {
        let agents = (waiting(32), Agents::default());
        let mut lanes = Lanes::default();
        lanes.split(&seen((0.0, 5_000.0), agents), 1.0);
        let moved = lanes.split(&seen((5_000.0, 0.0), agents), 1.0);
        assert!(
            adds_up(moved, RATE),
            "the classes don't add up to the rate: {moved:?}"
        );
        assert!(
            moved.agents >= RATE * AGENTS_FLOOR - 1.0,
            "Joel moving straight left agents straight {} of their {}",
            moved.agents,
            RATE * AGENTS_FLOOR
        );
        let room = RATE * (1.0 - AGENTS_FLOOR);
        let carries = need(5_000.0) * room / (need(5_000.0) + need(0.0));
        assert!(
            near(moved.joel, carries),
            "Joel moving straight got {} of the {carries} he carries",
            moved.joel
        );
        // The VPN's share falls from what the cap left it, so a dip the
        // second after doesn't hand it back the room held for Joel, which
        // falls from what his lane was given.
        let dip = lanes.split(&seen((0.0, 0.0), agents), 1.0);
        let held = carries * (1.0 - FALL);
        assert!(
            near(dip.joel, held),
            "a dip after moving from the VPN took Joel's lane to {}, not {held}",
            dip.joel
        );
        let mut lanes = Lanes::default();
        lanes.split(&seen((0.0, 0.0), (Agents::default(), waiting(30))), 1.0);
        let quiet = lanes.split(&seen((0.0, 0.0), agents), 1.0);
        assert!(
            near(quiet.joel, need(0.0)),
            "the VPN's agents giving way left quiet Joel {}, not {}",
            quiet.joel,
            need(0.0)
        );
        assert!(
            quiet.agents >= RATE * AGENTS_FLOOR - 1.0,
            "the VPN's agents giving way left agents straight {} of their {}",
            quiet.agents,
            RATE * AGENTS_FLOOR
        );
    }

    // The VPN's share stays put inside a twentieth of what it's asked, so
    // the room past Joel's two lanes can be all there is: his hold mustn't
    // take the agents' quarter from it. The quarter is theirs between both
    // lanes: the still share leaves the VPN's agents a little under half of
    // it here, 1,050 of 1,250, and those straight the rest.
    #[test]
    fn a_still_vpn_share_leaves_agents_their_quarter() {
        let agents = (waiting(32), waiting(10));
        let mut lanes = Lanes::default();
        lanes.split(&seen((4_000.0, 8_000.0), agents), 1.0);
        let next = lanes.split(&seen((2_000.0, 5_000.0), agents), 1.0);
        let room = RATE * (1.0 - AGENTS_FLOOR);
        let joel_vpn = need(5_000.0) * room / (need(2_000.0) + need(5_000.0));
        let theirs = next.agents + next.vpn - joel_vpn;
        assert!(
            theirs >= RATE * AGENTS_FLOOR - 1.0,
            "agents on both lanes got {theirs} of their {}",
            RATE * AGENTS_FLOOR
        );
        let half = RATE * AGENTS_FLOOR / 2.0;
        assert!(
            next.agents >= half - 1.0,
            "agents straight got {} of their {half}",
            next.agents
        );
        assert!(
            next.vpn - joel_vpn >= half - next.vpn * STILL - 1.0,
            "the VPN's agents got {} of their {half}, short by more than the still share's \
             twentieth",
            next.vpn - joel_vpn
        );
    }

    // When the VPN's agents wait again after the cap trimmed its share, it
    // rises at once to give them their half, and agents straight keep theirs
    // beside it. That the trimmed share is the one stored is pinned by the
    // dip in the_vpn_s_fall_leaves_agents_straight_their_floor.
    #[test]
    fn a_capped_vpn_share_rises_when_its_agents_wait() {
        let straight = (waiting(32), Agents::default());
        let mut lanes = Lanes::default();
        lanes.split(&seen((0.0, 5_000.0), straight), 1.0);
        lanes.split(&seen((5_000.0, 0.0), straight), 1.0);
        let both = lanes.split(&seen((5_000.0, 0.0), (waiting(32), waiting(10))), 1.0);
        let room = RATE * (1.0 - AGENTS_FLOOR);
        let joel_vpn = need(0.0) * room / (need(5_000.0) + need(0.0));
        let half = RATE * AGENTS_FLOOR / 2.0;
        assert!(
            adds_up(both, RATE),
            "the classes don't add up to the rate: {both:?}"
        );
        assert!(
            both.vpn - joel_vpn >= half - 1.0,
            "the VPN's agents got {} of their {half} from a capped share",
            both.vpn - joel_vpn
        );
        assert!(
            both.agents >= half - 1.0,
            "agents straight got {} of their {half} beside a capped share",
            both.agents
        );
    }

    // The controller moves its rate between seconds, and the cap at that
    // rate alone mustn't end the VPN's slow fall, the only hold Joel's part
    // inside it gets.
    #[test]
    fn a_cut_between_seconds_leaves_the_vpn_s_held_share() {
        let straight = (waiting(32), Agents::default());
        let mut lanes = Lanes::default();
        lanes.split(&seen((0.0, 2_000.0), straight), 1.0);
        let held = lanes.split(&seen((3_000.0, 0.0), straight), 1.0);
        lanes.at(RATE * 0.8);
        let back = lanes.at(RATE);
        assert!(
            near(back.vpn, held.vpn),
            "a cut between seconds left the VPN {} of the {} it held",
            back.vpn,
            held.vpn
        );
    }

    // A cut still in place at a second's split stores the share that rate
    // gave, here raised, as Joel's part inside the VPN is a larger share of
    // less, and it comes back with the rate. This pins the share stored, as
    // the module doc says, where it says why it isn't kept in kbit/s.
    #[test]
    fn a_cut_held_across_a_second_keeps_the_share_it_stored() {
        let straight = (waiting(32), Agents::default());
        let mut lanes = Lanes::default();
        lanes.split(&seen((4_000.0, 0.0), straight), 1.0);
        lanes.split(&seen((200.0, 0.0), straight), 1.0);
        let cut_rate = RATE * 0.3;
        lanes.at(cut_rate);
        let cut = lanes.split(
            &Seen {
                rate: cut_rate,
                ..seen((200.0, 0.0), straight)
            },
            1.0,
        );
        let back = lanes.at(RATE);
        assert!(
            near(back.vpn, cut.vpn / cut_rate * RATE),
            "a cut held across a second came back with the VPN at {}, not the {} its share \
             at the cut gives",
            back.vpn,
            cut.vpn / cut_rate * RATE
        );
    }

    // Joel's part inside the VPN is a larger share of a smaller rate, so a
    // cut between seconds asks the VPN for more; kept, it would come back
    // with the rate and take the room held for him straight.
    #[test]
    fn a_cut_between_seconds_gives_back_what_it_raised() {
        let straight = (waiting(32), Agents::default());
        let mut lanes = Lanes::default();
        lanes.split(&seen((4_000.0, 0.0), straight), 1.0);
        let held = lanes.split(&seen((200.0, 0.0), straight), 1.0);
        lanes.at(RATE * 0.3);
        let back = lanes.at(RATE);
        assert!(
            near(back.vpn, held.vpn),
            "a cut between seconds came back with the VPN at {}, not {}",
            back.vpn,
            held.vpn
        );
        assert!(
            near(back.joel, held.joel),
            "a cut between seconds came back with Joel at {}, not {}",
            back.joel,
            held.joel
        );
    }

    // With agents on both lanes, those straight keep their half of the
    // quarter, and Joel's hold gets what they'd have past it.
    #[test]
    fn with_agents_on_both_lanes_joel_s_hold_leaves_those_straight_their_half() {
        let mut lanes = Lanes::default();
        let agents = (waiting(32), waiting(10));
        lanes.split(&seen((4_000.0, 0.0), agents), 1.0);
        let quiet = lanes.split(&seen((0.0, 0.0), agents), 1.0);
        let mut fresh = Lanes::default();
        fresh.split(&seen((0.0, 0.0), agents), 1.0);
        let unheld = fresh.split(&seen((0.0, 0.0), agents), 1.0);
        assert!(
            adds_up(quiet, RATE),
            "the classes don't add up to the rate: {quiet:?}"
        );
        assert!(
            near(quiet.vpn, unheld.vpn),
            "Joel's hold left the VPN {} of its {}",
            quiet.vpn,
            unheld.vpn
        );
        assert!(
            near(quiet.agents, RATE * AGENTS_FLOOR / 2.0),
            "agents straight got {} beside the VPN's agents, not half the quarter",
            quiet.agents
        );
        assert!(
            quiet.joel > need(0.0) + 1.0,
            "Joel's lane kept nothing of its hold: {}",
            quiet.joel
        );
    }

    // Joel's lane falls a fifth for each second of a gap, but the VPN's
    // share only once, as FALL says.
    #[test]
    fn the_vpn_s_share_falls_once_over_a_gap() {
        let mut lanes = Lanes::default();
        let agents = (waiting(32), waiting(10));
        let busy = lanes.split(&seen((0.0, 5_000.0), agents), 1.0);
        let after = lanes.split(&seen((0.0, 200.0), agents), 3.0);
        assert!(
            near(after.vpn, busy.vpn * (1.0 - FALL)),
            "three seconds took the VPN from {} to {}",
            busy.vpn,
            after.vpn
        );
    }

    #[test]
    fn joel_s_part_inside_the_vpn_falls_with_the_vpn_s_share_alone() {
        let mut lanes = Lanes::default();
        let agents = (waiting(32), waiting(10));
        let busy = lanes.split(&seen((0.0, 5_000.0), agents), 1.0);
        let room = RATE * (1.0 - AGENTS_FLOOR);
        let wants = need(0.0) + need(5_000.0);
        assert!(
            near(
                busy.vpn,
                room * need(5_000.0) / wants + RATE * AGENTS_FLOOR / 2.0
            ),
            "the VPN held {} with Joel busy inside it",
            busy.vpn
        );
        // The VPN's share already falls by a fifth a second, so his part
        // inside it isn't held a second time, which would keep it from
        // agents straight on the connection.
        let dipped = lanes.split(&seen((0.0, 200.0), agents), 1.0);
        assert!(
            near(dipped.vpn, busy.vpn * (1.0 - FALL)),
            "a second's dip took the VPN from {} to {}",
            busy.vpn,
            dipped.vpn
        );
    }

    #[test]
    fn joel_busy_with_no_agent_waiting_gets_everything_he_needs() {
        let split = Lanes::default().split(&seen((0.0, 8_000.0), Default::default()), 1.0);
        assert!(
            adds_up(split, RATE),
            "the classes don't add up to the rate: {split:?}"
        );
        // What he needs on both lanes passes the whole rate.
        assert!(
            near(
                split.vpn,
                RATE * need(8_000.0) / (need(0.0) + need(8_000.0))
            ),
            "the VPN held {}",
            split.vpn
        );
    }

    #[test]
    fn the_vpn_s_share_falls_by_a_fifth_a_second_and_rises_at_once() {
        let mut lanes = Lanes::default();
        let alone = seen((0.0, 0.0), (Agents::default(), waiting(30)));
        let both = seen((0.0, 0.0), (waiting(30), waiting(10)));
        let first = lanes.split(&alone, 1.0).vpn;
        let next = lanes.split(&both, 1.0);
        assert!(
            adds_up(next, RATE),
            "the classes don't add up to the rate: {next:?}"
        );
        assert!(
            near(next.vpn, first * (1.0 - FALL)),
            "fell from {first} to {}",
            next.vpn
        );
        let mut vpn = next.vpn;
        for _ in 0..10 {
            vpn = lanes.split(&both, 1.0).vpn;
        }
        let settled = JOEL_LEAST + (RATE - 2.0 * JOEL_LEAST) / 2.0;
        assert!(near(vpn, settled), "settled at {vpn}, not {settled}");
        assert!(
            near(lanes.split(&alone, 1.0).vpn, first),
            "didn't rise back at once"
        );
    }

    #[test]
    fn a_small_move_of_the_vpn_s_share_isn_t_made() {
        let mut lanes = Lanes::default();
        let first = lanes
            .split(&seen((0.0, 0.0), (waiting(30), waiting(30))), 1.0)
            .vpn;
        let next = lanes.split(&seen((0.0, 100.0), (waiting(30), waiting(30))), 1.0);
        assert!(
            adds_up(next, RATE),
            "the classes don't add up to the rate: {next:?}"
        );
        assert!(near(next.vpn, first), "moved from {first} to {}", next.vpn);
    }

    #[test]
    fn a_rate_cut_cuts_the_vpn_at_once() {
        let mut lanes = Lanes::default();
        let busy = seen((0.0, 0.0), (Agents::default(), waiting(30)));
        let first = lanes.split(&busy, 1.0).vpn;
        let cut = lanes.split(
            &Seen {
                rate: RATE / 2.0,
                ..busy
            },
            1.0,
        );
        assert!(
            adds_up(cut, RATE / 2.0),
            "the classes don't add up to the rate: {cut:?}"
        );
        assert!(
            cut.vpn <= first / 2.0 + 1.0,
            "the VPN held {} after the cut",
            cut.vpn
        );
    }

    #[test]
    fn the_classes_add_up_to_the_rate_on_a_line_too_small_for_joel_s_least() {
        let split = Lanes::default().split(
            &Seen {
                rate: 1_500.0,
                ..seen((0.0, 0.0), (waiting(1), waiting(1)))
            },
            1.0,
        );
        assert!(
            adds_up(split, 1_500.0),
            "the classes don't add up to the rate: {split:?}"
        );
    }

    #[test]
    fn joel_s_burst_inside_the_vpn_raises_it_at_once() {
        let mut lanes = Lanes::default();
        let low = lanes
            .split(&seen((0.0, 0.0), (waiting(30), waiting(1))), 1.0)
            .vpn;
        let burst = lanes.split(&seen((0.0, 4_000.0), (waiting(30), waiting(1))), 1.0);
        assert!(
            burst.vpn >= need(4_000.0),
            "the VPN held {} from {low}",
            burst.vpn
        );
    }

    #[test]
    fn a_new_rate_keeps_the_vpn_s_share_of_it() {
        let mut lanes = Lanes::default();
        let first = lanes.split(&seen((0.0, 0.0), (waiting(10), waiting(30))), 1.0);
        let half = lanes.at(RATE / 2.0);
        assert!(
            adds_up(half, RATE / 2.0),
            "the classes don't add up to the rate: {half:?}"
        );
        assert!(
            near(half.vpn, first.vpn / 2.0),
            "the VPN held {} of {}",
            half.vpn,
            first.vpn
        );
    }

    #[test]
    fn a_split_moves_past_a_hundredth_of_the_rate() {
        let was = Split {
            joel: 1_000.0,
            vpn: 8_000.0,
            agents: 1_000.0,
            agents_most: None,
            nodes: 0.0,
            unsent: false,
        };
        let little = Split {
            vpn: 8_050.0,
            agents: 950.0,
            ..was
        };
        let more = Split {
            vpn: 8_200.0,
            agents: 800.0,
            ..was
        };
        assert!(
            !little.moved_from(&was, RATE),
            "half a hundredth was a move"
        );
        assert!(more.moved_from(&was, RATE), "two hundredths weren't a move");
        let held = Split {
            agents_most: Some(1_000.0),
            ..was
        };
        assert!(
            held.moved_from(&was, RATE),
            "holding agents at the same rate wasn't a move"
        );
        let nodes = Split {
            nodes: 200.0,
            ..was
        };
        assert!(
            nodes.moved_from(&was, RATE),
            "the nodes' floor rising two hundredths wasn't a move"
        );
    }

    // A change that partly failed may have capped agents' class, or left
    // its cap, so the cap is kept as standing, and both a split without
    // one and letting agents go send the classes again.
    #[test]
    fn a_cap_a_failed_change_may_have_left_is_kept_as_standing() {
        let free = Split {
            joel: 1_000.0,
            vpn: 8_000.0,
            agents: 1_000.0,
            agents_most: None,
            nodes: 0.0,
            unsent: false,
        };
        // Under their share, and at their floor, where the cap moves only
        // the ceiling.
        let under = Split {
            agents: 500.0,
            agents_most: Some(500.0),
            ..free
        };
        let floor = Split {
            agents_most: Some(1_000.0),
            ..free
        };
        for held in [under, floor] {
            assert_eq!(
                free.after(held, true),
                held,
                "a change that took wasn't kept"
            );
            assert_eq!(held.after(free, true), free, "a cap taken off was kept");
            let tried = free.after(held, false);
            assert_eq!(
                tried.agents_most, held.agents_most,
                "a cap tried was forgotten"
            );
            assert!(
                held.moved_from(&tried, RATE),
                "a cap that failed isn't sent again"
            );
            assert!(free.moved_from(&tried, RATE), "no change would take it off");
            let left = held.after(free, false);
            assert_eq!(
                left.agents_most, held.agents_most,
                "a cap left was forgotten"
            );
            assert!(
                free.moved_from(&left, RATE),
                "a cap left isn't taken off again"
            );
        }
        let again = free.after(free, false);
        assert_eq!(again.agents_most, None, "nothing tried was a cap");
        assert!(
            free.moved_from(&again, RATE),
            "a failed change isn't sent again"
        );
    }

    // Held for the VPN's wait, agents straight waiting get less than they
    // would, never under the whole quarter, beside the VPN's agents or
    // alone, and borrow nothing past it: beside the VPN's agents the
    // quarter can be more than they'd get free. Joel keeps what he had, and
    // the VPN gives up just what agents straight lack of the quarter, at
    // most the half of it its agents had, or nothing with none of them
    // waiting, so the three add up to no more than the rate. Joel at
    // 1,000 and 2,000 needs 2,200 and 3,400, leaving agents straight half
    // of 4,400, 300 short; at nothing he leaves them 4,000, past it; and
    // at 3,000 each he's scaled into the room, leaving them 1,250.
    #[test]
    fn a_held_share_caps_agents_straight_never_under_their_floor() {
        let floor = RATE * AGENTS_FLOOR;
        let both = (waiting(4), waiting(4));
        for (joel, agents, given) in [
            ((1_000.0, 2_000.0), both, 300.0),
            ((0.0, 0.0), both, 0.0),
            ((3_000.0, 3_000.0), both, floor / 2.0),
            ((1_000.0, 2_000.0), (waiting(4), Agents::default()), 0.0),
        ] {
            let free = Lanes::default().split(&seen(joel, agents), 1.0);
            assert_eq!(free.agents_most, None, "agents not held were capped");
            // Each share keeps agents straight under what they'd have free,
            // or on their floor, never under it; where four fifths lands
            // over the floor, a_held_share_over_the_floor_is_what_agents_keep
            // pins it (carry lane round 2's F8).
            for share in [0.8, 0.5, 0.1] {
                let held = Lanes::default().split(
                    &Seen {
                        agents_held: held_to(share),
                        ..seen(joel, agents)
                    },
                    1.0,
                );
                assert!(
                    held.agents < free.agents - 1.0 || held.agents <= floor + 1.0,
                    "held to {share}, agents straight kept {} of {}",
                    held.agents,
                    free.agents
                );
                assert!(
                    held.agents >= floor - 1.0,
                    "held to {share}, agents straight got {} under their floor {floor}",
                    held.agents
                );
                assert_eq!(
                    held.agents_most,
                    Some(held.agents),
                    "held agents may borrow past their rate"
                );
                assert!(
                    near(held.joel, free.joel),
                    "holding agents straight moved Joel from {} to {}",
                    free.joel,
                    held.joel
                );
                assert!(
                    near(held.vpn, free.vpn - given),
                    "holding agents straight moved the VPN from {} to {}, not by {given}",
                    free.vpn,
                    held.vpn
                );
                assert!(
                    held.joel + held.vpn + held.agents <= RATE + 1.0,
                    "held to {share}, the lanes promised more than the rate: {held:?}"
                );
            }
        }
    }

    // What's held of Joel's straight lane past what he carries isn't taken
    // for agents straight held to the whole quarter: the VPN's agents give
    // what it takes from them, the VPN falling to it by at most a fifth a
    // second. As his hold falls, agents straight's half of what's left,
    // 3,100, comes to the quarter again, so the VPN settles where it stands
    // free, and they have the quarter.
    #[test]
    fn holding_agents_straight_takes_nothing_held_of_joel_s_lane() {
        let agents = (waiting(4), waiting(4));
        let floor = RATE * AGENTS_FLOOR;
        let quiet = seen((500.0, 1_000.0), agents);
        let mut lanes = Lanes::default();
        for _ in 0..5 {
            lanes.split(&seen((3_000.0, 1_000.0), agents), 1.0);
        }
        // Two quiet seconds let the VPN climb to its share while what's
        // held of Joel's straight lane is still past what he carries.
        lanes.split(&quiet, 1.0);
        let mut was = lanes.split(&quiet, 1.0).vpn;
        let (mut free, mut held) = (lanes.clone(), lanes);
        let mut last = None;
        for second in 1..=10 {
            let f = free.split(&quiet, 1.0);
            let h = held.split(
                &Seen {
                    agents_held: held_to(0.1),
                    ..quiet
                },
                1.0,
            );
            assert!(
                h.joel >= f.joel - 1.0,
                "second {second}: held agents took Joel's straight lane from {} to {}",
                f.joel,
                h.joel
            );
            assert!(
                h.vpn >= was * (1.0 - FALL) - 1.0,
                "second {second}: the VPN fell from {was} to {}, past a fifth",
                h.vpn
            );
            assert!(
                h.joel + h.vpn + h.agents <= RATE + 1.0,
                "second {second}: the lanes promised more than the rate: {h:?}"
            );
            assert!(
                second > 1 || h.vpn > f.vpn - floor / 2.0 + 1.0,
                "the VPN gave agents straight their quarter at once: free {f:?}, held {h:?}"
            );
            // Only while the VPN still falls may agents straight sit under
            // the quarter by more than the VPN's dead band: one standing
            // still, since what it's asked moved under STILL of it, has
            // given what Joel's hold takes from them too (follow-ups round
            // 1's F9; on its first build, 8 short within 265).
            assert!(
                (h.vpn - was).abs() >= 1.0 || h.agents >= floor - h.vpn * STILL - 1.0,
                "second {second}: the VPN stood still with agents straight {} short: {h:?}",
                floor - h.agents
            );
            was = h.vpn;
            last = Some((f, h));
        }
        // The VPN stands still within a twentieth of what it's asked, so it
        // may stop a little under where it stands free.
        let (f, h) = last.expect("ten seconds");
        assert!(
            near(h.joel, f.joel)
                && h.vpn >= f.vpn * (1.0 - STILL) - 1.0
                && h.vpn <= f.vpn + 1.0
                && near(h.agents, floor),
            "settled, the VPN gave more than held agents straight lacked of the quarter: \
             free {f:?}, held {h:?}"
        );
    }

    // Where what's held of Joel's straight lane is past the room left him,
    // the spare bound, holding agents straight gives him no less, and them
    // no less than their own part: five loud seconds hold him at 4,600, a
    // fifth less a quiet second after, 3,680, where free he has 3,450
    // (carry lane round 2's F2 and F7).
    #[test]
    fn holding_agents_straight_at_joel_s_spare_bound_takes_nothing_of_his() {
        let agents = (waiting(4), waiting(4));
        let floor = RATE * AGENTS_FLOOR;
        let mut lanes = Lanes::default();
        for _ in 0..5 {
            lanes.split(&seen((3_000.0, 1_000.0), agents), 1.0);
        }
        let quiet = seen((500.0, 1_000.0), agents);
        let hold = (3_000.0 * HEADROOM + JOEL_LEAST) * (1.0 - FALL);
        let f = lanes.clone().split(&quiet, 1.0);
        let h = lanes.split(
            &Seen {
                agents_held: held_to(0.1),
                ..quiet
            },
            1.0,
        );
        assert!(
            f.joel < hold - 1.0,
            "free, Joel's hold of {hold} wasn't bounded by the spare: {f:?}"
        );
        assert!(
            h.joel >= f.joel - 1.0,
            "held agents took Joel's straight lane from {} to {}",
            f.joel,
            h.joel
        );
        assert!(
            h.agents >= floor / 2.0 - 1.0,
            "held agents straight got {} under their own part",
            h.agents
        );
        assert!(
            h.joel + h.vpn + h.agents <= RATE + 1.0,
            "the lanes promised more than the rate: {h:?}"
        );
    }

    // Where their share of the split is over the floor, held agents keep
    // just that share.
    #[test]
    fn a_held_share_over_the_floor_is_what_agents_keep() {
        let agents = (waiting(4), waiting(4));
        let free = Lanes::default().split(&seen((0.0, 0.0), agents), 1.0);
        let held = Lanes::default().split(
            &Seen {
                agents_held: held_to(0.8),
                ..seen((0.0, 0.0), agents)
            },
            1.0,
        );
        assert!(
            free.agents * 0.8 > RATE * AGENTS_FLOOR + 1.0,
            "the case lands on the floor: agents free had {}",
            free.agents
        );
        assert!(
            near(held.agents, free.agents * 0.8),
            "held to four fifths, agents straight had {} of {}",
            held.agents,
            free.agents
        );
    }

    // A hold climbing back once agents straight stop waiting caps nothing:
    // capped there, at the little the split leaves them, an upload starting
    // then would get the least a class has until it queued.
    #[test]
    fn a_held_share_caps_nothing_while_agents_straight_don_t_wait() {
        let agents = (Agents::default(), waiting(4));
        let free = Lanes::default().split(&seen((1_000.0, 2_000.0), agents), 1.0);
        let mut lanes = Lanes::default();
        let held = lanes.split(
            &Seen {
                agents_held: held_to(0.5),
                ..seen((1_000.0, 2_000.0), agents)
            },
            1.0,
        );
        assert_eq!(held, free, "agents not waiting were held");
        assert!(!lanes.agents_wait_straight(), "idle agents read as waiting");
        lanes.split(&seen((1_000.0, 2_000.0), (waiting(4), waiting(4))), 1.0);
        assert!(lanes.agents_wait_straight(), "waiting agents read as idle");
        assert_eq!(held_to(1.0), None, "a whole share held agents");
    }

    // A link the controller no longer holds keeps its last reading for each
    // new rate, so a hold it carried is let go before one comes.
    #[test]
    fn agents_let_go_borrow_the_whole_rate_at_the_next_rate() {
        let mut lanes = Lanes::default();
        let seen = Seen {
            agents_held: held_to(0.5),
            ..seen((0.0, 0.0), (waiting(4), waiting(4)))
        };
        assert!(
            lanes.split(&seen, 1.0).agents_most.is_some(),
            "agents held weren't capped"
        );
        assert!(
            lanes.at(9_000.0).agents_most.is_some(),
            "a new rate let agents go"
        );
        // A split sent at a new rate holds the share the last second asked,
        // which a trace must name (follow-ups round 1's F1).
        assert!(
            (lanes.held_share() - 0.5).abs() < f64::EPSILON,
            "a new rate's split named another share"
        );
        lanes.let_agents_go();
        assert_eq!(
            lanes.at(9_000.0).agents_most,
            None,
            "agents let go stayed held"
        );
        assert!(
            (lanes.held_share() - 1.0).abs() < f64::EPSILON,
            "agents let go were named held"
        );
    }

    fn words(commands: &[Vec<String>]) -> Vec<String> {
        commands.iter().map(|c| c.join(" ")).collect()
    }

    #[test]
    fn the_tree_puts_each_lane_under_the_rate_and_lets_each_borrow_it_all() {
        let split = Split {
            joel: 1_240.4,
            vpn: 4_259.6,
            agents: 0.0,
            agents_most: None,
            nodes: 4_500.0,
            unsent: false,
        };
        let all = words(&tree("wlan0", 10_000, &split));
        let has = |line: &str| all.iter().any(|c| c == line);
        for line in [
            "tc class replace dev wlan0 parent 1: classid 1:2 htb \
             rate 10000kbit ceil 10000kbit prio 0 quantum 1514",
            "tc class replace dev wlan0 parent 1:2 classid 1:3 htb \
             rate 1240kbit ceil 10000kbit prio 0 quantum 1514",
            "tc class replace dev wlan0 parent 1:2 classid 1:4 htb \
             rate 4260kbit ceil 10000kbit prio 0 quantum 1514",
            "tc class replace dev wlan0 parent 1:2 classid 1:5 htb \
             rate 8kbit ceil 10000kbit prio 1 quantum 1514",
            "tc class replace dev wlan0 parent 1:2 classid 1:6 htb \
             rate 4500kbit ceil 10000kbit prio 0 quantum 1514",
            "tc qdisc replace dev wlan0 parent 1:3 handle 2: cake diffserv4 nat ack-filter",
            "tc qdisc replace dev wlan0 parent 1:5 handle 5: cake besteffort nat ack-filter",
            "tc qdisc replace dev wlan0 parent 1:6 handle 6: cake besteffort nat ack-filter",
            "tc filter replace dev wlan0 parent 1: protocol all prio 1 handle 1 \
             basic match meta(priority eq 0x20001) classid 1:5",
        ] {
            assert!(has(line), "no `{line}` in {all:#?}");
        }
        let held = Split {
            joel: 1_240.4,
            vpn: 7_000.0,
            agents: 1_759.6,
            agents_most: Some(1_759.6),
            nodes: 0.0,
            unsent: false,
        };
        let line = "tc class change dev wlan0 parent 1:2 classid 1:5 htb \
                    rate 1760kbit ceil 1760kbit prio 1 quantum 1514";
        assert!(
            words(&change("wlan0", 10_000, &held))
                .iter()
                .any(|c| c == line),
            "agents held for the VPN's wait still borrow past their rate"
        );
        let changed = words(&change("wlan0", 10_000, &split));
        assert!(
            changed.len() == 5 && changed.iter().all(|c| c.starts_with("tc class change")),
            "a change moves only the five classes: {changed:#?}"
        );
        assert_eq!(
            joel_rate("wlan0", Cake::At(12_000)).join(" "),
            "tc qdisc change dev wlan0 parent 1:3 handle 2: cake bandwidth 12000kbit",
            "Joel's CAKE doesn't follow the connection's rate, so it shares its tins by weight"
        );
        assert_eq!(
            joel_rate("wlan0", Cake::Unlimited).join(" "),
            "tc qdisc change dev wlan0 parent 1:3 handle 2: cake unlimited",
            "Joel's CAKE keeps a rate once nothing limits the upload"
        );
        assert_eq!(
            joel_cake(6_000, 2_000_000, 6_000),
            Cake::At(6_000),
            "held, it's shaped"
        );
        assert_eq!(
            joel_cake(1_999_999, 2_000_000, 1_990_000),
            Cake::At(1_990_000),
            "held just under the ceiling, it takes the classes' rate, not the one asked"
        );
        assert_eq!(
            joel_cake(2_000_000, 2_000_000, 2_000_000),
            Cake::Unlimited,
            "at rest, Joel's CAKE is shaped at a rate the connection never reaches"
        );
        let adopted = words(&adopt("wlan0", "shaper3", (10_000, &split), 80_000));
        let installed = words(&crate::qdisc::install(
            "wlan0",
            "shaper3",
            (10_000, &split),
            80_000,
        ));
        let roots: Vec<&String> = installed.iter().filter(|c| !adopted.contains(c)).collect();
        assert!(
            roots.len() == 2 && roots.iter().all(|c| c.contains(" root handle 1: htb")),
            "adopting puts on all but the two root HTBs, which drop what they hold: {roots:#?}"
        );
    }

    #[test]
    fn the_lanes_are_told_from_the_one_cake_they_replace() {
        let lanes = r#"[{"kind":"htb","handle":"1:","root":true},
            {"kind":"cake","handle":"2:","parent":"1:3"},
            {"kind":"fq_codel","handle":"4:","parent":"1:4"},
            {"kind":"fq_codel","handle":"10:","parent":"1:1"},
            {"kind":"cake","handle":"5:","parent":"1:5"},
            {"kind":"cake","handle":"6:","parent":"1:6"}]"#;
        let before_the_nodes = lanes.replace(
            r#",
            {"kind":"cake","handle":"6:","parent":"1:6"}"#,
            "",
        );
        let one = r#"[{"kind":"htb","handle":"1:","root":true},
            {"kind":"cake","handle":"2:","parent":"1:2"},
            {"kind":"fq_codel","handle":"10:","parent":"1:1"}]"#;
        assert!(laned(lanes), "the lanes weren't seen");
        assert!(!laned(one), "the one CAKE was taken for the lanes");
        assert!(
            !laned(&before_the_nodes),
            "lanes with no nodes' class were adopted, so the nodes' tunnels would go unclassed"
        );
        assert!(
            laned_by_any(&before_the_nodes) && laned_by_any(lanes),
            "lanes from before the nodes' class wouldn't be swept"
        );
        assert!(!laned_by_any(one), "the one CAKE was swept as lanes");
    }

    // The nodes' floor follows what their CAKE carried: all of its most
    // once its tins drop or mark, a quarter past their use otherwise,
    // falling a fifth a second, and never over half a slow network's rate.
    #[test]
    fn the_nodes_floor_follows_what_they_carry() {
        assert_eq!(node_most(10_800), 4_500);
        assert_eq!(
            node_most(3_000),
            1_500,
            "a slow network gave the nodes most of it"
        );
        assert!(
            (node_floor(4_500.0, 100.0, true) - 4_500.0).abs() < 1e-9,
            "queued nodes weren't given their most"
        );
        assert!(
            (node_floor(4_500.0, 2_000.0, false) - 2_500.0).abs() < 1e-9,
            "nodes carrying 2,000 weren't given a quarter past it"
        );
        assert!(
            (node_floor(4_500.0, 9_000.0, false) - 4_500.0).abs() < 1e-9,
            "the floor passed its most"
        );
        let mut nodes = Nodes::default();
        let at = |bytes, dropped| Some(NodeQueue { bytes, dropped });
        let first = nodes.floor(at(0, 0), 0.0, 10_800);
        assert!(first.abs() < 1e-9, "a first read gave a floor of {first}");
        // 250,000 bytes in a second is 2,000 kbit/s.
        let busy = nodes.floor(at(250_000, 0), 1.0, 10_800);
        assert!(near(busy, 2_500.0), "busy nodes got {busy}");
        // Drops a read at the same second saw still count at the next.
        let same = nodes.floor(at(260_000, 5), 1.0, 10_800);
        assert!(
            near(same, 2_500.0),
            "a read at the same second moved it to {same}"
        );
        let dropped = nodes.floor(at(300_000, 5), 2.0, 10_800);
        assert!(near(dropped, 4_500.0), "dropping nodes got {dropped}");
        // Quiet, it falls by a fifth a second rather than all at once.
        let quiet = nodes.floor(at(300_000, 5), 3.0, 10_800);
        assert!(near(quiet, 3_600.0), "a quiet second left {quiet}");
        // Half a second takes the square root of a second's fall.
        let restarted = nodes.floor(at(0, 0), 3.5, 10_800);
        assert!(
            near(restarted, 3_600.0 * 0.8_f64.sqrt()),
            "counts starting over half a second on left {restarted}"
        );
        let kept = nodes.floor(None, 5.0, 3_000);
        assert!(
            near(kept, 1_500.0),
            "a failed read on a slow link kept {kept}"
        );
        let again = nodes.floor(at(0, 0), 6.0, 10_800);
        assert!(
            near(again, 1_500.0),
            "a read after a failure was a rate: {again}"
        );
        let mut idle = again;
        for second in 7..40 {
            idle = nodes.floor(at(0, 0), f64::from(second), 10_800);
        }
        assert!(idle < 10.0, "idle nodes kept a floor of {idle}");
    }

    // The split shares out what the nodes' floor leaves, so the five classes
    // add up to the connection's rate, and idle nodes leave the VPN all of
    // what they'd have been given.
    #[test]
    fn the_split_shares_what_the_nodes_floor_leaves() {
        let busy = Seen {
            rate: 10_800.0,
            nodes: 4_500.0,
            ..Seen::default()
        };
        let idle = Seen { nodes: 0.0, ..busy };
        let (with, without) = (
            Lanes::default().split(&busy, 1.0),
            Lanes::default().split(&idle, 1.0),
        );
        assert!(
            (with.nodes - 4_500.0).abs() < 1e-9,
            "the split gave the nodes {}",
            with.nodes
        );
        let shared = |s: &Split| s.joel + s.vpn + s.agents;
        assert!(
            (shared(&with) - 6_300.0).abs() < 1.0,
            "the lanes shared {} of what 4,500 for the nodes leaves",
            shared(&with)
        );
        assert!(
            without.vpn - with.vpn > 4_000.0,
            "idle nodes still held the VPN at {} against {}",
            with.vpn,
            without.vpn
        );
        let slow = Seen {
            rate: 3_000.0,
            nodes: 2_500.0,
            ..busy
        };
        let slow = Lanes::default().split(&slow, 1.0);
        // Joel's least on each of his two lanes, 1,000, comes before them.
        assert!(
            (slow.nodes - 1_000.0).abs() < 1e-9,
            "the nodes took {} of 3,000, into what Joel needs",
            slow.nodes
        );
        let joel_busy = Seen {
            joel_straight: 4_000.0,
            ..busy
        };
        let joel_busy = Lanes::default().split(&joel_busy, 1.0);
        // He needs 4,000 with a fifth more and his least, 5,800, and his
        // least inside the VPN, 1,000: 6,800 in all.
        assert!(
            (joel_busy.nodes - 4_000.0).abs() < 1e-9,
            "the nodes took {} while Joel needed 6,800 of 10,800",
            joel_busy.nodes
        );
        let assured: Vec<u64> = classes("change", "wlan0", 10_800, &with)
            .iter()
            .skip(1)
            .filter_map(|c| {
                let at = c.iter().position(|w| w == "rate")?;
                c[at + 1].strip_suffix("kbit")?.parse().ok()
            })
            .collect();
        assert_eq!(
            assured.len(),
            4,
            "not four classes under the rate: {assured:?}"
        );
        let sum: u64 = assured.iter().sum();
        assert!(
            sum.abs_diff(10_800) <= 2 * LEAST_KBIT,
            "the classes promise {sum} kbit/s of a 10,800 connection: {assured:?}"
        );
    }

    // Waiting agents' quarter comes after Joel and the nodes: it never
    // comes out of what Joel needs, and agents' own backlog never moves the
    // nodes' floor.
    #[test]
    fn waiting_agents_take_their_quarter_after_joel_and_the_nodes() {
        let split = |joel: (f64, f64), agents: (Agents, Agents)| {
            let busy = Seen {
                rate: 10_800.0,
                nodes: 4_500.0,
                ..seen(joel, agents)
            };
            Lanes::default().split(&busy, 1.0)
        };
        let quiet = (Agents::default(), Agents::default());
        // Joel needs 5,800 straight and 1,000 inside: the nodes keep the
        // 4,000 that leaves, waiting agents or not, and agents get nothing
        // held for them.
        for agents in [
            quiet,
            (waiting(4), Agents::default()),
            (waiting(4), waiting(4)),
        ] {
            let got = split((4_000.0, 0.0), agents);
            assert!(
                near(got.nodes, 4_000.0),
                "the nodes took {} with agents {agents:?}",
                got.nodes
            );
            assert!(
                got.joel >= 5_800.0 - 1.0 && got.vpn >= 1_000.0 - 1.0,
                "Joel got {} straight and {} inside of 5,800 and 1,000",
                got.joel,
                got.vpn
            );
        }
        // With the nodes carrying 1,000 and Joel needing 5,800 and 2,200,
        // agents waiting on both lanes keep the 1,800 of their quarter of
        // the 9,800 past the nodes that Joel leaves, 900 on each.
        let partly = Seen {
            rate: 10_800.0,
            nodes: 1_000.0,
            ..seen((4_000.0, 1_000.0), (waiting(4), waiting(4)))
        };
        let partly = Lanes::default().split(&partly, 1.0);
        assert!(
            near(partly.nodes, 1_000.0),
            "the nodes took {} of the 1,000 they carry",
            partly.nodes
        );
        assert!(
            partly.joel >= 5_800.0 - 1.0
                && partly.vpn >= 2_200.0 + 900.0 - 1.0
                && partly.agents >= 900.0 - 1.0,
            "Joel got {} straight, the VPN {} of his 2,200 and agents' 900, agents straight {}",
            partly.joel,
            partly.vpn,
            partly.agents
        );
        // Needing more than three quarters of the rate, Joel gets what he'd
        // have with no nodes: they take only what agents' quarter keeps.
        let over = |nodes: f64| {
            let over = Seen {
                rate: 10_800.0,
                nodes,
                ..seen((6_000.0, 0.0), (waiting(4), Agents::default()))
            };
            Lanes::default().split(&over, 1.0)
        };
        let (with, without) = (over(4_500.0), over(0.0));
        assert!(
            near(with.joel, without.joel) && near(with.vpn, without.vpn),
            "beside the nodes Joel got {} and {}, with none {} and {}",
            with.joel,
            with.vpn,
            without.joel,
            without.vpn
        );
        assert!(
            near(with.nodes + with.agents, without.agents),
            "the nodes' {} and agents' {} aren't the {} agents had alone",
            with.nodes,
            with.agents,
            without.agents
        );
        // Joel needs 8,200 and 1,000 of 10,800, so alone agents keep the
        // 2,700 three quarters leave, and beside the nodes those take the
        // 1,600 his needs leave them, agents the 1,100 past it.
        assert!(
            near(without.agents, 2_700.0)
                && near(with.nodes, 1_600.0)
                && near(with.agents, 1_100.0),
            "agents got {} alone; beside the nodes, the nodes {} and agents {}",
            without.agents,
            with.nodes,
            with.agents
        );
        // Busy on both, Joel needs 5,800 and 2,200: the nodes keep 2,800
        // and both his lanes are whole beside agents waiting on both.
        let both = split((4_000.0, 1_000.0), (waiting(4), waiting(4)));
        assert!(
            near(both.nodes, 2_800.0),
            "the nodes took {} with Joel busy on both lanes",
            both.nodes
        );
        assert!(
            both.joel >= 5_800.0 - 1.0 && both.vpn >= 2_200.0 - 1.0,
            "Joel got {} straight and {} inside of 5,800 and 2,200",
            both.joel,
            both.vpn
        );
    }

    // On 4 December from 02:38 the nodes' relinks pressed their CAKE
    // beside agents waiting on both lanes, with Joel asleep, and the
    // relay's calls slowed from a 2.1 s median to 5.5 to 7.9. The relay's
    // pressed lane of 5,000 now comes before the nodes' floor: the VPN
    // gets it, and the nodes the 2,800 left past Joel's least, agents'
    // quarter and the relay. Taken first, the nodes' 4,500 left the VPN
    // about 4,500. A quiet relay leaves the nodes their whole floor.
    #[test]
    fn a_pressed_relay_comes_before_the_nodes_floor() {
        let split = |relay_lane: f64| {
            let relinking = Seen {
                rate: 10_800.0,
                nodes: 4_500.0,
                relay_lane,
                ..seen((0.0, 0.0), (waiting(4), waiting(30)))
            };
            Lanes::default().split(&relinking, 1.0)
        };
        let pressed = split(5_000.0);
        assert!(
            all_of(pressed, 10_800.0),
            "the classes and the nodes don't add up to the rate: {pressed:?}"
        );
        assert!(
            pressed.vpn >= 5_000.0 - 1.0,
            "a relay pressed for 5,000 beside relinking nodes was given {:.0}: {pressed:?}",
            pressed.vpn
        );
        assert!(
            near(pressed.nodes, 2_800.0),
            "the nodes kept {} beside a pressed relay, not 2,800",
            pressed.nodes
        );
        let quiet = split(1_500.0);
        assert!(
            near(quiet.nodes, 4_500.0),
            "a quiet relay took the nodes' floor down to {}",
            quiet.nodes
        );
    }

    // The classes and the nodes' floor together are the whole rate.
    fn all_of(split: Split, rate: f64) -> bool {
        near(split.joel + split.vpn + split.agents + split.nodes, rate)
            && split.joel >= 0.0
            && split.vpn >= 0.0
            && split.agents >= 0.0
            && split.nodes >= 0.0
    }

    // Beside the relay the nodes keep `NODE_KEPT`, over the 1 Mbit/s that
    // on 29 November reached no cloud node: with Joel busy, the room past
    // his needs holds nothing for the relay, and a relay asking past its
    // most at 7,200 would have taken the nodes to none. With no agent
    // waiting the room holds the relay's 5,000 at once, and the nodes keep
    // their whole floor.
    #[test]
    fn the_relay_never_takes_the_nodes_under_what_they_keep() {
        let split = |rate: f64, joel: (f64, f64), agents: (Agents, Agents), lane: f64| {
            let relinking = Seen {
                rate,
                nodes: 4_500.0,
                relay_lane: lane,
                ..seen(joel, agents)
            };
            Lanes::default().split(&relinking, 1.0)
        };
        let both = (waiting(4), waiting(30));
        let busy = split(10_800.0, (3_000.0, 0.0), both, 5_000.0);
        assert!(
            all_of(busy, 10_800.0) && near(busy.nodes, NODE_KEPT),
            "beside Joel busy and a pressed relay the nodes kept {}: {busy:?}",
            busy.nodes
        );
        assert!(
            busy.joel >= need(3_000.0) - 1.0,
            "Joel's 3,000 straight was given {} beside the relay",
            busy.joel
        );
        let past_its_most = split(7_200.0, (0.0, 0.0), both, 9_000.0);
        assert!(
            all_of(past_its_most, 7_200.0) && near(past_its_most.nodes, NODE_KEPT),
            "a relay past its most took the nodes to {}: {past_its_most:?}",
            past_its_most.nodes
        );
        let none_waiting = split(
            10_800.0,
            (0.0, 0.0),
            (Agents::default(), Agents::default()),
            5_000.0,
        );
        assert!(
            all_of(none_waiting, 10_800.0)
                && near(none_waiting.nodes, 4_500.0)
                && none_waiting.vpn >= 5_000.0 - 1.0,
            "with no agent waiting the nodes kept {} and the VPN got {}",
            none_waiting.nodes,
            none_waiting.vpn
        );
    }

    // Agents' floor is a quarter of the rate past the nodes, not of the
    // whole rate: with Joel idle and the nodes carrying 4,500 of 10,800,
    // agents held to nothing of their split keep 1,575.
    #[test]
    fn waiting_agents_floor_is_a_quarter_past_the_nodes() {
        let past = Seen {
            rate: 10_800.0,
            nodes: 4_500.0,
            agents_held: Some(0.0),
            ..seen((0.0, 0.0), (waiting(4), Agents::default()))
        };
        let past = Lanes::default().split(&past, 1.0);
        assert!(
            near(past.nodes, 4_500.0) && near(past.agents, 1_575.0),
            "the nodes took {} and agents held to nothing kept {} of the 1,575 floor",
            past.nodes,
            past.agents
        );
    }

    #[test]
    fn adopting_clears_every_filter_but_the_ingress() {
        let held = r#"[{"kind":"htb","handle":"1:","root":true},
            {"kind":"cake","handle":"5:","parent":"1:5"},
            {"kind":"ingress","handle":"ffff:","parent":"ffff:fff1"}]"#;
        let cleared: Vec<String> = unfiltered("wlan0", held)
            .iter()
            .map(|c| c.join(" "))
            .collect();
        assert_eq!(
            cleared,
            [
                "tc filter del dev wlan0 parent 1:",
                "tc filter del dev wlan0 parent 5:"
            ],
            "a kept queue's old filters would outlive the version that made them"
        );
    }
}
