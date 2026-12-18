//! The history on disk, in the daemon's own state folder, so a restart
//! loses none: every notice kept, and the id the next one gets, so a key
//! names one notice for good. Written whole to a file beside it, made to
//! reach the disk, and moved over it, so a crash or a battery running out
//! mid-write leaves the last one whole rather than an empty file.
//!
//! One that doesn't read all the same is set aside, kept for whoever
//! wants what it held, and the daemon starts with none: a daemon that
//! stopped at each start over it would leave nothing to take any notice,
//! and every one sent would be lost. The ids it gave went with it, and
//! a shell that outlived the daemon may still hold one of its notices
//! open, so the ids begin again at the second it was set aside, past any
//! it gave: given an id the shell still holds, a new notice was taken
//! for that one and never said to have come.
//!
//! The first time it starts, with no history of its own, it takes the
//! shell's (`notices.json` in Quickshell's state), so moving notices out
//! of the shell keeps what Joel had. The shell's ids were its server's,
//! begun again at each start, so each taken gets a new one.
//!
//! Beside the history lies what each chat program's daemon last said
//! Joel set in the program (`said.json`), written the same way, so its
//! notices are judged by that from the moment this starts and while the
//! program's daemon can't say. No machine gives his names, so a start
//! that knew nothing would have every reply in a thread and every bot's
//! message knock until the daemon was asked, and for as long as it
//! couldn't say. One that doesn't read is said, and nothing is held to
//! until the daemon says again.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::addressed::Set;
use crate::held::Holding;
use crate::notice::{Notice, Urgency};

/// What's written: the id the next notice gets, and those kept, newest
/// first.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Saved {
    pub next: u32,
    pub notices: Vec<Notice>,
}

/// What was written, as it was read.
#[derive(Debug)]
pub enum Kept {
    Saved(Saved),
    /// Nothing was written yet.
    None,
    /// It didn't read, so it was set aside here, saying why, and nothing
    /// is kept now. The last is the id the next notice gets.
    SetAside(PathBuf, String, u32),
}

/// The first second of 2026 as Unix counts them, before which this
/// daemon gave no id.
const BEGAN: i64 = 1_767_225_600;

/// The id the first notice gets once a history was set aside at `now`:
/// the seconds since 2026 began, which is past every id it gave unless
/// it gave more than one a second since or the clock stands before
/// then. A count from one again was given twice in one shell's life.
/// Counted from 2026 and no further than a signed number holds, since
/// the shell's arrival line and a sender's own library may keep an id
/// as one; past that, in 2094, it counts from one as it did.
fn past(now: i64) -> u32 {
    i32::try_from(now / 1000 - BEGAN)
        .ok()
        .and_then(|seconds| u32::try_from(seconds).ok())
        .unwrap_or(1)
        .max(1)
}

/// Reads what was written. One that doesn't read is moved aside, as
/// `notices.json.unread-<ms>` at `now`, so starting over writes over
/// nothing Joel kept. One that can't be opened at all is an error, since
/// moving it would fail the same way. It's read as bytes, so one torn
/// into what is no text is set aside as any other rather than refused at
/// every start.
pub fn read(file: &Path, now: i64) -> Result<Kept, String> {
    let text = match std::fs::read(file) {
        Ok(text) => text,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Ok(Kept::None),
        Err(why) => return Err(format!("{} can't be read: {why}", file.display())),
    };
    let why = match serde_json::from_slice(&text) {
        Ok(saved) => return Ok(Kept::Saved(saved)),
        Err(why) => why.to_string(),
    };
    let aside = file.with_extension(format!("json.unread-{now}"));
    std::fs::rename(file, &aside)
        .map_err(|moved| format!("{} doesn't read ({why}) nor move: {moved}", file.display()))?;
    Ok(Kept::SetAside(aside, why, past(now)))
}

/// What's written, as `Saved` reads it back, of notices still held.
#[derive(Serialize)]
struct Saving<'a> {
    next: u32,
    notices: Vec<&'a Notice>,
}

