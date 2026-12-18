//! A worker's word of who started a hold of its own, where the
//! starter's address shows on another machine: whether that machine
//! vouches for it, and the judging again of each word not kept.
//!
//! A worker's node is whoever runs on the machine lent, so its word
//! that a cell living elsewhere started one of its holds is no
//! book's. The cell's own machine keeps the book that asked for the
//! start, and says beside the presence of the cell's session the
//! holds on other machines that book names it the starter of, which
//! the end that hears it lays in that session's row
//! ([`crate::link::before`]). So the two words meet here: the
//! worker's, of its own hold, is kept where a row another machine
//! sent of a session going by that address lists the worker and the
//! hold. Neither alone names a starter: a row's list starts nothing
//! and names no hold of this machine's, and the worker's word of an
//! address shown elsewhere is dropped where no such row bears it
//! out.
//!
//! The two cross different links in no order, and an idle lane says
//! its presence once. So a word not kept is remembered, by its
//! session, and judged again as the rows move
//! ([`End::starters_judged_again`]): once the starter's machine
//! lists the hold, the lane's row is kept again naming the starter.
//! At most [`REMEMBERED_MOST`] are remembered a link; one past them
//! is judged when its lane next says its presence, as each was
//! before any was remembered.
//!
//! What it leaves open: two machines that each say what is not so,
//! one showing the address and listing the hold and one naming the
//! address its hold's starter, have that starter kept here. What
//! the word gives is a line on a map and a telling of that address;
//! a reader takes no starter as leave for anything.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::link::before::started_on_in;
use crate::link::{End, answers_to, now, usable};
use crate::mesh;
use crate::store::{self, Reading, Store};

/// The most words of a starter a link remembers as not kept, to
/// judge again.
const REMEMBERED_MOST: usize = 256;

/// The words of a starter a link kept none of, said by the worker
/// at its other end.
#[derive(Debug, Default)]
pub(in crate::link) struct Unkept {
    /// Whether this link has said that it kept none of one.
    said: bool,
    /// By its session, the hold a word was said of and the address
    /// it named that hold's starter.
    words: BTreeMap<String, (String, String)>,
}

impl Unkept {
    /// Forgets the word remembered of `session`, since its lane has
    /// said its presence anew.
    pub(super) fn forget(&mut self, session: &str) {
        self.words.remove(session);
    }

    /// Whether this is the first word the link kept none of, which
    /// alone is said.
    pub(super) fn first(&mut self) -> bool {
        !std::mem::replace(&mut self.said, true)
    }

    /// Remembers that `by` was said to have started `held`, the hold
    /// of `session`, where there is room for one more: at the most,
    /// those whose lane's row `reading` holds no longer, or holds in
    /// another hold, are let go first.
    pub(super) fn remember(
        &mut self,
        reading: &Reading,
        worker: &str,
        session: &str,
        (held, by): (&str, &str),
    ) {
        if self.words.len() >= REMEMBERED_MOST {
            let stands = |session: &str, held: &str| lane(reading, worker, session, held).is_some();
            (self.words).retain(|session, (held, _)| stands(session, held));
        }
        if self.words.len() < REMEMBERED_MOST {
            let word = (held.to_owned(), by.to_owned());
            self.words.insert(session.to_owned(), word);
        }
    }
}

/// The row `reading` holds of `session` through `worker`, where it
/// is held there as `held`.
fn lane<'read>(
    reading: &'read Reading,
    worker: &str,
    session: &str,
    held: &str,
) -> Option<&'read store::Presence> {
    let held_as =
        |row: &&store::Presence| row.body.get(mesh::HELD_AS).and_then(Value::as_str) == Some(held);
    (reading.presences.iter())
        .filter(|row| row.session == session && row.elsewhere.as_deref() == Some(worker))
        .find(held_as)
}

/// The rows of `reading` that list a hold on `worker` among those
/// their session's cell started, each with the ids of those holds:
/// rows another machine than `worker` sent, so neither this
/// machine's own nor one `worker` sent of itself is among them.
pub(super) fn vouching<'read>(
    reading: &'read Reading,
    worker: &str,
) -> Vec<(&'read store::Presence, Vec<String>)> {
    let sent_by_another = |row: &&store::Presence| {
        (row.elsewhere.as_deref()).is_some_and(|machine| machine != worker)
    };
    let listed = |row: &'read store::Presence| {
        let holds = started_on_in(&row.body).into_iter();
        let there: Vec<String> = holds
            .filter(|hold| hold.machine == worker)
            .map(|hold| hold.held)
            .collect();
        (!there.is_empty()).then_some((row, there))
    };
    (reading.presences.iter())
        .filter(sent_by_another)
        .filter_map(listed)
        .collect()
}

/// Whether one of `vouching` ([`vouching`]) is of a session going by
/// `by` and lists `held`.
pub(super) fn vouched(vouching: &[(&store::Presence, Vec<String>)], held: &str, by: &str) -> bool {
    (vouching.iter())
        .filter(|(_, holds)| holds.iter().any(|listed| listed == held))
        .any(|(row, _)| answers_to(row, by))
}

impl<S: Store> End<S> {
    /// Judges again each word of a starter this link kept none of
    /// (see the module), as the rows moved: one whose starter's
    /// machine has come to list the hold, and whose address no
    /// session of this machine goes by, is kept, its lane's row put
    /// again as it stands with the starter named. One whose lane's
    /// row has gone, or stands in another hold or names a starter,
    /// is let go; the rest are remembered still. Nothing is read
    /// where none is remembered, and where sessions live is worked
    /// out only for a word a row vouches for.
    pub(in crate::link) fn starters_judged_again(&mut self) {
        if self.starters_unkept.words.is_empty() {
            return;
        }
        let reading = self.store.reading();
        let vouching = vouching(&reading, &self.other);
        if vouching.is_empty() {
            return;
        }
        let mut known = None;
        for (session, (held, by)) in std::mem::take(&mut self.starters_unkept.words) {
            if !vouched(&vouching, &held, &by) {
                self.starters_unkept.words.insert(session, (held, by));
                continue;
            }
            let known = known.get_or_insert_with(|| usable::known(&reading, now()));
            if known.shown_here(&by) {
                self.starters_unkept.words.insert(session, (held, by));
                continue;
            }
            let row = lane(&reading, &self.other, &session, &held);
            let Some(row) = row.filter(|row| row.body.get(mesh::STARTED_BY_AS).is_none()) else {
                continue;
            };
            let mut body = Value::clone(&row.body);
            if let Some(fields) = body.as_object_mut() {
                fields.insert(mesh::STARTED_BY_AS.to_owned(), Value::String(by));
            }
            // A put the store refuses holds the row among the unkept,
            // as any refused does, with the starter in it.
            let _refused_is_held = self.keep_presence(&session, body, None);
        }
    }
}
