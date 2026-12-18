//! Everything Agents' rows are made from, as each source last told it:
//! the node's sessions, its quests and teams, what they landed and the
//! machine's queue, what Joel read of those landings, the to-do daemon's to-dos,
//! the windows daemon's windows, spend-watch's collection and budgets,
//! the harness's list of orchestrators and of sessions to reopen, what
//! Joel said of those, and whether the shell says the screen is shared.
//! Each source changes its own part, and `made` makes every record from
//! all of them.
//!
//! Long because its cases are near half of it: each feeds several sources
//! at once to show how they meet in one record, which only this file can.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use daemon_serve::watch::Held;
use serde_json::Value;

use crate::answered::{self, Answer, Waiting};
use crate::arranged_from::{ArrangedFrom, Unmoved};
use crate::arrangement::{self, Arrangement, Desk};
use crate::called::Called;
use crate::carried::Carried;
use crate::cell_spend;
use crate::cells;
use crate::clock;
use crate::closed;
use crate::drawer;
use crate::floor::Floor;
use crate::inboxes;
use crate::joels::JoelCan;
use crate::kept_places::KeptPlaces;
use crate::landed::{self, Reading};
use crate::portals;
use crate::receipts;
use crate::recent;
use crate::reopen::{self, Kept};
use crate::row::{self, Known, Laying, Row, Shown, Words};
use crate::seen::Seen;
use crate::served::{self, Drawn, Served, Tier};
use crate::session::{self, Lives, Session};
use crate::shape;
use crate::shut;
use crate::starts;
use crate::starts_stopped::Stood;
use crate::talks::{self, Talk};
use crate::unjoined;
use crate::wants;
use crate::windows;

/// How long after a write of the places fails it's tried again, in ms:
/// soon enough that a let-go isn't lost to a reboot, seldom enough that
/// a full disk isn't asked every moment.
const WRITE_AGAIN_MS: u64 = 10_000;

/// How long a failed write of the places that lasts goes before the
/// journal hears it again, in ms, so a disk full for a day isn't one
/// line lost among the day's.
const SAY_AGAIN_MS: u64 = 3_600_000;

/// How long the rows may go unmade, in ms, however still everything they
/// read stands: what they read from the disk has no source to say it
/// moved, and a minute's make of them costs next to nothing.
const REMADE_WITHIN_MS: i64 = 60_000;

/// How long `ms` lasted, in words: seconds under two minutes, else
/// whole minutes.
fn lasted(ms: u64) -> String {
    if ms < 120_000 {
        format!("{} s", ms / 1_000)
    } else {
        format!("{} min", ms / 60_000)
    }
}

/// A write of the places that failed, while memory holds more than
/// their file does.
#[derive(Clone, Debug, PartialEq)]
pub struct Unwritten {
    /// Why the last try failed.
    pub why: String,
    /// When the file fell behind, in ms since the epoch.
    pub since: u64,
    /// When the journal last heard that it was behind.
    pub said: u64,
}

/// What the journal hears of a write of the places to `path` at `at`
/// that failed with `why`, or succeeded with none, after the writes
/// before it left `was` unwritten, and what's left unwritten after it:
/// a failure once until its error changes, so a full disk isn't
/// journalled at every try, and again each [`SAY_AGAIN_MS`] it lasts,
/// or at once if the wall clock stepped back past when it was said, which
/// would otherwise hush it for as long as the clock stepped; then once
/// more on success, saying how long the file was behind, or that the
/// clock stepped back when it fell behind at a time still to come, as
/// how long it lagged can't be told. A failure lasting is never behind
/// since a time still to come (its `since` is no later than now), as
/// after such a step, so how long reads no shorter than the step makes
/// it.
fn write_heard(
    path: &Path,
    why: Option<&str>,
    was: Option<&Unwritten>,
    at: u64,
) -> (Option<String>, Option<Unwritten>) {
    let Some(why) = why else {
        let heard = was.map(|was| {
            if at < was.since {
                return format!(
                    "agents: kept {} again, the clock stepped back",
                    path.display()
                );
            }
            let behind = lasted(at - was.since);
            format!("agents: kept {} again, {behind} behind", path.display())
        });
        return (heard, None);
    };
    let since = was.map_or(at, |was| was.since.min(at));
    let left = |said| {
        Some(Unwritten {
            why: why.to_owned(),
            since,
            said,
        })
    };
    match was {
        Some(was) if was.why == why && at < was.said => (
            Some(format!(
                "agents: still can't keep {}, the clock stepped back: {why}",
                path.display()
            )),
            left(at),
        ),
        Some(was) if was.why == why && at.saturating_sub(was.said) < SAY_AGAIN_MS => {
            (None, left(was.said))
        }
        Some(was) if was.why == why => {
            let behind = lasted(at.saturating_sub(since));
            let heard = format!(
                "agents: still can't keep {}, {behind} behind: {why}",
                path.display()
            );
            (Some(heard), left(at))
        }
        _ => (
            Some(format!("agents: can't keep {}: {why}", path.display())),
            left(at),
        ),
    }
}

/// Whether the node's watch of its sessions, and of its carries, has
/// answered with its records and has not gone away since. Until then
/// the list held is an empty one or the last, and no reading of now,
/// which Health's Cells and Carried tell from a node with none stuck
/// and none carried (health.rs).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Answered {
    pub sessions: bool,
    pub carries: bool,
    /// Whether the sessions' list was a reading as its watch last went
    /// away: the last word of it, which a place that keeps its rows
    /// while the node is away may go on saying, and a list never read
    /// has none of.
    pub sessions_left: bool,
}

/// What each source last said.
#[derive(Default)]
pub struct Inputs {
    pub words: Words,
    /// The node's `session` records.
    pub sessions: Held,
    /// Which of the node's lists Health judges are a reading of now
    /// (`Answered`).
    pub answered: Answered,
    /// The node's `job` records, each job of the machine's queue.
    pub jobs: Held,
    /// The node's `landing` records, what the realm's sessions landed.
    pub landings: Held,
    /// The landings seen in a session's presence, which outlive it
    /// (seen.rs).
    pub seen: Seen,
    /// The node's `quest` records, which say how a closed orchestrator
    /// reopens and which hypha each branches from.
    pub quests: Held,
    /// What of those Joel has read.
    pub read: Reading,
    /// The node's `talk` records, Joel's talks with each session.
    pub talks: Held,
    /// The node's `team` records, each orchestration's, with the shape
    /// it's drawn by.
    pub teams: Held,
    /// The node's `network` records, the mycelium's networks as
    /// `mycelium networks` draws them.
    pub networks: Held,
    /// Whether the node's watch of its networks has answered at all. A
    /// mycelium with no network answers with none, which holds as much
    /// as a watch not yet heard: this tells the two apart, for a name
    /// asked of them (named.rs).
    pub networks_read: bool,
    /// How many of that watch's answers moved a network. Only the
    /// places read the networks (realm.rs), so one moving calls for no
    /// making of the rows: the places keep the count they were last
    /// made at and are made where it reads otherwise (watching.rs's
    /// `serve_moved`).
    pub networks_moved: u64,
    /// The node's `carry` records, each carry an orchestrator ordered
    /// over the last day, as it stands.
    pub carries: Held,
    /// The node's machines and what the agents hold of this one, which
    /// only the mycelium's places read.
    pub measured: crate::measured::Measured,
    /// The to-do daemon's `to-do` records.
    pub to_dos: Held,
    /// The windows daemon's `window` records.
    pub windows: Held,
    /// Spend-watch's collection, or none before it's written and while
    /// its watch isn't known to run (`spend_watch`).
    pub spend: Option<Value>,
    /// The collection and spend-watch's status as each file was last
    /// read, which `spend` is shown from only while the status's
    /// heartbeat is current.
    pub spend_watch: crate::spend_beat::Watch,
    /// Spend-watch's budgets, or none before they're written.
    pub budgets: Option<Value>,
    /// The harness's orchestrators file, or none.
    pub orchestrators: Option<Value>,
    /// The daily measure's files of what each quest delivered, read as
    /// a cell's page is made and no sooner (delivered.rs).
    pub missions: crate::delivered::Kept,
    /// Whether the screen is shared, so no amount is said.
    pub sharing: bool,
    /// The harness's restore.json, or none.
    pub restore: Option<Value>,
    /// This boot, as Linux names it, which the last boot's sessions are
    /// offered after.
    pub boot: String,
    /// What Joel said of the sessions to reopen.
    pub kept: Kept,
    /// The windows told shut before the node had said its sessions, held
    /// until it has.
    pub unplaced: crate::shut::Unplaced,
    /// The account's home folder, which a folder to reopen in is said
    /// from.
    pub home: String,
    /// The realm's map, by its address, where the daemon was started with
    /// one, which each session's Map act opens its place on.
    pub map: Option<String>,
    /// The windows daemon's `workspace` records, which say where each
    /// window's workspace is.
    pub workspaces: Held,
    /// The windows daemon's Screens rows, which say what each screen is.
    pub screens: Held,
    /// Where each session's window sat, as kept.
    pub arrangement: Arrangement,
    /// The folder each portal that runs says so in (portals.rs), read as the
    /// places are kept; empty where the daemon was started with none.
    pub portals_open: std::path::PathBuf,
    /// Where the kernel names each process that runs (`/proc`), by which a
    /// portal's file is believed; empty, no file is.
    pub processes: std::path::PathBuf,
    /// The last write of `arrangement` that failed, while it holds more
    /// than its file does, so the next keep writes it though nothing
    /// moved, the file isn't read back over it, and the journal hears
    /// it as [`write_heard`] says.
    pub unwritten: Option<Unwritten>,
    /// The same of `kept_places`, tried again each [`WRITE_AGAIN_MS`]
    /// though the shell says nothing more.
    pub kept_places_unwritten: Option<Unwritten>,
    /// What the journal was told of the last change heard to a places
    /// file: the line saying it was left unread, as its write is behind
    /// and memory goes over it, or none once a change is read, so its
    /// cases see the line the journal can't be read back for.
    pub left_unread: Option<String>,
    /// Where the windows of sessions moving onto pi's host sat, as the
    /// shell said last.
    pub kept_places: KeptPlaces,
    /// What of core's merges the running system carries, which a
    /// landing of core's waits on before To Try holds it.
    pub carried: Carried,
    /// The lines kept of Joel's words on landings sent as talks, which
    /// their landings say how each went of.
    pub fed_back: Vec<Value>,
    /// The talks waiting in each session's inbox, not yet taken, by its
    /// address in capitals (inboxes.rs).
    pub unsent: HashMap<String, Vec<Talk>>,
    /// The wants Joel put off, each for an hour or, saved for later,
    /// until he brings it back (wants.rs).
    pub put_off: wants::PutOff,
    /// What each session asks him, kept so it stands while its session
    /// is unheard, with his answers to those (wants/kept.rs).
    pub kept_wants: wants::kept::Kept,
    /// The sessions that said a presence under each address a want
    /// record was last made of, each by the node's key for it and the
    /// run it began in (sources.rs's `run_of`), so an ask whose session
    /// ended as another began under its address, or whose own harness
    /// began again, is told from one its session took back (its
    /// `keep_wants`).
    pub want_askers: HashMap<String, Vec<String>>,
    /// What rehearsals ask, kept by the same keep over a file of its
    /// own, none of it his (wants/rehearsed.rs).
    pub rehearsals: wants::rehearsed::Rehearsals,
    /// The sessions elsewhere that could be joined from here as their
    /// machines were last in reach, by address (`joels::joined_still`).
    pub joined: HashSet<String>,
    /// When each session elsewhere was last heard in reach, by address,
    /// which says how much of the time its node put away as out of reach
    /// it was in reach for (ride.rs's `reached_still`).
    pub reached: HashMap<String, i64>,
    /// The starts Joel gave Start New Work, kept until the shell says it
    /// told him how each ended, shared with the asks that change them
    /// (starts.rs).
    pub starts: starts::Keeping,
    /// Landed's records as last made, with what they were made from.
    pub landed_made: LandedCache,
    /// How agents' starts stand, as the node last said, or none before it
    /// has (`starts_stopped.rs`).
    pub stood: Option<Stood>,
    /// The day where Joel is the rows were last made on, as the drawers
    /// say what was spent on it; none before they're made.
    pub made_on: String,
    /// When the rows were last made, in milliseconds since 1970 on the
    /// wall's clock; none before they're made.
    pub made_at: i64,
    /// When something heard last changed what the inputs hold, in
    /// milliseconds since 1970 on the wall's clock; none before anything
    /// was. Cells' headline says it (`cells_place.rs`), so a search that
    /// stands is asked again when a cell it found may read otherwise.
    pub heard_at: i64,
    /// What the last weighing of what was heard found, which the loop
    /// counts for the minute's line (turns.rs) and nothing made reads.
    pub weighing: crate::turns::Weighing,
    /// The folds the tree laid before the sessions said only whether
    /// they work or listen, in the turn being weighed (sources.rs's
    /// `heard_all`), which its weighing takes; none in any other.
    pub folds_before: Option<Vec<String>>,
    /// What the weighing spared reading of every session and owes yet
    /// (weighed.rs's `Spared`).
    pub spared: crate::weighed::Spared,
    /// How many answers of the sessions moved one by more than how it
    /// does (weighed.rs's `lightly`), brought one or took one away:
    /// the sessions as the arrangement reads them (`arranged_from.rs`).
    pub sessions_moved: u64,
    /// The arrangement's last keep, where it changed nothing, and none
    /// where it changed something or none was (`keep_places_moved`).
    pub arranged: Option<Unmoved>,
}

/// Landed's records as last made, which only `landed` reads or keeps.
/// Behind a lock and shared by count, never a cell's own, so the inputs
/// are read from the thread of a search while the loop makes the rows
/// (`watching.rs`'s `holding`). Kept on the heap, since the inputs are
/// handed about whole and what was made is only ever read through
/// the lock.
#[derive(Default)]
pub struct LandedCache(Mutex<Option<Box<LandedMade>>>);

/// Landed's records as made, and the keys held, kept while what they
/// were made from reads the same.
struct LandedMade {
    from: LandedFrom,
    /// How many times the quests had moved as their titles last read
    /// as `titles`.
    quests: u64,
    /// Each quest's id and title, all a landing reads of a quest.
    titles: Vec<(String, String)>,
    /// The minute they were made in, which only a clock set back
    /// comes before.
    minute: i64,
    records: Arc<Vec<Arc<Value>>>,
    held: Arc<HashSet<String>>,
    /// The records apart by who landed each, of which the next making
    /// makes again only those whose sayings moved (landed/apart.rs).
    apart: landed::Apart,
    /// When a landing next reads otherwise by the clock alone, as one
    /// leaving the day it asks for does (landed.rs's `turns`), to the
    /// minute Landed is weighed in, or none while none is to.
    due: Option<i64>,
    /// How many times the talks had moved as those Joel's words on
    /// landings were sent as last read as `said`.
    talks: u64,
    /// The talk each line fed back was sent as (`Inputs::fed_talks`),
    /// all a landing reads of the talks.
    said: Vec<Option<Talk>>,
}

impl LandedMade {
    /// Whether the clock at `now` leaves each landing reading as it
    /// was made: no time one waits for has come, and the clock was not
    /// set back to before they were made.
    fn stands_at(&self, now: i64) -> bool {
        now.div_euclid(60_000) >= self.minute && self.due.is_none_or(|due| now < due)
    }

    /// Whether all that every landing's record reads alike stands as
    /// these were made from it, so only the landings whose own sayings
    /// moved are owed a making: what runs here, how many of Joel's
    /// words on landings are kept and the talks they were sent as,
    /// what a machine is called, and the quests' titles. The clock is
    /// each landing's own to weigh, set back too (landed/apart.rs).
    fn alike(&mut self, inputs: &Inputs) -> bool {
        self.from.fed_back == inputs.fed_back.len()
            && self.from.carried == inputs.carried
            && self.from.renamed == inputs.measured.renamed()
            && self.titled_by(&inputs.quests)
            && self.told_by(inputs)
    }

    /// Whether `quests` title each quest as they did when these were
    /// made. A quest moves by much that is no title, so the titles
    /// are compared only once the quests moved, and not again until
    /// they move anew.
    fn titled_by(&mut self, quests: &Held) -> bool {
        if self.quests == quests.taken() {
            return true;
        }
        let kept = self.titles.iter().map(|(id, title)| (&**id, &**title));
        let same = titles(quests).eq(kept);
        if same {
            self.quests = quests.taken();
        }
        same
    }

    /// Whether the talks Joel's words on landings were sent as read as
    /// they did when these were made. The talks move by much that is
    /// no word of his on a landing, so those are folded and compared
    /// only once the talks moved, and not again until they move anew.
    fn told_by(&mut self, inputs: &Inputs) -> bool {
        if self.talks == inputs.talks.taken() {
            return true;
        }
        let same = inputs.fed_talks() == self.said;
        if same {
            self.talks = inputs.talks.taken();
        }
        same
    }
}

/// Each quest's id and title as the node's quest records give them.
fn titles(quests: &Held) -> impl Iterator<Item = (&str, &str)> {
    quests
        .records()
        .filter_map(|(_, one)| Some((one["id"].as_str()?, one["title"].as_str()?)))
}

/// All that Landed's records are made from but the quests' titles,
/// the talks and the clock, which `LandedMade` weighs: how many times
/// each source they read moved, and of what moves with every session,
/// only what a landing says of its session. Making them all again
/// whenever any session's step moved was over a third of the agents
/// daemon's work while it kept 49% of a core busy (perf, 2026-11-16).
struct LandedFrom {
    landings: u64,
    seen: u64,
    /// How many landings were fed back, which stands for them only while
    /// one is never replaced or taken back: anything that does needs a
    /// count of its moves, as the sources above have.
    fed_back: usize,
    read: Reading,
    carried: Carried,
    /// How many times what a machine is called moved, which a
    /// landing's drawer says.
    renamed: u64,
    /// Each running or parked session's address, title, id and landings.
    live: Vec<(String, String, String, Value)>,
}

impl LandedFrom {
    /// What Landed's records are made from as `inputs` and the
    /// sessions `live` now read.
    fn of(inputs: &Inputs, live: &[Session]) -> Self {
        let said = |one: &Session| {
            let (address, id) = (one.address().to_owned(), one.id().to_owned());
            (address, one.named().0, id, landings_of(*one).clone())
        };
        Self {
            landings: inputs.landings.taken(),
            seen: inputs.seen.moved(),
            fed_back: inputs.fed_back.len(),
            read: inputs.read.clone(),
            carried: inputs.carried.clone(),
            renamed: inputs.measured.renamed(),
            live: live.iter().map(said).collect(),
        }
    }

    /// Whether `inputs` and the sessions `live` read as these were
    /// made from ([`Self::of`]), each held against them where it lies.
    /// Asked at every making, where copying them out to be compared
    /// was the sessions' part alone 33 of the daemon's 1,127 samples
    /// on the laptop (perf, 2026-12-18); only a making of Landed's
    /// records copies them now.
    fn reads(&self, inputs: &Inputs, live: &[Session]) -> bool {
        let same =
            |((address, title, id, landings), one): (&(String, String, String, Value), _)| {
                let one: Session = one;
                address == one.address()
                    && id == one.id()
                    && landings == landings_of(one)
                    && *title == one.named().0
            };
        self.landings == inputs.landings.taken()
            && self.seen == inputs.seen.moved()
            && self.fed_back == inputs.fed_back.len()
            && self.read == inputs.read
            && self.carried == inputs.carried
            && self.renamed == inputs.measured.renamed()
            && self.live.len() == live.len()
            && self.live.iter().zip(live.iter().copied()).all(same)
    }
}

/// What a session's presence says it landed, null where it says none.
fn landings_of(one: Session<'_>) -> &Value {
    one.presence()
        .map_or(&Value::Null, |presence| &presence["landings"])
}

impl Inputs {
    /// When each session's window was last used, in milliseconds, by its
    /// address: the window the windows daemon says opened with the app id
    /// the session's did (`Session::opened`), the oldest of them where
    /// several did, as Sessions.qml finds it. One with none isn't said.
    fn used(&self) -> HashMap<String, u64> {
        let mut by_opened: HashMap<&str, (u64, u64)> = HashMap::new();
        for (_, window) in self.windows.records() {
            let opened = window.get("opened").and_then(Value::as_str);
            let id = window.get("id").and_then(Value::as_u64);
            let (Some(opened), Some(id)) = (opened, id) else {
                continue;
            };
            let order = window.get("order").and_then(Value::as_u64).unwrap_or(0);
            let kept = by_opened.entry(opened).or_insert((id, order));
            if id < kept.0 {
                *kept = (id, order);
            }
        }
        self.sessions
            .records()
            .filter_map(|(_, one)| {
                let session = Session(one);
                let (_, order) = by_opened.get(session.opened().as_str())?;
                Some((session.address().to_owned(), *order))
            })
            .collect()
    }

    /// What a cell spent today, by its own quest or pi's id for its
    /// session as the watch's books name it, where its page's
    /// Today says an amount (`cell_spend.rs`'s `today`), a floor where
    /// `short`, and where the watch says nothing of it the floor its
    /// `own` harness counts.
    fn spent(
        &self,
        named: (cell_spend::Who, bool),
        own: cell_spend::Harness,
        quiet: impl FnOnce() -> bool,
    ) -> Option<String> {
        let spend = self.spend.as_ref();
        let (said, _) = cell_spend::today(spend, self.sharing, named, own, quiet)?;
        Some(said.into_owned())
    }

    /// Each quest's title as the node's quest records give it, by its id.
    fn quest_titles(&self) -> HashMap<&str, &str> {
        titles(&self.quests).collect()
    }

    /// What a quest and those under it spent today, in all.
    fn family(&self, quest: &str) -> Option<String> {
        let all = self
            .spend
            .as_ref()?
            .get("families")?
            .get(quest)?
            .get("all")?
            .as_str()?;
        Some(all.to_owned())
    }

    /// What the harness lists an orchestrator as: its short name and its
    /// quest's title.
    fn listed(&self, address: &str) -> Option<(String, String)> {
        let listed = self
            .orchestrators
            .as_ref()?
            .get("orchestrators")?
            .as_array()?;
        let one = listed
            .iter()
            .find(|one| one.get("address").and_then(Value::as_str) == Some(address))?;
        let said = |field| {
            one.get(field)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned()
        };
        Some((said("short"), said("title")))
    }

    /// The titles of what a quest waits on Joel for, as For You says them:
    /// what he can do now, then what he can't yet, each in the to-do
    /// daemon's order, and nothing done. Whose quest a to-do counts for is
    /// `joels::quest_of`'s to say, as for who waits on him: one a session
    /// on another machine said counts only where that session keeps the
    /// quest.
    pub(crate) fn needs(&self, quest: &str) -> Vec<String> {
        let mut waiting: Vec<(bool, i64, String)> = self
            .to_dos
            .records()
            .filter_map(|(_, record)| {
                let said = |path| record.pointer(path).and_then(Value::as_str);
                let state = said("/state")?;
                let title = said("/item/title").filter(|title| !title.is_empty())?;
                (state != "done" && crate::joels::quest_of(record) == Some(quest)).then(|| {
                    let order = record.get("order").and_then(Value::as_i64).unwrap_or(0);
                    (state != "now", order, title.to_owned())
                })
            })
            .collect();
        waiting.sort();
        waiting.into_iter().map(|(_, _, title)| title).collect()
    }