/// What's held as the history's text, those passing unkept left out.
/// Written straight from the notices, since it's made under the
/// daemon's lock at every change: made by way of a JSON value of each
/// first, a thousand took 12 to 17 ms where this takes about one.
///
/// # Errors
///
/// Why a notice couldn't be written as JSON, which none held can be:
/// said rather than a history written short.
pub fn text(holding: &Holding) -> std::io::Result<String> {
    let saving = Saving {
        next: holding.next(),
        notices: holding.kept().collect(),
    };
    Ok(serde_json::to_string(&saving)?)
}

/// Writes what's held, those passing unkept left out.
pub fn write(file: &Path, holding: &Holding) -> std::io::Result<()> {
    lay(file, &text(holding)?)
}

/// What each chat program's daemon last said Joel set in it, by the
/// sender's name, as `keep` wrote it: none where nothing was kept yet.
/// One with none of his names is no reading, as an answer without
/// them is none (posted.rs).
///
/// # Errors
///
/// Why the file, there, doesn't read.
pub fn said(file: &Path) -> Result<BTreeMap<String, Set>, String> {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(none) if none.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(why) => return Err(why.to_string()),
    };
    let mut said: BTreeMap<String, Set> =
        serde_json::from_str(&text).map_err(|why| why.to_string())?;
    said.retain(|_, set| !set.names.is_empty());
    Ok(said)
}

/// Keeps what each chat program's daemon last said Joel set in it.
///
/// # Errors
///
/// Why it couldn't be written.
pub fn keep(file: &Path, said: &BTreeMap<String, Set>) -> std::io::Result<()> {
    lay(file, &serde_json::json!(said).to_string())
}

/// Writes `text` whole to a file beside `file` and moves it over it.
pub(crate) fn lay(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let beside = file.with_extension("json.new");
    let mut written = std::fs::File::create(&beside)?;
    written.write_all(text.as_bytes())?;
    // On the disk before it's moved into place, and the move on the disk
    // after, so neither a crash nor a battery running out between them
    // leaves a name over a file not yet written.
    written.sync_all()?;
    std::fs::rename(&beside, file)?;
    match file.parent() {
        Some(folder) => std::fs::File::open(folder)?.sync_all(),
        None => Ok(()),
    }
}

/// The newest of the shell's histories under Quickshell's `by-shell`
/// state folder, one for each shell it's run, if there's any.
pub fn shells(folder: &Path) -> Option<PathBuf> {
    std::fs::read_dir(folder)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("notices.json"))
        .filter_map(|file| Some((file.metadata().ok()?.modified().ok()?, file)))
        .max()
        .map(|(_, file)| file)
}

/// The shell's history as notices, newest first, each with an id from
/// `holding`. None is open, since the shell's server held them, and what
/// isn't read was missed or not as the shell said.
pub fn taken(text: &str, holding: &mut Holding) -> Result<Vec<Notice>, String> {
    let said: Vec<Value> = serde_json::from_str(text).map_err(|why| why.to_string())?;
    Ok(said
        .iter()
        .map(|one| from_shell(one, holding.new_id()))
        .collect())
}

