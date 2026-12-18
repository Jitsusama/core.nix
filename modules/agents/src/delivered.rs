//! What a cell's own quest delivered: how many of its changes are live
//! on a machine, how many are merged and not live, and how many are
//! still open, as the harness's daily measure last wrote them. It is one
//! row on the cell's own page, under its spend, so what a cell spent is
//! read beside what of its work reached a machine.
//!
//! The measure writes one file a UTC day, whole and by a rename, in the
//! folder `missions` of the harness's state: a row a quest, each change
//! of it under `live`, `merged` or `unknown` (merged, with no machine's
//! build to hold it against), and counts of those still `open` and those
//! proposed and not yet `unread` from their host. Only its second
//! version is read, the first that says a change as he would (`ref`) and
//! every moment in milliseconds. A quest's row says its counts only
//! where the measure read all of it (`whole`): short of that the row
//! says those known live as a floor ("2+ live"), or the unread mark
//! where none is, and its drawer what is unknown, since none live is
//! said only of a quest known whole. The row stands on every cell's
//! page, as a page keeps its rows whatever its cell has to say. The
//! unread mark is only for a figure that exists and can't be said: a
//! quest not read whole, and no file of today's or yesterday's read.
//! Where no figure exists, of a cell on no quest of its own or a quest
//! the file leaves out, the row says so in words, since the mark would
//! promise a count that never comes. Either way its drawer says why.
//!
//! Each change the row counts as live is one of its acts, named as its
//! drawer names it, which opens the change's page: a count of changes
//! led to none of them. A change the measure gives no page of has no
//! act, and a quest it says nothing of has none at all.
//!
//! Right under it a second row, Under It, says the same of the hyphae
//! under the quest, and Delivered's drawer what a landing cost over the
//! two together (`under.rs`).
//!
//! The file is read as a cell's page is made and no sooner, and again
//! only once it has changed, so nothing is watched for it while no page
//! is.

use std::fs::{self, File};
use std::io::Read as _;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

use serde_json::{Value, json};

use crate::clock;
use crate::page::{self, Row, kept, said};
use crate::spoken::Spoken;

/// The folder the measure writes its files in, beside the one the
/// harness keeps its quest workflow's state in.
const FOLDER: &str = "missions";

/// The one version of the file read: an older one says its moments as
/// text and no change as he would say it.
const VERSION: u64 = 2;

/// The largest file read. The measure's holds a row a quest: 1.1 MB at
/// 1,467 quests on 18 December 2026, having near doubled in a day. One
/// far past that is no file of the measure's, and it is parsed on the
/// thread that makes a place, once for each time it is written, so no
/// more than this is ever taken off the disk.
const LARGEST: u64 = 32 * 1024 * 1024;

/// How many changes a drawer names, the newest first.
const NAMED: usize = 12;

/// How many letters of a change's title are said: a host's words are a
/// stranger's, and a drawer's line holds about this many.
const TITLE: usize = 80;

/// How many letters of a change's `ref` are said.
const REF: usize = 48;

/// How many letters of a change's page's address are served: one longer
/// is no address a host gives.
const LINK: usize = 2048;

/// The act that opens a change's page, by the words Landed's own row of
/// one says it in.
const CHANGE: &str = "verb:agents:landed:change";

const DAY_MS: i64 = 86_400_000;

/// Why a row says nothing, each a word of the vocabulary's: the cell is
/// on no quest of its own, no file of today's or yesterday's was read,
/// and the file says nothing of the quest.
const NOT_OWN: &str = "agents:delivered/notOwn";
const NO_MEASURE: &str = "agents:delivered/noMeasure";
const UNNAMED: &str = "agents:delivered/unnamed";

/// What a row says where no count of its cell exists.
const UNCOUNTED: &str = "agents:delivered/notCounted";

/// What a drawer says of a quest the measure didn't read all of.
const IN_PART: &str = "agents:delivered/inPart";

/// The states a change is listed under, in the order a tie is said,
/// each with the thing that names it.
const STATES: [&str; 3] = ["live", "merged", "unknown"];

/// One of the measure's files as it was last read: what it held, or
/// none where it was refused, by when it was last written and how long
/// it then was.
struct Held {
    path: PathBuf,
    stamp: SystemTime,
    length: u64,
    file: Option<Arc<Value>>,
    /// It couldn't be opened or read, so it is asked for again.
    again: bool,
}

