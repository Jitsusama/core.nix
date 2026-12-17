//! A quest's record crossing between two workers the same machine
//! made, over their own link, with nothing asked of that machine.
//!
//! The machine that made them says, to each, which of the others it
//! gave each quest and which of those write it, and a worker keeps
//! that word ([`super::Places::beside_given`]). By it alone, and so
//! while that machine can't be reached, a worker says the record of
//! a quest to a worker beside it that was given the quest, and takes
//! what a worker beside it that writes the quest changed. What is
//! said is what a worker given the quest only to read is sent, less
//! any file whose name says it holds a secret. What is taken is a
//! plain file of the record that a worker may write, never its
//! README, whose rules for a quest's end are the maker's alone,
//! never a deletion, and never a copy written apart from this
//! machine's own, which waits for the maker to settle as it does
//! today.
//!
//! Where the maker said nothing of the two and one carried a session
//! of the quest to the other on its own word, the record crosses by
//! what each keeps of that carry ([`super::own_word_record`]), as it
//! does here, and the README with it as a first copy.

use std::collections::{BTreeMap, BTreeSet};

use super::{Beside, Column, Exchange, Ledger, Made, README, Say, Shared, State, Stray};
use super::{WORKER_LARGEST, shared_of, too_long, worker_writes};

/// Whether `key` names a file of a quest's record that crosses
/// between two workers: one a worker given the quest to write may
/// write, at a path no longer than a worker may write, not the
/// quest's README, and none whose name, or a folder's above it, says
/// it holds a secret ([`crate::carry::secrets::names_a_secret`]):
/// no person gave the worker beside the quest by a word this
/// machine can read, so such a file crosses by their maker alone.
pub(super) fn record_beside(key: &str) -> bool {
    let fits = |shared: Shared| worker_writes(&shared) && !too_long(&shared.path);
    let secret = key.split('/').any(crate::carry::secrets::names_a_secret);
    key != README && !secret && shared_of(key).is_some_and(fits)
}

/// The Holds that says `files` of `quest`, or none where they are
/// none.
pub(super) fn some_held(quest: String, files: BTreeMap<String, State>) -> Option<Say> {
    (!files.is_empty()).then_some(Say::Holds { quest, files })
}

impl Exchange {
    /// Reads anew, at a whole look, which quests the machine that
    /// made this one said the worker beside it was given, each with
    /// whether it writes it, of the quests this machine shares. A
    /// word that can't be read is none, so no record crosses, which
    /// the log says once a link.
    pub(super) fn read_beside(&mut self) {
        if !self.sibling() {
            return;
        }
        let ledgers = self.places.ledgers();
        let shared = |id: &String| ledgers.shares_surely(id).unwrap_or(false);
        let direct = match self.places.beside_given(&self.other) {
            Ok(mut given) => {
                given.retain(|id, _| shared(id));
                given
            }
            Err(error) => {
                let first = |beside: &mut Beside| !std::mem::replace(&mut beside.unread, true);
                if self.beside.as_deref_mut().is_some_and(first) {
                    said!(
                        "{}, a worker as this machine is: this machine can't read what its \
                         maker said it was given, so no hypha's record crosses on this \
                         link until it can: {error}",
                        self.other
                    );
                }
                BTreeMap::new()
            }
        };
        if let Some(beside) = self.beside.as_mut() {
            beside.direct = direct;
        }
    }

    /// Hears again, at a look, what the other end, a worker beside
    /// this one, shares, where the marks moved since its shares were
    /// last heard: a quest it named is marked as taken from it for a
    /// carry or marked no longer, its record crosses on this link or
    /// does no more, or something is kept of a handover now taken
    /// ([`Self::keep_of_sibling`]). Its shares are heard as the marks
    /// stand now, then what was kept of each handover taken,
    /// returning what this end asks for of those. The mark is made
    /// on the word of the end that made this machine, which may come
    /// after the other end spoke, and that end says nothing twice.
    ///
    /// What was kept of a handover is heard only once its quest is
    /// taken for a carry and that end shares the handover. A quest
    /// whose record crosses on this link is among those marked
    /// before any carry of it, and what is heard of a handover this
    /// end doesn't share is let go: heard at a look that comes
    /// between that end's words and the mark, it would be lost, and
    /// no file of the handover would land while the link stands.
    ///
    /// While its mark stands, what was kept of a quest is never let
    /// go unheard: where its hearing fails, the quest is refused as
    /// one whose Holds can't be heard is, holding what was kept of
    /// it for the try the wait brings ([`Self::refuse_holding`]),
    /// and the rest are heard all the same. The marks read as heard
    /// then, so no look hears again before that try.
    pub(super) fn hear_marked_since(&mut self) -> Vec<Say> {
        let Some(beside) = &self.beside else {
            return Vec::new();
        };
        let Some((named, handed)) = &beside.shares else {
            return Vec::new();
        };
        // One refused whole on this link ([`Self::refuse_past`]) is
        // heard no more on it, however its mark stands.
        let carried = |id: &String| self.takes_carry(id) && !beside.past.contains(id);
        let marked: BTreeSet<String> = named
            .iter()
            .filter(|id| self.says_record_beside(id) || carried(id))
            .cloned()
            .collect();
        let taken = |id: &&String| handed.contains(*id) && self.takes_carry(id);
        let with_handover: BTreeSet<String> = marked.iter().filter(taken).cloned().collect();
        let kept = |id: &&String| carried(id) && beside.holds.contains_key(*id);
        let kept: Vec<String> = with_handover.iter().filter(kept).cloned().collect();
        let stands = marked == beside.taken && with_handover == beside.with_handover;
        if stands && kept.is_empty() {
            return Vec::new();
        }
        let shares = self.shares_of_sibling(false);
        let mut says = Vec::new();
        match self.answer(shares) {
            Ok(asked) => says.extend(asked),
            Err(error) => said!(
                "hearing again what {} shares, as its hyphae are marked for a carry \
                 now: {error}",
                self.other
            ),
        }
        for quest in kept {
            let files = |beside: &mut Beside| beside.holds.remove(&quest);
            let files = self.beside.as_deref_mut().and_then(files);
            let Some(files) = files.and_then(|files| self.names_within(&quest, files)) else {
                continue;
            };
            let holds = Say::Holds {
                quest: quest.clone(),
                files: files.clone(),
            };
            match self.answer(holds) {
                Ok(asked) => says.extend(asked),
                Err(error) => self.refuse_holding(&quest, &error, files),
            }
        }
        says
    }

