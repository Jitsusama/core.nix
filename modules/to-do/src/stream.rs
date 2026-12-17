//! The records the daemon holds for the shell (daemon-serve): each to-do as
//! its owner wrote it, with what the daemon found of it and what Joel
//! said of it; each look the agents left him; and what waits counted
//! whole, so the bar's For You mark can light from one record.
//!
//! A to-do's record is `to-do:<quest>:<id>`: `item`, the item whole as
//! `mesh_wait` wrote it; `verdict`, what this daemon found, as
//! `mission/verdicts.json` says it; `joel`, his word from the shell's
//! `mission/settled.json`, done or not now, or of a to-do a session on
//! another machine said, his word as the daemon alone keeps it, with
//! `far` and `of`, who says that to-do (acts.rs); `state`, For You's list
//! for it, worked out as Waiting.js does: `done` once found done or Joel
//! says so, `now` once ready and not put off, `later` otherwise; and
//! `order`, its place in that list, as Waiting.js's `before` puts it. An
//! item with no title is left out, as For You says nothing of one. A look's
//! record is `look:<id>`, its file whole as the harness wrote it, under
//! `look`. `waiting:summary` counts the to-dos in each state and the looks
//! in each of theirs. Given the launcher's words, each to-do's record is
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
/// and when. `elsewhere` is the keys sessions on other machines say,
/// where his word is the daemon's own (`beside`).
#[derive(Debug, Default)]
pub struct Settled {
    done: Map<String, Value>,
    not_now: Map<String, Value>,
    elsewhere: BTreeSet<String>,
}

