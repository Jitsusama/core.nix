//! A folder of the mesh's, and the files in it, reached without following
//! a link: where the mesh is shared with another account, as a worker
//! machine's is, that account can put a link anywhere inside it, and a
//! node that followed one would read or write a file of its own account's
//! it was pointed at. So only the mesh's own root is reached by its path,
//! links and all, as whoever set the machine up made it; every folder and
//! file inside is opened from the folder holding it, never through a link,
//! and only a plain file is read or written. A file is written only by
//! staging it under a name of its own and renaming it into place, which
//! replaces a link of the same name rather than writing through it.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use rustix::fs::{AtFlags, FileType, Mode, OFlags};

mod closed;
pub mod copied;
mod retimed;

/// The most a file of the mesh's is read to: a message or a presence is a
/// few kilobytes, so one past this was put there to be read, not written by
/// the mesh.
const LARGEST_FILE: u64 = 8 << 20;

/// The most links followed on the way to a root, as Linux's own bound.
const MOST_LINKS: usize = 40;

/// Numbers each staged write of this process, so no two share a file.
static STAGED: AtomicU64 = AtomicU64::new(0);

/// What a name in a folder is, as the folder says without following it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A plain file.
    File,
    /// A folder.
    Folder,
    /// Anything else: a link, a pipe, a socket or a device.
    Other,
}

/// A folder of the mesh's, opened, and what closes it, where other
/// accounts may write in it ([`Folder::closed_by`]).
#[derive(Debug)]
pub struct Folder(OwnedFd, Option<closed::Closing>);

/// What moves whenever a plain file is written or its standing changes:
/// written whole by rename, a file is a new inode; written in place, its
/// length or time moves; its mode or its count of names changed, those
/// move, as its change time does. A file of the same stamp is taken to
/// hold what it held, so it needn't be opened to be known. That holds but
/// for two writes within one tick of the file system's clock, the second
/// leaving the inode, length, mode and names as the first left them, whose
/// stamps match; the next change mends it. It also takes the folder to be
/// on a local disk: on a network file system a stat may answer from a
/// cache an open would have checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    inode: u64,
    len: i64,
    mode: u64,
    names: u64,
    modified: i128,
    changed: i128,
}

impl Stamp {
    /// Whether this and `other`, stamps of two names looked at in
    /// one folder, are of one entry in it: the very same file, which
    /// has the one link. A file keeps its inode whatever name it is
    /// asked for by, so a folder that folds its names answers two
    /// of them so; a second link gives two names one file too, and
    /// is two entries, not one.
    ///
    /// Exactly the one link is asked of each, where a read refuses
    /// a file only for more than one. A count of none, which a
    /// volume that counts no links gives, as does a look that
    /// caught a file as its last name went, can't say the file has
    /// no second name, so it is no entry here. That errs towards a
    /// session's own file not found under other letters on such a
    /// volume, never towards one believed.
    ///
    /// An inode is a number, and the two stamps are of two moments:
    /// a file removed between them may leave its number to one made
    /// after, which this answers as the same.
    #[must_use]
    pub fn same_file(&self, other: &Self) -> bool {
        self.inode == other.inode && self.names == 1 && other.names == 1
    }

    /// When the file was last written, in milliseconds since the epoch.
    #[must_use]
    pub fn modified_millis(&self) -> i64 {
        i64::try_from(self.modified / 1_000_000).unwrap_or(i64::MAX)
    }
}

/// A count or mode a file's stat says, whose type is each platform's own,
/// taken as whatever widens without loss.
fn wide(value: impl Into<u64>) -> u64 {
    value.into()
}

/// A time a file's stat says, in nanoseconds since the epoch. The
/// nanoseconds' type is each platform's own, so it is taken as whatever
/// widens without loss.
fn moment(seconds: i64, nanos: impl Into<i128>) -> i128 {
    i128::from(seconds) * 1_000_000_000 + nanos.into()
}

