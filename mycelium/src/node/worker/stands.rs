//! A worker's session standing through its program's start-again. A
//! hold outlives the program it runs and starts it again in place: the
//! new program is the same session, on a new connection. Were its
//! presence and its leases let go as the old connection closed, every
//! peer would read the session as gone and its files as free until it
//! came back. So where the closing connection's process ran in a hold
//! this node still keeps, what it held stands: until a process in that
//! hold presents, when the same session takes it over as it stands and
//! another ends it, or until the hold ends or parks, since a parked
//! hold runs no program to start again. No timer lets it go, and a
//! session in no hold is let go as its connection closes. Nor does
//! one stand whose hold was asked to end, which starts nothing again,
//! nor one this node's carries say was carried from here, whose hold
//! lives on to keep its window ([`Present::goes_carried`]).
//!
//! A park is no end where the session said so: one whose last word
//! was that it parked is there to be woken, so its presence is kept
//! while its hold stays parked, its leases let go, and it stands as
//! one whose connection closed until the program its hold wakes
//! takes it over or the hold ends ([`Present::keeps`]). The node
//! marks which it kept beside the hold, so a node started after it
//! takes the presence up again ([`Holdings::take_up_kept`]).
//!
//! A program below a hold decides how often it connects, presents and
//! hangs up, so what the log says of a presence that stands, and of
//! one let go as another session presents, is each said once a minute
//! a node, the rest by their count ([`Holdings::say_paced`]). One let
//! go as its hold ends or parks is said each time.
//!
//! How a session stands is also what a worker asks by its id
//! ([`asked`]): the node's own answer, through this socket.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;

use super::super::Shared;
use super::unsaid::{Became, Closed};
use super::watch::Leaving;
use super::{Holdings, Present, Processes, Reply, Said, reads};
use crate::store::{Reading, Store};

/// The wake files of the holds kept in `held` whose holders run and
/// which no end was asked of, as each names its hold to a presence
/// ([`super::own::wake_of`]), from one reading of the folder: first
/// those that aren't parked, which may start a program again, then
/// those that are, which start one again only once they are woken.
/// One reading serves a whole look, however many presences stand,
/// since a room may hold as many parked sessions as it has holds.
pub(super) fn wakes(held: &Path) -> (HashSet<String>, HashSet<String>) {
    let (mut living, mut parked) = (HashSet::new(), HashSet::new());
    for one in crate::hold::held(held) {
        if ending(held, &one) {
            continue;
        }
        let Some(wake) = crate::hold::wake(held, &one.id).to_str().map(str::to_owned) else {
            continue;
        };
        if one.parked {
            parked.insert(wake);
        } else {
            living.insert(wake);
        }
    }
    (living, parked)
}

/// The file, beside the hold `wake` wakes, that names the session
/// whose presence the node keeps while that hold is parked: the
/// node's own word, in a folder of its own, of which presence it
/// kept, so one that starts after it takes up that one and no other.
pub(super) fn kept_for(wake: &str) -> PathBuf {
    Path::new(wake).with_extension("kept")
}

/// The ids of the sessions parked on this machine, as the node says
/// how each stands ([`crate::node::standing::standing`]): those the
/// harness marked in `parked`, the node's account's folder of them,
/// that a holder may still wake ([`super::unheld::marked`]), and
/// those whose presence this node keeps for a hold in `held`
/// that is parked now, by the mark it made beside that hold. A seat
/// parked through its node marks its park in its own account, where
/// the node's doesn't read, so a room's node stood each closed, as
/// one that quit; what the node kept is its own word of the same
/// park ([`kept_parks`]).
pub(in crate::node) fn parked_here(parked: &Path, held: &Path) -> HashSet<String> {
    let mut ids = super::unheld::marked(parked, held);
    ids.extend(kept_parks(held).into_iter().map(|(id, _)| id));
    ids
}

