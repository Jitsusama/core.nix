//! A large file crossing in pieces: each piece staged on this machine as it
//! comes, until the file is whole.
//!
//! A file larger than a piece crosses a piece to a frame, each asked for
//! once the one before it is staged, so the link's messages pass between
//! them rather than waiting behind the whole file. The staged pieces are
//! kept in mycelium's own folder, apart for each machine they come from and
//! named by the file and the content it is to hold, so two crossings of
//! different content never mix. A crossing a link left unfinished is
//! kept for that machine's next link, which asks the file on from where
//! it stopped if the machine still says the content it was staged under
//! ([`Pieces::left`]): a file that took longer to cross than its link
//! stood would otherwise never cross. It goes as a link to that machine
//! starts over a day from when it was last written to, or as the file
//! is asked again from its start, or sooner where the machine is a
//! worker and its staged files reach their bound
//! ([`Pieces::keep_only`]). Nothing else removes it, so what a machine
//! that links no more left stays. What is staged is this account's
//! alone, whatever mode the file is to land at ([`Pieces::alone`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The most of a file one frame carries, in bytes.
///
/// Small enough that every piece a turn asks for crosses well within the
/// time the asker waits on them, on the slowest link a machine keeps. On
/// 27 November the links to cloud machines through their provider's tunnel
/// carried 26 to 70 KB a second each. A turn of eight 1 MB pieces, about
/// 11 MB once written as base64, could never cross in the two minutes its
/// asker waits, so every turn lapsed and was asked again from the start,
/// and those files never arrived. Eight of these cross in under half a
/// minute at the slowest of those rates. An asker of any version takes a
/// piece of any length, asking next from where it ended.
pub const PIECE: u64 = 64 * 1024;

/// Where the pieces from one machine are staged.
#[derive(Debug, Clone)]
pub struct Pieces {
    folder: PathBuf,
}

/// What a piece staged leaves.
#[derive(Debug, PartialEq, Eq)]
pub enum Staged {
    /// More is to come, from this offset.
    More(u64),
    /// The file is whole, and this is what it holds.
    Whole(Vec<u8>),
    /// The piece doesn't follow what is staged, as when a crossing of the
    /// same content was begun again over it, so it is passed over.
    Astray,
}

impl Pieces {
    /// The pieces from machine `other`, kept in mycelium's folder `state`.
    #[must_use]
    pub fn from(state: &Path, other: &str) -> Self {
        Self {
            folder: state.join("pieces").join(other),
        }
    }

    /// Begins a crossing of file `key` of quest `id` under `hash`, where
    /// the other end is held to one a file: what was staged of the file
    /// under another hash goes, and the crossings of other files staged
    /// here are counted. The other end names the hash each piece is
    /// staged under, so without this one file could be staged under any
    /// number of them.
    pub fn begin(&self, id: &str, key: &str, hash: &str) -> io::Result<usize> {
        let path = self.staged_at(id, key, hash);
        let prefix = format!("{}-", Self::name_of(id, key));
        let mut others = 0;
        for entry in self.staged()? {
            if !entry.file_name().to_string_lossy().starts_with(&prefix) {
                others += 1;
            } else if entry.path() != path {
                remove(&entry.path())?;
            }
        }
        Ok(others)
    }

    /// Drops each crossing staged here of a file `asked` doesn't name
    /// ([`Self::name_of`]), answering how many went: what a crossing
    /// that ended unfinished left, which a link made again keeps for
    /// as long as [`Self::left`] is told to.
    pub fn keep_only(&self, asked: &BTreeSet<String>) -> io::Result<usize> {
        let mut dropped = 0;
        for entry in self.staged()? {
            if !asked.contains(&file_of(&entry)) {
                remove(&entry.path())?;
                dropped += 1;
            }
        }
        Ok(dropped)
    }

    /// The files with a crossing staged here, each by its name
    /// ([`Self::name_of`]).
    pub fn files(&self) -> io::Result<BTreeSet<String>> {
        Ok(self.staged()?.iter().map(file_of).collect())
    }

    /// Each crossing staged here, none where nothing was staged yet.
    fn staged(&self) -> io::Result<Vec<fs::DirEntry>> {
        match fs::read_dir(&self.folder) {
            Ok(entries) => entries.collect(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error),
        }
    }