/// The stamp of the plain file at `path`, looked at without opening or
/// following it, as [`Folder::stamp`] gives it: for a watch, which hears
/// of a file by its path, to tell one change of it from another.
pub fn stamp_at(path: &Path) -> io::Result<Option<Stamp>> {
    stamped(rustix::fs::lstat(path), &path.display().to_string())
}

/// The stamp a stat of the file `name` says; none where it isn't there.
/// Anything but a plain file is refused.
fn stamped(stat: rustix::io::Result<rustix::fs::Stat>, name: &str) -> io::Result<Option<Stamp>> {
    let stat = match stat {
        Ok(stat) => stat,
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if !matches!(FileType::from_raw_mode(stat.st_mode), FileType::RegularFile) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{name:?} isn't a plain file"),
        ));
    }
    Ok(Some(Stamp {
        inode: stat.st_ino,
        len: stat.st_size,
        mode: wide(stat.st_mode),
        names: wide(stat.st_nlink),
        modified: moment(stat.st_mtime, stat.st_mtime_nsec),
        changed: moment(stat.st_ctime, stat.st_ctime_nsec),
    }))
}

/// Refuses `root` where another account could put something else in its
/// place: where any folder a name on its way is looked up in, links
/// followed, may be written by a group or by anyone, unless it is sticky
/// and that name is this account's or the system's; or where the folder
/// holding `root` itself is neither. The root may be shared, as a worker
/// machine's is, but the way to it must be this machine's alone, or the
/// account it is shared with could make it a link to any of the node's
/// own files. Only the folder holding the root needs an owner, since a
/// build sandbox's own `/` belongs to no account it knows.
fn reached_safely(root: &Path) -> io::Result<()> {
    // The names still to look up, the next last.
    fn push(ahead: &mut Vec<OsString>, path: &Path) {
        for part in path.components().rev() {
            match part {
                Component::Normal(name) => ahead.push(name.to_owned()),
                Component::ParentDir => ahead.push("..".into()),
                Component::RootDir | Component::CurDir | Component::Prefix(_) => {}
            }
        }
    }
    let me = rustix::process::geteuid().as_raw();
    let ours = |owner: u32| owner == me || owner == 0;
    let mut ahead = Vec::new();
    push(&mut ahead, &std::path::absolute(root)?);
    let mut at = PathBuf::from("/");
    let mut links = 0;
    while let Some(name) = ahead.pop() {
        if name == ".." {
            at.pop();
            continue;
        }
        let next = at.join(&name);
        let holding = fs::symlink_metadata(&at)?;
        let found = fs::symlink_metadata(&next)?;
        let open = holding.mode() & 0o022 != 0;
        let sticky = holding.mode() & 0o1000 != 0;
        let last = ahead.is_empty();
        if (open && !(sticky && ours(found.uid()))) || (last && !ours(holding.uid())) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "another account may put something in place of {}, so the mesh at {} \
                     isn't read",
                    next.display(),
                    root.display()
                ),
            ));
        }
        if found.file_type().is_symlink() {
            links += 1;
            if links > MOST_LINKS {
                return Err(io::Error::other(format!(
                    "{} goes through more than {MOST_LINKS} links",
                    root.display()
                )));
            }
            let target = fs::read_link(&next)?;
            if target.is_absolute() {
                at = PathBuf::from("/");
            }
            push(&mut ahead, &target);
        } else {
            at = next;
        }
    }
    Ok(())
}

impl Folder {
    /// The folder `inside` names under `root`: `root` reached by its path,
    /// as its own machine set it, so long as no other account can put
    /// something else in its place ([`reached_safely`]), and each folder
    /// below it opened from the one above, never through a link.
    pub fn open(root: &Path, inside: &[&str]) -> io::Result<Self> {
        reached_safely(root)?;
        let opened = rustix::fs::open(
            root,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        )?;
        let mut folder = Self(opened, None);
        for name in inside {
            folder = folder.folder(name)?;
        }
        Ok(folder)
    }

