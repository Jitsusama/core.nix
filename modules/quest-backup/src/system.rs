//! What only the system can say and do: this machine's name, the local
//! time, how long it has been awake, where macOS keeps this user's
//! temporary files, and ending a process group, by hand or as a signal
//! ends this process.

use std::ffi::CStr;
use std::process::{Command, Stdio};
use std::sync::Once;
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

// POSIX's, in every C library this runs on, though the libc crate doesn't
// name it.
unsafe extern "C" {
    fn tzset();
}

/// This machine's host name, without its domain.
pub fn short_hostname() -> String {
    let mut name = [0u8; 256];
    // SAFETY: the buffer is as long as the length given, and gethostname
    // writes no further.
    let failed = unsafe { libc::gethostname(name.as_mut_ptr().cast(), name.len()) } != 0;
    if failed {
        return String::new();
    }
    let end = name
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(name.len());
    let full = String::from_utf8_lossy(&name[..end]);
    full.split('.').next().unwrap_or_default().to_owned()
}

/// The time now, in this machine's time zone, as a strftime format writes
/// it.
pub fn local_time(format: &CStr) -> String {
    let mut written = [0u8; 128];
    // SAFETY: tzset reads the time zone into libc's own state, which
    // localtime_r then reads; both are given pointers to values that live
    // for the call, and strftime writes at most the buffer's length.
    let length = unsafe {
        tzset();
        let now = libc::time(std::ptr::null_mut());
        let mut local: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&raw const now, &raw mut local).is_null() {
            return String::new();
        }
        libc::strftime(
            written.as_mut_ptr().cast(),
            written.len(),
            format.as_ptr(),
            &raw const local,
        )
    };
    String::from_utf8_lossy(&written[..length]).into_owned()
}

/// The time now, as each line of a backup's log begins.
pub fn stamp() -> String {
    local_time(c"%Y-%m-%dT%H:%M:%S%z")
}

/// How long this machine has been awake since it started, in seconds, or
/// None when it can't say: Linux's monotonic clock, which stands still
/// while the machine sleeps, so two readings an hour apart are an hour of
/// it running. Only a machine that keeps a sign of Joel asks (away.rs),
/// which is Linux.
pub fn awake() -> Option<i64> {
    seconds_by(libc::CLOCK_MONOTONIC)
}

