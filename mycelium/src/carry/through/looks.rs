//! How long a carry's hands sleep between two looks at what a wait
//! is for, and what ends a look's sleep sooner.
//!
//! A carry waits by looking: for its sessions' done files, for the
//! other machine to say it holds them, for the sessions here to end
//! and for each start to run there. Most of these are so within
//! moments, so a wait's first look comes soon and each after it twice
//! as late, until they come [`super::LOOK_EVERY`] apart. A wait that
//! is over soon is found over within tens of milliseconds, and one
//! that runs long looks as often as it did at that steady pace, but
//! for the few looks it begins with.
//!
//! A session takes seconds to carry, so its done file lands once the
//! looks stand at that pace, and waits a second at the middle to be
//! found by one. So the hands keep a watch on their handover where
//! the kernel gives one, as Linux does, and a look's sleep ends the
//! moment a done file or a refusal lands there. The looks go on
//! beside it: they alone find what lands where no watch could be
//! laid, and what a wait is for that lands in no handover.

use std::io;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

/// How long a wait sleeps before its first look.
const FIRST: Duration = Duration::from_millis(50);

/// What ended a look's sleep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Woke {
    /// A done file or a refusal landed in the handover.
    Landed,
    /// Its own time came.
    Slept,
    /// The watch on the handover was laid only now.
    Laid,
}

#[cfg(test)]
thread_local! {
    /// What ended each look's sleep on this thread, in order.
    static WOKE: std::cell::RefCell<Vec<Woke>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What ended each look's sleep on this thread since this was last
/// asked, in order.
#[cfg(test)]
pub(super) fn woke() -> Vec<Woke> {
    WOKE.take()
}

#[cfg(test)]
thread_local! {
    /// What a test has land on this thread as its next look's wait
    /// begins.
    static LANDS: std::cell::Cell<Option<Box<dyn FnOnce()>>> = const { std::cell::Cell::new(None) };
}

/// Has `lands` run on this thread as its next look's wait begins,
/// once that look has laid what watch it could: so what it lands,
/// lands between two looks, and no thread's turn decides which.
#[cfg(test)]
pub(super) fn as_the_next_look_waits(lands: impl FnOnce() + 'static) {
    LANDS.set(Some(Box::new(lands)));
}

/// Runs what a test has land as this look's wait begins, once.
#[cfg(test)]
fn wait_begins() {
    if let Some(lands) = LANDS.take() {
        lands();
    }
}

/// How long the next look of the wait in hand is slept for, and the
/// watch that ends its sleep sooner.
#[derive(Debug)]
pub(super) struct Looks {
    /// How long the next look is slept for, where nothing lands.
    next: Duration,
    /// The handover a landing in ends a look's sleep.
    handover: PathBuf,
    /// The kernel's watch on that handover, where one is laid.
    watch: Option<OwnedFd>,
    /// Whether these looks said that no watch could be laid.
    said: bool,
}

impl Looks {
    /// The looks of hands whose sessions carry into `handover`, with
    /// a watch laid on it where it is made already.
    pub(super) fn over(handover: &Path) -> Self {
        let mut looks = Self {
            next: FIRST,
            handover: handover.to_owned(),
            watch: None,
            said: false,
        };
        looks.lay();
        looks
    }

    /// Sleeps until the wait's next look and says for how long: the
    /// look after it comes twice as late, and none later than
    /// [`super::LOOK_EVERY`]. A done file or a refusal that lands
    /// ends the sleep there. A watch laid only now tells nothing of
    /// what landed before it, so that look is slept for no time and
    /// puts off none after it.
    pub(super) fn sleep(&mut self) -> Duration {
        if self.watch.is_none() && self.lay() {
            return ended(Woke::Laid, Duration::ZERO);
        }
        #[cfg(test)]
        wait_begins();
        let most = self.next;
        self.next = (most * 2).min(super::LOOK_EVERY);
        let began = Instant::now();
        let Some(watch) = &self.watch else {
            thread::sleep(most);
            return ended(Woke::Slept, most);
        };
        match heard(watch, most) {
            Some(true) => ended(Woke::Landed, began.elapsed().min(most)),
            Some(false) => ended(Woke::Slept, most),
            // A watch that ended, as its folder went, is laid again
            // at the next look, and this one is slept out.
            None => {
                self.watch = None;
                thread::sleep(most.saturating_sub(began.elapsed()));
                ended(Woke::Slept, most)
            }
        }
    }

    /// Begins close again, as the carry goes on to wait for something
    /// else.
    pub(super) fn anew(&mut self) {
        self.next = FIRST;
    }

    /// Lays the watch and says whether it did. A handover not yet
    /// made, and a kernel that gives no watch, are tried again at
    /// the next look unsaid; any other refusal is said once, since a
    /// carry that only looks moves at the looks' own pace, and
    /// nothing else would say why.
    fn lay(&mut self) -> bool {
        let refused = match laid(&self.handover) {
            Ok(watch) => {
                self.watch = Some(watch);
                return true;
            }
            Err(refused) => refused,
        };
        let waits = [io::ErrorKind::NotFound, io::ErrorKind::Unsupported];
        if !waits.contains(&refused.kind()) && !self.said {
            self.said = true;
            said!(
                "mycelium: a watch couldn't be laid on {}, so this carry finds what lands \
                 there by its looks alone, up to {} s late: {refused}; said once a carry",
                self.handover.display(),
                super::LOOK_EVERY.as_secs()
            );
        }
        false
    }
}

/// `slept`, the look's sleep having ended by `woke`, which a test
/// reads back on its thread ([`woke`]).
#[cfg(test)]
fn ended(woke: Woke, slept: Duration) -> Duration {
    WOKE.with_borrow_mut(|all| all.push(woke));
    slept
}

/// `slept`, the look's sleep having ended: what ended it is kept
/// for a test alone to read back.
#[cfg(not(test))]
fn ended(_: Woke, slept: Duration) -> Duration {
    slept
}

/// A watch on `folder` itself, never on what a link there names:
/// each file renamed into it or closed there after a write, and its
/// own going.
#[cfg(target_os = "linux")]
fn laid(folder: &Path) -> io::Result<OwnedFd> {
    use rustix::fs::inotify::{CreateFlags, WatchFlags, add_watch, init};
    let watch = init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK)?;
    let asked = WatchFlags::MOVED_TO
        | WatchFlags::CLOSE_WRITE
        | WatchFlags::DELETE_SELF
        | WatchFlags::MOVE_SELF
        | WatchFlags::ONLYDIR
        | WatchFlags::DONT_FOLLOW;
    add_watch(&watch, folder, asked)?;
    Ok(watch)
}