/// Each session whose presence this node keeps for a hold in `held`
/// that is parked now, by the mark it made beside that hold, with
/// that hold's wake file ([`parked_here`]). The holds are read only
/// where a mark stands among them, so a machine with no such session
/// pays one listing of the folder.
pub(in crate::node) fn kept_parks(held: &Path) -> Vec<(String, PathBuf)> {
    let marked = fs::read_dir(held).is_ok_and(|entries| {
        (entries.filter_map(Result::ok))
            .any(|entry| entry.path().extension().is_some_and(|ext| ext == "kept"))
    });
    if !marked {
        return Vec::new();
    }
    (wakes(held).1.into_iter())
        .filter_map(|wake| {
            let id = crate::hold::read_small(&kept_for(&wake))?.trim().to_owned();
            (!id.is_empty()).then(|| (id, PathBuf::from(wake)))
        })
        .collect()
}

/// Whether the presence `body` is one to keep for the parked hold
/// `wake` wakes: its session's last word was that it parked, not that
/// it ended, and the node named that hold as what wakes it.
pub(super) fn says_parked(body: &Value, wake: &str) -> bool {
    parked(body)
        && body.get("ended").is_none_or(Value::is_null)
        && body.get("wake").and_then(Value::as_str) == Some(wake)
}

/// Whether `other`, a presence of no living process, holds its names
/// against a worker that presents `session`: it says it parked, and
/// is another session's or another machine's. The park of that very
/// session here, its writer ended, is the store's to judge as the
/// worker's presence is put ([`Store::put_own_presence`]). One
/// written in this boot gives way where it names the wake the node
/// says of that worker, and is refused in the store's words
/// otherwise, so a park no mark names, as a node that ended before
/// it marked one leaves, is still its hold's program's to wake,
/// where no node takes it up. One written in an earlier boot is no
/// park, to the store or here: the holds of that boot went with its
/// runtime folder, its marks with them, so no hold is left to wake
/// it, and it bars the session to no worker and holds no name
/// against another session, as an ended one's file holds none
/// (council 000058: its file stands until its session presents, so
/// a quest's next session would be refused its address for good).
/// Where the machine names no boot, or the park none, it is taken
/// as this boot's, as the store takes it. Another machine's lives
/// in every reading, so its half here only says so.
pub(super) fn holds_parked(other: &crate::store::Presence, session: &str) -> bool {
    parked(&other.body)
        && (other.elsewhere.is_some() || (other.session != session && this_boots(&other.body)))
}

/// Whether the presence `body`, one of this machine's, was written
/// in this boot, as far as either says: it was unless the machine
/// and the presence's owner each name a boot and they differ, as
/// the store reads a park.
pub(super) fn this_boots(body: &Value) -> bool {
    wrote(body, crate::store::folders::boot_id().as_deref())
}

/// The same of `boot`, what this machine names its boot where it
/// names one, for a caller that read it before it took a hold a
/// program the machine starts to say it must not run under.
pub(super) fn wrote(body: &Value, boot: Option<&str>) -> bool {
    let began = body.pointer("/owner/bootId").and_then(Value::as_str);
    boot.zip(began).is_none_or(|(boot, began)| boot == began)
}

/// Whether a presence says its session is parked, to be started again
/// for what is sent it.
fn parked(body: &Value) -> bool {
    body.get("state").and_then(Value::as_str) == Some("parked")
}

/// Whether an end was asked of the hold `one` kept in `held`: its
/// mark is written before its program is told, and names that program.
/// The holder leaves a mark that names its run until its record has
/// gone, so the program's hang-up finds one or the other, whichever
/// of the node and the holder takes the program's end first. A mark
/// naming another run was left from it, and says nothing of this one.
/// A holder ended by a signal of its own writes no mark, so what
/// hangs up then stands until the record goes. A parked hold runs no
/// program, so the mark of an end asked of it names none and is
/// empty, as its holder reads it; one naming a run there was left
/// from before the park.
fn ending(held: &Path, one: &crate::hold::Held) -> bool {
    crate::hold::read_small(&crate::hold::ending(held, &one.id)).is_some_and(|said| {
        let said = said.trim();
        if one.parked {
            said.is_empty()
        } else {
            said.parse() == Ok(one.pid)
        }
    })
}

