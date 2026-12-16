//! Brakes the system's builds, agents' jobs and the agents themselves
//! while a call is on, so a call never shares the processors with them.
//!
//! At 13:09 on 16 November a call ran beside a load of 63 to 105, with
//! the processors' some-pressure at 63% over a minute: Nix building work
//! here in build.slice and agents' work in jobs.slice. Their low weights
//! give way to the call's app only once it asks, and a call's audio and
//! video ask in bursts too short to win back a processor taken by a
//! compile. So through a call each of the two is held to a quarter of
//! the processors by a quota, and given them all back once it ends, as
//! [`calls::Call`] says, a few seconds after the microphone closes.
//!
//! On 8 December a call ran twenty minutes with both braked and the
//! laptop's 16 processors still 1 to 2% idle, its load 41 to 52, and
//! PipeWire counted the browser's microphone running dry 10 to 21 times
//! a minute: agents.slice, the sessions and the node that carries them,
//! held 5 to 6 processors under no brake. Held by hand to 4, with jobs
//! held lower, the microphone ran dry once a minute and then not at all.
//! So a call here holds agents.slice to a quarter as well, which on 16
//! processors leaves 4 to the call and what Joel uses beside it. The
//! quota is the whole slice's, and the slice holds more than agents: the
//! kitty that draws every session's window, the window Joel is at and
//! the node stand still with them, for what is left of each tenth of a
//! second, once the slice has spent its share. The hand's brake paid
//! that too, unmeasured; a machine that won't pay it gives agents.slice
//! a share of 100 with `--brake`, every processor, which brakes nothing.
//! A call on another of his machines brakes builds and jobs alone, as
//! [`ELSEWHERE`] says: its microphone isn't here, and his sessions here
//! are held back for nothing.
//!
//! All are set as runtime properties, gone at the next boot: jobs.slice
//! and agents.slice on the account's own manager, build.slice on the
//! system's, which work-slices.rules lets an administrator set without a
//! password.
//!
//! A quota a slice holds as a call begins is somebody's: a hand's, set
//! to hold jobs down through a heavy afternoon. On 8 December a call's
//! end wrote jobs.slice's quota to none over the one a hand had set
//! that afternoon, and jobs could take every processor again with
//! nobody told.
//! So what a slice holds as it's braked is kept, the brake never raises
//! it, and the call's end puts it back. One laid or changed while the
//! call is on is somebody's as well, and is what its end leaves: under
//! the brake's it holds at once, and over it the slice is braked again
//! till then. The brake's own is told by the quotas it gave the slice,
//! kept rather than worked out again, which another count of processors
//! would move; a quota equal to one of them can't be told from the
//! brake's, and goes with it, a hand's own among them where it stood
//! under the brake's and a set that failed gave it back.
//! A quota that stood and is cleared mid-call is laid on again, since
//! nothing says who cleared it, in the wait after a let-go that failed
//! too: a hand lifts its own outside a call.
//! It's kept in memory alone: a sorter that stops gives each slice back
//! to no quota, as the unit's stop does, and one that starts takes a
//! quota equal to the brake's own for a brake left behind. A brake left
//! at another share, or another account's sorter's on builds, reads as
//! a quota that stood, and is put back.
//!
//! On 15 December the laptop ran 34 minutes off its dock at 34 W with a
//! terminal and a browser in use, and nine tenths of what it drew
//! wasn't Joel's: 87% of one processor of it sat in jobs.slice, and a
//! build or a gate begun there would have taken every processor. So
//! while the machine runs on its battery, as src/power.rs reads it,
//! builds and jobs are each held to one processor, call or none: half
//! of one, laid by hand that night, starved the doors a cloud machine's
//! checks wait on (a read timed for 00:04:00Z missed its second, and
//! plain calls took fifteen to thirty seconds where they take one), and
//! one whole missed none. The agents are left free on battery, since
//! their slice's quota stops the window Joel is at; what they draw at
//! rest is each program's own to mend. Under a call the lesser of the
//! call's quota and the battery's holds, and the slice is set again as
//! the dock comes or goes ([`Brake::asks`]). The battery's quota is the
//! brake's own as a call's is: kept through a hand's as a call's is,
//! let go at the dock, and taken for a brake left behind by a sorter
//! that starts.
//!
//! Each slice is followed apart, since one can be set while another
//! fails, and one whose set failed is unknown until it's set again. A
//! sorter starts from what each slice's cpu.max reads: one holding the
//! brake's own quota is a brake a sorter before it left, and is let go
//! with no call on; any other is left as it is. The unit lets each go as
//! it stops, too.
//!
//! Through a call each braked slice's cpu.max is read on every look, and
//! one found with no quota or a larger one is set again, waiting as a
//! refusal does when it was found so within the last wait: on 16 November
//! the two then braked read max by 16:19 of a call braked at 15:58, nothing having
//! said it let them go, and a brake set only as a call began never came
//! back.
//!
//! Long because most of it is its tests, each replaying a day's fault
//! beside the rule above that answers it.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The slices braked through a call: which manager each is on, `--user`
/// or `--system`, and the slice.
pub const BRAKED: [(&str, &str); 3] = [
    ("--user", "jobs.slice"),
    ("--system", "build.slice"),
    ("--user", "agents.slice"),
];

/// Whether a call on another of the person's machines brakes each slice
/// of [`BRAKED`], by its place there: builds and jobs, which load the
/// network and the fans beside that call, and not the agents.
pub const ELSEWHERE: [bool; BRAKED.len()] = [true, true, false];

/// The share of the processors each slice of [`BRAKED`] is held to
/// through a call, by its place there, as a percentage, unless `--brake`
/// gives it another: a quarter each, which on 16 processors leaves 4.
/// Each is rounded up to whole processors ([`quota`]), so on 6 or fewer
/// the three together are held to every processor, a brake on each and
/// none on their sum.
pub const SHARES: [u64; BRAKED.len()] = [25; BRAKED.len()];

/// Which slices of [`BRAKED`] are braked, by their places there, with a
/// call `here`, the hourly test call `testing`, which brakes as a call
/// here does so it measures what Joel's calls see, or a call `elsewhere`.
pub fn wanted(here: bool, testing: bool, elsewhere: bool) -> [bool; BRAKED.len()] {
    ELSEWHERE.map(|there_too| here || testing || (elsewhere && there_too))
}

/// Whether the machine running on its battery brakes each slice of
/// [`BRAKED`], by its place there: builds and jobs, which are agents'
/// work, and not the agents, whose slice holds the kitty that draws the
/// window Joel is at.
pub const BATTERY: [bool; BRAKED.len()] = [true, true, false];

