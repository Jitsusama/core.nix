//! The records the daemon holds for the shell (daemon-serve): each to-do as
//! its owner wrote it, with what the daemon found of it and what Joel
//! said of it; each look the agents left him; and what waits counted
//! whole, so the bar's For You mark can light from one record.
//!
//! A to-do's record is `to-do:<quest>:<id>`: `item`, the item whole as
//! `mesh_wait` wrote it; `verdict`, what this daemon found, as
//! `mission/verdicts.json` says it; `joel`, his word from the shell's
//! `mission/settled.json`, done, not now or cleared, or of a to-do a session on
//! another machine said, his word as the daemon alone keeps it, with
//! `far` and `of`, who says that to-do (acts.rs); `state`, For You's list
//! for it, worked out as Waiting.js does: `done` once found done or Joel
//! says so, `cleared` while a clear of his stands on one not done, which
//! is then in no list and never `ready`, `now` once ready and not put
//! off, `later` otherwise; and
//! `order`, its place in that list, as Waiting.js's `before` puts it. An
//! item with no title is left out, as For You says nothing of one. A look's
//! record is `look:<id>`, its file whole as the harness wrote it, under
//! `look`. `waiting:summary` counts the to-dos in each state, the cleared
//! only while there is one, and the looks in each of theirs. Given the
//! launcher's words, each to-do's record is
//! worded for For You beside its item too (worded.rs).
//!
//! His word holds to what a to-do asks of him, as the shell holds it
//! (WaitingWord.js): its title, its steps, the time it is for, its
//! deadline and how it is known done, and to nothing else it says. So
//! his put-off stands through a why reworded, and `joel` says what of
//! the ask `changed` once it stands no longer; and his done on one of
//! the folder's stands until its owner raises it `anew` after it.
//!
//! Left out: whether a to-do's quest has ended, which only the harness's
//! index of quests says and the mycelium node serves; For You drops one
//! whose quest has ended, so a record of it still counts here until its
//! owner takes it out of its file, as a quest's ending does.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use serde_json::{Map, Value, json};

use crate::interface::SUMMARY;
use crate::settle::CLEARED;
use crate::todo::{ToDo, as_javascript};
use crate::verdicts::{State, Verdict, iso};
use crate::worded::worded;
use crate::words::Words;

/// What an item says, whole, as it is kept beside Joel's put-off on it:
/// the fields Waiting.js's `said` names, in its
/// order, written as `JSON.stringify` writes them. Its numbers are
/// written as JavaScript writes them (`as_javascript`); an object among
/// them would have its keys sorted, where `JSON.stringify` keeps them as
/// written, but `mesh_wait` writes none there.
pub(crate) const SAID: [&str; 10] = [
    "title", "why", "detail", "when", "ready", "minutes", "window", "steps", "at", "deadline",
];

/// Where in what an item says (`SAID`) each thing it asks of Joel
/// stands, by its name, as WaitingWord.js's `ASKS` has them: a field
/// added there goes here.
const ASKS: [(&str, usize); 4] = [("title", 0), ("steps", 7), ("at", 8), ("deadline", 9)];

/// Joel's word on each to-do, as the shell keeps it in settled.json:
/// `done`, by identity, when he said it; `notNow`, by identity, what the
/// item said when he put it off, how it was known done where it said,
/// when, and the raising it was given on; `doneOn`, by identity, the
/// same of a done; `cleared`, by identity, the same of one he cleared
/// without doing it (settle.rs). `elsewhere` is the keys sessions on
/// other machines say, where his word is the daemon's own (`beside`).
#[derive(Debug, Default)]
pub struct Settled {
    done: Map<String, Value>,
    done_on: Map<String, Value>,
    not_now: Map<String, Value>,
    cleared: Map<String, Value>,
    elsewhere: BTreeSet<String>,
}

impl Settled {
    /// Keeps his word on `item` in `field` (settle.rs's `field_of`), as
    /// settled.json would: when he said done, or what the item said as
    /// he put it off or cleared it and when.
    pub fn say(&mut self, field: &str, item: &str, said: &str, at: u64) {
        let (kept, word) = match field {
            "done" => (&mut self.done, json!(at)),
            CLEARED => (&mut self.cleared, json!({"said": said, "at": at})),
            _ => (&mut self.not_now, json!({"said": said, "at": at})),
        };
        kept.insert(item.to_owned(), word);
    }

