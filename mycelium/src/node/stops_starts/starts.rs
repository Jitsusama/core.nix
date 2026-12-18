//! How an armed node starts a machine where its watch would start
//! one. Its watch names no machine to start, so the node starts one
//! the arming file names that is stopped: first what it stopped
//! itself by a look, each such machine kept, a name a line, in a
//! file of the folder its looks are kept in ([`STOPPED`]) and asked
//! started, the last stopped first, where it doesn't say itself
//! now; then what another stopped ([`to_start`]), a machine whose
//! record reads stopped on its provider's word for twenty minutes
//! or more, so a node that stopped nothing, or that forgot what it
//! stopped, starts a machine too; and last what another stopped
//! that none of its records holds any more ([`super::left`]).
//! None is started while it is cordoned outright ([`set_aside`]):
//! a hand that sets a machine aside and stops it says so, and it
//! would come up taking none.
//!
//! A start a look begins is one of the node's askings ([`Acting`]):
//! one at a time with those to stop, and none of a machine inside
//! twenty minutes of its last, so one just started isn't stopped.
//! After such a start that ended well none more begins for
//! [`SETTLES_WITHIN`], so the machine started is weighed by the
//! watch before another is asked for. A look's start is the slow
//! road, taken once the watch holds one more: the starts a reading
//! between two looks begins come first ([`super::needs`]), and a
//! look begins none while one of those is out.
//!
//! A machine outside the book that its provider started for the
//! node is kept as a way to dial, so the node links with it as its
//! start ends ([`super::dials`]).

use std::fs;
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use jiff::Timestamp;
use rustix::fs::{Mode, OFlags};
use serde::Serialize;
use tokio::time::Instant;

use super::super::demand::{UNREAD, names_a_machine};
use super::super::{Shared, still_asked};
use super::acts::{self, ASKED_AGAIN_AFTER, Acting};
use super::armed::{ARMED, Mark, May, Outside};
use super::dials;
use super::left::{self, Leaving};
use super::marked::Marking;
use super::needs::{Asks, Need};
use super::timed::{self, Timed};
use super::{Line, keep_as};
use crate::balance::Act;
use crate::declared::Effect;
use crate::facts::{self, Readiness};
use crate::made::{self, Made};
use crate::placement::CORDONED;
use crate::store::Store;

/// The file, in the folder a node's looks are kept in, of the
/// machines it stopped by a look and hasn't started since, a name a
/// line, the first stopped first.
pub(super) const STOPPED: &str = "stopped";

/// How many bytes of that file are read: more, and it isn't taken.
const STOPPED_HOLDS: u64 = 1 << 16;

/// How many machines that file keeps: the first stopped are let go
/// past it.
pub(super) const STOPPED_MOST: usize = 512;

/// For how long after a start that ended well no other is begun: ten
/// minutes, in which a machine started links, says itself and is
/// weighed by the watch, whose held count then says whether one
/// more is wanted still.
pub(super) const SETTLES_WITHIN: Duration = Duration::from_secs(10 * 60);

/// Held while the file of machines stopped is read and laid anew,
/// so two askings that end together lose neither's name.
static LAID: Mutex<()> = Mutex::new(());

/// The machines the file in `folder` names, the first stopped
/// first, none where there is no file: each line that could be a
/// machine's name, once. The file is opened past no link.
///
/// # Errors
///
/// When it can't be read, isn't a plain file or holds more than
/// [`STOPPED_HOLDS`] bytes.
pub(super) fn stopped(folder: &Path) -> io::Result<Vec<String>> {
    named_in(folder, STOPPED)
}

/// The machines the file `which` in `folder` names, as
/// [`stopped`] reads its own.
///
/// # Errors
///
/// As [`stopped`].
pub(super) fn named_in(folder: &Path, which: &str) -> io::Result<Vec<String>> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = match rustix::fs::open(folder.join(which), flags, Mode::empty()) {
        Ok(file) => fs::File::from(file),
        Err(rustix::io::Errno::NOENT) => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("it isn't a plain file"));
    }
    let mut text = String::new();
    file.take(STOPPED_HOLDS.saturating_add(1))
        .read_to_string(&mut text)?;
    if text.len() as u64 > STOPPED_HOLDS {
        return Err(io::Error::other("it holds more than it may"));
    }
    let mut names: Vec<String> = Vec::new();
    for name in text.lines().filter(|one| names_a_machine(one)) {
        if !names.iter().any(|kept| kept == name) {
            names.push(name.to_owned());
        }
    }
    Ok(names)
}

