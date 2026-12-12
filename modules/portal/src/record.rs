//! One session's record as the lines of a page, in the order it
//! happened: what Joel typed, what the model wrote, and each tool the
//! model called as one line. A cell's screen is a picture of what pi
//! painted last, and holds only what scrolled by; the record is the
//! talk itself from its first word, which Vim's keys can then move
//! over, search, mark and copy as they do a file (Joel, 2026-12-10:
//! "a scrollable pi buffer so I can use solid vi motions in it and
//! history").
//!
//! A page is given the record one entry at a time, each as the line
//! of JSON pi's log keeps it as (`Page::take`), so it reads the same
//! from a log on this machine and from a node that says another
//! machine's entries. A session whose log is here is read from it
//! (`Log`), found and opened as the search across cells finds and
//! opens one (wrote.rs): by the session its name ends in, as a plain
//! file, no link followed.
//!
//! A record is no straight line: each entry names the one it
//! follows, and he may go back in a talk and carry on from there.
//! The page is the one branch the newest entry ends, from the
//! record's first, which is the talk the cell's screen shows.
//!
//! What he typed is his own alone, as the search across cells tells
//! it (`wrote::own`): what a peer, a job or the harness said to the
//! session in his place is a line of another kind, one for each, and
//! only where pi shows it on the cell's screen. What the model
//! thought and what a tool printed are no line, by the megabyte:
//! a call that failed is one, of what it printed first, since the
//! turns after it answer that.
//!
//! Where the model was given a summary in place of the talk so far,
//! the page says so in the words pi's screen does and goes on: the
//! talk before it is still above. Where the talk's start is in a
//! log that wasn't read, the page's first line says that, so a
//! page that starts later than the talk did never reads as whole.
//! Each line is one printable line, shown as text and never acted on.

use std::collections::HashMap;

use serde_json::Value;
use terminal_kit::layout::one_line;

use crate::wrote;

mod broken;
mod far;
mod log;
mod marked;
mod notes;
mod reported;
mod resumed;
mod shown;
mod told;
mod when;

pub use far::Far;
pub use log::Log;
pub use notes::Notes;
pub use shown::{Inks, Shown};

/// The squares a call's line is kept to, cut at a word: a command
/// may be a script of a thousand lines, and its start says which.
const CALL: usize = 200;

/// What a tool that reads, writes or edits a file is told the file
/// by.
const PATH: &str = "path";

/// What a page that starts later than the talk did says first.
const MISSING: &str = "The talk before this is in a log that wasn't read here.";

/// What a page says first while the talk before it is being read:
/// a record another machine holds is read from its newest, so he
/// reads where the session is before the rest has crossed.
const COMING: &str = "The talk before this is still being read.";

/// What it says first where the node went on giving none of it.
const UNREAD: &str = "The talk before this couldn't be read, and is asked for again.";

/// What it says under its last line while a record is said from
/// its start: a node or a reader from before the words that ask
/// for the newest says the whole log, and he waits on all of it
/// for where the session is, so the page says why rather than only
/// being slow. He reads such a page at its newest rows as they
/// come, so it is said there and not over the talk's first word.
const WHOLE: &str = "This talk is still being read, oldest first: a machine it comes through \
    can't give its newest first yet.";

/// What a line of the page is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Something Joel typed.
    Person,
    /// When he typed it, over its words (`when`).
    When,
    /// Something the model wrote.
    Model,
    /// A tool the model called: its name, and what it was called with.
    Tool,
    /// Something said to the session that Joel didn't type: a peer's
    /// message, a job's report, the harness's word.
    Heard,
    /// A call that failed: its tool's name, and what it printed.
    /// A job that failed is one too, by its number (`reported`).
    Failed,
    /// Where the model was given a summary in place of the talk
    /// before, which the page still holds above it.
    Compacted,
    /// That the talk began before the page does, in a log that
    /// wasn't read: the page's first line, of no entry.
    Missing,
}

/// One line of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub kind: Kind,
    /// The record's entry it is a line of, by its id, which a mark
    /// or a jump can name it by: empty for a line of no entry.
    pub at: String,
    pub text: String,
}

/// One entry of a record, as a page holds it.
#[derive(Debug)]
struct Entry {
    /// The entry it follows, by its id: none for a record's first.
    follows: Option<String>,
    /// The lines it holds, none for most.
    lines: Vec<(Kind, String)>,
}