/// What a slice of [`BATTERY`] is held to while the machine runs on its
/// battery: one processor's time, in microseconds each second.
pub const BATTERY_QUOTA: u64 = 1_000_000;

/// Which slices of [`BRAKED`] are braked, by their places there: those
/// `calls` brake, as [`wanted`] says, and on `battery` those of
/// [`BATTERY`].
pub fn braked(calls: [bool; BRAKED.len()], battery: bool) -> [bool; BRAKED.len()] {
    let mut braked = calls;
    for (braked, on_battery) in braked.iter_mut().zip(BATTERY) {
        *braked |= battery && on_battery;
    }
    braked
}

/// What each slice of [`BRAKED`] is held to while braked, by its place
/// there: its own of `quotas` where `calls` brake it, [`BATTERY_QUOTA`]
/// where the `battery` does, and the lesser where both do.
pub fn held(
    calls: [bool; BRAKED.len()],
    battery: bool,
    quotas: [u64; BRAKED.len()],
) -> [u64; BRAKED.len()] {
    let mut held = quotas;
    for place in 0..BRAKED.len() {
        if battery && BATTERY[place] {
            held[place] = if calls[place] {
                quotas[place].min(BATTERY_QUOTA)
            } else {
                BATTERY_QUOTA
            };
        }
    }
    held
}

/// A quota systemd reads as none.
const UNLIMITED: u64 = u64::MAX;

/// How long a slice that couldn't be set waits to be tried again, so a
/// refusal costs two busctl runs and two journal lines a minute rather
/// than a second.
pub const AGAIN: Duration = Duration::from_secs(30);

/// A quota of `share` hundredths of `processors`, rounded up to a whole
/// one, in microseconds of processor time each second, as systemd's
/// `CPUQuotaPerSecUSec` takes.
pub fn quota(processors: usize, share: u64) -> u64 {
    let processors = u64::try_from(processors).unwrap_or(u64::MAX);
    let held = processors.saturating_mul(share).div_ceil(100).max(1);
    held.saturating_mul(1_000_000)
}

/// The quota of each slice of [`BRAKED`], by its place there, on a
/// machine of `processors`, each held to its share of `shares`.
pub fn quotas(processors: usize, shares: [u64; BRAKED.len()]) -> [u64; BRAKED.len()] {
    shares.map(|share| quota(processors, share))
}

/// The cgroup folder of the slice at `place` in [`BRAKED`]: the system's
/// under `cgroups`, the account's under its manager's folder, `manager`.
pub fn cgroup(place: usize, cgroups: &Path, manager: &Path) -> PathBuf {
    let (on, slice) = BRAKED[place];
    if on == "--user" {
        manager.join(slice)
    } else {
        cgroups.join(slice)
    }
}

/// A slice's `cpu.max`, as read, in microseconds each second, as
/// [`quota`] gives it, or none when it holds no quota.
fn per_second(cpu_max: &str) -> Option<u64> {
    let mut words = cpu_max.split_whitespace().map(str::parse::<u64>);
    let (Some(Ok(most)), Some(Ok(period))) = (words.next(), words.next()) else {
        return None;
    };
    (period > 0).then(|| most.saturating_mul(1_000_000) / period)
}

/// Whether a slice's `cpu.max`, as read, holds it to `quota` or less.
pub fn holds(cpu_max: &str, quota: u64) -> bool {
    per_second(cpu_max).is_some_and(|held| held <= quota)
}

/// The quota a slice is given: while it's `braked` its `quota`, or what
/// `stood` on it as the call began where that's less, so the brake never
/// loosens a slice; once it isn't, what stood, and none where nothing
/// did.
pub fn quota_for(braked: bool, quota: u64, stood: Option<u64>) -> u64 {
    match (braked, stood) {
        (true, Some(stood)) => quota.min(stood),
        (true, None) => quota,
        (false, stood) => stood.unwrap_or(UNLIMITED),
    }
}

/// Where the brake stands on each slice of [`BRAKED`], by its place there:
/// braked or let go as last set, or unknown, when setting it last failed,
/// and when it was last found let go mid-call.
#[derive(Default)]
pub struct Brake {
    stands: [Option<bool>; BRAKED.len()],
    /// When a set last failed, and whether it was to brake.
    failed: [Option<(Instant, bool)>; BRAKED.len()],
    lost: [Option<Instant>; BRAKED.len()],
    /// The quota each slice held as the brake took it, which a call's
    /// end puts back: none where it held none or couldn't be read, and
    /// where a sorter before this one braked it.
    stood: [Option<u64>; BRAKED.len()],
    /// The quota the brake's last set said to land gave each slice, or
    /// the one a sorter before left on it: the brake's own until the
    /// slice is let go or reads another, which has written over it.
    landed: [Option<u64>; BRAKED.len()],
    /// The quotas given each slice by sets not yet said to land, the
    /// newest last: each the brake's own as well, since a set that
    /// failed can land late, after somebody's was read too, until a set
    /// lands or the slice is let go.
    tried: [Vec<u64>; BRAKED.len()],
    /// The quota last asked of each slice wanted braked, and none of
    /// one that wasn't: a call's own, the battery's, or the lesser.
    asked: [Option<u64>; BRAKED.len()],
}

impl Brake {
    /// A brake starting from what `read` finds of each slice's cpu.max:
    /// braked where it holds exactly its quota of `quotas`, or the
    /// battery's where the battery brakes it, the brake's own, and let
    /// go otherwise, so a quota something else set, or none, is left
    /// alone.
    pub fn found(read: impl Fn(usize) -> Option<String>, quotas: [u64; BRAKED.len()]) -> Brake {
        let mut brake = Brake::default();
        for (place, quota) in quotas.into_iter().enumerate() {
            let reads = read(place).and_then(|cpu_max| per_second(&cpu_max));
            let ours =
                reads.filter(|&reads| reads == quota || (BATTERY[place] && reads == BATTERY_QUOTA));
            brake.stands[place] = Some(ours.is_some());
            brake.landed[place] = ours;
        }
        brake
    }

    /// The places in [`BRAKED`] of the slices to set `now`, each braked
    /// or not as `wanted` says of its place: those not already standing
    /// so, but for one whose set the same way failed less than [`AGAIN`]
    /// ago. A let-go that failed as a call ended doesn't hold back the
    /// brake for the next.
    pub fn due(&self, wanted: [bool; BRAKED.len()], now: Instant) -> Vec<usize> {
        (0..BRAKED.len())
            .filter(|&slice| self.stands[slice] != Some(wanted[slice]))
            .filter(|&slice| {
                self.failed[slice].is_none_or(|(at, braking)| {
                    braking != wanted[slice] || now.saturating_duration_since(at) >= AGAIN
                })
            })
            .collect()
    }