/// Lays `names` as the file in `folder`, whole ([`lay_in`]).
fn lay(folder: &Path, names: &[String]) -> io::Result<()> {
    lay_in(folder, STOPPED, names)
}

/// Lays `names` as the file `which` in `folder`, whole: written
/// beside it and put in its place, so a read finds the old file or
/// the new.
///
/// # Errors
///
/// When it can't be written or put in its place.
pub(super) fn lay_in(folder: &Path, which: &str, names: &[String]) -> io::Result<()> {
    let beside = folder.join(format!("{which}.new"));
    let flags =
        OFlags::WRONLY | OFlags::CREATE | OFlags::TRUNC | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let opened = rustix::fs::open(&beside, flags, Mode::from_raw_mode(0o600))?;
    let mut file = fs::File::from(opened);
    let mut text = names.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(&beside, folder.join(which))
}

/// Keeps `machine` in the file in `folder` as the last stopped, the
/// first stopped let go past [`STOPPED_MOST`].
///
/// # Errors
///
/// When its name could be no machine's, or the file can't be read
/// or laid.
pub(super) fn keep_stopped(folder: &Path, machine: &str) -> io::Result<()> {
    if !names_a_machine(machine) {
        return Err(io::Error::other("its name could be no machine's"));
    }
    let _laid = LAID.lock().unwrap_or_else(PoisonError::into_inner);
    let mut names = stopped(folder)?;
    names.retain(|one| one != machine);
    names.push(machine.to_owned());
    let over = names.len().saturating_sub(STOPPED_MOST);
    names.drain(..over);
    lay(folder, &names)
}

/// Keeps `machines` in the file in `folder` no longer, answering
/// whether it held any.
///
/// # Errors
///
/// When the file can't be read or laid.
pub(super) fn forget_stopped(folder: &Path, machines: &[String]) -> io::Result<bool> {
    let _laid = LAID.lock().unwrap_or_else(PoisonError::into_inner);
    let mut names = stopped(folder)?;
    let held = names.len();
    names.retain(|one| !machines.contains(one));
    if names.len() == held {
        return Ok(false);
    }
    lay(folder, &names).map(|()| true)
}

/// The machine a look's `line` has an armed node start, where it
/// `may`: the node is the one to act, its watch would start a
/// machine, and of those it `stopped`, the last first, one is
/// another than its own that the arming file names, isn't among
/// those `up` and may be asked now (`begins`).
pub(super) fn due_start(
    line: &Line,
    may: &May,
    stopped: &[String],
    up: &[String],
    mut begins: impl FnMut(&str) -> bool,
) -> Option<String> {
    let would = line.would.as_ref().filter(|_| line.acts)?;
    if would.act != Act::Start {
        return None;
    }
    (stopped.iter().rev())
        .filter(|one| **one != line.machine && may.contains_key(*one) && !up.contains(one))
        .find(|one| begins(one))
        .cloned()
}

/// On whose word a machine a look asks started is stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum By {
    /// The node's own: it stopped the machine by a look, and keeps
    /// it in its file.
    Look,
    /// Its provider's, as the node's way in to it said: another
    /// stopped it.
    Provider,
    /// None's: another stopped it, and none of the node's records
    /// holds it any more, the last having said this node made it
    /// ([`super::left`]).
    Left,
    /// Its provider's, asked as the start was wanted: it bears the
    /// mark root's file names ([`super::marked`]).
    Mark,
}

impl By {
    /// On whose word `machine` is stopped: the node's own where it
    /// is among those it `kept` as stopped, its provider's where a
    /// record among `others` holds it, and else none's.
    pub(super) fn of(machine: &str, kept: &[String], others: &[facts::Machine]) -> Self {
        if kept.iter().any(|one| one == machine) {
            Self::Look
        } else if others.iter().any(|one| one.name == machine) {
            Self::Provider
        } else {
            Self::Left
        }
    }
}