impl Entry {
    /// Its lines as the page's, each naming it by `id`.
    fn lines<'a>(&'a self, id: &'a str) -> impl Iterator<Item = Line> + 'a {
        self.lines.iter().map(move |(kind, text)| Line {
            kind: *kind,
            at: id.to_owned(),
            text: text.clone(),
        })
    }
}

/// A session's record, as far as it was given, the oldest line first.
#[derive(Debug, Default)]
pub struct Page {
    /// Every entry given, by its id, on the branch shown or off it.
    entries: HashMap<String, Entry>,
    /// The entry given last, which the branch shown ends at.
    newest: Option<String>,
    /// The lines of the branch shown.
    lines: Vec<Line>,
    /// Whether the talk began before the first entry given.
    later: bool,
    /// What the page says of the talk before the first entry given,
    /// while that is being read.
    coming: Option<&'static str>,
    /// Whether the record is still being said from its start.
    whole: bool,
}

impl Page {
    /// Takes one entry of the record, as the line of JSON pi's log
    /// keeps it as, and says whether the page's lines changed.
    ///
    /// The page is the branch the entry given last ends: each entry
    /// names the one it follows, and where he went back in a talk and
    /// carried on from there, what he left is no line any more, as it
    /// is none on the cell's screen. An entry is taken once, as it
    /// was first given, so the logs a session rolled over through
    /// read as one record, the oldest given first: each holds the
    /// newest entries of the one before again.
    pub fn take(&mut self, entry: &str) -> bool {
        let Ok(entry) = serde_json::from_str::<Value>(entry) else {
            return false;
        };
        // A log's first line names its session, and is no entry.
        let Some(id) = entry["id"].as_str().filter(|_| entry["type"] != "session") else {
            return false;
        };
        if self.entries.contains_key(id) {
            return false;
        }
        // An entry that says nothing of what it follows follows the
        // one before it, as every entry did before pi kept branches.
        let follows = match entry.get("parentId") {
            Some(follows) => follows.as_str().map(str::to_owned),
            None => self.newest.clone(),
        };
        let carries_on = follows == self.newest;
        let entry = Entry {
            follows,
            lines: held(&entry),
        };
        let adds = !entry.lines.is_empty();
        if carries_on {
            self.lines.extend(entry.lines(id));
        }
        self.entries.insert(id.to_owned(), entry);
        self.newest = Some(id.to_owned());
        if !carries_on {
            self.lines = self.branch();
        }
        adds || !carries_on
    }

    /// Says that the talk began before the first entry given, in a
    /// log nobody could give: the page's first line says so from
    /// here on, whichever branch it shows.
    pub fn starts_later(&mut self) {
        self.later = true;
        self.lines = self.branch();
    }

    /// Says that the talk before the first entry given is being read
    /// still, or where `stalled` that it couldn't be: the page's
    /// first line says so, until a page made from all of it takes
    /// this one's place.
    pub fn starts_unread(&mut self, stalled: bool) {
        self.coming = Some(if stalled { UNREAD } else { COMING });
        self.lines = self.branch();
    }

    /// Says that the record is being said from its start, its newest
    /// last, or that it no longer is.
    pub fn comes_whole(&mut self, still: bool) {
        self.whole = still;
    }

    /// What the page says of itself under its last line, which is
    /// no line of the talk's: that it is `still` being read whole,
    /// while it is.
    pub fn foot(&self) -> Option<&'static str> {
        self.whole.then_some(WHOLE)
    }

    /// The lines of the branch the newest entry ends, from the first
    /// entry it leads back to: the record's first, or one that
    /// follows an entry never given.
    fn branch(&self) -> Vec<Line> {
        let mut back = Vec::new();
        let mut at = self.newest.as_deref();
        // No further back than there are entries, should two ever
        // each name the other.
        while let Some((id, entry)) = at.and_then(|id| Some((id, self.entries.get(id)?))) {
            if back.len() == self.entries.len() {
                break;
            }
            back.push((id, entry));
            at = entry.follows.as_deref();
        }
        let said = self.coming.or(self.later.then_some(MISSING));
        let missing = said.map(|said| Line {
            kind: Kind::Missing,
            at: String::new(),
            text: said.to_owned(),
        });
        let back = back.iter().rev();
        let held = back.flat_map(|(id, entry)| entry.lines(id));
        missing.into_iter().chain(held).collect()
    }

    pub fn lines(&self) -> &[Line] {
        &self.lines
    }
}

