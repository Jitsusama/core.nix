//! Putting a stop's record in place so it outlasts a power loss, on the
//! machine that keeps, resumes or widens it. A record that can't be
//! read stands for no stop wherever stops are acted on, so one left
//! empty or torn would end a stop nobody resumed, and one in the way of
//! a stop said again would keep it from standing. The copy another
//! machine is given, by a stop's carrier or a stop on everything, is
//! written there by a script of its own and isn't synced yet.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use serde_json::Value;

/// What a record is put in place over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Over {
    /// A record that reads: the stop as it stands, being resumed or
    /// widened. It is left there unless the new one is synced, since
    /// the stop it says stands holds either way.
    Record,
    /// Nothing that reads as a record: a stop being said. One that may
    /// not outlast a power loss holds where none would hold nothing,
    /// so where only its sync fails it is put in place all the same.
    Nothing,
}

/// Puts `record` in place at `path` whole: written to a file beside it,
/// synced, and only then renamed into place, so nothing reading the
/// folder finds one half written, and a machine that loses power keeps
/// the record that was there or this one, never an empty one. Its
/// folder is synced after, so the record's name outlasts a power loss
/// too. Where that last sync fails the record is in place all the same,
/// as is one put `over` nothing whose own sync failed, so it is said on
/// the error output and isn't answered as a failure, which would have
/// a caller take a stop that stands for one that doesn't.
///
/// # Errors
///
/// Why the record couldn't be written or put in place, or, `over` a
/// record, synced; what was there before is then left as it was, and
/// nothing beside it.
pub(crate) fn place(path: &Path, record: &Value, over: Over) -> io::Result<()> {
    place_saying(path, record, over, &mut |line| crate::record::warned(line))
}

/// As [`place`], saying by `say` what it couldn't sync.
fn place_saying(
    path: &Path,
    record: &Value,
    over: Over,
    say: &mut dyn FnMut(&str),
) -> io::Result<()> {
    let written = path.with_extension("new");
    let put = write(&written, record).and_then(|unsynced| match (unsynced, over) {
        (Some(error), Over::Record) => Err(error),
        (unsynced, _) => fs::rename(&written, path).map(|()| unsynced),
    });
    let unsynced = match put {
        Ok(unsynced) => unsynced,
        Err(error) => {
            // Whole where only its sync or its rename failed, and what
            // reads every file beside a stop's would take it for the
            // record, so it isn't left. Where it can't be removed
            // either, the next record placed here is written over it.
            let _ = fs::remove_file(&written);
            return Err(error);
        }
    };
    let folder = File::open(folder_of(path)).and_then(|folder| synced(&folder));
    for (what, why) in [("it", unsynced), ("its folder", folder.err())] {
        if let Some(why) = why {
            say(&format!(
                "a record put in place at {} may not outlast a power loss, as {what} \
                 couldn't be synced: {why}",
                path.display()
            ));
        }
    }
    Ok(())
}

/// Writes `record` at `written` whole and syncs it, answering why it
/// couldn't be synced where that alone failed.
fn write(written: &Path, record: &Value) -> io::Result<Option<io::Error>> {
    let mut file = File::create(written)?;
    file.write_all(format!("{record:#}\n").as_bytes())?;
    Ok(synced(&file).err())
}