/// The machines a look may ask started, the one to ask first last
/// ([`due_start`]): each the node `may` act on that reads stopped
/// among `others` on its provider's word, said for
/// [`ASKED_AGAIN_AFTER`] or more as of `now`, the first stopped
/// first and by name within a second, and after them those the node
/// stopped itself, `kept`, as its file holds them. So no machine is
/// started inside twenty minutes of its stop, whoever stopped it.
/// One that reads stopped and runs still, its link at rest or
/// holding the node off, is none to start, nor is one of either
/// kind that is cordoned outright ([`set_aside`]). And none is
/// while the node's taints file was never read ([`UNREAD`]): it
/// can't tell which machines a line of it sets aside, and one
/// started would be kept from work as every machine is, which is
/// why none is made then either.
pub(super) fn to_start(
    may: &May,
    others: &[facts::Machine],
    kept: &[String],
    now: Timestamp,
) -> Vec<String> {
    if others.iter().any(|one| never(one, UNREAD)) {
        return Vec::new();
    }
    let long = i64::try_from(ASKED_AGAIN_AFTER.as_secs()).unwrap_or(i64::MAX);
    let aside: Vec<&str> = (others.iter().filter(|one| set_aside(one)))
        .map(|one| one.name.as_str())
        .collect();
    let mut elsewhere: Vec<(i64, &str)> = (others.iter())
        .filter(|one| one.state == Readiness::Stopped && may.contains_key(&one.name))
        .filter(|one| !kept.contains(&one.name) && !aside.contains(&one.name.as_str()))
        .filter_map(|one| Some((one.stopped.as_ref()?, one.name.as_str())))
        .filter(|(said, _)| !said.runs_still())
        .filter(|(said, _)| now.as_second().saturating_sub(said.since) >= long)
        .map(|(said, name)| (said.since, name))
        .collect();
    elsewhere.sort_unstable();
    let own = kept.iter().filter(|one| !aside.contains(&one.as_str()));
    (elsewhere.into_iter().map(|(_, name)| name.to_owned()))
        .chain(own.cloned())
        .collect()
}

/// Whether `machine`, as the node holds it, is cordoned outright:
/// the mark [`CORDONED`] on it says never ([`Effect::Never`]), as
/// a hand lays it to set a machine aside, where the node's own
/// cordon only prefers not. It reads so by the last record the
/// machine said, which stands while it is stopped and lifts only
/// once a person starts the machine and it says itself without
/// the mark; by its maker's marks, for as long as the make stands;
/// or by a line of the node's taints file, which a person takes
/// out again while the machine is stopped, and which bars only a
/// machine whose record declares anything at all. No other key
/// that says never bars a machine: the node lays `world` so on
/// each machine its ways mark as reaching it, and work that names
/// that lands there all the same.
pub(super) fn set_aside(machine: &facts::Machine) -> bool {
    never(machine, CORDONED)
}

/// Whether `machine`, as the node holds it, carries a taint of
/// `key` that says never.
pub(super) fn never(machine: &facts::Machine, key: &str) -> bool {
    let says = |its: &crate::declared::Declared| {
        (its.taints.iter()).any(|one| one.key == key && one.effect == Effect::Never)
    };
    machine.declared.as_ref().is_some_and(says)
}

/// When an armed node's last start ended well, in memory alone.
#[derive(Debug, Default, Clone)]
pub(super) struct Started(Arc<Mutex<Option<Instant>>>);

impl Started {
    /// Keeps that a start ended well at `now`.
    pub(super) fn at(&self, now: Instant) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(now);
    }

    /// Whether a start may begin at `now`: none ended well inside
    /// [`SETTLES_WITHIN`].
    pub(super) fn settled(&self, now: Instant) -> bool {
        let last = *self.0.lock().unwrap_or_else(PoisonError::into_inner);
        last.is_none_or(|last| now.saturating_duration_since(last) >= SETTLES_WITHIN)
    }
}