fn from_shell(said: &Value, id: u32) -> Notice {
    let word = |name: &str| said[name].as_str().unwrap_or("").to_owned();
    let maybe = |name: &str| said[name].as_str().map(str::to_owned);
    let yes = |name: &str| said[name].as_bool().unwrap_or(false);
    let mut hints = serde_json::Map::new();
    if let Some(waits) = said["waits"].as_str().filter(|waits| !waits.is_empty()) {
        hints.insert("x-waiting".into(), Value::String(waits.to_owned()));
    }
    let urgency = match said["urgency"].as_str() {
        Some("low") => Urgency::Low,
        Some("critical") => Urgency::Critical,
        _ => Urgency::Normal,
    };
    // The shell kept a notice's words plain and styled; the styled are
    // the nearer to what was sent.
    let body = said["styled"]
        .as_str()
        .or(said["body"].as_str())
        .unwrap_or("")
        .to_owned();
    let urgent = yes("urgent");
    let held = yes("held");
    Notice {
        id,
        at: said["at"].as_i64().unwrap_or(0),
        app: word("app"),
        entry: word("entry"),
        summary: word("summary"),
        body,
        urgency,
        category: word("category"),
        hints,
        expire: -1,
        picture: word("picture"),
        // The shell kept no level, only what it made of one; this says as
        // much, held back counted, and nothing reads it of one closed.
        level: if urgent {
            "urgent"
        } else if held {
            "count"
        } else {
            "card"
        }
        .to_owned(),
        urgent,
        held,
        missed: yes("missed"),
        read: yes("read"),
        read_how: maybe("readHow"),
        read_at: said["readAt"].as_i64(),
        withdrawn: yes("withdrawn"),
        left: maybe("left").or_else(|| Some("dismissed".to_owned())),
        left_at: said["leftAt"].as_i64(),
        ..Notice::default()
    }
}

#[cfg(test)]
mod tests {
    use std::fs::File;

    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("notices-store-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        folder
    }

