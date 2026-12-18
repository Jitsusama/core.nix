//! The fields of a stub that only a machine that is no worker is
//! told: its session's fence, what it asks of the person, the
//! looks it laid for them and the hold that joins it.
//!
//! A stub is told whole to an end that is no worker and reads all
//! ([`super::There::bare`]): a machine of the person's own, where
//! they read what their sessions ask. A session a worker runs asks
//! them by the `wants` of its presence and lays looks on their
//! list by its `looks`. The machine that made the worker reads
//! both of the presence itself, and a machine linked beyond that
//! one hears of the session by its stub alone, so an ask laid on a
//! worker rose at one of the person's machines and at no other.
//!
//! So a stub says both, each as the presence says it, and whole or
//! not at all ([`lay`]): no reader is offered part of what a
//! session asked, or shown some of its looks as all of them. What
//! a stub says of a want is dated by the want's own `since`, so
//! the machine told dates it as the session's own machine does.
//! Each is held to a bound, as all a stub says is: a want rides
//! every telling of its stub to such a machine for as long as it
//! stands.
//!
//! Where the person reads what a session asks they open its
//! window, and a node gives the words that do so only for a
//! session whose hold it knows. So a stub says the id the
//! session's holder keeps it by ([`joined_by`]), under a word of
//! its own: said as a presence carried here says a hold, it would
//! be taken off by the end that hears it, and read where it
//! landed as a hold of the machine that told the stub.
//!
//! A want a rehearsal laid is said with its mark, and beside the
//! hold that joins its session the stub says that session's node
//! keeps it as a rehearsal, where the presence it is cut from
//! bears that word as a link laid it ([`joined_by`]). A machine
//! hides a want only where the mark and the node's word both say
//! so, so the machine told judges as this one does and counts
//! what it hides, and a mark with no word behind it shows there.
//! The word goes under the stub's own name for the reason the
//! hold does, and the end that hears it keeps it as the row's
//! ([`a_rehearsal`]).
//!
//! A worker is told none of the four, nor is an end not known to
//! read all, nor the machine that made a worker of a session on a
//! worker beside it ([`shed`]): a worker is lent, a fence told to
//! one said only which lanes of other machines run unfenced, and
//! what a session asks of the person is theirs to read and no
//! worker's, as the opening of its window is theirs to do.

use serde_json::{Map, Value};

use crate::{hold, mesh};

/// The fences a stub carries, as the harness writes them, so a
/// machine that is no worker can read what ground a worker's lane
/// runs on; any other word is dropped, since none carries text a
/// session chose.
const FENCES: [&str; 3] = ["none", "fence", "strict"];

/// The field a stub says its session's fence in.
const FENCE: &str = "fence";

/// The field a stub says what its session asks of the person in,
/// as its presence does.
const WANTS: &str = "wants";

/// The field a stub says the looks its session laid in, as its
/// presence does.
const LOOKS: &str = "looks";

/// The mark of a want that is an answer to a line of the person's
/// no window showed them, which asks only to be read. A stub says
/// no such want, and so no mark of one.
const ANSWER: &str = "answer";

/// The mark of a want a rehearsal laid
/// ([`crate::record::REHEARSAL`]), which a stub says only as true,
/// and the word of what joins a session that says its node keeps
/// it as a rehearsal, said only as true too.
const REHEARSAL: &str = crate::record::REHEARSAL;

/// The field a stub says what joins its session in.
const JOINS: &str = "joins";

/// The word of what joins a session that says the id its holder
/// keeps it by.
const HELD: &str = "held";

/// The most bytes what a session asks may be, as JSON, for a stub
/// to say it: past what the longest panel a record keeps of a
/// want, 32,000 characters, comes to with each written as six
/// bytes, as JSON writes a control.
const WANTS_MOST: usize = 256 * 1024;

/// The most looks a stub says: a session that says more is told
/// with none.
const LOOKS_MOST: usize = 16;

/// The most bytes one look may be, as JSON, for a stub to say its
/// session's looks.
const LOOK_MOST: usize = 8 * 1024;

