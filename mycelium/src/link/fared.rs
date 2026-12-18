//! How each line fared on a link whose end runs apart from its node,
//! said to that node.
//!
//! On a machine another dialled, its end of that link runs in a
//! process of its own, as SSH starts it, and its node can read
//! nothing it notes of its far end. So the node took such a link as
//! one it can't see and told nobody of any line that might have left
//! over it: a session there never heard that its line was held back.
//! The end says to its node, over the node's socket, how each line
//! it judged fared ([`Fare`]): sent, there already, or held back.
//! The node takes the link as one of its own for a line on that
//! word alone, and reads nothing from a line the end said nothing
//! of.
//!
//! A word goes in a task of its own, one at a time, so a node slow
//! to answer holds back none of the link's frames: what is judged
//! meanwhile gathers, and goes in the next. A word the node doesn't
//! take is lost, save what it said was sent or there, which waits
//! for the next; of a line it said only as held back the node then
//! tells nobody, as before. The next waits [`SAID_AGAIN_AFTER`].
//! An end with nothing to say still says so each [`SAID_EVERY`], so
//! its node knows it stands, and says again then of each line it
//! still holds back, since the node counts a word only that long.
//!
//! While its node takes its word an end keeps no mark that it stands
//! apart ([`Store::mark_apart`]), since the node reads the word in
//! the mark's place. It marks as it begins, whenever a word isn't
//! taken, and as it leaves, when its last may not have been heard;
//! once a word is taken it puts back the mark it found, if the mark
//! is still its own. The log says once each way its node takes no
//! word, and once that it takes them again.
//!
//! One word must not come late: that a line this end said it held
//! back was sent since, or is there, since its node would tell the
//! sender meanwhile that no link sent it. So the end marks that it
//! stands apart before that frame goes, and keeps the mark until a
//! word that says so is taken; its node counts no word of a line
//! held back that is older than the mark. It marks so too, for
//! [`LOST_FOR`], where a bound made it drop such a word or forget
//! a line it said it held back.
//!
//! The same word bears what this end heard its far end say each
//! of that machine's sessions is stuck on ([`Fared::hears`]), which
//! the end keeps in a store its node reads nothing of: all of them
//! in each word, so the word of each minute says them again, which
//! is as long as its node keeps them for. A word goes at once, with
//! no line to name, as what was heard differs from what the node
//! last took.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::PathBuf;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::started::{ANSWERED_WITHIN, Unasked};
use super::{End, Housed};
use crate::store::{self, Store};
use crate::wire::{self, Fare, Reply, Request, Response};

/// How long an end with nothing new to say waits before it says so,
/// and before it says again of a line it still holds back.
const SAID_EVERY: Duration = super::KEEP_EVERY;

/// How long after a word its node didn't take an end waits before
/// its next, so a node that answers nothing is asked no oftener.
const SAID_AGAIN_AFTER: Duration = Duration::from_secs(10);

/// The most lines one word names; the rest go in the next.
const WORD_MOST: usize = 512;

/// The most lines that wait to be said, and the most held back whose
/// last saying is kept. Past them the oldest goes unsaid, which its
/// node tells nobody of.
const WAITING_MOST: usize = 4096;

/// How long an end that dropped at a bound what might take back a
/// line held back keeps its mark: longer than its node counts a word
/// of such a line.
const LOST_FOR: Duration = Duration::from_secs(3 * super::KEEP_EVERY.as_secs());

/// What the node answered a word: that it took it, or why not.
pub(super) type Answer = Result<(), Unasked>;

