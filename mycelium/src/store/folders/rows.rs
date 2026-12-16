//! The machine rows of the claims folder, kept between asks.
//!
//! A node asks for every machine's row many times a turn, and each ask
//! listed the claims folder and parsed every row afresh: over a quarter
//! of all one node did, measured where some seventy machines link. So
//! the names listed and the rows parsed are kept, each by the stamp the
//! system gives its file, and read again only where that moved.
//!
//! A row is kept by the stamp of the file its name reaches, links
//! followed, since that is the file a read opens: where it lies, its
//! length, its mode and both its times, taken from the file as opened.
//! Whatever writes a row moves one of them, a rename into place and a
//! write in place alike, but two writes in one tick of the clock leave
//! one stamp. So a row read too soon after its last change is read
//! again at the next ask, and only one read later than that is kept.
//! What didn't parse is kept as no machine, by the same stamp; what
//! couldn't be opened or read is not kept, and is tried at each ask.
//!
//! The names are kept by the folder's own stamp, which every file made,
//! renamed or taken away there moves, the claims and staged writes
//! beside the rows among them: a listing then, with no row opened whose
//! stamp stands. A name made in the tick the folder was last listed in
//! leaves its stamp as it was, so a folder listed too soon after its
//! last change is listed again at the next ask, as a row is read,
//! and only a listing made later than that is kept. An entry the
//! system can't say is passed over, and that listing is not kept.
//!
//! Too soon is judged by the stamp's own modified time, a row's or
//! the folder's each by its own. One with no part of a second may be
//! of a file system that keeps whole seconds, so [`FRESH`] is waited;
//! one that shows a part of a second is of a file system that ticks at
//! a jiffy or finer, so [`FRESH_FINE`] is. Either sets this machine's
//! clock against the times its disk stamps, and the short one forgives
//! no skew between two clocks: it rests on every store lying on its
//! own machine's disk, never one another machine stamps. A stamp ahead
//! of the clock counts as changed just now.
//!
//! Nothing here holds a mark the node laid on a machine: the store lays
//! those on what this answers, at each ask.
//!
//! The files of another ending are kept the same way, by a keeping
//! of their own: the sessions gone are kept so ([`super::gone`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read as _;
use std::path::Path;
#[cfg(test)]
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use rustix::fs::Stat;

use super::{SAID, plain_at};
use crate::facts::Machine;

/// How long after a file's last change, in nanoseconds, a reading of it
/// may still miss a write, where its modified time shows no part of a
/// second: longer than the tick of a file system that keeps whole
/// seconds, or two.
const FRESH: i128 = 2_000_000_000;

/// The same where its modified time shows a part of a second, which
/// only a file system that ticks finer says: five times the slowest
/// jiffy and how far the clock it stamps from may trail this one.
const FRESH_FINE: i128 = 100_000_000;

#[cfg(test)]
thread_local! {
    /// How much later than the clock says this thread's asks are taken
    /// to come, as a test asks.
    static LATER: std::cell::Cell<std::time::Duration> =
        const { std::cell::Cell::new(std::time::Duration::ZERO) };
    /// When this thread's asks are taken to come, in nanoseconds since
    /// the epoch, where a test says so outright.
    static ASKED: std::cell::Cell<Option<i128>> =
        const { std::cell::Cell::new(None) };
    /// How many machine rows this thread's asks were handed copies of.
    pub(crate) static COPIED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Now, in nanoseconds since the epoch, as a file's times are counted.
/// A clock that can't say reads as the epoch, before any file's times,
/// so nothing is kept by it.
pub(super) fn now() -> i128 {
    #[cfg(test)]
    if let Some(asked) = ASKED.get() {
        return asked;
    }
    let now = SystemTime::now();
    #[cfg(test)]
    let now = now + LATER.get();
    now.duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| i128::try_from(since.as_nanos()).ok())
        .unwrap_or(0)
}

/// A time a file's stat says, in nanoseconds since the epoch. The
/// nanoseconds' type is each platform's own, so it is taken as whatever
/// widens without loss.
fn moment(seconds: i64, nanos: impl Into<i128>) -> i128 {
    i128::from(seconds) * 1_000_000_000 + nanos.into()
}

