//! What a worker keeps of the word of the machine that made it,
//! of the other machines that one made: which were given each
//! quest, and which reach one without being given it.
//!
//! The word comes whole as that machine's link looks
//! ([`super::Exchange::keep_given`]) and is kept as empty files
//! under `siblings/<machine>/<quest>/`, so it stands, and is read,
//! while that machine can't be reached.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use super::{
    MADE_BY, Places, SIBLING_GIVEN, SIBLING_REACHES, SIBLINGS_UNKEPT, is_quest, sibling_name,
};

/// The file that says, under `siblings/<machine>/<quest>/`, that the
/// end that made this machine says that machine writes that quest,
/// given it to write or for a session of its own.
const SIBLING_WRITES: &str = "writes";

/// Those of `kept`, each a machine and a quest kept as given, that
/// `writes` names, by the quest's id, as writing it: a machine said
/// to write a quest it isn't kept as given is kept as writing none.
pub(super) fn kept_writing(
    writes: BTreeMap<String, BTreeSet<String>>,
    kept: &BTreeSet<(String, String)>,
) -> BTreeSet<(String, String)> {
    let pairs = writes.into_iter().flat_map(|(quest, names)| {
        let paired = move |name| (name, quest.clone());
        names.into_iter().map(paired)
    });
    pairs.filter(|pair| kept.contains(pair)).collect()
}

impl Places {
    /// Those of `names`, machines given quest `id`, that write it:
    /// each given it to write or for a session of its own.
    pub(super) fn writing(&self, id: &str, names: &BTreeSet<String>) -> BTreeSet<String> {
        let writes =
            |name: &&String| self.given_to_write(name, id) || self.given_a_session(name, id);
        names.iter().filter(writes).cloned().collect()
    }

    /// The quests the end that made this machine said `machine` was
    /// given, each with whether it said that machine writes it, by
    /// one listing of what is kept under the machine's name, in a
    /// record that stands ([`Self::siblings_stand`]); none of a
    /// name that is no machine's.
    ///
    /// # Errors
    ///
    /// When this machine can't say, as [`Self::sibling_named`].
    pub(super) fn beside_given(&self, machine: &str) -> io::Result<BTreeMap<String, bool>> {
        let mut given = BTreeMap::new();
        if !sibling_name(machine) || !self.siblings_stand()? {
            return Ok(given);
        }
        let gone = |error: &io::Error| {
            let kind = error.kind();
            kind == io::ErrorKind::NotFound || kind == io::ErrorKind::NotADirectory
        };
        let quests = match fs::read_dir(self.state.join("siblings").join(machine)) {
            Ok(quests) => quests,
            Err(error) if gone(&error) => return Ok(given),
            Err(error) => return Err(error),
        };
        for quest in quests {
            let quest = quest?.file_name();
            let Some(quest) = quest.to_str().filter(|quest| is_quest(quest)) else {
                continue;
            };
            if self.sibling_marked(machine, quest, SIBLING_GIVEN)? {
                let writes = self.sibling_marked(machine, quest, SIBLING_WRITES)?;
                given.insert(quest.to_owned(), writes);
            }
        }
        Ok(given)
    }

