//! Whether the machine is held: a hold sent to every session, as before a
//! reboot, asks that nothing new starts until its sender ends it. The net
//! is no session, so it reads the mesh's messages itself, from the folder
//! `MERGE_NET_MESH` names, or the harness's under XDG's state. A hold
//! ends when its sender answers it or sends one in its place, or when the
//! machine boots after it was sent. The harness files older messages into
//! a folder for each day and may leave a hold above its answer, so both
//! levels are read: on 11 November one Monday hold, whose end had gone
//! into its day's folder, stood again and held the net for half an hour.
//!
//! Not every hold on the machine is about the net's work. On 19 November
//! holds on concluding quests and on reaching Slack stopped it for over
//! three hours while 21 merges landed. So a hold passes the net by only
//! when it names a subject that isn't the net's (`ELSEWHERE`) and none of
//! the net's work (`NETS_WORK`); any other hold stops it, so one that says
//! too little fails closed. The net's work is matched by the start of a
//! word (`NETS_WORK`), so "rebooted" and "deploying" count, and by a few
//! words matched whole (`NETS_WORDS`); a hold that stops everything, as
//! "start nothing", names the net's work too. A sentence saying what goes
//! on, as "it doesn't hold builds" or "Slack is fine", frees only what its
//! phrase is said of in its own clause (`FREES_AFTER`, `FREES_BEFORE`), so
//! a reboot beside it still holds, and frees nothing when it holds
//! something as well (`HOLDING`), as "documents are fine but start no
//! builds" does. Only a list after "doesn't hold" frees an event such as a
//! reboot (`EVENTS`). A renewal that doesn't restate its subject, as "no
//! quest" or "Slack only" beside it do, is about whatever the hold it
//! replaces was about, and stops the net when that hold can't be found.
//! This reads
//! the hold's words, a stopgap until a hold carries its scope in a field of
//! its own.
//!
//! The net reads the folder rather than asking the machine's mycelium
//! node, which answers a message by its id but lists none and says nothing
//! of holds, while every message sent still lands in the folder. Each read
//! parses only the files it hasn't seen (`Kept`).

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// The groups a hold for the whole machine goes to.
const EVERYONE: [&str; 2] = ["#machine", "#all"];

/// Words naming a hold's subject that the net never touches. "Quest" is
/// none, since "for every quest" opens holds on anything.
const ELSEWHERE: [&str; 5] = ["conclude", "concluding", "retire", "retiring", "slack"];

/// How a sentence opens that says when its hold ends rather than what it
/// holds, as "It stays until the Mac's update lands" does.
const TERMS: [&str; 7] = [
    "it stays",
    "this stays",
    "the hold stays",
    "it lasts",
    "this lasts",
    "it ends when",
    "this ends when",
];

/// Words that, in a sentence saying when its hold ends, say it holds
/// something too, as "it stays until 22:00: start no builds" does. Words
/// of time, as "after" is, are no such word there.
const TERM_HOLDS: [&str; 12] = [
    "no", "nothing", "not", "never", "don", "won", "hold", "stop", "wait", "avoid", "leave",
    "pause",
];

/// The net's own names, which hold it in a sentence freeing nothing and
/// are neutral in one freeing something, since a hold names the net there
/// only to say it carries on.
const NETS_NAMES: [&str; 2] = ["merge-net", "merge net"];

/// The starts of words naming what the net does, what a hold on it would
/// be about, or a hold on everything.
const NETS_WORK: [&str; 41] = [
    "build", "rebuild", "eval", "offload", "test", "merg", "revert", "switch", "restart", "reboot",
    "suspend", "sleep", "shut", "power", "halt", "heavy", "park", "push", "upload", "fetch",
    "quiet", "load", "daemon", "deploy", "compil", "cargo", "disk", "memory", "stop", "paus",
    "freez", "drain", "job", "run", "start", "boot", "kernel", "upgrad", "roll", "firmware",
    "flash",
];

/// Phrases naming the net's work in words too common to count alone, as
/// "lands" and "down" are.
const NETS_PHRASES: [&str; 5] = ["on main", "to main", "goes down", "go down", "going down"];