/// What the system says of a file or a folder, by which one state of it
/// is told from another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Stamp {
    /// The device it lies on, which with its inode says which file it
    /// is: a link may come to lead to another.
    device: i128,
    /// Which file of that device it is.
    inode: u64,
    /// How many bytes it holds.
    len: i64,
    /// Its kind, and who may read or write it.
    mode: u64,
    /// When its bytes, or a folder's names, last changed.
    modified: i128,
    /// When anything of it last changed, the time above set by hand
    /// among them: no hand sets this one.
    changed: i128,
}

impl Stamp {
    /// The stamp a stat says.
    pub(super) fn of(stat: &Stat) -> Self {
        Self {
            device: i128::from(stat.st_dev),
            inode: stat.st_ino,
            len: stat.st_size,
            mode: u64::from(stat.st_mode),
            modified: moment(stat.st_mtime, stat.st_mtime_nsec),
            changed: moment(stat.st_ctime, stat.st_ctime_nsec),
        }
    }

    /// Whether it last changed within [`FRESH`] of `now`, within
    /// [`FRESH_FINE`] where its modified time shows a part of a second,
    /// or after `now`: so lately that another change may bear the same
    /// stamp.
    pub(super) fn fresh(&self, now: i128) -> bool {
        let within = if self.modified % 1_000_000_000 == 0 {
            FRESH
        } else {
            FRESH_FINE
        };
        now - self.modified.max(self.changed) < within
    }
}

/// What is kept of one row's file.
#[derive(Debug)]
struct Row<T> {
    /// The file's stamp as it was opened.
    stamp: Stamp,
    /// Whether it was read while fresh, so it is read again.
    fresh: bool,
    /// What its bytes said, a machine in a row; none where they
    /// didn't parse.
    said: Option<T>,
}

/// What is kept of the claims folder's listing.
#[derive(Debug)]
struct Listed {
    /// The folder's stamp, taken before it was listed.
    stamp: Stamp,
    /// Whether it was listed while fresh, or not whole, so it is
    /// listed again.
    fresh: bool,
    /// The names of its rows.
    names: BTreeSet<String>,
}

/// What was last read of the claims folder.
#[derive(Debug)]
struct Kept<T> {
    /// Its listing; none where it was never listed, or last couldn't be.
    listed: Option<Listed>,
    /// Each row read, by its file's name.
    rows: BTreeMap<String, Row<T>>,
}

/// The files of one ending in a claims folder, kept between asks: its
/// machine rows, or what else is read as they are.
#[derive(Debug)]
pub(super) struct Rows<T = Machine> {
    /// Held while the folder is read, so whoever asks beside waits and
    /// takes that reading: a link asks away from the node's one thread.
    kept: Mutex<Kept<T>>,
    /// Each listing of the folder, for the tests that hold it to few.
    #[cfg(test)]
    listed: AtomicU64,
    /// Each row opened to be read.
    #[cfg(test)]
    opened: AtomicU64,
}

impl<T> Default for Rows<T> {
    fn default() -> Self {
        let (listed, rows) = (None, BTreeMap::new());
        Self {
            kept: Mutex::new(Kept { listed, rows }),
            #[cfg(test)]
            listed: AtomicU64::new(0),
            #[cfg(test)]
            opened: AtomicU64::new(0),
        }
    }
}

impl Rows {
    /// Every machine a row of `claims` now says, in the order of the
    /// rows' file names; none where the folder can't be listed.
    pub(super) fn read(&self, claims: &Path) -> Vec<Machine> {
        let mut machines = Vec::new();
        let parse = |bytes: &[u8]| serde_json::from_slice(bytes).ok();
        self.each((claims, SAID), parse, |_, machine: &Machine| {
            machines.push(machine.clone());
        });
        #[cfg(test)]
        COPIED.set(COPIED.get() + machines.len());
        machines
    }
}