    /// The boot restore.json names, whose places are kept beside this
    /// boot's.
    fn restoring(&self) -> &str {
        self.restore
            .as_ref()
            .and_then(|said| said["boot"].as_str())
            .unwrap_or("")
    }

    /// Keeps where each session's window sits now (arrangement.rs),
    /// writing it to `path` when it moved and saying when it can't.
    /// Nothing's kept on a boot Linux doesn't name, nor worked out while
    /// the windows daemon lists no window: that would write this boot's
    /// places and its other windows' as none. A place closed by hand is
    /// still let go when due, and what a failed write left unwritten is
    /// written all the same. The last window closed is left unmarked,
    /// though, and a keep once any window shows may take it as orphaned,
    /// as after a crash of niri: with no other window shown, nothing here
    /// tells a window closed by hand from a viewer gone with its host, so
    /// it errs toward opening it again, until the harness leaves a viewer
    /// closed by hand out of restore.json, which reopen.rs then never
    /// offers (OSPHT4, 24 November). It answers when, in ms since the
    /// epoch, a place closed by hand is to be let go, so it's kept again
    /// then, or soon after a write that failed, so the file catches up
    /// though no window moves.
    pub fn keep_places(&mut self, path: &Path) -> Option<u64> {
        self.places_kept(path).0
    }

    /// Keeps the places as [`Self::keep_places`] does, saying when
    /// they're to be kept again, and whether what's kept reads otherwise
    /// after it. They aren't worked out where that would change nothing:
    /// nothing they're kept from has moved since a keep that changed
    /// nothing (`arranged_from.rs`), no write is owed, and no closed mark
    /// has run its course or is to be stamped anew.
    pub fn keep_places_moved(&mut self, path: &Path) -> (Option<u64>, bool) {
        let at = u64::try_from(clock::now_ms()).unwrap_or(u64::MAX);
        let from = self.arranged_from();
        let stands = self
            .arranged
            .as_ref()
            .is_some_and(|unmoved| unmoved.stands(&from));
        if stands && self.unwritten.is_none() && !self.arrangement.owes(&self.boot, at) {
            return (self.kept_again_at(at), false);
        }
        let was = (self.arrangement.clone(), self.unwritten.clone());
        let (again, kitties) = self.places_kept(path);
        let moved = was.0 != self.arrangement || was.1 != self.unwritten;
        self.arranged = (!moved).then(|| Unmoved::of(from, kitties));
        (again, moved)
    }

    /// What a keep of the places now would be kept from.
    fn arranged_from(&self) -> ArrangedFrom {
        ArrangedFrom {
            boot: self.boot.clone(),
            restoring: self.restoring().to_owned(),
            windows: self.windows.taken(),
            workspaces: self.workspaces.taken(),
            screens: self.screens.taken(),
            quests: self.quests.taken(),
            sessions: self.sessions_moved,
            portals: portals::open(&self.portals_open, &self.processes),
        }
    }

    /// [`Self::keep_places`], and each kitty's process as it was read
    /// for it: none where no window is listed to pair a session with.
    fn places_kept(&mut self, path: &Path) -> (Option<u64>, windows::Kitties) {
        if self.boot.is_empty() {
            return (None, windows::Kitties::new());
        }
        let at = u64::try_from(clock::now_ms()).unwrap_or(u64::MAX);
        if self.windows.records().next().is_none() {
            let kept = self.arrangement.let_go(&self.boot, at);
            if kept != self.arrangement || self.unwritten.is_some() {
                self.write_places(kept, path, at);
            }
            return (self.kept_again_at(at), windows::Kitties::new());
        }
        let sessions: Vec<Session> = self
            .sessions
            .records()
            .map(|(_, one)| Session(one))
            .collect();
        let (paired, kitties) =
            windows::records_read(&sessions, &self.windows, &HashSet::<&str>::new());
        let screens = arrangement::screens(&self.screens);
        let desk = Desk {
            windows: &self.windows,
            workspaces: &self.workspaces,
            screens: &screens,
        };
        let now = arrangement::now(sessions.iter().copied(), &self.quests, &paired, &desk);
        let unwindowed = arrangement::unwindowed(sessions.iter().copied(), &paired, &desk);
        let kept = self.arrangement.kept(
            &self.boot,
            self.restoring(),
            now,
            arrangement::others(&desk),
            &unwindowed,
            at,
        );
        let kept = kept.with_cells(&self.boot, sessions.iter().copied(), &self.quests);
        let portals = portals::placed(&desk, &portals::open(&self.portals_open, &self.processes));
        let kept = kept.with_portals(&self.arrangement, &self.boot, self.restoring(), portals, at);
        if kept != self.arrangement || self.unwritten.is_some() {
            self.write_places(kept, path, at);
        }
        (self.kept_again_at(at), kitties)
    }

    /// Writes `kept` to `path` at `at`, journalling as [`write_heard`]
    /// says. It's kept in memory either way, so a closed mark keeps the
    /// time it was stamped at: one stamped again at each try would never
    /// come due while the disk stays full. A daemon stopped before a
    /// write goes through loses what memory held past the file.
    fn write_places(&mut self, kept: Arrangement, path: &Path, at: u64) {
        let why = kept.write(path).err().map(|why| why.to_string());
        let (heard, unwritten) = write_heard(path, why.as_deref(), self.unwritten.as_ref(), at);
        if let Some(heard) = heard {
            eprintln!("{heard}");
        }
        self.unwritten = unwritten;
        self.arrangement = kept;
    }

    /// Writes `kept`, the places the shell said last, to `path`, keeping
    /// them in memory either way.
    pub fn write_kept_places(&mut self, kept: KeptPlaces, path: &Path) {
        let at = u64::try_from(clock::now_ms()).unwrap_or(u64::MAX);
        self.kept_places_written(kept, path, at);
    }

    /// Writes the kept places to `path` again while their last write
    /// failed, so the file catches up though the shell says nothing more,
    /// and a daemon started again reads what it said.
    pub fn keep_kept_places(&mut self, path: &Path) {
        if self.kept_places_unwritten.is_some() {
            self.write_kept_places(self.kept_places.clone(), path);
        }
    }

    /// How soon the kept places are to be written again: in
    /// [`WRITE_AGAIN_MS`] while their last write failed, else never.
    #[must_use]
    pub fn kept_places_again_in(&self) -> Option<Duration> {
        self.kept_places_unwritten
            .as_ref()
            .map(|_| Duration::from_millis(WRITE_AGAIN_MS))
    }

    /// [`Inputs::write_kept_places`] at `at`, journalled as
    /// [`write_heard`] says, as the arrangement is.
    fn kept_places_written(&mut self, kept: KeptPlaces, path: &Path, at: u64) {
        let why = kept.write(path).err().map(|why| why.to_string());
        let (heard, unwritten) = write_heard(
            path,
            why.as_deref(),
            self.kept_places_unwritten.as_ref(),
            at,
        );
        if let Some(heard) = heard {
            eprintln!("{heard}");
        }
        self.kept_places_unwritten = unwritten;
        self.kept_places = kept;
    }

    /// When the places are to be kept again from `at`: the first let-go
    /// due, or sooner while a write has failed. Every let-go left is
    /// still to come, so a failed write is tried every [`WRITE_AGAIN_MS`]
    /// rather than as often as the daemon may wake.
    fn kept_again_at(&self, at: u64) -> Option<u64> {
        let let_go = self.arrangement.let_go_at(&self.boot);
        if self.unwritten.is_some() {
            let again = at.saturating_add(WRITE_AGAIN_MS);
            return Some(let_go.map_or(again, |when| when.min(again)));
        }
        let_go
    }

    /// This machine, as the node names it: the machine of a session it
    /// says is here, since the node says its own name nowhere else this
    /// daemon hears. None while no session here names one.
    fn home(&self) -> Option<&str> {
        self.sessions
            .records()
            .filter(|(_, one)| one["here"] == true)
            .find_map(|(_, one)| one["machine"].as_str().filter(|name| !name.is_empty()))
    }

    /// What each machine the node lists is said as (called.rs): read
    /// of every machine at once, since a name is short only where it
    /// names one of them.
    pub fn called(&self) -> Called {
        self.measured.called()
    }

    /// Every session there is to reopen, by the sessions running or
    /// parked here now, each worded as its row says it, with Sessions to
    /// Reopen's own record last while any is. One pi's host runs
    /// is back only once its viewer is open, or at once when the boot
    /// being restored kept no place of its window (`arranged`), since it
    /// had none to bring back. One the node holds here in no window is
    /// back only once a window joins it, where that boot kept a place
    /// of its window that this boot hasn't kept one of since
    /// (unjoined.rs, arrangement.rs's awaited): it is offered as the
    /// last boot's though the file names it no more. Each the last boot
    /// ended here says what the node's row says of its return
    /// (returning.rs).
    pub(crate) fn reopens(&self) -> Vec<Value> {
        let arranged = self.arrangement.arranged(self.restoring());
        let held = self.held_unshown();
        let unjoined: HashSet<&str> = held.iter().filter_map(|one| one["id"].as_str()).collect();
        let viewing: HashSet<&str> = self
            .windows
            .records()
            .filter_map(|(_, window)| window["opened"].as_str()?.strip_prefix("pi-hosted."))
            .collect();
        let here: Vec<reopen::Here> = self
            .sessions
            .records()
            .filter(|(_, one)| {
                let standing = one["standing"].as_str();
                let id = one["presence"]["session"].as_str().unwrap_or("");
                let hosted =
                    !one["presence"]["hosted"].is_null() && one["presence"]["hosted"] != false;
                one["here"] == true
                    && matches!(standing, Some("running" | "parked"))
                    && (!hosted || viewing.contains(id) || !arranged.contains(id))
                    && !unjoined.contains(id)
            })
            .filter_map(|(_, one)| {
                let presence = &one["presence"];
                let id = presence["session"].as_str()?;
                let quest = presence["questInfo"]["id"]
                    .as_str()
                    .or_else(|| presence["quest"].as_str())
                    .unwrap_or("");
                Some(reopen::Here { id, quest })
            })
            .collect();
        // Those whose window here shut are offered while another machine
        // still runs them, by the words its record joins them by.
        let far = shut::far(self.sessions.records().map(|(_, one)| one));
        let kept = self.kept.running(&far);
        let restore = unjoined::listed(self.restore.as_ref(), &held);
        let mut offered = reopen::offered(restore.as_ref(), &self.boot, &kept, &here);
        let returns = crate::returning::said(self.sessions.records().map(|(_, one)| one));
        crate::returning::passed_said(&returns.let_go(&mut offered));
        let there = |folder: &str| std::path::Path::new(folder).is_dir();
        let machines = OnceCell::new();
        let called = |name: &str| (machines.get_or_init(|| self.called()).said(name)).to_owned();
        let wording = reopen::Wording {
            words: &self.words,
            home: &self.home,
            there: &there,
            called: &called,
        };
        let place = reopen::worded(&mut offered, &wording);
        returns.laid(&mut offered, &self.words.to_reopen);
        offered.extend(place);
        offered
    }

    /// Those the node holds here in no window whose window the boot
    /// being restored kept a place of and this boot hasn't kept one of
    /// (unjoined.rs), each as an entry the restore list would name.
    fn held_unshown(&self) -> Vec<Value> {
        let sessions: Vec<Session> = self
            .sessions
            .records()
            .map(|(_, one)| Session(one))
            .collect();
        let paired = windows::records(&sessions, &self.windows, &HashSet::<&str>::new());
        let shown: HashSet<&str> = paired
            .iter()
            .filter_map(|one| one["address"].as_str())
            .collect();
        let awaited = self.arrangement.awaited(self.restoring(), &self.boot);
        unjoined::held_unshown(sessions.iter().copied(), &awaited, &shown)
    }

    /// The restore list as it's offered: the file's own with those the
    /// node holds here in no window after them. What he forgets is
    /// held against this, since a row made of the node's record is one
    /// the file names no more.
    pub(crate) fn restore_offered(&self) -> Option<Value> {
        unjoined::listed(self.restore.as_ref(), &self.held_unshown())
    }

