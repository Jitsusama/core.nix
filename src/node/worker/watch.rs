//! A watch a worker's session keeps of the messages within its reach:
//! what goes to a group it hears and asked for, and the end of a hold
//! the machine's group said, each judged by what the session holds as
//! the message comes.

use std::sync::Arc;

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

/// A watch of the messages within a worker's session's reach.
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
        // can be judged by the message it answers.
        let mut held = Vec::new();
        let (id, mut events) = shared.watch_from(Some(&Pattern::everything()), |state| {
            if recent > 0 {
                held = state.shared_messages();
            }
            Vec::new()
        });
        let first = self.first(&held, recent, |id| shared.store.message(id));
        drop(held);
        let mut first = Some(Event::MessagesChanged { messages: first });
        loop {
            tokio::select! {
                event = events.recv() => {
                    let Some(event) = event else { break };
                    // The first messages the node says are the none
                    // taken above: what was walked stands for them.
                    let event = match event {
                        Event::MessagesChanged { .. } => first.take().unwrap_or(event),
                        event => event,
                    };
                    // Judged by what the session holds now, so a group it
                    // joined since the watch began is heard.
                    let Some(holding) = holdings.held_by(self.pid, &self.holding.session) else {
                        break;
                    };
                    self.holding = holding;
                    let Some(heard) = self.heard(&event, |id| shared.store.message(id)) else {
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

    /// The messages its first state is made of, among `held`, every
    /// message the node holds in the order they were sent: the latest
    /// `recent` after its marker that reach it, oldest first, and
    /// among them each end of a hold it hears only by the hold it
    /// ends ([`Self::answers`]), as `file` reads the message that
    /// answers: uncounted, so it takes the place of no word the
    /// session is sent, and none between others counts for anything.
    /// Judging one reads a file, so this is asked once the node is
    /// let go. It walks from the newest and stops once it has enough,
    /// and not at all where none are asked for.
    fn first(
        &self,
        held: &[Arc<Message>],
        recent: usize,
        file: impl Fn(&str) -> Option<Value>,
    ) -> Vec<Message> {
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
            first.push(Message::clone(message));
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
