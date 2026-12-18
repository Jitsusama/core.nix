//! A file of the record named for another machine that stands on
//! this machine's disk other than the ledger holds it: no change of
//! this machine's, and bytes it lacks.
//!
//! Each machine's sessions write files named for that machine under
//! a record's attachments, a day of its journey among them, and the
//! sessions of no other machine write one. So where a look finds
//! such a file other than its entry, no change was made here. A
//! machine stopped dead as it lays a copy it took comes back with
//! the name holding none of the copy's bytes, some of them, or all
//! of them under the entry of the copy before. Said as this
//! machine's change, an empty file is newer than its writer's own
//! on every machine, and a newer copy stands apart from what its
//! writer writes next. So the look enters nothing: the entry stands
//! as it was held, and nothing is said of the file.
//!
//! The bytes held are lacked here, and come as any file's do: a
//! copy another end says it holds under the very hash held is
//! taken, where one held whole is kept, and a newer copy is taken
//! as ever. An ask for the file is answered with no body. What
//! stands on the disk is left as it is until a copy is laid over
//! it, and stays so while no end linked to this machine holds the
//! file.
//!
//! Whose a file is is the ledger's to say with the name. The name
//! ends, before its type, in `-from-` and a machine's name, and the
//! entry counts a change of that machine's. A machine whose
//! sessions name their files otherwise than its node is named
//! counts its own changes under its node's name alone, so no file
//! of its own is read as another's.
//!
//! Left as any file is: one whose size and time stand as the ledger
//! holds them is hashed by no look; one the ledger holds nothing of
//! is entered as a new file; and one found gone is said deleted.
//! What a hand writes into another machine's file here is said to
//! no machine, and leaves the record as that machine's copy is laid
//! over it: the exchange keeps it first, in this machine's own
//! folder ([`Ledger::stands_unheld`]).

use super::super::settle::{Settled, State, settle};
use super::super::tree::{Quest, Shared};
use super::super::version::{Standing, Version};
use super::{Entry, Ledger, Seen, key_of};

/// Where the files named for the machine that writes them lie.
const ATTACHMENTS: &str = "record/attachments/";

/// What parts the rest of such a file's name from its machine's.
const FROM: &str = "-from-";

/// Whether the file keyed `key`, held at `version`, is another
/// machine's than `machine`, this one: an attachment of the record
/// whose name, less its type, ends in [`FROM`] and the name of a
/// machine that `version` counts a change of. A name that only ends
/// as that machine's does names another.
fn of_another(key: &str, version: &Version, machine: &str) -> bool {
    let Some(path) = key.strip_prefix(ATTACHMENTS) else {
        return false;
    };
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let names = |maker: &str| {
        let rest = stem.strip_suffix(maker);
        !maker.is_empty() && rest.is_some_and(|rest| rest.ends_with(FROM))
    };
    let mut makers = version.machines();
    makers.any(|maker| maker != machine && names(maker))
}

impl Entry {
    /// Whether a look that finds the file keyed `key` holding `hash`,
    /// at the size and time `seen`, leaves this entry as it is: one
    /// that holds the file so, and one of another machine's than
    /// `machine` that holds it otherwise, which no change made here
    /// left so.
    pub(super) fn stands_at(
        &self,
        key: &str,
        (hash, seen): (&str, Option<Seen>),
        machine: &str,
    ) -> bool {
        if self.hash.as_deref() == Some(hash) {
            self.seen == seen
        } else {
            of_another(key, &self.version, machine)
        }
    }
}

impl Ledger {
    /// Whether `machine`, this one, lacks the bytes it holds file
    /// `shared` of `quest` under: another machine's file, standing
    /// on the disk under another hash than the one held. One whose
    /// size and time stand as they were held is taken to hold what
    /// it held, as a look takes it, and one gone or unread is not
    /// lacked: the look says the first deleted and passes the
    /// second over.
    #[must_use]
    pub fn lacks(&self, (quest, shared): (&Quest, &Shared), machine: &str) -> bool {
        let key = key_of(shared);
        let held = self.files.get(&key).and_then(|entry| {
            let hash = entry.hash.as_deref()?;
            of_another(&key, &entry.version, machine).then_some((hash, entry.seen))
        });
        let Some((hash, seen)) = held else {
            return false;
        };
        let now = quest.seen_of(shared).ok().flatten();
        let moved = now.is_some() && now != seen;
        let read = || quest.content_of(shared).ok().map(|found| found.hash);
        moved && read().is_some_and(|found| found != hash)
    }