impl<T> Rows<T> {
    /// Hands `each` what every file of `claims` whose name ends with
    /// `ending` now says, as `parse` reads its bytes, with its name,
    /// in the order of the names; nothing where the folder can't be
    /// listed.
    pub(super) fn each(
        &self,
        (claims, ending): (&Path, &str),
        parse: impl Fn(&[u8]) -> Option<T>,
        mut each: impl FnMut(&str, &T),
    ) {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let Kept { listed, rows } = &mut *kept;
        let now = now();
        // Listed where its stamp moved since it last was, or where it
        // was last listed while fresh.
        let stamp = stamp_at(claims);
        let moved = |last: &Listed| last.fresh || Some(last.stamp) != stamp;
        if listed.as_ref().is_none_or(moved) {
            *listed = stamp.and_then(|stamp| {
                #[cfg(test)]
                self.listed.fetch_add(1, Ordering::Relaxed);
                list(claims, ending, stamp, now)
            });
            if let Some(listed) = listed {
                rows.retain(|name, _| listed.names.contains(name));
            }
        }
        let Some(listed) = listed else {
            return;
        };
        for name in &listed.names {
            let path = claims.join(name);
            // Read where its file's stamp moved since it was kept, or
            // where it was read while fresh. One gone is kept no more.
            let stamp = stamp_at(&path);
            let anew = |row: &Row<T>| row.fresh || Some(row.stamp) != stamp;
            if rows.get(name).is_none_or(anew) {
                let read = stamp.and_then(|_| {
                    #[cfg(test)]
                    self.opened.fetch_add(1, Ordering::Relaxed);
                    open(&path, now, &parse)
                });
                match read {
                    Some(row) => rows.insert(name.clone(), row),
                    None => rows.remove(name),
                };
            }
            if let Some(said) = rows.get(name).and_then(|row| row.said.as_ref()) {
                each(name, said);
            }
        }
    }

    /// How often a file was opened to be read here.
    #[cfg(test)]
    pub(super) fn opened(&self) -> u64 {
        self.opened.load(Ordering::Relaxed)
    }
}

/// The stamp of what `path` reaches, a link followed as an open follows
/// it: of the file a read would reach, never of a link that leads to
/// it. None where nothing is reached.
fn stamp_at(path: &Path) -> Option<Stamp> {
    rustix::fs::stat(path).ok().map(|stat| Stamp::of(&stat))
}

/// The names in `claims` that end with `ending`, a row's as the rows
/// are listed. Its stamp was `stamp` before it was listed, so a folder
/// changed as it is listed bears a later one than is kept. An entry
/// the system can't say is passed over, the rest answered, and the
/// listing counts as fresh, so the folder is listed again at the next
/// ask. None where it can't be listed at all.
fn list(claims: &Path, ending: &str, stamp: Stamp, now: i128) -> Option<Listed> {
    let mut whole = true;
    let names = fs::read_dir(claims)
        .ok()?
        .filter_map(|entry| {
            whole &= entry.is_ok();
            entry.ok()
        })
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(ending))
        .collect();
    Some(Listed {
        stamp,
        fresh: !whole || stamp.fresh(now),
        names,
    })
}

/// The row at `path` read anew, its bytes as `parse` reads them: none
/// where it can't be opened or read.
fn open<T>(path: &Path, now: i128, parse: impl Fn(&[u8]) -> Option<T>) -> Option<Row<T>> {
    let mut file = plain_at(path).ok()?;
    // Of the file as opened, and before it is read: one written as it
    // is read then bears a later stamp than the one kept.
    let stamp = Stamp::of(&rustix::fs::fstat(&file).ok()?);
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    Some(Row {
        stamp,
        fresh: stamp.fresh(now),
        said: parse(&bytes),
    })
}

#[cfg(test)]
impl super::Folders {
    /// How often this store, or any clone of it, listed the claims
    /// folder for its machine rows.
    fn rows_listed(&self) -> u64 {
        self.rows.listed.load(Ordering::Relaxed)
    }

    /// How often this store, or any clone of it, opened a machine row
    /// to read it.
    fn rows_opened(&self) -> u64 {
        self.rows.opened.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use super::super::{Folders, SAID};
    use super::{ASKED, LATER};
    use crate::facts::Machine;
    use crate::store::Store;

    /// A store over folders of its own, and its claims folder.
    pub(crate) fn store() -> (tempfile::TempDir, Folders, PathBuf) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let presence = mesh.join("presence");
        fs::create_dir_all(&presence).expect("the presence folder");
        fs::create_dir_all(&claims).expect("the claims");
        // This account's alone to write in, whatever this run's mask.
        for own in [&presence, &mesh, &claims] {
            fs::set_permissions(own, fs::Permissions::from_mode(0o755)).expect("its own");
        }
        let folders = Folders::open(&mesh, &claims).expect("the folders open");
        (dir, folders, claims)
    }

