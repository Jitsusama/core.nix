//! The day's talk by ten-minute spans, as the daemon interface answers
//! it when asked (`talked`): for each ten minutes of the last day in
//! which any pair of cells talked or a question stood waiting at its
//! end, the pairs that talked, how many messages each end sent the
//! other and how strong their tie stood at the span's end, and who
//! waited on whom then. Who, when and how many, never a word said, an
//! id, a group or an intent.
//!
//! It is made by hearing the messages held in the order they were sent
//! through the talk the ties are folded of ([`Talk`]) and the index
//! what waits is judged by ([`Unanswered`]), each read at every span's
//! end, and for the span still open at the ask. So the open span says
//! of a pair what its tie says now, and each span before it what was
//! said of the same messages by then: a strength counts the day before
//! the ask alone, so one early in that day is less than its tie stood
//! at by what was said before the day began. What waits is judged of
//! the two hours before each span's end, those before the day too.
//!
//! Nothing of it is kept. Each ask folds the day again, off the node's
//! lock and off its one async thread, and lets the fold go with its
//! answer, so a node started again answers the same of the same
//! messages and no watch is kept of it ([`unwatched`]).

use std::collections::{BTreeMap, HashMap};
use std::hash::BuildHasher;

use serde_json::{Value, json};

use super::{LIVES_FOR, Quick, Talk, faded, senders};
use crate::daemon;
use crate::node::waited::goes_by;
use crate::node::{Shared, millis_at};
use crate::record::{Intent, Message};
use crate::store::Store;
use crate::unanswered::{Unanswered, WITHIN_MS};

/// The kind the daemon interface answers these as.
pub const KIND: &str = "talked";

/// How long a span is, in milliseconds: ten minutes, each beginning
/// on one of UTC's.
const SPAN: i64 = 10 * 60 * 1000;

/// Why `machine`'s node keeps no watch of the day's talk.
pub fn unwatched(machine: &str) -> String {
    format!(
        "{machine}'s node folds the day's talk anew at each ask and holds none of it between, \
         so it keeps no watch of `{KIND}`: ask `list` with the kind `{KIND}`, or `get` with \
         its keys"
    )
}

impl<S: Store> Shared<S> {
    /// The day's talk by ten-minute spans as now stands ([`records`]),
    /// folded of every message the node holds, taken shared while it is
    /// locked and read once it is let go, each cell named as its ties
    /// name it and each peer going by the addresses what waits knows
    /// it by.
    pub(in crate::node) fn talked_records(&self) -> BTreeMap<String, daemon::Record> {
        let now = jiff::Timestamp::now().as_millisecond();
        let who = self.who();
        let (taken, known) = {
            let inner = self.lock();
            let known = goes_by(inner.state.each_session());
            (inner.state.shared_messages(), known)
        };
        let messages: Vec<&Message> = taken.iter().map(AsRef::as_ref).collect();
        let goes_by = |address: &str| known.of(address);
        records(&messages, &who, goes_by, now)
    }
}

