//! What Joel himself said in a pi session log, each message with what the
//! agent had just done before it: the tools it ran and the ones that
//! failed. A message is his when he typed it into the session, or sent it
//! from outside its window (the talk line, the launcher's answer or a
//! steer), which pi opens with a bracketed line naming him; anything else
//! opening with a bracket, or as words.rs knows the harness's and the
//! mesh's text, is not his. What he had attached, the window he was
//! looking at, is kept apart from his words. It also says when the agent
//! answered him: a turn he opened, nobody else's message between, that ran
//! a tool and ended speaking, with when he opened it, which is how a
//! session's own cell takes up a pain he said to it.
//!
//! Long because whose turn an answer ends is decided by one reading of
//! the log's lines, and its tests walk each way a turn is crossed, errs,
//! retries or splits across runs beside it.

use crate::pi::iso_ms;
use crate::words::automated;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How many of the agent's last tools are kept as a message's context.
const TOOLS_KEPT: usize = 4;

/// How many of his own last messages a session keeps, to hear one said
/// again.
const EARLIER_KEPT: usize = 4;

/// How many answers a session keeps while no cell is known to take them.
const ANSWERS_KEPT: usize = 32;

/// The openings of a message pi delivered from outside its window, when
/// the one sending it was Joel.
const HIS_OPENINGS: [&str; 4] = [
    "[Joel ",
    "[The person is asking",
    "[The person answered",
    "[Steered by joel",
];

/// One message Joel said, with its context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    /// The log entry's id, which names the moment in the session.
    pub entry: String,
    /// When pi took it, in milliseconds since 1970.
    pub at: i64,
    /// His words, with pi's opening and any attachment cut away.
    pub words: String,
    /// The window he attached, which says what he was looking at.
    pub looking_at: Option<String>,
    /// The agent's last tools before it, oldest first.
    pub tools: Vec<String>,
    /// Those of them whose results were errors.
    pub failed: Vec<String>,
    /// His last few messages in the session before it, oldest first, to
    /// hear it as said again; none when it reports doing what the turn
    /// before handed him ([`Carried::handed`]).
    pub before: Vec<(i64, String)>,
}

/// What a session's reading carries from one run to the next: the tools
/// run since his last message, and his last few messages.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Carried {
    pub tools: Vec<String>,
    pub failed: Vec<String>,
    pub earlier: Vec<(i64, String)>,
    /// When the last turn, one he opened, ended handing him a question or
    /// a command to run, so his next message, when it reports doing it,
    /// answers that and is no repeat, though worded as his last report
    /// was: on 30 November three captures he ran at WCJQSG's asking, each
    /// reported as started in the same words, were heard as said again
    /// (WCJQSG, 2f5a44b4). A message that asks again is still heard, as
    /// is any after it, since an offer ends most turns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handed: Option<i64>,
    /// When each of his `earlier` messages that reported doing what he
    /// was handed was said: a report is spared against these alone, so
    /// an ask said again in a report's place, though it holds a report's
    /// word ("start the one you sent me"), is still heard against the ask.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reported: Vec<i64>,
    /// Whether the agent ran a tool since his last message with nobody
    /// else's between, and no turn of it errored or was cut short: a turn
    /// answering a peer or the harness, or one after a failed turn, isn't
    /// an answer to him.
    #[serde(default)]
    pub acting: bool,
    /// An answer a reading kept before answers held what they answered,
    /// in milliseconds since 1970, taken as it was then: every pain said
    /// in the session before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered: Option<i64>,
    /// When he said the message the kept `answered` answered, as a reading
    /// kept it before `answers`: its pains from then on are taken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<i64>,
    /// When he opened the turn under way, by his first message since the
    /// last turn ended: none once it ends, or once someone else's message
    /// makes the turn theirs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<i64>,
    /// Whether the turn under way last stopped on an error, which pi tries
    /// again within it unless he speaks first, opening a turn of his own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub errored: bool,
    /// The log entry of the message that errored, which pi's retry edits
    /// out of its context: none when a reading kept before it was named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Whether a peer's or the harness's message came after that error
    /// with no word yet that pi tries again, so the answer after it, if pi
    /// never does, is theirs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub crossed: bool,
    /// Each answer to him not yet taken, as when his turn opened and when
    /// it was answered, kept until the session's cell is known, so every
    /// answer in one reading takes what it answered.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<(i64, i64)>,
}

impl Carried {
    /// Forgets the error the turn stopped on, once pi tries again or he
    /// speaks, and any message that came after it.
    fn past_error(&mut self) {
        (self.errored, self.crossed, self.error) = (false, false, None);
    }
}

