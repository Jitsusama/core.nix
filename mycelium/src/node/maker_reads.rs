//! What an agents' machine's cells sense, read for it by the machine that
//! made it.
//!
//! An agents' machine reads no outside source itself: the person's sign-ins
//! are at the machine they work at, and that machine's node reads for its
//! machines what each asks of ([`super::sensed`]'s machines). So where this
//! node reads for itself which machine made it
//! ([`Shared::reads_its_maker`]), it asks that machine, over the link
//! reaching it, of each unit its cells sense that no receptor here
//! reads ([`crate::link::starts::Asks::senses`]), and takes what it
//! is told as it takes what a receptor here finds: each cell that
//! senses a unit that moved is told, as it is at home. A receptor
//! here reads a unit only where a line said here told it of late
//! ([`unread`]), so one its reader refuses stays its maker's to read,
//! and one a lane alone moved that a parked cell senses is its
//! maker's to say too, since only that word wakes the cell.
//!
//! One ask at a time a source, each unit at the strictest fence of
//! the cells here that sense it, as this node judged them. What that
//! end answers is told no cell held stricter than the fence it was
//! asked for, which waits on an answer at its own
//! ([`super::sensed::Tray::told_by_maker`]). That end
//! holds an ask until something moves, and the link paces one ask of
//! a source a minute after the last; an ask that fails is asked again
//! after a wait of its own, drawn from half to the whole of a minute
//! doubling to half an hour, so a maker that refuses or is away is
//! asked ever more slowly. A source cells here sense nothing of any
//! more is asked of once of none of its units, so that end lets go
//! of what it kept for this machine then, not once its ask lapses. As
//! what cells sense here moves, or the fence a unit is asked at
//! does, as where a stricter cell comes to sense what a looser one
//! senses ([`super::sensing::Sensing::asked_moves`]), or a receptor
//! here comes or goes or
//! comes to read other units than it did, judged as it says how it
//! stands, each source's ask is made again from the count 0, so a cell that
//! comes to sense a unit is told what it holds; one made again while
//! its source's asks fail waits what is left of the wait, so a cover
//! that moves often asks no faster nor slower. Lines that couldn't be
//! taken are asked of again, not passed, after the waits of an ask
//! that failed. A unit that end says is shut at the fence it was
//! asked at is asked of no more, and each cell here held as strictly
//! is refused it, saying so
//! ([`super::sensing::Sensing::shut_by_maker`]), and what was kept
//! of it is let go, so a cell that comes to sense it is told nothing
//! older than that end's word; the fence asked is
//! the strictest of the cells that sense it, so once those are
//! refused a looser cell's sense is asked of again. Such a unit is
//! asked of again as a cell here comes to sense it anew, and every
//! one as that end answers again after asks of it failed, since it
//! may have started again and read its table anew. Every one is
//! asked of again too as a new link reaches that end: where every
//! unit of a source is shut no ask of it stands to fail, so an end
//! that started again, and may judge this machine's fences anew, is known
//! by its link alone. One a cell here is refused is asked of at once
//! then, with no gathering, and its cells stay refused till the answer:
//! a reason to ask is no word that it is open
//! ([`super::sensing::Sensing::let_go_of_maker`]). And each one a cell
//! here is refused is asked of again
//! ten to fifteen minutes after that end last said it is shut, drawn once a
//! word so agents' machines it refused together ask apart, since its table,
//! or its judgement of this machine's fences, may move without its starting
//! again: said shut once more, it is asked of again as long on, drawn anew;
//! answered without that word, at the fence it was shut at or stricter, it
//! is let go, and each cell refused it senses it once more
//! ([`super::sensing::Sensing::opened_by_maker`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::Value;
use tokio::task::JoinHandle;
use tokio::time::Instant;

use super::Shared;
use super::sensing::{LONGEST_WHY, ToMaker, cut};
use crate::declared::Kind;
use crate::sense::{Unit, kept};
use crate::store::Store;
use crate::wire::Response;

mod unread;