    /// The folder `name` in this one, opened never through a link.
    pub fn folder(&self, name: &str) -> io::Result<Self> {
        let opened = rustix::fs::openat(
            &self.0,
            name,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )?;
        Ok(Self(opened, None))
    }

    /// Each name in this folder and what it is, without following any.
    /// A name that isn't text is left out, since the mesh names none so.
    /// Where the folder is closed, each copy kept of a file written
    /// here is a plain file of its name, whatever stands under it.
    pub fn names(&self) -> io::Result<Vec<(String, Kind)>> {
        self.with_copies(self.standing()?, |_| true)
    }

    /// Each name standing in this very folder, whatever closes it.
    fn standing(&self) -> io::Result<Vec<(String, Kind)>> {
        let mut names = Vec::new();
        for entry in rustix::fs::Dir::read_from(&self.0)? {
            let entry = entry?;
            let Ok(name) = entry.file_name().to_str() else {
                continue;
            };
            if name == "." || name == ".." {
                continue;
            }
            let kind = match entry.file_type() {
                FileType::RegularFile => Kind::File,
                FileType::Directory => Kind::Folder,
                // Some file systems say nothing in the listing, so the
                // name itself is looked at, never followed.
                FileType::Unknown => self.kind(name),
                _ => Kind::Other,
            };
            names.push((name.to_owned(), kind));
        }
        Ok(names)
    }