/// His words in a user message's text, and the window attached, or none
/// when someone else sent it.
pub fn his(text: &str) -> Option<(String, Option<String>)> {
    let text = text.trim();
    if others(text) {
        return None;
    }
    let body = if text.starts_with('[') {
        &text[text.find(']')? + 1..]
    } else {
        text
    };
    let (words, attached) = match body.find("\n\nAttached:") {
        Some(at) => (&body[..at], Some(&body[at..])),
        None => (body, None),
    };
    let words = words.trim();
    if words.is_empty() {
        return None;
    }
    let window = attached.and_then(|a| {
        a.lines()
            .find_map(|l| l.trim().strip_prefix("- window: "))
            .map(|w| w.trim().to_string())
    });
    Some((words.to_string(), window))
}

/// His message at `at` in `carried`'s turn: it opens the turn where none is
/// under way, or where the last stopped on an error he spoke after rather
/// than waiting for pi to try it again.
fn opened(carried: &mut Carried, at: i64) {
    if carried.errored {
        carried.from = Some(at);
    } else {
        carried.from.get_or_insert(at);
    }
}

/// Whether a user message's trimmed `text` is someone else's: a peer's or
/// the harness's, by its opening or as automated text.
fn others(text: &str) -> bool {
    if text.starts_with('[') {
        !HIS_OPENINGS.iter().any(|opening| text.starts_with(opening))
    } else {
        automated(text)
    }
}

/// A log line's parts that say whose it is, read without its content.
#[derive(Deserialize)]
struct Head {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    timestamp: String,
    message: Option<HeadMessage>,
    /// The entry a context edit changes, and whether it puts anything in
    /// its place, read without decoding what.
    #[serde(rename = "targetId", default)]
    target: Option<String>,
    #[serde(default)]
    replacement: Option<IgnoredAny>,
}

/// Whether `head` is pi's retry of `carried`'s errored turn: an edit that
/// drops the message that errored from its context, with nothing in its
/// place, as pi's `_omitRecoveryAttempt` writes before a retry's wait or
/// an overflow's compaction. Any other edit, such as an extension's, isn't
/// one.
fn retried(head: &Head, carried: &Carried) -> bool {
    head.replacement.is_none() && (carried.error.is_none() || head.target == carried.error)
}

#[derive(Deserialize)]
struct HeadMessage {
    role: String,
    #[serde(rename = "toolName", default)]
    tool_name: Option<String>,
    #[serde(rename = "isError", default)]
    is_error: bool,
}