/// The wait after the first ask in a row that failed.
const FAILED_FIRST: Duration = Duration::from_secs(60);

/// The longest wait between asks that fail, however many in a row:
/// drawn from half of it to all of it, 22.5 min on the mean, so a
/// maker away for a day is asked about sixty-four times in it a
/// source, ninety-six at the most.
const FAILED_MOST: Duration = Duration::from_secs(30 * 60);

/// How many asks in a row have failed, by source, and when the next
/// is due, kept across the asks made again so a wait isn't begun
/// over as what is asked moves: one made again waits what is left.
type Failing = Arc<Mutex<BTreeMap<String, (u32, Instant)>>>;

/// The ask of one source standing, and of what.
struct Asking {
    /// The machine asked.
    maker: String,
    /// What it is asked of.
    to: ToMaker,
    /// The task asking it.
    task: JoinHandle<()>,
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Asks the machine that made this one to read what cells here
    /// sense, a task a source, until the node ends; each made again
    /// as what it is asked of moves, a unit or the fence one is asked
    /// at ([`super::sensing::Sensing::asked_moves`]), and as a unit of its source
    /// comes to be asked of again though its ask reads the same
    /// ([`super::sensing::Sensing::asked_again`]), since the task
    /// stopped asking of it as it was said to be shut: as its time
    /// comes, and as it is let go while a cell is refused it, which
    /// [`super::sensing::Sensing::shut_said_again`] tells. Where this node reads no machine
    /// as its maker, as at the machine the person works at, nothing
    /// is asked.
    pub(super) async fn read_through_maker(self) {
        let mut told = self.sensing.told();
        let mut moved = self.sensing.asked_moves();
        let mut receptors = self.said.receptors.subscribe();
        let mut links = Some(self.asks.taken_moved());
        let mut linked = self.makers_link();
        let mut asking: BTreeMap<String, Asking> = BTreeMap::new();
        let failing = Failing::default();
        let mut again = false;
        self.let_go_of_makers_before();
        loop {
            let wanted = self.asked_of_maker();
            let due: BTreeSet<String> = if again {
                let units = self.sensing.asked_again().into_iter();
                units.map(|(unit, _)| unit.source().to_owned()).collect()
            } else {
                BTreeSet::new()
            };
            let asked = asking
                .iter()
                .map(|(source, held)| (held.maker.as_str(), source.as_str()));
            for (maker, source) in let_go(asked, wanted.as_ref()) {
                tokio::spawn(self.clone().let_maker_go(maker, source));
            }
            asking.retain(|source, held| {
                let stands = wanted.as_ref().is_some_and(|(maker, asked)| {
                    *maker == held.maker && asked.get(source) == Some(&held.to)
                }) && !due.contains(source);
                if !stands {
                    held.task.abort();
                }
                stands
            });
            if let Some((maker, asked)) = wanted {
                for (source, to) in asked {
                    if asking.contains_key(&source) {
                        continue;
                    }
                    let asks = self.clone().ask_maker_of(
                        maker.clone(),
                        source.clone(),
                        to.clone(),
                        Arc::clone(&failing),
                    );
                    let task = tokio::spawn(asks);
                    let maker = maker.clone();
                    asking.insert(source, Asking { maker, to, task });
                }
            }
            again = false;
            tokio::select! {
                () = until(self.sensing.shut_asked_again_at()) => again = true,
                () = self.sensing.shut_said_again() => again = true,
                gone = told.changed() => if gone.is_err() { break },
                gone = moved.changed() => if gone.is_err() { break },
                gone = receptors.changed() => if gone.is_err() { break },
                gone = taken(&mut links) => {
                    if gone {
                        links = None;
                    } else if relinked(&mut linked, self.makers_link()) {
                        self.let_go_on_a_new_link();
                    }
                }
            }
        }
        for held in asking.into_values() {
            held.task.abort();
        }
    }

