//! Whether a line this machine's own sessions said waits on the
//! judge of what leaves a machine before an end sends it.
//!
//! A message that bears a word the judge is asked of
//! ([`mesh::bears`]) is laid in the mesh's folder by its session's
//! own harness, so an end reads it as soon as its node does and
//! can't ask the node of it. The node marks its answer in the store
//! ([`Marked`]) and an end reads the mark: it sends such a line
//! only once it is marked as one that may leave, and passes over
//! one not marked yet, noting nothing of it, since the mark's
//! landing is told as the line's own file changing is and the end
//! reads it again then. One marked to stay is passed over the same
//! way, nothing noted: a mark is one run of a node's answer, and a
//! node that starts again may answer otherwise. One that says a
//! word this node doesn't know stays, whatever is marked. Nothing
//! here asks the node of a line, and what can't be read as cleared
//! stays.
//!
//! A line heard over a link is asked of nothing: it left its own
//! machine by that machine's judge, and a machine that only passes
//! it on holds no session to judge it by. On a machine made to
//! work nothing is asked either, as its node asks its judge
//! nothing, so an end there reads no mark
//! ([`End::made_to_work`]).
//!
//! An end another machine dialled runs in a process of its own,
//! whose store holds none of its node's marks. It keeps them by the
//! watch it already holds of its node
//! ([`crate::link::presence::told::stuck`]), asked there for the
//! node's `leaves` too: each answer is said into the end's own
//! store ([`Mirror`]), the first in place of all it held, and a
//! watch that ends lets every one go, so no mark outlives the node
//! that judged. Until a watch answers, and under a node from before
//! the kind, such an end holds no mark and its lines wait.

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::link::declared_heard::Here;
use crate::link::{End, HEARD_FROM};
use crate::mesh::{self, Bears};
use crate::store::Store;
use crate::store::leaves::{KIND, Marked};

/// What an end does with a line, by the judge of what leaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::link) enum Leaves {
    /// It is sent as any line is.
    Goes,
    /// Its node has yet to mark it: it is passed over, and read
    /// again once the mark lands.
    Unjudged,
    /// Its node marked it to stay: it is passed over as one not
    /// marked is, and read again should the mark turn.
    Kept,
    /// It stays on this machine by what it says itself, whatever
    /// is marked.
    Stays,
}

/// What the message whose fields are `said` bears that the judge is
/// asked of on this machine: nothing where it bears nothing, or was
/// heard over a link, kept as a worker's word or marked as heard
/// from another machine, as [`crate::link::heard_over_a_link`]
/// reads it.
pub(crate) fn asked_of<'said>(said: impl Fn(&str) -> Option<&'said Value>) -> Option<Bears> {
    let heard = said("worker").is_some() || said(HEARD_FROM).is_some();
    Some(mesh::bears(said(mesh::BEARS))).filter(|bears| *bears != Bears::Nothing && !heard)
}

/// What an end does with the line `id`, which says `body`, by what
/// its node's judge marked in `store`, read only where the line
/// bears the word and its machine isn't one `made` to work.
pub(in crate::link) fn leaves(
    store: &impl Marked,
    id: &str,
    body: &Value,
    made: impl FnOnce() -> bool,
) -> Leaves {
    let said = body.as_object();
    match said.and_then(|said| asked_of(|name| said.get(name))) {
        None => Leaves::Goes,
        Some(Bears::TypedLine) if made() => Leaves::Goes,
        Some(Bears::TypedLine) => match store.marked_leaves(id) {
            Some(true) => Leaves::Goes,
            Some(false) => Leaves::Kept,
            None => Leaves::Unjudged,
        },
        Some(_) => Leaves::Stays,
    }
}

impl<S: Store> End<S> {
    /// Whether this end's machine is one made to work, by its
    /// node's own test: it declares itself a worker and the record
    /// its quests are kept by names the machine that made it. Not
    /// so while it has yet to say what it is, or where the record
    /// can't be read.
    pub(in crate::link) fn made_to_work(&self) -> bool {
        matches!(self.homed.here, Here::Worker)
            && (self.exchange.as_ref())
                .is_some_and(|exchange| matches!(exchange.places().maker(), Ok(Some(_))))
    }

    /// What this end does with the line `id`, which says `body`
    /// ([`leaves`]).
    pub(in crate::link) fn line_leaves(&self, id: &str, body: &Value) -> Leaves {
        leaves(&self.store, id, body, || self.made_to_work())
    }
}

/// What an end apart from its node has said into its own store of
/// its node's marks, as the node's watch of its `leaves` said them.
#[derive(Debug, Default)]
pub(in crate::link) struct Mirror {
    /// Whether each message may leave, as last said into the store.
    said: HashMap<String, bool>,
    /// Whether the log was told that the node keeps no such watch.
    refused: bool,
}

impl Mirror {
    /// The watch asked of the node under `id`.
    pub(in crate::link) fn ask(id: u64) -> Value {
        json!({"id": id, "ask": "watch", "kind": KIND})
    }

