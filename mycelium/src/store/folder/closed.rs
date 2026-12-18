//! A folder other accounts may write in, closed by one of this account's
//! alone. There a file's name and words say nothing of who put it there:
//! an account that may write in the folder can lay a file under any
//! name, or take one of this account's out of the way and put it back
//! once it says something else. So each file this account writes there
//! is written again as a copy, under the same name, in a folder of its
//! own, and the copy is what it reads back: what stands in the shared
//! folder under a name it keeps a copy of is never read. A file there
//! stays a plain file of one name, as every end of the mesh takes one,
//! so an end that keeps no copies reads and writes the folder as before.
//!
//! A file with no copy is taken only where it is a plain file of one
//! name, this account's own, and bears the mark of its kind, which
//! whoever closes the folder says: one an end that keeps no copies
//! wrote still reads, and another account's never does. That leaves an
//! account that may write such a file in place, or give it another
//! name the mark allows, able to: it closes once no end writes without
//! a copy. Whoever closes a folder may judge a file by more than its
//! mark, reading it as it stands ([`Folder::stands_within`]) and keeping a
//! copy of what it takes ([`Folder::keep`]); nothing here vouches for
//! a file read so.
//!
//! Whoever closes a folder may have the names of its copies kept in
//! memory ([`Folder::named_by`]): each copy written or taken away
//! through the folder is then told to what keeps them, and a listing
//! reads them from there where they stand ([`Copied`]).

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Seek};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use rustix::fs::{AtFlags, Mode, RenameFlags};
use rustix::io::Errno;

use super::copied::{Copied, STAGED};
use super::retimed::retime;
use super::{Folder, Kind, whole, wide};

/// What closes a folder other accounts may write in.
#[derive(Debug)]
pub(super) struct Closing {
    /// The folder of this account's alone that keeps a copy of each
    /// file it writes there.
    own: Arc<Folder>,
    /// Whether a file with no copy, of the name and words given, bears
    /// the mark of the kind the folder holds.
    marked: fn(&str, &[u8]) -> bool,
    /// Whether a file of this account's that another account may
    /// write in place is taken as another's: only once no end here
    /// writes one so, which whoever closes the folder says.
    strict: bool,
    /// What keeps the names of the copies in memory, where whoever
    /// closes the folder has them kept.
    names: Option<Arc<Copied>>,
}

/// That a file in a closed folder is none this account vouches for.
#[derive(Debug)]
struct Laid(String);

impl std::fmt::Display for Laid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:?} is no file of this node's account's alone to write that says what its kind does",
            self.0
        )
    }
}

impl std::error::Error for Laid {}

/// That the file `name` in a closed folder is none this account
/// vouches for: refused as one it may not open is.
fn laid(name: &str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, Laid(name.to_owned()))
}

/// That the copy of `name` couldn't be written among this account's
/// own, for `error`: told as the copy's, never as the shared folder's.
fn uncopied(name: &str, error: &io::Error) -> io::Error {
    let why = format!("this node's own copy of {name} couldn't be written: {error}");
    io::Error::new(error.kind(), why)
}

/// Whether `bytes` read as a record at all, whatever it says.
fn record(bytes: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(bytes).is_ok()
}

/// Whether a file or folder of the owner and mode given is this
/// account's. A test runs as one account, so in a test's build one
/// any may execute or search, which nothing the mesh keeps here is,
/// is taken as the next account's: the comparison that turns
/// another's away is then the one a test meets.
fn this_accounts(owner: u32, mode: u64) -> bool {
    let anothers = cfg!(test) && mode & 0o001 != 0;
    owner.wrapping_add(u32::from(anothers)) == rustix::process::geteuid().as_raw()
}

