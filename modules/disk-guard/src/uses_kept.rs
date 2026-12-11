//! How what uses each source is kept for the next guard: whole in
//! `uses.json`, and beside it, in `uses.changed.jsonl`, what changed
//! since that whole was written, a line a save. The whole alone was
//! written at every save, after every pass and every five minutes: on
//! 11 December a workstation's was 8 MB, and came to two thirds of the
//! 1.5 GiB its guard wrote in eleven hours, nearly all of it entries
//! that hadn't changed.

use crate::replaced::Uses;
use crate::state;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// The file in the guard's state that keeps the whole.
pub const WHOLE: &str = "uses.json";

/// The file beside it that keeps what changed since the whole was
/// written.
pub const CHANGED: &str = "uses.changed.jsonl";

/// The longest a change waits to be written into the whole, in seconds.
/// A guard from before the changes were kept reads the whole alone, so
/// a machine rolled back to one forgets no more than this of what was
/// opened.
pub const WHOLE_EVERY: f64 = 6.0 * 3600.0;

/// The whole is written once the changes pass one part in this many of
/// its size: by then reading them again at a start costs what the whole
/// does, and the file would only grow.
const PART: u64 = 4;

/// The whole as it's written: what's kept of [`Uses`], which whole it
/// is, counted up at each one written, and when it was. A guard from
/// before the changes were kept reads past both and writes neither, so
/// the changes beside a whole it wrote name another and are left unread.
#[derive(Serialize)]
struct Numbered<'a> {
    #[serde(flatten)]
    uses: &'a Uses,
    whole: u64,
    written: f64,
}

#[derive(Default, Deserialize)]
struct NumberedKept {
    #[serde(flatten)]
    uses: Uses,
    #[serde(default)]
    whole: u64,
    #[serde(default)]
    written: f64,
}

/// The first line of the changes' file: which whole they were made
/// since.
#[derive(Serialize, Deserialize)]
struct Of {
    of: u64,
}

/// Each path whose moment changed, and nothing for one forgotten.
type Moments = BTreeMap<PathBuf, Option<f64>>;

/// What changed between two saves, a line of the changes' file.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
struct Changed {
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        with = "crate::state::paths::keys"
    )]
    opened: Moments,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        with = "crate::state::paths::keys"
    )]
    watched: Moments,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        with = "crate::state::paths::keys"
    )]
    scratch: Moments,
}

impl Changed {
    /// What `now` holds that `saved` doesn't, or holds otherwise, and
    /// what it no longer holds. Read of the two whole, not noted as each
    /// changes, so nothing that changes what's kept can be left out of
    /// what's saved.
    fn between(saved: &Uses, now: &Uses) -> Self {
        Self {
            opened: moved(&saved.opened, &now.opened),
            watched: moved(&saved.watched, &now.watched),
            scratch: moved(&saved.scratch, &now.scratch),
        }
    }

    fn is_empty(&self) -> bool {
        self.opened.is_empty() && self.watched.is_empty() && self.scratch.is_empty()
    }

    fn onto(self, uses: &mut Uses) {
        takes(&mut uses.opened, self.opened);
        takes(&mut uses.watched, self.watched);
        takes(&mut uses.scratch, self.scratch);
    }

    /// The line the changes' file takes, with the newline that ends it.
    fn line(&self) -> io::Result<Vec<u8>> {
        let mut line = serde_json::to_vec(self).map_err(io::Error::other)?;
        line.push(b'\n');
        Ok(line)
    }
}

/// The paths of `now` whose moment `saved` doesn't hold, and those of
/// `saved` that `now` lacks. Both are read in their one order, side by
/// side, since the lock on what hears the opens is held meanwhile.
fn moved(saved: &BTreeMap<PathBuf, f64>, now: &BTreeMap<PathBuf, f64>) -> Moments {
    let mut moved = Moments::new();
    let mut kept = saved.iter().peekable();
    for (path, at) in now {
        while let Some((gone, _)) = kept.next_if(|(earlier, _)| *earlier < path) {
            moved.insert(gone.clone(), None);
        }
        // By their bits, so a moment that is no number, which equals
        // nothing, isn't a change at every save.
        let same = kept
            .next_if(|(here, _)| *here == path)
            .is_some_and(|(_, was)| was.to_bits() == at.to_bits());
        if !same {
            moved.insert(path.clone(), Some(*at));
        }
    }
    moved.extend(kept.map(|(gone, _)| (gone.clone(), None)));
    moved
}

