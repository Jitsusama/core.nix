//! What a far talk gains, heard as it is written. A node was
//! asked every other second what a record had gained, and each
//! ask ran a reader on the machine that holds the log: what
//! showed it stood up to two seconds behind its session, and a
//! session at rest cost a reader at each look.
//!
//! So the node is asked to follow (mycelium's PROTOCOL.md, Entries,
//! `follow`): the same ask for what the record gained, with the
//! word beside it, on a connection that is kept. The node answers
//! it as any ask and then says each entry as the log gains it, and
//! `"Quiet"` each quarter of a minute in which it gains none, so a
//! node that says nothing for longer than that has stopped. What it
//! says is read a little at a time, for a quarter of a second
//! where nothing comes, which is as often as a log here is read.
//! A reader that follows may say among the entries the message
//! its session writes now, before the log holds it
//! (`talk::Writing`): that is no entry, and the last of it said
//! is kept until the talk's read takes it.
//!
//! A follow doesn't always stand. A node cuts one at a bound of
//! its own, as it does every follow made over a link at five
//! minutes and one whose session moved to another machine, and
//! says where to ask again: that is asked at once, where the
//! follow brought an entry or stood a quarter of a minute, so a
//! node that cuts each ask as it comes isn't asked over and over.
//! Every other end is a node that follows nothing now: one that
//! refuses, as it does past eight follows at once; one from before
//! the word, or with such a reader, which says the answer ended;
//! one that failed or went quiet. Each but the last says so, and
//! its word ends the follow, whether or not it hangs up after:
//! a node that kept the connection would else be heard for as
//! one that follows, and the talk stand still. The record is then
//! asked what it gained every other second as it was, and asked
//! to follow again after a minute, by which a node that was
//! started again or a follow that another gave up is found.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::newest::Wants;
use super::wire::{Asked, HELD, LINE, Wire, bytes};
use crate::node::waited::{line, waits_on};
use crate::record::talk::Writing;

/// How long a follow is waited on for the node to say anything,
/// each time it is heard: as long as a log here is left between
/// reads, so an ask of the talk waits no longer on either.
const BEAT: Duration = Duration::from_millis(250);

/// How long it is waited on once more for what the node says next,
/// having said a line: what is there already and no more.
const MOMENT: Duration = Duration::from_millis(1);

/// The most lines of a follow taken at one hearing, some four
/// mebibytes of a reader's where each is full.
const LINES: usize = 64;

/// How long a node that followed nothing is left before it is
/// asked to follow again.
const AGAIN: Duration = Duration::from_secs(60);

/// How long a follow that brought no entry must have stood for
/// what cut it to be asked again at once: the time a node sends a
/// follow nothing before it says so.
const STOOD: Duration = Duration::from_secs(15);

/// How long a follow the node answered must have gone on for it
/// to be said to stand: a node that follows nothing hangs up as
/// soon as it has answered.
const SETTLED: Duration = Duration::from_secs(1);

/// A far record's follow: the one that stands, where one does, and
/// when the node is next asked for one, where it gave none. The
/// one that stands is kept apart, so a record is no larger for
/// what only a whole one has.
#[derive(Default)]
pub(super) struct Follows {
    heard: Option<Box<Hearing>>,
    until: Option<Instant>,
    /// What a follow last said the session writes now, or that it
    /// writes that no more, until it is taken (`Afar::writing`).
    /// A follow that ended says nothing of it: what was said
    /// stands until its entry comes or a follow says otherwise.
    pub(super) writing: Option<Writing>,
}

/// An ask to follow that the node hasn't ended.
struct Hearing {
    node: BufReader<UnixStream>,
    /// What the reader printed after its last line break.
    held: Vec<u8>,
    /// Whether it brought an entry.
    gained: bool,
    asked: Instant,
    /// When the node last said a line, once it has said one.
    heard: Option<Instant>,
    /// What it said the session writes now, until that is kept.
    writing: Option<Writing>,
}

/// How a follow ended.
enum Ended {
    /// At a bound of the node's: it is asked again at once.
    Again,
    /// As one of a node that follows nothing now.
    Later,
}

impl Follows {
    /// Whether the node is asked to follow the record now.
    pub(super) fn asked(&self) -> bool {
        self.heard.is_some()
    }