    /// A machine named `name` that says `memory` gibibytes.
    fn machine(name: &str, memory: u64) -> Machine {
        let mut machine = crate::placement::tests::machine(name, "linux", 32, &[]);
        machine.memory = Some(memory << 30);
        machine
    }

    /// Where the row of `name` lies in `claims`.
    fn row(claims: &Path, name: &str) -> PathBuf {
        claims.join(format!("{name}{SAID}"))
    }

    /// Writes `machine` at `path` in place, as a session's hand may:
    /// whatever file stands there stays the file it was.
    fn write_in_place(path: &Path, machine: &Machine) {
        fs::write(path, serde_json::to_vec(machine).expect("JSON")).expect("written in place");
    }

    /// Has the file or folder at `path` say it was last written an hour
    /// ago, so the next write there moves its times whatever tick of the
    /// clock it lands in.
    pub(crate) fn aged(path: &Path) {
        fs::File::open(path)
            .and_then(|file| file.set_modified(SystemTime::now() - Duration::from_secs(3600)))
            .expect("its time set back");
    }

    /// Has this thread's asks come ten seconds later than the clock
    /// says, so nothing written before now reads as just written.
    pub(crate) fn settled() {
        LATER.set(Duration::from_secs(10));
    }

    /// When the file or folder at `path` last changed in any way, as
    /// its stamp says: in nanoseconds since the epoch.
    fn changed(path: &Path) -> i128 {
        let said = fs::metadata(path).expect("its stat");
        let modified = i128::from(said.mtime()) * 1_000_000_000 + i128::from(said.mtime_nsec());
        let touched = i128::from(said.ctime()) * 1_000_000_000 + i128::from(said.ctime_nsec());
        modified.max(touched)
    }

    /// Has this thread's asks come `millis` after the last change of
    /// any of `paths`, or that long before it where it is below zero:
    /// whatever the clock says, and however long the test is held.
    pub(crate) fn asked(paths: &[&Path], millis: i64) {
        let last = paths.iter().map(|path| changed(path)).max();
        let last = last.expect("a path to ask after");
        ASKED.set(Some(last + i128::from(millis) * 1_000_000));
    }

    /// The names of the machines `store` says, in its order.
    fn names(store: &Folders) -> Vec<String> {
        let machines = store.machines();
        machines.into_iter().map(|machine| machine.name).collect()
    }

    /// The gibibytes `store` says the machine `name` has, if it says one.
    fn memory(store: &Folders, name: &str) -> Option<u64> {
        let machines = store.machines();
        let one = machines.into_iter().find(|machine| machine.name == name)?;
        one.memory.map(|bytes| bytes >> 30)
    }

    #[test]
    fn rows_read_in_the_order_of_their_machines_names() {
        let (_dir, store, claims) = store();
        // A session may write a row under any name.
        write_in_place(&row(&claims, "a"), &machine("wren", 64));
        write_in_place(&row(&claims, "z"), &machine("kestrel", 64));
        store.put_machine(&machine("osprey", 64)).expect("kept");
        settled();
        for _ in 0..3 {
            assert_eq!(names(&store), ["kestrel", "osprey", "wren"]);
        }
    }

    #[test]
    fn a_row_made_or_taken_away_is_read_so_at_the_next_ask() {
        let (_dir, store, claims) = store();
        write_in_place(&row(&claims, "tern"), &machine("tern", 64));
        aged(&claims);
        settled();
        assert_eq!(names(&store), ["tern"]);
        write_in_place(&row(&claims, "wren"), &machine("wren", 64));
        assert_eq!(names(&store), ["tern", "wren"], "one made since");
        aged(&claims);
        assert_eq!(names(&store), ["tern", "wren"]);
        fs::remove_file(row(&claims, "tern")).expect("taken away");
        assert_eq!(names(&store), ["wren"], "one taken away since");
        fs::remove_file(row(&claims, "wren")).expect("taken away");
        assert_eq!(names(&store), [""; 0], "and the last");
    }

