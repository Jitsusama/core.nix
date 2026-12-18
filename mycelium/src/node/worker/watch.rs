//! A watch a worker's session keeps of the messages within its reach:
//! what goes to a group it hears and asked for, and the end of a hold
//! the machine's group said, each judged by what the session holds as
//! the message comes. And the watch a program of a declared account
//! keeps of what answers the lines said under its label
//! ([`Answered`]).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::io::BufReader;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::{Shared, WATCH_PATIENCE, write};
use super::message::id_parts;
use super::{Heard, Holding, Holdings, Reply, SINCE_AT_MOST, Said};
use crate::group::{Group, Pattern};
use crate::mesh;
use crate::record::Message;
use crate::state::{Sent, Wordless};
use crate::stimuli::speaks_as_node;
use crate::store::Store;
use crate::wire::Event;

/// How often the node's log says a watch left as its first state was
/// read. A worker opens as many watches as it likes, so what it can
/// have written there is bounded by time, not by how many it leaves.
const LEFT_SAID_EVERY: Duration = Duration::from_secs(60);

/// When a node's log last said a watch left as its first state was
/// read, how many have left so since, unsaid, and the session of the
/// last of them.
#[derive(Debug, Default)]
pub(super) struct Left {
    said: Option<tokio::time::Instant>,
    unsaid: u64,
    last: String,
}

/// What the log says of one watch that left as its first state was
/// read.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Leaving {
    /// It is said: none waits to be counted, and none was said within
    /// [`LEFT_SAID_EVERY`].
    Said,
    /// It isn't, and is the first to go unsaid since the last one
    /// said: those unsaid are said together once this long is over
    /// ([`Left::over`]), so a burst that ends is counted in the log
    /// without another watch leaving.
    Later(Duration),
    /// It isn't, and is counted with those said together.
    Counted,
}

impl Left {
    /// What is said of one for `session` that left at `now`. It is
    /// said where none was within [`LEFT_SAID_EVERY`] and none waits
    /// to be counted, and then counts as said; one that isn't said is
    /// counted, and is the last of those unsaid. So one that leaves as
    /// the minute ends, ahead of the count ([`Left::over`]), is counted
    /// with those waiting and named as their last, where it would else
    /// take their count onto a line of its own that named none of them.
    pub(super) fn says(&mut self, now: tokio::time::Instant, session: &str) -> Leaving {
        let since = self.said.map(|said| now.saturating_duration_since(said));
        let lately = since.filter(|since| *since < LEFT_SAID_EVERY);
        if self.unsaid == 0 && lately.is_none() {
            self.said = Some(now);
            return Leaving::Said;
        }
        self.unsaid += 1;
        session.clone_into(&mut self.last);
        match lately {
            Some(since) if self.unsaid == 1 => {
                Leaving::Later(LEFT_SAID_EVERY.saturating_sub(since))
            }
            _ => Leaving::Counted,
        }
    }

    /// How many left unsaid and the session of the last of them,
    /// where [`LEFT_SAID_EVERY`] is over at `now` since the last line
    /// said and any did. They then count as said at `now`, so the next
    /// line is paced from theirs.
    pub(super) fn over(&mut self, now: tokio::time::Instant) -> Option<(u64, String)> {
        let lately = |said| now.saturating_duration_since(said) < LEFT_SAID_EVERY;
        if self.unsaid == 0 || self.said.is_some_and(lately) {
            return None;
        }
        self.said = Some(now);
        let last = std::mem::take(&mut self.last);
        Some((std::mem::take(&mut self.unsaid), last))
    }
}

/// Says in the log that the watch for `session` left as its first
/// state was read, `seconds` in: once [`LEFT_SAID_EVERY`] a node,
/// whatever the sessions, and those that went unsaid by their count
/// and the session of the last to leave, once that long is over, so
/// a minute in which any went unsaid names one of them. The count is
/// said by a task of its own, so a node that stops inside that minute
/// says the first to leave and no count.
fn say_left(holdings: &Holdings, session: &str, seconds: u64) {
    match holdings.watch_left(session) {
        Leaving::Said => said!(
            "a worker's watch for {session} left as its first state was read, {seconds} \
             seconds in"
        ),
        Leaving::Later(over) => {
            let holdings = holdings.clone();
            tokio::spawn(async move {
                tokio::time::sleep(over).await;
                if let Some((unsaid, last)) = holdings.watches_left_unsaid() {
                    said!(
                        "{unsaid} more of this node's workers' watches left as their first \
                         state was read in the minute now over, the last for {last}"
                    );
                }
            });
        }
        Leaving::Counted => {}
    }
}

