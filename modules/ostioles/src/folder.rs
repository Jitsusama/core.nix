//! The folder the windows' sockets are in, heard as one is made or goes.
//!
//! Each ostiole that runs serves its own record at a socket named for its
//! process, in one folder of the login's runtime folder, `portal/windows`.
//! The kernel says when a name is made there
//! or goes (inotify), so a window that opens is followed as its socket
//! appears and no clock looks for one. The watch is set before the folder
//! is listed, so a socket made between the two is said twice rather than
//! missed, and its second saying finds it followed.
//!
//! The folder is made where it isn't there yet, the account's alone as a
//! window would make it, since a folder that isn't there can't be
//! watched and the first window may open long after the daemon starts.
//! One found there is held to the same: a link, or a folder of another
//! account's, is a place somebody else chose, and isn't watched; one of
//! this account's open to others is closed to them, as a window's own
//! door does with its folder. It is opened once, as a folder and no
//! link, and both are done to what was opened, so a link laid in its
//! place between the two closes nothing it points at.
//! Where it can't be made or watched, or the kernel says the folder went
//! or that it dropped what it had to say, the daemon's loop is told why
//! and it is set up again two seconds on: the one clock kept here, and
//! only while the folder isn't watched.

use std::fs::{DirBuilder, OpenOptions, Permissions};
use std::io;
use std::mem::MaybeUninit;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::mpsc::SyncSender;
use std::thread;
use std::time::Duration;

use rustix::fs::inotify::{self, CreateFlags, ReadFlags, WatchFlags};
use rustix::process::getuid;

use crate::Heard;

/// How long to wait before watching the folder again once it couldn't be.
const AGAIN: Duration = Duration::from_secs(2);

/// Watches `folder` on a thread of its own, telling `to` every window's
/// socket in it and then each made or gone, until the loop it tells has
/// ended.
pub fn watch(folder: PathBuf, to: SyncSender<Heard>) {
    thread::spawn(move || {
        loop {
            let Err(why) = watched(&folder, &to) else {
                return;
            };
            let unwatched = format!("{} can't be watched: {why}", folder.display());
            if to.send(Heard::Unwatched(unwatched)).is_err() {
                return;
            }
            thread::sleep(AGAIN);
        }
    });
}

/// Watches `folder` and tells `to` of it for as long as it can be:
/// done once `to` has gone, and an error once the folder can't be
/// watched on.
fn watched(folder: &Path, to: &SyncSender<Heard>) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    own(folder)?;
    let notify = inotify::init(CreateFlags::CLOEXEC)?;
    let made = WatchFlags::CREATE | WatchFlags::MOVED_TO;
    let went = WatchFlags::DELETE | WatchFlags::MOVED_FROM;
    // A link laid there since it was looked at is refused by the kernel.
    let itself = WatchFlags::DELETE_SELF
        | WatchFlags::MOVE_SELF
        | WatchFlags::ONLYDIR
        | WatchFlags::DONT_FOLLOW;
    inotify::add_watch(&notify, folder, made | went | itself)?;
    if to.send(Heard::Open(listed(folder)?)).is_err() {
        return Ok(());
    }
    let mut room = [MaybeUninit::uninit(); 4096];
    let mut said = inotify::Reader::new(&notify, &mut room);
    loop {
        let event = said.next()?;
        let what = event.events();
        if what.intersects(
            ReadFlags::DELETE_SELF
                | ReadFlags::MOVE_SELF
                | ReadFlags::IGNORED
                | ReadFlags::UNMOUNT
                | ReadFlags::QUEUE_OVERFLOW,
        ) {
            return Err(io::Error::other(
                "the folder went, or the kernel dropped what it had to say of it",
            ));
        }
        let name = event.file_name().and_then(|name| name.to_str().ok());
        let Some(process) = name.and_then(process_of) else {
            continue;
        };
        let came = what.intersects(ReadFlags::CREATE | ReadFlags::MOVED_TO);
        let heard = if came {
            Heard::Came(process)
        } else {
            Heard::Went(process)
        };
        if to.send(heard).is_err() {
            return Ok(());
        }
    }
}

/// Holds `folder` to a folder of this account's own, closed to every
/// other: an error where it is a link, no folder or another account's.
fn own(folder: &Path) -> io::Result<()> {
    let not_its_own = || {
        io::Error::other("it is a link or another account's, and no folder of this account's own")
    };
    let opened = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(folder)
        .map_err(|why| match why.raw_os_error() {
            // What the kernel says of a link, and of what is no folder.
            Some(libc::ELOOP | libc::ENOTDIR) => not_its_own(),
            _ => why,
        })?;
    if opened.metadata()?.uid() != getuid().as_raw() {
        return Err(not_its_own());
    }
    opened.set_permissions(Permissions::from_mode(0o700))
}

