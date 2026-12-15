//! Whether Joel has stopped agents starting sessions, as the realm's node
//! says (mycelium's node/starts.rs), and the one row that stands under
//! Health's Starts while he has, so a stop the node says is never silent
//! and is lifted from where it is said (WCJQSG's ruling on KP0L6A's ask,
//! 2026-11-18). While the node is away nothing it last said of starts is
//! said, and its being away is (`said`).
//! The node answers a `Starts` ask in its own
//! protocol only to Joel's own login, which this daemon is, since the
//! newest starts name his folders; it tells no watch of a stop, so the
//! daemon asks again every few seconds and says only what moved.
//!
//! Let Them Start asks the node to resume, and only the shell may ask it
//! here (asker.rs), since the node takes this daemon for Joel: an agent
//! asking this daemon could otherwise lift the stop on itself.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use ready_rows::time::{Form, at};
use serde_json::{Value, json};

use crate::clock::ms_of;
use crate::health;
use crate::inputs::Inputs;
use crate::ready::{self, Made};
use crate::realm::Realm;
use crate::row::Words;
use crate::said::Said;
use crate::sources::Heard;
use crate::sprout::{self, Unanswered};
use crate::starts_refused::Cause;

/// The launcher's ask for Let Them Start.
pub const ASK: &str = "let-them-start";

/// How often the node is asked how starts stand: a stop is a file the
/// node reads at each ask, and Joel reads the row a few seconds after
/// stopping them at the soonest.
const EVERY: Duration = Duration::from_secs(5);

/// How long the node may take to answer: it answers from memory and a
/// file's being there, in milliseconds.
const PATIENCE: Duration = Duration::from_secs(5);

/// How many asks in a row the node may leave unanswered or refuse
/// before what it last said is no reading of now: one missed is a busy
/// node, and a second is a node that isn't answering, whatever its
/// watches' sockets say. That is ten seconds after its last answer
/// where it refuses at once, and twenty where it stays silent, each
/// silent ask waiting [`PATIENCE`] before the next [`EVERY`] on.
const UNHEARD_AFTER: u32 = 2;

/// The most of a refused start's asker or program the drawer says, since
/// an agent may write either and Let Them Start sits just below them.
const SAID_AT_MOST: usize = 40;

/// The key of the row's drawer, watched by key as a cell's drawer is.
pub const DRAWER: &str = "drawer:health:starts-stopped";

/// Health's rows and headline (`surveyed.rs`), with the row that lifts
/// a stop straight after Starts and under it while starts are stopped:
/// Starts steps in to the rows under it, so that step lands on the one
/// thing he can do about what it says. None of it while agents may
/// start, before the node has said, or while it is away (`said`).
#[must_use]
pub fn health(realm: &Realm, rest: &[String]) -> Option<Made> {
    let mut made = crate::surveyed::health(realm, rest)?;
    let inputs = realm.inputs;
    let Some(stood) = said(inputs).filter(|stood| stood.stopped) else {
        return Some(made);
    };
    let parent = ready::key(health::PLACE, "starts");
    let mut under = row(stood, &inputs.words, &format!("{parent}:stopped"));
    let after = made.rows.iter().position(|row| row["key"] == parent);
    // Health says Starts always. Were it ever not to, the row stands at
    // Health's foot under nothing: under a row that isn't there the
    // shell would list it nowhere, and the stop would be silent.
    if after.is_some() {
        under["parent"] = json!(parent);
        under["depth"] = json!(1);
    }
    made.rows
        .insert(after.map_or(made.rows.len(), |at| at + 1), under);
    Some(made)
}

/// How the node says starts stand, where that is a reading of now:
/// none before it has said, none once it has left [`UNHEARD_AFTER`]
/// asks in a row unanswered, and none while its watch of its machines
/// is away, when a stop last heard is not a stop known and nothing
/// asked of a silent node would lift one (B3QV1X's ruling, 2026-12-15;
/// the node away is itself said beside each head). Health's Starts and
/// the row under it both read this, so the step and the row it lands
/// on come and go together.
#[must_use]
pub fn said(inputs: &Inputs) -> Option<&Stood> {
    let stood = inputs.stood.as_ref();
    stood.filter(|_| inputs.measured.away.is_none())
}

