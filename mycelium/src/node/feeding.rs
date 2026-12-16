//! The node feeding its receptors' items to the cells whose quests claim
//! them (`feed`): each as a fyi from the receptor's own cell to that one
//! cell, which only this node speaks as, said once while the item stands.
//! Which cells claim what is the quests' records' word, a README's and
//! a machine's own list beside it, never a session's own presence, so
//! no session can draw the person's review notices to itself.
//!
//! A change no live cell here claims goes to a desk where the person's
//! sealed table names one for its author: to the desk's cells that
//! run, at most once in ten minutes, everything held for a cell said
//! together: each but the last as an fyi from the receptor's cell, and
//! the last as a question from the node itself, which starts the
//! cell's turn, each source keeping its own ten minutes. One running
//! on another machine in reach is said that question alone, naming
//! all that was held, since a link carries it and no fyi. Where none
//! runs, a cell parked here, its park marked since the machine started
//! with a wake file a holder that still runs reads, or one of the
//! shape a host of the harness's own keeps for its session where a
//! host of that key still runs, is fed the same and then woken by
//! that mark, as a sender here wakes a parked peer it questions.
//! Nothing else is started or woken for a desk, and while any running
//! cell's quest is still unread no desk is fed, since what it claims
//! isn't known; the wait ends once the quest was read for, whatever
//! was found. What the node fed its desks it keeps in the receptors'
//! folder as each pass ends, and takes up as it first reads a source,
//! so a node started again feeds a desk only what the one before hadn't.
//!
//! Long because a pass is one walk over a say: what a claimant, a
//! desk's running cell and a desk's parked cell are each fed is
//! decided from the same reading, and the words beside each rule say
//! what it leaves out.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::Timestamp;

use super::{Processes, Shared, asker};
use crate::feed::{self, Claimant, Desked, Ground, Item};
use crate::mesh;
use crate::receptor::{self, Source};
use crate::record::{Intent, Session, State as SessionState};
use crate::stimuli::{self, Table};
use crate::store::Store;
use crate::wake::Parked;
use crate::wire::Draft;

/// The sources whose receptors keep items to feed: GitHub's, the
/// reviews receptor's and Slack's, the reviews asked of the person, and
/// calls', the calls a summary is written of, in the order they're fed,
/// a later one deferring to what an earlier one fed, but for the first
/// two, which are [`asks_itself`].
const FED_BY: [Source; 4] = [
    Source::Github,
    Source::Reviews,
    Source::Slack,
    Source::Calls,
];

/// The sources fed from: those that keep items, of those the person's
/// table `says`, so a source the table leaves out feeds no cell either.
fn feeding_sources(says: impl Fn(Source) -> bool) -> Vec<Source> {
    FED_BY.into_iter().filter(|source| says(*source)).collect()
}

/// Whether `source`'s receptor reads a host of changes for what that
/// host itself asks of the person, as GitHub's and the reviews
/// receptor's do, where Slack's reads a message that links to one.
fn asks_itself(source: Source) -> bool {
    matches!(source, Source::Github | Source::Reviews)
}

/// Whether `one` is fed before `other` in [`FED_BY`], so `other` defers
/// to what `one` fed: a source not in it is fed before none, and of
/// two that each [`asks_itself`] neither defers, since an item names
/// no host and one name in their two files is two changes.
fn fed_before(one: Source, other: Source) -> bool {
    let at = |source| FED_BY.iter().position(|each| *each == source);
    !(asks_itself(one) && asks_itself(other))
        && matches!((at(one), at(other)), (Some(one), Some(other)) if one < other)
}

/// How often the node looks again without being told: a new cell, or a
/// quest's README claiming a change, shows within this.
const FEED_EVERY: Duration = Duration::from_secs(30);

/// What a node says of the desks its table names as it starts: how
/// many of them, and how many can be fed, which wants a receptors'
/// folder (`folder`), a table saying a source a desk is fed from
/// (`asks`), one that [`asks_itself`], and, of each desk, that such
/// a source can say an author it names (`fed`, how many do, by
/// [`can_feed`]). None where the table names no desk. Fed is said
/// of what the table and the folder given allow, not of anything a
/// receptor has said: a folder that isn't there, or holds no record,
/// reads the same. A feeding that goes well to a cell that runs says
/// no line, so without this a journal can't tell a desk taken and
/// idle from one never taken.
fn desks_said(desks: usize, folder: bool, asks: bool, fed: usize) -> Option<String> {
    let fed = match (desks, folder, asks, fed) {
        (0, ..) => return None,
        (_, false, ..) => "and none is fed, since this node has no receptors' folder".to_owned(),
        (_, true, false, _) => {
            "and none is fed, since the table says no source a desk is fed from".to_owned()
        }
        (_, true, true, 0) => {
            "and none is fed, since no source the table says can say an author a desk names"
                .to_owned()
        }
        (_, true, true, fed) if fed < desks => format!(
            "{fed} of them fed from what this node's receptors say, the rest naming no author \
             a source the table says can say"
        ),
        (_, true, true, _) => "fed from what this node's receptors say".to_owned(),
    };
    Some(format!("desks the person's table names: {desks}, {fed}"))
}

