//! What Joel typed to a cell and what its model wrote back, read from
//! the log pi keeps of the cell's session on this machine: the search
//! across what every cell says looks a word typed up in them too, and
//! each line that holds it is a row under its cell.
//!
//! Only their words are read. What a tool printed, what one was
//! called with and what the model thought are where a key or a token
//! gets printed, and are no row; nor is what the harness, the machine
//! or a peer agent said in his place, told as the harness tells it,
//! and a skill's page pi put where he asked for it by name is read as
//! the line he typed. Each line is held to one printable line of
//! bounded length, shown as text and never acted on, and is kept
//! nowhere but in the window that reads it.
//!
//! A log is found by the session its name ends in, `<time>_<id>.jsonl`
//! in pi's sessions folder or in a folder of it, and never by a path
//! the node or a log names: one a log rolled over from is looked up
//! among the same files by its name alone, and each is opened only as
//! a plain file, no link followed. Only a rollover's record in a log
//! says it carries on from another: a fork's first line names the log
//! it was made from too, and what that one went on to write is no
//! word of the fork's. A cell that runs on another
//! machine has no log here, and what it wrote is asked of the node
//! instead (far.rs), held as these lines are; one whose session
//! another cell names too says nothing through either.
//!
//! Long because what is read of a log is tested here beside it, a
//! folder of logs written for each test as pi writes its own.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Seek, SeekFrom};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;
use terminal_kit::layout::{cut, one_line};

use crate::cells::Cell;
use crate::lines::{self, Line, Under};

/// How pi writes that a line of a log is something Joel typed, or
/// something the model said: looked for in a line before it is read
/// as JSON, since most of a log is what tools printed, by the megabyte.
const ROLES: [&str; 2] = ["\"role\":\"user\"", "\"role\":\"assistant\""];

/// How the harness opens what it says to a session in Joel's place,
/// and how it opened it before it had the one header: as its own
/// `isAutomatedText` tells them.
const AUTOMATED: [&str; 5] = [
    "[Automated message, no human input: ",
    "The context was compacted to keep this session affordable.",
    "Compacting the context failed, so it was left as it is.",
    "Verification found ",
    // What the machine itself steers a session with.
    "[Said by this machine's ",
];

/// What follows who asks, in what a session is given for a steer
/// from outside its window, and who asks where it is Joel himself.
const OUTSIDE: &str = " is asking from outside this window";
const HIMSELF: [&str; 3] = ["the person", "person", "joel"];

/// How a line of a log says it is a rollover's record, looked for
/// in a line before it is read as JSON.
const RECORD: &str = "\"customType\":\"session-rollover\"";

/// What ends a skill's page, where pi put one for its name.
const SKILL_ENDS: &str = "\n</skill>";

/// The squares a line of theirs is kept to, cut at a word.
const LONG: usize = 400;

/// The bytes of words kept of one session, the newest: a long session
/// writes a few hundred kilobytes of them in a week.
const KEPT: usize = 512 * 1024;

/// How many logs back a session's words are read from, where its log
/// rolled over from another and that one from one more.
pub(crate) const ROLLED: usize = 8;

/// How many of a cell's lines that hold what's typed are rows, the
/// newest: a word a cell wrote a thousand times would bury every
/// other cell, and one row more says how many older hold it.
pub const MOST: usize = 20;

/// What a row calls a line Joel typed in a cell's own window, and one
/// its model wrote.
const CALLED: [&str; 2] = ["you typed", "wrote"];

/// Who wrote a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Person,
    Model,
}

/// One line of something written in a cell's talk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrote {
    pub who: Who,
    /// The log's entry it is a line of and which of its lines, which
    /// tells it from every other line of its session.
    pub at: String,
    pub words: String,
    /// Its words without their capitals, which a word typed is
    /// looked for in.
    lowered: String,
}

impl Wrote {
    /// A line a reader on another machine found, held as one read
    /// here is: one printable line cut to `LONG`, whatever was sent.
    pub fn afar(who: Who, at: String, text: &str) -> Self {
        let words = cut(one_line(text).trim(), LONG);
        Self {
            who,
            at,
            lowered: words.to_lowercase(),
            words,
        }
    }

    /// The line that stands for the older lines a reader on another
    /// machine counted, `how_many` of them, that hold `words`: the
    /// row `older` says, which holds what was typed as that one does.
    pub fn older(how_many: &str, words: &[String]) -> Self {
        Self::afar(Who::Model, "older".to_owned(), &further(how_many, words))
    }
}

/// What the row after a cell's newest lines says of the older ones
/// that hold the words typed too. It says what was typed, so it is
/// kept wherever a row must hold a word of it.
fn further(how_many: &str, words: &[String]) -> String {
    format!(
        "\u{2026} and {how_many} older lines hold {}",
        words.join(" ")
    )
}

/// The words typed as a line is searched for them: each without its
/// capitals.
pub fn words(typed: &str) -> Vec<String> {
    typed.split_whitespace().map(str::to_lowercase).collect()
}

/// What a cell goes by, without its capitals: its name, its address
/// and its quest's name, which a word typed may be in rather than in
/// a line the cell wrote.
pub fn goes_by(cell: &Cell, quest: &str) -> String {
    format!("{} {} {quest}", cell.name, cell.address).to_lowercase()
}

/// What each session wrote, by its id, the oldest line first.
pub type Written = HashMap<String, Arc<Vec<Wrote>>>;

/// The lines one log's entry holds, where it is something Joel typed
/// or the model wrote: none for anything else a log keeps.
fn written(line: &str) -> Option<(String, Who, String)> {
    if !ROLES.iter().any(|role| line.contains(role)) {
        return None;
    }
    let entry: Value = serde_json::from_str(line).ok()?;
    let message = entry
        .get("message")
        .filter(|_| entry["type"] == "message")?;
    let who = match message["role"].as_str()? {
        "user" => Who::Person,
        "assistant" => Who::Model,
        _ => return None,
    };
    let text = match &message["content"] {
        Value::String(text) => text.clone(),
        Value::Array(blocks) => {
            let texts = blocks.iter().filter(|block| block["type"] == "text");
            let texts = texts.filter_map(|block| block["text"].as_str());
            texts.collect::<Vec<&str>>().join("\n")
        }
        _ => return None,
    };
    let his = who == Who::Model || own(&text);
    let id = entry["id"].as_str().filter(|_| his)?;
    let text = match who {
        Who::Person => skill_typed(&text).unwrap_or(text),
        Who::Model => text,
    };
    Some((id.to_owned(), who, text))
}

/// Whether a text a session was given as a user's is Joel's own, as
/// the harness's `isPersonsOwnText` tells it: nothing the harness
/// said under its header or its older openings, and no steer the
/// machine or a peer agent wrote from outside the window.
pub(crate) fn own(text: &str) -> bool {
    let opening = text.trim_start();
    if AUTOMATED.iter().any(|opens| opening.starts_with(opens)) {
        return false;
    }
    let asker = text.strip_prefix('[').and_then(|after| {
        let at = after.find(OUTSIDE)?;
        let closed = after.find(']').is_some_and(|closed| closed < at);
        (!closed).then(|| after[..at].to_lowercase())
    });
    asker.is_none_or(|asker| HIMSELF.contains(&asker.as_str()))
}