    /// The number of the link that reaches the machine that made
    /// this one now, none where none does or none is read as it.
    fn makers_link(&self) -> Option<u64> {
        let maker = self.reads_its_maker().ok()?;
        let reached = self.asks.reached_by().into_iter();
        reached
            .filter(|(machine, _)| *machine == maker)
            .map(|(_, link)| link)
            .next()
    }

    /// Forgets what rested here as shut by a machine that is this
    /// one's maker no more
    /// ([`super::sensing::Sensing::shut_by_maker_alone`]), as what asks
    /// the maker starts: no answer of the maker read now would open it.
    fn let_go_of_makers_before(&self) {
        let maker = self.reads_its_maker().ok();
        let let_go = self.sensing.shut_by_maker_alone(maker.as_deref());
        if let_go > 0 {
            said!(
                "mycelium: {let_go} units rested as shut by a machine that isn't the one that \
                 made this room now, so each is forgotten and cells here sense it once more"
            );
            self.said.sessions_said();
        }
    }

    /// Lets go of each unit the machine that made this one said is
    /// shut, as a new link reaches it ([`relinked`]).
    fn let_go_on_a_new_link(&self) {
        if let Ok(maker) = self.reads_its_maker() {
            let again = format!("a new link reaches {maker}");
            self.shut_let_go(&maker, &again);
        }
    }

    /// The machine that made this one and what it is to be asked to
    /// read, by source: each unit cells here sense that no receptor
    /// here reads ([`unread::left_to_maker`]), and of what nodes read
    /// of themselves, only what the maker keeps. None where this node
    /// reads no machine as its maker.
    fn asked_of_maker(&self) -> Option<(String, BTreeMap<String, ToMaker>)> {
        let maker = self.reads_its_maker().ok()?;
        let mut asked = self.sensing.asked_of_maker();
        let held = self
            .receptors
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let standing: Vec<_> = held.values().cloned().collect();
        drop(held);
        let parked = self.sensing.parked();
        unread::left_to_maker(&mut asked, &standing, (&self.sensing.tray, &parked));
        // Of what a node reads of itself, only what the maker keeps is
        // the maker's to say: what this node keeps it says itself.
        for (source, to) in &mut asked {
            if !kept::reads(source) {
                continue;
            }
            let makers = |unit: &String| {
                Unit::parse(unit).is_ok_and(|unit| kept::kept_by(&unit) == Some(&maker[..]))
            };
            to.units.retain(makers);
            to.fences.retain(|unit, _| makers(unit));
        }
        asked.retain(|_, to| !to.units.is_empty());
        Some((maker, asked))
    }

    /// Asks `maker` to read `to` of `source` for this machine, again and
    /// again from the count 0, taking each line it says, until none
    /// of its units is left open or the task is let go. Where the
    /// asks of `source` before it were failing, as `failing` keeps,
    /// it waits first as the next of them would have.
    async fn ask_maker_of(self, maker: String, source: String, to: ToMaker, failing: Failing) {
        let ToMaker {
            mut units,
            mut fences,
        } = to;
        let (mut failed, due) = failed_of(&failing, &source);
        if let Some(due) = due {
            tokio::time::sleep_until(due).await;
        }
        let mut after = 0;
        while !units.is_empty() {
            let asked = units.clone();
            let answer = (self.asks)
                .senses(&maker, &source, asked, after, fences.clone())
                .await;
            let why = match answer {
                Ok(Response::MachineSensed { lines, count, shut }) => {
                    if !shut.is_empty() {
                        let kept = self.sensing.shut_by_maker(&maker, &shut, &fences);
                        units.retain(|unit| !shut.contains(unit));
                        fences.retain(|unit, _| !shut.contains(unit));
                        said!(
                            "mycelium: {maker} opens {} of the units of {source} cells here \
                             sense to no room at the fence they are asked at, so each cell \
                             here held as strictly is refused them",
                            shut.len()
                        );
                        if kept {
                            self.said.sessions_said();
                        }
                    }
                    let opened = self.sensing.opened_by_maker(&maker, &units, &fences);
                    if opened > 0 {
                        said!(
                            "mycelium: {maker} answers {opened} of the units of {source} it \
                             said were shut to cells here, so each cell here senses them \
                             once more"
                        );
                        self.said.sessions_said();
                    }
                    match self.take_from_maker(&source, lines, &fences).await {
                        Ok(()) => {
                            if failed > 0 {
                                said!(
                                    "mycelium: {maker} answers again what it reads of \
                                     {source} here"
                                );
                                let again = format!("{maker} answers again");
                                self.shut_let_go(&maker, &again);
                            }
                            (after, failed) = (count, 0);
                            keep_failed(&failing, &source, 0, None);
                            continue;
                        }
                        Err(why) => format!("what it read wasn't taken here: {why}"),
                    }
                }
                Ok(_) => "it answered as none of it is answered".to_owned(),
                Err(why) => why,
            };
            failed = failed.saturating_add(1);
            let wait = waited(failed);
            let due = Instant::now() + wait;
            keep_failed(&failing, &source, failed, Some(due));
            if failed == 1 {
                said!(
                    "mycelium: what {maker} reads of {source} for this room wasn't had, \
                     so it is asked again in {} s, then ever more slowly to half an hour \
                     while it fails, said once till it answers: {}",
                    wait.as_secs(),
                    cut(&why, LONGEST_WHY)
                );
            }
            tokio::time::sleep_until(due).await;
        }
    }