/// Whether one of `sources` can feed `desk`: say an author it names
/// ([`feed::may_say_by`]), or, for the desk for the rest, be a source
/// that [`asks_itself`]; no other source says any author.
fn can_feed(sources: &[Source], desk: &stimuli::Desk) -> bool {
    sources.iter().any(|source| {
        let says = |author| feed::may_say_by(*source, Some(author));
        (desk.rest() && asks_itself(*source)) || desk.authors().any(says)
    })
}

/// Where a node is fed from as it starts, by the person's `table` and
/// the receptors' `folder` it was given: said of its desks first, in
/// the log, then the folder where the table says a source that feeds.
/// A desk is fed only from a source that [`asks_itself`], since it
/// holds only a change with an author: Slack's items carry no author
/// and a call names no change. So a table that says those alone feeds
/// its cells and no desk, and a desk is counted fed only where a
/// source the table says [`can_feed`] it.
pub(super) fn fed_from(table: &Table, folder: Option<PathBuf>) -> Option<PathBuf> {
    let sources = feeding_sources(|source| table.says(source));
    let asks = sources.iter().any(|source| asks_itself(*source));
    let desks = table.desks();
    let fed = desks.iter().filter(|desk| can_feed(&sources, desk)).count();
    if let Some(desks) = desks_said(desks.len(), folder.is_some(), asks, fed) {
        said!("mycelium: {desks}");
    }
    folder.filter(|_| !sources.is_empty())
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Feeds each item of a receptor the person's table names to the
    /// live cells whose quests claim it, as the receptors or the quests
    /// change and every [`FEED_EVERY`], until the node ends. Nothing is
    /// fed where the node has no receptors' folder or the table names no
    /// source that feeds. The desks the table names are said once, as
    /// this starts, with whether any can be fed ([`fed_from`]).
    pub(super) async fn feed_cells(self) {
        // What the table couldn't say is said once, by the signalling.
        let (table, _) = Table::read(self.stimuli.as_deref(), &self.runs.declarers, &self.machine);
        let Some(folder) = fed_from(&table, self.receptors_at.clone()) else {
            return;
        };
        let mut receptors = self.said.receptors.subscribe();
        let mut forages = self.said.forages.subscribe();
        let mut every = super::ticking(FEED_EVERY);
        loop {
            tokio::select! {
                told = receptors.changed() => if told.is_err() { return },
                told = forages.changed() => if told.is_err() { return },
                _ = every.tick() => {}
            }
            self.feed_at(&folder, &table, Timestamp::now()).await;
        }
    }

    /// One pass now, by a table that says `sources` and names no desk.
    #[cfg(test)]
    pub(super) async fn feed_once(&self, folder: &Path, sources: &[Source]) {
        self.feed_at(folder, &Table::saying(sources), Timestamp::now())
            .await;
    }

    /// One pass at `now`, by `table`: the items of each source it says
    /// read afresh, fed to whoever claims them now, and the records'
    /// watchers told when anything changed.
    pub(super) async fn feed_at(&self, folder: &Path, table: &Table, now: Timestamp) {
        let sources = feeding_sources(|source| table.says(source));
        let items = read_items(folder.to_owned(), sources, self.realm.clone(), now).await;
        let read = items.iter().map(|(source, _)| *source).collect();
        self.take_up_desks(folder, read, now).await;
        let parks = self.parks(table).await;
        let (moved, to_keep) = self.feed_read(items, table, &parks, now);
        if moved {
            self.said.fed.send_modify(|said| *said += 1);
        }
        self.keep_desks(folder, to_keep).await;
    }

    /// The parks marked on this machine since it started, read off the
    /// runtime's threads, of the sessions that ended parked here on a
    /// quest `table` names a desk for: only a desk's cell is fed while
    /// parked, so a table naming none, or a machine where no such
    /// session is parked, reads no marker, and a marker of any other
    /// session is let go. So is one whose wake file is neither a
    /// running holder's nor a running host's for its own session
    /// ([`may_be_woken`]): its cell would be said a question no turn
    /// starts for, in the place of one that can be woken. The one
    /// whose presence was written last leads, as the
    /// cell that worked its desk most lately, then by its session's
    /// id: the first of a desk's is the one woken.
    async fn parks(&self, table: &Table) -> Vec<Parked> {
        let desks: BTreeSet<&str> = table.desks().iter().map(stimuli::Desk::quest).collect();
        let mut at_a_desk: Vec<(Timestamp, String)> = (self.lock().state.sessions().into_iter())
            .filter(|session| session.machine == self.machine && super::parked_presence(session))
            .filter(|session| {
                let quest = session.quest.as_deref();
                quest.is_some_and(|quest| desks.contains(quest))
            })
            .map(|session| {
                let written = session.at.parse().unwrap_or(Timestamp::UNIX_EPOCH);
                (written, session.id)
            })
            .collect();
        if at_a_desk.is_empty() {
            self.tells_of_hosts(None);
            return Vec::new();
        }
        at_a_desk.sort_by(|one, other| other.0.cmp(&one.0).then_with(|| one.1.cmp(&other.1)));
        let (folder, booted, held) = (self.parked.clone(), self.boot.began, self.held.clone());
        let (hosts, processes) = (self.hosts.clone(), self.processes.clone());
        let sat: BTreeSet<String> = at_a_desk.iter().map(|(_, id)| id.clone()).collect();
        let (marked, unread) = tokio::task::spawn_blocking(move || {
            let sat = |park: &Parked| sat.contains(&park.session);
            wakeable((&folder, booted), &held, (&hosts, &processes), sat)
        })
        .await
        .unwrap_or_default();
        self.tells_of_hosts(unread.as_ref());
        (at_a_desk.iter())
            .filter_map(|(_, session)| marked.iter().find(|park| park.session == *session))
            .cloned()
            .collect()
    }

    /// Tells the log that a desk's cell a host parked was passed
    /// over on a pass where the hosts' records couldn't all be read,
    /// and why: the cell's host may run all the same, and nothing
    /// else would show that it goes unwoken. `unread` is what this
    /// pass found unread behind a cell it passed over, and none
    /// where it passed none over so, asked of no host, or read every
    /// record it had to. It is said once while its why stays the
    /// same from pass to pass, whichever record it was met at, and
    /// again after any pass that had none to say.
    fn tells_of_hosts(&self, unread: Option<&asker::Unread>) {
        let mut told = self
            .hosts_unread
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let why = unread.map(|unread| unread.why.clone());
        if *told == why {
            return;
        }
        if let Some(unread) = unread {
            said!(
                "mycelium: a desk cell a host parked was passed over as one whose host is gone, \
                 and of the hosts' records in {}, {unread}",
                self.hosts.display()
            );
        }
        *told = why;
    }

    /// Has the feeder of each of the sources `read` that this node
    /// hasn't fed from yet take up what the node before it kept of
    /// its desks, as it reads at `now`, off the runtime's threads.
    /// One whose file can't be trusted, or whose read didn't end,
    /// starts with nothing fed, which the log is told with the file
    /// and why, and keeps it anew.
    async fn take_up_desks(&self, folder: &Path, read: Vec<Source>, now: Timestamp) {
        let new: Vec<Source> = {
            let feeders = self
                .feeders
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            read.into_iter()
                .filter(|source| !feeders.contains_key(source))
                .collect()
        };
        if new.is_empty() {
            return;
        }
        let (at, realm, sources) = (folder.to_owned(), self.realm.clone(), new.clone());
        let kept = tokio::task::spawn_blocking(move || {
            sources
                .into_iter()
                .map(|source| (source, feed::read_desks(&at, source, &realm, now)))
                .collect::<Vec<_>>()
        })
        .await
        // A read that panicked read none of them.
        .unwrap_or_else(|_| {
            let unread = |source| (source, Err("the read of it didn't end"));
            new.into_iter().map(unread).collect()
        });
        let mut feeders = self
            .feeders
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for (source, kept) in kept {
            if let Err(why) = &kept {
                said!(
                    "mycelium: what {} fed this node's desks before it started couldn't be \
                     read from {}, so what still stands is fed once more: {why}",
                    stimuli::cell(source, &self.machine),
                    feed::desks_file(folder, source).display()
                );
            }
            feeders
                .entry(source)
                .or_insert_with(|| feed::Feeder::resumed(kept.ok()));
        }
    }

    /// Keeps what each feeder of `to_keep` fed its desks, written off
    /// the runtime's threads. One that can't be kept stops nothing:
    /// the log is told once, until one is kept, and the next pass
    /// tries again.
    async fn keep_desks(&self, folder: &Path, to_keep: Vec<(Source, feed::Desks)>) {
        if to_keep.is_empty() {
            return;
        }
        let (folder, realm) = (folder.to_owned(), self.realm.clone());
        let kept = tokio::task::spawn_blocking(move || {
            to_keep
                .into_iter()
                .map(|(source, desks)| {
                    let kept = feed::keep_desks(&folder, source, &realm, &desks);
                    (source, desks, kept)
                })
                .collect::<Vec<_>>()
        })
        .await
        // A keeping that panicked kept nothing, and is tried again.
        .unwrap_or_default();
        let mut feeders = self
            .feeders
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for (source, desks, kept) in kept {
            let Some(feeder) = feeders.get_mut(&source) else {
                continue;
            };
            match kept {
                Ok(()) => feeder.kept(desks),
                Err(why) if feeder.unkept() => said!(
                    "mycelium: {} couldn't keep what it fed this node's desks, so a node \
                     started again would feed it once more: {why}",
                    stimuli::cell(source, &self.machine)
                ),
                Err(_) => {}
            }
        }
    }

    /// Feeds the `items` just read by `table` at `now`, as
    /// [`Shared::feed_at`] says: whether what is served of it moved, and
    /// what each feeder fed its desks that its file doesn't hold yet.
    fn feed_read(
        &self,
        items: Vec<(Source, Vec<Item>)>,
        table: &Table,
        parks: &[Parked],
        now: Timestamp,
    ) -> (bool, Vec<(Source, feed::Desks)>) {
        // Only a desk is fed by what cells elsewhere claim, so a
        // table naming none has no quest of theirs read.
        let (claimants, whole) = self.claimants(!table.desks().is_empty(), parks);
        let wakes = wakes(parks, &claimants, &self.realm);
        let woken: Vec<String> = wakes.iter().map(|park| park.session.clone()).collect();
        // By the session the feeding chose, never by its address,
        // which another desk's parked cell may answer to as well.
        let wake = |session: &str| wakes.iter().copied().find(|park| park.session == session);
        let mut moved = false;
        let mut feeders = self
            .feeders
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let read: BTreeSet<Source> = items.iter().map(|(source, _)| *source).collect();
        for (source, items) in items {
            // What each source fed before this one in FED_BY fed already,
            // read this pass, so a change GitHub and Slack both name is
            // said to its cell once. Only a later source defers: GitHub's
            // own asking, a review asked again included, is never held back
            // by a Slack message still naming the change, which can stay
            // unread long after the review it asked for is done; and the
            // reviews receptor's never by GitHub's, nor GitHub's by it,
            // since theirs are changes of two hosts. A source
            // not read (its receptor off, its file unsound) holds nothing
            // back, since its feedings are never pruned until it's read
            // again; at worst its change is said once more meanwhile.
            let beside: BTreeSet<_> = feeders
                .iter()
                .filter(|(other, _)| read.contains(*other) && fed_before(**other, source))
                .flat_map(|(_, feeder)| feeder.heard().iter().cloned())
                .collect();
            let feeder = feeders.entry(source).or_default();
            feeder.wakes(woken.clone());
            // Each feeding is said before it's kept, so one that couldn't
            // be said is neither served nor marked fed, and is tried again.
            let feeding =
                feeder.feed_beside(&items, &claimants, &self.realm, now, &beside, |each| {
                    let Some(mut draft) = fed_draft(source, &self.machine, &each.cell, &each.item)
                    else {
                        return false;
                    };
                    draft.text = Ground::claimed(&claimants, each, &self.realm).heads(&draft.text);
                    self.speak(&draft)
                        .map_err(|why| {
                            said!("mycelium: {} couldn't be said: {why}", draft.from);
                        })
                        .is_ok()
                });
            moved |= feeding.moved;
            // A desk is fed what no live cell here claims, which is
            // known only once every cell's quest is read.
            if whole {
                let desks = table.desks();
                let desked =
                    feeder.feed_desks(&items, desks, &claimants, &self.realm, now, |each| {
                        self.say_desked(source, each, wake(&each.session))
                    });
                moved |= desked.moved;
            }
        }
        // A source left out above, its receptor off or its file unsound,
        // still lets its feedings go once they're ten minutes old.
        for feeder in feeders.values_mut() {
            moved |= feeder.fade(now);
        }
        let to_keep = feeders
            .iter()
            .filter_map(|(source, feeder)| Some((*source, feeder.to_keep()?)))
            .collect();
        (moved, to_keep)
    }

    /// Says a desk's feeding: as a question from the node itself where
    /// it starts the cell's turn, and as an fyi from the receptor's
    /// cell where it rides between. Whether it was said. A cell parked
    /// is woken by `park`, its mark, once the question that starts its
    /// turn is said: one said and not woken is said in the log and
    /// counts as fed, read at the cell's next start, since saying it
    /// again each pass would fill a folder nothing reads.
    fn say_desked(&self, source: Source, each: &Desked, park: Option<&Parked>) -> bool {
        let Some(mut draft) = fed_draft(source, &self.machine, &each.fed.cell, &each.fed.item)
        else {
            return false;
        };
        draft.text = each.words(source);
        let told = if each.starts {
            draft.from = self.speaker();
            draft.intent = Some(Intent::Question);
            self.say(&draft).map(|said| {
                if let Some(park) = park {
                    wake_desked(park, &said.id, each);
                }
            })
        } else {
            self.speak(&draft).map_err(|why| why.to_string())
        };
        told.map_err(|why| {
            // The cell and the change are named, each held to its
            // shape, so a store that refuses reads as what it held up.
            said!(
                "mycelium: {} couldn't feed desk cell {} {}: {why}",
                draft.from,
                each.fed.cell,
                each.fed.item.named().claim()
            );
        })
        .is_ok()
    }

    /// Whether `session` ended parked on this machine with its park
    /// marked among `parks`, so the node can wake it.
    fn parked_cell(&self, session: &Session, parks: &[Parked]) -> bool {
        session.machine == self.machine
            && super::parked_presence(session)
            && parks.iter().any(|park| park.session == session.id)
    }

    /// The running cells that work on a quest, here and, where `far`,
    /// elsewhere, each with what its quest's record says for it, asking for
    /// each quest not yet read to be read, and whether every one was
    /// read. Only this machine's are live, so only they are fed what
    /// their quests claim; one running elsewhere is held for what its
    /// quest claims and as a desk's cell, which the node's question
    /// reaches, so it is held only where a desk is named. So is a cell
    /// that ended parked here and is marked in `parks`, the parks of
    /// a desk's quest alone: it isn't live, and a desk's feeding
    /// reaches it only where the node can wake it. Any other cell
    /// ended or out of reach claims nothing, so its quest isn't read
    /// for it. A cell whose quest isn't read yet claims nothing until
    /// the quests' reader read for it, a quest with no README here
    /// reading as one that claims nothing; and one saying what names no
    /// quest's folder is never waited on, since nothing reads such a name.
    fn claimants(&self, far: bool, parks: &[Parked]) -> (Vec<Claimant>, bool) {
        let sessions = self.lock().state.sessions();
        let mut unread = Vec::new();
        let claimants = {
            let mut read_quests = self
                .forages
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            sessions
                .into_iter()
                .filter(|session| {
                    let runs = matches!(session.state, SessionState::Busy | SessionState::Idle);
                    ((far || session.machine == self.machine) && runs)
                        || (far && self.parked_cell(session, parks))
                })
                .filter_map(|session| {
                    // Of those kept above, only one parked has ended.
                    let runs = session.state != SessionState::Ended;
                    let quest = session
                        .quest
                        .filter(|quest| crate::forage::is_quest_id(quest))?;
                    let Some(read) = read_quests.quest(&quest) else {
                        unread.push(quest);
                        return None;
                    };
                    let claims = read.claims.clone();
                    let here = session.machine == self.machine;
                    Some(Claimant {
                        quest,
                        address: session.address,
                        session: session.id,
                        live: here && runs,
                        afar: !here && runs,
                        sessions: claims.lists(&session.machine),
                        realm: claims.realm,
                        changes: claims.changes,
                        events: claims.events,
                    })
                })
                .collect()
        };
        let whole = unread.is_empty();
        if let Some(to_read) = &self.to_read {
            for quest in unread {
                // Nothing reads quests once the node has stopped.
                let _ = to_read.send(quest);
            }
        }
        (claimants, whole)
    }

    /// What each receptor fed lately, as the daemon interface holds it.
    pub(super) fn fed_records(&self) -> BTreeMap<String, serde_json::Value> {
        let now = Timestamp::now();
        self.feeders
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .flat_map(|(source, feeder)| feeder.records(*source, &self.machine, now))
            .collect()
    }
}