/// What he typed where pi put a skill's whole page in its place, as
/// the harness's `skillTyped` reads it: the skill by its name, then
/// what he typed after it. None where a text is no skill's page.
pub(crate) fn skill_typed(words: &str) -> Option<String> {
    let (name, rest) = words.strip_prefix("<skill name=\"")?.split_once('"')?;
    let (location, page) = rest.strip_prefix(" location=\"")?.split_once('"')?;
    let named = !name.is_empty() && !name.contains('\n') && !location.contains('\n');
    let ends = words
        .rfind(SKILL_ENDS)
        .filter(|_| named && page.starts_with(">\n"))?;
    let after = &words[ends + SKILL_ENDS.len()..];
    match after.strip_prefix("\n\n") {
        Some(typed) => Some(format!("/skill:{name} {typed}")),
        None => after.is_empty().then(|| format!("/skill:{name}")),
    }
}

/// Each line of a text that says something, as one printable line cut
/// to `LONG`: a rule, a fence or a blank line says nothing to find.
fn said<'a>(id: &'a str, who: Who, text: &'a str) -> impl Iterator<Item = Wrote> + 'a {
    let saying = text.lines().map(str::trim);
    let saying = saying.filter(|line| line.chars().any(char::is_alphanumeric));
    saying.enumerate().map(move |(nth, line)| {
        let words = cut(line, LONG);
        Wrote {
            who,
            at: format!("{id} {nth}"),
            lowered: words.to_lowercase(),
            words,
        }
    })
}

/// The session a log's name says it is of.
fn session_of(name: &str) -> Option<&str> {
    let (_, id) = name.strip_suffix(".jsonl")?.split_once('_')?;
    Some(id)
}

/// The log a rollover's record says its log carries on from, by the
/// session its name is of: the record names it by its path, of which
/// the name alone is read. None for any other line of a log, its
/// first too, which names a parent for a fork as for a rollover.
pub(crate) fn rolled_from(line: &str) -> Option<String> {
    if !line.contains(RECORD) {
        return None;
    }
    let entry: Value = serde_json::from_str(line).ok()?;
    let record = entry["type"] == "custom" && entry["customType"] == "session-rollover";
    let parent = entry["data"].get("parentSession").filter(|_| record)?;
    let named = Path::new(parent.as_str()?).file_name()?.to_str()?;
    session_of(named).map(str::to_owned)
}

/// Every log in `folder` and, where `deeper`, in the folders it holds,
/// by the session each is of. Only a plain file is one: nothing a
/// link points at is opened.
pub(crate) fn logs(folder: &Path, deeper: bool, by: &mut HashMap<String, PathBuf>) {
    let Ok(held) = fs::read_dir(folder) else {
        return;
    };
    for entry in held.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() && deeper {
            logs(&entry.path(), false, by);
        }
        let name = entry.file_name();
        let session = name.to_str().and_then(session_of);
        if let (true, Some(session)) = (kind.is_file(), session) {
            by.insert(session.to_owned(), entry.path());
        }
    }
}

/// A log opened to read, only where it is a plain file still: one
/// changed for a link since it was listed isn't followed, and a pipe
/// put in its place is neither waited on nor read. What the portal
/// keeps of him between windows is opened by it too, since a window
/// writes back what it read there.
pub(crate) fn opened(path: &Path) -> io::Result<File> {
    let log = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    if log.metadata()?.is_file() {
        return Ok(log);
    }
    Err(io::Error::new(io::ErrorKind::InvalidData, "no plain file"))
}

/// Gives `heard` each whole line a log holds past `from`, and says
/// where it read to: a line still being written is left for the next
/// read.
///
/// # Errors
///
/// The log couldn't be read, is no plain file, or is shorter than
/// `from`, which a log only added to never is.
pub(crate) fn read(path: &Path, from: u64, mut heard: impl FnMut(&str)) -> io::Result<u64> {
    let mut log = opened(path)?;
    if log.metadata()?.len() < from {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "a shorter log"));
    }
    log.seek(SeekFrom::Start(from))?;
    let mut log = BufReader::with_capacity(1 << 16, log);
    let (mut line, mut at) = (Vec::new(), from);
    loop {
        line.clear();
        let length = log.read_until(b'\n', &mut line)?;
        if line.last() != Some(&b'\n') {
            return Ok(at);
        }
        at += u64::try_from(length).unwrap_or(u64::MAX);
        heard(&String::from_utf8_lossy(&line));
    }
}

/// The newest lines read of one session's logs.
#[derive(Default)]
struct Newest {
    wrote: Vec<Wrote>,
    bytes: usize,
    /// How many lines it has taken, those since let go too.
    taken: usize,
}

impl Newest {
    /// Takes what a log's line holds, and lets the oldest go once
    /// twice what's kept is held, so a log read whole holds no more.
    fn take(&mut self, line: &str, seen: &mut HashSet<String>) {
        let Some((id, who, text)) = written(line) else {
            return;
        };
        // A log that rolled over holds the newest of the one before.
        if !seen.insert(id.clone()) {
            return;
        }
        for wrote in said(&id, who, &text) {
            self.bytes += wrote.words.len();
            self.wrote.push(wrote);
            self.taken += 1;
        }
        if self.bytes > 2 * KEPT {
            self.trim(KEPT);
        }
    }

    /// Lets the oldest go until no more than `room` bytes are held.
    fn trim(&mut self, room: usize) {
        let mut gone = 0;
        while self.bytes > room && gone < self.wrote.len() {
            self.bytes -= self.wrote[gone].words.len();
            gone += 1;
        }
        self.wrote.drain(..gone);
    }
}

/// One session's log as last read: where it was read to, and what it
/// and the logs it rolled over from held.
struct Read {
    path: PathBuf,
    to: u64,
    newest: Newest,
    wrote: Arc<Vec<Wrote>>,
}

impl Read {
    /// Reads a session's log whole, and the logs it rolled over from
    /// while there is room for what they hold, the nearest first: an
    /// entry is read once, from the newest log that holds it. None
    /// where the session has no log among `by`.
    fn first(by: &HashMap<String, PathBuf>, session: &str) -> Option<Self> {
        let path = by.get(session)?.clone();
        let mut seen = HashSet::new();
        let (mut newest, to, mut parent) = whole(&path, &mut seen)?;
        newest.trim(KEPT);
        let mut visited = vec![session.to_owned()];
        while let Some(older) = parent.take().filter(|older| !visited.contains(older)) {
            if newest.bytes >= KEPT || visited.len() > ROLLED {
                break;
            }
            let read = by.get(&older).and_then(|path| whole(path, &mut seen));
            let Some((mut before, _, further)) = read else {
                break;
            };
            before.trim(KEPT - newest.bytes);
            before.wrote.append(&mut newest.wrote);
            before.bytes += newest.bytes;
            (newest, parent) = (before, further);
            visited.push(older);
        }
        let wrote = Arc::new(newest.wrote.clone());
        Some(Self {
            path,
            to,
            newest,
            wrote,
        })
    }

    /// Reads what the log holds past where it was last read to, and
    /// says whether that was anything he or the model wrote. A log
    /// that can't be read on, or was cut short, is said as changed
    /// and read whole the next time.
    fn more(&mut self) -> Option<bool> {
        let taken = self.newest.taken;
        let mut seen = HashSet::new();
        let newest = &mut self.newest;
        self.to = read(&self.path, self.to, |line| newest.take(line, &mut seen)).ok()?;
        self.newest.trim(KEPT);
        // Counted by what was taken: as many lines may be held once
        // the oldest have made room for them.
        let changed = self.newest.taken != taken;
        if changed {
            self.wrote = Arc::new(self.newest.wrote.clone());
        }
        Some(changed)
    }
}