    #[test]
    fn what_was_written_is_read_back_but_not_what_passes_unkept() {
        let folder = folder("store");
        let file = folder.join("notices").join("notices.json");
        assert!(
            matches!(read(&file, 0), Ok(Kept::None)),
            "a history never written reads as none"
        );
        let mut holding = Holding::default();
        let kept = holding.new_id();
        let passing = holding.new_id();
        holding.arrive(Notice {
            id: kept,
            summary: "kept".into(),
            ..Notice::default()
        });
        holding.arrive(Notice {
            id: passing,
            transient: true,
            ..Notice::default()
        });
        write(&file, &holding).expect("written");
        let Ok(Kept::Saved(saved)) = read(&file, 0) else {
            panic!("what was written reads back");
        };
        assert_eq!(saved.next, 3);
        assert_eq!(saved.notices.len(), 1);
        assert_eq!(saved.notices[0].summary, "kept");
        assert!(
            !folder.join("notices").join("notices.json.new").exists(),
            "the file written first is moved into place, not left beside it"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn what_a_daemon_said_he_set_is_read_back_and_one_that_doesnt_read_says_why() {
        let folder = folder("said");
        let file = folder.join("notices").join("said.json");
        assert_eq!(said(&file), Ok(BTreeMap::new()), "one never written");
        let read = Set {
            names: vec!["ada".into()],
            every_message: vec!["busy".into()],
            every_unset: true,
            not_every: vec!["quiet".into()],
            bots: vec!["Merge Bot".into()],
            learning: true,
            not_bots: vec!["Ada L".into()],
        };
        // One with none of his names is no reading, so it isn't held to.
        let nameless = Set {
            every_unset: true,
            ..Set::default()
        };
        let kept = BTreeMap::from([
            ("slack".to_owned(), read.clone()),
            ("chat".into(), nameless),
        ]);
        keep(&file, &kept).expect("it's written");
        let back = said(&file);
        let wanted = BTreeMap::from([("slack".to_owned(), read)]);
        assert_eq!(back, Ok(wanted), "not what was kept");
        assert!(
            !file.with_extension("json.new").exists(),
            "the file beside it was left"
        );
        for torn in [&b"{ not json"[..], &b""[..], &[0xff, 0xfe][..]] {
            std::fs::write(&file, torn).expect("written");
            let why = said(&file).expect_err("one torn reads as nothing said");
            assert!(!why.is_empty(), "{torn:?} doesn't say why");
        }
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_history_that_doesnt_read_is_set_aside_and_started_over() {
        let folder = folder("unread");
        let file = folder.join("notices.json");
        // Torn by a crash, left empty by a battery running out, or torn
        // into bytes that are no text.
        for (torn, now, second) in [
            (&b"{ not json"[..], 1_796_000_007_250, 28_774_407),
            (&b""[..], 1_796_000_008_999, 28_774_408),
            (&[0xff, 0xfe, 0x00][..], 1_796_000_009_000, 28_774_409),
        ] {
            std::fs::write(&file, torn).expect("written");
            let Ok(Kept::SetAside(aside, _, next)) = read(&file, now) else {
                panic!("{torn:?} is set aside");
            };
            assert_eq!(
                next, second,
                "ids begin at the second of 2026 {torn:?} was set aside"
            );
            assert_eq!(aside, folder.join(format!("notices.json.unread-{now}")));
            assert_eq!(
                std::fs::read(&aside).ok().as_deref(),
                Some(torn),
                "kept whole"
            );
            assert!(!file.exists(), "{torn:?} no longer stands as the history");
        }
        write(&file, &Holding::default()).expect("written anew");
        assert!(
            matches!(read(&file, 9), Ok(Kept::Saved(_))),
            "the history begun again reads"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn ids_after_a_setting_aside_count_seconds_of_2026_a_signed_number_holds() {
        let began = BEGAN * 1000;
        let most = i64::from(i32::MAX);
        for (now, id) in [
            (began + 1_000, 1),
            (began + 59_999, 59),
            (
                began + most * 1000,
                u32::try_from(most).expect("an id holds it"),
            ),
            // A clock before 2026, or past what a signed number holds,
            // counts from one as it did: no second says where to begin.
            (-5_000, 1),
            (0, 1),
            (began - 1, 1),
            (began, 1),
            (began + (most + 1) * 1000, 1),
            (i64::MAX, 1),
        ] {
            assert_eq!(past(now), id, "set aside at {now}");
        }
    }

    #[test]
    fn the_shells_history_is_taken_each_with_an_id_of_its_own() {
        let shell = r#"[
            {"id": "kept:1:0", "at": 2000, "app": "Slack", "entry": "slack",
             "summary": "Ana", "body": "hi there", "styled": "<b>hi</b> there",
             "picture": "file:///a.png", "urgency": "low", "category": "im.received",
             "low": true, "urgent": false, "held": false, "missed": false,
             "read": true, "readHow": "readInSlack", "readAt": 2500,
             "left": "expired", "leftAt": 2100},
            {"id": 7, "at": 1000, "app": "timers", "summary": "Tea", "body": "",
             "urgency": "critical", "urgent": true, "missed": true, "read": false,
             "waits": "todo:3"}
        ]"#;
        let mut holding = Holding::new(Vec::new(), 5);
        let taken = taken(shell, &mut holding).expect("it's taken");
        assert_eq!(taken.len(), 2);
        let (slack, tea) = (&taken[0], &taken[1]);
        assert_eq!((slack.id, tea.id), (5, 6));
        assert_eq!(slack.body, "<b>hi</b> there");
        assert_eq!(slack.urgency, Urgency::Low);
        assert_eq!(slack.read_how.as_deref(), Some("readInSlack"));
        assert_eq!(slack.left.as_deref(), Some("expired"));
        assert_eq!((slack.live, tea.live), (false, false));
        assert_eq!(tea.urgency, Urgency::Critical);
        // Urgent, missed and read.
        assert_eq!((tea.urgent, tea.missed, tea.read), (true, true, false));
        assert_eq!(tea.hint("x-waiting"), "todo:3");
        assert_eq!(
            tea.left.as_deref(),
            Some("dismissed"),
            "one still open there left with it"
        );
    }

    #[test]
    fn the_newest_shells_history_is_the_one_taken() {
        let folder = folder("shells");
        for (shell, at) in [("old", 1_000_000), ("new", 2_000_000)] {
            let file = folder.join(shell).join("notices.json");
            std::fs::create_dir_all(file.parent().expect("a folder")).expect("made");
            std::fs::write(&file, "[]").expect("written");
            let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(at);
            File::options()
                .write(true)
                .open(&file)
                .and_then(|open| open.set_modified(when))
                .expect("dated");
        }
        assert_eq!(
            shells(&folder),
            Some(folder.join("new").join("notices.json"))
        );
        assert_eq!(shells(&folder.join("none")), None);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