/// Each of `sources`' items in `folder` for `realm`, read off the
/// runtime's threads, since a file read blocks.
///
/// A source whose receptor reads off, or keeps no record, is left out, so
/// what a stopped receptor last named isn't fed to cells that come later;
/// so is one whose items file is there but unsound, so its feeding stands
/// as it was rather than starting over once the file reads again.
async fn read_items(
    folder: PathBuf,
    sources: Vec<Source>,
    realm: String,
    now: Timestamp,
) -> Vec<(Source, Vec<Item>)> {
    tokio::task::spawn_blocking(move || {
        // The sources fed from are each of the seven, which no bound
        // on those a table could say reaches, so none is held first
        // here: each is held whatever else the folder names.
        let receptors = receptor::judged(&folder, &realm, now, &receptor::Here, &|_| false);
        sources
            .into_iter()
            .filter(|source| {
                receptors
                    .get(source)
                    .is_some_and(|record| record.state != receptor::State::Off)
            })
            .filter_map(|source| Some((source, feed::read(&folder, source, &realm, now)?)))
            .collect()
    })
    .await
    // A read that panicked feeds nothing this pass.
    .unwrap_or_default()
}

/// Each park marked in `folder` since `booted` that `keep` keeps and
/// the node can wake ([`may_be_woken`]), its holder beside `held` or
/// a host of its key running, as `hosts` and `processes` tell them:
/// the hosts are asked of once, and only where a kept park is a
/// host's. With what of the hosts' records couldn't be read, where a
/// park was passed over while it couldn't.
pub(super) fn wakeable(
    (folder, booted): (&Path, Option<i64>),
    held: &Path,
    (hosts, processes): (&Path, &Processes),
    keep: impl Fn(&Parked) -> bool,
) -> (Vec<Parked>, Option<asker::Unread>) {
    let mut marked = crate::wake::parked(folder, booted);
    marked.retain(|park| keep(park));
    let a_hosts_mark = marked.iter().any(|park| hosts_key(park, held).is_some());
    let running = (a_hosts_mark.then(|| asker::hosts_running(hosts, processes))).flatten();
    let runs = |key: &str| running.as_ref().map(|running| running.keys.contains(key));
    let passed = (marked.iter().filter_map(|park| hosts_key(park, held)))
        .any(|key| runs(key) == Some(false));
    marked.retain(|park| may_be_woken(park, held, runs));
    let unread = running.and_then(|running| running.unread.filter(|_| passed));
    (marked, unread)
}

