//! Asking Slack for the reply a channel's notice was, where it was none
//! of the channel's posts: more of the channel's history, and each
//! thread last replied to near it (posted.rs says which, and which
//! reply). It's kept apart from the ask that tells a post from a reply,
//! so that looking for a reply never costs a post its answer. It rests
//! on a wait of its own, since a notice comes for each reply in a busy
//! thread and each is looked for with several asks, of a method that
//! ask never uses. It starts no ask once the notices daemon would have
//! stopped waiting for the answer. And an answer Slack refuses, in its
//! words or by not answering, is said in the journal once for each
//! reason: a search that can't work would else read as one that found
//! nothing.
//!
//! Known wrong: one ask slow to answer still runs its ten seconds, so
//! the notices daemon hears nothing in time and says this daemon isn't
//! answering, as it does of the first read of the channel.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::unreads::answered;
use crate::{Account, Refused, Rest, Slack, posted};

/// How long after a search began it asks Slack nothing more: the
/// notices daemon waits three seconds for the whole answer, the first
/// read of the channel among them, and one begun later than this would
/// be answered to nobody.
const WITHIN: Duration = Duration::from_millis(1500);

/// Slack as it's asked for the thread a reply is in.
#[derive(Default)]
pub(crate) struct Replies {
    /// The wait Slack asked of these asks.
    rest: Rest,
    /// Why Slack last couldn't be asked, as the journal said it, so it
    /// says each reason once and not at each notice while it lasts.
    why: Mutex<Option<String>>,
}

impl Replies {
    /// The reply the notice from `channel`, by its id, with these
    /// `words` at `at` was, where `history`, the channel's newest, holds
    /// no post it was; none where no thread read holds it.
    pub(crate) fn found(
        &self,
        origin: &str,
        account: &Account,
        channel: &str,
        history: &Value,
        words: &str,
        at: f64,
    ) -> Option<Value> {
        let slack = Slack::new(origin).resting(&self.rest);
        let began = Instant::now();
        let read = |method: &str, query: &[(&str, &str)]| {
            let said = if began.elapsed() > WITHIN {
                let late = "its notice no longer waits for it";
                Err(Refused::Unreachable(late.into()))
            } else {
                let said = slack.ask(account, method, query);
                said.and_then(|said| answered(&said).cloned())
            };
            self.heard(channel, method, said)
        };
        posted::found(history, channel, words, at, read)
    }

    /// What Slack said to an ask, or none where it refused, which the
    /// journal is told once for each reason. A channel is said by its
    /// id: its name is a word of Slack's, which the journal holds none
    /// of.
    fn heard(&self, channel: &str, method: &str, said: Result<Value, Refused>) -> Option<Value> {
        let why = said.as_ref().err().map(|why| format!("{method}: {why:?}"));
        let mut last = self.why.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(why) = why.as_ref().filter(|why| last.as_ref() != Some(*why)) {
            eprintln!("<4>couldn't look for a reply in {channel}, {why}");
        }
        *last = why;
        said.ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn what_slack_refuses_is_no_answer_and_what_it_answers_is_passed_on() {
        let replies = Replies::default();
        let refused = Err(Refused::Unreachable("thread_not_found".into()));
        let none = replies.heard("C3", "conversations.replies", refused);
        assert_eq!(none, None, "a refusal was an answer");
        let reason = replies.why.lock().expect("unpoisoned").clone();
        let said = r#"conversations.replies: Unreachable("thread_not_found")"#;
        assert_eq!(reason.as_deref(), Some(said), "the reason kept to say once");
        let answer = json!({"ok": true, "messages": []});
        let passed = replies.heard("C3", "conversations.replies", Ok(answer.clone()));
        assert_eq!(passed, Some(answer), "an answer wasn't passed on");
        let reason = replies.why.lock().expect("unpoisoned").clone();
        assert_eq!(reason, None, "a reason outlived its answer");
    }
}