    /// Recent's sessions, leaving out those Agents shows elsewhere: one
    /// running or parked, any machine's, by its address or its quest, an
    /// orchestrator the harness lists, and those `reopening`.
    fn recent<'a>(&'a self, reopening: &[Value]) -> Vec<Value> {
        let live: Vec<Session<'a>> = self
            .sessions
            .records()
            .map(|(_, one)| Session(one))
            .filter(|one| matches!(one.lives(), Lives::Running | Lives::Parked))
            .collect();
        let listed = self
            .orchestrators
            .as_ref()
            .and_then(|said| said["orchestrators"].as_array())
            .into_iter()
            .flatten()
            .filter_map(|one| one["address"].as_str());
        let quest = |one: &Session<'a>| -> Option<&'a str> {
            let presence = one.presence()?;
            presence["questInfo"]["id"]
                .as_str()
                .or_else(move || presence["quest"].as_str())
        };
        let machines = OnceCell::new();
        let called = |name: &str| (machines.get_or_init(|| self.called()).said(name)).to_owned();
        let shown = recent::Shown {
            called: &called,
            addresses: live.iter().map(|one| one.address()).chain(listed).collect(),
            quests: live
                .iter()
                .filter_map(quest)
                .filter(|one| !one.is_empty())
                .collect(),
            reopening: reopening
                .iter()
                .filter_map(|one| one["session"]["id"].as_str())
                .map(str::to_owned)
                .collect(),
        };
        let mut served =
            recent::recent(self.sessions.records().map(|(_, one)| Session(one)), &shown);
        let place = recent::place(&served, &self.words.recent);
        served.push(place);
        served
    }

    /// What the sessions landed, each a whole record with its drawer apart
    /// and, where For You holds it, its `try`, with
    /// how many landed each day, and the keys of every landing held
    /// (landed.rs). A session ended is named by its quest's title, as the
    /// node's quest records give it.
    /// Made again only once what they're made from moved (`LandedFrom`,
    /// a quest's title) or a time one of them waits for came, so the
    /// same records are shared until then. Made again each minute, and
    /// whenever a quest moved at all, weighing and making them was
    /// 18.8% of the daemon's samples on the laptop's fast cores at
    /// rest, before the read of each against the last served (perf,
    /// 2026-12-18). Made again, only the landings of those whose own
    /// sayings moved are (landed/apart.rs), unless what every landing
    /// reads alike moved (`LandedMade::alike`); a record that stands
    /// is the one shared before.
    pub fn landed(&self) -> (Arc<Vec<Arc<Value>>>, Arc<HashSet<String>>) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        self.landed_at(i64::try_from(now).unwrap_or(0))
    }

    fn landed_at(&self, now: i64) -> (Arc<Vec<Arc<Value>>>, Arc<HashSet<String>>) {
        let keyed: Vec<(&str, Session)> = self
            .sessions
            .records()
            .map(|(key, one)| (key, Session(one)))
            .filter(|(_, one)| matches!(one.lives(), Lives::Running | Lives::Parked))
            .collect();
        let live: Vec<Session> = keyed.iter().map(|(_, one)| *one).collect();
        let mut made = self
            .landed_made
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut apart = landed::Apart::default();
        if let Some(made) = made.as_mut() {
            if made.from.reads(self, &live)
                && made.stands_at(now)
                && made.titled_by(&self.quests)
                && made.told_by(self)
            {
                return (Arc::clone(&made.records), Arc::clone(&made.held));
            }
            // Kept apart, they are made again in part, unless what
            // every landing reads alike moved.
            if made.alike(self) {
                apart = std::mem::take(&mut made.apart);
            }
        }
        let said = self.fed_talks();
        let talks: HashMap<String, Talk> = said
            .iter()
            .flatten()
            .map(|talk| (talk.id.clone(), talk.clone()))
            .collect();
        // Read of the machines when a drawer made again first says one.
        let machines = OnceCell::new();
        let called = |name: &str| (machines.get_or_init(|| self.called()).said(name)).to_owned();
        let (records, held, turn) = apart.made(&landed::From {
            landings: &self.landings,
            seen: &self.seen,
            live: &keyed,
            read: &self.read,
            carried: &self.carried,
            words: &self.words,
            called: &called,
            titles: &self.quest_titles(),
            fed_back: &self.fed_back,
            talks: &talks,
            now,
        });
        let (records, held) = (Arc::new(records), Arc::new(held));
        let due = turn.map(|turn| turn.saturating_add(59_999).div_euclid(60_000) * 60_000);
        *made = Some(Box::new(LandedMade {
            apart,
            from: LandedFrom::of(self, &live),
            talks: self.talks.taken(),
            said,
            quests: self.quests.taken(),
            titles: titles(&self.quests)
                .map(|(id, title)| (id.to_owned(), title.to_owned()))
                .collect(),
            minute: now.div_euclid(60_000),
            records: Arc::clone(&records),
            held: Arc::clone(&held),
            due,
        }));
        (records, held)
    }

    /// Whether a time the rows wait for came due by `ms` on the wall's
    /// clock: the day they were made on ended, a landing left its day, a
    /// want's hour put off ended, an ask kept through its session's
    /// silence is let go (wants/kept.rs), his or a rehearsal's, or a
    /// minute passed since they were made.
    /// Reopen and Closed read whether a folder is still there, and a
    /// window its terminal's pid, from the disk, which no source says
    /// moved, so those are at most a minute old.
    #[must_use]
    pub fn came_due(&self, ms: i64) -> bool {
        let wall = |at: i64| u128::try_from(at).unwrap_or(0);
        clock::date_of(ms) != self.made_on
            || self.landed_due(ms) == Some(Duration::ZERO)
            || self.put_off.ended_between(wall(self.made_at), wall(ms))
            || self.kept_wants.wait(ms) == Some(Duration::ZERO)
            || self.rehearsals.wait(ms) == Some(Duration::ZERO)
            || self.ride_ended(ms)
            || ms.saturating_sub(self.made_at) >= REMADE_WITHIN_MS
    }

    /// How long from `now` until the first want riding out its machine's
    /// redial rides no longer (`Session::rides`), so the rows are made again
    /// then though nothing else moved; none while none rides.
    pub fn rides_end(&self, now: i64) -> Option<Duration> {
        self.out_of_reach()
            .filter_map(|one| one.rides_for(now, self.reached_of(one)))
            .min()
    }

    /// Whether a want that rode as the rows were made rides no longer at `ms`.
    fn ride_ended(&self, ms: i64) -> bool {
        self.out_of_reach().any(|one| {
            let reached = self.reached_of(one);
            one.rides(self.made_at, reached) && !one.rides(ms, reached)
        })
    }

    /// The sessions whose machine is out of reach, the only ones a
    /// want rides for (ride.rs's `rides`). Asked before when each was
    /// last heard in reach, which is found by its address, read of
    /// its presence: found for every session at every turn of the
    /// loop, once as it weighs and once as it waits, that was 4.7%
    /// of the loop's work on the laptop at rest, 165 turns a minute
    /// (perf, 2026-12-17).
    fn out_of_reach(&self) -> impl Iterator<Item = Session<'_>> {
        let all = self.sessions.records().map(|(_, one)| Session(one));
        all.filter(|one| !one.reachable())
    }

    /// When `session` was last heard in reach, or none where it never was.
    fn reached_of(&self, session: Session<'_>) -> Option<i64> {
        self.reached.get(session.address()).copied()
    }

    /// How long from `now` until a landing made into Landed's records
    /// leaves the day it asks for, so they're made again then though
    /// nothing else moved; none while none is to.
    ///
    /// A sleep stops the wait's clock, but the loop waits a minute at
    /// most, and each wake weighs it by the wall's ([`Self::came_due`]).
    pub fn landed_due(&self, now: i64) -> Option<Duration> {
        let made = self
            .landed_made
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let due = made.as_ref()?.due?;
        Some(Duration::from_millis(
            u64::try_from(due.saturating_sub(now)).unwrap_or(0),
        ))
    }

    /// The talk each line kept of Joel's words on a landing was sent
    /// as, folded, in the lines' order, and none where no talk held
    /// has its id: all a landing reads of the talks (feedback.rs's
    /// `told`). Of two talks held with one id the later stands.
    fn fed_talks(&self) -> Vec<Option<Talk>> {
        let mut said = vec![None; self.fed_back.len()];
        if said.is_empty() {
            return said;
        }
        for (_, one) in self.talks.records() {
            let id = one["id"].as_str().unwrap_or("");
            let sent = |line: &Value| line["sent"].as_str().unwrap_or("") == id;
            let mut folded = None;
            for (_, said) in self
                .fed_back
                .iter()
                .zip(&mut said)
                .filter(|(line, _)| sent(line))
            {
                *said = Some(folded.get_or_insert_with(|| talks::folded(one)).clone());
            }
        }
        said
    }

    /// What sessions running or parked answered of Joel's talks, read or
    /// not, while each talk is the session's newest (answered.rs).
    pub fn answers(&self) -> Vec<Answer> {
        let live = self.live();
        answered::answers(self.talks.records().map(|(_, one)| one), &|address| {
            live.contains(address)
        })
    }

    /// Joel's talks to sessions running or parked still on their way to
    /// an answer, while each is the session's newest (answered.rs).
    pub fn waiting(&self) -> Vec<Waiting> {
        let live = self.live();
        answered::waiting(self.talks.records().map(|(_, one)| one), &|address| {
            live.contains(address)
        })
    }

    /// The addresses of the sessions running or parked.
    fn live(&self) -> HashSet<&str> {
        self.sessions
            .records()
            .map(|(_, one)| Session(one))
            .filter(|one| matches!(one.lives(), Lives::Running | Lives::Parked))
            .map(Session::address)
            .collect()
    }

    /// Every closed orchestrator's record, the one last live first
    /// (closed.rs), each folder it names looked for as it's made.
    pub fn closed(&self) -> Vec<Value> {
        self.closed_among(|_| true)
    }

    /// The same of those the harness lists that `wanted` takes, and no
    /// other: each record asks the disk of its folders as it's made, so
    /// a search that finds two of two hundred looks for those two.
    pub fn closed_among(&self, wanted: impl Fn(&Value) -> bool) -> Vec<Value> {
        let listed = self
            .orchestrators
            .as_ref()
            .and_then(|said| said["orchestrators"].as_array())
            .map_or(&[][..], Vec::as_slice);
        let listed: Vec<Value> = (listed.iter()).filter(|one| wanted(one)).cloned().collect();
        if listed.is_empty() {
            return Vec::new();
        }
        let quests: HashMap<&str, &Value> = self
            .quests
            .records()
            .filter_map(|(_, one)| Some((one["id"].as_str()?, one)))
            .collect();
        let live = closed::live(self.sessions.records().map(|(_, one)| Session(one)));
        let family = |quest: &str| {
            if self.sharing {
                None
            } else {
                self.family(quest)
            }
        };
        let there = |folder: &str| std::path::Path::new(folder).is_dir();
        let known = closed::Known {
            family: &family,
            there: &there,
        };
        let closed = closed::closed(&listed, &quests, &live, &known);
        // Each says its folders from home where the one it ran in is gone.
        let homely = |record| crate::closed_row::homely(record, &self.home);
        closed.into_iter().map(homely).collect()
    }

    /// The boot the sessions to reopen are of, and where the sessions'
    /// windows sat, kept for the shell to put them back by.
    fn placed(&self) -> [Value; 3] {
        [
            reopen::restoring(self.restore.as_ref()),
            self.arrangement.record(),
            self.kept_places.record(),
        ]
    }

    /// Every record served, made from what each source last said.
    pub fn made(&self) -> served::Made {
        self.made_as(clock::now_ms())
    }

    /// The same, judged at `now_ms`, which the cases pass in, with
    /// every session's drawer drawn.
    pub fn made_as(&self, now_ms: u128) -> served::Made {
        self.made_drawing(now_ms, &Drawn::All)
    }

    /// The same, drawing only the drawers `drawn` says.
    fn made_drawing(&self, now_ms: u128, drawn: &Drawn) -> served::Made {
        self.knowing(now_ms, |known| self.made_knowing(known, now_ms, drawn))
    }

    /// The making the floor last let run (floor.rs): every record where
    /// it's a whole one, with the drawers `served` says a watch names
    /// (`served_drawn.rs`), the rows with what is told at once where it's
    /// of the rows, and else only what is told at once. A light one
    /// that finds a row to come, which `served` lacks, gives way to one
    /// of the rows, and one of the rows that finds each row laid
    /// served and each served laid gives way to what is told at once
    /// alone; the floor is told of either.
    pub fn made_by(&self, floor: &mut Floor, served: &Served) -> served::Made {
        let now_ms = clock::now_ms();
        match floor.tier() {
            Tier::Whole => self.made_drawing(now_ms, served.drawn()),
            // A row that reads otherwise is told a paced watch at its
            // pace, by the whole making owed: only one to come or one
            // gone is made the rows for.
            Tier::Rows | Tier::Laid => self
                .made_light_unless(now_ms, |rows| served.differs(rows))
                .inspect(|_| floor.made_laid())
                .unwrap_or_else(|| self.made_rows(now_ms)),
            Tier::Light => self.made_light(now_ms, served).unwrap_or_else(|| {
                floor.made_rows();
                self.made_rows(now_ms)
            }),
        }
    }

    /// Has `routes` hold who may hear a line now (tell.rs): the
    /// sessions, the node's quests and the agent-window records
    /// `served`. No window's record is among Landed's, so those
    /// aren't read.
    pub fn routed(&self, routes: &crate::tell::Routes, served: &Served) {
        routes.hold(
            self.sessions.records().map(|(_, one)| Session(one)),
            self.quests.records().map(|(_, one)| one),
            served.but_landed(),
        );
    }

    /// The rows and the records every making makes (served.rs's
    /// `LIGHT`), judged at `now_ms`: each row as a whole making makes
    /// it, with no drawer drawn and no Recent, Landed or talks made,
    /// which are most of what a whole one costs and which a row to
    /// come doesn't wait for.
    pub fn made_rows(&self, now_ms: u128) -> served::Made {
        self.knowing(now_ms, |known| {
            let mut reopens = self.reopens();
            reopens.extend(self.placed());
            let sessions = self.in_order();
            let rows = self.rows(&sessions, known, (&self.answers(), &self.waiting()));
            let mut orchestrating = HashSet::new();
            orchestrators(&rows, &mut orchestrating);
            let made = served::made(&rows).of_rows().with_reopens(reopens);
            self.told_at_once(made, &sessions, &orchestrating, (known.joel_can, now_ms))
        })
    }

    /// A row for each of `sessions` or the fold it is in, made knowing
    /// `known`, each saying first a talk it `answers` unread, or else
    /// the one it is `waiting` on.
    fn rows(
        &self,
        sessions: &[Session],
        known: &Known,
        (answers, waiting): (&[Answer], &[Waiting]),
    ) -> Vec<Shown> {
        let mut rows = row::rows(sessions, known, &self.words);
        let answering: HashSet<&str> = answers
            .iter()
            .filter(|one| !one.read)
            .map(|one| one.address.as_str())
            .collect();
        let answered = self.words.agents.word("answered");
        each_row(&mut rows, &mut |row| {
            let address = row.key.trim_start_matches("agent:");
            if answering.contains(address) {
                row.says_first(answered);
            } else if let Some(one) = waiting.iter().find(|one| one.address == address) {
                let said = self.words.talk_stages.word(&one.stage);
                row.waits(said, &one.talk, &one.stage);
            }
        });
        rows
    }

    /// The records every making makes (served.rs's `LIGHT`), judged at
    /// `now_ms`. No row is made for it, nor a drawer drawn, which is
    /// what a making costs; the tree alone is laid, for who orchestrates
    /// and for the rows there would be. None where `served` lacks one
    /// of those: how a session stands, which a light making is made
    /// for, folds it once it only waits, and its orchestration's first
    /// fold is a row to come.
    pub fn made_light(&self, now_ms: u128, served: &Served) -> Option<served::Made> {
        self.made_light_unless(now_ms, |rows| served.lacks(rows))
    }

    /// The same, and none where `other` says the rows the tree lays,
    /// named as the rows name themselves, call for a making of them.
    fn made_light_unless(
        &self,
        now_ms: u128,
        other: impl FnOnce(&[String]) -> bool,
    ) -> Option<served::Made> {
        let sessions = self.in_order();
        self.laying(now_ms, |by| {
            let (rows, orchestrating) = row::laid(&sessions, by);
            if other(&rows) {
                return None;
            }
            let mut reopens = self.reopens();
            reopens.extend(self.placed());
            let made = served::light().with_reopens(reopens);
            let at = (by.joel_can, now_ms);
            Some(self.told_at_once(made, &sessions, &orchestrating, at))
        })
    }

    /// The key of each fold the tree lays at `ms`, the wall's
    /// milliseconds, laid as a light making lays it and no row made.
    pub(crate) fn folds(&self, ms: i64) -> Vec<String> {
        let sessions = self.in_order();
        self.laying(u128::try_from(ms).unwrap_or(0), |by| {
            row::folds(&sessions, by)
        })
    }

    /// Whether the tree lays a fold at `ms` that is not among `before`,
    /// those it laid before the sessions said whether they work or
    /// listen: a row to come, which a watch is told of at once. One is
    /// taken to have come where none were laid then, since it can't
    /// be told.
    pub(crate) fn fold_came(&self, before: Option<&[String]>, ms: i64) -> bool {
        before.is_none_or(|before| self.folds(ms).iter().any(|fold| !before.contains(fold)))
    }

    /// Whether what `one` asks waits on Joel no longer at `now_ms`: he
    /// put it off, or he answered it and his answer is kept until its
    /// session takes it (`wants/kept/answer_held.rs`): it stands alike.
    fn off(&self, one: Session, now_ms: u128) -> bool {
        self.put_off.holds_for(one, now_ms) || self.kept_wants.holds_answer_for(one)
    }

    /// Hands `read` what the tree is laid by at `now_ms` (row.rs's
    /// `laid`), with no row made.
    fn laying<R>(&self, now_ms: u128, read: impl FnOnce(&Laying) -> R) -> R {
        let joel_can = self.joel_can(now_ms);
        let jobs: Vec<Value> = self.jobs.records().map(|(_, job)| job.clone()).collect();
        let put_off = |one: Session| self.off(one, now_ms);
        let listed = |address: &str| self.listed(address).is_some();
        read(&Laying {
            joel_can: &joel_can,
            jobs: &jobs,
            put_off: &put_off,
            listed: &listed,
        })
    }

    /// The drawers `keys` name, each as a whole making at `now_ms`
    /// would draw it, for a watch that first names them between two
    /// (`served_drawn.rs`): none for a key no session running or parked
    /// has. Who orchestrates is read from the tree as laid, which no
    /// row is made for, as a light making reads it.
    pub fn drawers_of(&self, keys: &BTreeSet<String>, now_ms: u128) -> Vec<Value> {
        let sessions = self.in_order();
        let named = Drawn::Named(keys.clone());
        if !sessions.iter().any(|one| named.draws(one.address())) {
            return Vec::new();
        }
        let (answers, waiting) = (self.answers(), self.waiting());
        self.laying(now_ms, |by| {
            let (_, orchestrating) = row::laid(&sessions, by);
            self.drawers(
                &sessions,
                &orchestrating,
                (&answers, &waiting),
                (&named, now_ms),
            )
        })
    }

    /// The sessions running or parked, in the order the rows list them.
    fn in_order(&self) -> Vec<Session<'_>> {
        let used = self.used();
        let last_used = |address: &str| used.get(address).copied().unwrap_or(0);
        session::in_order(
            self.sessions.records().map(|(_, one)| Session(one)),
            &last_used,
        )
    }

    /// What Joel can do at `now_ms`, which a want of his is judged by.
    fn joel_can(&self, now_ms: u128) -> JoelCan {
        JoelCan::from_to_dos(self.to_dos.records().map(|(_, record)| record))
            .at(i64::try_from(now_ms).unwrap_or(i64::MAX))
            .joining(&self.joined)
            .reaching(&self.reached)
    }

    /// Gives `made` what a watch is told of at once, which a light
    /// making makes as a whole one does: which window each of `sessions`
    /// is in, which session each cell is now, what each asks Joel and
    /// the starts that ended untold.
    fn told_at_once(
        &self,
        made: served::Made,
        sessions: &[Session],
        orchestrating: &HashSet<&str>,
        (joel_can, now_ms): (&JoelCan, u128),
    ) -> served::Made {
        // Every session, ended ones too, since a look's cell has most
        // often ended; in_order keeps only those running or parked.
        let all: Vec<Session> = self
            .sessions
            .records()
            .map(|(_, one)| Session(one))
            .collect();
        // One asking from a machine out of reach past a redial asks as
        // an unheard session does (sources.rs's `keep_wants`), so its
        // own record isn't served beside the one kept of it.
        let asking: Vec<Session> = sessions
            .iter()
            .copied()
            .filter(|one| !self.beyond_reach(*one, joel_can.now()))
            .collect();
        // A panel's mark rings as the whole making last judged it, or
        // judges it from the panel still kept (wants/unanswered.rs).
        let wants = wants::unanswered::heard(
            wants::records(&asking, joel_can, (&self.put_off, now_ms)),
            self.kept_wants.records(),
        );
        let mut wants = self.kept_wants.served_with_held(wants);
        // What rehearsals ask is served beside them, each a record of
        // a kind of its own that no list of his reads.
        let rehearsed = wants::rehearsed::records(&asking, now_ms);
        wants.extend(self.rehearsals.served(rehearsed));
        made.with_windows(windows::records(sessions, &self.windows, orchestrating))
            .with_cells(cells::records(&all))
            .with_wants(wants)
            .with_starts(self.starts.records())
    }

    /// Hands `read` what every row is made knowing at `now_ms`, beyond a
    /// session's own record, so the mycelium's places (ready.rs) judge a
    /// cell by what these rows do.
    pub fn knowing<R>(&self, now_ms: u128, read: impl FnOnce(&Known) -> R) -> R {
        let joel_can = self.joel_can(now_ms);
        let jobs: Vec<Value> = self.jobs.records().map(|(_, job)| job.clone()).collect();
        // Whom spend-watch's books name a session by, by pi's id for it,
        // with whether its today is short of what its address spent
        // (`cell_spend.rs`'s `Who` and `short_today`); none where no
        // amount is said at all. Read as a row first says what that one
        // spent and kept for the rows after it: a search lists fifty
        // rows at the most, and read for every session before each it
        // was a ninth of a search at 472 cells. The node may hold a
        // closed record of a session beside the one that runs again
        // (`seen.rs`), whose usage is what it counted before, so an id
        // is read of a record that isn't closed where one says it.
        // Which sessions the watch is trusted to have left out is read
        // of them all, and only once a row has a floor of its own
        // harness's to say.
        let by_id: OnceCell<HashMap<&str, Session>> = OnceCell::new();
        let today = OnceCell::new();
        let named = RefCell::new(HashMap::new());
        let now = i64::try_from(now_ms).unwrap_or(i64::MAX);
        let trusted = OnceCell::new();
        let spent = |id: &str| {
            if self.sharing {
                return None;
            }
            let sessions = by_id.get_or_init(|| {
                let mut by_id = HashMap::new();
                for session in self.sessions.records().map(|(_, one)| Session(one)) {
                    let held = by_id.entry(session.id()).or_insert(session);
                    if held.lives() == Lives::Closed {
                        *held = session;
                    }
                }
                by_id
            });
            let (id, session) = sessions.get_key_value(id)?;
            let (who, short) = *named.borrow_mut().entry(*id).or_insert_with(|| {
                let today = today.get_or_init(|| clock::date_of(now));
                let short = cell_spend::short_today(self.spend.as_ref(), *session, today);
                (cell_spend::Who::of(*session), short)
            });
            let quiet = || (trusted.get_or_init(|| cell_spend::quiet_of(self, now))).contains(id);
            self.spent((who, short), cell_spend::Harness::of(*session, now), quiet)
        };
        let family = |quest: &str| self.family(quest);
        let listed = |address: &str| self.listed(address);
        let windowed = |session: Session| session.windowed();
        let to_dos = |quest: &str| self.needs(quest).len();
        let by_lead = shape::by_lead(self.teams.records().map(|(_, team)| team));
        let shaped = |id: &str| by_lead.get(id).copied();
        let put_off = |one: Session| self.off(one, now_ms);
        // Read of the machines when a row first says one: a row of a
        // session here says none (row.rs's `noted`).
        let machines = OnceCell::new();
        let called = |name: &str| (machines.get_or_init(|| self.called()).said(name)).to_owned();
        let known = Known {
            joel_can: &joel_can,
            jobs: &jobs,
            spent: &spent,
            family: &family,
            listed: &listed,
            windowed: &windowed,
            sharing: self.sharing,
            needs: &to_dos,
            shape: &shaped,
            put_off: &put_off,
            map: self.map.as_deref(),
            home: self.home(),
            called: &called,
        };
        read(&known)
    }

    /// Every record served, made knowing `known` at `now_ms`, with the
    /// drawers `drawn` says.
    fn made_knowing(&self, known: &Known, now_ms: u128, drawn: &Drawn) -> served::Made {
        let joel_can = known.joel_can;
        let mut reopens = self.reopens();
        let recent = self.recent(&reopens);
        // With them, the boot they're of, and the places kept.
        reopens.extend(self.placed());
        let sessions = self.in_order();
        let (answers, waiting) = (self.answers(), self.waiting());
        let rows = self.rows(&sessions, known, (&answers, &waiting));
        let mut orchestrating = HashSet::new();
        orchestrators(&rows, &mut orchestrating);
        let talked = (&answers[..], &waiting[..]);
        let drawers = self.drawers(&sessions, &orchestrating, talked, (drawn, now_ms));
        let made = served::made(&rows)
            .with_drawers(drawers)
            .with_recent(recent)
            .with_reopens(reopens)
            .with_landed(self.landed().0)
            .with_talks(self.talks_served());
        self.told_at_once(made, &sessions, &orchestrating, (joel_can, now_ms))
    }

    /// Each session's talks as served, with how its answers went beside
    /// them (receipts.rs).
    fn talks_served(&self) -> Vec<Value> {
        receipts::joined(
            inboxes::records(
                &talks::by_address(self.talks.records().map(|(_, one)| one)),
                &self.unsent,
            ),
            &receipts::by_address(self.talks.records().map(|(_, one)| one)),
            &inboxes::named,
        )
    }

    /// The drawer of each session `named` says is drawn, the facts of a
    /// talk it answered, or of one on its way, first in its glance, or
    /// in its fold where it asks him at length (`drawer::talked`).
    fn drawers(
        &self,
        sessions: &[Session],
        orchestrating: &HashSet<&str>,
        (answers, waiting): (&[Answer], &[Waiting]),
        (named, now_ms): (&Drawn, u128),
    ) -> Vec<Value> {
        let needs = |quest: &str| self.needs(quest);
        let today = clock::today();
        // Read of every session, and only for a drawer that has a
        // floor of its own harness's to say (`cell_spend.rs`).
        let now_ms = i64::try_from(now_ms).unwrap_or(i64::MAX);
        let trusted = OnceCell::new();
        let quiet =
            |id: &str| (trusted.get_or_init(|| cell_spend::quiet_of(self, now_ms))).contains(id);
        // Read of the machines when a drawer first says one.
        let machines = OnceCell::new();
        let said_as = |name: &str| (machines.get_or_init(|| self.called()).said(name)).to_owned();
        let drawn = drawer::Known {
            needs: &needs,
            spend: self.spend.as_ref(),
            budgets: self.budgets.as_ref(),
            sharing: self.sharing,
            today: &today,
            now_ms,
            quiet: &quiet,
            called: &said_as,
        };
        let called = |name: &str| session::called(sessions, name);
        sessions
            .iter()
            .filter(|one| named.draws(one.address()))
            .map(|one| {
                let orchestrates = orchestrating.contains(one.address());
                let mut drawn = drawer::drawer(*one, orchestrates, &self.words, &drawn);
                let words = &self.words;
                let answer = answers.iter().find(|said| said.address == one.address());
                let first = if let Some(answer) = answer {
                    answered::facts(answer, &words.names, &called)
                } else if let Some(waits) =
                    waiting.iter().find(|said| said.address == one.address())
                {
                    let (parts, stages) = (&words.talk_parts, &words.talk_stages);
                    answered::waiting_facts(waits, &words.names, parts, stages)
                } else {
                    Vec::new()
                };
                drawer::talked(&mut drawn, first);
                drawn
            })
            .collect()
    }
}

/// Does `to` each session's row, folded or not, as how Joel's talks to
/// them stand is said on them.
fn each_row(shown: &mut [Shown], to: &mut dyn FnMut(&mut Row)) {
    for one in shown {
        match one {
            Shown::Session(row) => to(row),
            Shown::Fold(fold) => each_row(&mut fold.held, to),
        }
    }
}