/// A message's text blocks, joined, or its text when it is one string.
fn text_of(content: &Value) -> String {
    match content {
        Value::String(text) => text.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|b| b.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

/// Whether the agent's words hand him something new to answer: a
/// question, by a question mark not followed by a letter, a digit or a
/// link's `=`, `&` or `/`, or a command to run, in a fenced block.
fn hands_him(content: &Value) -> bool {
    let text = text_of(content);
    let asks = text.match_indices('?').any(|(at, _)| {
        text[at + 1..]
            .chars()
            .next()
            .is_none_or(|next| !next.is_alphanumeric() && !"=&/".contains(next))
    });
    asks || text.contains("```")
}

/// The words by which he reports doing what he was handed. "did" is
/// left out, since it opens most of his repeated asks ("did you...").
const REPORTS: [&str; 8] = [
    "ran", "running", "started", "done", "finished", "launched", "pasted", "sent",
];

/// The words that turn a report into a complaint ("it's still not
/// running"), which a repeat of is a pain. "t" is what "didn't" and
/// "isn't" leave once split at the apostrophe.
const NEGATIONS: [&str; 18] = [
    "not", "no", "never", "still", "nothing", "nope", "t", "didnt", "doesnt", "dont", "isnt",
    "wasnt", "wont", "cant", "havent", "hasnt", "arent", "aint",
];

/// The words by which he speaks to the agent, as an ask does and a report
/// of his own doing doesn't: "start the capture you sent me" holds a
/// report's word but asks again.
const ASKING: [&str; 6] = ["you", "your", "yours", "u", "please", "pls"];

/// His messages a message of `words`, said `at`, is heard against as said
/// again: when it reports doing what the turn before handed him, only
/// those that weren't such reports themselves.
fn heard_against(carried: &mut Carried, words: &str, at: i64) -> Vec<(i64, String)> {
    if !(carried.handed.take().is_some() && reports(words)) {
        return carried.earlier.clone();
    }
    let before = carried
        .earlier
        .iter()
        .filter(|(when, _)| !carried.reported.contains(when))
        .cloned()
        .collect();
    carried.reported.push(at);
    keep_last(&mut carried.reported, EARLIER_KEPT);
    before
}

/// Whether his words report doing something, by a word of [`REPORTS`],
/// and ask, deny and bid nothing: a question, a complaint or an ask said
/// again after an ask of him is still a repeat. An ask first said in a
/// report's place is kept as a report and its repeats there spared, so
/// this reads his words strictly: what it still takes for a report is an
/// ask holding a report's word with no question mark, negation or word
/// to the agent, said each time just after a turn handed him something.
fn reports(words: &str) -> bool {
    let words = words.to_lowercase();
    let mut split = words.split(|c: char| !c.is_alphanumeric());
    !words.contains('?')
        && !split
            .clone()
            .any(|word| NEGATIONS.contains(&word) || ASKING.contains(&word))
        && split.any(|word| REPORTS.contains(&word))
}

fn keep_last<T>(list: &mut Vec<T>, most: usize) {
    if list.len() > most {
        list.drain(..list.len() - most);
    }
}

/// Reads one log line into `carried`, giving the message it holds when it
/// is his.
pub fn line(text: &str, carried: &mut Carried) -> Option<Said> {
    // A tool's result is read for its name alone, so its output, often
    // the most of a log, is never decoded.
    let head: Head = serde_json::from_str(text).ok()?;
    // pi tries an errored turn again by first editing the error out of its
    // context, then waiting, so a peer's or the harness's message before
    // that edit can still land inside his retry, and one after it does.
    // Only one with no retry after it starts a turn of its own, answering
    // them, not him. pi writes no edit when it gives up.
    if carried.errored {
        match head.kind.as_str() {
            "custom_message" => carried.crossed = true,
            "context_edit" if retried(&head, carried) => carried.past_error(),
            _ => {}
        }
    }
    let message = head.message.filter(|_| head.kind == "message")?;
    match message.role.as_str() {
        "assistant" => {
            if std::mem::take(&mut carried.crossed) {
                carried.from = None;
            }
            let full: Value = serde_json::from_str(text).ok()?;
            let content = full.pointer("/message/content")?;
            carried.tools.extend(
                content
                    .as_array()?
                    .iter()
                    .filter(|b| b.get("type").and_then(Value::as_str) == Some("toolCall"))
                    .filter_map(|b| b.get("name").and_then(Value::as_str))
                    .map(str::to_string),
            );
            keep_last(&mut carried.tools, TOOLS_KEPT);
            let acted = content
                .as_array()?
                .iter()
                .any(|b| b.get("type").and_then(Value::as_str) == Some("toolCall"));
            // A turn that errored, or that he or the harness stopped, said
            // nothing to him, and one that only talked did nothing about
            // what hurt; either leaves the pain open.
            let stopped = full.pointer("/message/stopReason").and_then(Value::as_str);
            match stopped {
                Some("error" | "aborted") => carried.acting = false,
                _ => carried.acting |= acted,
            }
            if stopped == Some("stop")
                && carried.acting
                && !text_of(content).trim().is_empty()
                && let (Some(from), Some(at)) = (carried.from, iso_ms(&head.timestamp))
            {
                carried.answers.push((from, at));
                keep_last(&mut carried.answers, ANSWERS_KEPT);
            }
            // A turn ends on any stop but a call for tools, answered or not,
            // or an error, which pi tries again within the same turn.
            carried.errored = stopped == Some("error");
            carried.error = (carried.errored && !head.id.is_empty()).then(|| head.id.clone());
            if stopped.is_some_and(|stop| !matches!(stop, "toolUse" | "error")) {
                let asks = stopped == Some("stop") && carried.from.is_some() && hands_him(content);
                carried.handed = if asks { iso_ms(&head.timestamp) } else { None };

                carried.from = None;
            }
            None
        }
        "toolResult" => {
            if message.is_error
                && let Some(name) = message.tool_name
            {
                carried.failed.push(name);
                keep_last(&mut carried.failed, TOOLS_KEPT);
            }
            None
        }
        "user" => {
            // His message starts a new turn, and anyone else's is a turn
            // that answers them, not him.
            carried.acting = false;
            let full: Value = serde_json::from_str(text).ok()?;
            let content = full
                .pointer("/message/content")
                .map(text_of)
                .unwrap_or_default();
            let at = iso_ms(&head.timestamp);
            let Some((words, looking_at)) = his(&content) else {
                // Only someone else's message makes the turn theirs: one of
                // his with no words, such as a screenshot alone, opens his.
                if others(content.trim()) {
                    carried.from = None;
                    carried.handed = None;
                } else if let Some(at) = at {
                    opened(carried, at);
                }
                carried.past_error();
                return None;
            };
            let at = at?;
            opened(carried, at);
            carried.past_error();
            let said = Said {
                entry: head.id,
                at,
                words: words.clone(),
                looking_at,
                tools: std::mem::take(&mut carried.tools),
                failed: std::mem::take(&mut carried.failed),
                before: heard_against(carried, &words, at),
            };
            carried.earlier.push((at, words));
            keep_last(&mut carried.earlier, EARLIER_KEPT);
            Some(said)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(id: &str, stamp: &str, text: &str) -> String {
        serde_json::json!({
            "type": "message", "id": id, "parentId": "p", "timestamp": stamp,
            "message": {"role": "user", "content": [{"type": "text", "text": text}],
                        "timestamp": 0}
        })
        .to_string()
    }

    fn called(names: &[&str]) -> String {
        let calls: Vec<Value> = names
            .iter()
            .map(|n| {
                serde_json::json!({"type": "toolCall", "id": "c", "name": n,
                                         "arguments": {}})
            })
            .collect();
        serde_json::json!({
            "type": "message", "id": "a", "parentId": "p",
            "timestamp": "2026-11-16T18:00:00.000Z",
            "message": {"role": "assistant", "content": calls, "timestamp": 0}
        })
        .to_string()
    }

    fn result(name: &str, error: bool) -> String {
        serde_json::json!({
            "type": "message", "id": "r", "parentId": "a",
            "timestamp": "2026-11-16T18:00:01.000Z",
            "message": {"role": "toolResult", "toolCallId": "c", "toolName": name,
                        "content": [{"type": "text", "text": "out"}], "isError": error,
                        "timestamp": 0}
        })
        .to_string()
    }

    #[test]
    fn what_he_typed_is_his_and_what_the_harness_sent_is_not() {
        assert_eq!(
            his("why is this so slow"),
            Some(("why is this so slow".into(), None))
        );
        assert_eq!(his("[Automated message, no human input: carry on]"), None);
        assert_eq!(his("Mesh message [a] (fyi) from X"), None);
        assert_eq!(
            his("[Qcxzeb is asking from outside this window: answer first.]\n\nhi"),
            None,
            "an agent asking from outside isn't him"
        );
        assert_eq!(his("   "), None, "nothing said is nothing of his");
    }

    #[test]
    fn what_he_sent_from_outside_the_window_is_his_without_its_attachments() {
        let text = "[Joel is asking from outside this window: answer first, in a line or \
                    two, then do what is asked.]\n\nthe forage command does not play well \
                    on small terminals\n\nAttached:\n- window: kitty · mycelium forage\n- tab: x";
        assert_eq!(
            his(text),
            Some((
                "the forage command does not play well on small terminals".into(),
                Some("kitty · mycelium forage".into())
            ))
        );
        assert_eq!(
            his("[Steered by joel from outside this window]\n\nstop that"),
            Some(("stop that".into(), None))
        );
    }

    #[test]
    fn a_message_carries_the_tools_run_since_his_last() {
        let mut carried = Carried::default();
        assert_eq!(line(&called(&["bash", "edit"]), &mut carried), None);
        assert_eq!(line(&result("bash", false), &mut carried), None);
        assert_eq!(line(&result("edit", true), &mut carried), None);
        let said = line(
            &user("e1", "2026-11-16T18:00:05.000Z", "no, that's broken again"),
            &mut carried,
        )
        .expect("his message is said");
        assert_eq!(said.entry, "e1");
        assert_eq!(said.at, iso_ms("2026-11-16T18:00:05.000Z").expect("a time"));
        assert_eq!(said.words, "no, that's broken again");
        assert_eq!(said.tools, vec!["bash", "edit"]);
        assert_eq!(said.failed, vec!["edit"]);
        assert!(carried.tools.is_empty(), "his message starts a new turn");
        assert_eq!(carried.earlier, vec![(said.at, said.words.clone())]);
    }

    /// The agent's message ending its turn as `stop`, saying `text`.
    fn ended(stop: &str, text: &str) -> String {
        serde_json::json!({
            "type": "message", "id": "s", "parentId": "r",
            "timestamp": "2026-11-16T18:00:09.000Z",
            "message": {"role": "assistant", "stopReason": stop,
                        "content": [{"type": "text", "text": text}], "timestamp": 0}
        })
        .to_string()
    }

    #[test]
    fn a_turn_that_acted_and_ended_speaking_answered_him() {
        let at = iso_ms("2026-11-16T18:00:09.000Z");
        let answered = |lines: &[String]| {
            let mut carried = Carried::default();
            for text in lines {
                line(text, &mut carried);
            }
            carried.answers.last().map(|&(_, at)| at)
        };
        let his = user("e1", "2026-11-16T18:00:05.000Z", "this is broken again");
        let ran = called(&["bash"]);
        let done = ended("stop", "Fixed: the launcher opens again.");
        let peer = user(
            "m1",
            "2026-11-16T18:00:07.000Z",
            "[Mesh message from a peer] a question",
        );
        assert_eq!(answered(&[his.clone(), ran.clone(), done.clone()]), at);
        assert_eq!(
            answered(&[his.clone(), ran.clone(), ran.clone(), done.clone()]),
            at,
            "a turn of several tool calls answered him"
        );
        for (lines, why) in [
            (
                vec![his.clone(), done.clone()],
                "a turn that only talked did nothing about it",
            ),
            (
                vec![ran.clone(), his.clone(), done.clone()],
                "tools run before he spoke aren't an answer to him",
            ),
            (
                vec![his.clone(), ran.clone(), ended("error", "overloaded")],
                "a turn that errored said nothing to him",
            ),
            (
                vec![his.clone(), ran.clone(), peer.clone(), done.clone()],
                "a turn answering a peer's message didn't answer him",
            ),
            (
                vec![
                    his.clone(),
                    ran.clone(),
                    ended("error", "overloaded"),
                    done.clone(),
                ],
                "a turn that only talked after a failed one did nothing about it",
            ),
            (
                vec![his.clone(), ran.clone(), ended("aborted", "")],
                "a turn stopped partway said nothing to him",
            ),
            (
                vec![his.clone(), ran.clone(), ended("stop", "  ")],
                "a turn that ended saying nothing said nothing",
            ),
        ] {
            assert_eq!(answered(&lines), None, "{why}");
        }
    }

    /// What his `said` is heard as when he says it again after `answer`,
    /// having first said it after `first`.
    fn heard_after(first: &[String], said: &str, answer: &[String]) -> Vec<&'static str> {
        let mut carried = Carried::default();
        for text in first {
            line(text, &mut carried);
        }
        line(&user("e1", "2026-11-16T18:00:05.000Z", said), &mut carried);
        for text in answer {
            line(text, &mut carried);
        }
        let said = line(&user("e2", "2026-11-16T18:00:20.000Z", said), &mut carried)
            .expect("his message is said");
        crate::hear::sore::kinds(&said.words, said.at, &said.before)
    }

    /// What his `said` is heard as when he says it again after `answer`,
    /// having first said it with nothing asked of him.
    fn said_over(said: &str, answer: &[String]) -> Vec<&'static str> {
        heard_after(&[], said, answer)
    }

    /// What his `said` is heard as when he says it again after `answer`,
    /// having first said it answering a command a turn handed him.
    fn reported_over(said: &str, answer: &[String]) -> Vec<&'static str> {
        let first = [
            user("e0", "2026-11-16T18:00:00.000Z", ASK),
            called(&["bash"]),
            ended("stop", "Run this:\n```\nsudo capture\n```"),
        ];
        heard_after(&first, said, answer)
    }

    /// On 30 November he said each capture he ran had started, three
    /// captures at WCJQSG's asking, and each was heard as said again.
    const STARTED: &str = "ok, ran it, the capture has started";
    const ASK: &str = "open the notices from the bar, please";

    #[test]
    fn a_report_of_doing_a_new_ask_of_his_is_no_repeat_and_all_else_is() {
        let heard = |answer: &[String]| reported_over(STARTED, answer);
        let ran = called(&["bash"]);
        let none: Vec<&str> = Vec::new();
        for (asked, why) in [
            (
                "Thanks. (Did the second one start?)",
                "a question in brackets",
            ),
            (
                "\u{201c}Did the second one start?\u{201d}",
                "a question in curly quotes",
            ),
            (
                "Thanks. Now the second one:\n```\nsudo capture --net\n```",
                "a command handed him",
            ),
            (
                "Got it. Did the second one start too?",
                "a question asked him",
            ),
            (
                "Is it running? I'll read it once it's done.",
                "a question mid-answer",
            ),
        ] {
            assert_eq!(
                heard(&[ran.clone(), ended("stop", asked)]),
                none,
                "his words answering {why} were heard as said again"
            );
        }
        let peer = user(
            "m1",
            "2026-11-16T18:00:07.000Z",
            "[Mesh message from a peer] a question",
        );
        for (answer, why) in [
            (
                vec![
                    ran.clone(),
                    ended("stop", "Done: it reads https://x.io/a?b=1 now."),
                ],
                "an answer asking nothing, a link's mark no question",
            ),
            (
                vec![
                    ran.clone(),
                    ended("stop", "It's at https://x.io/find?=all now."),
                ],
                "an answer asking nothing, a link's mark before = no question",
            ),
            (
                vec![ran.clone(), peer, ended("stop", "Which branch is it on?")],
                "a question to a peer, not him",
            ),
            (
                vec![ran.clone(), ended("aborted", "Did it start?")],
                "a turn stopped before it asked",
            ),
        ] {
            assert_eq!(
                heard(&answer),
                ["said again"],
                "his words said again after {why} weren't heard"
            );
        }
    }

    #[test]
    fn his_ask_question_or_complaint_said_again_after_an_ask_of_his_is_heard() {
        let ran = called(&["bash"]);
        let none: Vec<&str> = Vec::new();
        // An ask said again after an offer, or after a command shown, is
        // a repeat: it reports nothing done. So is a question or a
        // complaint said again, though it holds a word of a report.
        for (said, offer) in [
            (ASK, "Done. Want me to also tidy the bar?"),
            (
                ASK,
                "Here's the diff:\n```\n- a\n+ b\n```\nCan you try it now?",
            ),
            (
                "did you open the notices from the bar yet",
                "Done. Want me to also tidy the bar?",
            ),
            (
                "is the capture done? it has been a while",
                "Done. Want me to also tidy the bar?",
            ),
            (
                "the capture is still not running, start it",
                "Done. Want me to also tidy the bar?",
            ),
            (
                "it hasn't started, the capture you sent me",
                "Done. Want me to also tidy the bar?",
            ),
            (
                "start the capture you sent me, the one for the bar",
                "Done. Want me to also tidy the bar?",
            ),
        ] {
            assert!(
                said_over(said, &[ran.clone(), ended("stop", offer)]).contains(&"said again"),
                "{said:?} said again after {offer:?} wasn't heard"
            );
        }
        // An ask holding a report's word, first said just after a turn
        // handed him something, is kept as no report: said again after
        // an offer, it is heard.
        for said in [
            "start the capture you sent me, the one for the bar",
            "please start the capture, the one sent to the bar",
        ] {
            assert!(
                reported_over(
                    said,
                    &[
                        ran.clone(),
                        ended("stop", "Done. Want me to also tidy the bar?")
                    ]
                )
                .contains(&"said again"),
                "{said:?}, first said after a command handed him, said again after an offer wasn't heard"
            );
        }
        // Only the one message after an ask is spared: his report said
        // again with no turn between is heard.
        let mut carried = Carried::default();
        let his = |id: &str, stamp: &str, words: &str, carried: &mut Carried| {
            let said = line(&user(id, stamp, words), carried).expect("his message");
            crate::hear::sore::kinds(&said.words, said.at, &said.before)
        };
        his("e0", "2026-11-16T18:00:00.000Z", ASK, &mut carried);
        line(&ran, &mut carried);
        line(
            &ended("stop", "Run this:\n```\nsudo capture\n```"),
            &mut carried,
        );
        his("e1", "2026-11-16T18:00:05.000Z", STARTED, &mut carried);
        line(&ran, &mut carried);
        line(&ended("stop", "Did the capture start?"), &mut carried);
        assert_eq!(
            his("e2", "2026-11-16T18:00:20.000Z", STARTED, &mut carried),
            none
        );
        assert_eq!(
            his("e3", "2026-11-16T18:00:25.000Z", STARTED, &mut carried),
            ["said again"],
            "his report said again with no turn between wasn't heard"
        );
        // A report answering a question asked him forgets nothing he said
        // before it: his ask said again two turns on is still heard.
        let mut carried = Carried::default();
        his("e1", "2026-11-16T18:00:05.000Z", ASK, &mut carried);
        line(&ran, &mut carried);
        line(&ended("stop", "Did the capture start?"), &mut carried);
        assert_eq!(
            his("e2", "2026-11-16T18:00:20.000Z", STARTED, &mut carried),
            none
        );
        line(&ran, &mut carried);
        line(&ended("stop", "Thanks, I'll read it."), &mut carried);
        assert_eq!(
            his("e3", "2026-11-16T18:00:40.000Z", ASK, &mut carried),
            ["said again"],
            "his ask said again after a report answering a question wasn't heard"
        );
    }

    #[test]
    fn each_answer_is_kept_with_when_he_opened_its_turn() {
        let his = user("e1", "2026-11-16T18:00:05.000Z", "this is broken again");
        let ran = called(&["bash"]);
        let done = ended("stop", "Fixed: the launcher opens again.");
        let peer = user(
            "m1",
            "2026-11-16T18:00:07.000Z",
            "[Mesh message from a peer] a question",
        );
        let mut carried = Carried::default();
        for text in [&his, &ran, &done] {
            line(text, &mut carried);
        }
        let kept = serde_json::to_string(&carried).expect("carried writes");
        let back: Carried = serde_json::from_str(&kept).expect("carried reads");
        let opened = iso_ms("2026-11-16T18:00:05.000Z").expect("a time");
        let at = iso_ms("2026-11-16T18:00:09.000Z").expect("a time");
        assert_eq!(
            (back.answers, back.from),
            (vec![(opened, at)], None),
            "an answer is kept with when his turn opened until the session's cell is known"
        );
        let windows = |lines: &[&String]| {
            let mut carried = Carried::default();
            for text in lines {
                line(text, &mut carried);
            }
            carried.answers
        };
        let steer = user("e2", "2026-11-16T18:00:06.000Z", "and the bar too");
        let again = user("e3", "2026-11-16T18:00:08.000Z", "now the dock");
        assert_eq!(
            windows(&[&his, &steer, &ran, &done, &again, &ran, &done]),
            vec![
                (opened, at),
                (iso_ms("2026-11-16T18:00:08.000Z").expect("a time"), at),
            ],
            "a turn he steered wasn't answered from its opening, or one answer hid another"
        );
        assert_eq!(
            windows(&[&his, &peer, &ran, &done]),
            Vec::new(),
            "a turn a peer's message made theirs answered him"
        );
        let old: Carried = serde_json::from_str(r#"{"tools": [], "failed": [], "earlier": []}"#)
            .expect("a reading kept before answers reads");
        assert_eq!(
            old,
            Carried::default(),
            "a reading kept before answers reads as none"
        );
    }

    #[test]
    fn his_turn_lasts_through_calls_for_tools_retries_and_his_wordless_messages() {
        let his = user("e1", "2026-11-16T18:00:05.000Z", "this is broken again");
        let opened = iso_ms("2026-11-16T18:00:05.000Z").expect("a time");
        let at = iso_ms("2026-11-16T18:00:09.000Z").expect("a time");
        let asking = serde_json::json!({
            "type": "message", "id": "a", "parentId": "p",
            "timestamp": "2026-11-16T18:00:06.000Z",
            "message": {"role": "assistant", "stopReason": "toolUse", "timestamp": 0,
                        "content": [{"type": "toolCall", "id": "c", "name": "bash",
                                     "arguments": {}}]}
        })
        .to_string();
        let failed = ended("error", "");
        let shot = serde_json::json!({
            "type": "message", "id": "e2", "parentId": "p",
            "timestamp": "2026-11-16T18:00:07.000Z",
            "message": {"role": "user", "content": [{"type": "image", "data": "x"}],
                        "timestamp": 0}
        })
        .to_string();
        let done = ended("stop", "Fixed: the launcher opens again.");
        for (lines, what) in [
            (vec![&his, &asking, &done], "a call for tools"),
            (
                vec![&his, &asking, &failed, &asking, &done],
                "pi's retry after an error",
            ),
            (
                vec![&his, &shot, &asking, &done],
                "a screenshot of his alone",
            ),
        ] {
            let mut carried = Carried::default();
            for text in lines {
                line(text, &mut carried);
            }
            assert_eq!(
                carried.answers,
                vec![(opened, at)],
                "{what} ended his turn, or gave it away"
            );
        }
        // Read across two runs, parted after a call for tools or an error.
        for (before, after) in [
            (vec![&his, &asking], vec![&done]),
            (vec![&his, &asking, &failed], vec![&asking, &done]),
        ] {
            let mut midway = Carried::default();
            for text in before {
                line(text, &mut midway);
            }
            let kept = serde_json::to_string(&midway).expect("carried writes");
            let mut back: Carried = serde_json::from_str(&kept).expect("carried reads");
            for text in after {
                line(text, &mut back);
            }
            assert_eq!(
                back.answers,
                vec![(opened, at)],
                "a turn read across two runs lost when he opened it"
            );
        }
    }

    #[test]
    fn a_peers_message_after_an_error_takes_the_turn_unless_pi_tries_again() {
        let his = user("e1", "2026-11-16T18:00:05.000Z", "this is broken again");
        let opened = iso_ms("2026-11-16T18:00:05.000Z").expect("a time");
        let at = iso_ms("2026-11-16T18:00:09.000Z").expect("a time");
        let asking = called(&["bash"]);
        // The answer that errored has an id of its own, "f", beside the
        // others' "s", so an edit of the wrong one can't pass as the retry.
        let failed = ended("error", "").replacen(r#""id":"s""#, r#""id":"f""#, 1);
        let done = ended("stop", "Fixed: the launcher opens again.");
        let peer = r#"{"type":"custom_message","content":"Mesh message"}"#.to_owned();
        // pi's retry edits the errored answer out of its context first.
        let retry = r#"{"type":"context_edit","targetId":"f","replacement":null}"#.to_owned();
        // An extension may edit another entry, or put text in its place.
        let other = r#"{"type":"context_edit","targetId":"s","replacement":null}"#.to_owned();
        let rewrite = r#"{"type":"context_edit","targetId":"f","replacement":"x"}"#.to_owned();
        assert!(
            failed.contains(r#""id":"f""#),
            "the errored answer kept the others' id"
        );
        let his_answer = vec![(opened, at)];
        for (lines, answers, what) in [
            (
                vec![&his, &asking, &failed, &peer, &asking, &done],
                Vec::new(),
                "a peer's turn after an error pi never tried again",
            ),
            (
                vec![
                    &his, &asking, &failed, &peer, &other, &rewrite, &asking, &done,
                ],
                Vec::new(),
                "a peer's turn after edits that aren't pi's retry",
            ),
            (
                vec![&his, &asking, &failed, &peer, &retry, &asking, &done],
                his_answer.clone(),
                "a peer's message before pi's retry",
            ),
            (
                vec![&his, &asking, &failed, &retry, &peer, &asking, &done],
                his_answer.clone(),
                "a peer's message during pi's retry",
            ),
            (
                vec![&his, &asking, &peer, &asking, &done],
                his_answer,
                "a peer's message mid-turn with no error",
            ),
        ] {
            let mut carried = Carried::default();
            for text in lines {
                line(text, &mut carried);
            }
            assert_eq!(carried.answers, answers, "{what} was read wrongly");
        }
        // Read across two runs, parted after the error or the peer's message.
        for (before, after, answers) in [
            (
                vec![&his, &asking, &failed],
                vec![&peer, &asking, &done],
                Vec::new(),
            ),
            (
                vec![&his, &asking, &failed, &peer],
                vec![&asking, &done],
                Vec::new(),
            ),
            // Only the errored entry kept across runs tells this from a retry.
            (
                vec![&his, &asking, &failed, &peer],
                vec![&other, &asking, &done],
                Vec::new(),
            ),
            (
                vec![&his, &asking, &failed, &peer],
                vec![&retry, &asking, &done],
                vec![(opened, at)],
            ),
            (
                vec![&his, &asking, &failed],
                vec![&retry, &peer, &asking, &done],
                vec![(opened, at)],
            ),
        ] {
            let mut midway = Carried::default();
            for text in before {
                line(text, &mut midway);
            }
            let kept = serde_json::to_string(&midway).expect("carried writes");
            let mut back: Carried = serde_json::from_str(&kept).expect("carried reads");
            for text in after {
                line(text, &mut back);
            }
            assert_eq!(
                back.answers, answers,
                "a run lost that the turn had errored, that a peer came after, or which \
                 error pi tried again"
            );
        }
    }

    #[test]
    fn a_reading_kept_before_errors_were_named_takes_any_bare_edit_as_the_retry() {
        let opened = iso_ms("2026-11-16T18:00:05.000Z").expect("a time");
        let at = iso_ms("2026-11-16T18:00:09.000Z").expect("a time");
        let edit = r#"{"type":"context_edit","targetId":"s","replacement":null}"#.to_owned();
        let rewrite = r#"{"type":"context_edit","targetId":"s","replacement":"x"}"#.to_owned();
        let fresh = || -> Carried {
            serde_json::from_value(serde_json::json!({
                "tools": [], "failed": [], "earlier": [], "from": opened,
                "errored": true, "crossed": true
            }))
            .expect("a reading kept before")
        };
        for (first, answers, what) in [
            (edit, vec![(opened, at)], "lost his retry"),
            (
                rewrite,
                Vec::new(),
                "took an edit with text in its place as the retry",
            ),
        ] {
            let mut kept = fresh();
            for text in [first, called(&["bash"]), ended("stop", "Fixed.")] {
                line(&text, &mut kept);
            }
            assert_eq!(
                kept.answers, answers,
                "a reading kept before the errored entry was named {what}"
            );
        }
    }

    #[test]
    fn an_error_is_known_by_its_entry_until_his_turn_moves_past_it() {
        let opened = iso_ms("2026-11-16T18:00:05.000Z").expect("a time");
        let at = iso_ms("2026-11-16T18:00:09.000Z").expect("a time");
        let his = user("e1", "2026-11-16T18:00:05.000Z", "this is broken again");
        let asking = called(&["bash"]);
        let failed = ended("error", "");
        let peer = r#"{"type":"custom_message","content":"Mesh message"}"#.to_owned();
        let edit = r#"{"type":"context_edit","targetId":"x","replacement":null}"#.to_owned();
        // An errored line with no id names nothing, so any bare edit is its
        // retry, as for a reading kept before ids were.
        let nameless = failed.replacen(r#""id":"s","#, "", 1);
        let mut carried = Carried::default();
        for text in [&his, &asking, &nameless] {
            line(text, &mut carried);
        }
        assert!(
            carried.errored && carried.error.is_none(),
            "an errored line with no id was named: {carried:?}"
        );
        for text in [&peer, &edit, &asking, &ended("stop", "Fixed.")] {
            line(text, &mut carried);
        }
        assert_eq!(
            carried.answers,
            vec![(opened, at)],
            "a bare edit after a nameless error wasn't his retry"
        );
        // His own message moves past the error, and forgets its entry.
        let mut carried = Carried::default();
        for text in [&his, &asking, &failed] {
            line(text, &mut carried);
        }
        assert_eq!(
            carried.error.as_deref(),
            Some("s"),
            "the errored entry wasn't kept"
        );
        let again = user("e2", "2026-11-16T18:00:10.000Z", "hello?");
        line(&again, &mut carried);
        assert!(
            !carried.errored && !carried.crossed && carried.error.is_none(),
            "his message left the error behind it: {carried:?}"
        );
    }

    #[test]
    fn only_the_last_few_tools_and_messages_are_carried() {
        let mut carried = Carried::default();
        line(&called(&["a", "b", "c", "d", "e", "f"]), &mut carried);
        assert_eq!(carried.tools, vec!["c", "d", "e", "f"]);
        for n in 0..6 {
            line(
                &user(
                    &format!("e{n}"),
                    "2026-11-16T18:00:05.000Z",
                    &format!("ask {n}"),
                ),
                &mut carried,
            );
        }
        assert_eq!(carried.earlier.len(), EARLIER_KEPT);
        assert_eq!(carried.earlier[3].1, "ask 5");
    }

    #[test]
    fn a_line_that_is_not_a_message_or_not_json_says_nothing() {
        let mut carried = Carried::default();
        assert_eq!(line("not json", &mut carried), None);
        assert_eq!(
            line(
                r#"{"type":"custom_message","content":"Mesh message"}"#,
                &mut carried
            ),
            None
        );
        assert_eq!(carried, Carried::default());
    }
}
