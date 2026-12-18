//! Joel's word on a to-do, kept in `mission/settled.json` as the shell
//! kept it (Waiting.js's `settle`): `done`, by identity, when he said it,
//! in milliseconds; `notNow`, by identity, what the item said when he put
//! it off, whole, how it was known done where it said, when, and the
//! raising it was given on, so it comes back once it asks something else
//! of him or is raised anew (stream.rs's `joel`); and `doneOn`, by
//! identity, the same of a done, under the moment `done` holds for it.
//! `done` stays a moment alone, as every reader of it takes it, so what
//! is kept beside it is lost on nobody who doesn't read it, and one
//! under another moment than `done`'s is of an older done and unread.
//! The daemon writes it as Mark It Done and Save It for Later ask it to, so the
//! shell writes no file for them (Y2YBTS, 2026-11-10), and reads the file
//! afresh first, since the orchestrator may clear what Joel said. A
//! put-off he takes back leaves `notNow`, and nothing else moves.
//! `cleared`, by identity, is a to-do he cleared without doing it, kept
//! as a put-off is and beside whatever else he said of it, so taken
//! back it leaves the to-do where it stood; no reader of `done` reads
//! it. It's written beside and renamed into place, so nothing reads it
//! half written, and the daemon's own watch on it hears it as any write.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::{Map, Value, json};

/// Why Joel's word couldn't be kept, in the interface's codes.
#[derive(Debug, PartialEq, Eq)]
pub struct Refused {
    pub code: &'static str,
    pub message: String,
}

pub fn refused(code: &'static str, message: impl Into<String>) -> Refused {
    Refused {
        code,
        message: message.into(),
    }
}

/// The field his clear is kept in.
pub const CLEARED: &str = "cleared";

/// The field Joel's word `act` is kept in, `done`, `notNow` or
/// `cleared`, or why it is no act on a to-do.
pub fn field_of(act: &str) -> Result<&'static str, Refused> {
    match act {
        "done" => Ok("done"),
        "notNow" => Ok("notNow"),
        "clear" => Ok(CLEARED),
        _ => Err(refused(
            "bad-act",
            format!(
                "no act {act:?} is taken on a to-do, so nothing was kept: ask with the act \
                 done, notNow or clear"
            ),
        )),
    }
}

/// What a to-do says as Joel's word is given on it: all of it
/// (stream.rs's `said`), and how it is known done, in one word, where
/// it says (stream.rs's `done_word`), and when it was raised, as it
/// says that.
#[derive(Clone, Copy)]
pub struct Saying<'a> {
    pub said: &'a str,
    pub done: Option<&'a str>,
    pub raised: Option<&'a str>,
}

/// A word of his that an act of its own takes back: the field it is
/// kept in, what it is called, and the code of the refusal where none
/// of his stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken {
    pub field: &'static str,
    pub name: &'static str,
    pub none: &'static str,
}

/// His put-off, as it is taken back.
pub const NOT_NOW: Taken = Taken {
    field: "notNow",
    name: "not-now",
    none: "no-not-now",
};

/// His clear, as it is taken back.
pub const CLEAR: Taken = Taken {
    field: CLEARED,
    name: "clear",
    none: "no-clear",
};

impl Taken {
    /// That none of this word of Joel's stands on the to-do `item`, so
    /// there was none to take back.
    pub fn none_on(self, item: &str) -> Refused {
        refused(
            self.none,
            format!(
                "no {} of his stands on {item}, so there was none to take back: its row \
                 as it reads now shows what can be done with it",
                self.name
            ),
        )
    }
}

/// Held by whichever of the daemon's threads changes the file, from
/// its read to its rename: his act is kept on the thread that answers
/// it, and a done on the folder's is moved or dropped on the loop's
/// (acts/home.rs), so without it one would write over what the other
/// kept between its own read and write, and his word would be lost
/// with nothing said. A writer outside the daemon is not held by it.
static CHANGING: Mutex<()> = Mutex::new(());

/// The file as one thread's alone to change, until this is dropped.
fn alone() -> MutexGuard<'static, ()> {
    CHANGING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// All Joel said, as the file at `path` holds it now; nothing where
/// there is no file yet.
fn read(path: &Path) -> Result<Map<String, Value>, Refused> {
    match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(Value::Object(word)) => Ok(word),
            // What can't be read is left as it is, rather than written
            // over with all Joel said before it lost.
            _ => Err(refused("refused", "settled.json isn't an object")),
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Map::new()),
        Err(error) => Err(refused("refused", error.to_string())),
    }
}