/// Where the measure writes its files, and those of them last read.
#[derive(Default)]
pub struct Kept {
    folder: Option<PathBuf>,
    read: Mutex<Vec<Held>>,
    /// A file laid by a case in place of the folder's.
    #[cfg(test)]
    laid: Option<Arc<Value>>,
}

#[cfg(test)]
thread_local! {
    /// What this thread journalled, for a case to read.
    static JOURNALLED: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

impl Kept {
    /// The measure's files beside the folder `orchestrators`, the
    /// harness's list of them, is kept in.
    #[must_use]
    pub fn beside(orchestrators: &Path) -> Self {
        let harness = orchestrators.parent().and_then(Path::parent);
        Self {
            folder: harness.map(|harness| harness.join(FOLDER)),
            ..Self::default()
        }
    }

    /// `file` as the one the measure wrote last, with no folder read.
    #[cfg(test)]
    #[must_use]
    pub fn saying(file: Value) -> Self {
        Self {
            laid: versioned(file).ok(),
            ..Self::default()
        }
    }

    /// The newest file of today's and yesterday's UTC day that is the
    /// measure's as this reads it, or none.
    fn file(&self, now_ms: i64) -> Option<Arc<Value>> {
        #[cfg(test)]
        if let Some(laid) = &self.laid {
            return Some(Arc::clone(laid)).filter(|file| current(file, now_ms));
        }
        let folder = self.folder.as_ref()?;
        [0, 1].into_iter().find_map(|back| {
            let day = utc_day(now_ms - back * DAY_MS)?;
            let file = self.read(&folder.join(format!("{day}.json")))?;
            Some(file).filter(|file| current(file, now_ms))
        })
    }

    /// The file at `path`, read again only where it was written since
    /// it was last read: what it held is kept by when it was written
    /// and how long it was. The two last read are kept, today's and
    /// yesterday's, so a day whose file is refused doesn't have the
    /// other read at every making. A file that was there at the look
    /// and couldn't be opened or read is asked for again at the next
    /// making. One seen and not read is journalled with why, once for
    /// each time it is written: read as no measure, it would else look
    /// as though the measure never ran.
    fn read(&self, path: &Path) -> Option<Arc<Value>> {
        // A day the measure hasn't run has no file, and the folder is
        // absent on a machine whose harness is of before the measure:
        // either way there is nothing to say, which the row does say.
        let about = fs::symlink_metadata(path).ok()?;
        let (stamp, length) = (about.modified().ok()?, about.len());
        let known =
            |held: &&Held| held.path == path && held.stamp == stamp && held.length == length;
        let before = self
            .held()
            .iter()
            .find(known)
            .map(|held| (held.again, held.file.clone()));
        if let Some((false, file)) = before {
            return file;
        }
        let read = if about.is_file() {
            taken(path)
        } else {
            Ok(Err("it is no plain file"))
        };
        let (file, why, again) = match read {
            Ok(Ok(file)) => (Some(file), None, false),
            Ok(Err(why)) => (None, Some(why.to_owned()), false),
            Err(failed) => (None, Some(format!("it couldn't be read ({failed})")), true),
        };
        if let Some(why) = why.filter(|_| before.is_none()) {
            journal(path, &why);
        }
        let mut held = self.held();
        held.retain(|held| held.path != path);
        held.push(Held {
            path: path.to_owned(),
            stamp,
            length,
            file: file.clone(),
            again,
        });
        if held.len() > 2 {
            held.remove(0);
        }
        file
    }

    /// The files last read, whatever became of a thread that held them.
    fn held(&self) -> MutexGuard<'_, Vec<Held>> {
        self.read.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What the file at `path` holds, why not where it isn't the measure's
/// to read, and the failure where it couldn't be opened or read. It is
/// opened once and judged by what was opened, never by its path again,
/// and no more than the largest read is taken: a pipe put there isn't
/// waited on, a link isn't followed, and a file that grew since the
/// look is still held to its bound.
fn taken(path: &Path) -> std::io::Result<Result<Arc<Value>, &'static str>> {
    let flags = libc::O_NONBLOCK | libc::O_NOFOLLOW;
    let file = File::options().read(true).custom_flags(flags).open(path)?;
    if !file.metadata()?.is_file() {
        return Ok(Err("it is no plain file"));
    }
    let mut bytes = Vec::new();
    file.take(LARGEST + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > LARGEST {
        return Ok(Err("it is longer than the most that is read"));
    }
    let Ok(file) = serde_json::from_slice::<Value>(&bytes) else {
        return Ok(Err("it isn't JSON"));
    };
    Ok(versioned(file))
}

/// Journals that the file at `path` was seen and not read, and why.
fn journal(path: &Path, why: &str) {
    let line = format!(
        "agents: the daily measure's file {} isn't read: {why}",
        path.display()
    );
    #[cfg(test)]
    JOURNALLED.with_borrow_mut(|lines| lines.push(line.clone()));
    eprintln!("{line}");
}

/// `file` where it is of the version this reads, and why not where it
/// is of another.
fn versioned(file: Value) -> Result<Arc<Value>, &'static str> {
    if file["v"] == VERSION {
        Ok(Arc::new(file))
    } else {
        Err("it is of a version this doesn't read")
    }
}

/// The day of `ms` since 1970 as a drawer says one: where Joel is, as
/// every other day this daemon says, or UTC's where that can't be said.
fn said_day(ms: i64) -> Option<String> {
    let local = Some(clock::date_of(ms)).filter(|day| !day.is_empty());
    local.or_else(|| utc_day(ms))
}

/// The UTC day of `ms` since 1970, as the measure names its files:
/// "2026-12-16".
fn utc_day(ms: i64) -> Option<String> {
    clock::text_of(ms).get(..10).map(str::to_owned)
}

/// Whether `file` is of today or yesterday, by the moment it says it
/// was written.
fn current(file: &Value, now_ms: i64) -> bool {
    let at = file["at"].as_i64();
    at.is_some_and(|at| at.div_euclid(DAY_MS) >= now_ms.div_euclid(DAY_MS) - 1)
}

/// How many `row` counts under `key`, nought where it says no count.
fn count(row: &Value, key: &str) -> usize {
    let count = row[key].as_u64().unwrap_or(0);
    usize::try_from(count).unwrap_or(usize::MAX)
}

/// The changes `row` lists under `state`.
fn changes<'a>(row: &'a Value, state: &str) -> &'a [Value] {
    row[state].as_array().map_or(&[], Vec::as_slice)
}

