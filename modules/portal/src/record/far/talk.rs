//! A far session's talk as entries, read from the realm's node as
//! a log on this machine is read: its newest stretch first, the
//! talk before it a stretch at a time only as each is asked for,
//! and what it gains as the node says it. The window holds a
//! session as a buffer of its own drawing, and a session on a
//! cloud machine is to read there as one here does, so whoever
//! shows a talk is given the same stretches from either.
//!
//! The node is asked for the record's newest entries, lean, and
//! for a block of those before the earliest read at each ask for
//! more. The branch the newest entry ends is walked back through
//! what comes, as it is through a log here (`talk::branch`), so
//! a block may hold none of it: the one before is then asked for
//! at once, until an entry of the branch comes or the log's first
//! is read.
//!
//! What the record gains is heard on a follow where the node
//! gives one, and asked for every other second where it doesn't.
//! A node that can't be asked is asked again after twice as long
//! each time, up to a minute: an ask for another machine's
//! session holds a link while the node waits on it. The talk read
//! so far is kept through that, since what he has scrolled up to
//! is no less true for a node that stopped answering.
//!
//! The node's reader says one log. A long session's log holds
//! only what its model still saw when the harness rolled it over,
//! so the talk before such a log's first entry is said to be
//! lacking, where a log here goes on into the one before.
//!
//! A node or a reader from before the words that ask for a
//! record's newest says a whole log from its first entry, tens of
//! megabytes of it, which the node cuts at a bound of its own.
//! One of his sessions is still behind such a reader, so a log
//! said whole is the talk all the same: it is asked on after each
//! cut until an answer ends, and is given as one stretch with
//! nothing before it. He waits on all of it for the first word,
//! where the newest come in a moment, and reads it. Of a log
//! longer than there is room for (`whole`) the newest that fit
//! are the stretch, and the talk before them is said to be
//! lacking.

use std::borrow::Cow;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use super::follows::Follows;
use super::newest::{NEWEST, Wants};
use super::whole::{ROOM, Whole};
use super::wire::{FIRST, QUIET, Wire};
use crate::record::talk::{Before, Branch, Entry, Gained, Stretch};
use crate::wrote;

/// How often a node that follows nothing is asked what the record
/// gained: every other second, as a page of the record asks.
const EVERY: Duration = Duration::from_secs(2);

/// The longest a node that gave no answer is left before it is
/// asked again.
const MOST: Duration = Duration::from_secs(60);

/// One session's talk as the realm's node says it.
pub struct Afar {
    wire: Wire,
    branch: Branch,
    /// The entry the earliest block read began at, while the log
    /// holds any before it: the next block is asked for before it.
    first: Option<String>,
    /// The entry each block began at. A log that holds an entry
    /// twice is read before its newer holder, so a block may begin
    /// where one did already, and walking on from it would go
    /// round for ever.
    walked: Vec<String>,
    /// Whether the log says it rolled over from one, which the
    /// node's reader doesn't say.
    later: bool,
    /// Whether the node said more of the log than there was room
    /// for, so the oldest of it was let go.
    short: bool,
    /// The newest entry read, on which the next carries on.
    last: Option<String>,
    /// Whether an entry came that doesn't carry on from the last:
    /// he went back in the talk, and it is to be read anew.
    stale: bool,
    pub(super) follows: Follows,
    /// How often the node is asked what the record gained, when it
    /// is next asked, and how many asks running it gave no answer
    /// to.
    every: Duration,
    next: Instant,
    fails: u32,
}

impl Afar {
    /// The talk of `session` as the node at `socket` says it, with
    /// its newest stretch.
    ///
    /// # Errors
    ///
    /// The node refused, in its words; it couldn't be asked; or it
    /// stopped answering before the end of what was asked for.
    pub fn of(socket: &Path, session: &str) -> io::Result<(Self, Stretch)> {
        Self::within(socket, session, (FIRST, QUIET), EVERY)
    }

    /// As `of`, waiting on the node for as long as `waits` says,
    /// and asking one that follows nothing each `every`.
    pub(super) fn within(
        socket: &Path,
        session: &str,
        waits: (Duration, Duration),
        every: Duration,
    ) -> io::Result<(Self, Stretch)> {
        Self::roomed(socket, session, waits, every, ROOM)
    }

