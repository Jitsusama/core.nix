//! The journal's lines joined to a whole that names no number.
//!
//! A mycelium from before the one that keeps a ledger's changes in
//! lines takes a ledger from its whole alone, and writes it whole
//! again under no number. What the lines held since the whole it
//! read is in nothing it wrote, and each count it made of a file
//! is one past a count the lines had left behind. Read as it
//! stands, such a whole has this machine say its own files at
//! counts below those it said before, under which every other
//! machine holds an older text: theirs then stands over this
//! machine's newer one, and is taken here in its place.
//!
//! So a read of such a whole joins to it each line the journal
//! holds of its hypha, whatever whole the line follows, in the
//! order they stand. Which whole that mycelium read can't be told:
//! a numbered whole with no line after it may stand between the
//! lines and the whole read, holding more than they do. So a line
//! is not laid as one is laid after its own whole. It is joined,
//! and a join lowers no count and takes away nothing the whole
//! holds:
//!
//! - A file this machine holds (`files`), or held until its folder
//!   was taken away (`away`): the line's stands where it has seen
//!   a change the whole's has not, at every count either has seen;
//!   the whole's stands where it has seen each change the line's
//!   has and more. At one count under two hashes the line's stands.
//!   That mycelium wrote after the line, from its own look at the
//!   disk. Where the disk holds the whole's text, the next scan
//!   finds it changed past the line's and counts on, so every
//!   machine takes it; with the whole's kept, the scan would find
//!   nothing and one count would stay said of two texts. Where the
//!   disk holds the line's text, the line's is what every machine
//!   holds, and with the whole's kept the scan only counts on.
//! - A file the line says is held no longer goes only where the
//!   same line keeps it, as forgotten or as away, at a version that
//!   has seen each change the whole's has. A file the whole holds
//!   forgotten or away at a version that has seen each change the
//!   line's has stays so: an entry with no file on the disk would
//!   be found gone and said deleted to every machine.
//! - A deletion forgotten (`forgotten`): its versions joined.
//! - What another machine is believed to hold (`theirs`, `read`):
//!   the line's only where it has seen each change the whole's has
//!   and more. No scan mends these, and that machine's next word
//!   does. The copy its write is built on (`held_by`, `cut_by`)
//!   and each other part that holds no count: the whole's stands.
//! - The copies sent a worker (`sent`): each the line names that
//!   the whole doesn't, after the whole's, so a copy come back
//!   late is still known for this machine's own. The bytes a
//!   worker wrote (`written`): the larger.
//!
//! A key the whole holds none of is made as the line says, and
//! follows the lines from then on as one laid does. A value a line
//! says by its file's key alone ([`super::as_files`]) is made only
//! where a line following the same whole said that file, since the
//! file as the whole before held it is not known.
//!
//! The log is told once a whole. The whole names no number, so the
//! next keep writes it whole under one ([`super::written_whole`]).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

use super::super::super::settle::State;
use super::super::super::version::{Standing, Version};
use super::super::part::Columns;
use super::super::stamp::Stamp;
use super::super::stretches::Stretches;
use super::super::{Entry, Ledger, SENT_KEPT};
use super::Moved;
use super::as_files::{self, AsFiles};
use super::keys::{Deep, Keys};

/// The whole each ledger's lines were last said joined to
/// ([`joined`]), by its path.
static TOLD: LazyLock<Mutex<HashMap<PathBuf, Stamp>>> = LazyLock::new(Mutex::default);