/// Lays on `stub` what `body`, its session's presence, says that
/// only a machine that is no worker is told: its fence where it is
/// one of [`FENCES`]; what it asks of the person ([`asked`]); the
/// looks it laid, as said, where they are a stub's to say
/// ([`laid`]); and what joins it ([`joined_by`]).
pub(super) fn lay(body: &Value, stub: &mut Map<String, Value>) {
    let fence = body.get(FENCE).and_then(Value::as_str);
    if let Some(fence) = fence.filter(|fence| FENCES.contains(fence)) {
        stub.insert(FENCE.to_owned(), Value::String(fence.to_owned()));
    }
    if let Some(wants) = body.get(WANTS).and_then(asked) {
        stub.insert(WANTS.to_owned(), wants);
    }
    if let Some(looks) = body.get(LOOKS).filter(|looks| laid(looks)) {
        stub.insert(LOOKS.to_owned(), looks.clone());
    }
    if let Some(joins) = joined_by(body) {
        stub.insert(JOINS.to_owned(), joins);
    }
}

/// Takes off `stub` what only a machine that is no worker is told,
/// and answers whether it said any of it.
pub(super) fn shed(stub: &mut Map<String, Value>) -> bool {
    let mut less = false;
    for field in [FENCE, WANTS, LOOKS, JOINS] {
        less |= stub.remove(field).is_some();
    }
    less
}

/// What a stub says of `wants`, what a presence says its session
/// asks of the person: all of it but [`ANSWER`], and but
/// [`REHEARSAL`] where that is not true itself, or nothing where it
/// is no want at all, is an answer to a line of the person's, or
/// is past [`WANTS_MOST`] as the presence says it.
fn asked(wants: &Value) -> Option<Value> {
    let said = wants.as_object()?;
    let marked = |mark| said.get(mark) == Some(&Value::Bool(true));
    if marked(ANSWER) || !within(wants, WANTS_MOST) {
        return None;
    }
    let rehearsed = marked(REHEARSAL);
    let mut said = said.clone();
    said.remove(ANSWER);
    if !rehearsed {
        said.remove(REHEARSAL);
    }
    Some(Value::Object(said))
}

/// What a stub says joins the session of `body`, its presence as
/// this machine keeps it: the id its holder keeps it by, as the
/// link that carried the presence here wrote it
/// ([`mesh::HELD_AS`]), said under [`HELD`], and beside it, under
/// [`REHEARSAL`], that the session's node keeps it as a rehearsal,
/// only where the link wrote that as true
/// ([`mesh::REHEARSAL_AS`]): each is a node's word as a link kept
/// it and never the session's.
/// It says nothing where no link wrote a hold, as of a session no
/// holder keeps, or where what was written is no id a holder
/// could have ([`hold::is_an_id`]), 1 to 64 letters and digits: a
/// word the machine told runs to join the session is never one
/// that reads there as anything else.
fn joined_by(body: &Value) -> Option<Value> {
    let held = body.get(mesh::HELD_AS)?.as_str()?;
    hold::is_an_id(held).then(|| {
        let mut joins = Map::new();
        joins.insert(HELD.to_owned(), Value::String(held.to_owned()));
        if body.get(mesh::REHEARSAL_AS) == Some(&Value::Bool(true)) {
            joins.insert(REHEARSAL.to_owned(), Value::Bool(true));
        }
        Value::Object(joins)
    })
}

/// Whether `stub`, one another end told, says its session's node
/// keeps it as a rehearsal ([`joined_by`]): only as true, and only
/// beside a hold that joins the session by an id a holder could
/// have. Any other shape is none said, so the wants it says show.
pub(in crate::link) fn a_rehearsal(stub: &Map<String, Value>) -> bool {
    let joins = stub.get(JOINS).and_then(Value::as_object);
    joins.is_some_and(|joins| {
        let held = joins.get(HELD).and_then(Value::as_str);
        held.is_some_and(hold::is_an_id) && joins.get(REHEARSAL) == Some(&Value::Bool(true))
    })
}

/// Whether `looks`, what a presence says its session laid, is a
/// stub's to say: a list of one look to [`LOOKS_MOST`], none of
/// them past [`LOOK_MOST`].
fn laid(looks: &Value) -> bool {
    let Some(looks) = looks.as_array() else {
        return false;
    };
    (1..=LOOKS_MOST).contains(&looks.len()) && looks.iter().all(|look| within(look, LOOK_MOST))
}

/// Whether `value` is no more than `most` bytes as JSON, written
/// nowhere and counted no further than the bound.
fn within(value: &Value, most: usize) -> bool {
    serde_json::to_writer(Left(most), value).is_ok()
}

/// How many bytes may still be written: a writer that keeps none
/// and fails at the first past them.
struct Left(usize);

impl std::io::Write for Left {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let left = self.0.checked_sub(bytes.len());
        self.0 = left.ok_or(std::io::ErrorKind::WriteZero)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
