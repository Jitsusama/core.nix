//! Says which directories had a directory made or removed in them since
//! they were last asked, so the census lists the cgroups under a cgroup
//! only when the kernel says one came or went.
//!
//! The census told a new cgroup by its directory's link count, asked of
//! every cgroup at every walk: on 18 December that was 172 asks a second
//! on the laptop, a sixth of what the sorter asked the kernel, each to be
//! told that nothing had moved. The kernel says a directory made or
//! removed to whoever watches the one it's in (inotify), a cgroup's
//! included, since each is made and removed by a call through the
//! filesystem: on Linux 7.3 on 18 December a scope made by hand under
//! app.slice, and a cgroup under it, were each said as they came and as
//! they went.
//!
//! What the kernel said is kept by the count of the [`Stirs::drain`] that
//! read it, and a directory is asked whether it stirred since the drain it
//! was last listed at. So two who watch one directory are each told, and
//! one listed as a cgroup is made under it is told at the next drain. When
//! the kernel drops what it had to say for want of room, every directory
//! reads as stirred once.
//!
//! A directory removed is no longer watched, and what was said of it is
//! forgotten [`FORGET`] drains later, long after the walk that finds it
//! gone.

use std::collections::HashMap;
use std::ffi::{CString, c_char, c_int};
use std::fs::File;
use std::io::Read;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

unsafe extern "C" {
    fn inotify_init1(flags: c_int) -> c_int;
    fn inotify_add_watch(fd: c_int, path: *const c_char, mask: u32) -> c_int;
}

const NONBLOCK: c_int = 0o4000;
const CLOEXEC: c_int = 0o2_000_000;
const MOVED_FROM: u32 = 0x40;
const MOVED_TO: u32 = 0x80;
const CREATE: u32 = 0x100;
const DELETE: u32 = 0x200;
const DELETE_SELF: u32 = 0x400;
/// The kernel dropped events for want of room.
const OVERFLOW: u32 = 0x4000;
/// The watch has ended, its directory removed.
const IGNORED: u32 = 0x8000;
/// Refuse to watch what is no directory.
const ONLYDIR: u32 = 0x0100_0000;
/// What the event names is a directory.
const ISDIR: u32 = 0x4000_0000;

/// The bytes of an event before its name: what it watches, its mask, a
/// cookie and its name's length.
const HEADER: usize = 16;

/// How many drains after a directory is removed what was said of it is
/// forgotten: ten minutes of a walk a second.
pub const FORGET: u64 = 600;

/// When a watched directory last stirred.
struct Stirred {
    /// The drain that read it.
    at: u64,
    /// Whether it has been removed since.
    gone: bool,
}

/// The directories watched, and what the kernel has said of each.
pub struct Stirs {
    events: File,
    /// How many drains there have been.
    drains: u64,
    stirred: HashMap<c_int, Stirred>,
    /// The last drain at which the kernel had dropped events.
    dropped: u64,
}

impl Stirs {
    /// Stirs watching nothing yet, or none on a kernel that gives no
    /// watch, as with too many open.
    pub fn new() -> Option<Self> {
        // SAFETY: no pointers are passed.
        let fd = unsafe { inotify_init1(NONBLOCK | CLOEXEC) };
        if fd < 0 {
            return None;
        }
        Some(Self {
            // SAFETY: `fd` was just opened and nothing else holds it.
            events: unsafe { File::from_raw_fd(fd) },
            drains: 0,
            stirred: HashMap::new(),
            dropped: 0,
        })
    }

    /// Watches `dir` for a directory made or removed in it, and for its
    /// own removal, and says what to ask of it by, or none when it can't
    /// be watched. One watched already is said by the same.
    pub fn watch(&self, dir: &Path) -> Option<c_int> {
        let path = CString::new(dir.as_os_str().as_bytes()).ok()?;
        let mask = CREATE | DELETE | MOVED_FROM | MOVED_TO | DELETE_SELF | ONLYDIR;
        // SAFETY: `path` is a C string that outlives the call.
        let watched = unsafe { inotify_add_watch(self.events.as_raw_fd(), path.as_ptr(), mask) };
        (watched >= 0).then_some(watched)
    }

    /// Reads what the kernel has said since the last drain, and says this
    /// drain's count, which a directory listed now keeps to ask by.
    pub fn drain(&mut self) -> u64 {
        self.drains += 1;
        let mut buffer = [0u8; 4096];
        // The descriptor doesn't block, so this ends once nothing waits,
        // and whole events alone are handed over.
        while let Ok(read) = (&self.events).read(&mut buffer) {
            if read == 0 {
                break;
            }
            self.note(&buffer[..read]);
        }
        if self.drains.is_multiple_of(FORGET) {
            let now = self.drains;
            self.stirred
                .retain(|_, stirred| !stirred.gone || stirred.at + FORGET > now);
        }
        self.drains
    }

