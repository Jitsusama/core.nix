//! A file of the receptors' folder written whole: staged under a
//! dot-name and this process's number, and renamed into place, with
//! what writers that are gone left staged swept first.
//!
//! A receptor's own reading ([`placed`]) is renamed into place with
//! no sync: the rename leaves every running reader the old file or
//! the new one whole, a power loss may leave it empty or cut short,
//! which the node reads as no reading yet, and the receptor's next
//! round writes it again. What a feeder keeps of what it told
//! ([`placed_kept`]) reaches the disk before its rename, since no
//! round makes it again: lost, its cells would be told twice.

use std::fs;
use std::io::{self, Read as _, Write as _};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rustix::fd::OwnedFd;
use rustix::fs::{AtFlags, FileType, Mode, OFlags, Stat};

use super::FILE_MODE;

/// How long a staged name stands before a write takes it for one a
/// writer that is gone left: a write is over in moments, and what runs
/// one stops it within seconds where it isn't.
const STAGED_FOR: Duration = Duration::from_secs(10 * 60);

/// `body` written whole as the file `name` of the folder `opened`:
/// staged under the dot-name `stem` and this process's number, and
/// renamed into place. A write that fails takes its staged name with
/// it. One stopped part way can't, so each write first removes the
/// names staged in the folder longer ago than [`STAGED_FOR`], which no
/// writer still at work holds; one whose name went so fails at its
/// rename, saying so, and what stood before it stands. Where the file
/// already holds `body` alone ([`holds`]), nothing is written. Its
/// bytes are left to the system to bring to the disk.
///
/// # Errors
///
/// When the file can't be staged, written or renamed into place.
pub(crate) fn placed(opened: &OwnedFd, stem: &str, name: &str, body: &[u8]) -> io::Result<()> {
    staged_in(opened, stem, name, body, written)
}

/// `body` placed as [`placed`] places it, its bytes on the disk
/// before its rename, so a power loss leaves what stood before it or
/// it whole.
///
/// # Errors
///
/// When the file can't be staged, written, kept or renamed into place.
pub(crate) fn placed_kept(opened: &OwnedFd, stem: &str, name: &str, body: &[u8]) -> io::Result<()> {
    staged_in(opened, stem, name, body, kept)
}

/// `body` staged in `opened` under `stem`, put in its staged file by
/// `put`, and renamed to `name`, as [`placed`] says.
fn staged_in(
    opened: &OwnedFd,
    stem: &str,
    name: &str,
    body: &[u8],
    put: fn(fs::File, &[u8]) -> io::Result<()>,
) -> io::Result<()> {
    sweep(opened);
    if holds(opened, name, body) {
        return Ok(());
    }
    let staged = format!("{stem}.{}", std::process::id());
    // Whatever stands at the staged name, a link among them, is removed
    // rather than written through, and the file is made new or not at
    // all, so nothing a link points at is ever truncated.
    match rustix::fs::unlinkat(opened, &staged, AtFlags::empty()) {
        Err(rustix::io::Errno::NOENT) | Ok(()) => {}
        Err(error) => return Err(error.into()),
    }
    let out = fs::File::from(rustix::fs::openat(
        opened,
        &staged,
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(FILE_MODE),
    )?);
    // Only from here is the staged name this call's own to remove: one
    // it couldn't make, as where another thread of this process made it
    // first, is that writer's.
    let moved = put(out, body).and_then(|()| into_place(opened, &staged, name));
    if moved.is_err() {
        // A name that won't go is left to a later write's sweep; the
        // write's own failure is the one worth saying.
        let _ = rustix::fs::unlinkat(opened, &staged, AtFlags::empty());
    }
    moved
}

/// Whether the file `name` of the folder `opened` holds `body` and
/// nothing more, as a write of it would leave it: a regular file of
/// its length and this folder's mode, asked of without following a
/// link and asked again of what was opened, which is opened without
/// waiting on a writer. Writing what stands would only wear the disk:
/// nothing reads a file's time but the sweep, which reads only staged
/// names.
fn holds(opened: &OwnedFd, name: &str, body: &[u8]) -> bool {
    let Ok(length) = u64::try_from(body.len()) else {
        return false;
    };
    let as_written = |stat: &Stat| {
        FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile
            && stat.st_mode & 0o7777 == FILE_MODE
            && u64::try_from(stat.st_size).is_ok_and(|size| size == length)
    };
    if !rustix::fs::statat(opened, name, AtFlags::SYMLINK_NOFOLLOW)
        .is_ok_and(|stat| as_written(&stat))
    {
        return false;
    }
    let Ok(file) = rustix::fs::openat(
        opened,
        name,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    ) else {
        return false;
    };
    if !rustix::fs::fstat(&file).is_ok_and(|stat| as_written(&stat)) {
        return false;
    }
    let mut held = Vec::with_capacity(body.len());
    fs::File::from(file)
        .take(length + 1)
        .read_to_end(&mut held)
        .is_ok_and(|_| held == body)
}

/// `body` written to the new file `out`.
fn written(mut out: fs::File, body: &[u8]) -> io::Result<()> {
    out.write_all(body)
}

/// `body` written to the new file `out`, and kept on the disk.
fn kept(mut out: fs::File, body: &[u8]) -> io::Result<()> {
    out.write_all(body)?;
    out.sync_all()
}

