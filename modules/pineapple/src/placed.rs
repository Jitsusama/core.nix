//! Putting a stop's record in place so it outlasts a power loss, on the
//! machine that keeps, resumes or widens it. A record that can't be
//! read stands for no stop on the machine that keeps it, so one left
//! empty or torn would end a stop nobody resumed, and one in the way of
//! a stop said again would keep it from standing. It stands for no
//! stop here only: a copy of it another machine was given stands on
//! there, since what carries a stop gives a resume it can read and
//! takes away a copy whose record is gone, and a stop on everything
//! can't be sent on to be resumed without its record. The copy another
//! machine is given, by a stop's carrier or a stop on everything, is
//! written there by a script of its own, which puts it in its place
//! and then starts a sync of it and its folder that it doesn't wait
//! for.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use serde_json::Value;

mod hold;

pub(crate) use hold::alone;
#[cfg(test)]
pub(crate) use hold::tests::{brief_asks, held, refusing_asks, spent, waiting};
#[cfg(test)]
pub(crate) use tests::said;

/// What becomes of a record until its own sync is done, and where
/// that fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unsynced {
    /// It takes its place first and is synced there, and that is said
    /// where the sync fails. So a stop being said: it is kept only
    /// where nothing that holds is there to lose (no whole record,
    /// one not live nobody resumed under a stop said live, or
    /// under Joel's press one resumed, in shadow or no record),
    /// and one that may not last, or doesn't yet, holds where none
    /// would hold nothing, however long the disk takes, which is
    /// longest when agents write hardest. It holds so for whatever
    /// reads the folder;
    /// whoever placed it waits for the syncs all the same, and with it
    /// what that does next. Until its sync is done another machine may
    /// be given a copy of a record that a power loss then leaves
    /// unreadable here, and that copy stands on there.
    Stands,
    /// It takes its place and nothing is synced: whoever placed it
    /// does first what can't wait on the disk, and then asks [`sync`].
    /// So a stop on everything, whose record and what it pauses are
    /// in place ahead of its freeze and synced behind it. Until then
    /// it may be lost to a power loss as one that stands unsynced may,
    /// for as long as what its placer does first takes; and a placer
    /// cut off before it asks leaves the record to be written back
    /// whenever the kernel does that itself.
    Waits,
    /// It is synced first, and put in place all the same where that
    /// fails, which is said. So a stop being resumed, which Joel asked
    /// for: what a power loss leaves of it is the record before, to be
    /// resumed again, or, where its sync failed, one that can't be
    /// read, which stands for no stop here, where refusing it would
    /// leave him no way to end a stop on a disk that won't sync. The
    /// stop stands for as long as the sync takes.
    Placed,
    /// It is synced first, and where that fails it is answered as
    /// unwritten and the record there is left. So a stop being
    /// widened, or marked as pressed: the stop there holds what it
    /// holds either way, and one lost as unreadable would end it.
    Left,
}

/// Puts `record` in place at `path` whole: written to a file beside it
/// and renamed into place, so nothing reading the folder finds one
/// half written. It is synced before it is renamed, so a machine that
/// loses power keeps the record that was there or this one, never an
/// empty one; or, where `unsynced` has it stand first, once it is in
/// place, so it may be lost to a power loss only until that sync is
/// done. Its folder is synced after, so the record's name outlasts a
/// power loss too. Where `unsynced` has it wait, neither is synced
/// here, and [`sync`] syncs both. Where the folder's sync fails the
/// record is in place all the same, as is one whose own sync failed
/// where `unsynced` has it placed or standing, so each is said as a
/// warning and isn't answered as a failure, which would have a caller
/// take a stop that stands for one that doesn't. After a sync that
/// failed the record may not last at all, power loss or none, which
/// is what the warning says.
///
/// # Errors
///
/// Why the record couldn't be written or put in place, or, where
/// `unsynced` has it left, synced, which names it; what was there
/// before is then left as it was, and nothing beside it, this
/// record's or one a writer before left, unless that can't be
/// removed either.
pub(crate) fn place(path: &Path, record: &Value, unsynced: Unsynced) -> io::Result<()> {
    let written = path.with_extension("new");
    let put = write(&written, record).and_then(|file| {
        if matches!(unsynced, Unsynced::Stands | Unsynced::Waits) {
            fs::rename(&written, path)?;
            let stands = unsynced == Unsynced::Stands;
            return Ok(stands.then(|| synced(&file).err()).flatten());
        }
        match (synced(&file).err(), unsynced) {
            (Some(why), Unsynced::Left) => Err(io::Error::new(
                why.kind(),
                format!(
                    "the record written for {} couldn't be synced, so the one there is left: \
                     {why}",
                    path.display()
                ),
            )),
            (failed, _) => fs::rename(&written, path).map(|()| failed),
        }
    });
    let failed = match put {
        Ok(failed) => failed,
        Err(error) => {
            // No record, so it isn't left for the folder to gather:
            // nothing here reads it, and every writer of this record
            // writes over it. Where it can't be removed either, the
            // next record placed here is written over it where it can
            // be, and is answered as unwritten, as this one, where not.
            let _ = fs::remove_file(&written);
            return Err(error);
        }
    };
    if unsynced != Unsynced::Waits {
        for (what, why) in [("it", failed), ("its folder", folder_synced(path))] {
            if let Some(why) = why {
                warned(&format!(
                    "a record put in place at {} may not last, as {what} couldn't be synced: \
                     {why}",
                    path.display()
                ));
            }
        }
    }
    Ok(())
}