/// What an end apart from its node has to say to it of how its
/// lines fared with `machine`, and what it last heard back.
#[derive(Debug)]
pub(super) struct Fared {
    /// The node's socket.
    node: PathBuf,
    /// The link's far end.
    machine: String,
    /// How each line not yet said fared, by its id, the oldest
    /// first as their ids open with when they were sent.
    waiting: BTreeMap<String, Fare>,
    /// When each line held back was last put among those waiting.
    held: BTreeMap<String, Instant>,
    /// Whether a word is out, so no second one goes while it is.
    saying: bool,
    /// Whether the node took the last word answered.
    taken: bool,
    /// When the last word went.
    said: Option<Instant>,
    /// When the next may go, after one the node didn't take.
    again: Option<Instant>,
    /// The lines of the word that is out.
    out: Vec<(String, Fare)>,
    /// What the far end says each of its sessions is stuck on, as
    /// this end last read it; none while that is more than one word
    /// may say ([`wire::stuck_within`]), when a word says nothing of
    /// them.
    stuck: Option<wire::Stuck>,
    /// What the word that is out says of them.
    stuck_out: Option<wire::Stuck>,
    /// What the last word the node took said of them: none stuck
    /// until it takes one, which is what a node keeps of an end it
    /// took no word of, so an end that hears of none sends no word
    /// the sooner for it to a node that takes none.
    stuck_taken: Option<wire::Stuck>,
    /// Whether a line said as held back was sent or is there since,
    /// and no word that could say so is out or taken yet.
    unsaid: bool,
    /// When a bound last made this end drop what might take back a
    /// line held back, or forget one it said it held back.
    lost: Option<Instant>,
    /// Why the node took no word since it last took one, each kind
    /// told once.
    told: BTreeSet<Unasked>,
    /// The mark this end made that it stands apart, and the one it
    /// found as it made it.
    marked: Option<(i64, Option<i64>)>,
    /// Where each word's answer goes, for the link's loop.
    answers: mpsc::UnboundedSender<Answer>,
}

impl<S: Store> End<S> {
    /// Has this end say to its node how its lines fare, where it runs
    /// apart from it, and gives where the node's answers come out.
    /// No line leaves over a link with the machine that keeps copies
    /// ([`Self::lines_that_cross`]), so its end says nothing of how
    /// lines fare and marks nothing as standing apart: a node reads
    /// an end apart that says nothing of a line as a link the line
    /// may have left over, and would tell no sender that a line
    /// reached nobody for as long as that link stood.
    pub(super) fn fares(&mut self) -> Option<mpsc::UnboundedReceiver<Answer>> {
        let apart = self.housed == Housed::ApartFromItsNode && self.copies().is_none();
        let node = self.node.clone().filter(|_| apart)?;
        let (fared, heard) = Fared::new(node, self.other.clone());
        self.fared = Some(fared);
        Some(heard)
    }
}

/// Which of two words of one line says more: one sent is never
/// taken back, and one the far end holds is held back no more.
const fn weight(fare: Fare) -> u8 {
    match fare {
        Fare::Held => 0,
        Fare::There => 1,
        Fare::Sent => 2,
    }
}

impl Fared {
    /// Nothing to say yet to the node on `node` of the link with
    /// `machine`, and where the answers to its words come out.
    pub(super) fn new(node: PathBuf, machine: String) -> (Self, mpsc::UnboundedReceiver<Answer>) {
        let (answers, answered) = mpsc::unbounded_channel();
        let fared = Self {
            node,
            machine,
            waiting: BTreeMap::new(),
            held: BTreeMap::new(),
            saying: false,
            taken: false,
            said: None,
            again: None,
            out: Vec::new(),
            stuck: Some(wire::Stuck::new()),
            stuck_out: None,
            stuck_taken: Some(wire::Stuck::new()),
            unsaid: false,
            lost: None,
            told: BTreeSet::new(),
            marked: None,
            answers,
        };
        (fared, answered)
    }