fn takes(kept: &mut BTreeMap<PathBuf, f64>, moved: Moments) {
    for (path, at) in moved {
        match at {
            Some(at) => {
                kept.insert(path, at);
            }
            None => {
                kept.remove(&path);
            }
        }
    }
}

/// What a save wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saved {
    /// Not a byte, nothing having changed since the last.
    Nothing,
    /// A line of what changed.
    Changes,
    /// The whole, and the changes' file begun again.
    Whole,
}

/// What the two files hold, and where, for the guard that saves to them.
#[derive(Debug)]
pub struct Kept {
    whole: PathBuf,
    changed: PathBuf,
    /// What the two files say together.
    saved: Uses,
    /// The highest count either file names, so the next whole's is
    /// neither's: changes left behind by a write that failed halfway
    /// never name the whole written after them.
    count: u64,
    /// Whether the next save writes the whole whatever changed: the
    /// changes' file isn't there to take a line, or can't be trusted
    /// to, or the last save failed and what it wrote is unknown.
    owed: bool,
    whole_bytes: u64,
    /// The bytes of the lines of changes, less the first that names the
    /// whole.
    changed_bytes: u64,
    /// When the whole was written, in wall seconds.
    whole_at: f64,
}

/// What the changes' file gave as it was read.
struct Read {
    /// Whether every line read, of the whole beside it.
    sound: bool,
    /// The whole it names, or zero where it names none.
    of: u64,
    bytes: u64,
}

/// Reads what uses each source as the last guard kept it in `state`, the
/// whole and then each change since, and what the next save goes by.
/// Whatever won't read is said and left out, never a reason not to
/// start: what's kept is a head start, and what it lacks is dated by
/// its writes until it's heard again.
#[must_use]
pub fn read(state: &Path) -> (Uses, Kept) {
    let whole = state.join(WHOLE);
    let changed = state.join(CHANGED);
    // One that can't be read starts afresh, as every head start does,
    // and the first save writes it anew.
    let kept: Option<NumberedKept> = state::load(&whole).ok().flatten();
    // A size that can't be read is taken as none, and the whole is
    // written at the next change: what it costs is one write.
    let whole_bytes = fs::metadata(&whole).map_or(0, |meta| meta.len());
    let found = kept.is_some();
    let kept = kept.unwrap_or_default();
    let mut uses = kept.uses;
    let read = changes(&changed, kept.whole, &mut uses);
    let kept = Kept {
        whole,
        changed,
        saved: uses.clone(),
        count: kept.whole.max(read.of),
        owed: !found || !read.sound,
        whole_bytes,
        changed_bytes: read.bytes,
        whole_at: kept.written,
    };
    (uses, kept)
}

/// Brings `uses` up to what the changes at `path` say, where they were
/// made since the whole numbered `whole`.
fn changes(path: &Path, whole: u64, uses: &mut Uses) -> Read {
    let unsound = |of| Read {
        sound: false,
        of,
        bytes: 0,
    };
    let text = match fs::read(path) {
        Ok(text) => text,
        // None yet: a first start, or the whole is a guard's from
        // before the changes were kept. The first save begins one.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return unsound(0),
        Err(error) => {
            say!("disk-guard: reading what changed of what uses each source: {error}");
            return unsound(0);
        }
    };
    let mut lines = text.split(|byte| *byte == b'\n');
    // A first line that won't read names no whole, as zero does, which
    // no whole is numbered: the lines after it are left unread.
    let of = lines
        .next()
        .and_then(|line| serde_json::from_slice::<Of>(line).ok())
        .map_or(0, |of| of.of);
    if of != whole || of == 0 {
        say!(
            "disk-guard: what changed of what uses each source was kept since another whole \
             than the one kept, so it's left unread"
        );
        return unsound(of);
    }
    let lines: Vec<&[u8]> = lines.filter(|line| !line.is_empty()).collect();
    let mut bytes = 0;
    for (index, line) in lines.iter().enumerate() {
        let Ok(changed) = serde_json::from_slice::<Changed>(line) else {
            // A line torn as the guard or the machine stopped is the
            // last, and whatever follows one that won't read was made
            // from it, so none after it is taken.
            say!(
                "disk-guard: a line of what changed of what uses each source won't read, as \
                 one torn while it was written doesn't, so it and the {} after it are dropped",
                lines.len() - index - 1
            );
            return unsound(of);
        };
        changed.onto(uses);
        bytes += line.len() as u64 + 1;
    }
    Read {
        sound: true,
        of,
        bytes,
    }
}