/// The addresses of those laid out as orchestrating others, folded or not.
fn orchestrators<'a>(shown: &'a [Shown], into: &mut HashSet<&'a str>) {
    for one in shown {
        match one {
            Shown::Session(row) if row.orchestrates => {
                into.insert(row.key.trim_start_matches("agent:"));
            }
            Shown::Session(_) => {}
            Shown::Fold(fold) => orchestrators(&fold.held, into),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;

    use super::*;
    use crate::weighed;

    fn inputs() -> Inputs {
        let mut inputs = Inputs {
            words: Words::from_vocabulary(crate::said::LAUNCHERS)
                .expect("the launcher's words read"),
            spend: Some(json!({"sessions": {"s-p": "$4"}, "sessionsOver": {},
                "families": {"QEST-O": {"all": "$9"}}})),
            orchestrators: Some(json!({"orchestrators": [
                {"address": "O", "short": "kelp", "title": "Kelp", "quest": "QEST-O"}]})),
            ..Inputs::default()
        };
        inputs.sessions.took(&json!({"records": [
            {"key": "session:o", "standing": "running", "here": true,
             "presence": {"addresses": ["O"], "session": "s-o", "quest": "QEST-O"}},
            {"key": "session:p", "standing": "running", "here": true,
             "presence": {"addresses": ["P"], "session": "s-p", "busy": true,
                          "orchestratedBy": "O"}},
            {"key": "session:x", "standing": "closed",
             "presence": {"addresses": ["X"]}}
        ]}));
        inputs
    }

    /// This machine is named by a session the node says is here, never by
    /// one elsewhere or one that doesn't say, whichever the node lists
    /// first, and by none while no session here names its machine: a carry
    /// home goes only to a name the node itself gave this machine, and the
    /// row of a session elsewhere is served it so.
    #[test]
    fn home_is_the_machine_of_a_session_the_node_says_is_here() {
        let mut inputs = inputs();
        inputs.sessions.took(&json!({"records": []}));
        assert_eq!(inputs.home(), None, "with no session it has no name");
        let sessions = |here: &Value| {
            json!({"records": [
                {"key": "session:a", "standing": "running", "here": false, "machine": "tern",
                 "presence": {"addresses": ["A"], "session": "s-a",
                              "questInfo": {"id": "QEST-20261115-HARBOR"}}},
                {"key": "session:u", "standing": "running", "machine": "heron",
                 "presence": {"addresses": ["U"], "session": "s-u"}},
                {"key": "session:n", "standing": "running", "here": true, "machine": here,
                 "presence": {"addresses": ["N"], "session": "s-n"}}
            ]})
        };
        inputs.sessions.took(&sessions(&json!("")));
        assert_eq!(
            inputs.home(),
            None,
            "one elsewhere, one that doesn't say and one here unnamed name none"
        );
        inputs.sessions.took(&sessions(&json!("skiff")));
        assert_eq!(inputs.home(), Some("skiff"), "the one here names it");
        // Its node calls tern petrel: the row of the one there says so,
        // and what it asks still names the machine whole.
        inputs.measured.machines.took(&json!({"records": [
            {"key": "machine:tern", "name": "tern", "declared": {"called": "petrel"}}]}));
        let served = served(&inputs);
        assert_eq!(
            served.get("row:agents:A").expect("its row")["row"]["held"]["note"],
            "on petrel",
            "the row of a session elsewhere says its machine as its node calls it"
        );
        let carries = |address: &str| -> Vec<Value> {
            served
                .get(&format!("row:agents:{address}"))
                .expect("its row")["row"]["acts"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|act| act["key"] == "verb:agent:carry")
                .cloned()
                .collect()
        };
        assert_eq!(
            carries("A"),
            [json!({"key": "verb:agent:carry",
                "ask": {"ask": "carry", "quest": "QEST-20261115-HARBOR", "to": "skiff",
                    "address": "A"}})],
            "the one elsewhere is served the carry of its quest to this machine"
        );
        assert_eq!(carries("N"), [] as [Value; 0], "and the one here none");
    }

    /// How many landings Landed's records hold.
    fn landings_in(records: &[Arc<Value>]) -> usize {
        records.iter().filter(|one| one["kind"] == "landed").count()
    }

    #[test]
    fn landed_is_made_again_only_once_what_it_reads_moved() {
        let mut inputs = inputs();
        let landing = |reference: &str| {
            json!({"key": format!("landing:s-p:{reference}"), "session": "s-p",
                "ref": reference, "at": "2026-11-11T01:00:00Z", "what": "One"})
        };
        inputs.landings.took(&json!({"records": [landing("o#1")]}));
        let now = 1_763_000_000_000;
        let (first, _) = inputs.landed_at(now);
        inputs
            .sessions
            .took(&json!({"changed": [{"key": "session:p", "step": "reading",
            "usage": {"percent": 40}}]}));
        inputs
            .teams
            .took(&json!({"records": [{"key": "team:O", "lead": "s-o"}]}));
        let (again, _) = inputs.landed_at(now + 1_000);
        assert!(
            Arc::ptr_eq(&first, &again),
            "a session's step and a team moved nothing a landing reads, yet it was made again"
        );
        inputs.landings.took(&json!({"changed": [landing("o#2")]}));
        let (second, _) = inputs.landed_at(now);
        assert_eq!(landings_in(&second), 2, "a new landing is made");
        inputs
            .sessions
            .took(&json!({"changed": [{"key": "session:p",
            "presence": {"addresses": ["P"], "session": "s-p", "busy": true,
                         "orchestratedBy": "O", "questInfo": {"title": "Mend the reef"}}}]}));
        let (renamed, _) = inputs.landed_at(now);
        assert!(
            !Arc::ptr_eq(&second, &renamed),
            "a session named anew names its landings anew, yet they were kept"
        );
        let (later, _) = inputs.landed_at(now + 60_000);
        assert!(
            Arc::ptr_eq(&renamed, &later),
            "a minute on no landing left To Try's day, yet they were made again"
        );
        let (earlier, _) = inputs.landed_at(now - 60_000);
        assert!(
            !Arc::ptr_eq(&later, &earlier),
            "a clock set back weighs To Try's day again, yet they were kept"
        );
    }

    // A landing reads otherwise by the clock alone as it leaves To
    // Try's day, and a post dated further ahead than a clock runs as
    // the clock nears its date: made again then, and at no minute
    // between.
    #[test]
    fn landed_is_made_again_as_a_time_a_landing_waits_for_comes() {
        let mut inputs = inputs();
        let ahead = NOON + 20 * 60_000;
        inputs.landings.took(&json!({"records": [
            {"key": "landing:s-p:o#1", "session": "s-p", "ref": "o#1", "what": "One",
             "person": "Press Ctrl+V to try it.", "at": NOON - landed::TRY_FOR_MS + 90_000},
            {"key": "landing:s-p:o#2", "session": "s-p", "ref": "o#2", "at": ahead,
             "posted": {"kind": "review", "change": "o/r#2"}}
        ]}));
        let tries = |records: &[Arc<Value>]| {
            let one = records.iter().find(|one| one["landed"]["ref"] == "o#1");
            one.map(|one| one["landed"]["tries"].clone())
        };
        let (first, _) = inputs.landed_at(NOON);
        let (within, _) = inputs.landed_at(NOON + 119_999);
        assert!(
            Arc::ptr_eq(&first, &within),
            "until the minute after one leaves its day nothing reads otherwise"
        );
        let (left, _) = inputs.landed_at(NOON + 120_000);
        assert_eq!(
            (tries(&first), tries(&left)),
            (Some(json!(true)), Some(json!(false))),
            "made again on the minute after it left, it asks him to try no more"
        );
        assert_eq!(
            inputs.landed_due(NOON + 120_000),
            Some(Duration::from_mins(13)),
            "and the post dated twenty minutes ahead is waited for until five from it"
        );
        let (before, _) = inputs.landed_at(NOON + 15 * 60_000 - 1);
        let (neared, _) = inputs.landed_at(NOON + 15 * 60_000);
        assert_eq!(
            (Arc::ptr_eq(&left, &before), Arc::ptr_eq(&before, &neared)),
            (true, false),
            "kept until the clock nears the post's date, and made again as it does"
        );
    }

    // The rows are made again only once something moves, so a landing
    // leaving To Try's day is a move of its own, waited for to the minute
    // Landed is weighed in.
    #[test]
    fn landed_is_due_again_as_a_landing_leaves_the_day_it_asks_for() {
        let mut inputs = inputs();
        inputs.landings.took(&json!({"records": [
            {"key": "landing:s-p:o#1", "session": "s-p", "ref": "o#1", "at": 61_000},
            {"key": "landing:s-p:o#2", "session": "s-p", "ref": "o#2", "at": 600_000}
        ]}));
        assert_eq!(inputs.landed_due(0), None, "nothing due before it's made");
        let day = u64::try_from(landed::TRY_FOR_MS).expect("a day");
        inputs.landed_at(120_000);
        assert_eq!(
            inputs.landed_due(120_000),
            Some(Duration::from_millis(61_000 + day + 59_000 - 120_000)),
            "the first to leave, at the minute after it does"
        );
        let left = 61_000 + day + 59_000;
        inputs.landed_at(i64::try_from(left).expect("a time"));
        assert_eq!(
            inputs.landed_due(i64::try_from(left).expect("a time")),
            Some(Duration::from_millis(600_000 + day - left)),
            "then the next, on its minute"
        );
        inputs.landed_at(i64::try_from(600_000 + day).expect("a time"));
        assert_eq!(
            inputs.landed_due(i64::try_from(600_000 + day).expect("a time")),
            None,
            "and none once each has left"
        );
    }

    /// Noon in UTC on 10 November 2026, a minute's start in every zone.
    const NOON: i64 = 1_794_312_000_000;

    // A live session carries landings from before the harness kept them,
    // which leave To Try's day as the node's own do.
    #[test]
    fn landed_is_due_again_as_a_landing_a_session_carries_leaves_its_day() {
        let mut inputs = inputs();
        let presence = json!({
            "addresses": ["P"], "session": "s-p", "busy": true, "orchestratedBy": "O",
            "landings": [{"ref": "o#9", "what": "Nine",
                "at": NOON - landed::TRY_FOR_MS + 30_000}]});
        let change = json!({"changed": [{"key": "session:p", "presence": presence}]});
        inputs.sessions.took(&change);
        inputs.landed_at(NOON);
        assert_eq!(
            inputs.landed_due(NOON),
            Some(Duration::from_mins(1)),
            "at the minute after it leaves"
        );
    }

    // A session that's closed is none of those Landed reads the presence
    // of, so only what's kept of its landings says one came.
    #[test]
    fn landed_is_made_again_once_a_landing_seen_in_a_presence_is_kept() {
        let mut inputs = inputs();
        let (before, _) = inputs.landed_at(NOON);
        let closed = json!({"key": "session:x", "standing": "closed",
            "presence": {"addresses": ["X"], "session": "s-x", "landings": [
                {"ref": "o#9", "what": "Nine", "at": NOON - 30_000}]}});
        inputs.seen.take(Session(&closed), NOON);
        let (after, _) = inputs.landed_at(NOON);
        assert_eq!(
            (landings_in(&before), landings_in(&after)),
            (0, 1),
            "a landing kept in the minute Landed was made in waited for the next"
        );
    }

    // One kept from a presence that says it no more (seen.rs) leaves To
    // Try's day as any does.
    #[test]
    fn landed_is_due_again_as_a_landing_seen_in_a_presence_leaves_its_day() {
        let mut inputs = inputs();
        let said = json!({"key": "session:p", "standing": "running", "here": true,
            "presence": {"addresses": ["P"], "session": "s-p", "landings": [
                {"ref": "o#9", "what": "Nine", "at": NOON - landed::TRY_FOR_MS + 30_000}]}});
        inputs.seen.take(Session(&said), NOON);
        inputs.landed_at(NOON);
        assert_eq!(
            inputs.landed_due(NOON),
            Some(Duration::from_mins(1)),
            "at the minute after it leaves"
        );
    }

    #[test]
    fn a_landing_dated_past_all_time_is_waited_for_as_long_as_can_be() {
        let mut inputs = inputs();
        inputs.landings.took(&json!({"records": [
            {"key": "landing:s-p:o#1", "session": "s-p", "ref": "o#1", "at": i64::MAX - 10}
        ]}));
        inputs.landed_at(NOON);
        let due = inputs.landed_due(NOON);
        assert!(
            due.is_some_and(|due| due > Duration::from_hours(24)),
            "waited for as long as it can be, never wrapped"
        );
    }

    // The wait for a time to come due runs on a clock a sleep stops, so
    // each wake weighs the wall's: a landing left its day, or the day
    // where Joel is ended, while the laptop slept.
    #[test]
    fn a_time_comes_due_by_the_walls_clock() {
        let mut inputs = inputs();
        (inputs.made_on, inputs.made_at) = (clock::date_of(NOON), NOON);
        assert!(!inputs.came_due(NOON), "nothing due");
        assert!(!inputs.came_due(NOON + 59_999), "within the minute");
        // Rows that read the disk, a folder still there, have nothing to
        // say it moved, so they're made again each minute.
        assert!(inputs.came_due(NOON + 60_000), "a minute on");
        assert!(inputs.came_due(NOON + landed::TRY_FOR_MS), "a day on");
        let noon = u128::try_from(NOON).expect("a time");
        let _ = inputs
            .put_off
            .put("p", "", noon - wants::PUT_OFF_FOR_MS + 30_000);
        assert!(
            !inputs.came_due(NOON + 29_999),
            "a want put off for its hour"
        );
        assert!(
            inputs.came_due(NOON + 30_000),
            "a want's hour over, though no wait for it ended"
        );
    }

    #[test]
    fn a_want_riding_a_redial_comes_due_as_its_minute_ends() {
        let mut inputs = inputs();
        let out = |since: Value| {
            json!({"records": [{"key": "session:out", "state": "unreachable",
                "standing": "running", "here": false,
                "presence": {"addresses": ["OUT"], "session": "s-out",
                    "unreachableSince": since}}]})
        };
        // Marked twenty seconds before the rows were made, at noon.
        inputs.sessions.took(&out(json!(NOON - 20_000)));
        (inputs.made_on, inputs.made_at) = (clock::date_of(NOON), NOON);
        assert_eq!(
            inputs.rides_end(NOON),
            Some(Duration::from_secs(40)),
            "its ride ends a minute from its mark"
        );
        assert!(!inputs.came_due(NOON + 39_999), "riding still");
        assert!(
            inputs.came_due(NOON + 40_000),
            "its minute over, though nothing else moved"
        );
        for (since, why) in [
            (Value::Null, "marked at no instant"),
            (json!(NOON - 60_000), "marked a minute ago"),
            (json!(NOON + 60_000), "marked a minute ahead of the clock"),
        ] {
            inputs.sessions.took(&out(since));
            assert_eq!(inputs.rides_end(NOON), None, "{why}, it rides nothing");
            assert!(!inputs.came_due(NOON + 59_999), "{why}, nothing comes due");
        }
        // Its node restarted with its link standing: marked 80 s ago, from
        // that link's last keep, seen gone by the new run 5 s ago, and all
        // 75 s between put away as seen gone.
        inputs
            .sessions
            .took(&json!({"changed": [{"key": "session:out", "presence": {
                "addresses": ["OUT"], "session": "s-out", "unreachableSince": NOON - 80_000,
                "unreachableSeen": NOON - 5_000, "unreachableSeenFor": 75_000}}]}));
        assert_eq!(
            (inputs.rides_end(NOON), inputs.came_due(NOON + 59_999)),
            (None, false),
            "a daemon that never heard it in reach lets it ride nothing"
        );
        inputs.reached.insert("OUT".to_owned(), NOON - 6_000);
        assert_eq!(
            inputs.rides_end(NOON),
            Some(Duration::from_secs(55)),
            "heard in reach a second before the node stopped, it rides from the new sight"
        );
        assert_eq!(
            (
                inputs.came_due(NOON + 54_999),
                inputs.came_due(NOON + 55_000)
            ),
            (false, true),
            "and comes due as that minute ends"
        );
    }

    #[test]
    fn a_want_rides_a_redial_in_the_rows_made_where_its_session_was_joined_before() {
        let mut inputs = inputs();
        inputs
            .sessions
            .took(&json!({"changed": [{"key": "session:far",
            "state": "unreachable", "standing": "running", "here": false,
            "machine": "skiff",
            "presence": {"addresses": ["FAR"], "session": "s-far",
                "unreachableSince": NOON,
                "wants": {"kind": "approval", "said": "May I push?"}}}]}));
        // Its row's note as the rows are made `on` ms after the node's mark.
        let noted = |inputs: &Inputs, on: i64| {
            let mut served = served::Served::default();
            served.take(inputs.made_as(u128::try_from(NOON + on).unwrap_or(0)));
            served.get("row:agents:FAR").expect("its row")["row"]["held"]["note"].clone()
        };
        assert_eq!(
            noted(&inputs, 59_000),
            "skiff, out of reach",
            "never joined from here, it rides nothing"
        );
        inputs.joined.insert("FAR".to_owned());
        assert_eq!(
            noted(&inputs, 59_000),
            "skiff, out of reach \u{b7} May I push?",
            "joined before the mark, it keeps its ask 59 s after"
        );
        assert_eq!(
            noted(&inputs, 61_000),
            "skiff, out of reach",
            "and has left 61 s after"
        );
        // Its node restarted with its link standing: the mark is 80 s old
        // and all but the last 5 s put away as seen gone.
        inputs
            .sessions
            .took(&json!({"changed": [{"key": "session:far", "presence": {
                "addresses": ["FAR"], "session": "s-far", "unreachableSince": NOON - 80_000,
                "unreachableSeen": NOON - 5_000, "unreachableSeenFor": 75_000,
                "wants": {"kind": "approval", "said": "May I push?"}}}]}));
        assert_eq!(
            noted(&inputs, 1_000),
            "skiff, out of reach",
            "never heard in reach by this daemon, it rides nothing"
        );
        inputs.reached.insert("FAR".to_owned(), NOON - 6_000);
        assert_eq!(
            noted(&inputs, 1_000),
            "skiff, out of reach \u{b7} May I push?",
            "heard in reach until its node stopped, it keeps its ask from the new sight"
        );
    }

    #[test]
    fn a_landing_comes_due_as_it_leaves_its_day() {
        let mut inputs = inputs();
        let made = NOON - 30_000;
        (inputs.made_on, inputs.made_at) = (clock::date_of(made), made);
        inputs.landings.took(&json!({"records": [
            {"key": "landing:s-p:o#1", "session": "s-p", "ref": "o#1",
             "at": NOON - landed::TRY_FOR_MS - 10_000}]}));
        inputs.landed_at(made);
        assert!(!inputs.came_due(made), "a landing not yet out of its day");
        assert!(
            inputs.came_due(NOON),
            "out of its day, on its minute, within a minute of being made"
        );
    }

    #[test]
    fn landed_is_made_again_once_any_input_it_reads_moves() {
        let mut inputs = inputs();
        inputs.landings.took(&json!({"records": [
            {"key": "landing:s-p:o#1", "session": "s-p", "ref": "o#1",
             "at": "2026-11-11T01:00:00Z", "what": "One"}]}));
        let now = 1_763_000_000_000;
        let mut was = inputs.landed_at(now).0;
        let remade = |was: &mut Arc<Vec<Arc<Value>>>, inputs: &Inputs, what: &str| {
            let made = inputs.landed_at(now).0;
            assert!(
                !Arc::ptr_eq(was, &made),
                "{what} moved, yet the landings were kept"
            );
            *was = made;
        };
        let quest = |title: &str, updated: &str| {
            json!({"changed": [{"key": "quest:QEST-O", "id": "QEST-O", "title": title,
                "updated": updated}]})
        };
        inputs.quests.took(&quest("Kelp", "07:00"));
        remade(&mut was, &inputs, "a quest's title");
        inputs.quests.took(&quest("Kelp", "07:01"));
        assert!(
            Arc::ptr_eq(&was, &inputs.landed_at(now).0),
            "a quest moved by what no landing reads, yet they were made again"
        );
        inputs.quests.took(&quest("Wrack", "07:01"));
        remade(
            &mut was,
            &inputs,
            "a quest's title, after it moved by another field",
        );
        inputs
            .read
            .at
            .insert("s-p o#1 2026-11-11T01:00:00Z".to_owned(), Some(now));
        remade(&mut was, &inputs, "what Joel read");
        assert_eq!(
            was.iter()
                .find(|one| one["kind"] == "landed")
                .map(|one| &one["landed"]["read"]),
            Some(&json!(now)),
            "made again, the landing says when Joel read it"
        );
        inputs.carried = Carried::of(&[1]);
        remade(&mut was, &inputs, "what the system carries");
        // A landing's drawer said its machine's whole name for as long
        // as nothing else of Landed moved, where the node said what the
        // machine is called after its first landing was heard.
        let tern = |called: &str| {
            json!({"records": [{"key": "machine:tern", "name": "tern",
                "declared": {"called": called}}]})
        };
        let hear = |inputs: &mut Inputs, called: &str| {
            let told = crate::measured::Told::Machines(tern(called));
            inputs.measured.hear(told, std::time::Instant::now());
        };
        hear(&mut inputs, "petrel");
        remade(&mut was, &inputs, "what a machine is called");
        hear(&mut inputs, "petrel");
        assert!(
            Arc::ptr_eq(&was, &inputs.landed_at(now).0),
            "a machine told again as it was called, yet the landings were made again"
        );
        // Each step says the whole presence, which a change replaces, so
        // only the one field it names moves; titled by its quest, the
        // session's title doesn't follow its address.
        let present = |address: &str, id: &str, landings: Value| {
            json!({"changed": [{"key": "session:p", "presence": {
                "addresses": [address], "session": id, "busy": true,
                "orchestratedBy": "O", "questInfo": {"title": "Kelp"},
                "landings": landings}}]})
        };
        // Null reads as the landings the presence named none of before.
        inputs.sessions.took(&present("P", "s-p", Value::Null));
        remade(&mut was, &inputs, "a live session's title");
        inputs
            .sessions
            .took(&present("P", "s-p", json!([{"ref": "o#3"}])));
        remade(&mut was, &inputs, "a live session's landings");
        inputs
            .sessions
            .took(&present("P2", "s-p", json!([{"ref": "o#3"}])));
        remade(&mut was, &inputs, "a live session's address");
        inputs
            .sessions
            .took(&present("P2", "s-p2", json!([{"ref": "o#3"}])));
        remade(&mut was, &inputs, "a live session's id");
        inputs
            .talks
            .took(&json!({"changed": [{"key": "talk:t-2", "id": "t-2", "stage": "sent"}]}));
        assert!(
            Arc::ptr_eq(&was, &inputs.landed_at(now).0),
            "with nothing fed back no landing reads a talk, yet one moving made them again"
        );
        let fed =
            |sent: &str| json!({"by": "talk", "landing": "landing:s-p:o#1", "sent": sent, "at": 1});
        inputs.fed_back.push(fed("t-1"));
        remade(&mut was, &inputs, "the first of Joel's words fed back");
        // Talks have moved by now, so only how many were fed back differs.
        inputs.fed_back.push(fed("t-2"));
        remade(&mut was, &inputs, "more of Joel's words fed back");
        inputs
            .talks
            .took(&json!({"changed": [{"key": "talk:t-1", "id": "t-1", "stage": "read"}]}));
        remade(&mut was, &inputs, "a talk, with something fed back");
    }

    /// Landed's records, as `Inputs::landed` answers them.
    type Landed = Arc<Vec<Arc<Value>>>;

    /// Landed's records as made now from what was last made, and as
    /// made now from nothing.
    fn landed_in_part_and_whole(inputs: &Inputs, now: i64) -> (Landed, Landed) {
        let made = inputs.landed_at(now).0;
        let last = |inputs: &Inputs| inputs.landed_made.0.lock().expect("the last made").take();
        let kept = last(inputs);
        let whole = inputs.landed_at(now).0;
        let from_nothing = last(inputs);
        assert!(from_nothing.is_some(), "a making keeps what it made");
        *inputs.landed_made.0.lock().expect("the last made") = kept;
        (made, whole)
    }

    // Only the landings of those whose own sayings moved are made
    // again, which what every landing reads alike is none of: a
    // record kept through one of those says what it said before.
    #[test]
    fn landed_is_made_whole_again_once_what_every_landing_reads_alike_moves() {
        const AT: &str = "2026-11-11T01:00:00Z";
        let mut inputs = inputs();
        let landing = |session: &str, reference: &str| {
            json!({"key": format!("landing:{session}:{reference}"), "session": session,
                "ref": reference, "at": AT, "what": "One", "quest": "QEST-O",
                "machine": "tern", "person": "Press Ctrl+V to try it."})
        };
        inputs.landings.took(&json!({"records": [
            landing("s-gone", "core.nix#1"), landing("s-p", "core.nix#2")]}));
        inputs.carried = Carried::of(&[1, 2]);
        let now = clock::ms_of(&json!(AT)).expect("a time") + 3_600_000;
        let first = inputs.landed_at(now).0;
        let record = |made: &[Arc<Value>], reference: &str| {
            let named = |one: &&Arc<Value>| one["landed"]["ref"] == reference;
            Arc::clone(made.iter().find(named).expect("a landing of that ref"))
        };
        inputs
            .landings
            .took(&json!({"changed": [landing("s-p", "core.nix#3")]}));
        let (made, whole) = landed_in_part_and_whole(&inputs, now);
        assert_eq!(made, whole, "a landing come");
        assert!(
            Arc::ptr_eq(&record(&first, "core.nix#1"), &record(&made, "core.nix#1")),
            "another session's landing came, yet this one's was made again"
        );
        let quest = json!({"changed": [{"key": "quest:QEST-O", "id": "QEST-O", "title": "Kelp"}]});
        inputs.quests.took(&quest);
        let (made, whole) = landed_in_part_and_whole(&inputs, now);
        assert_eq!(made, whole, "a quest's title");
        inputs.carried = Carried::of(&[2]);
        let (made, whole) = landed_in_part_and_whole(&inputs, now);
        assert_eq!(made, whole, "what the system carries");
        let machines = json!({"records": [{"key": "machine:tern", "name": "tern",
            "declared": {"called": "petrel"}}]});
        let told = crate::measured::Told::Machines(machines);
        inputs.measured.hear(told, std::time::Instant::now());
        let (made, whole) = landed_in_part_and_whole(&inputs, now);
        assert_eq!(made, whole, "what a machine is called");
        let key = record(&made, "core.nix#1")["key"].clone();
        inputs
            .fed_back
            .push(json!({"by": "talk", "landing": key, "sent": "t-1", "at": 1}));
        let (made, whole) = landed_in_part_and_whole(&inputs, now);
        assert_eq!(made, whole, "his words on a landing");
        inputs
            .talks
            .took(&json!({"changed": [{"key": "talk:t-1", "id": "t-1",
            "lines": [{"stage": "read", "text": "too dim"}]}]}));
        let (made, whole) = landed_in_part_and_whole(&inputs, now);
        assert_eq!(made, whole, "the talk his words were sent as");
        let (made, whole) = landed_in_part_and_whole(&inputs, now + landed::TRY_FOR_MS);
        assert_eq!(made, whole, "their day over");
        let (made, whole) = landed_in_part_and_whole(&inputs, now);
        assert_eq!(made, whole, "the clock set back to within their day");
    }

    // A landing reads, of all the talks, only those Joel's words on it
    // were sent as, and one line of his fed back is kept for good.
    #[test]
    fn landed_is_made_again_by_no_talk_but_one_joels_words_on_a_landing_were_sent_as() {
        let mut inputs = inputs();
        inputs.landings.took(&json!({"records": [
            {"key": "landing:s:o#1", "session": "s", "ref": "o#1",
             "at": "2026-11-11T01:00:00Z", "what": "One"}]}));
        inputs
            .fed_back
            .push(json!({"at": 7, "by": "talk", "sent": "talk-7",
            "landing": "landed:agents:s o#1 2026-11-11T01:00:00Z", "words": "too dim"}));
        let talk = |id: &str, stage: &str| {
            json!({"changed": [{"key": format!("talk:S:{id}"), "id": id,
                "lines": [{"stage": stage, "text": "too dim"}]}]})
        };
        let now = 1_763_000_000_000;
        let stage = |made: &Arc<Vec<Arc<Value>>>| {
            let landing = made.iter().find(|one| one["kind"] == "landed");
            landing.map(|one| one["landed"]["said"][0]["stage"].clone())
        };
        inputs.talks.took(&talk("talk-7", "delivered"));
        let first = inputs.landed_at(now).0;
        inputs.talks.took(&talk("talk-8", "delivered"));
        let other = inputs.landed_at(now).0;
        inputs.talks.took(&talk("talk-8", "read"));
        let again = inputs.landed_at(now).0;
        assert!(
            Arc::ptr_eq(&first, &other) && Arc::ptr_eq(&first, &again),
            "a talk no word of his on a landing was sent as moved, yet they were made again"
        );
        inputs.talks.took(&talk("talk-7", "read"));
        let read = inputs.landed_at(now).0;
        assert_eq!(
            (Arc::ptr_eq(&first, &read), stage(&first), stage(&read)),
            (false, Some(json!("delivered")), Some(json!("read"))),
            "the talk his words were sent as was read, which the landing says"
        );
        inputs.talks.took(&json!({"gone": ["talk:S:talk-7"]}));
        let gone = inputs.landed_at(now).0;
        assert_eq!(
            (Arc::ptr_eq(&read, &gone), stage(&gone)),
            (false, Some(json!("sent"))),
            "the talk his words were sent as is held no longer, which the landing says"
        );
    }

    #[test]
    fn a_sessions_window_was_used_when_the_oldest_opened_with_its_app_id_was() {
        let mut inputs = inputs();
        inputs.sessions.took(&json!({"records": [
            {"key": "session:o", "standing": "running", "window": {"app_id": "pi-session.1"},
             "presence": {"addresses": ["O"]}},
            {"key": "session:p", "standing": "running",
             "presence": {"addresses": ["P"], "session": "s-p", "hosted": true}},
            {"key": "session:q", "standing": "running", "presence": {"addresses": ["Q"]}}
        ]}));
        inputs.windows.took(&json!({"records": [
            {"key": "window:7", "id": 7, "opened": "pi-session.1", "order": 10},
            {"key": "window:9", "id": 9, "opened": "pi-session.1", "order": 99},
            {"key": "window:8", "id": 8, "opened": "pi-hosted.s-p", "order": 20},
            {"key": "window:3", "id": 3, "opened": "kitty", "order": 50}
        ]}));
        let used = inputs.used();
        assert_eq!(used.get("O"), Some(&10), "the oldest window of its app id");
        assert_eq!(used.get("P"), Some(&20), "a hosted one's viewer");
        assert_eq!(
            used.get("Q"),
            None,
            "one opened without an app id isn't said"
        );
    }

    #[test]
    fn every_session_ended_ones_too_is_served_as_a_cell() {
        let served = served(&inputs());
        assert_eq!(
            served.get("agent-cell:agents:X").map(|one| &one["goes"]),
            Some(&json!(null)),
            "the closed X, which in_order leaves out, is a cell going nowhere"
        );
        assert_eq!(
            served.get("agent-cell:agents:P").map(|one| &one["goes"]),
            Some(&json!("P"))
        );
    }

    #[test]
    fn each_session_here_is_served_with_its_window() {
        let mut inputs = inputs();
        inputs.sessions.took(&json!({"records": [
            {"key": "session:o", "standing": "running", "here": true,
             "window": {"terminal": "kitty", "within": "unix:@kitty-4", "id": 2,
                "app_id": "pi-session.1"},
             "presence": {"addresses": ["O"]}}
        ]}));
        inputs.windows.took(&json!({"records": [
            {"key": "window:7", "id": 7, "pid": 4, "opened": "pi-session.1"}
        ]}));
        let served = served(&inputs);
        let record = served.get("agent-window:agents:O").expect("its record");
        assert_eq!(
            (&record["window"], &record["kitty"]["id"]),
            (&json!("window:7"), &json!("2")),
            "the window opened with its app id, in its kitty's pane"
        );
    }

    // The shut launcher is told of the rows once in ten seconds, and
    // every making between made each of them for it (journal,
    // 2026-12-16).
    #[test]
    fn a_light_making_makes_what_is_told_at_once_and_leaves_the_rest_served() {
        let now = 1_800_000_000_000;
        let mut inputs = inputs();
        // Each in a window, which says the orchestration it is under.
        let window = |id: u64| {
            json!({"terminal": "kitty", "within": "unix:@kitty-4", "id": id,
                "app_id": format!("pi-session.{id}")})
        };
        inputs.sessions.took(&json!({"changed": [
            {"key": "session:o", "window": window(1)},
            {"key": "session:p", "window": window(2)}
        ]}));
        inputs.windows.took(&json!({"records": [
            {"key": "window:7", "id": 7, "pid": 4, "opened": "pi-session.1"},
            {"key": "window:8", "id": 8, "pid": 5, "opened": "pi-session.2"}
        ]}));
        let mut served = served::Served::default();
        let whole = served.take(inputs.made_as(now));
        let under = |served: &served::Served| {
            let window = served.get("agent-window:agents:P");
            window.map(|one| one["orchestration"]["address"].clone())
        };
        assert_eq!(
            under(&served),
            Some(json!("O")),
            "a whole making says whose orchestration a session's window is under"
        );
        let kinds = |moved: &served::Moved| -> Vec<String> {
            let kinds = moved.changed.iter().map(|one| one["kind"].as_str());
            let mut kinds: Vec<String> = kinds.flatten().map(str::to_owned).collect();
            kinds.sort_unstable();
            kinds.dedup();
            kinds
        };
        let known = |kind: &String| {
            served::LIGHT.contains(&kind.as_str()) || served::WHOLE.contains(&kind.as_str())
        };
        assert!(
            kinds(&whole).iter().all(known),
            "each kind a whole making makes is one a light one makes or leaves: {:?}",
            kinds(&whole)
        );
        let again = inputs
            .made_light(now, &served)
            .map(|made| served.take(made));
        assert_eq!(
            again,
            Some(served::Moved::default()),
            "a light making of the same inputs reads as the whole one did"
        );
        // O parks asking Joel, P's step moves and the closed X is gone.
        inputs.sessions.took(&json!({"records": [
            {"key": "session:o", "standing": "parked", "here": true, "window": window(1),
             "presence": {"addresses": ["O"], "session": "s-o", "quest": "QEST-O",
                "wants": {"kind": "question", "said": "which tide?",
                    "since": "2026-11-13T05:00:00Z"}}},
            {"key": "session:p", "standing": "running", "here": true, "window": window(2),
             "presence": {"addresses": ["P"], "session": "s-p", "orchestratedBy": "O"}}
        ]}));
        let row_was = served.get("row:agents:O").cloned();
        let light = inputs
            .made_light(now, &served)
            .map(|made| served.take(made));
        let light = light.expect("no row to come, so a light making");
        assert_eq!(
            (
                kinds(&light)
                    .iter()
                    .all(|kind| served::LIGHT.contains(&kind.as_str())),
                light
                    .changed
                    .iter()
                    .any(|one| one["key"] == "want:agents:O"),
                &light.gone,
                served.get("row:agents:O").cloned() == row_was,
                under(&served),
            ),
            (
                true,
                true,
                &vec!["agent-cell:agents:X".to_owned()],
                true,
                Some(json!("O"))
            ),
            "its want is told at once and the ended cell let go, its row left as served, \
             and its worker's window still under it, the tree laid to say so"
        );
        let rest = served.take(inputs.made_as(now));
        assert_eq!(
            (
                kinds(&rest)
                    .iter()
                    .any(|kind| served::LIGHT.contains(&kind.as_str())),
                rest.changed.iter().any(|one| one["key"] == "row:agents:O"),
                &rest.gone,
            ),
            (false, true, &vec!["recent:agents:x".to_owned()]),
            "the whole making after it moves the rows, lets Recent's go and moves \
             nothing a light one made"
        );
    }

    // A row to come is told at once whatever a watch's pace, and made
    // whole for each, the drawers, Recent, Landed and the talks were
    // most of what 23 to 40 makings a minute cost (journal, 2026-12-17).
    #[test]
    fn a_making_of_the_rows_makes_each_row_as_a_whole_one_and_nothing_beside() {
        let now = 1_800_000_000_000;
        let mut inputs = inputs();
        let mut served = served::Served::default();
        served.take(inputs.made_as(now));
        let same = served.take(inputs.made_rows(now));
        inputs.sessions.took(&json!({"changed": [
            {"key": "session:n", "standing": "running", "here": true,
             "presence": {"addresses": ["N"], "session": "s-n"}}
        ]}));
        let kinds = |moved: &served::Moved, of: &[&str]| {
            let mut kinds = moved.changed.iter().filter_map(|one| one["kind"].as_str());
            kinds.all(|kind| of.contains(&kind))
        };
        let has = |moved: &served::Moved, key: &str| {
            let mut keys = moved.changed.iter().map(|one| &one["key"]);
            keys.any(|one| one == key)
        };
        let begun = served.take(inputs.made_rows(now));
        let told_at_once = [&["row"][..], &served::LIGHT[..]].concat();
        let drawn = served.get("drawer:agents:N").is_some();
        let rest = served.take(inputs.made_as(now));
        assert_eq!(
            (
                same,
                has(&begun, "row:agents:N"),
                kinds(&begun, &told_at_once),
                drawn,
                has(&rest, "drawer:agents:N"),
                kinds(&rest, &["drawer"]),
            ),
            (served::Moved::default(), true, true, false, true, true),
            "of the same inputs it reads as the whole one did; a session begun has \
             its row by it, with only rows and what is told at once, and no drawer; \
             and the whole making after it draws that and moves no row"
        );
    }

    // A paced watch is told at once only of a record new to it
    // (daemon-serve's change.rs), so a making of the rows whose rows
    // are the ones served told it nothing sooner: 8 to 16 a minute at
    // rest, about 17 ms each (journal, 2026-12-17).
    #[test]
    fn the_rows_are_made_only_as_one_comes_or_goes() {
        use std::time::Instant;

        use crate::floor::{Lift, Moved};

        let mut inputs = inputs();
        let (mut served, mut floor) = (served::Served::default(), Floor::default());
        let start = Instant::now();
        // The making the floor lets run for what may bring a row,
        // so long after the first, a watch next told ten seconds on:
        // how much it made, the rows it moved and the rows gone.
        let mut made = |inputs: &Inputs, after: u64| {
            floor.paced(Some(Duration::from_secs(10)));
            floor.makes(Moved::Rows, Lift::None, start + Duration::from_secs(after));
            let moved = served.take(inputs.made_by(&mut floor, &served));
            let keys = moved.changed.iter().filter_map(|one| one["key"].as_str());
            let rows = |keys: &mut dyn Iterator<Item = &str>| -> Vec<String> {
                let rows = keys.filter(|key| key.starts_with("row:"));
                rows.map(str::to_owned).collect()
            };
            let gone = rows(&mut moved.gone.iter().map(String::as_str));
            (floor.tier(), rows(&mut { keys }), gone)
        };
        let first = made(&inputs, 0).0;
        let session = |address: &str, standing: &str| {
            json!({"key": format!("session:{}", address.to_lowercase()), "standing": standing,
                "here": true, "presence": {"addresses": [address], "session": "s"}})
        };
        inputs
            .sessions
            .took(&json!({"changed": [session("O", "parked")]}));
        let same = made(&inputs, 2);
        inputs
            .sessions
            .took(&json!({"changed": [session("N", "running")]}));
        let begun = made(&inputs, 4);
        inputs.sessions.took(&json!({"gone": ["session:n"]}));
        let gone = made(&inputs, 6);
        let rows = |rows: &[&str]| rows.iter().map(|one| (*one).to_owned()).collect();
        assert_eq!(
            (first, same, begun, gone),
            (
                Tier::Whole,
                (Tier::Laid, Vec::new(), Vec::new()),
                (
                    Tier::Rows,
                    rows(&["row:agents:N", "row:agents:O"]),
                    Vec::new()
                ),
                (Tier::Rows, Vec::new(), rows(&["row:agents:N"])),
            ),
            "the first making is whole; a session that stands otherwise, its rows the \
             ones served, has only what is told at once made, and no row moves; one \
             begun has the rows made, its own and the one left as served with it; \
             and one gone has them made, its row let go"
        );
    }

    // A light making leaves as served every record only a whole one
    // makes, so no field it is made for may bring one of those but a
    // fold, which it looks for.
    #[test]
    fn how_a_session_does_brings_no_record_a_light_making_leaves_but_a_fold() {
        let now = 1_800_000_000_000;
        // The fixture's sessions and one elsewhere that asks Joel, whose
        // reach and standing decide the most.
        let held = || {
            let mut inputs = inputs();
            inputs.sessions.took(&json!({"changed": [
                {"key": "session:e", "standing": "running", "here": false, "machine": "reef",
                 "presence": {"addresses": ["E"], "session": "s-e", "machine": "reef",
                    "wants": {"kind": "question", "said": "which tide?",
                        "since": "2026-11-13T05:00:00Z"}}}
            ]}));
            inputs
        };
        let keys = |inputs: &Inputs| {
            let mut served = served::Served::default();
            let made = served.take(inputs.made_as(now));
            let whole = |one: &&Value| served::WHOLE.contains(&one["kind"].as_str().unwrap_or(""));
            let keys = made.changed.iter().filter(whole);
            let keys = keys.filter_map(|one| one["key"].as_str());
            let kept = keys.filter(|key| !key.starts_with("row:agents:fold:"));
            let mut kept: Vec<String> = kept.map(str::to_owned).collect();
            kept.sort_unstable();
            kept
        };
        let as_they_were = keys(&held());
        assert!(
            as_they_were.contains(&"row:agents:E".to_owned()),
            "the one elsewhere has its row: {as_they_were:?}"
        );
        // Each word a reader of these fields branches on (session.rs,
        // standing.rs), and what none knows.
        let said = ["unreachable", "ended", "parked", "paused", "busy", "tide"].map(Value::from);
        let others = [json!(true), json!(false), json!({"now": 9}), Value::Null];
        let mut brought = Vec::new();
        for (field, session) in weighed::DOING
            .iter()
            .flat_map(|field| ["session:p", "session:e"].map(|session| (*field, session)))
        {
            for value in said.iter().chain(&others) {
                // A session going out of reach, or coming back, is named
                // `reach` by the weighing and made with the rows (floor.rs).
                if field == "state" && value == "unreachable" {
                    continue;
                }
                let mut inputs = held();
                let mut record = json!({"key": session});
                match field.strip_prefix("presence.") {
                    Some(under) => {
                        let mut presence =
                            inputs.sessions.get(session).expect("held")["presence"].clone();
                        presence[under] = value.clone();
                        record["presence"] = presence;
                    }
                    None => record[field] = value.clone(),
                }
                inputs.sessions.took(&json!({"changed": [record]}));
                if keys(&inputs) != as_they_were {
                    brought.push((field, session, value.clone()));
                }
            }
        }
        assert_eq!(
            brought,
            Vec::new(),
            "each field a light making is made for, said each way of a session here \
             and of one elsewhere that asks, leaves every record only a whole making \
             makes, but a fold, as there as it was"
        );
    }

    /// The fixture's sessions with one elsewhere that asks Joel, one in
    /// a window, and two more under the orchestrator: one that only
    /// waits and one working, so a second that waits brings their fold.
    fn held_with_a_fold_to_come() -> Inputs {
        let mut inputs = inputs();
        let under = |address: &str, busy: bool| {
            json!({"key": format!("session:{}", address.to_lowercase()),
                "standing": "running", "here": true,
                "presence": {"addresses": [address], "session": format!("s-{address}"),
                    "busy": busy, "orchestratedBy": "O"}})
        };
        inputs.sessions.took(&json!({"changed": [
            {"key": "session:e", "standing": "running", "here": false, "machine": "reef",
             "presence": {"addresses": ["E"], "session": "s-e", "machine": "reef",
                "wants": {"kind": "question", "said": "which tide?",
                    "since": "2026-11-13T05:00:00Z"}}},
            {"key": "session:w", "standing": "running", "here": true,
             "window": {"terminal": "kitty", "within": "unix:@kitty-7", "id": 1},
             "presence": {"addresses": ["W"], "session": "s-w"}},
            under("Q", false),
            under("R", true)
        ]}));
        inputs
    }

    /// `inputs` with `session` saying `field` as `value`.
    fn saying(mut inputs: Inputs, session: &str, field: &str, value: &Value) -> Inputs {
        let mut record = json!({"key": session});
        match field.strip_prefix("presence.") {
            Some(under) => {
                let mut presence = inputs.sessions.get(session).expect("held")["presence"].clone();
                presence[under] = value.clone();
                record["presence"] = presence;
            }
            None => record[field] = value.clone(),
        }
        inputs.sessions.took(&json!({"changed": [record]}));
        inputs
    }

    /// What a whole making of `inputs` at `now` serves.
    fn served_whole(inputs: &Inputs, now: u128) -> served::Served {
        let mut served = served::Served::default();
        let _ = served.take(inputs.made_as(now));
        served
    }

    /// What a light making of `inputs` at `now` moves of what is
    /// `served`, or none where it gives way to one of the rows.
    fn light_moves(
        inputs: &Inputs,
        served: &mut served::Served,
        now: u128,
    ) -> Option<served::Moved> {
        let made = inputs.made_light(now, served)?;
        Some(served.take(made))
    }

    /// Each way a field is said of a session in the cases below: the
    /// words a state or a standing may say, and what is no word, a job
    /// waited on long past its time among them, which marks a cell
    /// stuck (standing.rs's `late`).
    fn ways() -> Vec<Value> {
        let said = [
            "unreachable",
            "ended",
            "parked",
            "paused",
            "busy",
            "waiting",
            "tide",
        ];
        let others = [
            json!(true),
            json!(false),
            json!({"now": 9}),
            json!([{"job": "j7", "label": "cargo test", "until": 1_799_000_000_000_i64}]),
            json!(7),
            Value::Null,
        ];
        said.map(Value::from).into_iter().chain(others).collect()
    }

    // No making is let run where sessions say only whether they work
    // or listen and the tree lays no fold it didn't before (sources.rs's
    // `weighed`). So each such field, said each way of each kind of
    // session, must move no record a light making makes where no fold
    // came by it, or the bell, the bar and a window found by its
    // session would be as late as the launcher's pace; and where one
    // came, the light making let run must find it.
    #[test]
    fn whether_a_session_works_or_listens_moves_no_record_told_at_once_but_a_fold() {
        let now = 1_800_000_000_000;
        let ms = i64::try_from(now).expect("a time that fits");
        let held = held_with_a_fold_to_come;
        let before = held().folds(ms);
        let mut as_served = served_whole(&held(), now);
        let ways = ways();
        let sessions = [
            "session:p",
            "session:e",
            "session:w",
            "session:q",
            "session:r",
            "session:o",
        ];
        let (mut came, mut brought) = (Vec::new(), Vec::new());
        for (field, session) in weighed::STANDS
            .iter()
            .flat_map(|field| sessions.map(|session| (*field, session)))
        {
            for value in &ways {
                // A session going out of reach, or coming back, is named
                // `reach` by the weighing and made with the rows (turns.rs).
                if field == "state" && value == "unreachable" {
                    continue;
                }
                let inputs = saying(held(), session, field, value);
                let folds = inputs.fold_came(Some(&before), ms);
                let moved = light_moves(&inputs, &mut as_served, now);
                if folds {
                    came.push((field, session, value.clone()));
                }
                if moved != (!folds).then(served::Moved::default) {
                    brought.push((field, session, value.clone()));
                    as_served = served_whole(&held(), now);
                }
            }
        }
        assert_eq!(
            brought,
            Vec::new(),
            "each field saying whether a session works or listens, said each way of \
             a session that works under another, one elsewhere that asks, one in a \
             window, one that only waits, one that works beside it and one that \
             orchestrates, moves no record a light making makes where no fold came, \
             and has the light making give way to the rows where one did"
        );
        // A fold laid before, gone as its member works again, is none
        // to come: the row served is left for the whole making.
        let folded = || saying(held(), "session:r", "presence.busy", &json!(false));
        let unfolded = saying(folded(), "session:r", "presence.busy", &json!(true));
        let mut with_fold = served_whole(&folded(), now);
        assert_eq!(
            (
                before,
                folded().folds(ms),
                came.contains(&("presence.busy", "session:r", json!(false))),
                came.contains(&("presence.state", "session:r", json!("parked"))),
                came.iter().any(|(field, ..)| *field == "state"),
                unfolded.fold_came(Some(&folded().folds(ms)), ms),
                light_moves(&unfolded, &mut with_fold, now),
                held().fold_came(None, ms),
            ),
            (
                Vec::new(),
                vec!["agents:fold:O".to_owned()],
                true,
                true,
                false,
                false,
                Some(served::Moved::default()),
                true,
            ),
            "no fold is laid at first and one is once the second session only \
             waits; it comes as that one stops working or parks, and never by \
             the node's word for a session's state; a fold gone is none to come \
             and moves no record told at once; and one is taken to have come \
             where none were laid before"
        );
    }

    // No making is let run for a field told at a pace (floor.rs), so
    // none of them may move a record a light making makes, nor bring
    // the fold it looks for: the bell, the bar and a window found by
    // its session would each be as late as the launcher's pace.
    #[test]
    fn what_is_told_at_a_pace_moves_no_record_told_at_once() {
        let now = 1_800_000_000_000;
        let served = || served_whole(&held_with_a_fold_to_come(), now);
        let moves = |inputs: &Inputs, served: &mut served::Served| light_moves(inputs, served, now);
        let mut as_served = served();
        let kinds = as_served
            .but_landed()
            .filter_map(|one| one["kind"].as_str());
        let kinds: HashSet<String> = kinds.map(str::to_owned).collect();
        let folds = saying(
            held_with_a_fold_to_come(),
            "session:r",
            "presence.busy",
            &json!(false),
        );
        assert_eq!(
            (
                ["want", "agent-window", "agent-cell"].map(|kind| kinds.contains(kind)),
                moves(&held_with_a_fold_to_come(), &mut as_served),
                moves(&folds, &mut as_served),
            ),
            ([true; 3], Some(served::Moved::default()), None),
            "a want, a window and a cell are served, a light making of the same moves \
             none, and a second session that only waits brings a fold: {kinds:?}"
        );
        let ways = ways();
        let sessions = [
            "session:p",
            "session:e",
            "session:w",
            "session:q",
            "session:o",
        ];
        let mut brought = Vec::new();
        for (field, session) in weighed::PACED
            .iter()
            .flat_map(|field| sessions.map(|session| (*field, session)))
        {
            for value in &ways {
                let inputs = saying(held_with_a_fold_to_come(), session, field, value);
                if moves(&inputs, &mut as_served) != Some(served::Moved::default()) {
                    brought.push((field, session, value.clone()));
                    as_served = served();
                }
            }
        }
        assert_eq!(
            brought,
            Vec::new(),
            "each field told at a pace, said each way of a session that works under \
             another, one elsewhere that asks, one in a window, one that only waits \
             and one that orchestrates, moves no record a light making makes and \
             brings no fold"
        );
    }

    #[test]
    fn a_line_said_over_a_portal_opened_by_hand_names_the_cell_it_shows() {
        // Joel's line of 2026-12-09 21:02Z, from the node's word to who's named: a
        // hosted session the node says is in a pane of a kitty of its own, with
        // no app id, and that kitty's one window; its own viewer is open too,
        // which left the portal's window naming nobody.
        let mut inputs = inputs();
        inputs.sessions.took(&json!({"records": [
            {"key": "session:reef", "standing": "running", "here": true,
             "window": {"terminal": "kitty", "within": "unix:@kitty-7", "id": 1},
             "presence": {"addresses": ["REEF"], "hosted": true, "session": "s-reef"}}
        ]}));
        inputs.windows.took(&json!({"records": [
            {"key": "window:2", "id": 2, "pid": 7, "opened": "kitty"},
            {"key": "window:4", "id": 4, "pid": 9, "opened": "kitty"},
            {"key": "window:6", "id": 6, "pid": 1, "opened": "pi-hosted.s-reef"}
        ]}));
        let served = served(&inputs);
        let routes = crate::tell::Routes::default();
        routes.hold(
            inputs.sessions.records().map(|(_, one)| Session(one)),
            inputs.quests.records().map(|(_, one)| one),
            served.but_landed(),
        );
        let named = |window: u64| routes.in_window(&json!(window)).map(|heard| heard.to);
        assert_eq!(
            (named(2), named(6), named(4)),
            (Some("REEF".to_owned()), Some("REEF".to_owned()), None),
            "the portal's window names the cell it shows, as its own viewer does, and \
             another kitty's names nobody"
        );
    }

    #[test]
    fn an_orchestrators_rows_wear_its_teams_shape_once_the_node_says_it() {
        let mut inputs = inputs();
        let mut shown = served(&inputs);
        inputs.teams.took(&json!({"records": [
            {"key": "team:O", "lead": "s-o", "glyph": "hexagon"},
            {"key": "team:P", "lead": "s-p", "glyph": "circle"}
        ]}));
        let moved = shown.take(inputs.made());
        let keys: Vec<_> = moved.changed.iter().map(|one| one["key"].clone()).collect();
        assert_eq!(
            keys,
            [json!("row:agents:O")],
            "the orchestrator's row moves, and no one else's"
        );
        let glyph = |key: &str| shown.get(key).expect("its row")["row"]["glyph"].clone();
        assert_eq!(
            [glyph("row:agents:O"), glyph("row:agents:P")],
            [json!("shapeHexagon"), json!("agent")],
            "its team's shape on its row; one orchestrating no one keeps the agent's mark"
        );
    }

    #[test]
    fn what_a_session_asks_joel_is_served_as_its_want() {
        let mut inputs = inputs();
        inputs.sessions.took(&json!({"records": [
            {"key": "session:o", "standing": "parked",
             "presence": {"addresses": ["O"], "wants": {"kind": "question",
                "said": "which tide?", "since": "2026-11-13T05:00:00Z"}}}
        ]}));
        let served = served(&inputs);
        let record = served.get("want:agents:O").expect("its want");
        assert_eq!(
            (&record["asked"], &record["parked"]),
            (&json!("which tide?"), &json!(true)),
            "what it asked, and that it's parked waiting"
        );
    }

    /// No record the daemon serves holds a letter of a secret's item
    /// or its command where a session's want says a payload as its
    /// line, a line past the most, a payload as the whole ask beside
    /// a line of words, a payload as the line beside an ask in words,
    /// or a payload's cut start as the line beside the whole of it.
    /// Each reader that served one unweighed
    /// was found alone, a file at a time (the drawer's whole ask, then
    /// the row's note; councils, 2026-12-11), each with a case of its
    /// own, so this one holds at once every record made of seven
    /// sessions, six here and running and one parked, with the words,
    /// a spend and one orchestrator given. It reaches no talk, no
    /// session elsewhere, no network and none at the top, so a reader
    /// that draws a want only under one of those wants a case of its
    /// own (a later council). The row and the want records say what
    /// was held, so the case can't pass on sessions that were never
    /// read.
    ///
    /// R and S are on the road a row and a drawer took later,
    /// the whole ask said where the line is held: every session before
    /// them gave the same text as line and ask, or a line that isn't
    /// held, so nothing here stood between a payload as the whole ask
    /// and that road, and none showed that the row and the want's
    /// record say the same ask (two readers of a council, 2026-12-11).
    /// The last two are on the road taken after that, the whole ask
    /// said where a want says no line or one that draws nothing: none
    /// before them reached it, so a reader taking the ask as written
    /// there was held by no record (a reader of the council after).
    ///
    /// The line past the most is prose ahead of the payload, which
    /// only the most holds: led by the payload's own brace it was held
    /// as a payload too, and the case stood green with the most taken
    /// away (the same council).
    #[test]
    fn a_held_line_is_in_no_record_served() {
        let payload = r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#;
        let long = format!("Secret for gh: {payload}{}", "x".repeat(4000));
        let mut inputs = inputs();
        inputs.sessions.took(&json!({"records": [
            {"key": "session:o", "standing": "running", "here": true,
             "presence": {"addresses": ["O"], "session": "s-o", "worksOn": "mends the reef",
                "wants": {"kind": "approval", "said": payload,
                    "since": "2026-11-13T05:00:00Z"}}},
            {"key": "session:p", "standing": "parked",
             "presence": {"addresses": ["P"], "session": "s-p",
                "wants": {"kind": "question", "said": long, "asked": long}}},
            {"key": "session:q", "standing": "running", "here": true,
             "presence": {"addresses": ["Q"], "session": "s-q", "worksOn": "mends the reef",
                "wants": {"kind": "approval", "said": "a secret for gh", "asked": payload,
                    "since": "2026-11-13T06:00:00Z"}}},
            {"key": "session:r", "standing": "running", "here": true,
             "presence": {"addresses": ["R"], "session": "s-r", "worksOn": "mends the reef",
                "wants": {"kind": "approval", "said": payload, "asked": "Which tide?",
                    "since": "2026-11-13T07:00:00Z"}}},
            {"key": "session:s", "standing": "running", "here": true,
             "presence": {"addresses": ["S"], "session": "s-s", "worksOn": "mends the reef",
                "wants": {"kind": "question", "said": format!("{}\u{2026}", &payload[..40]),
                    "asked": payload, "since": "2026-11-13T08:00:00Z"}}},
            {"key": "session:t", "standing": "running", "here": true,
             "presence": {"addresses": ["T"], "session": "s-t", "worksOn": "mends the reef",
                "wants": {"kind": "question", "asked": payload,
                    "since": "2026-11-13T09:00:00Z"}}},
            {"key": "session:u", "standing": "running", "here": true,
             "presence": {"addresses": ["U"], "session": "s-u", "worksOn": "mends the reef",
                "wants": {"kind": "approval", "said": "\u{200b}", "asked": payload,
                    "since": "2026-11-13T10:00:00Z"}}}
        ]}));
        let served = served(&inputs);
        assert_eq!(
            serving_a_payload(&served),
            Vec::<&str>::new(),
            "the records that serve a letter of a held line"
        );
        let said = |key: &str, at: &str| served.get(key)?.pointer(at).cloned();
        assert_eq!(
            [
                said("row:agents:O", "/row/held/note"),
                said("want:agents:O", "/withheld"),
                said("want:agents:P", "/withheld"),
                said("row:agents:Q", "/row/held/note"),
                said("want:agents:Q", "/whole"),
                said("want:agents:Q", "/withheld"),
                said("row:agents:R", "/row/held/note"),
                said("row:agents:R", "/row/held/asked"),
                said("want:agents:R", "/whole"),
                said("row:agents:S", "/row/held/note"),
                said("row:agents:S", "/row/held/asked"),
                said("want:agents:S", "/whole"),
                said("row:agents:T", "/row/held/note"),
                said("row:agents:T", "/row/held/asked"),
                said("drawer:agents:T", "/drawer/facts/0/value"),
                said("want:agents:T", "/withheld"),
                said("row:agents:U", "/row/held/note"),
                said("row:agents:U", "/row/held/asked"),
                said("want:agents:U", "/withheld"),
            ],
            [
                Some(json!("what it asks can't be shown here")),
                Some(json!(true)),
                Some(json!(true)),
                Some(json!("a secret for gh")),
                Some(json!("")),
                Some(json!(true)),
                Some(json!("Which tide?")),
                Some(json!("Which tide?")),
                Some(json!("Which tide?")),
                Some(json!("what it asks can't be shown here")),
                Some(json!("")),
                Some(json!("")),
                Some(json!("what it asks can't be shown here")),
                Some(json!("")),
                Some(json!("what it asks can't be shown here")),
                Some(json!(true)),
                Some(json!("what it asks can't be shown here")),
                Some(json!("")),
                Some(json!(true)),
            ],
            "what the rows, a drawer and the want records of the seven sessions say and say \
             was held"
        );
    }

    /// A drawer made of the inputs holds no letter of a payload
    /// either, on the two roads its prose and first fact took last: a
    /// line past its cut beside a payload as the ask, where the line
    /// is the drawer's prose and never the ask as written, and a line
    /// that draws nothing beside one, where the drawer says an ask
    /// can't be shown. The seven sessions of the case above reach
    /// neither as a drawer: none says a line past a line's letters
    /// that is served, and the drawer of the one whose line draws
    /// nothing was never read (two readers of a council, 2026-12-11).
    #[test]
    fn a_drawers_prose_is_the_line_and_never_a_held_ask_beside_it() {
        let payload = r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#;
        let line = "Which tide? ".repeat(21);
        let line = line.trim_end();
        let mut inputs = inputs();
        inputs.sessions.took(&json!({"records": [
            {"key": "session:u", "standing": "running", "here": true,
             "presence": {"addresses": ["U"], "session": "s-u", "worksOn": "mends the reef",
                "wants": {"kind": "approval", "said": "\u{200b}", "asked": payload,
                    "since": "2026-11-13T10:00:00Z"}}},
            {"key": "session:v", "standing": "running", "here": true,
             "presence": {"addresses": ["V"], "session": "s-v", "worksOn": "mends the reef",
                "wants": {"kind": "question", "said": line, "asked": payload,
                    "since": "2026-11-13T11:00:00Z"}}}
        ]}));
        let served = served(&inputs);
        assert_eq!(
            serving_a_payload(&served),
            Vec::<&str>::new(),
            "the records that serve a letter of a held ask"
        );
        let said = |key: &str, at: &str| served.get(key)?.pointer(at).cloned();
        assert_eq!(
            [
                said("drawer:agents:U", "/drawer/facts/0/value"),
                said("drawer:agents:V", "/drawer/body"),
                said("want:agents:V", "/withheld"),
            ],
            [
                Some(json!("what it asks can't be shown here")),
                Some(json!(line)),
                Some(json!(true)),
            ],
            "the first fact of a drawer whose line draws nothing beside a payload, the \
             prose of one whose line is past its cut beside a payload, and whether that \
             one's want says something was held"
        );
    }

    /// No record made of the inputs holds a letter of what releases a
    /// secret asked for where its kind alone keeps it out, no shape of
    /// a payload in it: its ask in words with no line, and its ask in
    /// words under a line past its cut. The sessions of the two cases
    /// above are each a question or a yes, so a reader taking a
    /// secret's ask as written was held by a drawer's own case and by
    /// no record served (a reader of a council, 2026-12-11).
    #[test]
    fn a_secrets_ask_in_words_is_in_no_record_served() {
        let line = "Which tide? ".repeat(21);
        let line = line.trim_end();
        let mut inputs = inputs();
        inputs.sessions.took(&json!({"records": [
            {"key": "session:w", "standing": "running", "here": true,
             "presence": {"addresses": ["W"], "session": "s-w", "worksOn": "mends the reef",
                "wants": {"kind": "secret-ask", "asked": "op://v/i/f for gh",
                    "since": "2026-11-13T12:00:00Z"}}},
            {"key": "session:x", "standing": "running", "here": true,
             "presence": {"addresses": ["X"], "session": "s-x", "worksOn": "mends the reef",
                "wants": {"kind": "secret-ask", "said": line, "asked": "op://v/i/f for gh",
                    "since": "2026-11-13T13:00:00Z"}}}
        ]}));
        let served = served(&inputs);
        assert_eq!(
            serving_a_payload(&served),
            Vec::<&str>::new(),
            "the records that serve a letter of a secret's ask in words"
        );
        let said = |key: &str, at: &str| served.get(key)?.pointer(at).cloned();
        assert_eq!(
            [
                said("drawer:agents:W", "/drawer/facts/0/value"),
                said("drawer:agents:X", "/drawer/body"),
            ],
            [
                Some(json!("what it asks can't be shown here")),
                Some(json!("mends the reef")),
            ],
            "the first fact of the drawer of a secret asked for in words with no line, \
             and the prose of one whose line is past its cut, which is what it works on"
        );
    }

    /// The keys of the records served that hold a letter of a secret's
    /// item or its command.
    fn serving_a_payload(served: &served::Served) -> Vec<&str> {
        served
            .all()
            .filter(|record| {
                let said = record.to_string();
                said.contains("op://") || said.contains("argv")
            })
            .map(|record| record["key"].as_str().unwrap_or("a record with no key"))
            .collect()
    }

    /// Every record served of what the inputs say now.
    fn served(inputs: &Inputs) -> served::Served {
        let mut served = served::Served::default();
        served.take(inputs.made());
        served
    }

    /// The same, where a test's own `served` hides it.
    fn served_of(inputs: &Inputs) -> served::Served {
        served(inputs)
    }

    /// What a session's row says at its right, its items joined.
    fn side(served: &served::Served, address: &str) -> String {
        let row = &served
            .get(&format!("row:agents:{address}"))
            .expect("its row")["row"];
        let items = row["side"].as_array().expect("its items");
        let said: Vec<_> = items
            .iter()
            .filter_map(|item| item["said"].as_str())
            .collect();
        said.join(" \u{b7} ")
    }

    #[test]
    fn every_record_is_made_from_what_each_source_said() {
        let served = served(&inputs());
        let order = |address: &str| {
            served
                .get(&format!("row:agents:{address}"))
                .expect("its row")["row"]["order"]
                .clone()
        };
        assert_eq!((order("O"), order("P")), (json!(1024), json!(2048)));
        assert_eq!(
            side(&served, "O"),
            "listening \u{b7} $9 in all",
            "one the harness lists orchestrates, saying its orchestration's spend"
        );
        let also = &served.get("row:agents:O").expect("its row")["row"]["held"]["also"];
        assert_eq!(also, "O  QEST-O kelp Kelp");
        assert_eq!(side(&served, "P"), "working \u{b7} $4");
        assert!(
            served.get("row:agents:X").is_none(),
            "one closed is Recent's"
        );
    }

    #[test]
    fn each_session_holds_how_it_stands_apart_from_its_figures() {
        let standing = served(&inputs());
        let doing = |address: &str| {
            standing
                .get(&format!("row:agents:{address}"))
                .expect("its row")["row"]["held"]["doing"]
                .clone()
        };
        assert_eq!(
            (doing("O"), doing("P")),
            (json!("listening"), json!("working")),
            "For You's heading over a cell says this, never its spend"
        );
        let mut inputs = inputs();
        inputs
            .sessions
            .took(&json!({"changed": [{"key": "session:p",
            "presence": {"addresses": ["P"], "session": "s-p", "orchestratedBy": "O",
                "wants": {"kind": "approval"}}}]}));
        let needing = served(&inputs);
        assert_eq!(
            needing.get("row:agents:P").expect("its row")["row"]["held"]["doing"],
            json!("needs your yes"),
            "one waiting on Joel says what it wants of him, not its standing's id"
        );
    }

    #[test]
    fn an_answer_is_said_until_read_and_its_drawer_keeps_it_as_joel_reads_it() {
        let mut inputs = inputs();
        let lines = |read: bool| {
            let mut lines = vec![
                json!({"stage": "delivered", "from": "joel", "text": "still lit?"}),
                json!({"stage": "replied", "at": "2026-11-11T21:01:00Z", "text": "Yes."}),
            ];
            if read {
                lines.push(json!({"stage": "read", "by": "joel"}));
            }
            json!({"records": [{"key": "talk:P/talk-1", "address": "P", "id": "talk-1",
                "lines": lines}]})
        };
        inputs.talks.took(&lines(false));
        let served = served(&inputs);
        assert_eq!(side(&served, "P"), "answered · working · $4");
        let facts = |served: &served::Served| {
            let drawer = &served.get("drawer:agents:P").expect("P's drawer")["drawer"];
            let facts = drawer["facts"].as_array().expect("its facts");
            facts
                .iter()
                .take(2)
                .map(|fact| fact["value"].clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(facts(&served), [json!("still lit?"), json!("Yes.")]);
        inputs.talks.took(&lines(true));
        let served = served_of(&inputs);
        assert_eq!(
            side(&served, "P"),
            "working · $4",
            "read, it's not said on its row"
        );
        assert_eq!(
            facts(&served),
            [json!("still lit?"), json!("Yes.")],
            "but its drawer keeps it"
        );
    }

    /// A session that asks him at length, with a talk of his answered,
    /// keeps only what it needs him for over its ask as it is served:
    /// the talk leads its fold, where put over its glance it stood
    /// between the two.
    #[test]
    fn a_talk_with_one_asking_at_length_leads_its_fold_as_served() {
        let mut inputs = inputs();
        inputs.sessions.took(&json!({"records": [
            {"key": "session:p", "standing": "running", "here": true,
             "presence": {"addresses": ["P"], "session": "s-p",
                "wants": {"kind": "question", "said": "Which way?",
                    "asked": "Left or right?\n\nWhich way?"}}}]}));
        inputs
            .talks
            .took(&json!({"records": [{"key": "talk:P/talk-1", "address": "P",
            "id": "talk-1", "lines": [
                {"stage": "delivered", "from": "joel", "text": "still lit?"},
                {"stage": "replied", "at": "2026-11-11T21:01:00Z", "text": "Yes."}]}]}));
        let served = served(&inputs);
        let drawer = &served.get("drawer:agents:P").expect("P's drawer")["drawer"];
        let leads = |list: &Value| -> Vec<Value> {
            let said = list.as_array().into_iter().flatten();
            said.take(2).map(|fact| fact["value"].clone()).collect()
        };
        assert_eq!(
            leads(&drawer["facts"]),
            [json!("Which way?")],
            "a talk stands between what it needs him for and its ask"
        );
        assert_eq!(
            leads(&drawer["nerd"]),
            [json!("still lit?"), json!("Yes.")],
            "a talk with one asking at length doesn't lead its fold"
        );
    }

    #[test]
    fn a_talk_on_its_way_is_said_on_its_row_and_its_drawer() {
        let mut inputs = inputs();
        inputs
            .talks
            .took(&json!({"records": [{"key": "talk:P/talk-1", "address": "P",
            "id": "talk-1", "lines": [
                {"stage": "delivered", "from": "joel", "at": "2026-11-11T21:00:00Z",
                    "text": "still lit?"},
                {"stage": "replying", "text": "Ye"}
            ]}]}));
        let served = served(&inputs);
        assert_eq!(side(&served, "P"), "replying · working · $4");
        let talk = json!({"id": "talk-1", "stage": "replying"});
        let record = served.get("row:agents:P").expect("its row");
        assert_eq!(record["row"]["talk"], talk, "it holds which talk waits");
        let drawer = &served.get("drawer:agents:P").expect("P's drawer")["drawer"];
        let first: Vec<_> = drawer["facts"]
            .as_array()
            .expect("its facts")
            .iter()
            .take(2)
            .map(|fact| (fact["label"].clone(), fact["value"].clone()))
            .collect();
        assert_eq!(
            first,
            [
                (json!("You Asked"), json!("still lit?")),
                (json!("How It Went"), json!("replying")),
            ],
            "its drawer leads with what he asked and how it went"
        );
        assert!(
            served.get("row:agents:O").expect("O's row")["row"]
                .get("talk")
                .is_none(),
            "one with no talk waiting holds none"
        );
    }

    #[test]
    fn each_session_listed_has_a_drawer_an_orchestrators_saying_all_it_spent() {
        let served = served(&inputs());
        let drawer = &served.get("drawer:agents:O").expect("O's drawer")["drawer"];
        assert_eq!(
            drawer["facts"][0],
            json!({"label": "Spent Today", "value": "$9 in all"}),
            "O orchestrates P, so says its whole orchestration's spend"
        );
        let drawer = &served.get("drawer:agents:P").expect("P's drawer")["drawer"];
        assert_eq!(
            drawer["facts"][0],
            json!({"label": "Spent Today", "value": "$4"})
        );
        assert!(
            served.get("drawer:agents:X").is_none(),
            "one closed is listed nowhere, so has no drawer"
        );
    }

    /// O, who orchestrates P, with a talk of Joel's on its way, and P
    /// with one answered: a drawer of each sort a making draws.
    fn talked_to() -> Inputs {
        let mut inputs = inputs();
        inputs.talks.took(&json!({"records": [
            {"key": "talk:P/talk-1", "address": "P", "id": "talk-1", "lines": [
                {"stage": "delivered", "from": "joel", "text": "still lit?"},
                {"stage": "replied", "at": "2026-11-11T21:01:00Z", "text": "Yes."}]},
            {"key": "talk:O/talk-2", "address": "O", "id": "talk-2", "lines": [
                {"stage": "delivered", "from": "joel", "at": "2026-11-11T21:00:00Z",
                    "text": "and yours?"},
                {"stage": "replying", "text": "Ye"}]}
        ]}));
        inputs
    }

    fn drawer_keys(addresses: &[&str]) -> BTreeSet<String> {
        addresses.iter().map(|one| drawer::key(one)).collect()
    }

    // A drawer is made only while a watch names it (served_drawn.rs),
    // so one first named between two makings is drawn on its own, and
    // must read as the making would have drawn it.
    #[test]
    fn a_drawer_drawn_as_a_watch_first_names_it_reads_as_a_whole_making_draws_it() {
        let inputs = talked_to();
        let now = clock::now_ms();
        let mut whole = served::Served::default();
        whole.take(inputs.made_as(now));
        let of = |address: &str| whole.get(&drawer::key(address)).cloned();
        let all = inputs.drawers_of(&drawer_keys(&["O", "P", "X", "NOBODY"]), now);
        let one = inputs.drawers_of(&drawer_keys(&["P"]), now);
        let none = inputs.drawers_of(&drawer_keys(&["X", "NOBODY"]), now);
        let says = |address: &str| {
            let facts = of(address).map(|one| one["drawer"]["facts"].clone());
            facts.map(|facts| (facts[0]["value"].clone(), facts[2]["value"].clone()))
        };
        assert_eq!(
            (all, one, none, says("O"), says("P")),
            (
                [of("O"), of("P")].into_iter().flatten().collect(),
                of("P").into_iter().collect(),
                Vec::new(),
                Some((json!("and yours?"), json!("$9 in all"))),
                Some((json!("still lit?"), json!("$4"))),
            ),
            "O's, an orchestrator's with a talk on its way, and P's, with one answered, \
             each as the whole making drew it, P's the same asked for alone; and none \
             for one closed or for a key no session has"
        );
    }

    #[test]
    fn a_whole_making_draws_only_the_drawers_a_watch_names_and_lets_the_rest_go() {
        let inputs = talked_to();
        let now = clock::now_ms();
        let (mut whole, mut named) = (served::Served::default(), served::Served::default());
        whole.take(inputs.made_as(now));
        named.take(inputs.made_as(now));
        let moved = named.take(inputs.made_drawing(now, &Drawn::Named(drawer_keys(&["P"]))));
        let same = |key: &str| {
            named
                .get(key)
                .is_some_and(|one| Some(one) == whole.get(key))
        };
        assert_eq!(
            (
                moved.changed,
                moved.gone,
                ["drawer:agents:P", "row:agents:O", "row:agents:P"].map(same),
            ),
            (Vec::new(), vec![drawer::key("O")], [true, true, true]),
            "P's drawer, which a watch names, is drawn as before and so is every row; \
             O's, which none names, goes with the making, and nothing else moves"
        );
    }

    #[test]
    fn a_quests_needs_are_what_joel_can_do_now_then_later_never_done() {
        let mut inputs = inputs();
        inputs.to_dos.took(&json!({"records": [
            {"key": "to-do:QEST-O:b", "state": "later", "order": 1,
             "item": {"title": "Later", "quest": "QEST-O"}},
            {"key": "to-do:QEST-O:a", "state": "now", "order": 2,
             "item": {"title": "Now", "quest": "QEST-O"}},
            {"key": "to-do:QEST-O:c", "state": "done", "order": 0,
             "item": {"title": "Done", "quest": "QEST-O"}},
            {"key": "to-do:QEST-B:d", "state": "now", "order": 0,
             "item": {"title": "Elsewhere", "quest": "QEST-B"}}
        ]}));
        assert_eq!(inputs.needs("QEST-O"), ["Now", "Later"]);
    }

    #[test]
    fn a_quests_needs_leave_out_what_a_session_elsewhere_said_that_isnt_its_keeper() {
        let mut inputs = inputs();
        inputs.to_dos.took(&json!({"records": [
            {"key": "to-do:QEST-20261107-HARBOR:a", "state": "now", "order": 1,
             "far": true, "of": "SKIFF1/s-skiff",
             "item": {"title": "Skiff's", "quest": "QEST-20261107-HARBOR"}},
            {"key": "to-do:QEST-20261107-HARBOR:b", "state": "later", "order": 2,
             "far": true, "of": "HARBOR/s-harbor",
             "item": {"title": "Its Keeper's", "quest": "QEST-20261107-HARBOR"}},
            {"key": "to-do:QEST-20261107-HARBOR:c", "state": "now", "order": 3,
             "far": true, "of": "/s-nobody",
             "item": {"title": "Nobody's", "quest": "QEST-20261107-HARBOR"}},
            {"key": "to-do:QEST-20261107-HARBOR:d", "state": "now", "order": 4,
             "item": {"title": "The Folder's", "quest": "QEST-20261107-HARBOR"}}
        ]}));
        assert_eq!(
            inputs.needs("QEST-20261107-HARBOR"),
            ["The Folder's", "Its Keeper's"],
            "a quest's drawer and its Close count the folder's to-dos and those its keeper \
             said elsewhere, and none a session elsewhere said that isn't its keeper: the \
             quest on such a record is that session's own word"
        );
    }

    #[test]
    fn no_window_listed_keeps_the_places_as_they_were() {
        let mut inputs = inputs();
        inputs.boot = "this-one".into();
        inputs.sessions.took(&json!({"records": [
            {"key": "session:o", "standing": "running", "here": true,
             "window": {"terminal": "kitty", "within": "unix:@kitty-4", "id": 2,
                "app_id": "pi-session.1"},
             "presence": {"addresses": ["O"], "session": "s-o"}}
        ]}));
        let folder =
            std::env::temp_dir().join(format!("agents-inputs-gone-{}", std::process::id()));
        // Only this case's own folder, left by a run that failed.
        let _ = std::fs::remove_dir_all(&folder);
        let path = folder.join("arrangement.json");
        assert_eq!(inputs.keep_places(&path), None);
        assert!(
            inputs.arrangement.boots.is_empty(),
            "nothing's kept before the windows daemon says a window"
        );
        inputs.windows.took(&json!({"records": [
            {"key": "window:7", "id": 7, "pid": 4, "opened": "pi-session.1"}
        ]}));
        inputs.keep_places(&path);
        let kept = inputs.arrangement.boots["this-one"]["s-o"].clone();
        assert!(
            kept.is_object(),
            "its window is kept: {}",
            inputs.arrangement.boots["this-one"]
        );
        let slack = json!([{"app": "Slack", "title": "Slack"}]);
        inputs
            .arrangement
            .others
            .insert("this-one".into(), slack.clone());
        inputs.windows.took(&json!({"records": []}));
        inputs.keep_places(&path);
        assert_eq!(
            inputs.arrangement.boots["this-one"]["s-o"], kept,
            "while no window is listed, the last window's place stands as it was kept, \
             neither marked nor wiped"
        );
        assert_eq!(
            inputs.arrangement.others["this-one"], slack,
            "the other windows' places aren't wiped by a desktop said empty"
        );
        // Only this case's own folder, which the next run makes afresh.
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_place_kept_names_the_cell_its_sessions_hypha_branches_from() {
        let mut inputs = inputs();
        inputs.boot = "this-one".into();
        // Neither says who leads it: what holds what is the hyphae's own.
        let session = |address: &str, at: u64| {
            json!({"key": format!("session:{address}"), "standing": "running", "here": true,
                "window": {"terminal": "kitty", "within": "unix:@kitty-4", "id": at,
                    "app_id": format!("pi-session.{at}")},
                "presence": {"addresses": [address], "session": format!("s-{address}"),
                    "quest": format!("QEST-20261201-{address}")}})
        };
        let window = |id: u64, at: u64| {
            json!({"key": format!("window:{id}"), "id": id, "pid": 4, "app_id": "kitty",
                "opened": format!("pi-session.{at}"), "workspace": 1, "column": at,
                "down": 1, "floating": false})
        };
        inputs
            .sessions
            .took(&json!({"records": [session("REEF01", 1), session("KELP01", 2)]}));
        inputs.quests.took(&json!({"records": [
            {"key": "quest:QEST-20261201-REEF01", "id": "QEST-20261201-REEF01",
             "address": "REEF01"},
            {"key": "quest:QEST-20261201-KELP01", "id": "QEST-20261201-KELP01",
             "address": "KELP01", "parent": "QEST-20261201-REEF01"}
        ]}));
        inputs.workspaces.took(&json!({"records": [
            {"key": "workspace:1", "id": 1, "idx": 2, "output": "eDP-1"}
        ]}));
        inputs
            .windows
            .took(&json!({"records": [window(7, 1), window(8, 2)]}));
        let folder =
            std::env::temp_dir().join(format!("agents-inputs-branches-{}", std::process::id()));
        // Only this case's own folder, left by a run that failed.
        let _ = std::fs::remove_dir_all(&folder);
        inputs.keep_places(&folder.join("arrangement.json"));
        let kept = &inputs.arrangement.boots["this-one"];
        assert_eq!(
            (
                (&kept["s-REEF01"]["leads"], kept["s-REEF01"].get("under")),
                (&kept["s-KELP01"]["leads"], kept["s-KELP01"].get("under")),
            ),
            (
                (&json!(true), None),
                (&json!(false), Some(&json!("REEF01")))
            ),
            "the node's quest records say KELP01's hypha branches from REEF01's, so KELP01's \
             place names REEF01's cell and REEF01's says it begins first: {kept}"
        );
        // Only this case's own folder, which the next run makes afresh.
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_place_whose_session_runs_on_in_no_window_takes_its_hyphas_cell_anew() {
        let mut inputs = inputs();
        inputs.boot = "this-one".into();
        let session = |address: &str| {
            json!({"key": format!("session:{address}"), "standing": "running", "here": true,
                "presence": {"addresses": [address], "session": format!("s-{address}"),
                    "quest": format!("QEST-20261201-{address}")}})
        };
        // REEF01 alone is in a window; the rest run on in a host, drawn nowhere.
        let mut shown = session("REEF01");
        shown["window"] = json!({"terminal": "kitty", "within": "unix:@kitty-4", "id": 1,
            "app_id": "pi-session.1"});
        inputs.sessions.took(&json!({"records": [
            shown, session("KELP01"), session("WRACK1"), session("MATE01")
        ]}));
        inputs.quests.took(&json!({"records": [
            {"key": "quest:QEST-20261201-REEF01", "id": "QEST-20261201-REEF01",
             "address": "REEF01"},
            {"key": "quest:QEST-20261201-KELP01", "id": "QEST-20261201-KELP01",
             "address": "KELP01", "parent": "QEST-20261201-REEF01"},
            {"key": "quest:QEST-20261201-WRACK1", "id": "QEST-20261201-WRACK1",
             "address": "WRACK1"},
            {"key": "quest:QEST-20261201-MATE01", "id": "QEST-20261201-MATE01",
             "address": "MATE01", "parent": "QEST-20261201-KELP01"}
        ]}));
        inputs.workspaces.took(&json!({"records": [
            {"key": "workspace:1", "id": 1, "idx": 2, "output": "eDP-1"}
        ]}));
        inputs.windows.took(&json!({"records": [
            {"key": "window:7", "id": 7, "pid": 4, "app_id": "kitty", "opened": "pi-session.1",
             "workspace": 1, "column": 1, "down": 1, "floating": false}
        ]}));
        // Each place as a keep left it while a presence still said who
        // orchestrated its session: under BUOY01, and KELP01 leading.
        inputs.arrangement = Arrangement::of(&json!({"v": 1, "boots": {"this-one": {
            "s-KELP01": {"workspace": 4, "column": 5, "leads": false, "under": "BUOY01"},
            "s-WRACK1": {"workspace": 4, "column": 6, "leads": true, "under": "BUOY01"},
            "s-MATE01": {"workspace": 4, "column": 7, "leads": false, "under": "BUOY01"},
            "s-GONE01": {"workspace": 4, "column": 8, "leads": true, "under": "BUOY01"}
        }}}));
        let folder =
            std::env::temp_dir().join(format!("agents-inputs-windowless-{}", std::process::id()));
        // Only this case's own folder, left by a run that failed.
        let _ = std::fs::remove_dir_all(&folder);
        inputs.keep_places(&folder.join("arrangement.json"));
        let kept = &inputs.arrangement.boots["this-one"];
        let said = |id: &str| {
            let place = &kept[id];
            (
                place["leads"].clone(),
                place.get("under").cloned(),
                place["column"].clone(),
            )
        };
        assert_eq!(
            [
                said("s-KELP01"),
                said("s-WRACK1"),
                said("s-MATE01"),
                said("s-GONE01")
            ],
            [
                (json!(true), Some(json!("REEF01")), json!(5)),
                (json!(false), None, json!(6)),
                (json!(false), Some(json!("KELP01")), json!(7)),
                (json!(true), Some(json!("BUOY01")), json!(8)),
            ],
            "a session running on here in no window keeps its column, and its place says \
             anew what the quest records say: KELP01's hypha branches from REEF01's and \
             MATE01's from KELP01's, so each names that cell and KELP01 leads; WRACK1's \
             branches from none, so the cell an earlier keep named is gone and it leads no \
             more; GONE01, which the node lists no more, keeps what it had: {kept}"
        );
        // Only this case's own folder, which the next run makes afresh.
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_windowless_place_names_no_cell_the_quest_records_dont_once_they_are_heard() {
        let mut inputs = inputs();
        inputs.boot = "this-one".into();
        let session = |address: &str, standing: &str, here: bool| {
            json!({"key": format!("session:{address}"), "standing": standing, "here": here,
                "presence": {"addresses": [address], "session": format!("s-{address}"),
                    "quest": format!("QEST-20261201-{address}")}})
        };
        // REEF01 alone is in a window; the rest are drawn nowhere.
        let mut shown = session("REEF01", "running", true);
        shown["window"] = json!({"terminal": "kitty", "within": "unix:@kitty-4", "id": 1,
            "app_id": "pi-session.1"});
        inputs.sessions.took(&json!({"records": [
            shown,
            session("LOST01", "running", true),
            session("WRACK1", "running", true),
            session("MARK01", "running", true),
            session("AWAY01", "running", false),
            session("PARK01", "parked", true)
        ]}));
        inputs.workspaces.took(&json!({"records": [
            {"key": "workspace:1", "id": 1, "idx": 2, "output": "eDP-1"}
        ]}));
        inputs.windows.took(&json!({"records": [
            {"key": "window:7", "id": 7, "pid": 4, "app_id": "kitty", "opened": "pi-session.1",
             "workspace": 1, "column": 1, "down": 1, "floating": false}
        ]}));
        let place = |column: u64| {
            json!({"workspace": 4, "column": column, "leads": true,
            "under": "BUOY01", "orphaned": true})
        };
        inputs.arrangement = Arrangement::of(&json!({"v": 1, "boots": {"this-one": {
            "s-LOST01": place(5), "s-WRACK1": place(6), "s-MARK01": {"unplaced": true},
            "s-AWAY01": place(8), "s-PARK01": place(9)
        }}}));
        let folder =
            std::env::temp_dir().join(format!("agents-inputs-unsaid-{}", std::process::id()));
        // Only this case's own folder, left by a run that failed.
        let _ = std::fs::remove_dir_all(&folder);
        inputs.keep_places(&folder.join("arrangement.json"));
        let kept = &inputs.arrangement.boots["this-one"];
        assert_eq!(
            [&kept["s-LOST01"], &kept["s-WRACK1"]],
            [&place(5), &place(6)],
            "the node has said no hypha record yet, as when the daemon starts, so a place \
             kept before keeps the cell it named and whether it led: {kept}"
        );
        // LOST01's hypha has no record, and WRACK1's branches from one that has none.
        inputs.quests.took(&json!({"records": [
            {"key": "quest:QEST-20261201-REEF01", "id": "QEST-20261201-REEF01",
             "address": "REEF01"},
            {"key": "quest:QEST-20261201-WRACK1", "id": "QEST-20261201-WRACK1",
             "address": "WRACK1", "parent": "QEST-20261201-ENDED1"},
            {"key": "quest:QEST-20261201-MARK01", "id": "QEST-20261201-MARK01",
             "address": "MARK01", "parent": "QEST-20261201-REEF01"},
            {"key": "quest:QEST-20261201-AWAY01", "id": "QEST-20261201-AWAY01",
             "address": "AWAY01", "parent": "QEST-20261201-REEF01"},
            {"key": "quest:QEST-20261201-PARK01", "id": "QEST-20261201-PARK01",
             "address": "PARK01", "parent": "QEST-20261201-REEF01"}
        ]}));
        inputs.keep_places(&folder.join("arrangement.json"));
        let kept = &inputs.arrangement.boots["this-one"];
        let unnamed = |column: u64| {
            json!({"workspace": 4, "column": column, "leads": false,
            "orphaned": true})
        };
        assert_eq!(
            [&kept["s-LOST01"], &kept["s-WRACK1"]],
            [&unnamed(5), &unnamed(6)],
            "the records name no cell LOST01's hypha or WRACK1's branches from, and no \
             hypha branching from theirs, so neither place names the cell an earlier keep \
             did or says it leads, and each sits where it sat, marked as it was: {kept}"
        );
        assert_eq!(
            (
                kept["s-MARK01"].get("under"),
                kept["s-MARK01"].get("leads"),
                [&kept["s-AWAY01"], &kept["s-PARK01"]],
            ),
            (None, None, [&place(8), &place(9)]),
            "a marker of a window with no place says nothing of a cell, and a place of a \
             session running elsewhere or parked keeps what it had: {kept}"
        );
        // Only this case's own folder, which the next run makes afresh.
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_portal_open_is_kept_with_the_places_by_the_cell_its_file_says() {
        let mut inputs = inputs();
        inputs.boot = "this-one".into();
        let folder =
            std::env::temp_dir().join(format!("agents-inputs-portal-{}", std::process::id()));
        // Only this case's own folder, left by a run that failed.
        let _ = std::fs::remove_dir_all(&folder);
        let open = folder.join("open");
        std::fs::create_dir_all(&open).expect("a folder");
        // Named by a process the kernel says is a portal, as a portal names its file by
        // its own.
        std::fs::write(open.join("700"), "50 OUTRCH\n").expect("a portal's file");
        let named = folder.join("proc");
        std::fs::create_dir_all(named.join("700")).expect("a process's folder");
        std::fs::write(named.join("700").join("comm"), "portal\n").expect("its name");
        inputs.portals_open = open;
        inputs.processes = named;
        inputs.workspaces.took(&json!({"records": [
            {"key": "workspace:1", "id": 1, "idx": 2, "output": "eDP-1"}
        ]}));
        inputs.windows.took(&json!({"records": [
            {"key": "window:5", "id": 5, "pid": 50, "app_id": "kitty", "opened": "kitty",
             "workspace": 1, "column": 3, "down": 1, "floating": false}
        ]}));
        let path = folder.join("arrangement.json");
        inputs.keep_places(&path);
        let written: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("the file written"))
                .expect("the file reads");
        let kept = &written["portals"]["this-one"];
        assert_eq!(
            (
                &kept[0]["cell"],
                &kept[0]["workspace"],
                &kept[0]["column"],
                kept[1].is_null()
            ),
            (&json!("OUTRCH"), &json!(2), &json!(3), true),
            "the terminal its file names is kept as the portal on its cell, where it sits: \
             {written}"
        );
        // Its file and window go while another window still shows, as a boot's end takes
        // them moments before the last keep: it stays, marked closed, and that mark's end
        // is when the places are kept again.
        std::fs::remove_file(inputs.portals_open.join("700")).expect("its file goes");
        inputs.windows.took(&json!({"records": [
            {"key": "window:6", "id": 6, "pid": 60, "app_id": "slack", "opened": "slack",
             "workspace": 1, "column": 1, "down": 1, "floating": false}
        ]}));
        let again = inputs.keep_places(&path);
        let grace = u64::try_from(arrangement::CLOSED_FOR.as_millis()).unwrap_or(u64::MAX);
        let gone = inputs.arrangement.portals["this-one"].clone();
        let closed = gone[0]["closed"].as_u64();
        assert_eq!(
            (&gone[0]["cell"], gone[1].is_null(), again),
            (&json!("OUTRCH"), true, closed.map(|at| at + grace)),
            "one closed is kept, marked, until its grace ends: {gone}"
        );
        // Open again where it sat, it is kept unmarked, once.
        std::fs::write(inputs.portals_open.join("700"), "50 OTHER1\n").expect("its file");
        inputs.windows.took(&json!({"records": [
            {"key": "window:5", "id": 5, "pid": 50, "app_id": "kitty", "opened": "kitty",
             "workspace": 1, "column": 3, "down": 1, "floating": false}
        ]}));
        inputs.keep_places(&path);
        let back = inputs.arrangement.portals["this-one"].clone();
        assert_eq!(
            (&back[0]["cell"], back[0].get("closed"), back[1].is_null()),
            (&json!("OTHER1"), None, true),
            "one open at a kept one's place takes it over, unmarked: {back}"
        );
        // Closed for longer than the grace, it is let go, with no window listed too.
        let long_ago = u64::try_from(clock::now_ms()).unwrap_or(u64::MAX) - grace - 1_000;
        inputs.arrangement.portals.insert(
            "this-one".into(),
            json!([{"cell": "OUTRCH", "workspace": 2, "column": 3, "closed": long_ago}]),
        );
        inputs.windows.took(&json!({"records": []}));
        assert_eq!(inputs.keep_places(&path), None, "nothing more is due");
        assert_eq!(
            inputs.arrangement.portals["this-one"],
            json!([]),
            "one closed past its grace is kept no longer"
        );
        // Only this case's own folder, which the next run makes afresh.
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn with_no_window_listed_a_place_closed_by_hand_still_goes_when_due() {
        let mut inputs = inputs();
        inputs.boot = "this-one".into();
        let folder = std::env::temp_dir().join(format!("agents-inputs-due-{}", std::process::id()));
        // Only this case's own folder, left by a run that failed.
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        let path = folder.join("arrangement.json");
        let now = || u64::try_from(clock::now_ms()).unwrap_or(u64::MAX);
        let grace = u64::try_from(arrangement::CLOSED_FOR.as_millis()).unwrap_or(u64::MAX);
        let places = |closed: u64| json!({"s-shut": {"closed": closed}, "s-left": {"column": 2}});
        // Closed while another window still showed, and due since.
        inputs
            .arrangement
            .boots
            .insert("this-one".into(), places(now() - grace - 1_000));
        assert_eq!(inputs.keep_places(&path), None, "nothing more is due");
        let kept = &inputs.arrangement.boots["this-one"];
        assert!(
            kept.get("s-shut").is_none() && kept.get("s-left").is_some(),
            "the one closed goes, the one left stays: {kept}"
        );
        let written: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("the file written"))
                .expect("the file reads");
        assert_eq!(
            Arrangement::of(&written).boots,
            inputs.arrangement.boots,
            "so the next boot doesn't reopen it"
        );
        // Due as a write fails: it goes, and the retry waits its time
        // rather than coming as often as the daemon wakes.
        let blocked = folder.join("blocked");
        std::fs::write(&blocked, "").expect("a file where its folder would be");
        inputs
            .arrangement
            .boots
            .insert("this-one".into(), places(now() - grace - 1_000));
        let from = now();
        let again = inputs
            .keep_places(&blocked.join("arrangement.json"))
            .expect("a failed write is tried again");
        assert!(
            (from + WRITE_AGAIN_MS..=now() + WRITE_AGAIN_MS).contains(&again),
            "in WRITE_AGAIN_MS, not at a let-go gone by: {again} from {from}"
        );
        assert!(
            inputs.arrangement.boots["this-one"].get("s-shut").is_none(),
            "it went though the write failed"
        );
        // Only this case's own folder, which the next run makes afresh.
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_failed_places_write_is_journalled_once_until_its_error_changes() {
        let path = Path::new("/k/arrangement.json");
        let full = "No space left on device";
        let (heard, first) = write_heard(path, Some(full), None, 1_000);
        assert_eq!(
            heard.as_deref(),
            Some("agents: can't keep /k/arrangement.json: No space left on device")
        );
        let first = first.expect("left unwritten");
        assert_eq!(
            (first.since, first.said),
            (1_000, 1_000),
            "behind and said from the first failure"
        );
        let (heard, again) = write_heard(path, Some(full), Some(&first), 11_000);
        assert_eq!(heard, None, "the same failure again isn't journalled again");
        assert_eq!(
            again.as_ref(),
            Some(&first),
            "so it's still said as of then"
        );
        let (heard, other) = write_heard(path, Some("Not a directory"), Some(&first), 21_000);
        assert!(heard.is_some(), "a failure of another kind is");
        assert_eq!(
            other.map(|other| (other.since, other.said)),
            Some((1_000, 21_000)),
            "behind still from the first, said now"
        );
        assert_eq!(
            write_heard(path, None, Some(&first), 31_000).1,
            None,
            "a write that goes through leaves nothing unwritten"
        );
        assert_eq!(
            write_heard(path, None, None, 31_000),
            (None, None),
            "a write that never failed says nothing"
        );
    }

    #[test]
    fn a_lasting_failure_is_journalled_hourly_and_its_end_says_how_long_it_lasted() {
        let path = Path::new("/k/arrangement.json");
        let full = "No space left on device";
        let hour = 3_600_000;
        let (_, first) = write_heard(path, Some(full), None, 1_000);
        let first = first.expect("left unwritten");
        let (heard, still) = write_heard(path, Some(full), Some(&first), 1_000 + hour - 1);
        assert_eq!(heard, None, "not again within the hour");
        let (heard, still) = write_heard(path, Some(full), still.as_ref(), 1_000 + hour);
        assert_eq!(
            heard.as_deref(),
            Some(
                "agents: still can't keep /k/arrangement.json, 60 min behind: \
                 No space left on device"
            ),
            "an hour on, it's said again, so a full disk isn't one line lost among many"
        );
        assert_eq!(
            still.map(|still| (still.since, still.said)),
            Some((1_000, 1_000 + hour)),
            "behind still from the first failure, said now"
        );
        assert_eq!(
            write_heard(path, None, Some(&first), 1_000 + 90 * 60_000).0,
            Some("agents: kept /k/arrangement.json again, 90 min behind".into())
        );
        assert_eq!(
            write_heard(path, None, Some(&first), 31_000).0,
            Some("agents: kept /k/arrangement.json again, 30 s behind".into())
        );
    }

    #[test]
    fn a_failure_lasting_past_the_clock_stepped_back_is_said_again() {
        let path = Path::new("/k/arrangement.json");
        let first = Unwritten {
            why: "full".into(),
            since: 5_000_000,
            said: 5_000_000,
        };
        let (heard, left) = write_heard(path, Some("full"), Some(&first), 1_000);
        assert_eq!(
            heard,
            Some(
                "agents: still can't keep /k/arrangement.json, the clock stepped back: full".into()
            ),
            "a clock stepped back past when it was said is said at once, not an hour past \
             the step"
        );
        assert_eq!(
            left,
            Some(Unwritten {
                why: "full".into(),
                since: 1_000,
                said: 1_000,
            }),
            "and counted from there, so the next hour's line comes an hour on"
        );
        let behind =
            |was: &Unwritten, why: &str, at: u64| write_heard(path, Some(why), Some(was), at).1;
        assert_eq!(
            behind(&first, "gone", 1_000).map(|left| left.since),
            Some(1_000),
            "failing another way past the step, it's never behind since a time to come, \
             which would read as 0 s behind for as long as the clock stepped"
        );
        let long = Unwritten {
            why: "full".into(),
            since: 1_000_000,
            said: 20_000_000,
        };
        assert_eq!(
            behind(&long, "full", 18_000_000).map(|left| left.since),
            Some(1_000_000),
            "a step back to after it fell behind keeps when it fell behind, so how long \
             reads no shorter than the step makes it"
        );
        assert_eq!(
            write_heard(path, None, Some(&first), 1_000),
            (
                Some("agents: kept /k/arrangement.json again, the clock stepped back".into()),
                None
            ),
            "a write that goes through past the step says so, never 0 s behind, as how \
             long it lagged can't be told"
        );
    }

    #[test]
    fn how_long_a_file_is_behind_reads_in_seconds_until_two_minutes() {
        assert_eq!(
            (lasted(119_999), lasted(120_000)),
            ("119 s".to_owned(), "2 min".to_owned()),
            "under two minutes in seconds, from two in minutes"
        );
    }

    #[test]
    fn a_write_of_the_places_holds_a_failure_as_first_said_until_one_goes_through() {
        let mut inputs = inputs();
        let folder =
            std::env::temp_dir().join(format!("agents-inputs-said-{}", std::process::id()));
        // Only this case's own folder, left by a run that failed.
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        let blocked = folder.join("blocked");
        std::fs::write(&blocked, "").expect("a file where its folder would be");
        let path = blocked.join("arrangement.json");
        // At times a second apart, so one stamped again at each try
        // can't pass for one held as first said.
        let kept = inputs.arrangement.clone();
        inputs.write_places(kept.clone(), &path, 1_000);
        let first = inputs.unwritten.clone().expect("the write failed");
        inputs.write_places(kept.clone(), &path, 2_000);
        assert_eq!(
            (inputs.unwritten.clone(), first.since, first.said),
            (Some(first.clone()), 1_000, 1_000),
            "failing the same way again, it's held as first said, so not said again"
        );
        std::fs::remove_file(&blocked).expect("the way cleared");
        inputs.write_places(kept, &path, 3_000);
        assert_eq!(inputs.unwritten, None, "written, nothing's held");
        // Only this case's own folder, which the next run makes afresh.
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_keep_where_nothing_moved_and_nothing_is_unwritten_writes_nothing() {
        let mut inputs = inputs();
        inputs.boot = "this-one".into();
        // A session in a window, so there's a place that could move.
        inputs.sessions.took(&json!({"records": [
            {"key": "session:o", "standing": "running", "here": true,
             "window": {"terminal": "kitty", "within": "unix:@kitty-4", "id": 2,
                "app_id": "pi-session.1"},
             "presence": {"addresses": ["O"], "session": "s-o"}}
        ]}));
        inputs.windows.took(&json!({"records": [
            {"key": "window:7", "id": 7, "pid": 4, "opened": "pi-session.1"}
        ]}));
        let folder =
            std::env::temp_dir().join(format!("agents-inputs-still-{}", std::process::id()));
        // Only this case's own folder, left by a run that failed.
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        let path = folder.join("arrangement.json");
        inputs.keep_places(&path);
        assert!(
            path.exists() && inputs.arrangement.boots["this-one"]["s-o"].is_object(),
            "the first keep writes its place: {:?}",
            inputs.arrangement.boots
        );
        std::fs::remove_file(&path).expect("taken away");
        inputs.keep_places(&path);
        assert!(
            !path.exists(),
            "nothing moved and nothing's behind, so nothing's written"
        );
        // Only this case's own folder, which the next run makes afresh.
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn places_whose_write_failed_are_written_again_soon_though_nothing_moves() {
        let mut inputs = inputs();
        inputs.boot = "this-one".into();
        inputs.windows.took(&json!({"records": [
            {"key": "window:7", "id": 7, "pid": 4, "opened": "pi-session.1"}
        ]}));
        let folder =
            std::env::temp_dir().join(format!("agents-inputs-keep-{}", std::process::id()));
        // Only this case's own folder, left by a run that failed.
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        let blocked = folder.join("blocked");
        std::fs::write(&blocked, "").expect("a file where its folder would be");
        let path = blocked.join("arrangement.json");
        let now = || u64::try_from(clock::now_ms()).unwrap_or(u64::MAX);
        let before = now();
        let again = inputs
            .keep_places(&path)
            .expect("a failed write is tried again");
        let after = now();
        assert!(
            (before + WRITE_AGAIN_MS..=after + WRITE_AGAIN_MS).contains(&again),
            "in WRITE_AGAIN_MS, neither sooner nor later, though no place is closed: \
             {again} from {before}"
        );
        // A place closed by hand due before the retry comes first: the
        // retry never puts off its let-go.
        let grace = u64::try_from(arrangement::CLOSED_FOR.as_millis()).unwrap_or(u64::MAX);
        let closed = |due: u64| json!({"s-x": {"column": 1, "closed": due - grace}});
        let soon = before + WRITE_AGAIN_MS - 1_000;
        inputs
            .arrangement
            .boots
            .insert("this-one".into(), closed(soon));
        assert_eq!(
            inputs.keep_places(&path),
            Some(soon),
            "a let-go due before the retry is kept for"
        );
        // One due after it waits for the retry.
        let late = before + 60_000;
        inputs
            .arrangement
            .boots
            .insert("this-one".into(), closed(late));
        let from = now();
        let again = inputs.keep_places(&path).expect("tried again");
        assert!(
            (from + WRITE_AGAIN_MS..=now() + WRITE_AGAIN_MS).contains(&again),
            "a let-go due later doesn't put off the retry: {again}"
        );
        inputs.windows.took(&json!({"records": []}));
        let from = now();
        let again = inputs.keep_places(&path).expect("tried again");
        assert!(
            (from + WRITE_AGAIN_MS..=now() + WRITE_AGAIN_MS).contains(&again),
            "with no window listed, what's unwritten is still tried again soon: {again}"
        );
        // Cleared while still no window shows: the write is tried for
        // being behind alone, and goes through.
        std::fs::remove_file(&blocked).expect("the way cleared");
        assert_eq!(
            inputs.keep_places(&path),
            Some(late),
            "with no window listed, it's written though nothing moved"
        );
        assert_eq!(inputs.unwritten, None, "nothing's left unwritten");
        let written: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("the file written"))
                .expect("the file reads");
        assert_eq!(
            Arrangement::of(&written).boots,
            inputs.arrangement.boots,
            "the file holds what memory does, no window listed"
        );
        // Blocked again, a let-go due with no window listed fails to be
        // written, so memory is ahead of the file once more.
        std::fs::remove_dir_all(&blocked).expect("its folder gone");
        std::fs::write(&blocked, "").expect("a file where its folder would be");
        let mut places = closed(late);
        places["s-due"] = json!({"column": 2, "closed": now() - grace - 1_000});
        inputs.arrangement.boots.insert("this-one".into(), places);
        inputs.keep_places(&path).expect("tried again");
        assert!(inputs.unwritten.is_some(), "the let-go wasn't written");
        // The window shows again where it was, so nothing moved, and the
        // write is tried for being behind alone.
        inputs.windows.took(&json!({"records": [
            {"key": "window:7", "id": 7, "pid": 4, "opened": "pi-session.1"}
        ]}));
        std::fs::remove_file(&blocked).expect("the way cleared");
        assert_eq!(
            inputs.keep_places(&path),
            Some(late),
            "once it can, it's written though nothing moved, and only the let-go waits"
        );
        assert_eq!(inputs.unwritten, None, "nothing's left unwritten");
        let written: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("the file written"))
                .expect("the file reads");
        assert_eq!(
            Arrangement::of(&written).boots,
            inputs.arrangement.boots,
            "the file holds what memory does"
        );
        // Only this case's own folder, which the next run makes afresh.
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_last_boots_sessions_are_served_until_each_is_back_here() {
        let mut inputs = inputs();
        inputs.boot = "this-one".into();
        inputs.restore = Some(json!({"boot": "the-last", "sessions": [
            {"id": "s-o", "cwd": "/tmp"},
            {"id": "s-gone", "cwd": "/tmp"},
            {"id": "s-viewed", "cwd": "/tmp", "hosted": true}
        ]}));
        inputs.sessions.took(&json!({"changed": [
            {"key": "session:v", "standing": "running", "here": true,
             "presence": {"addresses": ["V"], "session": "s-viewed",
                 "hosted": {"host": "attended"}}}
        ]}));
        let served = served(&inputs);
        assert!(served.get("reopen:agents:s-o").is_none(), "s-o runs here");
        assert_eq!(
            served
                .get("reopen:agents:s-gone")
                .map(|one| one["way"].clone()),
            Some(json!("boot")),
            "one not back is served as the last boot's"
        );
        assert_eq!(
            (
                served
                    .get("reopen:agents:s-gone")
                    .map(|one| one["row"]["side"].clone()),
                served
                    .get(reopen::TO_REOPEN)
                    .map(|one| one["toReopen"]["side"].clone()),
            ),
            (Some(json!("/tmp")), Some(json!("1 session"))),
            "each is worded as its row, and Sessions to Reopen counts them"
        );
        assert!(
            served.get("reopen:agents:s-viewed").is_none(),
            "one pi's host runs is back while no place of its window is kept"
        );
        assert_eq!(
            served
                .get("restoring:agents")
                .map(|one| one["restoring"].clone()),
            Some(json!({"boot": "the-last"})),
            "the boot being restored, for its places"
        );
        inputs.arrangement =
            Arrangement::of(&json!({"v": 1, "boots": {"the-last": {"s-viewed": {}}}}));
        assert!(
            served_of(&inputs).get("reopen:agents:s-viewed").is_some(),
            "one pi's host runs, with a place kept, waits for its viewer"
        );
        inputs.windows.took(&json!({"records": [
            {"key": "window:4", "id": 4, "opened": "pi-hosted.s-viewed", "order": 1}
        ]}));
        assert!(
            served_of(&inputs).get("reopen:agents:s-viewed").is_none(),
            "and is back once its viewer is open"
        );
    }

    // The row the node makes of a kept line has no presence behind it,
    // so it counts as no session here, and its record to reopen stands
    // with the node's word on it.
    #[test]
    fn a_session_to_reopen_is_served_what_its_node_says_of_its_return() {
        let mut inputs = inputs();
        inputs.boot = "this-one".into();
        inputs.restore = Some(json!({"boot": "the-last", "sessions": [
            {"id": "s-waits", "cwd": "/tmp", "env": {"PI_SANDBOX": "fence"}},
            {"id": "s-unsaid", "cwd": "/tmp"},
            {"id": "s-let-go", "cwd": "/tmp"}
        ]}));
        inputs.sessions.took(&json!({"records": [
            {"key": "session:s-waits", "id": "s-waits", "here": true, "state": "ended",
             "presence": {"kept": "h-old"},
             "returning": {"state": "waits", "was": "h-old", "begins": "hand",
                 "cause": "fence", "ran": "fence", "why": "it ran in a fence"}},
            {"key": "session:s-let-go", "id": "s-let-go", "here": true, "state": "ended",
             "presence": {"kept": "h-gone"},
             "returning": {"state": "let-go", "why": "it runs already"}}
        ]}));
        let served = served(&inputs);
        assert_eq!(
            served
                .get("reopen:agents:s-waits")
                .map(|one| one["returning"].clone()),
            Some(
                json!({"state": "waits", "begins": "hand", "cause": "fence", "ran": "fence",
                "why": "it ran in a fence", "by": "press"})
            ),
            "the record the shell reads says who begins it again and who brings it back"
        );
        assert_eq!(
            served
                .get("reopen:agents:s-waits")
                .map(|one| one["row"]["note"].clone()),
            Some(json!("ran in a fence, so only your Reopen brings it back")),
            "and its row says what brings it back"
        );
        assert_eq!(
            served
                .get("reopen:agents:s-unsaid")
                .map(|one| one.get("returning").is_none()),
            Some(true),
            "one its node says no return of is served with none"
        );
        assert_eq!(
            (
                served.get("reopen:agents:s-let-go").is_none(),
                served
                    .get(reopen::TO_REOPEN)
                    .map(|one| one["toReopen"]["side"].clone()),
            ),
            (true, Some(json!("2 sessions"))),
            "one its node let go is offered no row and counted among none"
        );
    }

    // After the boot of 2026-12-10 the node began each kept session held
    // with no window; the harness drops one from restore.json as its pi
    // starts, so the file offered none of them a window.
    #[test]
    fn one_the_node_holds_in_no_window_is_offered_until_a_window_has_joined_it() {
        let folder = std::env::temp_dir().join(format!("agents-unjoined-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder to keep places in");
        let path = folder.join("arrangement.json");
        let mut inputs = inputs();
        inputs.boot = "this-one".into();
        inputs.restore = Some(json!({"boot": "the-last", "sessions": []}));
        inputs.arrangement = Arrangement::of(&json!({"v": 1, "boots": {"the-last": {
            "s-held": {"workspace": 2, "column": 1}, "s-other": {"workspace": 3, "column": 1}
        }}}));
        let held = |window: Value| {
            json!({"changed": [
                {"key": "session:h", "standing": "running", "here": true, "held": "hold-7",
                 "window": window,
                 "presence": {"addresses": ["HELD01"], "session": "s-held", "cwd": "/tmp/",
                     "questInfo": {"id": "QEST-9", "title": "Chart the Reef"}}},
                {"key": "session:n", "standing": "running", "here": true, "held": "hold-8",
                 "presence": {"addresses": ["NEW001"], "session": "s-new", "cwd": "/tmp",
                     "questInfo": {"id": "QEST-9", "title": "Chart the Reef"}}}
            ]})
        };
        inputs.sessions.took(&held(Value::Null));
        let offered = |inputs: &Inputs| {
            let served = served_of(inputs);
            (
                served
                    .get("reopen:agents:s-held")
                    .map(|one| (one["way"].clone(), one["session"]["held"].clone())),
                served.get("reopen:agents:s-new").is_some(),
                served
                    .get(reopen::TO_REOPEN)
                    .map(|one| one["toReopen"]["side"].clone()),
            )
        };
        assert_eq!(
            offered(&inputs),
            (
                Some((json!("boot"), json!("hold-7"))),
                false,
                Some(json!("1 session"))
            ),
            "the one the boot kept a place of is the last boot's, by its hold, though another \
             runs on its quest; one begun since isn't"
        );
        inputs.kept.put_off = "the-last".into();
        assert_eq!(offered(&inputs), (None, false, None), "Not Now puts it off");
        inputs.kept.put_off = String::new();
        inputs
            .sessions
            .took(&held(json!({"id": 7, "app_id": "pi-session.7"})));
        inputs.windows.took(&json!({"records": [
            {"key": "window:7", "id": 7, "pid": 4, "opened": "pi-session.7", "order": 1,
             "workspace": 2}
        ]}));
        assert_eq!(offered(&inputs), (None, false, None), "a window joined it");
        inputs.keep_places(&path);
        inputs.sessions.took(&held(Value::Null));
        inputs.windows.took(&json!({"records": [
            {"key": "window:9", "id": 9, "pid": 5, "opened": "firefox", "order": 1}
        ]}));
        assert_eq!(
            offered(&inputs),
            (None, false, None),
            "its window closed again by hand, it isn't offered a second time"
        );
        assert_eq!(
            inputs.arrangement.arranged("the-last").len(),
            2,
            "and the boot before keeps both places all the same"
        );
        // Only this case's own folder, which the next run makes afresh.
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn recent_lists_one_closed_unless_its_to_reopen_or_its_orchestrator_listed() {
        let mut inputs = inputs();
        inputs.boot = "this-one".into();
        inputs.restore = Some(json!({"boot": "the-last", "sessions": [
            {"id": "s-y", "cwd": "/tmp"}
        ]}));
        inputs.orchestrators = Some(json!({"orchestrators": [{"address": "Z"}]}));
        inputs.sessions.took(&json!({"changed": [
            {"key": "session:y", "standing": "closed",
             "presence": {"addresses": ["Y"], "session": "s-y"}},
            {"key": "session:z", "standing": "closed",
             "presence": {"addresses": ["Z"], "session": "s-z"}}
        ]}));
        let served = served(&inputs);
        let listed: Vec<_> = served
            .all()
            .filter(|record| record["kind"] == "recent")
            .filter_map(|record| record["recent"].get("id").cloned())
            .collect();
        assert_eq!(
            listed,
            [json!("x")],
            "X closed; Y is to reopen, Z a closed orchestrator"
        );
        assert_eq!(
            served
                .get(recent::RECENT)
                .map(|one| one["place"]["side"].clone()),
            Some(json!("1")),
            "and Recent's place counts it"
        );
    }

    #[test]
    fn sharing_the_screen_says_no_amount() {
        let mut inputs = inputs();
        inputs.sharing = true;
        let served = served(&inputs);
        assert_eq!(side(&served, "P"), "working");
    }

    #[test]
    fn a_question_to_joel_is_his_and_only_that_session_moves() {
        let mut inputs = inputs();
        let mut shown = served(&inputs);
        inputs
            .sessions
            .took(&json!({"changed": [{"key": "session:o",
            "presence": {"addresses": ["O"], "session": "s-o", "quest": "QEST-O",
                "wants": {"kind": "question"}}}]}));
        let moved = shown.take(inputs.made());
        let keys: Vec<_> = moved.changed.iter().map(|one| one["key"].clone()).collect();
        assert_eq!(
            keys,
            [
                json!("drawer:agents:O"),
                json!("row:agents:O"),
                json!("want:agents:O")
            ],
            "an orchestrator's own question is Joel's, and moves its drawer, whose name is \
             whole while it asks, its row and its want"
        );
    }

    #[test]
    fn a_question_from_one_another_orchestrates_is_served_as_joels() {
        let mut inputs = inputs();
        inputs
            .sessions
            .took(&json!({"changed": [{"key": "session:p",
            "presence": {"addresses": ["P"], "session": "s-p", "orchestratedBy": "O",
                "wants": {"kind": "question", "said": "which tide?",
                    "since": "2026-11-13T05:00:00Z"}}}]}));
        let shown = served(&inputs);
        let want = shown
            .get("want:agents:P")
            .expect("its want is served, though O orchestrates it");
        assert_eq!(
            (&want["asked"], &want["rings"]),
            (&json!("which tide?"), &json!(true)),
            "its question is asked of Joel and rings"
        );
    }

    #[test]
    fn a_talk_waiting_in_an_inbox_is_served_with_its_sessions_talks_and_moves_them_alone() {
        let mut inputs = inputs();
        let mut shown = served(&inputs);
        let sent = Talk {
            id: "talk-9".to_owned(),
            at: "2026-11-14T09:00:00.000Z".to_owned(),
            words: "too dim".to_owned(),
            stage: "sent".to_owned(),
            ..Talk::default()
        };
        inputs.unsent = [("P".to_owned(), vec![sent])].into();
        let moved = shown.take(inputs.made());
        assert_eq!(
            moved.changed,
            vec![
                json!({"key": "talks:agents:P", "kind": "talks", "address": "P", "talks": [
                {"id": "talk-9", "at": "2026-11-14T09:00:00.000Z", "words": "too dim",
                 "stage": "sent", "after": "", "reply": "", "why": "", "came": ""}]})
            ],
            "its session's talks, served whole, and nothing else moves"
        );
    }

    /// A closed orchestrator is told only on the rows of the places
    /// that list one: no watch of the shell names a record of its own,
    /// so a making serves none.
    #[test]
    fn a_closed_orchestrator_is_served_by_no_record_of_its_own() {
        let mut inputs = crate::contract::inputs();
        inputs.orchestrators = Some(json!({"orchestrators": [
            {"quest": "QEST-MOORNG", "address": "MOORNG", "title": "Winter Moorings"}]}));
        assert_eq!(
            inputs.closed().len(),
            1,
            "the harness lists one orchestrator no session runs"
        );
        let mut served = served::Served::default();
        let moved = served.take(inputs.made_as(1_797_249_600_000));
        let closed: Vec<&Value> = (moved.changed.iter())
            .filter(|one| one.get("closed").is_some())
            .collect();
        assert_eq!(
            closed,
            Vec::<&Value>::new(),
            "a making serves a record of a closed orchestrator, which nothing reads"
        );
    }
}
