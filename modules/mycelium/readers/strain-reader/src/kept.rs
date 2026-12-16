//! What the reader keeps between rounds, in the folder its unit gives
//! it: what stands now, and the record of what it sensed.
//!
//! `standing.json` holds each strain that stands, by its unit, with
//! since when, its last hour and how its need fares. It is written whole
//! beside itself and renamed into place, so a round that ends midway
//! leaves it as the round before did. One that can't be read as what a
//! round wrote is set aside as `standing.unread` and the round begins
//! from nothing standing, saying so: each strain is then sensed anew,
//! and its need is put under the key it had, which the door answers as
//! it did the first time.
//!
//! `record/<UTC day>.jsonl` is the reader's own word of what it sensed
//! and when, a line each time a strain first stands (`stands`), its need
//! is put (`needed`) or can't be (`unneeded`), and it eases (`eased`).
//! A line is written in one append and never changed, so the minutes
//! from a strain standing to its need are read from two lines' times.
//! Both are the account's alone.

use std::collections::BTreeMap;
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::is_address;

/// The file of what stands, and where one that can't be read is put.
const STANDING: &str = "standing.json";
const UNREAD: &str = "standing.unread";

/// The largest file read as what stands, in bytes.
const LARGEST: u64 = 1024 * 1024;

/// The unit an overloaded cell's strain goes by.
#[must_use]
pub fn overloaded(address: &str) -> String {
    format!("strain/overloaded/{address}")
}

/// The cell a unit of an overloaded cell's strain names, where it is
/// one.
#[must_use]
pub fn overloaded_cell(unit: &str) -> Option<&str> {
    unit.strip_prefix("strain/overloaded/")
        .filter(|address| is_address(address))
}

/// How a strain's need fares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Need {
    /// It is still to be put, the door having said later so many times.
    Waits(u32),
    /// It was put, and the record says who took it.
    Put,
    /// None was put, the reader being told no door: it is put once a
    /// round is told one while the strain still stands.
    Doorless,
    /// None was put and none will be: the door refused it.
    None,
}

/// A strain that stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strain {
    /// When it first stood, in seconds since the epoch.
    pub since: u64,
    /// How many messages its cell was sent in the hour last read.
    pub heard: u32,
    /// What the median cell was sent in that hour.
    pub median: u32,
    /// How its need fares.
    pub need: Need,
}

/// Every strain that stands, by its unit.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Standing {
    pub strains: BTreeMap<String, Strain>,
}

impl Standing {
    /// What stands as the last round kept it in `folder`: nothing where
    /// no round has, and nothing, with why, where what is there can't
    /// be read as a round's writing, which is then set aside.
    pub fn read(folder: &Path) -> (Self, Option<String>) {
        let file = folder.join(STANDING);
        let read = fs::symlink_metadata(&file).and_then(|held| {
            if held.is_file() && held.len() <= LARGEST {
                fs::read(&file)
            } else {
                Err(io::Error::other("it is no plain file of a round's size"))
            }
        });
        let why = match read {
            Ok(text) => match serde_json::from_slice::<Self>(&text) {
                Ok(standing) if standing.strains.keys().all(|unit| is_unit(unit)) => {
                    return (standing, None);
                }
                Ok(_) => "it names a unit that is no strain's".to_owned(),
                Err(why) => why.to_string(),
            },
            Err(none) if none.kind() == io::ErrorKind::NotFound => {
                return (Self::default(), None);
            }
            Err(why) => why.to_string(),
        };
        // Set aside for whoever asks why, where it can be; where it
        // can't, the round's own write replaces it all the same.
        let aside = fs::rename(&file, folder.join(UNREAD)).is_ok();
        let kept = if aside { "set aside as" } else { "left beside" };
        (
            Self::default(),
            Some(format!(
                "what stood can't be read ({why}); it is {kept} {UNREAD} and every strain is \
                 sensed anew"
            )),
        )
    }

