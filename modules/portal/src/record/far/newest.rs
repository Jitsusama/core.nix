//! A far record read from its newest. A log runs to tens of
//! megabytes, nearly all of it what a tool printed and the model
//! thought, which a page never shows, and it was said from its
//! first entry: he waited on all of that before he read where the
//! session is (Joel, 2026-12-11: "more recent first is what I would
//! want, and I would want to be able to engage with it right away").
//!
//! So the record is asked for lean, each entry without what a page
//! doesn't show, and from its end: the last few hundred entries
//! first, which are the page as they come, then the entries before
//! them a block at a time behind it. The page stands as it is while
//! those come, under a first line that says they are still read,
//! and is made again from every entry in the order written once
//! the record's first is read: so what he reads moves under him
//! the once, and not at each block. What the record gains is asked
//! for beside each block, whether or not the block came, and a node
//! that gives none of a block a few times running has the page say
//! that the talk before couldn't be read, until one comes.
//!
//! The reader's answer says where what it said begins (`first`)
//! and whether the log holds any entry before that (`earlier`). A
//! node from before those words drops them from the ask and says
//! the whole log, which is told by an answer that names no `first`
//! and is read as it always was. A reader from before them ends on
//! them having said nothing, and is asked once more without. Either
//! way he waits on the whole log for where the session is, so once
//! more entries have come than the newest asked for, the page says
//! under its last line that it is read oldest first and why, until
//! it is read: there, since that is where he reads as it comes.

use std::io;

use serde_json::{Value, json};

use super::wire::Wire;
use super::{Far, Page};

/// How many of a record's newest entries are asked for first: a few
/// screens of the talk's end, which a node says in one piece.
pub(super) const NEWEST: usize = 300;

/// How many of the entries before those read are asked for at a
/// time, which is the most a reader answers.
pub(super) const BLOCK: usize = 2000;

/// How many times running the node may give no block of the talk
/// before, ahead of the page saying that it couldn't be read: a
/// link that drops is up again within a try or two.
const STALLED: usize = 3;

/// What an ask is for.
pub(super) enum Wants {
    /// The record's newest entries, asked for before all else.
    Newest,
    /// What the record gained after the last entry read: all of it,
    /// where none was.
    Gained,
    /// The entries before this one.
    Before(String),
}

/// What is kept of a record read from its newest while the talk
/// before that is still to come.
pub(super) struct Earlier {
    /// The entry each answer began at, the last being the earliest
    /// read, which the next ask names. A log that holds an entry
    /// twice is read before its newer holder, so a block may begin
    /// where one did already, and walking on from it would go round
    /// for ever.
    walked: Vec<String>,
    /// The entries read before those the page shows, a block an
    /// ask, the newest block first.
    blocks: Vec<Vec<String>>,
}

impl Far {
    /// Whether more of the record is there to be asked for at once:
    /// the talk before the entries read, where the node gave the
    /// block last asked for.
    pub fn owed(&self) -> bool {
        self.earlier.is_some() && self.stumbles == 0
    }

    /// Whether the node gave the record's newest entries first, as
    /// one that knows the words that ask for less does.
    pub fn newest_first(&self) -> bool {
        self.wire.lean
    }

    /// Whether all of the record is read, none of the talk before
    /// the entries read being still to come.
    pub fn whole(&self) -> bool {
        self.earlier.is_none()
    }

    /// Counts a block the node gave, or one it `failed` to, and
    /// says whether the page's first line changed: it says that
    /// the talk before couldn't be read once enough have failed
    /// running, and that it is still read once one comes.
    pub(super) fn stumbled(&mut self, failed: bool) -> bool {
        let was = self.stumbles >= STALLED;
        self.stumbles = if failed { self.stumbles + 1 } else { 0 };
        let stalled = self.stumbles >= STALLED;
        let turned = was != stalled && self.earlier.is_some();
        if turned {
            self.page.starts_unread(stalled);
        }
        turned
    }

    /// Takes the reader to answer an ask for less, its first answer
    /// having begun at the entry `first`: where the log holds
    /// `earlier` ones the page says so first, and they are owed.
    pub(super) fn begun(&mut self, first: String, earlier: bool) {
        self.wire.lean = true;
        if earlier {
            let (walked, blocks) = (vec![first], Vec::new());
            self.earlier = Some(Earlier { walked, blocks });
            self.page.starts_unread(false);
        } else {
            self.read();
        }
    }

