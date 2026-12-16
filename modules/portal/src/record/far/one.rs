//! One entry of a far talk, whole. A node says a far record lean:
//! none of what a tool printed where its call passed, and the
//! start of it where the call failed, since a log is nearly all
//! that and runs to tens of megabytes. A session's buffer shows
//! what a tool printed under its call, so the one entry is asked
//! for again, whole, as he opens it.
//!
//! The reader has no word for an entry by its id. It says the
//! entries written before one, as many as asked for: so an entry
//! is asked for as the one written before the next, which the
//! talk keeps of each it heard (`wire`). The record's newest has
//! none after it, and is asked for as the newest one. Where the
//! record gained an entry since, the node says that one, and is
//! asked once more for the one before it.
//!
//! A reader from before the words that ask for less says a whole
//! log to any ask, and said each entry whole to begin with: it is
//! asked for none again.

use std::io;

use super::newest::Wants;
use super::talk::Afar;
use crate::record::talk::Entry;

impl Afar {
    /// The entry `id` of the talk as its log holds it, with all
    /// a tool printed in it. What it follows is as its line says.
    ///
    /// # Errors
    ///
    /// As an ask's; no entry of that id was read of the talk; the
    /// node's reader says a whole log to any ask; or the node
    /// said another entry than the one asked for.
    pub fn whole(&mut self, id: &str) -> io::Result<Entry> {
        if !self.wire.lean {
            let whole = "the node says a session's whole log, and no one entry of it";
            return Err(io::Error::other(whole));
        }
        let next = self.wire.next.get(id).cloned();
        let newest = next.is_none();
        if newest && self.wire.last.as_deref() != Some(id) {
            let unread = format!("no entry {id} was read of the session");
            return Err(io::Error::other(unread));
        }
        let (mut said, mut line) = self.one(next)?;
        // The record gained an entry since its newest was read.
        if newest && said.as_deref().is_some_and(|said| said != id) {
            (said, line) = self.one(said)?;
        }
        let line = line.filter(|_| said.as_deref() == Some(id));
        let entry = line.and_then(|line| Entry::of(&line, None));
        let other = || format!("the node said no entry {id} where it was asked for it");
        entry.ok_or_else(|| io::Error::other(other()))
    }