/// Syncs `file`. Where this is built for its tests each sync is noted
/// first, on the thread that asks it, so a case of what keeps, resumes
/// or widens a stop can see its record synced, and can have a sync
/// refused: what the note answers then stands for the sync's own
/// failure.
fn synced(file: &File) -> io::Result<()> {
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

/// Whether a record that reads is at `path`. Nothing there answers no,
/// and so does what is there and isn't a record, as a power loss could
/// leave one written before records were synced: nothing takes that
/// for a stop, so it isn't left in the way of one said.
///
/// # Errors
///
/// Why what is there couldn't be read, naming it. It may be whole, a
/// stop since resumed or widened, so it is never taken for one to
/// write over.
pub(crate) fn whole(path: &Path) -> io::Result<bool> {
    match fs::read(path) {
        Ok(read) => Ok(serde_json::from_slice::<Value>(&read).is_ok()),
        // No record is kept under this name yet.
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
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

    /// What was there as a sync was asked.
    #[derive(Debug, PartialEq, Eq)]
    enum Synced {
        /// A record, holding this many bytes.
        Record(u64),
        /// A folder, holding the files of these names.
        Folder(Vec<String>),
    }

    /// What a case has refused its sync.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Refused {
        Records,
        Folders,
    }

    thread_local! {
        /// Each thing the case on this thread had synced, in order.
        static SYNCED: RefCell<Vec<Synced>> = const { RefCell::new(Vec::new()) };
        /// What the case on this thread has refused its sync, if any.
        static REFUSED: Cell<Option<Refused>> = const { Cell::new(None) };
    }

    /// Notes a sync of `file` with what it holds now, and refuses it
    /// where the case on this thread has such a sync refused.
    pub(super) fn noted(file: &File) -> io::Result<()> {
        let folder = file.metadata()?.is_dir();
        let synced = if folder {
            let mut names: Vec<String> =
                fs::read_dir(format!("/proc/self/fd/{}", file.as_raw_fd()))?
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect();
            names.sort();
            Synced::Folder(names)
        } else {
            Synced::Record(file.metadata()?.len())
        };
        SYNCED.with_borrow_mut(|all| all.push(synced));
        match REFUSED.get() {
            Some(Refused::Records) if !folder => Err(io::Error::other("a record that won't sync")),
            Some(Refused::Folders) if folder => Err(io::Error::other("a folder that won't sync")),
            _ => Ok(()),
        }
    }

    /// What `act` answers with `refused` refused its sync, what was
    /// synced before it forgotten, and what it had synced.
    fn refusing<T>(refused: Option<Refused>, act: impl FnOnce() -> T) -> (T, Vec<Synced>) {
        SYNCED.take();
        REFUSED.set(refused);
        let answered = act();
        REFUSED.set(None);
        (answered, SYNCED.take())
    }

    /// As [`refusing`], `act` placing by a `say` whose lines are
    /// answered too.
    fn placing(
        refused: Option<Refused>,
        act: impl FnOnce(&mut dyn FnMut(&str)) -> io::Result<()>,
    ) -> (io::Result<()>, Vec<String>, Vec<Synced>) {
        let mut said = Vec::new();
        let (placed, synced) = refusing(refused, || act(&mut |line| said.push(line.to_owned())));
        (placed, said, synced)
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
    /// record once all of it is written, and then its folder once the
    /// record is in it under that name and nothing is beside it.
    fn whole_syncs(record: &Value, name: &str) -> Vec<Synced> {
        let bytes = u64::try_from(format!("{record:#}\n").len()).expect("a length");
        vec![Synced::Record(bytes), Synced::Folder(vec![name.to_owned()])]
    }

    #[test]
    fn a_record_is_synced_once_written_and_its_folder_once_it_is_in_place() {
        let folder = scratch("synced");
        let path = folder.join("stop-1.json");
        let record = json!({"id": "stop-1"});
        let (placed, said, synced) =
            placing(None, |say| place_saying(&path, &record, Over::Record, say));
        assert!(
            placed.is_ok() && said.is_empty() && synced == whole_syncs(&record, "stop-1.json"),
            "the record is synced with all of it written, and its folder once the record \
             is in it and nothing beside, and nothing is said: {placed:?} {said:?} {synced:?}"
        );
        assert!(read(&path) == record, "and it is in place: {}", read(&path));
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_that_cant_be_synced_never_takes_the_place_of_the_one_there() {
        let folder = scratch("unsynced");
        let path = folder.join("stop-1.json");
        let first = json!({"id": "stop-1", "resumed": null});
        place(&path, &first, Over::Nothing).expect("the first is placed");
        let resumed = json!({"id": "stop-1", "resumed": {"at": 2}});
        let (placed, said, synced) = placing(Some(Refused::Records), |say| {
            place_saying(&path, &resumed, Over::Record, say)
        });
        assert!(
            placed.is_err()
                && said.is_empty()
                && synced == whole_syncs(&resumed, "stop-1.json")[..1],
            "a record put over one that stands is answered as unwritten where its sync \
             fails, its folder not reached: {placed:?} {said:?} {synced:?}"
        );
        assert!(
            read(&path) == first && !path.with_extension("new").exists(),
            "and the record there is left as it was, whole, with nothing left beside it \
             that reads as the stop resumed: {}",
            read(&path)
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_stop_said_where_none_stands_is_put_in_place_though_its_sync_fails() {
        let folder = scratch("unsynced-first");
        let path = folder.join("stop-1.json");
        let record = json!({"id": "stop-1", "resumed": null});
        let (placed, said, synced) = placing(Some(Refused::Records), |say| {
            place_saying(&path, &record, Over::Nothing, say)
        });
        let names = |line: &String| {
            line.contains(&path.display().to_string())
                && line.ends_with("as it couldn't be synced: a record that won't sync")
        };
        assert!(
            placed.is_ok()
                && said.len() == 1
                && said.iter().all(names)
                && synced == whole_syncs(&record, "stop-1.json")
                && read(&path) == record
                && !path.with_extension("new").exists(),
            "a stop said where nothing stands holds unsynced where it would hold \
             nothing unwritten: it is in place, its folder synced after, and that it \
             may not outlast a power loss is said: {placed:?} {said:?} {synced:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_whose_folder_cant_be_synced_is_in_place_and_that_is_said() {
        let folder = scratch("folder-unsynced");
        let path = folder.join("stop-1.json");
        let record = json!({"id": "stop-1"});
        let (placed, said, synced) = placing(Some(Refused::Folders), |say| {
            place_saying(&path, &record, Over::Record, say)
        });
        let names = |line: &String| {
            line.contains(&path.display().to_string())
                && line.ends_with("as its folder couldn't be synced: a folder that won't sync")
        };
        assert!(
            placed.is_ok()
                && said.len() == 1
                && said.iter().all(names)
                && synced == whole_syncs(&record, "stop-1.json")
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
        for over in [Over::Record, Over::Nothing] {
            let (placed, said, synced) =
                placing(None, |say| place_saying(&path, &record, over, say));
            assert!(
                placed.is_err()
                    && said.is_empty()
                    && synced == whole_syncs(&record, "stop-1.json")[..1]
                    && path.is_dir()
                    && !path.with_extension("new").exists(),
                "a record written and synced that can't take its place, a folder being \
                 there, is answered as unwritten over {over:?}, and isn't left beside \
                 it: {placed:?} {said:?} {synced:?}"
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
                && at_keep == whole_syncs(&said, "s1.json")
                && at_widen == whole_syncs(&wide, "s1.json")
                && at_resume == whole_syncs(&over, "s1.json")
                && wide["reaches"] == json!(["everything"])
                && !over["resumed"].is_null(),
            "a stop kept, widened and resumed is synced once whole each time, and its \
             folder once it is in place: {kept:?} {widened:?} {resumed:?} {at_keep:?} \
             {at_widen:?} {at_resume:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn a_stop_is_kept_unsynced_and_one_that_stands_is_never_resumed_or_widened_so() {
        let state = scratch("callers-unsynced");
        let stops = state.join("stops");
        let said = said_stop();
        let records = Some(Refused::Records);
        let (kept, _) = refusing(records, || crate::record::keep(&stops, "s1", &said));
        let stands = read(&stops.join("s1.json"));
        let words = crate::vocabulary::Words::default();
        let widen = json!({"ask": "widen", "key": "pineapple:s1"});
        let (widened, _) = refusing(records, || crate::acts::press(&state, &widen, 5, &words));
        let (resumed, _) = refusing(records, || crate::resume::resume(&stops, "s1", 7, "joel"));
        let left = read(&stops.join("s1.json"));
        assert!(
            kept.as_ref().is_ok_and(|kept| *kept)
                && stands == said
                && widened.is_err()
                && resumed.is_err()
                && left == said
                && !stops.join("s1.new").exists(),
            "a stop said is kept though its record can't be synced, so it stands; \
             widening it or resuming it then is answered as failed and it stands as \
             it did, nothing left beside it: {kept:?} {widened:?} {resumed:?} {left}"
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
        let again = crate::record::keep(&folder, "slack:C1:1.0", &resumed);
        assert!(
            again.as_ref().is_ok_and(|kept| !*kept)
                && read(&folder.join("slack-C1-1.0.json")) == said,
            "and a record that reads is left as it stands, the stop said again being \
             the same stop: {again:?}"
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
