//! Which folder stands at a path, as a mark knows it: its filesystem's
//! id and file handle, the way fanotify names it, and the mount it was
//! reached through. A filesystem unmounted loses every mark under it,
//! and mounted again its folders keep their ids and handles, so only
//! the mount tells one whose mark is gone from one still heard.

use std::ffi::CString;
use std::io;
use std::mem::size_of;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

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

/// Which folder `dir` is now, by its filesystem's id and file handle: the
/// way a mark names it. The handle carries the inode's generation, so a
/// folder made anew where one was removed differs even when its inode
/// number is reused.
pub fn handle(dir: &Path) -> io::Result<Vec<u8>> {
    key(&folder(dir)?)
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
/// which a filesystem unmounted and mounted again at once may be given
/// back: there such a folder still passes as the one marked.
pub(super) fn mount(folder: &OwnedFd) -> io::Result<u64> {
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
    Ok(stat.stx_mnt_id)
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
    use super::{Watched, folder, gone, handle, mount};
    use std::ffi::{CStr, CString};
    use std::io;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::process::CommandExt;
    use std::path::Path;
    use std::process::Command;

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
        let key = handle(&deps).unwrap();
        let marked = watched(&deps);
        assert!(!gone(&marked, &key), "the folder marked counted as gone");
        // Root reads past a closed parent, so only another account can
        // see a handle that can't be read for it.
        // SAFETY: geteuid only reads the caller's id.
        if unsafe { libc::geteuid() } != 0 {
            let mode = |bits| std::fs::Permissions::from_mode(bits);
            std::fs::set_permissions(&parent, mode(0o000)).unwrap();
            let closed = gone(&marked, &key);
            std::fs::set_permissions(&parent, mode(0o755)).unwrap();
            assert!(
                !closed,
                "a folder whose handle couldn't be read past a closed parent counted as gone"
            );
        }
        std::fs::remove_dir(&deps).unwrap();
        assert!(gone(&marked, &key), "a removed folder wasn't gone");
        std::fs::create_dir(&deps).unwrap();
        assert!(
            gone(&marked, &key),
            "a folder made anew at its path passed as the one marked"
        );
    }

    /// The case that mounts, by its name as the test binary knows it.
    const MOUNTED_AGAIN: &str =
        "opens::folders::tests::a_folder_mounted_again_is_gone_though_its_handle_is_as_it_was";

    /// Set where that case runs again in namespaces of its own.
    const WITHIN: &str = "DISK_GUARD_TEST_MOUNTS";

    /// Writes `text` to the file at `path`, by system calls alone, as a
    /// forked child may.
    fn put(path: &CStr, text: &[u8]) -> io::Result<()> {
        // SAFETY: path is a NUL-ended string, and open returns a new fd.
        let fd = unsafe { libc::open(path.as_ptr(), libc::O_WRONLY) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: text is that many bytes, and fd is this call's own.
        let wrote = unsafe { libc::write(fd, text.as_ptr().cast(), text.len()) };
        let failed = (wrote < 0).then(io::Error::last_os_error);
        // SAFETY: fd is this call's own descriptor.
        unsafe { libc::close(fd) };
        failed.map_or(Ok(()), Err)
    }

    /// Mounts the folder `from` at `at` as well, or takes what is
    /// mounted at `at` away where `from` is none.
    fn mounted(from: Option<&Path>, at: &Path) {
        let text = |path: &Path| CString::new(path.as_os_str().as_bytes()).unwrap();
        let at = text(at);
        // SAFETY: each path is a NUL-ended string the call only reads.
        let done = unsafe {
            match from {
                Some(from) => libc::mount(
                    text(from).as_ptr(),
                    at.as_ptr(),
                    std::ptr::null(),
                    libc::MS_BIND,
                    std::ptr::null(),
                ),
                None => libc::umount(at.as_ptr()),
            }
        };
        assert_eq!(done, 0, "{}", io::Error::last_os_error());
    }

    #[test]
    fn a_folder_mounted_again_is_gone_though_its_handle_is_as_it_was() {
        if std::env::var_os(WITHIN).is_none() {
            // An account mounts only in a mount namespace of its own, in a
            // user namespace where it is root, and a process enters those
            // with one thread: this test runs again there, alone.
            // Root there is the account here, and its group the account's.
            let as_root = |id: u32| format!("0 {id} 1");
            // SAFETY: getuid and getgid only read the caller's ids.
            let (account, group) = unsafe { (as_root(libc::getuid()), as_root(libc::getgid())) };
            let mut again = Command::new(std::env::current_exe().unwrap());
            again
                .args(["--exact", "--test-threads=1", MOUNTED_AGAIN])
                .env(WITHIN, "1");
            // SAFETY: between fork and exec, only system calls that are
            // safe in a forked child, touching nothing of the parent's.
            unsafe {
                again.pre_exec(move || {
                    if libc::unshare(libc::CLONE_NEWUSER | libc::CLONE_NEWNS) != 0 {
                        return Err(io::Error::last_os_error());
                    }
                    put(c"/proc/self/setgroups", b"deny")?;
                    put(c"/proc/self/uid_map", account.as_bytes())?;
                    put(c"/proc/self/gid_map", group.as_bytes())
                });
            }
            // Where the kernel refuses an account namespaces of its own this
            // fails, since a case that can't mount proves nothing by passing.
            let ran = again
                .output()
                .unwrap_or_else(|error| panic!("no namespaces to mount in here: {error}"));
            let said = String::from_utf8_lossy(&ran.stdout);
            assert!(ran.status.success(), "{said}");
            assert!(
                said.contains("1 passed"),
                "the test didn't run there: {said}"
            );
            return;
        }
        let root = tempfile::tempdir().unwrap();
        let (image, at) = (root.path().join("image"), root.path().join("at"));
        std::fs::create_dir_all(image.join("deps")).unwrap();
        std::fs::create_dir(&at).unwrap();
        mounted(Some(&image), &at);
        let deps = at.join("deps");
        let key = handle(&deps).unwrap();
        let marked = watched(&deps);
        assert!(!gone(&marked, &key), "the folder marked counted as gone");
        mounted(None, &at);
        mounted(Some(&image), &at);
        assert_eq!(
            super::key(&folder(&deps).unwrap()).unwrap(),
            key,
            "a folder mounted again is named as it was, which is why its mount is asked"
        );
        assert!(
            gone(&marked, &key),
            "a folder unmounted and mounted again passed as the one marked"
        );
    }
}