/// Short words naming the net's work, matched whole, since their starts
/// begin everyday words too, as "gate" begins the Tool Gateway.
const NETS_WORDS: [&str; 10] = [
    "nix", "vm", "vms", "cpu", "net", "gate", "gates", "ci", "ram", "kvm",
];

/// Words that, in a sentence freeing something, say it holds something
/// too, so the sentence is read for what it holds after all.
const HOLDING: [&str; 20] = [
    "no", "nothing", "not", "never", "stop", "don", "won", "until", "till", "unless", "but",
    "except", "wait", "avoid", "hold", "while", "once", "after", "before", "from",
];

/// The starts of words naming what happens to the machine, which only a
/// list after "doesn't hold" frees: "the laptop reboots and Slack is fine"
/// holds.
const EVENTS: [&str; 13] = [
    "reboot", "boot", "suspend", "sleep", "shut", "power", "halt", "kernel", "upgrad", "roll",
    "firmware", "flash", "freez",
];

/// What a sentence says to leave alone what follows, up to its next such
/// phrase or clause (`AFTER_ENDS`): a list, whose items are at most `FEW`
/// words each, since a longer one may be a clause of its own. `HOLDING` is
/// read in what remains once these are taken out.
const FREES_AFTER: [&str; 3] = ["doesn't hold", "does not hold", "don't hold"];

/// Where what "doesn't hold" frees ends: a clause of its own begins.
const AFTER_ENDS: [&str; 6] = [", and ", " and ", ", so ", ", but ", ", while ", ", then "];

/// The most words an item of what "doesn't hold" frees may have, as "pi
/// host cuts" does; "the laptop reboots at 21:00" is a clause.
const FEW: usize = 3;

/// Words opening a clause rather than an item of a list, after its first:
/// "Slack, the laptop reboots" frees only Slack. An item of more than one
/// word naming the net's work is a clause too, as "the Mac reboots" is
/// with no article.
const CLAUSE_OPENS: [&str; 7] = ["the", "a", "an", "my", "our", "its", "this"];

/// The most words before "is fine" it frees, as "concluding or retiring a
/// document is fine" does.
const FEW_BEFORE: usize = 5;

/// Where what "is fine" frees begins, read back from it.
const BEFORE_BEGINS: [&str; 7] = [
    ", and ", " and ", ", so ", ", but ", ", while ", ", then ", ", ",
];

/// What a sentence says to leave alone what comes before it, back to its
/// last such phrase or clause (`BEFORE_BEGINS`), unless that is more than
/// `FEW_BEFORE` words or names one of the `EVENTS`.
const FREES_BEFORE: [&str; 6] = [
    "not held",
    "carry on",
    "carries on",
    "is fine",
    "are fine",
    "unaffected",
];

