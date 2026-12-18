//! One entry of a session's record as what it holds, with nothing
//! drawn: who said it, when, and each thing said in the order it
//! was. A page made its lines straight from pi's log, so whatever
//! showed a session's talk had to be that page, cut to its rows and
//! its width. The window is to hold a session as a buffer of its
//! own drawing (Joel, 2026-12-14: "treat a session as a ostiole
//! buffer in reality"), and reads the talk through this.
//!
//! An entry is named by the id pi's log gives it, the same from a
//! log here and from a node that says another machine's, which is
//! what a line a session is still writing is joined to it by. One
//! entry of the model's holds what it thought, its words and each
//! tool it called, so an entry is its parts. What a tool printed
//! and the summary the model was given are held as far as the
//! line says them: a node says another machine's entries lean,
//! and those come short of both. An entry says which it came as
//! (`Came`), so whoever draws a call never shows one a node said
//! lean as one that printed nothing, and knows which entry gains
//! by being asked for whole. What the model thought is held
//! whole from a log here, and from a node as far as the far
//! machine's harness keeps it in a lean entry, which one from
//! before 2026-12-14 doesn't. A picture is held as that it was
//! there, and never its bytes.

use serde_json::Value;

use crate::wrote;

mod branch;
mod here;
mod read;
mod why;
mod writing;

pub(in crate::record) use branch::Branch;
pub(in crate::record) use here::Gained;
pub use here::{Before, Stretch};
pub use read::{Said, Talk};
pub use why::Why;
pub use writing::Writing;

/// One entry of a record.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Its id in pi's log.
    pub id: String,
    /// The entry it follows, by its id: none for a record's first.
    pub follows: Option<String>,
    /// When it was written, in milliseconds since 1970 began, where
    /// the log kept that.
    pub at: Option<i64>,
    /// How much of what its log holds of it this is.
    pub came: Came,
    /// What it holds, in the order it does: none for most, which
    /// are the harness's own notes of a session.
    pub parts: Vec<Part>,
}

/// One thing an entry holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// What Joel typed: where pi put a skill's page in place of
    /// the name he asked for it by, the line he typed.
    Person(String),
    /// What was said to the session that he didn't type: a peer's
    /// message, a job's report, the harness's word.
    Heard(String),
    /// What the model wrote.
    Model(String),
    /// What the model thought, which pi's screen shows above the
    /// words and the calls it led to, and where it is among them.
    Thought(String),
    /// That a picture was there, in what was said to the session
    /// or what a tool printed, and the type its bytes are of. It
    /// comes after the part it was given with, which says whose
    /// it was: a `Person` or a `Heard` that is empty where it was
    /// given with no words, the one place either is held empty.
    Pictured { kind: String },
    /// A tool the model called, and what it was called with.
    Call {
        tool: String,
        /// The call's own id, which what the tool printed names.
        call: String,
        given: Value,
    },
    /// What a tool printed for a call.
    Result {
        tool: String,
        call: String,
        failed: bool,
        printed: Printed,
    },
    /// A summary the model was given in place of the talk before.
    Compacted {
        /// How much of the talk the model held before it.
        tokens: Option<u64>,
        summary: String,
    },
    /// A command he ran himself at pi's line, and what it ended
    /// with where pi kept that.
    Ran { command: String, code: Option<i64> },
    /// That a turn of the model's ended before it was done:
    /// stopped, or `failed` by its provider, and what pi said of
    /// it, which is nothing where the log kept none.
    Halted { failed: bool, said: String },
}

/// What the far machine's harness says on a lean entry it left
/// nothing out of and cut nothing of, of what an entry here holds:
/// a key of its own beside pi's, said true or not at all.
const LEAN_WHOLE: &str = "leanWhole";

/// A way to read a record's line as an entry, given the entry
/// before it: as a log's own ([`Entry::of`]) or as a node's reader
/// says one lean.
pub(in crate::record) type Reads = fn(&str, Option<&str>) -> Option<Entry>;

