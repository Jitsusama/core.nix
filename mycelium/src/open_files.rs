//! Raising the node's own limit on open files to all the system lets it
//! have. A node holds a descriptor for each link, each session's hold,
//! each watch and each client, so with seventy sessions and their asks it
//! runs past a thousand. The soft limit it starts with is the service
//! manager's, which is 1024 under systemd unless the unit raises it and
//! 256 under launchd, while the hard limit above it is far higher. A
//! process may raise its own soft limit as far as its hard one without
//! any privilege, so the node does, as Go's runtime does for every Go
//! program, rather than leaving its reach to whatever its unit says.
//!
//! What the node starts is given back the limit the node was started
//! with ([`as_started`]), as Go's runtime does for what it starts too: a
//! program that waits on its descriptors with `select` can't take one
//! numbered past 1024, and a session's tools are no business of the
//! node's limit.
//!
//! On a Mac the most a limit may be is read by a call of C, and that
//! call stands in [`macs`] beside the node's others of a Mac's kernel,
//! so one place answers for each.

use std::sync::OnceLock;

use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};

/// The most a soft limit on open files may be on macOS where the kernel
/// won't say its own most: `OPEN_MAX`, which every Mac takes.
#[cfg(target_os = "macos")]
const MACOS_OPEN_MAX: u64 = 10_240;

/// This process's limit on open files as it started, kept by the first
/// [`raise`].
static STARTED_WITH: OnceLock<Rlimit> = OnceLock::new();

/// What the soft limit on open files was raised from and to, where it
/// was raised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Raised {
    /// The soft limit before, or none where it was unlimited.
    pub from: Option<u64>,
    /// The soft limit after, as the kernel says it set it, or none where
    /// it is unlimited.
    pub to: Option<u64>,
}

/// How many descriptors this process holds open now, or none where the
/// system lists none of them.
#[must_use]
pub fn open() -> Option<usize> {
    // The listing holds one of its own for as long as it is read.
    let listed = std::fs::read_dir("/dev/fd").ok()?.count();
    Some(listed.saturating_sub(1))
}

/// The line a process says of a raise: what the soft limit rose from
/// and to, and how many descriptors it holds `open` as it says so,
/// where that was read.
#[must_use]
pub fn rose(raised: &Raised, open: Option<usize>) -> String {
    let rose = format!(
        "open files: the soft limit rose from {} to {}",
        said(raised.from),
        said(raised.to)
    );
    match open {
        Some(open) => format!("{rose}, with {open} open now"),
        None => rose,
    }
}

/// Raises this process's soft limit on open files to its hard limit, or
/// to the most this system takes where that is lower, answering what it
/// was raised from and to, or none where it was already there. A refusal
/// is the system's error, naming the limit asked for, and leaves the
/// limit as it was.
///
/// # Errors
///
/// Where the system refuses the new limit.
pub fn raise() -> std::io::Result<Option<Raised>> {
    let now = getrlimit(Resource::Nofile);
    let started = STARTED_WITH.get_or_init(|| now);
    let Some(new) = raised(&now, ceiling()) else {
        return Ok(None);
    };
    let asked = new.current;
    setrlimit(Resource::Nofile, new).map_err(|error| {
        std::io::Error::new(
            std::io::Error::from(error).kind(),
            format!("raising it to {} failed: {error}", said(asked)),
        )
    })?;
    Ok(Some(Raised {
        from: started.current,
        to: getrlimit(Resource::Nofile).current,
    }))
}

/// Raises this process's soft limit as [`raise`] does and keeps nothing
/// of the limit it started with: for a case that needs more files than
/// a process starts with. A test program that kept it would give each
/// holder and each run its cases start after a step between fork and
/// exec ([`as_started`]), which the standard library can't spawn, so it
/// forks the test program whole for each, all its memory with it, and
/// every case run beside waits on that.
///
/// # Errors
///
/// Where the system refuses the new limit.
#[cfg(test)]
pub(crate) fn raise_keeping_nothing() -> std::io::Result<()> {
    let now = getrlimit(Resource::Nofile);
    let Some(new) = raised(&now, ceiling()) else {
        return Ok(());
    };
    setrlimit(Resource::Nofile, new).map_err(std::io::Error::from)
}