/// No watch, where the kernel gives none this crate asks for.
#[cfg(not(target_os = "linux"))]
fn laid(_: &Path) -> io::Result<OwnedFd> {
    Err(io::ErrorKind::Unsupported.into())
}

/// Waits `within` at the longest for `watch` to tell of a done file
/// or a refusal, passing over whatever else it tells of, and says
/// whether one landed, or more than the kernel kept to tell of:
/// nothing where the watch ended, as it does once its folder is gone.
#[cfg(target_os = "linux")]
fn heard(watch: &OwnedFd, within: Duration) -> Option<bool> {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    let until = Instant::now() + within;
    loop {
        let left = until.saturating_duration_since(Instant::now());
        let left = Timespec::try_from(left).ok()?;
        match poll(&mut [PollFd::new(watch, PollFlags::IN)], Some(&left)) {
            Ok(0) => return Some(false),
            Ok(_) => match told(watch) {
                Some(false) => {}
                landed_or_ended => return landed_or_ended,
            },
            Err(rustix::io::Errno::INTR) => {}
            Err(_) => return None,
        }
    }
}

/// Sleeps `within`, where no watch is ever laid to wait on.
#[cfg(not(target_os = "linux"))]
fn heard(_: &OwnedFd, within: Duration) -> Option<bool> {
    thread::sleep(within);
    Some(false)
}

/// Reads all `watch` has to tell and says whether a done file or a
/// refusal landed, by a name that ends as one's does, or nothing
/// where the watch ended.
#[cfg(target_os = "linux")]
fn told(watch: &OwnedFd) -> Option<bool> {
    use rustix::fs::inotify::{ReadFlags, Reader};
    let gone = ReadFlags::IGNORED | ReadFlags::DELETE_SELF | ReadFlags::MOVE_SELF;
    let waited_for = |name: &std::ffi::CStr| {
        let name = name.to_bytes();
        name.ends_with(super::DONE.as_bytes()) || name.ends_with(super::REFUSED.as_bytes())
    };
    let mut kept = [std::mem::MaybeUninit::<u8>::uninit(); 4096];
    let mut events = Reader::new(watch, &mut kept);
    let mut landed = false;
    loop {
        let event = match events.next() {
            Ok(event) => event,
            Err(rustix::io::Errno::AGAIN) => return Some(landed),
            Err(_) => return None,
        };
        if event.events().intersects(gone | ReadFlags::UNMOUNT) {
            return None;
        }
        let lost = event.events().contains(ReadFlags::QUEUE_OVERFLOW);
        landed |= lost || event.file_name().is_some_and(waited_for);
    }
}
