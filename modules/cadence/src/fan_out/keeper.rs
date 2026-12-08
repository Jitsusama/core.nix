//! What cadence's keeper is asked of the signal's own reads: at which
//! reads failed running it is asked, and the words of each question.
//! The signal says nothing a read that fails would have it say, and
//! its silence would else read as all being well, so the keeper is
//! asked, as a question, since one told so with nothing else to do
//! would never read it.

use std::collections::BTreeSet;

use super::Line;
use crate::KEEPER;
use crate::card::quoted;

/// How many reads running may fail before the keeper is asked, of the
/// node or of one record beyond it: one run is ten minutes, so half an
/// hour of saying nothing.
pub(super) const FAILED_RUNNING: u32 = 3;

/// The newest count at or under `running` that the keeper is asked
/// at, and nothing where it isn't yet asked. It is asked at the
/// [`FAILED_RUNNING`]th read failed running, and again each time that
/// many have doubled, at an hour, two, four and on, so a question
/// that went and was let lie isn't the last of it, and an outage is
/// asked of with how long it has then run. The node's read, or a
/// record's, is asked of where this is past the count the keeper was
/// last asked of it at, so a question that didn't go is asked at the
/// next read, with the count as it then stands, and not at the next
/// doubling.
pub(super) fn last_asked_at(running: u32) -> u32 {
    match running / FAILED_RUNNING {
        0 => 0,
        times => FAILED_RUNNING << times.ilog2(),
    }
}

/// The most of a failed read's last words the keeper is told.
pub(super) const FAULT_AT_MOST: usize = 300;

/// A failed read's last words as the keeper is told them. They are
/// another's, and told between quotes: cleaned, kept from closing
/// those quotes, and cut to [`FAULT_AT_MOST`] with a mark where more
/// of them followed ([`quoted`]).
pub(super) fn last_words(why: &str) -> String {
    quoted(why, FAULT_AT_MOST)
}

/// What the keeper is asked once the node's read has failed `running`
/// reads running, with the node's [`last_words`], quoted as another's.
pub(super) fn failing(running: u32, why: &str) -> String {
    let last = last_words(why);
    format!(
        "The fan-out signal's read of the node has failed {running} reads running, so it \
         says nothing of any room until it reads again. That read's last words: \"{last}\""
    )
}

/// The one question the keeper is asked of the copies taken as laid
/// no more, each of `records` as the run's own line calls it, or none
/// where there is none: each read once and has been gone more than
/// `reads` reads running. The signal reads those records no more from
/// then, so its silence on them says nothing, and nothing else would
/// say that it stopped asking. A folder emptied lets every copy go at
/// one read, and a question for each would be as many turns of the
/// keeper's for one fault. It is asked at each read until it goes,
/// and once it has gone no more.
pub(super) fn let_go(records: &BTreeSet<String>, reads: u32) -> Option<Line> {
    let each: Vec<&str> = records.iter().map(String::as_str).collect();
    let text = match each.as_slice() {
        [] => return None,
        [what] => format!(
            "Cadence signal: the copy of {what} that was there has been gone more than {reads} \
             reads running, so it is taken as laid no more: the signal says nothing that \
             record would have it say, and asks of it no more, until a copy of it reads \
             again. If that record is kept on a room still, its copier has stopped. Asked \
             once."
        ),
        several => format!(
            "Cadence signal: the copies of {} records that were there have each been gone \
             more than {reads} reads running, so each is taken as laid no more: {}. The \
             signal says nothing those records would have it say, and asks of them no more, \
             until a copy of each reads again. If those records are kept on a room still, \
             their copier has stopped. Asked once.",
            several.len(),
            several.join("; ")
        ),
    };
    Some(Line::asking(KEEPER, text))
}

/// A record the keeper is asked of at a read: what the run's own line
/// calls it, how many reads running it has gone unread, and that
/// read's [`last_words`].
pub(super) struct Blind {
    pub(super) what: String,
    pub(super) running: u32,
    pub(super) last: String,
}

/// The one question the keeper is asked at a read, of each record it
/// is then asked of, or none where there is none. A copier stopped
/// leaves several records unread at once, and a question for each
/// would be as many turns of the keeper's for one fault. The words
/// each read failed with are another's, so they are quoted.
pub(super) fn asked_of(blind: &[Blind]) -> Option<Line> {
    let text = match blind {
        [] => return None,
        [one] => format!(
            "Cadence signal: its read of {} has failed {} reads running, so it says nothing \
             that record would have it say until it reads again. That read's last words: \
             \"{}\"",
            one.what, one.running, one.last
        ),
        several => {
            let each: Vec<String> = several
                .iter()
                .map(|one| {
                    format!(
                        "{}, {} reads running, whose last words were \"{}\"",
                        one.what, one.running, one.last
                    )
                })
                .collect();
            format!(
                "Cadence signal: its reads of {} records have failed, so it says nothing \
                 those records would have it say until each reads again: {}",
                several.len(),
                each.join("; ")
            )
        }
    };
    Some(Line::asking(KEEPER, text))
}