/// The file `staged` of the folder `opened` renamed to `name`. One
/// gone by then was taken by another write to the folder, its sweep
/// or its own staging under the same process's number, which is said
/// in place of a bare "no such file"; which of the two it was isn't
/// known here.
fn into_place(opened: &OwnedFd, staged: &str, name: &str) -> io::Result<()> {
    rustix::fs::renameat(opened, staged, opened, name).map_err(|error| match error {
        rustix::io::Errno::NOENT => io::Error::new(
            io::ErrorKind::NotFound,
            format!(
                "{staged} was gone before it could be renamed to {name}: another write \
                 to the folder took it, as one does a name staged over {} minutes ago \
                 or under its own process's number",
                STAGED_FOR.as_secs() / 60
            ),
        ),
        error => error.into(),
    })
}

/// Whether `name` is one a writer of the receptors folder stages: a
/// dot, a source's name of lowercase letters, [`crate::feed::ITEMS`]
/// where it is staged for its items or [`crate::feed::DESKED`] where
/// a node staged it for what it fed its desks, a dot and a process's
/// number.
/// Whether any build reads the source isn't asked, so what a source no
/// longer read left is a staged name too.
fn is_staged(name: &str) -> bool {
    let Some((stem, pid)) = name
        .strip_prefix('.')
        .and_then(|rest| rest.rsplit_once('.'))
    else {
        return false;
    };
    let source = stem
        .strip_suffix(crate::feed::ITEMS)
        .or_else(|| stem.strip_suffix(crate::feed::DESKED))
        .unwrap_or(stem);
    !source.is_empty()
        && source.bytes().all(|byte| byte.is_ascii_lowercase())
        && !pid.is_empty()
        && pid.bytes().all(|byte| byte.is_ascii_digit())
}

/// The names staged in the folder `opened` longer ago than
/// [`STAGED_FOR`], removed, whichever file each was staged for
/// ([`is_staged`]), since a source no longer read is never written
/// again to take its own. A file or a link is removed, the link
/// itself and never what it points at. A folder there is left, as is
/// a name that can't be read or removed, and one written ahead of
/// this clock, which stands until the clock is ten minutes past it:
/// the write this runs before rests on none of them. Between a name's
/// age being read and its removal, a writer given the same process
/// number could stage anew under it; that writer then fails at its
/// rename, as any whose name is taken.
fn sweep(opened: &OwnedFd) {
    let Ok(files) = rustix::fs::Dir::read_from(opened) else {
        return;
    };
    let now = SystemTime::now();
    for entry in files.flatten() {
        let Ok(name) = entry.file_name().to_str() else {
            continue;
        };
        if !is_staged(name) {
            continue;
        }
        let Ok(stat) = rustix::fs::statat(opened, name, AtFlags::SYMLINK_NOFOLLOW) else {
            continue;
        };
        let written = UNIX_EPOCH + Duration::from_secs(u64::try_from(stat.st_mtime).unwrap_or(0));
        if now
            .duration_since(written)
            .is_ok_and(|stood| stood > STAGED_FOR)
        {
            // Left where it can't be removed, as said above.
            let _ = rustix::fs::unlinkat(opened, name, AtFlags::empty());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::MetadataExt as _;
    use std::path::Path;

    use super::placed;

    mod torn;

    const STEM: &str = ".refs.items.json";
    const NAME: &str = "refs.items.json";

    /// The inode and the bytes of [`NAME`] in `folder`, never through
    /// a link.
    fn standing(folder: &Path) -> (u64, Vec<u8>) {
        let path = folder.join(NAME);
        let inode = fs::symlink_metadata(&path).expect("stands").ino();
        (inode, fs::read(&path).expect("read"))
    }

    // A receptor writes its items whole at each round, so one that read
    // nothing new rewrote the same bytes every half minute, wearing the
    // disk by megabytes a minute.
    #[test]
    fn only_bytes_the_file_does_not_already_hold_are_written() {
        let state = tempfile::tempdir().expect("a folder");
        let opened = crate::receptor::owned(state.path()).expect("opened");
        placed(&opened, STEM, NAME, b"[1]").expect("written");
        let (was, _) = standing(state.path());

        placed(&opened, STEM, NAME, b"[1]").expect("kept");
        assert_eq!(
            standing(state.path()),
            (was, b"[1]".to_vec()),
            "the file that held those bytes left as it stood, never staged anew"
        );

        placed(&opened, STEM, NAME, b"[2]").expect("written");
        assert_eq!(
            standing(state.path()).1,
            b"[2]".to_vec(),
            "a change its length doesn't show written all the same"
        );

        let elsewhere = state.path().join("elsewhere");
        fs::write(&elsewhere, b"[3]").expect("written");
        fs::remove_file(state.path().join(NAME)).expect("removed");
        std::os::unix::fs::symlink(&elsewhere, state.path().join(NAME)).expect("linked");
        placed(&opened, STEM, NAME, b"[3]").expect("written");
        assert!(
            fs::symlink_metadata(state.path().join(NAME))
                .expect("stands")
                .file_type()
                .is_file(),
            "a link to those bytes, read never through, replaced by a file of its own"
        );
    }
}
