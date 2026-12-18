//! What the node's judge of what leaves a machine answered for a
//! message, so a link sends one that waits on that answer only once
//! it is given.
//!
//! A message that bears a word the judge is asked of
//! ([`crate::mesh::bears`]) is written by its session's own harness
//! into the mesh's folder, where a link's end reads it before its
//! node can have judged it. So an end sends such a message only
//! once the node has marked it here as one that may leave, and
//! holds one marked to stay, or not marked at all, on this machine.
//! A mark is the node's alone to make: it is kept in memory, as
//! which far ends have a message is ([`super::far`]), shared by
//! every copy of its store and written to no file, so no session
//! that may write in the mesh's folder can lay one. A node that
//! stops keeps none, and judges again, as it starts, each message
//! it reads that bears the word.
//!
//! An end of a link another machine dialled runs in a process of
//! its own, whose store holds none of its node's marks. It keeps
//! here what its node says of each over the node's socket, and
//! lets each go that the node says no more ([`Marked::forget_leaves`]).
//!
//! No more than [`MOST`] are kept: past that the oldest goes, and
//! reads as one never judged, which a link holds here. That is
//! said in the log the first time one goes.
//!
//! Beside the judge's answers, and kept the same way, are the
//! messages whose sender this node proved ([`FROM_PROVED`]): those
//! it marked itself as a socket's send was asked, and those a link
//! of its own took so marked. A machine whose sessions write the
//! mesh's folder themselves hands the key on only for these, so a
//! key a session wrote into a file goes no further than that folder.
//! Each is kept by the id its file is read by, never the id a file
//! says, with a digest of the words it was proved in, so a file
//! written again in other words says the key for nothing. The
//! newest [`MOST`] are kept, and one let go, as each is where a
//! node stops, is handed on as a line nobody proved.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// The kind a node holds its answers as in the daemon interface, a
/// record a message, for an end apart from it to keep them by.
pub const KIND: &str = "leaves";

/// The most messages whose answer is kept at once. A person's
/// typed lines are a few tens a day, so this is months of them,
/// and each is an id and a flag: a node's records of them, which
/// every end apart from it reads whole once, stay small.
pub const MOST: usize = 4_096;

/// The key a node writes into a message as it is sent, `true` and
/// nothing else, where it proved the asking process to be the
/// session `from` names: at its own socket as it proves the asker
/// of an act, and at a worker socket by the connection that holds
/// the session's presence or the hold the kernel puts the asker
/// in. A message without it says nothing of who asked: a node from
/// before the key leaves it out, and so does a send no session was
/// proved to ask, which goes all the same.
pub const FROM_PROVED: &str = "from_proved";

/// The judge's answers, shared by every copy of its store.
#[derive(Debug, Clone, Default)]
pub struct Marks(Arc<Mutex<Kept>>);

#[derive(Debug, Default)]
struct Kept {
    /// Whether each message may leave this machine, and when that
    /// was last answered, in milliseconds since the epoch.
    by_id: HashMap<String, (bool, i64)>,
    /// The messages marked, the oldest first.
    order: VecDeque<String>,
    /// Whether the log was told that the oldest are let go.
    full_said: bool,
    /// The messages whose sender this node proved, or took as
    /// proved over a link of its own, the oldest first.
    proved: VecDeque<String>,
    /// The words each of those was proved in ([`words`]), so
    /// whether one is kept is answered in one look.
    proved_in: HashMap<String, Words>,
}

/// A digest of the words a message was proved in.
type Words = [u8; 32];

/// The words of `body` its sender was proved to have asked for:
/// its id, who says it, to whom, what, and what it answers and
/// means by it. What a machine on its way writes beside those, as
/// where a line was heard, is none of them.
fn words(body: &Value) -> Words {
    let said = ["id", "from", "to", "text", "re", "intent"].map(|key| body.get(key));
    Sha256::digest(json!(said).to_string()).into()
}

