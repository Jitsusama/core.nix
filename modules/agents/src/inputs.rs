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

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use daemon_serve::watch::Held;
use serde_json::Value;

use crate::answered::{self, Answer, Waiting};
use crate::arrangement::{self, Arrangement, Desk};
use crate::carried::Carried;
use crate::carries;
use crate::cells;
use crate::clock;
use crate::closed;
use crate::drawer;
use crate::feedback;
use crate::inboxes;
use crate::joels::JoelCan;
use crate::kept_places::KeptPlaces;
use crate::landed::{self, Reading};
use crate::network_drawer;
use crate::networks;
use crate::portals;
use crate::receipts;
use crate::recent;
use crate::reopen::{self, Kept};
use crate::row::{self, Known, Row, Shown, Words};
use crate::seen::Seen;
use crate::served;
use crate::session::{self, Lives, Session};
use crate::shape;
use crate::shut;
use crate::standing::Stands;
use crate::starts;
use crate::starts_stopped::{self, Stood};
use crate::summary;
use crate::talks::{self, Talk};
use crate::top;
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

/// What each source last said.
#[derive(Default)]
pub struct Inputs {
    pub words: Words,
    /// The node's `session` records.
    pub sessions: Held,
    /// The node's `job` records, each job of the machine's queue.
    pub jobs: Held,
    /// The node's `landing` records, what the realm's sessions landed.
    pub landings: Held,
    /// The landings seen in a session's presence, which outlive it
    /// (seen.rs).
    pub seen: Seen,
    /// The node's `quest` records, which say how a closed orchestrator
    /// reopens.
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
    /// Spend-watch's collection, or none before it's written.
    pub spend: Option<Value>,
    /// Spend-watch's budgets, or none before they're written.
    pub budgets: Option<Value>,
    /// The harness's orchestrators file, or none.
    pub orchestrators: Option<Value>,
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
    /// The wants Joel put off, each for an hour (wants.rs).
    pub put_off: wants::PutOff,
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
}

/// Landed's records as last made, which only `landed` reads or keeps.
#[derive(Default)]
pub struct LandedCache(RefCell<Option<LandedMade>>);

/// Landed's records as made, and the keys held, kept while what they
/// were made from reads the same.
struct LandedMade {
    from: LandedFrom,
    records: Rc<Vec<Value>>,
    held: Rc<HashSet<String>>,
    /// When the next landing leaves the day it asks for, to the minute
    /// Landed is weighed in, or none while none is to.
    due: Option<i64>,
}

/// All that Landed's records are made from: how many times each source
/// they read moved, and of what moves with every session, only what a
/// landing says of its session. Making them all again whenever any
/// session's step moved was over a third of the agents daemon's work
/// while it kept 49% of a core busy (perf, 2026-11-16).
#[derive(PartialEq)]
struct LandedFrom {
    landings: u64,
    seen: u64,
    quests: u64,
    /// Read only while Joel's words were sent on a landing, else none.
    talks: u64,
    /// How many landings were fed back, which stands for them only while
    /// one is never replaced or taken back: anything that does needs a
    /// count of its moves, as the sources above have.
    fed_back: usize,
    read: Reading,
    carried: Carried,
    /// Each running or parked session's address, title, id and landings.
    live: Vec<(String, String, String, Value)>,
    /// The minute it's made in, since To Try holds a landing a day.
    minute: i64,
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

    /// What a session spent today, by pi's id for it.
    fn spent(&self, id: &str) -> Option<String> {
        let said = self.spend.as_ref()?.get("sessions")?.get(id)?.as_str()?;
        Some(said.to_owned())
    }

