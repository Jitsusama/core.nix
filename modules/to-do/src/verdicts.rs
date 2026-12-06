//! What the daemon found of each to-do, as `mission/verdicts.json` says
//! it: `done`, `ready`, or `waiting` with every figure of what it last
//! found. The harness and the shell act on the first two and skip any
//! other state, so `waiting` only adds what For You's drawer says.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use serde_json::{Map, Value, json};

use crate::judge::Heard;
use crate::pace::Pace;
use crate::todo::Sandbox;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Done,
    Ready,
    Waiting,
}

impl State {
    pub fn name(self) -> &'static str {
        match self {
            State::Done => "done",
            State::Ready => "ready",
            State::Waiting => "waiting",
        }
    }
}

/// Which of a to-do's two the figures are of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum For {
    Done,
    Ready,
}

/// One to-do's verdict: its state, since when, and how it was found.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    pub state: State,
    pub at: i64,
    pub how: Value,
}

/// An ISO time, as the harness and the shell read times.
pub fn iso(at: i64) -> String {
    jiff::Timestamp::from_second(at).map_or_else(|_| String::new(), |t| t.to_string())
}

fn time(at: Option<i64>) -> Value {
    at.map_or(Value::Null, |at| Value::String(iso(at)))
}

/// How a check stands, every figure of its runs.
pub fn by_check(of: For, pace: &Pace) -> Value {
    let last = pace.last.as_ref();
    json!({
        "by": "check",
        "for": of.name(),
        "check": pace.check,
        "ran": pace.ran,
        "first_at": time(pace.first_at),
        "last_at": time(pace.last_at),
        "exit": last.and_then(|run| run.exit),
        "took_ms": last.map(|run| run.took_ms),
        "said": last.map(|run| run.said.clone()),
        "next_at": time(Some(pace.next_at)),
    })
}

/// A check not run, since its owner isn't known to be outside every
/// sandbox and here it would run outside it, as Joel with all he can
/// reach: `strict sandbox` where its owner is in the strict one, `sandbox
/// unsaid` where nothing says.
pub fn refused(of: For, check: &str, sandbox: Sandbox) -> Value {
    json!({
        "by": "check",
        "for": of.name(),
        "check": check,
        "refused": if sandbox == Sandbox::Strict { "strict sandbox" } else { "sandbox unsaid" },
    })
}

/// The to-dos `text` says are done, as it was last written, so a restart
/// keeps what was found until each to-do leaves its file.
pub fn done_in(text: &str) -> BTreeMap<String, Verdict> {
    let Ok(file) = serde_json::from_str::<Value>(text) else {
        return BTreeMap::new();
    };
    let Some(items) = file.get("items").and_then(Value::as_object) else {
        return BTreeMap::new();
    };
    items
        .iter()
        .filter(|(_, item)| item.get("state").and_then(Value::as_str) == Some("done"))
        .filter_map(|(key, item)| {
            let at = item.get("at")?.as_str()?.parse::<jiff::Timestamp>().ok()?;
            Some((
                key.clone(),
                Verdict {
                    state: State::Done,
                    at: at.as_second(),
                    how: item.get("how").cloned().unwrap_or(Value::Null),
                },
            ))
        })
        .collect()
}

/// How a signal stands: whether it was heard, and its figure.
pub fn by_signal(of: For, signal: &str, found: &Result<Heard, Option<(&str, String)>>) -> Value {
    let mut how = Map::new();
    how.insert("by".into(), "signal".into());
    how.insert("for".into(), of.name().into());
    how.insert("signal".into(), signal.into());
    let (heard_at, figure) = match found {
        Ok(heard) => (time(heard.at), Some(heard.figure.clone())),
        Err(figure) => (Value::Null, figure.as_ref().map(|(k, v)| (*k, v.clone()))),
    };
    how.insert("heard_at".into(), heard_at);
    if let Some((name, value)) = figure.filter(|(_, v)| !v.is_empty()) {
        // A time the machine gave in seconds is said as the others are.
        let value = match (name.ends_with("_at"), value.parse::<i64>()) {
            (true, Ok(at)) => Value::String(iso(at)),
            _ => Value::String(value),
        };
        how.insert(name.into(), value);
    }
    Value::Object(how)
}

