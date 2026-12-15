//! Why Let Them Start wasn't done, in words short enough for the
//! launcher's foot. The shell says a refusal from its `said`
//! (`ReadyRows.js`'s `refusal`) and "couldn't" of one that has none,
//! which told Joel nothing of a stop that still stood. So each cause
//! the daemon can tell says words of its own, Starts Stopped's
//! (`agents:starts-stopped`), beside the reason it journals: no node
//! on this machine, an ask that wasn't the launcher's or whose asker
//! couldn't be told, a node that answered nothing in time or couldn't
//! be reached, a node that refused, and an answer that couldn't be
//! read. A node's refusal is
//! its own sentence, so which it is is read from how the node words
//! it (`mycelium/src/node/asker/persons.rs` and its `starts_asked`):
//! one worded otherwise says only that the node refused, and a cause
//! the vocabulary holds no words for serves no `said`, when the shell
//! says "couldn't" as before.

use serde_json::{Value, json};

use crate::said::Said;

/// How the node ends each refusal of what only Joel's own login does,
/// whoever asked.
const PERSONS: &str = "only the person's own login does";

/// How the node begins a refusal where it couldn't judge who asked.
const UNTOLD: &str = "who asks couldn't be told";

/// How the node begins a refusal where its record of the stop couldn't
/// be written.
const UNCHANGED: &str = "the starts' stop couldn't be changed";

/// Why agents' starts weren't let start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause<'a> {
    /// This machine runs no node to ask.
    NoNode,
    /// Something other than the launcher asked.
    Outside,
    /// Who asked couldn't be told, as while the user's manager is
    /// asked nothing: it may have been the launcher, so the words for
    /// an ask from outside would tell Joel to press what he pressed.
    Untold,
    /// The node answered nothing: it fell silent past its time or hung
    /// up, so it may have let them start.
    Silent,
    /// The node couldn't be reached.
    Unreached,
    /// The node refused, in these words of its own.
    Node(&'a str),
    /// The node answered what can't be read, so it may have let them
    /// start.
    Unread,
}

