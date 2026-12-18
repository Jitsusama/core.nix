//! One count for whoever asks. The command by hand, and by night the
//! guard of a machine that asks for a walk, count a disk the same way:
//! by its trees where it is Btrfs, and by a walk of each class's roots
//! where it is of another kind, which keeps no trees a count could
//! read, as every disk of a Mac's is. Counted by hand alone, a walked
//! disk's count is let go thirty days on beside every night's count of
//! a Btrfs one.

use super::said;
use crate::accounting::Counted;
use crate::config::Class;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

/// Who a walk says made the count, in what it notes.
const WHO: &str = "the machine's guard";

/// Counts the disk `path` is on, as `super::disk` does where it is
/// Btrfs and as `crate::walked::disk` does where it is not: none where
/// `stop` said to stop before the count's end. The path is taken as it
/// stands, through no link, since by night whoever owns a folder on
/// the way to a root could aim it anywhere: a caller that was handed a
/// link says where it leads first.
///
/// The handle a walk is made through is the one asked what kind of
/// disk it is on: asked of the name alone, a folder on the way aimed
/// at a Btrfs disk since would have that disk walked, and its trees'
/// count replaced by the walk's. A Btrfs disk whose trees can't be
/// reached, as where its sysfs isn't mounted, is answered as one no
/// count reads (`said::unreached`). A path on a mount served from
/// elsewhere is refused before anything is asked of it, as
/// `crate::pool::unserved` has it.
///
/// A count told to end, as `ended` says, is a walk's to keep in part
/// (`crate::walked::until`): a count of a disk's trees is stopped by
/// it, and keeps what it keeps where stopped.
#[cfg(target_os = "linux")]
pub fn of_any_kind_until(
    path: &Path,
    declared: &BTreeMap<String, Class>,
    swaps: &[PathBuf],
    state: &Path,
    (stop, ended): (&dyn Fn() -> bool, &dyn Fn() -> bool),
) -> io::Result<Option<Counted>> {
    crate::pool::unserved(path)?;
    let counted = super::disk(path, declared, swaps, state, &|| stop() || ended());
    let Err(error) = &counted else {
        return counted;
    };
    if !said::is_another_kind(error) {
        return counted;
    }
    let held = crate::linux::held_unlinked(path).map_err(|error| said::unfound(path, error))?;
    let Some((on, _)) = held else {
        return Err(said::linked(path));
    };
    if crate::linux::is_btrfs(&rustix::fs::fstatfs(&on)?) {
        return Err(said::unreached());
    }
    crate::walked::disk(&on, path, declared, swaps, state, WHO, (stop, ended))
}

/// Counts the disk `path` is on by a walk of each class's roots there,
/// as `crate::walked::disk` does: none where `stop` said to stop before
/// the count's end. A Mac's disk keeps no trees a count could read, so
/// every one is walked. The path is opened as it stands, through no
/// link anywhere along it, since by night whoever owns a folder on the
/// way to a root could aim it anywhere: a caller that was handed a link
/// says where it leads first. It is opened to be asked about and never
/// read, so without waiting, where a pipe's open would wait for a
/// writer; what is neither a file nor a folder is none to count a disk
/// through. The thread that asks is left fetching nothing for good, as
/// `crate::walked::disk` leaves it. A count told to end, as `ended`
/// says, keeps what it had read (`crate::walked::until`).
#[cfg(target_os = "macos")]
pub fn of_any_kind_until(
    path: &Path,
    declared: &BTreeMap<String, Class>,
    swaps: &[PathBuf],
    state: &Path,
    (stop, ended): (&dyn Fn() -> bool, &dyn Fn() -> bool),
) -> io::Result<Option<Counted>> {
    use rustix::fs::FileType;
    let Some(on) = crate::pool::held_unlinked(path).map_err(|error| said::unfound(path, error))?
    else {
        return Err(said::linked(path));
    };
    let kind = FileType::from_raw_mode(rustix::fs::fstat(&on)?.st_mode);
    if !matches!(kind, FileType::Directory | FileType::RegularFile) {
        return Err(said::neither(path));
    }
    crate::walked::disk(&on, path, declared, swaps, state, WHO, (stop, ended))
}

/// Counts the disk `path` is on as `of_any_kind_until` does, for a
/// count nothing tells to end: none where `stop` said to stop before
/// the count's end.
///
/// # Errors
///
/// As `of_any_kind_until`'s.
pub fn of_any_kind(
    path: &Path,
    declared: &BTreeMap<String, Class>,
    swaps: &[PathBuf],
    state: &Path,
    stop: &dyn Fn() -> bool,
) -> io::Result<Option<Counted>> {
    of_any_kind_until(path, declared, swaps, state, (stop, &|| false))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    // /proc is no Btrfs disk on any machine, and its folders are any
    // account's to list.
    #[test]
    fn a_disk_of_another_kind_is_walked_and_a_path_through_a_link_is_none_to_count_through() {
        let state = tempfile::tempdir().unwrap();
        let root = Path::new("/proc/sys/vm");
        let mut class = Class::default();
        class.roots.push(root.to_owned());
        let declared = BTreeMap::from([("the kernel's".to_owned(), class)]);
        let count = |path: &Path| of_any_kind(path, &declared, &[], state.path(), &|| false);
        let counted = count(root).unwrap().unwrap();
        assert_eq!(
            (counted.walked_of.as_deref(), counted.subvolumes),
            (Some(Path::new("/proc")), 1),
            "the disk wasn't walked through the root it was asked of, or its count \
             isn't kept under the topmost folder of that disk: {:?}",
            counted.notes
        );
        let stopped = of_any_kind(root, &declared, &[], state.path(), &|| true);
        assert!(
            matches!(stopped, Ok(None)),
            "a walk told to stop still answered: {stopped:?}"
        );
        // /proc/self is a link, to the folder of whichever process asks.
        let through = [Path::new("/proc/self"), Path::new("/proc/self/net")];
        let answered = through.map(|path| said::answer(&count(path).unwrap_err()));
        assert_eq!(
            answered,
            [Some(said::Answer::NoRoot); 2],
            "a link and a path through one"
        );
        let gone = said::answer(&count(Path::new("/proc/never made")).unwrap_err());
        assert_eq!(gone, Some(said::Answer::NoRoot), "a path that isn't there");
    }
}
