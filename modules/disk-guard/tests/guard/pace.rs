use disk_guard::config::Pacing;
use disk_guard::pace::{Clock, Pacer, Probe};
use disk_guard::units::Span;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

/// A clock that moves only when the pacer sleeps, or when a test moves it.
#[derive(Clone, Default)]
pub struct FakeClock(Rc<Cell<f64>>);

impl FakeClock {
    pub(crate) fn at(&self) -> f64 {
        self.0.get()
    }

    fn pass(&self, seconds: f64) {
        self.0.set(self.0.get() + seconds);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> f64 {
        self.at()
    }

    fn sleep(&mut self, how_long: Duration) {
        self.pass(how_long.as_secs_f64());
    }
}

/// A clock that moves a microsecond at every read, as a machine's
/// moves between any two, and by what the pacer sleeps.
struct Ticking(Cell<f64>);

impl Clock for Ticking {
    fn now(&self) -> f64 {
        self.0.set(self.0.get() + 1e-6);
        self.0.get()
    }

    fn sleep(&mut self, how_long: Duration) {
        self.0.set(self.0.get() + how_long.as_secs_f64());
    }
}

/// A probe whose syncs take as long as `took` says at the clock's time.
struct FakeProbe {
    clock: FakeClock,
    took: fn(f64) -> Duration,
}

impl Probe for FakeProbe {
    fn sync(&mut self) -> Option<Duration> {
        Some((self.took)(self.clock.at()))
    }
}

const SLOW: Duration = Duration::from_millis(150);
const QUICK: Duration = Duration::from_millis(2);

fn pacing(files: usize) -> Pacing {
    Pacing {
        files,
        rest: Span(Duration::from_secs(30)),
    }
}

/// A paced pacer on a fake clock, feeling the disk as `took` says, and
/// counting its beats.
fn paced(
    files: usize,
    took: Option<fn(f64) -> Duration>,
    pressed: fn(f64) -> bool,
) -> (Pacer, FakeClock, Rc<Cell<u32>>) {
    paced_by(pacing(files), took, pressed)
}

/// A pacer as [`paced`] makes, resting as `pacing` says.
fn paced_by(
    pacing: Pacing,
    took: Option<fn(f64) -> Duration>,
    pressed: fn(f64) -> bool,
) -> (Pacer, FakeClock, Rc<Cell<u32>>) {
    let clock = FakeClock::default();
    let beats = Rc::new(Cell::new(0));
    let probe = took.map(|took| {
        Box::new(FakeProbe {
            clock: clock.clone(),
            took,
        }) as Box<dyn Probe>
    });
    let counted = Rc::clone(&beats);
    let at = clock.clone();
    let pacer = Pacer::paced(
        pacing,
        Box::new(clock.clone()),
        probe,
        Box::new(move || counted.set(counted.get() + 1)),
        Box::new(move || pressed(at.at())),
    );
    (pacer, clock, beats)
}

fn never(_: f64) -> bool {
    false
}

#[test]
fn a_paced_pass_rests_after_each_batch_of_files() {
    let (mut pacer, clock, _) = paced(3, Some(|_| QUICK), never);
    for _ in 0..7 {
        pacer.unlinked();
    }
    // Two batches of three, and a rest after each.
    crate::assert_exactly(clock.at(), 60.0);
    // And one asked for.
    pacer.rest();
    crate::assert_exactly(clock.at(), 90.0);
    crate::assert_exactly(pacer.so_far().rested, 90.0);
}

// On 13 December an upkeep rested 1,142 of its 1,252 seconds, and
// nothing said how many rests that was, over how many unlinks, whether
// strain lengthened any, or how the disk felt to the probe.
#[test]
fn a_pacer_says_its_rests_its_unlinks_its_wait_on_strain_and_how_its_syncs_went() {
    // Slow for the first hundred seconds, as a commit of a big delete
    // is, and half as slow for the hundred after.
    let half = Duration::from_millis(50);
    let (mut pacer, _, _) = paced(
        3,
        Some(|at| match at {
            at if at <= 100.0 => SLOW,
            at if at <= 200.0 => Duration::from_millis(50),
            _ => QUICK,
        }),
        never,
    );
    for _ in 0..7 {
        pacer.unlinked();
    }
    let done = pacer.so_far();
    // The first rest lasts until two calm minutes follow the last slow
    // sync at 100, the second its own thirty seconds: 251 syncs, 100 of
    // them slow, 100 half as slow and 51 quick.
    assert_eq!(
        (done.rests, done.unlinks, done.synced),
        (2, 7, Some((half.as_secs_f64(), SLOW.as_secs_f64()))),
        "a pacer miscounted its rests or unlinks, or misread its probe's syncs"
    );
    crate::assert_exactly(done.rested, 251.0);
    crate::assert_exactly(done.strained, 191.0);
}

#[test]
fn a_pacer_that_never_rested_says_its_unlinks_and_no_sync() {
    let (mut pacer, _, _) = paced(3, Some(|_| QUICK), never);
    pacer.unlinked();
    pacer.unlinked();
    let done = pacer.so_far();
    assert_eq!((done.rests, done.unlinks, done.synced), (0, 2, None));
    crate::assert_exactly(done.rested + done.strained, 0.0);
}

#[test]
fn a_rest_lasts_while_the_disk_is_strained_until_two_minutes_pass_without_a_slow_sync() {
    // Slow for the first hundred seconds, as a commit of a big delete is.
    let (mut pacer, clock, _) = paced(1, Some(|at| if at <= 100.0 { SLOW } else { QUICK }), never);
    pacer.rest();
    // The last slow sync at 100, then two calm minutes.
    crate::assert_exactly(clock.at(), 221.0);
}

/// Slow for an hour, as builds kept the disk on 16 November.
fn strained_for_an_hour(at: f64) -> Duration {
    if at <= 3600.0 { SLOW } else { QUICK }
}

/// On 16 November builds kept the disk strained for two hours, and one
/// install of 40,000 files rested about 370 s after each of its twenty
/// batches, holding the whole pass. Strain from others never ends for
/// waiting, so an item waits on it four minutes in all, and then rests
/// only its pacing's rest.
#[test]
fn an_item_waits_on_a_strained_disk_four_minutes_in_all() {
    let (mut pacer, clock, _) = paced(1, Some(strained_for_an_hour), never);
    pacer.begin();
    for _ in 0..5 {
        pacer.rest();
    }
    // Five rests of 30 s, and 240 s of strain between them.
    crate::assert_exactly(clock.at(), 390.0);
    let done = pacer.so_far();
    assert_eq!(done.rests, 5, "five rests were counted otherwise");
    crate::assert_exactly(done.strained, 240.0);
}

#[test]
fn each_item_has_its_own_four_minutes_of_strain() {
    let (mut pacer, clock, _) = paced(1, Some(strained_for_an_hour), never);
    pacer.begin();
    pacer.rest();
    pacer.rest();
    crate::assert_exactly(clock.at(), 300.0);
    pacer.begin();
    pacer.rest();
    crate::assert_exactly(clock.at(), 570.0);
    let done = pacer.so_far();
    assert_eq!(done.rests, 3, "three rests were counted otherwise");
    crate::assert_exactly(done.strained, 480.0);
}

#[test]
fn three_slow_syncs_in_two_minutes_dont_strain_the_disk() {
    let (mut pacer, clock, _) = paced(
        1,
        Some(|at| {
            if [5.0, 10.0, 15.0].contains(&at) {
                SLOW
            } else {
                QUICK
            }
        }),
        never,
    );
    pacer.rest();
    crate::assert_exactly(clock.at(), 30.0);
}

#[test]
fn a_pacer_with_no_probe_rests_as_its_pacing_says() {
    let (mut pacer, clock, _) = paced(1, None, never);
    pacer.rest();
    crate::assert_exactly(clock.at(), 30.0);
    let done = pacer.so_far();
    assert_eq!(
        (done.rests, done.synced),
        (1, None),
        "a pacer with no probe said a sync, or miscounted its rest"
    );
}

// The middle of a pacer's syncs is the one half of them were no slower
// than, the slower of the two where their count is even; one is both.
#[test]
fn the_middle_sync_is_the_middle_one_and_the_slower_of_an_even_count_s_two() {
    // A rest of so many seconds probes once a second: 4 ms, then 1, 2, 3.
    let said = |seconds: u64| {
        let rest = Pacing {
            files: 1,
            rest: Span(Duration::from_secs(seconds)),
        };
        let took = |at: f64| {
            Duration::from_millis(match at {
                at if at <= 1.0 => 4,
                at if at <= 2.0 => 1,
                at if at <= 3.0 => 2,
                _ => 3,
            })
        };
        let (mut pacer, _, _) = paced_by(rest, Some(took), never);
        pacer.rest();
        pacer.so_far().synced
    };
    let ms = |millis: u64| Duration::from_millis(millis).as_secs_f64();
    assert_eq!(
        [said(1), said(2), said(3), said(4)],
        [(4, 4), (4, 4), (2, 4), (3, 4)].map(|(middle, worst)| Some((ms(middle), ms(worst)))),
        "one sync, two, three and four said other than their middle and their slowest"
    );
}

/// A probe whose every sync takes `took`, and the clock that long with
/// it, as a real sync does.
struct HeldProbe {
    clock: FakeClock,
    took: Duration,
}

impl Probe for HeldProbe {
    fn sync(&mut self) -> Option<Duration> {
        self.clock.pass(self.took.as_secs_f64());
        Some(self.took)
    }
}

// A look is a second and a sync, and a strained disk's sync is slow, so
// the look that finds a rest's own length over comes after it. The wait
// on strain is counted from that length, as the item's four minutes
// are, or each strained rest would leave a sync's length out.
#[test]
fn a_wait_on_strain_is_counted_from_the_rest_s_own_length() {
    let clock = FakeClock::default();
    let probe = HeldProbe {
        clock: clock.clone(),
        took: Duration::from_millis(750),
    };
    let mut pacer = Pacer::paced(
        pacing(1),
        Box::new(clock.clone()),
        Some(Box::new(probe)),
        Box::new(|| ()),
        Box::new(|| false),
    );
    pacer.begin();
    pacer.rest();
    // A look every 1.75 s: the first past thirty comes at 31.5, and the
    // first past the four minutes of strain after them at 271.25.
    crate::assert_exactly(clock.at(), 271.25);
    crate::assert_exactly(pacer.so_far().strained, 241.25);
}

#[test]
fn a_disk_fallen_to_nearly_full_ends_the_rest_and_every_one_after_it() {
    let (mut pacer, clock, _) = paced(2, Some(|_| SLOW), |at| at >= 10.0);
    // Strained, but a nearly full disk can't wait.
    pacer.rest();
    crate::assert_exactly(clock.at(), 10.0);
    let cut = pacer.so_far();
    assert_eq!(cut.rests, 1, "a rest cut ten seconds in wasn't one rest");
    crate::assert_exactly(cut.rested, 10.0);
    crate::assert_exactly(cut.strained, 0.0);
    // And it never rests again.
    for _ in 0..10 {
        pacer.unlinked();
    }
    crate::assert_exactly(clock.at(), 10.0);
}

// A rest ended at its first look slept none, and counted as a rest
// would pull the length of one down. One a nearly full disk cuts once
// strain has kept it going says how long that strain was.
#[test]
fn a_rest_cut_at_once_is_no_rest_and_one_cut_under_strain_says_its_strain() {
    let (mut pacer, _, _) = paced(2, Some(|_| SLOW), |_| true);
    pacer.rest();
    let none = pacer.so_far();
    assert_eq!(
        (none.rests, none.synced),
        (0, None),
        "a rest a nearly full disk ended at its first look was counted, or probed"
    );
    crate::assert_exactly(none.rested, 0.0);
    let (mut pacer, clock, _) = paced(2, Some(|_| SLOW), |at| at >= 40.0);
    pacer.rest();
    crate::assert_exactly(clock.at(), 40.0);
    let cut = pacer.so_far();
    assert_eq!(cut.rests, 1, "a rest cut under strain wasn't one rest");
    crate::assert_exactly(cut.rested, 40.0);
    crate::assert_exactly(cut.strained, 10.0);
}

// A machine's clock moves between any two reads of it, where the other
// cases' moves only as the pacer sleeps: counted by whether the clock
// had moved, every rest cut at its first look was a rest, on every
// machine, and no case here could tell.
#[test]
fn a_rest_cut_at_its_first_look_is_none_on_a_clock_that_moves_at_every_read() {
    let mut pacer = Pacer::paced(
        pacing(2),
        Box::new(Ticking(Cell::new(0.0))),
        None,
        Box::new(|| ()),
        Box::new(|| true),
    );
    pacer.rest();
    let none = pacer.so_far();
    assert_eq!(
        none.rests, 0,
        "a rest that slept none was counted for the moment its look took"
    );
    crate::assert_exactly(none.rested, 0.0);
}

/// A stop waits, blocked, for the guard to take it between passes, and
/// systemd kills a guard that keeps it waiting, so a rest ends for it
/// however strained the disk, and none follows. The stop is this thread's
/// alone, so no other test sees it, and it's taken back before the end.
#[cfg(target_os = "linux")]
#[test]
fn a_stop_ends_the_rest_and_every_one_after_it() {
    let (rested, after) = std::thread::spawn(|| {
        // Strained for five minutes, as a repack strains it, so a rest that
        // ignored the stop would end only after them.
        let (mut pacer, clock, _) =
            paced(2, Some(|at| if at <= 300.0 { SLOW } else { QUICK }), never);
        // SAFETY: set is a valid sigset_t; the signal goes to this thread,
        // which blocks it, and is taken back before the thread ends.
        unsafe {
            let mut set = std::mem::zeroed::<libc::sigset_t>();
            libc::sigemptyset(&raw mut set);
            libc::sigaddset(&raw mut set, libc::SIGTERM);
            libc::pthread_sigmask(libc::SIG_BLOCK, &raw const set, std::ptr::null_mut());
            libc::pthread_kill(libc::pthread_self(), libc::SIGTERM);
            pacer.rest();
            let rested = clock.at();
            for _ in 0..10 {
                pacer.unlinked();
            }
            let after = clock.at();
            let mut taken = 0;
            libc::sigwait(&raw const set, &raw mut taken);
            (rested, after)
        }
    })
    .join()
    .unwrap();
    assert!(rested < 2.0, "rested {rested} s with a stop waiting");
    crate::assert_exactly(after, rested);
}

#[test]
fn a_resting_pacer_beats_every_ten_seconds() {
    let (mut pacer, _, beats) = paced(1, Some(|_| QUICK), never);
    pacer.rest();
    assert_eq!(beats.get(), 3);
}

/// A hurried pacer on a fake clock, counting its beats.
pub fn hurried() -> (Pacer, FakeClock, Rc<Cell<u32>>) {
    let clock = FakeClock::default();
    let beats = Rc::new(Cell::new(0));
    let counted = Rc::clone(&beats);
    let pacer = Pacer::hurried(
        Box::new(clock.clone()),
        Box::new(move || counted.set(counted.get() + 1)),
    );
    (pacer, clock, beats)
}

#[test]
fn a_pacer_beats_while_it_waits_on_work_and_hands_back_its_answer() {
    // The fake clock moves a tenth of a second at each look, which is
    // far quicker than the work's real fiftieth, so it beats many times.
    let (mut pacer, _, beats) = paced(2_000, None, never);
    let answer = pacer.waiting(|| {
        std::thread::sleep(Duration::from_millis(50));
        42
    });
    assert_eq!(answer, Ok(42));
    assert!(beats.get() > 0, "it never beat as it waited");
    crate::assert_exactly(pacer.so_far().rested, 0.0);
}

#[test]
fn a_hurried_pacer_beats_while_it_waits_too() {
    let (mut pacer, _, beats) = hurried();
    let waited = pacer.waiting(|| std::thread::sleep(Duration::from_millis(50)));
    assert_eq!(waited, Ok(()));
    assert!(beats.get() > 0, "it never beat as it waited");
}

/// A stop that comes while the guard waits on work, an answer from the
/// system daemon or a commit, ends the wait at once, and the work is left
/// to end with the guard. The work here waits on a channel for up to five
/// seconds, sent to only once the wait is over, so a wait that ignored the
/// stop ends late rather than never. The stop is this thread's alone, as
/// in the rest's own test, and taken back before the end.
#[cfg(target_os = "linux")]
#[test]
fn a_stop_ends_a_wait_on_work_that_has_not_ended() {
    use disk_guard::pace::Stopped;

    let (waited, ended_first) = std::thread::spawn(|| {
        let (mut pacer, _, _) = hurried();
        let (release, wait) = std::sync::mpsc::channel::<()>();
        // SAFETY: set is a valid sigset_t; the signal goes to this thread,
        // which blocks it, and is taken back before the thread ends.
        unsafe {
            let mut set = std::mem::zeroed::<libc::sigset_t>();
            libc::sigemptyset(&raw mut set);
            libc::sigaddset(&raw mut set, libc::SIGTERM);
            libc::pthread_sigmask(libc::SIG_BLOCK, &raw const set, std::ptr::null_mut());
            libc::pthread_kill(libc::pthread_self(), libc::SIGTERM);
            let waited = pacer.waiting(move || wait.recv_timeout(Duration::from_secs(5)).is_ok());
            // The work still waits on the channel, so a send reaches it.
            let ended_first = release.send(()).is_err();
            let mut taken = 0;
            libc::sigwait(&raw const set, &raw mut taken);
            (waited, ended_first)
        }
    })
    .join()
    .unwrap();
    assert_eq!(waited, Err(Stopped), "the wait went on past a stop");
    assert!(!ended_first, "the work ended before the wait did");
}

#[test]
#[should_panic(expected = "the work broke")]
fn work_that_panics_panics_its_waiter() {
    let (mut pacer, _, _) = hurried();
    let _ = pacer.waiting(|| panic!("the work broke"));
}

#[test]
fn a_hurried_pacer_never_rests_but_keeps_beating() {
    let (mut pacer, clock, beats) = hurried();
    for _ in 0..30 {
        pacer.unlinked();
        clock.pass(1.0);
    }
    pacer.rest();
    // Only the test moved the clock.
    crate::assert_exactly(clock.at(), 30.0);
    assert_eq!(beats.get(), 2, "at ten and twenty seconds");
    crate::assert_exactly(pacer.so_far().rested, 0.0);
}