    /// Keeps `kept`, `reaching` and `writing`, each a machine and a
    /// quest, as all that the end that made this machine says of
    /// which other machines it gave which quests, of which reach a
    /// quest without being given it, and of which write one it gave
    /// them: an empty file `given`, `reaches` or `writes` for each
    /// under
    /// `siblings/<machine>/<quest>/`, so the record stands while that
    /// end can't be reached, and the same file taken away for every
    /// pair not among them, before any is written. Another word kept
    /// in a pair's folder is let be, but that machine's own for a
    /// pair given ([`super::on_its_word::lifted_as_given`]), and the
    /// folder goes only once it holds none. Each name must be one
    /// folder's, as
    /// [`Exchange::keep_given`] holds them to. Only a folder is
    /// looked into, read without following a link, so none leads out
    /// of `siblings`. A mark that can't be taken away or written
    /// stops no other: each pair is tried.
    ///
    /// # Errors
    ///
    /// When what is kept can't be listed, or a mark can't be taken
    /// away or written, the first such fault: what stands then may
    /// name a pair no longer said, which the log says. So that no
    /// reader takes such a record for the maker's word
    /// ([`Self::sibling_given`]), a file `siblings-unkept` is left
    /// beside it until a keep next ends with no fault, where the disk
    /// takes one; a disk that takes none leaves the record standing
    /// as it was.
    pub(super) fn keep_siblings_given(
        &self,
        kept: &BTreeSet<(String, String)>,
        reaching: &BTreeSet<(String, String)>,
        writing: &BTreeSet<(String, String)>,
    ) -> io::Result<()> {
        let words = [
            (SIBLING_GIVEN, kept),
            (SIBLING_REACHES, reaching),
            (SIBLING_WRITES, writing),
        ];
        let siblings = self.state.join("siblings");
        let gone = |error: &io::Error| {
            let kind = error.kind();
            kind == io::ErrorKind::NotFound || kind == io::ErrorKind::NotADirectory
        };
        let folders = |folder: &Path| -> io::Result<Vec<fs::DirEntry>> {
            let entries = match fs::read_dir(folder) {
                Ok(entries) => entries.collect::<io::Result<Vec<_>>>()?,
                Err(error) if gone(&error) => Vec::new(),
                Err(error) => return Err(error),
            };
            let mut folders = Vec::new();
            for entry in entries {
                if entry.file_type()?.is_dir() {
                    folders.push(entry);
                }
            }
            Ok(folders)
        };
        let mut fault = None;
        for machine in folders(&siblings)? {
            let quests = folders(&machine.path()).unwrap_or_else(|error| {
                fault.get_or_insert(error);
                Vec::new()
            });
            for quest in quests {
                let pair = (
                    machine.file_name().into_string(),
                    quest.file_name().into_string(),
                );
                let pair = match pair {
                    (Ok(machine), Ok(quest)) => Some((machine, quest)),
                    _ => None,
                };
                for (word, said) in words {
                    if pair.as_ref().is_some_and(|pair| said.contains(pair)) {
                        continue;
                    }
                    match fs::remove_file(quest.path().join(word)) {
                        Err(error) if !gone(&error) => drop(fault.get_or_insert(error)),
                        _ => {}
                    }
                }
                let named = pair.as_ref().is_some_and(|pair| kept.contains(pair));
                super::on_its_word::lifted_as_given(&quest.path(), named);
            }
            let _ = fs::remove_dir(machine.path());
        }
        for (word, said) in words {
            for (machine, quest) in said {
                let pair = siblings.join(machine).join(quest);
                let mark = pair.join(word);
                let written = || {
                    fs::create_dir_all(&pair)?;
                    fs::write(&mark, "")
                };
                if !mark.exists()
                    && let Err(error) = written()
                {
                    fault.get_or_insert(error);
                }
            }
        }
        let unkept = self.state.join(SIBLINGS_UNKEPT);
        if fault.is_some() {
            let _ = fs::write(&unkept, "");
        } else if let Err(error) = fs::remove_file(&unkept)
            && !gone(&error)
        {
            fault = Some(error);
        }
        fault.map_or(Ok(()), Err)
    }

    /// Whether the end that made this machine said `machine` was
    /// given `quest` ([`Self::keep_siblings_given`]): its mark is a
    /// file there, in folders that are each a folder and no link, as
    /// that keeps them. A name that is no machine's or no quest's was
    /// never kept, and nor was any record where no machine is kept as
    /// the one that made this ([`Self::made_by`]).
    ///
    /// # Errors
    ///
    /// When this machine can't say: the name of its maker can't be
    /// read; the record was last kept with a fault, so it may name a
    /// pair its maker no longer says; a folder on the way is a link;
    /// or the mark can't be looked at, for any reason but that it, or
    /// a folder it would lie in, isn't there. The error names what
    /// couldn't be looked at, and the pair only where the pair's
    /// folder is there, so no asker picks the name by the quest it
    /// asks for.
    pub fn sibling_given(&self, machine: &str, quest: &str) -> io::Result<bool> {
        self.sibling_said(machine, quest, SIBLING_GIVEN)
    }

    /// Whether the end that made this machine said `machine` reaches
    /// `quest` without being given it, as that end judges who
    /// reaches a quest ([`Exchange::judged_by`]): its mark is kept
    /// and read as that of a quest given is ([`Self::sibling_given`]).
    ///
    /// # Errors
    ///
    /// When this machine can't say, as [`Self::sibling_given`].
    pub fn sibling_reaches(&self, machine: &str, quest: &str) -> io::Result<bool> {
        self.sibling_said(machine, quest, SIBLING_REACHES)
    }