/// How much of what its log holds of it an entry came with: the
/// one place that says an entry is short, whichever part of it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came {
    /// All a record holds of an entry.
    Whole,
    /// As a node says another machine's entries, where the far
    /// machine's harness left something out of this one or does
    /// not say: what a tool printed (none of a call that passed,
    /// and of one that failed its start), all but the start of
    /// each long thing a call was given and what it was given
    /// that is no text, a summary's words. The log on the
    /// session's machine holds the rest, and the entry asked for
    /// whole comes with it.
    Lean,
}

/// What a tool printed for a call, as far as an entry holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Printed {
    /// All the entry's line says of it, which is nothing where
    /// the tool printed none: of an entry that came lean, as
    /// little as such a line says.
    Whole(String),
    /// Its start, where an entry asked for whole printed more
    /// than one is held to ([`PRINT`]): `more` bytes of it follow
    /// in the log on the session's machine.
    Cut { held: String, more: usize },
}

/// The most an entry asked for whole holds of what one tool
/// printed, in bytes: some five times what pi itself gives a model of
/// a command's print, so that what a tool of another make
/// printed by the megabyte is no megabyte in a buffer.
pub const PRINT: usize = 256 * 1024;

impl Printed {
    /// What is held of it.
    pub fn held(&self) -> &str {
        let (Self::Whole(held) | Self::Cut { held, .. }) = self;
        held
    }
}

impl Entry {
    /// This entry with what each tool printed in it held to
    /// [`PRINT`], cut where a character ends.
    pub(in crate::record) fn bounded(mut self) -> Self {
        for part in &mut self.parts {
            let Part::Result { printed, .. } = part else {
                continue;
            };
            let whole = printed.held();
            let mut kept = PRINT.min(whole.len());
            while !whole.is_char_boundary(kept) {
                kept -= 1;
            }
            if kept < whole.len() {
                let (held, more) = (whole[..kept].to_owned(), whole.len() - kept);
                *printed = Printed::Cut { held, more };
            }
        }
        self
    }

    /// The entry `line` is, as pi's log keeps one, given after the
    /// entry `before`: none for a line that is no entry, as a log's
    /// first is, which names its session.
    pub fn of(line: &str, before: Option<&str>) -> Option<Self> {
        Self::read(line, before).map(|(entry, _)| entry)
    }

    /// The entry `line` is, as a node's reader says one lean: it
    /// came whole only where the reader says it left nothing out
    /// of it, and one from a reader before that word says none.
    pub(in crate::record) fn lean(line: &str, before: Option<&str>) -> Option<Self> {
        let (entry, whole) = Self::read(line, before)?;
        let came = if whole { Came::Whole } else { Came::Lean };
        Some(Self { came, ..entry })
    }

    /// The entry `line` is, read as a log's own, and whether a
    /// lean reader says on it that it left nothing out of it.
    fn read(line: &str, before: Option<&str>) -> Option<(Self, bool)> {
        let entry: Value = serde_json::from_str(line).ok()?;
        let id = entry["id"]
            .as_str()
            .filter(|_| entry["type"] != "session")?;
        // An entry that says nothing of what it follows follows the
        // one before it, as every entry did before pi kept branches.
        let follows = match entry.get("parentId") {
            Some(follows) => follows.as_str(),
            None => before,
        };
        let stamps = [&entry["message"]["timestamp"], &entry["timestamp"]];
        let read = Self {
            id: id.to_owned(),
            follows: follows.map(str::to_owned),
            at: stamps.into_iter().find_map(moment),
            came: Came::Whole,
            parts: held(&entry),
        };
        Some((read, entry[LEAN_WHOLE] == true))
    }
}

