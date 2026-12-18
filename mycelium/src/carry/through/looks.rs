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
//! moment a done file or a refusal lands there.
//!
//! A handover is made by the first session that carries into it,
//! moments ahead of that session's done file. So where it isn't made
//! the hands keep their watch on the nearest folder above it that
//! stands, no higher than the scratch, and lay it on the handover
//! the moment that is made. The folders the scratch holds are the
//! sessions' to write, so that watch is laid on a folder opened by
//! its own name in the one above, never on what a link names.
//!
//! The looks go on beside the watch: they alone find what lands
//! where no watch could be laid, and what a wait is for that lands
//! in no handover.

use std::ffi::OsString;
use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt as _;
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
    /// The node said a session started on another machine runs
    /// there ([`super::woken`]).
    Heard,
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

/// The kernel's watch that ends a look's sleep sooner.
#[derive(Debug)]
enum Watch {
    /// On the handover, telling of what lands there.
    Handover(OwnedFd),
    /// On the nearest folder that stands above a handover not yet
    /// made, telling of the folder `awaited` there, the next on the
    /// way down to the handover.
    Above { watch: OwnedFd, awaited: OsString },
}

impl Watch {
    /// Waits `within` at the longest for what this watch is kept
    /// for, a done file or a refusal landing or the awaited folder
    /// being made, and says whether it was told of one ([`heard`]).
    fn hears(&self, within: Duration) -> Option<bool> {
        match self {
            Self::Handover(watch) => heard(watch, within, &|name: &[u8]| {
                name.ends_with(super::DONE.as_bytes()) || name.ends_with(super::REFUSED.as_bytes())
            }),
            Self::Above { watch, awaited } => {
                heard(watch, within, &|name: &[u8]| name == awaited.as_bytes())
            }
        }
    }
}

/// How long the next look of the wait in hand is slept for, and the
/// watch that ends its sleep sooner.
#[derive(Debug)]
pub(super) struct Looks {
    /// How long the next look is slept for, where nothing lands.
    next: Duration,
    /// The folder of every hypha's scratch, above which no watch is
    /// laid.
    scratch: PathBuf,
    /// The handover a landing in ends a look's sleep.
    handover: PathBuf,
    /// The watch on that handover, or above it, where one is laid.
    watch: Option<Watch>,
    /// Whether these looks said that no watch could be laid.
    said: bool,
}