    /// Whether the end that made this machine said `machine` was
    /// given a quest, or reaches one, whichever quest that is: a
    /// machine beside this one by its maker's word, as a worker this
    /// one's sessions may ask for a lane is told from any other. Each
    /// quest's folder kept under the machine's name is read as
    /// [`Self::sibling_given`] reads the one it is asked of, so a
    /// name that is no quest's, a folder holding neither mark and
    /// another word kept there name it not. The record is that end's
    /// last word, of the quests this machine is served or reaches
    /// alone: a machine it gave only others is kept under none.
    ///
    /// # Errors
    ///
    /// When this machine can't say, as [`Self::sibling_given`], and
    /// when the quests kept under the machine's name can't be listed.
    /// A record last kept with a fault is one such for every machine,
    /// kept under a quest or not, until that end next says which
    /// machines it gave its quests and the keep ends with no fault.
    pub fn sibling_named(&self, machine: &str) -> io::Result<bool> {
        if !sibling_name(machine) || !self.siblings_stand()? {
            return Ok(false);
        }
        let of_machine = format!("siblings/{machine}");
        let named =
            |error: &io::Error| io::Error::new(error.kind(), format!("{of_machine}: {error}"));
        let gone = |error: &io::Error| {
            let kind = error.kind();
            kind == io::ErrorKind::NotFound || kind == io::ErrorKind::NotADirectory
        };
        let quests = match fs::read_dir(self.state.join("siblings").join(machine)) {
            Ok(quests) => quests,
            Err(error) if gone(&error) => return Ok(false),
            Err(error) => return Err(named(&error)),
        };
        for quest in quests {
            let quest = quest.map_err(|error| named(&error))?.file_name();
            let Some(quest) = quest.to_str().filter(|quest| is_quest(quest)) else {
                continue;
            };
            for word in [SIBLING_GIVEN, SIBLING_REACHES] {
                if self.sibling_marked(machine, quest, word)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Whether a record of the machines beside this one stands to be
    /// read: one is kept as having made this machine, and what it
    /// said was last kept with no fault.
    ///
    /// # Errors
    ///
    /// When that can't be told, as [`Self::sibling_given`] says of the
    /// name of its maker and of a record last kept with a fault.
    pub(super) fn siblings_stand(&self) -> io::Result<bool> {
        let named = |name: &str, error: &io::Error| {
            io::Error::new(error.kind(), format!("{name}: {error}"))
        };
        let gone = |error: &io::Error| {
            let kind = error.kind();
            kind == io::ErrorKind::NotFound || kind == io::ErrorKind::NotADirectory
        };
        match fs::read_to_string(self.state.join(MADE_BY)) {
            Ok(maker) if sibling_name(maker.trim()) => {}
            // An empty record names none, as no record does
            // ([`Self::maker`]).
            Ok(maker) if maker.trim().is_empty() => return Ok(false),
            Ok(_) => {
                let unfit = format!("{MADE_BY}: names no machine");
                return Err(io::Error::new(io::ErrorKind::InvalidData, unfit));
            }
            Err(error) if gone(&error) => return Ok(false),
            Err(error) => return Err(named(MADE_BY, &error)),
        }
        match fs::symlink_metadata(self.state.join(SIBLINGS_UNKEPT)) {
            Ok(_) => {
                let unkept = format!("{SIBLINGS_UNKEPT}: the record wasn't kept as last said");
                Err(io::Error::other(unkept))
            }
            Err(error) if gone(&error) => Ok(true),
            Err(error) => Err(named(SIBLINGS_UNKEPT, &error)),
        }
    }

    /// Whether the mark `word` is kept of `machine` and `quest`, each
    /// a name the record keeps, in a record that stands
    /// ([`Self::siblings_stand`]): a file there, in folders that are
    /// each a folder and no link.
    pub(super) fn sibling_marked(
        &self,
        machine: &str,
        quest: &str,
        word: &str,
    ) -> io::Result<bool> {
        let named = |name: &str, error: &io::Error| {
            io::Error::new(error.kind(), format!("{name}: {error}"))
        };
        let gone = |error: &io::Error| {
            let kind = error.kind();
            kind == io::ErrorKind::NotFound || kind == io::ErrorKind::NotADirectory
        };
        // Each folder on the way, with the name of what is searched
        // to find it: a fault looking one up is its parent's.
        let siblings = self.state.join("siblings");
        let folder = siblings.join(machine);
        let pair = folder.join(quest);
        let (of_all, of_machine) = ("siblings".to_owned(), format!("siblings/{machine}"));
        let of_pair = format!("{of_machine}/{quest}");
        let way = [
            (&siblings, &of_all, &of_all),
            (&folder, &of_all, &of_machine),
            (&pair, &of_machine, &of_pair),
        ];
        for (path, above, name) in way {
            match fs::symlink_metadata(path) {
                Ok(found) if found.is_dir() => {}
                Ok(found) if found.file_type().is_symlink() => {
                    let linked = format!("{name}: is a link, where the record keeps a folder");
                    return Err(io::Error::other(linked));
                }
                Ok(_) => return Ok(false),
                Err(error) if gone(&error) => return Ok(false),
                Err(error) => return Err(named(above, &error)),
            }
        }
        match fs::symlink_metadata(pair.join(word)) {
            Ok(mark) => Ok(mark.is_file()),
            Err(error) if gone(&error) => Ok(false),
            Err(error) => Err(named(&of_pair, &error)),
        }
    }
}
