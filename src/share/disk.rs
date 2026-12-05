//! A shared quest's files on this machine's disk, read as they cross and
//! written as this machine reads them.
//!
//! The record names places on the machine that wrote it: a quest's working
//! folder, its trees, its scratch. Those sit under the account's home
//! folder, which differs between machines (`/home/jitsusama` on one,
//! `/Users/jsama` on another), so the record's text crosses with its
//! home folder as a mark that each machine writes back as its own. A file's
//! hash is taken of what crosses, so both ends name the same content alike.
//!
//! The harness changes a record's file only under the quest's lock, by
//! writing a hidden file and renaming it over the old, so a record's file
//! is written here the same way, under the same lock: a session's change
//! and this machine's are never interleaved, and a reader never sees half
//! of either.

use std::fs;
use std::io;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use super::ledger::{Seen, seen};
use super::pieces::{PIECE, piece_of};
use super::settle::theirs_beside;
use super::tree::{Content, Place, Quest, Shared, content};

/// What stands for the account's home folder in a record's text as it
/// crosses: a mark no person writes.
const HOME: &[u8] = b"\x01home\x01";

/// The harness's lock on a quest, in the quest's folder.
const LOCK: &str = ".quest.lock";

/// How long to wait for a session holding a quest's lock.
const LOCK_WITHIN: Duration = Duration::from_secs(5);

/// How long between tries for a held lock.
const LOCK_RETRY: Duration = Duration::from_millis(25);

/// How old a lock is before it is taken as left by a holder that died,
/// as the harness takes it.
const LOCK_STALE: Duration = Duration::from_secs(30);

impl Quest {
    /// Where shared file `shared` is, so long as nothing on the way there
    /// from the quest's own folder is a link: neither the file nor a folder
    /// it is in. A link may lead anywhere on this machine, so nothing that
    /// crosses is read or written through one, as a walk never follows one.
    fn unlinked(&self, shared: &Shared) -> io::Result<Option<PathBuf>> {
        let path = self.path_of(shared)?;
        let mut at = path.clone();
        for _ in Path::new(&shared.path).components() {
            match fs::symlink_metadata(&at) {
                Ok(found) if found.file_type().is_symlink() => return Ok(None),
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
            at.pop();
        }
        Ok(Some(path))
    }

    /// What a shared file's size and time are as the ledger sees them, or
    /// `None` if it isn't here or is reached through a link.
    pub fn seen_of(&self, shared: &Shared) -> io::Result<Option<Seen>> {
        match self.unlinked(shared)? {
            Some(path) => seen(&path),
            None => Ok(None),
        }
    }

    /// What a shared file holds as it crosses, or `None` if it isn't here
    /// or is reached through a link.
    pub fn read(&self, shared: &Shared) -> io::Result<Option<Vec<u8>>> {
        let Some(path) = self.unlinked(shared)? else {
            return Ok(None);
        };
        match fs::read(path) {
            Ok(bytes) if translates(shared) => Ok(Some(portable(&bytes, &self.home))),
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// The piece of a shared file at `at`, as it crosses, with the length
    /// of the whole, or nothing once it is gone. A file whose text is
    /// translated is read whole, since its length is its translation's.
    pub fn read_piece(&self, shared: &Shared, at: u64) -> io::Result<Option<(Vec<u8>, u64)>> {
        if translates(shared) {
            return Ok(self.read(shared)?.map(|bytes| {
                let len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
                (piece_of(&bytes, at).to_vec(), len)
            }));
        }
        let Some(path) = self.unlinked(shared)? else {
            return Ok(None);
        };
        let mut file = match fs::File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let len = file.metadata()?.len();
        file.seek(SeekFrom::Start(at))?;
        let mut piece = Vec::new();
        file.take(PIECE).read_to_end(&mut piece)?;
        Ok(Some((piece, len)))
    }

    /// What a shared file holds, named as it crosses.
    pub fn content_of(&self, shared: &Shared) -> io::Result<Content> {
        let bytes = self.read(shared)?.ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, format!("{} is gone", shared.path))
        })?;
        Ok(content(&bytes))
    }