impl Settled {
    /// Keeps his word on `item` in `field` (settle.rs's `field_of`), as
    /// settled.json would: when he said done, or what the item said as
    /// he put it off and when.
    pub fn say(&mut self, field: &str, item: &str, said: &str, at: u64) {
        let (kept, word) = match field {
            "done" => (&mut self.done, json!(at)),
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
            not_now: told(&self.not_now, &far.not_now),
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
            not_now: field("notNow").unwrap_or_default(),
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
fn asks_otherwise(put: &Value, item: &Value) -> Option<Vec<&'static str>> {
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
    /// None of his holds: none given, or one it waits again under.
    Open,
}

/// Joel's word on one to-do as it is told, and how it stands. His done
/// holds whatever the to-do says after, until its owner settles it and
/// raises it anew, which is an ask he has never seen: told so (`anew`)
/// only of the folder's, since one said elsewhere says when it was
/// raised by another machine's clock, and is brought back by the saying
/// his done was given on (acts.rs). His put-off holds while the to-do
/// asks the same (`current`), and says what of its ask reads otherwise
/// (`changed`) once it doesn't. The later of the two is his word.
fn joel(todo: &ToDo, settled: &Settled) -> (Option<Value>, Word) {
    let done = settled.done.get(&todo.key);
    let since = done.and_then(Value::as_i64);
    let anew = !settled.elsewhere.contains(&todo.key)
        && since
            .zip(raised_at(&todo.item))
            .is_some_and(|(done, raised)| raised > done);
    if let Some(at) = done.filter(|_| !anew) {
        return (Some(json!({"said": "done", "at": at})), Word::Done);
    }
    let put = settled.not_now.get(&todo.key).filter(|put| {
        let given = put.get("at").and_then(Value::as_i64);
        !(anew && given.zip(since).is_some_and(|(put, done)| done > put))
    });
    let Some(put) = put else {
        let word = done.map(|at| json!({"said": "done", "at": at, "anew": true}));
        return (word, Word::Open);
    };
    let at = put.get("at").cloned().unwrap_or(Value::Null);
    let changed = asks_otherwise(put, &todo.item);
    if changed.as_ref().is_some_and(Vec::is_empty) {
        let word = json!({"said": "not now", "at": at, "current": true});
        return (Some(word), Word::PutOff);
    }
    let changed = changed.unwrap_or_default();
    let word = json!({"said": "not now", "at": at, "current": false, "changed": changed});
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
        let ready = ready(&todo.item, verdict);
        let state = if done {
            "done"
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
mod tests {
    use super::*;
    use crate::todo::in_file;

    fn found(key: &str, state: State) -> BTreeMap<String, Verdict> {
        [(
            key.to_owned(),
            Verdict {
                state,
                at: 1_794_200_400,
                how: json!({"done": {"check": "true"}}),
            },
        )]
        .into()
    }

    fn summary(records: &[Value]) -> &Value {
        records
            .iter()
            .find(|r| r["key"] == SUMMARY)
            .expect("the count is always held")
    }

    #[test]
    fn what_an_item_says_is_written_as_the_shell_writes_it() {
        let item = json!({"title": "Sign in", "why": "Only you can", "minutes": 2,
            "ready": true, "steps": ["Open it", "Type"], "owner": {"address": "ABC123"}});
        assert_eq!(
            said(&item),
            r#"["Sign in","Only you can",null,null,true,2,null,["Open it","Type"],null,null]"#,
            "the fields Waiting.js's said names, in its order, nulls for the rest"
        );
    }

    #[test]
    fn a_to_do_is_now_later_or_done_as_for_you_lists_it() {
        let todos = in_file(
            r#"{"quest":"Q","items":[
            {"id":"a","title":"Ready","ready":true},
            {"id":"b","title":"Not yet","ready":false,"readyWhen":{"signal":"boot"}},
            {"id":"c","title":"Found ready","ready":false},
            {"id":"d","title":"Found done","ready":true},
            {"id":"e","title":"Older file","when":" Now "}]}"#,
        );
        let mut verdicts = found("Q:c", State::Ready);
        verdicts.extend(found("Q:d", State::Done));
        let records = records(&todos, &verdicts, &[], &Settled::default(), None);
        let states: Vec<&str> = records[..5]
            .iter()
            .map(|r| r["state"].as_str().unwrap_or_default())
            .collect();
        assert_eq!(
            states,
            ["now", "later", "now", "done", "now"],
            "each to-do in the list For You puts it in"
        );
        assert_eq!(records[0]["key"], "to-do:Q:a", "a to-do's key");
        assert_eq!(records[0]["item"]["title"], "Ready", "the item whole");
        assert_eq!(records[3]["ready"], false, "a done to-do isn't ready");
        assert_eq!(
            records[2]["verdict"],
            json!({"state": "ready", "at": "2026-11-09T05:00:00Z",
                "how": {"done": {"check": "true"}}}),
            "what the daemon found, as verdicts.json says it"
        );
        assert_eq!(
            summary(&records)["to_dos"],
            json!({"now": 3, "later": 1, "done": 1}),
            "the to-dos counted by state"
        );
    }

    #[test]
    fn joels_word_puts_one_off_until_it_says_something_new() {
        let todos = in_file(
            r#"{"quest":"Q","items":[
            {"id":"a","title":"Put off","ready":true},
            {"id":"b","title":"Said again","ready":true},
            {"id":"c","title":"Done by Joel","ready":true}]}"#,
        );
        let before = said(&json!({"title": "Said before", "ready": true}));
        let now = said(&todos[0].item);
        let settled = settled(
            &json!({"done": {"Q:c": 1_794_000_000_000_u64},
                "notNow": {"Q:a": {"said": now, "at": 1_794_000_000_001_u64},
                    "Q:b": {"said": before, "at": 1_794_000_000_002_u64}}})
            .to_string(),
        )
        .expect("Joel's word reads");
        let records = records(&todos, &BTreeMap::new(), &[], &settled, None);
        let states: Vec<&str> = records[..3]
            .iter()
            .map(|r| r["state"].as_str().unwrap_or_default())
            .collect();
        assert_eq!(
            states,
            ["later", "now", "done"],
            "put off while it says the same, back once it says more, done by his word"
        );
        assert_eq!(
            records[0]["joel"],
            json!({"said": "not now", "at": 1_794_000_000_001_u64, "current": true}),
            "his word, and that it holds"
        );
        assert_eq!(
            records[1]["joel"]["current"], false,
            "a word on what it said before"
        );
        assert_eq!(
            records[2]["joel"],
            json!({"said": "done", "at": 1_794_000_000_000_u64}),
            "done, and when"
        );
    }