/// Syncs the record in place at `path`, and then its folder, for
/// whoever placed it to wait ([`Unsynced::Waits`]) and has done what
/// couldn't wait on the disk. It answers why each sync that failed
/// did, the record's own and then its folder's, and says neither:
/// whoever asked knows what the record is and where to say it. The
/// record is in place all the same; one that can't be opened to
/// sync, which may be one taken away since, is answered as its own
/// sync failing.
pub(crate) fn sync(path: &Path) -> [Option<io::Error>; 2] {
    let record = File::open(path).and_then(|record| synced(&record));
    [record.err(), folder_synced(path)]
}

/// Syncs the folder of the record in place at `path`, and answers why
/// where it couldn't be.
fn folder_synced(path: &Path) -> Option<io::Error> {
    File::open(folder_of(path))
        .and_then(|folder| synced(&folder))
        .err()
}

/// Says `line` as a warning on the error output. Where this is built
/// for its tests the line is noted in its place, on the thread that
/// placed the record, so a case of what keeps, resumes or widens a
/// stop can hold what was said of it.
pub(crate) fn warned(line: &str) {
    #[cfg(test)]
    tests::warned(line);
    #[cfg(not(test))]
    crate::record::warned(line);
}

/// Writes `record` at `written` whole, over anything there, and
/// answers the file, still to be synced.
fn write(written: &Path, record: &Value) -> io::Result<File> {
    let mut file = File::create(written)?;
    file.write_all(format!("{record:#}\n").as_bytes())?;
    Ok(file)
}

/// Syncs `file`. Where this is built for its tests each sync is noted
/// first, on the thread that asks it, so a case of what keeps, resumes
/// or widens a stop can see its record synced, and can have a sync
/// refused: what the note answers then stands for the sync's own
/// failure. The record of what a stop on everything pauses is synced
/// through this too, and its folder where that stop writes it, so a
/// case of that stop sees each sync it asks through this, and would
/// see one asked so ahead of its freeze; a sync asked any other way
/// it wouldn't see.
pub(crate) fn synced(file: &File) -> io::Result<()> {
    #[cfg(test)]
    tests::noted(file)?;
    file.sync_all()
}

