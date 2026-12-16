//! The model's process leaves no core where it dies.
//!
//! A failure in OpenVINO ends the process by abort (ask.rs), and an
//! abort hands the whole process to the machine's core dump handler:
//! some 15 GB of it with Gemma 4 loaded. On the XPS 14 each of two such
//! deaths (2026-12-15) ran the handler five to six seconds, with 2 GiB
//! of memory of its own and 0.6 GiB written to the disk, the first
//! inside the worst minute Joel's programs had that evening, the
//! kernel's Normal zone at 74 MiB three seconds after the abort. The
//! core was of no use to anyone: what died is the graphics driver's to
//! say, and it says so in the journal.
//!
//! So the process sets its own limit on a core to nothing before it
//! loads. The kernel still starts the handler, which then says the
//! process ended without a core and reads none. It's the process's own
//! limit, not its group's, since a scope takes no such setting and a
//! summary asked for by hand runs in no group of the summarizer's.

use std::io;

/// Sets the size of the core this process may leave to nothing, for
/// good: the hard limit goes with the soft one.
///
/// # Errors
///
/// When the kernel refuses the limit.
pub fn leave_none() -> io::Result<()> {
    let none = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: setrlimit reads the one limit it's given, which outlives
    // the call, and changes nothing but this process's limit.
    if unsafe { libc::setrlimit(libc::RLIMIT_CORE, &raw const none) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_process_told_to_leave_no_core_may_leave_one_of_no_size() {
        leave_none().expect("the kernel refused a core limit of nothing");
        let mut now = libc::rlimit {
            rlim_cur: 1,
            rlim_max: 1,
        };
        // SAFETY: getrlimit writes the one limit it's given, which
        // outlives the call.
        let read = unsafe { libc::getrlimit(libc::RLIMIT_CORE, &raw mut now) };
        assert_eq!(
            (read, now.rlim_cur, now.rlim_max),
            (0, 0, 0),
            "a process told to leave no core may still leave one"
        );
    }
}