    /// Asks `maker` of none of `source`'s units, which cells here
    /// sense no more of, so it ends the ask it holds of them and keeps
    /// nothing that ask kept for this machine, rather than hold it up to
    /// an hour. One that fails is let be: that ask lapses within the
    /// hour all the same.
    async fn let_maker_go(self, maker: String, source: String) {
        let none = (self.asks).senses(&maker, &source, Vec::new(), 0, BTreeMap::new());
        let _ = none.await;
    }

    /// Lets go of each unit `maker` said is shut, as it answers again
    /// after asks of it failed or a new link reaches it, which
    /// `again` says, waking the gathering so each no cell is refused
    /// is asked of once more as cells sense it; one a cell is refused
    /// is asked of by [`Self::read_through_maker`] at once.
    fn shut_let_go(&self, maker: &str, again: &str) {
        let let_go = self.sensing.let_go_of_maker(maker);
        if let_go > 0 {
            said!(
                "mycelium: {again}, so the {let_go} units it said are shut to cells \
                 here are asked of it once more"
            );
            self.said.sessions_said();
        }
    }

    /// Takes `lines`, what the machine that made this one read of
    /// `source` for it, as [`super::sensed::Tray::found`] does but as
    /// no reading made here ([`super::sensed::Tray::told_by_maker`]),
    /// on a thread of its own, telling each cell fed: none held
    /// stricter than the fence `asked` says a line's unit, or one
    /// above it, was asked at and answered.
    async fn take_from_maker(
        &self,
        source: &str,
        lines: Vec<Value>,
        asked: &BTreeMap<String, Kind>,
    ) -> Result<(), String> {
        if lines.is_empty() {
            return Ok(());
        }
        let sensing = Arc::clone(&self.sensing);
        let now = jiff::Timestamp::now().as_millisecond();
        let (of, asked) = (source.to_owned(), asked.clone());
        let taking = move || sensing.tray.told_by_maker(&of, &lines, now, &asked);
        let found = tokio::task::spawn_blocking(taking)
            .await
            .map_err(|error| format!("{}: {error}", crate::sense::TAKING_FAILED))??;
        self.tie_fed(source, &found.fed, now);
        self.keep_fed().await;
        self.rest_tray().await;
        Ok(())
    }
}

/// Whether a link's take of asks moved, as `links` says: true where
/// its teller is gone, so it is heard no more; never where none is.
async fn taken(links: &mut Option<tokio::sync::watch::Receiver<u64>>) -> bool {
    match links {
        Some(links) => links.changed().await.is_err(),
        None => std::future::pending().await,
    }
}

