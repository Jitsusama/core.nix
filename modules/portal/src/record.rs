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
//! What he typed is his own alone, as the search across cells tells
//! it (`wrote::own`): what the harness, the machine or a peer said in
//! his place is no line yet, nor is what the model thought or what a
//! tool printed, by the megabyte. Each line is one printable line,
//! shown as text and never acted on.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;
use terminal_kit::layout::{cut, one_line};

use crate::wrote;

/// How pi writes that an entry is something typed, or something the
/// model said: looked for in an entry before it is read as JSON,
/// since most of a record is what tools printed.
const ROLES: [&str; 2] = ["\"role\":\"user\"", "\"role\":\"assistant\""];

/// The squares a call's line is kept to, cut at a word: a command
/// may be a script of a thousand lines, and its start says which.
const CALL: usize = 200;

/// What a line of the page is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Something Joel typed.
    Person,
    /// Something the model wrote.
    Model,
    /// A tool the model called: its name, and what it was called with.
    Tool,
}

/// One line of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub kind: Kind,
    /// The record's entry it is a line of, by its id, which a mark
    /// or a jump can name it by.
    pub at: String,
    pub text: String,
}

/// A session's record, as far as it was given, the oldest line first.
#[derive(Debug, Default)]
pub struct Page {
    lines: Vec<Line>,
}

impl Page {
    /// Takes one entry of the record, as the line of JSON pi's log
    /// keeps it as, and adds the lines it holds to the page's end.
    pub fn take(&mut self, entry: &str) {
        if !ROLES.iter().any(|role| entry.contains(role)) {
            return;
        }
        let Ok(entry) = serde_json::from_str::<Value>(entry) else {
            return;
        };
        let (Some(id), true) = (entry["id"].as_str(), entry["type"] == "message") else {
            return;
        };
        let message = &entry["message"];
        let held = match message["role"].as_str() {
            Some("user") => typed(&message["content"]),
            Some("assistant") => answered(&message["content"]),
            _ => return,
        };
        let lines = held.into_iter().map(|(kind, text)| Line {
            kind,
            at: id.to_owned(),
            text,
        });
        self.lines.extend(lines);
    }

    pub fn lines(&self) -> &[Line] {
        &self.lines
    }
}

/// One session's record as its log on this machine holds it: read
/// whole once, and from where it was left after that.
pub struct Log {
    path: PathBuf,
    /// Where the log was read to.
    to: u64,
    page: Page,
}

impl Log {
    /// Reads the log of `session` whole, found by its name under
    /// `folder`, pi's sessions folder.
    ///
    /// # Errors
    ///
    /// The session has no log here, which is said as a file not
    /// found and is another machine's to say, or its log couldn't be
    /// read.
    pub fn of(folder: &Path, session: &str) -> io::Result<Self> {
        let mut by = HashMap::new();
        wrote::logs(folder, true, &mut by);
        let none = || io::Error::new(io::ErrorKind::NotFound, "no log of the session here");
        let path = by.remove(session).ok_or_else(none)?;
        let mut log = Self {
            path,
            to: 0,
            page: Page::default(),
        };
        log.more()?;
        Ok(log)
    }

    /// Reads what the log holds past where it was last read to, and
    /// says whether that added a line to the page.
    ///
    /// # Errors
    ///
    /// The log can't be read on or was cut short: it is read anew
    /// with `of`.
    pub fn more(&mut self) -> io::Result<bool> {
        let held = self.page.lines.len();
        let page = &mut self.page;
        self.to = wrote::read(&self.path, self.to, |entry| page.take(entry))?;
        Ok(self.page.lines.len() != held)
    }