/// How long this machine has slept since it started, in seconds, or None
/// when it can't say: how far Linux's clock that runs through a sleep is
/// ahead of the one that stands still in it. Nothing else says a machine
/// slept, so a machine that isn't Linux never says it has.
pub fn asleep() -> Option<i64> {
    #[cfg(target_os = "linux")]
    {
        Some(seconds_by(libc::CLOCK_BOOTTIME)? - seconds_by(libc::CLOCK_MONOTONIC)?)
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// How much longer asleep a machine must read to have slept, in seconds:
/// its two clocks are read one after the other and may differ by one.
pub const SLEPT: i64 = 60;

/// What a machine's clocks read at one moment: how long it had slept and
/// been awake since it started, and the time, in seconds since 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clocks {
    pub asleep: i64,
    pub awake: i64,
    pub time: i64,
}

impl Clocks {
    /// What they read now, or None on a machine that can't say how long
    /// it has slept.
    pub fn now() -> Option<Clocks> {
        Some(Clocks {
            asleep: asleep()?,
            awake: awake()?,
            time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .ok()
                .and_then(|since| i64::try_from(since.as_secs()).ok())?,
        })
    }

    /// Whether the machine has slept since they read this: by the
    /// kernel's count of its sleep, or, for a sleep the kernel doesn't
    /// tell of, by more time gone than the machine was awake for. A time
    /// set forward by a minute reads as a sleep, which costs a wait. A
    /// machine that can't say how long it has slept never says it has.
    pub fn slept_since(&self) -> bool {
        Clocks::now().is_some_and(|now| {
            let awake = now.awake.saturating_sub(self.awake);
            let passed = now.time.saturating_sub(self.time);
            now.asleep.saturating_sub(self.asleep) >= SLEPT || passed.saturating_sub(awake) >= SLEPT
        })
    }
}

/// What one of the kernel's clocks reads, in whole seconds.
fn seconds_by(clock: libc::clockid_t) -> Option<i64> {
    let mut now = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: clock_gettime writes the one timespec it is given, which
    // lives for the call.
    let failed = unsafe { libc::clock_gettime(clock, &raw mut now) } != 0;
    (!failed).then_some(now.tv_sec)
}

/// A name for this start of the machine, which the next start doesn't
/// share, or nothing where the kernel gives none.
pub fn started() -> String {
    // A kernel with no such file names no start, as a Mac's: two moments
    // then share the empty name, and their clocks alone tell a start.
    std::fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .map(|id| id.trim().to_owned())
        .unwrap_or_default()
}

/// Stop a process group, as a program that hangs and everything it
/// started. One already gone has nothing left to stop.
pub fn stop_group(leader: u32) {
    let Ok(group) = libc::pid_t::try_from(leader) else {
        return;
    };
    // SAFETY: kill takes two numbers and touches no memory; a negative
    // process number names the group.
    unsafe {
        libc::kill(-group, libc::SIGKILL);
    }
}

/// The process group a signal that ends this process ends first, or 0
/// for none.
static ENDS_TOO: AtomicI32 = AtomicI32::new(0);

/// The signals that end this process and that something sends it: a
/// service manager's stop, the terminal's Ctrl-C and its hanging up.
const ENDING: [libc::c_int; 3] = [libc::SIGTERM, libc::SIGINT, libc::SIGHUP];

/// End the group that ends with this process, then let the signal end
/// this process as it would have.
extern "C" fn end_the_group_too(signal: libc::c_int) {
    let group = ENDS_TOO.load(Ordering::SeqCst);
    // SAFETY: kill, signal and raise take numbers, touch no memory of
    // this program's and may be called from a signal's handler. The
    // signal raised is held until this handler returns, and then ends the
    // process, its handler being the system's own again.
    unsafe {
        if group > 0 {
            libc::kill(-group, libc::SIGKILL);
        }
        libc::signal(signal, libc::SIG_DFL);
        libc::raise(signal);
    }
}

/// While this is kept, a signal that ends this process ends its group
/// too.
pub struct EndingToo(libc::pid_t);

impl Drop for EndingToo {
    fn drop(&mut self) {
        // Only its own: a group named since stays named.
        let _ = ENDS_TOO.compare_exchange(self.0, 0, Ordering::SeqCst, Ordering::SeqCst);
    }
}

/// Have a signal that ends this process end a process group first, until
/// what this returns is dropped: a program started in a group of its own
/// is out of reach of the terminal's Ctrl-C, and of launchd, which ends a
/// job by its group, so stopped with a push under way this process would
/// leave the push running. A signal this process was started ignoring
/// stays ignored.
///
/// One group at a time: a second takes the first's place, which the
/// program never asks for, running one such tool at a time. Its tests do,
/// many to a process, so a test of this runs the program itself
/// (tests/command.rs). A signal that arrives after a program has started
/// and before its group is named here ends this process alone.
pub fn ending_with_this_process(leader: u32) -> EndingToo {
    static WATCHED: Once = Once::new();
    WATCHED.call_once(|| {
        let handler = end_the_group_too as extern "C" fn(libc::c_int) as libc::sighandler_t;
        for signal in ENDING {
            // SAFETY: sigaction given no new action only writes the one
            // it is handed, all zeroes being a value of it; signal takes
            // a number and a handler that is a function of this
            // program's, kept for as long as it runs.
            unsafe {
                let mut before: libc::sigaction = std::mem::zeroed();
                let asked = libc::sigaction(signal, std::ptr::null(), &raw mut before) == 0;
                if asked && before.sa_sigaction != libc::SIG_IGN {
                    libc::signal(signal, handler);
                }
            }
        }
    });
    let group = libc::pid_t::try_from(leader).unwrap_or(0);
    ENDS_TOO.store(group, Ordering::SeqCst);
    EndingToo(group)
}

/// This user's temporary folder, as macOS gives every login, or None
/// elsewhere or when it can't say.
pub fn macos_temp() -> Option<String> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let output = Command::new("/usr/bin/getconf")
        .arg("DARWIN_USER_TEMP_DIR")
        .stdin(Stdio::inherit())
        .stderr(Stdio::piped())
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let temp = String::from_utf8_lossy(&output.stdout);
    let temp = crate::text::strip(&temp);
    (!temp.is_empty()).then(|| temp.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamp_says_the_time_and_its_offset() {
        let stamp = stamp();
        let pattern = regex::Regex::new(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}[+-]\d{4}$").unwrap();
        assert!(pattern.is_match(&stamp), "{stamp}");
    }

    /// What the kernel says of how long it has been up, a sleep included.
    #[cfg(target_os = "linux")]
    fn uptime() -> i64 {
        let uptime = std::fs::read_to_string("/proc/uptime").unwrap();
        let whole = uptime.split('.').next().unwrap();
        whole.trim().parse().unwrap()
    }

    // A machine that has never slept reads the same by both clocks, so
    // this tells them apart only from the time of day and the like; which
    // of the two stands still in a sleep is the kernel's to say.
    #[cfg(target_os = "linux")]
    #[test]
    fn awake_and_asleep_are_together_how_long_the_machine_has_been_up() {
        let awake = awake().unwrap();
        let asleep = asleep().unwrap();

        assert!(awake >= 0 && asleep >= -1, "{awake} awake, {asleep} asleep");
        assert!(
            (awake + asleep - uptime()).abs() <= 2,
            "{awake} awake and {asleep} asleep of {} up",
            uptime()
        );
    }
}