/// What of `sentence` is left holding once what it frees is taken out: the
/// words after "doesn't hold", or before "carries on", as far as the phrase
/// or clause beside it. A sentence still naming a holding word once its
/// phrases are gone is left whole, and what comes before "carries on" is
/// kept when it names an `event`.
fn held_part(
    sentence: &str,
    holding: impl Fn(&str) -> bool,
    event: impl Fn(&str) -> bool,
    work: impl Fn(&str) -> bool,
) -> String {
    let mut found: Vec<(usize, usize, bool)> = FREES_AFTER
        .iter()
        .map(|phrase| (phrase, true))
        .chain(FREES_BEFORE.iter().map(|phrase| (phrase, false)))
        .flat_map(|(phrase, after)| {
            sentence
                .match_indices(phrase)
                .map(move |(at, _)| (at, at + phrase.len(), after))
        })
        .collect();
    if found.is_empty() {
        return sentence.to_owned();
    }
    found.sort_unstable();
    let mut unphrased = sentence.to_owned();
    for phrase in FREES_AFTER.iter().chain(&FREES_BEFORE) {
        unphrased = unphrased.replace(phrase, " ");
    }
    if holding(&unphrased) {
        return sentence.to_owned();
    }
    let count = |part: &str| {
        part.split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|word| !word.is_empty())
            .count()
    };
    let mut kept = vec![true; sentence.len()];
    for (index, &(start, end, after)) in found.iter().enumerate() {
        let (from, to) = if after {
            let phrase = found.get(index + 1).map_or(sentence.len(), |next| next.0);
            let clause = AFTER_ENDS
                .iter()
                .filter_map(|ends| sentence[end..].find(ends).map(|at| end + at))
                .min()
                .unwrap_or(sentence.len());
            // What it frees is a list, of items split by ", " and " or ";
            // it ends before the first item of more than `FEW` words, as a
            // clause spliced on is, or a later one that opens as a clause
            // does.
            let mut to = phrase.min(clause);
            let mut item = end;
            while item < to {
                let (stops, next) = [", ", " or "]
                    .iter()
                    .filter_map(|split| sentence[item..to].find(split).map(|at| (at, split.len())))
                    .min()
                    .map_or((to, to), |(at, len)| (item + at, item + at + len));
                // The item without the word or comma that splits it off.
                let part = &sentence[item..stops];
                let opens = part
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .find(|word| !word.is_empty())
                    .is_some_and(|word| CLAUSE_OPENS.contains(&word));
                let clause = count(part) > 1 && work(part);
                if count(part) > FEW || (item > end && opens) || clause {
                    to = item;
                }
                item = next;
            }
            (start, to)
        } else {
            let phrase = index.checked_sub(1).map_or(0, |last| found[last].1);
            let clause = BEFORE_BEGINS
                .iter()
                .filter_map(|begins| sentence[..start].rfind(begins).map(|at| at + begins.len()))
                .max()
                .unwrap_or(0);
            let from = phrase.max(clause).min(start);
            if count(&sentence[from..start]) > FEW_BEFORE || event(&sentence[from..start]) {
                continue;
            }
            (from, end)
        };
        kept[from.min(start)..to.max(end)].fill(false);
    }
    sentence
        .char_indices()
        .map(|(at, c)| if kept[at] { c } else { ' ' })
        .collect()
}

/// Whether a hold's `text` is about the net's work: a sentence that holds
/// something names some of it, or the hold names no subject the net is
/// known to be clear of.
fn about_the_net(text: &str) -> bool {
    // A typographic apostrophe is read as a plain one, so "doesn’t hold"
    // frees as "doesn't hold" does.
    let lower = text.to_ascii_lowercase().replace('\u{2019}', "'");
    let words = |part: &str| -> Vec<String> {
        part.split(|c: char| !c.is_ascii_alphanumeric())
            .map(str::to_owned)
            .collect()
    };
    let names = |part: &str, set: &[&str]| words(part).iter().any(|w| set.contains(&w.as_str()));
    let nets_work = |part: &str| {
        // Padded, so "on main" never matches "on maintenance".
        let spaced: Vec<String> = words(part).into_iter().filter(|w| !w.is_empty()).collect();
        let spaced = format!(" {} ", spaced.join(" "));
        NETS_PHRASES
            .iter()
            .any(|phrase| spaced.contains(&format!(" {phrase} ")))
            || words(part).iter().any(|word| {
                NETS_WORDS.contains(&word.as_str())
                    || NETS_WORK.iter().any(|start| word.starts_with(start))
            })
    };
    let event = |part: &str| {
        words(part)
            .iter()
            .any(|word| EVENTS.iter().any(|start| word.starts_with(start)))
    };
    // A colon splits no sentence, since it splits a time in two too. A
    // sentence saying when its hold ends is read only for a word that holds
    // something beside the net's work, since its end is often a switch.
    let holds_its_work = lower.split(['.', ';', '!', '?']).any(|sentence| {
        // Its own opening, as "the hold stays", holds nothing.
        if let Some(term) = TERMS
            .iter()
            .find(|term| sentence.trim_start().starts_with(*term))
        {
            let rest = &sentence.trim_start()[term.len()..];
            return names(rest, &TERM_HOLDS) && nets_work(rest);
        }
        // The net's name holds it in a sentence freeing nothing, and is
        // neutral in one freeing something, as "so merge-net and the
        // trains carry on" is.
        let frees = FREES_AFTER
            .iter()
            .chain(&FREES_BEFORE)
            .any(|p| sentence.contains(p));
        if !frees && NETS_NAMES.iter().any(|name| sentence.contains(name)) {
            return true;
        }
        let mut unnamed = sentence.to_owned();
        for name in NETS_NAMES {
            unnamed = unnamed.replace(name, "it");
        }
        let held = held_part(&unnamed, |rest| names(rest, &HOLDING), event, nets_work);
        // Kept whole, the sentence holds something too, and its name for
        // the net is what it holds, as "Slack is fine, but hold merge-net
        // until 22:00" does.
        (held == unnamed && NETS_NAMES.iter().any(|name| sentence.contains(name)))
            || nets_work(&held)
    });
    holds_its_work || !names(&lower, &ELSEWHERE)
}

