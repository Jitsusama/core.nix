//! A quest that ends on this machine while a worker is given it:
//! when its share stops on that worker's link, and what becomes of
//! each worker's gift.
//!
//! A link to a worker keeps none of the quests the worker names
//! ([`Exchange::taken_of`]), so by that alone every quest ended here
//! reads as ended there, and its share would stop before the worker
//! was said the README that ended it. Of a quest given to the worker
//! the link judges by the worker's own last word of what it shares
//! ([`Exchange::hears_live`]): while that names the quest live the
//! look walks it, and the share stops once the worker says it ended
//! there too or names it no more, and no file of it asked of the
//! worker waits for its answer ([`Exchange::has_ended_at_other`]).
//!
//! A stop takes the quest back from the worker whose link made it.
//! Each other worker a person gave it keeps it for its end alone,
//! under a mark of a kind of its own ([`END`], [`END_WRITES`]), which
//! that worker's link frees at a whole look
//! ([`Exchange::frees_ends`]): where the quest is live here again,
//! where the worker names it live no more, or where the worker is
//! one beside this machine, for which no quest is shared again. A
//! worker that names it live is shared the quest again, as ended, as
//! a machine
//! of the person's own that missed an end is
//! ([`Exchange::shares_ended_again`]). A worker not linked keeps its
//! mark, and nothing is shared for it.

use std::collections::BTreeSet;
use std::fs;
use std::io;

use super::super::moved::wrote;
use super::ended_owed::OWED_AT_ONCE;
use super::{Exchange, Ledgers, Places, Say, has_ended, readme_at};

/// What a quest's mark under `given` holds when its worker keeps it
/// for its end alone, having been given it to read.
const END: &[u8] = b"end\n";

/// What a quest's mark under `given` holds when its worker keeps it
/// for its end alone, having been given it to write or as a session:
/// what it writes of the quest is taken while the quest is shared.
const END_WRITES: &[u8] = b"end write\n";

/// What the log says as quest `id` is shared again, as ended, for
/// `worker`, which keeps it for its end alone, the link then sharing
/// `so` quests so.
pub(super) fn shared_for(id: &str, worker: &str, so: usize) -> String {
    let are = if so == 1 { "is" } else { "are" };
    format!(
        "{id} has ended here, and {worker}, a worker that keeps it for its end alone, names \
         it live, so it is shared again from here, as ended, until {worker} says it ended \
         there too or names it no more: no other machine's word stops the share meanwhile, \
         and {so} of the {OWED_AT_ONCE} this link shares so at once {are} shared so now"
    )
}