    /// Who may read, write and run a shared file, as its mode's permission
    /// bits, or nothing once it is gone or reached through a link.
    pub fn mode_of(&self, shared: &Shared) -> io::Result<Option<u32>> {
        let Some(path) = self.unlinked(shared)? else {
            return Ok(None);
        };
        match fs::metadata(path) {
            Ok(metadata) => Ok(Some(metadata.permissions().mode() & PERMISSIONS)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Writes what crossed into a shared file at `mode`, or at the mode it
    /// has already without one, or deletes it for `None`, answering what
    /// the file holds as the ledger sees it, or nothing once deleted. One
    /// reached through a link is refused, since it would land elsewhere.
    pub fn write(
        &self,
        shared: &Shared,
        body: Option<&[u8]>,
        mode: Option<u32>,
    ) -> io::Result<Option<Seen>> {
        let Some(path) = self.unlinked(shared)? else {
            return Err(io::Error::other(format!(
                "{} is reached through a link here, so nothing is written there",
                shared.path
            )));
        };
        let _lock = match shared.place {
            Place::Record => {
                fs::create_dir_all(&self.record)?;
                Some(QuestLock::take(&self.record)?)
            }
            Place::Scratch => None,
        };
        match body {
            Some(body) if translates(shared) => staged_write(&path, &local(body, &self.home), mode),
            Some(body) => staged_write(&path, body, mode),
            None => match fs::remove_file(&path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(None),
            },
        }
    }

    /// What `machine`'s copy put beside `shared` ([`Self::write_beside`])
    /// holds as it crossed, its text marked again as `shared`'s own is,
    /// or `None` if none is there. Its own name says nothing of how it
    /// was written, so it is read as the file it was put beside.
    pub fn content_beside(&self, shared: &Shared, machine: &str) -> io::Result<Option<Content>> {
        let at = Shared {
            place: shared.place,
            path: theirs_beside(&shared.path, machine),
        };
        let Some(path) = self.unlinked(&at)? else {
            return Ok(None);
        };
        match fs::read(path) {
            Ok(bytes) if translates(shared) => Ok(Some(content(&portable(&bytes, &self.home)))),
            Ok(bytes) => Ok(Some(content(&bytes))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Whether the copy from `machine` beside `shared` holds `body` as it
    /// would be written there, its places named as this machine names
    /// them: compared as written, since marking it again for a hash isn't
    /// always the way back to what crossed.
    pub fn holds_beside(&self, shared: &Shared, machine: &str, body: &[u8]) -> io::Result<bool> {
        let at = Shared {
            place: shared.place,
            path: theirs_beside(&shared.path, machine),
        };
        let Some(path) = self.unlinked(&at)? else {
            return Ok(false);
        };
        let written = translates(shared).then(|| local(body, &self.home));
        let body = written.as_deref().unwrap_or(body);
        // Told apart by length first, so a large copy that differs isn't
        // read beside the body already held.
        let read = fs::metadata(&path).and_then(|held| {
            if u64::try_from(body.len()).is_ok_and(|len| len == held.len()) {
                fs::read(&path).map(Some)
            } else {
                Ok(None)
            }
        });
        match read {
            Ok(bytes) => Ok(bytes.is_some_and(|bytes| bytes == body)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// Writes what crossed from `machine` for a shared file beside this
    /// end's own, under [`theirs_beside`]'s name, over any copy an earlier
    /// clash left there, answering where. Its places are written as this
    /// machine names them, as the file's own would be: the copy's name
    /// ends in the machine's, so it can't say by itself that its text
    /// names places.
    pub fn write_beside(
        &self,
        shared: &Shared,
        machine: &str,
        body: &[u8],
        mode: Option<u32>,
    ) -> io::Result<Shared> {
        let at = Shared {
            place: shared.place,
            path: theirs_beside(&shared.path, machine),
        };
        // Its owner may always read it, so it is never asked, written and
        // told again for being unreadable.
        let mode = mode.or(self.mode_of(&at)?).map(|mode| mode | 0o600);
        if translates(shared) {
            self.write(&at, Some(&local(body, &self.home)), mode)?;
        } else {
            self.write(&at, Some(body), mode)?;
        }
        Ok(at)
    }
}

/// Whether a file's text names places, and so crosses with its home
/// folder marked: the record's own text, not what it attaches.
fn translates(shared: &Shared) -> bool {
    shared.place == Place::Record
        && !shared.path.starts_with("attachments/")
        && matches!(
            Path::new(&shared.path)
                .extension()
                .and_then(|kind| kind.to_str()),
            Some("md" | "log")
        )
}

/// `bytes` with each place under `home` written against the mark instead.
#[must_use]
pub fn portable(bytes: &[u8], home: &Path) -> Vec<u8> {
    let home = home.as_os_str().as_bytes();
    if home.is_empty() {
        return bytes.to_vec();
    }
    let mut out = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while let Some(at) = find(rest, home) {
        let after = rest.get(at + home.len()).copied();
        out.extend_from_slice(&rest[..at]);
        // Only the whole folder: `/home/jit` is no place under `/home/j`.
        if after.is_none_or(|byte| !is_name_byte(byte)) {
            out.extend_from_slice(HOME);
        } else {
            out.extend_from_slice(home);
        }
        rest = &rest[at + home.len()..];
    }
    out.extend_from_slice(rest);
    out
}

/// `bytes` as they crossed, with the mark written back as `home`.
#[must_use]
pub fn local(bytes: &[u8], home: &Path) -> Vec<u8> {
    let home = home.as_os_str().as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while let Some(at) = find(rest, HOME) {
        out.extend_from_slice(&rest[..at]);
        out.extend_from_slice(home);
        rest = &rest[at + HOME.len()..];
    }
    out.extend_from_slice(rest);
    out
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')
}

/// Writes `bytes` to `path` by a hidden file renamed over it, so nobody
/// reads half of it.
///
/// Answers what the file holds as the ledger sees it, taken from the staged
/// file, whose size and time its rename keeps: seen after the rename, a
/// session's write landing in between would be taken for this one, and
/// never cross.
///
/// The file is made at `mode`, or at the mode `path` has already, and only
/// then written, so a secret is never readable by more than it should be.
fn staged_write(path: &Path, bytes: &[u8], mode: Option<u32>) -> io::Result<Option<Seen>> {
    let folder = path
        .parent()
        .ok_or_else(|| io::Error::other(format!("{} is in no folder", path.display())))?;
    fs::create_dir_all(folder)?;
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other(format!("{} names no file", path.display())))?;
    let staged = folder.join(format!(
        ".{}.{}.mycelium.tmp",
        name.to_string_lossy(),
        std::process::id()
    ));
    let mode = match mode {
        Some(mode) => Some(mode & PERMISSIONS),
        None => fs::metadata(path)
            .ok()
            .map(|held| held.permissions().mode() & PERMISSIONS),
    };
    // One left by an earlier process of the same id would keep its mode.
    let _ = fs::remove_file(&staged);
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    if let Some(mode) = mode {
        options.mode(mode);
    }
    let mut file = options.open(&staged)?;
    if let Some(mode) = mode {
        // The mask may have taken bits the mode gives; it never adds any.
        file.set_permissions(fs::Permissions::from_mode(mode))?;
    }
    file.write_all(bytes)?;
    drop(file);
    let written = seen(&staged);
    fs::rename(&staged, path).inspect_err(|_| {
        // Nothing reads a staged file, so one left behind is only clutter.
        let _ = fs::remove_file(&staged);
    })?;
    written
}

/// The bits of a mode that say who may read, write and run a file.
const PERMISSIONS: u32 = 0o777;

/// The harness's lock on a quest, held until dropped.
struct QuestLock(PathBuf);

impl QuestLock {
    /// Takes the lock in `folder` as the harness takes it, waiting for a
    /// session that holds it and taking one left by a holder that died.
    fn take(folder: &Path) -> io::Result<Self> {
        let path = folder.join(LOCK);
        let until = Instant::now() + LOCK_WITHIN;
        loop {
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => {
                    let holder = serde_json::json!({
                        "pid": std::process::id(),
                        "startedAt": jiff::Timestamp::now().as_millisecond(),
                    });
                    serde_json::to_writer(file, &holder).map_err(io::Error::other)?;
                    return Ok(Self(path));
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
            if stale(&path) {
                // Another may take it first, which the next try finds.
                let _ = fs::remove_file(&path);
                continue;
            }
            if Instant::now() >= until {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!("{} was held past {LOCK_WITHIN:?}", path.display()),
                ));
            }
            std::thread::sleep(LOCK_RETRY);
        }
    }
}

impl Drop for QuestLock {
    fn drop(&mut self) {
        // A lock already gone was taken as stale; nothing is left to free.
        let _ = fs::remove_file(&self.0);
    }
}

fn stale(path: &Path) -> bool {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age > LOCK_STALE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(path: &str) -> Shared {
        Shared {
            place: Place::Record,
            path: path.to_owned(),
        }
    }

    #[test]
    fn places_cross_as_the_reader_names_them() {
        let skiff = Path::new("/home/jitsusama");
        let kestrel = Path::new("/Users/jsama");
        let text =
            b"cwd: /home/jitsusama/src/walgit-rs\nnot /home/jitsusamaX, but /home/jitsusama\n";
        let crossed = portable(text, skiff);
        assert_eq!(
            local(&crossed, kestrel),
            b"cwd: /Users/jsama/src/walgit-rs\nnot /home/jitsusamaX, but /Users/jsama\n",
            "each place under the home folder is written for the reader's"
        );
        assert_eq!(local(&crossed, skiff), text, "and back again unchanged");
    }

    #[test]
    fn a_record_is_written_under_the_quests_lock() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = Quest::new(dir.path().join("record"), PathBuf::from("/home/jitsusama"));
        let readme = record("README.md");
        fs::create_dir_all(&quest.record).expect("the record made");
        fs::write(quest.record.join(LOCK), "{}").expect("a session holds the lock");
        let held = std::thread::spawn({
            let lock = quest.record.join(LOCK);
            move || {
                std::thread::sleep(LOCK_RETRY * 4);
                fs::remove_file(lock).expect("the session lets go");
            }
        });
        let written = quest
            .write(&readme, Some(b"cwd: \x01home\x01/src\n"), None)
            .expect("written once the session lets go");
        held.join().expect("the session ended");
        assert_eq!(
            written,
            seen(&quest.record.join("README.md")).expect("seen"),
            "the write answers the file as it was written"
        );
        assert_eq!(
            fs::read_to_string(quest.record.join("README.md")).expect("read"),
            "cwd: /home/jitsusama/src\n",
            "the record is written as this machine names its places"
        );
        assert!(!quest.record.join(LOCK).exists(), "the lock is let go");
        assert_eq!(
            quest.read(&readme).expect("read").as_deref(),
            Some(&b"cwd: \x01home\x01/src\n"[..]),
            "and read as it crosses"
        );
        quest.write(&readme, None, None).expect("deleted");
        assert_eq!(
            quest.read(&readme).expect("read"),
            None,
            "a deletion removes it"
        );
    }

    #[test]
    fn a_copy_beside_names_places_as_this_machine_does() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = Quest::new(dir.path().join("record"), PathBuf::from("/Users/jsama"));
        let at = quest
            .write_beside(
                &record("README.md"),
                "skiff",
                b"cwd: \x01home\x01/src\n",
                None,
            )
            .expect("written beside");
        assert_eq!(
            at.path, "README.md.from-skiff",
            "named for where it came from"
        );
        assert_eq!(
            fs::read_to_string(quest.record.join("README.md.from-skiff")).expect("read"),
            "cwd: /Users/jsama/src\n",
            "its places are this machine's, as the README's own would be"
        );
        let mark = b"\x01home\x01";
        quest
            .write_beside(&record("attachments/a.md"), "skiff", mark, None)
            .expect("an attachment written beside");
        assert_eq!(
            fs::read(quest.record.join("attachments/a.md.from-skiff")).expect("read"),
            mark,
            "what a record attaches crosses as it was, beside as anywhere"
        );
    }

    /// A quest in `dir` whose record links outside itself twice: its
    /// `attachments/away` to the folder answered beside it, and its
    /// `held.md` to that folder's own, which reads "held".
    fn linked_away(dir: &Path) -> (Quest, PathBuf) {
        let quest = Quest::new(dir.join("record"), PathBuf::from("/home/jitsusama"));
        let elsewhere = dir.join("elsewhere");
        fs::create_dir_all(quest.record.join("attachments")).expect("the record made");
        fs::create_dir_all(&elsewhere).expect("elsewhere made");
        fs::write(elsewhere.join("held.md"), "held\n").expect("written");
        std::os::unix::fs::symlink(&elsewhere, quest.record.join("attachments/away"))
            .expect("a folder linked");
        std::os::unix::fs::symlink(elsewhere.join("held.md"), quest.record.join("held.md"))
            .expect("a file linked");
        (quest, elsewhere)
    }

    #[test]
    fn nothing_is_written_through_a_link_in_the_record() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (quest, elsewhere) = linked_away(dir.path());

        for path in ["attachments/away/planted.md", "held.md"] {
            assert!(
                quest
                    .write(&record(path), Some(b"crossed\n"), None)
                    .is_err(),
                "{path}, reached through a link, is refused"
            );
        }
        assert!(
            quest
                .write(&record("attachments/away/held.md"), None, None)
                .is_err(),
            "and so is a deletion through a linked folder"
        );
        assert!(
            !elsewhere.join("planted.md").exists(),
            "so nothing lands elsewhere"
        );
        assert_eq!(
            fs::read_to_string(elsewhere.join("held.md")).expect("read"),
            "held\n",
            "nor is what a link leads to changed or removed"
        );
    }

    #[test]
    fn nothing_is_read_through_a_link_in_the_record() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (quest, elsewhere) = linked_away(dir.path());
        std::os::unix::fs::symlink(
            elsewhere.join("held.md"),
            quest.record.join("attachments/key.md"),
        )
        .expect("an attachment linked");

        for path in ["held.md", "attachments/key.md", "attachments/away/held.md"] {
            let shared = record(path);
            assert_eq!(
                quest.read(&shared).expect("read"),
                None,
                "{path} isn't read"
            );
            assert_eq!(
                quest.read_piece(&shared, 0).expect("read"),
                None,
                "nor a piece of {path}"
            );
            assert_eq!(quest.mode_of(&shared).expect("read"), None, "nor its mode");
            assert!(
                quest.seen_of(&shared).expect("read").is_none(),
                "nor its size and time"
            );
        }
    }

    #[test]
    fn a_file_is_written_at_its_mode_or_keeps_its_own() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = Quest::new(dir.path().join("record"), PathBuf::from("/home/jitsusama"));
        let secret = record("attachments/hub.env");
        quest
            .write(&secret, Some(b"one"), Some(0o600))
            .expect("written");
        assert_eq!(
            quest.mode_of(&secret).expect("read"),
            Some(0o600),
            "written at the mode given"
        );
        quest.write(&secret, Some(b"two"), None).expect("written");
        assert_eq!(
            quest.mode_of(&secret).expect("read"),
            Some(0o600),
            "and kept by a write that gives none"
        );
        quest
            .write(&secret, Some(b"three"), Some(0o755))
            .expect("written");
        assert_eq!(
            quest.mode_of(&secret).expect("read"),
            Some(0o755),
            "a mode is given whole, whatever the mask"
        );
    }
}
