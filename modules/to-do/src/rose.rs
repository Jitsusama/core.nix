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
//! `changed` alone, what of its ask reads otherwise; `from`, the
//! record key it was told under before, with `renamed` and with an
//! `again` that a renaming under his word is; `untold`, true on an
//! `again` of the folder's where nobody could tell its session his
//! done (rose/untold.rs); and `spent`, true once
//! a surface said the rising noticed, and on every `renamed`. A to-do
//! renamed keeps a rising nobody noticed yet. A rising is a
//! to-do coming to `now`: `rose` does not move while it stays there,
//! whatever else it comes to say, but for a done turned back on a row
//! already there. So a surface rings for a rising it finds unspent and
//! remembers nothing.
//!
//! The book is each to-do as it was last told, kept in a file (ROSE)
//! and read as the daemon starts, so a row that stood under now as
//! the daemon stopped rises for no start and no notice is spent by
//! one. A start itself tells some rows otherwise for a while, and
//! what a start alone makes of a to-do is never a rising
//! (rose/start.rs). A
//! to-do that stood as the daemon first kept a book, or as it starts
//! with none it can read, bears no `rose`: it rose before anything
//! said why. One told no longer is kept, [`LEFT_MOST`] of them at the
//! most, so one that comes back raised when it was and asking the
//! same, as a file read between two writes of it or a machine out of
//! reach for a while does, keeps the rising it had.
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
//! it only names why. The book is the account's own file, and still
//! nothing read back from it is trusted to be what was written: an
//! entry that names a to-do or a session in words no line of the
//! journal's would hold, or a rising in a word that is none of these,
//! makes the whole book unread.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use daemon_serve::asks::error;
use daemon_serve::serve::Own;
use serde_json::{Map, Value, json};

use crate::acts::Wake;
use crate::far::{FILE_MOST, NAMELESS, session, text_of, to_do, written};
use crate::interface::{Noticed, noticed_of};
use crate::stream::{asks_apart, done_word, said};

/// The most lines the journal is told of the folder's to-dos coming
/// and going in one run of the daemon, as of those said on other
/// machines (far/kept.rs).
pub const LINES_MOST: usize = 512;

/// The most to-dos kept that are told no longer, the longest gone let
/// go first: twice what sessions on other machines may list at once.
const LEFT_MOST: usize = 512;

/// Each word a rising's `why` is.
const WHYS: [&str; 8] = [
    "new",
    "again",
    "changed",
    "renamed",
    "ready",
    "back",
    "owed",
    "turnedBack",
];

/// What of a to-do's ask a rising's `changed` names.
const ASKS: [&str; 5] = ["title", "steps", "at", "deadline", "done"];

/// The most bytes of a name read back from the book, and of a
/// rising's token: well past what the daemon writes as either.
const NAME_MOST: usize = 512;

/// `text` where it is one the daemon would write on a line of the
/// journal's or as a token: no longer than [`NAME_MOST`], and holding
/// nothing that ends or steers a line.
fn lined(text: String) -> Option<String> {
    let plain = text.len() <= NAME_MOST && !text.chars().any(char::is_control);
    plain.then_some(text)
}

/// One rising of a to-do, as its record says it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Rising {
    at: String,
    why: String,
    changed: Vec<String>,
    from: Option<String>,
    spent: bool,
    untold: bool,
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
        for (name, said) in [("spent", self.spent), ("untold", self.untold)] {
            if said {
                rose[name] = json!(true);
            }
        }
        rose
    }

    /// The rising the book's file holds as `rose`; none where it says
    /// one in words the daemon writes no rising in.
    fn read(rose: &Value) -> Option<Rising> {
        let text = |name: &str| rose.get(name).and_then(Value::as_str).map(str::to_owned);
        let changed = rose.get("changed").and_then(Value::as_array);
        let changed = changed.into_iter().flatten().filter_map(Value::as_str);
        let changed = changed.filter(|name| ASKS.contains(name));
        let from = match text("from") {
            Some(from) => Some(lined(from)?),
            None => None,
        };
        Some(Rising {
            at: lined(text("at")?)?,
            why: text("why").filter(|why| WHYS.contains(&why.as_str()))?,
            changed: changed.map(str::to_owned).collect(),
            from,
            spent: rose.get("spent") == Some(&json!(true)),
            untold: rose.get("untold") == Some(&json!(true)),
        })
    }
}