/// Has `command` start with the limit on open files this process was
/// started with, where [`raise`] raised it since: set between its fork
/// and its exec, so this process's own stays as raised. A child whose
/// limit can't be lowered starts with this process's.
pub fn as_started(command: &mut std::process::Command) {
    use std::os::unix::process::CommandExt;

    let Some(started) = STARTED_WITH.get().copied() else {
        return;
    };
    #[expect(
        unsafe_code,
        reason = "a child is given back its limit only between fork and exec"
    )]
    // SAFETY: setrlimit is one system call, safe between fork and exec: it
    // takes no lock and allocates nothing, and the limit is copied in
    // before the fork.
    unsafe {
        command.pre_exec(move || {
            let _ = setrlimit(Resource::Nofile, started);
            Ok(())
        });
    }
}

/// The limit as said: its number, or `unlimited` where it has none.
fn said(limit: Option<u64>) -> String {
    limit.map_or_else(|| "unlimited".to_owned(), |limit| limit.to_string())
}

/// The most this system takes as a soft limit on open files whatever the
/// hard limit says, where it has one: on macOS the kernel refuses a soft
/// limit above `kern.maxfilesperproc`, an unlimited one included, as Go's
/// runtime reads it too, or 10240 where it can't be read.
#[cfg(target_os = "macos")]
fn ceiling() -> Option<u64> {
    macs::most_per_process().or(Some(MACOS_OPEN_MAX))
}

/// What a Mac's kernel says only through its calls of C: this file's
/// read of the most open files, and what the node reads of a process
/// that asks at its socket (`node::asker::unit::job`). They stand
/// together so the lint that refuses unsafe code is turned off once,
/// for calls that each write into bytes their caller holds and no
/// further.
#[cfg(target_os = "macos")]
#[expect(
    unsafe_code,
    reason = "macOS says these of itself and of a process only through sysctl and libproc"
)]
pub(crate) mod macs {
    use std::ffi::{c_int, c_uint, c_void};

