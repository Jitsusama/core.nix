//! What a worker given a quest says it holds of this machine's
//! copies, as the quest's ledger keeps it: which copy its next
//! write is built on, and which it holds cut to nothing; and which
//! files of the record only workers ever changed.
//!
//! A file's version counts each machine's changes, and this machine
//! adds one to its own count both as it changes a file and as it
//! takes a worker's copy of one, so the version alone can't tell a
//! file this machine wrote from one it only took. A file held at
//! this machine's count of one beside a worker's was made on that
//! worker and taken once. Past that the ledger keeps, by file, the
//! count each taking of a worker's copy left ([`Ledger::by_workers`]),
//! entered only where the file was only workers' before it: a file
//! held at that very count has not been changed here since. It is
//! kept by file and by no machine, so it follows a session carried
//! from one worker to another.
//!
//! A session carried from one worker to another takes the record
//! with it over the two workers' own link, so the worker it lands on
//! holds copies this machine never sent it and never heard it hold.
//! What it writes on one of those is read as written on this
//! machine's copy all the same ([`Ledger::written_on`]), by the
//! file and its counts, where the file is only workers' writing.

use std::collections::BTreeMap;

use super::super::settle::State;
use super::super::tree::content;
use super::Ledger;
use super::stretches::Stretches;

/// What a machine holds of a quest's files, by key.
type Files = BTreeMap<String, State>;

impl Ledger {
    /// Enters what `worker`, given the quest to read, said it holds of
    /// `files`, answering whether that changed what the ledger holds of
    /// it. Only a file it holds as this machine holds it, by its content's
    /// hash, is kept, and kept as this machine's own state: the worker
    /// names nothing this machine doesn't hold, and chooses nothing of
    /// what is written. Any other file it names is dropped, so what is
    /// kept of a worker is bounded by what this machine holds, while the
    /// worker itself is kept holding what is left, even nothing.
    ///
    /// A file it says it holds empty, where this machine holds another
    /// copy and the worker last held that very copy, is kept as one it
    /// cut to nothing ([`Ledger::cut_by`]), until it says the file
    /// under another hash: bounded as the rest, by this machine's own
    /// files.
    ///
    /// A worker says so once a file as it takes a quest, and each of
    /// its columns holds every file of the quest by then, so a column
    /// is taken to change only where the word changes it: one it
    /// leaves as it was is neither copied nor compared.
    pub fn read_by(&mut self, worker: &str, files: Files) -> bool {
        let nothing = content(b"").hash;
        let mut changed = !self.read.contains_key(worker);
        if changed {
            self.read.insert(worker.to_owned(), Files::new());
        }
        for (key, state) in files {
            changed |= self.sent_behind(worker, &key, &state);
            let ours = self.files.get(&key);
            let ours = ours.and_then(|ours| Some((ours.hash.clone()?, ours.state())));
            match ours {
                Some((hash, ours)) if Some(&hash) == state.hash.as_ref() => {
                    if self.built_on(worker, &key) != Some(hash.as_str()) {
                        self.held_by.hold(worker, key.clone(), hash);
                    }
                    changed |= self.uncut(worker, &key);
                    if self.read.get(worker).and_then(|read| read.get(&key)) != Some(&ours) {
                        self.read.hold(worker, key, ours);
                        changed = true;
                    }
                }
                ours => {
                    let cut = ours.map(|(hash, _)| hash).filter(|ours| {
                        state.hash.as_ref() == Some(&nothing)
                            && self.built_on(worker, &key) == Some(ours.as_str())
                    });
                    changed |= match cut {
                        Some(ours) => self.cut_from_copy(worker, &key, ours),
                        None => self.uncut(worker, &key),
                    };
                    let read = self.read.get(worker);
                    if read.is_some_and(|read| read.contains_key(&key)) {
                        self.read.entry(worker.to_owned()).or_default().remove(&key);
                        changed = true;
                    }
                }
            }
        }
        if self.cut_by.values().any(Stretches::is_empty) {
            self.cut_by.retain(|_, cut| !cut.is_empty());
        }
        changed
    }

