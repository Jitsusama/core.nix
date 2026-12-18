//! Why each to-do rose under now, said on its record, and the journal's
//! line of each to-do of the folder's as it is listed and as it leaves.
//!
//! A surface that rings as a to-do comes to wait on the person had to
//! remember what it rang for, and guess from two tellings why a row
//! was back: new to him, said again after his done, asking something
//! else, or only renamed. The daemon tells every record and reads his
//! word on each, so it says so itself. A to-do's record bears `rose`
//! while its `state` is `now`: `at`, a token of that rising, read by
//! equality alone; `why`, one word of [`why`]'s; `changed`, with
//! `changed` alone, what of its ask reads otherwise; `from`, with
//! `renamed` alone, the record key it was told under before; and
//! `spent`, true once a surface said the rising noticed. A rising is a
//! to-do coming to `now`: `rose` does not move while it stays there,
//! whatever else it comes to say, but for a done first turned back on
//! a row already there. So a surface rings for a rising it finds
//! unspent and remembers nothing.
//!
//! The book is each to-do as it was last told, kept in a file (ROSE)
//! and read as the daemon starts, so a start is no rising and spends
//! no notice. A to-do that stood as the daemon first kept a book, or
//! as it starts with none it can read, bears no `rose`: it rose before
//! anything said why. One told no longer is kept, [`LEFT_MOST`] of
//! them at the most, so one that comes back raised when it was and
//! asking the same, as a file read between two writes of it or a
//! machine out of reach for a while does, keeps the rising it had.
//!
//! `{"ask": "noticed", "item", "at"}` is a surface's word that it
//! noticed the rising `at` of the to-do `item`, by a notice it gave or
//! one it withheld; the rising is spent from then, through a start.
//!
//! The journal is told, of each to-do of the folder's, one line as it
//! is first told and one as it is told no longer, in the words a to-do
//! said on another machine is listed and leaves in (far/kept.rs), so
//! one reader counts both; those keep their own lines.
//!
//! What it does not do: it brings no row back and keeps none away,
//! which his word and the to-do's own saying do (stream.rs, acts.rs);
//! it only names why. A to-do renamed while its rising was unspent
//! bears that rising no longer, and `renamed` asks for no notice.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use daemon_serve::asks::error;
use daemon_serve::serve::Own;
use serde_json::{Map, Value, json};

use crate::acts::Wake;
use crate::far::{session, text_of, to_do, written};
use crate::interface::{Noticed, noticed_of};
use crate::stream::{asks_apart, done_word, said};

/// The most lines the journal is told of the folder's to-dos coming
/// and going in one run of the daemon, as of those said on other
/// machines (far/kept.rs).
pub const LINES_MOST: usize = 512;

/// The most to-dos kept that are told no longer, the longest gone let
/// go first: twice what sessions on other machines may list at once.
const LEFT_MOST: usize = 512;

/// One rising of a to-do, as its record says it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Rising {
    at: String,
    why: String,
    changed: Vec<String>,
    from: Option<String>,
    spent: bool,
}

impl Rising {
    fn written(&self) -> Value {
        let mut rose = json!({"at": self.at, "why": self.why});
        if !self.changed.is_empty() {
            rose["changed"] = json!(self.changed);
        }
        if let Some(from) = &self.from {
            rose["from"] = json!(from);
        }
        if self.spent {
            rose["spent"] = json!(true);
        }
        rose
    }

    fn read(rose: &Value) -> Option<Rising> {
        let text = |name: &str| rose.get(name).and_then(Value::as_str).map(str::to_owned);
        let changed = rose.get("changed").and_then(Value::as_array);
        let changed = changed.into_iter().flatten().filter_map(Value::as_str);
        Some(Rising {
            at: text("at")?,
            why: text("why")?,
            changed: changed.map(str::to_owned).collect(),
            from: text("from"),
            spent: rose.get("spent") == Some(&json!(true)),
        })
    }
}

/// One to-do as it was last told: whether a session on another
/// machine says it, its `state`, his `word` where one stands on it,
/// what it `said` and how it was `known` done (stream.rs), when it was
/// `raised`, whether it ever `stood` under now, whether its record
/// said a done `turned` back, how the journal names it and its
/// session, the rising it bears, and since when it is told no longer.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    far: bool,
    state: String,
    word: Option<String>,
    said: String,
    known: Option<String>,
    raised: String,
    stood: bool,
    turned: bool,
    named: String,
    by: String,
    rose: Option<Rising>,
    left: Option<u64>,
}