impl Places {
    /// The kind of mark worker `worker` would keep quest `id` under
    /// for its end alone: [`END_WRITES`] where it was given it to
    /// write or as a session, [`END`] where a person gave it to read,
    /// and each of those where it keeps it so already. None where it
    /// holds a mark of any other kind, as a carry's own session's,
    /// which goes with the quest's end, or none that reads.
    fn end_kind(&self, worker: &str, id: &str) -> Option<&'static [u8]> {
        if self.written_to_its_end(worker, id) {
            return Some(END_WRITES);
        }
        if self.kept_for_its_end(worker, id) {
            return Some(END);
        }
        if !self.given_by_a_person(worker, id) {
            return None;
        }
        let writes = self.given_to_write(worker, id) || self.given_a_session(worker, id);
        Some(if writes { END_WRITES } else { END })
    }

    /// Whether worker `worker` keeps quest `id` for its end alone.
    fn kept_for_its_end(&self, worker: &str, id: &str) -> bool {
        let ends = |mark: Vec<u8>| mark == END || mark == END_WRITES;
        self.mark_of(worker, id).is_ok_and(ends)
    }

    /// Whether worker `worker` keeps quest `id` for its end alone and
    /// writes it still ([`END_WRITES`]).
    fn written_to_its_end(&self, worker: &str, id: &str) -> bool {
        self.mark_of(worker, id)
            .is_ok_and(|mark| mark == END_WRITES)
    }

    /// Leaves worker `worker` quest `id` for its end alone, under a
    /// mark of `kind`, answering whether it did: the mark is written
    /// aside and linked in place, so it never reads as another kind,
    /// and never over a mark that stands, which is a gift a person
    /// made since the quest was taken back and stays as given.
    fn keep_for_its_end(&self, worker: &str, id: &str, kind: &[u8]) -> io::Result<bool> {
        let given = self.gift_folder(worker, id)?;
        let aside = given.join(format!(".{id}.end"));
        fs::write(&aside, kind)?;
        let laid = fs::hard_link(&aside, given.join(id));
        // The copy aside is spent either way; one left behind is
        // written over by the next mark laid for this quest.
        let _ = fs::remove_file(&aside);
        match laid {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// Takes quest `id` back from worker `worker`, which keeps it for
    /// its end alone, answering whether it did: holding this
    /// machine's gifts, so a gift a person made since stands.
    fn take_back_kept(&self, worker: &str, id: &str) -> io::Result<bool> {
        let _gifts = self.holds_gifts()?;
        if !self.kept_for_its_end(worker, id) {
            return Ok(false);
        }
        self.take_back_held(worker, id).map(|()| true)
    }

    /// Whether quest `id` is live here: its README reads as text and
    /// doesn't say it has ended. One that isn't there or can't be
    /// read says nothing.
    fn lives(&self, id: &str) -> bool {
        let readme = readme_at(&self.record(id).join("README.md"));
        readme.is_ok_and(|readme| readme.is_some_and(|readme| !has_ended(&readme)))
    }
}

impl Exchange {
    /// Keeps, of what the other end, a worker this machine lends
    /// quests to, says it shares in `say`, the quests it doesn't say
    /// ended there: what tells whether one given to it has ended
    /// there too ([`Self::has_ended_at_other`]).
    pub(super) fn hears_live(&mut self, say: &Say) {
        let Say::Shares { quests, ended, .. } = say else {
            return;
        };
        if !self.lent() || self.sibling() {
            return;
        }
        let live = quests.iter().filter(|id| !ended.contains(*id));
        self.ended.live_there = Some(live.cloned().collect());
    }

    /// Whether quest `id`, ended here, has ended at the other end as
    /// far as this end knows ([`Self::has_ended_there`]). Of one given
    /// to the other end, a worker this machine lends quests to, the
    /// worker's own word tells: it has said what it shares on this
    /// link and didn't name the quest live, and no file of the quest
    /// asked of it waits for its answer, so what this machine would
    /// still take from it is taken before its gift goes. A worker's
    /// word that it ended can only hasten a stop this machine's own
    /// README asks for.
    pub(super) fn has_ended_at_other(&self, id: &str) -> bool {
        if !self.lent() || self.sibling() || !self.places.given(&self.other, id) {
            return self.has_ended_there(id);
        }
        let named_live = |live: &BTreeSet<String>| live.contains(id);
        let live = self.ended.live_there.as_ref().is_none_or(named_live);
        !live && !self.asks_of(id)
    }

    /// Whether a file of quest `id` asked of the other end waits for
    /// its answer, or for its turn to be asked.
    fn asks_of(&self, id: &str) -> bool {
        let from = (id.to_owned(), String::new());
        let mut asked = self.wanted.range(from..);
        asked.next().is_some_and(|(asked, _)| asked.0 == id) || self.to_want.contains_key(id)
    }

    /// Whether the other end, a worker this machine lends quests to,
    /// keeps quest `id` for its end alone and names it live, so its
    /// end has yet to reach it.
    pub(super) fn owes_worker_its_end(&self, id: &str) -> bool {
        let live = self.ended.live_there.as_ref();
        self.lent()
            && !self.sibling()
            && live.is_some_and(|live| live.contains(id))
            && self.places.kept_for_its_end(&self.other, id)
    }

    /// Whether the other end, a worker that keeps quest `id` for its
    /// end alone, writes it still: as this link's last whole look
    /// found it ([`Self::frees_ends`]), so from the whole look that
    /// finds the quest ended and so kept until the one that finds it
    /// live again or its mark gone.
    pub(super) fn writes_to_its_end(&self, id: &str) -> bool {
        self.ended.writes.contains(id)
    }

    /// Frees or serves each quest the other end, a worker, keeps for
    /// its end alone, at a whole look and before it shares again
    /// those whose end is owed ([`Self::shares_ended_again`]). One
    /// kept by a worker beside this machine is taken back, since no
    /// quest is shared again for one; so is one live here again,
    /// before the look serves it, so a quest ended and opened again
    /// is no worker's to write unasked; and so is one the worker
    /// names live no more, its end having reached it. One the worker
    /// names live is shared again, as ended, unless a person stopped
    /// sharing it here. Before the worker has said what it shares on
    /// this link, only the first two are judged. The mark goes by
    /// these roads and by a person's taking the quest back, and
    /// asks nothing of a person.
    pub(super) fn frees_ends(&mut self) {
        if !(self.lent() || self.sibling()) {
            return;
        }
        // Marks that can't be listed are judged at the next whole
        // look, as nothing here is lost by waiting.
        let given = self.places.given_named(&self.other).unwrap_or_default();
        let ledgers = self.places.ledgers();
        let mut writes = BTreeSet::new();
        for id in given {
            if !self.places.kept_for_its_end(&self.other, &id) {
                continue;
            }
            if let Some(why) = self.frees_end_as(&ledgers, &id) {
                self.frees_end(&id, &why);
            } else if self.places.written_to_its_end(&self.other, &id) {
                writes.insert(id);
            }
        }
        self.ended.writes = writes;
    }

    /// Why quest `id`, which the other end keeps for its end alone,
    /// is taken back from it now, if it is ([`Self::frees_ends`]);
    /// one whose end is owed is put among those shared again.
    fn frees_end_as(&mut self, ledgers: &Ledgers, id: &str) -> Option<String> {
        if self.sibling() {
            let other = &self.other;
            return Some(format!(
                "{other} is a worker beside this machine, and no hypha is shared again for one"
            ));
        }
        if self.places.lives(id) {
            return Some("it is live here again".to_owned());
        }
        if ledgers.shares(id) || ledgers.unshared(id) {
            return None;
        }
        let named_live = self.ended.live_there.as_ref()?.contains(id);
        if named_live {
            self.ended.next.insert(id.to_owned());
            return None;
        }
        Some(format!("{} names it live no more", self.other))
    }

    /// Takes quest `id` back from the other end, which keeps it for
    /// its end alone, as `why` says, and tells the log. One that
    /// can't be taken back is tried again at the next whole look,
    /// and said with the error once a link.
    fn frees_end(&mut self, id: &str, why: &str) {
        let other = &self.other;
        match self.places.take_back_kept(other, id) {
            Ok(true) => said!(
                "{id} is taken back from {other}, a worker that kept it for its end alone: \
                 {why}"
            ),
            Ok(false) => {}
            Err(_) if !self.ended.stuck.insert(id.to_owned()) => {}
            Err(error) => said!(
                "{id} couldn't be taken back from {other}, a worker that kept it for its end \
                 alone, though {why}; it is tried again at this link's next whole look: \
                 {error}"
            ),
        }
    }

    /// Stops sharing quest `id`, ended here and at the other end, once
    /// its scratch here is taken away ([`Self::swept`]), saying whether
    /// this look is done with it. One a worker's README ended
    /// ([`Ledger::ended_by`]) stops at once with none of its scratch
    /// here taken away, said with where that is: a worker given a quest
    /// to write may end it, never have this machine's files of it swept
    /// at its word. Whose end it is is read holding the ledger, as the
    /// take of a worker's README holds it from before the README is
    /// written, so a look between the two reads both or neither; one
    /// another link stopped since this look began is let be, its ledger
    /// gone with whose end it was. Either end then takes the quest
    /// back from the worker its link serves and leaves each other
    /// worker given it the quest for its end alone
    /// ([`Self::takes_back_ended`]).
    ///
    /// [`Ledger::ended_by`]: super::Ledger::ended_by
    pub(super) fn stops_ended(&mut self, ledgers: &Ledgers, id: &str) -> io::Result<bool> {
        let ended_by = {
            let held = ledgers.hold_to_look(id)?;
            if !ledgers.shares(id) {
                return Ok(true);
            }
            if !self.places.ended(id) {
                return Ok(false);
            }
            held.ledger.ended_by.clone()
        };
        let Some(worker) = ended_by else {
            if !self.swept(id) {
                return Ok(false);
            }
            let why = format!("has ended here and on {}", self.other);
            self.stop(ledgers, id, &why)?;
            self.takes_back_ended(id);
            return Ok(true);
        };
        let scratch = self.places.scratch.join(id);
        if scratch.exists() {
            said!(
                "{id}'s scratch here is kept, at {}, since what {worker}, a worker, wrote \
                 of it ended it, and no worker's word takes this machine's files away",
                scratch.display()
            );
        }
        let why = format!("was ended by what {worker}, a worker, wrote of it");
        self.stop(ledgers, id, &why)?;
        self.takes_back_ended(id);
        Ok(true)
    }

    /// Takes quest `id`, ended and just stopped, back from the worker
    /// this link serves and from each worker whose mark is a carry's
    /// own, and leaves each other worker a person gave it the quest
    /// for its end alone ([`Places::keep_for_its_end`]), saying which:
    /// the end may not have reached such a worker, and only its own
    /// link can tell ([`Self::frees_ends`]). A mark so kept gives no
    /// writing back, so a quest that ended, opened and shared again
    /// is no worker's to write again, unasked. Every gift is taken
    /// away first ([`Places::take_back_from_all`]) and the marks are
    /// laid after, so a worker whose mark can't be laid is given the
    /// quest no longer, as the log then says of it.
    ///
    /// Once the stop has gone through, never before: a worker's link
    /// looks only at what its worker is given, so a gift taken ahead of
    /// a stop that then failed would leave that link never to try the
    /// stop again. And it fails nothing: a gift that can't be taken
    /// away is said, with why, and stands. Failing
    /// the look would keep the link from saying anything of any quest
    /// for as long as the mark stood, which no later look would mend.
    fn takes_back_ended(&self, id: &str) {
        let own = (self.lent() || self.sibling()).then_some(self.other.as_str());
        let others = self.places.given_machines().into_iter();
        let others = others.filter(|worker| Some(worker.as_str()) != own);
        let kind = |worker: String| Some((self.places.end_kind(&worker, id)?, worker));
        let kinds: Vec<(&[u8], String)> = others.filter_map(kind).collect();
        let (mut taken, left) = self.places.take_back_from_all(id);
        let mut kept = Vec::new();
        for (kind, worker) in kinds {
            let Some(at) = taken.iter().position(|taken| *taken == worker) else {
                continue;
            };
            // One that can't be laid leaves the gift taken back.
            if let Ok(laid) = self.places.keep_for_its_end(&worker, id, kind) {
                taken.remove(at);
                if laid {
                    kept.push(worker);
                }
            }
        }
        // Taken and laid holding no gifts, so no look goes on by
        // what it remembers of them.
        wrote(&self.places.state);
        let escaped = |names: &[String]| crate::declared::controls_escaped(&names.join(", "));
        if !taken.is_empty() {
            said!(
                "{id} has ended, so it is taken back from each worker it was given \
                 to: {}",
                escaped(&taken)
            );
        }
        if !kept.is_empty() {
            said!(
                "{id} has ended, and each worker given it keeps it for its end alone until \
                 its own link finds that it ended there too, that the worker names it no \
                 more, or that it is live here again: {}",
                escaped(&kept)
            );
        }
        if !left.is_empty() {
            said!(
                "{id} has ended, but it couldn't be taken back from {}: each such \
                 gift stands and isn't tried again, for `mycelium unshare {id} \
                 --from MACHINE`, naming the worker, to take once that is mended",
                escaped(&left)
            );
        }
    }
}