    /// Notes how the line `id` fared, to go with the next word,
    /// unless its id says it was sent longer ago than a node notes
    /// of ([`store::NOTED_WITHIN`]) from `wall`, as a catch-up's
    /// are, or it is said as held back within half [`SAID_EVERY`].
    /// Whether the end must mark at once that it stands apart
    /// ([`Self::stand_apart`]): the line was said as held back and
    /// fared better since, or a bound made this forget what might
    /// say so.
    pub(super) fn note(&mut self, id: &str, fare: Fare, wall: i64) -> bool {
        let now = Instant::now();
        let near = |sent: i64| sent.abs_diff(wall) <= store::NOTED_WITHIN.unsigned_abs();
        if !store::folders::sent_at(id).is_some_and(near) {
            return false;
        }
        let mut marks = false;
        if fare == Fare::Held {
            let lately = |said: &Instant| now.duration_since(*said) < SAID_EVERY / 2;
            if self.held.get(id).is_some_and(lately) {
                return false;
            }
            if self.held.len() >= WAITING_MOST && !self.held.contains_key(id) {
                self.held.pop_first();
                self.lost = Some(now);
                marks = true;
            }
            self.held.insert(id.to_owned(), now);
        } else if self.held.remove(id).is_some() {
            self.unsaid = true;
            marks = true;
        }
        self.wait(id, fare, now) || marks
    }

    /// Keeps `said` as what the far end says each of its sessions
    /// is stuck on now, for each word from here on to bear whole.
    /// More than one word may say is borne by none, which the log
    /// says as it comes to be so: its node then lets go what it took
    /// before, and reads none of them stuck.
    pub(super) fn hears(&mut self, said: wire::Stuck) {
        let said = wire::stuck_within(said);
        if said.is_none() && self.stuck.is_some() {
            said!(
                "mycelium: {} says of its sessions stuck what one word to this machine's \
                 node can't hold, so the node is told of none until what it says fits a word",
                self.machine
            );
        }
        self.stuck = said;
    }

    /// Whether what the far end says of its sessions stuck differs
    /// from what the node last took of it.
    fn stuck_moved(&self) -> bool {
        self.stuck.is_some() && self.stuck != self.stuck_taken
    }

    /// Puts among what waits that the line `id` fared as `fare`,
    /// unless what waits of it says more, dropping the oldest at
    /// [`WAITING_MOST`]; whether what was dropped said more than
    /// that its line was held back, which may be what takes back a
    /// word the node counts.
    fn wait(&mut self, id: &str, fare: Fare, now: Instant) -> bool {
        match self.waiting.get_mut(id) {
            Some(waits) if weight(*waits) >= weight(fare) => {}
            Some(waits) => *waits = fare,
            None => {
                let full = self.waiting.len() >= WAITING_MOST;
                let dropped = full.then(|| self.waiting.pop_first()).flatten();
                self.waiting.insert(id.to_owned(), fare);
                if dropped.is_some_and(|(_, fared)| fared != Fare::Held) {
                    self.lost = Some(now);
                    return true;
                }
            }
        }
        false
    }

    /// Whether nothing this end knows could have its node count a
    /// word of a line held back that fared better since: none such
    /// waits unsaid, and no bound made it forget one lately.
    fn covered(&self) -> bool {
        !self.unsaid && self.lost.is_none_or(|lost| lost.elapsed() >= LOST_FOR)
    }

    /// Says what waits to the node, in a task of its own, unless a
    /// word is out already, one the node didn't take went within
    /// [`SAID_AGAIN_AFTER`], or nothing waits, the node took what
    /// is heard of the sessions stuck and the last went within
    /// [`SAID_EVERY`]; its answer comes out where
    /// [`Self::new`] said. The word says it was made at `wall`, the
    /// clock [`Self::answered`] marks by, so its node counts a line
    /// held back from then and not from when the word reached it.
    pub(super) fn say(&mut self, wall: i64) {
        let now = Instant::now();
        if self.saying || self.again.is_some_and(|again| now < again) {
            return;
        }
        let lately = |said: Instant| now.duration_since(said) < SAID_EVERY;
        if self.waiting.is_empty() && !self.stuck_moved() && self.said.is_some_and(lately) {
            return;
        }
        let mut lines = Vec::new();
        while lines.len() < WORD_MOST {
            let Some(line) = self.waiting.pop_first() else {
                break;
            };
            lines.push(line);
        }
        if self.waiting.is_empty() {
            self.unsaid = false;
        }
        self.out.clone_from(&lines);
        self.stuck_out.clone_from(&self.stuck);
        self.saying = true;
        self.said = Some(now);
        let node = self.node.clone();
        let word = wire::Fared {
            machine: self.machine.clone(),
            lines,
            made: Some(wall),
            stuck: self.stuck.clone(),
        };
        let answers = self.answers.clone();
        tokio::spawn(async move {
            // The link has ended once nothing hears this.
            let _ = answers.send(said(&node, word).await);
        });
    }