/// What one log holds from its start: its newest lines, where it was
/// read to and the session its newest rollover's record says it
/// rolled over from. None where it can't be read.
fn whole(path: &Path, seen: &mut HashSet<String>) -> Option<(Newest, u64, Option<String>)> {
    let mut newest = Newest::default();
    let mut parent = None;
    let to = read(path, 0, |line| {
        parent = rolled_from(line).or(parent.take());
        newest.take(line, seen);
    });
    Some((newest, to.ok()?, parent))
}

/// The folder pi keeps its sessions' logs in, as pi finds it: the one
/// a variable names for them, else `sessions` in the folder one names
/// for pi's own files, else in `.pi/agent` under the account's.
pub fn folder(named: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    named("PI_CODING_AGENT_SESSION_DIR")
        .or_else(|| named("PI_CODING_AGENT_DIR").map(|pi| pi.join("sessions")))
        .or_else(|| named("HOME").map(|home| home.join(".pi/agent/sessions")))
}

/// The logs of this machine's sessions, as last read: each is read
/// whole once and from where it was left after that, so a window that
/// asks as often as the node's cells change reads what was added.
#[derive(Default)]
pub struct Logs {
    /// pi's sessions folder; none where nothing names one.
    folder: Option<PathBuf>,
    read: HashMap<String, Read>,
}

impl Logs {
    pub fn of(folder: Option<PathBuf>) -> Self {
        Self {
            folder,
            read: HashMap::new(),
        }
    }

    /// Reads what `sessions` wrote, and tells `heard` all of it as
    /// each session's is read that wrote something new, then once
    /// more: the first read of many long logs takes seconds, and what
    /// is read by then is found meanwhile. A session no longer asked
    /// of is forgotten.
    pub fn read(&mut self, sessions: &[String], mut heard: impl FnMut(Written)) {
        self.read.retain(|session, _| sessions.contains(session));
        let mut listed = None;
        for session in sessions {
            let changed = match self.read.get_mut(session).map(Read::more) {
                Some(Some(changed)) => changed,
                // One that can't be read on is read whole again.
                Some(None) => self.read.remove(session).is_some(),
                None => {
                    let by = listed.get_or_insert_with(|| self.listed());
                    let read = Read::first(by, session);
                    read.is_some_and(|read| self.read.insert(session.clone(), read).is_none())
                }
            };
            if changed {
                heard(self.written());
            }
        }
        heard(self.written());
    }

    /// Those of `sessions` with no log on this machine, as the logs
    /// were last read: what they wrote is another machine's to say.
    pub fn without(&self, sessions: &[String]) -> Vec<String> {
        let unread = |session: &&String| !self.read.contains_key(*session);
        sessions.iter().filter(unread).cloned().collect()
    }

    /// Every log under the sessions folder, by its session.
    fn listed(&self) -> HashMap<String, PathBuf> {
        let mut by = HashMap::new();
        if let Some(folder) = &self.folder {
            logs(folder, true, &mut by);
        }
        by
    }

    fn written(&self) -> Written {
        let read = self.read.iter();
        read.map(|(session, read)| (session.clone(), Arc::clone(&read.wrote)))
            .collect()
    }
}

/// The sessions whose logs are read for `cells`, by id: each that one
/// cell alone names. A session says its own id to the node, so two
/// cells may name one, and what it wrote is then drawn under neither
/// rather than under a cell it wasn't typed to.
pub fn sessions(cells: &[Cell]) -> Vec<String> {
    let named = |id: &str| cells.iter().filter(|cell| cell.session == id).count();
    let ids = cells.iter().map(|cell| &cell.session);
    let alone = ids.filter(|id| !id.is_empty() && named(id) == 1);
    alone.cloned().collect()
}

/// What was read of the sessions one cell alone among `cells` names,
/// which is all that's a row: the cells change between one read of
/// the logs and the next.
pub fn alone(written: &Written, cells: &[Cell]) -> Written {
    let read = |id: String| written.get(&id).map(|wrote| (id, Arc::clone(wrote)));
    sessions(cells).into_iter().filter_map(read).collect()
}

/// How many rows a word could find among what `cell` wrote: each line
/// up to the most a word lists, and the row that counts the rest.
fn most(written: &Written, cell: &Cell) -> usize {
    let wrote = written.get(&cell.session).map_or(0, |wrote| wrote.len());
    wrote.min(MOST + 1)
}

/// How many rows a word could find under `cell`: what it says among
/// `kept`, and what a word could find of what it wrote.
pub fn under(cell: &Cell, kept: &[Under], written: &Written) -> usize {
    let kept = kept.iter().find(|(held, _)| held.address == cell.address);
    kept.map_or(0, |(_, lines)| lines.len()) + most(written, cell)
}

/// How many rows a word could find over the cells in `order`: each
/// cell that says or wrote a thing, and what's under it.
pub fn could(order: &[Cell], kept: &[Under], written: &Written) -> usize {
    let rows = order.iter().map(|cell| under(cell, kept, written));
    rows.filter(|rows| *rows > 0).map(|rows| rows + 1).sum()
}

/// The rows of what `cell` wrote that answer the words typed, the
/// newest first and at most `MOST`, with one more that counts the
/// older ones that answer too. A line answers where it holds a word
/// typed and every other is in it or in what its cell goes by, so a
/// cell's name alone lists none of what it wrote, and its name with a
/// word lists what it wrote that holds the word.
fn answering(cell: &Cell, wrote: &[Wrote], words: &[String], goes_by: &str) -> Vec<Line> {
    let answers = |wrote: &&Wrote| {
        let holds = |word: &String| wrote.lowered.contains(word);
        words.iter().any(holds)
            && words
                .iter()
                .all(|word| holds(word) || goes_by.contains(word))
    };
    let mut holding = wrote.iter().rev().filter(answers);
    let row = |wrote: &Wrote| {
        let called = CALLED[usize::from(wrote.who == Who::Model)];
        lines::line(cell, (&format!("wrote {}", wrote.at), called), &wrote.words)
    };
    let mut rows: Vec<Line> = holding.by_ref().take(MOST).filter_map(row).collect();
    let older = holding.count();
    if older > 0 {
        let says = further(&older.to_string(), words);
        rows.extend(lines::line(cell, ("wrote older", CALLED[1]), &says));
    }
    let older = |line: Line| Line {
        older: true,
        ..line
    };
    rows.into_iter().map(older).collect()
}

/// What the cells in `order` say that answers what's typed, `kept`,
/// with what each wrote that answers it under its cell too, after
/// what it says: a cell that says nothing of the word and wrote it is
/// a row as one that says it is. With nothing typed no line anyone
/// wrote is a row, there being a session's worth under every cell.
pub fn beside(
    order: &[Cell],
    kept: Vec<Under>,
    written: &Written,
    typed: &str,
    quest: impl Fn(&Cell) -> String,
) -> Vec<Under> {
    let words = words(typed);
    let mut kept: HashMap<String, Vec<Line>> = kept
        .into_iter()
        .map(|(cell, lines)| (cell.address, lines))
        .collect();
    let under = |cell: &Cell| {
        let mut lines = kept.remove(&cell.address).unwrap_or_default();
        if let Some(wrote) = written.get(&cell.session) {
            let goes_by = goes_by(cell, &quest(cell));
            lines.extend(answering(cell, wrote, &words, &goes_by));
        }
        (!lines.is_empty()).then(|| (cell.clone(), lines))
    };
    order.iter().filter_map(under).collect()
}