    /// Each quest's title as the node's quest records give it, by its id.
    fn quest_titles(&self) -> HashMap<&str, &str> {
        self.quests
            .records()
            .filter_map(|(_, one)| Some((one["id"].as_str()?, one["title"].as_str()?)))
            .collect()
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
        if self.boot.is_empty() {
            return None;
        }
        let at = u64::try_from(clock::now_ms()).unwrap_or(u64::MAX);
        if self.windows.records().next().is_none() {
            let kept = self.arrangement.let_go(&self.boot, at);
            if kept != self.arrangement || self.unwritten.is_some() {
                self.write_places(kept, path, at);
            }
            return self.kept_again_at(at);
        }
        let sessions: Vec<Session> = self
            .sessions
            .records()
            .map(|(_, one)| Session(one))
            .collect();
        let paired = windows::records(&sessions, &self.windows, &HashSet::<&str>::new());
        let screens = arrangement::screens(&self.screens);
        let desk = Desk {
            windows: &self.windows,
            workspaces: &self.workspaces,
            screens: &screens,
        };
        let now = arrangement::now(sessions.iter().copied(), &paired, &desk);
        let unwindowed = arrangement::unwindowed(sessions.iter().copied(), &paired, &desk);
        let kept = self.arrangement.kept(
            &self.boot,
            self.restoring(),
            now,
            arrangement::others(&desk),
            &unwindowed,
            at,
        );
        let portals = portals::placed(&desk, &portals::open(&self.portals_open, &self.processes));
        let kept = kept.with_portals(&self.arrangement, &self.boot, self.restoring(), portals, at);
        if kept != self.arrangement || self.unwritten.is_some() {
            self.write_places(kept, path, at);
        }
        self.kept_again_at(at)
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
        let wording = reopen::Wording {
            words: &self.words,
            home: &self.home,
            there: &there,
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
        let shown = recent::Shown {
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
    /// Made again only once what they're made from moved (`LandedFrom`),
    /// so the same records are shared until then.
    pub fn landed(&self) -> (Rc<Vec<Value>>, Rc<HashSet<String>>) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        self.landed_at(i64::try_from(now).unwrap_or(0))
    }

    fn landed_at(&self, now: i64) -> (Rc<Vec<Value>>, Rc<HashSet<String>>) {
        let live: Vec<Session> = self
            .sessions
            .records()
            .map(|(_, one)| Session(one))
            .filter(|one| matches!(one.lives(), Lives::Running | Lives::Parked))
            .collect();
        let from = LandedFrom {
            landings: self.landings.taken(),
            seen: self.seen.moved(),
            quests: self.quests.taken(),
            talks: if self.fed_back.is_empty() {
                0
            } else {
                self.talks.taken()
            },
            fed_back: self.fed_back.len(),
            read: self.read.clone(),
            carried: self.carried.clone(),
            live: live
                .iter()
                .map(|one| {
                    let landings = one
                        .presence()
                        .map_or(Value::Null, |presence| presence["landings"].clone());
                    (
                        one.address().to_owned(),
                        one.named().0,
                        one.id().to_owned(),
                        landings,
                    )
                })
                .collect(),
            minute: now.div_euclid(60_000),
        };
        let mut made = self.landed_made.0.borrow_mut();
        if let Some(made) = made.as_ref().filter(|made| made.from == from) {
            return (Rc::clone(&made.records), Rc::clone(&made.held));
        }
        let (records, held) = self.landed_from(&live, now);
        let (records, held) = (Rc::new(records), Rc::new(held));
        // A live session's own landings leave the day as the node's do.
        let carried = live
            .iter()
            .filter_map(|one| one.presence()?["landings"].as_array())
            .flatten();
        let due = self
            .landings
            .records()
            .map(|(_, one)| one)
            .chain(self.seen.records())
            .chain(carried)
            .filter_map(|one| clock::ms_of(&one["at"]))
            .map(|at| at.saturating_add(landed::TRY_FOR_MS))
            .filter(|leaves| *leaves > now)
            .min()
            .map(|leaves| leaves.saturating_add(59_999).div_euclid(60_000) * 60_000);
        *made = Some(LandedMade {
            from,
            records: Rc::clone(&records),
            held: Rc::clone(&held),
            due,
        });
        (records, held)
    }

    /// Whether a time the rows wait for came due by `ms` on the wall's
    /// clock: the day they were made on ended, a landing left its day, a
    /// want's hour put off ended, or a minute passed since they were made.
    /// Reopen and Closed read whether a folder is still there, and a
    /// window its terminal's pid, from the disk, which no source says
    /// moved, so those are at most a minute old.
    #[must_use]
    pub fn came_due(&self, ms: i64) -> bool {
        let wall = |at: i64| u128::try_from(at).unwrap_or(0);
        clock::date_of(ms) != self.made_on
            || self.landed_due(ms) == Some(Duration::ZERO)
            || self.put_off.ended_between(wall(self.made_at), wall(ms))
            || self.ride_ended(ms)
            || ms.saturating_sub(self.made_at) >= REMADE_WITHIN_MS
    }

    /// How long from `now` until the first want riding out its machine's
    /// redial rides no longer (`Session::rides`), so the rows are made again
    /// then though nothing else moved; none while none rides.
    pub fn rides_end(&self, now: i64) -> Option<Duration> {
        self.sessions
            .records()
            .filter_map(|(_, one)| Session(one).rides_for(now, self.reached_of(Session(one))))
            .min()
    }

    /// Whether a want that rode as the rows were made rides no longer at `ms`.
    fn ride_ended(&self, ms: i64) -> bool {
        self.sessions
            .records()
            .map(|(_, one)| Session(one))
            .any(|one| {
                let reached = self.reached_of(one);
                one.rides(self.made_at, reached) && !one.rides(ms, reached)
            })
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
        let due = self.landed_made.0.borrow().as_ref()?.due?;
        Some(Duration::from_millis(
            u64::try_from(due.saturating_sub(now)).unwrap_or(0),
        ))
    }

    fn landed_from(&self, live: &[Session], now: i64) -> (Vec<Value>, HashSet<String>) {
        let (mut records, held) = landed::landed(
            self.landings
                .records()
                .map(|(_, one)| one)
                .chain(self.seen.records()),
            live,
            &self.read,
            now,
        );
        landed::waiting_for_switch(&mut records, &self.carried);
        let titles = self.quest_titles();
        landed::drawn(&mut records, &self.words, &titles, &self.carried);
        if !self.fed_back.is_empty() {
            let talks: HashMap<String, Talk> = self
                .talks
                .records()
                .map(|(_, one)| talks::folded(one))
                .map(|talk| (talk.id.clone(), talk))
                .collect();
            feedback::told(&mut records, &self.fed_back, &talks, &self.words);
        }
        (records, held)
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
        closed::closed(&listed, &quests, &live, &known)
    }

    /// What the sessions spent today as spend-watch says, or nothing while
    /// the screen is shared.
    fn today_spent(&self) -> &str {
        if self.sharing {
            return "";
        }
        self.spend
            .as_ref()
            .and_then(|spend| spend.get("agentsToday"))
            .and_then(Value::as_str)
            .unwrap_or("")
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

    /// The same, judged at `now_ms`, which the cases pass in.
    pub fn made_as(&self, now_ms: u128) -> served::Made {
        self.knowing(now_ms, |known| self.made_knowing(known, now_ms))
    }

    /// Hands `read` what every row is made knowing at `now_ms`, beyond a
    /// session's own record, so the mycelium's places (ready.rs) judge a
    /// cell by what these rows do.
    pub fn knowing<R>(&self, now_ms: u128, read: impl FnOnce(&Known) -> R) -> R {
        let joel_can = JoelCan::from_to_dos(self.to_dos.records().map(|(_, record)| record))
            .at(i64::try_from(now_ms).unwrap_or(i64::MAX))
            .joining(&self.joined)
            .reaching(&self.reached);
        let jobs: Vec<Value> = self.jobs.records().map(|(_, job)| job.clone()).collect();
        let spent = |id: &str| self.spent(id);
        let family = |quest: &str| self.family(quest);
        let listed = |address: &str| self.listed(address);
        let windowed = |session: Session| session.windowed();
        let to_dos = |quest: &str| self.needs(quest).len();
        let by_lead = shape::by_lead(self.teams.records().map(|(_, team)| team));
        let shaped = |id: &str| by_lead.get(id).copied();
        let put_off = |one: Session| self.put_off.holds_for(one, now_ms);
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
        };
        read(&known)
    }

    /// Every record served, made knowing `known` at `now_ms`.
    fn made_knowing(&self, known: &Known, now_ms: u128) -> served::Made {
        let (joel_can, jobs, put_off) = (known.joel_can, known.jobs, known.put_off);
        let mut reopens = self.reopens();
        let recent = self.recent(&reopens);
        // With them, the boot they're of, and the places kept.
        reopens.extend(self.placed());
        let used = self.used();
        let last_used = |address: &str| used.get(address).copied().unwrap_or(0);
        let sessions = session::in_order(
            self.sessions.records().map(|(_, one)| Session(one)),
            &last_used,
        );
        // One whose want Joel put off needs him nowhere for its hour, so
        // Home's summary counts it as it would stand wanting nothing, as
        // its row's hue and the networks' counts do.
        let states: Vec<_> = sessions
            .iter()
            .map(|one| match one.stands_to_joel(joel_can, jobs) {
                Stands::Needs if put_off(*one) => one.stands_wanting_nothing(jobs),
                stands => stands,
            })
            .collect();
        let mut rows = row::rows(&sessions, known, &self.words);
        let answers = self.answers();
        let answering: HashSet<&str> = answers
            .iter()
            .filter(|one| !one.read)
            .map(|one| one.address.as_str())
            .collect();
        let waiting = self.waiting();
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
        let mut orchestrating = HashSet::new();
        orchestrators(&rows, &mut orchestrating);
        let mut drawers = self.drawers(&sessions, &orchestrating, (&answers, &waiting));
        let closed = self.closed();
        let top = self.top(&sessions, &rows, &closed);
        drawers.extend(self.network_drawers(&sessions, &top));
        drawers.extend(starts_stopped::drawers(self.stood.as_ref(), &self.words));
        served::made(
            &rows,
            &summary::summary(
                &states,
                answering.len(),
                self.today_spent(),
                &self.words.agents,
            ),
        )
        .with_top(top)
        .with_drawers(drawers)
        .with_recent(recent)
        .with_reopens(reopens)
        .with_landed(self.landed().0)
        .with_closed(closed)
        .with_windows(windows::records(&sessions, &self.windows, &orchestrating))
        // Every session, ended ones too, since a look's cell has most
        // often ended; in_order keeps only those running or parked.
        .with_cells(cells::records(
            &self
                .sessions
                .records()
                .map(|(_, one)| Session(one))
                .collect::<Vec<_>>(),
        ))
        .with_wants(wants::records(&sessions, joel_can, (&self.put_off, now_ms)))
        .with_talks(self.talks_served())
        .with_starts(self.starts.records())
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

    /// Each session's drawer, the facts of a talk it answered, or of one
    /// on its way, first in its glance, or in its fold where it asks
    /// him at length (`drawer::talked`), and the top level's drawers
    /// made of them.
    fn drawers(
        &self,
        sessions: &[Session],
        orchestrating: &HashSet<&str>,
        (answers, waiting): (&[Answer], &[Waiting]),
    ) -> Vec<Value> {
        let needs = |quest: &str| self.needs(quest);
        let today = clock::today();
        let drawn = drawer::Known {
            needs: &needs,
            spend: self.spend.as_ref(),
            budgets: self.budgets.as_ref(),
            sharing: self.sharing,
            today: &today,
        };
        let called = |name: &str| session::called(sessions, name);
        let mut drawers: Vec<Value> = sessions
            .iter()
            .map(|one| {
                let orchestrates = orchestrating.contains(one.address());
                let mut drawn = drawer::drawer(*one, orchestrates, &self.words, &drawn);
                let words = &self.words;
                let answer = answers.iter().find(|said| said.address == one.address());
                let unread = answer
                    .filter(|answer| !answer.read)
                    .map(|answer| answer.talk.as_str());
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
                drawer::talked(&mut drawn, first, unread);
                drawn
            })
            .collect();
        drawers.extend(top::drawers(&drawers));
        drawers
    }

    /// Each network's drawer, what its sessions spent today added up from
    /// what spend-watch serves of each as figures, none while the screen
    /// is shared.
    fn network_drawers(&self, sessions: &[Session], top: &[Value]) -> Vec<Value> {
        let ids: HashMap<String, &str> = sessions
            .iter()
            .map(|one| (one.address().to_lowercase(), one.id()))
            .collect();
        let figures = self
            .spend
            .as_ref()
            .and_then(|spend| spend.get("sessionsSpent"))
            .filter(|_| !self.sharing);
        let spent = |address: &str| {
            let figure = figures?.get(*ids.get(address)?)?;
            Some((
                figure.get("dollars")?.as_f64()?,
                figure.get("estimated")?.as_bool()?,
            ))
        };
        let networks: Vec<&Value> = self.networks.records().map(|(_, one)| one).collect();
        network_drawer::drawers(&networks, top, &self.words, &spent)
    }

    /// Agents' top level made of the `rows` laid out, with what each
    /// orchestration spent in all, the `closed` orchestrators, and Joel's
    /// talks with each session.
    fn top(&self, sessions: &[Session<'_>], rows: &[Shown], closed: &[Value]) -> Vec<Value> {
        let quests: HashMap<&str, &str> = sessions
            .iter()
            .map(|one| (one.address(), one.quest()))
            .collect();
        let all_spent = |address: &str| {
            let quest = quests
                .get(address)
                .copied()
                .filter(|quest| !quest.is_empty())?;
            if self.sharing {
                None
            } else {
                self.family(quest)
            }
        };
        let talks = talks::by_address(self.talks.records().map(|(_, one)| one));
        let known = top::Known {
            spent: &all_spent,
            closed,
            talks: &talks,
        };
        // Stopped starts first, above every orchestration, so a stop is
        // never silent.
        let mut made = starts_stopped::rows(self.stood.as_ref(), &self.words);
        made.extend(top::rows(rows, &known, &self.words));
        let networks: Vec<&Value> = self.networks.records().map(|(_, one)| one).collect();
        let after = networks::rows(&networks, &made, &self.words);
        let kept: Vec<&Value> = self.carries.records().map(|(_, one)| one).collect();
        // A carried session runs elsewhere under another id, so its carry
        // goes by its quest's title, as a landing's ended session does;
        // walked only on a day the node keeps a carry, which on a machine
        // that carries is nearly every make.
        let titles = if kept.is_empty() {
            HashMap::new()
        } else {
            self.quest_titles()
        };
        let carried = carries::rows(&kept, &made, &titles, &self.words);
        made.extend(after);
        made.extend(carried);
        made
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
    use std::rc::Rc;

    use serde_json::json;

    use super::*;

    fn inputs() -> Inputs {
        let mut inputs = Inputs {
            words: Words::from_vocabulary(crate::said::LAUNCHERS)
                .expect("the launcher's words read"),
            spend: Some(json!({"agentsToday": "$214", "sessions": {"s-p": "$4"},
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
        let served = served(&inputs);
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
    fn landings_in(records: &[Value]) -> usize {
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
            Rc::ptr_eq(&first, &again),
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
            !Rc::ptr_eq(&second, &renamed),
            "a session named anew names its landings anew, yet they were kept"
        );
        let (later, _) = inputs.landed_at(now + 60_000);
        assert!(
            !Rc::ptr_eq(&renamed, &later),
            "a minute on, To Try's day is weighed again, yet they were kept"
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
        let remade = |was: &mut Rc<Vec<Value>>, inputs: &Inputs, what: &str| {
            let made = inputs.landed_at(now).0;
            assert!(
                !Rc::ptr_eq(was, &made),
                "{what} moved, yet the landings were kept"
            );
            *was = made;
        };
        inputs
            .quests
            .took(&json!({"changed": [{"key": "quest:QEST-O", "title": "Kelp"}]}));
        remade(&mut was, &inputs, "a quest");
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
            Rc::ptr_eq(&was, &inputs.landed_at(now).0),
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
            [json!("row:agents-top:O"), json!("row:agents:O")],
            "the orchestrator's rows move, and no one else's"
        );
        let glyph = |key: &str| shown.get(key).expect("its row")["row"]["glyph"].clone();
        assert_eq!(
            [
                glyph("row:agents-top:O"),
                glyph("row:agents:O"),
                glyph("row:agents:P")
            ],
            [json!("shapeHexagon"), json!("shapeHexagon"), json!("agent")],
            "its team's shape on both its rows; one orchestrating no one keeps the agent's mark"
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

    fn summary_of(served: &served::Served) -> Value {
        served.get(served::SUMMARY).expect("the summary")["summary"]["said"].clone()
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
        assert_eq!(summary_of(&served), "1 working \u{b7} $214 today");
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
        assert_eq!(summary_of(&served), "1 answer · 1 working · $214 today");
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
        let reads = |served: &served::Served| {
            served.get("drawer:agents:P").expect("P's drawer")["drawer"]["reads"].clone()
        };
        assert_eq!(
            reads(&served),
            json!("talk-1"),
            "unread, its drawer names it for a stay to read"
        );
        inputs.talks.took(&lines(true));
        let served = served_of(&inputs);
        assert_eq!(
            summary_of(&served),
            "1 working · $214 today",
            "read, it's not counted"
        );
        assert_eq!(side(&served, "P"), "working · $4", "nor said on its row");
        assert_eq!(
            facts(&served),
            [json!("still lit?"), json!("Yes.")],
            "but its drawer keeps it"
        );
        assert_eq!(
            reads(&served),
            Value::Null,
            "and names none: a stay there would ask the daemon for nothing"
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
    fn a_talk_on_its_way_is_said_on_its_row_and_its_drawer_uncounted() {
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
        assert_eq!(
            summary_of(&served),
            "1 working · $214 today",
            "nothing waits on Joel"
        );
        assert_eq!(side(&served, "P"), "replying · working · $4");
        let talk = json!({"id": "talk-1", "stage": "replying"});
        for key in ["row:agents:P", "row:agents-top:P"] {
            let record = served.get(key).expect("its row");
            assert_eq!(record["row"]["talk"], talk, "{key} holds which talk waits");
        }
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
        assert_eq!(summary_of(&served), "1 working");
    }

    #[test]
    fn a_question_to_joel_counts_him_needed_and_only_that_session_moves() {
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
                json!("drawer:agents-top:O"),
                json!("drawer:agents:O"),
                json!("row:agents-top:O"),
                json!("row:agents-top:O:close"),
                json!("row:agents:O"),
                json!(served::SUMMARY),
                json!("want:agents:O")
            ],
            "an orchestrator's own question is Joel's, and moves its drawers, whose name is \
             whole while it asks, its rows, its Close, which costs now that a turn waits on \
             him, the summary and its want"
        );
        assert_eq!(
            summary_of(&shown),
            "1 needs you \u{b7} 1 working \u{b7} $214 today"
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
        let lead = &shown
            .get("row:agents-top:O")
            .expect("its orchestrator's row")["row"];
        assert_eq!(
            (
                &want["asked"],
                &want["rings"],
                &lead["held"]["anyWaitsOnJoel"]
            ),
            (&json!("which tide?"), &json!(true), &json!(true)),
            "its question is asked of Joel and rings, and its orchestrator's row wears his mark \
             for it"
        );
        let summary = summary_of(&shown);
        let said = summary.as_str().unwrap_or_default();
        assert!(
            said.starts_with("1 needs you"),
            "the summary counts the one its orchestrator leads as needing him: {said}"
        );
    }

    #[test]
    fn a_session_parked_with_joels_want_open_counts_him_needed_in_the_summary() {
        let mut inputs = inputs();
        inputs
            .sessions
            .took(&json!({"changed": [{"key": "session:o",
            "presence": {"addresses": ["O"], "session": "s-o", "quest": "QEST-O",
                "state": "parked", "wants": {"kind": "question"}}}]}));
        let summary = summary_of(&served(&inputs));
        let said = summary.as_str().unwrap_or_default();
        assert!(
            said.starts_with("1 needs you"),
            "parked, its open question is still Joel's: {said}"
        );
    }

    #[test]
    fn a_carry_the_node_kept_is_served_under_carried_named_as_its_session() {
        let mut inputs = inputs();
        assert!(
            served(&inputs).get("row:agents-top:carried").is_none(),
            "no Carried row while the node keeps no carry"
        );
        inputs.carries.took(&json!({"records": [
            {"key": "carry:s-p:2026-11-16T01:00:00Z", "kind": "carry",
             "at": "2026-11-16T01:00:00Z", "by": "O", "session": "s-p", "address": "P",
             "quest": "QEST-P", "from": "skiff", "to": "tern", "why": "it needs the camera",
             "state": "carrying"}]}));
        let shown = served(&inputs);
        let row = |key: &str| shown.get(key).expect("its row")["row"].clone();
        let carry = row("row:agents-top:carried:s-p:2026-11-16T01:00:00Z");
        assert_eq!(carry["parent"], "row:agents-top:carried");
        assert_eq!(
            carry["name"],
            row("row:agents-top:P")["name"],
            "named as its session's row is"
        );
        assert_eq!(row("row:agents-top:carried")["name"], "Carried");
    }

    #[test]
    fn a_carry_whose_session_runs_elsewhere_goes_by_its_quests_title() {
        let mut inputs = inputs();
        inputs.quests.took(&json!({"records": [
            {"key": "quest:QEST-AWAY", "id": "QEST-AWAY", "title": "Spikes 6 and 7"}]}));
        inputs.carries.took(&json!({"records": [
            {"key": "carry:s-away:2026-11-23T22:23:55Z", "kind": "carry",
             "at": "2026-11-23T22:23:55Z", "by": "O", "session": "s-away",
             "address": "AWAY01", "quest": "QEST-AWAY", "from": "skiff", "to": "tern",
             "why": "spreading load", "state": "carrying"}]}));
        let shown = served(&inputs);
        let carry = &shown
            .get("row:agents-top:carried:s-away:2026-11-23T22:23:55Z")
            .expect("its row")["row"];
        assert_eq!(
            carry["name"], "Spikes 6 and 7",
            "no row of the tree's names a session gone elsewhere; the node's quest record does"
        );
    }

    #[test]
    fn starts_stopped_stands_first_in_agents_top_level_while_the_node_says_so() {
        let mut inputs = inputs();
        // The first of Agents' top-level rows, by the order they're served in.
        let first = |inputs: &Inputs| {
            let moved = served::Served::default().take(inputs.made());
            moved
                .changed
                .iter()
                .filter(|one| {
                    one["key"]
                        .as_str()
                        .is_some_and(|key| key.starts_with("row:agents-top:"))
                        && one["row"]["parent"].is_null()
                })
                .min_by_key(|one| one["row"]["order"].as_i64())
                .map(|one| one["key"].clone())
        };
        assert_eq!(
            first(&inputs),
            Some(json!("row:agents-top:O")),
            "no Starts Stopped before the node has said"
        );
        inputs.stood = Some(Stood {
            stopped: true,
            newest: Vec::new(),
        });
        assert_eq!(
            first(&inputs),
            Some(json!("row:agents-top:starts-stopped")),
            "Starts Stopped first, above every orchestration"
        );
        assert!(
            served(&inputs)
                .get("drawer:agents-top:starts-stopped")
                .is_some(),
            "its drawer served with it"
        );
        inputs.stood = Some(Stood::default());
        assert_eq!(
            first(&inputs),
            Some(json!("row:agents-top:O")),
            "and gone once starts are let start"
        );
    }

    #[test]
    fn a_networks_drawer_adds_up_what_spend_watch_says_its_sessions_spent() {
        let mut inputs = inputs();
        inputs.spend.as_mut().expect("its spend")["sessionsSpent"] = json!({
            "s-o": {"dollars": 5.0, "estimated": false},
            "s-p": {"dollars": 4.0, "estimated": false}});
        inputs.networks.took(&json!({"records": [
            {"key": "network:repo.kelp", "kind": "network", "name": "repo.kelp",
             "shape": "repository", "short": "kelp", "title": "kelp", "heard": 0,
             "cells": ["o", "p"], "machines": [], "counts": {}}]}));
        let spent = |inputs: &Inputs| {
            served(inputs)
                .get("drawer:agents-top:network:repo.kelp")
                .expect("its drawer")["drawer"]["facts"]
                .as_array()
                .expect("its facts")
                .iter()
                .find(|fact| fact["name"] == "Spent Today")
                .map(|fact| fact["said"].clone())
        };
        assert_eq!(
            spent(&inputs),
            Some(json!(ready_rows::money::dollars(9.0))),
            "each of its sessions' figures, added up"
        );
        inputs.sharing = true;
        assert_eq!(spent(&inputs), None, "no amount while the screen is shared");
    }

    #[test]
    fn a_networks_cells_sort_and_say_as_the_tree_marks_them() {
        let mut inputs = inputs();
        // Q, in P's team under O, asks Joel; T works; R is parked with his want open.
        inputs.sessions.took(&json!({"changed": [
            {"key": "session:q", "standing": "running", "here": true,
             "presence": {"addresses": ["Q"], "session": "s-q", "orchestratedBy": "P",
                          "wants": {"kind": "approval", "said": "May I push?"}}},
            {"key": "session:t", "standing": "running", "here": true,
             "presence": {"addresses": ["T"], "session": "s-t", "busy": true}},
            {"key": "session:r", "standing": "running", "here": true,
             "presence": {"addresses": ["R"], "session": "s-r", "state": "parked",
                          "wants": {"kind": "approval", "said": "Run it?"}}}]}));
        // The node counts each cell by its own standing, any with a want as
        // needing Joel: R in reef, but P, wanting nothing itself, moving.
        let network = |name: &str, cells: [&str; 2], counts: Value| {
            json!({"key": format!("network:{name}"), "kind": "network", "name": name,
                   "shape": "repository", "short": name, "title": name, "heard": 0,
                   "cells": cells, "machines": [], "counts": counts})
        };
        inputs.networks.took(&json!({"records": [
            network("repo.kelp", ["t", "p"], json!({"needs-you": 0, "moving": 2})),
            network("repo.reef", ["t", "r"], json!({"needs-you": 1, "moving": 1}))]}));
        let shown = served(&inputs);
        let row = |key: &str| {
            shown
                .get(&format!("row:agents-top:network:{key}"))
                .expect(key)["row"]
                .clone()
        };
        let worn = |key: &str| format!("{}:{}", row(key)["glyph"], row(key)["hue"]);
        let first = |name: &str| {
            let parent = format!("row:agents-top:network:{name}");
            shown
                .all()
                .filter(|one| one["row"]["parent"] == parent.as_str())
                .min_by_key(|one| one["row"]["order"].as_i64())
                .and_then(|one| one["row"]["key"].as_str())
                .unwrap_or_default()
                .to_owned()
        };
        assert_eq!(
            [
                worn("repo.kelp:p"),
                worn("repo.kelp:t"),
                worn("repo.reef:r")
            ],
            [
                "\"waitsOnJoel\":\"alert\"",
                "\"agent\":\"program\"",
                "\"waitsOnJoel\":\"alert\""
            ],
            "P wears Joel's mark for Q under it, R for its own open want, T none"
        );
        assert_eq!(
            [first("repo.kelp"), first("repo.reef")],
            [
                "row:agents-top:network:repo.kelp:p",
                "row:agents-top:network:repo.reef:r"
            ],
            "each network sorts first the cell wearing the mark, as the tree served it"
        );
        assert_eq!(
            [sides(&row("repo.kelp")), sides(&row("repo.reef"))],
            ["1 needs you, 1 moving", "1 needs you, 1 moving"],
            "kelp's lead counts once for the want under it, which isn't a cell of kelp; reef's \
             R the node counted already, so it counts once"
        );
    }

    /// What a served row says at its right, its items in order.
    fn sides(row: &Value) -> String {
        row["side"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| item["said"].as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    #[test]
    fn a_want_joel_put_off_lights_nothing_above_it_nor_home() {
        let mut inputs = inputs();
        // Q, in P's team under O, asks Joel, who put it off for the hour,
        // and works on meanwhile.
        inputs.sessions.took(&json!({"changed": [
            {"key": "session:q", "standing": "running", "here": true,
             "presence": {"addresses": ["Q"], "session": "s-q", "orchestratedBy": "P",
                          "busy": true,
                          "wants": {"kind": "approval", "said": "May I push?"}}}]}));
        let _ = inputs
            .put_off
            .put("Q approval May I push?", "", clock::now_ms());
        inputs.networks.took(&json!({"records": [
            {"key": "network:repo.kelp", "kind": "network", "name": "repo.kelp",
             "shape": "repository", "short": "kelp", "title": "kelp", "heard": 0,
             "cells": ["q", "p"], "machines": [],
             "counts": {"needs-you": 1, "moving": 1, "quiet": 0}}]}));
        let shown = served(&inputs);
        let row = |key: &str| shown.get(key).expect(key)["row"].clone();
        let p = row("row:agents-top:network:repo.kelp:p");
        assert_ne!(p["glyph"], "waitsOnJoel", "P wears no mark for Q: {p}");
        assert_eq!(
            sides(&row("row:agents-top:network:repo.kelp")),
            "2 moving",
            "the node counted Q needing Joel; put off, it counts as working, as it is"
        );
        assert_eq!(
            summary_of(&shown),
            "2 working \u{b7} $214 today",
            "Home's summary says nobody needs him, and counts Q working, as it would stand \
             wanting nothing"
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
}