/// Whether `park`'s wake file is one the node writes for a desk, in
/// a folder this account alone may write ([`crate::wake::may_wake`]).
/// It is one of two. A holder's, beside the node's own holders'
/// folder `held`, where that holder still runs
/// ([`crate::steer::its_holder`]): that the holder is the one
/// holding the mark's session isn't looked at, nor whether its
/// program is parked, since one that runs reads the file when it
/// next parks. Or a host's ([`a_hosts`]), where `runs` says of the
/// key its shape gives that a host so keyed runs now
/// ([`asker::hosts_running`]), or can't say, as on a machine whose
/// processes can't be read, where the shape alone is taken. That
/// the host is the one holding the mark's session isn't looked at:
/// any host of that key that runs stands for it, as the harness
/// itself takes one. A mark that names any other file, or a
/// holder's or a host's whose holder or host is gone, wakes
/// nothing.
fn may_be_woken(park: &Parked, held: &Path, runs: impl Fn(&str) -> Option<bool>) -> bool {
    let read = match crate::steer::holder_of(&park.wake, held) {
        Some(_) => crate::steer::its_holder(&park.wake, held).is_some(),
        None => a_hosts(park).is_some_and(|key| runs(key) != Some(false)),
    };
    read && crate::wake::may_wake(park)
}

