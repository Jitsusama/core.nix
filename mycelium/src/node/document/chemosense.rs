//! Which of this node's quests say an ask's words: a chemosense
//! ([`crate::wire::Chemosense`]), answered of this machine's own
//! records and of no other's. A cell that lacks context has no file
//! of the quest that holds it, and a store sent whole to be searched
//! is more than a network carries. So the node keeps a map, for each
//! document it would send, of which words it says ([`words::keys`])
//! and none of its text, each word as a small number
//! ([`numbered`]), and an ask is answered from the map, with a
//! passage cut from the few documents that say the most.
//!
//! One judge, and no second: a document is matched, and a passage
//! cut from it, only where an ask for it by name would be answered
//! with its text ([`super::text_within`]), whole or in pieces. So a
//! quest that keeps its documents home is matched for nobody, and is
//! only counted: were its id said to an ask whose words it holds,
//! twelve words an ask would read its text out by yes and no. That
//! count, and the count of documents passed over, are of all the
//! node holds and move with no word asked, for the same reason.
//!
//! An ask that says `of_realm` is a link's, for an end it proves
//! alone: this machine gave that end nothing, so no word shows a
//! quest to be its realm's but the quest's own. Such an ask reads
//! only the quests whose README names this node's realm and surely
//! bears no mark that keeps its documents home ([`Ours`]), and
//! counts every other quest held as one kept home, so what it is
//! told moves with no word asked either.
//!
//! What is read is a quest's README, each document its hypha names,
//! and each day of its journey under `attachments/journey`, which an
//! ask by name sends on a document's terms. A document is read again
//! only where its length or its time changed, [`READ_A_LOOK`] bytes
//! an ask at the most, the rest at the asks after; a node nobody
//! asks reads none. One ask is answered at a time
//! ([`Documents::chemosensed`]), and opens [`OPENED_MOST`] documents
//! at the most for their passages.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use rustix::fs::{AtFlags, Dir, FileType};
use rustix::io::Errno;
use serde_json::Value;

use super::folders::{file_in, folder_below, folder_in, if_there, root_at};
use super::front::realm_of;
use super::pieces::MOST_WHOLE;
use super::{Documents, Missing, SLOW, Text, attached, marked_home, says_it_is_of};
use super::{numbered, text_within, words};
use crate::wire::{Chemosense, OneSaid, Row};

/// The folder of a quest's journey, a file a day.
const JOURNEY: &str = "attachments/journey";

/// The most entries of a journey's folder looked at.
const DAYS_MOST: usize = 4_096;

/// The most bytes of documents one ask reads into the map. What is
/// past it is read at the asks after, and counted unread until then.
const READ_A_LOOK: u64 = 64 * 1024 * 1024;

/// The most documents one ask opens to cut passages from: those that
/// say the most of its words, the shorter first.
const OPENED_MOST: usize = 16;

/// What an ask is told that found another being answered for as long
/// as it waits for a turn.
const BUSY: &str = "this node answers one chemosense at a time; ask again";

/// A document as last looked at: its length, and when it changed in
/// nanoseconds since the epoch.
type Stamp = (u64, i128);

/// A time a file's stat says. The nanoseconds' type is each
/// platform's own, so it is taken as whatever widens without loss.
fn moment(seconds: i64, nanos: impl Into<i128>) -> i128 {
    i128::from(seconds) * 1_000_000_000 + nanos.into()
}

/// What the map holds of one document.
struct Doc {
    /// The document as it was read.
    stamp: Stamp,
    /// Each word it says, as the map numbers it; none where it was
    /// passed over, as one an ask by name would not be sent.
    keys: Option<numbered::Said>,
}

/// Which words each document says, by its quest and its name.
#[derive(Default)]
pub(super) struct Map {
    docs: BTreeMap<(String, String), Doc>,
    /// The number each word any of them said is kept by.
    known: numbered::Known,
}

/// A document that says enough of an ask's words to be opened.
struct Candidate<'held> {
    /// How many of the words it says.
    says: usize,
    stamp: Stamp,
    quest: &'held str,
    name: &'held str,
}