    #[test]
    fn a_row_written_in_place_reads_as_it_now_says() {
        let (_dir, store, claims) = store();
        let tern = row(&claims, "tern");
        write_in_place(&tern, &machine("tern", 64));
        aged(&tern);
        settled();
        assert_eq!(memory(&store, "tern"), Some(64));
        // As long as what it was, and the same file under the same name.
        write_in_place(&tern, &machine("tern", 32));
        assert_eq!(memory(&store, "tern"), Some(32), "what it says now");
        assert_eq!(memory(&store, "tern"), Some(32), "and at the ask after");
    }

    #[test]
    fn a_row_put_reads_as_it_was_put() {
        let (_dir, store, _claims) = store();
        store.put_machine(&machine("tern", 64)).expect("kept");
        settled();
        assert_eq!(memory(&store, "tern"), Some(64));
        store.put_machine(&machine("tern", 32)).expect("kept");
        assert_eq!(memory(&store, "tern"), Some(32), "what its link put since");
    }

    // A row's name may be a link, which a read follows, so it reads as
    // the file it reaches says, whatever is said of the link itself.
    #[test]
    fn a_row_that_is_a_link_reads_as_the_file_it_reaches_now_says() {
        let (dir, store, claims) = store();
        let (reached, other) = (dir.path().join("reached"), dir.path().join("other"));
        write_in_place(&reached, &machine("tern", 64));
        write_in_place(&other, &machine("osprey", 64));
        std::os::unix::fs::symlink(&reached, row(&claims, "tern")).expect("a link");
        aged(&reached);
        settled();
        assert_eq!(memory(&store, "tern"), Some(64), "through the link");
        write_in_place(&reached, &machine("tern", 32));
        assert_eq!(memory(&store, "tern"), Some(32), "the link as it was");
        fs::remove_file(row(&claims, "tern")).expect("the link taken away");
        std::os::unix::fs::symlink(&other, row(&claims, "tern")).expect("a link");
        assert_eq!(names(&store), ["osprey"], "and where it now leads");
    }

    #[test]
    fn a_row_that_does_not_parse_is_no_machine_until_it_does() {
        let (_dir, store, claims) = store();
        let tern = row(&claims, "tern");
        fs::write(&tern, "{\"name\": \"tern\"").expect("half a row");
        aged(&tern);
        settled();
        assert_eq!(names(&store), [""; 0]);
        assert_eq!(names(&store), [""; 0], "nor at the ask after");
        write_in_place(&tern, &machine("tern", 64));
        assert_eq!(names(&store), ["tern"], "written whole since");
    }

    #[test]
    fn a_row_that_is_no_plain_file_is_no_machine_until_it_is_one() {
        let (_dir, store, claims) = store();
        fs::create_dir(row(&claims, "tern")).expect("a folder");
        write_in_place(&row(&claims, "wren"), &machine("wren", 64));
        settled();
        assert_eq!(names(&store), ["wren"]);
        assert_eq!(names(&store), ["wren"], "nor at the ask after");
        fs::remove_dir(row(&claims, "tern")).expect("taken away");
        write_in_place(&row(&claims, "tern"), &machine("tern", 64));
        assert_eq!(names(&store), ["tern", "wren"], "a plain file since");
    }

    #[test]
    fn only_a_name_that_ends_as_a_row_does_is_read_as_one() {
        let (_dir, store, claims) = store();
        write_in_place(&row(&claims, "tern"), &machine("tern", 64));
        write_in_place(&claims.join("wren.lock"), &machine("wren", 64));
        write_in_place(
            &claims.join(format!("osprey{SAID}.tmp")),
            &machine("osprey", 64),
        );
        settled();
        assert_eq!(names(&store), ["tern"]);
    }

    #[test]
    fn a_claims_folder_out_of_reach_says_no_machine_and_back_says_its_rows() {
        let (dir, store, claims) = store();
        write_in_place(&row(&claims, "tern"), &machine("tern", 64));
        settled();
        assert_eq!(names(&store), ["tern"]);
        let aside = dir.path().join("aside");
        fs::rename(&claims, &aside).expect("moved aside");
        assert_eq!(names(&store), [""; 0], "none while it is away");
        fs::rename(&aside, &claims).expect("moved back");
        assert_eq!(names(&store), ["tern"], "and its rows once back");
    }