    /// What `name` in this folder is, looked at without following it; a
    /// name that isn't there is [`Kind::Other`].
    pub fn kind(&self, name: &str) -> Kind {
        match rustix::fs::statat(&self.0, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat) => match FileType::from_raw_mode(stat.st_mode) {
                FileType::RegularFile => Kind::File,
                FileType::Directory => Kind::Folder,
                _ => Kind::Other,
            },
            Err(_) => Kind::Other,
        }
    }

    /// Whether this folder is this account's own, and no other account
    /// may write in it: what a file in it names can then be trusted as
    /// much as this account's own word.
    pub fn own(&self) -> bool {
        rustix::fs::fstat(&self.0).is_ok_and(|found| {
            found.st_uid == rustix::process::geteuid().as_raw()
                && !Mode::from_raw_mode(found.st_mode).intersects(Mode::WGRP | Mode::WOTH)
        })
    }

    /// Whether `name` is a plain file in this folder.
    pub fn holds(&self, name: &str) -> bool {
        self.kind(name) == Kind::File
    }

    /// The stamp of the plain file `name` in this folder, looked at without
    /// opening or following it; none where it isn't there. Anything else of
    /// that name is refused. Where the folder is closed and a copy is
    /// kept of the name, the stamp is the copy's.
    pub fn stamp(&self, name: &str) -> io::Result<Option<Stamp>> {
        if let Some(own) = self.copied()
            && let Some(stamp) = own.stamp(name)?
        {
            return Ok(Some(stamp));
        }
        stamped(
            rustix::fs::statat(&self.0, name, AtFlags::SYMLINK_NOFOLLOW),
            name,
        )
    }

    /// The plain file `name` in this folder, opened to read, never through
    /// a link nor waiting on a pipe's writer; none where it isn't there.
    /// Anything else of that name is refused. Where the folder is closed
    /// it is the copy kept of the name, or a file this account vouches
    /// for ([`Self::vouched`]).
    pub fn file(&self, name: &str) -> io::Result<Option<fs::File>> {
        let Some(own) = self.copied() else {
            return self.opened(name);
        };
        match own.opened(name)? {
            None => Ok(self.vouched(name)?.map(|(file, _)| file)),
            copy => Ok(copy),
        }
    }

    /// The plain file `name` in this very folder, as [`Self::file`]
    /// opens one, whatever closes the folder.
    fn opened(&self, name: &str) -> io::Result<Option<fs::File>> {
        let file = match rustix::fs::openat(
            &self.0,
            name,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        ) {
            Ok(file) => fs::File::from(file),
            Err(rustix::io::Errno::NOENT) => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        plain(&file, name)?;
        Ok(Some(file))
    }

    /// What the plain file `name` in this folder holds; none where it
    /// isn't there.
    pub fn read(&self, name: &str) -> io::Result<Option<Vec<u8>>> {
        if self.closed() {
            return match self.kept(name)? {
                None => Ok(self.vouched(name)?.map(|(_, bytes)| bytes)),
                kept => Ok(kept),
            };
        }
        self.file(name)?.map(|file| whole(file, name)).transpose()
    }

    /// Writes `bytes` as `name` in this folder, whole: staged under a name
    /// no other write shares, made new so nothing there is written
    /// through, then renamed into place over whatever had the name.
    /// Where the folder is closed its copy is written with it
    /// ([`Self::write_copied`]), and the file here is one its account
    /// alone may write in place, so an end that reads it, keeping no
    /// copies, reads what was written for as long as it has the name.
    pub fn write_whole(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        if let Some(own) = self.copied() {
            return self.write_copied(own, name, bytes);
        }
        let staged = self.staged(name, bytes)?;
        self.placed(&staged, name)
    }

    /// Stages `bytes` in this folder for `name`, under a name no other
    /// write shares, made new so nothing there is written through: the
    /// name it is staged under, for [`Self::placed`].
    fn staged(&self, name: &str, bytes: &[u8]) -> io::Result<String> {
        let staged = format!(
            ".{name}.{}.{}.mycelium.tmp",
            std::process::id(),
            STAGED.fetch_add(1, Ordering::Relaxed)
        );
        let written = rustix::fs::openat(
            &self.0,
            staged.as_str(),
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            // In a closed folder no account but this one may write the
            // file in place, whatever this process's mask, which may
            // still narrow who reads it: a file of this account's that
            // another may write vouches for nothing there
            // ([`Self::vouched`]).
            Mode::from_raw_mode(if self.closed() { 0o644 } else { 0o666 }),
        )
        .map_err(io::Error::from)
        .and_then(|file| fs::File::from(file).write_all(bytes));
        if written.is_err() {
            self.unstaged(&staged);
        }
        written.map(|()| staged)
    }

    /// Renames the file `staged` in this folder into place as `name`,
    /// over whatever had the name, or takes it away where it can't.
    fn placed(&self, staged: &str, name: &str) -> io::Result<()> {
        let placed = rustix::fs::renameat(&self.0, staged, &self.0, name);
        if placed.is_err() {
            self.unstaged(staged);
        }
        placed.map_err(io::Error::from)
    }

    /// Takes the file `staged` in this folder away, its write having
    /// failed. One left behind is only clutter, which the mesh's own
    /// sweep clears; the write's own error is the one worth telling.
    fn unstaged(&self, staged: &str) {
        let _ = rustix::fs::unlinkat(&self.0, staged, AtFlags::empty());
    }

    /// Sets when the plain file `name` in this folder was last written to
    /// `at`, as the mesh reads when a session was last vouched for, and
    /// when it was last read with it ([`retimed::retime`]).
    pub fn touch(&self, name: &str, at: SystemTime) -> io::Result<()> {
        if self.closed() {
            return self.touch_vouched(name, at);
        }
        let file = fs::File::from(rustix::fs::openat(
            &self.0,
            name,
            OFlags::WRONLY | OFlags::APPEND | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )?);
        plain(&file, name)?;
        retimed::retime(&file, at)
    }

    /// Takes `name` out of this folder, whatever it is but a folder; one
    /// already gone is no error. Where the folder is closed the copy
    /// kept of the name goes first, and what stands here under it only
    /// where it is this account's: another's is that one's to take.
    pub fn remove(&self, name: &str) -> io::Result<()> {
        if let Some(own) = self.copied() {
            own.remove(name)?;
            if !self.ours(name) {
                return Ok(());
            }
        }
        match rustix::fs::unlinkat(&self.0, name, AtFlags::empty()) {
            Ok(()) | Err(rustix::io::Errno::NOENT) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    /// Makes the folder `name` in this one, as this folder's own rules
    /// and the process's mask leave a new one; a name already there,
    /// whatever it is, is no error, and is opened as any other.
    pub fn make_folder(&self, name: &str) -> io::Result<()> {
        match rustix::fs::mkdirat(&self.0, name, Mode::from_raw_mode(0o777)) {
            Ok(()) | Err(rustix::io::Errno::EXIST) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    /// Moves `name` out of this folder into `into`, under the same name,
    /// in one step, and says whether it did: one already gone, as
    /// another's move leaves it, is no error. The name itself moves,
    /// never what a link of that name leads to.
    pub fn move_into(&self, name: &str, into: &Self) -> io::Result<bool> {
        match rustix::fs::renameat(&self.0, name, &into.0, name) {
            Ok(()) => Ok(true),
            Err(rustix::io::Errno::NOENT) => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    /// Takes the folder `name` out of this one where it holds nothing,
    /// and says whether it did: one that still holds something, or is
    /// gone already, is no error.
    pub fn remove_empty(&self, name: &str) -> io::Result<bool> {
        use rustix::io::Errno;
        match rustix::fs::unlinkat(&self.0, name, AtFlags::REMOVEDIR) {
            Ok(()) => Ok(true),
            Err(Errno::NOTEMPTY | Errno::EXIST | Errno::NOENT) => Ok(false),
            Err(error) => Err(error.into()),
        }
    }
}

/// `file`, opened as `name`, if it is a plain file of that one name: a
/// second name is another account's way to a file of this one's, as a
/// link is, and the mesh never makes one.
fn plain(file: &fs::File, name: &str) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    let found = file.metadata()?;
    if !found.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{name:?} isn't a plain file"),
        ));
    }
    if found.nlink() > 1 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{name:?} is a file of more than one name"),
        ));
    }
    Ok(())
}