impl Documents {
    /// What this node's own records say of `asked`, in its turn and
    /// on a thread of its own: one ask is answered at a time, and one
    /// that finds no turn, or whose reading is slow, is told to ask
    /// again. The log says who asked, how many words and how many
    /// rows, and whether only of the quests that name this node's
    /// realm, never a word.
    ///
    /// # Errors
    ///
    /// When no turn came within the wait, the read didn't end within
    /// it, or the store can't be read now.
    pub(in crate::node) async fn chemosensed(
        self: Arc<Self>,
        by: String,
        asked: Chemosense,
    ) -> Result<OneSaid, String> {
        let turn = Arc::clone(&self.matching).acquire_owned();
        let Ok(Ok(turn)) = tokio::time::timeout(self.patience, turn).await else {
            return Err(BUSY.to_owned());
        };
        let (reader, words) = (Arc::clone(&self), asked.words.len());
        let those = if asked.of_realm {
            "hyphae that name its realm"
        } else {
            "hyphae"
        };
        let read = move || {
            let _turn = turn;
            reader.matched(&asked)
        };
        let reading = tokio::task::spawn_blocking(read);
        let Ok(read) = tokio::time::timeout(self.patience, reading).await else {
            return Err(SLOW.to_owned());
        };
        let said = read
            .map_err(|error| format!("the reading of this node's hyphae stopped: {error}"))?
            .map_err(|missing| missing.said().to_owned())?;
        self.told(format!(
            "mycelium: {by} asked which of this node's {those} say {}, and was answered {}",
            counted(words, "word"),
            counted(said.rows.len(), "row")
        ));
        Ok(said)
    }

    /// What this node's records say of `asked`: the map brought up
    /// to the store, then read.
    fn matched(&self, asked: &Chemosense) -> Result<OneSaid, Missing> {
        let nothing = || OneSaid {
            saying: vec![0; asked.words.len()],
            ..OneSaid::default()
        };
        let Some(store) = self.store.as_deref() else {
            return Ok(nothing());
        };
        self.hyphae.ready(Instant::now());
        let Some(root) = root_at(store)? else {
            return Ok(nothing());
        };
        let records: Vec<Value> = (self.hyphae.records().values())
            .map(crate::daemon::Record::value)
            .collect();
        let mut map = self
            .words
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let looked = map.look((store, &root), &records)?;
        let ours = asked.of_realm.then(|| Ours::among(store, &records));
        let mut said = map.read((store, &root), &records, asked, ours.as_ref());
        let waits = |quest: &&String| ours.as_ref().is_none_or(|ours| ours.said.contains(*quest));
        let pending = looked.pending.iter().filter(waits).count();
        // A quest that doesn't say it is this realm's is read for an
        // asker of that realm no more than one kept home is.
        let unsaid = (ours.as_ref()).map_or(0, |ours| looked.open.saturating_sub(ours.said.len()));
        said.kept_home = u64::try_from(looked.kept_home + unsaid).unwrap_or(u64::MAX);
        said.unread += u64::try_from(pending).unwrap_or(u64::MAX);
        Ok(said)
    }
}

/// `count` of what `noun` names, the noun agreeing with it.
fn counted(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

/// What a look found the store to hold ([`Map::look`]).
#[derive(Default)]
struct Looked {
    /// How many quests keep their documents home.
    kept_home: usize,
    /// How many don't.
    open: usize,
    /// The quest of each document that waits to be read.
    pending: Vec<String>,
}

/// The quests an ask that says `of_realm` is read: those whose
/// README on the disk says they are of the realm of the node that
/// keeps the store ([`says_it_is_of`]).
struct Ours<'store> {
    store: &'store Path,
    /// That node's realm, or none where none said it keeps the
    /// store: no quest says it is of none.
    realm: Option<String>,
    /// The quests that said so as the ask was taken.
    said: BTreeSet<String>,
}

impl<'store> Ours<'store> {
    /// Those among the quests `records` name, in `store`.
    fn among(store: &'store Path, records: &[Value]) -> Self {
        let mut ours = Self {
            store,
            realm: realm_of(store),
            said: BTreeSet::new(),
        };
        let ids = records.iter().filter_map(|record| record["id"].as_str());
        ours.said = ids.filter(|id| ours.says(id)).map(str::to_owned).collect();
        ours
    }

    /// Whether `quest` says so now, read anew.
    fn says(&self, quest: &str) -> bool {
        let realm = self.realm.as_deref();
        realm.is_some_and(|realm| says_it_is_of(self.store, quest, realm))
    }
}

/// The store opened and the path it was opened at, by which its
/// node's realm is known ([`marked_home`]).
type Root<'a> = (&'a Path, &'a fs::File);

