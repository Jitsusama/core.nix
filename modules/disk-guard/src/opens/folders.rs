//! Which folder stands at a path, as a mark knows it: its filesystem's
//! id and file handle, the way fanotify names it, and the mount it was
//! reached through. A filesystem unmounted loses every mark under it,
//! and mounted again its folders keep their ids and handles, so only
//! the mount tells one whose mark is gone from one still heard. On 10
//! December, on Linux 6.18, a folder in an ext4 image unmounted and
//! mounted again kept its filesystem's id, its handle and the mount id
//! a kernel gives again (26 both times), took a new unique mount id,
//! and a mark on it that heard an open before heard none after.

use std::ffi::CString;
use std::io;
use std::mem::size_of;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Once;

/// The longest file handle the kernel gives (`MAX_HANDLE_SZ`).
const MAX_HANDLE: usize = 128;

/// A watched folder: where it is, and the mount it was marked through.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Watched {
    pub dir: PathBuf,
    pub mount: u64,
}

/// Whether the folder `watched` as `key` has gone: another folder stands
/// at its path, or none does, or it is reached through another mount
/// than it was marked through, its filesystem unmounted and mounted
/// again since, which dropped its mark. Any other failure to read it, as
/// a guard short of descriptors or a parent closed for a moment, keeps
/// it. A folder forgotten while its mark lives has its opens dropped
/// unheard, while the guard, reading its handle again once the failure
/// passes, would believe it had heard them.
pub(super) fn gone(watched: &Watched, key: &[u8]) -> bool {
    match folder(&watched.dir).and_then(|folder| Ok((self::key(&folder)?, mount(&folder)?))) {
        Ok((now, through)) => now != key || through != watched.mount,
        Err(error) => matches!(error.raw_os_error(), Some(libc::ENOENT | libc::ENOTDIR)),
    }
}

/// Which folder `dir` is now, as [`named`] names one: by its filesystem's
/// id and file handle, the way a mark names it, and the mount it is
/// reached through. The handle carries the inode's generation, so a
/// folder made anew where one was removed differs even when its inode
/// number is reused, and the mount differs once its filesystem was
/// unmounted and mounted again, which leaves the rest as it was.
pub fn handle(dir: &Path) -> io::Result<Vec<u8>> {
    let folder = folder(dir)?;
    Ok(named(&key(&folder)?, mount(&folder)?))
}

/// A folder as a caller of the watch holds it: its `key`, then the
/// `mount` it was marked through.
pub(super) fn named(key: &[u8], mount: u64) -> Vec<u8> {
    let mut named = key.to_vec();
    named.extend_from_slice(&mount.to_ne_bytes());
    named
}

/// The key and the mount of a folder [`named`], or nothing of bytes too
/// few to hold both.
pub(super) fn parts(named: &[u8]) -> Option<(&[u8], u64)> {
    let (key, mount) = named.split_last_chunk::<8>()?;
    Some((key, u64::from_ne_bytes(*mount)))
}

/// Whether `now` names the folder `before` named, reached through
/// another mount: its filesystem was unmounted and mounted again
/// between the two, so a mark placed on it before is gone.
#[must_use]
pub fn mounted_again(before: &[u8], now: &[u8]) -> bool {
    match (parts(before), parts(now)) {
        (Some((was, through)), Some((is, reached))) => was == is && through != reached,
        _ => false,
    }
}

