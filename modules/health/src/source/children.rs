//! The followers' processes, kept so health's end ends each: started and
//! taken back by each follower's thread, held asleep and let run by the
//! journal's beat (`beat.rs`), and ended as health ends.

use std::collections::BTreeMap;
use std::io;
use std::mem;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use libc::c_int;

use super::beat::Pace;

/// How long followers a beat holds get to say what they held and end,
/// once asked to as health ends, before they're killed: journalctl says
/// its lines and ends within milliseconds, and one stuck past this, as on
/// a pipe nothing reads, would otherwise hold health's end.
const END_WITHIN: Duration = Duration::from_millis(500);

/// How often a wait on the followers or on their beat looks again.
const LOOKS_EVERY: Duration = Duration::from_millis(5);

/// The children of `Followers`, shared with each follower's thread.
#[derive(Clone, Default)]
pub(super) struct Children(Arc<Mutex<Running>>);

/// What `Children` holds: each follower still running, by its process's
/// id, whether they've been ended, whether the beat holds them asleep,
/// the beat's thread once it keeps one, and the pace it keeps.
#[derive(Default)]
pub(super) struct Running {
    children: BTreeMap<u32, Child>,
    ended: bool,
    pub(super) held: bool,
    beat: Option<JoinHandle<()>>,
    pace: Pace,
}

impl Children {
    /// Children whose beat keeps `pace`, for a test to quicken.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn paced(pace: Pace) -> Self {
        let children = Self::default();
        children.running().pace = pace;
        children
    }

    pub(super) fn running(&self) -> MutexGuard<'_, Running> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Start `command`, its output piped, kept until its thread takes it
    /// back: its process's id and output, or none once they've been
    /// ended, when it isn't started. It starts under the lock, so health's
    /// end can't come between its start and its keeping, where health's
    /// exit would leave it unkept and running.
    pub(super) fn start(&self, command: &mut Command) -> io::Result<Option<(u32, ChildStdout)>> {
        let mut running = self.running();
        if running.ended {
            return Ok(None);
        }
        let mut child = command.stdout(Stdio::piped()).spawn()?;
        let out = child.stdout.take();
        let id = child.id();
        // Kept even without its output, so health's end still ends it.
        running.children.insert(id, child);
        out.map(|out| Some((id, out)))
            .ok_or_else(|| io::Error::other("no output"))
    }

    /// The child whose process is `id`, for its thread to wait on once
    /// its output ends, or none once they've been ended.
    pub(super) fn take(&self, id: u32) -> Option<Child> {
        self.running().children.remove(&id)
    }

    /// The pace the followers' beat keeps.
    pub(super) fn pace(&self) -> Pace {
        self.running().pace
    }

    /// Keep the thread of the beat that holds these, for `heard_out`.
    pub(super) fn keep(&self, beat: JoinHandle<()>) {
        self.running().beat = Some(beat);
    }

    /// Stop every child still running where it is, as a terminal's
    /// suspend does, so none wakes until `release`; one started since
    /// runs on until the next hold. Nothing once they've been ended.
    pub(super) fn hold(&self) {
        let mut running = self.running();
        if running.ended {
            return;
        }
        running.children.values().for_each(|child| {
            send(child, libc::SIGSTOP);
        });
        running.held = true;
    }

    /// Let every child held run on.
    pub(super) fn release(&self) {
        let mut running = self.running();
        if mem::take(&mut running.held) {
            running.children.values().for_each(|child| {
                send(child, libc::SIGCONT);
            });
        }
    }

    /// End every child still running, and wait on each. Where a beat
    /// keeps them, each is asked to end and let run, as a service
    /// manager's stop does, since journalctl then says the lines written
    /// since the last beat and ends whole, held asleep or not (systemd
    /// 262, 18 December), and only one still running `END_WITHIN` on is
    /// killed. Otherwise each is killed at once. Either is sent to all
    /// within the lock, so an end beside this can't return before every
    /// child has been told to end.
    pub(super) fn end(&self) {
        let mut running = self.running();
        running.ended = true;
        running.held = false;
        let mut children = mem::take(&mut running.children);
        let asked = running.beat.is_some();
        if asked {
            for child in children.values() {
                send(child, libc::SIGTERM);
                send(child, libc::SIGCONT);
            }
        } else {
            children.values_mut().map(Child::kill).for_each(drop);
        }
        drop(running);
        if asked {
            let by = Instant::now() + END_WITHIN;
            let running = |child: &mut Child| matches!(child.try_wait(), Ok(None));
            while children.values_mut().any(running) && Instant::now() < by {
                thread::sleep(LOOKS_EVERY);
            }
            children.values_mut().map(Child::kill).for_each(drop);
        }
        children.values_mut().map(Child::wait).for_each(drop);
    }

    /// Wait, `within` at most, until the beat has sent on everything the
    /// followers said, which it has once every one has ended, as after
    /// `end`: whether there was a beat to wait for.
    pub(super) fn heard_out(&self, within: Duration) -> bool {
        let by = Instant::now() + within;
        loop {
            let sent = self.running().beat.as_ref().map(JoinHandle::is_finished);
            match sent {
                None => return false,
                Some(false) if Instant::now() < by => thread::sleep(LOOKS_EVERY),
                Some(_) => return true,
            }
        }
    }
}

/// Send `signal` to `child`, which is still this process's to wait on, so
/// its id names no other process. A signal that can't be sent is left:
/// the child has ended, and its thread or health's end waits on it.
fn send(child: &Child, signal: c_int) {
    if let Ok(id) = libc::pid_t::try_from(child.id()) {
        // SAFETY: kill only sends a signal, to a process this one holds
        // unwaited, whose id is therefore its own.
        unsafe { libc::kill(id, signal) };
    }
}