/// Words from outside on one line, `most` letters of them.
fn held_to(words: &str, most: usize) -> String {
    terminal_kit::layout::spaced(words)
        .chars()
        .take(most)
        .collect()
}

/// A change as its drawer names it: as he would say it, with its title
/// where its host gave one; the unread mark where it says neither.
fn named(spoken: &Spoken, change: &Value) -> String {
    let said = |key: &str, most| {
        let words = change[key].as_str().map(|words| held_to(words, most));
        words.filter(|words| !words.is_empty())
    };
    // Joined here and never through a sentence of the vocabulary's,
    // where a ref that held a part's name would take that part's place.
    match (said("ref", REF), said("title", TITLE)) {
        (Some(change), Some(title)) => Spoken::dotted(&[change, title]),
        (Some(only), None) | (None, Some(only)) => only,
        (None, None) => spoken.unread(),
    }
}

/// A drawer's fact.
fn fact(name: String, said: String) -> Value {
    json!({"name": Value::from(name), "said": Value::from(said)})
}

/// How many of something, in Delivered's words for it.
fn counted(spoken: &Spoken, word: &str, count: usize) -> String {
    let count = spoken.whole(count);
    spoken.say(&format!("agents:delivered/{word}"), &[("count", &count)])
}

/// What a row says at its right of counts read whole: how many are
/// live, or that none is, then those merged and not live and those
/// open, where there are any.
fn sided(spoken: &Spoken, live: usize, merged: usize, open: usize) -> Vec<String> {
    let mut side = vec![if live == 0 {
        spoken.word("agents:delivered/noneLive")
    } else {
        counted(spoken, "live", live)
    }];
    let rest = [("merged", merged), ("open", open)];
    let rest = rest.into_iter().filter(|(_, count)| *count > 0);
    side.extend(rest.map(|(word, count)| counted(spoken, word, count)));
    side
}

/// The acts that open the changes `row` lists as live, the newest first
/// and `NAMED` at the most, each named as the drawer names its change.
/// Only a change whose page the measure gives by a secure address has
/// one: no act opens what isn't a page.
fn opening(spoken: &Spoken, row: &Value) -> Vec<Value> {
    let mut live: Vec<&Value> = changes(row, "live").iter().collect();
    live.sort_by_key(|change| std::cmp::Reverse(change["at"].as_i64().unwrap_or(0)));
    let paged = live.into_iter().filter_map(|change| {
        let page = change["url"].as_str().filter(|page| is_a_page(page))?;
        // Which change it opens is said at its side: an act's name is
        // also the verb the foot says, which stays the vocabulary's.
        Some(json!({"key": CHANGE, "side": named(spoken, change), "open": page}))
    });
    paged.take(NAMED).collect()
}