/// The key of the host `park`'s wake file is one of
/// ([`a_hosts`]), where it isn't a holder's beside `held`, which
/// is read as a holder's whatever its shape.
fn hosts_key<'a>(park: &'a Parked, held: &Path) -> Option<&'a str> {
    match crate::steer::holder_of(&park.wake, held) {
        Some(_) => None,
        None => a_hosts(park),
    }
}

/// The key of the host `park`'s wake file is one of, where the
/// file has the shape of the one a host of the harness's own keeps
/// for a session it holds parked: named `wake`, in a folder named
/// letter for letter for the mark's own session, in a folder whose
/// name is taken as the host's key, as the harness lays them
/// (`host-engine/<key>/<session>/wake`). Those three names are all
/// that is read of the path itself: nothing above them is held to
/// a name, and a link named for the session fits, the wake then
/// written through it to the folder it leads to.
/// [`crate::wake::may_wake`] holds the folder reached to this
/// account's alone and refuses a way to it on which another
/// account could put something else, as the store opens any
/// folder; a link named `wake` itself is replaced by the write,
/// never written through.
fn a_hosts(park: &Parked) -> Option<&str> {
    let folder = park.wake.parent()?;
    let fits = park.wake.file_name().is_some_and(|name| name == "wake")
        && folder.file_name()? == park.session.as_str();
    let key = folder.parent().and_then(Path::file_name)?.to_str()?;
    fits.then_some(key)
}

