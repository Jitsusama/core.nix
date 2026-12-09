//! The looks put on Joel's list, read as the launcher and the harness
//! read them: a look is the plain file named for its id, `<id>.json`, and
//! nothing else in the folder is one. So a copy under another name, which
//! neither of them shows him, isn't counted against the address its
//! writer chose, and a pipe or a link laid in the folder holds up no hour.

use std::fs;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// The most of a look's file that is read; the largest of his 1091 was
/// 2780 bytes on 9 December 2026, so one past this is none a session
/// wrote.
pub const LARGEST: u64 = 64 * 1024;

/// The text of each look in `folder`; none where the folder can't be
/// listed, so a missing list doesn't read as nothing asked.
#[must_use]
pub fn texts(folder: &Path) -> Option<Vec<String>> {
    let entries = fs::read_dir(folder).ok()?;
    // A file that is no look is passed over and not said: the launcher's
    // daemon reads the same folder by the same rule and says each one it
    // leaves out, with why, in his journal.
    Some(
        entries
            .filter_map(|entry| own(&entry.ok()?.path()))
            .collect(),
    )
}

/// The text of the look at `path`, none where the file isn't one: it
/// isn't named `<id>.json` for a plain id, isn't a plain file of at most
/// `LARGEST`, or doesn't hold the id it is named for.
fn own(path: &Path) -> Option<String> {
    let id = path.file_name()?.to_str()?.strip_suffix(".json")?;
    let letter = |one: u8| one.is_ascii_alphanumeric() || one == b'-' || one == b'_';
    (!id.is_empty() && id.bytes().all(letter)).then_some(())?;
    // Never through a link, and never waiting on a pipe nobody writes.
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .ok()?;
    file.metadata().ok()?.is_file().then_some(())?;
    let mut text = String::new();
    let read = file.take(LARGEST + 1).read_to_string(&mut text).ok()?;
    (u64::try_from(read).ok()? <= LARGEST).then_some(())?;
    let look: serde_json::Value = serde_json::from_str(&text).ok()?;
    (look.get("id")?.as_str()? == id).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::{LARGEST, texts};
    use std::fs;
    use std::path::Path;
    use std::process::Command;
    use std::sync::mpsc;
    use std::time::Duration;

    /// A look as a session writes it, its id `id`.
    fn look(id: &str) -> String {
        format!(r#"{{"v":1,"id":"{id}","address":"AAAAAA","title":"t"}}"#)
    }

    /// The ids of the looks `folder` is read as holding, in order.
    fn ids(folder: &Path) -> Vec<String> {
        let mut ids: Vec<String> = texts(folder)
            .unwrap_or_default()
            .iter()
            .filter_map(|text| serde_json::from_str::<serde_json::Value>(text).ok())
            .filter_map(|look| look["id"].as_str().map(str::to_owned))
            .collect();
        ids.sort();
        ids
    }

    #[test]
    fn a_look_is_the_file_named_for_its_id() {
        let dir = tempfile::tempdir().expect("a folder to write looks in");
        let at = |name: &str| dir.path().join(name);
        fs::write(at("0a6bc786.json"), look("0a6bc786")).expect("a look written");
        fs::write(at("q-1_b.json"), look("q-1_b")).expect("a look written");
        assert_eq!(
            ids(dir.path()),
            ["0a6bc786", "q-1_b"],
            "a look in the file named for its id wasn't read"
        );
        fs::write(at("copy.json"), look("0a6bc786")).expect("a copy written");
        fs::write(at("0a6bc786.json.bak"), look("0a6bc786")).expect("a copy written");
        fs::write(at("noted.txt"), look("noted")).expect("a note written");
        assert_eq!(
            ids(dir.path()),
            ["0a6bc786", "q-1_b"],
            "a copy of a look under another name was read as a look"
        );
        fs::write(at(".hid.json"), look(".hid")).expect("a hidden file written");
        fs::write(at("want:A:b.json"), look("want:A:b")).expect("a keyed file written");
        assert_eq!(
            ids(dir.path()),
            ["0a6bc786", "q-1_b"],
            "a file whose id is no plain word was read as a look"
        );
        fs::write(at("words.json"), "not a look at all").expect("words written");
        fs::write(at("bare.json"), r#"{"address":"AAAAAA"}"#).expect("a bare file written");
        assert_eq!(
            ids(dir.path()),
            ["0a6bc786", "q-1_b"],
            "a file that holds no look with an id was read as one"
        );
    }

    #[test]
    fn a_look_past_the_largest_or_behind_a_link_is_none() {
        let dir = tempfile::tempdir().expect("a folder to write looks in");
        let kept = tempfile::tempdir().expect("a folder outside the looks");
        let at = |name: &str| dir.path().join(name);
        fs::write(at("small.json"), look("small")).expect("a look written");
        let padding = "x".repeat(usize::try_from(LARGEST).expect("a size that fits"));
        let large = format!(r#"{{"id":"large","why":"{padding}"}}"#);
        fs::write(at("large.json"), large).expect("a large file written");
        assert_eq!(
            ids(dir.path()),
            ["small"],
            "a file past the largest a look may be was read"
        );
        let outside = kept.path().join("linked.json");
        fs::write(&outside, look("linked")).expect("a look written outside");
        std::os::unix::fs::symlink(&outside, at("linked.json")).expect("a link laid");
        assert_eq!(ids(dir.path()), ["small"], "a look was read through a link");
    }

    #[test]
    fn a_pipe_named_as_a_look_holds_nothing_up() {
        let dir = tempfile::tempdir().expect("a folder to write looks in");
        fs::write(dir.path().join("real.json"), look("real")).expect("a look written");
        let pipe = dir.path().join("pipe.json");
        let made = Command::new("mkfifo").arg(&pipe).status();
        assert!(
            made.is_ok_and(|status| status.success()),
            "mkfifo couldn't make the pipe the case reads past"
        );
        let folder = dir.path().to_owned();
        let (said, heard) = mpsc::channel();
        std::thread::spawn(move || said.send(ids(&folder)));
        assert_eq!(
            heard.recv_timeout(Duration::from_secs(10)).ok(),
            Some(vec!["real".to_owned()]),
            "a pipe nobody writes held the read of the looks, or was read as one"
        );
    }

    #[test]
    fn a_folder_that_can_t_be_listed_reads_as_none() {
        let dir = tempfile::tempdir().expect("a folder");
        assert_eq!(
            texts(&dir.path().join("gone")),
            None,
            "a missing folder read as a list with nothing in it"
        );
        assert_eq!(
            texts(dir.path()),
            Some(Vec::new()),
            "an empty folder didn't read as no looks"
        );
    }
}