    // The node's word that a machine left is laid on what an ask
    // answers, never on what is held of its row.
    #[test]
    fn a_mark_let_go_is_gone_from_a_row_nothing_wrote_since() {
        let (_dir, store, claims) = store();
        let tern = machine("tern", 64);
        write_in_place(&row(&claims, "tern"), &tern);
        aged(&row(&claims, "tern"));
        settled();
        assert_eq!(store.machines(), std::slice::from_ref(&tern));
        let at: jiff::Timestamp = "2026-10-29T06:00:00Z".parse().expect("a time");
        store.mark_left("tern", at);
        let left = store.machines();
        let leaves = |machine: &Machine| machine.declared.as_ref()?.leaves_at;
        assert_eq!(left.first().and_then(leaves), Some(at), "marked as left");
        store.forget_left("tern");
        assert_eq!(store.machines(), [tern], "as its row says once let go");
    }

    // What was read of a row stands for nothing once its file says
    // otherwise: half a row, or no plain file, under the same name.
    #[test]
    fn a_row_read_whole_that_no_longer_is_one_is_no_machine() {
        let (_dir, store, claims) = store();
        for name in ["tern", "wren"] {
            write_in_place(&row(&claims, name), &machine(name, 64));
            aged(&row(&claims, name));
        }
        aged(&claims);
        settled();
        assert_eq!(names(&store), ["tern", "wren"]);
        fs::write(row(&claims, "tern"), "{\"name\": \"tern\"").expect("half a row");
        assert_eq!(names(&store), ["wren"], "half a row since");
        fs::remove_file(row(&claims, "wren")).expect("taken away");
        fs::create_dir(row(&claims, "wren")).expect("a folder in its place");
        assert_eq!(names(&store), [""; 0], "and a folder since");
        assert_eq!(names(&store), [""; 0], "nor at the ask after");
    }

    /// How often `store` and its clones listed the claims folder and
    /// opened a row there.
    fn cost(store: &Folders) -> (u64, u64) {
        (store.rows_listed(), store.rows_opened())
    }

    #[test]
    fn a_hundred_asks_list_the_folder_once_and_open_each_row_once() {
        let (_dir, store, claims) = store();
        for name in ["kestrel", "osprey", "tern"] {
            store.put_machine(&machine(name, 64)).expect("kept");
        }
        // What isn't a row is never opened.
        write_in_place(&claims.join("wren.lock"), &machine("wren", 64));
        settled();
        for _ in 0..100 {
            assert_eq!(names(&store), ["kestrel", "osprey", "tern"]);
        }
        assert_eq!(cost(&store), (1, 3));
    }

    #[test]
    fn a_row_put_is_opened_once_more_and_no_other_row_is() {
        let (_dir, store, claims) = store();
        for name in ["kestrel", "osprey", "tern"] {
            store.put_machine(&machine(name, 64)).expect("kept");
        }
        aged(&claims);
        settled();
        assert_eq!(memory(&store, "tern"), Some(64));
        store.put_machine(&machine("tern", 32)).expect("kept");
        for _ in 0..100 {
            assert_eq!(memory(&store, "tern"), Some(32));
        }
        assert_eq!(
            cost(&store),
            (2, 4),
            "the folder listed anew, one row opened"
        );
    }

    #[test]
    fn a_row_written_in_place_is_opened_once_more_and_no_other_row_is() {
        let (_dir, store, claims) = store();
        for name in ["kestrel", "osprey", "tern"] {
            write_in_place(&row(&claims, name), &machine(name, 64));
            aged(&row(&claims, name));
        }
        settled();
        assert_eq!(memory(&store, "tern"), Some(64));
        write_in_place(&row(&claims, "tern"), &machine("tern", 32));
        for _ in 0..100 {
            assert_eq!(memory(&store, "tern"), Some(32));
        }
        assert_eq!(cost(&store), (1, 4), "no name moved, one row opened");
    }

