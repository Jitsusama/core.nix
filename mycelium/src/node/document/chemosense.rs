//! Which of this node's quests say an ask's words: a chemosense
//! ([`crate::wire::Chemosense`]), answered of this machine's own
//! records and of no other's. A cell that lacks context has no file
//! of the quest that holds it, and a store sent whole to be searched
//! is more than a network carries. So the node keeps a map, for each
//! document it would send, of which words it says ([`words::keys`])
//! and none of its text, and an ask is answered from the map, with a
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
//! asks reads none. What a quest's README says of its mark and its
//! realm is read so too, where the README was written since it was
//! last read for them ([`stood`]), and anew as a document of the
//! quest is opened for its passage. One ask is answered at a time
//! ([`Documents::chemosensed`]), and opens [`OPENED_MOST`] documents
//! at the most for their passages.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Instant, SystemTime};

use rustix::fs::{AtFlags, Dir, FileType};
use rustix::io::Errno;
use serde_json::Value;

use super::folders::{file_in, folder_below, folder_in, if_there, root_at};
use super::front::realm_of;
use super::pieces::MOST_WHOLE;
use super::{Documents, Missing, SLOW, Text, attached, marked_home, says_it_is_of};
use super::{stood, text_within, words};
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
    /// The key of each word it says, in order; none where it was
    /// passed over, as one an ask by name would not be sent.
    keys: Option<Box<[u32]>>,
}

/// Which words each document says, by its quest and its name.
#[derive(Default)]
pub(super) struct Map {
    docs: BTreeMap<(String, String), Doc>,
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
        let mut looked = map.look((store, &root), &records, asked.of_realm)?;
        let said = std::mem::take(&mut looked.ours);
        let ours = asked.of_realm.then(|| Ours::among(store, said));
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
    /// The quests that say they are of the realm of the node that
    /// keeps the store, where the look was asked which do.
    ours: BTreeSet<String>,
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
    /// The quests of `store` that `said` so to the look that
    /// brought the map up to it ([`Map::look`]), which read each
    /// README once for its mark and its realm.
    fn among(store: &'store Path, said: BTreeSet<String>) -> Self {
        Self {
            store,
            realm: realm_of(store),
            said,
        }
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
    let home = marked_home(store, &readme).unwrap_or(true);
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
    /// documents wait to be read; and, where `of_realm`, which
    /// quests say they are of the realm of the store's node. Each
    /// quest's README is read for those only where it was written
    /// since it was last read ([`stood::asked_in`]).
    fn look(
        &mut self,
        (store, root): Root<'_>,
        records: &[Value],
        of_realm: bool,
    ) -> Result<Looked, Errno> {
        let (mut looked, mut left) = (Looked::default(), READ_A_LOOK);
        let mut seen = BTreeSet::new();
        let ids = records.iter().filter_map(|record| record["id"].as_str());
        stood::only(store, &ids.collect());
        // Read before any README is looked at, so one written after
        // its look is never taken for one that stood.
        let now = SystemTime::now();
        for record in records {
            let Some(id) = record["id"].as_str() else {
                continue;
            };
            let Some(folder) = folder_in(root, id)? else {
                continue;
            };
            let Some(said) = stood::asked_in((store, &folder), id, now)? else {
                continue;
            };
            let said = said.said();
            if said.home {
                looked.kept_home += 1;
                continue;
            }
            looked.open += 1;
            if of_realm && said.ours {
                looked.ours.insert(id.to_owned());
            }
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
                    self.docs.insert(key.clone(), Doc { stamp, keys });
                }
                seen.insert(key);
            }
        }
        self.docs.retain(|key, _| seen.contains(key));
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
            for (word, any) in wanted.iter().zip(says_any.iter_mut()) {
                if word.iter().all(|key| keys.binary_search(key).is_ok()) {
                    says += 1;
                    *any = true;
                }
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

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use super::super::front::kept_in;
    use super::super::lines_taken;
    use super::{Chemosense, Documents, OneSaid};
    use crate::node::hyphae::Hyphae;

    /// kestrel's quest.
    const KESTRL: &str = "QEST-20261116-KESTRL";
    /// osprey's quest.
    const OSPREY: &str = "QEST-20261117-OSPREY";
    /// skiff's quest.
    const SKIFFS: &str = "QEST-20261118-SKIFFS";

    /// A README that keeps nothing home.
    const OPEN: &str = "---\nstatus: growing\n---\n# Hover\n\nThe night repack is stopped.\n";
    /// One as long that keeps its quest's documents home.
    const HOME: &str = "---\ndocuments: home\n---\n# Hover\n\nThe night repack is stopped.\n";

    /// Words no README here says, so an ask for them opens no
    /// document for a passage and judges no quest anew.
    const UNSAID: [&str; 2] = ["unsaid", "anywhere"];

    /// How long a test asks again for the READMEs to be at rest.
    const WITHIN: Duration = Duration::from_secs(60);

    /// Writes `readme` as the README of `quest` in `store`.
    fn write(store: &Path, quest: &str, readme: &str) {
        let folder = store.join(quest);
        fs::create_dir_all(&folder).expect("the quest's folder");
        fs::write(folder.join("README.md"), readme).expect("its README written");
    }

    /// A store holding each of `quests` by its id and its README,
    /// and that store's documents, kept by a node of `realm` where
    /// one is said.
    fn sharing(
        quests: &[(&str, &str)],
        realm: Option<&str>,
    ) -> (tempfile::TempDir, Arc<Documents>) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        for (quest, readme) in quests {
            write(dir.path(), quest, readme);
        }
        let store = Some(dir.path().to_owned());
        let hyphae = Arc::new(Hyphae::at(store.clone()));
        let documents = match realm {
            Some(realm) => Documents::in_realm(store, &hyphae, realm),
            None => Arc::new(Documents::of(store, hyphae)),
        };
        (dir, documents)
    }