impl Marks {
    /// Keeps whether the message `id` `leaves` this machine, and
    /// says whether that is news: it was not marked, or was marked
    /// otherwise.
    pub fn keep(&self, id: &str, leaves: bool) -> bool {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let now = jiff::Timestamp::now().as_millisecond();
        if let Some(marked) = kept.by_id.get_mut(id) {
            let news = marked.0 != leaves;
            if news {
                *marked = (leaves, now);
            }
            return news;
        }
        kept.by_id.insert(id.to_owned(), (leaves, now));
        if kept.order.len() >= MOST
            && let Some(oldest) = kept.order.pop_front()
        {
            kept.by_id.remove(&oldest);
            if !std::mem::replace(&mut kept.full_said, true) {
                said!(
                    "leaves: this machine keeps what its judge answered of {MOST} messages at \
                     most, so the oldest is let go from here on: a line let go stays on this \
                     machine until it is judged again; said once"
                );
            }
        }
        kept.order.push_back(id.to_owned());
        true
    }

    /// Whether the message `id` may leave this machine, where it
    /// was marked.
    #[must_use]
    pub fn of(&self, id: &str) -> Option<bool> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.by_id.get(id).map(|(leaves, _)| *leaves)
    }

    /// Keeps that this node proved the sender of the message `id`
    /// in the words `body` says ([`words`]), or took it as proved
    /// in them over a link of its own: the newest [`MOST`] are
    /// kept, and nothing but this adds one.
    pub fn prove(&self, id: &str, body: &Value) {
        let said = words(body);
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.proved_in.insert(id.to_owned(), said).is_some() {
            return;
        }
        if kept.proved.len() >= MOST
            && let Some(oldest) = kept.proved.pop_front()
        {
            kept.proved_in.remove(&oldest);
        }
        kept.proved.push_back(id.to_owned());
    }

    /// `body`, the message read by the id `id`, as this node hands
    /// it on, over a link or in an answer of its own: saying its
    /// sender was proved ([`FROM_PROVED`]) only where this node
    /// keeps that it was, under that id and in those words, since
    /// a file in the mesh's folder may say what a session wrote
    /// there. The id is the one the file was read by: the id a
    /// body says is its writer's word.
    #[must_use]
    pub fn as_proved(&self, id: &str, mut body: Value) -> Value {
        if body.get(FROM_PROVED).is_none() {
            return body;
        }
        let said = words(&body);
        let kept = {
            let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            kept.proved_in.get(id) == Some(&said)
        };
        if !kept && let Some(said) = body.as_object_mut() {
            said.remove(FROM_PROVED);
        }
        body
    }

    /// `body`, the message `id`, as a link of this node's takes it
    /// from another machine's, whose end `proves` its word of who
    /// sent a line: it says as the link opens that its node strikes
    /// a key it never wrote. Where it does and the line says its
    /// sender was proved ([`FROM_PROVED`]) this node keeps that, as
    /// that machine's node handed it on; from any other end, and
    /// whatever else a line says under the key, the key is struck.
    #[must_use]
    pub fn taken(&self, id: &str, mut body: Value, proves: bool) -> Value {
        if proves && body.get(FROM_PROVED) == Some(&Value::Bool(true)) {
            self.prove(id, &body);
        } else if let Some(said) = body.as_object_mut() {
            said.remove(FROM_PROVED);
        }
        body
    }

    /// Lets go what was kept of the message `id`, which reads as
    /// one never judged from then.
    pub fn forget(&self, id: &str) {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.by_id.remove(id).is_some() {
            kept.order.retain(|marked| marked != id);
        }
    }

    /// Each message marked, the oldest first, with whether it may
    /// leave and when that was last answered.
    #[must_use]
    pub fn all(&self) -> Vec<(String, bool, i64)> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let marked = |id: &String| {
            kept.by_id
                .get(id)
                .map(|(leaves, at)| (id.clone(), *leaves, *at))
        };
        kept.order.iter().filter_map(marked).collect()
    }
}

/// A store that keeps the judge's answer for a message
/// ([`Marks`]), as every store does.
pub trait Marked {
    /// The answers this store keeps, shared by each copy of it.
    fn marks(&self) -> &Marks;