    /// Whether the node has answered an ask to follow and gone on
    /// with it, which is said of the record once.
    pub(super) fn stands(&self) -> bool {
        let settled =
            |hearing: &Hearing| hearing.heard.is_some() && hearing.asked.elapsed() >= SETTLED;
        self.heard.as_deref().is_some_and(settled)
    }

    /// Hears what a follow of the record asked by `wire` says,
    /// asking for one first where none stands and it is time to:
    /// the entries the record gained. None where it isn't followed
    /// now.
    pub(super) fn hears(&mut self, wire: &mut Wire) -> Option<Vec<String>> {
        let mut hearing = match self.heard.take() {
            Some(hearing) => hearing,
            None => self.follow(wire)?,
        };
        let (gained, ended) = hearing.hears(wire);
        self.writing = hearing.writing.take().or(self.writing.take());
        self.heard = match ended {
            None => Some(hearing),
            Some(Ended::Again) => self.follow(wire),
            Some(Ended::Later) => {
                self.until = Some(Instant::now() + AGAIN);
                None
            }
        };
        Some(gained)
    }

    /// Asks the node to follow the record after the last entry
    /// read, where it is time to. A node that can't be asked is
    /// left as one that followed nothing: the ask for what the
    /// record gained is the one that says why.
    fn follow(&mut self, wire: &Wire) -> Option<Box<Hearing>> {
        let now = Instant::now();
        if self.until.is_some_and(|until| now < until) {
            return None;
        }
        let mut ask = wire.ask(&Wants::Gained);
        ask["Entries"]["follow"] = json!(true);
        let asked = UnixStream::connect(&wire.socket)
            .and_then(|mut node| writeln!(node, "{ask}").map(|()| node));
        self.until = asked.is_err().then_some(now + AGAIN);
        Some(Box::new(Hearing {
            node: BufReader::new(asked.ok()?),
            held: Vec::new(),
            gained: false,
            asked: now,
            heard: None,
            writing: None,
        }))
    }
}

impl Hearing {
    /// Takes the lines the node has said of a follow of the record
    /// asked by `wire`, waiting a beat for the first: the entries
    /// the record gained, and how the follow ended, where it did.
    fn hears(&mut self, wire: &mut Wire) -> (Vec<String>, Option<Ended>) {
        let (first, quiet) = wire.waits;
        let mut gained = Vec::new();
        let waits = std::iter::once(BEAT).chain(std::iter::repeat(MOMENT));
        for wait in waits.take(LINES) {
            // A line that has begun is waited on as any of the
            // node's is: read a part at a time, the part read when
            // a beat ran out would be lost, and the entry with it.
            if !came(&mut self.node, wait) {
                break;
            }
            let Ok(Some(said)) = line(&mut self.node, quiet, LINE) else {
                return (gained, Some(Ended::Later));
            };
            self.heard = Some(Instant::now());
            if let Err(ended) = self.heeds(wire, &said, &mut gained) {
                return (gained, Some(ended));
            }
        }
        // Its first line is waited on for longer, as any answer's.
        let silent = match self.heard {
            Some(heard) => heard.elapsed() > quiet,
            None => self.asked.elapsed() > first,
        };
        (gained, silent.then_some(Ended::Later))
    }

    /// Takes `said`, a line of the node's under a follow, adding
    /// the entries it tells to `gained`, or says how the follow
    /// ended.
    fn heeds(
        &mut self,
        wire: &mut Wire,
        said: &str,
        gained: &mut Vec<String>,
    ) -> Result<(), Ended> {
        let said: Value = serde_json::from_str(said).unwrap_or_default();
        if let Some(piece) = said["Out"].as_str() {
            // What is no piece leaves the next no line to be the
            // rest of: the record is asked for after the last
            // entry read whole.
            self.held.extend(bytes(piece).ok_or(Ended::Later)?);
            let (last, mut asked) = (wire.last.clone(), Asked::default());
            gained.extend(wire.takes(&mut self.held, &Wants::Gained, &mut asked));
            self.writing = asked.writing.or(self.writing.take());
            self.gained |= wire.last != last;
            return if self.held.len() > HELD {
                Err(Ended::Later)
            } else {
                Ok(())
            };
        }
        if said["Cut"].is_object() {
            let stood = self.gained || self.asked.elapsed() >= STOOD;
            return Err(if stood { Ended::Again } else { Ended::Later });
        }
        let over = said["Err"].is_string() || said["Failed"].is_string();
        if over || said.as_str() == Some("Ended") {
            return Err(Ended::Later);
        }
        // That it is reading, `"Quiet"`, and what a later node says
        // that isn't known.
        Ok(())
    }
}