impl Kept {
    /// Saves what changed in `uses` since the last save, at the wall
    /// time `wall`: nothing where nothing did, a line of the changes, or
    /// the whole where the changes have grown to a part of it, the
    /// oldest has waited [`WHOLE_EVERY`], or the whole is owed. The lock
    /// is held to read what changed and let go before anything is
    /// written, so whatever hears the opens never waits on the disk.
    ///
    /// # Errors
    ///
    /// When a file can't be written. The whole is owed then, since how
    /// much of a line landed is unknown.
    pub fn save(&mut self, uses: &Mutex<Uses>, wall: f64) -> io::Result<Saved> {
        let changed = {
            let uses = uses.lock().unwrap_or_else(PoisonError::into_inner);
            Changed::between(&self.saved, &uses)
        };
        let waited = self.changed_bytes > 0 && (wall - self.whole_at).abs() >= WHOLE_EVERY;
        if changed.is_empty() && !self.owed && !waited {
            return Ok(Saved::Nothing);
        }
        let line = changed.line()?;
        let grown = (self.changed_bytes + line.len() as u64) * PART > self.whole_bytes;
        changed.onto(&mut self.saved);
        let whole = std::mem::replace(&mut self.owed, true) || waited || grown;
        if whole {
            self.writes_whole(wall)?;
        } else {
            self.appends(&line)?;
        }
        self.owed = false;
        Ok(if whole { Saved::Whole } else { Saved::Changes })
    }