/// The lines an entry holds: none unless it is something said to
/// the session, something its model said, a call that failed or a
/// summary the model was given in place of the talk.
fn held(entry: &Value) -> Vec<(Kind, String)> {
    let message = &entry["message"];
    match (entry["type"].as_str(), message["role"].as_str()) {
        (Some("message"), Some("user")) => typed(message),
        (Some("message"), Some("assistant")) => answered(&message["content"]),
        (Some("message"), Some("toolResult")) if message["isError"] == true => failed(message),
        // What an extension said to the model is on his screen only
        // where it says so: the rest is the model's alone to read.
        (Some("custom_message"), _) if entry["display"] == true => heard(&text(&entry["content"])),
        (Some("compaction"), _) => vec![(Kind::Compacted, compacted(entry))],
        _ => Vec::new(),
    }
}

/// One part of what a message holds, in the order it holds them.
enum Part<'a> {
    Text(&'a str),
    Call(&'a Value),
}

/// The parts of a message's content that are a line of the page:
/// its text, whether pi kept it bare or in blocks, and its calls.
/// What the model thought and a picture he gave are neither.
fn parts(content: &Value) -> Vec<Part<'_>> {
    fn part(block: &Value) -> Option<Part<'_>> {
        match block["type"].as_str()? {
            "text" => block["text"].as_str().map(Part::Text),
            "toolCall" => Some(Part::Call(block)),
            _ => None,
        }
    }
    match content {
        Value::String(text) => vec![Part::Text(text)],
        Value::Array(blocks) => blocks.iter().filter_map(part).collect(),
        _ => Vec::new(),
    }
}

/// The text a message holds, its parts each from a line of its own.
fn text(content: &Value) -> String {
    let texts = parts(content).into_iter().filter_map(|part| match part {
        Part::Text(text) => Some(text),
        Part::Call(_) => None,
    });
    texts.collect::<Vec<&str>>().join("\n")
}

/// The lines of something typed to a session: Joel's own where it
/// is, a skill's page pi put where he asked for it by name being the
/// line he typed, and else what was said in his place. His own are
/// under a line of when he typed them, where the log kept that.
fn typed(message: &Value) -> Vec<(Kind, String)> {
    let text = text(&message["content"]);
    if !wrote::own(&text) {
        return heard(&text);
    }
    let text = wrote::skill_typed(&text).unwrap_or(text);
    let his = said(Kind::Person, &text);
    let at = message["timestamp"].as_i64().filter(|_| !his.is_empty());
    let at = at.and_then(when::when).map(|at| (Kind::When, at));
    at.into_iter().chain(his).collect()
}

/// Words as the one line of an entry, cut as a call is: a peer's
/// message is a wall of them, a job's report what a command
/// printed, and its start says which. None for one that says nothing.
fn line(kind: Kind, words: &str) -> Vec<(Kind, String)> {
    let line = one(words);
    let line = (!line.is_empty()).then_some((kind, line));
    line.into_iter().collect()
}

/// What was said to the session that he didn't type: a job's
/// report as the line of how it ended, of the kind a failed call
/// is where the job failed (`reported`), a line for each
/// message the mesh delivered, of who said it and what (`told`),
/// and else its words as the one line. The harness's line after a
/// summary is no line (`resumed`): the summary's note says it.
fn heard(words: &str) -> Vec<(Kind, String)> {
    let words = resumed::beyond(words);
    if let Some((kind, report)) = reported::reported(words) {
        return line(kind, &report);
    }
    let Some(rows) = told::told(words) else {
        return line(Kind::Heard, words);
    };
    let lines = rows.iter().flat_map(|row| line(Kind::Heard, row));
    lines.collect()
}

/// A call that failed as one line: its tool's name and the start of
/// what it printed, which is a gate's refusal or a command's first
/// output.
fn failed(message: &Value) -> Vec<(Kind, String)> {
    let name = message["toolName"].as_str().unwrap_or_default();
    let printed = text(&message["content"]);
    line(Kind::Failed, &format!("{name} {printed}"))
}