/// What an entry holds: nothing unless it is something said to the
/// session, something its model said, what a tool printed, a
/// command he ran himself or a summary the model was given in
/// place of the talk.
fn held(entry: &Value) -> Vec<Part> {
    let message = &entry["message"];
    match (entry["type"].as_str(), message["role"].as_str()) {
        (Some("message"), Some("user")) => {
            let content = &message["content"];
            let text = text(content);
            if wrote::own(&text) {
                let typed = wrote::skill_typed(&text).unwrap_or(text);
                said(Part::Person, typed, content)
            } else {
                said(Part::Heard, text, content)
            }
        }
        (Some("message"), Some("assistant")) => {
            let said = answered(&message["content"]).into_iter();
            said.chain(halted(message)).collect()
        }
        // What he ran printed to his screen, and a page never
        // showed what a command printed: a node says none of it.
        (Some("message"), Some("bashExecution")) => {
            let command = word(&message["command"]);
            let code = message["exitCode"].as_i64();
            let ran = (!command.trim().is_empty()).then_some(Part::Ran { command, code });
            ran.into_iter().collect()
        }
        (Some("message"), Some("toolResult")) => {
            let result = Part::Result {
                tool: word(&message["toolName"]),
                call: word(&message["toolCallId"]),
                failed: message["isError"] == true,
                printed: Printed::Whole(text(&message["content"])),
            };
            with(vec![result], &message["content"])
        }
        // What an extension said to the model is on his screen only
        // where it says so: the rest is the model's alone to read.
        (Some("custom_message"), _) if entry["display"] == true => {
            said(Part::Heard, text(&entry["content"]), &entry["content"])
        }
        (Some("compaction"), _) => vec![Part::Compacted {
            tokens: entry["tokensBefore"].as_u64(),
            summary: word(&entry["summary"]),
        }],
        _ => Vec::new(),
    }
}

/// How a turn of the model's ended, where it didn't end itself: pi
/// keeps why each stopped, and of one that was stopped or failed
/// what it said of that, which its screen says under the turn.
fn halted(message: &Value) -> Option<Part> {
    let failed = match message["stopReason"].as_str()? {
        "aborted" => false,
        "error" => true,
        _ => return None,
    };
    let said = word(&message["errorMessage"]);
    Some(Part::Halted { failed, said })
}

/// A word of the log's, or none where it keeps something else.
fn word(kept: &Value) -> String {
    kept.as_str().unwrap_or_default().to_owned()
}

/// What was said to the session in `content`: its `text` as the
/// `part` it is, then each picture given with it. Words that say
/// nothing are no part, but where a picture was given with them:
/// they are then held empty, so a picture given alone still comes
/// after the part that says whose it was.
fn said(part: fn(String) -> Part, text: String, content: &Value) -> Vec<Part> {
    let pictures = with(Vec::new(), content);
    let text = if text.trim().is_empty() {
        String::new()
    } else {
        text
    };
    let said = (!text.is_empty() || !pictures.is_empty()).then(|| part(text));
    said.into_iter().chain(pictures).collect()
}

/// `parts` and, after them, each picture `content` holds, as that
/// it was there: a picture is megabytes a talk shown never draws
/// from a log, and a result that was only one printed something.
fn with(mut parts: Vec<Part>, content: &Value) -> Vec<Part> {
    let picture = |block: &Value| {
        let kind = word(&block["mimeType"]);
        (block["type"] == "image").then_some(Part::Pictured { kind })
    };
    let blocks = content.as_array().map(Vec::as_slice).unwrap_or_default();
    parts.extend(blocks.iter().filter_map(picture));
    parts
}

/// The blocks of a message's content that are a part: its text,
/// whether pi kept it bare or in blocks, what the model thought
/// and its calls.
fn blocks(content: &Value) -> Vec<Part> {
    fn block(block: &Value) -> Option<Part> {
        let words = |kept: &str, part: fn(String) -> Part| {
            let kept = block[kept].as_str();
            kept.map(|kept| part(kept.to_owned()))
        };
        match block["type"].as_str()? {
            "text" => words("text", Part::Model),
            // One its provider kept back says no thought of its
            // own, and a node says none of it either.
            "thinking" if block["redacted"] != true => words("thinking", Part::Thought),
            "toolCall" => Some(Part::Call {
                tool: word(&block["name"]),
                call: word(&block["id"]),
                given: block["arguments"].clone(),
            }),
            _ => None,
        }
    }
    match content {
        Value::String(text) => vec![Part::Model(text.clone())],
        Value::Array(blocks) => blocks.iter().filter_map(block).collect(),
        _ => Vec::new(),
    }
}