/// A sessions folder of one test's own, gone again once the test is.
#[cfg(test)]
pub struct Folder(pub PathBuf);

#[cfg(test)]
impl Folder {
    /// An empty one, named for `test`.
    pub fn of(test: &str) -> Self {
        let named = format!("portal-wrote-{test}-{}", std::process::id());
        let folder = std::env::temp_dir().join(named);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder is made");
        Self(folder)
    }

    /// Writes the log `named`, a path under the folder, as `entries`,
    /// and gives where it is. Where it rolled over from `parent` it
    /// is written as the harness writes one: its first line names
    /// the parent, and a rollover's record ends what it starts with.
    pub fn log(&self, named: &str, parent: Option<&str>, entries: &[Value]) -> PathBuf {
        let path = self.fork(named, parent, entries);
        if let Some(parent) = parent {
            add(&path, &[rolled("r1", parent)]);
        }
        path
    }

    /// Writes the log `named` as `entries` after a first line that
    /// names `parent`, as pi writes a session forked from another.
    pub fn fork(&self, named: &str, parent: Option<&str>, entries: &[Value]) -> PathBuf {
        let path = self.0.join(named);
        fs::create_dir_all(path.parent().expect("a log is in a folder")).expect("its folder");
        let mut header = serde_json::json!({"type": "session", "version": 3, "cwd": "/src"});
        if let Some(parent) = parent {
            header["parentSession"] = Value::from(parent);
        }
        fs::write(&path, format!("{header}\n")).expect("a log is written");
        add(&path, entries);
        path
    }

    /// What `sessions` wrote as these logs hold it now, read from
    /// nothing: the last a reader of them is told.
    pub fn read(&self, sessions: &[&str]) -> Written {
        told(&mut Logs::of(Some(self.0.clone())), sessions).1
    }
}

#[cfg(test)]
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Adds `entries` to a log, each a line.
#[cfg(test)]
pub fn add(log: &Path, entries: &[Value]) {
    use std::io::Write;
    let mut held = fs::OpenOptions::new()
        .append(true)
        .open(log)
        .expect("a log");
    for entry in entries {
        writeln!(held, "{entry}").expect("a line is added");
    }
}

/// A rollover's record, as the harness ends a fresh log's start with
/// one: it names the log carried on from by its path.
#[cfg(test)]
pub fn rolled(id: &str, parent: &str) -> Value {
    serde_json::json!({"type": "custom", "id": id, "customType": "session-rollover",
        "data": {"parentSession": parent, "parentLeaf": "e0", "dropped": 0, "carried": {}}})
}

/// Something typed to a session, as its log keeps it.
#[cfg(test)]
pub fn typed(id: &str, text: &str) -> Value {
    serde_json::json!({"type": "message", "id": id,
        "message": {"role": "user", "content": text}})
}

/// Something a session's model wrote, as its log keeps it.
#[cfg(test)]
pub fn replied(id: &str, text: &str) -> Value {
    serde_json::json!({"type": "message", "id": id,
        "message": {"role": "assistant", "content": [{"type": "text", "text": text}]}})
}

/// Reads `sessions` from `logs`, and gives how many times it told of
/// them and what it told last.
#[cfg(test)]
fn told(logs: &mut Logs, sessions: &[&str]) -> (usize, Written) {
    let sessions: Vec<String> = sessions.iter().map(|id| (*id).to_owned()).collect();
    let (mut times, mut last) = (0, Written::new());
    logs.read(&sessions, |written| {
        times += 1;
        last = written;
    });
    (times, last)
}

#[cfg(test)]
pub(crate) mod tests {
    use serde_json::json;

    use super::*;
    use crate::cells::Standing;

    /// What a session wrote, each line as who wrote it and its words.
    fn of(written: &Written, session: &str) -> Vec<String> {
        let wrote = written
            .get(session)
            .into_iter()
            .flat_map(|wrote| wrote.iter());
        wrote
            .map(|wrote| {
                let who = CALLED[usize::from(wrote.who == Who::Model)];
                format!("{who}: {}", wrote.words)
            })
            .collect()
    }

    /// A quiet cell of the quest Q1, for the tests here and those of
    /// what is asked of the node for a cell with no log here.
    pub(crate) fn cell(address: &str, name: &str, session: &str) -> Cell {
        Cell {
            address: address.to_owned(),
            name: name.to_owned(),
            session: session.to_owned(),
            standing: Standing::Quiet,
            quest: "Q1".to_owned(),
        }
    }

    #[test]
    fn the_logs_folder_is_the_one_named_for_them_then_pi_s_own_then_the_account_s() {
        let set = [
            ("PI_CODING_AGENT_SESSION_DIR", "/logs"),
            ("PI_CODING_AGENT_DIR", "/pi"),
            ("HOME", "/home/joel"),
        ];
        // Each is tried with the ones before it unset.
        let from = |first: usize| {
            folder(|name| {
                let found = set[first..].iter().find(|(named, _)| *named == name);
                found.map(|(_, folder)| PathBuf::from(folder))
            })
        };
        let found = [from(0), from(1), from(2), from(3)];
        let folders = ["/logs", "/pi/sessions", "/home/joel/.pi/agent/sessions"];
        let named = folders.map(|folder| Some(PathBuf::from(folder)));
        assert_eq!(found[..3], named, "where pi keeps its logs");
        assert_eq!(found[3], None, "nothing names a folder");
    }

    #[test]
    fn a_line_is_read_as_pi_writes_what_was_typed_and_what_its_model_said() {
        let typed = concat!(
            r#"{"type":"message","id":"a1b2c3d4","parentId":"prev1234","#,
            r#""timestamp":"2024-12-03T14:00:01.000Z","message":{"role":"user","#,
            r#""content":"Hello","timestamp":1733234401000}}"#
        );
        let hello = ("a1b2c3d4".to_owned(), Who::Person, "Hello".to_owned());
        assert_eq!(written(typed), Some(hello), "what was typed");
        let said = concat!(
            r#"{"type":"message","id":"b2c3d4e5","parentId":"a1b2c3d4","#,
            r#""timestamp":"2024-12-03T14:00:02.000Z","message":{"role":"assistant","#,
            r#""content":[{"type":"text","text":"Hi!"}],"api":"anthropic-messages","#,
            r#""model":"claude-sonnet-4-5","stopReason":"stop","timestamp":1733234402000}}"#
        );
        let hi = ("b2c3d4e5".to_owned(), Who::Model, "Hi!".to_owned());
        assert_eq!(written(said), Some(hi), "what the model said");
        let printed = concat!(
            r#"{"type":"message","id":"c3d4e5f6","parentId":"b2c3d4e5","#,
            r#""message":{"role":"toolResult","toolCallId":"call_123","toolName":"bash","#,
            r#""content":[{"type":"text","text":"output"}],"isError":false}}"#
        );
        assert_eq!(written(printed), None, "what a tool printed was read");
    }