/// Whether `text` restates what it holds: "no quest", or "only" right
/// beside a subject the net never touches, as "conclude or retire no
/// quest" and "this covers Slack only" do. "My Slack hold, no change"
/// restates nothing.
fn restates(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    words.windows(2).any(|pair| {
        (pair[0] == "no" && pair[1].starts_with("quest"))
            || (ELSEWHERE.contains(&pair[0]) && pair[1] == "only")
            || (pair[0] == "only" && ELSEWHERE.contains(&pair[1]))
    })
}

/// Whether `hold` is about the net's work, or is a renewal saying too
/// little to stand alone whose hold it replaces is, or can't be found. A
/// renewal restating its subject, as "conclude or retire no quest" does,
/// says all it holds, so a switch the hold it replaces mentioned in passing
/// is dropped; one naming it only, as "renewing the conclude hold until
/// 21:00" does, keeps what that hold held.
fn about(hold: &Value, messages: &[Value]) -> bool {
    let mut at = hold;
    // A chain of renewals is short; the bound keeps a loop of them finite.
    for _ in 0..=messages.len().min(64) {
        let text = at["text"].as_str().unwrap_or_default();
        if about_the_net(text) {
            return true;
        }
        if restates(text) || !at["supersedes"].is_string() {
            return false;
        }
        let renewed = messages
            .iter()
            .find(|earlier| earlier["from"] == at["from"] && earlier["id"] == at["supersedes"]);
        match renewed {
            Some(earlier) => at = earlier,
            None => return true,
        }
    }
    true
}

/// The mesh's messages folder.
pub fn messages() -> PathBuf {
    if let Some(folder) = std::env::var_os("MERGE_NET_MESH").filter(|folder| !folder.is_empty()) {
        return PathBuf::from(folder);
    }
    let state = std::env::var_os("XDG_STATE_HOME")
        .filter(|folder| !folder.is_empty())
        .map_or_else(
            || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state"),
            PathBuf::from,
        );
    state.join("pi/agentic-harness.pi/mesh-workflow/messages")
}

/// When the machine booted, in milliseconds since the epoch, from
/// /proc/stat's `btime`; none where it can't be read.
pub fn booted() -> Option<u64> {
    let stat = fs::read_to_string("/proc/stat").ok()?;
    let seconds: u64 = stat
        .lines()
        .find_map(|line| line.strip_prefix("btime "))?
        .trim()
        .parse()
        .ok()?;
    Some(seconds * 1000)
}

/// What stops the net: a hold's text, or a pause's, and who it's from, so
/// cadence can ask the holder when one stops the net too long.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub why: String,
    /// The mesh address of the session whose hold it is, or nothing where
    /// none holds it, as a pause file holds it.
    pub from: Option<String>,
}

/// How long after a folder last changed its stamp is trusted to say it
/// hasn't changed since: a file renamed in within the same tick of the
/// kernel's clock as the read before leaves the stamp as it was.
const SETTLED: Duration = Duration::from_secs(1);

/// How soon after one read the next lists the folders again, while a
/// change is too new to trust its stamp: thousands of asks a second would
/// otherwise each list tens of thousands of files for that second. A hold
/// is read at most this late. The tests read each change at once.
const AGAIN: Duration = Duration::from_millis(if cfg!(test) { 0 } else { 100 });