/// What an armed node keeps of its starts between its looks.
#[derive(Debug, Default)]
pub(super) struct Starting {
    /// When its last start by a look ended well.
    pub(super) started: Started,
    /// How many readings between its looks said one more together.
    pub(super) need: Need,
    /// The starts it asked at need that are out.
    pub(super) asks: Asks,
    /// The machines another stopped that left its records.
    pub(super) leaving: Leaving,
    /// Why the file of machines it stopped wasn't read, as its log
    /// was last told, so it is told once as that changes.
    unread: Option<String>,
    /// How many machines root's file lets stand started for what
    /// the placers' lists lack, as the last look read it.
    pub(super) lists: Option<usize>,
    /// Whether the last look's reading asked at once for what the
    /// placers' lists lack: that look starts none itself.
    pub(super) at_once: bool,
    /// The mark root's file arms starts by, as the last look read
    /// it, and what the node holds of those starts.
    pub(super) mark: Option<Mark>,
    pub(super) marking: Marking,
    /// What the node believes of the machines' own words.
    pub(super) believes: super::believes::Believes,
}

impl Starting {
    /// What the node's log is told of a file read as `read` says:
    /// why it wasn't, where that differs from the look before.
    pub(super) fn read(&mut self, read: &Result<Vec<String>, String>) -> Option<String> {
        let why = read.as_ref().err().cloned();
        let said = why
            .as_ref()
            .filter(|why| self.unread.as_ref() != Some(*why));
        let said = said.map(|why| {
            format!(
                "starts no machine by its looks: the file of those it stopped can't be \
                 read: {why}"
            )
        });
        self.unread = why;
        said
    }
}

/// How a machine is started again.
enum ToStart {
    /// A make of the node's book, by the asking every start of it
    /// shares, with the provider asked and for whom.
    Made(Box<Made>, String, String),
    /// One made beside the book: the program asked, the place it
    /// knows the machine by, and whom it is told asks.
    Outside(String, String, String),
}

/// How an asking to start a machine ended, as its kept line says it.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Begun {
    /// Its provider started it.
    Started,
    /// It is no machine of this node's to start, and why.
    NotOurs(String),
    /// Its provider didn't start it, in the provider's words.
    Refused(String),
}

impl Begun {
    /// What the node's log is told of `machine`'s asking.
    pub(super) fn said(&self, machine: &str) -> String {
        match self {
            Self::Started => format!(
                "started {machine} by its look: its watch held one more, the machine was \
                 stopped and root armed it for it, and its provider started it"
            ),
            Self::NotOurs(why) => format!(
                "left {machine} stopped, which its look would start: it isn't this node's \
                 to start, since {why}"
            ),
            Self::Refused(refused) => format!(
                "left {machine} stopped, which its look would start: its provider didn't \
                 start it: {}",
                refused.escape_debug()
            ),
        }
    }

    /// What the node's log is told of `machine`'s asking where a
    /// reading between two looks began it.
    pub(super) fn said_at_need(&self, machine: &str) -> String {
        match self {
            Self::Started => format!(
                "started {machine} at need: its readings said one more machine was needed, \
                 the machine was stopped, root armed the node for it, and its provider \
                 started it"
            ),
            Self::NotOurs(_) | Self::Refused(_) => self.said(machine),
        }
    }
}

/// Keeps `machine` in the file in `folder` as one this node stopped
/// by a look, telling its log where it can't.
pub(super) async fn stopped_now(folder: &Path, machine: &str) {
    let (within, one) = (folder.to_owned(), machine.to_owned());
    let kept = tokio::task::spawn_blocking(move || keep_stopped(&within, &one))
        .await
        .map_err(|error| error.to_string())
        .and_then(|kept| kept.map_err(|error| error.to_string()));
    if let Err(error) = kept {
        said!(
            "stopped {machine} and can't keep that it did, so no look of its starts it \
             again: {error}"
        );
    }
}