impl Entry {
    fn written(&self) -> Value {
        let mut entry = json!({"far": self.far, "state": self.state, "word": self.word,
            "said": self.said, "known": self.known, "raised": self.raised,
            "stood": self.stood, "turned": self.turned, "named": self.named,
            "by": self.by});
        if let Some(rose) = &self.rose {
            entry["rose"] = rose.written();
        }
        if let Some(left) = self.left {
            entry["left"] = json!(left);
        }
        entry
    }

    fn read(entry: &Value) -> Option<Entry> {
        let text = |name: &str| entry.get(name).and_then(Value::as_str).map(str::to_owned);
        let flag = |name: &str| entry.get(name) == Some(&json!(true));
        Some(Entry {
            far: flag("far"),
            state: text("state")?,
            word: text("word"),
            said: text("said")?,
            known: text("known"),
            raised: text("raised")?,
            stood: flag("stood"),
            turned: flag("turned"),
            named: text("named")?,
            by: text("by")?,
            rose: entry.get("rose").and_then(Rising::read),
            left: entry.get("left").and_then(Value::as_u64),
        })
    }

    /// Whether this asks what `other` does of the person: its title,
    /// steps, time, deadline and how it is known done.
    fn asks_as(&self, other: &Entry) -> bool {
        self.apart(other).is_some_and(|apart| apart.is_empty())
    }

    /// What of this one's ask `now` reads otherwise in, by name.
    fn apart(&self, now: &Entry) -> Option<Vec<String>> {
        let was = (self.said.as_str(), self.known.as_deref());
        let apart = asks_apart(was, (now.said.as_str(), now.known.as_deref()))?;
        Some(apart.into_iter().map(str::to_owned).collect())
    }
}

/// A to-do as its record tells it now: what the book keeps of it, and
/// what its record says that no book keeps: that his word stands no
/// longer for its being raised `anew`, or for what of its ask
/// `changed`, and that a done of his is `owed` its session.
struct Told {
    entry: Entry,
    anew: bool,
    changed: Vec<String>,
    owed: bool,
}

/// The to-do `record` tells, by its key without its kind; none for a
/// record of another kind.
fn told_of(record: &Value) -> Option<(String, Told)> {
    let key = record.get("key")?.as_str()?.strip_prefix("to-do:")?;
    let item = record.get("item")?;
    let state = record.get("state")?.as_str()?;
    let his = record.get("joel");
    let anew = his.is_some_and(|his| his.get("anew") == Some(&json!(true)));
    let ended = his.is_some_and(|his| his.get("current") == Some(&json!(false)));
    let word = his.and_then(|his| his.get("said")).and_then(Value::as_str);
    let changed = his
        .and_then(|his| his.get("changed"))
        .and_then(Value::as_array);
    let changed = changed.into_iter().flatten().filter_map(Value::as_str);
    let raised = item.get("raisedAt").and_then(Value::as_str);
    let entry = Entry {
        far: record.get("far") == Some(&json!(true)),
        state: state.to_owned(),
        word: word.filter(|_| !anew && !ended).map(str::to_owned),
        said: said(item),
        known: done_word(item),
        raised: raised.unwrap_or_default().to_owned(),
        stood: state == "now",
        turned: record.get("turnedBack").is_some(),
        named: to_do(item),
        by: session(item),
        rose: None,
        left: None,
    };
    let told = Told {
        entry,
        anew,
        changed: changed.map(str::to_owned).collect(),
        owed: record.get("owed").is_some(),
    };
    Some((key.to_owned(), told))
}

