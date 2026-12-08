//! A session under the lead that waits on an answer from a session
//! outside the lead's own, ten minutes on: what slows it is someone
//! its own lead can't hurry. Read from the questions the node says are
//! unanswered (`mycelium unanswered -o json`), a line each.
//!
//! Three kinds of question are no wait, and counting them made the
//! first night's first line noise, by the lead's own word:
//!
//! - one put to more than two sessions is a call to many, which its
//!   asker doesn't stand waiting on;
//! - one that says what silence means ("No answer means no") closes
//!   itself, so it waits on nothing;
//! - one whose asker is working meanwhile isn't stopped by it.
//!
//! Each question left is said once to its asker's lead, a session with
//! several open as one entry, and the lead of them all hears where
//! three sessions wait on the same one. Once means once while the node
//! still says it unanswered: an asker that works for one read and then
//! stops is not a new wait, and counting it one said the same question
//! again at each such turn.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{COSTS_THE_LEAD_AT, Line, Look, State, WAITED};

/// How many characters of a question's opening a line quotes.
const QUOTED: usize = 90;
/// What a question says of its answer when it wants none: `no answer
/// means`, `no reply is needed` and the like, each of the three with
/// each ending, with `back` between or not.
const UNOWED: [&str; 3] = ["answer", "reply", "word"];
const UNOWED_ENDS: [&str; 7] = [
    "means",
    "is needed",
    "needed",
    "is wanted",
    "wanted",
    "is owed",
    "owed",
];
/// The other words by which a question says what silence means.
const SILENCE_SAID: [&str; 12] = [
    "needs no answer",
    "need no answer",
    "needs no reply",
    "need no reply",
    "silence means",
    "silence is",
    "silence reads",
    "unanswered means",
    "unanswered reads",
    "answer only if",
    "answer only where",
    "answer only when",
];

/// A question the node says is unanswered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    id: String,
    from: String,
    /// The sessions it was put to, by address.
    put_to: Vec<String>,
    /// When it was heard, in milliseconds since the epoch.
    heard: i64,
    text: String,
}

/// The unanswered questions among the node's lines; a line that is no
/// question, or names no asker, is passed over.
pub fn questions(unanswered: &str) -> Vec<Question> {
    unanswered
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|said| question(&said))
        .collect()
}

fn question(said: &Value) -> Option<Question> {
    let asked =
        said["kind"].as_str() == Some("unanswered") && said["intent"].as_str() == Some("question");
    if !asked {
        return None;
    }
    let put_to = said["groups"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .filter_map(|group| group.strip_prefix('@'))
        .map(str::to_owned)
        .collect();
    Some(Question {
        id: said["id"].as_str()?.to_owned(),
        from: said["from"].as_str()?.to_owned(),
        put_to,
        heard: said["heard"].as_i64()?,
        text: said["text"]
            .as_str()
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
    })
}

impl Question {
    /// Whether its own words say what silence means, so it waits on
    /// nothing.
    fn closes_itself(&self) -> bool {
        let said = self.text.to_lowercase();
        let unowed = UNOWED.iter().any(|what| {
            ["", " back"].iter().any(|back| {
                UNOWED_ENDS
                    .iter()
                    .any(|end| said.contains(&format!("no {what}{back} {end}")))
            })
        });
        unowed || SILENCE_SAID.iter().any(|words| said.contains(words))
    }
}

/// A question still unanswered that is of a kind to wait on: on whom
/// outside, how long, and whether it stands as a wait this read.
struct Open<'a> {
    question: &'a Question,
    outside: Vec<&'a str>,
    minutes: i64,
    /// Whether it costs its asker now: ten minutes on, and its asker
    /// not working meanwhile.
    stands: bool,
}

/// The questions of a kind to wait on, by id, each marked with
/// whether it stands as a wait now.
fn open<'a>(look: &Look, questions: &'a [Question]) -> BTreeMap<&'a str, Open<'a>> {
    let working: BTreeSet<&str> = look
        .cells
        .iter()
        .filter(|cell| cell.working())
        .map(|cell| cell.name.as_str())
        .collect();
    questions
        .iter()
        .filter(|question| look.leads.contains_key(&question.from))
        .filter(|question| !question.closes_itself() && question.put_to.len() <= 2)
        .filter_map(|question| {
            let mut outside: Vec<&str> = question
                .put_to
                .iter()
                .map(String::as_str)
                .filter(|address| !look.under(address))
                .collect();
            outside.sort_unstable();
            let age = look.now - question.heard / 1000;
            let stands = age >= WAITED && !working.contains(question.from.as_str());
            (!outside.is_empty()).then(|| {
                let found = Open {
                    question,
                    outside,
                    minutes: age / 60,
                    stands,
                };
                (question.id.as_str(), found)
            })
        })
        .collect()
}