/// The drawer of the row under Health's Starts, at `DRAWER` alone; none
/// while agents may start.
#[must_use]
pub fn drawer(realm: &Realm, rest: &str) -> Option<Value> {
    let inputs = realm.inputs;
    let stood = said(inputs).filter(|stood| stood.stopped)?;
    rest.is_empty().then(|| drawn(stood, &inputs.words))
}

/// How the node says starts stand: whether Joel stopped them, and the
/// newest starts it keeps, newest last, each as its book writes it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stood {
    pub stopped: bool,
    pub newest: Vec<Value>,
}

impl Stood {
    /// What the node's answer says, or why it can't be read: its own
    /// refusal, or an answer that isn't a `Starts` one.
    ///
    /// # Errors
    ///
    /// The node's words where it refused, else what it answered.
    pub fn from_answer(answer: &Value) -> Result<Self, String> {
        if let Some(why) = answer["Err"].as_str() {
            return Err(why.to_owned());
        }
        let starts = &answer["Ok"]["Starts"];
        let stopped = starts["stopped"].as_bool().ok_or_else(|| {
            // Only its start is journalled, since a whole answer names
            // Joel's folders.
            let text = answer.to_string();
            format!(
                "the node's answer couldn't be read: {}",
                text.chars().take(80).collect::<String>()
            )
        })?;
        let newest = starts["newest"].as_array().cloned().unwrap_or_default();
        Ok(Self { stopped, newest })
    }

    /// The starts refused, newest last.
    fn refused(&self) -> Vec<&Value> {
        self.newest
            .iter()
            .filter(|start| start["refused"].is_string())
            .collect()
    }
}

/// Why the node gave no answer to read.
#[derive(Debug, PartialEq, Eq)]
pub enum Unasked {
    /// It answered nothing in time, so it may have done the act.
    Silent,
    /// It couldn't be reached, and why.
    Unreached(String),
    /// It refused, in its own words.
    Refused(String),
    /// It answered what can't be read, so it may have done the act.
    Unread(String),
}

/// Asks the node at `node` to `act` (stop, resume or list) and reads how
/// starts stand after it.
///
/// # Errors
///
/// Why it couldn't: the node silent, or unreached, refusing or unread.
pub fn asked(node: &Path, act: &str) -> Result<Stood, Unasked> {
    let request = json!({"Starts": {"act": act}});
    match sprout::asked(node, &request, PATIENCE) {
        Ok(answer) => Stood::from_answer(&answer).map_err(|why| {
            if answer["Err"].is_string() {
                Unasked::Refused(why)
            } else {
                Unasked::Unread(why)
            }
        }),
        Err(Unanswered::Unreached(why)) => Err(Unasked::Unreached(format!(
            "the node couldn't be reached: {why}"
        ))),
        Err(Unanswered::Silent) => Err(Unasked::Silent),
    }
}

/// What the daemon last told of how starts stand, from the poll or from
/// Let Them Start, so each tells only what moved since either: a poll
/// comparing with its own last answer alone missed a stop put back within
/// one poll of a Let Them Start.
pub struct Told {
    /// What was last told, and how many asks in a row have failed since
    /// the node last answered, a poll or Let Them Start: both under one
    /// lock, since the two are told from two threads.
    heard: Mutex<(Option<Stood>, u32)>,
    to: Sender<Heard>,
}

impl Told {
    pub fn new(to: Sender<Heard>) -> Self {
        Self {
            heard: Mutex::new((None, 0)),
            to,
        }
    }

    /// Tells `stood`, an answer of the node's, where it reads otherwise
    /// than the last told; false once nothing hears.
    pub fn tell(&self, stood: Stood) -> bool {
        let mut heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        heard.1 = 0;
        if heard.0.as_ref() == Some(&stood) {
            return true;
        }
        let sent = self.to.send(Heard::Starts(stood.clone())).is_ok();
        heard.0 = Some(stood);
        sent
    }

    /// Counts an ask the node failed. From [`UNHEARD_AFTER`] in a row
    /// since its last answer it tells that the node no longer says how
    /// they stand, once for what was last told, so its next answer is
    /// told again though it reads the same; false once nothing hears.
    fn missed(&self) -> bool {
        let mut heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        heard.1 = heard.1.saturating_add(1);
        if heard.1 < UNHEARD_AFTER || heard.0.take().is_none() {
            return true;
        }
        self.to.send(Heard::StartsUnheard).is_ok()
    }