/// Why a to-do told as `was` and now as `now` rose, and with `changed`
/// what of its ask reads otherwise; none where it didn't: it is not
/// under now, or stood there already and no done was first turned
/// back on it. In the order they are weighed:
///
/// - `turnedBack`: its session turned a done of his back.
/// - `owed`: a done of his is unsent for so long that it waits again.
/// - `again`: it is said again after his word on it: raised anew
///   after his done or his put-off, or a far one said again after its
///   session took his done.
/// - `changed`: what it asks of him reads otherwise than under his
///   word.
/// - `back`: his word on it stands no longer and it asks the same, as
///   a put-off he took back.
/// - `new`: its owner held it and it is ready for the first time.
/// - `ready`: it stood under now before, and is ready again.
fn why(was: &Entry, now: &Told) -> Option<(&'static str, Vec<String>)> {
    let entry = &now.entry;
    let plain = |why| Some((why, Vec::new()));
    if entry.state != "now" {
        return None;
    }
    if entry.turned && !was.turned {
        return plain("turnedBack");
    }
    if was.state == "now" {
        return None;
    }
    if entry.turned {
        return plain("turnedBack");
    }
    if now.owed {
        return plain("owed");
    }
    if now.anew {
        return plain("again");
    }
    if !now.changed.is_empty() {
        return Some(("changed", now.changed.clone()));
    }
    let apart = was.apart(entry).unwrap_or_default();
    match &was.word {
        Some(_) if !apart.is_empty() => Some(("changed", apart)),
        Some(_) if was.raised != entry.raised => plain("again"),
        Some(word) if entry.far && word == "done" => plain("again"),
        Some(_) => plain("back"),
        None if was.state == "later" && !was.stood => plain("new"),
        None if was.state == "later" => plain("ready"),
        None if was.raised != entry.raised => plain("again"),
        None => plain("ready"),
    }
}

/// What a to-do told now was before, as the book has it.
enum Before {
    /// Told under its key: the last time, or once and no longer, and
    /// back raised when it was and asking the same.
    Stood(Entry),
    /// Told under another key, which is told no longer.
    Renamed(String, Entry),
    /// Told once under its key with his word on it, and back raised
    /// at another time asking the same.
    Answered,
    /// Never told, or back as another ask.
    Never,
}

/// A token for a rising at `at`, in milliseconds, another than `was`.
fn token(at: u64, was: Option<&str>) -> String {
    let written = |at: u64| {
        let at = i64::try_from(at).unwrap_or(i64::MAX);
        jiff::Timestamp::from_millisecond(at).map_or_else(|_| at.to_string(), |at| at.to_string())
    };
    let token = written(at);
    if was == Some(token.as_str()) {
        return written(at.saturating_add(1));
    }
    token
}

/// What the journal is told as a to-do of the folder's is listed.
fn listed(entry: &Entry) -> String {
    format!(
        "<6>{}, said by {} on this machine, is listed",
        entry.named, entry.by
    )
}

/// What the journal is told as a to-do of the folder's leaves.
fn left(entry: &Entry) -> String {
    format!(
        "<6>{} left the list: {}, which said it, has it in this machine's folder of \
         to-dos no longer",
        entry.named, entry.by
    )
}

/// The book, what it was last written as, and what the journal is
/// still to be told.
#[derive(Default)]
struct Held {
    book: BTreeMap<String, Entry>,
    /// Whether no book was read, so what is told first stood before it.
    fresh: bool,
    written: Option<String>,
    unwritten: bool,
    lines: Vec<String>,
    told: usize,
}

impl Held {
    /// The book in the file at `path`: none where there is no file, and
    /// none, with a line for the journal, where it can't be read.
    fn read(path: Option<&PathBuf>) -> Held {
        let mut held = Held {
            fresh: true,
            ..Held::default()
        };
        let Some(path) = path else {
            return held;
        };
        let text = match text_of(path) {
            Ok(Some(text)) => text,
            Ok(None) => return held,
            Err(error) => {
                held.lines.push(format!(
                    "<4>why each to-do rose can't be read, so every to-do told now is \
                     taken to have stood before: {}: {error}",
                    path.display()
                ));
                return held;
            }
        };
        let book = serde_json::from_str::<Value>(&text).ok();
        let book = book.filter(|book| book.get("v") == Some(&json!(1)));
        let Some(to_dos) = book
            .as_ref()
            .and_then(|book| book.get("toDos")?.as_object())
        else {
            held.lines.push(format!(
                "<4>why each to-do rose can't be read, so every to-do told now is taken \
                 to have stood before: {} holds no book of this daemon's",
                path.display()
            ));
            return held;
        };
        let read = |(key, entry): (&String, &Value)| Some((key.clone(), Entry::read(entry)?));
        held.book = to_dos.iter().filter_map(read).collect();
        held.fresh = false;
        held.written = Some(text);
        held
    }

    /// Tells the journal `news` of to-dos listed and leaving, up to
    /// [`LINES_MOST`] lines a run, and then once that no more are told.
    fn tell(&mut self, news: Vec<String>) {
        for line in news {
            if self.told < LINES_MOST {
                self.lines.push(line);
            } else if self.told == LINES_MOST {
                self.lines.push(format!(
                    "<4>more than {LINES_MOST} lines were told of to-dos of this machine's \
                     folder coming and going, and no more are until the to-do daemon \
                     starts again"
                ));
            }
            self.told = self.told.saturating_add(1);
        }
    }