    /// As `within`, keeping no more of what the node says of the
    /// record's newest than `room` bytes.
    fn roomed(
        socket: &Path,
        session: &str,
        waits: (Duration, Duration),
        every: Duration,
        room: usize,
    ) -> io::Result<(Self, Stretch)> {
        let mut wire = Wire {
            socket: socket.to_owned(),
            session: session.to_owned(),
            last: None,
            waits,
            lean: false,
        };
        let mut answer = wire.asks(Wants::Newest)?;
        let mut lines = Whole::within(room);
        let asked = loop {
            let had = lines.came;
            while let Some(entry) = wire.hears(&mut answer)? {
                lines.takes(entry);
            }
            let asked = answer.asked;
            if let Some(failed) = asked.failed {
                return Err(io::Error::other(failed));
            }
            // More than was asked for is a whole log, said by a
            // reader that knows no word for less: one cut short is
            // asked on after the last entry read whole, for as long
            // as each answer brings any.
            let on = !asked.whole && lines.came > NEWEST.max(had);
            if !on {
                break asked;
            }
            answer = wire.asks(Wants::Gained)?;
        };
        if !asked.whole {
            let cut = "the node stopped before the end of the session's newest entries";
            return Err(io::Error::other(cut));
        }
        // A node that names where what it said begins knows the
        // words that ask for less, and is asked so from here on.
        wire.lean = asked.first.is_some();
        let first = asked.first.filter(|_| asked.earlier);
        let mut afar = Self {
            wire,
            branch: Branch::default(),
            walked: first.iter().cloned().collect(),
            first,
            later: false,
            short: lines.short,
            last: None,
            stale: false,
            follows: Follows::default(),
            every,
            next: Instant::now() + every,
            fails: 0,
        };
        let (last, entries) = afar.walk(&lines.kept());
        afar.last = last;
        let before = afar.before();
        Ok((afar, Stretch { entries, before }))
    }

    /// The stretch before the oldest given: none of its entries
    /// where there is no more, which `before` then says.
    ///
    /// # Errors
    ///
    /// As an ask's, and where the node said no entry before those
    /// read, or a block that begins where one did already: the
    /// same is asked again.
    pub fn earlier(&mut self) -> io::Result<Stretch> {
        let mut entries = Vec::new();
        while entries.is_empty() {
            let (Before::More, Some(before)) = (self.before(), self.first.clone()) else {
                break;
            };
            let mut answer = self.wire.asks(Wants::Before(before))?;
            while self.wire.hears(&mut answer)?.is_some() {}
            let asked = answer.asked;
            if let Some(failed) = asked.failed {
                return Err(io::Error::other(failed));
            }
            let further = |first: &String| asked.whole && !self.walked.contains(first);
            let Some(first) = asked.first.filter(further) else {
                let none = "the node said none of the entries before those read";
                return Err(io::Error::other(none));
            };
            entries = self.walk(&asked.block).1;
            self.walked.push(first.clone());
            self.first = asked.earlier.then_some(first);
        }
        let before = self.before();
        Ok(Stretch { entries, before })
    }

    /// What the talk gained since it was last read: none where it
    /// isn't time to ask a node that follows nothing.
    ///
    /// # Errors
    ///
    /// As an ask's. The talk is kept as it was read, and is asked
    /// again after twice as long each time, up to a minute.
    pub fn gained(&mut self) -> io::Result<Option<Gained>> {
        if self.stale && Instant::now() < self.next {
            return Ok(None);
        }
        if !self.stale {
            let lines = match self.follows.hears(&mut self.wire) {
                Some(heard) => heard,
                None if Instant::now() < self.next => return Ok(None),
                None => {
                    let asked = self.asks();
                    self.paces(asked.is_err());
                    asked?
                }
            };
            let entries = self.takes(&lines);
            if !self.stale {
                return Ok(Some(Gained::Entries(entries)));
            }
        }
        let (socket, session) = (&self.wire.socket, &self.wire.session);
        let anew = Self::within(socket, session, self.wire.waits, self.every);
        self.paces(anew.is_err());
        let (afar, stretch) = anew?;
        *self = afar;
        Ok(Some(Gained::Anew(stretch)))
    }

    /// Whether the node says what the talk gains as it is written,
    /// or is asked for it: none while an ask to follow is yet to
    /// be answered and gone on with, which a node that follows
    /// nothing answers too.
    pub fn followed(&self) -> Option<bool> {
        match (self.follows.stands(), self.follows.asked()) {
            (true, _) => Some(true),
            (false, false) => Some(false),
            (false, true) => None,
        }
    }