impl Looks {
    /// The looks of hands whose sessions carry into `handover`, in a
    /// hypha's scratch under `scratch`, with a watch laid on it where
    /// it is made, and above it where it isn't.
    pub(super) fn over(scratch: &Path, handover: &Path) -> Self {
        let mut looks = Self {
            next: FIRST,
            scratch: scratch.to_owned(),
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
    /// ends the sleep there. A watch laid on the handover tells
    /// nothing of what landed before it, so the sleep ends as it is
    /// laid: a look that finds the handover made as it begins is
    /// slept for no time and puts off none after it, and one the
    /// handover is made in ends there.
    pub(super) fn sleep(&mut self) -> Duration {
        // A watch above the handover tells only of the one folder
        // it is laid on, so each look asks after the handover
        // itself, as it does where no watch is laid.
        if !matches!(self.watch, Some(Watch::Handover(_))) && self.lay() {
            return ended(Woke::Laid, Duration::ZERO);
        }
        #[cfg(test)]
        wait_begins();
        let most = self.due();
        let began = Instant::now();
        loop {
            let left = most.saturating_sub(began.elapsed());
            if left.is_zero() {
                return ended(Woke::Slept, most);
            }
            let Some(watch) = &self.watch else {
                thread::sleep(left);
                return ended(Woke::Slept, most);
            };
            let on_handover = matches!(watch, Watch::Handover(_));
            match watch.hears(left) {
                Some(true) if on_handover => {
                    return ended(Woke::Landed, began.elapsed().min(most));
                }
                // The folder awaited above the handover was made, so
                // the watch goes down to it, and what is left of the
                // look is slept under the watch laid there.
                Some(true) => {
                    if self.lay() {
                        return ended(Woke::Laid, began.elapsed().min(most));
                    }
                }
                Some(false) => return ended(Woke::Slept, most),
                // A watch that ended, as its folder went, is laid
                // again at the next look, and this one is slept out.
                None => self.watch = None,
            }
        }
    }

    /// How long the wait's next look is slept for at the longest,
    /// which whoever sleeps it in these looks' place asks: the look
    /// after it comes twice as late, and none later than
    /// [`super::LOOK_EVERY`].
    pub(super) fn due(&mut self) -> Duration {
        let most = self.next;
        self.next = (most * 2).min(super::LOOK_EVERY);
        most
    }

    /// Begins close again, as the carry goes on to wait for something
    /// else.
    pub(super) fn anew(&mut self) {
        self.next = FIRST;
    }

    /// Lays the watch on the handover and says whether it did. Where
    /// the handover isn't made, the watch is laid above it in its
    /// place ([`above`]), and where none can be laid there either,
    /// as through a link or with no scratch, none is kept. Each of
    /// these, and a kernel that gives no watch, is tried again at
    /// the next look unsaid; any other refusal of the handover's
    /// watch is said once, since a carry that only looks moves at
    /// the looks' own pace, and nothing else would say why.
    fn lay(&mut self) -> bool {
        self.watch = None;
        // The handover may be made between the two asks: it is asked
        // after once more where every folder down to it has come to
        // stand.
        for _ in 0..2 {
            let refused = match laid(&self.handover) {
                Ok(watch) => {
                    self.watch = Some(Watch::Handover(watch));
                    return true;
                }
                Err(refused) => refused,
            };
            if refused.kind() != io::ErrorKind::NotFound {
                self.say(&refused);
                return false;
            }
            match above(&self.scratch, &self.handover) {
                Ok(Some((watch, awaited))) => {
                    self.watch = Some(Watch::Above { watch, awaited });
                    return false;
                }
                Ok(None) => {}
                Err(_) => return false,
            }
        }
        false
    }

    /// Says, once a carry, that the kernel `refused` the handover
    /// its watch; one that gives no watch at all is not said.
    fn say(&mut self, refused: &io::Error) {
        if refused.kind() == io::ErrorKind::Unsupported || self.said {
            return;
        }
        self.said = true;
        said!(
            "mycelium: a watch couldn't be laid on {}, so this carry finds what lands \
             there by its looks alone, up to {} s late: {refused}; said once a carry",
            self.handover.display(),
            super::LOOK_EVERY.as_secs()
        );
    }
}

/// `slept`, the look's sleep having ended by `woke`, which a test
/// reads back on its thread ([`woke`]).
#[cfg(test)]
pub(super) fn ended(woke: Woke, slept: Duration) -> Duration {
    WOKE.with_borrow_mut(|all| all.push(woke));
    slept
}

/// `slept`, the look's sleep having ended: what ended it is kept
/// for a test alone to read back.
#[cfg(not(test))]
pub(super) fn ended(_: Woke, slept: Duration) -> Duration {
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

/// A watch on the nearest folder that stands above `handover`, no
/// higher than `scratch`, telling of each folder made in it or
/// renamed into it and of its own going, with the name of the one
/// awaited there: nothing where every folder down to the handover
/// stands. Each folder below `scratch` is opened by its own name in
/// the one above and never through a link, and the watch is laid on
/// the folder so opened, so none is laid on what a link a session
/// left there names. The folder awaited is asked after once more
/// with the watch laid, so one made between the two is not missed.
#[cfg(target_os = "linux")]
fn above(scratch: &Path, handover: &Path) -> io::Result<Option<(OwnedFd, OsString)>> {
    use rustix::fs::inotify::{CreateFlags, WatchFlags, add_watch, init};
    use rustix::fs::{Mode, OFlags, open, openat};
    use std::os::fd::AsRawFd as _;
    let elsewhere = || io::Error::from(io::ErrorKind::Unsupported);
    let below = handover.strip_prefix(scratch).map_err(|_| elsewhere())?;
    let folder = OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let made = |stands: &OwnedFd, name: &std::ffi::OsStr| match openat(
        stands,
        name,
        folder | OFlags::NOFOLLOW,
        Mode::empty(),
    ) {
        Ok(folder) => Ok(Some(folder)),
        Err(rustix::io::Errno::NOENT) => Ok(None),
        Err(refused) => Err(io::Error::from(refused)),
    };
    let mut stands = open(scratch, folder, Mode::empty())?;
    for name in below.components() {
        let std::path::Component::Normal(name) = name else {
            return Err(elsewhere());
        };
        if let Some(next) = made(&stands, name)? {
            stands = next;
            continue;
        }
        let watch = init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK)?;
        let asked = WatchFlags::CREATE
            | WatchFlags::MOVED_TO
            | WatchFlags::DELETE_SELF
            | WatchFlags::MOVE_SELF
            | WatchFlags::ONLYDIR;
        // The kernel takes a watch by a path alone, so the folder
        // opened is named by the path the kernel gives its opening.
        let opened = format!("/proc/self/fd/{}", stands.as_raw_fd());
        add_watch(&watch, opened, asked)?;
        let Some(next) = made(&stands, name)? else {
            return Ok(Some((watch, name.to_owned())));
        };
        stands = next;
    }
    Ok(None)
}

/// No watch, where the kernel gives none this crate asks for.
#[cfg(not(target_os = "linux"))]
fn above(_: &Path, _: &Path) -> io::Result<Option<(OwnedFd, OsString)>> {
    Err(io::ErrorKind::Unsupported.into())
}

/// Waits `within` at the longest for `watch` to tell of a name that
/// is `waited_for`, passing over whatever else it tells of, and says
/// whether it told of one, or of more than the kernel kept to tell
/// of: nothing where the watch ended, as it does once its folder is
/// gone.
#[cfg(target_os = "linux")]
fn heard(watch: &OwnedFd, within: Duration, waited_for: &dyn Fn(&[u8]) -> bool) -> Option<bool> {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    let until = Instant::now() + within;
    loop {
        let left = until.saturating_duration_since(Instant::now());
        let left = Timespec::try_from(left).ok()?;
        match poll(&mut [PollFd::new(watch, PollFlags::IN)], Some(&left)) {
            Ok(0) => return Some(false),
            Ok(_) => match told(watch, waited_for) {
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
fn heard(_: &OwnedFd, within: Duration, _: &dyn Fn(&[u8]) -> bool) -> Option<bool> {
    thread::sleep(within);
    Some(false)
}

/// Reads all `watch` has to tell and says whether it told of a name
/// that is `waited_for`, or nothing where the watch ended.
#[cfg(target_os = "linux")]
fn told(watch: &OwnedFd, waited_for: &dyn Fn(&[u8]) -> bool) -> Option<bool> {
    use rustix::fs::inotify::{ReadFlags, Reader};
    let gone = ReadFlags::IGNORED | ReadFlags::DELETE_SELF | ReadFlags::MOVE_SELF;
    let waited_for = |name: &std::ffi::CStr| waited_for(name.to_bytes());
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
