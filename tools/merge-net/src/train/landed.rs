//! The record of what the train landed, and of each rider that left it
//! without landing, a line each in `train/landed.jsonl`, which cadence
//! reads for how long riders waited and whose change each landing was.
//!
//! A line is only ever added at the file's end, in one write, and none
//! is changed after: a room's record is carried home by a copy that
//! takes whole lines past what it holds. A write stopped short, by a
//! full disk or the machine going down, leaves a part line; the next
//! line starts on one of its own, so the part reads as no line and
//! what follows it still reads.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use serde_json::json;

use super::{Merging, folder, riders};

/// When each of `heads` boarded, in their order, or none for a rider whose
/// file is gone or unreadable, so each slot still answers its head. Read
/// before the riders alight, which takes their files.
pub(super) fn boarded_at(root: &Path, heads: &[String]) -> Vec<Option<u64>> {
    let aboard = riders(root);
    heads
        .iter()
        .map(|head| {
            aboard
                .iter()
                .find(|rider| &rider.head == head)
                .map(|rider| rider.at)
        })
        .collect()
}

/// What the record keeps of each rider of a landing, in its heads' order,
/// each none where it can't be told, so every slot still answers its head.
pub(super) struct Rode {
    /// When it boarded, in seconds since the epoch.
    boarded: Vec<Option<u64>>,
    /// Its pull request's number.
    pulls: Vec<Option<u64>>,
    /// Who opened its pull request, by GitHub login.
    authors: Vec<Option<String>>,
}

/// What the record keeps of each of `heads`, riders under `root` that the
/// run cut as `mergings`. Read before the riders alight, which takes
/// their files.
pub(super) fn rode(root: &Path, mergings: &[Merging], heads: &[String]) -> Rode {
    let cut = |head: &String| mergings.iter().find(|merging| &merging.head == head);
    Rode {
        boarded: boarded_at(root, heads),
        pulls: heads
            .iter()
            .map(|head| cut(head).map(|merging| merging.number))
            .collect(),
        authors: heads
            .iter()
            .map(|head| cut(head).and_then(|merging| merging.author.clone()))
            .collect(),
    }
}

/// Keep what landed at `landed`, the heads it carried, what each `rode`
/// as, and how long since its run began. The run's length isn't a rider's
/// wait: one boarded behind a split waited through every run before, which
/// only its boarding time shows. Its pull request and who opened it say
/// whose change it was, which a head alone doesn't.
pub(super) fn keep_landed(root: &Path, landed: &str, heads: &[String], rode: &Rode, seconds: u64) {
    let line = json!({
        "at": crate::state::now(),
        "landed": landed,
        "heads": heads,
        "boarded": rode.boarded,
        "pulls": rode.pulls,
        "authors": rode.authors,
        "seconds": seconds,
    });
    keep(root, &line, &format!("landing at {landed}"));
}

/// How a rider left the train without landing.
#[derive(Clone, Copy)]
pub(super) enum Left {
    /// Refused, to run again alone, as `fall` takes one.
    Fell,
    /// Stepped off: its pull request a draft, moved on, closed or unread.
    Off,
}

/// Keep that the rider at `head`, which `boarded` when it was aboard, left
/// `how`, so its wait counts though it never landed: a train that sheds
/// riders would otherwise read better than it is. One that left a run
/// that tried to land, which cut `cut`, keeps its pull request and who
/// opened it as a landing does, none where the run can't tell: its
/// merge may stand on main, and a head alone doesn't say whose it was.
pub(super) fn keep_left(
    root: &Path,
    head: &str,
    boarded: &[Option<u64>],
    how: Left,
    cut: Option<&[Merging]>,
) {
    let field = match how {
        Left::Fell => "fell",
        Left::Off => "off",
    };
    let mut line = json!({
        "at": crate::state::now(),
        "boarded": boarded,
    });
    line[field] = json!([head]);
    if let Some(mergings) = cut {
        let rode = mergings.iter().find(|merging| merging.head == head);
        line["pulls"] = json!([rode.map(|merging| merging.number)]);
        line["authors"] = json!([rode.and_then(|merging| merging.author.as_deref())]);
    }
    keep(root, &line, &format!("rider {head} leaving"));
}

/// Whether the record at `path` ends part way through a line, as a write
/// stopped short leaves it; one that's empty or not there doesn't.
fn ends_short(path: &Path) -> bool {
    let mut last = *b"\n";
    File::open(path)
        .and_then(|mut file| {
            file.seek(SeekFrom::End(-1))?;
            file.read_exact(&mut last)
        })
        .is_ok_and(|()| last != *b"\n")
}

/// Add `line` to the record, on a line of its own whatever the last write
/// left, saying `what` wasn't kept where it can't be.
fn keep(root: &Path, line: &serde_json::Value, what: &str) {
    let record = folder(root).join("landed.jsonl");
    let apart = if ends_short(&record) { "\n" } else { "" };
    let kept = OpenOptions::new()
        .create(true)
        .append(true)
        .open(record)
        .and_then(|mut file| file.write_all(format!("{apart}{line}\n").as_bytes()));
    if let Err(error) = kept {
        eprintln!("merge-net: the train's {what} wasn't kept: {error}");
    }
}