    /// What an earlier link left staged here: the hash each file's
    /// pieces are staged under, by the file's name ([`Self::name_of`]).
    /// A crossing last written to more than `kept_for` from now goes
    /// instead, as does what isn't a file's under a hash, a folder
    /// among them: one whose machine never asks it on would otherwise
    /// stay for good. Each is judged on its own, so one that can't be
    /// removed is said and left, and costs the others nothing here:
    /// [`Self::keep_only`] and [`Self::begin`] still stop at one they
    /// can't remove.
    ///
    /// The folders are first set this account's alone
    /// ([`Self::alone`]), so a link's start shuts what an earlier build
    /// staged wider whether or not a piece of it ever comes again.
    pub fn left(&self, kept_for: Duration) -> io::Result<BTreeMap<String, String>> {
        self.alone()?;
        let mut left = BTreeMap::new();
        for entry in self.staged()? {
            let name = entry.file_name();
            let staged = name.to_string_lossy();
            match staged.rsplit_once('-') {
                Some((file, hash)) if is_hash(hash) && fresh(&entry, kept_for) => {
                    left.insert(file.to_owned(), hash.to_owned());
                }
                _ => {
                    if let Err(error) = cleared(&entry) {
                        said!(
                            "couldn't remove {}, which an earlier link left staged: {error}",
                            entry.path().display()
                        );
                    }
                }
            }
        }
        Ok(left)
    }

    /// What an earlier link to `other` left staged here
    /// ([`Self::left`]), and nothing where that can't be read, which
    /// the log is told: unread, none is known to be staged, so each
    /// is asked from its start, which drops what was staged of it.
    #[must_use]
    pub fn left_or_none(&self, kept_for: Duration, other: &str) -> BTreeMap<String, String> {
        self.left(kept_for).unwrap_or_else(|error| {
            said!("couldn't read what an earlier link to {other} left staged: {error}");
            BTreeMap::new()
        })
    }

    /// How much of file `key` of quest `id` is staged here under `hash`,
    /// or none where no crossing of it under that hash is.
    #[must_use]
    pub fn staged_to(&self, id: &str, key: &str, hash: &str) -> Option<u64> {
        if !is_hash(hash) {
            return None;
        }
        fs::metadata(self.staged_at(id, key, hash))
            .ok()
            .filter(fs::Metadata::is_file)
            .map(|staged| staged.len())
    }