    /// What `documents` answers an ask for `words`, of its realm's
    /// hyphae alone where `of_realm`, and how many lines of READMEs
    /// the ask took to judge them.
    fn said(documents: &Documents, words: [&str; 2], of_realm: bool) -> (OneSaid, usize) {
        let asked = Chemosense {
            words: words.map(str::to_owned).to_vec(),
            most: 5,
            of_realm,
        };
        lines_taken();
        let said = documents.matched(&asked).expect("the store is read");
        (said, lines_taken())
    }

    /// What `documents` answers once an ask takes no line of any
    /// README: asked again until one does, since a README written a
    /// moment ago is read at each ask.
    fn at_rest(documents: &Documents, of_realm: bool) -> OneSaid {
        let began = Instant::now();
        loop {
            let (said, lines) = said(documents, UNSAID, of_realm);
            if lines == 0 {
                return said;
            }
            assert!(
                began.elapsed() < WITHIN,
                "an ask still took {lines} lines of READMEs that stood as they were, \
                 {WITHIN:?} after they were written"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    // A node at rest is asked many times a minute, and the READMEs
    // of its hyphae seldom move between two asks. So an ask reads
    // one only where its stamp moved: at the very next ask, since
    // the mark is the judge of what leaves the machine.
    #[test]
    fn a_readme_is_read_again_only_where_its_stamp_moved() {
        let (dir, documents) = sharing(&[(KESTRL, OPEN), (OSPREY, HOME)], None);

        let rested = at_rest(&documents, false);
        let (found, _) = said(&documents, ["night", "repack"], false);
        write(dir.path(), KESTRL, HOME);
        let (moved, lines) = said(&documents, UNSAID, false);

        assert_eq!(
            (rested.quests, rested.kept_home),
            (1, 1),
            "an ask that opens no README counts the hyphae as one that reads them: {rested:?}"
        );
        assert_eq!(
            found.rows.iter().map(|row| &*row.quest).collect::<Vec<_>>(),
            [KESTRL],
            "and names the hypha that says the words: {found:?}"
        );
        assert!(
            lines > 0,
            "a README whose mark moved is read again at the next ask"
        );
        assert_eq!(
            (moved.quests, moved.kept_home),
            (0, 2),
            "and its hypha is kept home from that ask on: {moved:?}"
        );
    }

    // An ask of the realm's hyphae alone is a link's, for a machine
    // this one gave nothing. It is judged by the same readings as
    // any ask, and reads no README again to learn its realm.
    #[test]
    fn an_ask_of_the_realms_hyphae_reads_no_readme_whose_stamp_stood() {
        let ours = OPEN.replace("status: growing", "realm: work");
        let quests = [(KESTRL, &*ours), (OSPREY, OPEN), (SKIFFS, HOME)];
        let (dir, documents) = sharing(&quests, Some("work"));

        let any = at_rest(&documents, false);
        let (realms, lines) = said(&documents, UNSAID, true);
        let (found, _) = said(&documents, ["night", "repack"], true);
        write(dir.path(), KESTRL, &ours.replace("work", "play"));
        let (moved, _) = said(&documents, UNSAID, true);

        assert_eq!(
            (any.quests, any.kept_home),
            (2, 1),
            "an ask of every hypha reads the two that keep nothing home: {any:?}"
        );
        assert_eq!(
            lines, 0,
            "an ask of the realm's hyphae reads no README that stood since the ask before"
        );
        assert_eq!(
            (realms.quests, realms.kept_home),
            (1, 2),
            "and reads the one hypha that names this node's realm: {realms:?}"
        );
        assert_eq!(
            found.rows.iter().map(|row| &*row.quest).collect::<Vec<_>>(),
            [KESTRL],
            "which it names where it says the words: {found:?}"
        );
        assert_eq!(
            (moved.quests, moved.kept_home),
            (0, 3),
            "a hypha whose README names another realm since is read for nobody: {moved:?}"
        );
    }

    // A session can set a file's time back as it likes, so a README
    // rewritten as long as it was can look by its length and time
    // as it did, and is read again whatever time it shows.
    #[test]
    fn a_readme_rewritten_as_long_with_its_time_set_back_is_read_again() {
        let (dir, documents) = sharing(&[(KESTRL, OPEN)], None);
        let readme = dir.path().join(KESTRL).join("README.md");
        let stamp = || {
            let stat = fs::metadata(&readme).expect("the README is there");
            (stat.len(), stat.modified().expect("its time"))
        };

        let rested = at_rest(&documents, false);
        let was = stamp();
        write(dir.path(), KESTRL, HOME);
        let rewritten = fs::File::options().write(true).open(&readme);
        (rewritten.expect("the README opens"))
            .set_modified(was.1)
            .expect("its time set back");
        let (moved, lines) = said(&documents, UNSAID, false);

        assert_eq!(stamp(), was, "the README is as long and as old as it was");
        assert_eq!(
            (rested.quests, rested.kept_home),
            (1, 0),
            "the hypha kept nothing home as the README was first read: {rested:?}"
        );
        assert!(lines > 0, "the README rewritten is read again");
        assert_eq!(
            (moved.quests, moved.kept_home),
            (0, 1),
            "so the mark it bears since keeps its hypha home: {moved:?}"
        );
    }

    // A person's machine holds more hyphae than four thousand, and
    // a keep that lets go of all it holds once it is full reads
    // every README again at each ask of such a store.
    #[test]
    fn a_store_of_more_hyphae_than_four_thousand_is_asked_and_no_readme_opened() {
        let ids: Vec<String> = (10_000..14_400)
            .map(|number| format!("QEST-20261116-K{number}"))
            .collect();
        let quests: Vec<(&str, &str)> = ids.iter().map(|id| (&**id, OPEN)).collect();
        let (_dir, documents) = sharing(&quests, None);

        let rested = at_rest(&documents, false);

        assert_eq!(
            (rested.quests, rested.kept_home),
            (4_400, 0),
            "each hypha is read by the ask that opened no README: {rested:?}"
        );
    }

    // Two writings within one tick of a file system's clock can
    // leave a README its length and its times, so what one written
    // a moment ago says answers the ask that read it and none after.
    #[test]
    fn a_readme_written_a_moment_ago_is_read_again_at_the_next_ask() {
        let (dir, documents) = sharing(&[(KESTRL, OPEN)], None);
        let began = Instant::now();
        loop {
            write(dir.path(), KESTRL, OPEN);
            let written = Instant::now();
            let (_, first) = said(&documents, UNSAID, false);
            let (_, second) = said(&documents, UNSAID, false);
            if written.elapsed() < Duration::from_secs(1) {
                assert!(
                    first > 0 && second > 0,
                    "each of two asks within a second of a README's writing reads it: \
                     the first took {first} lines of it and the second {second}"
                );
                return;
            }
            assert!(
                began.elapsed() < WITHIN,
                "no two asks ended within a second of a README's writing in {WITHIN:?}"
            );
        }
    }

    // A README that names another realm than its store's node keeps
    // its hypha's documents home, so what a README was read to say
    // holds for the realm it was read against and no other.
    #[test]
    fn what_was_kept_of_a_readme_is_let_go_where_its_stores_node_is_of_another_realm() {
        let ours = OPEN.replace("status: growing", "realm: work");
        let (dir, documents) = sharing(&[(KESTRL, &ours)], Some("work"));

        let rested = at_rest(&documents, false);
        kept_in(dir.path(), "play");
        let (moved, lines) = said(&documents, UNSAID, false);

        assert_eq!(
            (rested.quests, rested.kept_home),
            (1, 0),
            "a hypha of the node's realm keeps nothing home: {rested:?}"
        );
        assert!(
            lines > 0,
            "each README is read again for a node of another realm"
        );
        assert_eq!(
            (moved.quests, moved.kept_home),
            (0, 1),
            "and one that names the realm the node was of is another's: {moved:?}"
        );
    }

    /// Writes `text` as the day `name` of kestrel's journey in `store`.
    fn journal(store: &Path, name: &str, text: &str) {
        let journey = store.join(KESTRL).join("attachments/journey");
        fs::create_dir_all(&journey).expect("the journey's folder");
        fs::write(journey.join(name), text).expect("the day written");
    }

    /// How often each of `folders` is opened while `asked` runs, by
    /// the system's own word, which names no file where it tells of
    /// the folder itself and says an open before its call returns.
    #[cfg(target_os = "linux")]
    fn opened_while(folders: [&Path; 2], asked: impl FnOnce()) -> [usize; 2] {
        use rustix::fs::inotify::{self, CreateFlags, ReadFlags, WatchFlags};
        let heard = folders.map(|folder| {
            let flags = CreateFlags::NONBLOCK | CreateFlags::CLOEXEC;
            let one = inotify::init(flags).expect("a watch of the count's own");
            inotify::add_watch(&one, folder, WatchFlags::OPEN).expect("the folder is watched");
            one
        });
        asked();
        heard.map(|one| {
            let mut buffer = [std::mem::MaybeUninit::<u8>::uninit(); 4096];
            let mut told = inotify::Reader::new(&one, &mut buffer);
            let mut opened = 0;
            loop {
                let event = match told.next() {
                    Err(rustix::io::Errno::AGAIN) => return opened,
                    told => told.expect("the count is read"),
                };
                let itself = event.file_name().is_none();
                opened += usize::from(itself && event.events().contains(ReadFlags::OPEN));
            }
        })
    }

    // A journey is a file a day in one folder, and an ask looks at
    // every day of every hypha. At a home of 4,354 hyphae one ask
    // opened a hypha's attachments 9,090 times and a journey 8,647
    // times: once more for each day, and each folder is one.
    #[test]
    #[cfg(target_os = "linux")]
    fn a_journeys_folder_is_opened_once_an_ask_however_many_days_it_holds() {
        let (dir, documents) = sharing(&[(KESTRL, OPEN)], None);
        for day in 1..=3 {
            let name = format!("2026-12-0{day}-kestrel.md");
            journal(dir.path(), &name, "The tide tables are copied.\n");
        }
        let attachments = dir.path().join(KESTRL).join("attachments");
        let journey = attachments.join("journey");

        at_rest(&documents, false);
        let opened = opened_while([&attachments, &journey], || {
            said(&documents, UNSAID, false);
        });

        assert_eq!(
            opened,
            [1, 1],
            "an ask at rest opens a hypha's attachments and its journey once each, \
             and neither again for any of the three days"
        );
    }

    // A folder opened is held for one hypha of one ask and let go
    // with it, so a day rewritten between two asks is read as it
    // stands at the second.
    #[test]
    fn a_day_of_a_journey_rewritten_between_two_asks_is_read_as_it_stands() {
        let (dir, documents) = sharing(&[(KESTRL, OPEN)], None);
        let day = "2026-12-01-kestrel.md";
        journal(dir.path(), day, "The tide tables are copied.\n");

        at_rest(&documents, false);
        let (before, _) = said(&documents, ["harbour", "lantern"], false);
        journal(dir.path(), day, "The harbour lantern is lit at dusk.\n");
        let (after, _) = said(&documents, ["harbour", "lantern"], false);

        assert!(
            before.rows.is_empty(),
            "no day says the words before one is rewritten: {before:?}"
        );
        assert_eq!(
            (after.rows.iter().map(|row| &*row.document)).collect::<Vec<_>>(),
            [format!("attachments/journey/{day}")],
            "the day rewritten is read at the ask after: {after:?}"
        );
    }
}