impl For {
    pub fn name(self) -> &'static str {
        match self {
            For::Done => "done",
            For::Ready => "ready",
        }
    }
}

/// The file whole, by key, in key order so the same verdicts are the same
/// text.
pub fn file(verdicts: &BTreeMap<String, Verdict>) -> String {
    let items: Map<String, Value> = verdicts
        .iter()
        .map(|(key, verdict)| {
            (
                key.clone(),
                json!({ "state": verdict.state.name(), "at": iso(verdict.at), "how": verdict.how }),
            )
        })
        .collect();
    json!({ "v": 1, "items": items }).to_string()
}

/// The name the verdicts go by in the folder the daemon alone writes.
const KEPT: &str = "verdicts.json";

/// Makes `own`, the folder the daemon alone writes, and holds it to a
/// folder that is no link, since a link leads where whatever made it
/// may write. It is held so before each read and each write, since
/// what goes by its name may change while the daemon runs.
///
/// # Errors
///
/// When it couldn't be made, or is a link.
pub fn make_own(own: &Path) -> io::Result<()> {
    fs::create_dir_all(own).map_err(|error| naming(own, &error))?;
    let found = fs::symlink_metadata(own).map_err(|error| naming(own, &error))?;
    if found.is_dir() {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        format!(
            "{}: a link, where a folder of its own is kept",
            own.display()
        ),
    ))
}

/// What was found done before this start. With a folder of its own
/// named, that folder alone says, and only by a file that is no link:
/// the file beside the to-dos is never read, since anything running as
/// the account may write it, so at the first start that names the
/// folder nothing was done and each to-do is judged again. A folder
/// that is a link, or couldn't be made, says nothing was done. With
/// none named, the file beside the to-dos says.
pub fn done_before(own: Option<&Path>, beside: &Path) -> BTreeMap<String, Verdict> {
    let Some(own) = own else {
        // Never written yet, as before the first to-do was judged: none done.
        let text = fs::read_to_string(beside).unwrap_or_default();
        return done_in(&text);
    };
    if let Err(error) = make_own(own) {
        eprintln!("<3>{error}, so nothing is taken as done");
        return BTreeMap::new();
    }
    let kept = own.join(KEPT);
    match fs::symlink_metadata(&kept) {
        Ok(found) if found.is_file() => {}
        // Never kept there yet, as at the first start that names it.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return BTreeMap::new(),
        Ok(_) => {
            eprintln!(
                "<4>{}: no file of its own, so nothing is taken as done",
                kept.display()
            );
            return BTreeMap::new();
        }
        Err(error) => {
            eprintln!(
                "<4>{}: {error}, so nothing is taken as done",
                kept.display()
            );
            return BTreeMap::new();
        }
    }
    match fs::read_to_string(&kept) {
        Ok(text) => done_in(&text),
        Err(error) => {
            eprintln!(
                "<4>{}: {error}, so nothing is taken as done",
                kept.display()
            );
            BTreeMap::new()
        }
    }
}

/// Writes `text` in `own`, the folder the daemon alone writes, where
/// one is named, and then to `beside`, the file its readers knew first.
/// Its own folder is held to a folder that is no link at each write.
/// The file beside is written whatever came of its own: every reader
/// reads that file, and a fault at a folder none of them reads yet
/// would otherwise leave them what it said before, for good.
///
/// # Errors
///
/// When either couldn't be written, or its own folder is a link; its
/// own folder's failure is the one said where both failed.
pub fn write_both(own: Option<&Path>, beside: &Path, text: &str) -> io::Result<()> {
    let kept = own.map_or(Ok(()), |own| {
        make_own(own)?;
        write_whole(&own.join(KEPT), text)
    });
    let told = beside
        .parent()
        .map_or(Ok(()), |holder| {
            fs::create_dir_all(holder).map_err(|error| naming(holder, &error))
        })
        .and_then(|()| write_whole(beside, text));
    kept.and(told)
}

/// Writes `text` to `path`, in a folder already there, through a file
/// made anew and a rename, so no reader sees half and nothing left
/// under the name it writes by, a link among it, is written through.
/// A failure names the file, since the daemon writes two.
fn write_whole(path: &Path, text: &str) -> io::Result<()> {
    let written = || {
        let writing = path.with_extension("json.writing");
        match fs::remove_file(&writing) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&writing)?;
        file.write_all(text.as_bytes())?;
        fs::rename(&writing, path)
    };
    written().map_err(|error| naming(path, &error))
}