/// A watch of the messages within a worker's session's reach.
#[derive(Clone)]
pub(super) struct Watch {
    pub(super) holding: Holding,
    /// Its process's number, and when that process started.
    pub(super) client: (i32, Option<u64>),
    pub(super) groups: Option<Pattern>,
    pub(super) since: Option<String>,
}

impl Watch {
    /// Sends the latest `recent` messages within its reach, after its
    /// marker if it names one, then each new one, until the client says
    /// anything more, hangs up or falls behind, or the session is no
    /// longer present through its process.
    pub(super) async fn keep<S: Store>(
        mut self,
        shared: &Shared<S>,
        holdings: &Holdings,
        recent: usize,
        mut lines: tokio::io::Lines<BufReader<OwnedReadHalf>>,
        mut writing: OwnedWriteHalf,
    ) {
        let watching: Reply = Ok(Said::Watching);
        if write(&mut writing, &watching).await.is_err() {
            return;
        }
        // The latest of what the session may hear, not of what the
        // node holds for anyone: cut the other way round, a word sent
        // the session while no watch stood was lost once more than
        // `recent` had since gone to others. Every message is taken
        // shared while the node is locked, as the node holds it,
        // without its words, none where none are asked
        // for, and walked once it is let go, where an end of a hold
        // can be judged by the message it answers. The walk reads a
        // file for each message it sends, a thousand for a watch
        // opened again from a marker, so it is run off the node's one
        // thread, which answers everyone else meanwhile: what the
        // node says of new messages waits in the watch's backlog. A
        // client that says anything more or hangs up meanwhile ends
        // the watch as it does later, and the walk it left reads no
        // file after the one it is in. The log says so once a minute,
        // however many leave ([`Left`]). It is still sent the sessions,
        // of which it says nothing: each thing it is sent is when it
        // asks whether its session is held yet, so one whose session
        // left ends at the next change of any session.
        let mut held = Vec::new();
        let (id, mut events) = shared.watch_from(Some(&Pattern::everything()), false, |state| {
            if recent > 0 {
                held = state.shared_messages();
            }
            Vec::new()
        });
        let first = if held.is_empty() {
            Vec::new()
        } else {
            let (watch, store) = (self.clone(), shared.store.clone());
            let left = Arc::new(AtomicBool::new(false));
            let leaving = Arc::clone(&left);
            let read = move |id: &str| {
                let stays = !leaving.load(Ordering::Relaxed);
                stays.then(|| handed(&store, id)).flatten()
            };
            let began = Instant::now();
            let walked = tokio::select! {
                walked = tokio::task::spawn_blocking(move || watch.first(&held, recent, read)) => {
                    walked.ok()
                }
                _ = lines.next_line() => {
                    left.store(true, Ordering::Relaxed);
                    say_left(holdings, &self.holding.session, began.elapsed().as_secs());
                    None
                }
            };
            let Some(first) = walked else {
                shared.unwatch(id);
                return;
            };
            first
        };
        let mut first = Some(Heard::MessagesChanged { messages: first });
        loop {
            tokio::select! {
                event = events.recv() => {
                    let Some(event) = event else { break };
                    // Judged by what the session holds now, so a group it
                    // joined since the watch began is heard.
                    let Some(holding) = holdings.held_by(self.client, &self.holding.session) else {
                        break;
                    };
                    self.holding = holding;
                    // The first messages the node says are the none
                    // taken above: what was walked stands for them,
                    // each read already.
                    let walked = match event {
                        Event::MessagesChanged { .. } => first.take(),
                        _ => None,
                    };
                    let read = |id: &str| handed(&shared.store, id);
                    let Some(heard) = walked.or_else(|| self.heard(&event, read)) else {
                        continue;
                    };
                    let written =
                        tokio::time::timeout(WATCH_PATIENCE, write(&mut writing, &heard)).await;
                    if !matches!(written, Ok(Ok(()))) {
                        break;
                    }
                }
                // Anything it sends, or its hanging up, ends the watch.
                _ = lines.next_line() => break,
            }
        }
        shared.unwatch(id);
    }