/// Drops Joel's word `taken` on the to-do `item`, whatever it was
/// given on, so the to-do is told by what else he said of it; where
/// the file holds none for it, nothing is written.
pub fn taken_back(path: &Path, taken: Taken, item: &str) -> Result<(), Refused> {
    let _alone = alone();
    let mut word = read(path)?;
    let kept = word.get_mut(taken.field).and_then(Value::as_object_mut);
    if kept.and_then(|kept| kept.remove(item)).is_none() {
        return Err(taken.none_on(item));
    }
    written(path, &Value::Object(word).to_string())
        .map_err(|error| refused("refused", error.to_string()))
}

/// Keeps Joel's word `act`, `done`, `notNow` or `clear`, on the to-do
/// `item`, which says `now`, at `at` milliseconds.
pub fn settle(path: &Path, act: &str, item: &str, now: Saying, at: u64) -> Result<(), Refused> {
    let field = field_of(act)?;
    let _alone = alone();
    let mut word = read(path)?;
    put(&mut word, field, item, now, at);
    written(path, &Value::Object(word).to_string())
        .map_err(|error| refused("refused", error.to_string()))
}

/// Puts Joel's word in `field` on the to-do `item`, which says `now`,
/// at `at` milliseconds, among all he said, `word`.
fn put(word: &mut Map<String, Value>, field: &str, item: &str, now: Saying, at: u64) {
    for each in ["done", "notNow", field] {
        if !word.get(each).is_some_and(Value::is_object) {
            word.insert(each.to_owned(), json!({}));
        }
    }
    let mut said = json!({"said": now.said, "at": at, "raised": now.raised});
    if let Some(done) = now.done {
        said["done"] = json!(done);
    }
    if field == "done" {
        if !word.get("doneOn").is_some_and(Value::is_object) {
            word.insert("doneOn".to_owned(), json!({}));
        }
        word["doneOn"][item] = said;
        word[field][item] = json!(at);
    } else {
        word[field][item] = said;
    }
}

/// Whether the file's words `word` hold Joel's done on the to-do
/// `item` as he gave it at `at`.
fn done_at(word: &Map<String, Value>, item: &str, at: u64) -> bool {
    let done = word.get("done").and_then(|done| done.get(item));
    done.and_then(Value::as_u64) == Some(at)
}

/// Moves Joel's done on the to-do `item`, given at `at`, to what that
/// to-do says `now`, so it holds under the raising said now
/// (acts/home.rs); says whether it did. Where the file holds another
/// done for it by now, or none, nothing is written.
pub fn moved(path: &Path, item: &str, now: Saying, at: u64) -> Result<bool, Refused> {
    let _alone = alone();
    let mut word = read(path)?;
    if !done_at(&word, item, at) {
        return Ok(false);
    }
    put(&mut word, "done", item, now, at);
    let written = written(path, &Value::Object(word).to_string());
    written
        .map(|()| true)
        .map_err(|error| refused("refused", error.to_string()))
}

/// Drops Joel's done on the to-do `item`, given at `at`, and what was
/// kept beside it, as its session turns that done back
/// (acts/home.rs); says whether it did. Where the file holds another
/// done for it by now, or none, nothing is written.
pub fn undone(path: &Path, item: &str, at: u64) -> Result<bool, Refused> {
    let _alone = alone();
    let mut word = read(path)?;
    if !done_at(&word, item, at) {
        return Ok(false);
    }
    for field in ["done", "doneOn"] {
        if let Some(kept) = word.get_mut(field).and_then(Value::as_object_mut) {
            kept.remove(item);
        }
    }
    let written = written(path, &Value::Object(word).to_string());
    written
        .map(|()| true)
        .map_err(|error| refused("refused", error.to_string()))
}

