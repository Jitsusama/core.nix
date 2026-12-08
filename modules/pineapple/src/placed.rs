//! Putting a stop's record in place so it outlasts a power loss. A
//! record that can't be read stands for no stop wherever stops are
//! acted on, so one left empty or torn would end a stop nobody resumed,
//! and one in the way of a stop said again would keep it from standing.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use serde_json::Value;

/// Puts `record` in place at `path` whole: written to a file beside it,
/// synced, and only then renamed into place, so nothing reading the
/// folder finds one half written, and a machine that loses power keeps
/// the record that was there or this one, never an empty one. Its
/// folder is synced after, so the record's name outlasts a power loss
/// too. Where that last sync fails the record is in place all the same,
/// so it is journalled and isn't answered as a failure, which would
/// have a caller take a stop that stands for one that doesn't.
///
/// # Errors
///
/// Why the record couldn't be written, synced or put in place; what
/// was there before is then left as it was.
pub(crate) fn place(path: &Path, record: &Value) -> io::Result<()> {
    place_by(path, record, File::sync_all)
}

/// As [`place`], syncing the record and then its folder by `sync`.
fn place_by(path: &Path, record: &Value, sync: fn(&File) -> io::Result<()>) -> io::Result<()> {
    let written = path.with_extension("new");
    let mut file = File::create(&written)?;
    file.write_all(format!("{record:#}\n").as_bytes())?;
    sync(&file)?;
    fs::rename(&written, path)?;
    let folder = path.parent().unwrap_or(Path::new("."));
    if let Err(error) = File::open(folder).and_then(|folder| sync(&folder)) {
        eprintln!(
            "<4>a record put in place at {} may not outlast a power loss, as its folder \
             couldn't be synced: {error}",
            path.display()
        );
    }
    Ok(())
}

/// Whether what is at `path` reads as a record. One that doesn't, as
/// a power loss could leave one written before records were synced,
/// isn't left in the way of a stop said: nothing takes it for a stop.
pub(crate) fn reads(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|text| serde_json::from_str::<Value>(&text).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::RefCell;
    use std::path::PathBuf;

    thread_local! {
        /// Whether each thing the case on this thread had synced was a
        /// folder, in the order they were.
        static SYNCED: RefCell<Vec<bool>> = const { RefCell::new(Vec::new()) };
    }

    /// Notes a sync of `file`, and answers whether it is a folder.
    fn noted(file: &File) -> io::Result<bool> {
        let folder = file.metadata()?.is_dir();
        SYNCED.with_borrow_mut(|synced| synced.push(folder));
        Ok(folder)
    }

    fn syncs(file: &File) -> io::Result<()> {
        noted(file).map(|_folder| ())
    }

    fn syncs_no_record(file: &File) -> io::Result<()> {
        if noted(file)? {
            return Ok(());
        }
        Err(io::Error::other("a record that won't sync"))
    }

    fn syncs_no_folder(file: &File) -> io::Result<()> {
        if noted(file)? {
            return Err(io::Error::other("a folder that won't sync"));
        }
        Ok(())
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

    #[test]
    fn a_record_is_synced_and_then_its_folder_once_it_is_in_place() {
        let folder = scratch("synced");
        let path = folder.join("stop-1.json");
        let placed = place_by(&path, &json!({"id": "stop-1"}), syncs);
        let synced = SYNCED.take();
        assert!(
            placed.is_ok() && synced == [false, true],
            "the record is synced, and its folder after: {placed:?} {synced:?}"
        );
        assert!(
            read(&path) == json!({"id": "stop-1"}) && !path.with_extension("new").exists(),
            "and it is in place, nothing left beside it"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_that_cant_be_synced_never_takes_the_place_of_the_one_there() {
        let folder = scratch("unsynced");
        let path = folder.join("stop-1.json");
        place(&path, &json!({"id": "stop-1", "resumed": null})).expect("the first is placed");
        let resumed = json!({"id": "stop-1", "resumed": {"at": 2}});
        let placed = place_by(&path, &resumed, syncs_no_record);
        let synced = SYNCED.take();
        assert!(
            placed.is_err() && synced == [false],
            "a record whose sync fails is answered as unwritten, its folder not \
             reached: {placed:?} {synced:?}"
        );
        assert!(
            read(&path)["resumed"].is_null(),
            "and the record there is left as it was, whole: {}",
            read(&path)
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_whose_folder_cant_be_synced_is_in_place_all_the_same() {
        let folder = scratch("folder-unsynced");
        let path = folder.join("stop-1.json");
        let placed = place_by(&path, &json!({"id": "stop-1"}), syncs_no_folder);
        let synced = SYNCED.take();
        assert!(
            placed.is_ok() && synced == [false, true] && read(&path)["id"] == "stop-1",
            "the record is in place, so it isn't answered as unwritten: {placed:?} {synced:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_stop_said_over_a_record_that_cant_be_read_is_kept_and_one_that_reads_is_left() {
        let folder = scratch("unread");
        let said = json!({"id": "slack:C1:1.0", "resumed": null});
        for torn in ["", "{\"id\": \"slack:C1:1.0\", \"resu"] {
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
}