    /// Keeps whether the message `id` `leaves` this machine, as its
    /// node's judge answered, and where that is news tells every
    /// reader of the store's changes of the message, as its own
    /// file changing is told: a link's end reads a message again
    /// only when told of it, so one it held here for want of this
    /// mark goes on then.
    fn mark_leaves(&self, id: &str, leaves: bool);

    /// Whether the message `id` may leave this machine, as its
    /// node's judge answered ([`Self::mark_leaves`]); nothing where
    /// it has not, or the answer is kept no more.
    fn marked_leaves(&self, id: &str) -> Option<bool> {
        self.marks().of(id)
    }

    /// Lets go the answer kept for the message `id`, as the end of
    /// a link does of one its node says no more. Nobody is told: a
    /// line so let go only waits.
    fn forget_leaves(&self, id: &str) {
        self.marks().forget(id);
    }

    /// Each answer kept, the oldest first: the message, whether it
    /// may leave, and when that was answered, in milliseconds since
    /// the epoch.
    fn marked(&self) -> Vec<(String, bool, i64)> {
        self.marks().all()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::folders::Folders;
    use crate::store::memory::Memory;
    use crate::store::{Change, Store};

    /// What `store` tells a reader of its changes as the message
    /// `m` is marked to stay, the same again, and then to leave,
    /// by a copy of it; and what the store itself then reads.
    fn told_of_marks<S: Store>(store: &S) -> (Vec<Change>, Option<bool>) {
        let mut changes = store.changes().expect("its changes are read");
        let copy = store.clone();
        copy.mark_leaves("m", false);
        copy.mark_leaves("m", false);
        copy.mark_leaves("m", true);
        let told = std::iter::from_fn(|| changes.changes.try_recv().ok());
        (told.collect(), store.marked_leaves("m"))
    }

    // A link's end reads a message again only when told of it, so
    // a mark is told as the message's own change is, once for each
    // time it is news, to every reader of the store it was opened
    // as; and the store reads what any copy of it marked. Both
    // stores keep it so, the folders' in no file. Run in a runtime,
    // which the folders' store alone asks for: a Mac, where no
    // process can be watched, judges the sessions from a task as
    // that store's changes are read, and refuses the read where no
    // runtime stands. The task's first tick would tell a change of
    // its own; none is told here, since this runtime has the one
    // thread and the case never awaits, so the task is never run.
    #[tokio::test]
    async fn each_store_tells_a_mark_as_its_messages_change_and_shares_it_with_its_copies() {
        let message = || Change::Message("m".to_owned());
        let wanted = (vec![message(), message()], Some(true));
        assert_eq!(told_of_marks(&Memory::default()), wanted, "in memory");
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let folders = Folders::open(&mesh, &claims).expect("the folders open");
        let before = walked(dir.path());
        assert_eq!(told_of_marks(&folders), wanted, "the folders");
        assert_eq!(walked(dir.path()), before, "a mark is kept in no file");
    }

    /// Every path under `folder`, in order.
    fn walked(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut found = Vec::new();
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            found.extend(walked(&entry.path()));
            found.push(entry.path());
        }
        found.sort();
        found
    }

    #[test]
    fn a_mark_is_news_once_and_again_only_as_it_turns() {
        let marks = Marks::default();
        assert_eq!(marks.of("a"), None, "one never marked says nothing");
        assert!(marks.keep("a", false), "its first mark is news");
        assert!(!marks.keep("a", false), "the same mark again is none");
        assert_eq!(marks.of("a"), Some(false));
        assert!(marks.keep("a", true), "and one that turns it is");
        assert_eq!(marks.of("a"), Some(true));
        assert_eq!(
            marks.clone().of("a"),
            Some(true),
            "every copy reads the one answer"
        );
    }