    /// Whether this end says and sends quest `id`'s record to the
    /// worker beside it: the machine that made this one said that
    /// worker was given the quest, as last read
    /// ([`Self::read_beside`]); or, that machine having said nothing
    /// of the two, this one carried a session of the quest there on
    /// its own word ([`Self::says_record_on_its_word`]).
    pub(super) fn says_record_beside(&self, id: &str) -> bool {
        let given = |beside: &Beside| beside.direct.contains_key(id);
        self.beside.as_deref().is_some_and(given) || self.says_record_on_its_word(id)
    }

    /// Whether this end takes what the worker beside it says of
    /// quest `id`'s record: the machine that made this one said that
    /// worker writes the quest, as last read ([`Self::read_beside`]);
    /// or this machine holds the quest on that worker's own word
    /// ([`Self::takes_record_on_its_word`]).
    pub(super) fn takes_record_beside(&self, id: &str) -> bool {
        let writes = |beside: &Beside| beside.direct.get(id) == Some(&true);
        self.beside.as_deref().is_some_and(writes) || self.takes_record_on_its_word(id)
    }

    /// The quests whose record this end says to the worker beside it
    /// ([`Self::says_record_beside`]).
    pub(super) fn named_beside(&self) -> Vec<String> {
        let named = |beside: &Beside| beside.direct.keys().cloned().collect();
        self.beside.as_deref().map(named).unwrap_or_default()
    }

    /// Whether file `key` of quest `id` is one this end sends the
    /// worker beside it of the quest's record, its README among them
    /// where it goes on this machine's own word
    /// ([`Self::says_readme_on_its_word`]).
    pub(super) fn sends_beside(&self, id: &str, key: &str) -> bool {
        self.says_record_beside(id) && record_beside(key) || self.says_readme_on_its_word(id, key)
    }

    /// Whether file `key` of quest `id` is one this end asks of, and
    /// takes from, the worker beside it of the quest's record, its
    /// README among them as a first copy on that worker's own word
    /// ([`Self::asks_readme_on_its_word`]).
    pub(super) fn asks_beside(&self, id: &str, key: &str) -> bool {
        self.takes_record_beside(id) && record_beside(key) || self.asks_readme_on_its_word(id, key)
    }

    /// Takes out of `files`, what the worker beside this one says it
    /// holds of quest `id`, the files of the quest's record, and
    /// answers those this end hears as changes to take: each that
    /// crosses ([`record_beside`]) and stands, where that worker
    /// writes the quest, with what was kept of the quest under them
    /// ([`Exchange::record_taken`]). Where it doesn't and this end
    /// says the quest's record to it, what it holds is kept apart as
    /// a worker's word is, so this end knows what it read, and a
    /// file it changed itself is turned away, which the log says
    /// once a link for the quest. Of a quest whose record doesn't
    /// cross on this link either way, nothing of the record is
    /// heard, and what it said is kept for a mark made after
    /// ([`Exchange::keep_record`]).
    pub(super) fn record_heard(
        &mut self,
        id: &str,
        files: &mut BTreeMap<String, State>,
    ) -> BTreeMap<String, State> {
        let record = |key: &String| key.starts_with("record/");
        let (said, rest) = std::mem::take(files)
            .into_iter()
            .partition(|(key, _)| record(key));
        *files = rest;
        if self.takes_record_beside(id) {
            return self.record_taken(id, said);
        }
        if !self.says_record_beside(id) {
            self.keep_record(id, said);
            return BTreeMap::new();
        }
        // Its README is asked only of a quest this end takes from it.
        let stands = |(key, state): &(String, State)| state.hash.is_some() && record_beside(key);
        let said: BTreeMap<String, State> = said.into_iter().filter(stands).collect();
        if said.is_empty() {
            return BTreeMap::new();
        }
        let other = self.other.clone();
        let changed = match self.places.ledgers().read(id) {
            Ok(ledger) => said.iter().any(|(key, theirs)| {
                let ours = ledger.state_of(key);
                let own = theirs.version.count_of(&other);
                own > ours.version.count_of(&other) && ours.hash != theirs.hash
            }),
            Err(_) => false,
        };
        if changed {
            self.refuse_stray(Stray::Unwritten, id);
        }
        self.read_by_sibling(id, said);
        BTreeMap::new()
    }

