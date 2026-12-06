//! The record of what the train landed, and of each rider that left it
//! without landing, a line each in `train/landed.jsonl`, which cadence
//! reads for how long riders waited and whose change each landing was.
//!
//! A line is only ever added at the file's end, in one write, and none
//! is changed after: a room's record is carried home by a copy that
//! takes whole lines past what it holds. A write stopped short, by a
//! full disk or the machine going down, leaves a part line; the next
//! line starts on one of its own, so the part reads as no line and
//! what follows it still reads. The train and each `ready` write here,
//! and none holds the other off between looking at the record's end and
//! adding to it: two that find the same part line leave an empty line
//! after it, and one that looked before another's write stopped short
//! is joined to it as before.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use serde_json::json;

use super::stood::Stood;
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

/// What the record keeps of the run a landing came of.
pub(super) struct Ran<'a> {
    /// How long since it began, nothing where it ran no gate.
    pub seconds: u64,
    /// The kept pass that stood for its candidate, where it ran no gate
    /// (`stood.rs`).
    pub stood: Option<&'a Stood>,
}

/// Keep what landed at `landed`, the heads it carried, what each `rode`
/// as, and how long since its run began. The run's length isn't a rider's
/// wait: one boarded behind a split waited through every run before, which
/// only its boarding time shows. Its pull request and who opened it say
/// whose change it was, which a head alone doesn't. A landing whose
/// candidate ran no gate keeps no seconds, and names the candidate's
/// tree and the commit whose kept pass stood for it, so the runs the
/// rule saved can be counted and each traced to the pass it landed on;
/// the tree is the whole candidate's, which a landing GitHub cut short
/// holds only the first riders of.
pub(super) fn keep_landed(root: &Path, landed: &str, heads: &[String], rode: &Rode, ran: &Ran) {
    let mut line = json!({
        "at": crate::state::now(),
        "landed": landed,
        "heads": heads,
        "boarded": rode.boarded,
        "pulls": rode.pulls,
        "authors": rode.authors,
        "seconds": ran.seconds,
    });
    if let Some(stood) = ran.stood {
        line["tree"] = json!(stood.tree);
        line["stood"] = json!(stood.commit);
    }
    keep(root, &line, &format!("landing at {landed}"));
}

/// What became on main of the merge of a rider that fell.
#[derive(Clone, Copy)]
pub(super) enum Merged {
    /// The train reverted it.
    Reverted,
    /// It stands, though no gate ran that tree: the train couldn't
    /// revert it, or reverted none once GitHub couldn't say whether it
    /// merged a later rider.
    Stands,
    /// GitHub couldn't say what became of it, so it may stand or may
    /// not: whether it merged it, where the train then reverted
    /// nothing, or whether it merged the train's revert of it, which it
    /// opened and left open.
    Unknown,
}

/// What the record keeps of a rider that fell, beside its wait: the
/// riders its turn of the ride could cut, which name its pull request
/// and who opened it, and what became of its merge where the train
/// merged it.
#[derive(Clone, Copy)]
pub(super) struct Fell<'a> {
    mergings: &'a [Merging],
    merged: Option<Merged>,
}

impl<'a> Fell<'a> {
    /// A rider of a run that could cut `mergings`, which the train never
    /// merged onto main.
    pub(super) const fn of(mergings: &'a [Merging]) -> Self {
        Self {
            mergings,
            merged: None,
        }
    }

    /// The same rider, its merge onto main left as `merged`.
    pub(super) const fn merged(self, merged: Merged) -> Self {
        Self {
            merged: Some(merged),
            ..self
        }
    }
}

/// What the record keeps of one rider that fell, in hand rather than
/// lent by its run: its fall is tried again after that run ended, where
/// it left no trace the first time.
#[derive(Clone)]
pub(super) struct InHand {
    mergings: Vec<Merging>,
    merged: Option<Merged>,
}