/// What is due of the answers waited on this read, and `state` moved
/// on.
pub fn lines(look: &Look, questions: &[Question], state: &mut State) -> Vec<Line> {
    let open = open(look, questions);
    // One said stays said while it is unanswered, whether or not it
    // stands as a wait this read.
    state
        .questions
        .retain(|id, _| open.contains_key(id.as_str()));
    // One entry for each session that waits, however many questions it
    // has open: its oldest, whom they wait on between them, how many.
    let mut fresh: BTreeMap<&str, Vec<&Open>> = BTreeMap::new();
    for (id, found) in &open {
        if !found.stands || state.questions.contains_key(*id) {
            continue;
        }
        state
            .questions
            .insert((*id).to_owned(), Value::from(look.now));
        fresh
            .entry(found.question.from.as_str())
            .or_default()
            .push(found);
    }
    let mut by_lead: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (asker, theirs) in &fresh {
        let Some(oldest) = theirs.iter().max_by_key(|found| found.minutes) else {
            continue;
        };
        let on: BTreeSet<&str> = theirs
            .iter()
            .flat_map(|found| found.outside.iter().copied())
            .collect();
        let on: Vec<&str> = on.into_iter().collect();
        let opens: String = oldest.question.text.chars().take(QUOTED).collect();
        let several = if theirs.len() > 1 {
            format!("{} questions, the oldest ", theirs.len())
        } else {
            String::new()
        };
        let lead = look
            .leads
            .get(*asker)
            .map_or(look.who.lead.as_str(), String::as_str);
        by_lead.entry(lead).or_default().push(format!(
            "{asker} has waited {} min on {} ({several}\"{opens}…\")",
            oldest.minutes,
            on.join(", ")
        ));
    }
    let mut due: Vec<Line> = by_lead
        .iter()
        .map(|(lead, each)| {
            Line::new(
                lead,
                format!(
                    "Cadence signal: {} of the sessions you lead wait on an answer from outside \
                     your orchestration: {}. Cheapest cure: say whether each can go on without \
                     it, or ask the one waited on's own lead. Said once for each question.",
                    each.len(),
                    each.join("; ")
                ),
            )
        })
        .collect();
    due.extend(crowded(look, &open, state));
    due
}

/// Who has a question open to each session outside, with how long,
/// among `found`.
fn waited_on<'a>(
    found: impl Iterator<Item = &'a Open<'a>>,
) -> BTreeMap<&'a str, Vec<(&'a str, i64)>> {
    let mut waited_on: BTreeMap<&str, Vec<(&str, i64)>> = BTreeMap::new();
    for one in found {
        for outside in &one.outside {
            waited_on
                .entry(*outside)
                .or_default()
                .push((one.question.from.as_str(), one.minutes));
        }
    }
    waited_on
}

/// The sessions among `all` that ask, each once.
fn askers<'a>(all: &[(&'a str, i64)]) -> BTreeSet<&'a str> {
    all.iter().map(|(asker, _)| *asker).collect()
}

/// The lead's lines of a session outside that three or more of its
/// sessions wait on, each said once while three or more have a
/// question to it unanswered.
fn crowded(look: &Look, open: &BTreeMap<&str, Open>, state: &mut State) -> Vec<Line> {
    // One said stays said while three or more still have a question
    // open to it, whether or not each stands as a wait this read.
    let still = waited_on(open.values());
    state.waited_on.retain(|outside, _| {
        still
            .get(outside.as_str())
            .is_some_and(|all| askers(all).len() >= COSTS_THE_LEAD_AT)
    });
    let standing = waited_on(open.values().filter(|found| found.stands));
    let mut due = Vec::new();
    for (outside, all) in &standing {
        let waiting = askers(all);
        if waiting.len() < COSTS_THE_LEAD_AT || state.waited_on.contains_key(*outside) {
            continue;
        }
        state
            .waited_on
            .insert((*outside).to_owned(), Value::from(look.now));
        let longest = all.iter().map(|(_, minutes)| *minutes).max().unwrap_or(0);
        let named: Vec<&str> = waiting.iter().copied().collect();
        due.push(Line::new(
            &look.who.lead,
            format!(
                "Cadence signal: {} sessions under you wait on an answer from {outside}, which is \
                 outside your orchestration ({}; the longest {longest} min). Cheapest cure: one \
                 ask from you to it or its lead for them all. Said once while three or more wait \
                 on it.",
                named.len(),
                named.join(", ")
            ),
        ));
    }
    due
}