/// The ask of each source in `asked`, by the machine it was asked of
/// and the source, that stands for nothing in `wanted`: where cells
/// here let go of every unit of it, another machine made this one,
/// or none does. Each is what that machine is told to keep no more.
fn let_go<'a>(
    asked: impl IntoIterator<Item = (&'a str, &'a str)>,
    wanted: Option<&(String, BTreeMap<String, ToMaker>)>,
) -> Vec<(String, String)> {
    let stands = |maker: &str, source: &str| {
        wanted.is_some_and(|(asked_of, asked)| asked_of == maker && asked.contains_key(source))
    };
    let left = asked
        .into_iter()
        .filter(|(maker, source)| !stands(maker, source));
    left.map(|(maker, source)| (maker.to_owned(), source.to_owned()))
        .collect()
}

/// Waits till `at`, or for ever where it is none.
async fn until(at: Option<Instant>) {
    match at {
        Some(at) => tokio::time::sleep_until(at).await,
        None => std::future::pending().await,
    }
}

/// Whether `now`, the number of the link reaching the machine that
/// made this one, is a link other than `last`, the one last read,
/// keeping it as the last: a number is given once, so another is a
/// new link. None, no link reaching it, is no new link, and the one
/// before is kept, so the next link is new beside it.
fn relinked(last: &mut Option<u64>, now: Option<u64>) -> bool {
    let Some(now) = now else {
        return false;
    };
    let new = *last != Some(now);
    *last = Some(now);
    new
}

/// How many asks of `source` in a row have failed, as `failing` keeps,
/// and when the next is due; none where none has.
fn failed_of(failing: &Failing, source: &str) -> (u32, Option<Instant>) {
    let failing = failing.lock().unwrap_or_else(PoisonError::into_inner);
    failing
        .get(source)
        .map_or((0, None), |(failed, due)| (*failed, Some(*due)))
}

/// Keeps that `failed` asks of `source` in a row have failed and the
/// next is `due`, nothing kept where none has.
fn keep_failed(failing: &Failing, source: &str, failed: u32, due: Option<Instant>) {
    let mut failing = failing.lock().unwrap_or_else(PoisonError::into_inner);
    match due {
        Some(due) if failed > 0 => failing.insert(source.to_owned(), (failed, due)),
        _ => failing.remove(source),
    };
}

/// How long to wait before asking again after `failed` asks in a row
/// failed: drawn evenly from half the whole to the whole, the whole
/// [`FAILED_FIRST`] doubling with each to [`FAILED_MOST`], as every
/// retry toward an agents' machine draws its waits, so machines that failed
/// in one instant, as when their maker started again, ask apart.
fn waited(failed: u32) -> Duration {
    let doubled = failed.saturating_sub(1).min(5);
    let whole = (FAILED_FIRST * (1 << doubled)).min(FAILED_MOST);
    let drawn = mixed(jiff::Timestamp::now().subsec_nanosecond().unsigned_abs()) % 1000;
    whole / 2 + whole / 2 * drawn / 1000
}