    /// Lets go the longest gone of those told no longer, past
    /// [`LEFT_MOST`] of them.
    fn prune(&mut self) {
        let gone = |(key, entry): (&String, &Entry)| Some((entry.left?, key.clone()));
        let mut gone: Vec<(u64, String)> = self.book.iter().filter_map(gone).collect();
        gone.sort();
        let over = gone.len().saturating_sub(LEFT_MOST);
        for (_, key) in gone.into_iter().take(over) {
            self.book.remove(&key);
        }
    }

    /// Writes the book to `path` where it reads otherwise than the
    /// file, telling the journal once while it can't be written: it
    /// then stands in memory, and is written at the next change.
    fn write(&mut self, path: Option<&PathBuf>) {
        let Some(path) = path else {
            return;
        };
        let to_dos: Map<String, Value> = (self.book.iter())
            .map(|(key, entry)| (key.clone(), entry.written()))
            .collect();
        let text = json!({"v": 1, "toDos": to_dos}).to_string();
        let stands = self.written.as_ref() == Some(&text);
        let failed = if stands {
            None
        } else {
            written(path, &text).err()
        };
        match failed {
            Some(error) if !std::mem::replace(&mut self.unwritten, true) => {
                self.lines.push(format!(
                    "<4>why each to-do rose couldn't be written, so it stands in memory \
                     alone until it can: {}: {error}",
                    path.display()
                ));
            }
            Some(_) => {}
            None => {
                self.written = Some(text);
                self.unwritten = false;
            }
        }
    }

    /// Takes out of the book the to-do that `now`, never told under
    /// `key`, was told as under another key that is told no longer:
    /// said by the same session, raised when it was and asking the
    /// same. `gone` is each key told the last time and not now.
    fn renamed(&mut self, now: &Entry, gone: &BTreeSet<String>) -> Option<(String, Entry)> {
        let same = |was: &Entry| {
            was.far == now.far
                && was.by == now.by
                && !now.raised.is_empty()
                && was.raised == now.raised
                && was.asks_as(now)
        };
        let away = |key: &String, was: &Entry| was.left.is_some() || gone.contains(key);
        let found = (self.book.iter()).find(|(key, was)| away(key, was) && same(was));
        let key = found.map(|(key, _)| key.clone())?;
        let was = self.book.remove(&key)?;
        Some((key, was))
    }
}

/// The book of risings, where it is kept, and what tells the shell
/// once a rising is spent, which no file's watch tells.
pub struct Rose {
    held: Mutex<Held>,
    path: Option<PathBuf>,
    wake: Wake,
}