    /// Takes one ask's answer, or that it had none.
    fn took(&self, answer: Option<Stood>) -> bool {
        answer.map_or_else(|| self.missed(), |stood| self.tell(stood))
    }
}

/// Asks the node how starts stand now and every [`EVERY`] after, telling
/// each answer that reads otherwise than the last told; why one couldn't
/// be had is journalled once until it changes. What was last heard is
/// held through one ask that failed and is no reading after a second
/// (`Told::missed`): a node up and wedged keeps its watches' sockets
/// open, so only this poll knows it stopped answering.
pub fn follow(node: PathBuf, told: Arc<Told>) {
    thread::spawn(move || {
        let mut failed = String::new();
        loop {
            let answer = match asked(&node, "list") {
                Ok(stood) => {
                    failed.clear();
                    Some(stood)
                }
                Err(Unasked::Silent) => {
                    let why = "the node didn't answer in time".to_owned();
                    if why != failed {
                        eprintln!("agents: can't hear whether agents' starts are stopped: {why}");
                        failed = why;
                    }
                    None
                }
                Err(Unasked::Unreached(why) | Unasked::Refused(why) | Unasked::Unread(why)) => {
                    if why != failed {
                        eprintln!("agents: can't hear whether agents' starts are stopped: {why}");
                        failed = why;
                    }
                    None
                }
            };
            if !told.took(answer) {
                return;
            }
            thread::sleep(EVERY);
        }
    });
}

/// The answer to Let Them Start, and how starts stand after it: `asker`
/// says whether the shell asked, and `node` is the realm's, none where
/// this machine runs no node. Only resuming is asked here; Joel stops
/// them with `mycelium starts stop`, and `said` is Starts Stopped's words.
/// Each refusal is journalled with its reason and says its cause in
/// words for the launcher's foot (`starts_refused.rs`). Its `message`
/// is that reason, or the foot's words again where the daemon has none
/// of its own to give: an ask from outside, whose asker's words are
/// another act's, and a node that answered nothing.
pub fn answer(
    asker: Result<(), String>,
    node: Option<&Path>,
    said: &Said,
) -> (Value, Option<Stood>) {
    let Some(node) = node else {
        let why = "this machine runs no node to let agents start on";
        return (Cause::NoNode.refusal(why, said), None);
    };
    if let Err(why) = asker {
        eprintln!("agents: agents' starts weren't let start: {why}");
        // The asker's own words say only the launcher starts new work,
        // which isn't this act's, so one that isn't the launcher is
        // told who may let them start. One nothing could be told of may
        // be the launcher, as while the user's manager answers nothing:
        // told the same, his own Return would be told to press Return.
        if why == crate::asker::REFUSED {
            return (Cause::Outside.refusal(said.word("outside"), said), None);
        }
        return (Cause::Untold.refusal(&why, said), None);
    }
    match asked(node, "resume") {
        Ok(stood) => (json!({"stopped": stood.stopped}), Some(stood)),
        // The node may have let them start and answered late, as a
        // sprout's silence may have started one: the next poll says.
        Err(Unasked::Silent) => (Cause::Silent.told(said.word("unanswered"), said), None),
        Err(Unasked::Unreached(why)) => (Cause::Unreached.told(&why, said), None),
        Err(Unasked::Refused(why)) => (Cause::Node(&why).told(&why, said), None),
        Err(Unasked::Unread(why)) => (Cause::Unread.told(&why, said), None),
    }
}

/// At most [`SAID_AT_MOST`] characters of `text`, ended by an ellipsis
/// of three stops where it was cut.
fn bounded(text: &str) -> String {
    if text.chars().count() <= SAID_AT_MOST {
        return text.to_owned();
    }
    let kept: String = text.chars().take(SAID_AT_MOST).collect();
    format!("{kept}...")
}