/// `seed` with each bit stirred into the rest, by the last step of
/// the 32-bit Murmur hash, beside this process's number.
pub(super) fn mixed(seed: u32) -> u32 {
    let mut mixed = seed ^ std::process::id();
    mixed ^= mixed >> 16;
    mixed = mixed.wrapping_mul(0x85eb_ca6b);
    mixed ^= mixed >> 13;
    mixed = mixed.wrapping_mul(0xc2b2_ae35);
    mixed ^ (mixed >> 16)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::json;
    use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader, DuplexStream};
    use tokio::io::{Lines, ReadHalf, WriteHalf};

    use super::*;
    use crate::link::carried::{Carries, Newer, to_link};
    use crate::node::Processes;
    use crate::node::tests::holding_skiff;
    use crate::store::memory::Memory;

    // What a cell is told of a line asked for a looser one.
    mod fenced;
    // What it asks again of a unit kept as shut and let go.
    mod kept_shut;
    // What it asks of a source its own receptor reads.
    mod unread;

    /// How long a case waits on what should come at once.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// What the end of a link carried to a node reads of what the node
    /// asks through it.
    type Hears = Lines<BufReader<ReadHalf<DuplexStream>>>;

    /// Skiff's node with a link carried to it reaching wren.
    struct Carried {
        skiff: Shared<Memory>,
        /// What the link's end hears the node ask of wren.
        hears: Hears,
        /// Where the link's end answers it.
        answering: WriteHalf<DuplexStream>,
        /// The node's end of the link, which ends once the link's end
        /// says no more.
        carrying: JoinHandle<()>,
    }

    /// Skiff's node in `folder`, with a link another process carries to
    /// it reaching wren, which carries what a machine senses.
    async fn carrying_wren(folder: &Path) -> Carried {
        let processes = Processes::Folder("/nowhere/proc".into());
        carried_to_wren(holding_skiff(folder, Memory::default(), None, processes)).await
    }

    /// `skiff` with a link another process carries to it reaching
    /// wren, which carries what a machine senses.
    async fn carried_to_wren(skiff: Shared<Memory>) -> Carried {
        let (node_end, link_end) = tokio::io::duplex(4096);
        let (reading, writing) = tokio::io::split(node_end);
        let asks = skiff.asks.clone();
        let carrying = tokio::spawn(async move {
            let taking = |_| Err("this node takes nothing handed".to_owned());
            let carries = Carries::of([(Newer::Senses, true)]);
            let lines = BufReader::new(reading).lines();
            to_link(&asks, ("wren", carries), lines, writing, taking).await;
        });
        let (hearing, answering) = tokio::io::split(link_end);
        let mut hears = BufReader::new(hearing).lines();
        let said: Value = serde_json::from_str(&heard(&mut hears).await).expect("it reads");
        assert_eq!(said, json!({"Ok": "Carrying"}), "the node carries it");
        Carried {
            skiff,
            hears,
            answering,
            carrying,
        }
    }

    /// The next line the link's end hears from the node.
    async fn heard(hears: &mut Hears) -> String {
        let said = tokio::time::timeout(PATIENCE, hears.next_line()).await;
        let said = said.expect("the node says it in time");
        said.expect("its line is read").expect("a line")
    }

    // What is let go is what the machine asked is told to keep no
    // more, so a pair let go wrongly would end an ask cells here still
    // need, and one missed would keep a maker reading for an hour.
    #[test]
    fn an_ask_of_a_source_cells_here_let_go_or_another_maker_reads_is_let_go() {
        let to = ToMaker {
            units: vec!["changes/tern/1".to_owned()],
            fences: BTreeMap::new(),
        };
        let wanted = (
            "wren".to_owned(),
            BTreeMap::from([("changes".to_owned(), to)]),
        );
        let asked = [("wren", "changes"), ("wren", "refs"), ("skiff", "changes")];
        let left = |source: &str, maker: &str| (maker.to_owned(), source.to_owned());
        assert_eq!(
            let_go(asked, Some(&wanted)),
            vec![left("refs", "wren"), left("changes", "skiff")],
            "a source no cell here senses, or asked of a machine that made this one no \
             more, is let go at the machine it was asked of"
        );
        assert_eq!(
            let_go(asked, None),
            vec![
                left("changes", "wren"),
                left("refs", "wren"),
                left("changes", "skiff"),
            ],
            "and every one is where no machine is read as this one's maker"
        );
    }

    // A source cells here sense no more of is told to the machine that
    // made this one as an ask of none of its units, which ends the ask
    // that machine holds of it at once rather than within the hour. One
    // that fails is let be, since the held ask lapses all the same.
    #[tokio::test]
    async fn a_source_let_go_is_asked_of_its_maker_as_none_of_it_and_a_failure_let_be() {
        let dir = tempfile::tempdir().expect("a folder");
        let Carried {
            skiff,
            mut hears,
            mut answering,
            carrying,
        } = carrying_wren(dir.path()).await;
        let (wren, changes) = ("wren".to_owned(), "changes".to_owned());
        let letting = tokio::spawn(skiff.clone().let_maker_go(wren, changes));

        let asked: Value = serde_json::from_str(&heard(&mut hears).await).expect("it reads");
        let ask = asked
            .get("ask")
            .and_then(Value::as_u64)
            .expect("the ask's number");
        let none = json!({"Senses": {"source": "changes", "units": [], "after": 0}});
        assert_eq!(
            asked,
            json!({"ask": ask, "asked": none}),
            "wren is asked of none of the source's units, from the count 0"
        );
        let refused = json!({"ask": ask, "reply": {"Err": "wren holds no ask"}});
        let line = format!("{refused}\n");
        answering
            .write_all(line.as_bytes())
            .await
            .expect("the link answers");

        let ended = tokio::time::timeout(PATIENCE, letting).await;
        ended
            .expect("an ask wren refuses ends the letting go in time")
            .expect("and ends it whole");
        answering.shutdown().await.expect("the link says no more");
        let rest = tokio::time::timeout(PATIENCE, hears.next_line()).await;
        let rest = rest.expect("the node's end hangs up in time");
        assert_eq!(
            rest.expect("its end is read"),
            None,
            "wren is asked no more"
        );
        let carried = tokio::time::timeout(PATIENCE, carrying).await;
        carried
            .expect("the node's end ends in time")
            .expect("and ends whole");
    }

    #[test]
    fn an_ask_that_fails_waits_half_to_all_of_a_minute_doubling_to_half_an_hour() {
        let cases = [
            (0, 60),
            (1, 60),
            (2, 120),
            (3, 240),
            (5, 960),
            (6, 1800),
            (u32::MAX, 1800),
        ];
        for (failed, whole) in cases {
            for _ in 0..64 {
                let wait = waited(failed).as_secs_f64();
                assert!(
                    (f64::from(whole) / 2.0..=f64::from(whole)).contains(&wait),
                    "after {failed} failed, {wait} s is drawn from half of {whole} s to it"
                );
            }
        }
    }

    #[test]
    fn a_link_is_new_where_its_number_is_not_the_last_read() {
        let mut last = None;
        assert!(!relinked(&mut last, None), "no link yet is no new link");
        assert_eq!(last, None);
        assert!(relinked(&mut last, Some(7)), "the first link is new");
        assert!(!relinked(&mut last, Some(7)), "the same link is not new");
        assert!(!relinked(&mut last, None), "a link gone is no new link");
        assert_eq!(last, Some(7), "the link gone is kept as the last");
        assert!(!relinked(&mut last, Some(7)), "that link back is not new");
        assert!(relinked(&mut last, Some(9)), "another number is a new link");
        assert_eq!(last, Some(9));
    }

    #[test]
    fn a_link_numbered_lower_or_zero_is_new_beside_the_last() {
        let mut last = Some(9);
        assert!(relinked(&mut last, Some(3)), "a lower number is new");
        assert_eq!(last, Some(3), "and is kept as the last");
        assert!(relinked(&mut last, Some(0)), "zero is a number too");
        assert!(!relinked(&mut last, Some(0)), "the same zero is not new");
        let mut none = None;
        assert!(relinked(&mut none, Some(0)), "zero first is new");
    }

    #[tokio::test(start_paused = true)]
    async fn a_take_is_heard_till_its_teller_is_gone_and_then_never() {
        let (tell, hear) = tokio::sync::watch::channel(0_u64);
        let mut links = Some(hear);
        tell.send(1).expect("a teller with a hearer sends");
        assert!(!taken(&mut links).await, "a take moved, the teller here");
        drop(tell);
        assert!(taken(&mut links).await, "the teller gone is said as gone");
        let mut none: Option<tokio::sync::watch::Receiver<u64>> = None;
        let never = tokio::time::timeout(Duration::from_secs(3600), taken(&mut none));
        assert!(never.await.is_err(), "nothing heard is never said");
    }
}