/// The process of each window's socket in `folder`.
fn listed(folder: &Path) -> io::Result<Vec<u32>> {
    let mut processes = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let name = entry?.file_name();
        if let Some(process) = name.to_str().and_then(process_of) {
            processes.push(process);
        }
    }
    processes.sort_unstable();
    Ok(processes)
}

/// The process a socket's `name` says, where it is a process's number as
/// the kernel writes one: digits alone, no sign and no leading zero, so
/// each window has one name and anything else left there is passed over.
#[must_use]
pub fn process_of(name: &str) -> Option<u32> {
    let plain = !name.starts_with('0') && name.bytes().all(|byte| byte.is_ascii_digit());
    name.parse().ok().filter(|process| plain && *process > 0)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::sync::mpsc::{self, Receiver};

    use super::*;
    use crate::UNTAKEN;

    /// How long a case waits on the folder's watch, which says what is
    /// in a folder as soon as it has listed it, however busy the host
    /// is; only a case that fails waits it out.
    const WAITS: Duration = Duration::from_secs(10);

    /// A place of a case's own, with nothing in it.
    fn place(case: &str) -> PathBuf {
        let place = std::env::temp_dir().join(format!("ostioles-w-{case}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&place);
        std::fs::create_dir_all(&place).expect("the case's place is made");
        place
    }

    /// The watch of `folder`, by what it tells the loop.
    fn watching(folder: &Path) -> Receiver<Heard> {
        let (to, heard) = mpsc::sync_channel(UNTAKEN);
        watch(folder.to_owned(), to);
        heard
    }

    #[test]
    fn a_folder_that_isnt_there_is_made_the_accounts_alone() {
        let folder = place("made").join("portal/windows");

        let heard = watching(&folder);

        let first = heard
            .recv_timeout(WAITS)
            .expect("the watch says how it stands");
        assert!(
            matches!(&first, Heard::Open(open) if open.is_empty()),
            "{first:?}"
        );
        let mode = std::fs::metadata(&folder)
            .expect("it was made")
            .permissions()
            .mode();
        assert_eq!(
            mode & 0o777,
            0o700,
            "its mode, in octal: {:o}",
            mode & 0o777
        );
    }

    #[test]
    fn a_folder_found_open_to_others_is_made_the_accounts_alone() {
        let folder = place("looser").join("windows");
        std::fs::create_dir(&folder).expect("the folder is made");
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755))
            .expect("it is opened to others");

        let heard = watching(&folder);

        heard
            .recv_timeout(WAITS)
            .expect("the watch says how it stands");
        let mode = std::fs::metadata(&folder)
            .expect("it is there")
            .permissions()
            .mode();
        assert_eq!(
            mode & 0o777,
            0o700,
            "its mode, in octal: {:o}",
            mode & 0o777
        );
    }

    #[test]
    fn a_link_where_the_folder_would_be_is_not_watched() {
        let place = place("link");
        let elsewhere = place.join("elsewhere");
        std::fs::create_dir(&elsewhere).expect("another folder is made");
        std::fs::set_permissions(&elsewhere, std::fs::Permissions::from_mode(0o755))
            .expect("it is opened to others");
        std::fs::write(elsewhere.join("4312"), "").expect("a name is left there");
        let folder = place.join("windows");
        std::os::unix::fs::symlink(&elsewhere, &folder).expect("a link is laid");

        let heard = watching(&folder);

        let first = heard
            .recv_timeout(WAITS)
            .expect("the watch says how it stands");
        assert!(
            matches!(&first, Heard::Unwatched(why) if why.contains("it is a link")),
            "a folder somebody else chose the place of was watched: {first:?}"
        );
        let mode = std::fs::metadata(&elsewhere)
            .expect("what it points at is there")
            .permissions()
            .mode();
        assert_eq!(
            mode & 0o777,
            0o755,
            "what the link points at was closed to others"
        );
    }

    #[test]
    fn a_folder_that_went_is_said_so_and_then_made_and_watched_anew() {
        let folder = place("went").join("windows");
        let heard = watching(&folder);
        heard
            .recv_timeout(WAITS)
            .expect("the watch says how it stands");

        std::fs::remove_dir(&folder).expect("the folder is taken away");

        let went = heard.recv_timeout(WAITS).expect("the watch says it went");
        assert!(matches!(went, Heard::Unwatched(_)), "{went:?}");
        let anew = heard
            .recv_timeout(WAITS)
            .expect("the watch is set up again");
        assert!(
            matches!(&anew, Heard::Open(open) if open.is_empty()),
            "{anew:?}"
        );
        assert!(folder.is_dir(), "the folder wasn't made again");
    }

    #[test]
    fn a_socket_is_named_for_its_process() {
        assert_eq!(process_of("4312"), Some(4312));
    }

    #[test]
    fn a_name_that_is_no_processs_number_is_passed_over() {
        for name in [
            "",
            "0",
            "042",
            "+42",
            "-42",
            "42.sock",
            "4 2",
            "window",
            "99999999999",
        ] {
            assert_eq!(process_of(name), None, "{name:?} was taken for a process");
        }
    }
}
