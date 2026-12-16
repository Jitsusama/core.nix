//! The lines a node says of a record, kept as far as there is
//! room for them. A reader that knows the words that ask for less
//! says a few hundred lean lines of a record's newest, and one
//! from before them says its whole log, which has no end to how
//! long it may be: so the oldest lines are let go as newer ones
//! come, and the talk is then said to lack what went before those
//! kept, where it would else fill the machine's memory before it
//! said a word.
//!
//! The talk before a record's newest is the log from its first
//! entry, lean, in one ask (`before`). A reader answers an ask for
//! a log's end with two thousand entries at the most and is
//! started anew for each ask, about a second of a loaded machine's
//! time: an eleven-day session's talk before is eighteen such asks
//! in turn, and the whole log said once is three of them.

use std::collections::VecDeque;
use std::io;

use serde_json::Value;

use super::newest::Wants;
use super::wire::{Answer, Asked, Wire};

/// The most of what a node says of a record's newest that is
/// kept, in bytes: more than the one log of a long session of
/// his weighed so far, some ninety megabytes. The lines kept and
/// the entries made of them are held at once, so a read holds
/// nearer twice this and what the parse adds: room his machines
/// have, and more than a small worker machine may.
pub(super) const ROOM: usize = 128 << 20;

/// The lines a node said, the newest of them within the room.
pub(super) struct Whole {
    lines: VecDeque<String>,
    /// How many bytes the lines kept weigh, and the most they may.
    bytes: usize,
    room: usize,
    /// How many lines came, kept or not.
    pub(super) came: usize,
    /// Whether a line was let go, so the talk began before those
    /// kept.
    pub(super) short: bool,
}

impl Whole {
    /// No lines yet, to be kept within `room` bytes.
    pub(super) fn within(room: usize) -> Self {
        Self {
            lines: VecDeque::new(),
            bytes: 0,
            room,
            came: 0,
            short: false,
        }
    }

    /// Keeps `line`, the newest, and lets the oldest go for as
    /// long as there are more than the room holds: never the one
    /// that came last, so a line longer than the room is still
    /// the talk's newest.
    pub(super) fn takes(&mut self, line: String) {
        self.came += 1;
        self.bytes += line.len();
        self.lines.push_back(line);
        while self.bytes > self.room && self.lines.len() > 1 {
            let gone = self.lines.pop_front().map_or(0, |gone| gone.len());
            self.bytes -= gone;
            self.short = true;
        }
    }

    /// The lines kept, the oldest first.
    pub(super) fn kept(self) -> Vec<String> {
        self.lines.into()
    }

    /// Takes each entry `answer` tells, and gives how it ended.
    ///
    /// # Errors
    ///
    /// The node stopped answering, or said why its reader gave no
    /// more, in its words.
    pub(super) fn hears(&mut self, wire: &mut Wire, mut answer: Answer) -> io::Result<Asked> {
        while let Some(entry) = wire.hears(&mut answer)? {
            self.takes(entry);
        }
        match answer.asked.failed.take() {
            Some(failed) => Err(io::Error::other(failed)),
            None => Ok(answer.asked),
        }
    }