    /// Whether what stands on the disk as file `shared` of `quest`
    /// is in no ledger: another machine's file than `machine`, this
    /// one, standing other than it is held ([`Self::lacks`]), or
    /// standing where it is held deleted. A copy laid over it, and
    /// a deletion taken of it, takes away bytes that nothing here
    /// has said to any machine.
    #[must_use]
    pub fn stands_unheld(&self, of: (&Quest, &Shared), machine: &str) -> bool {
        let key = key_of(of.1);
        let gone =
            |entry: &Entry| entry.hash.is_none() && of_another(&key, &entry.version, machine);
        let stands = || of.0.seen_of(of.1).ok().flatten().is_some();
        self.lacks(of, machine) || (self.files.get(&key).is_some_and(gone) && stands())
    }

    /// Whether this end holds file `shared` of `quest` under the
    /// hash the other end says in `theirs`, bytes and all: a copy
    /// it has nothing to ask a worker for. One whose bytes are
    /// lacked here ([`Self::lacks`]) is held so by the ledger alone.
    #[must_use]
    pub fn holds_whole(&self, of: (&Quest, &Shared), theirs: &State, machine: &str) -> bool {
        self.state_of(&key_of(of.1)).hash == theirs.hash && !self.lacks(of, machine)
    }

    /// How this end's version of file `shared` of `quest` stands
    /// against the one a worker says in `theirs`: older where theirs
    /// is the copy held here whose bytes are lacked ([`Self::lacks`]),
    /// which is asked of the worker as a change of its own is, and
    /// never passed over as a copy of this end's the worker is only
    /// behind.
    #[must_use]
    pub fn stands_to(&self, of: (&Quest, &Shared), theirs: &State, machine: &str) -> Standing {
        let ours = self.state_of(&key_of(of.1));
        if ours.hash.is_some() && ours.hash == theirs.hash && self.lacks(of, machine) {
            Standing::Older
        } else {
            ours.version.against(&theirs.version)
        }
    }

    /// `settled`, how this end's file `shared` of `quest`, `ours`,
    /// settles against the other end's `theirs`, but taken where it
    /// would be kept as the copy held and its bytes are lacked here
    /// ([`Self::lacks`]): the other end holds them.
    #[must_use]
    pub fn taking_lacked(
        &self,
        of: (&Quest, &Shared),
        (ours, theirs): (&State, &State),
        machine: &str,
        settled: Settled,
    ) -> Settled {
        let alike = ours.hash.is_some() && ours.hash == theirs.hash;
        if settled == Settled::Keep && alike && self.lacks(of, machine) {
            Settled::Take
        } else {
            settled
        }
    }

    /// How this end's file `shared` of `quest`, as it holds it,
    /// settles against the other end's `theirs`, as [`settle`] says,
    /// but for a copy of bytes lacked here ([`Self::taking_lacked`]).
    #[must_use]
    pub fn settles(&self, of: (&Quest, &Shared), theirs: &State, machine: &str) -> Settled {
        let ours = self.state_of(&key_of(of.1));
        let settled = settle(of.1, &ours, theirs);
        self.taking_lacked(of, (&ours, theirs), machine, settled)
    }

    /// The entry of file `shared` of `quest` where `machine`, this
    /// one, has the file to send as it holds it: none of one it
    /// holds no longer, nor of one whose bytes it lacks
    /// ([`Self::lacks`]).
    #[must_use]
    pub fn sendable(&self, of: (&Quest, &Shared), machine: &str) -> Option<&Entry> {
        let entry = self.files.get(&key_of(of.1))?;
        (!self.lacks(of, machine)).then_some(entry)
    }

    /// The state file `key` was last held at whole: its entry's, or
    /// the one kept of a file held no longer ([`Self::away`]). An ask
    /// for a file this end can't send ([`Self::sendable`]) is answered
    /// under it with no body, so the ask gives its turn up at once and
    /// waits out no time.
    #[must_use]
    pub fn last_held(&self, key: &str) -> Option<State> {
        let entry = self.files.get(key).map(Entry::state);
        entry.or_else(|| self.away.get(key).cloned())
    }
}