    #[test]
    fn only_what_he_typed_and_the_model_wrote_is_read_of_a_log() {
        let folder = Folder::of("only");
        let thought = json!({"type": "message", "id": "e3", "message": {"role": "assistant",
        "content": [
            {"type": "thinking", "thinking": "The token is sk-THOUGHT"},
            {"type": "text", "text": "I ran it."},
            {"type": "toolCall", "id": "c1", "name": "bash",
                "arguments": {"command": "echo sk-CALLED"}},
            {"type": "text", "text": "It printed nothing."},
        ]}});
        // What a tool printed can hold the very words a line that
        // was typed is known by.
        let printed = json!({"type": "message", "id": "e4", "message": {"role": "toolResult",
            "content": [{"type": "text", "text": "sk-PRINTED \"role\":\"user\""}]}});
        let pictured = json!({"type": "message", "id": "e2", "message": {"role": "user",
            "content": [{"type": "text", "text": "And look at this"},
                {"type": "image", "data": "c2stUElDVFVSRUQ=", "mimeType": "image/png"}]}});
        let entries = [
            typed("e1", "Run the gate"),
            pictured,
            thought,
            printed,
            typed(
                "e5",
                "[Automated message, no human input: carry on sk-AUTOMATED]",
            ),
            // What he himself opens with words like the header's is
            // his: only the whole of its opening says nobody typed.
            typed("e11", "[Automated message] is what it opens with"),
            json!({"type": "custom_message", "id": "e6", "customType": "mesh",
                "content": "sk-MESH \"role\":\"user\""}),
            json!({"type": "compaction", "id": "e7", "summary": "sk-SUMMED \"role\":\"user\""}),
            json!({"type": "message", "message": {"role": "user", "content": "sk-UNNAMED"}}),
            json!({"type": "message", "id": "e8", "message": {"role": "user", "content": 7}}),
            // Only an entry pi calls a message is one, whatever else
            // one may come to hold.
            json!({"type": "custom", "id": "e9",
                "message": {"role": "user", "content": "sk-OTHER"}}),
            // The model may open with the words a run's own start
            // opens with: only what was typed is told from them.
            replied("e10", "[Automated message] is how a run opens."),
        ];
        folder.log("--src--/2026-12-09T10-00-00-000Z_s1.jsonl", None, &entries);
        let read = of(&folder.read(&["s1"]), "s1");
        let held = [
            "you typed: Run the gate",
            "you typed: And look at this",
            "wrote: I ran it.",
            "wrote: It printed nothing.",
            "you typed: [Automated message] is what it opens with",
            "wrote: [Automated message] is how a run opens.",
        ];
        assert_eq!(read, held, "what a log holds of their words");
    }

    #[test]
    fn what_the_harness_the_machine_or_a_peer_said_in_his_place_is_no_line_of_his() {
        let outside = "is asking from outside this window";
        let others = [
            "  [Automated message, no human input: a job reports.] sk-SPACED".to_owned(),
            "The context was compacted to keep this session affordable. sk-OLD".to_owned(),
            "Compacting the context failed, so it was left as it is. sk-OLD".to_owned(),
            "Verification found 2 faults sk-OLD".to_owned(),
            " [Said by this machine's launcher: carry on sk-MACHINE]".to_owned(),
            format!("[WCJQSG {outside}: carry on sk-PEER]"),
        ];
        for other in &others {
            assert!(!own(other), "read as his own: {other}");
        }
        let his = [
            format!("[Joel {outside}: carry on]"),
            format!("[The person {outside}] carry on"),
            format!("[person {outside}] carry on"),
            // A bracket closed before those words holds no asker.
            format!("[1] the peer {outside}"),
            format!("WCJQSG {outside}, he said"),
            // A steer's frame opens its text: after a space it is his.
            format!(" [WCJQSG {outside}: carry on]"),
            "It said Verification found 2 faults".to_owned(),
        ];
        for typed in &his {
            assert!(own(typed), "not read as his own: {typed}");
        }
    }

    #[test]
    fn a_skill_s_page_is_read_as_the_line_he_typed_for_it() {
        let page = "<skill name=\"review-guide\" location=\"/nix/skills/review-guide\">\n\
            # How to Review sk-PAGE\nRead the diff.\n</skill>";
        let bare = Some("/skill:review-guide".to_owned());
        assert_eq!(
            skill_typed(page),
            bare,
            "a skill asked for by its name alone"
        );
        let with = format!("{page}\n\nthe portal's change\nand its tests");
        let words = "/skill:review-guide the portal's change\nand its tests";
        assert_eq!(
            skill_typed(&with),
            Some(words.to_owned()),
            "what he typed after"
        );
        // The page's last end is its end: one it quotes isn't.
        let quoting = page.replace("Read the diff.", "It ends at\n</skill>\n\nnot here");
        assert_eq!(
            skill_typed(&quoting),
            bare,
            "a page that quotes its own end"
        );
        let none = [
            "Read <skill name=\"x\" location=\"y\">\nz\n</skill>".to_owned(),
            "<skill name=\"\" location=\"y\">\nz\n</skill>".to_owned(),
            "<skill name=\"x\" location=\"y\">z\n</skill>".to_owned(),
            "<skill name=\"x\" location=\"y\">\nz".to_owned(),
            "<skill name=\"x\ny\" location=\"y\">\nz\n</skill>".to_owned(),
            "<skill name=\"x\" location=\"y\nz\">\nz\n</skill>".to_owned(),
            "<skill name=\"x\" where=\"y\">\nz\n</skill>".to_owned(),
            format!("{page}\nright after it"),
        ];
        for text in &none {
            assert_eq!(skill_typed(text), None, "read as a skill's page: {text}");
        }
        // In a log it is one row of his, and the page none.
        let folder = Folder::of("skill");
        let entries = [typed("e1", &with), replied("e2", page)];
        folder.log("2026-12-09T10-00-00-000Z_s1.jsonl", None, &entries);
        let read = of(&folder.read(&["s1"]), "s1");
        let his = [
            "you typed: /skill:review-guide the portal's change",
            "you typed: and its tests",
        ];
        assert_eq!(read[..2], his, "the line he typed, and no page");
        assert_eq!(read.len(), 6, "the model's words as they are: {read:#?}");
    }

    #[test]
    fn each_line_of_a_text_is_one_printable_line_cut_at_a_word_and_a_rule_or_fence_none() {
        let long = "word ".repeat(120);
        let text = format!("## Done\n\n```\n---\n  It\tworks \u{1b}[31mnow  \n{long}\n");
        let lines: Vec<Wrote> = said("e1", Who::Model, &text).collect();
        let words: Vec<&str> = lines.iter().map(|line| line.words.as_str()).collect();
        // What would colour the words after it is no longer a
        // sequence a terminal acts on.
        assert_eq!(words[..2], ["## Done", "It works [31mnow"], "{words:#?}");
        assert!(
            !words.iter().any(|line| line.chars().any(char::is_control)),
            "a line holds what a terminal would act on: {words:#?}"
        );
        assert_eq!(words.len(), 3, "a fence or a rule is a line: {words:#?}");
        let cut = words[2];
        assert!(
            cut.starts_with("word word") && cut.ends_with('\u{2026}') && cut.len() <= LONG + 3,
            "a long line isn't cut at a word within its room: {cut}"
        );
        let ats: Vec<&str> = lines.iter().map(|line| line.at.as_str()).collect();
        assert_eq!(ats, ["e1 0", "e1 1", "e1 2"], "each line of its entry");
        assert_eq!(lines[0].lowered, "## done", "what a word is looked for in");
    }