    /// His word as the to-dos are told it: this, the file's, for every
    /// key but those of `afar`, the to-dos sessions on other machines
    /// say, by key, and `far`'s for those. A session elsewhere can name
    /// any key, so his word on its to-do never stands for the folder's
    /// that takes the key, nor the file's for one said elsewhere.
    pub fn beside<T>(&self, far: &Settled, afar: &BTreeMap<String, T>) -> Settled {
        let told = |file: &Map<String, Value>, far: &Map<String, Value>| {
            let (file, far) = (file.iter(), far.iter());
            let file = file.filter(|(key, _)| !afar.contains_key(*key));
            let far = far.filter(|(key, _)| afar.contains_key(*key));
            let both = file.chain(far);
            both.map(|(key, word)| (key.clone(), word.clone()))
                .collect()
        };
        Settled {
            done: told(&self.done, &far.done),
            done_on: told(&self.done_on, &far.done_on),
            not_now: told(&self.not_now, &far.not_now),
            cleared: told(&self.cleared, &far.cleared),
            elsewhere: afar.keys().cloned().collect(),
        }
    }
}

/// Joel's word, from settled.json's text; none where it isn't an object,
/// as a file cut short.
pub fn settled(text: &str) -> Option<Settled> {
    let said = serde_json::from_str::<Value>(text).ok()?;
    said.is_object().then(|| {
        let field = |name: &str| said.get(name).and_then(Value::as_object).cloned();
        Settled {
            done: field("done").unwrap_or_default(),
            done_on: field("doneOn").unwrap_or_default(),
            not_now: field("notNow").unwrap_or_default(),
            cleared: field(CLEARED).unwrap_or_default(),
            elsewhere: BTreeSet::new(),
        }
    })
}

/// What the shell is told beside the to-dos, read once at the start and
/// again only as inotify says their files changed: the looks, Joel's
/// word, and how each of their sources stands.
#[derive(Debug)]
pub struct Beside {
    pub looks: Vec<Value>,
    pub settled: Settled,
    pub looks_standing: Value,
    pub settled_standing: Value,
}

impl Default for Beside {
    fn default() -> Self {
        Beside {
            looks: Vec::new(),
            settled: Settled::default(),
            looks_standing: json!({"state": "absent"}),
            settled_standing: json!({"state": "absent"}),
        }
    }
}