    /// The quota that stands on the slice at `slice` but for the brake,
    /// `quota` there: taken from `cpu_max`, as just read, when the slice
    /// is about to be braked from standing let go, and kept until it's
    /// let go again. After that, as the brake is tried again, set again
    /// or let go, a quota read that the brake didn't give the slice is
    /// somebody's, laid through the call, and is kept instead. No quota
    /// read isn't taken so, since nothing says who cleared it, and one
    /// the brake gave is its own whether its set was said to land or
    /// failed, since a set that failed can land late. Somebody's read
    /// has written over the quota that landed, which is the brake's no
    /// longer, and over none a set that failed may yet lay.
    pub fn stood(
        &mut self,
        slice: usize,
        calling: bool,
        quota: u64,
        cpu_max: Option<&str>,
    ) -> Option<u64> {
        let reads = cpu_max.and_then(per_second);
        let tried = &mut self.tried[slice];
        let own =
            reads.is_none_or(|reads| self.landed[slice] == Some(reads) || tried.contains(&reads));
        if !own {
            self.stood[slice] = reads;
            self.landed[slice] = None;
        }
        if calling {
            let lays = quota_for(true, quota, self.stood[slice]);
            tried.retain(|&given| given != lays);
            tried.push(lays);
        }
        self.stood[slice]
    }

    /// The slice at `slice` now stands as `calling` asks. Braked, it
    /// holds the quota last given it, and one given before is the
    /// brake's no longer. Let go, it holds what stood again, which is
    /// kept no longer.
    pub fn set(&mut self, slice: usize, calling: bool) {
        self.stands[slice] = Some(calling);
        self.failed[slice] = None;
        let given = self.tried[slice].pop();
        self.tried[slice].clear();
        if calling {
            self.landed[slice] = given.or(self.landed[slice]);
        } else {
            self.stood[slice] = None;
            self.landed[slice] = None;
        }
    }

    /// Setting the slice at `slice` failed `now`, `calling` or not. It may
    /// have landed late, as a set that timed out can, so it's unknown
    /// until set again.
    pub fn failed(&mut self, slice: usize, calling: bool, now: Instant) {
        self.stands[slice] = None;
        self.failed[slice] = Some((now, calling));
    }

    /// The places of the slices the brake set, and `wanted` still asks
    /// braked, that `read` finds with no quota or more than its own of
    /// `quotas` at `now`, each of which is set again:
    /// on this look, or once it has waited, when it was found so within
    /// the last wait too, so something clearing it over and over isn't
    /// fought every second. One whose cpu.max can't be read is taken to
    /// hold, and one the brake let go isn't read. Nor is one about to be
    /// let go, as the agents are when a call here ends beside one
    /// elsewhere: found cleared, it would be said braked again as it was
    /// let go.
    pub fn check(
        &mut self,
        read: impl Fn(usize) -> Option<String>,
        wanted: [bool; BRAKED.len()],
        quotas: [u64; BRAKED.len()],
        now: Instant,
    ) -> Vec<usize> {
        let lost: Vec<usize> = (0..BRAKED.len())
            .filter(|&place| wanted[place] && self.stands[place] == Some(true))
            .filter(|&place| read(place).is_some_and(|cpu_max| !holds(&cpu_max, quotas[place])))
            .collect();
        for &place in &lost {
            let again =
                self.lost[place].is_some_and(|at| now.saturating_duration_since(at) < AGAIN);
            self.stands[place] = None;
            self.failed[place] = again.then_some((now, true));
            self.lost[place] = Some(now);
        }
        lost
    }

    /// Takes `quotas` as what each slice `wanted` braked is held to from
    /// now. One standing braked at another the brake asked of it before
    /// is due again, since what brakes it has changed: the battery
    /// beginning or ending under a call, or a call under the battery.
    pub fn asks(&mut self, wanted: [bool; BRAKED.len()], quotas: [u64; BRAKED.len()]) {
        for place in 0..BRAKED.len() {
            if !wanted[place] {
                self.asked[place] = None;
                continue;
            }
            let before = self.asked[place].replace(quotas[place]);
            let moved = before.is_some_and(|before| before != quotas[place]);
            if moved && self.stands[place] == Some(true) {
                self.stands[place] = None;
            }
        }
    }

    /// Whether every slice stands as `wanted` says of its place.
    pub fn stands(&self, wanted: [bool; BRAKED.len()]) -> bool {
        self.stands
            .iter()
            .zip(wanted)
            .all(|(stands, wanted)| *stands == Some(wanted))
    }
}