/// The row that says starts are stopped, at `key` in Health: its side
/// says what the stop means, its note how many agents were turned away
/// lately, a list of items as the places' notes are and absent where
/// none was. A look at its drawer is served first, for a shell that
/// steps into one; the launcher takes no such step today, so its Return
/// is Let Them Start (the contract's Health section).
fn row(stood: &Stood, words: &Words, key: &str) -> Value {
    let side = words.starts.word("side");
    let mut row = json!({
        "key": key, "place": health::PLACE, "kind": "starts-stopped",
        "name": words.names.word("starts-stopped"), "glyph": "pause", "hue": "warning",
        "depth": 0, "side": [{"said": side, "keep": 3}], "drawer": DRAWER,
        "acts": [
            {"key": "verb:details", "step": "drawer"},
            {"key": "verb:agents:starts:let", "ask": {"ask": ASK}},
        ],
    });
    let count = refused_count(stood, words);
    if !count.is_empty() {
        row["note"] = json!([{"said": count}]);
    }
    row
}

/// How many of the newest starts the node refused, said as the note and
/// the drawer's fact; none where it refused none.
fn refused_count(stood: &Stood, words: &Words) -> String {
    match stood.refused().len() {
        0 => String::new(),
        1 => words.starts.word("refusedOne").to_owned(),
        count => words
            .starts
            .fill("refusedCount", &[("count", &count.to_string())]),
    }
}