    /// Keeps this in `folder` as what stands.
    pub fn write(&self, folder: &Path) -> io::Result<()> {
        let text = serde_json::to_vec(self).map_err(io::Error::other)?;
        write_whole(&folder.join(STANDING), &text)
    }
}

/// Whether `unit` is one a round keeps a strain under.
fn is_unit(unit: &str) -> bool {
    overloaded_cell(unit).is_some()
}

/// Writes `kept` at `file` whole, the account's alone, through a file
/// beside it renamed over it.
fn write_whole(file: &Path, kept: &[u8]) -> io::Result<()> {
    let beside = file.with_extension("json.new");
    let mut draft = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&beside)?;
    draft.write_all(kept)?;
    draft.sync_all()?;
    fs::rename(&beside, file)
}

/// How a strain moved, as a line of the record says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Moved {
    /// It first stands, its cell sent `heard` where the median cell was
    /// sent `median`.
    Stands { heard: u32, median: u32 },
    /// Its need was put: the need's id, and the cell that took it or
    /// the cell started for it.
    Needed {
        need: String,
        took: Option<String>,
        started: Option<String>,
    },
    /// No need was put, and why.
    Unneeded { why: String },
    /// It eased, its cell sent `heard`, having stood `stood` seconds.
    Eased {
        heard: u32,
        stood: u64,
        why: &'static str,
    },
}

/// The line of the record that says `unit` moved so at `now`, in
/// seconds since the epoch.
#[must_use]
pub fn line(unit: &str, moved: &Moved, now: u64) -> Value {
    let at = terminal_kit::time::rfc3339(i64::try_from(now).unwrap_or(i64::MAX));
    let mut line = serde_json::json!({"at": at, "strain": unit});
    let more = match moved {
        Moved::Stands { heard, median } => {
            serde_json::json!({"moved": "stands", "heard": heard, "median": median})
        }
        Moved::Needed {
            need,
            took,
            started,
        } => serde_json::json!({"moved": "needed", "need": need, "took": took, "started": started}),
        Moved::Unneeded { why } => serde_json::json!({"moved": "unneeded", "why": why}),
        Moved::Eased { heard, stood, why } => {
            serde_json::json!({"moved": "eased", "heard": heard, "stood": stood, "why": why})
        }
    };
    if let (Some(line), Value::Object(more)) = (line.as_object_mut(), more) {
        line.extend(more);
    }
    line
}