/// One to-do as it was last told: whether a session on another
/// machine says it, its `state`, his `word` where one stands on it,
/// what it `said` and how it was `known` done (stream.rs), when it was
/// `raised`, whether it ever `stood` under now, how many times its
/// record said a done `turned` back, how the journal names it and its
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
    turned: u64,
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

    /// The entry the book's file holds; none where it is not one the
    /// daemon writes, its names and its rising held to what it writes
    /// since the journal and each record are told them as they read.
    fn read(entry: &Value) -> Option<Entry> {
        let text = |name: &str| entry.get(name).and_then(Value::as_str).map(str::to_owned);
        let flag = |name: &str| entry.get(name) == Some(&json!(true));
        let rose = match entry.get("rose") {
            Some(rose) => Some(Rising::read(rose)?),
            None => None,
        };
        Some(Entry {
            far: flag("far"),
            state: text("state")?,
            word: text("word"),
            said: text("said")?,
            known: text("known"),
            raised: text("raised")?,
            stood: flag("stood"),
            turned: entry.get("turned").and_then(Value::as_u64).unwrap_or(0),
            named: lined(text("named")?)?,
            by: lined(text("by")?)?,
            rose,
            left: entry.get("left").and_then(Value::as_u64),
        })
    }

    /// Whether this asks what `other` does of the person: its title,
    /// steps, time, deadline and how it is known done.
    fn asks_as(&self, other: &Entry) -> bool {
        self.apart(other).is_some_and(|apart| apart.is_empty())
    }

    /// Whether `other` is this to-do as it was: raised when this was,
    /// at a time it says, and asking the same.
    fn alike(&self, other: &Entry) -> bool {
        !self.raised.is_empty() && self.raised == other.raised && self.asks_as(other)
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
/// longer for its being raised `anew`, which then says whether
/// nobody could tell its session his done, or for what of its ask
/// `changed`, that a done of his is `owed` its session, and that it
/// is held by a check of which nothing is found yet (`unjudged`).
struct Told {
    entry: Entry,
    anew: Option<bool>,
    changed: Vec<String>,
    owed: bool,
    unjudged: bool,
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
    // The mark outlives the turning (acts/turned.rs), so what is kept
    // is how often, and a rising is the count moving.
    let times = |mark: &Value| mark.get("times").and_then(Value::as_u64).unwrap_or(1);
    // Nothing is said of a check until its first run of the daemon's
    // ends (main.rs's `judged`), and its to-do is held until then.
    let checked = item
        .pointer("/readyWhen/check")
        .is_some_and(Value::is_string);
    let entry = Entry {
        far: record.get("far") == Some(&json!(true)),
        state: state.to_owned(),
        word: word.filter(|_| !anew && !ended).map(str::to_owned),
        said: said(item),
        known: done_word(item),
        raised: raised.unwrap_or_default().to_owned(),
        stood: state == "now",
        turned: record.get("turnedBack").map_or(0, times),
        named: to_do(item),
        by: session(item),
        rose: None,
        left: None,
    };
    let told = Told {
        entry,
        anew: anew.then(|| his.is_some_and(|his| his.get("untold") == Some(&json!(true)))),
        changed: changed.map(str::to_owned).collect(),
        owed: record.get("owed").is_some(),
        unjudged: state != "now" && checked && record.get("verdict").is_none(),
    };
    Some((key.to_owned(), told))
}

/// Why a to-do told as `was` and now as `now` rose, and with `changed`
/// what of its ask reads otherwise; none where it didn't: it is not
/// under now, or stood there already and no done was turned back on
/// it since. In the order they are weighed:
///
/// - `turnedBack`: its session turned a done of his back, since it
///   was last told: the mark of an earlier turning says nothing.
/// - `owed`: a done of his is unsent for so long that it waits again.
/// - `again`: it is said again after his word on it: raised anew
///   after his done or his put-off, or a far one said again after its
///   session took his done.
/// - `changed`: what it asks of him reads otherwise than under his
///   word.
/// - `back`: his word on it stands no longer and it asks the same, as
///   a put-off he took back.
/// - `new`: its owner held it and it is ready for the first time.
/// - `again`, with no word of his: it was found done and is raised at
///   another time since.
/// - `ready`: it stood under now before, and is ready again.
fn why(was: &Entry, now: &Told) -> Option<(&'static str, Vec<String>)> {
    let entry = &now.entry;
    let plain = |why| Some((why, Vec::new()));
    if entry.state != "now" {
        return None;
    }
    if entry.turned > was.turned {
        return plain("turnedBack");
    }
    if was.state == "now" {
        return None;
    }
    if now.owed {
        return plain("owed");
    }
    if now.anew.is_some() {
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
        None if !was.stood => plain("new"),
        None if was.state != "later" && was.raised != entry.raised => plain("again"),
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
    /// What this run may still tell as a start alone makes it.
    start: Start,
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
        // One entry that is none of the daemon's makes the book none:
        // read without it, its to-do would rise new at every start.
        let read = |(key, entry): (&String, &Value)| Some((key.clone(), Entry::read(entry)?));
        let Some(book) = to_dos.iter().map(read).collect::<Option<BTreeMap<_, _>>>() else {
            held.lines.push(format!(
                "<4>why each to-do rose can't be read, so every to-do told now is taken \
                 to have stood before: {} holds an entry this daemon never wrote",
                path.display()
            ));
            return held;
        };
        held.start = Start::of(&book);
        held.book = book;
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
    /// file, telling the journal once while it can't be written, or is
    /// past what is read back, and once as it is written again: until
    /// then it stands in memory, and is tried again at each telling.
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
        } else if text.len() as u64 > FILE_MOST {
            Some(io::Error::other("it is larger than the daemon reads back"))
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
                if std::mem::take(&mut self.unwritten) {
                    self.lines.push(format!(
                        "<6>why each to-do rose is written again, as it stands now: {}",
                        path.display()
                    ));
                }
            }
        }
    }

    /// Takes out of the book the to-do that `now`, never told under
    /// its key, was told as under another key that is not among those
    /// `told` now: said by the same session, one that goes by an
    /// address, raised when it was and asking the same.
    fn renamed(&mut self, now: &Entry, told: &BTreeSet<String>) -> Option<(String, Entry)> {
        let same = |was: &Entry| {
            was.far == now.far && was.by == now.by && now.by != NAMELESS && was.alike(now)
        };
        let found = (self.book.iter()).find(|(key, was)| !told.contains(*key) && same(was));
        let key = found.map(|(key, _)| key.clone())?;
        let was = self.book.remove(&key)?;
        Some((key, was))
    }

    /// What `now` was before, as `was` is the book's entry under its
    /// key, and whether it is first told or told again after it left.
    /// `news` is told of a to-do of the folder's that leaves as another
    /// takes its key or as it is renamed.
    fn before(
        &mut self,
        was: Option<Entry>,
        now: &Entry,
        told: &BTreeSet<String>,
        news: &mut Vec<String>,
    ) -> (Before, bool) {
        // A key another kind of sayer takes is another to-do, and so
        // is one another session takes with another ask: his word and
        // the notice he gave were on the one that stood.
        let same = |was: &Entry| {
            was.far == now.far && (was.left.is_some() || was.by == now.by || was.alike(now))
        };
        let (was, other) = match was {
            Some(was) if same(&was) => (Some(was), None),
            other => (None, other),
        };
        if let Some(other) = other.filter(|other| !other.far && other.left.is_none()) {
            news.push(left(&other));
        }
        let came = was.as_ref().is_none_or(|was| was.left.is_some());
        let before = match was {
            Some(was) if was.left.is_none() || was.alike(now) => Before::Stood(was),
            Some(was) if was.word.is_some() && was.asks_as(now) => Before::Answered,
            Some(_) => Before::Never,
            None if self.fresh => Before::Never,
            None => match self.renamed(now, told) {
                Some((from, was)) => {
                    if !was.far && was.left.is_none() {
                        news.push(left(&was));
                    }
                    Before::Renamed(from, was)
                }
                None => Before::Never,
            },
        };
        (before, came)
    }
}

