//! A pass's row in the journal, and how it is made from the pass's
//! report and its seconds, apart from the journal's other lines and
//! its file so neither passes 800 lines.

use crate::band::Band;
use crate::giving_way::Way;
use crate::pace::Paced;
use crate::pass::{Report, SessionKept, Spent};
use serde_json::{Value, json};
use std::path::PathBuf;

/// A pass, how it ended, and how long it took; what set it going, how
/// many things it was handed, how many of those its windows made due
/// and it judged, each once, taken, kept or failed, and how long the
/// survey that offered them took, or none when no survey did. One that
/// ended exhausted having judged none had nothing due, so it can be
/// told from one that kept all it judged; a reach that ended reached
/// having judged none was at its target already. Every pass one survey
/// served carries its seconds, so passes of one step at the same
/// seconds shared one walk. Each says too what it read from disk, and
/// what its survey did, where that can be told, so the walk that costs
/// the disk most is named; and what the whole guard read while it ran,
/// the commands it ran and waited for among them, which its own count
/// leaves out: on 9 December three passes collecting Nix's garbage
/// said they read 6 MB while their deletes read 8 GB. And where its
/// seconds went beside its takes: how long its pacer `rested`, and
/// how long it waited to settle before measuring and how many times
/// (`batches`), since a pass on 11 December took one install in 568
/// seconds and nothing said which held them; and what its pacer did,
/// so a pace is judged from the rows: its `rests` and `unlinks`, how
/// long of its resting it waited on a `strained` disk, and the middle
/// and the slowest of its probe's syncs, each null where no sync
/// answered. What it freed is what
/// it measured: the listed size of what it took since it last
/// measured and ended before measuring is `unmeasured`. How many its
/// windows made `due` as it last planned stands beside how many it
/// judged, so a pass its length cut says what it left. And what it
/// left only for a
/// session that lives, or none where it has nothing to say of that
/// (`pass::left_for_sessions`): the log says so only as the count
/// changes, so passes that left three and passes that left none read
/// alike there until the next line. And what it gave way to
/// (`gave_way`), where it ended for another disk grown short of room,
/// a thaw or a writers' hold, by the disk, the writer or the file,
/// and null where it ended for none: a `stopped` end said nothing of
/// which, and how often a pass is cut so is counted from these rows.
/// And the worst band a measure of its own found its disk in
/// (`measured`), null where it measured nothing: `band` holds the
/// pass's aim too, and a notice is worded by this, so without it a
/// row said «nearly-full» beside a notice of a disk still filling
/// and nothing kept said why.
/// And when and where it ran ([`Ran`]): `at` is its step's time, as
/// every pass of that step says, so a row said neither which disk it
/// was for nor when it began, and a night's passes on two disks were
/// told apart only by their bands.
#[derive(Clone, Debug, PartialEq)]
pub struct Passed {
    pub at: f64,
    pub began: f64,
    pub disk: PathBuf,
    pub band: Band,
    pub end: String,
    pub freed: u64,
    pub unmeasured: u64,
    pub seconds: f64,
    pub paced: Paced,
    pub settled: f64,
    pub batches: usize,
    pub why: &'static str,
    pub offered: usize,
    pub judged: usize,
    pub due: usize,
    pub surveyed: Option<f64>,
    pub read: Option<u64>,
    pub survey_read: Option<u64>,
    pub whole_read: Option<u64>,
    pub left_for_sessions: Option<SessionKept>,
    pub gave_way: Option<String>,
    pub measured: Option<Band>,
}

/// When and where a pass ran: `at` its step's time, which its row is
/// sorted by and its start's line carries too; when it truly `began`,
/// its survey where its step's survey was told as its start, which a
/// step's second disk does only once the first one's pass is over; and
/// the watched `disk` it ran on, by where it is mounted, as its
/// start's `path` and the status name it.
#[derive(Clone, Debug, PartialEq)]
pub struct Ran {
    pub at: f64,
    pub began: f64,
    pub disk: PathBuf,
}

/// What a pass's row says that neither its report nor its seconds do:
/// when and where it ran, how the guard words its end, what set it going, how
/// many things it was handed, its survey's seconds, what it, its
/// survey and the whole guard read, what it left only for sessions, and
/// what it gave way to, which its row words as a line does: with a
/// writer's name, which another process chose, quoted and escaped.
pub struct Beside {
    pub ran: Ran,
    pub end: String,
    pub why: &'static str,
    pub offered: usize,
    pub surveyed: Option<f64>,
    pub read: Option<u64>,
    pub survey_read: Option<u64>,
    pub whole_read: Option<u64>,
    pub left_for_sessions: Option<SessionKept>,
    pub gave_way: Option<Way>,
}

impl Passed {
    /// The row of the pass `report` tells of, which `spent` its seconds
    /// so: each figure of the two under its own name, with what `beside`
    /// says.
    #[must_use]
    pub fn of(report: &Report, spent: &Spent, beside: Beside) -> Passed {
        Passed {
            at: beside.ran.at,
            began: beside.ran.began,
            disk: beside.ran.disk,
            band: report.band,
            end: beside.end,
            freed: report.freed,
            unmeasured: report.unmeasured,
            seconds: spent.seconds,
            paced: spent.paced,
            settled: report.settled,
            batches: report.settles,
            why: beside.why,
            offered: beside.offered,
            judged: report.actions.len(),
            due: report.due,
            surveyed: beside.surveyed,
            read: beside.read,
            survey_read: beside.survey_read,
            whole_read: beside.whole_read,
            left_for_sessions: beside.left_for_sessions,
            gave_way: beside.gave_way.as_ref().map(Way::to),
            measured: report.measured,
        }
    }

    pub(super) fn json(&self) -> Value {
        let left = self
            .left_for_sessions
            .map(|left| json!({ "builds": left.builds, "bytes": left.bytes, "roots": left.roots }));
        let paced = self.paced;
        let (sync_middle, sync_worst) = paced.synced.unzip();
        // Only a sync feels strain, so with none answered it is unknown.
        let strained = paced.synced.map(|_| paced.strained);
        json!({
            "event": "pass", "at": self.at, "began": self.began,
            "band": self.band, "end": self.end,
            "freed": self.freed, "unmeasured": self.unmeasured, "seconds": self.seconds,
            "rested": paced.rested, "strained": strained, "rests": paced.rests,
            "unlinks": paced.unlinks, "sync_middle": sync_middle, "sync_worst": sync_worst,
            "settled": self.settled, "batches": self.batches,
            "why": self.why, "offered": self.offered, "judged": self.judged, "due": self.due,
            "surveyed": self.surveyed, "read": self.read, "survey_read": self.survey_read,
            "whole_read": self.whole_read, "left_for_sessions": left,
            "gave_way": self.gave_way, "measured": self.measured,
        })
    }
}