/// The keys a join made that the whole held none of, by the map,
/// the machine where the map is kept by machine, and the key.
#[derive(Default)]
struct Made(BTreeSet<(&'static str, String, String)>);

impl Made {
    /// Whether the join made `key` of `machine` in `map`.
    fn holds(&self, map: &'static str, machine: &str, key: &str) -> bool {
        self.0.contains(&(map, machine.to_owned(), key.to_owned()))
    }

    /// Keeps `key` of `machine` in `map` as made by the join.
    fn add(&mut self, map: &'static str, machine: &str, key: &str) {
        self.0.insert((map, machine.to_owned(), key.to_owned()));
    }

    /// Lets `key` of `machine` in `map` go, and answers whether the
    /// join made it.
    fn take(&mut self, map: &'static str, machine: &str, key: &str) -> bool {
        self.0.remove(&(map, machine.to_owned(), key.to_owned()))
    }

    /// Lets go of `machine` in `map` and of each key the join made
    /// of it there, and answers whether the join made the machine:
    /// it is kept as made under no key.
    fn take_whole(&mut self, map: &'static str, machine: &str) -> bool {
        let made = self.take(map, machine, "");
        self.0
            .retain(|(named, of, _)| (*named, of.as_str()) != (map, machine));
        made
    }
}

/// The version a file is held at where a line says `line` of it
/// under `said` and the whole `stood` under `held`, each a hash: the
/// line's where it stands, as this file's own note says, or nothing
/// where the whole's does.
fn counted<H: PartialEq>(
    (line, said): (&Version, &H),
    (stood, held): (&Version, &H),
) -> Option<Version> {
    match line.against(stood) {
        Standing::Older => None,
        Standing::Same => (said != held).then(|| line.clone()),
        Standing::Newer => Some(line.clone()),
        Standing::Apart => Some(line.joined(stood)),
    }
}

/// What a machine is believed to hold where a line says `line` and
/// the whole `stood`: the line's only where it is the newer.
fn believed(line: &State, stood: &State) -> Option<State> {
    (line.version.against(&stood.version) == Standing::Newer).then(|| line.clone())
}

/// The copies sent where a line names `line` and the whole `stood`:
/// the whole's and then each the line names that it doesn't, the
/// oldest dropped past [`SENT_KEPT`], or nothing where the line
/// names none more.
fn sent_joined(line: &[String], stood: &[String]) -> Option<Vec<String>> {
    let more: Vec<&String> = line.iter().filter(|hash| !stood.contains(hash)).collect();
    if more.is_empty() {
        return None;
    }
    let all: Vec<String> = stood.iter().chain(more).cloned().collect();
    let past = all.len().saturating_sub(SENT_KEPT);
    Some(all.into_iter().skip(past).collect())
}

/// The whole's value, which stands wherever it holds one: nothing
/// of the line's `_said` is taken over what `_stood`.
fn stands<V>(_said: &V, _stood: &V) -> Option<V> {
    None
}

/// Names in `deep` that `machine` holds `held` under `key`.
fn named<V>(deep: &mut Deep<V>, machine: &str, key: &str, held: V) {
    let keys = deep.entry(machine.to_owned()).or_default();
    let keys = keys.get_or_insert_default();
    keys.insert(key.to_owned(), Some(held));
}

/// A whole that names no number as lines are joined to it: the
/// ledger it makes, what the join made in it, and each file the
/// lines that follow one whole said, as the last of them said it.
struct Join<'a> {
    ledger: &'a mut Ledger,
    made: Made,
    follows: Option<u64>,
    said: BTreeMap<String, Entry>,
}

/// Joins to `map`, which `named` names and `machine` holds where
/// it is kept by machine, what a line says `moved` under its keys:
/// a key the map holds none of is made, and one the join made
/// follows the line; one the whole held takes what `over` answers
/// for the line's value and its own, and stands where it answers
/// nothing or the line says it went.
fn joined_keys<V: Clone>(
    (named, machine): (&'static str, &str),
    map: &mut Stretches<V>,
    moved: Keys<V>,
    made: &mut Made,
    over: impl Fn(&V, &V) -> Option<V>,
) {
    for (key, held) in moved {
        let ours = made.holds(named, machine, &key);
        let joined = match (held, map.get(&key)) {
            (Some(held), None) => {
                made.add(named, machine, &key);
                Some(Some(held))
            }
            (Some(held), Some(_)) if ours => Some(Some(held)),
            (Some(held), Some(stood)) => over(&held, stood).map(Some),
            (None, Some(_)) if made.take(named, machine, &key) => Some(None),
            (None, _) => None,
        };
        match joined {
            Some(Some(held)) => {
                map.insert(key, held);
            }
            Some(None) => {
                map.remove(&key);
            }
            None => {}
        }
    }
}

impl Join<'_> {
    /// Joins what a line says of file `key`: `entry`, or with none
    /// that it is held no longer, where the same line keeps it at
    /// `kept`.
    fn file(&mut self, key: String, entry: Option<Entry>, kept: Option<&Version>) {
        let ledger = &mut *self.ledger;
        let ours = self.made.holds("files", "", &key);
        let Some(mut entry) = entry else {
            let stood = ledger.files.get(&key).map(|stood| &stood.version);
            let gone = stood.is_some_and(|stood| kept.is_some_and(|kept| kept.holds(stood)));
            if self.made.take("files", "", &key) || gone {
                ledger.files.remove(&key);
            }
            return;
        };
        match ledger.files.get(&key) {
            Some(_) if ours => {}
            Some(stood) => {
                let line = (&entry.version, &entry.hash);
                match counted(line, (&stood.version, &stood.hash)) {
                    Some(version) => entry.version = version,
                    None => return,
                }
            }
            None => {
                let forgotten = ledger.forgotten.get(&key);
                let away = ledger.away.get(&key).map(|away| &away.version);
                if (forgotten.into_iter().chain(away)).any(|kept| kept.holds(&entry.version)) {
                    return;
                }
                if let Some(forgotten) = forgotten {
                    entry.version = entry.version.joined(forgotten);
                }
                self.made.add("files", "", &key);
            }
        }
        ledger.enter(key, entry);
    }

    /// Joins what a line says of each file held no longer: the
    /// deletions `forgotten` and the files `away`, each only where
    /// the ledger holds no entry of the file.
    fn held_no_longer(&mut self, forgotten: Keys<Version>, away: Keys<State>) {
        let ledger = &mut *self.ledger;
        for (key, version) in forgotten {
            if let (Some(version), false) = (version, ledger.files.contains_key(&key)) {
                let before = ledger.forgotten.get(&key).cloned().unwrap_or_default();
                ledger.forgotten.insert(key, before.joined(&version));
            }
        }
        let away: Keys<State> = (away.into_iter())
            .filter(|(key, _)| !ledger.files.contains_key(key))
            .collect();
        if !away.is_empty() {
            let over = |line: &State, stood: &State| {
                let version = counted((&line.version, &line.hash), (&stood.version, &stood.hash));
                version.map(|version| State {
                    hash: line.hash.clone(),
                    version,
                })
            };
            joined_keys(("away", ""), &mut ledger.away, away, &mut self.made, over);
        }
    }

    /// Says whole, in a line's own `believed` (what was read and
    /// what is theirs) and `built` (the copy held and those sent),
    /// each value the line says `short`, by its file's key alone,
    /// of a file that a line following the same whole said.
    fn said_whole(
        &self,
        short: AsFiles,
        (read, theirs): (&mut Deep<State>, &mut Deep<State>),
        (held_by, sent): (&mut Deep<String>, &mut Deep<Vec<String>>),
    ) {
        for (machine, keys) in short {
            for (key, maps) in keys {
                let Some(file) = self.said.get(&key) else {
                    continue;
                };
                let (state, hash) = (file.state(), file.hash.clone());
                for map in maps.chars() {
                    match (map, &hash) {
                        (as_files::READ, _) => named(read, &machine, &key, state.clone()),
                        (as_files::THEIRS, _) => named(theirs, &machine, &key, state.clone()),
                        (as_files::HELD_BY, Some(hash)) => {
                            named(held_by, &machine, &key, hash.clone());
                        }
                        (as_files::SENT, Some(hash)) => {
                            named(sent, &machine, &key, vec![hash.clone()]);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    /// Joins to the map `of` answers, kept by machine and named
    /// `named`, what a line says `moved` in it ([`joined_keys`]). A
    /// machine the line says went whole goes only where the join
    /// made it: one the whole names stays, holding what it held.
    fn deep<V: Clone>(
        &mut self,
        named: &'static str,
        of: impl Fn(&mut Ledger) -> &mut Columns<V>,
        moved: Deep<V>,
        over: impl Fn(&V, &V) -> Option<V>,
    ) {
        for (machine, keys) in moved {
            let columns = of(&mut *self.ledger);
            let Some(keys) = keys else {
                if self.made.take_whole(named, &machine) {
                    columns.remove(&machine);
                }
                continue;
            };
            if !columns.contains_key(&machine) {
                self.made.add(named, &machine, "");
            }
            let column = columns.entry(machine.clone()).or_default();
            joined_keys((named, &machine), column, keys, &mut self.made, &over);
        }
    }

    /// Joins to `map`, named `named`, what a line says `moved` under
    /// its keys ([`joined_keys`]): nothing where nothing moved, so a
    /// part no line moved stays the part of every ledger holding it.
    fn part<V: Clone>(
        &mut self,
        named: &'static str,
        of: impl Fn(&mut Ledger) -> &mut Stretches<V>,
        moved: Keys<V>,
    ) {
        if !moved.is_empty() {
            let map = of(&mut *self.ledger);
            joined_keys((named, ""), map, moved, &mut self.made, stands);
        }
    }

    /// Joins one line, which follows the whole numbered `follows`
    /// and says `moved` moved.
    fn line(&mut self, follows: u64, moved: Moved) {
        if self.follows.replace(follows) != Some(follows) {
            self.said.clear();
        }
        let Moved {
            files,
            clones,
            mut theirs,
            forgotten,
            away,
            mut read,
            mut held_by,
            cut_by,
            mut sent,
            written,
            landed,
            weighed,
            by_workers,
            as_files,
        } = moved;
        for (key, entry) in files {
            match &entry {
                Some(entry) => self.said.insert(key.clone(), entry.clone()),
                None => self.said.remove(&key),
            };
            let kept = forgotten.get(&key).and_then(Option::as_ref);
            let kept = kept.or_else(|| Some(&away.get(&key)?.as_ref()?.version));
            self.file(key, entry, kept);
        }
        self.held_no_longer(forgotten, away);
        let built = (&mut held_by, &mut sent);
        self.said_whole(as_files, (&mut read, &mut theirs), built);
        self.part("clones", |ledger| &mut *ledger.clones, clones);
        self.part("landed", |ledger| &mut *ledger.landed, landed);
        self.part("weighed", |ledger| &mut *ledger.weighed, weighed);
        self.part("by_workers", |ledger| &mut *ledger.by_workers, by_workers);
        self.deep("theirs", |ledger| &mut ledger.theirs, theirs, believed);
        self.deep("read", |ledger| &mut ledger.read, read, believed);
        self.deep("held_by", |ledger| &mut ledger.held_by, held_by, stands);
        self.deep("cut_by", |ledger| &mut ledger.cut_by, cut_by, stands);
        let more = |line: &Vec<String>, stood: &Vec<String>| sent_joined(line, stood);
        self.deep("sent", |ledger| &mut ledger.sent, sent, more);
        let larger = |line: &u64, stood: &u64| (line > stood).then_some(*line);
        self.deep("written", |ledger| &mut ledger.written, written, larger);
    }
}

/// Joins to `ledger`, parsed from the whole at `path` as it stood
/// at `json`, which names no number, each of `lines`: the journal's
/// lines of its hypha, each with the number of the whole it
/// follows, in the order they stand. The log is told once a whole.
pub(super) fn joined(path: &Path, json: &Stamp, lines: Vec<(u64, Moved)>, ledger: &mut Ledger) {
    let count = lines.len();
    let mut join = Join {
        ledger,
        made: Made::default(),
        follows: None,
        said: BTreeMap::new(),
    };
    for (follows, moved) in lines {
        join.line(follows, moved);
    }
    let mut told = TOLD.lock().unwrap_or_else(PoisonError::into_inner);
    if count == 0 || told.insert(path.to_owned(), *json) == Some(*json) {
        return;
    }
    drop(told);
    let quest = path.file_stem().unwrap_or_default().to_string_lossy();
    let joined = if count == 1 {
        "the 1 line the journal holds of it is joined to it".to_owned()
    } else {
        format!("the {count} lines the journal holds of it are joined to it")
    };
    said!(
        "{quest}: a mycelium from before a ledger's changes were kept in the node's journal \
         wrote this ledger whole, so {joined}, and no count of a file falls on this machine"
    );
}

/// Lets go of what this process kept of what it said of the ledger
/// at `path`, once that ledger is there no longer.
pub(super) fn let_go(path: &Path) {
    TOLD.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(path);
}
