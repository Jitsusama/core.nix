//! An instant on the kernel's boot clock, which counts the machine's
//! sleep, for the chooser's and the air's judgements of how long ago
//! something happened: a point kept off an hour, a give-way held a
//! settle, an access point last heard so long ago. A point's warnings
//! and the echoes a minute is measured from are still timed on tokio's
//! clock: the echoes are dropped as the machine wakes
//! (`measure::Measures::slept`), so a span before a sleep is never read as
//! the span up to now. tokio's `Instant` is of the
//! monotonic clock, which stops while the machine sleeps, so a night
//! asleep would read as no time at all, and a point kept off an hour
//! before a suspend would still be kept off for most of that hour after
//! waking. Timers that only drive an action (a sleep, an arrival's
//! deadline) stay on tokio's clock, which is the one its timers wake by:
//! a deadline on this clock would wake late by as long as the machine
//! slept.
//!
//! A type of its own rather than a `Duration`, so the compiler refuses a
//! boot instant where tokio's is meant, and the other way round.

use std::fmt;
use std::ops::{Add, AddAssign, Sub};

use tokio::time::Duration;

use crate::learn;

/// How far before boot an instant reaches, so one taken back from a
/// boot's first minutes is still one, as it is on tokio's clock on Linux:
/// a move never made is held a settle less a span back from now
/// (`choose::unmade`), and an instant that couldn't be made would have it
/// held a whole settle. A day, more than anything wifid takes back.
const REACH: Duration = Duration::from_hours(24);

/// A time on the boot clock, as how long after `REACH` before boot it
/// was, the machine's sleep counted.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant(Duration);

impl Instant {
    /// The boot clock now (`learn::booted`).
    pub fn now() -> Instant {
        Instant(learn::booted() + REACH)
    }

    /// How long the machine had been up at this instant, its sleep
    /// counted, as what's learned is timed by (learn.rs), or none for an
    /// instant before boot.
    pub fn since_boot(self) -> Duration {
        self.0.saturating_sub(REACH)
    }

    /// How long after `earlier` this is, or none where it's before, as
    /// tokio's `Instant` saturates.
    pub fn duration_since(self, earlier: Instant) -> Duration {
        self.0.saturating_sub(earlier.0)
    }

    /// The same as `duration_since`, named as tokio names it, so a reader
    /// sees it saturates.
    pub fn saturating_duration_since(self, earlier: Instant) -> Duration {
        self.duration_since(earlier)
    }

    /// The instant `back` before this one, unless that's further before
    /// boot than `REACH`.
    pub fn checked_sub(self, back: Duration) -> Option<Instant> {
        self.0.checked_sub(back).map(Instant)
    }
}

/// Said by how long after or before boot it is, as its own count is
/// from `REACH` before boot, which would mislead a reader of a panic.
impl fmt::Debug for Instant {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.checked_sub(REACH) {
            Some(after) => write!(formatter, "Instant({after:?} after boot)"),
            None => write!(
                formatter,
                "Instant({:?} before boot)",
                REACH.saturating_sub(self.0)
            ),
        }
    }
}

impl Add<Duration> for Instant {
    type Output = Instant;

    fn add(self, later: Duration) -> Instant {
        Instant(self.0 + later)
    }
}

impl AddAssign<Duration> for Instant {
    fn add_assign(&mut self, later: Duration) {
        self.0 += later;
    }
}

/// Panics where the result would be further before boot than `REACH`, as
/// tokio's `Instant` panics before its clock's start: nothing wifid takes
/// back is that long. The panic says how far before boot it would have
/// been, as an instant exactly `REACH` before boot is still one.
impl Sub<Duration> for Instant {
    type Output = Instant;

    fn sub(self, back: Duration) -> Instant {
        self.checked_sub(back).unwrap_or_else(|| {
            panic!(
                "{back:?} before {self:?} would be {:?} before boot, further than the {REACH:?} \
                 an instant reaches",
                back.saturating_sub(self.0) + REACH
            )
        })
    }
}

/// How long after `earlier` this is, or none where it's before, as
/// `duration_since`.
impl Sub<Instant> for Instant {
    type Output = Duration;

    fn sub(self, earlier: Instant) -> Duration {
        self.duration_since(earlier)
    }
}

/// A case run again where the boot clock is a day ahead of the monotonic
/// one, as a machine's are once it has slept a day: nothing short of a
/// suspend parts the two otherwise, so a case that reads the monotonic
/// clock in the boot clock's place would pass anywhere else.
#[cfg(test)]
pub mod asleep {
    use std::ffi::CString;
    use std::io;
    use std::os::unix::process::CommandExt;
    use std::process::Command;

    use tokio::time::Duration;

    /// How far ahead of the monotonic clock the boot clock is there.
    pub const SLEPT: Duration = Duration::from_hours(24);

    /// Set in the case run again, so it reads the clocks rather than run
    /// itself again.
    const THERE: &str = "WIFID_TEST_A_DAY_ASLEEP";

    /// Whether this is the case run again, a day asleep.
    pub fn there() -> bool {
        std::env::var_os(THERE).is_some()
    }