    /// Stages `body`, the piece at `at` of file `key` of quest `id`, which
    /// is to hold `len` bytes whose hash is `hash`.
    pub fn stage(
        &self,
        id: &str,
        key: &str,
        hash: &str,
        at: u64,
        len: u64,
        body: &[u8],
    ) -> io::Result<Staged> {
        // A hash names the staged file, so one that isn't a hash as this
        // machine writes them stages nothing.
        if !is_hash(hash) {
            return Ok(Staged::Astray);
        }
        // What is staged is its owner's alone, whatever mode the file
        // is to land at: made so, and set so where an earlier build
        // made it wider, before a byte of this piece is written.
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.folder)?;
        self.alone()?;
        let path = self.staged_at(id, key, hash);
        let mut file = if at == 0 {
            // One standing keeps its mode when opened, so it goes first.
            remove(&path)?;
            let mut made = fs::OpenOptions::new();
            made.write(true).create(true).truncate(true).mode(0o600);
            made.open(&path)?
        } else {
            match fs::OpenOptions::new().append(true).open(&path) {
                Ok(file) if file.metadata()?.len() == at => {
                    file.set_permissions(fs::Permissions::from_mode(0o600))?;
                    file
                }
                Ok(_) => return Ok(Staged::Astray),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    return Ok(Staged::Astray);
                }
                Err(error) => return Err(error),
            }
        };
        file.write_all(body)?;
        drop(file);
        let next = at + u64::try_from(body.len()).unwrap_or(u64::MAX);
        if next < len && !body.is_empty() {
            return Ok(Staged::More(next));
        }
        let whole = fs::read(&path)?;
        fs::remove_file(&path)?;
        Ok(Staged::Whole(whole))
    }

    /// Sets the folder these pieces are staged in, and the one above it
    /// that holds every machine's, to this account's alone, each where
    /// it stands. The one above goes first: shut, it shuts the folders
    /// under it of every machine, those that link no more among them,
    /// which nothing else here would ever reach. An earlier build made
    /// both at the mode its umask left.
    fn alone(&self) -> io::Result<()> {
        let folders = [self.folder.parent(), Some(self.folder.as_path())];
        for folder in folders.into_iter().flatten() {
            match fs::set_permissions(folder, fs::Permissions::from_mode(0o700)) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        Ok(())
    }

    /// Whether a crossing of file `key` of quest `id` is staged here under
    /// `hash`, begun and not yet whole.
    #[must_use]
    pub fn crossing(&self, id: &str, key: &str, hash: &str) -> bool {
        is_hash(hash) && self.staged_at(id, key, hash).is_file()
    }

    /// Whether a crossing of file `key` of quest `id` is staged here under
    /// a hash other than `hash`: pieces of what the file was before it
    /// changed, which the pieces of what it is now never follow.
    #[must_use]
    pub fn crossing_another(&self, id: &str, key: &str, hash: Option<&str>) -> bool {
        let prefix = format!("{}-", Self::name_of(id, key));
        let live = hash.map(|hash| format!("{prefix}{hash}"));
        fs::read_dir(&self.folder).is_ok_and(|entries| {
            entries.flatten().any(|entry| {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                name.starts_with(&prefix) && live.as_deref() != Some(&*name)
            })
        })
    }

    /// Drops every crossing of file `key` of quest `id` staged here, under
    /// any hash, as one begun again from its start leaves none it was
    /// before to be taken for the live one.
    pub fn drop_crossings(&self, id: &str, key: &str) -> io::Result<()> {
        let prefix = format!("{}-", Self::name_of(id, key));
        let entries = match fs::read_dir(&self.folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        for entry in entries {
            let entry = entry?;
            if entry.file_name().to_string_lossy().starts_with(&prefix) {
                match fs::remove_file(entry.path()) {
                    Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Where the pieces of file `key` of quest `id` under `hash` are staged.
    fn staged_at(&self, id: &str, key: &str, hash: &str) -> PathBuf {
        self.folder
            .join(format!("{}-{hash}", Self::name_of(id, key)))
    }

    /// What names the staged pieces of file `key` of quest `id`, under
    /// whatever hash.
    #[must_use]
    pub fn name_of(id: &str, key: &str) -> String {
        blake3::hash(format!("{id}/{key}").as_bytes())
            .to_hex()
            .to_string()
    }
}

/// The name of the file a staged crossing is of ([`Pieces::name_of`]):
/// its own name up to the hash it is staged under.
fn file_of(entry: &fs::DirEntry) -> String {
    let name = entry.file_name();
    let name = name.to_string_lossy();
    name.rsplit_once('-')
        .map_or(&*name, |(file, _)| file)
        .to_owned()
}

/// Whether the staged `entry` is a file last written to within
/// `kept_for` of now. One dated ahead of now was staged before a clock
/// was set back, and is as fresh as one dated as far behind: past
/// `kept_for` ahead, it would else stay until the clock came to it.
fn fresh(entry: &fs::DirEntry, kept_for: Duration) -> bool {
    let written = entry
        .metadata()
        .ok()
        .filter(fs::Metadata::is_file)
        .and_then(|staged| staged.modified().ok());
    written.is_some_and(|written| {
        let from_now = written.elapsed().unwrap_or_else(|ahead| ahead.duration());
        from_now <= kept_for
    })
}

/// Removes the staged `entry`, a folder with all it holds, one gone
/// already being removed.
fn cleared(entry: &fs::DirEntry) -> io::Result<()> {
    let path = entry.path();
    let removed = if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
        fs::remove_dir_all(&path)
    } else {
        fs::remove_file(&path)
    };
    match removed {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Removes the staged file at `path`, one gone already being removed.
fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Whether `hash` is one as this machine writes them: 64 lowercase hex
/// digits, and so nothing a path could be made of, nor a name too long.
#[must_use]
pub fn is_hash(hash: &str) -> bool {
    hash.len() == 64
        && hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// The piece of `bytes` at `at`, and none past their end.
#[must_use]
pub fn piece_of(bytes: &[u8], at: u64) -> &[u8] {
    let start = usize::try_from(at).unwrap_or(usize::MAX).min(bytes.len());
    let end = start
        .saturating_add(usize::try_from(PIECE).unwrap_or(usize::MAX))
        .min(bytes.len());
    &bytes[start..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUEST: &str = "QEST-20261013-4UHC5Q";
    const KEY: &str = "scratch/bench/run.bin";
    // A hash as this machine writes them, 64 lowercase hex digits.
    const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn pieces_staged_in_turn_make_the_file_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let pieces = Pieces::from(dir.path(), "kestrel");
        let size = usize::try_from(2 * PIECE).expect("a size") + 7;
        let bytes: Vec<u8> = (0..=u8::MAX).cycle().take(size).collect();
        let len = u64::try_from(bytes.len()).expect("a length");
        let mut at = 0;
        let whole = loop {
            match pieces
                .stage(QUEST, KEY, HASH, at, len, piece_of(&bytes, at))
                .expect("staged")
            {
                Staged::More(next) => at = next,
                Staged::Whole(whole) => break whole,
                Staged::Astray => panic!("a piece in turn went astray at {at}"),
            }
        };
        assert_eq!(at, 2 * PIECE, "three pieces, the last one short");
        assert!(whole == bytes, "the file is whole as it was sent");
        assert_eq!(
            fs::read_dir(dir.path().join("pieces/kestrel"))
                .expect("the folder")
                .count(),
            0,
            "and nothing is left staged"
        );
    }

    // An end built before pieces shrank sends them 1 MiB long, and this
    // end takes each and asks next from where it ends, so the sender alone
    // sets the size and ends of both builds share files.
    #[test]
    fn pieces_of_another_length_make_the_file_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let pieces = Pieces::from(dir.path(), "kestrel");
        let old = 1024 * 1024;
        let bytes: Vec<u8> = (0..=u8::MAX).cycle().take(2 * old + 7).collect();
        let len = u64::try_from(bytes.len()).expect("a length");
        let mut asked = Vec::new();
        let mut at = 0;
        let whole = loop {
            asked.push(at);
            let start = usize::try_from(at).expect("an offset");
            let body = &bytes[start..(start + old).min(bytes.len())];
            match pieces
                .stage(QUEST, KEY, HASH, at, len, body)
                .expect("staged")
            {
                Staged::More(next) => at = next,
                Staged::Whole(whole) => break whole,
                Staged::Astray => panic!("a longer piece went astray at {at}"),
            }
        };
        assert_eq!(
            asked,
            [0, 1 << 20, 2 << 20],
            "each asked from where the last ended"
        );
        assert!(whole == bytes, "the file is whole as it was sent");
    }

    #[test]
    fn a_piece_out_of_turn_is_passed_over() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let pieces = Pieces::from(dir.path(), "kestrel");
        let piece = vec![1; usize::try_from(PIECE).expect("a size")];
        assert_eq!(
            pieces
                .stage(QUEST, KEY, HASH, PIECE, 3 * PIECE, &piece)
                .expect("staged"),
            Staged::Astray,
            "nothing begun, so a later piece has nothing to follow"
        );
        pieces
            .stage(QUEST, KEY, HASH, 0, 3 * PIECE, &piece)
            .expect("staged");
        assert_eq!(
            pieces
                .stage(QUEST, KEY, HASH, 2 * PIECE, 3 * PIECE, &piece)
                .expect("staged"),
            Staged::Astray,
            "a piece skipping one is passed over"
        );
    }

    // A hash the other end says names the staged file, so one that isn't
    // a hash, as one making a path or one too long for a file's name, is
    // passed over before it names one.
    #[test]
    fn a_piece_under_what_isnt_a_hash_is_passed_over() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let pieces = Pieces::from(dir.path(), "kestrel");
        let piece = vec![1; usize::try_from(PIECE).expect("a size")];
        let (long, longer) = ("a".repeat(65), "a".repeat(300));
        // As long as a hash, but not lowercase hex.
        let (upper, unhex) = ("A".repeat(64), "g".repeat(64));
        let climbing = format!("/../{}", "a".repeat(60));
        let cases = ["/../../escaped", "", "ABC", &long, &longer];
        for hash in cases
            .into_iter()
            .chain([upper.as_str(), unhex.as_str(), climbing.as_str()])
        {
            let staged = pieces.stage(QUEST, KEY, hash, 0, 3 * PIECE, &piece);
            assert!(
                matches!(staged, Ok(Staged::Astray)),
                "{hash:?} isn't a hash: {staged:?}"
            );
        }
        assert!(
            !dir.path().join("pieces/kestrel").exists(),
            "and nothing is staged"
        );
    }

    /// The mode `path` stands at.
    fn mode(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt as _;

        let found = fs::metadata(path).expect("it is there");
        found.permissions().mode() & 0o777
    }

    /// A piece's worth of `byte`.
    fn piece_of_byte(byte: u8) -> Vec<u8> {
        vec![byte; usize::try_from(PIECE).expect("a size")]
    }

    /// Kestrel's pieces under `state` as a build before this one left
    /// them under a umask of 022, a first piece of a file staged: the
    /// folder of every machine's pieces, kestrel's own and the file,
    /// each set to its mode here, so what is asked of them after holds
    /// whatever umask the test runs under.
    fn left_wide(state: &Path) -> (Pieces, [PathBuf; 3]) {
        use std::os::unix::fs::PermissionsExt as _;

        let pieces = Pieces::from(state, "kestrel");
        let folder = state.join("pieces/kestrel");
        let staged = pieces.staged_at(QUEST, KEY, HASH);
        fs::create_dir_all(&folder).expect("the folder");
        fs::write(&staged, piece_of_byte(1)).expect("written");
        let wide = [
            (state.join("pieces"), 0o755),
            (folder, 0o755),
            (staged, 0o644),
        ];
        let paths = wide.map(|(path, mode)| {
            fs::set_permissions(&path, fs::Permissions::from_mode(mode)).expect("its mode is set");
            path
        });
        (pieces, paths)
    }

    // Council 000114: a file private where it was written sat staged
    // here at the umask's mode, in a folder at the umask's, read by any
    // account of this machine for as long as it took to cross, and for
    // up to a day after where its link dropped. A file lands at its
    // mode, made so before it is written; staged, it had no such care.
    #[test]
    fn what_is_staged_is_its_owners_alone() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (pieces, wide) = left_wide(dir.path());
        let piece = piece_of_byte(7);

        let staged = pieces.stage(QUEST, KEY, HASH, 0, 3 * PIECE, &piece);
        assert_eq!(staged.expect("staged"), Staged::More(PIECE));
        assert_eq!(
            wide.each_ref().map(|path| mode(path)),
            [0o700, 0o700, 0o600],
            "a first piece leaves both folders and the file their owner's alone"
        );
        let held = fs::read(&wide[2]).expect("read");
        assert!(held == piece, "the file holding that piece alone");

        // Where nothing stood, the folders and the file are made so.
        // Only this leg leans on the umask: under one of 077 the state
        // folder and the file come out so whatever mode is asked.
        let anew = dir.path().join("anew");
        let fresh = Pieces::from(&anew, "kestrel");
        let staged = fresh.stage(QUEST, KEY, HASH, 0, 3 * PIECE, &piece);
        assert_eq!(staged.expect("staged"), Staged::More(PIECE));
        let paths = [
            anew.clone(),
            anew.join("pieces"),
            anew.join("pieces/kestrel"),
            fresh.staged_at(QUEST, KEY, HASH),
        ];
        assert_eq!(
            paths.map(|path| mode(&path)),
            [0o700, 0o700, 0o700, 0o600],
            "made anew, each is its owner's alone"
        );
    }

    // Council 000117: a file left staged is asked on where it ended,
    // so a piece that follows is the first this build stages of what
    // an earlier one left wide, and nothing held it to shut the
    // folders as well as the file.
    #[test]
    fn a_piece_that_follows_shuts_what_an_earlier_build_left_wide() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (pieces, wide) = left_wide(dir.path());

        let staged = pieces.stage(QUEST, KEY, HASH, PIECE, 3 * PIECE, &piece_of_byte(7));
        assert_eq!(staged.expect("staged"), Staged::More(2 * PIECE));
        assert_eq!(
            wide.each_ref().map(|path| mode(path)),
            [0o700, 0o700, 0o600],
            "both folders and the file are their owner's alone"
        );
    }

    // Council 000117: what an earlier build staged of a machine that
    // links no more has no piece to come, so nothing staged ever shut
    // it: the folder above, which every machine's is under, stayed as
    // wide as it was made. Any link's start shuts it.
    #[test]
    fn a_links_start_shuts_the_folders_an_earlier_build_left_wide() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (pieces, wide) = left_wide(dir.path());

        let left = pieces.left(Duration::from_secs(86_400)).expect("looked");
        assert_eq!(left.len(), 1, "what was left staged is kept");
        assert_eq!(
            [mode(&wide[0]), mode(&wide[1])],
            [0o700, 0o700],
            "with both folders their owner's alone"
        );

        // Where nothing was ever staged there is nothing to shut, and
        // a link's start makes nothing.
        let anew = dir.path().join("anew");
        let none = Pieces::from(&anew, "kestrel").left(Duration::from_secs(86_400));
        assert!(none.expect("looked").is_empty(), "nothing was left");
        assert!(!anew.exists(), "and nothing is made");
    }
}