/// What the net keeps of one messages folder between reads. Every worker
/// asks `World::held`, 24.6 million times in one round on 25 November, and
/// each ask parsed every message since the boot afresh: those parsed
/// copies were 1.17 GB of the net's 2.2 GB peak. A message is renamed into
/// place whole and never changes, and one arriving, or filed into its
/// day's folder, changes the folder it lands in. So an ask finding every
/// folder as it was answers as the last did, and one that doesn't parses
/// only the files it hasn't seen.
#[derive(Default)]
struct Kept {
    /// Milliseconds since the epoch; a file sent before it is never read.
    since: u64,
    /// When the folder and each of its day folders last changed, as the
    /// last read found them, and when that read was.
    stamps: Vec<(PathBuf, SystemTime)>,
    read_at: Option<SystemTime>,
    /// Each file read, by its name, which it keeps in its day's folder:
    /// when it was sent and what of it the net reads, or nothing for a
    /// message no hold turns on.
    files: HashMap<OsString, Option<(u64, Value)>>,
    answer: Option<Held>,
    /// How many reads of the folders and parses of files there have been,
    /// for the test that a quiet folder costs neither.
    reads: usize,
    parsed: usize,
}

/// What the net keeps of each messages folder it reads.
static KEPT: Mutex<Option<HashMap<PathBuf, Kept>>> = Mutex::new(None);

/// When `path` last changed, or nothing where that can't be read.
fn changed(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|meta| meta.modified()).ok()
}

/// When a message file's name says it was sent, in milliseconds; nothing
/// for any other file, as a dot-file still being written is.
fn sent_at(name: &OsStr) -> Option<u64> {
    name.to_str()?.split('-').next()?.parse().ok()
}

/// Whether `message` goes to every session on the machine.
fn to_everyone(message: &Value) -> bool {
    message["to"].as_array().is_some_and(|to| {
        to.iter()
            .any(|group| EVERYONE.iter().any(|name| group == name))
    })
}

/// What of `message` the net reads, or nothing for one no hold turns on:
/// no hold, sent to no group for the whole machine, answering and replacing
/// nothing. Only a hold's words are read, and a message a hold replaces
/// went where the hold goes, to everyone, so only those keep their text.
fn what_the_net_reads(message: &Value) -> Option<Value> {
    let worded = message["intent"] == "hold" || to_everyone(message);
    if !worded && !message["re"].is_string() && !message["supersedes"].is_string() {
        return None;
    }
    let fields: &[&str] = if worded {
        &["id", "from", "to", "intent", "re", "supersedes", "text"]
    } else {
        &["id", "from", "intent", "re", "supersedes"]
    };
    let kept = fields
        .iter()
        .filter_map(|field| Some(((*field).to_owned(), message.get(*field)?.clone())))
        .collect();
    Some(Value::Object(kept))
}

impl Kept {
    /// Whether every folder is as the last read found it, and that read
    /// came long enough after the newest change to have seen all of it.
    fn unchanged(&self) -> bool {
        let Some(read_at) = self.read_at else {
            return false;
        };
        if read_at.elapsed().is_ok_and(|since| since < AGAIN) {
            return true;
        }
        let settled = self
            .stamps
            .iter()
            .all(|(_, at)| read_at.duration_since(*at).is_ok_and(|age| age >= SETTLED));
        settled
            && self
                .stamps
                .iter()
                .all(|(path, at)| changed(path) == Some(*at))
    }

    /// Reads `folder` and its day folders again, parsing only the files
    /// not yet seen and letting go of those gone, and answers whether what
    /// the net reads changed; nothing where the folder can't be read.
    fn read(&mut self, folder: &Path) -> Option<bool> {
        self.reads += 1;
        // Each stamp is taken before its folder is listed, so a file
        // arriving between the two is read again next time, never missed.
        let read_at = SystemTime::now();
        let mut stamps = vec![(folder.to_owned(), changed(folder)?)];
        let mut entries = Vec::new();
        for entry in fs::read_dir(folder).ok()?.filter_map(Result::ok) {
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                entries.push(entry);
                continue;
            }
            let day = entry.path();
            if let (Some(at), Ok(listed)) = (changed(&day), fs::read_dir(&day)) {
                stamps.push((day, at));
                entries.extend(listed.filter_map(Result::ok));
            }
        }
        let mut seen = HashSet::new();
        let mut moved = false;
        for entry in entries {
            let name = entry.file_name();
            let Some(at) = sent_at(&name).filter(|at| *at >= self.since) else {
                continue;
            };
            if !self.files.contains_key(&name) {
                self.parsed += 1;
                let text = fs::read_to_string(entry.path()).ok();
                // One that can't be read yet is tried again next time.
                let Some(message) = text.and_then(|text| serde_json::from_str(&text).ok()) else {
                    continue;
                };
                let read = what_the_net_reads(&message).map(|message| (at, message));
                moved |= read.is_some();
                self.files.insert(name.clone(), read);
            }
            seen.insert(name);
        }
        let before = self.files.len();
        self.files.retain(|name, _| seen.contains(name));
        self.stamps = stamps;
        self.read_at = Some(read_at);
        Some(moved || self.files.len() != before)
    }

    /// The messages kept, oldest first.
    fn messages(&self) -> Vec<Value> {
        let mut sent: Vec<&(u64, Value)> = self.files.values().flatten().collect();
        sent.sort_by_key(|(at, _)| *at);
        sent.into_iter()
            .map(|(_, message)| message.clone())
            .collect()
    }
}