    /// Asks the node once what the record gained, and gives the
    /// entries it said. An answer that stopped partway gives what
    /// came whole, and the next ask says why where it stops too:
    /// the record is read past those, so they are given now or
    /// never.
    fn asks(&mut self) -> io::Result<Vec<String>> {
        let mut answer = self.wire.asks(Wants::Gained)?;
        let mut lines = Vec::new();
        let ended = loop {
            match self.wire.hears(&mut answer) {
                Ok(Some(entry)) => lines.push(entry),
                Ok(None) => break answer.asked.failed.map(io::Error::other),
                Err(why) => break Some(why),
            }
        };
        match ended {
            Some(why) if lines.is_empty() => Err(why),
            _ => Ok(lines),
        }
    }

    /// Counts an ask the node answered, or one that `failed`, and
    /// sets when it is next asked.
    fn paces(&mut self, failed: bool) {
        self.fails = if failed { self.fails + 1 } else { 0 };
        let wait = self.every.saturating_mul(1 << self.fails.min(5));
        self.next = Instant::now() + wait.min(MOST);
    }

    /// The entries of `lines`, which the record gained, that hold
    /// anything; one that doesn't carry on from the last read
    /// leaves the talk to be read anew.
    fn takes(&mut self, lines: &[String]) -> Vec<Entry> {
        let mut entries = Vec::new();
        for line in lines {
            let Some(entry) = Entry::of(line, self.last.as_deref()) else {
                continue;
            };
            self.stale |= entry.follows != self.last;
            self.last = Some(entry.id.clone());
            if !entry.parts.is_empty() {
                entries.push(entry);
            }
        }
        entries
    }

    /// Walks the branch back through `lines`, entries the node
    /// said that end where the last walked began, and gives the
    /// newest of them and those of the branch that hold anything.
    fn walk(&mut self, lines: &[String]) -> (Option<String>, Vec<Entry>) {
        let rolled = |line: &String| wrote::rolled_from(line).is_some();
        self.later |= lines.iter().any(rolled);
        let lines = lines.iter().map(|line| Cow::Borrowed(line.as_str()));
        self.branch.walk(lines)
    }