/// Whether `link` is a page an act may open: a secure address in one
/// piece, of `LINK` letters at the most. Whoever wrote it, a session
/// or the measure, wrote it elsewhere.
pub(crate) fn is_a_page(link: &str) -> bool {
    let whole = !link
        .chars()
        .any(|letter| letter.is_control() || letter.is_whitespace());
    link.starts_with("https://") && link.len() <= LINK && whole
}

/// `row` saying the counts of `side`, the first kept longest, with all
/// of them to copy, then the acts `more`.
fn saying(row: Row, side: Vec<String>, more: Vec<Value>) -> Row {
    let copy = Spoken::dotted(&side);
    let keeps = (1..=3).rev();
    let side = side
        .into_iter()
        .zip(keeps)
        .map(|(said, keep)| kept(said, keep));
    let acts = [json!({"key": "verb:copy", "copy": copy}), page::peek()];
    row.side(side.collect())
        .acts(acts.into_iter().chain(more).collect())
}

/// `row` saying what is in hand of counts not read whole: where one or
/// more is known live, that many as a floor, since a figure in hand is
/// never hidden behind the mark, and the unread mark where none is.
/// Those merged and open are left to its drawer, where one not known
/// may be either. A floor is no count to copy. The acts `more` follow.
fn floored(spoken: &Spoken, row: Row, live: usize, more: Vec<Value>) -> Row {
    let says = if live == 0 {
        spoken.unread()
    } else {
        counted(spoken, "liveAtLeast", live)
    };
    let acts = std::iter::once(page::peek()).chain(more);
    row.side(vec![said(says)]).acts(acts.collect())
}

/// Why a row says no count of its cell's quest: what it says in a
/// count's place, and the word for why.
struct Unsaid {
    says: String,
    why: &'static str,
}

impl Unsaid {
    /// `row` saying so, its drawer why.
    fn row(&self, spoken: &Spoken, row: Row, title: &str) -> Value {
        Self::worded(row, title, self.says.clone(), spoken.word(self.why))
    }

    /// `row` saying `says` alone, which is no count to copy, and its
    /// drawer `why`.
    fn worded(row: Row, title: &str, says: String, why: String) -> Value {
        let facts = json!([fact(title.to_owned(), why)]);
        row.side(vec![said(says)])
            .acts(vec![page::peek()])
            .with("drawer", json!({"title": title, "facts": facts}))
            .made()
    }
}

/// What a quest's row in the measure's file says, counted.
struct Quest<'a> {
    /// The file the row is of.
    file: &'a Value,
    row: &'a Value,
    /// The day the file was written, as the measure names it.
    day: String,
}

impl<'a> Quest<'a> {
    /// The row of `quest` in `file`, where it names the quest and says
    /// when it was written.
    fn of(file: &'a Value, quest: &str) -> Option<Self> {
        let rows = file["rows"].as_array()?;
        let row = rows.iter().find(|row| row["quest"] == quest)?;
        let day = file["at"].as_i64().and_then(said_day)?;
        Some(Self { file, row, day })
    }

    /// The days its counts are of.
    fn span(&self, spoken: &Spoken) -> String {
        spoken.say("agents:delivered/asOf", &[("day", &self.day)])
    }

    /// Whether the measure says it read all the quest proposed: its
    /// row says so, and says every list and count.
    fn read(&self) -> bool {
        let listed = STATES.iter().all(|state| self.row[*state].is_array());
        let counted = ["open", "unread"].iter().all(|key| self.row[*key].is_u64());
        self.row["whole"] == true && listed && counted
    }

    /// Whether the quest is known whole: the measure read all of it,
    /// and lists nothing as unknown or unread. A row that says whole
    /// and falls short of that is read as not whole, since none live
    /// is said only of a quest known whole.
    fn whole(&self) -> bool {
        let known = changes(self.row, "unknown").is_empty() && count(self.row, "unread") == 0;
        self.read() && known
    }

