//! The lines saying what moved of one cell's senses from one
//! gathering to the next ([`moved`]), and the senses a look left out
//! after they were taken, which wait and are no word of their own
//! ([`Waited`]).
//!
//! A look leaves a session out for a few seconds as it loads again or
//! is parked and resumed, so a sense it had taken waits on the next
//! look that tells its fence ([`super::look_waited`]). The log said
//! it no longer sensed each, then that it sensed each anew, a line a
//! sense each way, though nothing was lowered or newly taken: its
//! record waited, set aside ([`super::super::sensed`]). A sense that
//! so waits is now said by the look's own line alone, which counts
//! them, and once a look tells and it is taken again, one line of its
//! cell's says how many are, where the look's line was said.

use std::collections::{BTreeMap, BTreeSet};

use super::{Cell, counted, escaped, named};

/// The lines saying what moved of one cell's senses.
#[derive(Default)]
pub(super) struct Moved {
    /// Each sense no longer taken as it was.
    pub(super) lowered: Vec<String>,
    /// Each sense newly taken, then each newly refused, then how many
    /// that waited on a look are taken again.
    pub(super) raised: Vec<String>,
}

/// Each session's senses a look left out after they were taken, by
/// their want's ids, while they wait on a look that tells.
#[derive(Default)]
pub(super) struct Waited(BTreeMap<String, Waits>);

/// One session's senses that wait on a look.
#[derive(Default)]
struct Waits {
    /// Their want's ids.
    ids: BTreeSet<String>,
    /// Whether the log said that its senses wait on a look.
    said: bool,
    /// Its cell's address as they began to wait, for a cell no
    /// gathering holds while they wait.
    address: String,
}

impl Waited {
    /// Holds that the log said `session`'s senses wait on a look.
    pub(super) fn said(&mut self, session: &str) {
        if let Some(waits) = self.0.get_mut(session) {
            waits.said = true;
        }
    }

    /// Each session it holds, those with senses waiting among them.
    pub(super) fn sessions(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }

    /// Lets go of each session `stays` doesn't hold to.
    pub(super) fn keep_only(&mut self, stays: impl Fn(&str) -> bool) {
        self.0.retain(|session, _| stays(session));
    }
}

/// The lines saying what moved of `session`'s senses from `before` to
/// `after`, either none where it wasn't or isn't sensing: each sense
/// no longer taken as it was, each newly taken, and each newly
/// refused, with its cell's address and its want's id. A sense said
/// anew under an id is one lowered and one taken. A sense whose want's
/// id is among `unshown`, left out by a look, waits rather than being
/// lowered and is said by no line here; taken again, it is said in one
/// line with the others of its cell, where the log said they waited,
/// and let go, neither taken nor refused, as where its session went,
/// in one line with the others of its cell.
pub(super) fn moved(
    session: &str,
    before: Option<&Cell>,
    after: Option<&Cell>,
    unshown: &BTreeSet<String>,
    waited: &mut Waited,
) -> Moved {
    let none = Cell::default();
    let waits = waited.0.entry(session.to_owned()).or_default();
    let address = after
        .or(before)
        .map_or(&waits.address, |cell| &cell.address);
    let who = named(address);
    let (before, after) = (before.unwrap_or(&none), after.unwrap_or(&none));
    let mut lines = Moved::default();
    for wanted in &before.taken {
        if after.taken.contains(wanted) {
            continue;
        }
        if unshown.contains(&wanted.id) {
            waits.ids.insert(wanted.id.clone());
            waits.address.clone_from(&before.address);
            continue;
        }
        lines.lowered.push(format!(
            "mycelium: {who} no longer senses {} ({})",
            wanted.sense.unit(),
            escaped(&wanted.id)
        ));
    }
    let mut again = 0;
    for wanted in &after.taken {
        if before.taken.contains(wanted) {
            continue;
        }
        if waits.ids.remove(&wanted.id) {
            again += 1;
            continue;
        }
        lines.raised.push(format!(
            "mycelium: {who} senses {} ({})",
            wanted.sense.unit(),
            escaped(&wanted.id)
        ));
    }
    for refused in &after.refused {
        if !before.refused.contains(refused) {
            lines.raised.push(format!(
                "mycelium: a sense of {who} ({}) isn't taken: {}",
                escaped(&refused.id),
                escaped(&refused.why)
            ));
        }
    }
    if again > 0 && waits.said {
        let verb = if again == 1 { "is" } else { "are" };
        lines.raised.push(format!(
            "mycelium: a look told the fence of {who}, so {} that waited on it {verb} taken \
             again",
            counted(again, "sense")
        ));
    }
    let refused = |id: &String| after.refused.iter().any(|refused| refused.id == *id);
    let let_go = waits
        .ids
        .iter()
        .filter(|id| !unshown.contains(*id) && !refused(id))
        .count();
    if let_go > 0 {
        let verb = if let_go == 1 { "is" } else { "are" };
        lines.lowered.push(format!(
            "mycelium: {} of {who} that waited on a look {verb} let go",
            counted(let_go, "sense")
        ));
    }
    waits.ids.retain(|id| unshown.contains(id));
    if waits.ids.is_empty() {
        waits.said = false;
    }
    lines
}

/// The line saying `senses` of `cells` were lowered with no line each,
/// since senses had said all they may in a minute.
pub(super) fn lowered_unsaid(senses: usize, cells: usize) -> String {
    format!(
        "mycelium: {} of {} lowered with no line each, since senses have said all they may in a \
         minute",
        counted(senses, "sense"),
        counted(cells, "cell")
    )
}