    /// `kern.maxfilesperproc`, as macOS says it, or none where it says
    /// nothing a limit could be.
    pub(super) fn most_per_process() -> Option<u64> {
        let mut most: c_int = 0;
        let mut size = size_of::<c_int>();
        // SAFETY: the name is a NUL-ended string, and the value is read
        // into an int of the size given, only once sysctlbyname says it
        // succeeded.
        let read = unsafe {
            libc::sysctlbyname(
                c"kern.maxfilesperproc".as_ptr(),
                (&raw mut most).cast(),
                &raw mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        (read == 0)
            .then_some(most)
            .and_then(|most| u64::try_from(most).ok())
            .filter(|most| *most > 0)
    }

    /// What flavour `flavour` of `proc_pidinfo` tells of process
    /// `pid`, written into `into`: how many bytes, or none where the
    /// kernel tells nothing of it.
    pub(crate) fn told(pid: i32, flavour: c_int, into: &mut [u8]) -> Option<usize> {
        let size = c_int::try_from(into.len()).ok()?;
        // SAFETY: the bytes are live and as many as the size given, and
        // the kernel writes no more than that into them.
        let wrote = unsafe {
            libc::proc_pidinfo(pid, flavour, 0, into.as_mut_ptr().cast::<c_void>(), size)
        };
        usize::try_from(wrote).ok().filter(|wrote| *wrote > 0)
    }

    /// The path of the program process `pid` runs, as `proc_pidpath`
    /// writes it into `into`: how many bytes, or none where the kernel
    /// tells nothing of it.
    pub(crate) fn program(pid: i32, into: &mut [u8]) -> Option<usize> {
        let size = u32::try_from(into.len()).ok()?;
        // SAFETY: the bytes are live and as many as the size given, and
        // the kernel writes no more than that into them.
        let wrote = unsafe { libc::proc_pidpath(pid, into.as_mut_ptr().cast::<c_void>(), size) };
        usize::try_from(wrote).ok().filter(|wrote| *wrote > 0)
    }

    /// What `sysctl` says under the numbers `name`, written into
    /// `into`: how many bytes, or none where it says nothing.
    pub(crate) fn named(name: &[c_int], into: &mut [u8]) -> Option<usize> {
        let mut name = name.to_vec();
        let count = c_uint::try_from(name.len()).ok()?;
        let mut size = into.len();
        // SAFETY: the name is as many live ints as the count given, and
        // the bytes are live and as many as the size given, which the
        // kernel sets to what it wrote.
        let read = unsafe {
            libc::sysctl(
                name.as_mut_ptr(),
                count,
                into.as_mut_ptr().cast::<c_void>(),
                &raw mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        (read == 0).then_some(size)
    }
}

#[cfg(not(target_os = "macos"))]
const fn ceiling() -> Option<u64> {
    None
}

/// The limit `now` raised as far as it may go, its hard limit kept: its
/// soft limit up to its hard one, or to `ceiling` where that is lower;
/// none where the soft limit is that already, or above, which is never
/// lowered.
fn raised(now: &Rlimit, ceiling: Option<u64>) -> Option<Rlimit> {
    let most = match (now.maximum, ceiling) {
        (Some(maximum), Some(ceiling)) => Some(maximum.min(ceiling)),
        (None, ceiling) => ceiling,
        (maximum, None) => maximum,
    };
    let higher = match (now.current, most) {
        (None, _) => false,
        (Some(_), None) => true,
        (Some(current), Some(most)) => most > current,
    };
    higher.then_some(Rlimit {
        current: most,
        maximum: now.maximum,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        Resource, Rlimit, STARTED_WITH, as_started, ceiling, getrlimit, raise, raised, said,
    };

    fn limit(current: Option<u64>, maximum: Option<u64>) -> Rlimit {
        Rlimit { current, maximum }
    }

    // Each call of a Mac's kernel here is handed bytes its caller
    // holds and their count, and must write no further: a place too
    // short for the answer is handed each, of this process, with
    // marked bytes after it. No machine but a Mac has the calls, so
    // nothing is asked anywhere else, which the case says past what a
    // run holds back of one that passes.
    #[test]
    fn a_macs_calls_write_no_further_than_the_bytes_handed_them() {
        #[cfg(not(target_os = "macos"))]
        {
            use std::io::Write as _;
            let case = "a_macs_calls_write_no_further_than_the_bytes_handed_them";
            let why = "it asks a Mac's own kernel, and this is no Mac";
            let said = format!("{case} judged nothing: {why}\n");
            std::io::stderr()
                .write_all(said.as_bytes())
                .expect("said aloud");
        }
        #[cfg(target_os = "macos")]
        {
            const HANDED: usize = 8;
            const MARK: u8 = 0xAA;
            let own = i32::try_from(std::process::id()).expect("a pid is an int");
            let procargs = [libc::CTL_KERN, libc::KERN_PROCARGS2, own];
            let calls: [(&str, &dyn Fn(&mut [u8]) -> Option<usize>); 3] = [
                ("proc_pidinfo", &|into| super::macs::told(own, 17, into)),
                ("proc_pidpath", &|into| super::macs::program(own, into)),
                ("sysctl", &|into| super::macs::named(&procargs, into)),
            ];
            for (call, asked) in calls {
                let mut place = [MARK; 64];
                let (handed, after) = place.split_at_mut(HANDED);
                let wrote = asked(handed);
                assert!(
                    wrote.unwrap_or(0) <= HANDED,
                    "wanted {call} to say it wrote no more than the {HANDED} bytes handed \
                     it, and it said {wrote:?}"
                );
                assert!(
                    after.iter().all(|byte| *byte == MARK),
                    "wanted {call} to leave the bytes after those handed it as they were"
                );
            }
        }
    }

    // A Mac starts no program with a pipe once it holds more than
    // 10,240 descriptors, and a climb toward that shows nowhere else:
    // the line that says the limit says how many are open beside it.
    #[test]
    fn the_line_of_a_raise_says_how_many_descriptors_are_open() {
        let raised = super::Raised {
            from: Some(256),
            to: None,
        };
        assert_eq!(
            super::rose(&raised, Some(41)),
            "open files: the soft limit rose from 256 to unlimited, with 41 open now"
        );
        assert_eq!(
            super::rose(&raised, None),
            "open files: the soft limit rose from 256 to unlimited",
            "a count the system didn't give is left out"
        );
        let open = super::open();
        assert!(
            open.is_some_and(|open| open >= 3),
            "wanted this process's own count, its three streams at the least, and read {open:?}"
        );
    }

    #[test]
    fn a_soft_limit_goes_up_to_the_hard_one() {
        assert_eq!(
            raised(&limit(Some(1024), Some(524_288)), None),
            Some(limit(Some(524_288), Some(524_288))),
            "systemd's soft 1024 rises to its hard limit"
        );
        assert_eq!(
            raised(&limit(Some(1024), None), None),
            Some(limit(None, None)),
            "an unlimited hard limit leaves the soft one unlimited too"
        );
    }

    #[test]
    fn a_ceiling_holds_it_below_an_unlimited_or_higher_hard_limit() {
        assert_eq!(
            raised(&limit(Some(256), None), Some(184_320)),
            Some(limit(Some(184_320), None)),
            "launchd's soft 256 under an unlimited hard limit stops at the ceiling"
        );
        assert_eq!(
            raised(&limit(Some(256), Some(4096)), Some(184_320)),
            Some(limit(Some(4096), Some(4096))),
            "a hard limit below the ceiling is the most"
        );
    }

    #[test]
    fn a_limit_already_as_high_is_left_and_none_is_lowered() {
        assert_eq!(
            raised(&limit(Some(524_288), Some(524_288)), None),
            None,
            "already at its hard limit"
        );
        assert_eq!(
            raised(&limit(Some(65_536), Some(524_288)), Some(10_240)),
            None,
            "a soft limit above the ceiling isn't lowered to it"
        );
        assert_eq!(
            raised(&limit(None, None), Some(10_240)),
            None,
            "an unlimited soft limit isn't lowered to the ceiling"
        );
    }

    /// What names, to a run of the test program, that it is the one
    /// the case below runs apart.
    const APART: &str = "MYCELIUM_TEST_RAISES_APART";

    /// Run in a test program of its own, begun with a soft limit of
    /// 256: the first raise keeps what its process started with, and
    /// the test program the cases share keeps none
    /// ([`super::raise_keeping_nothing`]).
    #[test]
    fn the_process_takes_all_it_may_and_what_it_starts_gets_what_it_started_with() {
        if std::env::var_os(APART).is_none() {
            let this = std::env::current_exe().expect("this test program");
            let case = "open_files::tests::\
                        the_process_takes_all_it_may_and_what_it_starts_gets_what_it_started_with";
            let apart = std::process::Command::new("sh")
                .args(["-c", "ulimit -S -n 256 && exec \"$@\"", "sh"])
                .arg(this)
                .args([case, "--exact"])
                .env(APART, "1")
                .output()
                .expect("the test program runs again");
            let said = String::from_utf8_lossy(&apart.stdout);
            assert!(
                apart.status.success() && said.contains("test result: ok. 1 passed"),
                "the case passes in a test program of its own: {said}{}",
                String::from_utf8_lossy(&apart.stderr)
            );
            return;
        }
        let before = getrlimit(Resource::Nofile);
        raise().expect("a process may raise its own soft limit");
        let expected = raised(&before, ceiling()).unwrap_or(before);
        assert_eq!(
            getrlimit(Resource::Nofile),
            expected,
            "the soft limit is all the hard limit and the system allow"
        );
        assert_eq!(
            raise().expect("and ask again"),
            None,
            "a second raise finds it raised already"
        );

        let started = STARTED_WITH.get().expect("kept by the first raise");
        let mut child = std::process::Command::new("sh");
        child.args(["-c", "ulimit -n"]);
        as_started(&mut child);
        let output = child.output().expect("sh runs");
        let child_said = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        assert_eq!(
            child_said,
            said(started.current),
            "a child starts with the limit this process started with"
        );
    }
}