    /// Writes the whole under the next count, then begins the changes'
    /// file again, naming it. A guard stopped between the two leaves
    /// changes that name the whole before, which the next guard leaves
    /// unread: the whole holds them.
    fn writes_whole(&mut self, wall: f64) -> io::Result<()> {
        self.count += 1;
        let whole = Numbered {
            uses: &self.saved,
            whole: self.count,
            written: wall,
        };
        state::save(&self.whole, &whole)?;
        let mut first = serde_json::to_vec(&Of { of: self.count }).map_err(io::Error::other)?;
        first.push(b'\n');
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&self.changed)?;
        file.write_all(&first)?;
        file.sync_data()?;
        if let Some(dir) = self.changed.parent() {
            // So a file made here for the first time outlasts a power
            // cut, as the whole's rename does.
            fs::File::open(dir)?.sync_all()?;
        }
        // A size that can't be read is taken as none, and the whole is
        // written at the next change: what it costs is one write.
        self.whole_bytes = fs::metadata(&self.whole).map_or(0, |meta| meta.len());
        self.changed_bytes = 0;
        self.whole_at = wall;
        Ok(())
    }

    /// Appends `line` to the changes' file and flushes it to disk, as
    /// the whole was at every save. Never made here: one that isn't
    /// there names no whole, so the line would be left unread.
    fn appends(&mut self, line: &[u8]) -> io::Result<()> {
        let mut file = fs::OpenOptions::new().append(true).open(&self.changed)?;
        file.write_all(line)?;
        file.sync_data()?;
        self.changed_bytes += line.len() as u64;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(uses: &Mutex<Uses>, path: &str, at: f64) {
        uses.lock().unwrap().opened(Path::new(path), at);
    }

    /// A guard's start over `state`: what it read, behind the lock the
    /// listener shares, and what it saves by.
    fn started(state: &Path) -> (Mutex<Uses>, Kept) {
        let (uses, kept) = read(state);
        (Mutex::new(uses), kept)
    }

    /// The bytes of both files, which a save that writes nothing leaves
    /// as they were, and the whole's inode, which every whole written
    /// changes.
    fn written(state: &Path) -> (Vec<u8>, Vec<u8>, u64) {
        use std::os::unix::fs::MetadataExt;
        let whole = state.join(WHOLE);
        (
            fs::read(&whole).unwrap(),
            fs::read(state.join(CHANGED)).unwrap(),
            fs::metadata(&whole).unwrap().ino(),
        )
    }

    /// Many opens, so the whole is large beside a line of one change.
    fn busy(uses: &Mutex<Uses>) {
        for file in 0..200 {
            opened(uses, &format!("/t/target/debug/deps/lib{file}.rlib"), 5.0);
        }
    }

    #[test]
    fn a_save_where_nothing_changed_writes_no_byte() {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        assert_eq!(
            kept.save(&uses, 100.0).unwrap(),
            Saved::Whole,
            "a guard's first save, with no changes' file to take a line, wrote no whole"
        );
        let before = written(dir.path());
        assert_eq!(
            kept.save(&uses, 400.0).unwrap(),
            Saved::Nothing,
            "a save with nothing changed said it wrote"
        );
        assert_eq!(
            written(dir.path()),
            before,
            "a save with nothing changed wrote to a file"
        );
        // Nor does one after hours with nothing waiting to be written
        // into the whole.
        assert_eq!(
            kept.save(&uses, 100.0 + 2.0 * WHOLE_EVERY).unwrap(),
            Saved::Nothing,
            "the whole was written again with no change since it"
        );
        assert_eq!(
            written(dir.path()),
            before,
            "a save hours on with nothing changed wrote to a file"
        );
    }

    #[test]
    fn a_change_is_kept_as_a_line_and_read_by_the_guard_started_next() {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        uses.lock().unwrap().watching(Path::new("/t/gone"), 1.0);
        uses.lock()
            .unwrap()
            .opened_scratch(Path::new("/q/tmp/lab"), 2.0);
        kept.save(&uses, 100.0).unwrap();
        let (whole, _, inode) = written(dir.path());
        opened(&uses, "/t/target/debug/deps/lib0.rlib", 9.0);
        opened(&uses, "/t/target/debug/deps/libnew.rlib", 8.0);
        uses.lock().unwrap().watched.clear();
        uses.lock()
            .unwrap()
            .opened_scratch(Path::new("/q/tmp/lab"), 7.0);
        assert_eq!(
            kept.save(&uses, 400.0).unwrap(),
            Saved::Changes,
            "a few changes beside a large whole weren't kept as a line"
        );
        let after = written(dir.path());
        assert_eq!(
            (&after.0, after.2),
            (&whole, inode),
            "the whole was written for a few changes"
        );
        let lines = String::from_utf8(after.1).unwrap();
        assert_eq!(
            lines.lines().count(),
            2,
            "the changes' file holds other than its first line and one save's: {lines}"
        );
        assert!(
            !lines.contains("lib1.rlib"),
            "a line of changes names what didn't change: {lines}"
        );
        let (next, _) = read(dir.path());
        assert_eq!(
            next,
            *uses.lock().unwrap(),
            "the next guard read other than what the last held as it saved"
        );
    }

    #[test]
    fn the_whole_written_after_changes_says_what_the_whole_and_they_said() {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        kept.save(&uses, 100.0).unwrap();
        opened(&uses, "/t/target/debug/deps/lib0.rlib", 9.0);
        uses.lock()
            .unwrap()
            .opened
            .remove(Path::new("/t/target/debug/deps/lib1.rlib"));
        assert_eq!(kept.save(&uses, 400.0).unwrap(), Saved::Changes, "no line");
        let (said, _) = read(dir.path());
        assert_eq!(
            said,
            *uses.lock().unwrap(),
            "the whole and its line say other than what was held, one forgotten among them"
        );
        // The oldest change has waited its hours, and nothing more has
        // changed: the whole is written by that alone.
        assert_eq!(
            kept.save(&uses, 100.0 + WHOLE_EVERY).unwrap(),
            Saved::Whole,
            "a change that waited its hours wasn't written into the whole"
        );
        let (_, lines, _) = written(dir.path());
        assert_eq!(
            String::from_utf8(lines).unwrap().lines().count(),
            1,
            "the changes' file kept lines the whole now holds"
        );
        let whole: Uses = state::load(&dir.path().join(WHOLE)).unwrap().unwrap();
        assert_eq!(
            whole, said,
            "the whole says other than the whole before it and its changes did"
        );
        assert_eq!(
            read(dir.path()).0,
            said,
            "the next guard read other than the whole"
        );
    }

    #[test]
    fn changes_grown_to_a_part_of_the_whole_are_written_into_it() {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        kept.save(&uses, 100.0).unwrap();
        // Half of them opened again: a line past a quarter of the whole.
        for file in 0..100 {
            opened(&uses, &format!("/t/target/debug/deps/lib{file}.rlib"), 6.0);
        }
        assert_eq!(
            kept.save(&uses, 400.0).unwrap(),
            Saved::Whole,
            "changes half the whole's size were kept as a line"
        );
        opened(&uses, "/t/target/debug/deps/lib0.rlib", 7.0);
        assert_eq!(
            kept.save(&uses, 700.0).unwrap(),
            Saved::Changes,
            "the count of changes wasn't begun again at the whole"
        );
    }

    #[test]
    fn a_torn_last_line_is_dropped_and_the_lines_before_it_read() {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        kept.save(&uses, 100.0).unwrap();
        opened(&uses, "/t/target/debug/deps/lib0.rlib", 9.0);
        kept.save(&uses, 400.0).unwrap();
        let held = uses.lock().unwrap().clone();
        opened(&uses, "/t/target/debug/deps/lib1.rlib", 9.5);
        kept.save(&uses, 700.0).unwrap();
        // The last line loses its end, as a guard stopped mid-write
        // leaves it.
        let path = dir.path().join(CHANGED);
        let lines = fs::read(&path).unwrap();
        fs::write(&path, &lines[..lines.len() - 9]).unwrap();
        let (next, mut kept) = read(dir.path());
        assert_eq!(
            next, held,
            "a torn last line took the lines before it, or was read"
        );
        // Nothing is appended after a torn line: the whole is written.
        let next = Mutex::new(next);
        assert_eq!(
            kept.save(&next, 1_000.0).unwrap(),
            Saved::Whole,
            "a guard started over a torn line didn't write the whole"
        );
        assert_eq!(
            read(dir.path()).0,
            held,
            "the whole written over a torn line"
        );
    }

    #[test]
    fn changes_kept_since_another_whole_are_left_unread() {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        kept.save(&uses, 100.0).unwrap();
        opened(&uses, "/t/target/debug/deps/lib0.rlib", 9.0);
        kept.save(&uses, 400.0).unwrap();
        // A guard from before the changes were kept saves its whole
        // over this one's, with what it heard itself.
        let older = Mutex::new(Uses::default());
        busy(&older);
        opened(&older, "/t/target/debug/deps/lib0.rlib", 20.0);
        let older = older.into_inner().unwrap();
        state::save(&dir.path().join(WHOLE), &older).unwrap();
        let (next, mut kept) = read(dir.path());
        assert_eq!(
            next, older,
            "changes made since another whole were read onto this one"
        );
        let next = Mutex::new(next);
        assert_eq!(
            kept.save(&next, 1_000.0).unwrap(),
            Saved::Whole,
            "the stale changes weren't begun again"
        );
        // The whole written then is named by neither file as it stood,
        // so changes left by a write that failed halfway never match.
        opened(&next, "/t/target/debug/deps/lib0.rlib", 30.0);
        assert_eq!(
            kept.save(&next, 1_300.0).unwrap(),
            Saved::Changes,
            "no line"
        );
        let lines = fs::read_to_string(dir.path().join(CHANGED)).unwrap();
        assert!(
            lines.starts_with("{\"of\":2}\n"),
            "the whole took a count a file already named: {lines}"
        );
        assert_eq!(
            read(dir.path()).0,
            *next.lock().unwrap(),
            "the next guard's read"
        );
    }

    #[test]
    fn a_save_refused_is_made_whole_at_the_next() {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        kept.save(&uses, 100.0).unwrap();
        // The changes' file is gone and a folder stands in its place.
        let path = dir.path().join(CHANGED);
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        opened(&uses, "/t/target/debug/deps/lib0.rlib", 9.0);
        assert!(
            kept.save(&uses, 400.0).is_err(),
            "a line that couldn't be written was said saved"
        );
        fs::remove_dir(&path).unwrap();
        // Nothing changed since, and the change that wasn't kept is.
        assert_eq!(
            kept.save(&uses, 700.0).unwrap(),
            Saved::Whole,
            "the save after a refused one wasn't whole"
        );
        assert_eq!(
            read(dir.path()).0,
            *uses.lock().unwrap(),
            "what a refused save held was lost"
        );
    }

    #[test]
    fn a_line_is_never_kept_in_a_file_that_names_no_whole() {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        kept.save(&uses, 100.0).unwrap();
        // Gone by another hand: a file made anew for the line would
        // name no whole, and the next guard would leave it unread.
        fs::remove_file(dir.path().join(CHANGED)).unwrap();
        opened(&uses, "/t/target/debug/deps/lib0.rlib", 9.0);
        assert!(
            kept.save(&uses, 400.0).is_err(),
            "a line was kept where no file named its whole"
        );
        assert_eq!(
            kept.save(&uses, 700.0).unwrap(),
            Saved::Whole,
            "the save after wasn't whole"
        );
        assert_eq!(
            read(dir.path()).0,
            *uses.lock().unwrap(),
            "what the line held was lost"
        );
    }

    #[test]
    fn paths_that_arent_utf8_are_kept_in_a_line_as_they_were() {
        use std::os::unix::ffi::OsStrExt;
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        kept.save(&uses, 100.0).unwrap();
        let odd = Path::new(std::ffi::OsStr::from_bytes(b"/t/\xff/deps/liba.rlib"));
        uses.lock().unwrap().opened(odd, 6.0);
        assert_eq!(kept.save(&uses, 400.0).unwrap(), Saved::Changes, "no line");
        assert_eq!(
            read(dir.path()).0.opened.get(odd),
            Some(&6.0),
            "a path in another encoding came back other than it was kept"
        );
    }
}