/// Writes at `mark` that the node keeps the presence of `session`: a
/// plain file, its owner's alone whatever the node's mask, never
/// written through a link and never waited on where a pipe stands in
/// its place, as the node's other words beside a hold are
/// ([`crate::hold::say_fenced`]). It is made anew each time, and
/// only where nothing stands, a link that leads nowhere included:
/// whatever stood in its place is taken away first and never opened,
/// be it a link, a pipe, an empty folder or a file another name
/// reaches too, as a held program that shares the node's account
/// could leave one, so none of them costs the session its presence.
/// This answers whether anything stood there. Where it can't be
/// taken away, as a folder that holds something, or the mark can't
/// be made after, as where another was laid there meanwhile, nothing
/// is kept by it.
fn mark_kept(mark: &Path, session: &str) -> std::io::Result<bool> {
    use rustix::fs::{Mode, OFlags};
    use std::io::Write as _;
    let stood = match fs::remove_file(mark) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(_) => fs::remove_dir(mark).map(|()| true)?,
    };
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
    let made = rustix::fs::open(mark, flags, Mode::RUSR | Mode::WUSR)?;
    let written = fs::File::from(made).write_all(session.as_bytes());
    if written.is_err() {
        let _ = fs::remove_file(mark);
    }
    written.map(|()| stood)
}

/// Whether `reading` read every presence file there was: it came up
/// short of none, and read none still there as no presence
/// ([`Reading::left_out`]). Only such a reading says that a session
/// it doesn't hold has no presence here.
pub(super) fn read_all(reading: &Reading) -> bool {
    reading.whole && !reading.left_out
}

/// Takes away the mark that the node keeps the presence of `session`
/// for the hold `wake` wakes, where it names that session; nothing
/// where its process runs in no hold.
pub(super) fn unmark(wake: Option<&str>, session: &str) {
    let Some(mark) = wake.map(kept_for) else {
        return;
    };
    if crate::hold::read_small(&mark).is_some_and(|said| said.trim() == session) {
        let _ = fs::remove_file(mark);
    }
}

/// When the log last said each kind of [`Paced`] line but a finding
/// held back, which its hold paces.
#[derive(Default)]
pub(super) struct Paces {
    stood: super::watch::Left,
    presented: super::watch::Left,
    refused: super::watch::Left,
    carried: super::watch::Left,
}

/// What a program below a hold can have the node's log say as often
/// as it connects, each said at a pace of its own, so a minute of one
/// hides none of the other.
#[derive(Clone, Copy)]
pub(super) enum Paced {
    /// A presence stands as its connection closes.
    Stood,
    /// One is let go as its connection closes in a hold that lives,
    /// its session carried from here.
    Carried,
    /// One that stood is let go as another session presents in its
    /// hold.
    Presented,
    /// One kept for a parked hold couldn't be said as this node's own.
    Refused,
    /// A finding of one that stood is held back by its hold's pace.
    HeldBack,
}

impl Paced {
    /// When the log last said one of this kind, of those `held` keeps.
    const fn pace(self, held: &mut super::Held) -> &mut super::watch::Left {
        match self {
            Self::Stood => &mut held.stands_said.stood,
            Self::Carried => &mut held.stands_said.carried,
            Self::Presented => &mut held.stands_said.presented,
            Self::Refused => &mut held.stands_said.refused,
            Self::HeldBack => &mut held.told.said,
        }
    }