/// A summary given in place of the talk, as pi's screen says one:
/// by how much of the talk the model held before it, its thousands
/// set apart. The summary itself is the model's to read, and opens
/// the same way every time.
fn compacted(entry: &Value) -> String {
    let Some(tokens) = entry["tokensBefore"].as_u64() else {
        return "Compacted".to_owned();
    };
    let digits = tokens.to_string();
    let mut counted = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place) % 3 == 0 {
            counted.push(',');
        }
        counted.push(digit);
    }
    format!("Compacted from {counted} tokens")
}

/// Words as one line of the page, cut at a word: each run of spaces
/// and line ends in them is one space. A word too long for what is
/// left of the line is shortened as its row would shorten it, so a
/// path longer than the line still says the file.
fn one(words: &str) -> String {
    // No more words than squares are read of a wall of them.
    let words: Vec<&str> = words.split_whitespace().take(CALL).collect();
    broken::fitted(&words.join(" "), CALL)
}

/// The lines of a turn of the model's: what it wrote and each tool it
/// called, in the order it did.
fn answered(content: &Value) -> Vec<(Kind, String)> {
    let lines = |part| match part {
        Part::Text(text) => said(Kind::Model, text),
        Part::Call(call) => vec![(Kind::Tool, called(call))],
    };
    parts(content).into_iter().flat_map(lines).collect()
}

/// A text as the lines it was written in, each a printable line: a
/// blank line between two is kept as it sets them apart, and those
/// before the first and after the last are not.
fn said(kind: Kind, text: &str) -> Vec<(Kind, String)> {
    let lines = text.trim_end().lines();
    let lines = lines.map(|line| one_line(line).trim_end().to_owned());
    let lines = lines.skip_while(String::is_empty);
    lines.map(|line| (kind, line)).collect()
}