/// The directory at `dir` itself, never through a symlink, held by a
/// descriptor that reads nothing, so everything asked of it is asked of
/// that one folder.
pub(super) fn folder(dir: &Path) -> io::Result<OwnedFd> {
    let path = CString::new(dir.as_os_str().as_bytes())?;
    let flags = libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    // SAFETY: path is a NUL-ended string, and open returns a new fd.
    let fd = unsafe { libc::open(path.as_ptr(), flags) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: fd is a new descriptor nothing else owns.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// The mount `folder` was reached through, by the id the kernel gives
/// no mount twice (`STATX_MNT_ID_UNIQUE`, from Linux 6.8). A kernel
/// before it answers with the id it gives again once a mount has gone,
/// which a filesystem unmounted and mounted again at once is given
/// back, or with none: there such a folder still passes as the one
/// marked, which is said once.
pub(super) fn mount(folder: &OwnedFd) -> io::Result<u64> {
    static SAID: Once = Once::new();
    let read = read(folder)?;
    if !unique(read.stx_mask) {
        SAID.call_once(|| {
            say!(
                "disk-guard: this kernel gives a mount no id of its own, as Linux 6.8 does, so \
                 a build folder whose filesystem is unmounted and mounted again passes as heard \
                 throughout"
            );
        });
    }
    Ok(read.stx_mnt_id)
}

/// Whether a kernel answering with `mask` gave the mount's id as the
/// one it gives no mount twice.
fn unique(mask: u32) -> bool {
    mask & libc::STATX_MNT_ID_UNIQUE != 0
}

/// What the kernel says of `folder`, asked for its mount's id.
fn read(folder: &OwnedFd) -> io::Result<libc::statx> {
    // SAFETY: statx is plain data, and all zeroes is a value of it.
    let mut stat: libc::statx = unsafe { std::mem::zeroed() };
    let asked = libc::STATX_MNT_ID | libc::STATX_MNT_ID_UNIQUE;
    // SAFETY: an empty path with AT_EMPTY_PATH names the descriptor's own
    // folder, and statx fills the struct it's given.
    let read = unsafe {
        libc::statx(
            folder.as_raw_fd(),
            c"".as_ptr(),
            libc::AT_EMPTY_PATH,
            asked,
            &raw mut stat,
        )
    };
    if read != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(stat)
}

/// A directory as fanotify names it: its filesystem's id, then its file
/// handle's type and bytes.
pub(super) fn key(folder: &OwnedFd) -> io::Result<Vec<u8>> {
    // SAFETY: fstatfs fills the struct it's given.
    let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstatfs(folder.as_raw_fd(), &raw mut stat) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // A file_handle followed by room for the longest handle, kept aligned.
    let mut room = vec![0u32; (size_of::<libc::file_handle>() + MAX_HANDLE).div_ceil(4)];
    let handle = room.as_mut_ptr().cast::<libc::file_handle>();
    let mut mount = 0;
    let longest = u32::try_from(MAX_HANDLE).map_err(io::Error::other)?;
    // SAFETY: handle points at a file_handle with MAX_HANDLE bytes after it.
    unsafe { (*handle).handle_bytes = longest };
    // SAFETY: an empty path with AT_EMPTY_PATH names the descriptor's own
    // folder.
    let named = unsafe {
        libc::name_to_handle_at(
            folder.as_raw_fd(),
            c"".as_ptr(),
            handle,
            &raw mut mount,
            libc::AT_EMPTY_PATH,
        )
    };
    if named != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: fsid_t is two ints, read as their bytes.
    let fsid: [u8; 8] = unsafe { std::mem::transmute(stat.f_fsid) };
    let mut key = fsid.to_vec();
    // SAFETY: the kernel filled in the handle's length and type.
    let (bytes, kind) = unsafe { ((*handle).handle_bytes as usize, (*handle).handle_type) };
    key.extend_from_slice(&kind.to_ne_bytes());
    let handle_bytes: Vec<u8> = room.iter().flat_map(|word| word.to_ne_bytes()).collect();
    let header = size_of::<libc::file_handle>();
    key.extend_from_slice(&handle_bytes[header..header + bytes]);
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{read_bytes, record, through, watch};
    use super::super::{Seen, Watch};
    use super::{Watched, folder, gone, handle, mount, mounted_again, named, parts, unique};
    use std::path::{Path, PathBuf};

    /// `dir` as watched through the mount it is reached through now.
    fn watched(dir: &Path) -> Watched {
        Watched {
            dir: dir.to_owned(),
            mount: mount(&folder(dir).unwrap()).unwrap(),
        }
    }

    #[test]
    fn a_folder_is_gone_only_when_another_or_none_stands_at_its_path() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("target");
        let deps = parent.join("deps");
        std::fs::create_dir_all(&deps).unwrap();
        let named = handle(&deps).unwrap();
        let (key, _) = parts(&named).unwrap();
        let marked = watched(&deps);
        assert!(!gone(&marked, key), "the folder marked counted as gone");
        // Root reads past a closed parent, so only another account can
        // see a handle that can't be read for it.
        // SAFETY: geteuid only reads the caller's id.
        if unsafe { libc::geteuid() } != 0 {
            let mode = |bits| std::fs::Permissions::from_mode(bits);
            std::fs::set_permissions(&parent, mode(0o000)).unwrap();
            let closed = gone(&marked, key);
            std::fs::set_permissions(&parent, mode(0o755)).unwrap();
            assert!(
                !closed,
                "a folder whose handle couldn't be read past a closed parent counted as gone"
            );
        }
        std::fs::remove_dir(&deps).unwrap();
        assert!(gone(&marked, key), "a removed folder wasn't gone");
        std::fs::create_dir(&deps).unwrap();
        assert!(
            gone(&marked, key),
            "a folder made anew at its path passed as the one marked"
        );
    }

    #[test]
    fn a_folder_is_named_by_its_key_and_then_its_mount() {
        let root = tempfile::tempdir().unwrap();
        let held = folder(root.path()).unwrap();
        let (key, mount) = (super::key(&held).unwrap(), mount(&held).unwrap());
        let named = handle(root.path()).unwrap();
        assert_eq!(parts(&named), Some((&key[..], mount)));
        assert_eq!(parts(&[1, 2, 3]), None, "seven bytes held a mount");
        let elsewhere = super::named(&key, mount + 1);
        assert!(
            mounted_again(&named, &elsewhere),
            "a folder reached through another mount passed as never unmounted"
        );
        assert!(
            !mounted_again(&named, &named),
            "a folder reached as it was counted as mounted again"
        );
        let other = super::named(&[key.as_slice(), &[7]].concat(), mount + 1);
        assert!(
            !mounted_again(&named, &other),
            "another folder counted as the one marked, mounted again"
        );
        assert!(
            !mounted_again(&named, &[1, 2, 3]) && !mounted_again(&[1, 2, 3], &named),
            "bytes that name no folder counted as one mounted again"
        );
    }

    #[test]
    fn a_kernel_that_gives_no_unique_mount_id_is_told_by_its_answer() {
        let asked = libc::STATX_MNT_ID | libc::STATX_MNT_ID_UNIQUE;
        assert!(
            unique(asked),
            "an answer with the unique id read as without"
        );
        assert!(unique(libc::STATX_MNT_ID_UNIQUE), "the unique id alone");
        assert!(
            !unique(libc::STATX_MNT_ID) && !unique(0),
            "an answer without the unique id passed as holding it"
        );
    }

    #[test]
    fn a_folder_marked_again_through_another_mount_is_said_as_forgotten_once() {
        // An unmount drops every mark under it and says nothing, and the
        // folder mounted again has the key it had: only its mount differs.
        let watch = watch();
        let key = watch.dirs.lock().unwrap().keys().next().unwrap().clone();
        watch.keep(&key, Path::new("/w"), 3);
        assert!(
            watch.tidy_said().is_empty(),
            "a folder marked again through the mount it had was forgotten"
        );
        watch.keep(&key, Path::new("/w"), 4);
        assert_eq!(
            watch.tidy_said(),
            [PathBuf::from("/w")],
            "a folder marked again through another mount passed as heard throughout"
        );
        assert!(
            watch.holds(&named(&key, 4)) && !watch.holds(&named(&key, 3)),
            "the folder marked again wasn't held by its new mount alone"
        );
        watch.keep(&key, Path::new("/w"), 4);
        assert!(watch.tidy_said().is_empty(), "a remount was said twice");
        watch.keep(&key, Path::new("/bound/w"), 5);
        assert!(
            watch.tidy_said().is_empty(),
            "another path to a watched folder forgot the folder"
        );
    }

    #[test]
    fn a_folder_marked_by_two_paths_has_its_remount_noticed_at_each() {
        // Each walk marks both, one after the other: the path marked
        // before is the other one's every time.
        let watch = watch();
        let key = watch.dirs.lock().unwrap().keys().next().unwrap().clone();
        watch.keep(&key, Path::new("/bound/w"), 5);
        assert!(
            watch.holds(&named(&key, 3)) && watch.holds(&named(&key, 5)),
            "a second path to a folder took the first one's mark"
        );
        watch.keep(&key, Path::new("/w"), 4);
        watch.keep(&key, Path::new("/bound/w"), 6);
        assert_eq!(
            watch.tidy_said(),
            [PathBuf::from("/w"), PathBuf::from("/bound/w")],
            "a folder marked by two paths passed as heard throughout a remount"
        );
        let mut seen = Vec::new();
        watch.parse(&read_bytes(3, &record(|_| {})), &mut seen);
        assert_eq!(
            seen,
            [Seen::Opened(PathBuf::from("/bound/w/lib.rlib"))],
            "an open wasn't named by the path marked last"
        );
        // One of the two gone from its path leaves the other watched.
        let mut groups = watch.groups.lock().unwrap().clone();
        watch.give_back(&mut groups, &[(key.clone(), through("/bound/w", 6))]);
        assert_eq!(watch.tidy_said(), [PathBuf::from("/bound/w")]);
        assert!(
            watch.holds(&named(&key, 4)) && !watch.holds(&named(&key, 6)),
            "a path gone took the other path's mark, or kept its own"
        );
    }

    #[test]
    fn a_folder_marked_again_since_it_was_read_as_gone_stays() {
        let watch = watch();
        let key = watch.dirs.lock().unwrap().keys().next().unwrap().clone();
        let read = [(key.clone(), through("/w", 3))];
        watch.keep(&key, Path::new("/w"), 4);
        let mut groups = watch.groups.lock().unwrap().clone();
        watch.give_back(&mut groups, &read);
        assert!(
            watch.holds(&named(&key, 4)),
            "a folder marked again through its new mount was forgotten as the one it was"
        );
    }

    impl Watch {
        /// What the watch has to say as forgotten, which saying takes.
        fn tidy_said(&self) -> Vec<PathBuf> {
            std::mem::take(&mut *self.forgot.lock().unwrap())
        }
    }
}