/// Whether the node at `node` says anything `within` that long, a
/// byte or that it hung up. What it said is left to be read.
fn came(node: &mut BufReader<UnixStream>, within: Duration) -> bool {
    let bound = node.get_ref().set_read_timeout(Some(within));
    let read = bound.and_then(|()| node.fill_buf().map(|_| ()));
    !matches!(read, Err(why) if waits_on(why.kind()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::record::far::Afar;
    use crate::record::far::newest::NEWEST;
    use crate::record::far::newest::tests::answer;
    use crate::record::far::tests::{Node, PAUSE, entering, entry, out};
    use crate::record::talk::Gained;
    use crate::wrote::{replied, typed};

    /// A far talk as a case reads it, and the entries it has
    /// said, each by its id.
    struct Read {
        afar: Afar,
        held: Vec<String>,
    }

    impl Read {
        /// Reads once for what the talk gained, and says whether
        /// an entry came: none where the node gave no answer.
        fn more(&mut self) -> Option<bool> {
            let Ok(Some(Gained::Entries(gained))) = self.afar.gained() else {
                return None;
            };
            self.held
                .extend(gained.iter().map(|entry| entry.id.clone()));
            Some(!gained.is_empty())
        }

        fn followed(&self) -> bool {
            self.afar.follows.asked()
        }
    }

    /// The entries a case's record gains, each a line of a reader.
    fn lines() -> [String; 4] {
        [
            entry(&typed("e1", "One")),
            entry(&replied("e2", "Two")),
            entry(&typed("e3", "Three")),
            entry(&replied("e4", "Four")),
        ]
    }

    /// The talk of `s1` at `node`, its newest read, waiting on the
    /// node a minute for the first line of an answer and `quiet`
    /// for each after it, and asked as often as a case reads.
    fn read(node: &Node, quiet: Duration) -> Read {
        let waits = (Duration::from_secs(60), quiet);
        let read = Afar::within(&node.socket(), "s1", waits, Duration::ZERO);
        let (afar, newest) = read.expect("the node says the talk");
        let held = newest.entries.iter().map(|entry| entry.id.clone());
        let held = held.collect();
        Read { afar, held }
    }

    /// Reads `far` for what it gained until `done` says it has all
    /// a case waits for, forty times at the most, which is ten
    /// seconds of a follow that says nothing.
    fn until(far: &mut Read, done: impl Fn(&Read) -> bool) {
        for _ in 0..40 {
            if done(far) {
                return;
            }
            let _ = far.more();
        }
        panic!("it never came: it said {:?}", far.held);
    }

    /// An ask to follow after the entry `after`.
    fn follow(after: &str) -> Value {
        json!({"after": after, "follow": true})
    }

    /// The ask a record is first read by, for its newest.
    fn newest() -> Value {
        json!({"last": NEWEST, "lean": true})
    }

    /// Whether the node has said a line of the follow that stands,
    /// by which it has said what it was asked.
    fn answered(far: &Read) -> bool {
        let heard = |hearing: &Hearing| hearing.heard.is_some();
        far.afar.follows.heard.as_deref().is_some_and(heard)
    }

    const MINUTE: Duration = Duration::from_secs(60);

    #[test]
    fn what_a_record_gains_is_heard_on_one_ask_as_the_node_says_it() {
        let [one, two, three, _] = lines();
        let pause = || PAUSE.to_owned();
        let quiet = "\"Quiet\"".to_owned();
        // An entry goes over as many lines of the node's as hold it.
        let (start, end) = three.split_at(30);
        let followed = vec![
            entering(),
            out(&two),
            pause(),
            quiet,
            out(start),
            out(end),
            pause(),
            pause(),
        ];
        let node = Node::of("record-far-followed", vec![answer(&[one]), followed]);
        let mut far = read(&node, MINUTE);
        assert!(!far.followed(), "nothing is followed before it is asked");
        until(&mut far, |far| far.held.len() == 2);
        assert!(far.followed(), "the node goes on being heard");
        until(&mut far, |far| far.held.len() == 3);
        assert_eq!(far.held, ["e1", "e2", "e3"], "each entry, as it was said");
        let asked = [newest(), follow("e1")];
        assert_eq!(node.asked(), asked, "one ask for all it gained");
    }

    #[test]
    fn what_its_session_writes_now_is_heard_beside_the_entries_and_is_none_of_them() {
        let [one, two, ..] = lines();
        let line = |said: Value| format!("{said}\n");
        let at = "2026-12-18T19:02:37Z";
        let begun = line(json!({"type": "writing", "at": at, "text": "Tw"}));
        let more = line(json!({"type": "writing", "at": at, "text": "Two\nand"}));
        let gone = line(json!({"type": "writing", "at": at, "gone": true}));
        let pause = || PAUSE.to_owned();
        let followed = vec![
            entering(),
            out(&begun),
            out(&more),
            pause(),
            pause(),
            out(&format!("{gone}{two}")),
            pause(),
        ];
        let node = Node::of("record-far-writing", vec![answer(&[one]), followed]);
        let mut far = read(&node, MINUTE);
        assert_eq!(far.afar.writing(), None, "nothing is said before a follow");
        // The last said is what stands, however the lines came.
        let so_far = Some(Writing::SoFar("Two\nand".to_owned()));
        until(&mut far, |far| far.afar.follows.writing == so_far);
        assert_eq!(far.afar.writing(), so_far, "the message so far");
        assert_eq!(far.afar.writing(), None, "said the once");
        assert_eq!(far.held, ["e1"], "and no entry: {:?}", far.held);
        until(&mut far, |far| far.held.len() == 2);
        assert_eq!(far.afar.writing(), Some(Writing::Gone), "written no more");
        assert_eq!(far.held, ["e1", "e2"], "its entry, and no other");
    }

    #[test]
    fn a_follow_stands_once_the_node_has_answered_it_and_gone_on_a_second() {
        let [one, ..] = lines();
        // A node a beat longer in answering than it is heard for.
        let followed = vec![PAUSE.to_owned(), entering(), PAUSE.to_owned()];
        let node = Node::of("record-far-stands", vec![answer(&[one]), followed]);
        let mut far = read(&node, MINUTE);
        let follows = |far: &Read| (far.afar.follows.stands(), far.afar.followed());
        assert_eq!(follows(&far), (false, Some(false)), "none asked for yet");
        let asked = |far: &mut Read, at: Option<Instant>| {
            let hearing = far.afar.follows.heard.as_mut().expect("a follow stands");
            hearing.asked = at.expect("a clock that has run so long");
        };
        assert_eq!(far.more(), Some(false), "it is asked to follow");
        asked(&mut far, Instant::now().checked_sub(SETTLED));
        assert_eq!(follows(&far), (false, None), "one the node hasn't answered");
        until(&mut far, answered);
        // A node that follows nothing has answered too, and hangs
        // up only a moment after.
        asked(&mut far, Some(Instant::now()));
        assert_eq!(follows(&far), (false, None), "one answered this moment");
        asked(&mut far, Instant::now().checked_sub(SETTLED));
        assert_eq!(follows(&far), (true, Some(true)), "one gone on a second");
    }

    #[test]
    fn a_node_that_follows_nothing_is_asked_as_it_was_and_to_follow_only_later() {
        let [one, two, three, _] = lines();
        let answers = vec![
            answer(&[one]),
            // A node from before the word says what was gained, and
            // that the answer ended.
            answer(&[two]),
            answer(&[three]),
            answer(&[]),
            answer(&[]),
        ];
        let node = Node::of("record-far-unfollowed", answers);
        let mut far = read(&node, MINUTE);
        until(&mut far, |far| far.held.len() == 2 && !far.followed());
        assert_eq!(far.more(), Some(true), "an entry gained, asked for");
        assert_eq!(far.more(), Some(false), "nothing gained");
        // The minute it is left for has gone.
        far.afar.follows.until = Some(Instant::now());
        until(&mut far, |far| {
            far.afar.follows.until > Some(Instant::now())
        });
        let asked = [
            newest(),
            follow("e1"),
            json!({"after": "e2"}),
            json!({"after": "e3"}),
            follow("e3"),
        ];
        assert_eq!(node.asked(), asked, "what each ask was for");
    }

    #[test]
    fn a_follow_the_node_cuts_is_asked_again_at_once_where_it_stood_and_later_where_not() {
        let [one, two, ..] = lines();
        let cut = |after: &str| json!({"Cut": {"after": after, "why": "ask again"}}).to_string();
        let answers = vec![
            answer(&[one]),
            // One that brought an entry, and one that brought none.
            vec![entering(), out(&two), cut("e2")],
            vec![entering(), cut("e2")],
            answer(&[]),
            // One that brought none and stood.
            vec![entering(), PAUSE.to_owned(), cut("e2")],
            vec![entering(), PAUSE.to_owned()],
        ];
        let node = Node::of("record-far-follow-cut", answers);
        let mut far = read(&node, MINUTE);
        until(&mut far, |far| far.afar.follows.until.is_some());
        assert_eq!(far.more(), Some(false), "asked what it gained");
        let asked = [newest(), follow("e1"), follow("e2"), json!({"after": "e2"})];
        assert_eq!(node.asked(), asked, "again at once only after an entry");
        far.afar.follows.until = None;
        assert_eq!(far.more(), Some(false), "it is asked to follow");
        let long = Instant::now().checked_sub(STOOD);
        let hearing = far.afar.follows.heard.as_mut();
        let hearing = hearing.expect("a follow stands");
        hearing.asked = long.expect("a clock that has run so long");
        let anew = |hearing: &Hearing| Some(hearing.asked) > long;
        until(&mut far, |far| {
            answered(far) && far.afar.follows.heard.as_deref().is_some_and(anew)
        });
        assert_eq!(node.asked(), [follow("e2"), follow("e2")], "again at once");
    }

    #[test]
    fn a_follow_the_node_refuses_or_goes_quiet_on_is_let_go_and_the_record_asked() {
        let [one, two, three, four] = lines();
        let refused = "8 asks to follow a session's entries are being answered here already";
        let answers = vec![
            answer(&[one]),
            vec![json!({ "Err": refused }).to_string()],
            answer(&[two]),
            // A node waited on for its first line longer than for
            // each after it, which then says none for longer than
            // that, and one more that is never heard.
            vec![
                PAUSE.to_owned(),
                entering(),
                out(&three),
                PAUSE.to_owned(),
                PAUSE.to_owned(),
                out(&four),
            ],
            answer(&[]),
        ];
        let node = Node::of("record-far-follow-refused", answers);
        let mut far = read(&node, Duration::from_millis(100));
        until(&mut far, |far| far.held.len() == 2);
        far.afar.follows.until = None;
        until(&mut far, |far| far.afar.follows.until.is_some());
        assert_eq!(far.more(), Some(false), "asked what it gained");
        let held = ["e1", "e2", "e3"];
        assert_eq!(far.held, held, "a node let go is heard no more");
        let asked = [
            newest(),
            follow("e1"),
            json!({"after": "e1"}),
            follow("e2"),
            json!({"after": "e3"}),
        ];
        assert_eq!(node.asked(), asked, "what each ask was for");
    }

    #[test]
    fn a_follow_the_node_ends_by_its_word_is_let_go_though_the_node_holds_on() {
        let [one, ..] = lines();
        let ends = [
            vec![json!({"Err": "no session of that name"}).to_string()],
            vec![entering(), "\"Ended\"".to_owned()],
            vec![
                entering(),
                json!({"Failed": "the reader ended"}).to_string(),
            ],
        ];
        for (which, mut said) in ends.into_iter().enumerate() {
            // A node that keeps the connection three seconds more.
            said.extend(std::iter::repeat_n(PAUSE.to_owned(), 10));
            let test = format!("record-far-follow-over-{which}");
            let node = Node::of(&test, vec![answer(std::slice::from_ref(&one)), said]);
            let mut far = read(&node, MINUTE);
            assert_eq!(far.more(), Some(false), "it is asked to follow");
            // Its word may come a moment after its first line.
            for _ in 0..2 {
                if far.followed() {
                    let _ = far.more();
                }
            }
            assert!(!far.followed(), "a follow the node ended: {which}");
            let later = far.afar.follows.until.is_some();
            assert!(later, "asked again later: {which}");
        }
    }

    #[test]
    fn a_follow_that_says_what_is_no_piece_is_let_go_with_nothing_after_it_taken() {
        let [one, two, ..] = lines();
        let odd = json!({"Out": "no base64!"}).to_string();
        let followed = vec![entering(), odd, out(&two), PAUSE.to_owned()];
        let node = Node::of("record-far-follow-odd", vec![answer(&[one]), followed]);
        let mut far = read(&node, MINUTE);
        until(&mut far, |far| far.afar.follows.until.is_some());
        assert_eq!(far.held, ["e1"], "what came after");
    }
}