/// The folder `path` is in: where it is run from for a bare name,
/// whose parent is the empty path, which can't be opened.
fn folder_of(path: &Path) -> &Path {
    path.parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

/// Puts `record` in place at `path` as [`place`] does, unless a
/// record reads there that `stays`, which is left. Where one reads
/// there that doesn't stay, the folder is held from a second read of
/// it to the place (src/placed/hold.rs), so one another resumed,
/// pressed or widened since the first is weighed as it then stands.
/// What is no record reads as none at either ([`there`]); with none
/// at the first, no hold is taken. Answers whether it was placed.
///
/// # Errors
///
/// As [`there`] and [`place`] fail.
pub(crate) fn unless(
    path: &Path,
    record: &Value,
    unsynced: Unsynced,
    stays: impl Fn(&Value) -> bool,
) -> io::Result<bool> {
    let Some(first) = there(path)? else {
        return place(path, record, unsynced).map(|()| true);
    };
    if stays(&first) {
        return Ok(false);
    }
    let _alone = alone(folder_of(path));
    if there(path)?.is_some_and(|now| stays(&now)) {
        return Ok(false);
    }
    place(path, record, unsynced).map(|()| true)
}

/// The record that reads at `path`, which is a JSON object. Nothing
/// there answers none, as does what is no JSON, which a power loss
/// may leave of a record unsynced, and JSON that is no object: no
/// stop, so whoever reads a place by this weighs and marks records.
///
/// # Errors
///
/// Why what is there couldn't be read, naming it. It may be whole, a
/// stop since resumed or widened, so it is never taken for one to
/// write over.
pub(crate) fn there(path: &Path) -> io::Result<Option<Value>> {
    match fs::read(path) {
        Ok(read) => Ok(serde_json::from_slice(&read).ok().filter(Value::is_object)),
        // No record is kept under this name yet.
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io::Error::new(
            error.kind(),
            format!(
                "what is kept at {} can't be read, so it is left as it is: {error}",
                path.display()
            ),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::{Cell, RefCell};
    use std::os::fd::AsRawFd;
    use std::path::PathBuf;

    mod holding;
    mod marking;
    mod shadowed;
    mod stopping;

    /// What was there as a sync was asked.
    #[derive(Debug, PartialEq, Eq)]
    enum Synced {
        /// A record, under this name then and holding this many bytes.
        Record(String, u64),
        /// A folder, holding the files of these names.
        Folder(Vec<String>),
    }

    /// What a case has refused its sync.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Refused {
        Records,
        Folders,
        Both,
    }

    thread_local! {
        /// Each thing the case on this thread had synced, in order.
        static SYNCED: RefCell<Vec<Synced>> = const { RefCell::new(Vec::new()) };
        /// What the case on this thread has refused its sync, if any.
        static REFUSED: Cell<Option<Refused>> = const { Cell::new(None) };
        /// Each warning said of a record the case on this thread placed.
        static WARNED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    /// Notes a warning said of a record placed on this thread.
    pub(super) fn warned(line: &str) {
        WARNED.with_borrow_mut(|all| all.push(line.to_owned()));
    }

    /// Notes a sync of `file` with what it holds now, and refuses it
    /// where the case on this thread has such a sync refused. What
    /// the note itself can't read is no sync's failure, so it ends the
    /// case saying so. Whether its folder is held then is noted too,
    /// for a case that watches that (src/placed/hold.rs).
    pub(super) fn noted(file: &File) -> io::Result<()> {
        let asked = |file: &File| file.metadata().expect("what is synced can be asked of");
        let folder = asked(file).is_dir();
        let open = format!("/proc/self/fd/{}", file.as_raw_fd());
        let path = fs::read_link(&open).expect("/proc names what is open");
        hold::tests::noted(if folder { &path } else { folder_of(&path) });
        let synced = if folder {
            let mut names: Vec<String> = fs::read_dir(open)
                .expect("/proc lists an open folder")
                .map(|entry| entry.expect("and each file in it"))
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            Synced::Folder(names)
        } else {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            Synced::Record(name.into_owned(), asked(file).len())
        };
        SYNCED.with_borrow_mut(|all| all.push(synced));
        match (REFUSED.get(), folder) {
            (Some(Refused::Records | Refused::Both), false) => {
                Err(io::Error::other("a record that won't sync"))
            }
            (Some(Refused::Folders | Refused::Both), true) => {
                Err(io::Error::other("a folder that won't sync"))
            }
            _ => Ok(()),
        }
    }

    /// What `act` answers with `refused` refused its sync, what was
    /// synced and said before it forgotten, and what it had synced.
    fn refusing<T>(refused: Option<Refused>, act: impl FnOnce() -> T) -> (T, Vec<Synced>) {
        SYNCED.take();
        WARNED.take();
        REFUSED.set(refused);
        let answered = act();
        REFUSED.set(None);
        (answered, SYNCED.take())
    }

    /// What `act` answers, and each warning said of what it placed on
    /// this thread, what was said before it forgotten.
    pub(crate) fn said<T>(act: impl FnOnce() -> T) -> (T, Vec<String>) {
        WARNED.take();
        let answered = act();
        (answered, WARNED.take())
    }

    /// As [`refusing`], answering too each warning said of what `act`
    /// placed.
    fn placing<T>(
        refused: Option<Refused>,
        act: impl FnOnce() -> T,
    ) -> (T, Vec<String>, Vec<Synced>) {
        let (answered, synced) = refusing(refused, act);
        (answered, WARNED.take(), synced)
    }

    /// A stops folder of its own.
    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("pineapple-placed-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder is made");
        folder
    }

    fn read(path: &Path) -> Value {
        serde_json::from_str(&fs::read_to_string(path).expect("a record is there"))
            .expect("and reads")
    }

    /// The syncs that put `record` in place whole under `name`: the
    /// record once all of it is written, under the name `synced_as`,
    /// which is `name` where it took its place first and the name
    /// beside it otherwise; and then its folder once the record is in
    /// it under `name` and nothing is beside it.
    fn whole_syncs(record: &Value, synced_as: &str, name: &str) -> Vec<Synced> {
        let bytes = u64::try_from(format!("{record:#}\n").len()).expect("a length");
        vec![
            Synced::Record(synced_as.to_owned(), bytes),
            Synced::Folder(vec![name.to_owned()]),
        ]
    }

    /// As [`whole_syncs`], of a record synced before it takes its place.
    fn syncs_beside(record: &Value, name: &str) -> Vec<Synced> {
        whole_syncs(record, &name.replace(".json", ".new"), name)
    }

    #[test]
    fn a_record_is_synced_once_written_and_its_folder_once_it_is_in_place() {
        let folder = scratch("synced");
        let path = folder.join("stop-1.json");
        let record = json!({"id": "stop-1"});
        // What a writer cut off left beside the place, longer than the
        // record, is written over whole and never joined to it.
        fs::write(path.with_extension("new"), "x".repeat(4096)).expect("a record left beside");
        let (placed, said, synced) = placing(None, || place(&path, &record, Unsynced::Left));
        assert!(
            placed.is_ok() && said.is_empty() && synced == syncs_beside(&record, "stop-1.json"),
            "the record is synced with all of it written, before it takes its place, and \
             its folder once the record is in it and nothing beside, and nothing is said: \
             {placed:?} {said:?} {synced:?}"
        );
        assert!(read(&path) == record, "and it is in place: {}", read(&path));
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_to_be_left_unsynced_never_takes_the_place_of_the_one_there() {
        let folder = scratch("unsynced");
        let path = folder.join("stop-1.json");
        let first = json!({"id": "stop-1", "resumed": null});
        place(&path, &first, Unsynced::Placed).expect("the first is placed");
        let wider = json!({"id": "stop-1", "resumed": null, "reaches": ["everything"]});
        let (placed, said, synced) = placing(Some(Refused::Records), || {
            place(&path, &wider, Unsynced::Left)
        });
        let names = format!(
            "the record written for {} couldn't be synced, so the one there is left: \
             a record that won't sync",
            path.display()
        );
        assert!(
            placed.as_ref().is_err_and(|why| why.to_string() == names)
                && said.is_empty()
                && synced == syncs_beside(&wider, "stop-1.json")[..1],
            "a record to be left where its sync fails is answered as unwritten, naming \
             it and that it was the sync, its folder not reached: {placed:?} {said:?} \
             {synced:?}"
        );
        assert!(
            read(&path) == first && !path.with_extension("new").exists(),
            "and the record there is left as it was, whole, with nothing left beside \
             it: {}",
            read(&path)
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_to_stand_or_be_placed_is_put_in_place_though_its_sync_fails() {
        let folder = scratch("unsynced-first");
        let path = folder.join("stop-1.json");
        let record = json!({"id": "stop-1", "resumed": null});
        let names = |line: &String| {
            line.contains(&path.display().to_string())
                && line
                    .ends_with("may not last, as it couldn't be synced: a record that won't sync")
        };
        for (unsynced, synced_as) in [
            (Unsynced::Stands, "stop-1.json"),
            (Unsynced::Placed, "stop-1.new"),
        ] {
            let (placed, said, synced) =
                placing(Some(Refused::Records), || place(&path, &record, unsynced));
            assert!(
                placed.is_ok()
                    && said.len() == 1
                    && said.iter().all(names)
                    && synced == whole_syncs(&record, synced_as, "stop-1.json")
                    && read(&path) == record
                    && !path.with_extension("new").exists(),
                "a record to be in place though its sync fails ({unsynced:?}) is, synced \
                 as {synced_as}, in its place already only where it is to stand first, \
                 its folder synced after, and that it may not last is said once: \
                 {placed:?} {said:?} {synced:?}"
            );
            let (again, said, _) = placing(Some(Refused::Both), || place(&path, &record, unsynced));
            assert!(
                again.is_ok()
                    && said.len() == 2
                    && names(&said[0])
                    && said[1]
                        .ends_with("as its folder couldn't be synced: a folder that won't sync"),
                "and where neither it nor its folder syncs ({unsynced:?}), as on a disk \
                 that fails, each is said, the record first: {again:?} {said:?}"
            );
            fs::remove_file(&path).expect("the record is there to remove");
        }
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_whose_folder_cant_be_synced_is_in_place_and_that_is_said() {
        let folder = scratch("folder-unsynced");
        let path = folder.join("stop-1.json");
        let record = json!({"id": "stop-1"});
        let (placed, said, synced) = placing(Some(Refused::Folders), || {
            place(&path, &record, Unsynced::Left)
        });
        let names = |line: &String| {
            line.contains(&path.display().to_string())
                && line.ends_with("as its folder couldn't be synced: a folder that won't sync")
        };
        assert!(
            placed.is_ok()
                && said.len() == 1
                && said.iter().all(names)
                && synced == syncs_beside(&record, "stop-1.json")
                && read(&path) == record,
            "the record is in place, so it isn't answered as unwritten, and why its \
             folder couldn't be synced is said: {placed:?} {said:?} {synced:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_that_cant_be_renamed_into_place_leaves_nothing_beside_it() {
        let folder = scratch("unrenamed");
        let path = folder.join("stop-1.json");
        fs::create_dir(&path).expect("a folder where the record goes");
        let record = json!({"id": "stop-1"});
        for (unsynced, syncs) in [
            (Unsynced::Left, 1),
            (Unsynced::Placed, 1),
            (Unsynced::Stands, 0),
            (Unsynced::Waits, 0),
        ] {
            let (placed, said, synced) = placing(None, || place(&path, &record, unsynced));
            assert!(
                placed.is_err()
                    && said.is_empty()
                    && synced == syncs_beside(&record, "stop-1.json")[..syncs]
                    && path.is_dir()
                    && !path.with_extension("new").exists(),
                "a record written, and synced where that comes first, that can't take \
                 its place, a folder being there, is answered as unwritten \
                 ({unsynced:?}), and isn't left beside it: {placed:?} {said:?} {synced:?}"
            );
        }
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_takes_the_place_of_the_one_there_and_is_never_written_into_it() {
        let folder = scratch("replaced");
        let path = folder.join("stop-1.json");
        let record = json!({"id": "stop-1", "resumed": {"at": 2}});
        for unsynced in [
            Unsynced::Left,
            Unsynced::Placed,
            Unsynced::Stands,
            Unsynced::Waits,
        ] {
            fs::write(&path, "the record before").expect("a record there");
            // A second name for the record there reads what it holds
            // whatever takes its place since.
            let before = folder.join("before");
            fs::hard_link(&path, &before).expect("a second name for it");
            let placed = place(&path, &record, unsynced);
            let held = fs::read_to_string(&before).expect("the record before reads");
            assert!(
                placed.is_ok() && held == "the record before" && read(&path) == record,
                "a record ({unsynced:?}) is written beside the one there and takes \
                 its place whole, so nothing reading the one there ever finds it \
                 emptied or half written: {placed:?} {held:?}"
            );
            fs::remove_file(&before).expect("the second name is there to remove");
        }
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_that_cant_be_written_beside_its_place_is_answered_each_time() {
        let folder = scratch("unwritten");
        let path = folder.join("stop-1.json");
        let first = json!({"id": "stop-1", "resumed": null});
        place(&path, &first, Unsynced::Placed).expect("the first is placed");
        // A folder that holds something can't be written over, nor
        // removed as a file is.
        let beside = path.with_extension("new");
        fs::create_dir(&beside).expect("a folder beside the record");
        fs::write(beside.join("held"), "").expect("something in it");
        let record = json!({"id": "stop-1", "resumed": {"at": 2}});
        for unsynced in [
            Unsynced::Left,
            Unsynced::Placed,
            Unsynced::Stands,
            Unsynced::Waits,
        ] {
            let (placed, said, synced) = placing(None, || {
                [(); 2].map(|()| place(&path, &record, unsynced).is_err())
            });
            assert!(
                placed == [true; 2]
                    && said.is_empty()
                    && synced.is_empty()
                    && read(&path) == first
                    && beside.join("held").exists(),
                "a record ({unsynced:?}) that can't be written beside its place, what \
                 is there being neither written over nor removed, is answered as \
                 unwritten, and so again, with nothing synced and the record there \
                 left as it was: {placed:?} {said:?} {synced:?}"
            );
        }
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_under_a_bare_name_is_in_the_folder_it_is_run_from() {
        assert!(
            folder_of(Path::new("stop-1.json")) == Path::new(".")
                && folder_of(Path::new("stops/stop-1.json")) == Path::new("stops"),
            "a bare name's folder is the one run from, not the empty path, which \
             can't be opened to sync: {:?}",
            folder_of(Path::new("stop-1.json"))
        );
    }

    /// A stop as a reader keeps it.
    fn said_stop() -> Value {
        json!({"id": "s1", "shadow": false, "reaches": ["pr:example/shop#12"],
            "heard_at": 1, "fell_back": false, "by_joel": false, "resumed": null})
    }

    #[test]
    fn a_stop_kept_resumed_or_widened_is_synced_into_place_each_time() {
        let state = scratch("callers");
        let stops = state.join("stops");
        let said = said_stop();
        let (kept, at_keep) = refusing(None, || crate::record::keep(&stops, "s1", &said));
        let words = crate::vocabulary::Words::default();
        let widen = json!({"ask": "widen", "key": "pineapple:s1"});
        let (widened, at_widen) = refusing(None, || crate::acts::press(&state, &widen, 5, &words));
        let wide = read(&stops.join("s1.json"));
        let (resumed, at_resume) =
            refusing(None, || crate::resume::resume(&stops, "s1", 7, "joel"));
        let over = read(&stops.join("s1.json"));
        assert!(
            kept.as_ref().is_ok_and(|kept| *kept)
                && widened.is_ok()
                && resumed.is_ok()
                && at_keep == whole_syncs(&said, "s1.json", "s1.json")
                && at_widen == syncs_beside(&wide, "s1.json")
                && at_resume == syncs_beside(&over, "s1.json")
                && wide["reaches"] == json!(["everything"])
                && !over["resumed"].is_null(),
            "a stop kept, widened and resumed is synced once whole each time, and its \
             folder once it is in place: a stop kept once it stands, so no sync keeps \
             it from standing, and one widened or resumed before it takes its place: \
             {kept:?} \
             {widened:?} {resumed:?} {at_keep:?} {at_widen:?} {at_resume:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn a_stop_is_kept_and_resumed_unsynced_with_a_warning_and_never_widened_so() {
        let state = scratch("callers-unsynced");
        let stops = state.join("stops");
        let said = said_stop();
        let records = Some(Refused::Records);
        let standing = || -> Vec<String> {
            let stands = crate::resume::standing(&stops);
            stands.into_iter().map(|stop| stop.id).collect()
        };
        let warns = |said: &[String]| {
            let at = stops.join("s1.json").display().to_string();
            said.len() == 1 && said[0].contains(&at) && said[0].contains("may not last, as it ")
        };
        let (kept, told, _) = placing(records, || crate::record::keep(&stops, "s1", &said));
        assert!(
            kept.as_ref().is_ok_and(|kept| *kept) && warns(&told) && standing() == ["s1"],
            "a stop said is kept though its record can't be synced, so it stands, and \
             that it may not last is said: {kept:?} {told:?}"
        );
        let words = crate::vocabulary::Words::default();
        let widen = json!({"ask": "widen", "key": "pineapple:s1"});
        let (widened, told, _) = placing(records, || crate::acts::press(&state, &widen, 5, &words));
        let left = read(&stops.join("s1.json"));
        assert!(
            widened
                .as_ref()
                .is_err_and(|refused| refused.code == "failed"
                    && refused
                        .message
                        .contains("couldn't be synced, so the one there is left"))
                && told.is_empty()
                && left == said
                && !stops.join("s1.new").exists(),
            "widening it then is answered as failed for the sync, and it stands as it \
             did, nothing left beside it: {widened:?} {told:?} {left}"
        );
        let (resumed, told, _) =
            placing(records, || crate::resume::resume(&stops, "s1", 7, "joel"));
        let over = read(&stops.join("s1.json"));
        assert!(
            resumed
                .as_ref()
                .is_ok_and(|resumed| resumed.ended == ["s1"])
                && warns(&told)
                && over["resumed"] == json!({"at": 7, "by": "joel"})
                && standing().is_empty(),
            "and resuming it ends it, as Joel asked, its record whole in place and \
             marked resumed, saying that the record may not last: {resumed:?} {told:?} \
             {over}"
        );
        let _ = fs::remove_dir_all(&state);
    }

    /// Keeps `there` in `state` as the stop of a saying waved through
    /// as a joke, with its alert, and answers the press of Stop on it.
    fn joked(state: &Path, there: &Value) -> Value {
        crate::record::keep(&state.join("stops"), "slack:C1:2.0", there).expect("a stop is kept");
        let joke = json!({"key": "slack:C1:2.0", "thread": "slack:C1:1.0",
            "verdict": "waved:joke", "heard_at": 10, "by_joel": false, "shadow": false,
            "text": "pineapple override jk", "author": "U0OTHER001", "link": "",
            "reaches": [], "would_reach": ["pr:example/shop#12"], "would_fall_back": false});
        crate::record::append(&state.join("decisions.jsonl"), &joke).expect("its alert");
        json!({"ask": "stop", "key": "pineapple:joke:slack:C1:1.0"})
    }

    #[test]
    fn a_stop_pressed_over_one_resumed_stands_first_though_it_cant_be_synced() {
        let state = scratch("pressed-unsynced");
        let stops = state.join("stops");
        let mut there = said_stop();
        there["id"] = json!("slack:C1:2.0");
        there["resumed"] = json!({"at": 7, "by": "joel"});
        let stop = joked(&state, &there);
        let words = crate::vocabulary::Words::default();
        let (pressed, told, synced) = placing(Some(Refused::Records), || {
            crate::acts::press(&state, &stop, 20, &words)
        });
        let made = read(&stops.join("slack-C1-2.0.json"));
        let name = "slack-C1-2.0.json";
        assert!(
            pressed == Ok(json!({"stopped": "slack:C1:2.0"}))
                && made["stopped_by"] == "joel"
                && made["resumed"].is_null()
                && synced == whole_syncs(&made, name, name)
                && told.len() == 1
                && told[0].contains("may not last, as it "),
            "a stop Joel presses over one resumed takes its place before it is synced, as \
             a stop said does, so it stands though the record can't be synced, and that \
             it may not last is said: {pressed:?} {made} {synced:?} {told:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn a_stop_said_over_a_record_that_isnt_one_is_kept_and_one_that_reads_is_left() {
        let folder = scratch("unread");
        let said = json!({"id": "slack:C1:1.0", "resumed": null});
        for torn in ["", "{\"id\": \"slack:C1:1.0\", \"resu", "\u{0}\u{0}"] {
            fs::write(folder.join("slack-C1-1.0.json"), torn).expect("a torn record");
            let kept = crate::record::keep(&folder, "slack:C1:1.0", &said);
            assert!(
                kept.as_ref().is_ok_and(|kept| *kept)
                    && read(&folder.join("slack-C1-1.0.json")) == said,
                "a record reading {torn:?} stands for no stop, so the stop said is kept \
                 over it: {kept:?}"
            );
        }
        let resumed = json!({"id": "slack:C1:1.0", "resumed": {"at": 2}});
        let (again, synced) = refusing(None, || {
            crate::record::keep(&folder, "slack:C1:1.0", &resumed)
        });
        assert!(
            again.as_ref().is_ok_and(|kept| !*kept)
                && read(&folder.join("slack-C1-1.0.json")) == said
                && synced.is_empty(),
            "and a record that reads is left as it stands, with nothing synced, the \
             stop said again being the same stop: {again:?} {synced:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_stop_said_where_what_is_kept_cant_be_read_is_answered_and_nothing_written() {
        let folder = scratch("barred");
        // A link to itself can't be read, and a record renamed over it
        // would take its place, as over a file barred to this login.
        let path = folder.join("s1.json");
        std::os::unix::fs::symlink("s1.json", &path).expect("a link to itself");
        let kept = crate::record::keep(&folder, "s1", &json!({"id": "s1", "resumed": null}));
        let left = fs::symlink_metadata(&path).is_ok_and(|there| there.file_type().is_symlink());
        let why = kept
            .as_ref()
            .map_or_else(ToString::to_string, |_| String::new());
        assert!(
            why.contains(&format!("what is kept at {} can't be read", path.display()))
                && left
                && !folder.join("s1.new").exists(),
            "what is there and can't be read may be a stop whole, resumed or widened, \
             so that it can't be read, and where, is the answer and nothing is written \
             over it or beside it: {kept:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }
}