    /// Asks the node for the entry written before `before`, or
    /// for the record's newest, and gives the last entry it said:
    /// its id, and its line.
    fn one(&mut self, before: Option<String>) -> io::Result<(Option<String>, Option<String>)> {
        let mut answer = self.wire.asks(Wants::One(before))?;
        let mut line = None;
        while let Some(said) = self.wire.hears(&mut answer)? {
            line = Some(said);
        }
        match answer.asked.failed.take() {
            Some(failed) => Err(io::Error::other(failed)),
            None => Ok((answer.asked.last.take(), line)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use serde_json::{Value, json};

    use crate::record::far::newest::NEWEST;
    use crate::record::far::newest::tests::{answer, caught};
    use crate::record::far::tests::{ENDED, Node, WAITS, entering, entry, out, read};
    use crate::record::talk::{Came, Gained, Part, Printed, Said, Talk, Why};
    use crate::wrote::{replied, typed};

    /// What a call that passed printed, as the entry `id` said
    /// after `follows`: as a log holds it, or lean, which says
    /// nothing of what it held.
    fn printed(id: &str, follows: Option<&str>, lean: bool) -> String {
        let mut said = json!({"role": "toolResult", "toolCallId": "c1", "toolName": "bash",
            "isError": false});
        if !lean {
            said["content"] = json!([{"type": "text", "text": format!("made {id}")}]);
        }
        entry(&json!({"type": "message", "id": id, "parentId": follows, "message": said}))
    }

    /// What the entry `id` holds, as `printed` makes it: all a
    /// tool printed, or what a lean entry says of it.
    fn result(id: &str, lean: bool) -> [Part; 1] {
        let (tool, call) = ("bash".to_owned(), "c1".to_owned());
        let printed = if lean {
            Printed::Whole(String::new())
        } else {
            Printed::Whole(format!("made {id}"))
        };
        let failed = false;
        [Part::Result {
            tool,
            call,
            failed,
            printed,
        }]
    }

    /// The line a reader says before the entries of an ask that
    /// names how many.
    fn page(before: Option<&str>) -> String {
        format!("{}\n", json!({"type": "page", "last": 1, "before": before}))
    }

    #[test]
    fn an_entry_a_node_said_lean_is_asked_for_whole_as_the_one_written_before_the_next() {
        let one = entry(&typed("e1", "One"));
        // An entry that holds nothing, which a page shows none of,
        // is written after the one asked for all the same.
        let kept = entry(&json!({"type": "custom", "id": "k1", "parentId": "e2"}));
        let mut three = replied("e3", "Three");
        three["parentId"] = json!("k1");
        let lean = printed("e2", Some("e1"), true);
        let newest = [one, lean, kept, entry(&three), caught("e1", false)];
        let whole = [
            page(Some("k1")),
            printed("e2", Some("e1"), false),
            caught("e2", true),
        ];
        let node = Node::of("talk-afar-one", vec![answer(&newest), answer(&whole)]);
        let (mut afar, newest) = read(&node).expect("a far talk");
        assert_eq!(newest.entries[1].parts, result("e2", true), "said lean");
        assert_eq!(newest.entries[1].came, Came::Lean, "and marked so");
        let entry = afar.whole("e2").expect("the one entry, whole");
        assert_eq!(entry.id, "e2", "the entry asked for");
        assert_eq!(entry.came, Came::Whole, "which came whole");
        assert_eq!(entry.follows.as_deref(), Some("e1"), "what it follows");
        assert_eq!(entry.parts, result("e2", false), "all the tool printed");
        let asked = [
            json!({"lean": true, "last": NEWEST}),
            json!({"last": 1, "before": "k1"}),
        ];
        assert_eq!(node.asked(), asked, "one entry, and not lean");
    }

    #[test]
    fn an_entry_is_found_by_the_next_written_in_what_a_talk_gained_and_in_the_talk_before() {
        let said = |id: usize| {
            let follows = (id > 1).then(|| format!("e{}", id - 1));
            move |lean| printed(&format!("e{id}"), follows.as_deref(), lean)
        };
        let lean = |ids: std::ops::RangeInclusive<usize>| -> Vec<String> {
            ids.map(|id| said(id)(true)).collect()
        };
        let cut = json!({"Cut": {"after": "e2", "why": "32 MiB an answer"}});
        let one = |id: usize, before: Option<usize>| {
            let before = before.map(|before| format!("e{before}"));
            answer(&[page(before.as_deref()), said(id)(false)])
        };
        let answers = vec![
            answer(&[lean(4..=5), vec![caught("e4", true)]].concat()),
            // A follow, which the node ends having said an entry.
            vec![entering(), out(&said(6)(true)), ENDED.to_owned()],
            // The log from its first, cut and asked on after.
            vec![entering(), out(&lean(1..=2).concat()), cut.to_string()],
            answer(&lean(3..=6)),
            one(5, Some(6)),
            one(2, Some(3)),
            one(3, Some(4)),
            // The record's newest read, which it has gained on
            // since: the node says its newest, and then the one
            // before that.
            one(7, None),
            one(6, Some(7)),
        ];
        let node = Node::of("talk-afar-one-found", answers);
        let (mut afar, _) = read(&node).expect("a far talk");
        let gained = loop {
            match afar.gained().expect("what the talk gains") {
                Some(Gained::Entries(entries)) if !entries.is_empty() => break entries,
                _ => {}
            }
        };
        assert_eq!(gained[0].parts, result("e6", true), "gained lean");
        afar.earlier().expect("the talk before");
        for id in ["e5", "e2", "e3", "e6"] {
            let entry = afar.whole(id).expect("the one entry, whole");
            assert_eq!(entry.parts, result(id, false), "all {id} printed");
        }
        let asks: Vec<Value> = node.asked().split_off(4);
        let asked = [
            json!({"last": 1, "before": "e6"}),
            json!({"last": 1, "before": "e3"}),
            json!({"last": 1, "before": "e4"}),
            json!({"last": 1}),
            json!({"last": 1, "before": "e7"}),
        ];
        assert_eq!(asks, asked, "each by the entry written after it");
    }

    #[test]
    fn a_far_entry_asked_for_whole_is_said_by_the_talk_s_read_or_why_it_is_not() {
        let refusal = "no session s1 is on kestrel";
        let answers = vec![
            answer(&[printed("e1", None, true), caught("e1", false)]),
            answer(&[page(None), printed("e1", None, false)]),
            vec![json!({ "Err": refusal }).to_string()],
        ];
        let node = Node::of("talk-afar-one-read", answers);
        // Asked twice as it starts, so each ask is met as its
        // newest is read or found unread, before the node is asked
        // what the talk gained.
        let read = |socket| {
            let (says, said) = mpsc::channel();
            let heard = move |said| says.send(said).expect("the case hears its talk");
            let talk = Talk::afar(socket, "s1".to_owned(), heard);
            talk.whole("e1");
            talk.whole("e1");
            let next = move || said.recv_timeout(WAITS.0).expect("the talk says a thing");
            (talk, next)
        };
        let (_talk, next) = read(node.socket());
        let newest = next();
        assert!(matches!(newest, Said::Newest(_)), "its newest: {newest:?}");
        let Said::Whole(entry) = next() else {
            panic!("an entry the node says is said whole");
        };
        assert_eq!(entry.parts, result("e1", false), "all the tool printed");
        let (id, why) = ("e1".to_owned(), Why::Unread(refusal.to_owned()));
        assert_eq!(next(), Said::Withheld { id, why }, "the node's refusal");
        // A talk that isn't read gives none, in its own why.
        let (_talk, next) = read(node.socket().with_file_name("no-node"));
        let Said::Stopped(why) = next() else {
            panic!("a node that isn't there stops the talk");
        };
        assert!(matches!(why, Why::Unread(_)), "said in words: {why:?}");
        let id = "e1".to_owned();
        assert_eq!(
            next(),
            Said::Withheld { id, why },
            "an entry of no talk read"
        );
    }

    #[test]
    fn an_entry_that_is_not_given_whole_says_why_and_a_reader_of_whole_logs_is_not_asked() {
        let lean = printed("e1", None, true);
        let refused = json!({"Err": "no session s1 is on kestrel"}).to_string();
        let failed = json!({"Failed": "the link dropped"}).to_string();
        let other = [page(None), printed("e0", None, false)];
        let answers = vec![
            answer(&[lean, caught("e1", false)]),
            vec![refused],
            vec![entering(), failed],
            answer(&other),
            answer(&other),
            answer(&[page(None)]),
        ];
        let node = Node::of("talk-afar-one-unread", answers);
        let (mut afar, _) = read(&node).expect("a far talk");
        let mut why = |id: &str| {
            let whole = afar.whole(id).map(|entry| entry.id);
            whole.expect_err("no entry is given").to_string()
        };
        let unread = "no entry e9 was read of the session";
        assert_eq!(why("e9"), unread, "an entry the talk never held");
        assert_eq!(node.asked().len(), 1, "and the node isn't asked for it");
        let refusal = "no session s1 is on kestrel";
        assert_eq!(why("e1"), refusal, "a node that refuses, in its words");
        assert_eq!(why("e1"), "the link dropped", "a reader that fails");
        let another = "the node said no entry e1 where it was asked for it";
        assert_eq!(why("e1"), another, "another entry, twice over");
        assert_eq!(why("e1"), another, "and no entry at all");
        // A reader from before the words says its whole log.
        let whole = printed("e1", None, false);
        let all = vec![vec![entering(), out(&whole), ENDED.to_owned()]];
        let node = Node::of("talk-afar-one-whole-log", all);
        let (mut afar, all) = read(&node).expect("a log said whole");
        assert_eq!(all.entries[0].parts, result("e1", false), "whole as read");
        let asked = afar.whole("e1").map(|entry| entry.id);
        let asked = asked.expect_err("no entry is asked for").to_string();
        let log = "the node says a session's whole log, and no one entry of it";
        assert_eq!(asked, log, "which says each entry whole already");
        assert_eq!(node.asked().len(), 1, "the node is asked the once");
    }
}