/// `error`, saying which path it was about.
fn naming(path: &Path, error: &io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pace::Run;

    #[test]
    fn a_checks_figures_are_each_said() {
        let mut pace = Pace::new("test -e /x", 1_794_200_000);
        pace.ran(
            Run {
                exit: Some(1),
                took_ms: 1200,
                said: "no /x".into(),
            },
            1_794_200_000,
        );
        let how = by_check(For::Done, &pace);
        assert_eq!(how["by"], "check");
        assert_eq!(how["for"], "done");
        assert_eq!(how["ran"], 1);
        assert_eq!(how["exit"], 1);
        assert_eq!(how["took_ms"], 1200);
        assert_eq!(how["said"], "no /x");
        assert_eq!(how["first_at"], "2026-11-09T04:53:20Z");
        assert_eq!(how["next_at"], "2026-11-09T04:53:50Z");
    }

    #[test]
    fn a_signal_not_heard_says_where_it_stands() {
        let found = Err(Some(("core", "b4986f5".to_owned())));
        let how = by_signal(For::Ready, "switch:1d839c4", &found);
        assert_eq!(how["signal"], "switch:1d839c4");
        assert_eq!(how["heard_at"], Value::Null);
        assert_eq!(how["core"], "b4986f5");
        let boot = Ok(Heard {
            at: Some(1_794_200_000),
            figure: ("boot_at", "1794200000".into()),
        });
        let how = by_signal(For::Done, "boot", &boot);
        assert_eq!(how["heard_at"], "2026-11-09T04:53:20Z");
        assert_eq!(how["boot_at"], "2026-11-09T04:53:20Z");
    }

    #[test]
    fn the_file_is_the_same_text_for_the_same_verdicts() {
        let mut verdicts = BTreeMap::new();
        verdicts.insert(
            "Q:b".to_owned(),
            Verdict {
                state: State::Waiting,
                at: 0,
                how: json!({}),
            },
        );
        verdicts.insert(
            "Q:a".to_owned(),
            Verdict {
                state: State::Done,
                at: 1_794_200_000,
                how: json!({"by": "check"}),
            },
        );
        let text = file(&verdicts);
        assert_eq!(text, file(&verdicts.clone()));
        let read: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(read["items"]["Q:a"]["state"], "done");
        assert_eq!(read["items"]["Q:a"]["at"], "2026-11-09T04:53:20Z");
        assert_eq!(read["items"]["Q:b"]["state"], "waiting");
        let kept = done_in(&text);
        assert_eq!(kept.keys().collect::<Vec<_>>(), ["Q:a"]);
        assert_eq!(kept["Q:a"], verdicts["Q:a"]);
        assert_eq!(done_in("not json"), BTreeMap::new());
    }

    /// A file of verdicts that says `key` done.
    fn says_done(key: &str) -> String {
        let mut verdicts = BTreeMap::new();
        verdicts.insert(
            key.to_owned(),
            Verdict {
                state: State::Done,
                at: 1_794_200_000,
                how: json!({"by": "check"}),
            },
        );
        file(&verdicts)
    }

    #[test]
    fn nothing_was_done_by_the_file_beside_once_a_folder_of_its_own_is_named() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("own");
        let beside = dir.path().join("verdicts.json");
        fs::create_dir_all(&own).unwrap();
        // Anything running as the account may write the file beside.
        fs::write(&beside, says_done("Q:forged")).unwrap();
        assert_eq!(done_before(Some(&own), &beside), BTreeMap::new());
        fs::write(own.join(KEPT), "not json").unwrap();
        assert_eq!(done_before(Some(&own), &beside), BTreeMap::new());
        fs::write(own.join(KEPT), says_done("Q:kept")).unwrap();
        let kept = done_before(Some(&own), &beside);
        assert_eq!(kept.keys().collect::<Vec<_>>(), ["Q:kept"]);
    }

    #[test]
    fn nothing_was_done_by_a_link_in_its_own_folder() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("own");
        let elsewhere = dir.path().join("elsewhere.json");
        fs::create_dir_all(&own).unwrap();
        fs::write(&elsewhere, says_done("Q:forged")).unwrap();
        std::os::unix::fs::symlink(&elsewhere, own.join(KEPT)).unwrap();
        let beside = dir.path().join("verdicts.json");
        assert_eq!(done_before(Some(&own), &beside), BTreeMap::new());
    }

    #[test]
    fn the_file_beside_says_what_was_done_while_no_folder_of_its_own_is_named() {
        let dir = tempfile::tempdir().unwrap();
        let beside = dir.path().join("verdicts.json");
        assert_eq!(done_before(None, &beside), BTreeMap::new());
        fs::write(&beside, says_done("Q:before")).unwrap();
        let kept = done_before(None, &beside);
        assert_eq!(kept.keys().collect::<Vec<_>>(), ["Q:before"]);
    }

    #[test]
    fn the_file_beside_is_written_though_its_own_could_not_be() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("own");
        let beside = dir.path().join("verdicts.json");
        // A file where its folder would be, so nothing is written there.
        fs::write(&own, "in the way").unwrap();
        fs::write(&beside, "as it was").unwrap();
        let refused = write_both(Some(&own), &beside, "new").unwrap_err();
        assert_eq!(fs::read_to_string(&beside).unwrap(), "new");
        let said = refused.to_string();
        assert!(
            said.contains(&own.display().to_string()),
            "the failure names no path: {said}"
        );
    }

    #[test]
    fn nothing_is_written_through_a_folder_of_its_own_become_a_link() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("own");
        let elsewhere = dir.path().join("elsewhere");
        let beside = dir.path().join("verdicts.json");
        // As where its folder was moved aside while the daemon ran.
        fs::create_dir_all(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &own).unwrap();
        let refused = write_both(Some(&own), &beside, "new");
        assert!(refused.is_err(), "it wrote through the link: {refused:?}");
        assert!(!elsewhere.join(KEPT).exists(), "a file behind the link");
        // Its readers are told all the same, as before it kept a folder.
        let told = fs::read_to_string(&beside).ok();
        assert_eq!(told.as_deref(), Some("new"), "the file beside");
        assert_eq!(done_before(Some(&own), &beside), BTreeMap::new());
    }

    #[test]
    fn nothing_is_taken_as_done_through_a_folder_of_its_own_become_a_link() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("own");
        let elsewhere = dir.path().join("elsewhere");
        fs::create_dir_all(&elsewhere).unwrap();
        // What made the link says a to-do done behind it.
        fs::write(elsewhere.join(KEPT), says_done("Q:forged")).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &own).unwrap();
        let beside = dir.path().join("verdicts.json");
        // Nor is the file beside the to-dos read in its place.
        fs::write(&beside, says_done("Q:forged")).unwrap();
        assert_eq!(done_before(Some(&own), &beside), BTreeMap::new());
    }

    #[test]
    fn its_own_is_written_anew_whatever_was_left_where_it_writes() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("own");
        let theirs = dir.path().join("theirs.json");
        fs::create_dir_all(&own).unwrap();
        fs::write(&theirs, "theirs").unwrap();
        // A link under the name the daemon writes by before its rename.
        std::os::unix::fs::symlink(&theirs, own.join("verdicts.json.writing")).unwrap();
        write_both(Some(&own), &dir.path().join("verdicts.json"), "new").unwrap();
        assert_eq!(fs::read_to_string(&theirs).unwrap(), "theirs");
        let kept = fs::symlink_metadata(own.join(KEPT)).unwrap();
        assert!(kept.is_file(), "its own file is a link");
        assert_eq!(fs::read_to_string(own.join(KEPT)).unwrap(), "new");
    }

    #[test]
    fn its_own_is_written_though_the_file_beside_could_not_be() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("own");
        let holder = dir.path().join("holder");
        // A file where the folder of to-dos' holder would be.
        fs::write(&holder, "in the way").unwrap();
        let refused = write_both(Some(&own), &holder.join("verdicts.json"), "new");
        assert!(refused.is_err(), "the file beside was written: {refused:?}");
        assert_eq!(fs::read_to_string(own.join(KEPT)).unwrap(), "new");
    }
}