    /// The to-dos of Q in `items`, told with his word `word`
    /// (settled.json's text): each one's state and his word on it.
    fn told_with(items: &str, word: &Value) -> Vec<(String, Value)> {
        let todos = in_file(&format!(r#"{{"quest":"Q","items":{items}}}"#));
        let settled = settled(&word.to_string()).expect("Joel's word reads");
        let records = records(&todos, &BTreeMap::new(), &[], &settled, None);
        let listed: Vec<Value> = serde_json::from_str(items).expect("the items read");
        let each = listed.iter().map(|item| {
            let told = records.iter().find(|told| told["item"]["id"] == item["id"]);
            let told = told.expect("each to-do is told");
            let state = told["state"].as_str().unwrap_or_default();
            (state.to_owned(), told["joel"].clone())
        });
        each.collect()
    }

    #[test]
    fn his_put_off_holds_to_what_a_to_do_asks_and_to_nothing_else_it_says() {
        let at = 1_794_000_000_001_u64;
        let was = json!({"title": "Send it", "why": "Only you can.", "minutes": 3,
            "ready": true, "steps": ["Read it", "Send it"], "at": "2026-11-10T09:00:00Z"});
        let put = |done: Option<&str>| {
            let mut word = json!({"said": said(&was), "at": at});
            if let Some(done) = done {
                word["done"] = json!(done);
            }
            word
        };
        // Each to-do is the one he put off with one thing said
        // otherwise, under a word that names how it was known done.
        let said_otherwise = |name: &str, value: Value| {
            let mut item = was.clone();
            item["id"] = json!(name);
            item["doneWhen"] = json!({"by": "person"});
            item[name] = value;
            item
        };
        let reworded = [
            said_otherwise("why", json!("Nobody else may.")),
            said_otherwise("detail", json!("More of it.")),
            said_otherwise("when", json!("tonight")),
            said_otherwise("minutes", json!(9)),
            said_otherwise("window", json!("A Window")),
            said_otherwise("ready", json!(false)),
        ];
        let word: Map<String, Value> = reworded
            .iter()
            .map(|item| {
                (
                    format!("Q:{}", item["id"].as_str().unwrap()),
                    put(Some("person")),
                )
            })
            .collect();
        let told = told_with(&json!(reworded).to_string(), &json!({"notNow": word}));
        let holding = json!({"said": "not now", "at": at, "current": true});
        for (item, (state, joel)) in reworded.iter().zip(&told) {
            assert_eq!(
                (state.as_str(), joel),
                ("later", &holding),
                "one whose {} alone is said otherwise stays put off, his word holding",
                item["id"]
            );
        }
        let asking = [
            (
                said_otherwise("title", json!("Send the other")),
                json!(["title"]),
            ),
            (
                said_otherwise("steps", json!(["Send it"])),
                json!(["steps"]),
            ),
            (
                said_otherwise("at", json!("2026-11-11T09:00:00Z")),
                json!(["at"]),
            ),
            (
                said_otherwise("deadline", json!("2026-11-12T09:00:00Z")),
                json!(["deadline"]),
            ),
            (
                said_otherwise("doneWhen", json!({"check": "true"})),
                json!(["done"]),
            ),
        ];
        let word: Map<String, Value> = asking
            .iter()
            .map(|(item, _)| {
                (
                    format!("Q:{}", item["id"].as_str().unwrap()),
                    put(Some("person")),
                )
            })
            .collect();
        let items: Vec<&Value> = asking.iter().map(|(item, _)| item).collect();
        let told = told_with(&json!(items).to_string(), &json!({"notNow": word}));
        for ((item, changed), (state, joel)) in asking.iter().zip(&told) {
            assert_eq!(
                (state.as_str(), joel),
                (
                    "now",
                    &json!({"said": "not now", "at": at, "current": false, "changed": changed})
                ),
                "one whose {} is said otherwise asks something else, and is back saying what",
                item["id"]
            );
        }
    }

    #[test]
    fn a_put_off_kept_before_it_named_how_one_is_known_done_holds_as_it_held() {
        let at = 1_794_000_000_001_u64;
        let was = json!({"title": "Send it", "why": "Only you can.", "ready": true});
        let items = json!([
            {"id": "a", "title": "Send it", "why": "Nobody else may.", "ready": true,
                "doneWhen": {"check": "true"}},
            {"id": "b", "title": "Send it", "why": "Only you can.", "ready": true},
            {"id": "c", "title": "Send it", "why": "Only you can.", "ready": true},
        ]);
        let word = json!({"notNow": {
            "Q:a": {"said": said(&was), "at": at},
            "Q:b": {"said": said(&was), "done": "person", "at": at},
            "Q:c": {"said": "not what a to-do says", "at": at}}});
        let told = told_with(&items.to_string(), &word);
        let states: Vec<&str> = told.iter().map(|(state, _)| state.as_str()).collect();
        assert_eq!(
            states,
            ["later", "later", "now"],
            "a word that names no way it was known done, or whose to-do names none, holds \
             by the rest; one that can't be read holds nothing"
        );
        assert_eq!(
            told[2].1,
            json!({"said": "not now", "at": at, "current": false, "changed": []}),
            "and its to-do is back saying no more than that"
        );
    }

    #[test]
    fn one_of_the_folders_raised_anew_after_his_done_waits_again() {
        let done = 1_794_000_000_000_u64;
        let items = json!([
            {"id": "a", "title": "Before", "ready": true, "raisedAt": "2026-10-01T00:00:00.000Z"},
            {"id": "b", "title": "After", "ready": true, "raisedAt": "2026-12-01T00:00:00.000Z"},
            {"id": "c", "title": "Unsaid", "ready": true},
            {"id": "d", "title": "Put off since", "ready": true,
                "raisedAt": "2026-12-01T00:00:00.000Z"},
            {"id": "e", "title": "Put off before", "ready": true,
                "raisedAt": "2026-12-01T00:00:00.000Z"},
        ]);
        let put = |title: &str, at: u64| json!({"said": said(&json!({"title": title, "ready": true})), "at": at});
        let word = json!({
            "done": {"Q:a": done, "Q:b": done, "Q:c": done, "Q:d": done, "Q:e": done},
            "notNow": {"Q:d": put("Put off since", done + 1),
                "Q:e": put("Put off before", done - 1)}});
        let told = told_with(&items.to_string(), &word);
        let anew = json!({"said": "done", "at": done, "anew": true});
        assert_eq!(
            told,
            [
                ("done".to_owned(), json!({"said": "done", "at": done})),
                ("now".to_owned(), anew.clone()),
                ("done".to_owned(), json!({"said": "done", "at": done})),
                (
                    "later".to_owned(),
                    json!({"said": "not now", "at": done + 1, "current": true})
                ),
                ("now".to_owned(), anew),
            ],
            "his done stands until its to-do is raised after it, which waits again saying \
             so; put off since, it is put off, and a put-off from before his done is his \
             word no longer"
        );
    }

    #[test]
    fn his_done_on_one_said_elsewhere_stands_whenever_its_machine_says_it_was_raised() {
        let todos = in_file(
            r#"{"quest":"Q","items":[
            {"id":"far","title":"Said elsewhere","ready":true,
             "raisedAt":"2026-12-01T00:00:00.000Z"}]}"#,
        );
        let mut far = Settled::default();
        far.say("done", "Q:far", &said(&todos[0].item), 1_794_000_000_000);
        let afar = BTreeMap::from([("Q:far".to_owned(), "its sayer")]);
        let word = Settled::default().beside(&far, &afar);
        let records = records(&todos, &BTreeMap::new(), &[], &word, None);
        assert_eq!(
            (&records[0]["state"], &records[0]["joel"]),
            (
                &json!("done"),
                &json!({"said": "done", "at": 1_794_000_000_000_u64})
            ),
            "another machine's clock, which says when it was raised, never brings back one \
             he said done here: only the saying it was given on tells that (acts.rs)"
        );
    }