/// The marks parked cells among `claimants` are woken by, in the
/// order of `parks`: each that names the session of a cell its
/// quest's README lists in `realm`, as a desk's is, and answers to
/// that cell's address. A mark is found by its session, so of the
/// sessions parked at one address only the one a feeding chose is
/// woken for it. A cell that runs is never woken, whatever a mark
/// says.
fn wakes<'a>(parks: &'a [Parked], claimants: &[Claimant], realm: &str) -> Vec<&'a Parked> {
    let marks = |park: &&Parked| {
        let its =
            |cell: &&Claimant| !cell.live && cell.session == park.session && cell.listed(realm);
        claimants.iter().find(its).is_some_and(|cell| {
            let answers = |own: &String| own.eq_ignore_ascii_case(&cell.address);
            park.addresses.iter().any(answers)
        })
    };
    parks.iter().filter(marks).collect()
}

/// Wakes the desk's cell `park` marks for the question `id`, which
/// starts its turn on `each`, writing its wake file as a sender here
/// does ([`crate::wake::wake`]), and says in the log which way it
/// went.
fn wake_desked(park: &Parked, id: &str, each: &Desked) {
    let (cell, change) = (&each.fed.cell, each.fed.item.named().claim());
    match crate::wake::wake(park, id, Timestamp::now().as_millisecond()) {
        Ok(()) => said!("mycelium: woke desk cell {cell}, parked, for {change}"),
        Err(why) => said!(
            "mycelium: desk cell {cell}, parked, was fed {change} and couldn't be woken: {why}"
        ),
    }
}

