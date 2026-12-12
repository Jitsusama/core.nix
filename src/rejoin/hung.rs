//! A join whose own terminal hangs up: how its going is heard
//! ([`terminal_hung_up`]), once and on no clock, and how what the
//! join started is ended with it ([`hangs_up`]), so none is left
//! reading the terminal the next join reads. A join that lets what
//! it started go for another reason, as one that follows its session
//! to another machine does, ends it the same way ([`hung_up`]).

use std::io;
use std::time::Duration;

use super::HUNG_UP;

/// How long what a join started has to end, once hung up, before the
/// process it started is killed.
const HUNG_UP_WITHIN: Duration = Duration::from_secs(2);

/// Ends what `joined`, a process this one started, and all it started
/// in this process's own group: the group is hung up, as a terminal
/// that goes hangs up those reading it, and `joined` is waited for no
/// longer than [`HUNG_UP_WITHIN`] before it is killed as it is let
/// go. A holder's program leads a group of its own and no terminal
/// ([`crate::hold::holder`]), so its exit alone would signal nobody, and
/// killing the one process would leave what that started, as a
/// provider's program's own SSH, joined and reading the terminal the
/// next join reads. Only what left the group, or a session of its
/// own, is not reached. Where this process leads no group, or can't
/// hear the signal itself, `joined` alone is killed.
pub(super) async fn hung_up(joined: &mut tokio::process::Child) {
    use tokio::signal::unix::{SignalKind, signal};
    let leads = rustix::process::getpgrp() == rustix::process::getpid();
    // Heard here from now on, so it ends what this started and not
    // this, which is still to exit as a parked program does.
    if leads && signal(SignalKind::hangup()).is_ok() {
        let _ = rustix::process::kill_current_process_group(rustix::process::Signal::HUP);
        let _ = tokio::time::timeout(HUNG_UP_WITHIN, joined.wait()).await;
    }
}

/// Ends `joined`, the terminal this process reads having hung up,
/// with all it started in this process's group where this process
/// leads one ([`hung_up`]), and answers what the join ends with
/// then.
pub(super) async fn hangs_up(joined: &mut tokio::process::Child) -> i32 {
    hung_up(joined).await;
    HUNG_UP
}

/// What is told, once and for good, as the terminal this process
/// reads hangs up: waited for once in this process on a thread
/// nothing waits for, on no clock, and nothing is read from it, as
/// what a person types there is the next join's. Never told where
/// what this process reads is no terminal, or one whose hang-up
/// can't be waited for, as none can be off Linux
/// ([`terminal_hangs_up`]).
fn hang_up_told() -> &'static tokio::sync::watch::Receiver<bool> {
    static TOLD: std::sync::OnceLock<tokio::sync::watch::Receiver<bool>> =
        std::sync::OnceLock::new();
    TOLD.get_or_init(|| {
        let (tell, told) = tokio::sync::watch::channel(false);
        // Where it can't be waited for, or the machine gives no
        // thread to wait on, what tells is let go, and nothing is
        // ever told.
        let _ = std::thread::Builder::new().spawn(move || {
            if terminal_hangs_up() {
                let _ = tell.send(true);
            }
        });
        told
    })
}

/// Ends once the terminal this process reads has hung up, as a
/// hold's has once its holder is gone. A holder's program leads a
/// session of its own and no terminal ([`crate::hold::holder`]), so a holder
/// killed outright hangs nobody up, and a join reads nothing that
/// would tell it. One that waited for a window stood for ever, one
/// for each holder killed while its window was closed (Z3U3FS's
/// finding of 10 December 2026, by WT3NC4's count); one whose
/// window was open stood with the SSH it had started, which ends
/// for no terminal's hang-up, and the far seat stayed joined (the
/// measure of 10 December 2026). Never ends where the hang-up is
/// never told ([`hang_up_told`]).
pub(super) async fn terminal_hung_up() {
    let mut told = hang_up_told().clone();
    if told.wait_for(|hung_up| *hung_up).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// Whether the terminal this process reads is known to have hung
/// up, as [`terminal_hung_up`] waits for: false until it is told.
pub(super) fn terminal_has_hung_up() -> bool {
    *hang_up_told().borrow()
}

/// Waits, for as long as it takes, until the terminal this process
/// reads has hung up: asked for nothing that can be read or written
/// there, so only its hang-up, or a fault of it, ends the wait.
/// False at once where what this process reads is no device, as a
/// pipe whose writer has gone would read as hung up, and where the
/// wait ends otherwise than by a hang-up. False at once off Linux
/// too: a Mac's `poll` answers a hang-up only where reading is
/// asked for, which each key typed answers as well (CGFUHT's read
/// of 10 December 2026), so a join there waits as it did before
/// until it is told another way.
fn terminal_hangs_up() -> bool {
    use rustix::event::{PollFd, PollFlags, poll};
    if !cfg!(target_os = "linux") {
        return false;
    }
    let input = io::stdin();
    let device = rustix::fs::fstat(&input)
        .is_ok_and(|is| rustix::fs::FileType::from_raw_mode(is.st_mode).is_char_device());
    if !device {
        return false;
    }
    loop {
        let mut asked = [PollFd::new(&input, PollFlags::empty())];
        match poll(&mut asked, None) {
            Ok(_) => {
                let [answered] = &asked;
                return answered.revents().contains(PollFlags::HUP);
            }
            Err(rustix::io::Errno::INTR) => {}
            Err(_) => return false,
        }
    }
}
