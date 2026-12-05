//! The hold on the VPN's own queue, for a wait inside its tunnel while the
//! line has room. The VPN's daemon sends what its CAKE hands it at the
//! pace its tunnel allows, so a CAKE set over that pace moves the queue
//! past it, where Joel's packets inside the VPN wait alike with agents'.
//! Held under that pace, the queue stays in the CAKE, which sends his
//! first. The link's own rate is left alone, so agents' direct lane
//! borrows what the VPN no longer takes. It is never held under what
//! goes ahead of bulk inside it, with Joel's headroom past that, up to a
//! most, nor under what the model relay sends there, up to a most of its
//! own (src/lanes.rs's `vpn_held`): Joel's own and agents' model calls, so
//! only bulk is taken back. A hold that misread the air's round trip as
//! the tunnel's would otherwise starve model calls, as on 27 November.
//! At that floor a cut lowers nothing, so a wait
//! standing there is neither cut for nor let go as a far path's: the hold
//! keeps to the floor until what goes ahead of bulk lowers it.
//!
//! The same hold, a second one, holds agents' direct lane instead while
//! they send beside the VPN's wait (src/oneway.rs): there what they send
//! is what the VPN's flow may wait behind, and they yield first.

use std::collections::VecDeque;

use crate::oneway::{ELSEWHERE_S, FAR_CUTS, FAR_MOST_S, FAR_S, VPN_MARGIN_MS};

/// Each cut takes the VPN's share of its lane this far down, never under
/// `LEAST`, and it climbs back by `RISE` of its lane a second. On 16
/// November a proof's agents filled the tunnel past what it delivered, 7
/// to 9 Mbit/s against a CAKE at 9.1, and Joel's upload inside the VPN got
/// 2 to 3% of the link.
const CUT: f64 = 0.85;
const LEAST: f64 = 0.25;
const RISE: f64 = 0.02;

/// How many of a run's last judgements a wait is held against, twice
/// `FAR_CUTS`: long enough that a far path's waver comes back to its
/// height within them, short enough that one spike is forgotten. A wait
/// that steps down and stays, or wavers slower than they span, is cut
/// toward `LEAST` until its old height passes out of them, about 20 s
/// from the run's first judgement, about 12 s after the step itself.
const HEIGHTS: usize = 6;

/// The VPN's own queue's hold: the share of its lane it's held to, and
/// what its cuts found.
#[derive(Clone, Debug)]
pub struct Hold {
    share: f64,
    /// When the wait was last judged, at most every `ELSEWHERE_S`, and
    /// what it averaged since.
    judged_at: Option<f64>,
    sum_ms: f64,
    heard: u32,
    /// Whether the last judgement found no wait, so the share climbs.
    clear: bool,
    /// The wait's means at the last `HEIGHTS` cuts while a run lasts,
    /// oldest first.
    heights: VecDeque<f64>,
    /// Cuts while a run lasts.
    cuts: u32,
    /// The wait's mean that set the last cut, for saying.
    waited_ms: f64,
    unheeded_until: f64,
    unheeded_for: f64,
    /// The share at or under which a cut no longer lowers the VPN's CAKE,
    /// which src/lanes.rs's `vpn_held` keeps over what goes ahead of bulk.
    least: f64,
}

impl Default for Hold {
    fn default() -> Hold {
        Hold {
            share: 1.0,
            judged_at: None,
            sum_ms: 0.0,
            heard: 0,
            clear: true,
            heights: VecDeque::new(),
            cuts: 0,
            waited_ms: 0.0,
            unheeded_until: f64::NEG_INFINITY,
            unheeded_for: 0.0,
            least: 0.0,
        }
    }
}

impl Hold {
    /// The share of its lane the VPN's own queue is held to.
    pub fn share(&self) -> f64 {
        self.share
    }

    /// The wait inside the tunnel that set the last cut, in ms.
    pub fn waited_ms(&self) -> f64 {
        self.waited_ms
    }