    /// Keeps what `events`, as the kernel wrote them, say stirred at this
    /// drain.
    fn note(&mut self, mut events: &[u8]) {
        let word =
            |event: &[u8], at: usize| -> Option<[u8; 4]> { event.get(at..at + 4)?.try_into().ok() };
        while let (Some(watched), Some(mask), Some(name)) =
            (word(events, 0), word(events, 4), word(events, 12))
        {
            let watched = c_int::from_ne_bytes(watched);
            let mask = u32::from_ne_bytes(mask);
            let name = usize::try_from(u32::from_ne_bytes(name)).unwrap_or(usize::MAX);
            events = events
                .get(HEADER.saturating_add(name)..)
                .unwrap_or_default();
            if mask & OVERFLOW != 0 {
                self.dropped = self.drains;
                continue;
            }
            let gone = mask & IGNORED != 0;
            // A file made or removed in a directory is no cgroup's.
            if !gone && mask & (ISDIR | DELETE_SELF) == 0 {
                continue;
            }
            match self.stirred.get_mut(&watched) {
                // The watch ending says nothing new stirred.
                Some(stirred) if gone => stirred.gone = true,
                Some(stirred) => stirred.at = self.drains,
                None => {
                    let at = self.drains;
                    self.stirred.insert(watched, Stirred { at, gone });
                }
            }
        }
    }

    /// Whether the directory `watched` says had a directory made or
    /// removed in it, or was removed itself, after the drain counted
    /// `drain`.
    pub fn since(&self, watched: c_int, drain: u64) -> bool {
        self.dropped > drain
            || self
                .stirred
                .get(&watched)
                .is_some_and(|stirred| stirred.at > drain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::own_dir;
    use std::fs;

    /// Stirs watching a folder of the case's own: the stirs, the folder
    /// and what to ask of it by.
    fn watching(name: &str) -> (Stirs, crate::tests::OwnDir, c_int) {
        let stirs = Stirs::new().expect("a watch");
        let dir = own_dir(name);
        let watched = stirs.watch(&dir.0).expect("the folder watched");
        (stirs, dir, watched)
    }

    #[test]
    fn a_directory_stirs_when_one_is_made_in_it_and_when_one_is_removed() {
        let (mut stirs, dir, watched) = watching("stirs-made");
        let listed = stirs.drain();
        assert!(!stirs.since(watched, listed), "nothing was made yet");
        fs::create_dir(dir.0.join("work-1.scope")).unwrap();
        assert!(
            !stirs.since(watched, listed),
            "what the kernel said isn't read until the next drain"
        );
        let made = stirs.drain();
        assert!(stirs.since(watched, listed), "one made went unsaid");
        assert!(!stirs.since(watched, made), "it stirred again unasked");
        fs::remove_dir(dir.0.join("work-1.scope")).unwrap();
        stirs.drain();
        assert!(stirs.since(watched, made), "one removed went unsaid");
    }

    #[test]
    fn a_file_made_in_a_directory_does_not_stir_it() {
        let (mut stirs, dir, watched) = watching("stirs-file");
        let listed = stirs.drain();
        fs::write(dir.0.join("cgroup.procs"), "7\n").unwrap();
        stirs.drain();
        assert!(!stirs.since(watched, listed), "a file stirred it");
    }

    #[test]
    fn two_who_list_one_directory_are_each_told() {
        let (mut stirs, dir, watched) = watching("stirs-two");
        assert_eq!(stirs.watch(&dir.0), Some(watched), "watched twice over");
        let both = stirs.drain();
        fs::create_dir(dir.0.join("work-1.scope")).unwrap();
        let one = stirs.drain();
        assert!(stirs.since(watched, both), "the one that asks first");
        stirs.drain();
        assert!(
            stirs.since(watched, both),
            "the other, asking a drain after the first listed again"
        );
        assert!(!stirs.since(watched, one), "the first, listed since");
    }

    #[test]
    fn a_directory_removed_stirs_and_what_it_said_is_forgotten_in_time() {
        let (mut stirs, dir, _) = watching("stirs-gone");
        let scope = dir.0.join("work-1.scope");
        fs::create_dir(&scope).unwrap();
        let watched = stirs.watch(&scope).expect("the scope watched");
        let listed = stirs.drain();
        fs::remove_dir(&scope).unwrap();
        stirs.drain();
        assert!(stirs.since(watched, listed), "its removal went unsaid");
        for _ in 0..2 * FORGET {
            stirs.drain();
        }
        assert!(!stirs.stirred.contains_key(&watched), "it was kept");
    }

    #[test]
    fn what_is_no_directory_is_not_watched() {
        let (stirs, dir, _) = watching("stirs-none");
        fs::write(dir.0.join("file"), "").unwrap();
        assert_eq!(stirs.watch(&dir.0.join("file")), None);
        assert_eq!(stirs.watch(&dir.0.join("gone")), None);
    }

    #[test]
    fn events_the_kernel_dropped_stir_every_directory_once() {
        let (mut stirs, _dir, watched) = watching("stirs-dropped");
        let listed = stirs.drain();
        let mut event = Vec::new();
        event.extend((-1i32).to_ne_bytes());
        event.extend(OVERFLOW.to_ne_bytes());
        event.extend([0u8; 8]);
        stirs.drains += 1;
        stirs.note(&event);
        assert!(stirs.since(watched, listed), "nothing was said to stir");
        assert!(!stirs.since(watched, stirs.drains), "it stirred for good");
    }
}