impl<S: Store> Shared<S> {
    /// The start a look of an armed node begins, by its `line`, of
    /// a machine it `may`: where its watch would start one, its
    /// reading asks at once for nothing the placers' lists lack
    /// (the readings between looks start for those, each counted
    /// against what root's file lets stand) and no
    /// start ended well inside [`SETTLES_WITHIN`], the last machine
    /// it stopped that the arming file names still and that doesn't
    /// say itself now is asked started, or, where none of those may
    /// be asked, the last another stopped ([`to_start`]), or, past
    /// those, the last that left its records ([`left::before`]), as
    /// one of its askings (`asking`). A machine it stopped that says itself
    /// now was started by another and is kept as stopped no longer.
    /// The asking is begun here and ends by itself, its line kept
    /// in `folder`.
    pub(super) async fn starts_by(
        &self,
        line: &Line,
        may: &May,
        (asking, starting): (&Acting, &mut Starting),
        folder: &Path,
    ) {
        let armed = (may, starting.mark.is_some());
        self.dials_none_stopped(armed, &starting.marking, folder)
            .await;
        let wants = |would: &crate::balance::Would| would.act == Act::Start;
        if !line.acts || !line.would.as_ref().is_some_and(wants) || starting.at_once {
            return;
        }
        let now = Instant::now();
        if !starting.started.settled(now) || starting.asks.out(now, |_| false) > 0 {
            return;
        }
        let said_at = Timestamp::now();
        let others = self.others();
        let heard = (others.as_slice(), said_at);
        let Some((names, up)) = self.stopped_and_up(starting, folder, heard).await else {
            return;
        };
        let begins = |one: &str| asking.begin(one, now);
        let all = to_start(may, &others, &names, said_at);
        let tainted = self.demand.tainted();
        let gone = starting.leaving.due(now);
        let all = left::before(gone, (&others, &tainted), all);
        let Some(machine) = due_start(line, may, &all, &up, begins) else {
            return;
        };
        let by = By::of(&machine, &names, &others);
        match by {
            By::Look => {
                said!("asks to start {machine}, which it stopped by a look and root armed it for");
            }
            By::Provider => said!(
                "asks to start {machine}, which its provider says is stopped and root armed \
                 it for"
            ),
            By::Left => said!(
                "asks to start {machine}, which another stopped and root armed it for: none \
                 of its records has held it for twenty minutes or more, and the last said \
                 this node made it"
            ),
            // No look starts a machine by the mark: a reading at need does.
            By::Mark => {}
        }
        let asked = (machine.clone(), may.get(&machine).cloned().flatten(), by);
        let held = (asking.clone(), starting.started.clone());
        tokio::spawn((self.clone()).asks_start(asked, held, folder.to_owned()));
    }

    /// The machines this node keeps as stopped, as the file in
    /// `folder` names them, and those of them that say themselves
    /// as of `said_at` among `others`: each of those was started by
    /// another and is kept as stopped no longer. None where the
    /// file can't be read, of which the node's log is told once.
    pub(super) async fn stopped_and_up(
        &self,
        starting: &mut Starting,
        folder: &Path,
        (others, said_at): (&[facts::Machine], Timestamp),
    ) -> Option<(Vec<String>, Vec<String>)> {
        let within = folder.to_owned();
        let read = tokio::task::spawn_blocking(move || stopped(&within))
            .await
            .map_err(|error| error.to_string())
            .and_then(|read| read.map_err(|error| error.to_string()));
        if let Some(said) = starting.read(&read) {
            said!("{said}");
        }
        let names = read.ok()?;
        let up: Vec<String> = (names.iter())
            .filter(|name| {
                (others.iter()).any(|one| one.name == **name && acts::said_now(one, said_at))
            })
            .cloned()
            .collect();
        if !up.is_empty() {
            let (within, gone) = (folder.to_owned(), up.clone());
            let forgot = tokio::task::spawn_blocking(move || forget_stopped(&within, &gone));
            if matches!(forgot.await, Ok(Ok(true))) {
                said!(
                    "keeps {} as stopped no longer: each says itself now, started by \
                     another",
                    up.join(", ")
                );
            }
        }
        Some((names, up))
    }