    #[test]
    fn a_log_is_found_by_its_session_in_the_folder_or_a_folder_of_it_and_no_deeper() {
        let folder = Folder::of("found");
        folder.log(
            "2026-12-09T10-00-00-000Z_s1.jsonl",
            None,
            &[typed("e1", "One")],
        );
        folder.log(
            "--src--/2026-12-09T10-00-00-000Z_s2.jsonl",
            None,
            &[typed("e1", "Two")],
        );
        let deep = "--src--/deeper/2026-12-09T10-00-00-000Z_s3.jsonl";
        let deep = folder.log(deep, None, &[typed("e1", "Three")]);
        // A link named as a log is, to a log that is real.
        let linked = folder.0.join("2026-12-09T10-00-00-000Z_s4.jsonl");
        std::os::unix::fs::symlink(&deep, linked).expect("a link is made");
        folder.log(
            "2026-12-09T10-00-00-000Z_s5.json",
            None,
            &[typed("e1", "Five")],
        );
        folder.log("s6.jsonl", None, &[typed("e1", "Six")]);
        let read = folder.read(&["s1", "s2", "s3", "s4", "s5", "s6", "none"]);
        let mut sessions: Vec<&str> = read.keys().map(String::as_str).collect();
        sessions.sort_unstable();
        assert_eq!(sessions, ["s1", "s2"], "the sessions with a log here");
        assert_eq!(of(&read, "s2"), ["you typed: Two"]);
        // A link is no log where the folder is listed, so one named
        // for a session stands in for no log of it that is real.
        let mut listed = HashMap::new();
        logs(&folder.0, true, &mut listed);
        let mut listed: Vec<&str> = listed.keys().map(String::as_str).collect();
        listed.sort_unstable();
        assert_eq!(listed, ["s1", "s2"], "the logs listed");
        let nowhere = told(&mut Logs::of(None), &["s1"]);
        assert_eq!(nowhere, (1, Written::new()), "no folder is no log");
    }

    #[test]
    fn a_log_changed_for_a_link_or_a_pipe_since_it_was_listed_is_not_read() {
        use std::process::Command;
        use std::sync::mpsc;
        use std::thread;
        use std::time::Duration;
        let folder = Folder::of("changed");
        let log = folder.log(
            "2026-12-09T10-00-00-000Z_s1.jsonl",
            None,
            &[typed("e1", "One")],
        );
        let (linked, pipe) = (folder.0.join("linked"), folder.0.join("pipe"));
        std::os::unix::fs::symlink(&log, &linked).expect("a link is made");
        let made = Command::new("mkfifo").arg(&pipe).status();
        assert!(made.is_ok_and(|made| made.success()), "a pipe is made");
        // On a thread, so a pipe nobody writes that was waited on
        // fails this in time and holds no test after it.
        let (say, said) = mpsc::channel();
        thread::spawn(move || {
            let read = |path: &Path| {
                let mut lines = 0;
                let to = read(path, 0, |_| lines += 1);
                (to.is_ok(), lines)
            };
            let device = Path::new("/dev/null");
            let _ = say.send([read(&log), read(&linked), read(&pipe), read(device)]);
        });
        let read = said.recv_timeout(Duration::from_secs(10));
        let read = read.expect("a pipe nobody writes was waited on");
        assert_eq!(read[0], (true, 2), "a plain log is read, both its lines");
        assert_eq!(read[1], (false, 0), "a link to a log was followed");
        assert_eq!(read[2], (false, 0), "a pipe was read as a log");
        // A device can be opened and sought in as a plain file can.
        assert_eq!(read[3], (false, 0), "a device was read as a log");
    }

    #[test]
    fn a_session_two_cells_name_or_none_names_has_no_log_read() {
        let cells = [
            cell("ROOMS1", "Rooms", "s1"),
            cell("KEYS02", "Keys", "s2"),
            cell("GATE01", "Gate", "s1"),
            cell("OLDONE", "Old", ""),
        ];
        assert_eq!(sessions(&cells), ["s2"], "the sessions read");
        // What was read while one cell named it is no row once two do.
        let folder = Folder::of("alone");
        for session in ["s1", "s2"] {
            let named = format!("2026-12-09T10-00-00-000Z_{session}.jsonl");
            folder.log(&named, None, &[typed("e1", "One")]);
        }
        let read = alone(&folder.read(&["s1", "s2"]), &cells);
        let kept: Vec<&str> = read.keys().map(String::as_str).collect();
        assert_eq!(kept, ["s2"], "the sessions that are rows");
    }

    #[test]
    fn a_log_read_again_gives_what_was_added_once_a_line_is_written_whole() {
        use std::io::Write;
        let folder = Folder::of("again");
        let log = "--src--/2026-12-09T10-00-00-000Z_s1.jsonl";
        let log = folder.log(log, None, &[typed("e1", "One")]);
        let mut logs = Logs::of(Some(folder.0.clone()));
        let (times, first) = told(&mut logs, &["s1", "s2"]);
        assert_eq!(
            (times, of(&first, "s1")),
            (2, vec!["you typed: One".to_owned()])
        );
        // Nothing added is told once, as it was.
        let (times, same) = told(&mut logs, &["s1", "s2"]);
        assert_eq!((times, &same), (1, &first), "a log nothing was added to");
        assert!(
            Arc::ptr_eq(&same["s1"], &first["s1"]),
            "a log nothing was added to was held anew"
        );
        // A line half written is read once its end is.
        let whole = replied("e2", "Two").to_string();
        let (start, end) = whole.split_at(40);
        let mut held = fs::OpenOptions::new()
            .append(true)
            .open(&log)
            .expect("a log");
        write!(held, "{start}").expect("half a line");
        let (times, half) = told(&mut logs, &["s1"]);
        assert_eq!((times, &half), (1, &first), "half a line was read");
        writeln!(held, "{end}").expect("the rest of it");
        let (times, both) = told(&mut logs, &["s1"]);
        assert_eq!(times, 2, "a line added is told as it's read");
        assert_eq!(of(&both, "s1"), ["you typed: One", "wrote: Two"]);
        // A session no longer asked of is forgotten, and one that
        // comes by a log is read.
        folder.log(
            "2026-12-09T11-00-00-000Z_s2.jsonl",
            None,
            &[typed("e1", "Other")],
        );
        let (_, other) = told(&mut logs, &["s2"]);
        assert_eq!(
            other.keys().collect::<Vec<_>>(),
            ["s2"],
            "one no longer asked of"
        );
        assert_eq!(of(&other, "s2"), ["you typed: Other"]);
    }

    #[test]
    fn a_log_cut_short_is_read_whole_again() {
        let folder = Folder::of("short");
        let name = "2026-12-09T10-00-00-000Z_s1.jsonl";
        let entries = [
            typed("e1", "One long line of his"),
            replied("e2", "And two"),
        ];
        folder.log(name, None, &entries);
        let mut logs = Logs::of(Some(folder.0.clone()));
        assert_eq!(told(&mut logs, &["s1"]).1["s1"].len(), 2, "the first read");
        folder.log(name, None, &[typed("e9", "New")]);
        let (_, gone) = told(&mut logs, &["s1"]);
        assert_eq!(gone, Written::new(), "a log cut short kept what it held");
        let (_, anew) = told(&mut logs, &["s1"]);
        assert_eq!(of(&anew, "s1"), ["you typed: New"], "read whole again");
    }