    /// What the log's count says so many more of them did.
    const fn many(self) -> &'static str {
        match self {
            Self::Stood => "of this node's workers' presences stood past their connections' close",
            Self::Carried => {
                "of this node's workers' presences were let go as their connections closed, \
                 their sessions carried from here"
            }
            Self::Presented => {
                "of this node's workers' presences that stood were let go as another \
                 session presented in their hold"
            }
            Self::Refused => "of the presences this node kept for parked holds weren't taken up",
            Self::HeldBack => {
                "of the findings of seats not said again were held back by their holds' pace"
            }
        }
    }
}

impl Holdings {
    /// Says `line` in the log, at the pace of its kind: once a minute
    /// a node, whatever the sessions, and those that went unsaid by
    /// their count and `last`, which names the last of them, once
    /// that minute is over, as a watch that left is said
    /// ([`super::watch::Left`]).
    pub(super) fn say_paced(&self, kind: Paced, last: &str, line: &str) {
        let now = tokio::time::Instant::now();
        let leaving = kind.pace(&mut self.lock()).says(now, last);
        let many = kind.many();
        match leaving {
            Leaving::Said => said!("{line}"),
            Leaving::Later(over) => {
                let holdings = self.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(over).await;
                    let now = tokio::time::Instant::now();
                    let unsaid = kind.pace(&mut holdings.lock()).over(now);
                    if let Some((unsaid, last)) = unsaid {
                        said!("{unsaid} more {many} in the minute now over, the last of {last}");
                    }
                });
            }
            Leaving::Counted => {}
        }
    }

    /// Lets go each session that stands whose hold has ended or
    /// parked, as what is held here changes and each minute after,
    /// since a holder that ended without letting its hold go says
    /// nothing. The marks of what was kept are read each time, so a
    /// node started again takes up what the one before kept; past
    /// them nothing is read where none stands, and a held folder
    /// that can't be read ends nothing, since every hold would read
    /// as gone. And tells what a pace held back of a seat not said
    /// again ([`Self::tell_held_back`]), whether or not any stands.
    pub(in crate::node) fn let_go_ended<S: Store>(&self, shared: &Shared<S>) {
        self.take_up_kept(shared, None);
        self.tell_held_back(shared);
        self.settle_ends(shared);
        let standing: Vec<(u64, i32, Option<String>)> = (self.lock().connections.iter())
            .filter(|(_, connection)| connection.stands)
            .map(|(id, connection)| (*id, connection.pid, connection.wake.clone()))
            .collect();
        if standing.is_empty() || !crate::hold::can_be_read(&shared.held) {
            return;
        }
        let (living, parked) = wakes(&shared.held);
        let (mut read, mut away) = (None, None);
        for (id, pid, wake) in standing {
            let stood = Present {
                shared,
                holdings: self,
                id,
                pid,
                started: None,
            };
            if wake.as_ref().is_some_and(|wake| living.contains(wake)) {
                // One nothing said again is told once its wait is
                // over, and stands as it did, unless it was carried.
                if !stood.goes_carried(&mut away) {
                    stood.tell(&Became::Unsaid, &mut read);
                }
                continue;
            }
            if stood.keeps(wake.as_deref(), &parked, &mut read) {
                continue;
            }
            // One whose hold parked with no word of a park is told
            // before it goes, by what its presence last said.
            if wake.as_ref().is_some_and(|wake| parked.contains(wake)) {
                stood.tell(&Became::Parked, &mut read);
            }
            if let Some(session) = stood.let_go() {
                // A hold ends once, so each is said.
                super::went::say(&session, &shared.held, wake.as_deref(), &parked);
            }
        }
    }

    /// Stands a connection for each presence this node's account kept
    /// for a parked hold ([`Present::keeps`]) that no connection here
    /// holds, as after the node started again: for the hold `wake`
    /// wakes alone, or for every hold. The presence is said again as
    /// this process's own, so it is this node's to let go, and stands
    /// as one whose connection closed: the program its hold wakes takes
    /// it over, and it goes when the hold ends. It is taken up by the
    /// mark alone, the node's own word of which presence it kept for
    /// which hold: a park that names the hold's wake with no mark
    /// beside the hold is another's, and stands. A mark whose presence
    /// says otherwise, or was written in an earlier boot, where the
    /// folder of holds outlived the machine's start, so is no park
    /// and holds no name ([`holds_parked`]; council 000059), or is
    /// gone from a reading of every presence
    /// file there was ([`read_all`]), or is refused as another's for
    /// good, is taken away; one whose presence can't be read yet, or
    /// can't be said yet, as while the node that kept it is still
    /// ending, is left for the next look, and said at a pace with the
    /// clause the store refused it by. The presences are read once,
    /// however many marks there are, and only where a mark asks it:
    /// each mark names a session no connection holds, and one said
    /// again here is held from then.
    fn take_up_kept<S: Store>(&self, shared: &Shared<S>, wake: Option<&str>) {
        let mut read: Option<Arc<Reading>> = None;
        let marks: Vec<PathBuf> = match wake {
            Some(wake) => vec![kept_for(wake)],
            None => fs::read_dir(&shared.held)
                .map(|held| held.filter_map(Result::ok).map(|one| one.path()).collect())
                .unwrap_or_default(),
        };
        for mark in marks {
            if mark.extension().is_none_or(|kind| kind != "kept") {
                continue;
            }
            let Some(session) = crate::hold::read_small(&mark) else {
                continue;
            };
            let session = session.trim();
            let held = (self.lock().connections.values())
                .any(|one| (one.holding.as_ref()).is_some_and(|its| its.session == session));
            let Some(wake) = mark.with_extension("wake").to_str().map(str::to_owned) else {
                continue;
            };
            if held {
                continue;
            }
            let reading = read.get_or_insert_with(|| shared.store.reading());
            let found = (reading.presences.iter())
                .find(|one| one.elsewhere.is_none() && one.session == session);
            let kept = found
                .filter(|one| says_parked(&one.body, &wake) && this_boots(&one.body))
                .and_then(|one| Some((super::holding::judged(&one.body).ok()?.0, one)));
            let Some((holding, kept)) = kept else {
                if found.is_some() || read_all(reading) {
                    let _ = fs::remove_file(&mark);
                    let why = if found.is_some() {
                        "its presence is none to keep for that hold"
                    } else {
                        "it has no presence here"
                    };
                    said!(
                        "the mark by which this node kept {session:?} for a parked hold is \
                         taken away: {why}"
                    );
                }
                continue;
            };
            // A node from before that word kept it without.
            let body = super::by_node(Value::clone(&kept.body));
            if let Err(error) = shared.store.put_own_presence(session, &body) {
                let line = format!(
                    "the presence this node kept of {session} for its parked hold isn't \
                     taken up: {error}"
                );
                // Only a writer still ending passes with time; any
                // other verdict that it is another's stands for good.
                let ending = error
                    .to_string()
                    .ends_with(crate::store::PARKS_WRITER_NOT_ENDED);
                if crate::store::anothers(&error) && !ending {
                    let _ = fs::remove_file(&mark);
                    said!("{line}; the node keeps it for that hold no more");
                } else {
                    self.say_paced(Paced::Refused, session, &line);
                }
                continue;
            }
            let id = self.open((0, None));
            if let Some(connection) = self.lock().connections.get_mut(&id) {
                connection.holding = Some(holding);
                connection.wake = Some(wake);
                connection.stands = true;
            }
            said!(
                "a worker's presence of {session}, kept while the hold it ran in is parked, \
                 stands again as this node starts"
            );
        }
    }
}