impl Cause<'_> {
    /// The key of Starts Stopped's words that say this cause.
    fn key(self) -> &'static str {
        match self {
            Self::NoNode => "noNode",
            Self::Outside => "outside",
            Self::Untold => "untold",
            Self::Silent => "unanswered",
            Self::Unreached => "unreached",
            Self::Node(words) if words.contains(PERSONS) || words.starts_with(UNTOLD) => "notYours",
            Self::Node(words) if words.starts_with(UNCHANGED) => "unchanged",
            Self::Node(_) => "refused",
            Self::Unread => "unread",
        }
    }

    /// The words that say this cause in the launcher's foot, as `said`
    /// holds Starts Stopped's; "" where it holds none.
    #[must_use]
    pub fn words(self, said: &Said) -> &str {
        said.word(self.key())
    }

    /// Whether the node may have let them start for all this cause
    /// says: it answered nothing, or what can't be read. Of any other
    /// the stop stands.
    #[must_use]
    pub fn may_have_started(self) -> bool {
        matches!(self, Self::Silent | Self::Unread)
    }

    /// The answer that refuses the act for this cause: `why` is its
    /// `message`, and `said` holds Starts Stopped's words. A cause
    /// that may have done the act is coded as its own, never as starts
    /// that weren't let start.
    #[must_use]
    pub fn refusal(self, why: &str, said: &Said) -> Value {
        let code = match self {
            Self::Silent => "unanswered",
            Self::Unread => "unread",
            _ => "unstarted",
        };
        let mut error = json!({"code": code, "message": why});
        let words = self.words(said);
        if !words.is_empty() {
            error["said"] = json!(words);
        }
        json!({"error": error})
    }

    /// The same, its reason `why` journalled first: as starts that
    /// weren't let start, or, of a cause the node may have let them
    /// start for all it says, as starts that may not have been.
    #[must_use]
    pub fn told(self, why: &str, said: &Said) -> Value {
        let stand = if self.may_have_started() {
            "may not have been"
        } else {
            "weren't"
        };
        eprintln!("agents: agents' starts {stand} let start: {why}");
        self.refusal(why, said)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Starts Stopped's words, as the launcher's vocabulary holds them.
    fn said() -> Said {
        Said::of_thing(crate::said::LAUNCHERS, "agents:starts-stopped").expect("its words")
    }

    #[test]
    fn each_cause_says_words_of_its_own_for_the_foot() {
        let said = said();
        let foot = |cause: Cause| {
            let refusal = cause.refusal("as journalled", &said);
            (
                refusal["error"]["said"].as_str().map(str::to_owned),
                refusal["error"]["code"].as_str().map(str::to_owned),
                refusal["error"]["message"].as_str().map(str::to_owned),
            )
        };
        let told = |words: &str, code: &str| {
            (
                Some(words.to_owned()),
                Some(code.to_owned()),
                Some("as journalled".to_owned()),
            )
        };
        assert_eq!(
            [
                foot(Cause::NoNode),
                foot(Cause::Untold),
                foot(Cause::Silent),
                foot(Cause::Unreached),
                foot(Cause::Node(
                    "nothing names the process that asks, so it can't stop, \
                    resume or list agents' starts: only the person's own login does"
                )),
                foot(Cause::Node(
                    "the starts' stop couldn't be changed: read-only file system"
                )),
                foot(Cause::Node("a reason the node has never given before")),
                foot(Cause::Unread),
            ],
            [
                told("this machine runs no node", "unstarted"),
                told(
                    "this press couldn't be proved yours, so the stop stands",
                    "unstarted"
                ),
                told(
                    "the node didn't answer in time, so they may start already",
                    "unanswered"
                ),
                told(
                    "the node couldn't be reached, so the stop stands",
                    "unstarted"
                ),
                told(
                    "the node didn't take the ask as yours, so the stop stands",
                    "unstarted"
                ),
                told("the node couldn't lift the stop", "unstarted"),
                told("the node refused, so the stop stands", "unstarted"),
                told(
                    "the node's answer couldn't be read, so they may start already",
                    "unread"
                ),
            ],
            "each cause says its own words beside its message, and one that may have let \
             them start is coded as its own, never as starts that weren't let start"
        );
        assert_eq!(
            [
                Cause::NoNode,
                Cause::Outside,
                Cause::Untold,
                Cause::Silent,
                Cause::Unreached,
                Cause::Node("any"),
                Cause::Unread
            ]
            .map(Cause::may_have_started),
            [false, false, false, true, false, false, true],
            "only a node that answered nothing, or what can't be read, may have let them start"
        );
        assert!(
            foot(Cause::Outside)
                .0
                .is_some_and(|words| words.starts_with("agents start again only at your own word")),
            "an ask that wasn't the launcher's says who may let them start"
        );
    }

    #[test]
    fn a_nodes_refusal_is_told_by_how_the_node_words_it() {
        let does = "so it can't stop, resume or list agents' starts: only the person's own \
            login does";
        let key = |words: &str| Cause::Node(words).key();
        assert_eq!(
            [
                key(&format!(
                    "this asks from pi-agent.scope, an agent's, {does}"
                )),
                key(&format!("nothing names the process that asks, {does}")),
                key(&format!(
                    "nothing could be read of the process that asks, {does}"
                )),
                key("who asks couldn't be told: task 41 panicked"),
                key("the starts' stop couldn't be changed: permission denied"),
                key("the node is shutting down"),
                key(""),
            ],
            [
                "notYours",
                "notYours",
                "notYours",
                "notYours",
                "unchanged",
                "refused",
                "refused"
            ],
            "each refusal the node gives of Starts is read by its own words, and one worded \
             otherwise says only that the node refused"
        );
    }

    #[test]
    fn a_cause_the_vocabulary_has_no_words_for_serves_no_said() {
        let refusal = Cause::Unreached.refusal("the node couldn't be reached", &Said::default());
        assert_eq!(
            refusal,
            json!({"error": {"code": "unstarted", "message": "the node couldn't be reached"}}),
            "so the shell says it couldn't, as it did, and never an empty foot"
        );
    }
}
