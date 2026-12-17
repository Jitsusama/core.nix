//! A file of a quest's record that a worker given the quest to
//! write says it holds deleted: taken away here where the removal
//! was the quest's own session's, of a file only workers wrote.
//!
//! A session on a worker removes what it wrote, and this end's
//! copy, left standing, would be laid on whichever machine the
//! session is carried to next: the record would undo the removal,
//! and show again what was taken out. So the removal is taken, but only
//! where nothing can be lost that this end or another of the
//! person's machines wrote, and only at the word of a machine a
//! session of the quest lives on, since what takes a file away
//! elsewhere is no work on the quest, as a disk guard's sweep
//! isn't. The removal follows the session and not the machine: the
//! ledger tells a file only workers changed by the file
//! ([`super::Ledger::only_workers_changed`]), whichever worker
//! wrote it. The copy is kept first, in mycelium's own folder of
//! what went at another machine's word, and where it lies is said.

use std::collections::BTreeMap;
use std::io;

use super::{
    DELETED_UNDER, Deleted, Entry, Exchange, Held, Ledger, Quest, README, Say, Shared, Sight,
    State, crosses, shared_of, worker_writes, write_counted,
};

/// A file a worker says it holds deleted, as it is judged: its key,
/// what it is of the quest, and what the worker says of it.
type Removed<'a> = (&'a String, Shared, &'a State);

impl Exchange {
    /// Hears what the other end, a worker given quest `id` to write,
    /// says it holds in `files`: its writing is asked for
    /// ([`Self::written_by_worker`]) and what it removed is taken
    /// away here or left ([`Self::removed_by_worker`]), and it
    /// answers what this end says back.
    pub(super) fn heard_of_writer(
        &mut self,
        id: &str,
        files: &BTreeMap<String, State>,
    ) -> Vec<Say> {
        // Its writing taken back again, it is told of anew.
        self.told_anew(id);
        let mut says = self.written_by_worker(id, files);
        says.extend(self.removed_by_worker(id, files));
        says
    }

    /// Takes away here each file of quest `id`'s record that the
    /// other end, a worker given the quest to write, says in `files`
    /// it holds deleted, where its removal is one to take
    /// ([`Self::takes_removal`]), and answers the deletions to say
    /// back, each at the state this end now holds it deleted at,
    /// newer than the worker's. A file whose removal is not taken
    /// stays, which the log says once a link a quest, naming the
    /// first. A deletion this end's version has seen already, as
    /// one taken before a file was written again, is behind and
    /// says nothing; nor does one of a quest whose record waits for
    /// a lasting machine's copy, or whose ledger can't be held.
    fn removed_by_worker(&mut self, id: &str, files: &BTreeMap<String, State>) -> Vec<Say> {
        if files.values().all(|theirs| theirs.hash.is_some()) {
            return Vec::new();
        }
        let Ok(Some(looked)) = self.places.ledgers().hold_shared_to_look(id) else {
            return Vec::new();
        };
        if looked.ledger.aside || self.waits_readme(id) {
            return Vec::new();
        }
        let mut taken = Vec::new();
        let mut stays = None;
        for (key, theirs) in files.iter().filter(|(_, theirs)| theirs.hash.is_none()) {
            let record = |shared: &Shared| crosses(shared) && worker_writes(shared);
            let Some(shared) = shared_of(key).filter(record) else {
                continue;
            };
            let ours = looked.ledger.state_of(key);
            let behind = ours.version.holds(&theirs.version.of(&self.other));
            if ours.hash.is_none() || behind {
                continue;
            }
            if self.takes_removal(id, key, &looked.ledger) {
                taken.push((key, shared, theirs));
            } else {
                stays = stays.or(Some(key));
            }
        }
        if let Some(key) = stays {
            self.says_stays(id, key);
        }
        if taken.is_empty() {
            return Vec::new();
        }
        let mut held = looked.to_change();
        let back = self.removes(id, &mut held, taken);
        if back.is_empty() {
            return Vec::new();
        }
        vec![Say::Holds {
            quest: id.to_owned(),
            files: back,
        }]
    }

    /// Whether the removal of file `key` of quest `id`'s record,
    /// held here, by the other end, a worker given the quest to
    /// write, is taken: where a session of the quest lives on that
    /// worker's machine ([`Self::living_there`]), so the removal is
    /// the session's and no sweep's; where only workers ever changed
    /// the file, by `ledger` ([`Ledger::only_workers_changed`]), so
    /// nothing this machine or another of the person's wrote goes;
    /// and where the copy this machine holds is the one the worker
    /// last held ([`Ledger::built_on`]), so nothing written since
    /// goes unread. Never the README, which says whether the quest
    /// lives.
    fn takes_removal(&self, id: &str, key: &str, ledger: &Ledger) -> bool {
        let ours = ledger.state_of(key).hash;
        key != README
            && self.living_there.contains(id)
            && ledger.only_workers_changed(key, &self.machine)
            && ledger.built_on(&self.other, key) == ours.as_deref()
    }