    /// What the row says at its right where the quest was read whole.
    fn side(&self, spoken: &Spoken) -> Vec<String> {
        let (live, merged) = (changes(self.row, "live"), changes(self.row, "merged"));
        sided(spoken, live.len(), merged.len(), count(self.row, "open"))
    }

    /// Each change by name, the newest first and twelve at most, then
    /// how many more, those open, what is unknown, what a landing
    /// `costs` where that is said, and what the counts are of.
    fn drawer(&self, spoken: &Spoken, title: &str, costs: Option<String>) -> Value {
        let thing = |id: &str| spoken.name(&format!("agents:delivered:{id}"));
        let fact = |id: &str, said: String| fact(thing(id), said);
        let mut all: Vec<(i64, &str, &Value)> = Vec::new();
        for state in STATES {
            let listed = changes(self.row, state).iter();
            all.extend(listed.map(|change| (change["at"].as_i64().unwrap_or(0), state, change)));
        }
        all.sort_by_key(|one| std::cmp::Reverse(one.0));
        let mut facts: Vec<Value> = all
            .iter()
            .take(NAMED)
            .map(|(_, state, change)| fact(state, named(spoken, change)))
            .collect();
        let more = [
            ("rest", "more", all.len().saturating_sub(NAMED)),
            ("open", "open", count(self.row, "open")),
            (
                "unknown-count",
                "unknown",
                changes(self.row, "unknown").len(),
            ),
            ("unread", "unread", count(self.row, "unread")),
        ];
        let more = more.into_iter().filter(|(.., count)| *count > 0);
        facts.extend(more.map(|(id, word, count)| fact(id, counted(spoken, word, count))));
        if !self.read() {
            facts.push(fact("part", spoken.word(IN_PART)));
        }
        facts.extend(costs.map(|costs| fact("landing", costs)));
        facts.push(fact("span", self.span(spoken)));
        json!({"title": title, "facts": facts})
    }
}

/// Whose counts a page asks for and how they may be said: the cell's
/// own quest, or none where it is on another's or on no quest, the
/// moment, and whether the screen is shared, when no amount is said.
pub struct Asked<'a> {
    pub quest: Option<&'a str>,
    pub now_ms: i64,
    pub sharing: bool,
}

/// The row of what a cell's own quest delivered and, after it, the row
/// of what the hyphae under that quest did, in `place` under the row
/// keyed `parent`, as the measure's file in `kept_files` says them.
/// Where no count can be said each says the unread mark, or that it
/// isn't counted, and its drawer why.
#[must_use]
pub fn rows(
    spoken: &Spoken,
    kept_files: &Kept,
    asked: &Asked,
    (place, parent): (&str, &str),
) -> Vec<Value> {
    let file = asked.quest.and_then(|_| kept_files.file(asked.now_ms));
    let unsaid = |says: String, why| Unsaid { says, why };
    let uncounted = |why| unsaid(spoken.word(UNCOUNTED), why);
    let found = match (asked.quest, file.as_deref()) {
        (None, _) => Err(uncounted(NOT_OWN)),
        (Some(_), None) => Err(unsaid(spoken.unread(), NO_MEASURE)),
        (Some(quest), Some(file)) => Quest::of(file, quest).ok_or_else(|| uncounted(UNNAMED)),
    };
    let figure = |id: &str, thing: &str| {
        let title = spoken.name(thing);
        (Row::new(place, id, "figure", &title).under(parent), title)
    };
    vec![
        own(
            spoken,
            &found,
            asked.sharing,
            figure("spend:delivered", "agents:delivered"),
        ),
        under::row(
            spoken,
            &found,
            asked.sharing,
            figure("spend:under-it", under::THING),
        ),
    ]
}

/// The row of what a cell's own quest delivered, as `found` says the
/// measure's file names the quest or why it doesn't.
fn own(
    spoken: &Spoken,
    found: &Result<Quest, Unsaid>,
    sharing: bool,
    (row, title): (Row, String),
) -> Value {
    let quest = match found {
        Ok(quest) => quest,
        Err(unsaid) => return unsaid.row(spoken, row, &title),
    };
    let opens = opening(spoken, quest.row);
    let row = if quest.whole() {
        saying(row, quest.side(spoken), opens)
    } else {
        floored(spoken, row, changes(quest.row, "live").len(), opens)
    };
    let costs = under::landing(quest, sharing);
    row.with("drawer", quest.drawer(spoken, &title, costs))
        .made()
}

mod under;

#[cfg(test)]
#[path = "delivered_tests.rs"]
mod tests;