    /// Lets go the copies of file `key` sent `worker` before the one
    /// it names in `state`, answering whether any went: a copy sent
    /// it before the one it names is behind what it holds now, so one
    /// it names after is its own writing.
    fn sent_behind(&mut self, worker: &str, key: &str, state: &State) -> bool {
        let sent = self.sent.get(worker).and_then(|sent| sent.get(key));
        let named = |hash: &String| Some(hash) == state.hash.as_ref();
        let Some(held @ 1..) = sent.and_then(|sent| sent.iter().position(named)) else {
            return false;
        };
        if let Some(sent) = self.sent.get_mut(worker).and_then(|sent| sent.get_mut(key)) {
            sent.drain(..held);
        }
        true
    }

    /// Keeps `worker` as holding file `key` cut to nothing from the
    /// copy of this machine's that hashes to `ours`, answering
    /// whether it wasn't kept so.
    fn cut_from_copy(&mut self, worker: &str, key: &str, ours: String) -> bool {
        if self.cut_from(worker, key) == Some(ours.as_str()) {
            return false;
        }
        let cut_by = self.cut_by.entry(worker.to_owned()).or_default();
        cut_by.insert(key.to_owned(), ours);
        true
    }

    /// Keeps `worker` as holding file `key` cut to nothing no longer,
    /// answering whether it was kept so.
    fn uncut(&mut self, worker: &str, key: &str) -> bool {
        let cut = self.cut_from(worker, key).is_some();
        if cut {
            self.cut_by
                .entry(worker.to_owned())
                .or_default()
                .remove(key);
        }
        cut
    }

    /// The hash of the copy of this machine's that `worker` cut file
    /// `key` to nothing from, where it holds it so
    /// ([`Ledger::cut_by`]).
    #[must_use]
    pub fn cut_from(&self, worker: &str, key: &str) -> Option<&str> {
        let cut = self.cut_by.get(worker)?;
        cut.get(key).map(String::as_str)
    }

    /// Whether `worker` holds file `key` cut to nothing from a copy
    /// of this machine's ([`Ledger::cut_by`]).
    #[must_use]
    pub fn holds_cut(&self, worker: &str, key: &str) -> bool {
        let cut = self.cut_by.get(worker);
        cut.is_some_and(|cut| cut.contains_key(key))
    }

    /// The hash of this machine's copy of file `key` that `worker` last
    /// said it held ([`Self::read_by`]), which is what a write it sends
    /// next was built on: none where it never held one of this machine's.
    #[must_use]
    pub fn built_on(&self, worker: &str, key: &str) -> Option<&str> {
        self.held_by.get(worker)?.get(key).map(String::as_str)
    }

    /// Whether `theirs`, the copy of file `key` that `worker` sends,
    /// was written on `ours`, this machine's copy as it stands. One
    /// written on the copy that worker last said it held is
    /// ([`Self::built_on`]), and one of a file held by neither. So is
    /// one of a file this machine keeps no copy of as held by that
    /// worker, which came to it with the quest's session from the
    /// worker it left, where three things hold. Only workers ever
    /// changed the file on `machine`, this one
    /// ([`Self::only_workers_changed`]), so nothing this machine or
    /// another of the person's wrote is written over. `theirs` counts
    /// each worker's changes that `ours` counts, so it is no copy from
    /// before a change taken here. And it counts a change of
    /// `worker`'s own that `ours` doesn't, so it is that worker's
    /// writing and no other's copy passed on. What the worker says of
    /// its version only narrows this: whatever it says, no copy is
    /// taken of a file that this machine's own record doesn't hold as
    /// workers' writing alone.
    #[must_use]
    pub fn written_on(
        &self,
        worker: &str,
        key: &str,
        (ours, theirs): (&State, &State),
        machine: &str,
    ) -> bool {
        let held = self.built_on(worker, key);
        if ours.hash.as_deref() == held {
            return true;
        }
        let count = |name: &str| (ours.version.count_of(name), theirs.version.count_of(name));
        let seen = |name: &str| name == machine || count(name).0 <= count(name).1;
        held.is_none()
            && theirs.hash.is_some()
            && self.only_workers_changed(key, machine)
            && ours.version.machines().all(seen)
            && count(worker).0 < count(worker).1
    }