    pub fn page(&self) -> &Page {
        &self.page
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

/// The lines of something typed to a session, where it is Joel's
/// own: none for what was said in his place, and a skill's page pi
/// put where he asked for it by name is the line he typed.
fn typed(content: &Value) -> Vec<(Kind, String)> {
    let texts = parts(content).into_iter().filter_map(|part| match part {
        Part::Text(text) => Some(text),
        Part::Call(_) => None,
    });
    let text = texts.collect::<Vec<&str>>().join("\n");
    if !wrote::own(&text) {
        return Vec::new();
    }
    let text = wrote::skill_typed(&text).unwrap_or(text);
    said(Kind::Person, &text)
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
/// number or switch beside them.
fn called(call: &Value) -> String {
    let name = call["name"].as_str().unwrap_or_default();
    let given = call["arguments"].as_object().into_iter().flatten();
    let given = given.filter_map(|(_, value)| value.as_str());
    let line: Vec<&str> = std::iter::once(name).chain(given).collect();
    cut(&line.join(" "), CALL)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::*;
    use crate::wrote::{Folder, add, replied, typed};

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
    fn said(page: &Page) -> Vec<String> {
        let said = |line: &Line| format!("{:?} {}: {}", line.kind, line.at, line.text);
        page.lines().iter().map(said).collect()
    }

    /// What a tool printed for the call `call`, as a log keeps it.
    fn printed(id: &str, call: &str, text: &str) -> Value {
        json!({"type": "message", "id": id, "message": {"role": "toolResult",
            "toolCallId": call, "toolName": "bash", "isError": false,
            "content": [{"type": "text", "text": text}]}})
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

    #[test]
    fn a_session_s_log_is_read_whole_and_then_what_was_added_to_it() {
        use std::io::Write;
        let folder = Folder::of("record-log");
        let named = "--src--/2026-12-09T10-00-00-000Z_s1.jsonl";
        let path = folder.log(named, None, &[typed("e1", "One"), replied("e2", "Two")]);
        let mut log = Log::of(&folder.0, "s1").expect("the session's log is read");
        assert_eq!(said(log.page()), ["Person e1: One", "Model e2: Two"]);
        assert_eq!(log.more().ok(), Some(false), "a log nothing was added to");
        // An entry half written is read once its end is.
        let whole = typed("e3", "Three").to_string();
        let (start, end) = whole.split_at(40);
        let mut held = fs::OpenOptions::new().append(true).open(&path);
        let held = held.as_mut().expect("the log");
        write!(held, "{start}").expect("half a line");
        assert_eq!(log.more().ok(), Some(false), "half an entry");
        writeln!(held, "{end}").expect("the rest of it");
        // What is no line of the page is read and adds none.
        add(
            &path,
            &[json!({"type": "custom", "id": "e4", "customType": "standing"})],
        );
        assert_eq!(log.more().ok(), Some(true), "an entry added");
        assert_eq!(log.more().ok(), Some(false), "an entry read twice");
        let held = ["Person e1: One", "Model e2: Two", "Person e3: Three"];
        assert_eq!(said(log.page()), held, "what was added, after the rest");
    }

    #[test]
    fn a_session_with_no_log_here_and_a_log_cut_short_are_each_said() {
        let folder = Folder::of("record-none");
        let named = "2026-12-09T10-00-00-000Z_s1.jsonl";
        folder.log(named, None, &[typed("e1", "One long line of his")]);
        let none = Log::of(&folder.0, "s2").map(|log| said(log.page()));
        let none = none.map_err(|error| error.kind());
        assert_eq!(
            none,
            Err(io::ErrorKind::NotFound),
            "a session with no log here"
        );
        let nowhere = Log::of(&folder.0.join("gone"), "s1").map(|log| said(log.page()));
        let nowhere = nowhere.map_err(|error| error.kind());
        assert_eq!(nowhere, Err(io::ErrorKind::NotFound), "no sessions folder");
        let mut log = Log::of(&folder.0, "s1").expect("the session's log is read");
        folder.log(named, None, &[typed("e9", "New")]);
        assert!(log.more().is_err(), "a log cut short was read on");
        assert_eq!(said(log.page()), ["Person e1: One long line of his"]);
        let anew = Log::of(&folder.0, "s1").expect("the log is read anew");
        assert_eq!(said(anew.page()), ["Person e9: New"], "read whole again");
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
            "Person e3: [Joel is asking from outside this window] which key?",
            "Person e4: /skill:prose-standard mind this as you write",
            "Person e5: And look at this",
        ];
        assert_eq!(page(&entries), read, "what was typed to a session");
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
        assert_eq!(read.len(), 6, "a script of forty lines is one line");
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
            json!({"type": "compaction", "id": "e2", "summary": "\"role\":\"assistant\""}),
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