/// All `file`, opened as `name`, holds, so long as that is no more than
/// [`LARGEST_FILE`].
fn whole(file: impl Read, name: &str) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take(LARGEST_FILE + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > LARGEST_FILE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{name:?} holds more than any file of the mesh's"),
        ));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::{PermissionsExt, symlink};

    use super::*;

    #[test]
    fn a_root_another_account_could_put_something_in_place_of_is_refused() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let made = |path: &Path, mode: u32| {
            fs::create_dir_all(path).expect("a folder");
            fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("its mode");
        };
        let refused = |root: &Path| {
            Folder::open(root, &[])
                .err()
                .is_some_and(|error| error.kind() == io::ErrorKind::PermissionDenied)
        };

        made(&dir.path().join("kept/mesh"), 0o775);
        assert!(
            Folder::open(&dir.path().join("kept/mesh"), &[]).is_ok(),
            "a root shared with a group, in a folder of this account's alone, opens"
        );
        made(&dir.path().join("shared"), 0o770);
        made(&dir.path().join("shared/mesh"), 0o770);
        assert!(
            refused(&dir.path().join("shared/mesh")),
            "a root in a folder a group may write is refused"
        );
        made(&dir.path().join("sticky"), 0o1777);
        made(&dir.path().join("sticky/mesh"), 0o755);
        assert!(
            Folder::open(&dir.path().join("sticky/mesh"), &[]).is_ok(),
            "a root of this account's own in a sticky folder opens"
        );
        made(&dir.path().join("open"), 0o777);
        symlink(dir.path().join("kept/mesh"), dir.path().join("open/mesh")).expect("a link");
        assert!(
            refused(&dir.path().join("open/mesh")),
            "a root reached by a link in a folder anyone may write is refused"
        );
        made(&dir.path().join("own"), 0o755);
        symlink(dir.path().join("shared/mesh"), dir.path().join("own/mesh")).expect("a link");
        assert!(
            refused(&dir.path().join("own/mesh")),
            "a root whose link names one in a folder a group may write is refused"
        );
        symlink("../kept/mesh", dir.path().join("own/kept")).expect("a link");
        assert!(
            Folder::open(&dir.path().join("own/kept"), &[]).is_ok(),
            "a root reached by a link of this account's own to a safe place opens"
        );
    }

    #[test]
    fn a_link_inside_is_never_followed_to_read_or_write_what_it_names() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let root = dir.path().join("mesh");
        fs::create_dir_all(root.join("messages")).expect("the mesh's folder");
        let secret = dir.path().join("secret.json");
        fs::write(&secret, b"{\"key\": \"ours\"}").expect("a file of the account's own");
        symlink(&secret, root.join("messages/planted.json")).expect("a link planted");
        let messages = Folder::open(&root, &["messages"]).expect("the folder opens");

        assert_eq!(
            messages.names().expect("the folder lists"),
            vec![("planted.json".to_owned(), Kind::Other)],
            "a link is listed as what it is, not what it names"
        );
        assert!(
            messages.read("planted.json").is_err(),
            "nor is it read through"
        );
        assert!(
            messages
                .touch("planted.json", SystemTime::UNIX_EPOCH)
                .is_err(),
            "nor is what it names touched"
        );
        messages
            .write_whole("planted.json", b"{}")
            .expect("a write takes the name's place");
        assert_eq!(
            fs::read(&secret).expect("the account's file stands"),
            b"{\"key\": \"ours\"}",
            "and writes nothing through it"
        );
        assert_eq!(
            messages.read("planted.json").expect("now a plain file"),
            Some(b"{}".to_vec())
        );
    }

    #[test]
    fn a_second_name_for_a_file_is_neither_read_nor_touched() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let root = dir.path().join("mesh");
        fs::create_dir_all(&root).expect("the mesh's folder");
        let secret = dir.path().join("secret.json");
        fs::write(&secret, b"{}").expect("a file of the account's own");
        let touched = fs::metadata(&secret).and_then(|meta| meta.modified()).ok();
        fs::hard_link(&secret, root.join("planted.json")).expect("a second name planted");
        let folder = Folder::open(&root, &[]).expect("the folder opens");

        assert!(folder.read("planted.json").is_err(), "it is never read");
        assert!(
            folder
                .touch("planted.json", SystemTime::UNIX_EPOCH)
                .is_err()
        );
        assert_eq!(
            fs::metadata(&secret).and_then(|meta| meta.modified()).ok(),
            touched,
            "nor is the file's time moved"
        );
        folder
            .write_whole("planted.json", b"[]")
            .expect("a write takes the name's place");
        assert_eq!(fs::read(&secret).expect("the file stands"), b"{}");
    }

    #[test]
    fn a_link_in_place_of_a_folder_inside_is_never_opened() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let root = dir.path().join("mesh");
        fs::create_dir_all(&root).expect("the mesh's folder");
        let elsewhere = dir.path().join("elsewhere");
        fs::create_dir_all(&elsewhere).expect("a folder of the account's own");
        symlink(&elsewhere, root.join("presence")).expect("a link planted");

        assert!(
            Folder::open(&root, &["presence"]).is_err(),
            "a folder reached through a link inside is refused"
        );
    }

    #[test]
    fn the_root_itself_is_reached_through_the_link_its_machine_made() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = dir.path().join("shared");
        fs::create_dir_all(shared.join("presence")).expect("the shared folder");
        let root = dir.path().join("mesh-workflow");
        symlink(&shared, &root).expect("the root's link");

        assert!(
            Folder::open(&root, &["presence"]).is_ok(),
            "as a worker machine's mesh is reached"
        );
    }

    // Only Linux's rustix makes a pipe at a path; the refusal is the same.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_pipe_named_like_a_file_is_refused_rather_than_waited_on() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        rustix::fs::mknodat(
            rustix::fs::CWD,
            dir.path().join("planted.json"),
            FileType::Fifo,
            Mode::from_raw_mode(0o600),
            0,
        )
        .expect("a pipe planted");
        let folder = Folder::open(dir.path(), &[]).expect("the folder opens");

        assert!(folder.read("planted.json").is_err());
        assert_eq!(folder.read("absent.json").expect("nothing there"), None);
    }

    // Exactly the one link is asked of each side. A count of none
    // can't say a file has no second name, so it is no entry, as a
    // count of two is no entry, on either side alone or on both.
    // Where the volume counts links, no look at a file standing
    // still counts none, so the count is set by hand on the stamp
    // of a file laid.
    #[test]
    fn a_stamp_that_counts_no_link_or_two_is_no_entry_on_either_side() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        fs::write(dir.path().join("one.json"), "{}").expect("laid");
        let one = (stamp_at(&dir.path().join("one.json")).expect("looked at")).expect("there");
        assert_eq!(one.names, 1, "a plain file here has the one link");
        assert!(one.same_file(&one), "the one link, asked twice");

        for names in [0, 2] {
            let other = Stamp { names, ..one };
            assert!(!other.same_file(&other), "{names} on both sides");
            assert!(!other.same_file(&one), "{names} on this side alone");
            assert!(!one.same_file(&other), "{names} on the other side alone");
        }
    }

    // The same through the rule that reads three looks at a folder:
    // a look that counts no link for the very file is never the
    // session's own, at the name or at the session's own name, and
    // the other look at the name still answers, before or after.
    #[test]
    fn three_looks_take_no_stamp_that_counts_no_link_as_the_sessions_own() {
        use crate::store::folders::another_file;
        let dir = tempfile::tempdir().expect("a temporary folder");
        fs::write(dir.path().join("one.json"), "{}").expect("laid");
        let one = (stamp_at(&dir.path().join("one.json")).expect("looked at")).expect("there");
        let none = Stamp { names: 0, ..one };
        let look = |stamp: Stamp| -> io::Result<Option<Stamp>> { Ok(Some(stamp)) };

        assert!(
            !another_file(look(one), look(one), look(one)),
            "the control: the one link at each look"
        );
        assert!(
            another_file(look(none), look(one), look(none)),
            "none counted at the name, before and after"
        );
        assert!(
            another_file(look(one), look(none), look(one)),
            "none counted at the session's own name"
        );
        assert!(
            another_file(look(none), look(none), look(none)),
            "none counted at every look"
        );
        // As the rule stands, the other look at the name answers.
        assert!(
            !another_file(look(none), look(one), look(one)),
            "the look after still answers"
        );
        assert!(
            !another_file(look(one), look(one), look(none)),
            "the look before still answers"
        );
    }

    // Only the inode and the count of links are asked: a stamp
    // whose length, mode and times were set by hand to others is
    // answered as the same entry, each way about and through the
    // rule. It is the stamp of a file written in place, and as
    // well of another file made in a number left free, which
    // `same_file`'s note says it answers as the same. The
    // written-in-place case of `looks.rs` moves a file's length
    // and mode; its times move only where the file system's clock
    // ticked since the file was laid.
    #[test]
    fn a_stamp_whose_length_mode_and_times_differ_is_answered_as_the_same_entry() {
        use crate::store::folders::another_file;
        let dir = tempfile::tempdir().expect("a temporary folder");
        fs::write(dir.path().join("one.json"), "{}").expect("laid");
        let one = (stamp_at(&dir.path().join("one.json")).expect("looked at")).expect("there");
        assert_eq!(one.names, 1, "a plain file here has the one link");
        let later = Stamp {
            len: one.len + 1,
            mode: one.mode ^ 0o100,
            modified: one.modified + 1,
            changed: one.changed + 1,
            ..one
        };

        assert!(later.same_file(&one), "the later, asked of the earlier");
        assert!(one.same_file(&later), "the earlier, asked of the later");
        assert!(
            !another_file(Ok(Some(one)), Ok(Some(later)), Ok(None)),
            "the earlier at the look before"
        );
        assert!(
            !another_file(Ok(None), Ok(Some(one)), Ok(Some(later))),
            "the later at the look after"
        );
    }
}