    #[test]
    fn each_look_is_held_whole_and_counted_by_its_state() {
        let looks = [
            json!({"id": "a1", "kind": "pr", "title": "Fix", "state": "waiting"}),
            json!({"id": "b2", "kind": "page", "title": "Site", "state": "opened"}),
            json!({"id": "c3", "kind": "file", "title": "Notes", "state": "waiting"}),
        ];
        let records = records(&[], &BTreeMap::new(), &looks, &Settled::default(), None);
        assert_eq!(
            records[0],
            json!({"key": "look:a1", "kind": "look", "look": looks[0]}),
            "a look's file whole, under its own key"
        );
        assert_eq!(
            summary(&records)["looks"],
            json!({"waiting": 2, "opened": 1}),
            "looks counted by state"
        );
    }

    #[test]
    fn each_list_is_in_the_order_joel_does_them_and_an_untitled_one_is_left_out() {
        let todos = in_file(
            r#"{"quest":"Q","items":[
            {"id":"slow","title":"Slow","ready":true,"minutes":30},
            {"id":"later","title":"Later","ready":true,"at":"2026-11-10T15:00:00Z"},
            {"id":"soon","title":"Soon","ready":true,"at":"2026-11-10T09:00:00Z"},
            {"id":"quick","title":"Quick","ready":true,"minutes":2},
            {"id":"untitled","ready":true},
            {"id":"waits","title":"Waits","ready":false,"minutes":1}]}"#,
        );
        let records = records(&todos, &BTreeMap::new(), &[], &Settled::default(), None);
        let listed: Vec<(&str, &str, u64)> = records
            .iter()
            .filter(|r| r["kind"] == "to-do")
            .map(|r| {
                (
                    r["item"]["id"].as_str().unwrap_or_default(),
                    r["state"].as_str().unwrap_or_default(),
                    r["order"].as_u64().unwrap_or(u64::MAX),
                )
            })
            .collect();
        assert_eq!(
            listed,
            [
                ("soon", "now", 0),
                ("later", "now", 1),
                ("waits", "later", 0),
                ("quick", "now", 2),
                ("slow", "now", 3),
            ],
            "for a time first, soonest first, then the quickest, each list counted apart"
        );
    }

    #[test]
    fn a_number_is_said_as_javascript_says_it() {
        assert_eq!(
            said(&json!({"title": "T", "minutes": 5.0})),
            said(&json!({"title": "T", "minutes": 5})),
            "5.0 is written 5, as JSON.stringify writes it"
        );
        assert!(
            said(&json!({"title": "T", "minutes": 2.5})).contains("2.5"),
            "a fraction is kept"
        );
    }

    #[test]
    fn joels_word_unread_keeps_the_last_he_said() {
        let dir = tempfile::tempdir().expect("a folder");
        let path = dir.path().join("settled.json");
        let mut beside = Beside::default();
        fs::write(&path, r#"{"done":{"Q:a":1},"notNow":{}}"#).expect("written");
        beside.read(None, Some(&path));
        assert_eq!(
            beside.settled_standing,
            json!({"state": "answering"}),
            "his word read"
        );
        fs::write(&path, r#"{"done":"#).expect("written");
        beside.read(None, Some(&path));
        assert_eq!(
            beside.settled_standing["state"], "failing",
            "a word that can't be read fails"
        );
        assert!(
            beside.settled.done.contains_key("Q:a"),
            "and the last he said is kept"
        );
        fs::remove_file(&path).expect("removed");
        beside.read(None, Some(&path));
        assert_eq!(
            (
                beside.settled_standing["state"].clone(),
                beside.settled.done.len()
            ),
            (json!("absent"), 0),
            "his word gone is none"
        );
    }

    #[test]
    fn a_look_that_cant_be_read_is_named() {
        let dir = tempfile::tempdir().expect("a folder");
        fs::write(
            dir.path().join("a1.json"),
            r#"{"id":"a1","state":"waiting"}"#,
        )
        .expect("written");
        fs::write(dir.path().join("b2.json"), r#"{"id":"#).expect("written");
        fs::write(dir.path().join("c3.json"), r#"{"state":"waiting"}"#).expect("written");
        let (looks, unread) = looks_in(dir.path());
        assert_eq!(looks.len(), 1, "only a look with an id is held: {looks:?}");
        assert_eq!(
            left_out(&unread),
            [
                ("b2.json", "it isn't written as a look is"),
                ("c3.json", "it holds no id")
            ],
            "each other is named, with why"
        );
    }

    /// Those left out, each by its file's name and why, in name order.
    fn left_out<'a>(unread: &'a [(String, &'static str)]) -> Vec<(&'a str, &'static str)> {
        let mut named: Vec<(&str, &'static str)> = unread
            .iter()
            .map(|(path, why)| (path.rsplit('/').next().unwrap_or(""), *why))
            .collect();
        named.sort_unstable();
        named
    }

    #[test]
    fn a_look_is_read_only_from_the_file_named_for_its_id() {
        let dir = tempfile::tempdir().expect("a folder");
        let look = |id: &str, title: &str| json!({"id": id, "title": title}).to_string();
        for (name, text) in [
            ("a1.json", look("a1", "Its Own")),
            ("a2.json", look("a1", "A Copy Under Another Name")),
            ("A1.json", look("a1", "A Copy in Another Case")),
            ("a1.json.json", look("a1", "A Copy Named Past It")),
            (".h1.json", look(".h1", "A Hidden One")),
            (
                "want:SKIFF1:approve.json",
                look("want:SKIFF1:approve", "One in the Shell's Own Names"),
            ),
        ] {
            fs::write(dir.path().join(name), text).expect("written");
        }
        let (looks, unread) = looks_in(dir.path());
        let titles: Vec<&Value> = looks.iter().map(|look| &look["title"]).collect();
        assert_eq!(titles, ["Its Own"], "only its own file is its look");
        let other = "it isn't the file named for the id it holds";
        assert_eq!(
            left_out(&unread),
            [
                (".h1.json", other),
                ("A1.json", other),
                ("a1.json.json", other),
                ("a2.json", other),
                ("want:SKIFF1:approve.json", other)
            ],
            "each other is named"
        );
        assert_eq!(
            (own_file("", Some(".json")), own_file("a1", None)),
            (false, false),
            "nor is one with no id, or a name that isn't words"
        );
    }

    #[test]
    fn only_a_plain_file_of_a_looks_size_is_read() {
        use std::os::unix::ffi::OsStrExt;

        let dir = tempfile::tempdir().expect("a folder");
        let folder = dir.path().join("looks");
        fs::create_dir(&folder).expect("made");
        // One as large as a look may be is read, padded to the byte.
        let sized = |id: &str, length: u64| {
            let bare = json!({"id": id, "pad": ""}).to_string().len();
            let pad = usize::try_from(length).expect("a length") - bare;
            json!({"id": id, "pad": "x".repeat(pad)}).to_string()
        };
        fs::write(folder.join("a1.json"), sized("a1", LARGEST_LOOK)).expect("written");
        fs::write(folder.join("b1.json"), sized("b1", LARGEST_LOOK + 1)).expect("written");
        // A link to a look kept elsewhere, and a pipe nobody writes.
        let elsewhere = dir.path().join("c1.json");
        fs::write(&elsewhere, r#"{"id":"c1"}"#).expect("written");
        std::os::unix::fs::symlink(&elsewhere, folder.join("c1.json")).expect("linked");
        let pipe =
            std::ffi::CString::new(folder.join("d1.json").as_os_str().as_bytes()).expect("a path");
        // SAFETY: pipe is a C string that outlives the call, which keeps
        // nothing of it.
        let made = unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) };
        assert_eq!(made, 0, "a pipe is made");
        let (looks, unread) = looks_in(&folder);
        let ids: Vec<&Value> = looks.iter().map(|look| &look["id"]).collect();
        assert_eq!(ids, ["a1"], "only the plain file within the size");
        assert_eq!(
            left_out(&unread),
            [
                ("b1.json", "it is larger than a look may be"),
                ("c1.json", "it can't be opened as a plain file"),
                ("d1.json", "it is no plain file")
            ],
            "each other is named, with why"
        );
    }

    #[test]
    fn nothing_waiting_still_counts_none() {
        let records = records(&[], &BTreeMap::new(), &[], &Settled::default(), None);
        assert_eq!(
            records,
            [json!({"key": SUMMARY, "kind": "waiting",
                "to_dos": {"now": 0, "later": 0, "done": 0}, "looks": {"waiting": 0}})],
            "the count, at none, is the only record"
        );
    }
}