/// Adds `line` to the record of its day under `folder`, the day `now`,
/// in seconds since the epoch, falls on.
pub fn record(folder: &Path, line: &Value, now: u64) -> io::Result<()> {
    let record = folder.join("record");
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&record)?;
    let day: String = terminal_kit::time::rfc3339(i64::try_from(now).unwrap_or(i64::MAX))
        .chars()
        .take(10)
        .collect();
    let mut said = line.to_string();
    said.push('\n');
    // One write of the whole line to a file opened to append, so a line
    // is never cut by another round's.
    OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .open(record.join(format!("{day}.jsonl")))?
        .write_all(said.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 16 December 2026 at 04:30:00 UTC.
    const NOW: u64 = 1_797_395_400;

    fn standing() -> Standing {
        Standing {
            strains: [(
                overloaded("HARBOR"),
                Strain {
                    since: NOW,
                    heard: 66,
                    median: 6,
                    need: Need::Waits(2),
                },
            )]
            .into(),
        }
    }

    #[test]
    fn what_stands_is_read_back_as_it_was_kept() {
        let folder = tempfile::tempdir().expect("a folder");
        standing().write(folder.path()).expect("it is kept");
        assert_eq!(Standing::read(folder.path()), (standing(), None));
        let text = fs::read_to_string(folder.path().join(STANDING)).expect("it is there");
        assert_eq!(
            text,
            r#"{"strains":{"strain/overloaded/HARBOR":{"since":1797395400,"heard":66,"median":6,"need":{"waits":2}}}}"#
        );
    }

    #[test]
    fn a_folder_no_round_has_kept_anything_in_holds_nothing_standing() {
        let folder = tempfile::tempdir().expect("a folder");
        assert_eq!(Standing::read(folder.path()), (Standing::default(), None));
    }

    #[test]
    fn what_no_round_wrote_is_set_aside_and_nothing_stands() {
        for written in [
            "{ cut short",
            r#"{"strains": {}, "more": 1}"#,
            r#"{"strains": {"strain/overloaded/not an address":
                {"since": 1, "heard": 1, "median": 1, "need": "put"}}}"#,
            r#"{"strains": {"changes/git.example/a/b/1":
                {"since": 1, "heard": 1, "median": 1, "need": "put"}}}"#,
        ] {
            let folder = tempfile::tempdir().expect("a folder");
            fs::write(folder.path().join(STANDING), written).expect("it is written");
            let (read, why) = Standing::read(folder.path());
            assert_eq!(read, Standing::default(), "{written} was believed");
            let why = why.expect("it says why nothing stands");
            assert!(why.contains("set aside as standing.unread"), "{why}");
            assert_eq!(
                fs::read_to_string(folder.path().join(UNREAD)).expect("it was set aside"),
                written
            );
        }
    }

    #[test]
    fn each_move_is_a_line_of_its_day_s_record_in_the_order_it_was_said() {
        let folder = tempfile::tempdir().expect("a folder");
        let unit = overloaded("HARBOR");
        let moves = [
            (
                Moved::Stands {
                    heard: 66,
                    median: 6,
                },
                NOW,
            ),
            (
                Moved::Needed {
                    need: "strain@kestrel/abc".to_owned(),
                    took: None,
                    started: Some("SKIFF1".to_owned()),
                },
                NOW + 60,
            ),
            (
                Moved::Eased {
                    heard: 12,
                    stood: 7200,
                    why: "fell",
                },
                NOW + 7200,
            ),
        ];
        for (moved, at) in &moves {
            record(folder.path(), &line(&unit, moved, *at), *at).expect("the line is added");
        }
        let day = fs::read_to_string(folder.path().join("record/2026-12-16.jsonl"))
            .expect("the day's record is there");
        assert_eq!(
            day,
            concat!(
                r#"{"at":"2026-12-16T04:30:00Z","heard":66,"median":6,"moved":"stands","strain":"strain/overloaded/HARBOR"}"#,
                "\n",
                r#"{"at":"2026-12-16T04:31:00Z","moved":"needed","need":"strain@kestrel/abc","started":"SKIFF1","strain":"strain/overloaded/HARBOR","took":null}"#,
                "\n",
                r#"{"at":"2026-12-16T06:30:00Z","heard":12,"moved":"eased","stood":7200,"strain":"strain/overloaded/HARBOR","why":"fell"}"#,
                "\n",
            )
        );
    }

    #[test]
    fn a_line_said_after_midnight_goes_in_the_next_day_s_record() {
        let folder = tempfile::tempdir().expect("a folder");
        let unit = overloaded("HARBOR");
        let why = "no door is told".to_owned();
        let later = NOW + 20 * 3600;
        record(
            folder.path(),
            &line(&unit, &Moved::Unneeded { why }, later),
            later,
        )
        .expect("the line is added");
        let day = fs::read_to_string(folder.path().join("record/2026-12-17.jsonl"))
            .expect("the next day's record is there");
        assert!(day.contains(r#""moved":"unneeded","strain""#), "{day}");
    }

    #[test]
    fn a_unit_names_its_cell_only_where_it_is_an_overloaded_cell_s() {
        assert_eq!(overloaded_cell(&overloaded("HARBOR")), Some("HARBOR"));
        for unit in [
            "strain/overloaded/",
            "strain/unanswered/HARBOR",
            "strain/overloaded/a b",
        ] {
            assert_eq!(overloaded_cell(unit), None, "{unit} named a cell");
        }
    }
}