/// What busctl is given to set `slice`'s quota on `manager` to `quota`, as
/// a runtime property, refused rather than asking for a password and
/// given up after 5 s, since the sorter's loop would wait on either.
pub fn quota_call(manager: &str, slice: &str, quota: u64) -> Vec<String> {
    let quota = quota.to_string();
    [
        manager,
        "--quiet",
        "--allow-interactive-authorization=no",
        "--timeout=5",
        "call",
        "org.freedesktop.systemd1",
        "/org/freedesktop/systemd1",
        "org.freedesktop.systemd1.Manager",
        "SetUnitProperties",
        "sba(sv)",
        slice,
        "true",
        "1",
        "CPUQuotaPerSecUSec",
        "t",
        &quota,
    ]
    .iter()
    .map(|arg| (*arg).to_string())
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every slice braked, as a call here asks, and none.
    const ALL: [bool; BRAKED.len()] = [true; BRAKED.len()];
    const NONE: [bool; BRAKED.len()] = [false; BRAKED.len()];
    /// A quarter of 16 processors for each slice.
    const QUOTAS: [u64; BRAKED.len()] = [4_000_000; BRAKED.len()];

    #[test]
    fn a_call_starting_brakes_and_its_end_lets_go() {
        let now = Instant::now();
        let mut brake = Brake::default();
        for place in 0..BRAKED.len() {
            brake.set(place, false);
        }
        assert!(
            brake.due(NONE, now).is_empty(),
            "slices with no call were set"
        );
        assert_eq!(
            brake.due(ALL, now),
            [0, 1, 2],
            "a call starting braked not each slice"
        );
        for place in 0..BRAKED.len() {
            brake.set(place, true);
        }
        assert!(brake.stands(ALL), "each set didn't stand braked");
        assert!(brake.due(ALL, now).is_empty(), "a held brake was set again");
        assert_eq!(
            brake.due(NONE, now),
            [0, 1, 2],
            "a call ending let go of not each slice"
        );
        assert_eq!(
            quota_for(true, 4_000_000, None),
            4_000_000,
            "a braked slice wasn't given its quota"
        );
        assert_eq!(
            quota_for(false, 4_000_000, None),
            u64::MAX,
            "no call didn't give all back"
        );
    }

    /// A brake that knows it let each slice go, as a sorter starts with.
    fn let_go() -> Brake {
        let mut brake = Brake::default();
        for place in 0..BRAKED.len() {
            brake.set(place, false);
        }
        brake
    }

    // On 8 December a hand held jobs to 4 processors at 17:03, and the
    // end of a call at 17:41 wrote its quota to none.
    #[test]
    fn a_calls_end_puts_back_the_quota_a_slice_held_before_it() {
        let mut brake = let_go();
        let stood = brake.stood(0, true, 4_000_000, Some("800000 100000\n"));
        assert_eq!(stood, Some(8_000_000), "8 processors' quota wasn't kept");
        assert_eq!(
            quota_for(true, 4_000_000, stood),
            4_000_000,
            "a looser quota standing kept the brake off"
        );
        brake.set(0, true);
        let back = brake.stood(0, false, 4_000_000, Some("400000 100000\n"));
        assert_eq!(
            quota_for(false, 4_000_000, back),
            8_000_000,
            "the call's end didn't put back the 8 processors that stood"
        );
        brake.set(0, false);
        let next = brake.stood(0, true, 4_000_000, Some("max 100000\n"));
        assert_eq!(
            next, None,
            "a slice with no quota was said to hold {next:?}"
        );
        brake.set(0, true);
        let cleared = brake.stood(0, false, 4_000_000, Some("400000 100000\n"));
        assert_eq!(
            quota_for(false, 4_000_000, cleared),
            u64::MAX,
            "a slice that held no quota wasn't given every processor back"
        );
    }

    // The hand's hold of 8 December was watched through a call: laid
    // while one was on, under the brake's own.
    #[test]
    fn a_quota_laid_under_the_brakes_mid_call_stays_at_its_end() {
        let mut brake = let_go();
        for before in ["max 100000\n", "800000 100000\n"] {
            brake.stood(0, true, 4_000_000, Some(before));
            brake.set(0, true);
            let laid = brake.stood(0, false, 4_000_000, Some("200000 100000\n"));
            assert_eq!(
                quota_for(false, 4_000_000, laid),
                2_000_000,
                "a call's end wrote away the 2 processors laid through it, {before:?} before"
            );
            // The let-go fails, landed or not, and is tried again.
            brake.failed(0, false, Instant::now());
            let again = brake.stood(0, false, 4_000_000, Some("200000 100000\n"));
            assert_eq!(again, Some(2_000_000), "a let-go tried again lost it");
            brake.set(0, false);
            let after = brake.stood(0, false, 4_000_000, Some("max 100000\n"));
            assert_eq!(after, None, "a slice let go still kept a quota");
        }
    }

    // A hand that loosens its own hold mid-call means it for after the
    // call too: it holds at once, and the call's end leaves it.
    #[test]
    fn a_quota_changed_mid_call_is_what_the_calls_end_leaves() {
        let mut brake = let_go();
        brake.stood(0, true, 4_000_000, Some("200000 100000\n"));
        brake.set(0, true);
        let unread = brake.stood(0, false, 4_000_000, None);
        assert_eq!(unread, Some(2_000_000), "an unread cpu.max lost what stood");
        let loosened = brake.stood(0, false, 4_000_000, Some("300000 100000\n"));
        assert_eq!(
            quota_for(false, 4_000_000, loosened),
            3_000_000,
            "a call's end tightened jobs back from the 3 processors a hand gave them"
        );
    }

    // One laid over the brake's mid-call is meant for after it as well:
    // the slice is braked again, and the call's end puts that one back.
    #[test]
    fn a_quota_laid_over_the_brakes_mid_call_is_put_back_at_its_end() {
        let mut brake = let_go();
        brake.stood(2, true, 4_000_000, Some("max 100000\n"));
        brake.set(2, true);
        let over = || Some("800000 100000\n".to_owned());
        let lost = brake.check(|_| over(), ALL, QUOTAS, Instant::now());
        assert_eq!(lost, [2], "8 processors over the brake's 4 weren't found");
        let stood = brake.stood(2, true, 4_000_000, over().as_deref());
        assert_eq!(
            quota_for(true, 4_000_000, stood),
            4_000_000,
            "a quota laid over the brake's mid-call kept the brake off"
        );
        brake.set(2, true);
        let back = brake.stood(2, false, 4_000_000, Some("400000 100000\n"));
        assert_eq!(
            quota_for(false, 4_000_000, back),
            8_000_000,
            "a call's end wrote away the 8 processors a hand laid through it"
        );
    }

    // A brake that failed leaves its slice unknown for half a minute, and
    // a hand's hold laid then, under the brake's, isn't raised to it.
    #[test]
    fn a_quota_laid_while_a_brake_waits_to_be_tried_again_is_kept() {
        let mut brake = let_go();
        brake.stood(0, true, 4_000_000, Some("max 100000\n"));
        brake.failed(0, true, Instant::now());
        let laid = brake.stood(0, true, 4_000_000, Some("200000 100000\n"));
        assert_eq!(
            quota_for(true, 4_000_000, laid),
            2_000_000,
            "a brake tried again raised jobs from the 2 processors laid meanwhile"
        );
    }

    // The quota is worked out on every look from the processors there
    // are, and more of them by a call's end made the brake's own read as
    // a smaller one somebody laid, kept for good with no call on.
    #[test]
    fn the_brakes_own_quota_is_told_by_what_it_laid_whatever_is_counted_after() {
        let mut brake = let_go();
        brake.stood(0, true, 4_000_000, Some("max 100000\n"));
        brake.set(0, true);
        let back = brake.stood(0, false, 8_000_000, Some("400000 100000\n"));
        assert_eq!(
            quota_for(false, 8_000_000, back),
            u64::MAX,
            "the brake's own quota was kept as another's once the processors doubled"
        );
        // Let go, the brake holds no quota its own: 4 processors read at
        // the next call's end, under its 8, are somebody's.
        brake.set(0, false);
        brake.stood(0, true, 8_000_000, Some("max 100000\n"));
        brake.set(0, true);
        let next = brake.stood(0, false, 8_000_000, Some("400000 100000\n"));
        assert_eq!(
            next,
            Some(4_000_000),
            "a quota laid long ago was still the brake's"
        );
        let found = Brake::found(|_| Some("400000 100000\n".to_owned()), QUOTAS).stood(
            0,
            false,
            8_000_000,
            Some("400000 100000\n"),
        );
        assert_eq!(
            found, None,
            "a brake found at the start was kept as another's"
        );
    }

    // A slice that held somebody's quota since the brake gave it one
    // holds none of the brake's: the 2 processors a hand held jobs to
    // before a call, laid again after 8 were, aren't taken for its own.
    #[test]
    fn a_quota_the_brake_gave_before_somebodys_is_its_own_no_longer() {
        let now = Instant::now();
        let mut brake = let_go();
        brake.stood(0, true, 4_000_000, Some("200000 100000\n"));
        brake.set(0, true);
        let over = || Some("800000 100000\n".to_owned());
        assert_eq!(brake.check(|_| over(), ALL, QUOTAS, now), [0]);
        brake.stood(0, true, 4_000_000, over().as_deref());
        brake.failed(0, true, now);
        let back = brake.stood(0, false, 4_000_000, Some("200000 100000\n"));
        assert_eq!(
            back,
            Some(2_000_000),
            "the 2 processors laid again were taken for the brake's own"
        );
    }

    // What stood, read again over the brake's, has written over it as
    // any other quota does: 4 processors read after that are a hand's.
    #[test]
    fn what_stood_read_again_writes_over_the_brakes_as_anothers_does() {
        let mut brake = let_go();
        brake.stood(0, true, 4_000_000, Some("800000 100000\n"));
        brake.set(0, true);
        let same = brake.stood(0, false, 4_000_000, Some("800000 100000\n"));
        assert_eq!(same, Some(8_000_000), "what stood, read again, was lost");
        brake.failed(0, false, Instant::now());
        let hands = brake.stood(0, false, 4_000_000, Some("400000 100000\n"));
        assert_eq!(
            hands,
            Some(4_000_000),
            "4 processors laid once the brake's were written over were taken for its own"
        );
    }

    // A set that failed can land after somebody's quota was read. The
    // brake's 4 processors, read once a hand's 2 were, are its own
    // still, and the call's end leaves the hand's, not the brake's on
    // for good.
    #[test]
    fn a_failed_brake_that_lands_after_somebodys_was_read_is_its_own_still() {
        let now = Instant::now();
        let mut brake = let_go();
        brake.stood(0, true, 4_000_000, Some("max 100000\n"));
        brake.failed(0, true, now);
        let hands = brake.stood(0, false, 4_000_000, Some("200000 100000\n"));
        assert_eq!(
            hands,
            Some(2_000_000),
            "the 2 processors laid while a brake waited weren't kept"
        );
        brake.failed(0, false, now);
        let late = brake.stood(0, false, 4_000_000, Some("400000 100000\n"));
        assert_eq!(
            quota_for(false, 4_000_000, late),
            2_000_000,
            "a failed brake that landed late was kept as somebody's, on for good"
        );
    }

    // A set that lands, or a let-go, ends the brake's claim to what the
    // sets that failed before it gave: 8 processors a failed set gave,
    // read once a set at 4 has landed, are a hand's, and so are the 4
    // of a failed set read as the next call begins.
    #[test]
    fn a_set_that_lands_or_a_let_go_ends_the_failed_sets_claim() {
        let now = Instant::now();
        let mut brake = let_go();
        brake.stood(0, true, 8_000_000, Some("max 100000\n"));
        brake.failed(0, true, now);
        brake.stood(0, true, 4_000_000, Some("max 100000\n"));
        brake.set(0, true);
        let hands = brake.stood(0, false, 4_000_000, Some("800000 100000\n"));
        assert_eq!(
            hands,
            Some(8_000_000),
            "8 processors a failed set gave were the brake's still once a set landed"
        );
        let mut brake = let_go();
        brake.stood(0, true, 4_000_000, Some("max 100000\n"));
        brake.failed(0, true, now);
        brake.stood(0, true, 2_000_000, Some("max 100000\n"));
        brake.failed(0, true, now);
        brake.stood(0, false, 2_000_000, Some("max 100000\n"));
        brake.set(0, false);
        let hands = brake.stood(0, true, 8_000_000, Some("400000 100000\n"));
        assert_eq!(
            hands,
            Some(4_000_000),
            "4 processors a failed set gave were the brake's still once it was let go"
        );
    }

    // Let go, a slice holds nothing of the brake's: 4 processors read
    // as the next call begins, what the last call's brake gave, are a
    // hand's and kept.
    #[test]
    fn a_let_go_ends_the_brakes_claim_to_what_landed() {
        let mut brake = let_go();
        brake.stood(0, true, 4_000_000, Some("max 100000\n"));
        brake.set(0, true);
        brake.stood(0, false, 4_000_000, Some("400000 100000\n"));
        brake.set(0, false);
        let hands = brake.stood(0, true, 4_000_000, Some("400000 100000\n"));
        assert_eq!(
            hands,
            Some(4_000_000),
            "4 processors laid between calls were taken for the last call's brake"
        );
    }

    // What stood under the brake's is what the brake gives, and a set of
    // it that failed may land late. So a hand's 2 processors, lifted to
    // 8 and laid again while a let-go waits, go with the brake's, as a
    // quota equal to one it gave does: loosened to the hand's 8, rather
    // than a late brake kept on with no call.
    #[test]
    fn a_hands_quota_a_failed_set_gave_back_goes_with_the_brakes() {
        let now = Instant::now();
        let mut brake = let_go();
        brake.stood(0, true, 4_000_000, Some("200000 100000\n"));
        brake.failed(0, true, now);
        brake.stood(0, false, 4_000_000, Some("800000 100000\n"));
        brake.failed(0, false, now);
        let again = brake.stood(0, false, 4_000_000, Some("200000 100000\n"));
        assert_eq!(
            again,
            Some(8_000_000),
            "2 processors a failed set gave back weren't taken for the brake's"
        );
    }

    // Fewer processors set the brake again at a smaller quota, and once
    // that set lands the larger one is the brake's no longer; more of
    // them again, after a set that failed, and the larger one is the
    // one that lands.
    #[test]
    fn only_the_quota_a_set_landed_stays_the_brakes_own() {
        let now = Instant::now();
        let mut brake = let_go();
        brake.stood(0, true, 8_000_000, Some("max 100000\n"));
        brake.set(0, true);
        brake.stood(0, true, 4_000_000, Some("800000 100000\n"));
        brake.set(0, true);
        let hands = brake.stood(0, false, 4_000_000, Some("800000 100000\n"));
        assert_eq!(
            hands,
            Some(8_000_000),
            "8 processors read after the brake fell to 4 were taken for its own"
        );
        let mut brake = let_go();
        brake.stood(0, true, 8_000_000, Some("max 100000\n"));
        brake.set(0, true);
        brake.stood(0, true, 4_000_000, Some("800000 100000\n"));
        brake.failed(0, true, now);
        brake.stood(0, true, 8_000_000, Some("800000 100000\n"));
        brake.set(0, true);
        let back = brake.stood(0, false, 8_000_000, Some("800000 100000\n"));
        assert_eq!(
            back, None,
            "the brake's 8 processors, given twice, were taken for another's"
        );
    }

    // Fewer processors mid-call set the brake again at a smaller quota,
    // and a set that fails may have landed or not: the slice then holds
    // one the brake gave it either way, and neither is somebody's.
    #[test]
    fn a_brake_set_again_at_another_quota_knows_both_for_its_own() {
        let now = Instant::now();
        let smaller = [4_000_000; BRAKED.len()];
        for holds in ["800000 100000\n", "400000 100000\n"] {
            let mut brake = let_go();
            brake.stood(0, true, 8_000_000, Some("max 100000\n"));
            brake.set(0, true);
            let lost = brake.check(|_| Some("800000 100000\n".to_owned()), ALL, smaller, now);
            assert_eq!(lost, [0], "a brake over the smaller quota wasn't found");
            let again = brake.stood(0, true, 4_000_000, Some("800000 100000\n"));
            assert_eq!(
                again, None,
                "the brake's earlier quota was taken for another's"
            );
            brake.failed(0, true, now);
            let back = brake.stood(0, false, 4_000_000, Some(holds));
            assert_eq!(
                quota_for(false, 4_000_000, back),
                u64::MAX,
                "a brake holding {holds:?} after a set that failed was left on for good"
            );
        }
    }

    // The hand's figure for the agents that day was the brake's own, 4
    // of 16: standing before a call, it's put back, however the let-go
    // goes.
    #[test]
    fn a_quota_equal_to_the_brakes_standing_before_a_call_is_put_back() {
        let mut brake = let_go();
        let stood = brake.stood(2, true, 4_000_000, Some("400000 100000\n"));
        assert_eq!(quota_for(true, 4_000_000, stood), 4_000_000);
        brake.set(2, true);
        brake.failed(2, false, Instant::now());
        for read in ["400000 100000\n", "max 100000\n"] {
            let back = brake.stood(2, false, 4_000_000, Some(read));
            assert_eq!(
                quota_for(false, 4_000_000, back),
                4_000_000,
                "the hand's 4 processors weren't put back, cpu.max reading {read:?}"
            );
        }
    }

    #[test]
    fn a_quota_standing_under_the_brakes_isnt_raised_by_it() {
        let mut brake = let_go();
        let stood = brake.stood(0, true, 4_000_000, Some("200000 100000\n"));
        assert_eq!(
            quota_for(true, 4_000_000, stood),
            2_000_000,
            "a call raised jobs from the 2 processors a hand held them to"
        );
        brake.set(0, true);
        assert!(
            brake
                .check(
                    |_| Some("200000 100000\n".to_owned()),
                    ALL,
                    QUOTAS,
                    Instant::now()
                )
                .is_empty(),
            "a slice held under the brake's quota was read as let go"
        );
        let back = brake.stood(0, false, 4_000_000, Some("200000 100000\n"));
        assert_eq!(
            quota_for(false, 4_000_000, back),
            2_000_000,
            "the call's end moved jobs from the 2 processors that stood"
        );
    }

    #[test]
    fn what_stood_is_kept_through_a_brake_that_fails_or_is_cleared() {
        let now = Instant::now();
        let mut brake = let_go();
        brake.stood(2, true, 4_000_000, Some("800000 100000\n"));
        brake.failed(2, true, now);
        // The failed set may have landed: what's read now is the brake's.
        let again = brake.stood(2, true, 4_000_000, Some("400000 100000\n"));
        assert_eq!(
            again,
            Some(8_000_000),
            "a brake tried again took its own quota for what stood"
        );
        brake.set(2, true);
        let lost = brake.check(|_| Some("max 100000\n".to_owned()), ALL, QUOTAS, now);
        assert_eq!(lost, [2], "the agents cleared mid-call weren't found");
        let cleared = brake.stood(2, true, 4_000_000, Some("max 100000\n"));
        assert_eq!(
            cleared,
            Some(8_000_000),
            "a slice cleared mid-call lost what stood before the call"
        );
    }

    #[test]
    fn a_brake_left_by_a_sorter_before_is_given_back_whole() {
        let mut brake = Brake::found(|_| Some("400000 100000\n".to_owned()), QUOTAS);
        let back = brake.stood(0, false, 4_000_000, Some("400000 100000\n"));
        assert_eq!(
            quota_for(false, 4_000_000, back),
            u64::MAX,
            "a brake nobody set before it was put back as a quota that stood"
        );
    }

    // On 8 December the agents held 5 to 6 of 16 processors through a
    // call that braked builds and jobs alone, and its microphone ran dry.
    #[test]
    fn a_call_here_brakes_the_agents_and_one_elsewhere_doesnt() {
        assert_eq!(BRAKED[2], ("--user", "agents.slice"), "the agents moved");
        assert_eq!(
            wanted(true, false, false),
            ALL,
            "a call here left a slice free"
        );
        assert_eq!(
            wanted(true, false, true),
            ALL,
            "a call here and there left one free"
        );
        assert_eq!(
            wanted(false, true, false),
            ALL,
            "the test call braked other than a call here does"
        );
        assert_eq!(
            wanted(false, true, true),
            ALL,
            "the test call beside a call elsewhere left the agents free"
        );
        assert_eq!(wanted(false, false, false), NONE, "no call braked a slice");
        let there = wanted(false, false, true);
        assert_eq!(
            there,
            [true, true, false],
            "a call on another machine didn't brake builds and jobs alone"
        );
        let now = Instant::now();
        let mut brake = Brake::default();
        for place in 0..BRAKED.len() {
            brake.set(place, false);
        }
        assert_eq!(
            brake.due(there, now),
            [0, 1],
            "a call elsewhere braked the agents, or not builds and jobs"
        );
        brake.set(0, true);
        brake.set(1, true);
        assert!(
            brake.stands(there),
            "builds and jobs braked didn't stand for a call elsewhere"
        );
        assert_eq!(
            brake.due(ALL, now),
            [2],
            "a call starting here beside one elsewhere didn't brake the agents"
        );
        brake.set(2, true);
        assert_eq!(
            brake.due(there, now),
            [2],
            "the call here ending didn't let the agents alone go"
        );
    }

    // A sorter that stopped mid-call may have left a brake on; a quota
    // something else set, or none, is no business of a new one.
    #[test]
    fn a_new_sorter_lets_go_of_only_its_own_brake() {
        let said = |cpu_max: [Option<&'static str>; BRAKED.len()]| {
            move |place: usize| cpu_max[place].map(str::to_owned)
        };
        let now = Instant::now();
        let ours = Some("400000 100000\n");
        let left = Brake::found(said([ours, Some("max 100000\n"), ours]), QUOTAS);
        assert_eq!(
            left.due(NONE, now),
            [0, 2],
            "the brakes left braked weren't let go alone"
        );
        let others = Brake::found(said([Some("200000 100000\n"), None, ours]), {
            let mut quotas = QUOTAS;
            quotas[2] = 2_000_000;
            quotas
        });
        assert!(
            others.due(NONE, now).is_empty(),
            "another's quota, an unread one, or one held to another slice's was let go"
        );
    }

    #[test]
    fn a_half_set_brake_is_let_go_and_a_refusal_waits() {
        let now = Instant::now();
        // A call on another machine, so the agents stand let go throughout.
        let calling = wanted(false, false, true);
        let mut brake = Brake::default();
        brake.set(2, false);
        brake.set(0, true);
        brake.failed(1, false, now);
        assert_eq!(
            brake.due(NONE, now + Duration::from_secs(1)),
            [0],
            "the braked half wasn't let go, or the refused one was tried at once"
        );
        assert_eq!(
            brake.due(NONE, now + AGAIN),
            [0, 1],
            "a refused slice wasn't tried again once it had waited"
        );
        assert!(!brake.stands(calling), "a half-set brake stood as braked");
        // A let-go that timed out may have landed, so the slice is unknown
        // both ways, and it doesn't hold back the brake for a call that
        // starts again.
        brake.set(1, true);
        brake.failed(1, false, now);
        assert_eq!(
            brake.due(calling, now),
            [1],
            "a failed let-go held back the next call's brake"
        );
        assert_eq!(
            brake.due(NONE, now + AGAIN),
            [0, 1],
            "a slice whose let-go failed was taken as let go"
        );
        // Nor does a brake that failed hold back the let-go once the call
        // ends.
        brake.failed(0, true, now);
        assert_eq!(
            brake.due(NONE, now),
            [0],
            "a failed brake held back the let-go"
        );
        assert_eq!(
            brake.due(calling, now),
            [1],
            "a failed brake was tried again at once"
        );
    }

    // On 16 November both slices read max mid-call, and nothing set them
    // again.
    #[test]
    fn a_brake_cleared_mid_call_is_set_again_from_what_cpu_max_reads() {
        let cpu_max = std::cell::RefCell::new([Some("400000 100000\n"); BRAKED.len()]);
        let asked = std::cell::RefCell::new(Vec::new());
        let read = |place: usize| {
            asked.borrow_mut().push(place);
            cpu_max.borrow()[place].map(str::to_owned)
        };
        let now = Instant::now();
        let mut brake = Brake::default();
        for place in 0..BRAKED.len() {
            brake.set(place, true);
        }
        assert!(
            brake.check(read, ALL, QUOTAS, now).is_empty(),
            "a held brake was taken as lost"
        );
        cpu_max.borrow_mut()[1] = Some("max 100000\n");
        assert_eq!(
            brake.check(read, ALL, QUOTAS, now),
            [1],
            "build.slice read max, unseen"
        );
        assert_eq!(
            brake.due(ALL, now),
            [1],
            "a cleared brake wasn't set again at once"
        );
        brake.set(1, true);
        let soon = now + Duration::from_secs(1);
        assert_eq!(
            brake.check(read, ALL, QUOTAS, soon),
            [1],
            "a second clearing went unseen"
        );
        assert!(
            brake.due(ALL, soon).is_empty(),
            "a slice cleared over and over was fought every look"
        );
        assert_eq!(
            brake.due(ALL, soon + AGAIN),
            [1],
            "it wasn't set again once it waited"
        );
        brake.set(1, true);
        // Cleared again a whole wait after the last time, it's set again at
        // once.
        let later = soon + AGAIN;
        assert_eq!(
            brake.check(read, ALL, QUOTAS, later),
            [1],
            "a later clearing went unseen"
        );
        assert_eq!(
            brake.due(ALL, later),
            [1],
            "a clearing long after the last wasn't set again at once"
        );
        brake.set(1, true);
        cpu_max.borrow_mut()[0] = Some("800000 100000\n");
        cpu_max.borrow_mut()[1] = None;
        assert_eq!(
            brake.check(read, ALL, QUOTAS, later),
            [0],
            "a raised quota passed as held, or an unread one as lost"
        );
        brake.set(0, false);
        asked.borrow_mut().clear();
        let _ = brake.check(read, ALL, QUOTAS, later);
        assert_eq!(*asked.borrow(), [1, 2], "a slice the brake let go was read");
        // Each slice is held to its own quota: the agents, given half the
        // others', are lost at what holds the others.
        let mut halved = QUOTAS;
        halved[2] = 2_000_000;
        assert_eq!(
            brake.check(read, ALL, halved, later),
            [2],
            "a slice past its own quota passed as held, by another's"
        );
        // A call here ends beside one elsewhere, and the agents' quota was
        // cleared since the last look: they're let go, never said braked
        // again, nor made to wait as a slice fought over is.
        brake.set(2, true);
        let there = wanted(false, false, true);
        asked.borrow_mut().clear();
        cpu_max.borrow_mut()[0] = Some("400000 100000\n");
        cpu_max.borrow_mut()[2] = Some("max 100000\n");
        brake.set(0, true);
        assert!(
            brake.check(read, there, QUOTAS, later).is_empty(),
            "a slice about to be let go was taken as lost mid-call"
        );
        assert_eq!(
            *asked.borrow(),
            [0, 1],
            "a slice about to be let go was read"
        );
        assert_eq!(
            brake.due(there, later),
            [2],
            "the agents weren't let go as the call here ended"
        );
    }

    #[test]
    fn each_slice_is_looked_for_under_its_own_manager() {
        assert_eq!(
            cgroup(0, Path::new("/c"), Path::new("/c/u")),
            Path::new("/c/u/jobs.slice"),
            "jobs.slice wasn't looked for under the account's manager"
        );
        assert_eq!(
            cgroup(1, Path::new("/c"), Path::new("/c/u")),
            Path::new("/c/build.slice"),
            "build.slice wasn't looked for under the system's"
        );
        assert_eq!(
            cgroup(2, Path::new("/c"), Path::new("/c/u")),
            Path::new("/c/u/agents.slice"),
            "agents.slice wasn't looked for under the account's manager"
        );
    }

    #[test]
    fn a_small_machine_keeps_one_processor_for_its_builds() {
        assert_eq!(quota(2, 25), 1_000_000, "two processors left builds none");
        assert_eq!(
            quota(7, 25),
            2_000_000,
            "seven processors gave builds other than 2"
        );
        assert_eq!(
            quota(12, 25),
            3_000_000,
            "twelve processors gave builds other than 3"
        );
        assert_eq!(
            quota(16, 12),
            2_000_000,
            "an eighth of sixteen, asked as 12 in a hundred, wasn't 2"
        );
        assert_eq!(quota(16, 100), 16_000_000, "every processor wasn't all 16");
        // The three at their own shares leave a quarter of 16 to the call.
        let held: u64 = quotas(16, SHARES).iter().sum();
        assert_eq!(
            held, 12_000_000,
            "the slices braked at their own shares don't leave 4 of 16 processors"
        );
        // Each rounded up to a whole processor, on 6 they leave it none.
        let small: u64 = quotas(6, SHARES).iter().sum();
        assert_eq!(
            small, 6_000_000,
            "the three on 6 processors aren't held to 2 each"
        );
    }

    // On 15 December the laptop ran 34 minutes off its dock at 34 W with
    // a terminal and a browser in use, 303% of one processor drawn by
    // what wasn't Joel's, 87% of it by programs in jobs.slice.
    #[test]
    fn the_battery_brakes_builds_and_jobs_and_never_the_agents() {
        assert_eq!(
            braked(NONE, true),
            [true, true, false],
            "on battery builds and jobs weren't braked alone"
        );
        assert_eq!(braked(NONE, false), NONE, "on mains a slice was braked");
        assert_eq!(
            braked(wanted(true, false, false), true),
            ALL,
            "a call on battery left a slice free"
        );
        assert_eq!(
            held(NONE, true, QUOTAS),
            [BATTERY_QUOTA, BATTERY_QUOTA, 4_000_000],
            "on battery builds and jobs weren't held to one processor each"
        );
        assert_eq!(
            held(ALL, true, QUOTAS),
            [BATTERY_QUOTA, BATTERY_QUOTA, 4_000_000],
            "a call on battery loosened builds or jobs, or tightened the agents"
        );
        assert_eq!(
            held(ALL, false, QUOTAS),
            QUOTAS,
            "a call on mains wasn't held to the call's own quotas"
        );
        // On 2 processors a call holds each to one, the battery's own.
        assert_eq!(
            held(ALL, true, quotas(2, SHARES)),
            [1_000_000; BRAKED.len()],
            "the lesser of two equal quotas wasn't either"
        );
    }

    #[test]
    fn the_battery_beginning_under_a_call_tightens_the_brake_and_its_end_loosens_it() {
        let now = Instant::now();
        let calls = wanted(true, false, false);
        let mut brake = let_go();
        // A call on mains: each slice at the call's own quota.
        let on_mains = held(calls, false, QUOTAS);
        brake.asks(braked(calls, false), on_mains);
        for place in brake.due(braked(calls, false), now) {
            brake.stood(place, true, on_mains[place], Some("max 100000\n"));
            brake.set(place, true);
        }
        assert!(brake.stands(ALL), "the call's brake didn't stand");
        // The dock goes: builds and jobs are due again, the agents aren't.
        let on_battery = held(calls, true, QUOTAS);
        brake.asks(braked(calls, true), on_battery);
        let read = |_| Some("400000 100000\n".to_owned());
        assert!(
            brake
                .check(read, braked(calls, true), on_battery, now)
                .is_empty(),
            "a slice about to be tightened was said found let go mid-call"
        );
        assert_eq!(
            brake.due(braked(calls, true), now),
            [0, 1],
            "the battery beginning under a call didn't set builds and jobs again"
        );
        for place in [0, 1] {
            let stood = brake.stood(place, true, on_battery[place], Some("400000 100000\n"));
            assert_eq!(stood, None, "the call's own quota was taken for a hand's");
            assert_eq!(
                quota_for(true, on_battery[place], stood),
                BATTERY_QUOTA,
                "the battery under a call didn't hold the slice to one processor"
            );
            brake.set(place, true);
        }
        // Back on the dock mid-call: the call's own quota again.
        brake.asks(braked(calls, false), on_mains);
        assert_eq!(
            brake.due(braked(calls, false), now),
            [0, 1],
            "the battery ending under a call didn't loosen builds and jobs"
        );
        for place in [0, 1] {
            let stood = brake.stood(place, true, on_mains[place], Some("100000 100000\n"));
            assert_eq!(
                stood, None,
                "the battery's own quota was taken for a hand's"
            );
            assert_eq!(
                quota_for(true, on_mains[place], stood),
                4_000_000,
                "the dock coming back mid-call didn't give the call's own quota"
            );
            brake.set(place, true);
        }
        // The call ends on mains: nothing stood, so every processor is back.
        for place in brake.due(NONE, now) {
            let back = brake.stood(place, false, on_mains[place], Some("400000 100000\n"));
            assert_eq!(
                quota_for(false, on_mains[place], back),
                u64::MAX,
                "a brake of the battery's and a call's left a quota behind"
            );
            brake.set(place, false);
        }
        assert!(brake.stands(NONE), "the slices weren't let go");
    }

    #[test]
    fn a_brake_standing_at_the_quota_asked_is_not_set_again() {
        let now = Instant::now();
        let wanted = braked(NONE, true);
        let quotas = held(NONE, true, QUOTAS);
        let mut brake = let_go();
        brake.asks(wanted, quotas);
        for place in brake.due(wanted, now) {
            brake.stood(place, true, quotas[place], Some("max 100000\n"));
            brake.set(place, true);
        }
        brake.asks(wanted, quotas);
        assert!(
            brake.due(wanted, now).is_empty(),
            "a brake held at the battery's quota was set again each look"
        );
    }

    // A sorter that stopped on battery left builds and jobs at the
    // battery's quota, which is its own as the call's is.
    #[test]
    fn a_new_sorter_lets_go_of_the_batterys_brake_left_behind() {
        let now = Instant::now();
        let left = Brake::found(|_| Some("100000 100000\n".to_owned()), QUOTAS);
        assert_eq!(
            left.due(NONE, now),
            [0, 1],
            "the battery's brake left on builds and jobs wasn't let go, or the \
             agents' one processor, somebody's, was"
        );
    }

    #[test]
    fn a_quota_is_set_on_the_slices_own_manager_for_this_boot_alone() {
        assert_eq!(
            quota_call("--system", "build.slice", 4_000_000),
            [
                "--system",
                "--quiet",
                "--allow-interactive-authorization=no",
                "--timeout=5",
                "call",
                "org.freedesktop.systemd1",
                "/org/freedesktop/systemd1",
                "org.freedesktop.systemd1.Manager",
                "SetUnitProperties",
                "sba(sv)",
                "build.slice",
                "true",
                "1",
                "CPUQuotaPerSecUSec",
                "t",
                "4000000"
            ],
            "not build.slice's quota on the system's manager, for this boot, unasked"
        );
    }
}