/// The folder of the quest `id` in `root` and whether it keeps its
/// documents home, or none where the store holds no such quest now.
/// A README that can't be read keeps them home.
fn quest_in((store, root): Root<'_>, id: &str) -> Result<Option<(fs::File, bool)>, Errno> {
    let Some(folder) = folder_in(root, id)? else {
        return Ok(None);
    };
    let Some(readme) = file_in(&folder, "README.md")? else {
        return Ok(None);
    };
    let home = marked_home(store, readme).unwrap_or(true);
    Ok(Some((folder, home)))
}

/// The name of each document of the quest in `folder` a chemosense
/// reads: those its hypha `record` names, and each day of its
/// journey, by the name an ask for an attachment says.
fn names_of(folder: &fs::File, record: &Value) -> Result<Vec<String>, Errno> {
    let listed = record["documents"].as_array();
    let mut names: Vec<String> = (listed.into_iter().flatten())
        .filter_map(|document| document["name"].as_str().map(str::to_owned))
        .collect();
    if let Some(journey) = folder_below(folder, JOURNEY)?
        && let Some(entries) = if_there(Dir::read_from(&journey))?
    {
        for entry in entries.take(DAYS_MOST) {
            let Some(entry) = if_there(entry)? else { break };
            let day = entry
                .file_name()
                .to_str()
                .ok()
                .map(|day| format!("{JOURNEY}/{day}"));
            let sent = |day: &String| {
                let marked = Path::new(day).extension().is_some_and(|kind| kind == "md");
                marked && attached::names_one(day)
            };
            names.extend(day.filter(sent));
        }
    }
    Ok(names)
}

/// The stamp of the document `name` of the quest in `folder`, or none
/// where it is no regular file there now.
fn stamp_of(folder: &fs::File, name: &str) -> Result<Option<Stamp>, Errno> {
    let (within, file) = name
        .rsplit_once('/')
        .map_or((None, name), |(within, file)| (Some(within), file));
    let below = match within {
        Some(within) => folder_below(folder, within)?,
        None => None,
    };
    if within.is_some() && below.is_none() {
        return Ok(None);
    }
    let within = below.as_ref().unwrap_or(folder);
    let Some(stat) = if_there(rustix::fs::statat(within, file, AtFlags::SYMLINK_NOFOLLOW))? else {
        return Ok(None);
    };
    let regular = FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile;
    let long = u64::try_from(stat.st_size).unwrap_or(0);
    let stamp = (long, moment(stat.st_mtime, stat.st_mtime_nsec));
    Ok(regular.then_some(stamp))
}

/// The text of the document `name` of the quest in `folder`, where an
/// ask for it by name would be answered with it.
fn text_of(folder: &fs::File, name: &str) -> Option<String> {
    match text_within(folder, name, MOST_WHOLE) {
        Ok(Text::Said(text)) => Some(text),
        _ => None,
    }
}

impl Map {
    /// Brings the map up to the store in `root`, whose index holds
    /// `records`: each document of a quest that keeps nothing home is
    /// read where its stamp moved, [`READ_A_LOOK`] bytes at the most,
    /// and what the store holds no more is let go. How many quests
    /// keep their documents home, how many don't, and which
    /// documents wait to be read.
    fn look(&mut self, root: Root<'_>, records: &[Value]) -> Result<Looked, Errno> {
        let (mut looked, mut left) = (Looked::default(), READ_A_LOOK);
        let mut seen = BTreeSet::new();
        for record in records {
            let Some(id) = record["id"].as_str() else {
                continue;
            };
            let Some((folder, home)) = quest_in(root, id)? else {
                continue;
            };
            if home {
                looked.kept_home += 1;
                continue;
            }
            looked.open += 1;
            for name in names_of(&folder, record)? {
                let Some(stamp) = stamp_of(&folder, &name)? else {
                    continue;
                };
                let key = (id.to_owned(), name);
                let held = self.docs.get(&key).is_some_and(|doc| doc.stamp == stamp);
                if !held && stamp.0 > left {
                    looked.pending.push(key.0.clone());
                    self.docs.remove(&key);
                    continue;
                }
                if !held {
                    left -= stamp.0;
                    let keys = text_of(&folder, &key.1).map(|text| words::keys(&text));
                    let keys = keys.map(|keys| self.known.keep(&keys));
                    self.docs.insert(key.clone(), Doc { stamp, keys });
                }
                seen.insert(key);
            }
        }
        self.docs.retain(|key, _| seen.contains(key));
        self.known.settle();
        Ok(looked)
    }