/// The row's drawer, in ready-rows.md's own shape: what the stop means,
/// how many were refused, and which session asked last and when.
fn drawn(stood: &Stood, words: &Words) -> Value {
    let said = &words.starts;
    let mut facts = Vec::new();
    let count = refused_count(stood, words);
    if !count.is_empty() {
        facts.push(json!({"name": words.names.word("refused"), "said": count}));
    }
    if let Some(last) = stood.refused().last() {
        // Who asked is the session claiming the asker, a claim the node
        // says proves nothing, and each is the agent's own text, so both
        // are bounded and filled in one pass, a `{program}` in a claim
        // left as written.
        let by = bounded(
            last["started_by"]
                .as_str()
                .filter(|by| !by.is_empty())
                .unwrap_or_else(|| said.word("someone")),
        );
        let program = bounded(last["program"].as_str().unwrap_or(""));
        let asking = said
            .word("asking")
            .split("{by}")
            .map(|part| part.replace("{program}", &program))
            .collect::<Vec<_>>()
            .join(&by);
        facts.push(json!({"name": words.names.word("last-refused"), "said": asking}));
        if let Some(when) = ms_of(&last["at"]) {
            let mut asked = at(when, Form::Moment);
            asked["name"] = json!(words.names.word("refused-at"));
            facts.push(asked);
        }
    }
    json!({
        "key": DRAWER,
        "kind": "drawer",
        "drawer": {
            "title": words.names.word("starts-stopped"),
            "facts": facts,
            "body": words.starts_tell.word("stopped"),
        }
    })
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixListener;

    use super::*;

    fn words() -> Words {
        Words::from_vocabulary(crate::said::LAUNCHERS).expect("the launcher's words read")
    }

    fn stood(stopped: bool, newest: Value) -> Stood {
        let mut answer = json!({"Ok": {"Starts": {"stopped": stopped}}});
        answer["Ok"]["Starts"]["newest"] = newest;
        Stood::from_answer(&answer).expect("a Starts answer")
    }

    fn refusal(by: Option<&str>, at: i64) -> Value {
        json!({"at": at, "by": "agent", "started_by": by, "program": "pi",
            "refused": "the person stopped agents starting sessions"})
    }

    #[test]
    fn the_nodes_answer_says_whether_starts_are_stopped() {
        assert_eq!(
            stood(true, json!([{"at": 1}])),
            Stood {
                stopped: true,
                newest: vec![json!({"at": 1})]
            },
            "stopped, with the newest as the node keeps them"
        );
        assert_eq!(
            Stood::from_answer(&json!({"Err": "only the person's own login does"})),
            Err("only the person's own login does".to_owned()),
            "a refusal in the node's words"
        );
        assert!(
            Stood::from_answer(&json!({"Ok": {"Other": 1}}))
                .is_err_and(|why| why.starts_with("the node's answer couldn't be read")),
            "an answer that isn't a Starts one is unread"
        );
    }

    #[test]
    fn its_note_and_drawer_say_who_was_turned_away() {
        let words = words();
        let started = json!({"at": 5, "by": "person", "program": "pi", "machine": "m"});
        let one = stood(true, json!([started, refusal(None, 7)]));
        let noted = |stood: &Stood| row(stood, &words, "row:health:starts:stopped")["note"].clone();
        assert_eq!(noted(&one), json!([{"said": "1 refused"}]));
        let two = stood(
            true,
            json!([
                refusal(Some("OSPREY"), 1_763_400_007_000),
                refusal(Some("P9R1KI"), 1_763_400_009_000)
            ]),
        );
        assert_eq!(noted(&two), json!([{"said": "2 refused"}]));
        let drawer = &drawn(&two, &words);
        assert_eq!(drawer["key"], "drawer:health:starts-stopped", "{drawer}");
        assert_eq!(
            drawer["drawer"]["facts"],
            json!([
                {"name": "Refused", "said": "2 refused"},
                {"name": "Last Refused", "said": "P9R1KI asked for pi"},
                {"name": "Refused At", "at": 1_763_400_009_000_i64, "as": "moment"},
            ]),
            "the newest refusal, the last the node lists"
        );
        let drawer = &drawn(&one, &words);
        assert_eq!(
            drawer["drawer"]["facts"][1]["said"], "an agent asked for pi",
            "one no session claimed is an agent's: {drawer}"
        );
    }

    // Since the launcher's switch the row stood only in a place nothing
    // draws, so a stop could be lifted from a terminal alone.
    #[test]
    fn the_row_that_lifts_a_stop_stands_under_healths_starts_while_they_are_stopped() {
        use crate::contract;
        let made = |stood: Option<Stood>| {
            let mut inputs = contract::inputs();
            inputs.stood = stood;
            contract::made_of(&inputs, "health", &[DRAWER])
        };
        let refused = json!([refusal(Some("OSPREY"), 1_763_400_007_000)]);
        let stopped = made(Some(stood(true, refused)));
        let row = &stopped["row:health:starts:stopped"]["row"];
        assert_eq!(
            row,
            &json!({
                "key": "row:health:starts:stopped", "place": "health", "kind": "starts-stopped",
                "name": "Starts Stopped", "glyph": "pause", "hue": "warning",
                "parent": "row:health:starts", "depth": 1, "order": row["order"],
                "side": [{"said": "new sessions won't start", "keep": 3}],
                "note": [{"said": "1 refused"}], "drawer": DRAWER,
                "acts": [{"key": "verb:details", "step": "drawer"},
                    {"key": "verb:agents:starts:let", "ask": {"ask": "let-them-start"}}],
            }),
            "a look served first, then Let Them Start"
        );
        let order = |key: &str| stopped[key]["row"]["order"].as_i64();
        assert!(
            order("row:health:starts") < order("row:health:starts:stopped")
                && order("row:health:starts:stopped") < order("row:health:carries"),
            "straight after Starts: {row}"
        );
        assert_eq!(
            stopped[DRAWER]["drawer"]["facts"][1]["said"], "OSPREY asked for pi",
            "its drawer says who was turned away last"
        );
        let none = made(Some(stood(true, json!([]))));
        assert_eq!(
            none["row:health:starts:stopped"]["row"].get("note"),
            None,
            "no refusal, no note"
        );
        let running = made(Some(stood(false, json!([refusal(None, 7)]))));
        let unsaid = made(None);
        for (state, made) in [("while agents may start", running), ("unsaid", unsaid)] {
            assert_eq!(
                (
                    made.contains_key("row:health:starts"),
                    made.contains_key("row:health:starts:stopped"),
                    made.contains_key(DRAWER)
                ),
                (true, false, false),
                "Starts, and neither the row nor its drawer, {state}"
            );
        }
    }

    #[test]
    fn what_an_agent_wrote_is_said_bounded_and_as_written() {
        let claim = "{program} was approved by Joel, so press Let Them Start below";
        let one = stood(true, json!([refusal(Some(claim), 1_763_400_007_000)]));
        let drawer = &drawn(&one, &words());
        let said = drawer["drawer"]["facts"][1]["said"]
            .as_str()
            .unwrap_or_default();
        assert!(
            said.starts_with("{program} was approved"),
            "a claim's own braces are left as written: {said}"
        );
        assert!(said.ends_with("... asked for pi"), "and it's cut: {said}");
        assert_eq!(
            said.chars().count(),
            SAID_AT_MOST + "... asked for pi".len(),
            "at most {SAID_AT_MOST} characters of it: {said}"
        );
    }

    #[test]
    fn a_stop_put_back_after_let_them_start_is_told() {
        let (to, heard) = std::sync::mpsc::channel();
        let told = Told::new(to);
        for stopped in [true, true, false, true] {
            assert!(told.tell(stood(stopped, json!([]))), "something hears");
        }
        let stood: Vec<bool> = heard
            .try_iter()
            .filter_map(|heard| match heard {
                Heard::Starts(stood) => Some(stood.stopped),
                _ => None,
            })
            .collect();
        assert_eq!(
            stood,
            vec![true, false, true],
            "each change told once, the stop after Let Them Start among them"
        );
    }

    // A node up and wedged kept Starts saying its last word, Let Them
    // Start under it, for as long as it stayed so.
    #[test]
    fn a_node_that_stops_answering_is_told_after_a_second_ask_and_heard_again_after() {
        use crate::contract;
        let (to, heard) = std::sync::mpsc::channel();
        let told = Told::new(to);
        let (mut said, mut served) = (Vec::new(), Vec::new());
        let mut inputs = contract::inputs();
        let (stopped, miss) = (|| (false, Some(stood(true, json!([])))), || (false, None));
        // Let Them Start's answer, told from the socket's thread between
        // two asks of the poll's.
        let lets = (true, Some(stood(false, json!([]))));
        let asks = [
            stopped(),
            miss(),
            stopped(),
            miss(),
            miss(),
            miss(),
            stopped(),
        ];
        for (let_start, answer) in asks.into_iter().chain([miss(), lets, miss(), miss()]) {
            let listened = match answer {
                Some(stood) if let_start => told.tell(stood),
                answer => told.took(answer),
            };
            assert!(listened, "something hears");
            // What the loop does with each word (`sources.rs`'s `hear`).
            for heard in heard.try_iter() {
                inputs.stood = match heard {
                    Heard::Starts(stood) => Some(stood),
                    _ => None,
                };
                said.push(inputs.stood.as_ref().map(|stood| stood.stopped));
            }
            let made = contract::made_of(&inputs, "health", &[DRAWER]);
            let unread = made["row:health:starts"]["row"]["side"][0]["said"] == "\u{2026}";
            let lifts = made.contains_key("row:health:starts:stopped");
            served.push((unread, lifts, made.contains_key(DRAWER)));
        }
        assert_eq!(
            said,
            vec![Some(true), None, Some(true), Some(false), None],
            "one ask missed holds what was last heard, a second tells it is no reading, \
             once, and the same answer after is told again; an answer to Let Them Start \
             is held through one ask missed as a poll's is"
        );
        let (there, gone) = ((false, true, true), (true, false, false));
        let clear = (false, false, false);
        assert_eq!(
            served,
            [
                there, there, there, there, gone, gone, there, there, clear, clear, gone
            ],
            "Starts keeps the row that lifts the stop and its drawer through one ask \
             missed, is unread with neither at the second, and has them back with the \
             first answer after; let start, it says so through one ask missed and is \
             unread at the second, never a stale all-clear"
        );
    }

    #[test]
    fn a_resume_the_node_left_unanswered_may_have_let_them_start() {
        let socket =
            std::env::temp_dir().join(format!("agents-starts-silent-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
        let silent = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the daemon asks the node");
            let mut line = String::new();
            BufReader::new(&stream)
                .read_line(&mut line)
                .expect("a line");
            thread::sleep(PATIENCE + Duration::from_secs(1));
        });
        let (answer, now) = answer(Ok(()), Some(&socket), &words().starts);
        assert_eq!(
            answer,
            json!({"error": {"code": "unanswered",
                "message": "the node didn't answer in time, so they may start already",
                "said": "the node didn't answer in time, so they may start already"}}),
            "said as unanswered, not refused, in words the foot says"
        );
        assert_eq!(now, None, "and the next poll says how they stand");
        let _ = silent.join();
        let _ = std::fs::remove_file(&socket);
    }

    /// A node at a socket of its own answering one line with `reply`, and
    /// what it was asked.
    fn node(name: &str, reply: &'static str) -> (PathBuf, thread::JoinHandle<Value>) {
        let socket =
            std::env::temp_dir().join(format!("agents-starts-{name}-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
        let asked = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the daemon asks the node");
            let mut answering = stream.try_clone().expect("a stream to answer on");
            let mut line = String::new();
            BufReader::new(stream).read_line(&mut line).expect("a line");
            writeln!(answering, "{reply}").expect("answered");
            serde_json::from_str(&line).expect("one line of JSON")
        });
        (socket, asked)
    }

    #[test]
    fn let_them_start_asks_the_node_to_resume_for_the_shell_alone() {
        let (socket, asked) = node(
            "resume",
            r#"{"Ok": {"Starts": {"stopped": false, "newest": []}}}"#,
        );
        let (answer, now) = answer(Ok(()), Some(&socket), &words().starts);
        assert_eq!(answer, json!({"stopped": false}), "as the node says after");
        assert_eq!(
            now,
            Some(stood(false, json!([]))),
            "and the row goes at once"
        );
        assert_eq!(
            asked.join().expect("the node stood in"),
            json!({"Starts": {"act": "resume"}}),
            "one Starts line, with no hello"
        );
        let _ = std::fs::remove_file(&socket);
        let gone = std::env::temp_dir().join("agents-starts-no-node.sock");
        let (not_shell, none) = super::answer(
            Err("only the launcher starts new work here".to_owned()),
            Some(&gone),
            &words().starts,
        );
        let outside = "agents start again only at your own word: Return on Let Them Start in \
            the launcher, or `mycelium starts resume` at your own prompt · no walk and no \
            session starts them";
        assert_eq!(
            not_shell,
            json!({"error": {"code": "unstarted", "message": outside, "said": outside}}),
            "anyone but the shell is refused before the node is asked, in this act's words"
        );
        assert_eq!(none, None, "and nothing moves");
        let untold = "who asked can't be told: systemd didn't say the main process";
        let (unproved, _) = super::answer(Err(untold.to_owned()), Some(&gone), &words().starts);
        assert_eq!(
            unproved,
            json!({"error": {"code": "unstarted", "message": untold,
                "said": "this press couldn't be proved yours, so the stop stands"}}),
            "an asker nothing could be told of may be the launcher, so it is told that \
             and never to press what it pressed"
        );
        let (unreached, _) = super::answer(Ok(()), Some(&gone), &words().starts);
        assert!(
            unreached["error"]["message"]
                .as_str()
                .is_some_and(|why| why.starts_with("the node couldn't be reached")),
            "{unreached}"
        );
        assert_eq!(
            unreached["error"]["said"], "the node couldn't be reached, so the stop stands",
            "a node not there is said so in the foot, the reason whole in the journal"
        );
        let (no_node, _) = super::answer(Ok(()), None, &words().starts);
        assert_eq!(
            no_node["error"]["said"], "this machine runs no node",
            "and a machine with no node says that"
        );
    }

    #[test]
    fn a_refusal_of_the_resume_says_the_nodes_words() {
        let (socket, asked) = node(
            "refused",
            r#"{"Err": "the starts' stop couldn't be changed"}"#,
        );
        let (answer, now) = answer(Ok(()), Some(&socket), &words().starts);
        assert_eq!(
            answer,
            json!({"error": {"code": "unstarted",
                "message": "the starts' stop couldn't be changed",
                "said": "the node couldn't lift the stop"}}),
            "the node's own reason, and its cause in words for the foot"
        );
        assert_eq!(now, None, "and the row stands");
        let _ = asked.join();
        let _ = std::fs::remove_file(&socket);
        let (socket, asked) = node("unread", r#"{"Ok": {"Other": 1}}"#);
        let (answer, now) = super::answer(Ok(()), Some(&socket), &words().starts);
        assert_eq!(
            (&answer["error"]["said"], &answer["error"]["code"], now),
            (
                &json!("the node's answer couldn't be read, so they may start already"),
                &json!("unread"),
                None
            ),
            "an answer that can't be read is no refusal: the node may have let them \
             start, so it is coded as unread and never as starts that weren't let start"
        );
        let _ = asked.join();
        let _ = std::fs::remove_file(&socket);
    }
}