    /// Takes away here each of `taken`, files of quest `id`'s record
    /// whose removal by the other end is taken, under the quest's
    /// lock, each kept first under mycelium's folder of what went at
    /// another machine's word, and answers the state `held` holds
    /// each deleted at once kept: this end's version joined with the
    /// worker's own count and changed here once more, so it is newer
    /// than the worker's and than every copy another machine holds.
    /// One changed here since it was looked at stays, to be said as
    /// it now stands, and one that can't be kept first stays and is
    /// said. The worker holds this end's copy of none of them from
    /// then on, so what it writes at one's name is a file written
    /// anew. The log says what went and where it is kept, and what
    /// is kept of the quest is held to its size.
    fn removes(
        &mut self,
        id: &str,
        held: &mut Held,
        taken: Vec<Removed<'_>>,
    ) -> BTreeMap<String, State> {
        let quest = self.quest(id, &held.ledger);
        let mut gone = Deleted::default();
        let mut back = BTreeMap::new();
        let mut moved = false;
        for (key, shared, theirs) in taken {
            match self.removes_one((id, key), (&quest, &shared), held, &mut gone) {
                Ok(Sight::Changed) => {
                    moved = true;
                    continue;
                }
                Ok(sight) => moved |= sight.is_new(),
                Err(error) => {
                    self.says_unkept(id, key, &error);
                    continue;
                }
            }
            let ours = held.ledger.state_of(key);
            let entry = Entry {
                hash: None,
                version: self.joined(&ours, theirs),
                seen: None,
            };
            held.ledger.enter(key.clone(), entry);
            held.ledger.holds_none_of(&self.other, key);
            self.settle_over(id, key, &theirs.version);
            back.insert(key.clone(), held.ledger.state_of(key));
        }
        self.says_removed(id, &gone);
        if (moved || !back.is_empty())
            && let Err(error) = held.keep()
        {
            said!(
                "what {}, a worker, removed of {}'s record can't be kept as gone here: {error}",
                self.other,
                crate::declared::controls_escaped(id),
            );
        }
        back
    }

    /// Takes file `key` of quest `id` away here, kept first, counted
    /// into `gone`, unless a look at it under the quest's lock finds
    /// it changed since the look its removal was judged against
    /// ([`Self::looks_locked`]): it answers that look's sight, and
    /// the file went unless it is [`Sight::Changed`].
    fn removes_one(
        &mut self,
        (id, key): (&str, &str),
        (quest, shared): (&Quest, &Shared),
        held: &mut Held,
        gone: &mut Deleted,
    ) -> io::Result<Sight> {
        let (_locked, sight) = self.looks_locked((id, key), held, (quest, shared))?;
        if sight != Sight::Changed {
            let root = self.places.state.join("before-share");
            let keeps = (true, root.as_path(), self.mover.as_ref());
            write_counted(((id, key), (quest, shared)), (None, None), keeps, gone)?;
        }
        Ok(sight)
    }

    /// Says in the log what of quest `id`'s record went here because
    /// the other end removed it, and nothing where none did: one
    /// line for them all, with the folders they went from, each
    /// quoted since they are that end's words, [`DELETED_UNDER`]
    /// named and the rest counted, and where they are kept. Then
    /// holds what is kept of the quest to its size
    /// ([`Deleted::hold_kept`]).
    fn says_removed(&self, id: &str, gone: &Deleted) {
        if gone.files == 0 {
            return;
        }
        let (files, them, each) = match gone.files {
            1 => ("file", "it", "it is"),
            _ => ("files", "them", "each is"),
        };
        let named: Vec<String> = (gone.under.iter().take(DELETED_UNDER))
            .map(|folder| format!("{folder:?}"))
            .collect();
        let more = match gone.under.len() - named.len() {
            0 => String::new(),
            more => format!(" and {more} more"),
        };
        let kept = gone.aside.as_deref();
        let kept = kept.map_or_else(String::new, |aside| aside.display().to_string());
        said!(
            "removed {} {files} of {id} here, under {}{more}, as {}, {}, removed {them} where \
             a session of the hypha lives and only workers given the hypha ever changed \
             {them}; {each} kept under {kept}",
            gone.files,
            named.join(", "),
            self.other,
            self.given_how(id),
        );
        gone.hold_kept(id);
    }

    /// Says in the log, once on this link of quest `id`, that its
    /// file `key` stays here though the other end removed it, with
    /// what a removal taken is held to.
    fn says_stays(&mut self, id: &str, key: &str) {
        if !self.cut_said.stayed.insert(id.to_owned()) {
            return;
        }
        said!(
            "left {} of {} here though {}, {}, removed it there: a worker's removal is taken \
             only of a file of the record, its README apart, that only workers given the \
             hypha ever changed, removed as this machine holds it, where a session of the \
             hypha lives; said once on this link of this hypha",
            crate::declared::controls_escaped(key),
            crate::declared::controls_escaped(id),
            self.other,
            self.given_how(id),
        );
    }

    /// Says in the log that file `key` of quest `id` stays here
    /// though the other end removed it, since `error` kept it from
    /// being kept first, or from being looked at.
    fn says_unkept(&self, id: &str, key: &str, error: &io::Error) {
        said!(
            "left {} of {} here though {}, {}, removed it there, as it couldn't be kept \
             first: {error}",
            crate::declared::controls_escaped(key),
            crate::declared::controls_escaped(id),
            self.other,
            self.given_how(id),
        );
    }
}