impl<S: Store> Present<'_, S> {
    /// The wake file of the hold this connection's process runs in, if
    /// it runs in one ([`super::own::wake_of`]), and none where the
    /// process now holding its number can't be told to be the one
    /// that connected: it started at another time, or the node read
    /// no start as it connected: the process had gone already, or
    /// the node's own read failed, which its log then says. A
    /// process that took the number since is no end of this
    /// connection, so the hold it runs in is none of the connection's
    /// to stand for, take over or end. Where the machine doesn't tell
    /// when a process began, as on a Mac, the number is all there is,
    /// and is taken at its word.
    pub(super) fn hold(&self) -> Option<String> {
        let shared = self.shared;
        let wake = super::own::wake_of(&shared.held, self.pid, &shared.processes)?;
        if !matches!(shared.processes.kernel(), Processes::Folder(_)) {
            return Some(wake);
        }
        let now = super::super::started_at(Some(self.pid), &shared.processes);
        (self.started.is_some() && now == self.started).then_some(wake)
    }

    /// Lets go what this connection holds, its leases before its
    /// presence, and closes it; the session it held, if any.
    pub(super) fn let_go(&self) -> Option<String> {
        if let Some(holding) = self.holdings.of(self.id) {
            self.unlease(&holding.session);
        }
        let wake = (self.holdings.lock().connections.get(&self.id))
            .and_then(|connection| connection.wake.clone());
        let holding = self.holdings.close(self.id)?;
        if let Err(error) = self.shared.store.remove_own_presence(&holding.session) {
            said!(
                "a worker's presence of {} couldn't be let go: {error}",
                holding.session
            );
        }
        unmark(wake.as_deref(), &holding.session);
        Some(holding.session)
    }

    /// Lets go what this connection holds where the hold it ran in
    /// lives and this node's carries say its session's end here is a
    /// carry ([`Shared::carried_past_close`]), read once a look into
    /// `away`; whether it did. A pi its holder runs itself hands its
    /// window to the join of its carried session and leaves by a
    /// park woken at once, so its hold lives on running no session,
    /// and the presence that stood for it refused the living word of
    /// the machine the session went to. A seat whose program starts
    /// again in place while its carry is in flight goes so too, and
    /// is present again as it presents. What it gives: a carried
    /// session is read where it runs.
    fn goes_carried(&self, away: &mut Option<HashSet<String>>) -> bool {
        let Some(session) = self.holdings.of(self.id).map(|holding| holding.session) else {
            return false;
        };
        let away = away.get_or_insert_with(|| self.shared.carried_past_close());
        if !away.contains(&session) {
            return false;
        }
        self.let_go();
        let line = format!(
            "a worker's presence of {session} is let go as its connection closes, though \
             the hold it ran in lives: this node's carries say it was carried from here"
        );
        self.holdings.say_paced(Paced::Carried, &session, &line);
        true
    }

    /// Whether what this connection holds is kept though the hold
    /// `wake` wakes starts no program: that hold is parked, and the
    /// session's last word was that it parked, so it is there to be
    /// woken and every peer reads it so, where letting it go read as
    /// a session ended. Its leases go, since nothing of it runs; the
    /// presence stands as one whose connection closed, until the
    /// program its hold wakes takes it over or the hold ends. It is
    /// kept only once the node's own mark of it is written, which a
    /// node started after this one takes it up by, and is said once.
    /// `parked` is the parked holds of this look ([`wakes`]), and
    /// `read` the presences the store holds, read once a look and only
    /// where a parked hold asks it. A reading that holds no presence
    /// of the session and didn't read every file there was says
    /// nothing of its last word, so it stands as it is, its leases
    /// with it, for the next look to judge: a reading that came up
    /// short ends nothing, as a look that can't read what is held
    /// doesn't.
    fn keeps(
        &self,
        wake: Option<&str>,
        parked: &HashSet<String>,
        read: &mut Option<Arc<Reading>>,
    ) -> bool {
        let Some(wake) = wake.filter(|wake| parked.contains(*wake)) else {
            return false;
        };
        let Some(session) = self.holdings.of(self.id).map(|holding| holding.session) else {
            return false;
        };
        let reading = read.get_or_insert_with(|| self.shared.store.reading());
        let own = (reading.presences.iter())
            .find(|one| one.elsewhere.is_none() && one.session == session);
        let Some(own) = own else {
            let unread = !read_all(reading);
            if unread {
                self.stand();
            }
            return unread;
        };
        if !says_parked(&own.body, wake) {
            return false;
        }
        let mark = kept_for(wake);
        if crate::hold::read_small(&mark).is_none_or(|said| said.trim() != session) {
            let at = mark.display();
            let marked = tokio::time::Instant::now();
            match mark_kept(&mark, &session) {
                Err(error) => {
                    said!(
                        "a worker's presence of {session} isn't kept for its parked hold: \
                         its mark at {at} can't be made: {error}"
                    );
                    return false;
                }
                Ok(true) => {
                    said!(
                        "what stood at {at}, where this node marks the presence it keeps of \
                         {session}, is taken away for the mark made anew"
                    );
                }
                Ok(false) => {}
            }
            said!(
                "a worker's presence of {session} is kept past its connection's close: the \
                 hold it ran in is parked, and wakes it"
            );
            // How it stands moves with the mark, and no session changes
            // as it is made, so those watching are told here.
            self.shared.said.sessions_moved();
            // A seat that parked with a line owed it is woken now.
            self.shared.rouse_parked(&session, marked);
        }
        self.unlease(&session);
        self.stand();
        // A parked hold starts nothing, so nothing is waited on.
        self.rests();
        true
    }

    /// Has what this connection holds stand, as one whose connection
    /// closed.
    fn stand(&self) {
        if let Some(connection) = self.holdings.lock().connections.get_mut(&self.id) {
            connection.stands = true;
        }
    }

    /// What becomes of what this connection holds as it closes: it
    /// stands where the hold its process ran in, as its last presence
    /// was told, still lives, neither parked nor asked to end, and is
    /// let go otherwise. The hold is the
    /// one found while the process ran, since a process that has ended
    /// is in none. And it stands only where no other connection from
    /// that hold holds a session still: a program its hold's session
    /// started, present as a session of its own, is no program the
    /// hold starts again, so beside a living one it is let go.
    pub(super) fn leave(&self) {
        let held_in = {
            let held = self.holdings.lock();
            let wake = (held.connections.get(&self.id))
                .filter(|connection| connection.holding.is_some())
                .and_then(|connection| connection.wake.clone());
            let beside = held.connections.iter().any(|(id, other)| {
                *id != self.id && !other.stands && other.holding.is_some() && other.wake == wake
            });
            wake.filter(|_| !beside)
        };
        let (living, parked) = (held_in.as_ref())
            .map(|_| wakes(&self.shared.held))
            .unwrap_or_default();
        let lives = (held_in.as_ref()).is_some_and(|wake| living.contains(wake));
        if lives && self.goes_carried(&mut None) {
            return;
        }
        let stood = (held_in.clone())
            .filter(|wake| living.contains(wake))
            .and_then(|_| {
                let mut held = self.holdings.lock();
                let connection = held.connections.get_mut(&self.id)?;
                let session = connection.holding.as_ref()?.session.clone();
                connection.stands = true;
                connection.closed = Some(Closed::now());
                Some(session)
            });
        let Some(session) = stood else {
            self.ends_as_said("its connection closed, and its presence stands for no hold");
            // A hold found parked already, its holder's word of the
            // park here before the hang-up, is a close seen all the
            // same: one kept for it is waited on once woken, and one
            // that said no park is told of as it goes.
            let parks = (held_in.as_ref()).is_some_and(|wake| parked.contains(wake));
            if parks {
                self.closes();
            }
            if !self.keeps(held_in.as_deref(), &parked, &mut None) {
                if parks {
                    self.tell(&Became::Parked, &mut None);
                }
                self.let_go();
            }
            return;
        };
        let line = format!(
            "a worker's presence of {session} stands past its connection's close, while \
             the hold it ran in lives"
        );
        self.holdings.say_paced(Paced::Stood, &session, &line);
    }

    /// Settles what stands for the hold `wake` names, as this
    /// connection, whose process runs in it, presents `session`. One
    /// that stands as `session` is taken over as it stands, its leases
    /// with it, where this connection holds nothing yet, so the
    /// presence is judged as one said again and the leases read as
    /// they did until the session says its own. Any other has ended,
    /// since the hold's program is another session now, and is let go.
    /// What stands for another hold is left. One kept for a parked
    /// hold keeps its mark as it is taken over: the mark is spent only
    /// once the presence the woken program says is kept, or its hold
    /// of the session ends ([`unmark`]), so a node started before
    /// either still takes the park up by it.
    pub(super) fn take_over(&self, wake: Option<&str>, session: &str) {
        if let Some(wake) = wake {
            self.holdings.take_up_kept(self.shared, Some(wake));
        }
        let ended = {
            let mut held = self.holdings.lock();
            let connections = &mut held.connections;
            if let Some(ours) = connections.get_mut(&self.id) {
                ours.wake = wake.map(str::to_owned);
            }
            let free = (connections.get(&self.id)).is_some_and(|ours| ours.holding.is_none());
            let stood: Vec<(u64, i32, bool)> = (connections.iter())
                .filter(|(_, other)| {
                    other.stands && wake.is_some() && other.wake.as_deref() == wake
                })
                .map(|(id, other)| {
                    let same = (other.holding.as_ref()).is_some_and(|its| its.session == session);
                    (*id, other.pid, same)
                })
                .collect();
            let mut ended = Vec::new();
            for (id, pid, same) in stood {
                if !(same && free) {
                    ended.push((id, pid, same));
                } else if let Some(was) = connections.remove(&id)
                    && let Some(ours) = connections.get_mut(&self.id)
                {
                    ours.holding = was.holding;
                    ours.leased = was.leased;
                }
            }
            ended
        };
        for (id, pid, same) in ended {
            let stood = Present {
                shared: self.shared,
                holdings: self.holdings,
                id,
                pid,
                started: None,
            };
            // The start made again came up as another session: whoever
            // leads the one that stood is told before it goes.
            if !same {
                stood.ends_as_said("another session presents in the hold it ran in");
                stood.tell(&Became::Another(session), &mut None);
            }
            if let Some(was) = stood.let_go() {
                let line = format!(
                    "a worker's presence of {was}, which stood since its connection closed, \
                     is let go: {session} presents in the hold it ran in"
                );
                let last = format!("{was} as {session} presented");
                self.holdings.say_paced(Paced::Presented, &last, &line);
            }
        }
    }
}

/// How each session of `asked` stands on this machine, as the node's
/// own socket answers it ([`Shared::stands`]), to any process the
/// worker socket admits, in a hold or in none: what purges the trees
/// cut for a room's sessions runs in no hold. It says which of five
/// ways an id its asker names stands, and nothing a presence holds.
/// The log says that it was asked, never of which sessions nor of
/// how many: a line is left unsaid for a minute by its whole text
/// ([`reads::told`]), and whoever asks picks the count, so a line
/// that said it was written at every ask of another count.
pub(super) fn asked<S: Store>(shared: &Shared<S>, asked: &[String]) -> Reply {
    let stands = shared.stands(asked)?;
    reads::told("the worker's account asked how sessions stand here".to_owned());
    Ok(Said::Stands(stands))
}

/// Answers a connection whose first ask is how `asked` stand
/// ([`asked`]). One that hung up already hears nothing.
pub(super) async fn tell<S: Store>(
    shared: &Shared<S>,
    asked: &[String],
    mut writing: tokio::net::unix::OwnedWriteHalf,
) {
    let _ = super::write(&mut writing, &self::asked(shared, asked)).await;
}