/// How many times the net has read `folder` and parsed a file of it.
#[cfg(test)]
fn costs(folder: &Path) -> (usize, usize) {
    let kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    kept.as_ref()
        .and_then(|kept| kept.get(folder))
        .map_or((0, 0), |kept| (kept.reads, kept.parsed))
}

/// The first hold on the whole machine still standing among the messages
/// in `folder` sent since `since` (milliseconds, as each file's name
/// begins).
pub fn standing(folder: &Path, since: u64) -> Option<Held> {
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let kept = kept
        .get_or_insert_with(HashMap::new)
        .entry(folder.to_owned())
        .or_default();
    if kept.since != since {
        *kept = Kept {
            since,
            ..Kept::default()
        };
    }
    if kept.unchanged() {
        return kept.answer.clone();
    }
    match kept.read(folder) {
        None => {
            kept.read_at = None;
            return None;
        }
        Some(false) if kept.reads > 1 => return kept.answer.clone(),
        Some(_) => {}
    }
    let messages = kept.messages();
    let mut said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    for hold in passed_by(&messages) {
        let id = hold["id"].as_str().unwrap_or_default();
        if said.get_or_insert_with(HashSet::new).insert(id.to_owned()) {
            // A newline in a hold would otherwise read as a journal line of
            // its own.
            let plain = |said: &str, most: usize| -> String {
                said.chars()
                    .take(most)
                    .map(|c| if c.is_control() { ' ' } else { c })
                    .collect()
            };
            let text = plain(hold["text"].as_str().unwrap_or_default(), 240);
            let id = plain(id, 40);
            // Written rather than printed: the train reads its holds too,
            // and a full disk under its log would panic eprintln with its
            // riders aboard.
            let _ = writeln!(
                std::io::stderr(),
                "merge-net: passing by hold {id}, not about its work: {text}"
            );
        }
    }
    kept.answer = held_by(&messages);
    kept.answer.clone()
}

/// The holds the net has said it passes by. A misread hold would otherwise
/// be as silent as the stall it fixes, so each is said once, in the net's
/// journal.
static SAID: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// The holds on the whole machine among `messages` that no later one from
/// its sender answers or replaces.
fn standing_holds(messages: &[Value]) -> impl Iterator<Item = &Value> {
    messages.iter().filter(|hold| {
        let everyone = to_everyone(hold);
        let ended = || {
            messages.iter().any(|later| {
                later["from"] == hold["from"]
                    && (later["re"] == hold["id"] || later["supersedes"] == hold["id"])
            })
        };
        hold["intent"] == "hold" && everyone && !ended()
    })
}

/// The first hold on the whole machine among `messages` still standing and
/// about the net's work.
fn held_by(messages: &[Value]) -> Option<Held> {
    standing_holds(messages)
        .find(|hold| about(hold, messages))
        .map(|hold| Held {
            why: hold["text"].as_str().unwrap_or_default().to_owned(),
            from: hold["from"]
                .as_str()
                .filter(|from| !from.is_empty())
                .map(str::to_owned),
        })
}

/// The text of `held_by`'s hold, which is all most cases read.
#[cfg(test)]
fn still_held(messages: &[Value]) -> Option<String> {
    held_by(messages).map(|held| held.why)
}

/// The holds on the whole machine among `messages` still standing that the
/// net passes by.
fn passed_by(messages: &[Value]) -> Vec<&Value> {
    standing_holds(messages)
        .filter(|hold| !about(hold, messages))
        .collect()
}

#[cfg(test)]
mod tests;