    /// Takes the share at or under which the VPN's CAKE stays at its floor,
    /// `vpn_held`'s for what goes ahead of bulk, whatever the share.
    pub fn floor(&mut self, least: f64) {
        self.least = least;
    }

    /// Whether a wait at `at` is heeded: not while one its cuts didn't
    /// lower goes unheeded.
    pub fn heeding(&self, at: f64) -> bool {
        at >= self.unheeded_until
    }

    /// Steps the hold `dt` seconds on to `at`, with the VPN's wait past
    /// the line in ms when it's the tunnel's, or none, and the wait past
    /// which a queue counts as standing. A wait cuts the share every
    /// `ELSEWHERE_S` it averages past `late_ms`. Once `FAR_CUTS` cuts
    /// have passed, a wait back within the margin of the highest of the
    /// last `HEIGHTS` shows a far path no hold drains, which goes unheeded
    /// a while, as the controller's own far rule does.
    pub fn step(&mut self, at: f64, dt: f64, waiting: Option<f64>, late_ms: f64) {
        let waiting = waiting.filter(|_| at >= self.unheeded_until);
        if let Some(ms) = waiting {
            self.sum_ms += ms;
            self.heard += 1;
        }
        let judged_at = *self.judged_at.get_or_insert(at);
        if at - judged_at < ELSEWHERE_S {
            self.rise(dt);
            return;
        }
        let mean = self.sum_ms / f64::from(self.heard.max(1));
        let standing = self.heard > 0 && mean > late_ms;
        (self.judged_at, self.sum_ms, self.heard) = (Some(at), 0.0, 0);
        self.clear = !standing;
        if !standing {
            // Drained, or never there: a run of cuts ends, and a far path
            // found again later is unheeded for the first while again.
            if self.cuts > 0 {
                self.unheeded_for = 0.0;
            }
            self.end_run();
            self.rise(dt);
            return;
        }
        // A tunnel's queue, cut under its pace, drains and never comes back
        // to a height it had while the cuts go on, though it may refill
        // short of it. A far path's wait wavers about where it stands and
        // keeps coming back. Judged window against window, each dip of a
        // waver read as a drain: on 26 November a 68 ms wait held the VPN's
        // queue at 37% of its lane, while the link carried about 8 of its
        // 10.8 Mb/s and the agents inside the VPN waited three seconds on
        // average. A cut never ends the doubling of the time a far path
        // goes unheeded: only a run that drains does.
        // Held to its floor, a cut lowers nothing, so a tunnel's queue can't
        // drain and would read as a far path: let go, the VPN's whole lane
        // went to bulk for up to `FAR_MOST_S` (model calls ahead round 4's
        // F7). The hold stays at the floor instead, until what goes ahead
        // of bulk lowers it. The run ends there, so the waits it rose to
        // while held aren't judged against those before (model calls ahead
        // round 5's F14).
        if self.share <= self.least {
            self.end_run();
            return;
        }
        let height = self
            .heights
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        if self.cuts >= FAR_CUTS && mean >= height - VPN_MARGIN_MS {
            self.unheeded_for = (self.unheeded_for * 2.0).clamp(FAR_S, FAR_MOST_S);
            self.unheeded_until = at + self.unheeded_for;
            self.end_run();
            (self.share, self.clear) = (1.0, true);
            return;
        }
        if self.heights.len() == HEIGHTS {
            self.heights.pop_front();
        }
        self.heights.push_back(mean);
        self.cuts += 1;
        self.waited_ms = mean;
        self.share = (self.share * CUT).max(LEAST);
    }

    fn end_run(&mut self) {
        self.heights.clear();
        self.cuts = 0;
    }