impl Rose {
    /// The book kept in the file at `path`, read now; in memory alone
    /// with none. `wake` is called as a rising is first spent.
    pub fn keeping(path: Option<PathBuf>, wake: Wake) -> Arc<Self> {
        Arc::new(Rose {
            held: Mutex::new(Held::read(path.as_ref())),
            path,
            wake,
        })
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Says on each to-do's record among `records` why it rose, as
    /// they are told at `at`, in milliseconds, and takes them as the
    /// book's. Gives what the journal is told: of each to-do of the
    /// folder's listed and leaving, and of a book unread or unwritten.
    pub fn stamp(&self, records: &mut [Value], at: u64) -> Vec<String> {
        let mut held = self.held();
        let fresh = std::mem::take(&mut held.fresh);
        let told = |(place, record): (usize, &Value)| {
            let (key, told) = told_of(record)?;
            Some((key, (place, told)))
        };
        let told: BTreeMap<String, (usize, Told)> =
            records.iter().enumerate().filter_map(told).collect();
        let stands = |(key, entry): (&String, &Entry)| {
            (entry.left.is_none() && !told.contains_key(key)).then(|| key.clone())
        };
        let gone: BTreeSet<String> = held.book.iter().filter_map(stands).collect();
        let mut news = Vec::new();
        for (key, (place, now)) in told {
            let was = held.book.remove(&key);
            // A key another kind of sayer takes is another to-do: the
            // folder's leaves as one a session elsewhere takes its key.
            let other = was.as_ref().filter(|was| was.far != now.entry.far);
            if let Some(was) = other.filter(|was| !was.far && was.left.is_none()) {
                news.push(left(was));
            }
            let was = was.filter(|was| was.far == now.entry.far);
            let anew = was.as_ref().is_none_or(|was| was.left.is_some());
            let before = match was {
                Some(was) if was.left.is_none() => Before::Stood(was),
                Some(was) if !was.raised.is_empty() && was.raised == now.entry.raised => {
                    if was.asks_as(&now.entry) {
                        Before::Stood(was)
                    } else {
                        Before::Never
                    }
                }
                Some(was) if was.word.is_some() && was.asks_as(&now.entry) => Before::Answered,
                Some(_) => Before::Never,
                None if fresh => Before::Never,
                None => match held.renamed(&now.entry, &gone) {
                    Some((from, was)) => {
                        if !was.far && was.left.is_none() {
                            news.push(left(&was));
                        }
                        Before::Renamed(from, was)
                    }
                    None => Before::Never,
                },
            };
            let under_now = now.entry.state == "now";
            let rising = match &before {
                Before::Stood(was) | Before::Renamed(_, was) => why(was, &now),
                Before::Answered => under_now.then(|| ("again", Vec::new())),
                Before::Never => (under_now && !fresh).then(|| ("new", Vec::new())),
            };
            let mut entry = now.entry;
            let (from, was) = match before {
                Before::Stood(was) => (None, Some(was)),
                Before::Renamed(from, was) => (Some(from), Some(was)),
                Before::Answered | Before::Never => (None, None),
            };
            let bore = was.as_ref().and_then(|was| was.rose.as_ref());
            entry.stood |= was.as_ref().is_some_and(|was| was.stood);
            entry.rose = match (rising, from) {
                _ if !under_now => None,
                (Some((why, changed)), _) => Some(Rising {
                    at: token(at, bore.map(|rose| rose.at.as_str())),
                    why: why.to_owned(),
                    changed,
                    from: None,
                    spent: false,
                }),
                (None, Some(from)) => Some(Rising {
                    at: token(at, bore.map(|rose| rose.at.as_str())),
                    why: "renamed".to_owned(),
                    changed: Vec::new(),
                    from: Some(format!("to-do:{from}")),
                    spent: bore.is_some_and(|rose| rose.spent),
                }),
                (None, None) => bore.cloned(),
            };
            if anew && !entry.far {
                news.push(listed(&entry));
            }
            if let Some(rose) = &entry.rose {
                records[place]["rose"] = rose.written();
            }
            held.book.insert(key, entry);
        }
        for key in gone {
            if let Some(entry) = held.book.get_mut(&key) {
                entry.left = Some(at);
                if !entry.far {
                    news.push(left(entry));
                }
            }
        }
        held.prune();
        held.tell(news);
        held.write(self.path.as_ref());
        std::mem::take(&mut held.lines)
    }

    /// What answers the daemon's own asks for daemon-serve: a rising
    /// said noticed here, and every other as `others` does.
    pub fn own(self: &Arc<Self>, others: Own) -> Own {
        let rose = Arc::clone(self);
        Box::new(move |said| match noticed_of(said) {
            Some(noticed) => Some(rose.noticed(&noticed)),
            None => others(said),
        })
    }

    /// What a surface's word that it noticed a rising is answered
    /// with: taken, where the to-do told under that key bears the
    /// rising named, which is spent from then and kept so, or why not.
    pub fn noticed(&self, noticed: &Noticed) -> Value {
        let item = &noticed.item;
        if item.is_empty() || noticed.at.is_empty() {
            let unread = "the word that a rising was noticed named its to-do, or the \
                          rising, in no words, so nothing was kept: send the to-do as \
                          `item` and its record's `rose.at` as `at`";
            return error(&Value::Null, "bad-ask", unread);
        }
        let mut held = self.held();
        let entry = held.book.get_mut(item).filter(|entry| entry.left.is_none());
        let Some(entry) = entry else {
            let gone = format!("no to-do {item} is told here now, so no rising of it is spent");
            return error(&Value::Null, "unknown-item", &gone);
        };
        let rose = entry.rose.as_mut().filter(|rose| rose.at == noticed.at);
        let Some(rose) = rose else {
            let changed = format!(
                "{item} bears no such rising now, so nothing was spent: read its record \
                 again, and say the rising it bears now noticed where it bears one"
            );
            return error(&Value::Null, "changed", &changed);
        };
        if !std::mem::replace(&mut rose.spent, true) {
            held.write(self.path.as_ref());
            drop(held);
            (self.wake)();
        }
        json!({"noticed": true})
    }
}

#[cfg(test)]
mod tests;