    // Two writes in one tick of the clock leave a file one stamp, so
    // what was read just after a write may not be what it holds.
    #[test]
    fn a_row_just_written_is_opened_at_each_ask_until_it_has_settled() {
        let (_dir, store, claims) = store();
        store.put_machine(&machine("tern", 64)).expect("kept");
        let tern = row(&claims, "tern");
        asked(&[&tern, &claims], 50);
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(store.rows_opened(), 3, "at each ask while just written");
        asked(&[&tern, &claims], 10_000);
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(store.rows_opened(), 4, "and once when it no longer is");
    }

    // A name made in the tick the folder was listed in leaves its stamp
    // as it was, so a folder listed while just changed is listed at
    // each ask until it no longer is, as a row is read.
    #[test]
    fn a_folder_just_changed_is_listed_at_each_ask_until_it_has_settled() {
        let (_dir, store, claims) = store();
        store.put_machine(&machine("tern", 64)).expect("kept");
        let tern = row(&claims, "tern");
        asked(&[&tern, &claims], 50);
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(store.rows_listed(), 3, "at each ask while just changed");
        asked(&[&tern, &claims], 10_000);
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(store.rows_listed(), 4, "and once when it no longer is");
    }

    // A time ahead of the clock, as after the clock is set back, is
    // of a change made just now for all anyone can say, never long ago.
    #[test]
    fn what_changed_ahead_of_the_clock_is_read_at_each_ask() {
        let (_dir, store, claims) = store();
        store.put_machine(&machine("tern", 64)).expect("kept");
        let tern = row(&claims, "tern");
        asked(&[&tern, &claims], -50);
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(cost(&store), (3, 3), "a twentieth of a second ahead");
        asked(&[&tern, &claims], -3_600_000);
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(cost(&store), (6, 6), "and an hour ahead");
    }

    // A time that shows a part of a second is of a file system that
    // ticks at a jiffy or finer, far inside a tenth of a second.
    #[test]
    fn what_changed_at_a_part_of_a_second_is_read_once_a_tenth_of_one_on() {
        let (_dir, store, claims) = store();
        store.put_machine(&machine("tern", 64)).expect("kept");
        let tern = row(&claims, "tern");
        asked(&[&tern, &claims], 150);
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(cost(&store), (1, 1));
    }

    // A time with no part of a second may be all its file system
    // keeps, and such a one ticks once a second or two.
    #[test]
    fn what_changed_at_a_whole_second_is_read_at_each_ask_for_two_seconds() {
        let (_dir, store, claims) = store();
        let tern = row(&claims, "tern");
        write_in_place(&tern, &machine("tern", 64));
        let whole = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        for path in [&tern, &claims] {
            fs::File::open(path)
                .and_then(|file| file.set_modified(whole))
                .expect("its time set to a whole second");
        }
        asked(&[&tern, &claims], 1_500);
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(cost(&store), (3, 3), "a second and a half on");
        asked(&[&tern, &claims], 2_500);
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(cost(&store), (4, 4), "and once, two and a half on");
    }

    #[test]
    fn what_does_not_parse_is_kept_so_and_what_cannot_be_read_is_asked_again() {
        let (_dir, store, claims) = store();
        fs::write(row(&claims, "tern"), "{\"name\": \"tern\"").expect("half a row");
        aged(&claims);
        settled();
        for _ in 0..3 {
            assert_eq!(names(&store), [""; 0]);
        }
        assert_eq!(store.rows_opened(), 1, "half a row is read once");
        fs::create_dir(row(&claims, "wren")).expect("a folder");
        let before = store.rows_opened();
        for _ in 0..3 {
            assert_eq!(names(&store), [""; 0]);
        }
        assert_eq!(
            store.rows_opened() - before,
            3,
            "no plain file is tried each time"
        );
    }

    #[test]
    fn a_clone_of_the_store_reads_what_the_store_kept() {
        let (_dir, store, claims) = store();
        write_in_place(&row(&claims, "tern"), &machine("tern", 64));
        aged(&claims);
        settled();
        assert_eq!(names(&store), ["tern"]);
        write_in_place(&row(&claims, "wren"), &machine("wren", 64));
        let clone = store.clone();
        assert_eq!(names(&clone), ["tern", "wren"]);
        assert_eq!(cost(&store), (2, 2), "the clone opened the new row alone");
        assert_eq!(names(&store), ["tern", "wren"]);
        assert_eq!(cost(&store), (2, 2), "and the store none after it");
    }
}