impl Beside {
    /// Reads the looks in `looks` and Joel's word in `settled` again.
    /// A file that can't be read as a look, or isn't the one named for
    /// the look it holds, is named on the journal with why and left out,
    /// its name quoted, since whoever wrote it chose it. Joel's
    /// word that can't be read keeps the last he said, rather
    /// than bringing back all he marked done or put off, and says its
    /// source is failing; one gone is none.
    pub fn read(&mut self, looks: Option<&Path>, settled: Option<&Path>) {
        if let Some(folder) = looks {
            let (read, unread) = looks_in(folder);
            for (name, why) in unread {
                eprintln!("<4>{name:?} is left out of the looks: {why}");
            }
            self.looks = read;
            self.looks_standing = standing(folder.is_dir());
        }
        let Some(path) = settled else {
            return;
        };
        match fs::read_to_string(path) {
            Ok(text) => {
                if let Some(word) = self::settled(&text) {
                    self.settled = word;
                    self.settled_standing = standing(true);
                } else {
                    eprintln!("<4>Joel's word can't be read, so the last he said is kept");
                    self.settled_standing = json!({"state": "failing",
                        "reason": "settled.json isn't an object"});
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.settled = Settled::default();
                self.settled_standing = standing(false);
            }
            Err(error) => {
                eprintln!("<4>Joel's word can't be read, so the last he said is kept: {error}");
                self.settled_standing = json!({"state": "failing",
                    "reason": error.to_string()});
            }
        }
    }
}

/// A source that answers, or isn't there.
pub fn standing(there: bool) -> Value {
    if there {
        json!({"state": "answering"})
    } else {
        json!({"state": "absent"})
    }
}

/// What `item` says, as Waiting.js's `said` writes it.
pub fn said(item: &Value) -> String {
    let fields: Vec<Value> = SAID
        .iter()
        .map(|name| item.get(*name).map_or(Value::Null, as_javascript))
        .collect();
    Value::Array(fields).to_string()
}

/// How `item` is known done, in the one word WaitingWord.js's `doneWord`
/// gives: person, check, or signal: and the signal's name; none where
/// it doesn't say. Never a check's command, nor whose check it is.
pub fn done_word(item: &Value) -> Option<String> {
    let done = item.get("doneWhen")?;
    let by = done.get("by").and_then(Value::as_str);
    if by == Some("person") {
        return Some("person".to_owned());
    }
    if done.get("check").is_some_and(Value::is_string) || by == Some("session") {
        return Some("check".to_owned());
    }
    let signal = done.get("signal").and_then(Value::as_str);
    signal.map(|signal| format!("signal:{signal}"))
}

/// Which of what `item` asks reads otherwise than when his put-off
/// `put` was given on it, by name, in `ASKS`' order and then `done`, as
/// WaitingWord.js's `asksOtherwise` gives them: none while it asks the
/// same; nothing where what was kept can't be read. A put-off that
/// names no way its to-do was known done, as one kept before his word
/// held to the ask, or a to-do that names none, counts as unchanged.
pub(crate) fn asks_otherwise(put: &Value, item: &Value) -> Option<Vec<&'static str>> {
    let was = put.get("said").and_then(Value::as_str)?;
    let was = serde_json::from_str::<Vec<Value>>(was).ok()?;
    let written = |field: Option<&Value>| field.map_or(Value::Null, as_javascript).to_string();
    let moved =
        |(name, place): &(&str, usize)| written(was.get(*place)) != written(item.get(*name));
    let mut changed: Vec<&str> = ASKS
        .iter()
        .filter(|ask| moved(ask))
        .map(|ask| ask.0)
        .collect();
    let known = put.get("done").and_then(Value::as_str);
    if known
        .zip(done_word(item))
        .is_some_and(|(was, now)| was != now)
    {
        changed.push("done");
    }
    Some(changed)
}

/// Which of what a to-do asks reads otherwise between two sayings of
/// it, each what it said ([`said`]) and how it was known done where it
/// said ([`done_word`]), by name as [`asks_otherwise`] gives them: none
/// while both ask the same, in whatever words they say the rest;
/// nothing where either can't be read. A saying that names no way its
/// to-do is known done counts as unchanged in that.
pub(crate) fn asks_apart(
    was: (&str, Option<&str>),
    now: (&str, Option<&str>),
) -> Option<Vec<&'static str>> {
    let read = |said: &str| serde_json::from_str::<Vec<Value>>(said).ok();
    let (before, after) = (read(was.0)?, read(now.0)?);
    let at = |said: &[Value], place: usize| said.get(place).cloned().unwrap_or(Value::Null);
    let moved = |(_, place): &(&str, usize)| at(&before, *place) != at(&after, *place);
    let mut changed: Vec<&str> = ASKS
        .iter()
        .filter(|ask| moved(ask))
        .map(|ask| ask.0)
        .collect();
    if was.1.zip(now.1).is_some_and(|(was, now)| was != now) {
        changed.push("done");
    }
    Some(changed)
}

/// The most of a look's file that is read. Joel's largest of 1091 was
/// 2780 bytes (2026-12-09); one past this is none a session wrote.
const LARGEST_LOOK: u64 = 64 * 1024;