    /// What the map says of `asked`, with a passage cut from each of
    /// the quests whose documents say the most, read anew from the
    /// store in `root` as an ask for each by name would be: of the
    /// quests of `ours` alone where the ask reads only those, each
    /// judged anew as its document is opened.
    fn read(
        &self,
        root: Root<'_>,
        records: &[Value],
        asked: &Chemosense,
        ours: Option<&Ours<'_>>,
    ) -> OneSaid {
        let parts = asked.parts();
        let wanted: Vec<Vec<u32>> = (parts.iter())
            .map(|word| word.iter().map(|part| words::key(part)).collect())
            .collect();
        let mut wanted = numbered::Asked::of(&self.known, &wanted);
        let need = parts.len().min(2);
        let mut said = OneSaid {
            saying: vec![0; parts.len()],
            ..OneSaid::default()
        };
        let mut candidates = Vec::new();
        let (mut quest, mut says_any) = (None::<&str>, vec![false; parts.len()]);
        let close = |quest: Option<&str>, says_any: &mut Vec<bool>, said: &mut OneSaid| {
            if quest.is_some() {
                said.quests += 1;
                for (count, says) in said.saying.iter_mut().zip(says_any.iter_mut()) {
                    *count += u64::from(std::mem::take(says));
                }
            }
        };
        for ((of, name), doc) in &self.docs {
            if ours.is_some_and(|ours| !ours.said.contains(of)) {
                continue;
            }
            let Some(keys) = &doc.keys else {
                said.unread += 1;
                continue;
            };
            if quest != Some(of.as_str()) {
                close(quest, &mut says_any, &mut said);
                quest = Some(of.as_str());
            }
            let mut says = 0;
            for (said, any) in wanted.said_by(keys).zip(says_any.iter_mut()) {
                says += usize::from(said);
                *any |= said;
            }
            if says >= need {
                candidates.push(Candidate {
                    says,
                    stamp: doc.stamp,
                    quest: of,
                    name,
                });
            }
        }
        close(quest, &mut says_any, &mut said);
        candidates.sort_by(|a, b| {
            (b.says.cmp(&a.says))
                .then(a.stamp.0.cmp(&b.stamp.0))
                .then(b.stamp.cmp(&a.stamp))
                .then(a.quest.cmp(b.quest))
        });
        // A quest whose document holds a word's parts apart says
        // none of it, which only the text tells.
        let mut holding: BTreeSet<&str> = candidates.iter().map(|one| one.quest).collect();
        let mut found: Vec<(usize, Row)> = Vec::new();
        for one in candidates.iter().take(OPENED_MOST) {
            let cut = || {
                let (folder, home) = quest_in(root, one.quest).ok()??;
                let kept = home || ours.is_some_and(|ours| !ours.says(one.quest));
                let text = text_of(&folder, one.name).filter(|_| !kept)?;
                words::passage(&text, &parts)
            };
            let Some((passage, together)) = cut() else {
                continue;
            };
            let row = |title: Option<String>| Row {
                quest: one.quest.to_owned(),
                title,
                document: one.name.to_owned(),
                passage,
            };
            match found.iter_mut().find(|(_, row)| row.quest == one.quest) {
                Some(best) if best.0 >= together => {}
                Some(best) => *best = (together, row(best.1.title.take())),
                None => found.push((together, row(title_of(records, one.quest)))),
            }
        }
        let opened: BTreeSet<&str> = (candidates.iter().take(OPENED_MOST))
            .map(|one| one.quest)
            .collect();
        holding.retain(|quest| {
            !opened.contains(quest) || found.iter().any(|(_, row)| row.quest == *quest)
        });
        found.sort_by_key(|(together, _)| std::cmp::Reverse(*together));
        let most = usize::try_from(asked.most).unwrap_or(usize::MAX);
        said.rows = found.into_iter().take(most).map(|(_, row)| row).collect();
        said.more = u64::try_from(holding.len().saturating_sub(said.rows.len())).unwrap_or(0);
        said
    }
}

/// The title the hypha of the quest `id` says among `records`, as a
/// row says one: its first [`Row::TITLE`] characters on one line.
fn title_of(records: &[Value], id: &str) -> Option<String> {
    let its = |record: &&Value| record["id"].as_str() == Some(id);
    let title = records.iter().find(its)?["title"].as_str()?;
    Some(words::on_one_line(title.chars().take(Row::TITLE)))
}
