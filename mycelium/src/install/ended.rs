//! What a far end keeps as it ends for a build installed since it
//! began: the build it ran as, the build it ended for and how many
//! ends in a row ended so, in one file for each name a link key
//! bears, under its machine's state folder. An end doesn't choose the
//! build its dialler's next dial starts: a link key's command, or a
//! program, names one, and may name it by a path of its own whatever
//! the search path names first. So the end started next reads what
//! the last kept, and where it runs as that same build and hears that
//! same build installed, ending for it changed nothing: it says so,
//! with what mends it.

use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// The folder of a machine's state where endings are kept.
const FOLDER: &str = "ended-for";

/// The file this process keeps its ending in, where it was told one.
static KEPT_IN: OnceLock<PathBuf> = OnceLock::new();

/// Tells this process, the far end of a link, that its machine's node
/// keeps its state in `state` and that the key its link was let in by
/// bears the name `from`, none where no key did, so that what it ends
/// for is kept there under that name: an end one machine's key starts
/// reads nothing of another's. A name that is no file's name keeps
/// nothing. Told once, as the process starts: a later word changes
/// nothing.
pub fn keep_in(state: &Path, from: Option<&str>) {
    if let Some(file) = file_for(state, from) {
        let _ = KEPT_IN.set(file);
    }
}

/// The file under `state` that holds what an end ended for whose
/// link's key bears the name `from`, or bears none: `from.NAME`, and
/// `by-no-key`, which is no key's name. None where the name is no
/// file's.
fn file_for(state: &Path, from: Option<&str>) -> Option<PathBuf> {
    let file = match from.map(crate::store::folders::safe) {
        None => "by-no-key".to_owned(),
        Some(Ok(from)) => format!("from.{from}"),
        Some(Err(_)) => return None,
    };
    Some(state.join(FOLDER).join(file))
}

/// An ending as it is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Ended {
    /// The build the end ran as.
    pub(super) ran: PathBuf,
    /// The build installed that it ended for.
    #[serde(rename = "for")]
    pub(super) installed: PathBuf,
    /// How many ends in a row ran as the one and ended for the other,
    /// this one among them.
    pub(super) times: u32,
}

impl Ended {
    /// How many ends in a row had ended so by this one, where it ran
    /// as `ran` and ended for `installed`; none where either differs.
    pub(super) fn again(&self, ran: &Path, installed: &Path) -> Option<u32> {
        (self.ran == ran && self.installed == installed).then_some(self.times)
    }

    /// The ending of an end that ran as `ran` and ends for
    /// `installed`, counted on from `before`, the last kept, where
    /// that one ended so too.
    pub(super) fn after(before: Option<&Self>, ran: &Path, installed: &Path) -> Self {
        let times = before.and_then(|before| before.again(ran, installed));
        Self {
            ran: ran.to_owned(),
            installed: installed.to_owned(),
            times: times.map_or(1, |times| times.saturating_add(1)),
        }
    }
}

/// What the end before this one kept, where this process was told a
/// file and it holds one ending whole: none of a file that isn't
/// there, can't be read as a plain file is ([`crate::plain_file`])
/// or says anything else, so an end that can't tell ends as one that
/// was never started so before.
pub(super) fn kept() -> Option<Ended> {
    read(KEPT_IN.get()?)
}

/// The one ending `file` holds whole, as [`kept`] reads it.
fn read(file: &Path) -> Option<Ended> {
    serde_json::from_slice(&crate::plain_file::read(file).ok()?).ok()
}

/// Keeps `ended` where this process was told, for the end started
/// next to read; nothing where it was told no file. It is one write
/// of well under a block, and a reader that finds it half written
/// reads no ending. A path that is no text can't be kept.
///
/// # Errors
///
/// When the folder can't be made for this account alone, the file
/// can't be opened or written, or a path is no text.
pub(super) fn keep(ended: &Ended) -> io::Result<()> {
    KEPT_IN.get().map_or(Ok(()), |file| write(file, ended))
}

/// Writes `ended` to `file`, as [`keep`] keeps it.
fn write(file: &Path, ended: &Ended) -> io::Result<()> {
    let whole = serde_json::to_vec(ended)?;
    if let Some(folder) = file.parent() {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(folder)?;
    }
    let mut kept = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(file)?;
    kept.write_all(&whole)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ending_is_kept_under_its_keys_name_and_read_back_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let state = dir.path().join("state");
        assert_eq!(
            file_for(&state, Some("osprey")),
            Some(state.join("ended-for").join("from.osprey")),
            "a key's name is the file's"
        );
        assert_eq!(
            file_for(&state, None),
            Some(state.join("ended-for").join("by-no-key")),
            "an end no key let in has one of its own"
        );
        assert_eq!(
            file_for(&state, Some("../osprey")),
            None,
            "a name that is no file's keeps nothing"
        );

        let file = state.join("ended-for").join("from.osprey");
        assert_eq!(read(&file), None, "nothing kept yet");
        let ended = Ended {
            ran: PathBuf::from("/store/keyed/bin/mycelium"),
            installed: PathBuf::from("/store/path/bin/mycelium"),
            times: 3,
        };
        write(&file, &ended).expect("kept");
        assert_eq!(
            fs::read_to_string(&file).expect("what was kept"),
            r#"{"ran":"/store/keyed/bin/mycelium","for":"/store/path/bin/mycelium","times":3}"#,
            "one object of the build it ran as, the build it ended for and the count"
        );
        assert_eq!(read(&file), Some(ended), "read back as it was kept");

        fs::write(&file, "{").expect("half an ending");
        assert_eq!(read(&file), None, "half an ending is none");
    }

    #[test]
    fn ends_in_a_row_for_one_build_are_counted_and_another_build_begins_anew() {
        let ran = Path::new("/store/keyed/bin/mycelium");
        let path = Path::new("/store/path/bin/mycelium");
        let other = Path::new("/store/other/bin/mycelium");
        let first = Ended::after(None, ran, path);
        assert_eq!(first.times, 1, "the first such end");
        assert_eq!(first.again(ran, path), Some(1));
        assert_eq!(first.again(ran, other), None, "it ended for another build");
        assert_eq!(first.again(other, path), None, "another build ran");
        let second = Ended::after(Some(&first), ran, path);
        assert_eq!(second.times, 2, "the second in a row");
        let anew = Ended::after(Some(&second), ran, other);
        assert_eq!(
            anew.times, 1,
            "an end for another build is the first of its own"
        );
        let most = Ended {
            times: u32::MAX,
            ..second
        };
        assert_eq!(
            Ended::after(Some(&most), ran, path).times,
            u32::MAX,
            "the count stops at the most it holds"
        );
    }
}