    #[test]
    fn a_log_that_rolled_over_reads_what_the_ones_before_held_each_entry_once() {
        let folder = Folder::of("rolled");
        // The first names the last as what it rolled over from, which
        // no log pi writes does: nothing is read twice or for ever.
        let first = [typed("e1", "First"), replied("e2", "Second")];
        let last = "/gone/--src--/2026-12-09T12-00-00-000Z_s1.jsonl";
        folder.log(
            "--src--/2026-12-09T10-00-00-000Z_p1.jsonl",
            Some(last),
            &first,
        );
        let second = [replied("e2", "Second"), typed("e3", "Third")];
        let before = "/gone/--src--/2026-12-09T10-00-00-000Z_p1.jsonl";
        folder.log(
            "--src--/2026-12-09T11-00-00-000Z_p2.jsonl",
            Some(before),
            &second,
        );
        let third = [typed("e3", "Third"), replied("e4", "Fourth\nand last")];
        // It is named by a path that is nowhere: its name is read.
        let before = "/gone/else_where/2026-12-09T11-00-00-000Z_p2.jsonl";
        let log = folder.log(
            "--src--/2026-12-09T12-00-00-000Z_s1.jsonl",
            Some(before),
            &third,
        );
        let mut logs = Logs::of(Some(folder.0.clone()));
        let held = [
            "you typed: First",
            "wrote: Second",
            "you typed: Third",
            "wrote: Fourth",
            "wrote: and last",
        ];
        assert_eq!(of(&told(&mut logs, &["s1"]).1, "s1"), held);
        add(&log, &[typed("e5", "Fifth")]);
        let more = of(&told(&mut logs, &["s1"]).1, "s1");
        assert_eq!(more.len(), 6, "what was added, after the rest: {more:#?}");
        assert_eq!(more[5], "you typed: Fifth");
        // One it names that isn't here ends there.
        let alone = [typed("e1", "Alone")];
        let missing = "/gone/2026-12-09T09-00-00-000Z_none.jsonl";
        folder.log("2026-12-09T12-00-00-000Z_s2.jsonl", Some(missing), &alone);
        assert_eq!(of(&folder.read(&["s2"]), "s2"), ["you typed: Alone"]);
    }

    #[test]
    fn a_fork_is_read_alone_and_a_log_s_newest_record_says_what_it_rolled_over_from() {
        let folder = Folder::of("fork");
        let made_from = "2026-12-09T10-00-00-000Z_p1.jsonl";
        let went_on = [typed("e1", "Shared"), replied("e2", "Only the parent's")];
        folder.log(made_from, None, &went_on);
        // A fork holds what it was made from up to where it forked,
        // and its first line names that log as a rollover's does.
        let forked = [typed("e1", "Shared"), typed("e3", "Only the fork's")];
        let fork = "2026-12-09T11-00-00-000Z_s1.jsonl";
        folder.fork(fork, Some(made_from), &forked);
        let held = ["you typed: Shared", "you typed: Only the fork's"];
        assert_eq!(of(&folder.read(&["s1"]), "s1"), held, "a fork's own words");
        // A fork that then rolled over is read back to the fork, and
        // no further: the record alone is followed.
        let after = [typed("e4", "After the roll")];
        folder.log("2026-12-09T12-00-00-000Z_s2.jsonl", Some(fork), &after);
        let held = [held[0], held[1], "you typed: After the roll"];
        assert_eq!(of(&folder.read(&["s2"]), "s2"), held, "back to the fork");
        // Where a log holds two records the newest is the one, and
        // one that names no log leaves the one before it standing.
        let other = [typed("e5", "Another's")];
        folder.log("2026-12-09T09-00-00-000Z_p2.jsonl", None, &other);
        let twice = [
            rolled("r2", "/gone/2026-12-09T09-00-00-000Z_p2.jsonl"),
            rolled("r3", &format!("/gone/{made_from}")),
            json!({"type": "custom", "id": "r4", "customType": "session-rollover",
                "data": {"parentLeaf": "e0"}}),
            // What only looks like one is none: a record is pi's
            // custom entry, whatever else holds its words.
            json!({"type": "custom_message", "id": "r5", "customType": "session-rollover",
                "data": {"parentSession": "/gone/2026-12-09T09-00-00-000Z_p2.jsonl"}}),
            typed("e6", "Its own"),
        ];
        folder.fork("2026-12-09T13-00-00-000Z_s3.jsonl", None, &twice);
        let held = [
            "you typed: Shared",
            "wrote: Only the parent's",
            "you typed: Its own",
        ];
        assert_eq!(of(&folder.read(&["s3"]), "s3"), held, "the newest record");
    }

    #[test]
    fn a_log_is_read_back_through_no_more_than_eight_it_rolled_over_from() {
        let folder = Folder::of("chain");
        let named = |nth: usize| format!("2026-12-09T10-00-{nth:02}-000Z_p{nth}.jsonl");
        for nth in 0..=ROLLED + 1 {
            let parent = nth.checked_sub(1).map(named);
            let entry = typed(&format!("e{nth}"), &format!("Log {nth}"));
            folder.log(&named(nth), parent.as_deref(), &[entry]);
        }
        let last = format!("p{}", ROLLED + 1);
        let read = of(&folder.read(&[last.as_str()]), &last);
        let line = |nth: usize| format!("you typed: Log {nth}");
        let held: Vec<String> = (1..=ROLLED + 1).map(line).collect();
        assert_eq!(read, held, "its own log and the eight before it");
    }

    #[test]
    fn the_oldest_lines_go_once_a_session_holds_more_than_is_kept() {
        let folder = Folder::of("kept");
        // Each entry is a hundred lines of a hundred bytes.
        let entry = |id: usize| {
            let line = |nth: usize| format!("{id:03} {nth:03} {}", "x".repeat(92));
            let text: Vec<String> = (0..100).map(line).collect();
            replied(&format!("e{id}"), &text.join("\n"))
        };
        let before: Vec<Value> = (0..40).map(entry).collect();
        folder.log("2026-12-09T10-00-00-000Z_p1.jsonl", None, &before);
        let entries: Vec<Value> = (40..70).map(entry).collect();
        let parent = "2026-12-09T10-00-00-000Z_p1.jsonl";
        let log = folder.log("2026-12-09T11-00-00-000Z_s1.jsonl", Some(parent), &entries);
        let mut logs = Logs::of(Some(folder.0.clone()));
        let read = told(&mut logs, &["s1"]).1;
        let bytes =
            |read: &Written| -> usize { read["s1"].iter().map(|wrote| wrote.words.len()).sum() };
        // Thirty entries of the log itself are 300,000 bytes, and
        // the one before fills what room is left with its newest.
        assert_eq!(bytes(&read), KEPT - KEPT % 100, "what room there is");
        let (oldest, newest) = (
            &read["s1"][0].words,
            &read["s1"].last().expect("lines").words,
        );
        assert!(oldest.starts_with("017 058 "), "the oldest kept: {oldest}");
        assert!(newest.starts_with("069 099 "), "the newest: {newest}");
        // What is added past it takes the oldest's place.
        let added: Vec<Value> = (70..130).map(entry).collect();
        add(&log, &added);
        let read = told(&mut logs, &["s1"]).1;
        assert_eq!(bytes(&read), KEPT - KEPT % 100, "what is kept of it");
        let (oldest, newest) = (
            &read["s1"][0].words,
            &read["s1"].last().expect("lines").words,
        );
        assert!(oldest.starts_with("077 058 "), "the oldest kept: {oldest}");
        assert!(newest.starts_with("129 099 "), "the newest: {newest}");
        // A log alone that holds more than is kept, and less than
        // the twice of it that is held as it is read, keeps no more.
        let alone: Vec<Value> = (0..80).map(entry).collect();
        folder.log("2026-12-09T12-00-00-000Z_s2.jsonl", None, &alone);
        let read = folder.read(&["s2"]);
        let held: usize = read["s2"].iter().map(|wrote| wrote.words.len()).sum();
        assert_eq!(held, KEPT - KEPT % 100, "what a first read keeps");
    }