    /// The lines the log `wire` reads holds before its entry
    /// `first`, the last of them within `room` bytes, and whether
    /// any was let go: the log is asked for from its first entry,
    /// and on after each cut for as long as an answer brings any
    /// and ends on a later entry than it was asked on after.
    ///
    /// # Errors
    ///
    /// As an ask's, and where the node stopped before the log's
    /// end or said a log that doesn't hold `first`.
    pub(super) fn before(
        wire: &mut Wire,
        room: usize,
        first: &str,
    ) -> io::Result<(Vec<String>, bool)> {
        let mut lines = Self::within(room);
        let mut after: Option<String> = None;
        loop {
            let had = lines.came;
            let answer = wire.asks(Wants::Rest(after.clone()))?;
            let asked = lines.hears(wire, answer)?;
            if asked.whole {
                break;
            }
            // A node that says again the entry it was asked on
            // after would be asked for ever: the room bounds what
            // is kept, and nothing else the asks.
            if lines.came == had || asked.last == after {
                let cut = "the node stopped before the end of the talk before";
                return Err(io::Error::other(cut));
            }
            after = asked.last;
        }
        let short = lines.short;
        let mut lines = lines.kept();
        // An entry a log holds twice is read before its newer
        // holder, as a reader's own ask for a log's end reads it.
        let named = format!("\"id\":{}", Value::from(first));
        let is = |line: &String| {
            let entry = serde_json::from_str::<Value>(line);
            entry.is_ok_and(|entry| entry["id"] == first)
        };
        let at = lines
            .iter()
            .rposition(|line| line.contains(&named) && is(line));
        let Some(at) = at else {
            let none = "the node said none of the entries before those read";
            return Err(io::Error::other(none));
        };
        lines.truncate(at);
        Ok((lines, short))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::json;

    use super::*;
    use crate::record::far::Afar;
    use crate::record::far::newest::NEWEST;
    use crate::record::far::newest::tests::{answer, caught};
    use crate::record::far::tests::{ENDED, Node, WAITS, entering, entry, ids, out, read};
    use crate::record::talk::Before;
    use crate::wrote::typed;

    /// The entry of this number, typed, as a reader says it.
    fn line(id: usize) -> String {
        entry(&typed(&format!("e{id}"), "Typed"))
    }

    #[test]
    fn the_talk_before_is_asked_on_after_a_cut_and_no_more_once_an_answer_brings_none() {
        let cut = |after: &str| json!({"Cut": {"after": after, "why": "32 MiB an answer"}});
        let newest = answer(&[line(4), caught("e4", true)]);
        let answers = vec![
            newest.clone(),
            vec![
                entering(),
                out(&[line(0), line(1), line(2)].concat()),
                cut("e2").to_string(),
            ],
            answer(&[line(3), line(4)]),
            // A follow, which this node ends at once.
            vec![entering(), ENDED.to_owned()],
            newest,
            vec![entering(), out(&line(0)), cut("e0").to_string()],
            vec![entering(), cut("e0").to_string()],
        ];
        let node = Node::of("talk-afar-before-cut", answers);
        let (mut afar, _) = read(&node).expect("the node says the talk");
        let before = afar.earlier().expect("the talk before");
        assert_eq!(ids(&before.entries), "e0 e1 e2 e3", "through the cut");
        assert_eq!(before.before, Before::Nothing, "from the log's first");
        // What the record gains is asked for after its newest, as
        // it was before the talk before was cut and asked on.
        assert!(afar.gained().is_ok(), "a follow the node answers");
        let asked = [
            json!({"lean": true, "last": NEWEST}),
            json!({"lean": true}),
            json!({"lean": true, "after": "e2"}),
            json!({"lean": true, "after": "e4", "follow": true}),
        ];
        assert_eq!(node.asked(), asked, "asked on after the cut");
        let (mut afar, _) = read(&node).expect("the node says the talk");
        let stopped = afar.earlier().err().map(|why| why.to_string());
        let why = "the node stopped before the end of the talk before";
        assert_eq!(stopped.as_deref(), Some(why), "a cut that brings none");
        assert_eq!(node.asked().len(), 3, "asked on the once");
    }

    #[test]
    fn a_node_that_says_the_talk_before_again_where_asked_on_is_asked_no_further() {
        let cut = json!({"Cut": {"after": "e2", "why": "32 MiB an answer"}}).to_string();
        let again = vec![entering(), out(&[line(0), line(1), line(2)].concat()), cut];
        let answers = vec![
            answer(&[line(4), caught("e4", true)]),
            again.clone(),
            again,
            // What a third ask would be answered, were one made.
            answer(&[line(3), line(4)]),
        ];
        let node = Node::of("talk-afar-before-again", answers);
        let (mut afar, _) = read(&node).expect("the node says the talk");
        let stopped = afar.earlier().err().map(|why| why.to_string());
        let why = "the node stopped before the end of the talk before";
        assert_eq!(stopped.as_deref(), Some(why), "the same entries again");
        assert_eq!(node.asked().len(), 3, "asked on the once and no further");
    }

    #[test]
    fn the_talk_before_that_is_longer_than_the_room_is_its_last_that_fit_and_lacks_the_rest() {
        let whole: Vec<String> = (0..10).map(line).collect();
        let answers = vec![answer(&[line(9), caught("e9", true)]), answer(&whole)];
        let node = Node::of("talk-afar-before-room", answers);
        // Room for three of the lines, the newest read among them.
        let room = 3 * typed("e9", "Typed").to_string().len();
        let read = Afar::roomed(&node.socket(), "s1", WAITS, Duration::ZERO, room);
        let (mut afar, _) = read.expect("the node says the talk");
        let before = afar.earlier().expect("the talk before");
        assert_eq!(ids(&before.entries), "e7 e8", "the last that fit");
        assert_eq!(before.before, Before::Missing, "the rest was let go");
        let spent = afar.earlier().expect("nothing is asked for");
        assert!(
            spent.entries.is_empty(),
            "what was let go is asked for no more"
        );
        assert_eq!(node.asked().len(), 2, "the node is asked the once for it");
    }

    #[test]
    fn the_talk_before_an_entry_a_log_holds_twice_is_all_before_its_newer_holder() {
        let answers = vec![
            answer(&[line(3), caught("e3", true)]),
            answer(&[line(1), line(3), line(2), line(3)]),
        ];
        let node = Node::of("talk-afar-before-twice", answers);
        let (mut afar, _) = read(&node).expect("the node says the talk");
        let before = afar.earlier().expect("the talk before");
        assert_eq!(ids(&before.entries), "e1 e3 e2", "its older holder too");
    }

    #[test]
    fn the_newest_lines_are_kept_within_the_room_and_the_oldest_let_go() {
        let mut whole = Whole::within(10);
        for line in ["four", "five", "to"] {
            whole.takes(line.to_owned());
        }
        assert!(!whole.short, "ten bytes are within ten");
        whole.takes("seven".to_owned());
        assert_eq!(whole.came, 4, "every line that came is counted");
        assert!(whole.short, "the oldest went");
        assert_eq!(whole.kept(), ["to", "seven"], "the newest that fit");
        let mut whole = Whole::within(10);
        whole.takes("one".to_owned());
        whole.takes("a line longer than the room".to_owned());
        assert_eq!(
            whole.kept(),
            ["a line longer than the room"],
            "the last is kept"
        );
    }
}