    /// Whether a piece at `at`, or a whole file, of quest `id`'s
    /// record that the worker beside this one sent as `key`, to hold
    /// `len` bytes, is one this end stages or takes: only one it
    /// asked for, of no more than [`WORKER_LARGEST`] bytes, whose
    /// piece ends within the length its first piece on this link
    /// said. Any other is dropped, and said once a link for its
    /// quest.
    pub(super) fn record_sent(&mut self, id: &str, key: &str, piece: (u64, u64, u64)) -> bool {
        let (at, ends, len) = piece;
        let file = (id.to_owned(), key.to_owned());
        let asked = self.wanted.contains_key(&file) || self.unanswered.contains(&file);
        let begun = |beside: &Beside| beside.begun.get(&file).copied();
        let first = self.beside.as_deref().and_then(begun).filter(|_| at > 0);
        let fits = ends <= len && first.is_none_or(|first| first == len);
        if !(asked && fits && len <= WORKER_LARGEST) {
            self.refuse_stray(Stray::Record, id);
            return false;
        }
        if let Some(beside) = self.beside.as_mut() {
            beside.begun.insert(file, len);
        }
        true
    }

    /// Whether a file of quest `id`'s record that the worker beside
    /// this one sent, `key` holding `body`, may be written here: one
    /// this end takes of it ([`Self::asks_beside`]) that is no
    /// deletion, and no README that says nothing a look reads
    /// ([`Self::readme_lands`]). A file of a handover is judged where
    /// it is heard.
    pub(super) fn beside_writes(&self, id: &str, key: &str, body: Option<&[u8]>) -> bool {
        let lands = |body: &[u8]| self.asks_beside(id, key) && self.readme_lands(id, key, body);
        !key.starts_with("record/") || body.is_some_and(lands)
    }

    /// Whether file `key` of quest `id`, as this machine's ledger
    /// `ledger` holds it, is held back from the machine that made
    /// this one: a text a worker beside this one wrote and this end
    /// took from it, which that machine hasn't said it holds. Said
    /// on before then, it would be asked for as this machine's own
    /// writing and judged against what this machine last said it
    /// held, and laid beside the maker's copy. It is the very state a
    /// worker beside said it holds, under another hash than the
    /// maker last said, with no change of this machine's own past
    /// what the maker knows of it. The maker's word of the same text
    /// lets it go, and it is said at the next look
    /// ([`Self::let_go`]).
    pub(super) fn relayed(&self, ledger: &Ledger, key: &str) -> bool {
        let ours = ledger.state_of(key);
        let said = ledger.theirs.get(&self.other);
        let maker = said.and_then(|said| said.get(key));
        let own = |state: &State| state.version.count_of(&self.machine);
        let beside = |read: &Column<State>| read.get(key) == Some(&ours);
        ours.hash.is_some()
            && maker.is_none_or(|maker| maker.hash != ours.hash)
            && own(&ours) <= maker.map_or(0, own)
            && ledger.read.values().any(beside)
    }

    /// The files of `said`, what the other end says it holds of a
    /// quest, that this end holds back from it as `ledger` stands
    /// ([`Self::relayed`]): none unless that end made this machine,
    /// since a file is held back from that machine alone.
    pub(super) fn holds_back(
        &self,
        ledger: &Ledger,
        said: &BTreeMap<String, State>,
    ) -> Vec<String> {
        let made = self.made == Made::ByTheOther && !ledger.read.is_empty();
        let back = |key: &&String| made && self.relayed(ledger, key);
        said.keys().filter(back).cloned().collect()
    }

    /// Those of `back`, the files this end held back from the
    /// machine that made it ([`Self::holds_back`]), that it holds
    /// back no longer now `ledger` holds that machine's word of
    /// them: it named the text this end took from the worker beside
    /// it. Where that worker said on the version that machine made
    /// of the text before its own word came, the word changes no
    /// file here and raises no version, so no look finds the file to
    /// say, and the machine that made this one reads it as lacking
    /// the file for as long as their link stands, unless each is
    /// kept for the next look to say.
    pub(super) fn let_go(&self, ledger: &Ledger, back: Vec<String>) -> Vec<String> {
        let free = |key: &String| !self.relayed(ledger, key);
        back.into_iter().filter(free).collect()
    }
}
