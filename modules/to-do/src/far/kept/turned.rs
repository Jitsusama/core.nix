//! That a to-do's session turned his done back (acts/turned.rs), kept
//! beside the to-do so its row still says so once the daemon has
//! started again.

use serde_json::{Value, json};

use super::{Book, PLAIN_MOST, SAID_MOST};
use crate::acts::{Turned, sayer};

impl Book {
    /// Keeps `marks`, each to-do that stands turned back, beside the
    /// to-do it is of: the one under its key that its session said. One
    /// kept before that stands so no more is kept no longer.
    pub fn turned(&mut self, marks: &[Turned]) {
        let mut moved = false;
        for (key, kept) in &mut self.kept {
            let of = sayer(&kept.item).of;
            let its = |mark: &&Turned| &mark.key == key && mark.of == of;
            let mark = marks.iter().find(its).cloned();
            moved |= mark != kept.turned;
            kept.turned = mark;
        }
        if moved {
            self.write();
        }
    }

    /// Each mark kept beside a to-do, to stand again as the daemon
    /// starts.
    pub fn marks(&self) -> Vec<Turned> {
        let marks = self.kept.values().filter_map(|kept| kept.turned.clone());
        marks.collect()
    }
}

/// `mark` as the book's file keeps it beside its to-do.
pub(super) fn written(mark: &Turned) -> Value {
    json!({"of": mark.of, "raised": mark.raised, "asked": mark.asked, "at": mark.at,
        "last": mark.last, "why": mark.why, "times": mark.times})
}

/// The mark the book kept beside the to-do `item` under `key`: none
/// where it isn't one, where it names another sayer than the item's
/// own, or where what it holds is longer than any the daemon writes.
pub(super) fn read(mark: &Value, key: &str, item: &Value) -> Option<Turned> {
    let word = |name: &str| mark.get(name).and_then(Value::as_str);
    let (of, raised, why) = (word("of")?, word("raised")?, word("why")?);
    let asked = mark.get("asked")?;
    let long = raised.len() > PLAIN_MOST || why.len() > SAID_MOST;
    if of != sayer(item).of || long || asked.to_string().len() > SAID_MOST {
        return None;
    }
    let count = |name: &str| mark.get(name).and_then(Value::as_u64);
    Some(Turned {
        key: key.to_owned(),
        of: of.to_owned(),
        raised: raised.to_owned(),
        asked: asked.clone(),
        at: count("at")?,
        last: count("last")?,
        why: why.to_owned(),
        times: u32::try_from(count("times")?).ok()?,
    })
}