    /// Keeps `entry`, one the page was given, while it may be among
    /// the record's newest alone, and says whether what the page
    /// says of itself changed. More than the newest asked for, of a
    /// reader that answered no ask for less, is a log said whole
    /// from its start, by a node or a reader from before the words:
    /// none of it is kept twice, and the page says under its last
    /// line why its newest comes last, as he would else only wait.
    pub(super) fn keeps(&mut self, entry: String) -> bool {
        let Some(given) = &mut self.given else {
            return false;
        };
        if self.wire.lean || given.len() < NEWEST {
            given.push(entry);
            return false;
        }
        self.given = None;
        self.page.comes_whole(true);
        true
    }

    /// Takes the record to be read to its newest from its first
    /// entry: nothing is kept to make the page again from, and a
    /// page that said it was still read whole says so no more.
    pub(super) fn read(&mut self) {
        if self.given.take().is_none() {
            self.page.comes_whole(false);
        }
    }
}

impl Wire {
    /// What the node is asked for `wants`. Lean entries are asked
    /// for of a reader not yet asked, and of one that has answered
    /// such an ask.
    pub(super) fn ask(&self, wants: &Wants) -> Value {
        let mut ask = json!({"session": self.session});
        match wants {
            Wants::Newest => {
                ask["lean"] = json!(true);
                ask["last"] = json!(NEWEST);
            }
            Wants::Before(before) => {
                ask["lean"] = json!(true);
                ask["last"] = json!(BLOCK);
                ask["before"] = json!(before);
            }
            Wants::Gained => {
                if self.lean {
                    ask["lean"] = json!(true);
                }
                if let Some(after) = &self.last {
                    ask["after"] = json!(after);
                }
            }
        }
        json!({ "Entries": ask })
    }
}