    /// A cell's rows, each as its row reads.
    fn rows(under: &[Under]) -> Vec<String> {
        let lines = |(cell, lines): &Under| {
            let lines = lines.iter().map(|line| line.says.clone());
            std::iter::once(cell.address.clone())
                .chain(lines)
                .collect::<Vec<String>>()
        };
        under.iter().flat_map(lines).collect()
    }

    /// Two cells of one quest, and what the first says now.
    fn two() -> (Vec<Cell>, Vec<Under>) {
        let gate = cell("GATE01", "Gate Keeper", "s1");
        let now = lines::line(&gate, ("now", "now"), "Rebasing").expect("a line");
        let cells = vec![gate.clone(), cell("MIRROR", "The Mirror Builds", "s2")];
        (cells, vec![(gate, vec![now])])
    }

    #[test]
    fn a_word_typed_finds_what_a_cell_wrote_under_it_the_newest_first() {
        let folder = Folder::of("word");
        let gate = [
            typed("e1", "Rebase the gate onto main"),
            replied("e2", "I rebased it.\nThen I pushed the branch."),
        ];
        folder.log("2026-12-09T10-00-00-000Z_s1.jsonl", None, &gate);
        let mirror = [replied("e1", "The mirror REBASED too")];
        folder.log("2026-12-09T10-00-00-000Z_s2.jsonl", None, &mirror);
        let written = folder.read(&["s1", "s2"]);
        let (cells, kept) = two();
        let quest = |_: &Cell| "Keys for Rooms".to_owned();
        // Nothing typed lists nothing anyone wrote.
        let none = beside(&cells, kept.clone(), &written, " ", quest);
        assert_eq!(none, kept, "what was written is listed with nothing typed");
        let found = beside(&cells, kept.clone(), &written, "Rebas", quest);
        let held = [
            "GATE01",
            "  now       Rebasing",
            "  wrote     I rebased it.",
            "  you typed Rebase the gate onto main",
            "MIRROR",
            "  wrote     The mirror REBASED too",
        ];
        assert_eq!(rows(&found), held);
        let wrote: Vec<&Line> = found.iter().flat_map(|(_, lines)| &lines[..]).collect();
        assert!(
            wrote[1..].iter().all(|line| line.older),
            "a line someone wrote is a row with nothing typed"
        );
        let keys: Vec<&str> = wrote.iter().map(|line| line.key.as_str()).collect();
        let named = [
            "GATE01 now",
            "GATE01 wrote e2 0",
            "GATE01 wrote e1 0",
            "MIRROR wrote e1 0",
        ];
        assert_eq!(
            keys, named,
            "each row told from every other, under its cell"
        );
        assert_eq!(wrote[1].parts(), ("wrote", "I rebased it."));
        // What a cell goes by lists none of what it wrote by itself,
        // and narrows a word to that cell's.
        let named = beside(&cells, Vec::new(), &written, "gate", quest);
        assert_eq!(
            rows(&named),
            ["GATE01", "  you typed Rebase the gate onto main"]
        );
        let narrowed = beside(&cells, Vec::new(), &written, "mirror rebas", quest);
        assert_eq!(
            rows(&narrowed),
            ["MIRROR", "  wrote     The mirror REBASED too"]
        );
        let quested = beside(&cells, Vec::new(), &written, "keys pushed", quest);
        assert_eq!(
            rows(&quested),
            ["GATE01", "  wrote     Then I pushed the branch."]
        );
        let neither = beside(&cells, Vec::new(), &written, "rebas nowhere", quest);
        assert_eq!(rows(&neither), [""; 0], "a word no line or cell holds");
    }

    #[test]
    fn a_word_a_cell_wrote_often_lists_its_newest_and_counts_the_older() {
        let folder = Folder::of("often");
        let text: Vec<String> = (0..MOST + 5).map(|nth| format!("Again {nth}")).collect();
        let entries = [replied("e1", &text.join("\n")), typed("e2", "Not that")];
        folder.log("2026-12-09T10-00-00-000Z_s1.jsonl", None, &entries);
        let written = folder.read(&["s1"]);
        let (cells, kept) = two();
        let found = beside(&cells, Vec::new(), &written, "AGAIN", |_| String::new());
        let found = rows(&found);
        assert_eq!(found.len(), 1 + MOST + 1, "{found:#?}");
        assert_eq!(found[1], "  wrote     Again 24", "the newest first");
        assert_eq!(found[MOST], "  wrote     Again 5", "the last of the most");
        let older = "  wrote     \u{2026} and 5 older lines hold again";
        assert_eq!(found[MOST + 1], older);
        // The list counts as many rows as a word could find: both
        // cells' rows where each says or wrote something.
        assert_eq!(
            most(&written, &cells[0]),
            MOST + 1,
            "the most and the count"
        );
        assert_eq!(most(&written, &cells[1]), 0, "a cell that wrote nothing");
        assert_eq!(could(&cells, &kept, &written), 1 + 1 + MOST + 1);
        assert_eq!(
            could(&cells, &[], &Written::new()),
            0,
            "nothing said or written"
        );
        let few = [typed("e1", "One\nTwo")];
        folder.log("2026-12-09T10-00-00-000Z_s2.jsonl", None, &few);
        let written = folder.read(&["s1", "s2"]);
        assert_eq!(could(&cells, &[], &written), 1 + MOST + 1 + 1 + 2);
    }

    #[test]
    fn lines_another_machine_s_reader_found_are_rows_as_those_read_here_are() {
        let (cells, _) = two();
        let words = ["keys".to_owned()];
        let far = vec![
            Wrote::older("5", &words),
            // What isn't drawn is dropped before the ends are
            // trimmed, so a blank it stood before leads no row.
            Wrote::afar(Who::Person, "e1 0".to_owned(), "\u{7}  Cut\tthe KEYS \u{7}"),
            Wrote::afar(Who::Model, "e2 3".to_owned(), &"keys ".repeat(200)),
        ];
        assert_eq!(far[1].words, "Cut the KEYS", "one printable line");
        assert_eq!(
            far[1].lowered, "cut the keys",
            "what a word is looked for in"
        );
        assert!(far[2].words.chars().count() <= LONG, "cut as one read here");
        let written = Written::from([("s2".to_owned(), Arc::new(far))]);
        let found = beside(&cells, Vec::new(), &written, "Keys", |_| String::new());
        let said = rows(&found);
        assert_eq!(said[0], "MIRROR", "under its cell");
        assert_eq!(said[2], "  you typed Cut the KEYS", "the newest first");
        // The row that counts the older ones is the one a cell's own
        // older lines have here, so a choice on it stays on it.
        assert_eq!(said[3], "  wrote     \u{2026} and 5 older lines hold keys");
        let keys: Vec<&str> = found[0].1.iter().map(|line| line.key.as_str()).collect();
        assert_eq!(keys[1..], ["MIRROR wrote e1 0", "MIRROR wrote older"]);
    }
}