    /// Takes in one answer of the watch and says into `store` what
    /// moved: the records whole, which take the place of all said
    /// before, or those changed and the keys gone, each marked in
    /// the order the node listed it, so what this end's store lets
    /// go first at its bound is what the node's does. A node that
    /// refuses the watch is one from before the kind: the end holds
    /// no mark under it, which the log is told once.
    pub(in crate::link) fn take(&mut self, line: &Value, store: &impl Marked) {
        if line.get("error").is_some() {
            if !std::mem::replace(&mut self.refused, true) {
                said!(
                    "mycelium: this machine's node keeps no watch of what its judge lets \
                     leave, as one from before that kind keeps none, so this link, which runs \
                     apart from it, sends no line that waits on that judge until a later \
                     node stands; said once"
                );
            }
            return;
        }
        let listed = |field: &str| line.get(field).and_then(Value::as_array);
        let id = |key: &Value| {
            Some(
                key.as_str()?
                    .strip_prefix(KIND)?
                    .strip_prefix(':')?
                    .to_owned(),
            )
        };
        let whole = listed("records");
        let mut now = if whole.is_some() {
            HashMap::new()
        } else {
            self.said.clone()
        };
        let mut order = Vec::new();
        for record in whole.into_iter().chain(listed("changed")).flatten() {
            let message = record.get("key").and_then(id);
            let leaves = record.get("leaves").and_then(Value::as_bool);
            if let (Some(message), Some(leaves)) = (message, leaves) {
                now.insert(message.clone(), leaves);
                order.push(message);
            }
        }
        for message in listed("gone").into_iter().flatten().filter_map(id) {
            now.remove(&message);
        }
        for message in self.said.keys().filter(|said| !now.contains_key(*said)) {
            store.forget_leaves(message);
        }
        for message in &order {
            let leaves = now.get(message);
            if let Some(leaves) = leaves.filter(|leaves| self.said.get(message) != Some(*leaves)) {
                store.mark_leaves(message, *leaves);
            }
        }
        self.said = now;
    }

    /// Lets go of every mark this end said into `store`, as a watch
    /// ends: none outlives the node that judged.
    pub(in crate::link) fn forget(&mut self, store: &impl Marked) {
        for (message, _) in self.said.drain() {
            store.forget_leaves(&message);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::store::memory::Memory;

    // What an end is told to do with a line is read from the line
    // and its mark alone: one that bears nothing, or was heard over
    // a link, goes whatever is marked, since the machine it was
    // said on judged it; one of a word unknown stays whatever is
    // marked; and the one word known goes by its mark, staying
    // unsent while it has none.
    #[test]
    fn a_line_goes_by_what_it_bears_where_it_was_heard_and_its_mark() {
        let store = Memory::default();
        let line = |bears: Value, heard: Option<&str>| {
            let mut body = json!({"id": "m", "to": ["@WREN09"], "text": "a line"});
            if !bears.is_null() {
                body["bears"] = bears;
            }
            if let Some(key) = heard {
                body[key] = json!("gull");
            }
            body
        };
        let typed = || json!("typed-line");
        let read = |body: &Value| leaves(&store, "m", body, || false);
        let made = |body: &Value| leaves(&store, "m", body, || true);
        assert_eq!(made(&line(typed(), None)), Leaves::Goes, "made to work");
        assert_eq!(made(&line(json!(7), None)), Leaves::Stays, "made to work");
        assert_eq!(read(&line(Value::Null, None)), Leaves::Goes);
        assert_eq!(read(&line(typed(), None)), Leaves::Unjudged);
        for heard in ["worker", HEARD_FROM] {
            assert_eq!(read(&line(typed(), Some(heard))), Leaves::Goes, "{heard}");
            assert_eq!(read(&line(json!(7), Some(heard))), Leaves::Goes, "{heard}");
        }
        store.mark_leaves("m", false);
        assert_eq!(read(&line(typed(), None)), Leaves::Kept);
        assert_eq!(read(&line(Value::Null, None)), Leaves::Goes);
        store.mark_leaves("m", true);
        assert_eq!(read(&line(typed(), None)), Leaves::Goes);
        assert_eq!(read(&line(json!("voice-note"), None)), Leaves::Stays);
        assert_eq!(read(&line(json!(7), None)), Leaves::Stays);
    }

    // An end's store lets go its oldest mark at its bound, as its
    // node's does, so the end marks in the order its node listed:
    // in any other it could let go one its node still holds.
    #[test]
    fn an_end_keeps_its_nodes_answers_in_the_order_its_node_listed_them() {
        let store = Memory::default();
        let ids: Vec<String> = (0..64).rev().map(|n| format!("m{n:02}")).collect();
        let record = |id: &String| json!({"key": format!("leaves:{id}"), "leaves": true});
        let records: Vec<Value> = ids.iter().map(record).collect();
        Mirror::default().take(&json!({"id": 2, "records": records}), &store);
        let kept: Vec<String> = (store.marked().into_iter()).map(|(id, ..)| id).collect();
        assert_eq!(kept, ids, "the oldest first, as the node listed them");
    }
}