    /// Whether every change `machine`, this one, entered of file `key`
    /// of the record was a worker's copy taken whole: its version
    /// names a machine beside this one, each of them a worker that
    /// wrote the file here ([`Self::written`]), so no other of the
    /// person's machines changed it; and this machine's own count of
    /// it is one, the taking of a file made there, or the count the
    /// last such taking left ([`Self::by_workers`]). A file this
    /// machine made or changed, one another machine sharing the quest
    /// changed, and one held here no longer are none.
    #[must_use]
    pub fn only_workers_changed(&self, key: &str, machine: &str) -> bool {
        let held = self.files.get(key).filter(|entry| entry.hash.is_some());
        let (Some(entry), Some(path)) = (held, key.strip_prefix("record/")) else {
            return false;
        };
        let wrote = |worker: &str| {
            let written = self.written.get(worker);
            written.is_some_and(|written| written.contains_key(path))
        };
        let others = entry.version.machines().filter(|name| *name != machine);
        let mut others = others.peekable();
        let own = entry.version.count_of(machine);
        others.peek().is_some()
            && others.all(wrote)
            && (own == 1 || self.by_workers.get(key) == Some(&own))
    }

    /// Keeps whether file `key` of the record is still only workers'
    /// writing once the copy of a worker given the quest to write,
    /// just written over it here, is entered: where it was so before
    /// ([`Self::only_workers_changed`]), or this machine held no copy
    /// for it to be written over, by the count of `machine`'s, this
    /// one's, that the taking leaves, one past the count it is held
    /// at now; and otherwise by nothing, since a worker's copy over
    /// a file this machine or another changed makes the file no
    /// worker's own. A count of one is told by the version alone.
    pub fn taken_of_a_worker(&mut self, key: &str, machine: &str) {
        let before = self.state_of(key);
        let own = before.hash.is_none() || self.only_workers_changed(key, machine);
        let left = before.version.count_of(machine) + 1;
        if own && left > 1 {
            self.by_workers.insert(key.to_owned(), left);
        } else if self.by_workers.contains_key(key) {
            self.by_workers.remove(key);
        }
    }

