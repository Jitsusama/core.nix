//! Whether real-time traffic crosses a link, from the packets CAKE's video
//! tins send, which `qdisc::video_packets` reads: a call's, a screen
//! share's, or a turn Joel typed while no call may be on, told apart by
//! whether a typed turn could go as video when they were sent.

use crate::rate::float;

/// Packets a second in the video tins, both ways together, that say a call
/// or a screen share runs: a call's audio alone is about 50 a second each
/// way, where nothing else is classed there but a turn Joel typed while no
/// call may be on. Nothing but the status and the journal read what it
/// gives.
const LIVE_PACKETS: f64 = 20.0;
/// How long after its last such second real-time traffic still counts as
/// flowing, so a pause in talk doesn't put the floor back mid-call.
const LIVE_HOLD_S: f64 = 30.0;

/// What the status and the journal say while a call's traffic flows, and
/// while a typed turn's may. The VM test looks for each.
const CALL_SAID: &str = "real-time traffic flows: a call or a screen share";
const TYPED_SAID: &str = "real-time traffic flows: a typed turn, or a call not heard as one";

/// What crosses a link's video tins, as the status and the journal name it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Flowing {
    #[default]
    Nothing,
    /// Seen in a second no typed turn could go as video in, so a call's or
    /// a screen share's.
    Call,
    /// Seen only while a typed turn could go as video, so maybe its model
    /// calls' alone, or a call's a-call-is-on didn't hear. Read as a call,
    /// every typed turn would pass for one (model calls ahead round 2's
    /// F31), and a call seen could no longer show as one.
    Typed,
}

impl Flowing {
    /// What flows, as the status gives it: whether anything does, `live`,
    /// and whether it may be a typed turn's alone, `typed`.
    pub fn of(live: bool, typed: bool) -> Self {
        match (live, typed) {
            (false, _) => Self::Nothing,
            (true, false) => Self::Call,
            (true, true) => Self::Typed,
        }
    }

    /// What the status and the journal say while it flows, and none while
    /// nothing does.
    pub fn said(self) -> Option<&'static str> {
        match self {
            Self::Nothing => None,
            Self::Call => Some(CALL_SAID),
            Self::Typed => Some(TYPED_SAID),
        }
    }
}

/// Whether real-time traffic crosses a link, from its video tins' counts.
#[derive(Clone, Debug, Default)]
pub struct RealTime {
    /// The packets counted last, and when, in seconds.
    seen: Option<(u64, f64)>,
    /// Until when a call's traffic counts as flowing.
    call_until: f64,
    /// Until when a typed turn's counts as flowing.
    typed_until: f64,
    /// Whether a typed turn could go as video at the last count.
    lifted: bool,
    /// What the last count gave.
    flowing: Flowing,
}

impl RealTime {
    /// Takes the video tins' packets, sent and received together, at `now`
    /// seconds, with whether a typed turn could go as video now, `lifted`,
    /// and gives what flows. Packets of a second a typed turn could go as
    /// video at either end of may be its own, so they count as a typed
    /// turn's; those of any other second are a call's, which then reads as
    /// one through its hold, whatever a typed turn sends. A count that
    /// starts over, as a link's queues made again do, reads as none.
    pub fn count(&mut self, packets: u64, now: f64, lifted: bool) -> Flowing {
        let typed_may_be_in = lifted || self.lifted;
        self.lifted = lifted;
        if let Some((before, at)) = self.seen {
            let seconds = (now - at).max(0.001);
            if float(packets.saturating_sub(before)) / seconds >= LIVE_PACKETS {
                let until = now + LIVE_HOLD_S;
                if typed_may_be_in {
                    self.typed_until = until;
                } else {
                    self.call_until = until;
                }
            }
        }
        self.seen = Some((packets, now));
        self.flowing = if now < self.call_until {
            Flowing::Call
        } else if now < self.typed_until {
            Flowing::Typed
        } else {
            Flowing::Nothing
        };
        self.flowing
    }

    /// What flowed at the last count.
    pub fn flowing(&self) -> Flowing {
        self.flowing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_s_packets_count_as_real_time_and_last_through_a_pause() {
        let mut live = RealTime::default();
        assert_eq!(
            live.count(0, 0.0, false),
            Flowing::Nothing,
            "nothing counted was a call"
        );
        // A call's audio, 50 packets a second each way.
        assert_eq!(
            live.count(100, 1.0, false),
            Flowing::Call,
            "a call's audio wasn't a call"
        );
        assert_eq!(
            live.flowing(),
            Flowing::Call,
            "the call counted wasn't kept"
        );
        // Silence for a while keeps it, as talk pauses.
        assert_eq!(
            live.count(100, 20.0, false),
            Flowing::Call,
            "a pause in talk ended the call"
        );
        assert_eq!(
            live.count(100, 32.0, false),
            Flowing::Nothing,
            "half a minute's silence kept the call"
        );
        assert_eq!(
            live.flowing(),
            Flowing::Nothing,
            "the call that ended was still kept"
        );
    }

    #[test]
    fn a_trickle_isn_t_real_time_and_a_count_started_over_isn_t_a_burst() {
        let mut live = RealTime::default();
        live.count(1_000, 0.0, false);
        assert_eq!(
            live.count(1_010, 1.0, false),
            Flowing::Nothing,
            "a trickle was a call"
        );
        assert_eq!(
            live.count(3, 2.0, false),
            Flowing::Nothing,
            "a count started over was a call"
        );
    }

    // A typed turn's video reads as one, never as a call, and a call seen
    // beside its hold still reads as a call.
    #[test]
    fn a_typed_turn_s_video_is_named_apart_from_a_call_s() {
        let mut live = RealTime::default();
        live.count(0, 0.0, true);
        assert_eq!(
            live.count(100, 1.0, true),
            Flowing::Typed,
            "a typed turn's video read as a call's"
        );
        // A call starts, taking the typed turn out of video: the second
        // across it may still be the turn's.
        assert_eq!(
            live.count(200, 2.0, false),
            Flowing::Typed,
            "a second a typed turn went as video in read as a call's"
        );
        assert_eq!(
            live.count(300, 3.0, false),
            Flowing::Call,
            "a call seen beside a typed turn's hold didn't read as a call"
        );
        // The call ends and the turn goes as video again: the call reads
        // through its hold, then the turn through its own, then nothing.
        assert_eq!(
            live.count(400, 4.0, true),
            Flowing::Call,
            "a typed turn's video hid a call still held"
        );
        assert_eq!(
            live.count(400, 33.5, true),
            Flowing::Typed,
            "a typed turn's video still held after a call's read as nothing"
        );
        assert_eq!(
            live.count(400, 34.5, true),
            Flowing::Nothing,
            "a typed turn's video was held past its half minute"
        );
    }

    #[test]
    fn what_flows_is_named_from_the_status() {
        for (live, typed, flowing, said) in [
            (false, false, Flowing::Nothing, None),
            (false, true, Flowing::Nothing, None),
            (true, false, Flowing::Call, Some(CALL_SAID)),
            (true, true, Flowing::Typed, Some(TYPED_SAID)),
        ] {
            assert_eq!(Flowing::of(live, typed), flowing, "{live} {typed}");
            assert_eq!(flowing.said(), said, "{flowing:?}");
        }
    }
}