/// What a look's file at `path` holds, none where it's gone, as one
/// replaced between listing and reading is. Only a plain file is read,
/// never through a link and never past `LARGEST_LOOK`, so nothing named
/// as a look holds up the daemon that also judges every to-do: a pipe
/// nobody writes, or a link to a file without end.
///
/// # Errors
///
/// Why it can't be a look's file, in words that say nothing of what it
/// holds.
fn look_text(path: &Path) -> Result<Option<Vec<u8>>, &'static str> {
    let opened = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path);
    let file = match opened {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("it can't be opened as a plain file"),
    };
    if !file.metadata().is_ok_and(|known| known.is_file()) {
        return Err("it is no plain file");
    }
    let mut text = Vec::new();
    if file.take(LARGEST_LOOK + 1).read_to_end(&mut text).is_err() {
        return Err("it can't be read");
    }
    if u64::try_from(text.len()).is_ok_and(|length| length > LARGEST_LOOK) {
        return Err("it is larger than a look may be");
    }
    Ok(Some(text))
}

/// Every look in `folder`, each its file whole, in the order of their
/// names, and the names of those left out, each with why: one that
/// isn't a look with an id, or holds an id its file isn't named for. A
/// look is its session's by the file it wrote, `<id>.json`, the one file
/// an act on it is written to (looked.rs) and the harness reads it from:
/// a copy under another name would show as that look, with words of its
/// writer's choosing, and take the pick Joel meant for the first. A file
/// gone between listing and reading, as one replaced, is neither.
fn looks_in(folder: &Path) -> (Vec<Value>, Vec<(String, &'static str)>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return (Vec::new(), Vec::new());
    };
    let mut files: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    let mut looks = Vec::new();
    let mut unread = Vec::new();
    for path in files {
        let named = path.file_name().and_then(|name| name.to_str());
        let read = look_text(&path).and_then(|text| {
            let Some(text) = text else {
                return Ok(None);
            };
            let look = serde_json::from_slice::<Value>(&text);
            let look = look.map_err(|_| "it isn't written as a look is")?;
            match look.get("id").and_then(Value::as_str) {
                Some(id) if own_file(id, named) => Ok(Some(look)),
                Some(_) => Err("it isn't the file named for the id it holds"),
                None => Err("it holds no id"),
            }
        });
        match read {
            Ok(Some(look)) => looks.push(look),
            Ok(None) => {}
            Err(why) => unread.push((path.display().to_string(), why)),
        }
    }
    (looks, unread)
}

/// Whether a file `named` so is the one the look `id` is written to: its
/// id and `.json`, the id a plain word, of letters, digits, `-` and `_`.
/// So none is a hidden file's, none reaches outside the folder, and none
/// is an id the shell makes for itself, as a session's want shown as a
/// look is `want:<address>:<what it asks>` and keyed with these.
fn own_file(id: &str, named: Option<&str>) -> bool {
    let letter = |one: u8| one.is_ascii_alphanumeric() || one == b'-' || one == b'_';
    let plain = !id.is_empty() && id.bytes().all(letter);
    plain && named.and_then(|name| name.strip_suffix(".json")) == Some(id)
}

/// When an item is for, in milliseconds, as Waiting.js's `timeOf` reads
/// it; none for one for no time in particular.
fn time_of(item: &Value) -> Option<i64> {
    item.get("at")
        .and_then(Value::as_str)
        .and_then(|at| at.parse::<jiff::Timestamp>().ok())
        .map(jiff::Timestamp::as_millisecond)
}

/// Waiting.js's `before`: anything for a time first, soonest first, then
/// the quickest, then as their files list them.
fn before(one: (&Value, usize), other: (&Value, usize)) -> Ordering {
    let time = |item: &Value| time_of(item).unwrap_or(i64::MAX);
    let minutes = |item: &Value| {
        item.get("minutes")
            .and_then(Value::as_f64)
            .unwrap_or(f64::INFINITY)
    };
    time(one.0)
        .cmp(&time(other.0))
        .then(minutes(one.0).total_cmp(&minutes(other.0)))
        .then(one.1.cmp(&other.1))
}