    /// Runs `case`, by the name the test harness gives it, again in a time
    /// namespace whose boot clock is `SLEPT` ahead, and fails unless it
    /// passes there. A machine that can't make the namespace fails it too,
    /// saying so, rather than leave the clock untold.
    pub fn after_a_day(case: &str) {
        let offsets = format!("{} {} 0\n", libc::CLOCK_BOOTTIME, SLEPT.as_secs()).into_bytes();
        let file = CString::new("/proc/self/timens_offsets").expect("a path with no nul");
        let binary = std::env::current_exe().expect("the test's own binary");
        let mut command = Command::new(binary);
        command
            .args([case, "--exact", "--test-threads=1"])
            .env(THERE, "1");
        // SAFETY: between the fork and the exec the hook calls only
        // unshare, open, write, close, fork, waitpid and _exit, each safe
        // after a fork in a process of many threads, on what was made
        // before the fork.
        unsafe {
            command.pre_exec(move || {
                // The user namespace gives the hold on time that the time
                // namespace's offsets are set with. Unsharing moves only
                // the children made after it into the time namespace, not
                // the caller, so the hook forks once more and the fork's
                // child runs the case there. Left to the exec, some
                // kernels keep the case outside, where it can make no
                // thread: a lent builder refused the harness's with
                // EINVAL (29 Nov).
                if libc::unshare(libc::CLONE_NEWUSER | libc::CLONE_NEWTIME) != 0 {
                    return Err(io::Error::last_os_error());
                }
                let fd = libc::open(file.as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC);
                if fd < 0 {
                    return Err(io::Error::last_os_error());
                }
                let wrote = libc::write(fd, offsets.as_ptr().cast(), offsets.len());
                let error = io::Error::last_os_error();
                libc::close(fd);
                if usize::try_from(wrote).ok() != Some(offsets.len()) {
                    return Err(error);
                }
                let case = libc::fork();
                if case < 0 {
                    return Err(io::Error::last_os_error());
                }
                if case > 0 {
                    // The output pipes are the case's too, so this waits
                    // and ends as it did, for `output` to read.
                    let mut status = 0;
                    while libc::waitpid(case, &raw mut status, 0) < 0 {
                        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
                            libc::_exit(127);
                        }
                    }
                    libc::_exit(if libc::WIFEXITED(status) {
                        libc::WEXITSTATUS(status)
                    } else {
                        128_i32.saturating_add(libc::WTERMSIG(status))
                    });
                }
                Ok(())
            });
        }
        let ran = command.output().unwrap_or_else(|error| {
            panic!(
                "no time namespace a day asleep could be made, so {case} can't tell the boot \
                 clock from the monotonic: {error}"
            )
        });
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&ran.stdout),
            String::from_utf8_lossy(&ran.stderr)
        );
        assert!(
            ran.status.success() && said.contains(" 1 passed"),
            "{case} failed a day asleep, or never ran there ({}): {said}",
            ran.status
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_instant_is_the_boot_clock_read_and_goes_on_from_it() {
        let before = learn::booted();
        let now = Instant::now();
        assert!(
            before <= now.since_boot() && now.since_boot() <= learn::booted(),
            "now read {now:?}, not the boot clock between {before:?} and after"
        );
        assert!(Instant::now() >= now, "the boot clock went back");
    }

    #[test]
    fn an_instant_counts_a_day_asleep() {
        if !asleep::there() {
            asleep::after_a_day("boot::tests::an_instant_counts_a_day_asleep");
            return;
        }
        let monotonic = learn::read_clock(libc::CLOCK_MONOTONIC);
        let now = Instant::now();
        assert!(
            now.since_boot() >= monotonic + asleep::SLEPT,
            "a day asleep, now read {now:?}, {monotonic:?} on the monotonic clock: the day \
             wasn't counted"
        );
    }

    #[test]
    #[should_panic(
        expected = "would be 86401s before boot, further than the 86400s an instant reaches"
    )]
    fn an_instant_further_before_boot_than_it_reaches_says_how_far() {
        let boot = Instant(REACH);
        let _ = boot - (REACH + Duration::from_secs(1));
    }

    #[test]
    fn its_arithmetic_saturates_as_tokio_s_does_and_reaches_a_day_before_boot() {
        let now = Instant::now();
        let later = now + Duration::from_mins(5);
        assert_eq!(
            later - now,
            Duration::from_mins(5),
            "five minutes on read otherwise"
        );
        assert_eq!(
            now - later,
            Duration::ZERO,
            "an earlier instant read as later"
        );
        assert_eq!(
            now.saturating_duration_since(later),
            Duration::ZERO,
            "saturating read an earlier instant as later"
        );
        assert_eq!(
            later - Duration::from_mins(5),
            now,
            "five minutes back read otherwise"
        );
        let mut stepped = now;
        stepped += Duration::from_mins(5);
        assert_eq!(stepped, later, "five minutes stepped on read otherwise");
        let before_boot = now.checked_sub(now.since_boot() + Duration::from_mins(8));
        assert_eq!(
            before_boot.map(Instant::since_boot),
            Some(Duration::ZERO),
            "eight minutes before boot wasn't an instant, or said time since boot"
        );
        assert_eq!(
            before_boot.map(|before| before + Duration::from_mins(8)),
            now.checked_sub(now.since_boot()),
            "eight minutes before boot and back didn't reach boot"
        );
        let reached = now.checked_sub(now.since_boot() + REACH);
        assert_eq!(
            reached.map(|reached| format!("{reached:?}")),
            Some("Instant(86400s before boot)".to_owned()),
            "an instant as far before boot as it reaches wasn't made"
        );
        assert_eq!(
            now.checked_sub(now.since_boot() + REACH + Duration::from_nanos(1)),
            None,
            "an instant further before boot than it reaches was made"
        );
    }

    #[test]
    fn an_instant_says_how_long_after_or_before_boot_it_is() {
        let boot = Instant(REACH);
        assert_eq!(
            format!("{:?}", boot + Duration::from_secs(90)),
            "Instant(90s after boot)",
            "an instant after boot was said otherwise"
        );
        assert_eq!(
            format!("{:?}", boot - Duration::from_secs(90)),
            "Instant(90s before boot)",
            "an instant before boot was said otherwise"
        );
    }
}