    fn rise(&mut self, dt: f64) {
        if self.clear {
            self.share = (self.share + RISE * dt).min(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LATE_MS: f64 = 15.0;
    const DT: f64 = 0.1;

    fn run(hold: &mut Hold, from: f64, seconds: f64, waiting: impl Fn(f64, f64) -> Option<f64>) {
        let mut at = from;
        while at < from + seconds {
            let ms = waiting(at, hold.share());
            hold.step(at, DT, ms, LATE_MS);
            at += DT;
        }
    }

    /// A tunnel whose pace is under 0.29 of the VPN's lane: past that, the
    /// wait grows with the share, and under it, it drains.
    fn slow_tunnel(share: f64) -> f64 {
        (400.0 * share - 115.0).max(0.0)
    }

    #[test]
    fn a_standing_wait_cuts_the_share_every_two_seconds_until_it_drains() {
        let mut hold = Hold::default();
        run(&mut hold, 0.0, 3.0, |_, share| Some(slow_tunnel(share)));
        assert!(
            (hold.share() - CUT).abs() < 0.01,
            "two seconds' wait took the share to {:.3}",
            hold.share()
        );
        run(&mut hold, 3.0, 120.0, |_, share| Some(slow_tunnel(share)));
        // The wait counts as late past 0.325 of the lane, and the share
        // climbs on for a judgement's two seconds, 0.04, before it's cut.
        assert!(
            (LEAST..0.37).contains(&hold.share()),
            "a tunnel paced at 0.29 of the lane left the share at {:.3}",
            hold.share()
        );
    }

    // Held to a floor over its tunnel's pace, the queue can't drain, and
    // its wait stands where it was, as a far path's does. The hold keeps
    // to the floor rather than letting the VPN's lane go to bulk, and cuts
    // on to the tunnel's pace once the floor comes down.
    #[test]
    fn a_tunnel_under_the_floor_keeps_its_hold_until_the_floor_comes_down() {
        const FLOOR: f64 = 0.5;
        let mut hold = Hold::default();
        hold.floor(FLOOR);
        run(&mut hold, 0.0, 120.0, |_, share| {
            Some(slow_tunnel(share.max(FLOOR)))
        });
        // At the floor it neither lets go nor cuts on (round 5's F19).
        assert!(
            (FLOOR * CUT..=FLOOR).contains(&hold.share()),
            "a tunnel held at its floor left the share at {:.3}",
            hold.share()
        );
        hold.floor(0.0);
        run(&mut hold, 120.0, 120.0, |_, share| Some(slow_tunnel(share)));
        assert!(
            (LEAST..0.37).contains(&hold.share()),
            "a tunnel paced at 0.29 of the lane left the share at {:.3} once its floor came down",
            hold.share()
        );
    }

    // A run cut down to the floor, draining as it went, ends there: the
    // wait it rises to while held is no far path's coming back to a height,
    // so once the floor comes down the hold cuts on rather than letting go
    // (model calls ahead round 5's F14).
    #[test]
    fn a_run_held_at_the_floor_is_not_judged_by_the_heights_before_it() {
        const FLOOR: f64 = 0.5;
        let mut hold = Hold::default();
        hold.floor(FLOOR);
        judged(&mut hold, 0.0, &[285.0, 225.0, 174.0, 130.0, 94.0]);
        assert!(
            hold.share() <= FLOOR,
            "a draining run left the share at {:.3}, over its floor",
            hold.share()
        );
        judged(&mut hold, 10.0, &[300.0, 300.0, 300.0]);
        hold.floor(0.0);
        judged(&mut hold, 16.0, &[300.0]);
        assert!(
            hold.share() < FLOOR,
            "the first judgement after the floor came down let the share go to {:.3}",
            hold.share()
        );
    }

    #[test]
    fn a_wait_no_cut_lowers_lets_the_share_go_and_goes_unheeded() {
        let mut hold = Hold::default();
        run(&mut hold, 0.0, 12.0, |_, _| Some(120.0));
        assert!(
            (hold.share() - 1.0).abs() < f64::EPSILON,
            "a far path's wait held the share at {:.3}",
            hold.share()
        );
        run(&mut hold, 12.0, 60.0, |_, _| Some(120.0));
        assert!(
            (hold.share() - 1.0).abs() < f64::EPSILON,
            "an unheeded far path cut the share to {:.3}",
            hold.share()
        );
    }

    /// Steps a hold never stepped through judgements whose two seconds
    /// each read the next of `waits`, in ms, from 0 s, judging the last
    /// too. Its step is a power of two's part of a second, so each
    /// judgement falls on its window's end exactly and takes in that
    /// window's waits alone; a hold judged before keeps its own phase,
    /// which would split the windows (a cut takes the wait lower round
    /// 4's F61 and F75). Answers the least share it came to. Each window
    /// is found from the last, so a long run costs its steps alone.
    fn judged(hold: &mut Hold, waits: &[f64]) -> f64 {
        const STEP: f64 = 0.125;
        assert!(
            hold.judged_at.is_none(),
            "a hold judged at {:?} can't be stepped window by window",
            hold.judged_at
        );
        let mut least = hold.share();
        let mut at = 0.0;
        let end = waits.iter().fold(0.0, |end, _| end + ELSEWHERE_S);
        // The window read, and when the next begins: a step at its start
        // still reads the window before.
        let (mut window, mut next_at) = (0, ELSEWHERE_S);
        while at <= end {
            while window + 1 < waits.len() && next_at < at {
                window += 1;
                next_at += ELSEWHERE_S;
            }
            hold.step(at, STEP, Some(waits[window]), LATE_MS);
            least = least.min(hold.share());
            at += STEP;
        }
        least
    }

    // A far path's wait wavers from one judgement to the next and comes
    // back to its height, so its cuts are let go, whichever wait the cycle
    // starts on and however far its peak is past its trough, rather than
    // taking the share to its least and holding it there.
    #[test]
    fn a_wavering_wait_no_cut_lowers_lets_the_share_go() {
        let cycles: [&[f64]; 4] = [
            &[68.0, 60.0, 74.0],
            &[18.0, 40.0, 25.0],
            &[20.0, 45.0, 30.0, 22.0],
            &[60.0, 62.0, 70.0, 64.0, 58.0],
        ];
        for cycle in cycles {
            for first in 0..cycle.len() {
                let waits: Vec<f64> = (first..first + 20)
                    .map(|window| cycle[window % cycle.len()])
                    .collect();
                let mut hold = Hold::default();
                let least = judged(&mut hold, &waits);
                // Seven cuts at most, 0.321 of the lane, where the old
                // rule's went on to the least and stayed.
                assert!(
                    least > 0.3,
                    "a far path wavering through {cycle:?} from its {first}th wait cut the \
                     share to {least:.3}"
                );
                assert!(
                    (hold.share() - 1.0).abs() < f64::EPSILON,
                    "a far path wavering through {cycle:?} from its {first}th wait held the \
                     share at {:.3}",
                    hold.share()
                );
            }
        }
    }

    // One spike sets a height the waver never comes back to, and a far
    // wait that steps down and stays sets one it doesn't, but only for
    // `HEIGHTS` judgements: then each is forgotten, and the cuts are let
    // go all the same. On the way they take the share to its least for a
    // judgement or two, the cost of a height kept that long (a cut takes
    // the wait lower round 4's F56, F60 and F69).
    #[test]
    fn a_far_wait_s_spike_or_step_down_is_forgotten() {
        let spike = [
            70.0, 150.0, 68.0, 72.0, 66.0, 70.0, 68.0, 74.0, 66.0, 70.0, 68.0, 74.0, 66.0,
        ];
        let step_down = [
            80.0, 80.0, 80.0, 60.0, 60.0, 60.0, 60.0, 60.0, 60.0, 60.0, 60.0, 60.0, 60.0,
        ];
        for waits in [spike, step_down] {
            let mut hold = Hold::default();
            let least = judged(&mut hold, &waits);
            assert!(
                (hold.share() - 1.0).abs() < f64::EPSILON,
                "a far wait through {waits:?} held the share at {:.3}, from a least of \
                 {least:.3}",
                hold.share()
            );
        }
    }

    // A tunnel that slows mid-run refills, its wait climbing over the low
    // the cuts took it to, and drains again under cuts, short of a height
    // it had. The queue first grows over the tunnel's pace, too. Each
    // drain keeps its hold while any of the last `HEIGHTS` judgements
    // stood more than the margin over its wait. The second case is the
    // short drain below cut off at eight judgements, four before it is
    // let go (a height held in tests round 1's F10).
    #[test]
    fn a_refilled_tunnel_drains_again_under_its_cuts() {
        let refills: [&[f64]; 4] = [
            &[100.0, 40.0, 20.0, 60.0, 45.0, 30.0, 30.0, 30.0],
            &[100.0, 40.0, 20.0, 35.0, 28.0, 22.0, 22.0, 22.0],
            &[50.0, 80.0, 100.0, 90.0, 70.0, 55.0, 58.0, 52.0, 50.0, 48.0],
            &[
                100.0, 40.0, 20.0, 60.0, 45.0, 30.0, 50.0, 35.0, 25.0, 45.0, 30.0, 20.0,
            ],
        ];
        for waits in refills {
            let mut hold = Hold::default();
            let least = judged(&mut hold, waits);
            assert!(
                hold.share() < 0.5,
                "a tunnel draining again after a refill through {waits:?} was let go, at \
                 {:.3} from a least of {least:.3}",
                hold.share()
            );
        }
    }

    // A drain that stops short of the late mark leaves a wait the cuts no
    // longer lower, which reads as far once the height it drained from has
    // passed out of the last `HEIGHTS` (a cut takes the wait lower round
    // 4's F63 and F72).
    #[test]
    fn a_drain_that_stops_short_is_let_go_once_its_height_is_forgotten() {
        let waits = [
            100.0, 40.0, 20.0, 35.0, 28.0, 22.0, 22.0, 22.0, 22.0, 22.0, 22.0, 22.0,
        ];
        let mut hold = Hold::default();
        let least = judged(&mut hold, &waits);
        assert!(
            (hold.share() - 1.0).abs() < f64::EPSILON,
            "a wait standing at 22 ms under its cuts held the share at {:.3}, from a least of \
             {least:.3}",
            hold.share()
        );
    }

    // Each far path found again is unheeded twice as long as the last, up
    // to `FAR_MOST_S`: a wavering wait's cuts don't start it over.
    #[test]
    fn a_far_path_found_again_goes_unheeded_longer() {
        let mut hold = Hold::default();
        let waits: Vec<f64> = (0..350)
            .map(|window| [68.0, 60.0, 74.0][window % 3])
            .collect();
        judged(&mut hold, &waits);
        assert!(
            hold.unheeded_for > FAR_S,
            "a far path found a second time went unheeded only {:.0} s",
            hold.unheeded_for
        );
        let mut hold = Hold::default();
        let waits: Vec<f64> = (0..3000)
            .map(|window| [68.0, 60.0, 74.0][window % 3])
            .collect();
        judged(&mut hold, &waits);
        assert!(
            (hold.unheeded_for - FAR_MOST_S).abs() < f64::EPSILON,
            "a far path found again and again went unheeded {:.0} s, not at most \
             {FAR_MOST_S:.0}",
            hold.unheeded_for
        );
    }

    // A run that drains is a tunnel's own queue, not a far path, so the
    // next far path found is unheeded for the first while again.
    #[test]
    fn a_run_that_drains_starts_the_unheeded_time_over() {
        let mut hold = Hold {
            unheeded_for: FAR_MOST_S,
            ..Hold::default()
        };
        judged(&mut hold, &[100.0, 60.0, 10.0]);
        assert!(
            hold.unheeded_for.abs() < f64::EPSILON,
            "a run that drained left the unheeded time at {:.0} s",
            hold.unheeded_for
        );
    }

    #[test]
    fn the_share_climbs_back_once_nothing_waits() {
        let mut hold = Hold::default();
        run(&mut hold, 0.0, 30.0, |_, share| Some(slow_tunnel(share)));
        let low = hold.share();
        assert!(low < 0.5, "thirty seconds' wait held the share at {low:.3}");
        run(&mut hold, 30.0, 45.0, |_, _| None);
        assert!(
            (hold.share() - 1.0).abs() < f64::EPSILON,
            "forty-five clear seconds left the share at {:.3}, from {low:.3}",
            hold.share()
        );
    }
}