/// A record for each ten minutes of the day before `now`, in
/// milliseconds since the epoch, in which `messages` say a pair talked
/// or a question waited at its end, keyed by the span's start,
/// `talked:<START>`, and heard at its end, or at `now` for the span
/// still open. It says `at`, that start; `pairs`, each
/// `[A, B, a, b, strength]`, the ends as their tie's key names them,
/// how many messages each sent the other in the span, counted as the
/// tie counts them, and the tie's strength as it stood when the record
/// was heard, of the day's messages until then; and `waits`, each
/// `[from, waiting_on, since]`, a peer a question waited on then, named
/// as the `unanswered` kind names them, oldest first.
///
/// `messages` come in the order they were sent, as the node holds
/// them; `aliases` names each cell as the ties do, and `goes_by` gives
/// every address the peer going by one goes by, as what waits asks it.
pub fn records<S: BuildHasher>(
    messages: &[&Message],
    aliases: &HashMap<String, String, S>,
    goes_by: impl Fn(&str) -> Vec<String>,
    now: i64,
) -> BTreeMap<String, daemon::Record> {
    let ago = |message: &&Message| now - millis_at(&message.at);
    let first = messages.partition_point(|message| ago(message) >= LIVES_FOR);
    let (before, mut today) = messages.split_at(first);
    let (senders, _) = senders(before, today);
    let answered = |re: &str| senders.get(re).copied();
    // A question asked within two hours before the day may wait in it.
    let early = before.partition_point(|message| ago(message) >= LIVES_FOR + WITHIN_MS);
    let mut waiting = Unanswered::default();
    for message in &before[early..] {
        hears(&mut waiting, message, now - LIVES_FOR);
    }
    let mut talk = Talk::default();
    let mut records = BTreeMap::new();
    let mut start = (now - LIVES_FOR).div_euclid(SPAN) * SPAN;
    while start <= now {
        let end = start + SPAN;
        let heard = end.min(now);
        // A message sent ahead of now is heard as sent now, as a tie
        // hears it, so the open span takes all that are left.
        let held = today.partition_point(|message| millis_at(&message.at).min(now) < end);
        let (span, later) = today.split_at(held);
        today = later;
        let mut said: HashMap<(u32, u32), [u32; 2], Quick> = HashMap::default();
        let counted = |from: u32, others: &[u32]| {
            for other in others {
                let pair = (from.min(*other), from.max(*other));
                said.entry(pair).or_default()[usize::from(from != pair.0)] += 1;
            }
        };
        talk.hear(span.iter().copied(), answered, (aliases, now), counted);
        for message in span {
            hears(&mut waiting, message, heard);
        }
        let pairs = pairs(&talk, said, heard);
        let waits = waits(&waiting, &goes_by, heard);
        if !pairs.is_empty() || !waits.is_empty() {
            records.extend([record(start, heard, &pairs, &waits)]);
        }
        start = end;
    }
    records
}

/// Has `waiting` hear `message` as `now` stands. A question or a hold
/// is kept there whole, so it is heard without its words, which no
/// span says and every reading of what waits would copy.
fn hears(waiting: &mut Unanswered, message: &Message, now: i64) {
    if matches!(message.intent, Some(Intent::Question | Intent::Hold)) {
        let wordless = Message {
            text: String::new(),
            ..message.clone()
        };
        waiting.add(&wordless, now);
    } else {
        waiting.add(message, now);
    }
}

/// Each pair of `said`, by its cells' numbers, the lower first, with
/// what each of those sent the other, as a span says it at `heard`:
/// by its ends' names, sorted.
fn pairs(talk: &Talk, said: HashMap<(u32, u32), [u32; 2], Quick>, heard: i64) -> Vec<Value> {
    let mut pairs: Vec<([&str; 2], [u32; 2], f64)> = said
        .into_iter()
        .filter_map(|(pair, [lower, higher])| {
            let tie = talk.ties.get(&pair)?;
            let ends = tie.ends.map(|end| talk.cells[end as usize].name.as_str());
            let sent = if tie.ends[0] == pair.0 {
                [lower, higher]
            } else {
                [higher, lower]
            };
            let strength = tie.strength * faded((heard - tie.at).max(0));
            Some((ends, sent, (strength * 1000.0).round() / 1000.0))
        })
        .collect();
    pairs.sort_unstable_by_key(|(ends, ..)| *ends);
    pairs
        .into_iter()
        .map(|([first, second], [a, b], strength)| json!([first, second, a, b, strength]))
        .collect()
}

/// Each peer a question of `waiting` waits on at `now`, with who asked
/// it and since when, the oldest question first; a hold waits on no
/// peer and is left out.
fn waits(waiting: &Unanswered, goes_by: &impl Fn(&str) -> Vec<String>, now: i64) -> Vec<Value> {
    waiting
        .open(goes_by, now)
        .iter()
        .filter(|open| open.message.intent == Some(Intent::Question))
        .flat_map(|open| {
            let asked = &open.message;
            let waits = open.waiting_on.iter();
            waits.map(move |peer| json!([asked.from, peer, asked.at]))
        })
        .collect()
}

/// The record of the span that starts at `start`, heard at `heard`.
fn record(start: i64, heard: i64, pairs: &[Value], waits: &[Value]) -> (String, daemon::Record) {
    let at = jiff::Timestamp::from_millisecond(start).map_or_else(
        |_| start.to_string(),
        |start| start.strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
    );
    let fields = json!({"at": at, "pairs": pairs, "waits": waits});
    let record = daemon::record(KIND, &at, heard, fields);
    (daemon::key(KIND, &at), daemon::Record::from(record))
}
