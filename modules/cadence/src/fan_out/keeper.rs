//! What cadence's keeper is asked of the signal's own reads: at which
//! reads failed running it is asked, and the words of each question.
//! The signal says nothing a read that fails would have it say, and
//! its silence would else read as all being well, so the keeper is
//! asked, as a question, since one told so with nothing else to do
//! would never read it.

use std::collections::{BTreeMap, BTreeSet};

use super::{Line, State};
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
/// and once it has gone no more: it is marked as the last question,
/// which what is kept of a read knows it by.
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
    Some(Line {
        last: true,
        ..Line::asking(KEEPER, text)
    })
}

/// What the reads of the records beyond the node gather: the lines
/// due, how each read went for the run's one line on stderr, how many
/// reads running each record had gone unread before this one, and the
/// records the keeper is asked of at this one.
pub(super) struct Gathered {
    pub(super) due: Vec<Line>,
    pub(super) read_as: Vec<String>,
    was_blind: BTreeMap<String, u32>,
    pub(super) blind: Vec<Blind>,
}

impl Gathered {
    /// Nothing gathered yet at a read, with each record's count of
    /// reads unread taken from `state`: one unread at this read is
    /// counted on from there, and one that reads is counted no more.
    pub(super) fn anew(state: &mut State) -> Self {
        Self {
            due: Vec::new(),
            read_as: Vec::new(),
            was_blind: std::mem::take(&mut state.blind),
            blind: Vec::new(),
        }
    }

    /// A record, `what` as the run's own line calls it, that went
    /// unread at this read for `why`: said on that line, and counted
    /// on from the reads running it had gone unread before. Once it
    /// is past a count the keeper is asked at and wasn't yet asked of
    /// it at ([`last_asked_at`]), cadence's keeper is asked
    /// of it, in the read's one question ([`asked_of`]): the signal
    /// says nothing that record would have it say, and its silence
    /// would else read as all being well. A record that reads is
    /// counted no more, so a later spell of it unread is asked of
    /// anew. The count is of reads the node answered at: a run whose
    /// read of the node fails reaches no record, and neither adds to
    /// it nor ends it.
    pub(super) fn went_unread(&mut self, state: &mut State, what: &str, why: &str) {
        self.read_as.push(format!("{what} went unread: {why}"));
        let before = self.was_blind.get(what).copied().unwrap_or(0);
        let running = before.saturating_add(1);
        state.blind.insert(what.to_owned(), running);
        if last_asked_at(running) > state.asked.get(what).copied().unwrap_or(0) {
            state.asked.insert(what.to_owned(), running);
            self.blind.push(Blind {
                what: what.to_owned(),
                running,
                last: last_words(why),
            });
        }
    }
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