    /// What there is of the talk before the oldest entry given.
    fn before(&self) -> Before {
        match self.branch.before(self.first.is_some() || self.short) {
            // The talk before a log that rolled over is in a log
            // the node's reader doesn't say.
            Before::Nothing if self.later => Before::Missing,
            // What was let go is asked of no node again: a reader
            // that says a whole log knows no word for a part.
            Before::More if self.short => Before::Missing,
            before => before,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use serde_json::{Value, json};

    use super::*;
    use crate::record::far::newest::BLOCK;
    use crate::record::far::newest::tests::{answer, caught};
    use crate::record::far::tests::{ENDED, Node, WAITS, entering, entry, ids, out, read};
    use crate::record::talk::{Part, Said, Talk, Why};
    use crate::wrote::{replied, rolled, typed};

    /// A stretch as the ids it holds and what is before it.
    fn held(stretch: &Stretch) -> (String, Before) {
        (ids(&stretch.entries), stretch.before)
    }

    /// What `afar` next says it gained, having asked or heard:
    /// its entries' ids, or those of the talk anew after `anew`.
    fn gains(afar: &mut Afar) -> io::Result<String> {
        loop {
            match afar.gained()? {
                Some(Gained::Entries(entries)) if entries.is_empty() => {}
                Some(Gained::Entries(entries)) => return Ok(ids(&entries)),
                Some(Gained::Anew(stretch)) => {
                    return Ok(format!("anew {}", ids(&stretch.entries)));
                }
                None => {}
            }
        }
    }

    /// The entry `id`, said after the entry `follows`.
    fn after(follows: Option<&str>, id: &str) -> Value {
        let mut entry = typed(id, "Said");
        entry["parentId"] = json!(follows);
        entry
    }

    /// An answer to an ask to follow, of a node that follows
    /// nothing.
    fn unfollowed() -> Vec<String> {
        vec![entering(), ENDED.to_owned()]
    }

    #[test]
    fn a_far_talk_is_its_newest_then_what_it_gains_and_what_is_before_as_asked() {
        let (one, two) = (entry(&typed("e1", "One")), entry(&replied("e2", "Two")));
        let (three, four) = (entry(&typed("e3", "Three")), entry(&replied("e4", "Four")));
        let five = entry(&after(Some("e4"), "e5"));
        // An entry that holds nothing is one of the talk's all the
        // same, which the next carries on from.
        let kept = entry(&json!({"type": "custom", "id": "c1", "parentId": "e5"}));
        let six = entry(&after(Some("c1"), "e6"));
        let answers = vec![
            answer(&[three, four, caught("e3", true)]),
            // A follow, which the node ends having said an entry.
            vec![entering(), out(&five), ENDED.to_owned()],
            // Asked from then on what the record gained.
            answer(&[kept, six]),
            answer(&[two, caught("e2", true)]),
            answer(&[one, caught("e1", false)]),
        ];
        let node = Node::of("talk-afar", answers);
        let (mut afar, newest) = read(&node).expect("the node says the talk");
        assert_eq!(held(&newest), ("e3 e4".to_owned(), Before::More), "newest");
        assert_eq!(gains(&mut afar).ok().as_deref(), Some("e5"), "on a follow");
        assert_eq!(gains(&mut afar).ok().as_deref(), Some("e6"), "on an ask");
        let before = afar.earlier().expect("the block before");
        assert_eq!(held(&before), ("e2".to_owned(), Before::More), "as asked");
        let first = afar.earlier().expect("the block before that");
        assert_eq!(
            held(&first),
            ("e1".to_owned(), Before::Nothing),
            "its first"
        );
        let spent = afar.earlier().expect("no ask of the node");
        assert_eq!(held(&spent), (String::new(), Before::Nothing), "no more");
        let before = |entry: &str| json!({"lean": true, "last": BLOCK, "before": entry});
        let asked = [
            json!({"lean": true, "last": NEWEST}),
            json!({"lean": true, "after": "e4", "follow": true}),
            json!({"lean": true, "after": "e5"}),
            before("e3"),
            before("e2"),
        ];
        assert_eq!(node.asked(), asked, "what each ask was for");
    }

    #[test]
    fn a_far_talk_is_the_branch_its_newest_ends_and_is_read_anew_where_he_went_back() {
        // He went back to its first entry and carried on from
        // there, and a block may hold none of the branch.
        let first = entry(&after(None, "a1"));
        let left = [
            entry(&after(Some("a1"), "a2")),
            entry(&after(Some("a2"), "a3")),
        ];
        let (went, on) = (
            entry(&after(Some("a1"), "b2")),
            entry(&after(Some("b2"), "b3")),
        );
        let back = entry(&after(Some("a1"), "c2"));
        let mut whole = [&first, &left[0], &left[1], &went, &on, &back]
            .map(String::clone)
            .to_vec();
        whole.push(caught("a1", false));
        let answers = vec![
            answer(&[went, on, caught("b2", true)]),
            unfollowed(),
            answer(&[left[1].clone(), caught("a3", true)]),
            answer(&[first, left[0].clone(), caught("a1", false)]),
            answer(&[back]),
            answer(&whole),
            unfollowed(),
        ];
        let node = Node::of("talk-afar-branch", answers);
        let (mut afar, newest) = read(&node).expect("the node says the talk");
        assert_eq!(held(&newest), ("b2 b3".to_owned(), Before::More), "newest");
        assert_eq!(afar.gained().ok(), Some(Some(Gained::Entries(Vec::new()))));
        let before = afar.earlier().expect("the blocks before");
        let began = ("a1".to_owned(), Before::Nothing);
        assert_eq!(held(&before), began, "past a block of another branch");
        let anew = gains(&mut afar).ok();
        assert_eq!(
            anew.as_deref(),
            Some("anew a1 c2"),
            "the talk he went back in"
        );
        // Read anew, it is the talk that is asked on from.
        assert_eq!(afar.gained().ok(), Some(Some(Gained::Entries(Vec::new()))));
        let asked = node.asked();
        assert_eq!(asked.len(), 7, "each ask answered");
        assert_eq!(asked[5], json!({"lean": true, "last": NEWEST}), "read anew");
        let follow = json!({"lean": true, "after": "c2", "follow": true});
        assert_eq!(asked[6], follow, "and followed from its newest");
    }

    #[test]
    fn a_far_talk_is_kept_through_a_node_that_gives_no_answer_and_asked_on_after() {
        let (one, two) = (entry(&typed("e1", "One")), entry(&replied("e2", "Two")));
        let (three, four) = (entry(&typed("e3", "Three")), entry(&replied("e4", "Four")));
        let dropped = vec![
            entering(),
            json!({"Failed": "the link dropped"}).to_string(),
        ];
        let answers = vec![
            answer(&[two, caught("e2", true)]),
            unfollowed(),
            dropped.clone(),
            // An answer that stops partway gives what came whole.
            vec![entering(), out(&three), json!({"Out": "*"}).to_string()],
            dropped,
            // A block that begins where one did already is none,
            // and one the node didn't say the end of.
            answer(&[one.clone(), caught("e2", true)]),
            vec![entering(), out(&[one.clone(), caught("e1", true)].concat())],
            answer(&[one.clone(), caught("e1", true)]),
            answer(&[one, caught("e1", true)]),
            answer(&[four]),
        ];
        let node = Node::of("talk-afar-kept", answers);
        let (mut afar, newest) = read(&node).expect("the node says the talk");
        assert_eq!(held(&newest), ("e2".to_owned(), Before::More), "newest");
        let why = gains(&mut afar).err().map(|why| why.to_string());
        assert_eq!(why.as_deref(), Some("the link dropped"), "in its words");
        assert_eq!(
            gains(&mut afar).ok().as_deref(),
            Some("e3"),
            "what came whole"
        );
        let why = afar.earlier().err().map(|why| why.to_string());
        assert_eq!(
            why.as_deref(),
            Some("the link dropped"),
            "a block not given"
        );
        assert!(afar.earlier().is_err(), "a block that goes no further back");
        assert!(afar.earlier().is_err(), "a block with no end said");
        let first = afar.earlier().expect("the same block, asked again");
        assert_eq!(held(&first), ("e1".to_owned(), Before::More), "kept");
        assert!(afar.earlier().is_err(), "a block walked already");
        assert_eq!(gains(&mut afar).ok().as_deref(), Some("e4"), "asked on");
        // Its newest and each block before name none to be after.
        let (read, came) = (Some("e2".to_owned()), Some("e3".to_owned()));
        let asked = [
            None,
            read.clone(),
            read.clone(),
            read,
            None,
            None,
            None,
            None,
            None,
            came,
        ];
        assert_eq!(node.after(), asked, "after the last that came whole");
    }

    #[test]
    fn a_far_talk_that_cannot_be_read_says_why_in_the_node_s_words() {
        let refused = json!({"Err": "no session s1 in the realm"}).to_string();
        let failed = json!({"Failed": "the reader knows no word `last`"}).to_string();
        let cut = json!({"Cut": {"after": "e1", "why": "32 MiB an answer"}}).to_string();
        let answers = vec![
            vec![refused],
            vec![entering(), failed],
            vec![entering(), out(&entry(&typed("e1", "One"))), cut],
            vec![entering(), said(0..2), ENDED.to_owned()],
            unfollowed(),
            answer(&[]),
        ];
        let node = Node::of("talk-afar-unread", answers);
        let why = || read(&node).err().map(|why| why.to_string());
        assert_eq!(why().as_deref(), Some("no session s1 in the realm"));
        let reader = why();
        assert_eq!(reader.as_deref(), Some("the reader knows no word `last`"));
        let cut = why().unwrap_or_default();
        assert!(cut.contains("stopped before the end"), "cut short: {cut}");
        // A node from before the words says the log from its first,
        // which is the talk all the same.
        let (mut afar, short) = read(&node).expect("a log of two entries");
        assert_eq!(held(&short), ("e0 e1".to_owned(), Before::Nothing), "whole");
        // Such a node is asked in no word it doesn't know.
        let nothing = || Some(Some(Gained::Entries(Vec::new())));
        assert_eq!(afar.gained().ok(), nothing(), "no follow");
        assert_eq!(afar.gained().ok(), nothing(), "nothing gained");
        let asked = [
            json!({"after": "e1", "follow": true}),
            json!({"after": "e1"}),
        ];
        assert_eq!(node.asked()[4..], asked, "no word for lean entries");
    }

    #[test]
    fn a_far_talk_holds_a_thought_and_a_picture_s_place_as_a_lean_entry_keeps_them() {
        // As the harness's lean record says them: a thought's
        // words alone, and a picture's kind, or no kind where
        // the log's was shaped as none.
        let thought = json!({"type": "thinking", "thinking": "Which gate?"});
        let wrote = json!({"type": "text", "text": "I run it."});
        let shown = json!({"type": "image", "mimeType": "image/png"});
        let unkind = json!({"type": "image"});
        let (mut given, mut answered) = (typed("e1", ""), replied("e2", ""));
        given["message"]["content"] = json!([shown, unkind]);
        answered["message"]["content"] = json!([thought, wrote]);
        answered["parentId"] = json!("e1");
        let lines = [entry(&given), entry(&answered), caught("e1", false)];
        let node = Node::of("talk-afar-thought", vec![answer(&lines)]);
        let (_, newest) = read(&node).expect("a far talk");
        let pictured = |kind: &str| Part::Pictured {
            kind: kind.to_owned(),
        };
        let his = [
            Part::Person(String::new()),
            pictured("image/png"),
            pictured(""),
        ];
        assert_eq!(newest.entries[0].parts, his, "the pictures he gave alone");
        let its = [
            Part::Thought("Which gate?".to_owned()),
            Part::Model("I run it.".to_owned()),
        ];
        assert_eq!(newest.entries[1].parts, its, "what it thought and wrote");
    }

    /// The entries of these numbers, typed, as a reader says them
    /// in one piece.
    fn said(ids: std::ops::Range<usize>) -> String {
        let lines = ids.map(|id| entry(&typed(&format!("e{id}"), "Typed")));
        out(&lines.collect::<String>())
    }

    #[test]
    fn a_log_said_whole_by_a_reader_from_before_the_words_is_the_talk_however_long() {
        // The node cuts so long an answer at a bound of its own.
        let last = NEWEST + 1;
        let cut = |after: usize| {
            let after = format!("e{after}");
            json!({"Cut": {"after": after, "why": "32 MiB an answer"}}).to_string()
        };
        let answers = vec![
            vec![entering(), said(0..last + 1), cut(last)],
            vec![entering(), said(last + 1..last + 3), ENDED.to_owned()],
            vec![entering(), said(0..last + 1), cut(last)],
            vec![entering(), cut(last)],
        ];
        let node = Node::of("talk-afar-whole", answers);
        let (_, whole) = read(&node).expect("a log said whole");
        assert_eq!(whole.entries.len(), last + 3, "every entry of it");
        assert_eq!(whole.before, Before::Nothing, "from its first");
        let on = json!({"after": format!("e{last}")});
        let asked = [json!({"lean": true, "last": NEWEST}), on];
        assert_eq!(node.asked(), asked, "asked on after the cut");
        // An answer that brings none is asked on no more.
        let stopped = read(&node).err().map(|why| why.to_string());
        let stopped = stopped.unwrap_or_default();
        assert!(stopped.contains("stopped before the end"), "{stopped}");
        assert_eq!(node.asked().len(), 2, "asked on the once");
    }

    #[test]
    fn a_log_said_whole_that_is_longer_than_the_room_is_its_newest_and_lacks_the_rest() {
        let answers = vec![vec![entering(), said(0..NEWEST + 5), ENDED.to_owned()]];
        let node = Node::of("talk-afar-room", answers);
        // Room for three of the lines whose ids are three digits.
        let room = 3 * typed("e300", "Typed").to_string().len();
        let read = Afar::roomed(&node.socket(), "s1", WAITS, Duration::ZERO, room);
        let (mut afar, newest) = read.expect("a log said whole");
        let last = NEWEST + 4;
        let kept = format!("e{} e{} e{last}", last - 2, last - 1);
        assert_eq!(ids(&newest.entries), kept, "the newest that fit");
        assert_eq!(newest.before, Before::Missing, "the rest was let go");
        let earlier = afar.earlier().expect("nothing is asked for");
        assert_eq!(held(&earlier), (String::new(), Before::Missing), "none");
        assert_eq!(node.asked().len(), 1, "the node is asked the once");
    }

    #[test]
    fn a_far_talk_is_asked_as_often_as_it_is_paced_and_less_often_while_it_fails() {
        let dropped = || {
            let failed = json!({"Failed": "the link dropped"});
            vec![entering(), failed.to_string()]
        };
        let whole = [entry(&typed("e1", "One")), caught("e1", false)];
        let answers = vec![
            answer(&whole),
            unfollowed(),
            dropped(),
            dropped(),
            dropped(),
            answer(&[]),
            // An entry that carries on from none read.
            answer(&[entry(&after(Some("e0"), "e9"))]),
            dropped(),
            answer(&whole),
        ];
        let node = Node::of("talk-afar-paced", answers);
        let every = Duration::from_secs(10);
        let (mut afar, _) = Afar::within(&node.socket(), "s1", WAITS, every).expect("its newest");
        // How many seconds it is left before it is next asked, to
        // the five above: a case takes a moment to look.
        let left = |afar: &Afar| {
            let left = afar.next.saturating_duration_since(Instant::now());
            left.as_secs().div_ceil(5) * 5
        };
        let nothing = || Some(Some(Gained::Entries(Vec::new())));
        assert_eq!(afar.gained().ok(), nothing(), "no follow");
        assert_eq!(afar.gained().ok(), Some(None), "not before its time");
        for twice in [20, 40, 60] {
            afar.next = Instant::now();
            assert!(afar.gained().is_err(), "no answer");
            assert_eq!(left(&afar), twice, "twice as long, up to a minute");
        }
        afar.next = Instant::now();
        assert_eq!(afar.gained().ok(), nothing(), "an answer");
        assert_eq!(left(&afar), 10, "as often as it was");
        // A talk to be read anew is asked for at the same pace.
        afar.next = Instant::now();
        assert!(afar.gained().is_err(), "not read anew");
        assert_eq!(left(&afar), 20, "twice as long");
        assert_eq!(afar.gained().ok(), Some(None), "nor before its time");
        afar.next = Instant::now();
        let Ok(Some(Gained::Anew(anew))) = afar.gained() else {
            panic!("the talk is read anew once the node answers");
        };
        assert_eq!(held(&anew), ("e1".to_owned(), Before::Nothing), "anew");
        assert_eq!(node.asked().len(), 9, "each ask answered, and no other");
    }

    #[test]
    fn a_far_talk_whose_log_rolled_over_lacks_the_talk_before_it() {
        let carried = entry(&after(None, "e1"));
        // A reader from before it kept the entry the log before had
        // come to says a record that names the log alone.
        let mut record = rolled("r1", "/logs/2026-12-09T10-00-00-000Z_s0.jsonl");
        let named = record["data"]
            .as_object_mut()
            .and_then(|data| data.remove("parentLeaf"));
        assert!(named.is_some(), "the stand-in's record names an entry");
        let record = entry(&record);
        let newest = entry(&after(Some("e1"), "e2"));
        let answers = vec![
            answer(&[newest, caught("e2", true)]),
            answer(&[carried, record, caught("e1", false)]),
        ];
        let node = Node::of("talk-afar-rolled", answers);
        let (mut afar, newest) = read(&node).expect("the node says the talk");
        assert_eq!(held(&newest), ("e2".to_owned(), Before::More), "newest");
        let first = afar.earlier().expect("the log's first");
        let lacking = ("e1".to_owned(), Before::Missing);
        assert_eq!(held(&first), lacking, "the log before is not said");
    }

    #[test]
    fn a_far_talk_is_said_on_a_thread_of_its_own_as_one_here_is() {
        let answers = vec![answer(&[entry(&typed("e1", "One")), caught("e1", false)])];
        let node = Node::of("talk-afar-thread", answers);
        let read = |socket| {
            let (says, said) = mpsc::channel();
            let heard = move |said| says.send(said).expect("the case hears its talk");
            (Talk::afar(socket, "s1".to_owned(), heard), said)
        };
        // No node is no session without a log: its words say so.
        let (_talk, said) = read(node.socket().with_file_name("no-node"));
        let absent = said.recv_timeout(WAITS.0).expect("the talk says a thing");
        let Said::Stopped(Why::Unread(why)) = absent else {
            panic!("a node that isn't there is said in words, not {absent:?}");
        };
        assert!(why.contains("couldn't be asked"), "why: {why}");
        let (_talk, said) = read(node.socket());
        let newest = said.recv_timeout(WAITS.0).expect("the talk says a thing");
        let Said::Newest(newest) = newest else {
            panic!("its newest is said first, not {newest:?}");
        };
        assert_eq!(held(&newest), ("e1".to_owned(), Before::Nothing), "newest");
    }
}