/// The entry the book takes for a to-do told as `now` at `at`, which
/// was `before`, bearing the rising it has now; `fresh` where no book
/// was read, so one never told stood before it.
fn risen(before: Before, now: Told, at: u64, fresh: bool) -> Entry {
    let under_now = now.entry.state == "now";
    // His word is kept by a to-do's key, so one renamed under his done
    // or his put-off sheds it: said again, by its session's own act.
    let shed = matches!(&before, Before::Renamed(_, was) if was.word.is_some());
    let rising = match &before {
        Before::Renamed(..) if shed => under_now.then(|| ("again", Vec::new())),
        Before::Stood(was) | Before::Renamed(_, was) => why(was, &now),
        Before::Answered => under_now.then(|| ("again", Vec::new())),
        Before::Never => (under_now && !fresh).then(|| ("new", Vec::new())),
    };
    let (from, was) = match before {
        Before::Stood(was) => (None, Some(was)),
        Before::Renamed(from, was) => (Some(format!("to-do:{from}")), Some(was)),
        Before::Answered | Before::Never => (None, None),
    };
    let bore = was.as_ref().and_then(|was| was.rose.as_ref());
    let anew = || token(at, bore.map(|rose| rose.at.as_str()));
    let rose = match (rising, from) {
        _ if !under_now => None,
        (Some((why, changed)), from) => Some(Rising {
            at: anew(),
            why: why.to_owned(),
            changed,
            from: from.filter(|_| shed),
            spent: false,
            untold: now.anew == Some(true) && why == "again",
        }),
        // A rising nobody noticed yet goes with its to-do to the new
        // key, so no notice is lost to a rename; one noticed, or none,
        // is said renamed, which is spent as it is said.
        (None, Some(from)) => bore.filter(|rose| !rose.spent).cloned().or_else(|| {
            Some(Rising {
                at: anew(),
                why: "renamed".to_owned(),
                changed: Vec::new(),
                from: Some(from),
                spent: true,
                untold: false,
            })
        }),
        (None, None) => bore.cloned(),
    };
    let stood = was.as_ref().is_some_and(|was| was.stood);
    Entry {
        stood: now.entry.stood || stood,
        rose,
        ..now.entry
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
        let fresh = held.fresh;
        let told = |(place, record): (usize, &Value)| {
            let (key, told) = told_of(record)?;
            Some((key, (place, told)))
        };
        let told: BTreeMap<String, (usize, Told)> =
            records.iter().enumerate().filter_map(told).collect();
        let keys: BTreeSet<String> = told.keys().cloned().collect();
        let stands = |(key, entry): (&String, &Entry)| {
            (entry.left.is_none() && !keys.contains(key)).then(|| key.clone())
        };
        let gone: BTreeSet<String> = held.book.iter().filter_map(stands).collect();
        let mut news = Vec::new();
        for (key, (place, now)) in told {
            let mut was = held.book.remove(&key);
            if held.start.keeps(&key, was.as_ref(), &now)
                && let Some(stood) = was.take()
            {
                held.book.insert(key, stood);
                continue;
            }
            if held.start.stood(&key, &now, fresh)
                && let Some(was) = was.as_mut()
            {
                // Held by a check as the book began, it stood under
                // now before the book and rises for nothing.
                was.state.clone_from(&now.entry.state);
                was.stood = true;
            }
            let (before, came) = held.before(was, &now.entry, &keys, &mut news);
            let bore = untold::borne(&before);
            let entry = risen(before, now, at, fresh);
            if came && !entry.far {
                news.push(listed(&entry));
            }
            news.extend(untold::returned(&entry, bore.as_deref()));
            if let Some(rose) = &entry.rose {
                records[place]["rose"] = rose.written();
            }
            held.book.insert(key, entry);
        }
        held.fresh = false;
        for key in gone {
            held.start.gone(&key);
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

mod start;
mod untold;
use start::Start;

#[cfg(test)]
mod tests;