/// Each to-do's place among `todos`, as For You lists them: by file, then
/// when raised, then as the file lists them (Waiting.js's `served`), and
/// then by `before`.
fn places(todos: &[&ToDo]) -> Vec<usize> {
    let raised = |todo: &ToDo| {
        todo.item
            .get("raisedAt")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let mut listed: Vec<usize> = (0..todos.len()).collect();
    listed.sort_by(|a, b| {
        let (one, other) = (todos[*a], todos[*b]);
        one.file
            .cmp(&other.file)
            .then_with(|| raised(one).cmp(&raised(other)))
            .then(a.cmp(b))
    });
    let mut at = vec![0; todos.len()];
    for (place, index) in listed.iter().enumerate() {
        at[*index] = place;
    }
    let mut ordered: Vec<usize> = (0..todos.len()).collect();
    ordered.sort_by(|a, b| before((&todos[*a].item, at[*a]), (&todos[*b].item, at[*b])));
    ordered
}

/// Whether Joel can do `item` now, as Waiting.js's `readyOf` says: once
/// found ready, else as its owner says, or in a file older than that,
/// its when saying now.
fn ready(item: &Value, verdict: Option<&Verdict>) -> bool {
    if verdict.is_some_and(|v| v.state == State::Ready) {
        return true;
    }
    match item.get("ready") {
        Some(Value::Bool(ready)) => *ready,
        _ => item
            .get("when")
            .and_then(Value::as_str)
            .is_some_and(|when| when.trim().eq_ignore_ascii_case("now")),
    }
}

/// When an item was raised, in milliseconds, as the shell reads it;
/// none for one that doesn't say.
fn raised_at(item: &Value) -> Option<i64> {
    let raised = item.get("raisedAt").and_then(Value::as_str)?;
    let raised = raised.parse::<jiff::Timestamp>().ok()?;
    Some(raised.as_millisecond())
}

/// Joel's word on one to-do, and how it stands (WaitingWord.js's
/// `wordOn`).
enum Word {
    /// He said it done, and it hasn't been raised since.
    Done,
    /// He put it off, and it asks the same.
    PutOff,
    /// He cleared it without doing it, and it asks the same.
    Cleared,
    /// None of his holds: none given, or one it waits again under.
    Open,
}

/// Whether `item` says another raising than the one `word` was given
/// on; none where `word` keeps no raising, as one kept before a word
/// kept its raising. One that said no raising then and says one now is
/// raised anew.
fn raised_since(word: &Value, item: &Value) -> Option<bool> {
    let was = word.get("raised")?;
    Some(item.get("raisedAt").unwrap_or(&Value::Null) != was)
}

/// Joel's word on one to-do as it is told, and how it stands. His word
/// holds under the raising it was given on while the to-do asks the
/// same, in whatever words it says the rest: raised anew, it is an ask
/// he has never seen and waits again saying so (`anew`); asking
/// otherwise, it waits again saying what of its ask reads otherwise
/// (`changed`), and his word is `current` no longer. A done kept
/// before what its to-do asked was kept beside it holds whatever the
/// to-do says after, until it is raised after that done; a put-off kept
/// before its raising was kept holds through any raising. Told so only
/// of the folder's: one said elsewhere says when it was raised by
/// another machine's clock, and is brought back by the saying his word
/// was given on (acts.rs). The later of his two words is his word: a
/// put-off he gives on a done that came back is read, not that done.
///
/// A clear of his is read where a put-off is, and of the two the one
/// he gave later is his word. It holds to what the to-do asks and to
/// no raising: he said «not this», so the same asked anew stays
/// cleared, and only one that asks otherwise waits on him again.
fn joel(todo: &ToDo, settled: &Settled) -> (Option<Value>, Word) {
    let folders = !settled.elsewhere.contains(&todo.key);
    let done = settled.done.get(&todo.key);
    let since = done.and_then(Value::as_i64);
    let given = |word: &&Value| word.get("at").and_then(Value::as_i64);
    let on = settled.done_on.get(&todo.key);
    let on = on.filter(|on| folders && since.is_some() && given(on) == since);
    let raised_after = || {
        since
            .zip(raised_at(&todo.item))
            .is_some_and(|(at, up)| up > at)
    };
    let anew = folders
        && on
            .and_then(|on| raised_since(on, &todo.item))
            .unwrap_or_else(raised_after);
    let put = settled.not_now.get(&todo.key);
    let clear = settled.cleared.get(&todo.key);
    let cleared = clear.is_some_and(|clear| put.is_none_or(|put| given(&clear) >= given(&put)));
    let last = if cleared { clear } else { put };
    if let Some(at) = done.filter(|_| !anew) {
        let changed = on.and_then(|on| asks_otherwise(on, &todo.item));
        let Some(changed) = changed.filter(|changed| !changed.is_empty()) else {
            return (Some(json!({"said": "done", "at": at})), Word::Done);
        };
        let later = last.and_then(|last| given(&last)).zip(since);
        if later.is_none_or(|(last, done)| last <= done) {
            let word = json!({"said": "done", "at": at, "current": false, "changed": changed});
            return (Some(word), Word::Open);
        }
    }
    let last = last.filter(|last| {
        !(anew
            && given(last)
                .zip(since)
                .is_some_and(|(last, done)| done > last))
    });
    let Some(last) = last else {
        let word = done.map(|at| json!({"said": "done", "at": at, "anew": true}));
        return (word, Word::Open);
    };
    let said = if cleared { "cleared" } else { "not now" };
    let at = last.get("at").cloned().unwrap_or(Value::Null);
    if !cleared && folders && raised_since(last, &todo.item) == Some(true) {
        return (
            Some(json!({"said": said, "at": at, "anew": true})),
            Word::Open,
        );
    }
    let changed = asks_otherwise(last, &todo.item);
    if changed.as_ref().is_some_and(Vec::is_empty) {
        let word = json!({"said": said, "at": at, "current": true});
        let stands = if cleared { Word::Cleared } else { Word::PutOff };
        return (Some(word), stands);
    }
    let changed = changed.unwrap_or_default();
    let word = json!({"said": said, "at": at, "current": false, "changed": changed});
    (Some(word), Word::Open)
}

/// Every record: each to-do, each look, and the count of what waits.
pub fn records(
    todos: &[ToDo],
    found: &BTreeMap<String, Verdict>,
    looks: &[Value],
    settled: &Settled,
    words: Option<&Words>,
) -> Vec<Value> {
    let mut records = Vec::new();
    let mut states: BTreeMap<&str, u64> = [("now", 0), ("later", 0), ("done", 0)].into();
    let titled: Vec<&ToDo> = todos
        .iter()
        .filter(|todo| {
            todo.item
                .get("title")
                .and_then(Value::as_str)
                .is_some_and(|title| !title.is_empty())
        })
        .collect();
    for index in places(&titled) {
        let todo = titled[index];
        let verdict = found.get(&todo.key);
        let (word, stands) = joel(todo, settled);
        let done = verdict.is_some_and(|v| v.state == State::Done) || matches!(stands, Word::Done);
        let cleared = !done && matches!(stands, Word::Cleared);
        let ready = ready(&todo.item, verdict) && !cleared;
        let state = if done {
            "done"
        } else if cleared {
            "cleared"
        } else if ready && !matches!(stands, Word::PutOff) {
            "now"
        } else {
            "later"
        };
        let order = states.entry(state).or_default();
        let mut record = json!({
            "key": format!("to-do:{}", todo.key), "kind": "to-do",
            "state": state, "order": *order, "ready": ready && !done, "item": todo.item,
        });
        *order += 1;
        if let Some(verdict) = verdict {
            record["verdict"] = json!({
                "state": verdict.state.name(), "at": iso(verdict.at), "how": verdict.how,
            });
        }
        if let Some(word) = word {
            record["joel"] = word;
        }
        if let Some(words) = words {
            worded(&mut record, &todo.item, &todo.key, state == "now", words);
        }
        records.push(record);
    }
    let mut seen: BTreeMap<String, u64> = [("waiting".to_owned(), 0)].into();
    for look in looks {
        let id = look["id"].as_str().unwrap_or_default();
        let state = look
            .get("state")
            .and_then(Value::as_str)
            .unwrap_or("waiting");
        *seen.entry(state.to_owned()).or_default() += 1;
        records.push(json!({"key": format!("look:{id}"), "kind": "look", "look": look}));
    }
    records.push(json!({
        "key": SUMMARY, "kind": "waiting", "to_dos": states, "looks": seen,
    }));
    records
}

#[cfg(test)]
mod tests;