/// The fyi feeding `item` to the cell at `address`, from `source`'s
/// receptor of `machine`, in words built from the item's fields alone;
/// none for an address that isn't letters and digits alone, the one
/// shape a session takes a fed signal to (the harness's `ONE_CELL`).
fn fed_draft(source: Source, machine: &str, address: &str, item: &Item) -> Option<Draft> {
    if address.is_empty() || !address.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return None;
    }
    let group = mesh::group_for(&format!("@{address}"))?;
    Some(Draft {
        from: stimuli::cell(source, machine),
        groups: vec![group],
        intent: Some(Intent::Fyi),
        text: item.words(source),
        re: None,
        realm: None,
        proposes: false,
    })
}

/// A record of `source`'s receptor in `folder`, kept by this process and
/// reading, so the node reads it as running.
#[cfg(test)]
pub(super) fn reading(folder: &Path, source: Source, realm: &str) {
    standing(folder, source, realm, receptor::State::Reading);
}

/// A record of `source`'s receptor in `folder`, kept by this process and
/// saying `state`.
#[cfg(test)]
pub(super) fn standing(folder: &Path, source: Source, realm: &str, state: receptor::State) {
    let now = Timestamp::now();
    let pid = std::process::id();
    let record = receptor::Record {
        source,
        realm: realm.to_owned(),
        state,
        since: now,
        read_at: now,
        every: 300,
        pid,
        started: receptor::started_at(pid),
        counts: receptor::Counts {
            hour: 1,
            today: 1,
            addressed: 1,
        },
    };
    receptor::write(folder, realm, record, &receptor::Here).expect("its record is kept");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_source_the_table_says_is_fed_from() {
        assert_eq!(
            feeding_sources(|_| true),
            [
                Source::Github,
                Source::Reviews,
                Source::Slack,
                Source::Calls
            ]
        );
        assert_eq!(
            feeding_sources(|source| source != Source::Github),
            [Source::Reviews, Source::Slack, Source::Calls],
            "a table leaving GitHub out still fed from it"
        );
        assert!(
            feeding_sources(|source| !matches!(
                source,
                Source::Github | Source::Reviews | Source::Slack | Source::Calls
            ))
            .is_empty(),
            "a table leaving all four out feeds"
        );
        assert!(
            feeding_sources(|_| false).is_empty(),
            "a silent table feeds nothing"
        );
    }

    #[test]
    fn a_node_says_the_desks_its_table_names_and_whether_any_is_fed() {
        for (folder, asks) in [(true, true), (true, false), (false, true), (false, false)] {
            assert_eq!(
                desks_said(0, folder, asks, 0),
                None,
                "a table naming no desk had a line said of its desks"
            );
        }
        assert_eq!(
            desks_said(1, true, true, 1).as_deref(),
            Some("desks the person's table names: 1, fed from what this node's receptors say"),
            "a desk that can be fed isn't said so as the node starts"
        );
        assert_eq!(
            desks_said(2, true, false, 0).as_deref(),
            Some(
                "desks the person's table names: 2, and none is fed, since the table says no \
                 source a desk is fed from"
            ),
            "desks a table can't feed aren't said unfed, with why"
        );
        assert_eq!(
            desks_said(2, true, true, 0).as_deref(),
            Some(
                "desks the person's table names: 2, and none is fed, since no source the table \
                 says can say an author a desk names"
            ),
            "desks whose authors no source the table says can say aren't said unfed, with why"
        );
        assert_eq!(
            desks_said(3, true, true, 2).as_deref(),
            Some(
                "desks the person's table names: 3, 2 of them fed from what this node's \
                 receptors say, the rest naming no author a source the table says can say"
            ),
            "desks only some of which can be fed aren't said so, with how many"
        );
        for asks in [true, false] {
            assert_eq!(
                desks_said(3, false, asks, 3).as_deref(),
                Some(
                    "desks the person's table names: 3, and none is fed, since this node has no \
                     receptors' folder"
                ),
                "desks of a node with no receptors' folder aren't said unfed, with why"
            );
        }
    }

    #[test]
    fn a_later_source_defers_and_neither_host_of_changes_to_the_other() {
        use Source::{Calls, Github, Mail, Reviews, Slack};
        assert!(
            !fed_before(Github, Reviews) && !fed_before(Reviews, Github),
            "of GitHub's and the reviews receptor's, one defers to the other"
        );
        for asks in [Github, Reviews] {
            for later in [Slack, Calls] {
                assert!(fed_before(asks, later), "{later:?} defers to {asks:?}");
                assert!(!fed_before(later, asks), "{asks:?} defers to {later:?}");
            }
            assert!(!fed_before(asks, asks), "{asks:?} defers to itself");
        }
        assert!(fed_before(Slack, Calls) && !fed_before(Calls, Slack));
        assert!(
            !fed_before(Mail, Slack) && !fed_before(Github, Mail),
            "a source that is never fed from is fed before another, or after"
        );
    }

    #[tokio::test]
    async fn only_a_running_receptors_sound_items_are_read() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("receptors");
        let now = Timestamp::now();
        let asked = [(
            feed::Named::Change("jsama/tern".to_owned(), 12),
            feed::Reason::ReviewAsked,
        )];
        feed::write(&folder, Source::Github, "work", &asked, now).expect("kept");
        let read = || read_items(folder.clone(), vec![Source::Github], "work".to_owned(), now);
        assert!(
            read().await.is_empty(),
            "a receptor with no record feeds nothing"
        );

        reading(&folder, Source::Github, "work");
        let items = read().await;
        assert_eq!(
            items
                .iter()
                .map(|(_, items)| items.len())
                .collect::<Vec<_>>(),
            [1],
            "a running receptor's item is read"
        );

        // The same record, its process since ended, reads off.
        let mut ended = std::process::Command::new("true")
            .spawn()
            .expect("a process runs");
        ended.wait().expect("it ended");
        let record = receptor::file(&folder, Source::Github);
        let mut gone: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&record).expect("kept")).expect("json");
        gone["pid"] = ended.id().into();
        std::fs::write(&record, gone.to_string()).expect("planted");
        assert!(
            read().await.is_empty(),
            "a receptor that reads off still fed what it last named"
        );
        reading(&folder, Source::Github, "work");

        std::fs::write(feed::file(&folder, Source::Github), b"{ not whole").expect("planted");
        assert!(
            read().await.is_empty(),
            "an unsound file is left out, not read as none"
        );
        std::fs::remove_file(feed::file(&folder, Source::Github)).expect("gone");
        assert_eq!(
            read().await,
            [(Source::Github, Vec::new())],
            "a file gone holds none"
        );
    }

    #[test]
    fn a_fed_item_goes_to_its_one_cell_from_the_receptor_alone() {
        let item = Item::new(
            feed::Named::Change("jsama/tern".to_owned(), 12),
            feed::Reason::ReviewAsked,
            "2026-11-18T08:00:00Z".parse().expect("a time"),
        );
        let draft = fed_draft(Source::Github, "kestrel", "7M6JKG", &item).expect("a draft");
        assert_eq!(draft.from, "github@kestrel");
        assert_eq!(
            draft
                .groups
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            vec!["peer.7m6jkg".to_owned()],
            "to that one cell alone"
        );
        assert_eq!(draft.intent, Some(Intent::Fyi));
        assert_eq!(draft.text, item.words(Source::Github));
        for address in ["7M6JKG/elsewhere", "7M6JKG.x", "", "7M6 JKG"] {
            assert!(
                fed_draft(Source::Github, "kestrel", address, &item).is_none(),
                "{address:?} is no one cell, so is fed nothing"
            );
        }
    }
}
