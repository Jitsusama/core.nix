//! A watch a worker's session keeps of the messages within its reach:
//! what goes to a group it hears and asked for, and the end of a hold
//! the machine's group said, each judged by what the session holds as
//! the message comes.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::io::BufReader;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::{Shared, WATCH_PATIENCE, write};
use super::{Heard, Holding, Holdings, Reply, Said};
use crate::group::{Group, Pattern};
use crate::mesh;
use crate::record::Message;
use crate::store::Store;
use crate::wire::Event;

/// How often the node's log says a watch left as its first state was
/// read. A worker opens as many watches as it likes, so what it can
/// have written there is bounded by time, not by how many it leaves.
const LEFT_SAID_EVERY: Duration = Duration::from_secs(60);

/// When a node's log last said a watch left as its first state was
/// read, and how many have left so since, unsaid.
#[derive(Debug, Default)]
pub(super) struct Left {
    said: Option<Instant>,
    unsaid: u64,
}

impl Left {
    /// Whether one that left at `now` is said: none was within
    /// [`LEFT_SAID_EVERY`]. It then counts as said, and the answer is
    /// how many went unsaid since the last one said; one that isn't
    /// said is counted for the next.
    pub(super) fn says(&mut self, now: Instant) -> Option<u64> {
        let lately = |said: Instant| now.saturating_duration_since(said) < LEFT_SAID_EVERY;
        if self.said.is_some_and(lately) {
            self.unsaid += 1;
            return None;
        }
        self.said = Some(now);
        Some(std::mem::take(&mut self.unsaid))
    }
}

/// A watch of the messages within a worker's session's reach.
#[derive(Clone)]
pub(super) struct Watch {
    pub(super) holding: Holding,
    pub(super) pid: i32,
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
        // shared while the node is locked, none where none are asked
        // for, and walked once it is let go, where an end of a hold
        // can be judged by the message it answers. The walk reads a
        // file for each message it sends, a thousand for a watch
        // opened again from a marker, so it is run off the node's one
        // thread, which answers everyone else meanwhile: what the
        // node says of new messages waits in the watch's backlog. A
        // client that says anything more or hangs up meanwhile ends
        // the watch as it does later, and the walk it left reads no
        // file after the one it is in. The log says so once a minute,
        // however many leave ([`Left`]).
        let mut held = Vec::new();
        let (id, mut events) = shared.watch_from(Some(&Pattern::everything()), |state| {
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
                stays.then(|| store.message(id)).flatten()
            };
            let began = Instant::now();
            let walked = tokio::select! {
                walked = tokio::task::spawn_blocking(move || watch.first(&held, recent, read)) => {
                    walked.ok()
                }
                _ = lines.next_line() => {
                    left.store(true, Ordering::Relaxed);
                    // Once a minute a node, with how many more left so
                    // since the last was said.
                    if let Some(unsaid) = holdings.watch_left() {
                        let more = match unsaid {
                            0 => String::new(),
                            unsaid => format!("; {unsaid} more left so since that was last said"),
                        };
                        said!(
                            "a worker's watch for {} left as its first state was read, {} \
                             seconds in{more}",
                            self.holding.session,
                            began.elapsed().as_secs()
                        );
                    }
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
                    let Some(holding) = holdings.held_by(self.pid, &self.holding.session) else {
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
                    let read = |id: &str| shared.store.message(id);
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
    /// they were sent: the latest `recent` after its marker that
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
        held: &[Arc<Message>],
        recent: usize,
        file: impl Fn(&str) -> Option<Value>,
    ) -> Vec<Value> {
        let mut reached = 0;
        let mut first = Vec::new();
        for message in held.iter().rev() {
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
                    .filter(|message| self.after(message) && hears(message))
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
    pub(super) fn reaches(&self, message: &Message) -> bool {
        (message.groups.iter()).any(|group| self.holding.hears(group) && self.asked(group))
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
    fn answers(&self, message: &Message, file: impl Fn(&str) -> Option<Value>) -> bool {
        if !message.ends_hold {
            return false;
        }
        (message.re.as_deref())
            .and_then(file)
            .and_then(|answered| mesh::message(&answered))
            .is_some_and(|answered| {
                (answered.groups.iter())
                    .any(|group| mesh::machine_wide(&mesh::target_for(group)) && self.asked(group))
            })
    }

    /// Whether `message` comes after the watch's marker: a later time, or
    /// the same time and a later id, so a marker the node doesn't hold
    /// starts from its time.
    pub(super) fn after(&self, message: &Message) -> bool {
        let Some(since) = &self.since else {
            return true;
        };
        let time = |id: &str| {
            id.split_once('-')
                .and_then(|(millis, _)| millis.parse::<i64>().ok())
        };
        (time(&message.id), message.id.as_str()) > (time(since), since.as_str())
    }
}