    /// The messages its first state is made of, each as `file` reads
    /// it, among `held`, every message the node holds in the order
    /// they were sent, each without its words: the latest `recent` after its marker that
    /// reach it, oldest first, and among them each end of a hold it
    /// hears only by the hold it ends ([`Self::answers`]), as `file`
    /// reads the message that answers: uncounted, so it takes the
    /// place of no word the session is sent, and none between others
    /// counts for anything. One whose file is gone counts and is left
    /// out. Judging one and sending one each read a file, so this is
    /// asked once the node is let go, off its thread. It walks from
    /// the newest and stops once it has enough.
    fn first(
        &self,
        held: &[Arc<Wordless>],
        recent: usize,
        file: impl Fn(&str) -> Option<Value>,
    ) -> Vec<Value> {
        let mut reached = 0;
        let mut first = Vec::new();
        for message in held.iter().rev() {
            let message: &Wordless = message;
            if reached == recent {
                break;
            }
            if !self.after(message) {
                continue;
            }
            if self.reaches(message) {
                reached += 1;
            } else if !self.answers(message, &file) {
                continue;
            }
            first.extend(file(&message.id));
        }
        first.reverse();
        first
    }

    /// What the watch hears of `event`, each message as `file` reads it:
    /// nothing of sessions, nor of a message beyond its reach.
    fn heard(&self, event: &Event, file: impl Fn(&str) -> Option<Value>) -> Option<Heard> {
        let hears = |message: &Message| self.reaches(message) || self.answers(message, &file);
        match event {
            Event::MessagesChanged { messages } => Some(Heard::MessagesChanged {
                messages: messages
                    .iter()
                    .filter(|message| self.after(*message) && hears(message))
                    .filter_map(|message| file(&message.id))
                    .collect(),
            }),
            Event::Message { message } if hears(message) => {
                file(&message.id).map(|message| Heard::Message { message })
            }
            _ => None,
        }
    }

    /// Whether `message` goes to a group the session hears
    /// ([`Holding::hears`]), and that the watch asked for, if it asked.
    pub(super) fn reaches(&self, message: &impl Sent) -> bool {
        (message.groups().iter()).any(|group| self.holding.hears(group) && self.asked(group))
    }

    /// Whether the watch asked for `group`, or for none.
    fn asked(&self, group: &Group) -> bool {
        (self.groups.as_ref()).is_none_or(|groups| groups.matches(group))
    }

    /// Whether `message` ends a hold the machine's group said, as
    /// `file` reads the message it answers, wherever the answer goes,
    /// and the watch asked for the machine's group or for none: a
    /// session that heard the hold hears its end. Any other answer to
    /// what the machine's group said is heard only where it goes, so
    /// a reply between two other sessions stays theirs, and only the
    /// end of a hold costs a read of the message it answers.
    fn answers(&self, message: &impl Sent, file: impl Fn(&str) -> Option<Value>) -> bool {
        if !message.ends_hold() {
            return false;
        }
        (message.re())
            .and_then(file)
            .and_then(|answered| mesh::message(&answered))
            .is_some_and(|answered| {
                (answered.groups.iter())
                    .any(|group| mesh::machine_wide(&mesh::target_for(group)) && self.asked(group))
            })
    }

    /// Whether `message` comes after the watch's marker ([`after`]).
    pub(super) fn after(&self, message: &impl Sent) -> bool {
        after(self.since.as_deref(), message.id())
    }
}

/// The message `id` as `store` holds it and this node hands it to
/// a session: saying its sender was proved only where the node
/// keeps that it was ([`crate::store::leaves::Marks::as_proved`]).
fn handed<S: Store>(store: &S, id: &str) -> Option<Value> {
    let body = store.message(id)?;
    Some(store.marks().as_proved(id, body))
}

/// Whether the message of the id `sent` comes after the marker
/// `since`, where a watch names one: a later time, or the same time
/// and a later id, so a marker the node doesn't hold starts from its
/// time.
fn after(since: Option<&str>, sent: &str) -> bool {
    let Some(since) = since else {
        return true;
    };
    let time = |id: &str| {
        id.split_once('-')
            .and_then(|(millis, _)| millis.parse::<i64>().ok())
    };
    (time(sent), sent) > (time(since), since)
}