/// The text a message holds, its blocks each from a line of its own.
fn text(content: &Value) -> String {
    let texts = blocks(content).into_iter().filter_map(|part| match part {
        Part::Model(text) => Some(text),
        _ => None,
    });
    texts.collect::<Vec<String>>().join("\n")
}

/// A turn of the model's: what it thought, what it wrote and each
/// tool it called, in the order it did. Words that say nothing
/// are no part.
fn answered(content: &Value) -> Vec<Part> {
    let says = |part: &Part| {
        let (Part::Model(words) | Part::Thought(words)) = part else {
            return true;
        };
        !words.trim().is_empty()
    };
    blocks(content).into_iter().filter(says).collect()
}

/// The moment a log's stamp names, in milliseconds since 1970
/// began: pi keeps a message's as that number, and every entry's
/// as the day and the time of day at Greenwich, to the millisecond.
fn moment(stamp: &Value) -> Option<i64> {
    if let Some(millis) = stamp.as_i64() {
        return Some(millis);
    }
    let (day, time) = stamp.as_str()?.strip_suffix('Z')?.split_once('T')?;
    // No number past what its place can hold is counted with.
    let number = |(digits, most): (&str, i64)| {
        let number = digits.parse::<i64>().ok();
        number.filter(|number| (0..=most).contains(number))
    };
    let (time, part) = time.split_once('.').unwrap_or((time, "0"));
    let places = day.splitn(3, '-').chain(time.splitn(3, ':'));
    let mut places = places.zip([9_999, 12, 31, 23, 59, 60]).map(number);
    let mut place = || places.next().flatten();
    let (year, month, day) = (place()?, place()?, place()?);
    let (hour, minute, second) = (place()?, place()?, place()?);
    // The days from 1970's first to the day named, by counting the
    // years from a March, so a leap day is a year's last.
    let year = if month <= 2 { year - 1 } else { year };
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let of_era = year.rem_euclid(400);
    let of_era = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    let days = year.div_euclid(400) * 146_097 + of_era - 719_468;
    let seconds = ((days * 24 + hour) * 60 + minute) * 60 + second;
    let millis = number((format!("{part:0<3}").get(..3)?, 999))?;
    Some(seconds * 1_000 + millis)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::wrote::{replied, typed};

    /// The entry `line` is, given after `e0`.
    fn entry(line: &Value) -> Entry {
        Entry::of(&line.to_string(), Some("e0")).expect("a line that is an entry")
    }

    #[test]
    fn an_entry_is_its_id_what_it_follows_and_each_thing_it_holds_in_order() {
        let turn = json!({"type": "message", "id": "e2", "parentId": "e1",
        "timestamp": "2026-12-10T21:40:26.737Z",
        "message": {"role": "assistant", "timestamp": 1_796_938_819_568_i64, "content": [
            {"type": "thinking", "thinking": "He wants the gate run."},
            {"type": "text", "text": "I run it.\n\nThen I read it."},
            {"type": "text", "text": " \n"},
            {"type": "thinking", "thinking": "\n "},
            {"type": "thinking", "thinking": "Kept back.", "redacted": true},
            {"type": "toolCall", "id": "c1", "name": "bash",
                "arguments": {"command": "make gate", "timeout": 60}},
            {"type": "thinking", "thinking": "Its log says how it went."},
            {"type": "toolCall", "id": "c2", "name": "read",
                "arguments": {"path": "gate.log"}},
        ]}});
        let held = Entry {
            id: "e2".to_owned(),
            follows: Some("e1".to_owned()),
            at: Some(1_796_938_819_568),
            came: Came::Whole,
            parts: vec![
                Part::Thought("He wants the gate run.".to_owned()),
                Part::Model("I run it.\n\nThen I read it.".to_owned()),
                Part::Call {
                    tool: "bash".to_owned(),
                    call: "c1".to_owned(),
                    given: json!({"command": "make gate", "timeout": 60}),
                },
                Part::Thought("Its log says how it went.".to_owned()),
                Part::Call {
                    tool: "read".to_owned(),
                    call: "c2".to_owned(),
                    given: json!({"path": "gate.log"}),
                },
            ],
        };
        assert_eq!(entry(&turn), held, "each whole, where it was thought");
        let session = json!({"type": "session", "id": "s1"}).to_string();
        assert_eq!(Entry::of(&session, None), None, "a log's first line");
        assert_eq!(Entry::of("{\"id\": 4}", None), None, "no id of a log's");
        assert_eq!(Entry::of("half a li", None), None, "no line of a log's");
    }

    #[test]
    fn an_entry_follows_the_one_it_names_or_the_one_before_it_or_none() {
        let follows = |line: Value| entry(&line).follows;
        let mut named = typed("e3", "Run the gate");
        assert_eq!(follows(named.clone()).as_deref(), Some("e0"), "unsaid");
        named["parentId"] = json!("e1");
        assert_eq!(follows(named.clone()).as_deref(), Some("e1"), "named");
        named["parentId"] = Value::Null;
        assert_eq!(follows(named), None, "a record's first says so");
    }

    #[test]
    fn what_was_said_to_a_session_is_his_only_where_he_typed_it() {
        let parts = |line: Value| entry(&line).parts;
        let his = [Part::Person("Run the gate".to_owned())];
        assert_eq!(parts(typed("e1", "Run the gate")), his, "what he typed");
        let job = "[Automated message, no human input: carry on]";
        let heard = [Part::Heard(job.to_owned())];
        assert_eq!(parts(typed("e1", job)), heard, "said in his place");
        let shown = |display: bool| {
            json!({"type": "custom_message", "id": "e1", "customType": "mesh",
                "display": display, "content": "A peer's word."})
        };
        let peer = [Part::Heard("A peer's word.".to_owned())];
        assert_eq!(parts(shown(true)), peer, "what his screen shows");
        assert_eq!(parts(shown(false)), [], "the model's alone to read");
        assert_eq!(parts(typed("e1", " \n")), [], "nothing typed");
        let note = json!({"type": "custom", "id": "e1", "customType": "standing"});
        assert_eq!(parts(note), [], "a note of the harness's own");
        assert_eq!(parts(replied("e1", "")), [], "a turn that says nothing");
    }

    #[test]
    fn a_picture_is_held_as_that_it_was_there_after_what_it_was_given_with() {
        let picture =
            |kind: &str| json!({"type": "image", "data": "cGljdHVyZWQ=", "mimeType": kind});
        let pictured = |kind: &str| Part::Pictured {
            kind: kind.to_owned(),
        };
        let parts = |line: Value| entry(&line).parts;
        let mut his = typed("e1", "");
        let look = json!({"type": "text", "text": "Look at this"});
        his["message"]["content"] = json!([picture("image/png"), look, picture("image/jpeg")]);
        let said = Part::Person("Look at this".to_owned());
        let held = [said, pictured("image/png"), pictured("image/jpeg")];
        assert_eq!(parts(his.clone()), held, "his words, then each picture");
        his["message"]["content"] = json!([picture("image/png")]);
        let alone = [Part::Person(String::new()), pictured("image/png")];
        assert_eq!(parts(his.clone()), alone, "one he gave alone is his");
        his["message"]["content"] = json!([{"type": "text", "text": " \n"}]);
        assert_eq!(parts(his), [], "no words and no picture are no part");
        let shot = json!({"type": "message", "id": "e1", "message": {"role": "toolResult",
            "toolCallId": "c1", "toolName": "read", "content": [picture("image/webp")]}});
        let result = Part::Result {
            tool: "read".to_owned(),
            call: "c1".to_owned(),
            failed: false,
            printed: Printed::Whole(String::new()),
        };
        let held = [result, pictured("image/webp")];
        assert_eq!(parts(shot), held, "a result that was only a picture");
        let shown = |display: bool| {
            json!({"type": "custom_message", "id": "e1", "customType": "look",
                "display": display, "content": [picture("image/png")]})
        };
        let heard = [Part::Heard(String::new()), pictured("image/png")];
        assert_eq!(parts(shown(true)), heard, "one shown him was heard");
        assert_eq!(parts(shown(false)), [], "one the model alone was given");
    }

    #[test]
    fn what_a_tool_printed_and_a_summary_are_held_as_far_as_the_line_says_them() {
        let parts = |line: Value| entry(&line).parts;
        let printed = |failed: Value, content: Value| {
            json!({"type": "message", "id": "e1", "message": {"role": "toolResult",
                "toolCallId": "c1", "toolName": "bash", "isError": failed,
                "content": content}})
        };
        let result = |failed: bool, printed: Printed| {
            [Part::Result {
                tool: "bash".to_owned(),
                call: "c1".to_owned(),
                failed,
                printed,
            }]
        };
        let whole = |held: &str| Printed::Whole(held.to_owned());
        let said = json!([{"type": "text", "text": "one"}, {"type": "text", "text": "two"}]);
        let failed = printed(json!(true), said);
        assert_eq!(parts(failed.clone()), result(true, whole("one\ntwo")));
        let passed = printed(Value::Null, Value::Null);
        let none = result(false, whole(""));
        assert_eq!(parts(passed.clone()), none, "one that printed nothing");
        // One a node said lean holds what its line says, and came
        // short unless the far reader says it left nothing out.
        let read = entry(&passed);
        assert_eq!(read.came, Came::Whole, "a log's own line");
        let lean = |says: Value| {
            let mut line = passed.clone();
            line["leanWhole"] = says;
            Entry::lean(&line.to_string(), Some("e0")).expect("an entry said lean")
        };
        let short = Entry {
            came: Came::Lean,
            ..read.clone()
        };
        assert_eq!(lean(Value::Null), short, "one the reader says nothing of");
        assert_eq!(lean(json!(false)), short, "one it says is not whole");
        assert_eq!(lean(json!("true")), short, "one that says so as text");
        assert_eq!(lean(json!(true)), read, "one it left nothing out of");
        let mut own = passed.clone();
        own["leanWhole"] = json!(false);
        assert_eq!(entry(&own), read, "a log's own line, whatever it says");
        assert_eq!(Entry::lean("half a li", None), None, "no line of a log's");
        let summed = |tokens: Value, summary: Value| {
            json!({"type": "compaction", "id": "e1", "tokensBefore": tokens,
                "summary": summary})
        };
        let summary = |tokens: Option<u64>, summary: &str| {
            [Part::Compacted {
                tokens,
                summary: summary.to_owned(),
            }]
        };
        let whole = summed(json!(398_013), json!("## Goal"));
        assert_eq!(parts(whole), summary(Some(398_013), "## Goal"));
        let short = summed(Value::Null, Value::Null);
        assert_eq!(parts(short), summary(None, ""), "one said short");
    }

    #[test]
    fn what_a_tool_printed_past_what_an_entry_holds_is_cut_where_a_character_ends() {
        let bounded = |print: &str| {
            let said = json!({"role": "toolResult", "toolCallId": "c1", "toolName": "bash",
                "content": [{"type": "text", "text": print}]});
            let line = json!({"type": "message", "id": "e1", "message": said});
            match entry(&line).bounded().parts.pop() {
                Some(Part::Result { printed, .. }) => printed,
                other => panic!("what a tool printed is one part, not {other:?}"),
            }
        };
        let most = "a".repeat(PRINT);
        assert_eq!(
            bounded(&most),
            Printed::Whole(most.clone()),
            "the most held"
        );
        let (held, more) = (most.clone(), 3);
        let longer = bounded(&format!("{most}bcd"));
        assert_eq!(
            longer,
            Printed::Cut { held, more },
            "and three bytes past it"
        );
        // A character of two bytes that the bound falls within is
        // none of what is held.
        let wide = format!("a{}", "é".repeat(PRINT / 2));
        let (held, more) = (wide[..PRINT - 1].to_owned(), 2);
        assert_eq!(
            bounded(&wide),
            Printed::Cut { held, more },
            "no half character"
        );
        let typed = entry(&typed("e1", &format!("{most}bcd")));
        assert_eq!(typed.clone().bounded(), typed, "no other part is cut");
    }

    #[test]
    fn a_command_he_ran_and_how_a_turn_ended_early_are_parts_of_their_own() {
        let parts = |message: Value| {
            entry(&json!({"type": "message", "id": "e1",
            "message": message}))
            .parts
        };
        let ran = |code: Value| {
            json!({"role": "bashExecution", "command": "make gate",
                "output": "ok", "exitCode": code})
        };
        let command = "make gate".to_owned();
        let held = |code| {
            [Part::Ran {
                command: command.clone(),
                code,
            }]
        };
        assert_eq!(parts(ran(json!(2))), held(Some(2)), "what it ended with");
        assert_eq!(parts(ran(Value::Null)), held(None), "one that kept no end");
        let blank = json!({"role": "bashExecution", "command": "\n"});
        assert_eq!(parts(blank), [], "nothing ran");
        let turn = |ended: &str| {
            json!({"role": "assistant", "stopReason": ended,
                "errorMessage": "Operation aborted",
                "content": [{"type": "text", "text": "I run the"}]})
        };
        let wrote = Part::Model("I run the".to_owned());
        let said = "Operation aborted".to_owned();
        let halted = |failed| Part::Halted {
            failed,
            said: said.clone(),
        };
        let stopped = [wrote.clone(), halted(false)];
        assert_eq!(parts(turn("aborted")), stopped, "after what it wrote");
        assert_eq!(
            parts(turn("error")),
            [wrote.clone(), halted(true)],
            "failed"
        );
        assert_eq!(parts(turn("stop")), [wrote], "one that ended itself");
    }

    #[test]
    fn an_entry_is_when_its_message_says_and_else_when_the_log_stamped_it() {
        let at = |line: Value| entry(&line).at;
        let stamped = |stamp: Value| json!({"type": "custom", "id": "e1", "timestamp": stamp});
        let moments = [
            ("1970-01-01T00:00:00.000Z", 0),
            ("2026-12-10T21:40:26.737Z", 1_796_938_826_737),
            ("2024-02-29T23:59:59.9Z", 1_709_251_199_900),
            ("2024-03-01T00:00:00Z", 1_709_251_200_000),
            ("1969-12-31T23:59:59.000Z", -1_000),
        ];
        for (stamp, millis) in moments {
            assert_eq!(at(stamped(json!(stamp))), Some(millis), "{stamp}");
        }
        let odd = [
            json!("yesterday"),
            json!("2026-12-10T21:40"),
            json!("2026-13-10T21:40:26.737Z"),
            json!("99999999999999999-01-01T00:00:00Z"),
            Value::Null,
        ];
        for odd in odd {
            assert_eq!(at(stamped(odd.clone())), None, "no moment: {odd}");
        }
        let mut message = typed("e1", "Run the gate");
        assert_eq!(at(message.clone()), None, "a log that kept none");
        message["timestamp"] = json!("2026-12-10T21:40:26.737Z");
        message["message"]["timestamp"] = json!(7);
        assert_eq!(at(message), Some(7), "the message's own, where it has one");
    }
}