impl Folder {
    /// The folder at `path`, made if it is missing, for this account
    /// alone: another account's is refused, since what it holds is
    /// taken as this account's own word, and one of this account's
    /// made before with more than its own bits is given its own alone,
    /// so no other account reads or lists what it keeps.
    pub fn own_at(path: &Path) -> io::Result<Self> {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path)?;
        let folder = Self::open(path, &[])?;
        let found = rustix::fs::fstat(&folder.0)?;
        if !this_accounts(found.st_uid, wide(found.st_mode)) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} isn't this account's own", path.display()),
            ));
        }
        if Mode::from_raw_mode(found.st_mode).intersects(Mode::RWXG | Mode::RWXO) {
            rustix::fs::fchmod(&folder.0, Mode::RWXU)?;
        }
        Ok(folder)
    }

    /// This folder, closed by `own`, a folder of this account's alone
    /// ([`Self::own_at`]): each file written here is written there
    /// too and read back from there, and a file with no copy there
    /// is read, touched and taken away only where it is this
    /// account's and `marked`, given its name and what it holds, says
    /// it bears the mark of the kind this folder holds. Anything else
    /// of a name is refused as a file this account may not open is.
    #[must_use]
    pub fn closed_by(self, own: Arc<Self>, marked: fn(&str, &[u8]) -> bool) -> Self {
        let closing = Closing {
            own,
            marked,
            strict: false,
            names: None,
        };
        Self(self.0, Some(closing))
    }

    /// This closed folder, with the names of its copies kept by
    /// `names` where any is given: each copy written or taken away
    /// through it is told there, and its copies are named from there
    /// while what is kept stands ([`Self::copies_held`]). One that
    /// nothing closes is left as it is.
    #[must_use]
    pub fn named_by(self, names: Option<Arc<Copied>>) -> Self {
        let closing = self.1.map(|closing| Closing { names, ..closing });
        Self(self.0, closing)
    }

    /// This closed folder, at its strictest where `strict`: a file of
    /// this account's that another account may write in place is
    /// then refused as another's is. An end that keeps no copies
    /// writes such a file, so it is asked only where none answers.
    /// One that nothing closes is left as it is.
    #[must_use]
    pub fn strictest(self, strict: bool) -> Self {
        let closing = self.1.map(|closing| Closing { strict, ..closing });
        Self(self.0, closing)
    }

    /// The folder `name` in this one, closed as this one is.
    pub fn folder_closed(&self, name: &str) -> io::Result<Self> {
        let folder = self.folder(name)?;
        Ok(match &self.1 {
            Some(closing) => folder
                .closed_by(Arc::clone(&closing.own), closing.marked)
                .strictest(closing.strict)
                .named_by(closing.names.clone()),
            None => folder,
        })
    }

    /// Whether a folder of this account's alone closes this one.
    pub const fn closed(&self) -> bool {
        self.1.is_some()
    }

    /// Whether `error` refused a file in a closed folder as none this
    /// account vouches for.
    pub fn laid(error: &io::Error) -> bool {
        matches!(error.get_ref(), Some(inner) if inner.is::<Laid>())
    }

    /// The folder that keeps this one's copies, where it is closed.
    pub(super) fn copied(&self) -> Option<&Self> {
        self.1.as_ref().map(|closing| &*closing.own)
    }

    /// The name of each file written here that a copy is kept of, as
    /// their folder lists them now; none where nothing closes the
    /// folder. A write left staged is none.
    pub fn copies(&self) -> io::Result<Vec<String>> {
        let Some(own) = self.copied() else {
            return Ok(Vec::new());
        };
        let copies = own.names()?.into_iter();
        Ok(copies
            .filter(|(name, kind)| *kind == Kind::File && !name.ends_with(STAGED))
            .map(|(name, _)| name)
            .collect())
    }

    /// Those names ([`Self::copies`]), from what is kept of them in
    /// memory where that stands, and else listed, which is then kept
    /// where a watch hears the copies' folder ([`Copied::names`]).
    pub fn copies_held(&self) -> io::Result<Arc<BTreeSet<String>>> {
        let names = self.1.as_ref().and_then(|closing| closing.names.as_ref());
        match names {
            Some(names) => names.names(tokio::time::Instant::now(), || self.copies()),
            None => Ok(Arc::new(self.copies()?.into_iter().collect())),
        }
    }

    /// Tells what keeps the names of the copies, where anything
    /// does, that the copy of `name` was written or taken away, by
    /// whether one stands now.
    pub(super) fn told(&self, name: &str) {
        if let Some(closing) = &self.1
            && let Some(names) = &closing.names
        {
            names.tells(name, || closing.own.holds(name));
        }
    }

    /// What the copy kept of `name` holds, whatever stands here under
    /// the name; none where no copy is kept.
    pub fn kept(&self, name: &str) -> io::Result<Option<Vec<u8>>> {
        self.copied().map_or(Ok(None), |own| own.read(name))
    }

    /// Keeps `bytes` as the copy of `name`, and nothing else: what
    /// stands here under the name is left as it is. So a file taken
    /// once, as whoever closed the folder judged it, is read from
    /// then on as it was that once. It says whether it kept them: not
    /// where a copy stands already, which is left as it is, since a
    /// copy written with its file ([`Self::write_copied`]) is this
    /// account's own word and goes before any it judged. Nothing is
    /// kept where no folder closes this one.
    pub fn keep(&self, name: &str, bytes: &[u8]) -> io::Result<bool> {
        self.keep_by(name, bytes, false)
    }

    /// Keeps a copy as [`Self::keep`] does on a file system that
    /// renames nothing without replacing, for a test, which runs on
    /// one that does.
    #[cfg(test)]
    pub fn keep_by_link(&self, name: &str, bytes: &[u8]) -> io::Result<bool> {
        self.keep_by(name, bytes, true)
    }

    /// Keeps a copy as [`Self::keep`] says, `linked` where the file
    /// system is taken to rename nothing without replacing.
    fn keep_by(&self, name: &str, bytes: &[u8], linked: bool) -> io::Result<bool> {
        let Some(own) = self.copied() else {
            return Ok(false);
        };
        let staged = own.staged(name, bytes)?;
        let (from, named) = (staged.as_str(), &own.0);
        let renamed = if linked {
            Err(Errno::NOSYS)
        } else {
            rustix::fs::renameat_with(named, from, named, name, RenameFlags::NOREPLACE)
        };
        // A file system that renames nothing without replacing is
        // asked for a second name instead, which none gives where one
        // stands. Until the staged name is let go the copy has two
        // names and reads as none, as it does for good where the
        // writer dies between the two: so a write left staged goes
        // within hours ([`Self::copies`] passes over it meanwhile).
        let placed = match renamed {
            Err(Errno::INVAL | Errno::NOSYS | Errno::NOTSUP) => {
                rustix::fs::linkat(named, from, named, name, AtFlags::empty())
            }
            placed => placed,
        };
        // Renamed, the staged name is gone already.
        own.unstaged(&staged);
        self.told(name);
        match placed {
            Ok(()) => Ok(true),
            Err(Errno::EXIST) => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    /// Hands `each` every plain file of one name standing in this very
    /// folder, by its name, and says how many it couldn't open for a
    /// fault that says nothing of what they are. What is no plain file
    /// of one name is passed over: this account vouches for none.
    fn each_standing(&self, mut each: impl FnMut(&str, fs::File)) -> io::Result<usize> {
        let mut unopened = 0;
        for entry in rustix::fs::Dir::read_from(&self.0)? {
            let entry = entry?;
            let Ok(name) = entry.file_name().to_str() else {
                continue;
            };
            // Opened as a file is read here: never through a link.
            match self.opened(name) {
                Ok(Some(file)) => each(name, file),
                Ok(None) => {}
                Err(error) if error.kind() == io::ErrorKind::InvalidData => {}
                Err(_) => unopened += 1,
            }
        }
        Ok(unopened)
    }

    /// Takes the group's and every other account's leave to write from
    /// each plain file of this account's standing in this very folder
    /// that bears the folder's mark under the name it stands by, and
    /// says how many it took it from and how many it couldn't, one it
    /// couldn't open or read among them. For the files an end from
    /// before the folder was closed wrote and writes again in place,
    /// once: from then on a file of this account's that another may
    /// write in place is none it vouches for ([`Self::vouched`]), and
    /// those would read as none. One that bears no such mark, or reads
    /// as no record at all, is left as it is, so none is given a name
    /// or words it could bear only later. Nothing where no folder
    /// closes this one.
    pub fn tightens(&self) -> io::Result<(usize, usize)> {
        let Some(closing) = &self.1 else {
            return Ok((0, 0));
        };
        let loose = Mode::WGRP | Mode::WOTH;
        let (mut taken, mut left) = (0, 0);
        let unopened = self.each_standing(|name, file| {
            let Ok(found) = rustix::fs::fstat(&file) else {
                left += 1;
                return;
            };
            let mode = Mode::from_raw_mode(found.st_mode);
            if !this_accounts(found.st_uid, wide(found.st_mode)) || !mode.intersects(loose) {
                return;
            }
            match whole(&file, name) {
                Ok(bytes) if (closing.marked)(name, &bytes) && record(&bytes) => {}
                Ok(_) => return,
                Err(error) if error.kind() == io::ErrorKind::InvalidData => return,
                Err(_) => {
                    left += 1;
                    return;
                }
            }
            match rustix::fs::fchmod(&file, mode.difference(loose)) {
                Ok(()) => taken += 1,
                Err(_) => left += 1,
            }
        })?;
        Ok((taken, left + unopened))
    }

    /// Keeps a copy of what each plain file standing in this very
    /// folder holds, this account's where `ours` and every other
    /// account's where not, where no copy is kept of its name, it
    /// bears the folder's mark under that name and `taken` says so of
    /// the name; and says how many it kept and how many it couldn't,
    /// one it couldn't open or read among them, and another account's
    /// that holds more than `most` bytes. For the files a folder held
    /// before it was closed, once: each is read from then on as it
    /// stood then, whatever is written to it since, through a name or
    /// through what was held open. Nothing where no folder closes
    /// this one.
    pub fn takes(
        &self,
        ours: bool,
        most: u64,
        taken: impl Fn(&str) -> bool,
    ) -> io::Result<(usize, usize)> {
        let Some(closing) = &self.1 else {
            return Ok((0, 0));
        };
        let (mut kept, mut left) = (0, 0);
        let unopened = self.each_standing(|name, file| {
            if !taken(name) {
                return;
            }
            let Ok(found) = rustix::fs::fstat(&file) else {
                left += 1;
                return;
            };
            if this_accounts(found.st_uid, wide(found.st_mode)) != ours {
                return;
            }
            if !ours && u64::try_from(found.st_size).is_ok_and(|holds| holds > most) {
                left += 1;
                return;
            }
            let bytes = match (self.kept(name), whole(&file, name)) {
                (Ok(None), Ok(bytes)) => bytes,
                (Ok(Some(_)), _) => return,
                (_, Err(error)) if error.kind() == io::ErrorKind::InvalidData => return,
                _ => {
                    left += 1;
                    return;
                }
            };
            if !(closing.marked)(name, &bytes) {
                return;
            }
            match self.keep(name, &bytes) {
                Ok(true) => kept += 1,
                Ok(false) => {}
                Err(_) => left += 1,
            }
        })?;
        Ok((kept, left + unopened))
    }

    /// Lets go the copy kept of `name`, leaving what stands here under
    /// the name as it is: for a copy that reads as none of its kind,
    /// as one cut short as it was written does.
    pub fn unkeep(&self, name: &str) -> io::Result<()> {
        let gone = self.copied().map_or(Ok(()), |own| own.remove(name));
        self.told(name);
        gone
    }

    /// What the plain file `name` standing in this very folder holds,
    /// whoever's it is and whatever copy is kept of the name, where it
    /// holds no more than `most` bytes; none where no file is there.
    /// For whoever closed the folder to judge a file by more than its
    /// kind's mark: it vouches for nothing. One that holds more is
    /// refused unread, as a file too large is, so what another account
    /// lays costs no more to turn away than to open.
    pub fn stands_within(&self, name: &str, most: usize) -> io::Result<Option<Vec<u8>>> {
        let Some(file) = self.opened(name)? else {
            return Ok(None);
        };
        let most = u64::try_from(most).unwrap_or(u64::MAX);
        if file.metadata()?.len() > most {
            let why = format!("{name:?} holds more than {most} bytes");
            return Err(io::Error::new(io::ErrorKind::FileTooLarge, why));
        }
        whole(file, name).map(Some)
    }

    /// `names`, what stands in this very folder, with each copy
    /// kept: a plain file of its name, whatever stands here under it
    /// or doesn't. Of the copies nothing stands here under, only
    /// those `wanted` says are named.
    pub(super) fn with_copies(
        &self,
        mut names: Vec<(String, Kind)>,
        wanted: impl Fn(&str) -> bool,
    ) -> io::Result<Vec<(String, Kind)>> {
        if !self.closed() {
            return Ok(names);
        }
        let copies = self.copies_held()?;
        let mut standing = BTreeSet::new();
        for (name, kind) in &mut names {
            if let Some(copy) = copies.get(name.as_str()) {
                *kind = Kind::File;
                standing.insert(copy);
            }
        }
        let unseen = (copies.iter()).filter(|copy| !standing.contains(copy) && wanted(copy));
        names.extend(unseen.map(|copy| (copy.clone(), Kind::File)));
        Ok(names)
    }

    /// Each name in this folder and what it is, as [`Self::names`]
    /// gives them, but for the copies nothing stands here under: of
    /// those, only each `wanted` says is named, so a reader that
    /// takes few of them is handed few.
    pub fn names_where(&self, wanted: impl Fn(&str) -> bool) -> io::Result<Vec<(String, Kind)>> {
        self.with_copies(self.standing()?, wanted)
    }

    /// Writes `bytes` as `name` in this closed folder and as its copy
    /// in `own`. Both are staged before either is placed, so a want of
    /// room or of descriptors in either folder fails the write with
    /// nothing replaced. The copy is placed first: whoever is told of
    /// the file placed here then reads the copy that goes with it,
    /// never the one before. A copy standing that can't be opened to
    /// be put back fails the write the same way, nothing placed: read
    /// as none standing, it would be let go. Where the file here
    /// can't be placed, the
    /// copy is put back as it stood, or let go where none stood, so
    /// none stands for words this account was told it didn't write,
    /// and the words before, which it was told it wrote, read still:
    /// whoever puts a folder under the name takes no copy away.
    pub(super) fn write_copied(&self, own: &Self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let copy = own
            .staged(name, bytes)
            .map_err(|error| uncopied(name, &error))?;
        let staged = self
            .staged(name, bytes)
            .inspect_err(|_| own.unstaged(&copy))?;
        // The copy as it stands, held open to be put back, with the
        // new one placed over it.
        let replaced = own
            .opened(name)
            .inspect_err(|_| own.unstaged(&copy))
            .and_then(|before| own.placed(&copy, name).map(|()| before));
        let before = match replaced {
            Ok(before) => before,
            Err(error) => {
                self.unstaged(&staged);
                return Err(uncopied(name, &error));
            }
        };
        let placed = self.placed(&staged, name);
        if placed.is_err() {
            own.put_back(name, before);
        }
        self.told(name);
        placed
    }

    /// Puts `before`, the file `name` in this folder as it stood, back
    /// with the time it bore, the words written over it having failed;
    /// or takes the file away, where none stood or it can't be put
    /// back.
    fn put_back(&self, name: &str, before: Option<fs::File>) {
        let back = before.and_then(|file| {
            let at = file.metadata().and_then(|found| found.modified()).ok()?;
            let bytes = whole(&file, name).ok()?;
            self.write_whole(name, &bytes).ok()?;
            let _ = self.touch(name, at);
            Some(())
        });
        if back.is_none() {
            let _ = self.remove(name);
        }
    }

    /// The plain file `name` in this closed folder that no copy is
    /// kept of, and what it holds, read once, where this account
    /// vouches for it: it is this account's, one no other account
    /// may write in place where the folder is closed at its
    /// strictest, and bears its kind's mark. None where no
    /// file is there; any other file of the name
    /// is refused ([`laid`]), and another account's before it is
    /// opened, whatever else it is. One of this account's that is no
    /// plain file of one name, or holds more than any file here does,
    /// is refused the same: another account that may write here can
    /// give one a second name or write on to its end.
    pub(super) fn vouched(&self, name: &str) -> io::Result<Option<(fs::File, Vec<u8>)>> {
        let Some(closing) = &self.1 else {
            return Ok(None);
        };
        match rustix::fs::statat(&self.0, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(found) if !this_accounts(found.st_uid, wide(found.st_mode)) => {
                return Err(laid(name));
            }
            Ok(_) => {}
            Err(Errno::NOENT) => return Ok(None),
            Err(error) => return Err(error.into()),
        }
        // What it is, not what couldn't be done with it, is laid.
        let as_laid = |error: io::Error| match error.kind() {
            io::ErrorKind::InvalidData => laid(name),
            _ => error,
        };
        let Some(mut file) = self.opened(name).map_err(as_laid)? else {
            return Ok(None);
        };
        let found = file.metadata()?;
        if !this_accounts(found.uid(), found.mode().into()) {
            return Err(laid(name));
        }
        // One another account may write in place says nothing of who
        // wrote its words: this account's file, written before, may
        // have been given them since and a name to go with them.
        if closing.strict && found.mode() & 0o022 != 0 {
            return Err(laid(name));
        }
        let bytes = whole(&file, name).map_err(as_laid)?;
        if !(closing.marked)(name, &bytes) {
            return Err(laid(name));
        }
        file.rewind()?;
        Ok(Some((file, bytes)))
    }

    /// Sets when the file this account vouches for as `name` in this
    /// closed folder was last written to `at`, and when it was last
    /// read with it ([`retime`]): its copy, and the file here where
    /// that is this account's still, since an end that keeps no
    /// copies reads the time from there. With a copy kept,
    /// another's file standing here is left as it is.
    pub(super) fn touch_vouched(&self, name: &str, at: SystemTime) -> io::Result<()> {
        let copied = match self.copied().map(|own| own.touch(name, at)) {
            Some(Err(error)) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            touched => matches!(touched, Some(Ok(()))),
        };
        if !copied {
            let Some((file, _)) = self.vouched(name)? else {
                return Err(io::Error::from(io::ErrorKind::NotFound));
            };
            return retime(&file, at);
        }
        let ours = |file: &fs::File| {
            (file.metadata()).is_ok_and(|found| this_accounts(found.uid(), found.mode().into()))
        };
        match self.opened(name) {
            Ok(Some(file)) if ours(&file) => retime(&file, at),
            _ => Ok(()),
        }
    }

    /// Whether what stands here as `name` is a file of this account's
    /// that another account may write in place, which a folder closed
    /// at its strictest takes as another's; nothing there is none.
    pub fn loose(&self, name: &str) -> bool {
        rustix::fs::statat(&self.0, name, AtFlags::SYMLINK_NOFOLLOW).is_ok_and(|found| {
            let mode = wide(found.st_mode);
            this_accounts(found.st_uid, mode) && mode & 0o022 != 0
        })
    }

    /// Whether what stands here as `name` is this account's; nothing
    /// there is no one's.
    pub fn ours(&self, name: &str) -> bool {
        rustix::fs::statat(&self.0, name, AtFlags::SYMLINK_NOFOLLOW)
            .is_ok_and(|found| this_accounts(found.st_uid, wide(found.st_mode)))
    }

    /// Whether `name` stands here as a write of `bytes` would leave
    /// it ([`Self::write_whole`]): a plain file of this account's
    /// that says them to the byte and, where the folder is closed,
    /// one no other account may write in place, with the copy kept
    /// of it saying them too. A write would then change no word any
    /// end reads of it and not whose it is. It would give the file a
    /// new number and time and its mode afresh, and of the mode only
    /// that no other account may write a closed folder's file in
    /// place is judged. Anything that can't be opened or read, here
    /// or among the copies, is not held so, and is the write's to
    /// judge.
    pub fn holds_whole(&self, name: &str, bytes: &[u8]) -> bool {
        let Ok(Some(here)) = self.opened(name) else {
            return false;
        };
        let Ok(found) = here.metadata() else {
            return false;
        };
        if !this_accounts(found.uid(), found.mode().into()) {
            return false;
        }
        if let Some(own) = self.copied() {
            let tight = found.mode() & 0o022 == 0;
            let copied = own.read(name);
            if !tight || !copied.is_ok_and(|copy| copy.as_deref() == Some(bytes)) {
                return false;
            }
        }
        whole(here, name).is_ok_and(|held| held == bytes)
    }
}