    /// Keeps that `worker` holds none of this machine's copies of
    /// file `key`, which went here as that worker removed it: what it
    /// writes at that name next is built on no copy
    /// ([`Self::built_on`]), so it is a file written anew, and the
    /// file gone is no worker's writing to keep a count of.
    pub fn holds_none_of(&mut self, worker: &str, key: &str) {
        if self.built_on(worker, key).is_some()
            && let Some(held) = self.held_by.get_mut(worker)
        {
            held.remove(key);
        }
        if self.by_workers.contains_key(key) {
            self.by_workers.remove(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::version::Version;
    use super::super::Entry;
    use super::*;

    /// A plan skiff's session wrote, as osprey's ledger names it.
    const KEY: &str = "record/plans/PLAN-20261013-LANDED.md";

    /// A copy holding `text` that each of `machines` changed once
    /// for each time it is named.
    fn copy(text: &str, machines: &[&str]) -> State {
        let changed = |version: Version, machine: &&str| version.changed_on(machine);
        State {
            hash: Some(content(text.as_bytes()).hash),
            version: machines.iter().fold(Version::default(), changed),
        }
    }

    /// Has `ledger` hold [`KEY`] as `ours`.
    fn holds(ledger: &mut Ledger, ours: &State) {
        let entry = Entry {
            hash: ours.hash.clone(),
            version: ours.version.clone(),
            ..Entry::default()
        };
        ledger.files.insert(KEY.to_owned(), entry);
    }

    /// Osprey's ledger of a quest skiff began, with the copy of
    /// [`KEY`] it holds: skiff's, taken once, which osprey heard
    /// skiff hold.
    fn taken_from_skiff() -> (Ledger, State) {
        let ours = copy("a draft\n", &["osprey", "skiff"]);
        let mut ledger = Ledger::default();
        holds(&mut ledger, &ours);
        let path = KEY.trim_start_matches("record/").to_owned();
        ledger.written.hold("skiff", path, 8);
        ledger.read_by("skiff", BTreeMap::from([(KEY.to_owned(), ours.clone())]));
        (ledger, ours)
    }

    /// Whether `ledger`, osprey's, reads `theirs`, which `worker`
    /// sends, as written on `ours`.
    fn written_on(ledger: &Ledger, worker: &str, ours: &State, theirs: &State) -> bool {
        ledger.written_on(worker, KEY, (ours, theirs), "osprey")
    }

    // Tern holds the copy skiff's session came with, which osprey
    // never heard it hold, and rewrote it.
    #[test]
    fn a_copy_written_on_one_that_came_with_a_session_is_written_on_this_machines() {
        let (ledger, ours) = taken_from_skiff();
        let theirs = copy("rewritten\n", &["osprey", "skiff", "tern"]);
        assert!(
            written_on(&ledger, "tern", &ours, &theirs),
            "wanted tern's copy, which counts all osprey's does and tern's own change, \
             read as written on osprey's"
        );
        assert!(
            written_on(&ledger, "skiff", &ours, &theirs),
            "and one from skiff, which osprey heard hold its copy, as any built on it"
        );
    }

    #[test]
    fn a_copy_that_counts_no_change_of_its_workers_own_is_written_apart() {
        let (ledger, ours) = taken_from_skiff();
        let passed_on = State {
            hash: Some(content(b"rewritten\n").hash),
            ..ours.clone()
        };
        assert!(
            !written_on(&ledger, "tern", &ours, &passed_on),
            "wanted a copy under a version tern changed nothing of read as no writing of tern's"
        );
    }

    #[test]
    fn a_copy_from_before_a_change_taken_here_is_written_apart() {
        let (mut ledger, _) = taken_from_skiff();
        let ours = copy("a second draft\n", &["osprey", "osprey", "skiff", "skiff"]);
        holds(&mut ledger, &ours);
        ledger.by_workers.insert(KEY.to_owned(), 2);
        assert!(
            ledger.only_workers_changed(KEY, "osprey"),
            "the control: the file is workers' writing alone"
        );
        let theirs = copy("rewritten\n", &["osprey", "skiff", "tern"]);
        assert!(
            !written_on(&ledger, "tern", &ours, &theirs),
            "wanted a copy that counts one change of skiff's, where osprey took two, read \
             as written apart"
        );
    }

    #[test]
    fn a_copy_of_a_file_this_machine_changed_is_written_apart() {
        let (mut ledger, _) = taken_from_skiff();
        let ours = copy("what osprey wrote\n", &["osprey", "osprey", "skiff"]);
        holds(&mut ledger, &ours);
        let theirs = copy("rewritten\n", &["osprey", "osprey", "skiff", "tern"]);
        assert!(
            !written_on(&ledger, "tern", &ours, &theirs),
            "wanted a copy read as written apart from a file osprey changed itself, \
             whatever version it comes under"
        );
    }

    // Osprey heard tern hold its first copy, so tern's writing is
    // judged by that copy, whatever version it says.
    #[test]
    fn a_copy_from_a_worker_heard_to_hold_an_earlier_one_is_written_apart() {
        let (mut ledger, first) = taken_from_skiff();
        ledger.read_by("tern", BTreeMap::from([(KEY.to_owned(), first)]));
        let ours = copy("a second draft\n", &["osprey", "osprey", "skiff", "skiff"]);
        holds(&mut ledger, &ours);
        ledger.by_workers.insert(KEY.to_owned(), 2);
        let said = ["osprey", "osprey", "skiff", "skiff", "tern"];
        let theirs = copy("rewritten\n", &said);
        assert!(
            !written_on(&ledger, "tern", &ours, &theirs),
            "wanted tern's copy read as written apart, though its version counts all \
             osprey's does: osprey heard it hold the copy before this one"
        );
    }
}