    /// Keeps what the node answered a word, at `wall`: one it took
    /// puts back the mark this end found as it marked that it stands
    /// apart, unless a mark must stand still ([`Self::covered`]),
    /// and one it didn't marks that it does, on `store`, and has
    /// what it said was sent or there wait for the next. The
    /// log says why the node took none, the first time it takes none
    /// that way since it last took one, and that it takes them again.
    pub(super) fn answered(&mut self, answer: Answer, store: &impl Store, wall: i64) {
        self.saying = false;
        self.taken = answer.is_ok();
        let out = std::mem::take(&mut self.out);
        let stuck_out = self.stuck_out.take();
        let machine = self.machine.clone();
        let marked = match answer {
            Ok(()) => {
                self.again = None;
                self.stuck_taken = stuck_out;
                if !std::mem::take(&mut self.told).is_empty() {
                    said!(
                        "mycelium: this machine's node takes the word of how lines fare with \
                         {machine} again, so it tells of those the link holds back"
                    );
                }
                if self.covered() {
                    self.unmark(store)
                } else {
                    Ok(())
                }
            }
            Err(why) => {
                let now = Instant::now();
                self.again = Some(now + SAID_AGAIN_AFTER);
                for (id, fare) in out {
                    if fare != Fare::Held {
                        self.wait(&id, fare, now);
                        self.unsaid = true;
                    }
                }
                if self.told.insert(why) {
                    said!(
                        "mycelium: this machine's node took no word of how lines fare with \
                         {machine}: {why}; it tells of none that may have left over this \
                         link until it takes one"
                    );
                }
                self.mark(store, wall)
            }
        };
        if let Err(error) = marked {
            said!(
                "mycelium: couldn't mark how the link with {machine} stands to its node: {error}"
            );
        }
    }

    /// Marks on `store`, at `wall`, that this end stands apart from
    /// its node, unless the node took its last word, no mark must
    /// stand still ([`Self::covered`]) and it isn't `leaving`: its
    /// last word as it leaves may not be heard.
    pub(super) fn stand_apart(
        &mut self,
        store: &impl Store,
        wall: i64,
        leaving: bool,
    ) -> io::Result<()> {
        if self.taken && !leaving && self.covered() {
            return Ok(());
        }
        self.mark(store, wall)
    }

    /// Marks on `store`, at `wall`, that this end stands apart from
    /// its node, keeping the mark it found for [`Self::unmark`].
    fn mark(&mut self, store: &impl Store, wall: i64) -> io::Result<()> {
        let found = store.apart_until();
        let before = match self.marked {
            // Marked already in this millisecond, the least a mark tells.
            Some((mine, _)) if found == Some(mine) && mine >= wall => return Ok(()),
            Some((mine, before)) if found == Some(mine) => before,
            _ => found,
        };
        store.mark_apart(wall)?;
        self.marked = Some((wall, before));
        Ok(())
    }

    /// Puts back on `store` the mark this end found as it marked
    /// that it stands apart, where the mark is still its own: one
    /// another link made since stands.
    fn unmark(&mut self, store: &impl Store) -> io::Result<()> {
        let Some((mine, before)) = self.marked.take() else {
            return Ok(());
        };
        if store.apart_until() == Some(mine) {
            store.mark_apart(before.unwrap_or(0))?;
        }
        Ok(())
    }
}