/// Writes `text` whole beside `path`, then renames it into place.
pub fn written(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut writing = path.as_os_str().to_owned();
    writing.push(".writing");
    fs::write(&writing, text)?;
    fs::rename(&writing, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(path: &Path) -> Value {
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    }

    /// A to-do that says `said`, and neither how it is known done nor
    /// when it was raised.
    fn saying(said: &str) -> Saying<'_> {
        Saying {
            said,
            done: None,
            raised: None,
        }
    }

    #[test]
    fn joels_word_is_kept_beside_what_he_said_before() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("mission/settled.json");
        settle(&path, "done", "Q:a", saying("[]"), 5).expect("a file made new");
        fs::write(
            &path,
            r#"{"done":{"Q:a":5,"Q:z":1},"notNow":{},"cleared":true}"#,
        )
        .unwrap();
        settle(&path, "notNow", "Q:b", saying(r#"["B"]"#), 7).expect("kept beside the rest");
        assert_eq!(
            read(&path),
            json!({"done": {"Q:a": 5, "Q:z": 1},
                "notNow": {"Q:b": {"said": "[\"B\"]", "at": 7, "raised": null}},
                "cleared": true}),
            "what was there stays, and what he said now joins it"
        );
        assert!(
            !folder.path().join("mission/settled.json.writing").exists(),
            "written beside, then renamed into place"
        );
    }

    #[test]
    fn his_word_is_kept_with_what_its_to_do_asked_and_its_raising() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settled.json");
        let raised = "2026-12-01T00:00:00.000Z";
        let now = Saying {
            said: r#"["A"]"#,
            done: Some("person"),
            raised: Some(raised),
        };
        settle(&path, "done", "Q:a", now, 5).expect("his done");
        settle(&path, "notNow", "Q:b", now, 6).expect("his put-off");
        settle(&path, "done", "Q:c", saying("[]"), 7).expect("his done on one that says less");
        assert_eq!(
            read(&path),
            json!({
                "done": {"Q:a": 5, "Q:c": 7},
                "doneOn": {
                    "Q:a": {"at": 5, "said": "[\"A\"]", "done": "person", "raised": raised},
                    "Q:c": {"at": 7, "said": "[]", "raised": null}},
                "notNow": {
                    "Q:b": {"said": "[\"A\"]", "done": "person", "at": 6, "raised": raised}}}),
            "when he said done stays a number, as every reader of it takes it, and what \
             the to-do asked then is kept beside it under the same moment; his put-off \
             keeps the raising it was given on"
        );
    }

    #[test]
    fn a_word_that_cant_be_kept_leaves_the_file_be() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settled.json");
        fs::write(&path, r#"{"done":"#).unwrap();
        assert_eq!(
            settle(&path, "done", "Q:a", saying("[]"), 5).map_err(|refused| refused.code),
            Err("refused"),
            "a file cut short is refused"
        );
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            r#"{"done":"#,
            "and left as it was"
        );
        assert_eq!(
            settle(&path, "forget", "Q:a", saying("[]"), 5).map_err(|refused| refused.code),
            Err("bad-act"),
            "an act no to-do takes"
        );
    }

    #[test]
    fn his_done_is_moved_to_a_raising_or_dropped_only_as_he_gave_it() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settled.json");
        let now = |raised| Saying {
            said: r#"["A"]"#,
            done: Some("person"),
            raised: Some(raised),
        };
        settle(&path, "done", "Q:a", now("nine"), 5).expect("his done");
        settle(&path, "done", "Q:z", saying("[]"), 6).expect("another's");
        let other = (moved(&path, "Q:a", now("ten"), 4), undone(&path, "Q:a", 4));
        assert_eq!(
            (
                other.0.ok(),
                other.1.ok(),
                &read(&path)["doneOn"]["Q:a"]["raised"]
            ),
            (Some(false), Some(false), &json!("nine")),
            "a done given at another moment than the one named is another done of his: \
             it is neither moved nor dropped"
        );
        assert_eq!(
            (moved(&path, "Q:a", now("ten"), 5).ok(), read(&path)),
            (
                Some(true),
                json!({"done": {"Q:a": 5, "Q:z": 6}, "doneOn": {
                    "Q:a": {"at": 5, "said": "[\"A\"]", "done": "person", "raised": "ten"},
                    "Q:z": {"at": 6, "said": "[]", "raised": null}}, "notNow": {}})
            ),
            "moved, it holds for the raising said now, given when he gave it"
        );
        assert_eq!(
            (undone(&path, "Q:a", 5).ok(), read(&path)),
            (
                Some(true),
                json!({"done": {"Q:z": 6}, "notNow": {},
                    "doneOn": {"Q:z": {"at": 6, "said": "[]", "raised": null}}})
            ),
            "dropped, it leaves the file with what was kept beside it, and no other's"
        );
    }
}