/// A watch of what answers the lines this node said under a
/// program's label, kept by a program of the account the machine's
/// declaration gives that label.
///
/// Nobody answers to a node's name, so an answer is found by the
/// line it names in `re` alone, wherever it is sent: one whose `re`
/// is the id of a line this node said under the label. The id says
/// who said a line, so only an answer to a line of this machine's
/// node costs a read of that line, for its label.
pub(super) struct Answered {
    /// The label, one its account says under.
    pub(super) label: String,
    /// The message after which its first state begins.
    pub(super) since: Option<String>,
}

impl Answered {
    /// Sends the latest `recent` answers to the label's lines, after
    /// its marker if it names one, a thousand at most where it names
    /// a marker and no count, then each new one, until the client
    /// says anything more, hangs up or falls behind. The first are
    /// walked off the node's thread, as a session's are
    /// ([`Watch::keep`]).
    pub(super) async fn keep<S: Store>(
        self,
        shared: &Shared<S>,
        recent: Option<usize>,
        mut lines: tokio::io::Lines<BufReader<OwnedReadHalf>>,
        mut writing: OwnedWriteHalf,
    ) {
        let watching: Reply = Ok(Said::Watching);
        if write(&mut writing, &watching).await.is_err() {
            return;
        }
        let recent = recent.unwrap_or(self.since.as_ref().map_or(0, |_| SINCE_AT_MOST));
        let mut held = Vec::new();
        let (id, mut events) = shared.watch_from(Some(&Pattern::everything()), true, |state| {
            if recent > 0 {
                held = state.shared_messages();
            }
            Vec::new()
        });
        let (store, machine) = (shared.store.clone(), shared.machine.clone());
        let watch = Arc::new(self);
        let walking = Arc::clone(&watch);
        let walked = tokio::task::spawn_blocking(move || {
            let file = |id: &str| handed(&store, id);
            let answers = held.iter().rev().filter(|message| {
                after(walking.since.as_deref(), &message.id)
                    && walking.hears(message.re.as_deref(), &machine, file)
            });
            let mut first: Vec<Value> = answers
                .take(recent)
                .filter_map(|message| file(&message.id))
                .collect();
            first.reverse();
            first
        });
        let mut first = walked
            .await
            .ok()
            .map(|messages| Heard::MessagesChanged { messages });
        let file = |id: &str| handed(&shared.store, id);
        let answers = |message: &Message| watch.hears(message.re.as_deref(), &shared.machine, file);
        loop {
            tokio::select! {
                event = events.recv() => {
                    // The first messages the node says are the none
                    // taken above: what was walked stands for them.
                    // Any it says whole after that are judged anew.
                    let heard = match event {
                        Some(Event::MessagesChanged { messages }) => first.take().or_else(|| {
                            let since = watch.since.as_deref();
                            let newer = messages
                                .iter()
                                .filter(|message| after(since, &message.id) && answers(message));
                            let messages = newer.filter_map(|message| file(&message.id));
                            Some(Heard::MessagesChanged {
                                messages: messages.collect(),
                            })
                        }),
                        Some(Event::Message { message }) if answers(&message) => {
                            file(&message.id).map(|message| Heard::Message { message })
                        }
                        Some(_) => None,
                        None => break,
                    };
                    let Some(heard) = heard else { continue };
                    let written =
                        tokio::time::timeout(WATCH_PATIENCE, write(&mut writing, &heard)).await;
                    if !matches!(written, Ok(Ok(()))) {
                        break;
                    }
                }
                // Anything it sends, or its hanging up, ends the watch.
                _ = lines.next_line() => break,
            }
        }
        shared.unwatch(id);
    }

    /// Whether a message that answers `re` answers a line `machine`'s
    /// node said under the label, as `file` reads that line: its id
    /// names that node as who said it, and the line as kept is that
    /// node's, under this label.
    fn hears(&self, re: Option<&str>, machine: &str, file: impl Fn(&str) -> Option<Value>) -> bool {
        let own = |from: &str| speaks_as_node(from, machine);
        let Some(re) = re else {
            return false;
        };
        id_parts(re).is_some_and(|(_, from, _)| own(from))
            && file(re).is_some_and(|answered| {
                let said = |key: &str| answered.get(key).and_then(Value::as_str);
                said("from").is_some_and(own) && said("program") == Some(self.label.as_str())
            })
    }
}