/// Says `word` to the node on `node`, and whether it took it, or
/// why not.
async fn said(node: &PathBuf, word: wire::Fared) -> Answer {
    let saying = async {
        let (reading, mut writing) = tokio::net::UnixStream::connect(node)
            .await
            .map_err(|_| Unasked::NoNode)?
            .into_split();
        let mut ask = serde_json::to_vec(&Request::Fared(word)).map_err(|_| Unasked::Failed)?;
        ask.push(b'\n');
        writing.write_all(&ask).await.map_err(|_| Unasked::NoNode)?;
        let line = BufReader::new(reading)
            .lines()
            .next_line()
            .await
            .map_err(|_| Unasked::NoNode)?
            .ok_or(Unasked::NoNode)?;
        match serde_json::from_str::<Reply>(&line) {
            Ok(Ok(Response::Noted)) => Ok(()),
            // What a node says of an ask it can't read.
            Ok(Err(why)) if why.starts_with("not a request") => Err(Unasked::Refused),
            _ => Err(Unasked::Failed),
        }
    };
    tokio::time::timeout(ANSWERED_WITHIN, saying)
        .await
        .unwrap_or(Err(Unasked::Unanswered))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines of the next word an end says to the node on
    /// `listener`, which takes it.
    async fn word(listener: &tokio::net::UnixListener) -> Vec<(String, Fare)> {
        let (stream, _) = tokio::time::timeout(ANSWERED_WITHIN, listener.accept())
            .await
            .expect("the end says a word")
            .expect("the node hears it");
        let (reading, mut writing) = stream.into_split();
        let line = BufReader::new(reading).lines().next_line().await;
        let line = line.expect("the word is read").expect("a word");
        let answer: Reply = Ok(Response::Noted);
        let mut answered = serde_json::to_vec(&answer).expect("an answer");
        answered.push(b'\n');
        writing
            .write_all(&answered)
            .await
            .expect("the node answers");
        let Ok(Request::Fared(word)) = serde_json::from_str(&line) else {
            panic!("no word of how lines fared: {line}");
        };
        word.lines
    }

    // KP0L6A's go on this change (4a9b518a), 6 December 2026: a hand
    // mutant that let the last thing noted of a line stand for it
    // lived, and so would one that let the first: no test noted a
    // line twice before a word went. What waits of a line is the
    // most said of it, so a line held back and sent since is said
    // as sent, and one sent is never said as held back after.
    #[tokio::test]
    async fn what_waits_of_a_line_is_the_most_that_was_noted_of_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&socket).expect("the node listens");
        let (mut fared, _answers) = Fared::new(socket, "skiff".to_owned());
        let wall = jiff::Timestamp::now().as_millisecond();
        let went = format!("{wall}-KES001-1-1");
        let stays = format!("{wall}-KES001-1-2");

        fared.note(&went, Fare::Held, wall);
        fared.note(&went, Fare::Sent, wall);
        fared.note(&stays, Fare::Sent, wall);
        fared.note(&stays, Fare::Held, wall);
        fared.say(wall);

        assert_eq!(
            word(&listener).await,
            vec![(went, Fare::Sent), (stays, Fare::Sent)],
            "each line is said as sent, whichever way round it was noted"
        );
    }

    // A hand mutant the same go let stand (25): with a line said as
    // held back noted so again whenever it was judged, no test
    // failed. A link judges what it holds back at each presence
    // that moves, so the same lines would go to the node over and
    // over; one said as held back is said so again only after half
    // a minute, a quarter of the time the node counts its word for.
    #[tokio::test]
    async fn a_line_said_as_held_back_is_not_said_so_again_at_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&socket).expect("the node listens");
        let (mut fared, mut answers) = Fared::new(socket, "skiff".to_owned());
        let store = store::memory::Memory::default();
        let wall = jiff::Timestamp::now().as_millisecond();
        let held = format!("{wall}-KES001-1-1");
        let other = format!("{wall}-KES001-1-2");

        fared.note(&held, Fare::Held, wall);
        fared.say(wall);
        assert_eq!(
            word(&listener).await,
            vec![(held.clone(), Fare::Held)],
            "the line is said as held back the once"
        );
        let answer = answers.recv().await.expect("the node's answer comes out");
        fared.answered(answer, &store, wall);

        fared.note(&held, Fare::Held, wall);
        fared.note(&other, Fare::Sent, wall);
        fared.say(wall);
        assert_eq!(
            word(&listener).await,
            vec![(other, Fare::Sent)],
            "judged as held back again at once, it is left out of the next word"
        );
    }
}