/// A call as one line: the tool's name, then each string it was
/// called with, which is a command, a path or the words sent, and no
/// number or switch beside them. The path it was called with is the
/// first of them, as pi says a call: what a call wrote to a file is
/// longer than the line, which then never said which file.
fn called(call: &Value) -> String {
    let name = call["name"].as_str().unwrap_or_default();
    let path = call["arguments"][PATH].as_str();
    let given = call["arguments"].as_object().into_iter().flatten();
    let given = given.filter(|(key, _)| *key != PATH);
    let given = given.filter_map(|(_, value)| value.as_str());
    let line: Vec<&str> = std::iter::once(name).chain(path).chain(given).collect();
    one(&line.join(" "))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::wrote::{replied, typed};

    /// The page of a record's `entries`, each line as its kind, the
    /// entry it is of and its text.
    fn page(entries: &[Value]) -> Vec<String> {
        let mut page = Page::default();
        for entry in entries {
            page.take(&entry.to_string());
        }
        said(&page)
    }

    /// A page's lines, each as its kind, the entry it is of and its
    /// text.
    pub(super) fn said(page: &Page) -> Vec<String> {
        let said = |line: &Line| format!("{:?} {}: {}", line.kind, line.at, line.text);
        page.lines().iter().map(said).collect()
    }

    /// What a tool printed for the call `call`, as a log keeps it.
    fn printed(id: &str, call: &str, text: &str) -> Value {
        json!({"type": "message", "id": id, "message": {"role": "toolResult",
            "toolCallId": call, "toolName": "bash", "isError": false,
            "content": [{"type": "text", "text": text}]}})
    }

    /// What a tool printed for a call that failed.
    fn refused(id: &str, text: &str) -> Value {
        let mut printed = printed(id, "c1", text);
        printed["message"]["isError"] = Value::from(true);
        printed
    }

    #[test]
    fn a_call_that_failed_is_one_line_of_its_tool_and_what_it_printed_first() {
        let wall = format!("error: {}", "a line of the build's log\n".repeat(400));
        let mut silent = refused("e4", "");
        silent["message"]["toolName"] = Value::Null;
        let entries = [
            printed("e1", "c1", "checked"),
            refused(
                "e2",
                "NOW 10:58:15Z\nmycelium\n\n\nCommand exited with code 1",
            ),
            refused("e3", &wall),
            silent,
        ];
        let read = page(&entries);
        let short = "Failed e2: bash NOW 10:58:15Z mycelium Command exited with code 1";
        assert_eq!(read[0], short, "a failed call's line");
        let long = read[1].strip_prefix("Failed e3: ").expect("a wall's line");
        assert!(long.starts_with("bash error: a line of"), "a wall: {long}");
        assert!(long.chars().count() <= CALL, "a wall is cut: {long}");
        assert_eq!(
            read.len(),
            2,
            "a call that passed, and one that says nothing"
        );
    }

    /// What the harness says to a session after a summary.
    const RESUMED: &str = "[Automated message, no human input: the context was compacted to \
                           keep this session affordable.] Carry on with what you were working \
                           on, from where you left off.";

    #[test]
    fn a_summary_given_in_place_of_the_talk_is_said_as_pi_s_screen_says_it() {
        let summed = |id: &str, tokens: Value| {
            json!({"type": "compaction", "id": id, "tokensBefore": tokens,
                "summary": "## Goal\n\nHe wants the gate run.", "firstKeptEntryId": "e1"})
        };
        let entries = [
            typed("e1", "Run the gate"),
            summed("e2", json!(398_013)),
            replied("e3", "It passed."),
            summed("e4", json!(1_000)),
            summed("e5", json!(999)),
            summed("e6", json!(12_000_000)),
            summed("e7", Value::Null),
            typed("e8", RESUMED),
            typed("e9", &format!("{RESUMED}\n\nA quest is loaded.")),
        ];
        let read = [
            "Person e1: Run the gate",
            "Compacted e2: Compacted from 398,013 tokens",
            "Model e3: It passed.",
            "Compacted e4: Compacted from 1,000 tokens",
            "Compacted e5: Compacted from 999 tokens",
            "Compacted e6: Compacted from 12,000,000 tokens",
            "Compacted e7: Compacted",
            "Heard e9: A quest is loaded.",
        ];
        assert_eq!(page(&entries), read, "the talk before a summary stays");
    }

    #[test]
    fn a_record_reads_as_what_he_typed_what_the_model_wrote_and_each_call_in_order() {
        let turn = json!({"type": "message", "id": "e2", "message": {"role": "assistant",
        "content": [
            {"type": "thinking", "thinking": "He wants the gate run."},
            {"type": "text", "text": "I'll run it."},
            {"type": "toolCall", "id": "c1", "name": "bash",
                "arguments": {"command": "nix flake check", "timeout": 600}},
        ]}});
        // What a tool printed can hold the very words an entry that
        // was typed is known by, and is megabytes of a real log.
        let long = format!("\"role\":\"user\" {}", "checked\n".repeat(1 << 17));
        let entries = [
            json!({"type": "session", "version": 3, "id": "s1", "cwd": "/src"}),
            typed("e1", "Run the gate"),
            turn,
            printed("e3", "c1", &long),
            replied("e4", "\nIt passed.\n\n  Nothing is left to do.  \n\n"),
        ];
        let read = [
            "Person e1: Run the gate",
            "Model e2: I'll run it.",
            "Tool e2: bash nix flake check",
            "Model e4: It passed.",
            "Model e4: ",
            "Model e4:   Nothing is left to do.",
        ];
        assert_eq!(page(&entries), read, "the page of a made log");
    }

    /// A message of a record that names the entry it follows, as
    /// pi's log keeps every one: none for the record's first.
    fn follows(id: &str, parent: Option<&str>, role: &str, text: &str) -> Value {
        json!({"type": "message", "id": id, "parentId": parent,
            "message": {"role": role, "content": [{"type": "text", "text": text}]}})
    }

    #[test]
    fn a_page_is_the_branch_its_newest_entry_ends_from_the_record_s_first() {
        let mut page = Page::default();
        let mut take = |entry: Value| page.take(&entry.to_string());
        let mut changed = vec![
            take(json!({"type": "session", "version": 3, "id": "s1", "cwd": "/src"})),
            take(follows("e1", None, "user", "Run the gate")),
            take(follows("e2", Some("e1"), "assistant", "It failed.")),
            take(follows("e3", Some("e2"), "user", "Mend it")),
            take(follows("e4", Some("e3"), "assistant", "Mended.")),
        ];
        assert_eq!(changed, [false, true, true, true, true], "what each added");
        // He went back to before he asked for the mend, and asked
        // for something else: what was left is no line any more.
        changed = vec![
            take(follows("e5", Some("e2"), "user", "Leave it, and say why")),
            // What an extension keeps is a link of the branch too.
            take(json!({"type": "custom", "id": "e6", "parentId": "e5", "customType": "x"})),
            take(follows("e7", Some("e6"), "assistant", "A test is wrong.")),
        ];
        assert_eq!(changed, [true, false, true], "what each changed");
        let held = [
            "Person e1: Run the gate",
            "Model e2: It failed.",
            "Person e5: Leave it, and say why",
            "Model e7: A test is wrong.",
        ];
        assert_eq!(said(&page), held, "the branch he is on");
        // An entry is taken once, as it was first given: a log that
        // rolled over holds the newest of the one before again, each
        // following the one written before it there.
        let again = page.take(&follows("e7", None, "assistant", "Twice.").to_string());
        assert!(!again, "an entry given twice changed the page");
        assert_eq!(said(&page), held, "an entry given twice");
        // One that follows an entry never given starts the page.
        page.take(&follows("e9", Some("e8"), "user", "After what is gone").to_string());
        assert_eq!(said(&page), ["Person e9: After what is gone"]);
    }

    #[test]
    fn a_page_that_starts_later_than_the_talk_says_so_first_on_any_branch() {
        let mut page = Page::default();
        page.take(&follows("e1", None, "user", "One").to_string());
        page.starts_later();
        let missing = format!("Missing : {MISSING}");
        assert_eq!(said(&page), [&missing, "Person e1: One"], "once said");
        page.take(&follows("e2", Some("e1"), "assistant", "Two").to_string());
        page.take(&follows("e3", Some("e1"), "assistant", "Three").to_string());
        let held = [&missing, "Person e1: One", "Model e3: Three"];
        assert_eq!(said(&page), held, "after he went back and carried on");
    }

    #[test]
    fn only_what_he_typed_himself_is_a_line_of_his() {
        let page_of_skill = concat!(
            "<skill name=\"prose-standard\" location=\"/skills/prose-standard/SKILL.md\">\n",
            "# Prose\n\nWrite plainly.\n</skill>\n\nmind this as you write"
        );
        let pictured = json!({"type": "message", "id": "e5", "message": {"role": "user",
            "content": [{"type": "text", "text": "And look at this"},
                {"type": "image", "data": "cGljdHVyZWQ=", "mimeType": "image/png"}]}});
        let entries = [
            typed("e1", "[Automated message, no human input: carry on]"),
            typed(
                "e2",
                "[XL4N3E is asking from outside this window] which op?",
            ),
            typed("e3", "[Joel is asking from outside this window] which key?"),
            typed("e4", page_of_skill),
            pictured,
        ];
        let read = [
            "Heard e1: [Automated message, no human input: carry on]",
            "Heard e2: [XL4N3E is asking from outside this window] which op?",
            "Person e3: [Joel is asking from outside this window] which key?",
            "Person e4: /skill:prose-standard mind this as you write",
            "Person e5: And look at this",
        ];
        assert_eq!(page(&entries), read, "what was typed to a session");
    }

    #[test]
    fn what_another_said_to_a_session_is_one_line_where_pi_shows_it() {
        let told = |id: &str, display: bool, content: Value| {
            json!({"type": "custom_message", "id": id, "customType": "mesh",
                "display": display, "content": content})
        };
        let report = "[Automated message, no human input: background work is reporting.]\n\n\
                      [j1] cargo test\n`cargo test` exited 0 after 2 seconds.\n(no output)";
        let wall = "A peer's long word of what it found. ".repeat(40);
        let entries = [
            typed("e1", report),
            told(
                "e2",
                true,
                json!(
                    "Mesh message [c8fa49b9] (fyi) from PUR3W9 to @W7JUQY at 19:38:\n\nIt waits."
                ),
            ),
            told("e3", true, json!([{"type": "text", "text": wall}])),
            // What pi tells the model alone is on no screen of his.
            told("e4", false, json!("[Quest workflow context] Now: loaded")),
            told("e5", true, json!("  \n")),
            typed(
                "e6",
                &report.replace("\n`", "\nFailed. `").replace(" 0 ", " 1 "),
            ),
        ];
        let read = page(&entries);
        let short = [
            "Heard e1: j1 `cargo test` exited 0 after 2 seconds. (no output)",
            "Heard e2: 19:38 PUR3W9 fyi: It waits.",
        ];
        assert_eq!(read[..2], short, "each thing said is one line");
        let long = read[2].strip_prefix("Heard e3: ").expect("a wall's line");
        assert!(long.chars().count() <= CALL, "a wall is cut: {long}");
        assert!(
            long.ends_with('\u{2026}'),
            "a cut wall says it goes on: {long}"
        );
        let failed = "Failed e6: j1 Failed. `cargo test` exited 1 after 2 seconds. (no output)";
        assert_eq!(read[3], failed, "a job the harness says failed");
        assert_eq!(read.len(), 4, "what pi doesn't show, and what says nothing");
    }

    #[test]
    fn a_call_is_one_line_of_its_tool_and_the_strings_it_was_called_with() {
        let call = |id: &str, name: &str, arguments: Value| {
            json!({"type": "message", "id": id, "message": {"role": "assistant", "content":
                [{"type": "toolCall", "id": "c1", "name": name, "arguments": arguments}]}})
        };
        let script = format!(
            "cat > notes <<'EOF'\n{}EOF",
            "a line of the notes\n".repeat(40)
        );
        let entries = [
            call(
                "e1",
                "read",
                json!({"path": "/src/lib.rs", "offset": 1, "limit": null}),
            ),
            call(
                "e2",
                "mesh_send",
                json!({"to": "U30BT9", "intent": "fyi", "text": "It's in"}),
            ),
            call(
                "e3",
                "edit",
                json!({"path": "/src/lib.rs", "edits": [{"oldText": "a"}]}),
            ),
            call("e4", "work", json!({})),
            call("e5", "away", Value::Null),
            call(
                "e6",
                "bash",
                json!({"command": script, "background": false}),
            ),
            call(
                "e7",
                "write",
                json!({"content": "//! A new file.", "path": "/src/new.rs"}),
            ),
        ];
        let read = page(&entries);
        let short = [
            "Tool e1: read /src/lib.rs",
            "Tool e2: mesh_send fyi It's in U30BT9",
            "Tool e3: edit /src/lib.rs",
            "Tool e4: work",
            "Tool e5: away",
        ];
        assert_eq!(read[..5], short, "each call's line");
        let long = read[5]
            .strip_prefix("Tool e6: ")
            .expect("the script's line");
        let starts = "bash cat > notes <<'EOF' a line of the notes a line";
        assert!(long.starts_with(starts), "a script's line: {long}");
        assert_eq!(read.len(), 7, "a script of forty lines is one line");
        let wrote = "Tool e7: write /src/new.rs //! A new file.";
        assert_eq!(read[6], wrote, "the file ahead of what was written");
        // A path longer than the line keeps its end, which names
        // the file: left out whole, the line said `write`. It gives
        // up as much as what was written is short of.
        let deep = format!("/src{}/new.rs", "/deeper".repeat(40));
        let arguments = json!({"content": "//! A new file.", "path": deep});
        let read = page(&[call("e8", "write", arguments)]);
        let line = read[0].strip_prefix("Tool e8: ").expect("its line");
        assert!(line.chars().count() <= CALL, "cut all the same: {line}");
        let starts = line.starts_with("write /\u{2026}/deeper/");
        let ends = line.ends_with("/deeper/new.rs //! A new file.");
        assert!(starts && ends, "a long path by its end: {line}");
        assert!(long.chars().count() <= CALL, "a long call is cut: {long}");
        assert!(
            long.ends_with('\u{2026}'),
            "a cut call says it goes on: {long}"
        );
    }

    #[test]
    fn what_is_no_message_of_theirs_is_no_line_of_the_page() {
        let nameless = json!({"type": "message", "message": {"role": "user", "content": "x"}});
        let entries = [
            json!({"type": "custom_message", "id": "e1", "customType": "mesh",
                "content": "a peer wrote \"role\":\"user\""}),
            json!({"type": "label", "id": "e2", "label": "\"role\":\"assistant\""}),
            // Only an entry pi calls a message is one, whatever else
            // one may come to hold.
            json!({"type": "custom", "id": "e3",
                "message": {"role": "user", "content": "kept by an extension"}}),
            nameless,
            json!({"type": "message", "id": "e4", "message": {"role": "user", "content": 7}}),
            json!({"type": "message", "id": "e5", "message": {"role": "assistant",
                "content": [], "stopReason": "aborted"}}),
        ];
        assert_eq!(page(&entries), [""; 0], "entries that are nobody's words");
        // A line a log is still being written, or was cut short in.
        let mut page = Page::default();
        page.take(r#"{"type":"message","id":"e6","message":{"role":"user","content":"Run"#);
        assert_eq!(page.lines(), [], "half an entry");
    }
}