impl Far {
    /// Asks for a block of the entries before those read, where any
    /// is owed, and says whether the page changed: it does once the
    /// record's first entry is read, and is made again then from
    /// every entry in the order written.
    ///
    /// # Errors
    ///
    /// As an ask's, and where the node said no entry before those
    /// read, or a block that begins where one did already: the page
    /// stands, and the same block is asked for again.
    pub(super) fn back(&mut self) -> io::Result<bool> {
        let walked = self.earlier.as_ref().map(|earlier| earlier.walked.clone());
        let Some(before) = walked.as_ref().and_then(|walked| walked.last()) else {
            return Ok(false);
        };
        let (asked, _) = self.asks(Wants::Before(before.clone()), &mut |_| Ok(()))?;
        if let Some(failed) = asked.failed {
            return Err(io::Error::other(failed));
        }
        let further = |first: &String| walked.iter().flatten().all(|walked| walked != first);
        let first = asked.first.filter(|first| asked.whole && further(first));
        let (Some(first), Some(earlier)) = (first, self.earlier.as_mut()) else {
            let none = "the node said none of the entries before those read";
            return Err(io::Error::other(none));
        };
        earlier.blocks.push(asked.block);
        if asked.earlier {
            earlier.walked.push(first);
            return Ok(false);
        }
        let blocks = self.earlier.take().map(|earlier| earlier.blocks);
        let before = blocks.into_iter().flatten().rev().flatten();
        let shown = self.given.take().unwrap_or_default();
        (self.page, self.later) = (Page::default(), false);
        // The record is read as far as the last the page is made
        // of, after which what it gains is asked for.
        for entry in before.chain(shown) {
            self.gains(&entry);
            self.wire.read_to(&entry);
        }
        Ok(true)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use serde_json::json;

    use super::*;
    use crate::record::far::tests::{ENDED, Node, entering, entry, out, read};
    use crate::record::tests::said;
    use crate::record::{COMING, UNREAD, WHOLE};
    use crate::wrote::{replied, typed};

    /// Where a reader that knows the words is caught up to: the
    /// entry what it said begins at, and whether any is before it.
    pub(in crate::record::far) fn caught(first: &str, earlier: bool) -> String {
        let caught = json!({"type": "caught-up", "first": first, "earlier": earlier});
        format!("{caught}\n")
    }

    /// An answer that says `lines` and ends.
    pub(in crate::record::far) fn answer(lines: &[String]) -> Vec<String> {
        vec![entering(), out(&lines.concat()), ENDED.to_owned()]
    }

    /// An answer of a node that gave none of what was asked for.
    fn dropped() -> Vec<String> {
        let failed = json!({"Failed": "the link dropped"});
        vec![entering(), failed.to_string()]
    }

    /// A piece of an answer that says the entries `ids` number.
    fn entries(ids: std::ops::Range<usize>) -> String {
        let lines = ids.map(|id| entry(&typed(&format!("e{id}"), "Typed")));
        out(&lines.collect::<String>())
    }

    /// Whether `page` says under its last line that it comes whole,
    /// and how many lines it holds.
    fn whole(page: &Page) -> (bool, usize) {
        (page.foot() == Some(WHOLE), said(page).len())
    }

    #[test]
    fn a_record_is_its_newest_at_once_and_whole_once_the_talk_before_is_read() {
        let (one, two) = (entry(&typed("e1", "One")), entry(&replied("e2", "Two")));
        let (three, four) = (entry(&typed("e3", "Three")), entry(&replied("e4", "Four")));
        let five = entry(&typed("e5", "Five"));
        let answers = vec![
            answer(&[three, four, caught("e3", true)]),
            // The block before fails once, and is asked for again.
            dropped(),
            answer(&[]),
            answer(&[two, caught("e2", true)]),
            // The record gains an entry while the talk before comes.
            answer(&[five]),
            answer(&[one, caught("e1", false)]),
            answer(&[]),
        ];
        let node = Node::of("record-far-newest", answers);
        let mut shown = Vec::new();
        let far = Far::of(&node.socket(), "s1", &mut |page| {
            shown.push(said(page).len());
            Ok(())
        });
        let far = far.map(Far::unfollowed);
        let mut far = far.expect("the node says the record's newest");
        let coming = format!("Missing : {COMING}");
        let newest = [&coming, "Person e3: Three", "Model e4: Four"];
        assert_eq!(said(far.page()), newest, "its newest, and that more comes");
        assert_eq!(shown, [3], "shown the once, under its first line");
        assert!(far.owed(), "the talk before is owed");
        assert!(far.more().is_err(), "a block the node gave none of");
        assert!(
            !far.owed(),
            "nothing asked for at once of a node that failed"
        );
        assert_eq!(said(far.page()), newest, "the page stands");
        assert_eq!(far.more().ok(), Some(true), "a block, and an entry gained");
        let gained = [newest[0], newest[1], newest[2], "Person e5: Five"];
        assert_eq!(said(far.page()), gained, "under what he read, which stands");
        assert!(far.owed(), "the block before is owed");
        assert_eq!(far.more().ok(), Some(true), "the record's first is read");
        let whole = [
            "Person e1: One",
            "Model e2: Two",
            "Person e3: Three",
            "Model e4: Four",
            "Person e5: Five",
        ];
        assert_eq!(said(far.page()), whole, "every entry, in the order written");
        assert!(!far.owed(), "nothing more is owed");
        let before = |entry: &str| json!({"lean": true, "last": BLOCK, "before": entry});
        let asked = [
            json!({"lean": true, "last": NEWEST}),
            before("e3"),
            json!({"lean": true, "after": "e4"}),
            before("e3"),
            json!({"lean": true, "after": "e4"}),
            before("e2"),
            json!({"lean": true, "after": "e5"}),
        ];
        assert_eq!(node.asked(), asked, "what each ask was for");
    }

    #[test]
    fn the_record_s_newest_go_on_coming_while_the_talk_before_can_t_be_read() {
        let (one, two) = (entry(&replied("e1", "One")), entry(&typed("e2", "Two")));
        let (three, four) = (entry(&replied("e3", "Three")), entry(&typed("e4", "Four")));
        let answers = vec![
            answer(&[three, caught("e3", true)]),
            dropped(),
            answer(&[four]),
            dropped(),
            answer(&[]),
            dropped(),
            answer(&[]),
            answer(&[two, caught("e2", true)]),
            answer(&[]),
            answer(&[one, caught("e1", false)]),
            answer(&[]),
        ];
        let node = Node::of("record-far-stalled", answers);
        let mut far = read(&node.socket()).expect("the node says the record's newest");
        let newest = ["Model e3: Three", "Person e4: Four"];
        let under = |first: &str| {
            [
                format!("Missing : {first}"),
                newest[0].into(),
                newest[1].into(),
            ]
        };
        assert!(far.more().is_err(), "no block came");
        assert_eq!(said(far.page()), under(COMING), "what it gained came");
        assert!(far.more().is_err(), "nor a second time");
        assert_eq!(said(far.page()), under(COMING), "asked for again");
        assert!(far.more().is_err(), "nor a third");
        assert_eq!(
            said(far.page()),
            under(UNREAD),
            "said, once it failed thrice"
        );
        assert!(!far.owed(), "and nothing is asked for at once");
        assert_eq!(far.more().ok(), Some(true), "a block came");
        assert_eq!(said(far.page()), under(COMING), "so it is read again");
        assert!(far.owed(), "and the block before is asked for at once");
        assert_eq!(far.more().ok(), Some(true), "the record's first is read");
        let whole = ["Model e1: One", "Person e2: Two", newest[0], newest[1]];
        assert_eq!(said(far.page()), whole, "and the page is whole");
    }

    #[test]
    fn a_record_read_whole_once_its_node_answers_says_nothing_of_the_talk_before() {
        let (one, two) = (entry(&replied("e1", "One")), entry(&typed("e2", "Two")));
        let mut answers = vec![answer(&[two, caught("e2", true)])];
        for _ in 0..STALLED {
            answers.extend([dropped(), answer(&[])]);
        }
        answers.extend([answer(&[one, caught("e1", false)]), answer(&[])]);
        let node = Node::of("record-far-healed", answers);
        let mut far = read(&node.socket()).expect("the node says the record's newest");
        for _ in 0..STALLED {
            assert!(far.more().is_err(), "no block came");
        }
        assert_eq!(far.more().ok(), Some(true), "the record's first is read");
        let whole = ["Model e1: One", "Person e2: Two"];
        assert_eq!(said(far.page()), whole, "with no line that more comes");
    }

    #[test]
    fn a_block_that_begins_no_further_back_is_none_and_the_page_stands() {
        let three = entry(&typed("e3", "Three"));
        let answers = vec![
            answer(&[three, caught("e3", true)]),
            // A reader that says more is before the entry asked
            // before, and none of it, would be asked for ever.
            answer(&[caught("e3", true)]),
            answer(&[]),
        ];
        let node = Node::of("record-far-stuck", answers);
        let mut far = read(&node.socket()).expect("the node says the record's newest");
        let why = far.more().expect_err("no block was read").to_string();
        assert_eq!(why, "the node said none of the entries before those read");
        assert!(!far.owed(), "nothing asked for at once");
        let coming = format!("Missing : {COMING}");
        assert_eq!(said(far.page()), [&coming, "Person e3: Three"], "it stands");
    }

    #[test]
    fn a_block_that_begins_where_one_did_already_is_none_of_the_talk_before() {
        let (two, three) = (entry(&typed("e2", "Two")), entry(&replied("e3", "Three")));
        let answers = vec![
            answer(&[three.clone(), caught("e3", true)]),
            answer(&[two, caught("e2", true)]),
            answer(&[]),
            // A log that holds an entry twice is read before its
            // newer holder, and so says a block read already.
            answer(&[three, caught("e3", true)]),
            answer(&[]),
        ];
        let node = Node::of("record-far-twice", answers);
        let mut far = read(&node.socket()).expect("the node says the record's newest");
        assert_eq!(far.more().ok(), Some(false), "a block further back");
        let why = far.more().expect_err("a block read already").to_string();
        let unread = "the node said none of the entries before those read";
        assert_eq!(why, unread, "which is no block of the talk before");
        assert!(!far.owed(), "nothing asked for at once");
        let coming = format!("Missing : {COMING}");
        assert_eq!(said(far.page()), [&coming, "Model e3: Three"], "it stands");
    }

    #[test]
    fn a_block_the_node_cut_short_leaves_the_newest_entry_read_as_it_was() {
        let (two, three) = (entry(&typed("e2", "Two")), entry(&replied("e3", "Three")));
        let four = entry(&typed("e4", "Four"));
        // The node names the last entry it said of the block, which
        // is older than every entry the page shows.
        let cut = json!({"Cut": {"after": "e2", "why": "32 MiB an answer: ask again"}});
        // It is cut after a piece of the block, or before any.
        for (at, piece) in [Some(out(&two)), None].into_iter().enumerate() {
            let mut block = vec![entering()];
            block.extend(piece);
            block.push(cut.to_string());
            let newest = [three.clone(), four.clone(), caught("e3", true)];
            let answers = vec![answer(&newest), block, answer(&[])];
            let node = Node::of(&format!("record-far-block-cut-{at}"), answers);
            let mut far = read(&node.socket()).expect("the node says the record's newest");
            let why = far.more().expect_err("no whole block was read").to_string();
            let unread = "the node said none of the entries before those read";
            assert_eq!(why, unread, "cut {at}: the block is none");
            let coming = format!("Missing : {COMING}");
            let newest = [&coming, "Model e3: Three", "Person e4: Four"];
            assert_eq!(said(far.page()), newest, "cut {at}: the page stands");
            let asked = [
                json!({"lean": true, "last": NEWEST}),
                json!({"lean": true, "last": BLOCK, "before": "e3"}),
                json!({"lean": true, "after": "e4"}),
            ];
            assert_eq!(node.asked(), asked, "cut {at}: its gain, after its newest");
        }
    }

    #[test]
    fn a_record_with_nothing_before_its_newest_is_whole_at_once() {
        let lines = [entry(&typed("e1", "One")), caught("e1", false)];
        let node = Node::of("record-far-short", vec![answer(&lines), answer(&[])]);
        let mut far = read(&node.socket()).expect("the node says the record");
        assert_eq!(
            said(far.page()),
            ["Person e1: One"],
            "no line says more comes"
        );
        assert!(!far.owed(), "nothing is owed");
        assert_eq!(far.more().ok(), Some(false), "nothing gained");
        let asked = [
            json!({"lean": true, "last": NEWEST}),
            json!({"lean": true, "after": "e1"}),
        ];
        assert_eq!(
            node.asked(),
            asked,
            "lean entries, of a reader that says them"
        );
    }

    #[test]
    fn a_page_is_told_from_a_whole_log_where_the_answer_ends_and_by_no_first_line() {
        let line = |said: Value| format!("{said}\n");
        let header = line(json!({"type": "header", "header": {"type": "session"}}));
        let paged = line(json!({"type": "page", "last": NEWEST, "lean": true}));
        let ended = line(json!({"type": "caught-up", "last": "e2"}));
        let two = entry(&typed("e2", "Two"));
        // A reader says its log's header first whether it gives a
        // page or the whole log, and only a later one says before
        // it that a page follows: where it is caught up to says
        // which it gave, at every reader's age.
        let answers = [
            (vec![header.clone(), two.clone(), caught("e2", true)], true),
            (
                vec![paged, header.clone(), two.clone(), caught("e2", true)],
                true,
            ),
            (vec![header, two, ended], false),
        ];
        for (at, (lines, owed)) in answers.into_iter().enumerate() {
            let node = Node::of(&format!("record-far-told-{at}"), vec![answer(&lines)]);
            let far = read(&node.socket()).expect("the node says the record");
            assert_eq!(far.owed(), owed, "answer {at}: the talk before is owed");
            let coming = said(far.page())[0] == format!("Missing : {COMING}");
            assert_eq!(coming, owed, "answer {at}: and the page says so first");
        }
    }

    #[test]
    fn a_reader_from_before_the_words_is_asked_again_without_them() {
        // Such a reader ends on a word it doesn't know, and its node
        // says how it ended.
        let ended = json!({"Failed": "pi-record.ts ended as exit status: 2"}).to_string();
        let lines = [entry(&typed("e1", "One")), entry(&replied("e2", "Two"))];
        let answers = vec![vec![entering(), ended], answer(&lines), answer(&[])];
        let node = Node::of("record-far-older", answers);
        let mut shown = Vec::new();
        let far = Far::of(&node.socket(), "s1", &mut |page| {
            shown.push(said(page).len());
            Ok(())
        });
        let far = far.map(Far::unfollowed);
        let mut far = far.expect("the node says the record");
        assert_eq!(said(far.page()), ["Person e1: One", "Model e2: Two"]);
        assert_eq!(shown, [2], "shown as it came");
        assert_eq!(far.more().ok(), Some(false), "nothing gained");
        let asked = [
            json!({"lean": true, "last": NEWEST}),
            json!({}),
            json!({"after": "e2"}),
        ];
        assert_eq!(node.asked(), asked, "no word it doesn't know, from then on");
    }

    #[test]
    fn a_whole_log_from_a_node_before_the_words_is_shown_as_it_comes() {
        // The node dropped the words, so every entry comes, the
        // oldest first, and the answer names no first entry.
        let pieces = [
            entries(0..NEWEST),
            entries(NEWEST..NEWEST + 1),
            entries(NEWEST + 1..NEWEST + 2),
        ];
        let mut answer = vec![entering()];
        answer.extend(pieces);
        answer.push(ENDED.to_owned());
        let node = Node::of("record-far-dropped", vec![answer]);
        let mut shown = Vec::new();
        let far = Far::of(&node.socket(), "s1", &mut |page| {
            shown.push(whole(page));
            Ok(())
        });
        let far = far.expect("the node says the record");
        // More than the newest asked for is a log said from its
        // start, which the page says under it from that entry on.
        let pieces = [(false, NEWEST), (true, NEWEST + 1), (true, NEWEST + 2)];
        assert_eq!(shown, pieces, "at each piece, and why its newest is last");
        assert!(!far.owed(), "nothing is owed of a log said whole");
        let read = (false, NEWEST + 2);
        assert_eq!(whole(far.page()), read, "every entry, and no such line");
    }

    #[test]
    fn a_whole_log_says_so_across_a_reader_asked_again_and_an_answer_cut_short() {
        let ended = json!({"Failed": "pi-record.ts ended as exit status: 2"}).to_string();
        let last = format!("e{}", NEWEST - 1);
        let cut = json!({"Cut": {"after": last, "why": "32 MiB an answer: ask again"}});
        let answers = vec![
            vec![entering(), ended],
            vec![entering(), entries(0..NEWEST), cut.to_string()],
            vec![entering(), entries(NEWEST..NEWEST + 1), ENDED.to_owned()],
        ];
        let node = Node::of("record-far-whole-cut", answers);
        let mut shown = Vec::new();
        let far = Far::of(&node.socket(), "s1", &mut |page| {
            shown.push(whole(page));
            Ok(())
        });
        let far = far.expect("the node says the record");
        let pieces = [(false, NEWEST), (true, NEWEST + 1)];
        assert_eq!(shown, pieces, "said once more came than a newest holds");
        let read = (false, NEWEST + 1);
        assert_eq!(whole(far.page()), read, "and no more once it is read");
        let asked = [
            json!({"lean": true, "last": NEWEST}),
            json!({}),
            json!({"after": last}),
        ];
        assert_eq!(node.asked(), asked, "asked on from where it was cut");
    }

    #[test]
    fn a_reader_that_says_more_than_asked_for_and_the_record_s_first_leaves_no_such_line() {
        let lines = [entries(0..NEWEST + 1), out(&caught("e0", false))];
        let mut answer = vec![entering()];
        answer.extend(lines);
        answer.push(ENDED.to_owned());
        let node = Node::of("record-far-more", vec![answer]);
        let far = read(&node.socket()).expect("the node says the record");
        let read = (false, NEWEST + 1);
        assert_eq!(whole(far.page()), read, "the record is read to its first");
    }

    #[test]
    fn a_page_made_again_without_its_newest_asks_for_them_after_the_talk_before() {
        // A reader that says more than was asked for, and that the
        // log holds more before: its newest are kept for no page.
        let newest = [entries(1..NEWEST + 2), out(&caught("e1", true))];
        let mut said = vec![entering()];
        said.extend(newest);
        said.push(ENDED.to_owned());
        let first = entry(&typed("e0", "Typed"));
        let answers = vec![
            said,
            answer(&[first, caught("e0", false)]),
            vec![entering(), entries(1..NEWEST + 2), ENDED.to_owned()],
        ];
        let node = Node::of("record-far-again", answers);
        let mut far = read(&node.socket()).expect("the node says the record");
        assert_eq!(far.more().ok(), Some(true), "the record's first is read");
        let read = (false, NEWEST + 2);
        assert_eq!(whole(far.page()), read, "every entry, its newest again");
        let asked = [
            json!({"lean": true, "last": NEWEST}),
            json!({"lean": true, "last": BLOCK, "before": "e1"}),
            json!({"lean": true, "after": "e0"}),
        ];
        assert_eq!(node.asked(), asked, "asked after the last the page holds");
    }
}