impl Fell<'_> {
    /// What this keeps of the rider at `head`, in hand.
    pub(super) fn in_hand(self, head: &str) -> InHand {
        InHand {
            mergings: self
                .mergings
                .iter()
                .filter(|merging| merging.head == head)
                .cloned()
                .collect(),
            merged: self.merged,
        }
    }
}

impl InHand {
    /// What the record keeps of its rider, as a fall takes it.
    pub(super) fn fell(&self) -> Fell<'_> {
        Fell {
            mergings: &self.mergings,
            merged: self.merged,
        }
    }
}

/// How a rider left the train without landing.
#[derive(Clone, Copy)]
pub(super) enum Left<'a> {
    /// Refused, to run again alone, as `fall` takes one.
    Fell(Fell<'a>),
    /// Stepped off: its pull request a draft, moved on, closed or unread.
    Off,
}

/// Keep that the rider at `head`, which `boarded` when it was aboard, left
/// `how`, so its wait counts though it never landed: a train that sheds
/// riders would otherwise read better than it is. One that fell keeps
/// its pull request and who opened it as a landing does, none where its
/// turn of the ride can't tell, and whether its merge was reverted,
/// stands on main or is unknown to GitHub, none where the train never
/// merged it: a head alone says neither whose it was nor that main holds
/// a tree no gate ran. Says whether the line was kept.
pub(super) fn keep_left(root: &Path, head: &str, boarded: &[Option<u64>], how: Left) -> bool {
    let mut line = json!({
        "at": crate::state::now(),
        "boarded": boarded,
    });
    match how {
        Left::Off => line["off"] = json!([head]),
        Left::Fell(fell) => {
            let merging = fell.mergings.iter().find(|merging| merging.head == head);
            line["fell"] = json!([head]);
            line["pulls"] = json!([merging.map(|merging| merging.number)]);
            line["authors"] = json!([merging.and_then(|merging| merging.author.as_deref())]);
            line["merged"] = json!([fell.merged.map(|merged| match merged {
                Merged::Reverted => "reverted",
                Merged::Stands => "stands",
                Merged::Unknown => "unknown",
            })]);
        }
    }
    keep(root, &line, &format!("rider {head} leaving"))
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
/// left, saying whether it was kept. Where it can't be, `what` is said
/// not kept; where it is, and the record ended part way through a line,
/// that a line before it was lost: the part line is the only trace of a
/// landing or a fall with no line, and it is said by the write that set
/// it apart, once, rather than by each that failed after it. Either is
/// said once the line is tried, written rather than printed: a full
/// disk under the train's log, which is what stops a write short, would
/// panic `eprintln` before the line was tried.
fn keep(root: &Path, line: &serde_json::Value, what: &str) -> bool {
    let record = folder(root).join("landed.jsonl");
    let short = ends_short(&record);
    let apart = if short { "\n" } else { "" };
    let kept = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&record)
        .and_then(|mut file| file.write_all(format!("{apart}{line}\n").as_bytes()));
    let said = kept_said(&record, what, short, kept.as_ref().err());
    if !said.is_empty() {
        let _ = writeln!(std::io::stderr(), "{said}");
    }
    kept.is_ok()
}

/// What the train's log is told of a line tried on the record at
/// `record`, which ended `short` of a whole line before it: that `what`
/// wasn't kept, for `error`, or that the part line before it is lost,
/// and nothing of a line kept after a whole one.
pub(super) fn kept_said(
    record: &Path,
    what: &str,
    short: bool,
    error: Option<&std::io::Error>,
) -> String {
    match error {
        Some(error) => format!("merge-net: the train's {what} wasn't kept: {error}"),
        None if short => format!(
            "merge-net: the train's record {} ended part way through a line, as a write \
             stopped short leaves it, so that line is lost and the {what} starts on one of \
             its own",
            record.display()
        ),
        None => String::new(),
    }
}