    #[test]
    fn past_the_most_kept_the_oldest_reads_as_never_judged() {
        let marks = Marks::default();
        for nth in 0..=MOST {
            assert!(marks.keep(&format!("m{nth}"), true), "m{nth} is news");
        }
        assert_eq!(marks.of("m0"), None, "the oldest was let go");
        assert_eq!(marks.of("m1"), Some(true), "and the next still stands");
        assert_eq!(marks.of(&format!("m{MOST}")), Some(true));
        assert_eq!(marks.all().len(), MOST, "no more are kept than the most");
    }

    // An end apart from its node lets go what the node says no
    // more, and a mark let go is one fewer kept: the next past the
    // most takes none of the others with it.
    #[test]
    fn a_mark_let_go_reads_as_never_judged_and_is_listed_no_more() {
        let marks = Marks::default();
        marks.keep("a", true);
        marks.keep("b", false);
        marks.forget("a");
        marks.forget("never marked");
        assert_eq!(marks.of("a"), None, "the one let go");
        let listed: Vec<(String, bool)> = (marks.all().into_iter())
            .map(|(id, leaves, _)| (id, leaves))
            .collect();
        assert_eq!(listed, [("b".to_owned(), false)], "what is still kept");
        assert!(marks.keep("a", false), "marked again, it is news");
    }

    /// The `nth` line, saying its sender was proved.
    fn said_proved(nth: usize) -> (String, Value) {
        let id = format!("m{nth}");
        let mut said = json!({"id": id, "from": "TIDE01", "text": "a line"});
        said[FROM_PROVED] = json!(true);
        (id, said)
    }

    /// What `said`, read by the id `id`, says of its sender once
    /// `marks` handed it on.
    fn handed_on(marks: &Marks, id: &str, said: Value) -> Option<Value> {
        marks.as_proved(id, said).get(FROM_PROVED).cloned()
    }

    // The newest lines proved are kept so and no more: the one past
    // the most is handed on as a line nobody proved.
    #[test]
    fn past_the_most_kept_the_oldest_proved_is_handed_on_without_the_key() {
        let marks = Marks::default();
        for nth in 0..=MOST {
            let (id, said) = said_proved(nth);
            marks.prove(&id, &said);
        }
        let handed = |nth: usize| {
            let (id, said) = said_proved(nth);
            handed_on(&marks, &id, said)
        };
        assert_eq!(handed(0), None, "the oldest was let go");
        assert_eq!(handed(1), Some(json!(true)), "and the next stands");
        assert_eq!(handed(MOST), Some(json!(true)), "as the newest does");
    }

    // A line is proved under the id its file is read by and in the
    // words it was sent in: another file that says its id keeps no
    // key, nor does its own file once it says other words.
    #[test]
    fn a_line_is_proved_by_the_id_it_is_read_by_and_in_its_words_alone() {
        let marks = Marks::default();
        let (id, said) = said_proved(1);
        marks.prove(&id, &said);
        let mut heard = said.clone();
        heard["heard"] = json!("wren");
        assert_eq!(
            handed_on(&marks, &id, heard),
            Some(json!(true)),
            "what a machine on its way wrote beside its words moves nothing"
        );
        assert_eq!(
            handed_on(&marks, "m2", said.clone()),
            None,
            "another file that says its id"
        );
        let mut other = said;
        other["text"] = json!("other words");
        assert_eq!(
            handed_on(&marks, &id, other),
            None,
            "its own file in other words"
        );
    }

    // Only an end that says its node strikes a key it never wrote
    // is taken at its word, and only at the word `true`.
    #[test]
    fn a_key_is_taken_only_from_an_end_that_proves_its_word() {
        let marks = Marks::default();
        let (id, said) = said_proved(1);
        let unproved = marks.taken(&id, said.clone(), false);
        assert_eq!(unproved.get(FROM_PROVED), None, "struck as it is taken");
        assert_eq!(handed_on(&marks, &id, said.clone()), None, "and not kept");
        let proved = marks.taken(&id, said.clone(), true);
        assert_eq!(proved.get(FROM_PROVED), Some(&json!(true)));
        assert_eq!(handed_on(&marks, &id, said), Some(json!(true)));
    }
}