    /// How `machine` is started again, or why it isn't this node's
    /// to start. The newest make of it the node's book holds
    /// standing says, where its time isn't up, the node still asks
    /// its provider and its record reads ready no more: for its
    /// asker. Where the book holds none, what the arming file says
    /// of it does, `outside`, by the one provider the node asks.
    /// For one the node stopped itself (`by`), that the machine
    /// says this node made it was judged as it was stopped, and for
    /// one that left its records, as it was kept
    /// ([`Leaving`]); for one another stopped that a record
    /// holds still, that record must say so, as it must for a stop.
    async fn how_to_start(
        &self,
        machine: &str,
        outside: Option<&Outside>,
        by: By,
    ) -> Result<ToStart, String> {
        let book = self.book.clone();
        let standing = tokio::task::spawn_blocking(move || book.standing())
            .await
            .map_err(|error| error.to_string())
            .and_then(|read| read.map_err(|error| error.to_string()))
            .map_err(|error| format!("its book of makes can't be read: {error}"))?;
        let made = (standing.made.into_iter().rev()).find(|made| made.machine == machine);
        if let Some(made) = made {
            if made.until <= Timestamp::now() {
                return Err("its make's time is up, and its provider ends it".to_owned());
            }
            let Some(provider) = still_asked(&self.providers, &made.provider).cloned() else {
                return Err(format!(
                    "it was made by {}, which this node no longer asks",
                    made.provider
                ));
            };
            let ready = |one: &facts::Machine| one.name == machine && one.state == Readiness::Ready;
            if self.others().iter().any(ready) {
                return Err(
                    "its record reads ready still, and the asking every start of a make \
                     shares asks nothing of a machine that reads up"
                        .to_owned(),
                );
            }
            let asker = (made.asker.clone()).unwrap_or_else(|| made::UNKNOWN.to_owned());
            return Ok(ToStart::Made(Box::new(made), provider, asker));
        }
        let Some(outside) = outside else {
            return Err(
                "its book holds no make of it standing, and the file that arms the node \
                 says no place of it"
                    .to_owned(),
            );
        };
        let [provider] = &*self.providers else {
            return Err(format!(
                "its book holds no make of it standing, and the node asks {} providers, \
                 not the one it would take to know whose it is",
                self.providers.len()
            ));
        };
        let made_here = |one: &facts::Machine| {
            one.name == machine && one.made_by.as_deref() == Some(self.machine.as_str())
        };
        if by == By::Provider && !self.others().iter().any(made_here) {
            return Err(
                "its book holds no make of it standing, another stopped it, and its record \
                 doesn't say this node made it"
                    .to_owned(),
            );
        }
        Ok(ToStart::Outside(
            provider.clone(),
            outside.place.clone(),
            outside.asker.clone(),
        ))
    }

    /// How [`Self::starts_dialled`] ends, as the cases ask it.
    #[cfg(test)]
    pub(super) async fn starts(&self, machine: &str, outside: Option<&Outside>, by: By) -> Begun {
        self.starts_dialled(machine, outside, by).await.0
    }

    /// Asks `machine`'s provider to start it again where it is this
    /// node's to start, `outside` being what the arming file says
    /// of one its book doesn't hold and `by` on whose word it is
    /// stopped. A make of the book is started by the asking every
    /// start of it shares ([`Self::started_again`]), so the node
    /// dials it once it runs. Of one outside the book that its
    /// provider started it answers the way it is dialled by too,
    /// where a line of a links file can say the way
    /// ([`dials::way`]): nothing else names it to the node's
    /// discovery as its start ends.
    async fn starts_dialled(
        &self,
        machine: &str,
        outside: Option<&Outside>,
        by: By,
    ) -> (Begun, Option<String>) {
        let how = match self.how_to_start(machine, outside, by).await {
            Ok(how) => how,
            Err(why) => return (Begun::NotOurs(why), None),
        };
        let mut way = None;
        let answer = match how {
            ToStart::Made(made, provider, asker) => {
                let mut going = self.started_again(&made, provider, asker);
                match going.wait_for(Option::is_some).await {
                    Ok(answer) => answer.as_ref().map(|(answer, _)| answer.clone()),
                    Err(_) => None,
                }
                .unwrap_or_else(|| Err("the node stopped as it was asked".to_owned()))
            }
            ToStart::Outside(provider, place, asker) => {
                way = dials::way(&provider, &place);
                made::start_again(&provider, &place, &asker).await
            }
        };
        match answer {
            Ok(()) => (Begun::Started, way),
            Err(refused) => (Begun::Refused(refused), None),
        }
    }

    /// One asking to start `machine`, begun by a look: made, its
    /// end told the node's log and kept as a line of the day's file
    /// in `folder`, laid in `asking` so the next may begin, and,
    /// where it ended well, kept in `started` and the machine kept
    /// as stopped no longer. How long it took is a line of the
    /// node's timings: kept here where its provider refused, and by
    /// a watch of the machine begun here where its provider started
    /// it ([`Self::times_start`]).
    pub(super) async fn asks_start(
        self,
        asked: (String, Option<Outside>, By),
        (asking, started): (Acting, Started),
        folder: PathBuf,
    ) {
        let machine = asked.0.clone();
        let (began, now) = self.start_kept(asked, Begun::said, folder).await;
        asking.end(&machine, now);
        if began {
            started.at(now);
        }
    }

    /// One asking to start `machine`, begun by a reading between
    /// two looks: made and kept as a look's is, and laid in `asks`
    /// as it ends, out until its machine is weighed where it ended
    /// well, which it answers.
    pub(super) async fn asks_start_at_need(
        self,
        asked: (String, Option<Outside>, By),
        asks: Asks,
        folder: PathBuf,
    ) -> bool {
        let machine = asked.0.clone();
        let (began, now) = self.start_kept(asked, Begun::said_at_need, folder).await;
        asks.end(&machine, now, began);
        began
    }

    /// Asks a start of `machine` and keeps how it ended: its end
    /// told the node's log as `said` words it and kept as a line of
    /// the day's file in `folder`, and, where it ended well, the
    /// machine kept as stopped no longer, the way to one outside
    /// the book kept for the node's discovery ([`dials::keep`]) and
    /// the wait for its link begun, which its filling follows
    /// ([`Self::fills_started`]).
    /// How long it took is a line of the
    /// node's timings: kept here where its provider refused, and by
    /// a watch of the machine begun here where its provider started
    /// it ([`Self::times_start`]). Answers whether it ended well,
    /// and when its provider answered.
    async fn start_kept(
        &self,
        (machine, outside, by): (String, Option<Outside>, By),
        said: fn(&Begun, &str) -> String,
        folder: PathBuf,
    ) -> (bool, Instant) {
        let mut timed = Timed::asked(self.held_of(&machine).as_ref(), Instant::now());
        let since = Timestamp::now().as_millisecond();
        let (ended, way) = self.starts_dialled(&machine, outside.as_ref(), by).await;
        let (now, second) = (Instant::now(), Timestamp::now().as_second());
        said!("{}", said(&ended, &machine));
        match &ended {
            Begun::Started => {
                timed.provider(now);
                let watch = (self.clone()).times_start(machine.clone(), timed, timed::HEARD_EVERY);
                tokio::spawn(watch);
            }
            Begun::Refused(_) => {
                timed.provider(now);
                let at = Timestamp::now();
                let line = timed.record((&machine, &self.machine), Some(timed::PROVIDER), at);
                self.keeps_timed(line).await;
            }
            Begun::NotOurs(_) => {}
        }
        let at = Timestamp::now().to_string();
        let line = serde_json::json!({
            "at": at,
            "machine": self.machine,
            "word": ARMED,
            "start": machine,
            "ended": ended,
        });
        let began = ended == Begun::Started;
        if began {
            let fills = (self.clone()).fills_started(machine.clone(), since, folder.clone());
            tokio::spawn(fills);
        }
        let kept = tokio::task::spawn_blocking(move || {
            let dialled = way.map_or(Ok(()), |way| dials::keep(&folder, &machine, &way, second));
            let forgot = if began {
                forget_stopped(&folder, &[machine]).map(|_| ())
            } else {
                Ok(())
            };
            (keep_as(&folder, &at, &line), dialled.and(forgot))
        })
        .await;
        match kept {
            Ok((Ok(true), Ok(()))) => {}
            Ok((Ok(false), _)) => {
                said!("how its asking to start a machine ended isn't kept: its day's file is full");
            }
            Ok((Err(error), _) | (_, Err(error))) => {
                said!("how its asking to start a machine ended isn't kept whole: {error}");
            }
            Err(error) => said!("how its asking to start a machine ended isn't kept: {error}"),
        }
        (began, now)
    }
}
