//! Each source followed on a thread of its own, its answers handed to the
//! daemon's one loop, which holds every record (inputs.rs): the node's
//! watches, the to-do daemon's, the files heard as they land, and what
//! the shell says over the daemon's own socket. A daemon's watch is
//! followed as every daemon of the shell follows one (daemon-serve's
//! `watch`).
//!
//! Long because over half of it is its tests, each source's run of
//! answers played through to the loop; the sources themselves are about
//! 400 lines, and change together when the loop's inputs do.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Instant;

use daemon_serve::watch::{Held, Stood as Stands};
pub use daemon_serve::watch::{follow, follow_asking, follow_standing};
use serde_json::Value;

use crate::address::capitals;
use crate::answered;
use crate::arrangement::{self, Arrangement, Still};
use crate::carried::{Carried, Said};
use crate::clock;
use crate::file::{self, Files};
use crate::floor::{Floor, Lift, Moved, Whose};
use crate::inboxes::{self, Inboxes};
use crate::inputs::Inputs;
use crate::joels::JoelCan;
use crate::kept_places::KeptPlaces;
use crate::landed;
use crate::pained;
use crate::seen::Seen;
use crate::session::{self, Session};
use crate::shut;
use crate::starts_stopped::Stood;
use crate::talks::Talk;
use crate::turns::{self, Weighing};
use crate::wants;
use crate::withdrawn;

/// Something a source said.
#[derive(Debug)]
pub enum Heard {
    /// An answer to the node's watch of its sessions.
    Sessions(Value),
    /// How the node's watch of its sessions stands: away as the node
    /// hangs up or can't be reached, answering as it next answers.
    SessionsStand(Stands),
    /// An answer to the node's watch of the machine's queue's jobs.
    Jobs(Value),
    /// An answer to the node's watch of what the realm's sessions landed.
    Landings(Value),
    /// An answer to the node's watch of the realm's quests.
    Quests(Value),
    /// An answer to the node's watch of the talks Joel had with sessions.
    Talks(Value),
    /// An answer to the node's watch of its teams, each orchestration's.
    Teams(Value),
    /// An answer to the node's watch of the mycelium's networks.
    Networks(Value),
    /// An answer to the node's watch of the carries it ordered.
    Carries(Value),
    /// How the node's watch of its carries stands, as `SessionsStand`
    /// says of its sessions'.
    CarriesStand(Stands),
    /// Something of the node's machines or of the agents' holds, which
    /// the mycelium's places read, and of which the old rows read only
    /// what each machine is called (measured.rs).
    Measured(crate::measured::Told),
    /// An answer to the to-do daemon's watch of its to-dos.
    ToDos(Value),
    /// An answer to the windows daemon's watch of its windows.
    Windows(Value),
    /// An answer to the windows daemon's watch of its workspaces.
    Workspaces(Value),
    /// An answer to the windows daemon's watch of its Screens rows.
    Screens(Value),
    /// Files that landed or went.
    Files(Vec<PathBuf>),
    /// Whether the shell says the screen is shared.
    Sharing(bool),
    /// Joel puts off the last boot's sessions, as the shell says.
    PutOff,
    /// Joel forgets one of the sessions to reopen, by pi's id for it.
    Forget(String),
    /// A window here on a session another machine runs shut under it,
    /// by its address, at this moment in milliseconds, as the shell says.
    JoinShut(String, i64),
    /// A window here joined a session another machine runs, by its
    /// address, as the shell says.
    Joined(String),
    /// Joel reads these landings, by their keys, at this moment in
    /// milliseconds, as the shell says and no other program (read.rs).
    Read(Vec<String>, i64),
    /// Joel opened a session's drawer, by its address, at this moment in
    /// milliseconds, as the shell says, so he's read what it answered.
    Opened(String, i64),
    /// Where the windows of sessions moving onto pi's host sat, all of
    /// them, as the shell says each time one's kept or let go.
    KeepPlaces(KeptPlaces),
    /// The line kept of Joel's words on a landing sent as a talk, which
    /// the landing says how it went of (feedback.rs).
    FedBack(Value),
    /// The talks waiting in each session's inbox, all of them, as one
    /// lands or is taken (inboxes.rs).
    Inboxes(HashMap<String, Vec<Talk>>),
    /// Joel's Not Now on the want known so (wants.rs's `known`), which
    /// sums so (its `sum`), at this moment in milliseconds, and what it
    /// means: put off for an hour, saved for later, or brought back.
    PutOffWant(String, String, u128, wants::NotNow),
    /// Joel answered what the session at this address asks while it is
    /// unheard, or while the node wouldn't hand its session the answer
    /// (unreached.rs), with this answer, at this moment in
    /// milliseconds: kept until that session says the ask again
    /// (wants/kept.rs).
    KeptAnswer(String, Value, i64),
    /// How handing the node an answer kept for the session at this
    /// address went (wants/kept.rs's `Gave`).
    WantGiven(String, wants::kept::Gave),
    /// Joel cleared answers of his that reached nobody, having read
    /// them, as the shell says and no other program: they are gone
    /// from their file already (wants/kept/ungiven.rs), so the records
    /// are made again without them.
    UngivenRead,
    /// The node took Joel's answer, steered to the session heard at
    /// this address, to the want named so (unreached.rs), so that
    /// want's leaving is said as answered (wants/kept/left.rs), and
    /// the talk that answer named, where its shell named one, so the
    /// keep reads what its session says of it (wants/kept/turned.rs),
    /// and the answer itself, which is kept nowhere else, for the
    /// record of one that session then turns back.
    WantTaken(String, String, Option<String>, Value),
    /// One of the three above, heard of what a rehearsal asks and not
    /// of what he is asked (wants/rehearsed.rs): a hand's answer kept,
    /// how handing one went, or that the node took one, each taken by
    /// the keep of rehearsals' asks in that keep's turn.
    Rehearsed(Box<Heard>),
    /// The starts kept moved, one asked, ended or told, each kept on disk
    /// before its ask was answered (starts.rs's Keeping), so their
    /// records are made again.
    StartsMoved,
    /// How agents' starts stand, as the node says (`starts_stopped.rs`).
    Starts(Stood),
    /// The node stopped saying how they stand: what it last said is no
    /// reading of now.
    StartsUnheard,
    /// Joel asked something of the daemon that it passes to the node, a
    /// line told, a want answered or a row's act, which moves nothing here
    /// until the node says what came of it.
    Asked,
    /// A watch began on what the mycelium's places make, or was asked
    /// again of it, each named (watching.rs's `follow`): his stepping in
    /// to a place, weighed as an ask of his. Told apart from one, since
    /// on the laptop at rest some thirty a minute were heard with the
    /// launcher shut, each lifting the floor, and nothing said which
    /// watch asked (journal, 2026-12-17).
    Stepped(Vec<String>),
    /// A watch told at a pace was asked again with none, as the shell
    /// asks its own as the launcher opens: weighed as an ask of his.
    Unpaced,
}

/// Where the files the rows are made from are kept.
#[derive(Clone, Debug)]
pub struct Paths {
    /// Spend-watch's collection.
    pub spend: PathBuf,
    /// Spend-watch's budgets, beside its collection.
    pub budgets: PathBuf,
    /// Spend-watch's status, beside its collection, whose heartbeat
    /// says the watch that wrote the collection still runs.
    pub status: PathBuf,
    /// The harness's list of orchestrators.
    pub orchestrators: PathBuf,
    /// The harness's list of sessions to reopen.
    pub restore: PathBuf,
    /// What Joel said of those, which the daemon alone writes, so it's
    /// read at the start rather than followed.
    pub kept: PathBuf,
    /// What of the landings Joel has read, the daemon's alone too.
    pub landed: PathBuf,
    /// The harness's steer folders, in which each session's inbox keeps
    /// its talks, where the daemon says Joel read an answer.
    pub steer: PathBuf,
    /// The shell's own folders, where the launcher kept what Joel read
    /// before the daemon did, read once while `landed` isn't there, and
    /// where its sessions' windows sat, read once while `arrangement`
    /// isn't there.
    pub shells: PathBuf,
    /// Where each session's window sat, which the daemon writes and
    /// follows, so a hand that writes it is heard.
    pub arrangement: PathBuf,
    /// Where the windows of sessions moving onto pi's host sat, which the
    /// daemon writes and follows too.
    pub kept_places: PathBuf,
    /// update-to-main's answer to its last ask, which says the core it
    /// followed, read again at each switch; none where it isn't given,
    /// when no landing waits on one.
    pub switched: Option<PathBuf>,
    /// The last done ask's core, which the daemon keeps, since a boot
    /// takes the answer away.
    pub carried: PathBuf,
    /// A clone of core's whose history says what that core merged, read
    /// again at each of its fetches.
    pub clone: Option<PathBuf>,
    /// Where pi-packages installs the harness, whose `current` link says
    /// the commit installed, read again as it moves.
    pub harness: Option<PathBuf>,
    /// The integration's record of switches, which says when each core
    /// came, read again as a switch adds to it; none where it isn't
    /// given, when no landing says since when it runs.
    pub switches: Option<PathBuf>,
}

impl Heard {
    /// This, as the loop is told it now: of a rehearsal's ask where
    /// one is being weighed on this thread (rehearsal.rs), so the keep
    /// of his asks never takes a hand's answer for his.
    #[must_use]
    pub fn as_weighed(self) -> Self {
        if crate::rehearsal::on() {
            Self::Rehearsed(Box::new(self))
        } else {
            self
        }
    }

    /// Whether it can move where a session's window sits, which is kept
    /// once they've been still a moment.
    pub fn moves_places(&self) -> bool {
        matches!(
            self,
            Self::Sessions(_) | Self::Windows(_) | Self::Workspaces(_) | Self::Screens(_)
        )
    }

    /// The source it came from, as the minute's line counts it
    /// (turns.rs). Word that no file landed is a watch beginning or
    /// ending (watching.rs's `follow`), told apart from a file. Either
    /// is said to have moved where spend-watch's heartbeat is found gone
    /// silent, or back, as it is taken: reading the files weighs that
    /// too (`read_all`), and the first to weigh it takes the move.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Sessions(_) => "sessions",
            Self::SessionsStand(_) => "sessions-stand",
            Self::Jobs(_) => "jobs",
            Self::Landings(_) => "landings",
            Self::Quests(_) => "quests",
            Self::Talks(_) => "talks",
            Self::Teams(_) => "teams",
            Self::Networks(_) => "networks",
            Self::Carries(_) => "carries",
            Self::CarriesStand(_) => "carries-stand",
            Self::Measured(_) => "measured",
            Self::ToDos(_) => "to-dos",
            Self::Windows(_) => "windows",
            Self::Workspaces(_) => "workspaces",
            Self::Screens(_) => "screens",
            Self::Files(landed) if landed.is_empty() => "watches",
            Self::Files(_) => "files",
            Self::Sharing(_) => "sharing",
            Self::PutOff => "put-off",
            Self::Forget(_) => "forget",
            Self::JoinShut(..) => "join-shut",
            Self::Joined(_) => "joined",
            Self::Read(..) => "read",
            Self::Opened(..) => "opened",
            Self::KeepPlaces(_) => "keep-places",
            Self::FedBack(_) => "fed-back",
            Self::Inboxes(_) => "inboxes",
            Self::PutOffWant(..) => "put-off-want",
            Self::KeptAnswer(..) => "kept-answer",
            Self::WantGiven(..) => "want-given",
            Self::UngivenRead => "ungiven-read",
            Self::WantTaken(..) => "want-taken",
            Self::Rehearsed(_) => "rehearsed",
            Self::StartsMoved => "starts-moved",
            Self::Starts(_) => "starts",
            Self::StartsUnheard => "starts-unheard",
            Self::Asked => "asked",
            Self::Stepped(_) => "stepped",
            Self::Unpaced => "unpaced",
        }
    }

    /// Whose doing it is, for the floor between makings (floor.rs). The
    /// fleet says the node's watches of itself, with nothing Joel did
    /// behind them that this daemon can see. An ask of the daemon's own is
    /// his. The rest may be either's: the windows and his to-dos, a file,
    /// an inbox, and how the starts stand, which the node is asked each
    /// few seconds and once more as he lets them start, and a window on a
    /// session elsewhere shutting under it, which the shell says of a join
    /// that ended by no key of his. An answer of his kept that the node
    /// was never handed is the fleet's: the keep hands it again each few
    /// seconds for as long as its machine is away, and weighed as his,
    /// each miss took the floor away for the makings after it, so the
    /// rows were made at every thing heard all the while (a council,
    /// 2026-12-17). What is heard of a rehearsal's ask is the fleet's:
    /// nothing of it is his doing. Each kind is named, so one added is
    /// weighed here before it builds.
    pub const fn whose(&self) -> Whose {
        match self {
            Self::WantGiven(_, wants::kept::Gave::Missed(_))
            | Self::Rehearsed(_)
            | Self::Sessions(_)
            | Self::SessionsStand(_)
            | Self::Jobs(_)
            | Self::Landings(_)
            | Self::Quests(_)
            | Self::Talks(_)
            | Self::Teams(_)
            | Self::Networks(_)
            | Self::Carries(_)
            | Self::CarriesStand(_)
            | Self::Measured(_) => Whose::Fleets,
            Self::ToDos(_)
            | Self::Windows(_)
            | Self::Workspaces(_)
            | Self::Screens(_)
            | Self::Files(_)
            | Self::Inboxes(_)
            | Self::JoinShut(..)
            | Self::Starts(_)
            | Self::StartsUnheard => Whose::Eithers,
            Self::Sharing(_)
            | Self::PutOff
            | Self::Forget(_)
            | Self::Joined(_)
            | Self::Read(..)
            | Self::Opened(..)
            | Self::KeepPlaces(_)
            | Self::FedBack(_)
            | Self::PutOffWant(..)
            | Self::KeptAnswer(..)
            | Self::WantGiven(..)
            | Self::UngivenRead
            | Self::WantTaken(..)
            | Self::StartsMoved
            | Self::Asked
            | Self::Stepped(_)
            | Self::Unpaced => Whose::His,
        }
    }
}

impl Paths {
    /// The files followed.
    pub fn all(&self) -> Vec<PathBuf> {
        vec![
            self.spend.clone(),
            self.budgets.clone(),
            self.status.clone(),
            self.orchestrators.clone(),
            self.restore.clone(),
            self.arrangement.clone(),
            self.kept_places.clone(),
        ]
        .into_iter()
        .chain(self.switched.clone())
        .chain(self.clone.as_ref().map(|clone| clone.join("FETCH_HEAD")))
        .chain(self.harness.as_ref().map(|harness| harness.join("current")))
        .chain(self.switches.clone())
        .collect()
    }

    /// Whether `path` says what of core or the harness runs, or what that
    /// holds.
    fn says_carried(&self, path: &Path) -> bool {
        self.switched.as_deref() == Some(path)
            || self.switches.as_deref() == Some(path)
            || self
                .clone
                .as_ref()
                .is_some_and(|clone| clone.join("FETCH_HEAD") == path)
            || self
                .harness
                .as_ref()
                .is_some_and(|harness| harness.join("current") == path)
    }
}

/// Follows the talks waiting in each session's inbox under `steer`,
/// handing them all to `to` at the start and again as one lands or is
/// taken.
pub fn follow_inboxes(steer: &Path, to: Sender<Heard>) -> std::io::Result<()> {
    let mut watched = Inboxes::open(steer)?;
    let root = steer.to_owned();
    let _ = to.send(Heard::Inboxes(inboxes::waiting(&root)));
    thread::spawn(move || {
        while watched.heard().is_ok() {
            if to.send(Heard::Inboxes(inboxes::waiting(&root))).is_err() {
                return;
            }
        }
    });
    Ok(())
}

/// Follows the files the rows are made from, handing each that lands to
/// `to`, after handing them all once, as they stand at the start.
pub fn follow_files(paths: &Paths, to: Sender<Heard>) -> std::io::Result<()> {
    let mut files = Files::open(&paths.all())?;
    let _ = to.send(Heard::Files(paths.all()));
    thread::spawn(move || {
        while let Ok(landed) = files.heard() {
            if to.send(Heard::Files(landed)).is_err() {
                return;
            }
        }
    });
    Ok(())
}

impl Inputs {
    /// Keeps the arrangement once the windows have been `still` long
    /// enough at `now`, and asks `still` to be woken for a place closed by
    /// hand let go when due, though nothing moves. Kept places whose write
    /// failed, at the shell's word or here, are tried again soon though
    /// the shell says nothing more, whether or not the windows are still,
    /// as they don't hang on where windows sit.
    /// Says whether what's kept reads otherwise after it, which may move
    /// a row: windows come to rest where they were kept, or a write tried
    /// again that fails as it did, move none, and the rows were made
    /// whole at each all the same. The stillness is waited on after each
    /// answer of the sessions that moved one, and the places are worked
    /// out at its end only where what they're kept from moved
    /// (inputs.rs's `keep_places_moved`).
    fn keep_when_still(&mut self, still: &mut Still, paths: &Paths, now: Instant) -> bool {
        let mut moved = false;
        if still.due(now) {
            let (again, kept) = self.keep_places_moved(&paths.arrangement);
            if let Some(let_go) = again {
                let ms = u64::try_from(clock::now_ms()).unwrap_or(u64::MAX);
                still.again(now + arrangement::again_in(let_go, ms));
            }
            moved = kept;
        }
        if still.retried(now) {
            let was = self.kept_places_unwritten.clone();
            self.keep_kept_places(&paths.kept_places);
            moved |= was != self.kept_places_unwritten;
        }
        if let Some(again) = self.kept_places_again_in() {
            still.retry(now + again);
        }
        moved
    }

    /// Takes what was `said` at `at` into the inputs as `heard_all` does,
    /// saying whether the rows are made now, and if so whether ahead of
    /// the floor (floor.rs): what the fleet says of itself is made at
    /// most once a second, what Joel asks and all that's heard just after
    /// at once, and a window, a file or an inbox that moved at once too.
    /// The loop's own weighing, the floor told of the making it lets
    /// run, here so that it's run as the loop runs it. The loop asks it
    /// of the places (watching.rs's `weighed`), holding the inputs to
    /// be written for it alone. No function here that takes what was heard
    /// into the inputs is open to the binary (this, `heard_all`,
    /// `hear`, `hear_sessions`, `sessions_stand`,
    /// `keep_when_still`), so its loop has that one to call. The
    /// inputs' own fields stay open, so this narrows the road and
    /// proves nothing: no case runs the binary's loop.
    pub(crate) fn weighed(
        &mut self,
        said: Vec<Heard>,
        (still, floor): (&mut Still, &mut Floor),
        paths: &Paths,
        at: (Instant, i64),
    ) -> Option<bool> {
        let (moved, lift) = self.heard_all(said, still, paths, at);
        let before = self.folds_before.take();
        let found = match Moved::of(&self.weighing, moved) {
            // Whether sessions work or listen moves no record told at
            // once and brings none but a fold. Where the tree lays no
            // fold it didn't before they said so, the move is left to
            // the watch's pace as a step is, and no making is let run
            // that would move nothing; where it does, a light making
            // finds the fold and makes the rows, as before.
            Moved::Stands if self.fold_came(before.as_deref(), at.1) => Moved::Doing,
            Moved::Stands => Moved::Paced,
            found => found,
        };
        let made = floor.makes(found, lift, at.0);
        // What the sessions ask, left unkept as they answered lightly,
        // is kept before the making now let run, of whatever kind: it
        // serves what they ask as kept at its own turn, as each did
        // when every turn that moved kept it.
        if made.is_some() && std::mem::take(&mut self.spared.behind) {
            self.keep_wants_read(at.1, paths);
        }
        // Said for the loop, which makes the places for it all the same.
        self.weighing.left = found == Moved::Paced && made.is_none();
        made
    }

    /// Takes everything said at `at` (now, and the wall's milliseconds)
    /// into the inputs, saying whether the rows are to be made again, and
    /// the most any of it lifts of the floor between makings (floor.rs).
    /// What it found is kept for the loop to count (turns.rs): each thing
    /// heard and whether it moved, by which fields a session said did,
    /// which files landed, and what moved with nothing heard of it.
    fn heard_all(
        &mut self,
        said: Vec<Heard>,
        still: &mut Still,
        paths: &Paths,
        at: (Instant, i64),
    ) -> (bool, Lift) {
        let (now, ms) = at;
        // A wait that ended moves nothing by itself: what came due by then
        // is weighed below.
        let mut moved = false;
        let mut lift = Lift::None;
        let mut found = Weighing::default();
        let networks = self.networks_moved;
        self.folds_before = None;
        // Whether the sessions were read whole for any answer of theirs.
        let mut reread = false;
        for one in said {
            let (places, whose, name) = (one.moves_places(), one.whose(), one.name());
            // The node's taking of his answer moves no row, and the
            // keep reads it at the next turn that does.
            let took = matches!(one, Heard::WantTaken(..));
            let (mut theirs, mut lightly) = (false, false);
            match &one {
                Heard::Sessions(answer) => {
                    let fields = turns::differing(&self.sessions, answer);
                    // One that moves no session but by how it does is
                    // taken in with none read again, unless more was
                    // heard since they last were (weighed.rs's `Spared`).
                    let how = crate::weighed::lightly(&fields);
                    // Counted for the places, which read none of how a
                    // session does (arranged_from.rs).
                    self.sessions_moved += u64::from(!how);
                    lightly = how && !self.spared.owed;
                    (theirs, reread) = (true, reread || !lightly);
                    // The folds as laid before sessions say only that
                    // they work or listen, held against those laid
                    // once all is taken (`weighed`).
                    if self.folds_before.is_none() && crate::weighed::stand_alone(&fields) {
                        self.folds_before = Some(self.folds(ms));
                    }
                    found.fields.extend(fields);
                }
                Heard::Files(landed) => {
                    let names = landed.iter().filter_map(|path| path.file_name());
                    let names = names.map(|name| turns::spelt(&name.to_string_lossy()));
                    found.files.extend(names);
                }
                Heard::Stepped(names) => found.stepped.extend(names.iter().cloned()),
                _ => {}
            }
            // A session's answer is stamped by the clock the rides are weighed by.
            let heard = match one {
                Heard::Sessions(answer) => {
                    let (moved, beside) = self.take_sessions(&answer, paths, (ms, lightly));
                    found.beside |= beside;
                    moved
                }
                Heard::SessionsStand(stood) => self.sessions_stand(&stood, ms),
                other => self.hear(other, paths),
            };
            self.spared.owed |= took || heard && !theirs;
            if whose.lifts(heard) > lift {
                (lift, found.lifted) = (whose.lifts(heard), Some(name));
            }
            // Only windows that moved are waited on to be still, or every
            // session said again would make the rows once they were.
            if places && heard {
                still.moved(now);
            }
            moved |= heard;
            found.heard.push((name, heard));
        }
        // A watch that stopped says nothing as it does: its heartbeat
        // going silent is found at each wake, on the wait's own clock,
        // which a sleep stops as it stops the watch.
        let mut came = |by: &'static str, came: bool| {
            found.came.extend(came.then_some(by));
            came
        };
        moved |= came("spend-watch", self.spend_watch.show(&mut self.spend, now));
        // Only what was heard changes what a place is made from: windows
        // gone still and a time come due, weighed below, change none of it.
        // A network that moved changes it and moves no row.
        if moved || self.networks_moved != networks {
            self.stamp(ms);
        }
        moved |= came("still", self.keep_when_still(still, paths, now));
        // The wait's clock stops in a sleep, but the sessions said again
        // on waking weigh the wall's.
        moved |= came("due", self.came_due(ms));
        self.spared.owed |= !found.came.is_empty();
        self.weighing = found;
        if moved {
            // What the sessions ask is kept before the rows are made of
            // it, so a making serves what stands while one is unheard.
            self.keep_wants_unless_spared(reread, ms, paths);
            self.made_on = clock::date_of(ms);
            self.made_at = ms;
        }
        (moved, lift)
    }

    /// Keeps what the sessions ask at `ms`, a turn that moved
    /// (`keep_wants_read`), unless all that moved was the sessions,
    /// lightly (weighed.rs's `lightly`), with none of their answers
    /// read `whole`, nothing owed a whole reading and no ask held
    /// while its session works its way back to it, which is weighed
    /// by whether that session is in a run. Nothing they ask reads
    /// otherwise then, and it is kept before the next making instead
    /// (`weighed`). A time that brings something is said due,
    /// and is kept here. Four things no wait says come as late as
    /// that making: an answer of his the node missed, handed again at
    /// the first keeping a minute on; an answer handed again that the
    /// node says nothing of, let go as turned back; a yes twelve hours
    /// old, let go; and the journal's counts of answers let go.
    fn keep_wants_unless_spared(&mut self, whole: bool, ms: i64, paths: &Paths) {
        let moved = Moved::of(&self.weighing, true);
        let lightly = matches!(moved, Moved::Paced | Moved::Stands);
        // An ask held while its session works its way back to it is
        // weighed by whether that session is in a run (held.rs), so
        // no turn that says it began or ended one is left unkept.
        let held = self.kept_wants.holds_on();
        self.spared.behind = lightly && !whole && !self.spared.owed && !held;
        if !self.spared.behind {
            self.keep_wants_read(ms, paths);
        }
    }

    /// Keeps what the sessions ask at `ms` (`keep_wants`), how each
    /// session took his answers read first from the node's talks,
    /// whole (wants/kept/turned.rs): an answer turned back marks its
    /// ask before any ask is said to leave, and is said once those
    /// that left have, so one to an ask lowered is said as that. An
    /// answer once turned back that the asks heard leave owed again
    /// is let go before it is handed (wants/kept/turned/again.rs).
    /// An answer its session took is weighed last against when that
    /// session's presence was written, the asks that left being gone
    /// by then (`wants/kept/answer_held.rs`).
    ///
    /// What rehearsals ask is kept after it, by the same keeping, with
    /// their keep in his keep's place (`rehearsing`), and only while
    /// anything of a rehearsal's is there to keep.
    fn keep_wants_read(&mut self, ms: i64, paths: &Paths) {
        self.keep_wants_of(ms, paths);
        let sessions = self.sessions.records().map(|(_, one)| Session(one));
        if self.rehearsals.weighs(sessions) {
            self.rehearsing(|inputs| inputs.keep_wants_of(ms, paths));
        }
    }

    /// Runs `keep` as the keeping of what rehearsals ask: their keep
    /// and who asked each stand in the place of his for the call
    /// (wants/rehearsed.rs), and the thread is marked as weighing a
    /// rehearsal (rehearsal.rs), by which the keeping makes their
    /// records, writes their file, lets no saved ask of his go and
    /// says each line in a rehearsal's words.
    fn rehearsing<R>(&mut self, keep: impl FnOnce(&mut Self) -> R) -> R {
        let Self {
            rehearsals,
            kept_wants,
            want_askers,
            ..
        } = self;
        rehearsals.stand_in(kept_wants, want_askers);
        let kept = crate::rehearsal::during(|| keep(self));
        let Self {
            rehearsals,
            kept_wants,
            want_askers,
            ..
        } = self;
        rehearsals.stand_in(kept_wants, want_askers);
        kept
    }

    /// The keeping `keep_wants_read` does, of the keep in hand: his,
    /// or the rehearsals' in their turn.
    fn keep_wants_of(&mut self, ms: i64, paths: &Paths) {
        let talks = self.talks.records().map(|(_, one)| one);
        self.kept_wants.turned_back(talks, ms);
        self.keep_wants(ms, paths);
        let said = self.kept_wants.turned_said();
        let kept = self.kept_wants.turned_kept(ms);
        let read = self
            .kept_wants
            .answers_read(&listed_written(&self.sessions));
        for line in said.into_iter().chain(kept).chain(read) {
            crate::rehearsal::say(&line);
        }
        self.write_kept_wants(paths);
    }

    /// The records the sessions `live` make of what they ask at `now`,
    /// for the keep in hand: what he is asked, a panel's mark judged
    /// by what was kept before this making takes the panel's place
    /// with it (wants/unanswered.rs); or, in the rehearsals' turn,
    /// what rehearsals ask (wants/rehearsed.rs).
    fn asked_to_keep(&self, live: &[Session], now: u128) -> Vec<Value> {
        if crate::rehearsal::on() {
            return wants::rehearsed::records(live, now);
        }
        wants::unanswered::heard(
            wants::records(live, &JoelCan::default(), (&self.put_off, now)),
            self.kept_wants.records(),
        )
    }

    /// Keeps what the sessions ask Joel as they stand at `ms`, the
    /// wall's milliseconds (wants/kept.rs), saying what that ended, and
    /// writes the file where it moved. The records are made as a making
    /// makes them, but for whose an action is, which is none of these:
    /// an action's want is one of its session's items and has no record.
    /// They are made again as the rows are, twice a making, since what
    /// is kept must be written while the inputs are, and each is one
    /// session's ask weighed, a few at most. An address is said to
    /// stand quiet, so words may be due it, only where every session
    /// saying a presence under it runs, in reach, and wants nothing of
    /// anyone: what a session wants that no record is made of (an
    /// action, a secret, its orchestrator's) may be a gate all the
    /// same, and a parked one is not woken by the daemon's word.
    ///
    /// An address heard without its ask is one whose session took the
    /// ask back, or one he answered in its window, and the ask goes at
    /// once. Not so where none of the sessions that stood under the
    /// address as the ask was last made stands under it now, each told
    /// by its key and the run it began in (`run_of`): that session
    /// ended and another began there, or its own harness began again,
    /// and either says the ask again only seconds on (`begun_anew`).
    /// That is said of the address once (`Heard::Anew`),
    /// so its ask stands on his list, said unheard, for as long as one
    /// whose session came back without it, and an answer the node took
    /// for the session that ended is owed again. Who asked is held on
    /// while the address is heard of no live session and its ask is
    /// kept, so a session back in another run is told as begun again
    /// whether its record read ended between or not, and whether it is
    /// heard without the ask or already saying it; and the keep is
    /// told which addresses a session is starting or in a run under
    /// (`listed_turning`), since such a one has yet to reach what it
    /// asked (wants/kept/held.rs). The keep is told who
    /// says a presence under each address too (`begun`), since a yes
    /// kept for reach waits on such a session whenever it begins, the
    /// address having asked at the making before or not.
    fn keep_wants(&mut self, ms: i64, paths: &Paths) {
        let (live, beyond) = self.asking_in_reach(ms);
        let now = u128::try_from(ms).unwrap_or(0);
        let made = self.asked_to_keep(&live, now);
        let turning = listed_turning(&live);
        // Which asks kept he answered, read before any leaves, and only
        // where one is saved for later, which then says how it left.
        let saves = self.put_off.saves();
        let answered = saves.then(|| self.kept_wants.answered_names());
        let mut heard: HashMap<String, wants::kept::Heard> = HashMap::new();
        // The addresses a presence names a kept ask under as held for
        // its session's wake, and whether every such session is parked.
        let mut holding: HashMap<String, bool> = HashMap::new();
        for one in &live {
            let Some(presence) = one.presence() else {
                continue;
            };
            let names = presence.get("heldAsks").and_then(Value::as_array);
            if names.is_some_and(|names| self.kept_wants.holds(one.address(), names)) {
                let parked = one.lives() == session::Lives::Parked;
                let stands = holding.entry(capitals(one.address())).or_insert(parked);
                *stands &= parked;
            }
            let wanting = presence.get("wanting").and_then(Value::as_array);
            let quiet = one.lives() == session::Lives::Running
                && one.reachable()
                && !presence.get("wants").is_some_and(session::is_set)
                && wanting.is_none_or(Vec::is_empty);
            let stands = heard
                .entry(capitals(one.address()))
                .or_insert(wants::kept::Heard::Without);
            if !quiet {
                *stands = wants::kept::Heard::Held;
            }
        }
        // Whether no record of the node's listing, read whole, names an
        // address at all: more than unheard, which a presence gone says.
        let named: Vec<String> = self
            .sessions
            .records()
            .flat_map(|(_, one)| Session(one).addresses().map(capitals))
            .collect();
        let whole = self.answered.sessions;
        let unlisted = |address: &str| whole && !named.iter().any(|one| one == address);
        let (mut saying, mut runs) = listed_saying(&self.sessions);
        let asking: Vec<String> = made
            .iter()
            .filter_map(|record| record["address"].as_str())
            .map(capitals)
            .collect();
        // A session that said it ended took back what its last word
        // names no more, where no session heard says a newer one.
        let heard_now =
            |address: &str| heard.contains_key(address) || asking.iter().any(|one| one == address);
        let began = begun_again(&self.want_askers, &runs, &heard_now);
        let words = last_words(&self.sessions, &heard_now);
        // His answer kept for a session that ended reaches nobody: it
        // is let go first, so an ask its last word takes back goes at
        // this making and not the next.
        let ends = listed_ends(&self.sessions);
        for line in self.kept_wants.ended(whole, &ends, &words, ms) {
            crate::rehearsal::say(&line);
        }
        for (address, word) in words {
            for line in self.kept_wants.taken_back(&address, &word) {
                crate::rehearsal::say(&line);
            }
        }
        let stands = |address: &str| {
            if let Some(parked) = holding.get(address) {
                return wants::kept::Heard::Holding { parked: *parked };
            }
            if began.iter().any(|one| one == address) {
                return wants::kept::Heard::Anew;
            }
            let stands = heard.get(address).filter(|_| !beyond.contains(address));
            stands.copied().unwrap_or(if unlisted(address) {
                wants::kept::Heard::Unlisted
            } else {
                wants::kept::Heard::Unheard
            })
        };
        self.kept_wants.near(&near_listed(&self.sessions));
        self.kept_wants.begun(&saying, ms);
        self.kept_wants.runs(&began, &turning);
        // A line of a row that left unanswered is a pain, said as
        // one entry the machine's count hears (pained.rs).
        let lines = self.kept_wants.heard(&made, stands, ms);
        pained::say(lines, &self.kept_wants.pained());
        // An ask saved for later is let go once none made or kept is
        // it (wants.rs's `PutOff`), judged only by a listing read
        // whole: until the node has said its sessions, none asks. Never
        // in the rehearsals' turn, whose records are none of his: read
        // against them, every ask he saved would be let go as unasked.
        if let Some(answered) = answered.filter(|_| whole && !crate::rehearsal::on()) {
            let there = |address: &str| heard.contains_key(address);
            self.let_saves_go(&made, &answered, there, paths);
        }
        // What is kept under an address left out for reach is kept
        // for reach, so a yes to its gate meets the raising the
        // person answered and no other (wants/kept/unreached.rs).
        let beyond: Vec<String> = beyond.into_iter().collect();
        self.kept_wants.beyond(&beyond);
        // Who asked is held on for an address no live session is heard
        // under, while its ask is kept: one back in another run began
        // again, however long its record read ended between.
        let unheard = |address: &String| !heard.contains_key(address);
        let mut askers = std::mem::take(&mut self.want_askers);
        askers.retain(|address, _| unheard(address) && self.kept_wants.keeps(address));
        askers.extend(asking.into_iter().filter_map(|address| {
            let said = saying.remove(&address)?;
            self.kept_wants.said_by(&address, &said);
            let runs = runs.remove(&address)?;
            Some((address, runs))
        }));
        self.want_askers = askers;
        self.write_kept_wants(paths);
    }

    /// The sessions that ask as ones that run at `ms`, in order, and
    /// the addresses of those left out of them for asking from a
    /// machine out of reach past the minute a redial takes (ride.rs):
    /// nothing can be handed such a one, so what it asks stands as an
    /// unheard session's does, his answer kept for when it says the
    /// ask again, and its address is read from no other session's
    /// presence, which says nothing of an ask it never made. One that
    /// only shows him something stays its session's, the shell
    /// listing that out of reach however long. One whose presence
    /// says it ended asks nothing as a session that runs, whatever
    /// standing the record still says.
    fn asking_in_reach(&self, ms: i64) -> (Vec<Session<'_>>, BTreeSet<String>) {
        let running = || {
            let all = self.sessions.records().map(|(_, one)| Session(one));
            all.filter(|one| ended_at(*one).is_none())
        };
        let beyond = running()
            .filter(|one| self.beyond_reach(*one, ms))
            .map(|one| capitals(one.address()))
            .collect();
        let within = running().filter(|one| !self.beyond_reach(*one, ms));
        (session::in_order(within, &|_| 0), beyond)
    }

    /// Whether a session asks him from a machine out of reach for
    /// longer than a redial takes at `ms` (ride.rs's `rides`), counted
    /// as the rows count it, which are made again as that minute ends
    /// (inputs.rs's `ride_ended`). Never one whose want only shows him
    /// something (joels.rs's `only_shows`), which rides nothing.
    pub(crate) fn beyond_reach(&self, one: Session<'_>, ms: i64) -> bool {
        // Asked of every session twice as each move is weighed, so
        // what it wants is read only of one out of reach, which at
        // rest none is.
        let shows = || {
            let wants = one.presence().and_then(|presence| presence.get("wants"));
            wants.is_some_and(crate::joels::only_shows)
        };
        !one.reachable() && !shows() && !one.rides(ms, self.reached.get(one.address()).copied())
    }

    /// Takes what was heard of an ask kept (wants/kept.rs) and writes
    /// the file where that moved it: his answer to one whose session
    /// is unheard, how handing the node such an answer went, said
    /// where it didn't go, and that he cleared answers that reached
    /// nobody, which takes what he answered of them out of what the
    /// service manager is handed. Gives whether what is served may
    /// have moved: not for which want the node took an answer steered
    /// to a session heard, which the keep only knows from then.
    fn kept_want_heard(&mut self, heard: &Heard, paths: &Paths) -> bool {
        match heard {
            Heard::UngivenRead => self.kept_wants.ungiven_cleared(),
            Heard::KeptAnswer(address, answer, now) => {
                let (kept, line) = self.kept_wants.laid(address, answer, *now);
                if let Some(line) = line {
                    crate::rehearsal::say(&line);
                }
                if kept && let Some(line) = self.kept_wants.beside_stands(address) {
                    crate::rehearsal::say(&line);
                }
            }
            Heard::WantGiven(address, gave) => {
                if let Some(line) = self.kept_wants.given(address, gave) {
                    crate::rehearsal::say(&line);
                }
            }
            Heard::WantTaken(address, want, talk, answer) => {
                self.kept_wants.took(address, want, talk.as_deref());
                self.kept_wants.gave(address, talk.as_deref(), answer);
                return false;
            }
            _ => {}
        }
        self.write_kept_wants(paths);
        true
    }

    /// Lets go each ask saved for later that none of `made` or of the
    /// asks kept is now, saying each in the journal and writing what
    /// is left where one went; `answered` names the kept asks he
    /// answered, and `there` says whether an address is heard.
    fn let_saves_go(
        &mut self,
        made: &[Value],
        answered: &[String],
        there: impl Fn(&str) -> bool,
        paths: &Paths,
    ) {
        let standing = made.iter().chain(self.kept_wants.records());
        let gone = self.put_off.let_go_unasked(standing, answered, there);
        for line in &gone {
            eprintln!("{line}");
        }
        if !gone.is_empty() {
            self.write_put_off(paths);
        }
    }

    /// Writes what he put off beside the daemon's other files, whole;
    /// one that can't be written is said.
    fn write_put_off(&self, paths: &Paths) {
        let path = paths.kept.with_file_name(wants::PUT_OFF_FILE);
        if let Err(why) = self.put_off.write(&path) {
            eprintln!("agents: can't keep {}: {why}", path.display());
        }
    }

    /// Writes the asks kept beside the daemon's other files, where they
    /// moved since they were written; one that can't be written is said,
    /// and written again at the next move.
    fn write_kept_wants(&mut self, paths: &Paths) {
        let file = if crate::rehearsal::on() {
            wants::rehearsed::FILE
        } else {
            wants::kept::FILE
        };
        let path = paths.kept.with_file_name(file);
        if let Err(why) = self.kept_wants.write(&path) {
            eprintln!("agents: can't keep {}: {why}", path.display());
        }
    }

    /// Says that what a place is made from changed at `ms`, the wall's
    /// milliseconds: later than the stamp held, whatever the clock says.
    /// It is read only for whether it differs, and two changes in one
    /// millisecond, or a clock stepped back onto a moment already said,
    /// would otherwise leave it as it was.
    pub(crate) fn stamp(&mut self, ms: i64) {
        self.heard_at = ms.max(self.heard_at.saturating_add(1));
    }

    /// Takes the node's answer of its sessions, heard at `ms`, the wall's
    /// milliseconds, saying whether a row may have moved by it. The sessions
    /// are taken first, so the words that join each and until when each was
    /// in reach (ride.rs's `reached_still`) are kept of what it says now:
    /// one it marks out of reach is stamped no later than it was last
    /// heard in reach. An answer that says its records makes the list a
    /// reading of now, which Health's Cells waits for (health.rs).
    /// With it, whether one may have moved by more than the sessions'
    /// fields: a landing withdrawn kept, a shut session placed or the
    /// list read, which the floor makes every record for (weighed.rs's
    /// `Moved`). A landing seen is not one of those: the field that
    /// says it is told at a pace (weighed.rs's `PACED`), and where no
    /// field moved with it, every record is made as for any move no
    /// field names.
    fn hear_sessions(&mut self, answer: &Value, paths: &Paths, ms: i64) -> (bool, bool) {
        // Read whole, it's counted as moving them by more than how they do.
        self.sessions_moved += 1;
        self.take_sessions(answer, paths, (ms, false))
    }

    /// Takes the node's answer of its sessions as `hear_sessions` says.
    /// One said to move them `lightly` (weighed.rs's `lightly`)
    /// changes nothing those words and that reach are read of, nor
    /// which session kept to reopen ended, so none is read again for
    /// it: that each in reach was heard so at `ms` is kept as one
    /// moment, and stamped before the next answer read whole is taken
    /// in, which may mark one out of reach.
    fn take_sessions(
        &mut self,
        answer: &Value,
        paths: &Paths,
        (ms, lightly): (i64, bool),
    ) -> (bool, bool) {
        let read = reads("sessions", answer);
        // A verdict of now ends the word kept as the watch last went:
        // left standing, a list refused since read as its last reading
        // beside a node away.
        let left = read.is_some() && took(&mut self.answered.sessions_left, false);
        let read = read.is_some_and(|read| took(&mut self.answered.sessions, read)) || left;
        if let Some(to) = self.spared.reached_to.take().filter(|_| !lightly) {
            let heard = self.sessions.records().map(|(_, one)| Session(one));
            self.reached = crate::ride::reached_still(&self.reached, heard, to);
        }
        let moved = self.sessions.took_moving(answer);
        if lightly {
            self.spared.reached_to = Some(ms);
        } else {
            let heard = || self.sessions.records().map(|(_, one)| Session(one));
            self.joined = crate::joels::joined_still(&self.joined, heard());
            self.reached = crate::ride::reached_still(&self.reached, heard(), ms);
            self.spared.owed = false;
        }
        let placed = self.shut_placed(paths, lightly);
        // The landings first, so one said and withdrawn in one presence
        // is held as its withdrawal is weighed.
        let landed = self.saw_landings(answer, paths);
        let named = ["records", "changed"]
            .iter()
            .filter_map(|field| answer[field].as_array())
            .flatten()
            .filter_map(|said| self.sessions.get(said["key"].as_str()?));
        let withdrawn = self.withdrawn_by(named.map(Session), ms);
        let beside = self.keep_withdrawn(&withdrawn, paths) || placed || read;
        (moved || landed || beside, beside)
    }

    /// The landings `sessions` say they withdrew that aren't kept so
    /// yet (withdrawn.rs), each by its key and when, read at `ms`.
    fn withdrawn_by<'a>(
        &self,
        sessions: impl Iterator<Item = Session<'a>>,
        ms: i64,
    ) -> Vec<(String, i64)> {
        sessions
            .flat_map(|session| withdrawn::said(session, ms))
            .filter(|(key, _)| !self.read.withdrawn.contains_key(key))
            .collect()
    }

    /// Keeps each of `said`, landings their own sessions withdrew, that
    /// is a landing held, written beside what Joel read and never as
    /// that, and says whether any was kept. The landings are made only
    /// where one is said that isn't kept yet, since a presence says its
    /// withdrawals each time it's written.
    fn keep_withdrawn(&mut self, said: &[(String, i64)], paths: &Paths) -> bool {
        if said.is_empty() {
            return false;
        }
        let (_, held) = self.landed();
        if !self.read.withdraw(said, &held) {
            return false;
        }
        if let Err(why) = self.read.write(&paths.landed) {
            eprintln!("agents: can't keep {}: {why}", paths.landed.display());
        }
        true
    }

    /// The node's landings moved: a landing a session withdrew before
    /// the node said it is held now, so every session's word is weighed
    /// again, read at `ms`.
    fn landings_moved(&mut self, paths: &Paths, ms: i64) {
        let all = self.sessions.records().map(|(_, one)| Session(one));
        let withdrawn = self.withdrawn_by(all, ms);
        self.keep_withdrawn(&withdrawn, paths);
    }

    /// The launcher said Joel read the landings `keys` at `now`: each a
    /// landing served has is kept read, written for the next start, and
    /// whether any is that wasn't. A key no landing has is kept nowhere
    /// and nothing is written for it (landed.rs's `mark`).
    fn read_landings(&mut self, keys: &[String], now: i64, paths: &Paths) -> bool {
        let (records, held) = self.landed();
        if !self
            .read
            .mark(keys, now, (&landed::served(&records), &held))
        {
            return false;
        }
        if let Err(why) = self.read.write(&paths.landed) {
            eprintln!("agents: can't keep {}: {why}", paths.landed.display());
        }
        true
    }

    /// Takes how the node's watch of its sessions stands at `ms`, the
    /// wall's milliseconds, moving no session's row: as it goes away the
    /// list held is its last and no reading of now, which Health's Cells
    /// says, so the rows are made again for that alone, once. As it goes
    /// away, each session
    /// elsewhere the node last said in reach is stamped in reach until
    /// now (ride.rs's `reached_still`), as the shell stamps as its node
    /// falls silent (Sessions.qml's `reachedUntilNow`): the node's last
    /// answer may be most of a minute old on a quiet evening, and a node
    /// that stops puts away all the time since each link's last keep, so
    /// stamped at that answer a session never out of reach read as gone
    /// for the time between. Its answering again stamps nothing: the
    /// answer behind it does.
    fn sessions_stand(&mut self, stood: &Stands, ms: i64) -> bool {
        if matches!(stood, Stands::Away(_)) {
            let heard = self.sessions.records().map(|(_, one)| Session(one));
            self.reached = crate::ride::reached_still(&self.reached, heard, ms);
            // Stamped until now, later than any moment still owed.
            self.spared.reached_to = None;
            // Said again while away, the word kept as it first went stands.
            let kept = self.answered.sessions || self.answered.sessions_left;
            let left = took(&mut self.answered.sessions_left, kept);
            return took(&mut self.answered.sessions, false) || left;
        }
        false
    }

    /// Takes the node's answer of its carries, saying whether a row may
    /// have moved by it. The list is read once its records are said and
    /// until its watch goes away, as the sessions' is, for Health's
    /// Carried: an answer of none moves no record and is a reading all
    /// the same.
    fn hear_carries(&mut self, answer: &Value) -> bool {
        let read = reads("carries", answer);
        let read = read.is_some_and(|read| took(&mut self.answered.carries, read));
        !self.carries.took(answer).is_empty() || read
    }

    /// Takes how the node's watch of its carries stands: as it goes away
    /// the list held is its last and no reading of now, said once.
    fn carries_stand(&mut self, stood: &Stands) -> bool {
        matches!(stood, Stands::Away(_)) && took(&mut self.answered.carries, false)
    }

    /// Takes what a source said into the part of the inputs it changes,
    /// saying whether anything the rows read may have moved: a watch's
    /// answer only once a record reads otherwise, and a session said again
    /// only when it moved by more than when it was said.
    fn hear(&mut self, heard: Heard, paths: &Paths) -> bool {
        let watched = |held: &mut Held, answer: &Value| !held.took(answer).is_empty();
        // The wall's milliseconds, read only by an arm that needs them.
        let now = || i64::try_from(crate::clock::now_ms()).unwrap_or(i64::MAX);
        match heard {
            Heard::Sessions(answer) => return self.hear_sessions(&answer, paths, now()).0,
            Heard::SessionsStand(stood) => return self.sessions_stand(&stood, now()),
            Heard::Jobs(answer) => return watched(&mut self.jobs, &answer),
            Heard::Landings(answer) => {
                let moved = watched(&mut self.landings, &answer);
                if moved {
                    self.landings_moved(paths, now());
                }
                return moved;
            }
            Heard::Quests(answer) => return watched(&mut self.quests, &answer),
            Heard::Talks(answer) => return watched(&mut self.talks, &answer),
            Heard::Teams(answer) => return watched(&mut self.teams, &answer),
            Heard::Networks(answer) => {
                // One that says no records tells nothing of whether
                // there are any.
                if let Some(read) = reads("networks", &answer) {
                    self.networks_read = read;
                }
                // No row reads a network, only the places (realm.rs),
                // and when each was last heard moves at most answers:
                // said to move the rows, it had every record made
                // again as often as the sessions did, none reading
                // otherwise. So one that moved is counted for the
                // places, which are made for it (watching.rs).
                self.networks_moved += u64::from(watched(&mut self.networks, &answer));
                return false;
            }
            Heard::Carries(answer) => return self.hear_carries(&answer),
            Heard::CarriesStand(stood) => return self.carries_stand(&stood),
            Heard::Measured(told) => {
                let renamed = self.measured.hear(told, Instant::now());
                if renamed {
                    self.named.hold(self.measured.called());
                }
                return renamed;
            }
            Heard::ToDos(answer) => return watched(&mut self.to_dos, &answer),
            Heard::Windows(answer) => return watched(&mut self.windows, &answer),
            Heard::Workspaces(answer) => return watched(&mut self.workspaces, &answer),
            Heard::Screens(answer) => return watched(&mut self.screens, &answer),
            // A file landing as it was held moves no row: the daemon's own
            // write of a places file is heard back so, and any writer may
            // write its file whole whether or not it reads otherwise.
            Heard::Files(landed) => return self.read_all(&landed, paths),
            Heard::Sharing(sharing) => self.sharing = sharing,
            Heard::PutOff => {
                self.kept.put_off = self.restore.as_ref().map_or(String::new(), |said| {
                    said["boot"].as_str().unwrap_or("").to_owned()
                });
                self.keep(paths);
            }
            Heard::Forget(id) => {
                let offered = self.restore_offered();
                self.kept.forget(&id, offered.as_ref());
                self.keep(paths);
            }
            // Kept as the node's own record names it, the ask naming only
            // which: one the node doesn't say runs elsewhere is none, but
            // for one told before the node has said its sessions, which
            // is held until it has (shut.rs's Unplaced).
            Heard::JoinShut(address, now) => {
                if !self.shut_at(&address, now) {
                    if self.unplaced.hold(&address, now) {
                        eprintln!(
                            "agents: the window shut at {address:?} is held until the node says \
                             its sessions"
                        );
                    } else {
                        eprintln!(
                            "agents: no session running elsewhere at {address:?} to offer again"
                        );
                    }
                    return false;
                }
                self.keep(paths);
            }
            Heard::Joined(address) => {
                self.unplaced.joined(&address);
                if !self.kept.joined(&address) {
                    return false;
                }
                self.keep(paths);
            }
            Heard::Read(keys, now) => return self.read_landings(&keys, now, paths),
            Heard::Opened(address, now) => self.read_by_him(&address, now, paths),
            Heard::KeepPlaces(kept) => self.write_kept_places(kept, &paths.kept_places),
            Heard::FedBack(line) => self.fed_back.push(line),
            // The inboxes are listed whole at each talk landing or taken
            // in any of them, most of which change nothing still waiting.
            Heard::Inboxes(waiting) => return took(&mut self.unsent, waiting),
            // Asked of the node each few seconds, they mostly stand as
            // they did; one it no longer says is no reading.
            Heard::Starts(stood) => return took(&mut self.stood, Some(stood)),
            Heard::StartsUnheard => return took(&mut self.stood, None),
            Heard::PutOffWant(known, sum, now, how) => {
                for line in self.put_off.heard(how, &known, &sum, now) {
                    eprintln!("{line}");
                }
                self.write_put_off(paths);
                // One whose session is unheard is told here: no presence
                // makes its record anew to say it is put off, or is not.
                self.kept_wants.put_off(&known, how);
                self.write_kept_wants(paths);
            }
            Heard::KeptAnswer(..)
            | Heard::WantGiven(..)
            | Heard::UngivenRead
            | Heard::WantTaken(..) => {
                return self.kept_want_heard(&heard, paths);
            }
            Heard::Rehearsed(heard) => return self.rehearsing(|inputs| inputs.hear(*heard, paths)),
            Heard::StartsMoved => {}
            Heard::Asked | Heard::Stepped(_) | Heard::Unpaced => return false,
        }
        true
    }

    /// The shell said Joel read what `address` answered him: said in
    /// the talk's own file. The node tells the read line back with the
    /// rest of the talk, which takes the answer away, so nothing is
    /// held here.
    ///
    /// The shell says so from three places by one ask, which names none
    /// of them: its Talk showing the answer under the field, Go To by
    /// its name and its row's Switch. A drawer kept on the session's
    /// row was a fourth and reads nothing now. None is refused here:
    /// for an hour this refused every ask about a session asking him at
    /// length, to hold back a stay on a drawer that folded the answer,
    /// and the Talk, where the answer is drawn whole, then marked
    /// nothing read and asked again each two seconds for as long as it
    /// stood open, each ask making the rows again (a second council,
    /// 2026-12-11).
    fn read_by_him(&self, address: &str, now: i64, paths: &Paths) {
        let answers = self.answers();
        if let Some(answer) = answers
            .iter()
            .find(|one| one.address == address && !one.read)
            && let Err(why) = answered::read(&paths.steer, answer, now)
        {
            eprintln!("agents: can't say {} was read: {why}", answer.talk);
        }
    }

    /// Keeps the landings said in the presences `answer` brought, and
    /// writes them where any is new or taken back, saying whether what's
    /// kept moved (seen.rs). Only a session the answer names with a
    /// presence saying landings is weighed, since the node says each
    /// session again whenever its presence is written.
    fn saw_landings(&mut self, answer: &Value, paths: &Paths) -> bool {
        let now = i64::try_from(clock::now_ms()).unwrap_or(0);
        let mut moved = false;
        for said in ["records", "changed"]
            .iter()
            .filter_map(|field| answer[field].as_array())
            .flatten()
        {
            let says_some = said
                .pointer("/presence/landings")
                .and_then(Value::as_array)
                .is_some_and(|landings| !landings.is_empty());
            let Some(record) = said["key"]
                .as_str()
                .filter(|_| says_some)
                .and_then(|key| self.sessions.get(key))
            else {
                continue;
            };
            moved |= self.seen.take(Session(record), now);
        }
        if moved {
            let path = Seen::beside(&paths.landed);
            if let Err(why) = self.seen.write(&path) {
                eprintln!("agents: can't keep {}: {why}", path.display());
            }
        }
        moved
    }

    /// Writes what Joel said, saying when it can't, as the next start
    /// would offer again what he put off or forgot.
    /// Keeps the session the node says another machine runs at `address`
    /// as one whose window here shut at `now`, and says to the journal
    /// where it can't be offered yet, so a row that doesn't come reads as
    /// waiting and not as offered. Whether one was kept.
    fn shut_at(&mut self, address: &str, now: i64) -> bool {
        let records = self.sessions.records().map(|(_, one)| one);
        let Some(record) = shut::far(records).get(address).copied().cloned() else {
            return false;
        };
        if !self.kept.shut(&record, &clock::text_of(now)) {
            return false;
        }
        if !shut::joinable(&record) {
            eprintln!(
                "agents: the session at {address:?} is kept to reopen, and offered once its \
                 machine is in reach and its record says how it's joined"
            );
        }
        true
    }

    /// The node has said its sessions: places each cut held from before
    /// it had, and lets go each kept whose session has since ended where
    /// it ran (shut.rs's ended), saying each to the journal. Whether any
    /// was placed. Where they answered `lightly` (weighed.rs's
    /// `lightly`) and no cut was placed, none can have ended since
    /// they were last read, and none is looked for.
    fn shut_placed(&mut self, paths: &Paths, lightly: bool) -> bool {
        let mut placed = false;
        for (address, now) in self.unplaced.placed() {
            if self.shut_at(&address, now) {
                placed = true;
            } else {
                eprintln!("agents: no session running elsewhere at {address:?} to offer again");
            }
        }
        let read = !lightly || placed;
        let gone = read
            .then(|| self.kept.ended(self.sessions.records().map(|(_, one)| one)))
            .flatten();
        for address in gone.iter().flatten() {
            eprintln!(
                "agents: the session at {address:?} is kept to reopen no longer: the node says \
                 it ended where it ran, or runs here now"
            );
        }
        if placed || gone.is_some() {
            self.keep(paths);
        }
        placed
    }

    fn keep(&self, paths: &Paths) {
        if let Err(why) = self.kept.write(&paths.kept) {
            eprintln!("agents: can't keep {}: {why}", paths.kept.display());
        }
    }

    /// Reads each file that `landed` again, saying whether a row may
    /// have moved by it. Spend-watch's collection is shown as its two
    /// files stand once all are read, so one written with its status in
    /// the same pass is judged by that status. The moment of the read is
    /// the one a heartbeat is heard at, so it is taken here.
    fn read_all(&mut self, landed: &[PathBuf], paths: &Paths) -> bool {
        let mut moved = false;
        for path in landed {
            moved |= self.read(path, paths);
        }
        moved | self.spend_watch.show(&mut self.spend, Instant::now())
    }

    /// Reads the file at `path` again, saying whether what's held of it,
    /// or the line that says it was left unread, reads otherwise now.
    /// Spend-watch's collection and status are only held here: whether
    /// the collection is shown turns on when a heartbeat was last heard
    /// (`Watch::show`). The status is looked at once, so what it reads
    /// and whether it is there can't disagree: only a file not found is
    /// gone, and one that can't be read, or doesn't parse, is there and
    /// no word of the watch either way.
    fn read(&mut self, path: &Path, paths: &Paths) -> bool {
        if path == paths.spend {
            self.spend_watch.collected(file::read(path));
            false
        } else if path == paths.status {
            let (status, there) = match std::fs::read(path) {
                Ok(text) => (serde_json::from_slice::<Value>(&text).ok(), true),
                Err(why) => (None, why.kind() != std::io::ErrorKind::NotFound),
            };
            let wall = i64::try_from(clock::now_ms()).unwrap_or(i64::MAX);
            let heard = (Instant::now(), wall);
            self.spend_watch.beat(status.as_ref(), there, heard);
            false
        } else if path == paths.budgets {
            took(&mut self.budgets, file::read(path))
        } else if path == paths.orchestrators {
            took(&mut self.orchestrators, file::read(path))
        } else if path == paths.restore {
            took(&mut self.restore, file::read(path))
        } else if path == paths.arrangement {
            // Read again whenever it's written, by the daemon or another
            // hand, as the shell read its own file of them. While a write
            // has failed, memory is ahead of the file and is written over
            // it at the next try, so the file isn't read back over it: a
            // hand edit made meanwhile is ignored, then written over, as
            // the journal says.
            if self.unwritten.is_some() {
                return self.behind_ignored(path);
            }
            let unread = self.left_unread.take().is_some();
            let read =
                Arrangement::read(path).is_some_and(|kept| took(&mut self.arrangement, kept));
            // Read otherwise than memory held it, it's no longer as the
            // last keep left it, so the next works the places out over it
            // though nothing else a keep reads moved (arranged_from.rs).
            if read {
                self.arranged = None;
            }
            read || unread
        } else if path == paths.kept_places {
            // As with the arrangement: while their write has failed,
            // memory holds what the shell said last and the file doesn't,
            // until a try soon after writes it over the file
            // (keep_kept_places), so a hand edit made meanwhile is ignored,
            // as the journal says, then written over.
            if self.kept_places_unwritten.is_some() {
                return self.behind_ignored(path);
            }
            let unread = self.left_unread.take().is_some();
            KeptPlaces::read(path).is_some_and(|kept| took(&mut self.kept_places, kept)) || unread
        } else if paths.says_carried(path) {
            let carried = Carried::read(Said {
                switched: paths.switched.as_deref(),
                kept: &paths.carried,
                clone: paths.clone.as_deref(),
                harness: paths.harness.as_deref(),
                switches: paths.switches.as_deref(),
            });
            took(&mut self.carried, carried)
        } else {
            false
        }
    }

    /// Journals a change to a places file at `path` left unread, as memory
    /// is ahead of it while its write fails and is written over it at the
    /// next try, so a hand edit lost that way is seen, and holds the line,
    /// saying whether it wasn't held already.
    fn behind_ignored(&mut self, path: &Path) -> bool {
        let line = format!(
            "agents: ignored a change to {}, as its write is behind and memory goes over it",
            path.display()
        );
        eprintln!("{line}");
        took(&mut self.left_unread, Some(line))
    }
}

/// How the `answer` of the node's watch of `listed` leaves its list.
/// Read, where it says its records, as a watch's first does, each with
/// its key: only such a one says what the list holds, an empty one too.
/// Unread, where a record says no key, which is outside the interface:
/// one with no key is held under none, and empties the list of every
/// key the answer doesn't name, so a list read before is no reading
/// after as much as one never read, and emptied so it would read as
/// none stuck. And none where it says no list of records, only what
/// moved or nothing the watch takes (daemon-serve's `Held::took`),
/// which leaves the list as it read.
///
/// A refusal is said to the journal once, by the list's name, and again
/// only after a reading between: the list stays unread until its watch
/// is asked again, however often the node says the same.
pub(crate) fn reads(listed: &'static str, answer: &Value) -> Option<bool> {
    static REFUSED: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let records = answer.get("records")?.as_array()?;
    let read = records.iter().all(|record| record["key"].is_string());
    let mut refused = REFUSED.lock().unwrap_or_else(PoisonError::into_inner);
    if read {
        refused.remove(listed);
    } else if refused.insert(listed) {
        eprintln!("agents: the node's {listed} don't each say a key, so that list is unread");
    }
    Some(read)
}

/// When the session of a record said it ended, where its presence
/// says so (`ended`, a time): its last word, which the node lists
/// for a while after (mycelium's src/node/worker).
fn ended_at(one: Session) -> Option<i64> {
    clock::ms_of(one.presence()?.get("ended")?)
}

/// The addresses the node's listing has wholly on one machine in
/// reach (the keep's `listed_near`), read of every session not
/// ended: one asking from out of reach, which `asking_in_reach`
/// leaves out of those that run, still says its address is not near.
/// Of the listing alone, so the keep can be told while those sessions
/// are still read.
fn near_listed(sessions: &Held) -> Vec<String> {
    let all = sessions.records().map(|(_, one)| Session(one));
    let live: Vec<Session<'_>> = all.filter(|one| ended_at(*one).is_none()).collect();
    wants::kept::listed_near(&live)
}

/// When the presence of each address the node's listing has was last
/// written, by that address in capitals: the time its session's
/// harness stamps it with (`at`), the newest where more than one
/// session not ended says a presence under the address. An address
/// whose presence bears no such time is not among them.
fn listed_written(sessions: &Held) -> HashMap<String, i64> {
    let mut written = HashMap::new();
    for (_, one) in sessions.records() {
        let one = Session(one);
        let at = one
            .presence()
            .and_then(|presence| clock::ms_of(&presence["at"]));
        let Some(at) = at.filter(|_| ended_at(one).is_none()) else {
            continue;
        };
        let newest = written.entry(capitals(one.address())).or_insert(at);
        *newest = at.max(*newest);
    }
    written
}

/// The sessions the node's listing has saying a presence under each
/// address, each by its key in the listing, one that ended and is
/// listed with its presence still among them: who asked what an
/// address asks now (the keep's `said_by`), and whether another
/// session than those is under it (its `begun`). And beside them the
/// same sessions each by its run (`run_of`), which `begun_anew` tells
/// one begun again by. Read apart from `keep_wants`, which stands at
/// the length clippy lets a function run to.
fn listed_saying(sessions: &Held) -> (Saying, Saying) {
    let (mut saying, mut runs) = (Saying::new(), Saying::new());
    for (key, one) in sessions.records() {
        let one = Session(one);
        if let Some(presence) = one.presence() {
            let address = capitals(one.address());
            let said = saying.entry(address.clone()).or_default();
            said.push(key.to_owned());
            runs.entry(address).or_default().push(run_of(key, presence));
        }
    }
    (saying, runs)
}

/// The sessions saying a presence under each address, by a name each.
type Saying = HashMap<String, Vec<String>>;

/// The most letters of a run's word that are held: it is another
/// machine's word, and an instant to the millisecond is 24.
const RUN_AT_MOST: usize = 64;

/// The name of the run a session's `presence` is said in: its `key`
/// in the node's listing and when that run began, as the harness says
/// it (`began`, its lib/mesh/presence-run.ts): the same word through
/// a reload, and another once the session begins again in another
/// process, its key unmoved. A word to hold against another and no
/// time to do sums on. The key alone for a harness that says none,
/// which then reads as one run however often it begins.
fn run_of(key: &str, presence: &Value) -> String {
    let began = presence.get("began").and_then(Value::as_str);
    began.map_or_else(
        || key.to_owned(),
        |began| {
            let word: String = began.chars().take(RUN_AT_MOST).collect();
            format!("{key}\n{word}")
        },
    )
}

/// The addresses that asked when they last did (`askers`, each with
/// the runs under it then), are heard of a live session now (`heard`)
/// and have a presence said under them by none of those runs
/// (`runs`): the session that asked ended and another began there,
/// or it began again itself, and either says the ask again only once
/// it has worked its way back to it (`Heard::Anew` where it asks
/// nothing yet, and the keep's `runs` either way). A session heard
/// without its ask in the run it asked in took the ask back, and is
/// none of these; nor is an address only an ended record names,
/// whose ask stands as an unheard session's does.
fn begun_again(askers: &Saying, runs: &Saying, heard: &impl Fn(&str) -> bool) -> Vec<String> {
    let other = |(address, askers): &(&String, &Vec<String>)| {
        let now = runs.get(*address);
        heard(address) && now.is_some_and(|now| !askers.iter().any(|asker| now.contains(asker)))
    };
    let again = askers.iter().filter(other);
    again.map(|(address, _)| address.clone()).collect()
}

/// How long after its run began a session that is in no run reads
/// as starting still: its harness stamps when it last began or ended
/// a run (`changed`) as its peer is made too, an instant after it
/// reads when the run began (`began`, its lib/mesh/peer.ts), so the
/// two stand milliseconds apart until its first run begins.
const STARTING_WITHIN_MS: i64 = 1_000;

/// Whether a session's `presence` says it is in a run (`busy`), or
/// starting: in none, and none begun or ended since its run began.
/// One at rest after a run has a later `changed`. So has one whose
/// harness was loaded again inside its run before any turn, which
/// then reads as at rest; and a harness that says neither time reads
/// as at rest whenever it is in no run, as every session did before
/// this was read.
fn turning(presence: &Value) -> bool {
    let at = |field: &str| presence.get(field).and_then(clock::ms_of);
    let starting = || match (at("began"), at("changed")) {
        (Some(began), Some(changed)) => changed - began < STARTING_WITHIN_MS,
        _ => false,
    };
    presence.get("busy") == Some(&Value::Bool(true)) || starting()
}

/// The addresses under which a session of `live`, those that run or
/// are parked in reach, is starting or in a run (`turning`): what it
/// asked before its harness began again it has yet to reach, so the
/// keep holds that ask on (wants/kept/held.rs).
fn listed_turning(live: &[Session<'_>]) -> Vec<String> {
    let turns = |one: &&Session<'_>| one.presence().is_some_and(turning);
    let under = live.iter().filter(turns);
    under.map(|one| capitals(one.address())).collect()
}

/// Whether the session of a record says its end was chosen
/// (`endChosen`): by his keys, a close or its own end of its work,
/// which the harness says at no other end. One beginning again,
/// carried or signalled says it ended too, and asks on once it is
/// back, so its word takes nothing back.
fn end_chosen(one: Session) -> bool {
    let chose = one
        .presence()
        .and_then(|presence| presence.get("endChosen"));
    chose == Some(&Value::Bool(true))
}

/// What each record of the node's listing says of its session's end,
/// by every address it goes by: its machine, whether that is in
/// reach, and whether it says it ended by choice (`end_chosen`).
fn listed_ends(sessions: &Held) -> Vec<wants::kept::Listed> {
    let ends = sessions.records().flat_map(|(_, one)| {
        let one = Session(one);
        let chose_end = ended_at(one).is_some() && end_chosen(one);
        one.addresses().map(move |address| wants::kept::Listed {
            address: capitals(address),
            machine: one.machine().to_owned(),
            chose_end,
            near: one.reachable(),
        })
    });
    ends.collect()
}

/// The newest last word of a chosen end (`end_chosen`) under each
/// address no session heard now goes by (`heard_now`), by that
/// address: which session said it, when it said it ended,
/// and each thing it asks him still by then, its kind and its start:
/// its presence's `wants`, everything in `wanting`, whoever that is
/// for, and each ask it names as held for a wake (`heldAsks`, by the
/// want's id, its kind and start), which a session started again
/// raises anew. Naming more only keeps more.
fn last_words(
    sessions: &Held,
    heard_now: &dyn Fn(&str) -> bool,
) -> HashMap<String, wants::kept::LastWord> {
    let mut words: HashMap<String, wants::kept::LastWord> = HashMap::new();
    for (key, one) in sessions.records() {
        let one = Session(one);
        let address = capitals(one.address());
        let (Some(ended), Some(presence)) = (ended_at(one), one.presence()) else {
            continue;
        };
        if !end_chosen(one) {
            continue;
        }
        let older = words
            .get(&address)
            .is_some_and(|word| word.ended_ms >= ended);
        if address.is_empty() || heard_now(&address) || older {
            continue;
        }
        let first = presence.get("wants").into_iter();
        let beside = presence.get("wanting").and_then(Value::as_array);
        let asked = first
            .chain(beside.into_iter().flatten())
            .filter_map(|wants| {
                let since = clock::ms_of(&wants["since"])?;
                Some((wants["kind"].as_str().unwrap_or("").to_owned(), since))
            });
        let held = presence.get("heldAsks").and_then(Value::as_array);
        let held = held.into_iter().flatten().filter_map(|name| {
            let (kind, since) = name["want"].as_str()?.split_once('@')?;
            Some((kind.to_owned(), clock::ms_of(&Value::from(since))?))
        });
        let word = wants::kept::LastWord {
            session: key.to_owned(),
            ended_ms: ended,
            still: asked.chain(held).collect(),
        };
        let _ = words.insert(address, word);
    }
    words
}

/// Holds `now` in place of what `held` was, saying whether it reads
/// otherwise.
fn took<T: PartialEq>(held: &mut T, now: T) -> bool {
    let moved = *held != now;
    *held = now;
    moved
}

#[cfg(test)]
#[path = "sources_rehearsed_tests.rs"]
mod rehearsed_tests;

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::HashMap;
    use std::fs;
    use std::sync::mpsc;
    use std::time::Duration;

    use serde_json::json;

    use super::*;
    use crate::inputs::Unwritten;
    use crate::reopen::Kept;
    use crate::talks::Talk;

    pub(crate) fn paths_in(folder: &Path) -> Paths {
        Paths {
            spend: folder.join("collection.json"),
            budgets: folder.join("budgets.json"),
            status: folder.join("status.json"),
            orchestrators: folder.join("orchestrators.json"),
            restore: folder.join("restore.json"),
            kept: folder.join("agents").join("reopen.json"),
            landed: folder.join("agents").join("landed.json"),
            steer: folder.join("steer"),
            shells: folder.join("by-shell"),
            arrangement: folder.join("agents").join("arrangement.json"),
            kept_places: folder.join("agents").join("kept-places.json"),
            switched: Some(folder.join("last.json")),
            carried: folder.join("agents").join("carried.json"),
            clone: Some(folder.join("core.git")),
            harness: Some(folder.join("agentic-harness.pi")),
            switches: Some(folder.join("switches.jsonl")),
        }
    }

    #[test]
    fn what_each_source_says_changes_its_own_part() {
        let folder = std::env::temp_dir().join(format!("agents-sources-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("a folder");
        let paths = paths_in(&folder);
        fs::write(&paths.spend, r#"{"agentsToday": "$4"}"#).expect("the collection");
        fs::write(&paths.budgets, r#"{"sessions": {}}"#).expect("the budgets");
        let mut inputs = Inputs::default();
        let stale = json!({"heartbeat": clock::now_ms() / 1000 - 121});
        fs::write(&paths.status, stale.to_string()).expect("the status");
        inputs.hear(Heard::Files(paths.all()), &paths);
        assert_eq!(
            inputs.spend, None,
            "a collection beside a heartbeat gone silent is what a stopped watch left"
        );
        let beat = json!({"heartbeat": clock::now_ms() / 1000});
        fs::write(&paths.status, beat.to_string()).expect("the status");
        inputs.hear(
            Heard::Sessions(json!({"records": [{"key": "session:a"}]})),
            &paths,
        );
        inputs.hear(Heard::Jobs(json!({"records": [{"key": "job:1"}]})), &paths);
        inputs.hear(Heard::Files(paths.all()), &paths);
        inputs.hear(Heard::Sharing(true), &paths);
        assert!(
            inputs.sessions.get("session:a").is_some(),
            "the node's session held"
        );
        assert!(inputs.jobs.get("job:1").is_some(), "the node's job held");
        assert_eq!(inputs.spend, Some(json!({"agentsToday": "$4"})));
        assert_eq!(inputs.budgets, Some(json!({"sessions": {}})));
        assert_eq!(inputs.orchestrators, None, "a file not there holds nothing");
        assert!(inputs.sharing, "the shell's sharing held");
        let far = |state: &str, attach: Value| {
            json!({"records": [{"key": "session:far", "here": false, "standing": "running",
                "state": state, "attach": attach, "presence": {"addresses": ["FAR"]}}]})
        };
        let noon = 1_794_312_000_000;
        let joins = json!(["mycelium", "attach", "s"]);
        // Heard as the loop hears it, so the clock it weighs by is the stamp's.
        let heard = vec![Heard::Sessions(far("running", joins))];
        let at = (Instant::now(), noon);
        let _ = inputs.heard_all(heard, &mut Still::default(), &paths, at);
        inputs.hear_sessions(&far("unreachable", Value::Null), &paths, noon + 9_000);
        inputs.hear_sessions(&far("unreachable", Value::Null), &paths, noon + 18_000);
        assert!(
            inputs.joined.contains("FAR"),
            "one joined in reach is held joined once its machine is out of it"
        );
        assert_eq!(
            inputs.reached.get("FAR"),
            Some(&noon),
            "and until when it was heard in reach is kept, by the clock given as it was, \
             not as its mark was heard or heard again"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    // A node that stops puts away all the time since each link's last keep,
    // and its last answer here may be most of a minute older than its stop:
    // stamped at that answer, a session never out of reach read as gone
    // for the time between and its want left Joel's rows as the node came
    // back (the daemon's known wrong since core#10853, 2026-12-13).
    #[test]
    fn a_node_going_away_stamps_each_session_it_last_said_in_reach() {
        let paths = paths_in(&std::env::temp_dir().join("agents-node-away-unwritten"));
        let mut inputs = Inputs::default();
        let noon = 1_794_312_000_000;
        // One the node says out of reach all along, beside the one in reach.
        let gone = json!({"addresses": ["GONE"], "unreachableSince": noon - 60_000});
        let far = |state: &str, presence: Value| {
            json!({"records": [{"key": "session:far", "here": false, "standing": "running",
                "state": state, "presence": presence},
                {"key": "session:gone", "here": false, "standing": "running",
                "state": "unreachable", "presence": gone}]})
        };
        inputs.hear_sessions(&far("running", json!({"addresses": ["FAR"]})), &paths, noon);
        let away = || Stands::Away("ended: the daemon hung up".to_owned());
        assert!(
            inputs.answered.sessions && inputs.sessions_stand(&away(), noon + 20_000),
            "read once its records were said, the list is no reading of now as the node \
             goes away, so the rows are made again for Health's Cells"
        );
        assert!(
            !inputs.answered.sessions && !inputs.sessions_stand(&away(), noon + 20_000),
            "once: still away, nothing moves"
        );
        // Heard as the loop hears it, so the clock it weighs by is the stamp's.
        let at = (Instant::now(), noon + 40_000);
        let heard = vec![Heard::SessionsStand(away())];
        let _ = inputs.heard_all(heard, &mut Still::default(), &paths, at);
        assert_eq!(
            inputs.reached.get("FAR"),
            Some(&(noon + 40_000)),
            "in reach until the node went away, not until its last answer"
        );
        assert_eq!(
            inputs.reached.get("GONE"),
            None,
            "one the node said out of reach is stamped by no going away"
        );
        let at = (Instant::now(), noon + 90_000);
        let heard = vec![Heard::SessionsStand(Stands::Answers)];
        let _ = inputs.heard_all(heard, &mut Still::default(), &paths, at);
        let marked = json!({"addresses": ["FAR"], "unreachableSince": noon - 10_000,
            "unreachableSeenFor": 100_000});
        inputs.hear_sessions(&far("unreachable", marked), &paths, noon + 91_000);
        assert_eq!(
            inputs.reached.get("FAR"),
            Some(&(noon + 40_000)),
            "answering again stamps nothing, and the stamp is kept through its mark"
        );
        // Told the loop's other way, with no clock given, it is stamped by the wall's.
        inputs.hear_sessions(&far("running", json!({"addresses": ["FAR"]})), &paths, noon);
        inputs.hear(Heard::SessionsStand(away()), &paths);
        assert!(
            inputs.reached.get("FAR").is_some_and(|at| *at > noon),
            "stamped again as the node went away, by a clock past the case's noon"
        );
    }

    // The node says every live session again each time its presence is
    // written, about four times a second across them, and the rows were
    // made whole at each: 57 to 85% of a core (perf, 2026-12-02).
    #[test]
    fn a_session_heard_again_with_nothing_new_moves_no_row() {
        let paths = paths_in(&std::env::temp_dir().join("agents-heard-again-unwritten"));
        let mut inputs = Inputs::default();
        let said = |at: &str, busy: bool| json!({"session": "a", "at": at, "busy": busy});
        let first = "2026-12-02T07:00:00.000Z";
        let again = "2026-12-02T07:00:05.000Z";
        assert!(
            inputs.hear(
                Heard::Sessions(
                    json!({"records": [{"key": "session:a", "standing": "running",
                    "heard": 1, "at": first, "presence": said(first, false)}]})
                ),
                &paths,
            ),
            "a session first heard"
        );
        assert!(
            !inputs.hear(
                Heard::Sessions(json!({"changed": [{"key": "session:a", "heard": 2,
                    "at": again, "presence": said(again, false)}]})),
                &paths,
            ),
            "heard again, with only when it was said moved"
        );
        assert_eq!(
            inputs
                .sessions
                .get("session:a")
                .map(|one| one["heard"].clone()),
            Some(json!(2)),
            "held as heard again all the same"
        );
        assert!(
            inputs.hear(
                Heard::Sessions(json!({"changed": [{"key": "session:a", "heard": 3,
                    "at": again, "presence": said(again, true)}]})),
                &paths,
            ),
            "a session gone busy"
        );
        assert!(
            inputs.hear(
                Heard::Sessions(json!({"changed": [{"key": "session:a",
                    "at": "2026-12-02T07:10:00.000Z"}]})),
                &paths,
            ),
            "a time of its own, as a closed session's end is read"
        );
        assert!(
            inputs.hear(Heard::Sessions(json!({"gone": ["session:a"]})), &paths),
            "a session gone"
        );
        assert!(
            inputs.hear(
                Heard::Sessions(json!({"changed": [{"key": "session:b", "heard": 1,
                    "at": again, "presence": said(again, false)}]})),
                &paths,
            ),
            "a session new to a change"
        );
        assert!(
            !inputs.hear(Heard::Jobs(json!({"records": []})), &paths),
            "no jobs, as none were held"
        );
    }

    // A session said again went on starting the wait for the windows to be
    // still, so the rows were made whole two seconds after each anyway.
    #[test]
    fn a_session_said_again_makes_no_rows_now_or_once_still() {
        let paths = paths_in(&std::env::temp_dir().join("agents-said-again-still"));
        let mut inputs = Inputs::default();
        let mut still = Still::default();
        let now = Instant::now();
        let ms = 1_794_312_000_000;
        // Made a moment ago, so only the session can move them.
        (inputs.made_on, inputs.made_at) = (clock::date_of(ms), ms);
        let said = |at: &str| json!({"session": "a", "at": at});
        let (first, again) = ("2026-12-02T07:00:00.000Z", "2026-12-02T07:00:05.000Z");
        // As the node says a change: none gone is named, and empty.
        let session = |at: &str, heard: u64| {
            Heard::Sessions(
                json!({"changed": [{"key": "session:a", "standing": "running",
                "heard": heard, "at": at, "presence": said(at)}], "gone": []}),
            )
        };
        assert!(
            inputs
                .heard_all(vec![session(first, 1)], &mut still, &paths, (now, ms))
                .0,
            "a session first heard"
        );
        assert_eq!(inputs.made_on, clock::date_of(ms), "made on the day heard");
        let mut still = Still::default();
        assert!(
            !inputs
                .heard_all(vec![session(again, 2)], &mut still, &paths, (now, ms))
                .0,
            "said again"
        );
        assert_eq!(still.wait(now), None, "nor waited on to be still");
        assert!(
            inputs
                .heard_all(
                    vec![session(again, 3)],
                    &mut still,
                    &paths,
                    (now, ms + 24 * 60 * 60 * 1000)
                )
                .0,
            "said again a day on, the drawers' day moved"
        );
    }

    // The hourly line never said which source asked for a making, so
    // each weighing keeps what it found for the minute's (turns.rs).
    #[test]
    fn a_weighing_keeps_what_it_heard_and_what_of_it_moved() {
        let paths = paths_in(&std::env::temp_dir().join("agents-weighing-kept"));
        let mut inputs = Inputs::default();
        let mut still = Still::default();
        let now = Instant::now();
        let ms = 1_794_312_000_000;
        (inputs.made_on, inputs.made_at) = (clock::date_of(ms), ms);
        let session = |step: &str| {
            Heard::Sessions(
                json!({"changed": [{"key": "session:a", "standing": "running",
                "presence": {"session": "a", "step": step}}]}),
            )
        };
        let _ = inputs.heard_all(vec![session("reading")], &mut still, &paths, (now, ms));
        let first = inputs.weighing.clone();
        let said = vec![
            session("writing"),
            session("writing"),
            Heard::Files(Vec::new()),
            Heard::Files(vec![paths.budgets.clone()]),
            Heard::Asked,
        ];
        let _ = inputs.heard_all(said, &mut still, &paths, (now, ms + 60_000));
        let second = inputs.weighing.clone();
        let _ = inputs.heard_all(Vec::new(), &mut still, &paths, (now, ms + 61_000));
        let third = inputs.weighing.clone();
        // The sessions listed whole, as its watch opens again, each as
        // it was held: read, which moves the rows beside any field.
        let listed = json!({"records": inputs.sessions.records().map(|(_, one)| one.clone())
            .collect::<Vec<_>>()});
        let _ = inputs.heard_all(
            vec![Heard::Sessions(listed)],
            &mut still,
            &paths,
            (now, ms + 62_000),
        );
        assert_eq!(
            (inputs.weighing.fields.clone(), inputs.weighing.beside),
            (Vec::new(), true),
            "a list read names no field and says the rows moved beside them"
        );
        assert_eq!(
            (first, second, third),
            (
                Weighing {
                    heard: vec![("sessions", true)],
                    fields: vec!["new".to_owned()],
                    ..Weighing::default()
                },
                Weighing {
                    heard: vec![
                        ("sessions", true),
                        ("sessions", false),
                        ("watches", false),
                        ("files", false),
                        ("asked", false)
                    ],
                    came: vec!["due"],
                    fields: vec!["presence.step".to_owned()],
                    files: vec!["budgets.json".to_owned()],
                    lifted: Some("asked"),
                    ..Weighing::default()
                },
                Weighing::default()
            ),
            "a session first heard is new; then its step moved and the same said again \
             didn't, a watch began and a file landed as it was held, and an ask of Joel's \
             lifted the floor, a minute on, when a time came due; and a wait ended with \
             nothing due found nothing"
        );
    }

    // The loop wakes each minute at least, so a wait that ends with
    // nothing said makes the rows only once a time came due.
    #[test]
    fn a_wait_that_ends_makes_the_rows_only_once_a_time_came_due() {
        let paths = paths_in(&std::env::temp_dir().join("agents-wait-ended"));
        let mut inputs = Inputs::default();
        let mut still = Still::default();
        let now = Instant::now();
        let ms = 1_794_312_000_000;
        (inputs.made_on, inputs.made_at) = (clock::date_of(ms), ms);
        assert!(
            !inputs
                .heard_all(Vec::new(), &mut still, &paths, (now, ms + 1_000))
                .0,
            "a wait ended with nothing due"
        );
        assert!(
            inputs
                .heard_all(Vec::new(), &mut still, &paths, (now, ms + 60_000))
                .0,
            "a wait ended a minute on"
        );
        assert_eq!(inputs.made_at, ms + 60_000, "made then");
        assert!(
            !inputs
                .heard_all(Vec::new(), &mut still, &paths, (now, ms + 61_000))
                .0,
            "and not again within the minute"
        );
    }

    // A file written whole as it stood, as the daemon's own write of a
    // places file is when heard back, made the rows whole though nothing
    // in them read otherwise.
    #[test]
    fn a_file_landing_as_it_was_held_moves_no_row() {
        let folder =
            std::env::temp_dir().join(format!("agents-landed-same-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("agents")).expect("a folder");
        let paths = paths_in(&folder);
        fs::write(&paths.spend, r#"{"agentsToday": "$4"}"#).expect("the collection");
        fs::write(
            &paths.arrangement,
            r#"{"boots": {"b": {"s": {"workspace": 3}}}}"#,
        )
        .expect("the arrangement");
        let mut inputs = Inputs::default();
        let landing = |inputs: &mut Inputs, path: &Path| {
            inputs.hear(Heard::Files(vec![path.to_owned()]), &paths)
        };
        let mut moved = vec![inputs.hear(Heard::Files(paths.all()), &paths)];
        moved.push(inputs.hear(Heard::Files(paths.all()), &paths));
        moved.push(landing(&mut inputs, &paths.spend));
        moved.push(landing(&mut inputs, &paths.arrangement));
        fs::write(&paths.spend, r#"{"agentsToday": "$5"}"#).expect("the collection");
        moved.push(landing(&mut inputs, &paths.spend));
        fs::remove_file(&paths.spend).expect("taken away");
        moved.push(landing(&mut inputs, &paths.spend));
        moved.push(landing(&mut inputs, &folder.join("no-file-of-its")));
        assert_eq!(
            moved,
            [true, false, false, false, true, true, false],
            "read first, landing whole as held, the spend and the places each as held, the \
             spend reading otherwise, the spend gone, a file it doesn't read"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    // A watch that stops writes nothing as it does, so no file lands to
    // say so: only a wake finds no heartbeat heard within the two
    // minutes. They are minutes of the machine's running time: a lid
    // shut for hours moves the wall's clock and not that one, and read
    // every running watch as stopped at each wake until its next beat.
    #[test]
    fn a_collection_is_held_back_at_the_wake_two_running_minutes_past_its_heartbeat() {
        let paths = paths_in(&std::env::temp_dir().join("agents-beat"));
        let (noon, started) = (1_794_312_000_000, Instant::now());
        let mut inputs = Inputs::default();
        inputs
            .spend_watch
            .collected(Some(json!({"agentsToday": "$4"})));
        let beat = json!({"heartbeat": noon / 1000});
        inputs.spend_watch.beat(Some(&beat), true, (started, noon));
        // Each wake's running time since the heartbeat was heard, in
        // seconds, and how far the wall's clock then says it is on.
        let mut came = Vec::new();
        let mut wake = |inputs: &mut Inputs, running: u64, wall: i64| {
            let at = (started + Duration::from_secs(running), noon + wall);
            let stamped = inputs.heard_at;
            let (moved, _) = inputs.heard_all(Vec::new(), &mut Still::default(), &paths, at);
            came.push(inputs.weighing.came.clone());
            (moved, inputs.spend.is_some(), inputs.heard_at != stamped)
        };
        // The rows are made again each minute of the wall's clock
        // whatever was heard, so the wake that finds the watch stopped
        // is set a second after a making: what moves the rows there is
        // the watch alone.
        assert_eq!(
            [
                wake(&mut inputs, 0, 0),
                wake(&mut inputs, 119, 1_000),
                wake(&mut inputs, 120, 7_200_000),
                wake(&mut inputs, 121, 7_201_000),
                wake(&mut inputs, 122, 7_202_000)
            ],
            [
                (true, true, true),
                (false, true, false),
                (true, true, false),
                (true, false, true),
                (false, false, false)
            ],
            "shown at the first wake and within the two minutes; still shown at a wake \
             the wall's clock puts two hours on, the machine having slept; held back by \
             the wake past two minutes of running time, the rows made again for it and \
             the stamp a standing search is asked again by moved, as it is by nothing \
             but what was heard; and nothing more to do at the next"
        );
        assert_eq!(
            came[3],
            ["spend-watch"],
            "and the minute's line told the watch was what moved them (turns.rs)"
        );
    }

    // Whether a status is there is told by the file itself: one there
    // that doesn't read is no heartbeat, and none there is a collection
    // laid by hand.
    #[test]
    fn a_status_on_disk_that_does_not_read_holds_its_collection_back() {
        let folder = std::env::temp_dir().join(format!("agents-unread-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        let paths = paths_in(&folder);
        fs::write(&paths.spend, r#"{"agentsToday": "$4"}"#).expect("the collection");
        let shown = |paths: &Paths| {
            let mut inputs = Inputs::default();
            inputs.hear(Heard::Files(paths.all()), paths);
            inputs.spend.is_some()
        };
        let bare = shown(&paths);
        fs::write(&paths.status, "{\"heartbeat\": ").expect("the status");
        let unread = shown(&paths);
        fs::write(&paths.status, r#"{"title": "AI spend"}"#).expect("the status");
        let unstamped = shown(&paths);
        // As every start of the daemon beside a running watch reads it:
        // the one stamp weighed against the wall's clock.
        let current = json!({"heartbeat": clock::now_ms() / 1000});
        fs::write(&paths.status, current.to_string()).expect("the status");
        let current = shown(&paths);
        // A status there that can't be opened, as a folder in its place.
        fs::remove_file(&paths.status).expect("the status goes");
        fs::create_dir(&paths.status).expect("a folder in its place");
        let unopened = shown(&paths);
        assert_eq!(
            [bare, unread, unstamped, current, unopened],
            [true, false, false, true, false],
            "a collection with no status beside it is shown; one beside a status that \
             doesn't read, or that bears no heartbeat, is vouched for by nothing; one \
             beside a heartbeat of now, the first this daemon reads, is shown; and a \
             status that can't be opened is there, not gone, and vouches for nothing"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    // A places file left unread while its write is behind holds a line the
    // rows say, so its first landing moves them, and so does the landing
    // that's read again once the write caught up, though the file reads
    // as memory does.
    #[test]
    fn a_places_file_left_unread_moves_the_rows_as_its_line_comes_and_goes() {
        let folder =
            std::env::temp_dir().join(format!("agents-left-unread-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("agents")).expect("a folder");
        let paths = paths_in(&folder);
        let mut inputs = Inputs::default();
        let landing = |inputs: &mut Inputs| {
            inputs.hear(Heard::Files(vec![paths.arrangement.clone()]), &paths)
        };
        inputs.unwritten = Some(Unwritten {
            why: "full".to_owned(),
            since: 1,
            said: 1,
        });
        let mut moved = vec![landing(&mut inputs), landing(&mut inputs)];
        inputs.unwritten = None;
        moved.extend([landing(&mut inputs), landing(&mut inputs)]);
        assert_eq!(
            (moved, inputs.left_unread.is_some()),
            (vec![true, false, true, false], false),
            "left unread, left unread again, read once its write caught up, read again"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    // Every inbox is listed again as a talk lands in any or is taken from
    // any, and the rows were made whole at each listing.
    #[test]
    fn the_inboxes_listed_again_as_they_stood_move_no_row() {
        let paths = paths_in(&std::env::temp_dir().join("agents-inboxes-same"));
        let mut inputs = Inputs::default();
        let waiting = |words: &str| -> HashMap<String, Vec<Talk>> {
            let talk = Talk {
                id: "talk-9".to_owned(),
                words: words.to_owned(),
                ..Talk::default()
            };
            [("P".to_owned(), vec![talk])].into()
        };
        let moved = [
            inputs.hear(Heard::Inboxes(HashMap::new()), &paths),
            inputs.hear(Heard::Inboxes(waiting("too dim")), &paths),
            inputs.hear(Heard::Inboxes(waiting("too dim")), &paths),
            inputs.hear(Heard::Inboxes(waiting("too bright")), &paths),
            inputs.hear(Heard::Inboxes(HashMap::new()), &paths),
        ];
        assert_eq!(
            (moved, inputs.unsent.len()),
            ([false, true, false, true, true], 0),
            "none waiting as none were, one waiting, the same one, its words otherwise, taken"
        );
    }

    // Each time the windows came to rest the rows were made whole, though
    // they rested where they were kept, and each try of a write that
    // failed as it had made them too.
    #[test]
    fn windows_come_to_rest_where_they_were_kept_move_no_row() {
        let folder = std::env::temp_dir().join(format!("agents-rest-same-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("agents")).expect("a folder");
        let paths = paths_in(&folder);
        let mut inputs = Inputs {
            boot: "this-one".into(),
            ..Inputs::default()
        };
        let session = |name: &str, id: u64| {
            json!({"key": format!("session:{name}"), "standing": "running", "here": true,
                "window": {"terminal": "kitty", "within": "unix:@kitty-4", "id": id,
                    "app_id": format!("pi-session.{id}")},
                "presence": {"addresses": [name.to_uppercase()],
                    "session": format!("s-{name}")}})
        };
        let window = |id: u64| {
            json!({"key": format!("window:{id}"), "id": id, "pid": 4,
                "opened": format!("pi-session.{id}")})
        };
        inputs
            .sessions
            .took(&json!({"records": [session("o", 2), session("p", 3)]}));
        inputs.windows.took(&json!({"records": [window(2)]}));
        let mut still = Still::default();
        let start = Instant::now();
        let mut rested = |inputs: &mut Inputs, after: u64| {
            let at = start + Duration::from_secs(after);
            still.moved(at);
            inputs.keep_when_still(&mut still, &paths, at + arrangement::STILL)
        };
        let mut moved = vec![rested(&mut inputs, 0), rested(&mut inputs, 10)];
        let kept = inputs.arrangement.clone();
        inputs
            .windows
            .took(&json!({"records": [window(2), window(3)]}));
        moved.push(rested(&mut inputs, 20));
        assert_eq!(
            (moved, inputs.arrangement != kept),
            (vec![true, false, true], true),
            "at rest first, at rest again where kept, at rest with another's window open"
        );
        // Weighed as the loop weighs it, the minute's line is told the
        // places kept were what moved the rows (turns.rs).
        inputs.windows.took(&json!({"records": [window(3)]}));
        still.moved(start);
        let at = (start + arrangement::STILL, 0);
        let _ = inputs.heard_all(Vec::new(), &mut still, &paths, at);
        let came = &inputs.weighing.came;
        assert_eq!(
            (came.contains(&"still"), came.contains(&"spend-watch")),
            (true, false),
            "the windows at rest elsewhere than kept"
        );
        // A file in the folder's way, so the kept places' write fails, and
        // fails the same when tried again.
        fs::remove_dir_all(folder.join("agents")).expect("the folder gone");
        fs::write(folder.join("agents"), "").expect("a file in the folder's way");
        let said = KeptPlaces::said(&json!({"01-a": {"workspace": 3, "column": 2, "at": 7}}))
            .expect("places");
        inputs.hear(Heard::KeepPlaces(said), &paths);
        let mut still = Still::default();
        let ten = Duration::from_secs(10);
        let first = inputs.keep_when_still(&mut still, &paths, start);
        let again = inputs.keep_when_still(&mut still, &paths, start + ten);
        fs::remove_file(folder.join("agents")).expect("the way cleared");
        let written = inputs.keep_when_still(&mut still, &paths, start + ten + ten);
        assert_eq!(
            (
                first,
                again,
                written,
                inputs.kept_places_unwritten.is_some()
            ),
            (false, false, true, false),
            "nothing due, a try failing as it did, a try that wrote them"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    // The windows are waited on to be still after each answer of the
    // sessions that moved one, and the places were worked out at the end
    // of each wait, though most such answers say only how a session does,
    // which no place reads (arranged_from.rs).
    #[test]
    fn sessions_saying_only_how_they_do_have_no_place_worked_out_again() {
        let folder = std::env::temp_dir().join(format!("agents-rest-how-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("agents")).expect("a folder");
        let paths = paths_in(&folder);
        let mut inputs = Inputs {
            boot: "this-one".into(),
            ..Inputs::default()
        };
        let session = |moved: &dyn Fn(&mut Value)| {
            let mut one = json!({"key": "session:o", "standing": "running", "here": true,
                "state": "listening",
                "window": {"terminal": "kitty", "within": "unix:@kitty-4", "id": 2,
                    "app_id": "pi-session.2"},
                "presence": {"addresses": ["O"], "session": "s-o", "footer": "3%"}});
            moved(&mut one);
            one
        };
        let window = json!({"key": "window:2", "id": 2, "pid": 4, "opened": "pi-session.2"});
        let mut still = Still::default();
        let start = Instant::now();
        let mut after = 0;
        // Whether what's `said` moved anything, and whether the places
        // were worked out once the windows had been still after it. The
        // arrangement is emptied behind the keep's back, which only a
        // keep that works the places out fills again; one that does is
        // kept once more, so a keep that changed nothing stands.
        let mut heard = |inputs: &mut Inputs, said: Vec<Heard>| {
            after += 10;
            let at = start + Duration::from_secs(after);
            let (moved, _) = inputs.heard_all(said, &mut still, &paths, (at, 0));
            let was = std::mem::take(&mut inputs.arrangement);
            let rested = (at + arrangement::STILL, 0);
            let _ = inputs.heard_all(Vec::new(), &mut still, &paths, rested);
            let worked = inputs.arrangement != Arrangement::default();
            if worked {
                still.moved(at);
                let _ = inputs.heard_all(Vec::new(), &mut still, &paths, rested);
            } else {
                inputs.arrangement = was;
            }
            (moved, worked)
        };
        let first = vec![
            Heard::Sessions(json!({"records": [session(&|_| {})]})),
            Heard::Windows(json!({"records": [window]})),
        ];
        let changed = |moved: &dyn Fn(&mut Value)| {
            vec![Heard::Sessions(json!({"changed": [session(moved)]}))]
        };
        let found = [
            heard(&mut inputs, first),
            heard(
                &mut inputs,
                changed(&|one| one["presence"]["footer"] = json!("4%")),
            ),
            heard(&mut inputs, changed(&|one| one["state"] = json!("working"))),
            heard(
                &mut inputs,
                changed(&|one| one["standing"] = json!("parked")),
            ),
        ];
        assert_eq!(
            found,
            [(true, true), (true, false), (true, false), (true, true)],
            "heard first, its footer moved, it turned to work, it was parked: each moved, \
             and the places were worked out for the first and the last"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    // The loop's own weighing of each batch it hears, run as it runs it.
    // An orchestrator's steer landing in a worker's inbox, the listing as
    // it was, lifted the floor for three seconds as his, and with one
    // every few seconds the fleet's steps were all made at once again.
    #[test]
    fn a_batch_is_made_at_once_for_joel_and_held_to_the_floor_for_the_fleet() {
        let paths = paths_in(&std::env::temp_dir().join("agents-weighed"));
        let mut inputs = Inputs::default();
        let (mut still, mut floor) = (Still::default(), Floor::default());
        let start = Instant::now();
        let ms = 1_794_312_000_000;
        // Made a moment ago, so no time comes due.
        (inputs.made_on, inputs.made_at) = (clock::date_of(ms), ms);
        let at = |after: u64| (start + Duration::from_millis(after), ms);
        // A session's step, each standing other than its last.
        let step = |standing: &str| {
            Heard::Sessions(json!({"changed": [{"key": "session:a", "standing": standing}]}))
        };
        // A window retitled, each title other than its last.
        let window =
            |title: &str| Heard::Windows(json!({"changed": [{"key": "window:1", "title": title}]}));
        let listed = Heard::Inboxes(HashMap::new());
        let mut weigh = |heard: Vec<Heard>, after: u64| {
            inputs.weighed(heard, (&mut still, &mut floor), &paths, at(after))
        };
        let first = weigh(vec![step("running")], 0);
        let held = weigh(vec![step("waiting")], 200);
        let as_it_was = weigh(vec![listed, step("running")], 300);
        let moved = weigh(vec![step("waiting"), window("a")], 400);
        let after = weigh(vec![step("running")], 500);
        // A batch lifts what the most of it lifts, wherever in it that
        // is: the last heard alone deciding, a window he moved followed
        // by a session's step waited a second, and his ask followed by
        // a window opened no three seconds.
        let before = weigh(vec![window("b"), step("waiting")], 600);
        let asked = weigh(vec![Heard::Asked, window("c")], 700);
        let his = weigh(vec![step("running")], 900);
        // His three seconds over and the floor long up, a step is made
        // and not ahead of it, and the one after it held.
        let later = weigh(vec![step("waiting")], 4000);
        let again = weigh(vec![step("running")], 4100);
        // His ask alone moves nothing. With a step owed and the floor up
        // it makes it, not ahead; with nothing owed, as an opening of
        // the launcher most often is, it makes none and lifts the steps
        // after it all the same: the first not ahead, the floor long up,
        // the one on its heels ahead.
        let owed = weigh(vec![Heard::Asked], 6000);
        let alone = weigh(vec![Heard::Asked], 9500);
        let then = (
            weigh(vec![step("waiting")], 9600),
            weigh(vec![step("running")], 9900),
        );
        assert_eq!(
            (owed, alone, then),
            (Some(false), None, (Some(false), Some(true))),
            "his ask making the step owed, not ahead of a floor long up; his ask with \
             nothing owed making none; and the two steps after it made, the second ahead"
        );
        assert_eq!(
            (
                first, held, as_it_was, moved, after, before, asked, his, later, again
            ),
            (
                Some(false),
                None,
                None,
                Some(true),
                None,
                Some(true),
                Some(true),
                Some(true),
                Some(false),
                None
            ),
            "the first step made, not ahead; the next held; one beside an inbox listed as it \
             was held too; one beside a window that moved made ahead; the step after it \
             held; a step after a window that moved made ahead; his ask before a window \
             made ahead; the step after his ask ahead; one past his three seconds made and \
             not ahead; and the next held"
        );
    }

    // The loop's weighing and its making, run as it runs them. A
    // record new to a watch is told at once whatever its pace
    // (daemon-serve's change.rs), so only how sessions held do is made
    // light, and where that brings a row the rows are made with it,
    // as they are for whatever else may bring one and does; the rest
    // waits for the whole making owed, ahead of the telling, and what
    // no record told at once reads is left to that alone, as is a
    // session that works or listens again and brings no fold.
    #[test]
    fn how_sessions_do_is_made_light_until_it_brings_a_row() {
        use crate::served::{Served, Tier};

        let paths = paths_in(&std::env::temp_dir().join("agents-made-light"));
        let mut inputs = Inputs::default();
        let (mut still, mut floor, mut served) =
            (Still::default(), Floor::default(), Served::default());
        let (start, ms) = (Instant::now(), 1_794_312_000_000);
        (inputs.made_on, inputs.made_at) = (clock::date_of(ms), ms);
        let session = |address: &str, mut presence: Value| {
            presence["addresses"] = json!([address]);
            json!({"key": format!("session:{address}"), "standing": "running",
                "here": true, "presence": presence})
        };
        // How much the making a batch calls for makes, a watch next
        // told so long on, and the rows and drawers it moved; and
        // whether each batch was left to the watch's pace.
        let mut left = Vec::new();
        let mut turn = |sessions: Vec<Value>, (after, told_in): (u64, u64)| {
            let at = (start + Duration::from_millis(after), ms);
            let said = vec![Heard::Sessions(json!({"changed": sessions}))];
            floor.paced(Some(Duration::from_millis(told_in)));
            let made = inputs.weighed(said, (&mut still, &mut floor), &paths, at);
            left.push(inputs.weighing.left);
            made?;
            let moved = served.take(inputs.made_by(&mut floor, &served));
            let keys = moved.changed.iter().filter_map(|one| one["key"].as_str());
            let rows = keys
                .filter(|key| key.starts_with("row:") || key.starts_with("drawer:"))
                .map(str::to_owned);
            Some((floor.tier(), rows.collect::<Vec<_>>()))
        };
        let works = |step: &str| json!({"orchestratedBy": "O", "busy": true, "step": step});
        let listens = |step: &str| json!({"orchestratedBy": "O", "step": step});
        let first = turn(
            vec![
                session("O", json!({"busy": true})),
                session("P", works("reading")),
                session("R", works("reading")),
            ],
            (0, 10_000),
        );
        let stepped = turn(vec![session("P", works("writing"))], (2000, 8000));
        let folded = turn(
            vec![
                session("P", listens("writing")),
                session("R", listens("reading")),
            ],
            (4000, 6000),
        );
        let begun = turn(vec![session("Q", json!({"busy": true}))], (6000, 4000));
        // What it waits on is told at a pace, as its step is.
        let waits = |busy: bool| session("O", json!({"busy": busy, "waits": [{"job": "j7"}]}));
        let waited = turn(vec![waits(true)], (7000, 3000));
        let after = turn(vec![waits(false)], (8000, 2000));
        // Its machine lost, which says which sessions are offered again.
        let mut lost = session("P", listens("writing"));
        lost["state"] = json!("unreachable");
        let away = turn(vec![lost], (9300, 700));
        // The watch's telling half a second off, with nothing heard.
        let owed = turn(Vec::new(), (9500, 500));
        let moved = |made: &Option<(Tier, Vec<String>)>, row: &str| {
            let (tier, rows) = made.clone().unwrap_or_default();
            (tier, rows.iter().any(|one| one == row))
        };
        let drawn = |made: &Option<(Tier, Vec<String>)>| {
            (made.iter().flat_map(|one| &one.1)).any(|row| row.starts_with("drawer:"))
        };
        assert_eq!(
            (
                moved(&first, "row:agents:P"),
                stepped,
                moved(&folded, "row:agents:fold:O"),
                moved(&begun, "row:agents:Q"),
                waited,
                after,
                moved(&away, "row:agents:P"),
                moved(&owed, "drawer:agents:Q")
            ),
            (
                (Tier::Whole, true),
                None,
                (Tier::Rows, true),
                (Tier::Rows, true),
                None,
                None,
                (Tier::Laid, false),
                (Tier::Whole, true)
            ),
            "the first making whole; a step makes nothing; two that stop working \
             fold, a row to come, so the rows are made; a session begun is made \
             with the rows; what one waits on makes nothing; \
             one that stops working and folds nothing makes nothing; one out \
             of reach, the rows laid the ones \
             served, has only what is told at once made; and the whole making \
             owed is made ahead of the telling, the begun session's drawer with it"
        );
        assert_eq!(
            left,
            [false, true, false, false, true, true, false, false],
            "and only the step, what one waits on and the one that stopped \
             working and folded nothing are said left to the watch's pace"
        );
        assert_eq!(
            [&folded, &begun, &away].map(drawn),
            [false; 3],
            "a making of the rows draws no drawer"
        );
    }

    // A row left as served while its watch is paced is as old as the
    // pace in how it stands. The launcher opening asks its watch anew
    // with no pace, which is told what it held back and then what the
    // loop makes on hearing it (main.rs's `openings_for_the_shell`):
    // that making must be the whole one owed, or the row stood as it
    // was until something else moved.
    #[test]
    fn a_watch_asked_anew_with_no_pace_has_a_row_left_as_served_made_as_it_stands() {
        use crate::served::Tier;

        let paths = paths_in(&std::env::temp_dir().join("agents-laid-then-unpaced"));
        let mut inputs = Inputs::default();
        let (mut still, mut floor) = (Still::default(), Floor::default());
        let mut served = crate::served::Served::default();
        let start = Instant::now();
        let ms = 1_794_312_000_000;
        (inputs.made_on, inputs.made_at) = (clock::date_of(ms), ms);
        // How much the making a batch calls for makes, a watch next
        // told so long on, whether it moved the session's row, and
        // whether a whole making stays owed after it.
        let mut turn = |said: Vec<Heard>, (after, told_in): (u64, u64)| {
            let at = (start + Duration::from_millis(after), ms);
            floor.paced(Some(Duration::from_millis(told_in)));
            inputs.weighed(said, (&mut still, &mut floor), &paths, at)?;
            let moved = served.take(inputs.made_by(&mut floor, &served));
            let row = moved.changed.iter().any(|one| one["key"] == "row:agents:P");
            Some((floor.tier(), row, floor.owed().is_some()))
        };
        let session = |state: Option<&str>| {
            let mut session = json!({"key": "session:P", "standing": "running",
                "here": true, "presence": {"addresses": ["P"]}});
            if let Some(state) = state {
                session["state"] = json!(state);
            }
            vec![Heard::Sessions(json!({"changed": [session]}))]
        };
        let first = turn(session(None), (0, 10_000));
        // Its machine lost, eight seconds short of the watch's telling.
        let lost = turn(session(Some("unreachable")), (2000, 8000));
        let opened = turn(vec![Heard::Unpaced], (2500, 0));
        assert_eq!(
            (first, lost, opened),
            (
                Some((Tier::Whole, true, false)),
                Some((Tier::Laid, false, true)),
                Some((Tier::Whole, true, false)),
            ),
            "the first making whole; a session out of reach, its row the one served, \
             has only what is told at once made, its row left and the whole making \
             owed; and the watch asked anew with no pace has that made at its turn, \
             the row as it now stands"
        );
    }

    // A mycelium with no network answers its watch with none, which
    // reads as nothing held: only that it answered tells that from a
    // watch not yet heard (named.rs).
    #[test]
    fn the_networks_are_read_once_their_watch_answers_though_with_none() {
        let paths = paths_in(Path::new("/nonexistent/agents-networks-read"));
        let mut inputs = Inputs::default();
        inputs.hear(Heard::Carries(json!({"records": []})), &paths);
        assert!(!inputs.networks_read, "another watch's answer isn't theirs");
        inputs.hear(Heard::Networks(json!({"changed": []})), &paths);
        assert!(!inputs.networks_read, "nor is one that says no records");
        inputs.hear(Heard::Networks(json!({"records": []})), &paths);
        assert!(
            inputs.networks_read && inputs.networks.records().next().is_none(),
            "an answer of no network is still an answer"
        );
        inputs.hear(Heard::Networks(json!({"changed": []})), &paths);
        assert!(inputs.networks_read, "and once read they stay read");
        inputs.hear(Heard::Networks(json!({"records": [{"name": "x"}]})), &paths);
        assert!(
            !inputs.networks_read,
            "until records that say no key empty the list: that is no reading of it"
        );
    }

    // On the laptop at rest some thirty asks a minute lifted the floor
    // with the launcher shut, and the minute's line said only «asked».
    #[test]
    fn a_watch_stepping_in_to_a_place_is_his_and_counted_by_what_it_asked_of() {
        let paths = paths_in(&std::env::temp_dir().join("agents-stepped"));
        let mut inputs = Inputs::default();
        let stepped = Heard::Stepped(vec!["summary:mycelium".to_owned()]);
        let (_, lift) = heard_at(&mut inputs, &paths, stepped, NOON);
        let unpaced = heard_at(&mut inputs, &paths, Heard::Unpaced, NOON + 1).1;
        assert_eq!(
            (lift, unpaced, inputs.weighing.heard.as_slice()),
            (Lift::His, Lift::His, [("unpaced", false)].as_slice()),
            "each lifts the floor as an ask of his does and moves nothing, under its own name"
        );
        let stepped = Heard::Stepped(vec!["cells".to_owned(), "summary:mycelium".to_owned()]);
        let _ = heard_at(&mut inputs, &paths, stepped, NOON + 2);
        assert_eq!(
            (
                inputs.weighing.heard.as_slice(),
                inputs.weighing.stepped.as_slice()
            ),
            (
                [("stepped", false)].as_slice(),
                ["cells".to_owned(), "summary:mycelium".to_owned()].as_slice()
            ),
            "and a watch's says each name it asked of, for the minute's line"
        );
    }

    // Only the places read a network (realm.rs). On the laptop at rest
    // 46 answers a minute moved one, most by when it was last heard
    // alone, and each had every record made again, as many makings as
    // the sessions called for.
    #[test]
    fn a_network_that_moved_is_counted_for_the_places_and_makes_no_rows() {
        let paths = paths_in(&std::env::temp_dir().join("agents-networks-moved"));
        let mut inputs = Inputs::default();
        let (mut still, mut floor) = (Still::default(), Floor::default());
        let start = Instant::now();
        let ms = 1_794_312_000_000;
        // Made a moment ago, so no time comes due.
        (inputs.made_on, inputs.made_at) = (clock::date_of(ms), ms);
        let step = Heard::Sessions(json!({"changed": [{"key": "session:a", "standing": "x"}]}));
        let network = |heard: u64| {
            Heard::Networks(json!({"changed": [{"key": "network:a", "heard": heard}]}))
        };
        let mut weigh = |said: Heard, after: u64| {
            let at = (start + Duration::from_millis(after), ms);
            let made = inputs.weighed(vec![said], (&mut still, &mut floor), &paths, at);
            let moved = inputs.weighing.heard.iter().any(|(_, moved)| *moved);
            (made, moved, inputs.networks_moved, inputs.heard_at)
        };
        let first = weigh(step, 0);
        let heard = weigh(network(1), 5_000);
        let again = weigh(network(1), 10_000);
        let later = weigh(network(2), 15_000);
        assert_eq!(
            (first.0, first.2),
            (Some(false), 0),
            "a session's step makes the rows"
        );
        assert_eq!(
            ((heard.0, heard.1, heard.2), (later.0, later.1, later.2)),
            ((None, false, 1), (None, false, 2)),
            "a network that moved makes none, the floor long up, and is counted for the places"
        );
        assert_eq!(
            (again.0, again.2, again.3 == heard.3),
            (None, 1, true),
            "one said again as it is held counts nothing"
        );
        assert!(
            first.3 < heard.3 && again.3 < later.3,
            "and each that moved says what a place is made from changed, as the shell's \
             standing search waits to hear (cells_place.rs)"
        );
    }

    // The session rows said a machine's whole name until something
    // else made them again, a minute at the most, after its node first
    // said what it is called.
    #[test]
    fn only_a_telling_that_moves_what_a_machine_is_called_makes_the_rows_again() {
        use crate::measured::Told;
        let paths = paths_in(Path::new("/nonexistent/agents-machines-called"));
        let mut inputs = Inputs::default();
        let told = |called: &Value, busy: f64| {
            Heard::Measured(Told::Machines(json!({"records": [
                {"key": "machine:tern", "name": "tern", "cpu": {"cores": 4, "busy": busy},
                 "declared": {"called": called}}]})))
        };
        assert!(
            inputs.hear(told(&json!("petrel"), 0.1), &paths),
            "a machine first told with what it is called made no row again"
        );
        let named = inputs.named.clone();
        let started = || named.onto(json!({"sprouted": {"machine": "tern"}}));
        assert_eq!(
            started()["sprouted"]["called"],
            "petrel",
            "and an answer made off the loop says the name from that telling on"
        );
        assert!(
            !inputs.hear(told(&json!("petrel"), 0.9), &paths),
            "a measure that moved no name made the rows again"
        );
        assert!(
            inputs.hear(told(&Value::Null, 0.9), &paths),
            "a name its node says no more made no row again"
        );
        assert_eq!(
            started()["sprouted"]["called"],
            Value::Null,
            "and an answer says it no more"
        );
        let stood = Told::Stands(daemon_serve::watch::Stood::Answers, 0);
        assert!(
            !inputs.hear(Heard::Measured(stood), &paths),
            "what is no telling of the machines made the rows again"
        );
    }

    // Health says none stuck and none today only of a list its own
    // watch has answered (health.rs): an empty list held is as much a
    // watch not yet heard, or one whose node has gone.
    #[test]
    fn a_list_is_read_once_its_watch_says_its_records_and_until_that_watch_goes_away() {
        let paths = paths_in(Path::new("/nonexistent/agents-lists-read"));
        let mut inputs = Inputs::default();
        let away = || Stands::Away("ended: the daemon hung up".to_owned());
        let none = || json!({"records": []});
        let moved = Heard::Carries(json!({"changed": []}));
        assert!(
            !inputs.hear(moved, &paths) && !inputs.answered.carries,
            "an answer that says no records tells nothing of the list"
        );
        assert!(
            inputs.hear(Heard::Carries(none()), &paths) && inputs.answered.carries,
            "an answer of no carry is a reading, and the rows are made again for it \
             though no record moved"
        );
        assert!(
            !inputs.hear(Heard::Carries(none()), &paths)
                && !inputs.hear(Heard::CarriesStand(Stands::Answers), &paths)
                && inputs.answered.carries,
            "said again, or its watch answering, nothing moves"
        );
        assert!(
            inputs.hear(Heard::CarriesStand(away()), &paths) && !inputs.answered.carries,
            "its watch away, the list held is its last and no reading of now"
        );
        assert!(
            !inputs.hear(Heard::CarriesStand(away()), &paths),
            "told once"
        );
        assert!(
            inputs.hear(Heard::Carries(none()), &paths) && inputs.answered.carries,
            "and its next records are a reading again"
        );
        // One keyed record among them holds that each must say its key.
        let keyless = || json!({"records": [{"key": "carry:kept"}, {"state": "refused"}]});
        assert!(
            inputs.hear(Heard::Carries(keyless()), &paths) && !inputs.answered.carries,
            "records that don't each say a key are outside the interface: the list \
             they leave, read before, is no reading"
        );
        assert!(
            !inputs.hear(Heard::Carries(keyless()), &paths) && !inputs.answered.carries,
            "nor do they make an unread list read"
        );
        let unlisted = || json!({"records": {"key": "carry:kept"}});
        assert!(
            !inputs.hear(Heard::Carries(unlisted()), &paths) && !inputs.answered.carries,
            "and records that are no list say nothing of it, as the watch takes them"
        );
        inputs.hear(Heard::Carries(none()), &paths);
        assert!(
            !inputs.hear(Heard::Carries(unlisted()), &paths) && inputs.answered.carries,
            "a list read stays read by them too"
        );
        assert!(!inputs.answered.sessions, "each list by its own watch");
        inputs.hear(Heard::Sessions(none()), &paths);
        let numbered = || json!({"records": [{"key": 7}]});
        let was = inputs.answered.sessions;
        assert!(
            was && inputs.hear(Heard::Sessions(numbered()), &paths) && !inputs.answered.sessions,
            "the sessions' the same: read, then keyless records, no reading"
        );
        inputs.hear(Heard::Sessions(json!({"changed": []})), &paths);
        assert!(
            !inputs.answered.sessions,
            "the sessions' the same: no records, no reading"
        );
        assert!(
            inputs.hear(Heard::Sessions(none()), &paths) && inputs.answered.sessions,
            "read once its records are said, an empty list too"
        );
        let left = inputs.answered.sessions_left;
        assert!(
            inputs.hear(Heard::SessionsStand(away()), &paths)
                && !inputs.answered.sessions
                && inputs.answered.carries,
            "and unread as its own watch goes away, whatever the carries' does"
        );
        assert_eq!(
            (left, inputs.answered.sessions_left),
            (false, true),
            "which is kept as a reading as it went"
        );
        inputs.hear(Heard::SessionsStand(Stands::Answers), &paths);
        assert!(
            inputs.hear(Heard::Sessions(numbered()), &paths) && !inputs.answered.sessions_left,
            "a refusal heard since ends that word at once, and the rows are made again"
        );
        inputs.hear(Heard::SessionsStand(away()), &paths);
        assert!(
            !inputs.answered.sessions_left,
            "and no reading as it went where its last records were outside the interface"
        );
    }

    // The floor between makings holds what the fleet says of itself
    // (floor.rs): held for an ask of Joel's, what he does would show late,
    // and lifted for each window, file or inbox heard, the fleet's as
    // often as his, it would seldom be down.
    #[test]
    fn each_thing_heard_is_the_fleets_joels_or_eithers() {
        let said = json!({});
        let fleets = [
            Heard::Sessions(said.clone()),
            Heard::Jobs(said.clone()),
            Heard::Landings(said.clone()),
            Heard::Quests(said.clone()),
            Heard::Talks(said.clone()),
            Heard::Teams(said.clone()),
            Heard::Networks(said.clone()),
            Heard::Carries(said.clone()),
            Heard::WantGiven(String::new(), wants::kept::Gave::Missed(String::new())),
        ];
        let eithers = [
            Heard::Windows(said.clone()),
            Heard::Workspaces(said.clone()),
            Heard::Screens(said.clone()),
            Heard::ToDos(said.clone()),
            Heard::Files(Vec::new()),
            Heard::Inboxes(HashMap::new()),
            Heard::Starts(Stood::default()),
            Heard::StartsUnheard,
            Heard::JoinShut(String::new(), 0),
        ];
        let his = [
            Heard::Sharing(true),
            Heard::PutOff,
            Heard::Forget(String::new()),
            Heard::Joined(String::new()),
            Heard::Read(Vec::new(), 0),
            Heard::Opened(String::new(), 0),
            Heard::KeepPlaces(KeptPlaces::default()),
            Heard::FedBack(said),
            Heard::PutOffWant(String::new(), String::new(), 0, wants::NotNow::Hour),
            Heard::KeptAnswer(String::new(), Value::Null, 0),
            Heard::WantGiven(String::new(), wants::kept::Gave::Took),
            Heard::UngivenRead,
            Heard::WantTaken(String::new(), String::new(), None, Value::Null),
            Heard::StartsMoved,
            Heard::Asked,
            Heard::Stepped(Vec::new()),
            Heard::Unpaced,
        ];
        let all = |these: &[Heard], whose| these.iter().all(|one| one.whose() == whose);
        assert_eq!(
            (
                all(&fleets, Whose::Fleets),
                all(&eithers, Whose::Eithers),
                all(&his, Whose::His)
            ),
            (true, true, true),
            "each of the node's watches the fleet's, as is a kept answer the node was never \
             handed; the desktop's, a file, an inbox and how the starts stand either's; and \
             each ask of the daemon's own his"
        );
        let paths = paths_in(&std::env::temp_dir().join("agents-asked"));
        let mut inputs = Inputs::default();
        let stopped = || {
            Heard::Starts(Stood {
                stopped: true,
                newest: Vec::new(),
            })
        };
        assert_eq!(
            (
                inputs.hear(Heard::Asked, &paths),
                inputs.hear(stopped(), &paths),
                inputs.hear(stopped(), &paths),
                inputs.hear(Heard::StartsUnheard, &paths),
                inputs.hear(Heard::StartsUnheard, &paths),
                inputs.stood.is_none()
            ),
            (false, true, false, true, false, true),
            "that he asked moves nothing by itself, the starts stopped do, and said again \
             as they stand they don't; the node no longer saying moves them once, to no \
             reading"
        );
    }

    /// What he puts off is kept with the sum said of it, held here and
    /// in its file: kept with none, another ask under its name was put
    /// off with it (wants.rs's `PutOff`). In a folder no other case
    /// names: it shared one with a case of wants.rs, both threads of
    /// one process, and each removed it whole under the other (a
    /// council, 2026-12-12).
    #[test]
    fn a_want_put_off_is_kept_with_the_sum_said_of_it() {
        let folder =
            std::env::temp_dir().join(format!("agents-put-off-heard-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let mut inputs = Inputs::default();
        let (known, sum) = ("SKIFF question-1", "00000000000000a1");
        let off = wants::NotNow::Hour;
        let _ = inputs.hear(
            Heard::PutOffWant(known.to_owned(), sum.to_owned(), 1_000, off),
            &paths,
        );
        let kept = wants::PutOff::read(&paths.kept.with_file_name(wants::PUT_OFF_FILE), 1_000);
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            [&inputs.put_off, &kept].map(
                |held| [sum, "00000000000000b2", ""].map(|said| held.holds(known, said, 2_000))
            ),
            [[true, false, true]; 2],
            "whether what is held, and what its file keeps, holds an ask under the name he \
             put off that sums the same, otherwise, and says no sum"
        );
    }

    /// SKIFF asking him which tide at noon on 15 December, as the node
    /// says a session: what the cases of an ask kept begin from.
    fn skiff_asking() -> Value {
        json!({"key": "session:a", "standing": "running",
            "presence": {"addresses": ["SKIFF"], "wants": {"kind": "question",
                "said": "Which tide?", "since": "2026-12-15T12:00:00.000Z",
                "ask": {"choices": [{"value": "ebb", "label": "Ebb"}]}}}})
    }

    /// That noon, in milliseconds.
    const NOON: i64 = 1_797_336_000_000;

    /// The want served of SKIFF as the rows are made at `ms`.
    fn skiff_want(inputs: &Inputs, ms: i64) -> Option<Value> {
        let mut served = crate::served::Served::default();
        served.take(inputs.made_as(u128::try_from(ms).unwrap_or(0)));
        served.get("want:agents:SKIFF").cloned()
    }

    /// One thing a source said, heard at `ms`.
    fn heard_at(inputs: &mut Inputs, paths: &Paths, said: Heard, ms: i64) -> (bool, Lift) {
        inputs.heard_all(
            vec![said],
            &mut Still::default(),
            paths,
            (Instant::now(), ms),
        )
    }

    /// What SKIFF asks stands through its session's park where its
    /// presence names the ask as held for its wake (the harness's
    /// `heldAsks`), said parked and silent well past the time one
    /// taken back has; a parked session that names none has taken its
    /// ask back, and one naming another raising holds another ask.
    #[test]
    fn what_a_parked_session_holds_for_its_wake_stands_while_its_presence_names_it() {
        let folder = std::env::temp_dir().join(format!("agents-kept-park-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let mut asking = skiff_asking();
        asking["presence"]["wants"]["ask"]["raised"] = json!(2);
        let parked = |names: Value| {
            let mut inputs = Inputs::default();
            let said = json!({"records": [asking.clone()]});
            let _ = heard_at(&mut inputs, &paths, Heard::Sessions(said), NOON);
            let mut resting = skiff_anew();
            resting["key"] = json!("session:a");
            resting["standing"] = json!("parked");
            if !names.is_null() {
                resting["presence"]["heldAsks"] = names;
            }
            let later = NOON + 10 * wants::kept::BACK_FOR_MS;
            for at in [NOON + 1_000, later] {
                let said = json!({"records": [resting.clone()]});
                let _ = heard_at(&mut inputs, &paths, Heard::Sessions(said), at);
            }
            let stood = skiff_want(&inputs, later)?;
            Some(["unheard", "parked", "rings"].map(|part| stood[part].clone()))
        };
        let named =
            |raised: u8| json!([{"want": "question@2026-12-15T12:00:00.000Z", "raised": raised}]);
        assert_eq!(
            parked(named(2)),
            Some([json!(true), json!(true), json!(false)]),
            "an ask its parked session names as held for its wake left his list, or isn't \
             said unheard, parked and silent"
        );
        assert_eq!(
            (parked(Value::Null), parked(named(1))),
            (None, None),
            "an ask its parked session names no more, or names another raising of, stood on"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// An ask held through a park rings no second time at its session's
    /// wake, whenever the daemon started between: during the park, when
    /// the parked presence still names it, or after the wake has said
    /// it again, when only the file says it was held. The record that
    /// says the ask again still names it, and is read as the ask said:
    /// one row, heard. And a name of an ask this daemon never kept, as
    /// of a row beneath a session's first, serves nothing.
    #[test]
    fn an_ask_held_through_a_park_rings_no_more_though_the_daemon_started_since() {
        let folder = std::env::temp_dir().join(format!("agents-kept-woke-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let names = json!([{"want": "question@2026-12-15T12:00:00.000Z", "raised": 2}]);
        let mut asking = skiff_asking();
        asking["presence"]["wants"]["ask"]["raised"] = json!(2);
        let mut resting = skiff_anew();
        resting["key"] = json!("session:a");
        resting["standing"] = json!("parked");
        resting["presence"]["heldAsks"] = names.clone();
        let mut waking = asking.clone();
        waking["presence"]["heldAsks"] = names;
        let started = || {
            let mut inputs = Inputs::default();
            let file = paths.kept.with_file_name(wants::kept::FILE);
            inputs.kept_wants = wants::kept::Kept::read(&file).0;
            inputs
        };
        let hears = |inputs: &mut Inputs, one: &Value, ms: i64| {
            let said = json!({"records": [one.clone()]});
            let _ = heard_at(inputs, &paths, Heard::Sessions(said), ms);
        };
        let woken = |inputs: &Inputs, ms: i64| {
            let stood = skiff_want(inputs, ms)?;
            Some(["unheard", "rings"].map(|part| stood[part].clone()))
        };
        let said_again = Some([Value::Null, json!(false)]);

        let mut inputs = Inputs::default();
        hears(&mut inputs, &asking, NOON);
        hears(&mut inputs, &resting, NOON + 1_000);
        let mut during = started();
        hears(&mut during, &resting, NOON + 2_000);
        hears(&mut during, &waking, NOON + 3_000);
        assert_eq!(
            woken(&during, NOON + 3_000),
            said_again,
            "an ask said again at the wake, and still named, by a daemon started during \
             the park isn't the one ask heard, or rings anew"
        );
        let mut after = started();
        hears(&mut after, &waking, NOON + 4_000);
        assert_eq!(
            woken(&after, NOON + 4_000),
            said_again,
            "an ask held through a park rings anew for a daemon started after its wake"
        );

        let _ = fs::remove_dir_all(&folder);
        let mut unkept = Inputs::default();
        hears(&mut unkept, &resting, NOON);
        assert_eq!(
            skiff_want(&unkept, NOON),
            None,
            "a held ask this daemon never kept was served on its name alone"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// The mark a session leaves where its approval's panel went
    /// unanswered rings for nothing where the panel reached this daemon
    /// before it, and for a daemon started since, between the two or
    /// after the mark, which reads that of its file. Where the panel
    /// never reached here the mark is the first he hears of it, and
    /// rings at each making (wants/unanswered.rs).
    #[test]
    fn a_panels_mark_rings_only_where_its_panel_never_reached_here() {
        let folder = std::env::temp_dir().join(format!("agents-kept-mark-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let asking = |wants: Value| {
            let mut asking = skiff_asking();
            asking["presence"]["wants"] = wants;
            asking
        };
        let since = "2026-12-15T12:00:00.000Z";
        let panel = asking(json!({"kind": "approval", "said": "Send", "since": since,
            "ask": {"choices": [{"value": "allow", "label": "Allow"}], "raised": 1}}));
        let mark = asking(
            json!({"kind": "approval", "since": since, "unanswered": true,
            "said": "A panel here went unanswered"}),
        );
        let started = || {
            let mut inputs = Inputs::default();
            let file = paths.kept.with_file_name(wants::kept::FILE);
            inputs.kept_wants = wants::kept::Kept::read(&file).0;
            inputs
        };
        let hears = |inputs: &mut Inputs, one: &Value, ms: i64| {
            let said = json!({"records": [one.clone()]});
            let _ = heard_at(inputs, &paths, Heard::Sessions(said), ms);
            skiff_want(inputs, ms).map(|stood| stood["rings"].clone())
        };
        let later = NOON + 600_000;

        let mut never = Inputs::default();
        let rising = [later, later + 1_000].map(|ms| hears(&mut never, &mark, ms));
        assert_eq!(
            rising,
            [Some(json!(true)), Some(json!(true))],
            "whether a mark whose panel never reached here rings, as it comes and a making on"
        );
        let _ = fs::remove_dir_all(&folder);

        let mut inputs = Inputs::default();
        let _ = hears(&mut inputs, &panel, NOON);
        let mut between = started();
        let silent = [
            hears(&mut inputs, &mark, later),
            hears(&mut between, &mark, later),
            hears(&mut started(), &mark, later + 1_000),
        ];
        assert_eq!(
            silent,
            [Some(json!(false)), Some(json!(false)), Some(json!(false))],
            "whether a mark rings after its panel was served: to the daemon that served it, \
             to one started between the two, and to one started after the mark"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// A session started anew under SKIFF's address, as the node says
    /// one that asks him nothing yet.
    fn skiff_anew() -> Value {
        json!({"key": "session:b", "standing": "running",
            "presence": {"addresses": ["SKIFF"]}})
    }

    /// What a session asks him stands, said unheard, where that session
    /// ends and another begins under its address in the one hearing: the
    /// address never goes unheard, and the new session says the ask
    /// again only seconds on, so the ask left his list for those seconds
    /// (a look of a session's, off it ten and twenty seconds as its
    /// session began anew, 2026-12-16). It stands as long as one whose
    /// session came back without it, and no longer; and the session
    /// that asked, heard without it, still takes it off at once.
    #[test]
    fn what_a_session_asks_stands_while_another_begins_under_its_address() {
        let folder = std::env::temp_dir().join(format!("agents-kept-anew-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let heard = |inputs: &mut Inputs, said: Value, ms: i64| {
            heard_at(inputs, &paths, Heard::Sessions(said), ms)
        };
        let mut inputs = Inputs::default();
        let _ = heard(&mut inputs, json!({"records": [skiff_asking()]}), NOON);
        let anew = json!({"records": [skiff_anew()], "gone": ["session:a"]});
        let _ = heard(&mut inputs, anew, NOON + 1_000);
        let stood = skiff_want(&inputs, NOON + 1_000);
        assert_eq!(
            stood
                .as_ref()
                .map(|stood| (&stood["unheard"], &stood["rings"])),
            Some((&json!(true), &json!(false))),
            "an ask whose session ended as another began under its address left his list, \
             or isn't said unheard and silent: {stood:?}"
        );
        let within = NOON + 1_000 + wants::kept::BACK_FOR_MS - 1;
        let _ = heard(&mut inputs, json!({"records": [skiff_anew()]}), within);
        assert!(
            skiff_want(&inputs, within).is_some(),
            "the ask was let go before the new session had the time one back without it has"
        );
        let mut again = skiff_asking();
        again["key"] = json!("session:b");
        let _ = heard(&mut inputs, json!({"records": [again]}), within + 1);
        let asked = skiff_want(&inputs, within + 1).expect("the ask the new session says again");
        assert!(
            asked["unheard"].is_null(),
            "an ask its new session says again is still said unheard: {asked}"
        );

        let mut late = Inputs::default();
        let _ = heard(&mut late, json!({"records": [skiff_asking()]}), NOON);
        let anew = json!({"records": [skiff_anew()], "gone": ["session:a"]});
        let _ = heard(&mut late, anew, NOON + 1_000);
        let past = NOON + 1_000 + wants::kept::BACK_FOR_MS + 1;
        let _ = heard(&mut late, json!({"records": [skiff_anew()]}), NOON + 2_000);
        let _ = heard(&mut late, json!({"records": [skiff_anew()]}), past + 1_000);
        assert_eq!(
            skiff_want(&late, past + 1_000),
            None,
            "an ask the new session never says again stood past the time one back without it has"
        );

        let mut same = Inputs::default();
        let _ = heard(&mut same, json!({"records": [skiff_asking()]}), NOON);
        let mut quiet = skiff_anew();
        quiet["key"] = json!("session:a");
        let _ = heard(&mut same, json!({"records": [quiet]}), NOON + 1_000);
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            skiff_want(&same, NOON + 1_000),
            None,
            "an ask its own session says no more, heard, stood on: he answered it there"
        );
    }

    /// SKIFF's session as the node lists it running in the run that
    /// `began`, its key the same in each, asking him where `asks`.
    fn skiff_in_run(began: &str, asks: bool) -> Value {
        let mut one = if asks { skiff_asking() } else { skiff_anew() };
        one["key"] = json!("session:a");
        one["presence"]["began"] = json!(began);
        one
    }

    /// What a session asks him stands, said unheard and silent, where
    /// the next heard of that very session is its harness begun again,
    /// running and yet to say the ask. Its key is the same, so only
    /// the run its presence says it began in (`began`) tells it from a
    /// session that took its ask back, and read as that the ask left
    /// as asked no more and was back at the next saying (found
    /// 2026-12-18: no keep had weighed the ended record between). It
    /// stands as long as one whose session came back without it and no
    /// longer, and said again it reads in every part as it did before,
    /// so nothing a bell goes by moved. An ask served is one no line
    /// said left. With its ended record weighed between it holds the
    /// same. Heard without the ask in the run it asked in, it is taken
    /// off at once as before, and a chosen end in the new run still
    /// takes it back.
    #[test]
    fn what_a_session_asks_stands_while_its_own_harness_begins_again() {
        let folder = std::env::temp_dir().join(format!("agents-kept-run-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let (first, second) = ("2026-12-15T11:00:00.000Z", "2026-12-15T12:00:04.000Z");
        let listed = |one: Value| Heard::Sessions(json!({"records": [one]}));
        // What is served of SKIFF once each of `after` is heard, in
        // turn, of a session that asked at noon in the first run.
        let served = |after: Vec<(i64, Value)>| {
            let mut inputs = Inputs::default();
            let _ = heard_at(&mut inputs, &paths, listed(skiff_in_run(first, true)), NOON);
            let mut each = vec![skiff_want(&inputs, NOON)];
            for (ms, one) in after {
                let _ = heard_at(&mut inputs, &paths, listed(one), NOON + ms);
                each.push(skiff_want(&inputs, NOON + ms));
            }
            each
        };
        // Whether each served says its session unheard and rings nothing.
        let held = |each: &[Option<Value>]| -> Vec<bool> {
            let silent = |one: &Value| one["unheard"] == true && one["rings"] == false;
            each.iter()
                .map(|one| one.as_ref().is_some_and(silent))
                .collect()
        };
        let back = 5_000 + wants::kept::BACK_FOR_MS;
        let again = served(vec![
            (5_000, skiff_in_run(second, false)),
            (back - 1, skiff_in_run(second, false)),
            (back, skiff_in_run(second, true)),
        ]);
        assert_eq!(
            (held(&again[1..3]), again[3] == again[0], again[0].is_some()),
            (vec![true, true], true, true),
            "an ask whose session's harness began again, heard running without it and then \
             saying it, as (whether it stood unheard and silent at once and to the end of \
             the time one back without it has, whether said again it reads as before, \
             whether it was served at first): {again:?}"
        );
        let mut ended = skiff_in_run(first, true);
        ended["presence"]["ended"] = json!("2026-12-15T12:00:01.000Z");
        ended["state"] = json!("ended");
        ended["standing"] = Value::Null;
        let between = served(vec![
            (1_000, ended),
            (5_000, skiff_in_run(second, false)),
            (15_000, skiff_in_run(second, true)),
        ]);
        assert_eq!(
            (held(&between[1..3]), between[3] == between[0]),
            (vec![true, true], true),
            "an ask whose session's record read ended, no end chosen, before its harness \
             began again, as (whether it stood unheard and silent while ended and while \
             running without it, whether said again it reads as before): {between:?}"
        );
        let never = served(vec![
            (5_000, skiff_in_run(second, false)),
            (6_000, skiff_in_run(second, false)),
            (back + 1_000, skiff_in_run(second, false)),
        ]);
        let same_run = served(vec![(1_000, skiff_in_run(first, false))]);
        let mut chosen = skiff_ended("2026-12-15T12:00:06.000Z", &json!({}));
        chosen["presence"]["began"] = json!(second);
        let chose = served(vec![(5_000, skiff_in_run(second, false)), (7_000, chosen)]);
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            (
                never[3].is_none(),
                same_run[1].is_none(),
                (held(&chose[1..2]), chose[2].is_none()),
            ),
            (true, true, (vec![true], true)),
            "whether an ask is let go: once its session, begun again, never said it in the \
             time one back without it has; at once, its session heard without it in the \
             run it asked in; and, held first, as its session begun again ends by choice \
             naming it no more"
        );
    }

    /// SKIFF's session as the node lists it in the run that began at
    /// `began`, its key the same in each and its presence saying how
    /// it does as the harness says it: in a run (`busy`) or in none,
    /// since `changed`, which a peer stamps as it is made and a
    /// session as a run of its begins or ends. Where `asks` it asks
    /// his leave for a call, raised since that time under that count.
    fn skiff_doing(began: i64, (busy, changed): (bool, i64), asks: Option<(i64, u64)>) -> Value {
        let mut one = skiff_anew();
        one["key"] = json!("session:a");
        let presence = &mut one["presence"];
        presence["began"] = json!(clock::text_of(began));
        presence["changed"] = json!(clock::text_of(changed));
        presence["busy"] = json!(busy);
        if let Some((since, raised)) = asks {
            presence["wants"] = json!({"kind": "approval", "said": "May I push?",
                "since": clock::text_of(since),
                "ask": {"raised": raised, "choices": [{"value": "yes", "label": "Yes"}]}});
        }
        one
    }

    /// When SKIFF's session, begun again, was first heard without its
    /// ask, when that run began, and when it was first in a run, each
    /// from noon: a session's seconds on 2026-12-18, begun again
    /// inside a call's approval that had stood 83 minutes.
    const LEFT: i64 = 4_997_564;
    const BEGAN: i64 = LEFT - 3_000;
    const TURNED: i64 = LEFT + 1_530;

    /// The approval that session said again 33.7 s after it was first
    /// heard without it: when it raised it, and under which count.
    const AGAIN: (i64, u64) = (LEFT + 33_484, 9);
    const SAID_AGAIN: i64 = LEFT + 33_676;

    /// SKIFF's session in the run it began again in: in a run since
    /// `ms` from noon where `busy`, else in none since then, asking as
    /// `asks`.
    fn skiff_again(busy: bool, ms: i64, asks: Option<(i64, u64)>) -> Value {
        skiff_doing(NOON + BEGAN, (busy, NOON + ms), asks)
    }

    /// SKIFF's session as it asked at noon, inside a call, in a run
    /// an hour old.
    fn skiff_asked() -> Value {
        skiff_doing(NOON - 3_600_000, (true, NOON - 1_000), Some((NOON, 3)))
    }

    /// What is served of SKIFF as it asks at noon and then once each
    /// of `after` is heard, in turn, by a daemon that keeps in a folder
    /// named for `name`.
    fn skiff_heard_each(name: &str, after: Vec<(i64, Value)>) -> Vec<Option<Value>> {
        let folder =
            std::env::temp_dir().join(format!("agents-kept-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let listed = |one: Value| Heard::Sessions(json!({"records": [one]}));
        let mut inputs = Inputs::default();
        let _ = heard_at(&mut inputs, &paths, listed(skiff_asked()), NOON);
        let mut each = vec![skiff_want(&inputs, NOON)];
        for (ms, one) in after {
            let _ = heard_at(&mut inputs, &paths, listed(one), NOON + ms);
            each.push(skiff_want(&inputs, NOON + ms));
        }
        let _ = fs::remove_dir_all(&folder);
        each
    }

    /// The same, that session first heard in its next run as that run
    /// started, without the ask.
    fn skiff_held_through(name: &str, after: Vec<(i64, Value)>) -> Vec<Option<Value>> {
        let starting = skiff_again(false, BEGAN, None);
        let all = std::iter::once((LEFT, starting)).chain(after);
        skiff_heard_each(name, all.collect())
    }

    /// Whether a record is served that says its session unheard and
    /// rings nothing.
    fn held_silent(one: Option<&Value>) -> bool {
        one.is_some_and(|one| one["unheard"] == true && one["rings"] == false)
    }

    /// What a session asks him stands, said unheard and silent, for as
    /// long as that session, its harness begun again, is starting or
    /// in a run without it; and the same ask said again, under another
    /// start and count as a call run again raises it, is the one row
    /// still, ringing nothing. The session whose seconds these are was
    /// heard without its approval first as it started, in a run two
    /// seconds on, and saying the approval again 33.7 s after that
    /// first hearing, when the thirty seconds had run out and the ask
    /// had left his list, to come back as another that rang. An ask
    /// its session says otherwise then is another, and rings. One its
    /// session says again before any making heard it without, its
    /// record read ended between or not, is that ask too.
    #[test]
    fn what_a_session_asks_stands_while_it_works_its_way_back_to_it() {
        let in_run = || skiff_again(true, TURNED, None);
        let saying = || skiff_again(true, TURNED, Some(AGAIN));
        let said = skiff_held_through(
            "hold-said",
            vec![
                (TURNED, in_run()),
                (LEFT + wants::kept::BACK_FOR_MS, in_run()),
                (SAID_AGAIN, saying()),
            ],
        );
        let back = said[4].clone().unwrap_or_default();
        let before = said[0].clone().unwrap_or_default();
        let held = |one: &Option<Value>| held_silent(one.as_ref());
        assert_eq!(
            (
                said[1..4].iter().map(held).collect::<Vec<_>>(),
                (&back["unheard"], &back["rings"], &back["answers"]["raised"]),
                back["sum"] == before["sum"] && before["rings"] == true,
            ),
            (
                vec![true, true, true],
                (&Value::Null, &json!(false), &json!(9)),
                true
            ),
            "an ask whose session began again, was heard starting without it, then in a run, \
             and said it again 33.7 s on under another start and count, as (whether it stood \
             unheard and silent as its session started, in its run and thirty seconds on; \
             how it reads said again: heard, silent, at the count its session says; whether \
             that is the ask that rang before): {said:?}"
        );
        let mut other = saying();
        other["presence"]["wants"]["said"] = json!("May I force it?");
        let otherwise =
            skiff_held_through("hold-said", vec![(TURNED, in_run()), (SAID_AGAIN, other)]);
        let at_once = skiff_heard_each("hold-said", vec![(SAID_AGAIN, saying())]);
        let mut ended = skiff_asked();
        ended["presence"]["ended"] = json!(clock::text_of(NOON + LEFT - 7_190));
        ended["state"] = json!("ended");
        ended["standing"] = Value::Null;
        let between = skiff_heard_each(
            "hold-said",
            vec![(LEFT - 5_000, ended), (SAID_AGAIN, saying())],
        );
        let rings = |one: &Option<Value>| one.as_ref().map(|one| one["rings"] == true);
        assert_eq!(
            (
                rings(&otherwise[3]),
                (rings(&at_once[1]), held(&between[1]), rings(&between[2])),
            ),
            (Some(true), (Some(false), true, Some(false))),
            "an ask whose session began again, as: whether one that session says otherwise \
             rings; (whether one it says again before it is ever heard without it rings, \
             whether it stands unheard and silent while that session's record reads ended, \
             whether it rings said again after that)"
        );
    }

    /// An ask held while its session began again goes once that
    /// session has rested without it: thirty seconds from when it is
    /// first heard at rest after its run, counted anew where it is in
    /// a run again between. And it goes five minutes after it was
    /// first heard without it whatever that session does, so one a
    /// session took back by beginning again stands unheard no longer.
    #[test]
    fn what_a_session_rests_without_after_it_began_again_goes() {
        let in_run = |ms: i64| skiff_again(true, ms, None);
        let at_rest = |ms: i64| skiff_again(false, ms, None);
        let back_for = wants::kept::BACK_FOR_MS;
        let rested = TURNED + 40_000;
        let rests = skiff_held_through(
            "hold-ends",
            vec![
                (TURNED, in_run(TURNED)),
                (rested, at_rest(rested)),
                (rested + back_for - 1, at_rest(rested)),
                (rested + back_for, at_rest(rested)),
            ],
        );
        let (once_more, last) = (rested + 20_000, rested + 45_000);
        let turns = skiff_held_through(
            "hold-ends",
            vec![
                (rested, at_rest(rested)),
                (once_more, in_run(once_more)),
                (last, at_rest(last)),
                (last + back_for - 1, at_rest(last)),
                (last + back_for, at_rest(last)),
            ],
        );
        let most = LEFT + wants::kept::HELD_AT_MOST_MS;
        let long = skiff_held_through(
            "hold-ends",
            vec![
                (TURNED, in_run(TURNED)),
                (most - 1, in_run(TURNED)),
                (most, in_run(TURNED)),
            ],
        );
        let held = |one: &Option<Value>| held_silent(one.as_ref());
        assert_eq!(
            (
                (held(&rests[4]), rests[5].is_none()),
                (held(&turns[5]), turns[6].is_none()),
                (held(&long[3]), long[4].is_none()),
            ),
            ((true, true), (true, true), (true, true)),
            "an ask held while its session began again, as: (whether it stands to the end \
             of thirty seconds from its session first resting without it, whether it goes \
             then); the same where its session was in a run again between, counted from \
             its last rest; and the same of five minutes from when it was first heard \
             without it, its session in a run throughout"
        );
    }

    /// A row with no answer of his that goes as another session
    /// begins under its address and never asks it is a pain of the
    /// daemon's: the making that lets it go says its line as one
    /// (pained.rs), so the machine's count hears what only someone
    /// reading the journal counted (a question and an approval, each
    /// gone so and asked anew minutes on, 2026-12-17). One the new
    /// session says again inside its time left nothing, and says none.
    #[test]
    fn a_row_gone_as_its_session_came_back_without_it_is_said_as_a_pain() {
        let folder =
            std::env::temp_dir().join(format!("agents-kept-pained-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let heard = |inputs: &mut Inputs, said: Value, ms: i64| {
            heard_at(inputs, &paths, Heard::Sessions(said), ms)
        };
        let begun = |inputs: &mut Inputs| {
            let _ = heard(inputs, json!({"records": [skiff_asking()]}), NOON);
            let anew = json!({"records": [skiff_anew()], "gone": ["session:a"]});
            let _ = heard(inputs, anew, NOON + 1_000);
            let _ = pained::said();
        };
        let past = NOON + 1_000 + wants::kept::BACK_FOR_MS;

        let mut late = Inputs::default();
        begun(&mut late);
        let _ = heard(&mut late, json!({"records": [skiff_anew()]}), past - 1);
        let within = pained::said();
        let _ = heard(&mut late, json!({"records": [skiff_anew()]}), past);
        let gone = pained::said();

        let mut again = Inputs::default();
        begun(&mut again);
        let mut asking = skiff_asking();
        asking["key"] = json!("session:b");
        let _ = heard(&mut again, json!({"records": [asking]}), past - 1);
        let _ = heard(&mut again, json!({"records": [skiff_anew()]}), past);
        let asked_again = pained::said();
        let _ = fs::remove_dir_all(&folder);

        let line = "agents: SKIFF's question at 2026-12-15T12:00:00.000Z left: its session \
            came back without it";
        assert_eq!(
            (within, gone),
            (vec![], vec![(line.to_owned(), pained::Pain::CameBack)]),
            "the pains said of a row whose new session never asks it, a millisecond short \
             of the time it stands and at it"
        );
        assert_eq!(
            asked_again,
            [],
            "a row its new session said again, then dropped while heard, was said as a pain"
        );
    }

    /// SKIFF's session as the node lists it asking still with its
    /// machine out of reach, marked so at `since`.
    fn skiff_out_of_reach(since: i64) -> Value {
        let mut lost = skiff_asking();
        lost["state"] = json!("unreachable");
        lost["here"] = json!(false);
        lost["presence"]["unreachableSince"] = json!(since);
        lost
    }

    /// What a session asks him stands, said unheard and silent, for as
    /// long as its machine is out of reach past the minute a redial
    /// takes (ride.rs): nothing can be handed a session there, as
    /// nothing can one that moved, so his answer is kept and owed as
    /// that one's is, and given when its session says the ask again.
    /// Served as a heard session's, the ask left his list at that
    /// minute's end and stayed off it, the shell listing no ask he
    /// can't act on. Inside the minute it is its session's still.
    #[test]
    fn what_a_session_asks_stands_unheard_while_its_machine_is_out_of_reach() {
        let folder = std::env::temp_dir().join(format!("agents-kept-reach-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let heard = |inputs: &mut Inputs, said: Heard, ms: i64| heard_at(inputs, &paths, said, ms);
        let lost = || Heard::Sessions(json!({"records": [skiff_out_of_reach(NOON + 1_000)]}));
        let asking = || Heard::Sessions(json!({"records": [skiff_asking()]}));
        let mut inputs = Inputs::default();
        let _ = heard(&mut inputs, asking(), NOON);
        let _ = heard(&mut inputs, lost(), NOON + 1_000);
        let riding =
            skiff_want(&inputs, NOON + 1_000).expect("the ask of a session riding a redial");
        assert!(
            riding["unheard"].is_null(),
            "an ask whose machine went out of reach this second is said unheard: {riding}"
        );
        let past = NOON + 1_000 + crate::ride::REDIAL_MS;
        let stood: Vec<_> = [past, past + 600_000]
            .into_iter()
            .map(|at| {
                let _ = heard(&mut inputs, lost(), at);
                let want = skiff_want(&inputs, at)?;
                Some(["unheard", "rings", "parked"].map(|part| want[part].clone()))
            })
            .collect();
        assert_eq!(
            stood,
            vec![Some([json!(true), json!(false), Value::Null]); 2],
            "an ask whose machine is out of reach past a redial, and ten minutes on, isn't \
             served unheard and silent, or says a wake that can't happen"
        );
        let answer = json!({"want": "question@2026-12-15T12:00:00.000Z", "value": "ebb"});
        let kept = Heard::KeptAnswer("SKIFF".to_owned(), answer, past + 601_000);
        let _ = heard(&mut inputs, kept, past + 601_000);
        assert_eq!(
            (
                skiff_want(&inputs, past + 601_000),
                inputs.kept_wants.to_give(past + 601_000).len()
            ),
            (None, 0),
            "an ask he answered while its machine was out of reach stood on, or his answer \
             was handed to a session nothing reaches"
        );
        let _ = heard(&mut inputs, asking(), past + 602_000);
        let give = inputs.kept_wants.to_give(past + 602_000).len();
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            give, 1,
            "his answer wasn't handed as its session, back in reach, said the ask again"
        );
    }

    /// What a session asks from a machine out of reach stands though
    /// another session under its address is heard in reach and asks
    /// nothing: that one's presence says nothing of an ask it never
    /// made. Read from it, the ask was let go at once as one its
    /// session came back without, and a yes kept for it with it
    /// (DM2UB0, 2026-12-17).
    #[test]
    fn an_ask_out_of_reach_stands_though_another_session_under_its_address_is_heard() {
        let folder =
            std::env::temp_dir().join(format!("agents-kept-beside-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let beside = json!({"key": "session:b", "standing": "running",
            "presence": {"addresses": ["SKIFF"]}});
        let mut inputs = Inputs::default();
        let asking = Heard::Sessions(json!({"records": [skiff_asking(), beside.clone()]}));
        let _ = heard_at(&mut inputs, &paths, asking, NOON);
        let past = NOON + 1_000 + crate::ride::REDIAL_MS + 600_000;
        let lost = json!({"records": [skiff_out_of_reach(NOON + 1_000), beside]});
        let _ = heard_at(&mut inputs, &paths, Heard::Sessions(lost), past);
        let stood = skiff_want(&inputs, past).map(|want| want["unheard"].clone());
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            stood,
            Some(json!(true)),
            "an ask whose machine is out of reach was let go, or not said unheard, for another \
             session heard under its address"
        );
    }

    /// His yes kept for a gate asked from a machine that went out of
    /// reach stands while a session begun anew under its address has
    /// yet to say what it asks, and goes to the gate that session
    /// raises again as it was: the keep is told at each making who
    /// says a presence under each address (`begun`). The loop's own
    /// word of a session begun anew is said only of an address that
    /// asked at the making before, which one out of reach past a
    /// redial did not, so the yes was let go the moment the new
    /// session was heard.
    #[test]
    fn a_yes_kept_for_reach_waits_on_a_session_begun_anew_to_raise_its_gate() {
        let folder = std::env::temp_dir().join(format!("agents-kept-begun-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let gated = |mut session: Value, key: &str| {
            session["key"] = json!(key);
            session["presence"]["wants"]["kind"] = json!("approval");
            session
        };
        let listed = |records: Value| Heard::Sessions(json!({"records": [records]}));
        let mut inputs = Inputs::default();
        let asking = listed(gated(skiff_asking(), "session:a"));
        let _ = heard_at(&mut inputs, &paths, asking, NOON);
        let yes = json!({"want": "approval@2026-12-15T12:00:00.000Z", "value": "ebb",
            "unreached": "skiff is out of reach, so SKIFF can't be told now"});
        let kept = Heard::KeptAnswer("SKIFF".to_owned(), yes, NOON + 1_000);
        let _ = heard_at(&mut inputs, &paths, kept, NOON + 1_000);
        let past = NOON + 1_000 + crate::ride::REDIAL_MS;
        let lost = listed(gated(skiff_out_of_reach(NOON + 1_000), "session:a"));
        let _ = heard_at(&mut inputs, &paths, lost, past);
        let begun = json!({"records": [skiff_anew()], "gone": ["session:a"]});
        let _ = heard_at(&mut inputs, &paths, Heard::Sessions(begun), past + 1_000);
        let again = listed(gated(skiff_asking(), "session:b"));
        let _ = heard_at(&mut inputs, &paths, again, past + 5_000);
        let give = inputs.kept_wants.to_give(past + 5_000).len();
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            give, 1,
            "his yes kept for reach wasn't handed the gate a session begun anew under its \
             address raised again, under the id and raising it had"
        );
    }

    /// A yes to a gate asked from a machine out of reach is kept for
    /// reach, as one the node refused to hand on is: what is kept
    /// under an address left out for reach is marked so
    /// (wants/kept/unreached.rs), and the yes goes to the raising the
    /// person answered alone. Unmarked, it followed the rule for a
    /// session nothing hears and was handed that gate said anew, a
    /// raising no row had shown them (DM2UB0, 2026-12-17).
    #[test]
    fn a_yes_to_a_gate_asked_from_out_of_reach_meets_no_other_raising() {
        let folder =
            std::env::temp_dir().join(format!("agents-kept-yes-reach-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let gate = |since: &str, mut session: Value| {
            session["presence"]["wants"] = json!({"kind": "approval", "said": "Land it?",
                "since": since, "ask": {"choices": [{"value": "yes", "label": "Yes"}]}});
            Heard::Sessions(json!({"records": [session]}))
        };
        let (at, anew) = ("2026-12-15T12:00:00.000Z", "2026-12-15T12:30:00.000Z");
        let mut inputs = Inputs::default();
        let _ = heard_at(&mut inputs, &paths, gate(at, skiff_asking()), NOON);
        let past = NOON + 1_000 + crate::ride::REDIAL_MS;
        let lost = gate(at, skiff_out_of_reach(NOON + 1_000));
        let _ = heard_at(&mut inputs, &paths, lost, past);
        let yes = json!({"want": format!("approval@{at}"), "value": "yes"});
        let kept = Heard::KeptAnswer("SKIFF".to_owned(), yes, past + 1_000);
        let _ = heard_at(&mut inputs, &paths, kept, past + 1_000);
        let answered = skiff_want(&inputs, past + 1_000);
        let _ = heard_at(
            &mut inputs,
            &paths,
            gate(anew, skiff_asking()),
            past + 2_000,
        );
        let handed = inputs.kept_wants.to_give(past + 2_000).len();
        let shown = skiff_want(&inputs, past + 2_000).map(|want| want["answers"]["want"].clone());
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            (answered, handed, shown),
            (None, 0, Some(json!(format!("approval@{anew}")))),
            "a gate answered while its machine was out of reach stood on; or the yes was \
             handed that gate raised anew once in reach; or that raising wasn't shown"
        );
    }

    /// One that only shows him something is its session's still with
    /// its machine out of reach, however long: the shell lists a look
    /// out of reach by its session, so said unheard too it was two
    /// rows, and a kept answer is nothing a look takes.
    #[test]
    fn what_a_session_only_shows_him_is_its_own_while_its_machine_is_out_of_reach() {
        let folder = std::env::temp_dir().join(format!("agents-kept-shown-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let shown = |mut session: Value| {
            session["presence"]["wants"] = json!({"kind": "approval", "said": "Look: Read It",
                "since": "2026-12-15T12:00:00.000Z",
                "ask": {"choices": [{"value": crate::joels::SEEN, "label": "Seen"}]}});
            Heard::Sessions(json!({"records": [session]}))
        };
        let mut inputs = Inputs::default();
        let _ = heard_at(&mut inputs, &paths, shown(skiff_asking()), NOON);
        let past = NOON + 1_000 + crate::ride::REDIAL_MS + 600_000;
        let lost = shown(skiff_out_of_reach(NOON + 1_000));
        let _ = heard_at(&mut inputs, &paths, lost, past);
        let stood = skiff_want(&inputs, past).map(|want| want["unheard"].clone());
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            stood,
            Some(Value::Null),
            "a look whose session's machine is out of reach is said unheard, or is served no more"
        );
    }

    /// Put off while its session is unheard, an ask kept says so and is
    /// kept so: no presence makes its record anew to say it, and unsaid
    /// it stayed on his list for the hour he put it off.
    #[test]
    fn an_unheard_ask_he_puts_off_says_so_and_is_kept_so() {
        let folder = std::env::temp_dir().join(format!("agents-kept-off-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let mut inputs = Inputs::default();
        let said = Heard::Sessions(json!({"records": [skiff_asking()]}));
        let _ = heard_at(&mut inputs, &paths, said, NOON);
        let gone = Heard::Sessions(json!({"gone": ["session:a"]}));
        let _ = heard_at(&mut inputs, &paths, gone, NOON + 1_000);
        let stood = skiff_want(&inputs, NOON + 1_000).expect("the ask kept of a session gone");
        assert_eq!(
            stood["putOff"],
            json!(false),
            "an ask he hasn't put off says it is: {stood}"
        );
        let known = stood["known"].as_str().unwrap_or_default().to_owned();
        let sum = stood["sum"].as_str().unwrap_or_default().to_owned();
        let at = u128::try_from(NOON + 1_500).unwrap_or(0);
        let off = Heard::PutOffWant(known, sum, at, wants::NotNow::Hour);
        let _ = heard_at(&mut inputs, &paths, off, NOON + 1_500);
        let put_off = skiff_want(&inputs, NOON + 1_500).expect("the ask he put off, kept on");
        let (read, _) = wants::kept::Kept::read(&paths.kept.with_file_name(wants::kept::FILE));
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            (
                &put_off["putOff"],
                &put_off["unheard"],
                read == inputs.kept_wants
            ),
            (&json!(true), &json!(true), true),
            "an ask he put off while its session is unheard doesn't say so, or isn't kept so"
        );
    }

    /// What he saves for later is put off with no hour: served put off
    /// and saved a day on, ringing for nothing, and kept so through its
    /// session's silence and a start of the daemon. Brought back, it
    /// needs him from the next making, and its save is said to have
    /// left by his word. Held for an hour at most, what he had saved
    /// stood among what needs him again an hour on, and nothing took a
    /// put-off back, so one he brought back stayed hidden for the rest
    /// of its hour.
    #[test]
    fn an_ask_he_saves_for_later_is_put_off_until_he_brings_it_back() {
        let folder = std::env::temp_dir().join(format!("agents-saved-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let mut inputs = Inputs::default();
        let said = Heard::Sessions(json!({"records": [skiff_asking()]}));
        let _ = heard_at(&mut inputs, &paths, said, NOON);
        let stood = skiff_want(&inputs, NOON).expect("the ask SKIFF makes");
        let known = stood["known"].as_str().unwrap_or_default().to_owned();
        let sum = stood["sum"].as_str().unwrap_or_default().to_owned();
        let not_now = |how, ms: i64| {
            let at = u128::try_from(ms).unwrap_or(0);
            Heard::PutOffWant(known.clone(), sum.clone(), at, how)
        };
        let says = |inputs: &Inputs, ms: i64| {
            let want = skiff_want(inputs, ms).unwrap_or_default();
            let said = ["putOff", "later", "rings", "unheard"];
            said.map(|part| want[part].clone())
        };
        let later = not_now(wants::NotNow::Later, NOON + 1_000);
        let _ = heard_at(&mut inputs, &paths, later, NOON + 1_000);
        let day = 24 * 3_600_000;
        let saved = [says(&inputs, NOON + 1_000), says(&inputs, NOON + day)];
        let gone = Heard::Sessions(json!({"gone": ["session:a"]}));
        let _ = heard_at(&mut inputs, &paths, gone, NOON + day);
        let unheard = says(&inputs, NOON + day);
        let file = paths.kept.with_file_name(wants::PUT_OFF_FILE);
        let on = u128::try_from(NOON + 2 * day).unwrap_or(0);
        let (read, _) = wants::PutOff::read_noting(&file, on);
        let back = not_now(wants::NotNow::Back, NOON + day + 1_000);
        let _ = heard_at(&mut inputs, &paths, back, NOON + day + 1_000);
        let brought = says(&inputs, NOON + day + 1_000);
        let (after, _) = wants::PutOff::read_noting(&file, on);
        let _ = fs::remove_dir_all(&folder);
        let (yes, no, none) = (json!(true), json!(false), Value::Null);
        assert_eq!(
            (saved, unheard, brought),
            (
                [
                    [yes.clone(), yes.clone(), no.clone(), none.clone()],
                    [yes.clone(), yes.clone(), no.clone(), none.clone()]
                ],
                [yes.clone(), yes.clone(), no.clone(), yes.clone()],
                [no.clone(), none, no, yes]
            ),
            "whether SKIFF's ask says it is put off, saved for later, ringing and unheard: \
             as he saves it and a day on; then with its session gone; then brought back"
        );
        let mut alone = wants::PutOff::default();
        let _ = alone.save(&known, &sum, 0);
        assert_eq!(
            (read == alone, after == wants::PutOff::default()),
            (true, true),
            "whether the file keeps the save a day past it, as a daemon starting then reads \
             it, and keeps nothing once he brought the ask back"
        );
    }

    /// A save leaves only as its ask does: once SKIFF's session, there,
    /// asks it no more or asks something else, the save is let go, so
    /// the same words said after need him. While the node's list is no
    /// reading, as before it first answers, nothing is read as asked
    /// no more.
    #[test]
    fn a_save_is_let_go_only_once_its_session_asks_it_no_more() {
        let folder = std::env::temp_dir().join(format!("agents-saved-left-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let asking = |words: &str| {
            let mut session = skiff_asking();
            session["presence"]["wants"]["said"] = json!(words);
            Heard::Sessions(json!({"records": [session]}))
        };
        let quiet = || {
            let mut session = skiff_asking();
            session["presence"] = json!({"addresses": ["SKIFF"]});
            Heard::Sessions(json!({"records": [session]}))
        };
        // SKIFF's ask saved, then what its session says next, a moment on.
        let then = |next: Heard| {
            let mut inputs = Inputs::default();
            let _ = heard_at(&mut inputs, &paths, asking("Which tide?"), NOON);
            let stood = skiff_want(&inputs, NOON).expect("the ask SKIFF makes");
            let known = stood["known"].as_str().unwrap_or_default().to_owned();
            let sum = stood["sum"].as_str().unwrap_or_default().to_owned();
            let at = u128::try_from(NOON + 1_000).unwrap_or(0);
            let later = Heard::PutOffWant(known, sum, at, wants::NotNow::Later);
            let _ = heard_at(&mut inputs, &paths, later, NOON + 1_000);
            let _ = heard_at(&mut inputs, &paths, next, NOON + 2_000);
            let _ = heard_at(&mut inputs, &paths, asking("Which tide?"), NOON + 3_000);
            let want = skiff_want(&inputs, NOON + 3_000).unwrap_or_default();
            (inputs.put_off.saves(), want["putOff"].clone())
        };
        let stood = [
            then(asking("Which tide?")),
            then(quiet()),
            then(asking("Which boat?")),
        ];
        // A daemon just started, the node yet to say its sessions.
        let mut started = Inputs::default();
        let _ = started.put_off.save("SKIFF question-1", "", 0);
        started.keep_wants(NOON, &paths);
        let unread = started.put_off.saves();
        let _ = heard_at(&mut started, &paths, quiet(), NOON + 1_000);
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            stood,
            [
                (true, json!(true)),
                (false, json!(false)),
                (false, json!(false))
            ],
            "whether a save stands, and whether the ask it was of is put off as its \
             session says it again: where that session said it on, said nothing of it, \
             and asked something else"
        );
        assert_eq!(
            (unread, started.put_off.saves()),
            (true, false),
            "whether a save stands before the node has said its sessions, and once it \
             says its session there asking nothing"
        );
    }

    /// SKIFF's session as the node lists one that said it ended, on the
    /// machine that made a worker machine's: no standing (a change
    /// takes the one it had away), and the last presence it said,
    /// whole, ended at `ended` and asking what `still` adds.
    fn skiff_ended(ended: &str, still: &Value) -> Value {
        let mut presence = json!({"addresses": ["SKIFF"], "ended": ended, "endChosen": true});
        for (part, said) in still.as_object().into_iter().flatten() {
            presence[part] = said.clone();
        }
        json!({"key": "session:a", "kind": "session", "here": false, "state": "ended",
            "standing": null, "presence": presence})
    }

    /// What is served of SKIFF five seconds after its session, which
    /// asked at noon, is listed anew as `last` says it: the want's
    /// kind, whether it says its session unheard, and how many things
    /// stand beside it; none where nothing is served.
    fn skiff_after(asking: &Value, last: &[Value]) -> Option<(Value, Value, usize)> {
        let folder = std::env::temp_dir().join(format!("agents-ended-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let mut inputs = Inputs::default();
        let said = Heard::Sessions(json!({"records": [asking]}));
        let _ = heard_at(&mut inputs, &paths, said, NOON);
        let said = Heard::Sessions(json!({"changed": last}));
        let _ = heard_at(&mut inputs, &paths, said, NOON + 5_000);
        let want = skiff_want(&inputs, NOON + 5_000);
        let _ = fs::remove_dir_all(&folder);
        want.map(|want| {
            let beside = want["also"].as_array().map_or(0, Vec::len);
            (want["wants"].clone(), want["unheard"].clone(), beside)
        })
    }

    /// His answer kept for SKIFF's session is let go once the node has
    /// listed that session ended by choice for six minutes: its ask,
    /// which its last word still names, goes, and a record of the
    /// answer stands saying its session ended. One whose end nobody
    /// chose may be back, and keeps the answer, its ask off his list.
    #[test]
    fn an_answer_kept_for_a_session_listed_ended_by_choice_is_let_go_six_minutes_on() {
        let asked = skiff_asking()["presence"]["wants"].clone();
        let chosen = skiff_ended("2026-12-15T12:00:03.000Z", &json!({"wants": asked}));
        let mut unchosen = chosen.clone();
        unchosen["presence"]["endChosen"] = Value::Null;
        let says = |last: Value| {
            let folder =
                std::env::temp_dir().join(format!("agents-ended-kept-{}", std::process::id()));
            let _ = fs::remove_dir_all(&folder);
            let paths = paths_in(&folder);
            let mut inputs = Inputs::default();
            let said = Heard::Sessions(json!({"records": [skiff_asking()]}));
            let _ = heard_at(&mut inputs, &paths, said, NOON);
            let said = Heard::Sessions(json!({"changed": [last.clone()]}));
            let _ = heard_at(&mut inputs, &paths, said, NOON + 5_000);
            let yes = json!({"want": "question@2026-12-15T12:00:00.000Z", "value": "ebb"});
            let kept = Heard::KeptAnswer("SKIFF".to_owned(), yes, NOON + 6_000);
            let _ = heard_at(&mut inputs, &paths, kept, NOON + 6_000);
            let hidden = skiff_want(&inputs, NOON + 6_000).is_none();
            let later = NOON + 5_000 + 360_000;
            let said = Heard::Sessions(json!({"changed": [last]}));
            let _ = heard_at(&mut inputs, &paths, said, later);
            let _ = fs::remove_dir_all(&folder);
            let records = inputs.kept_wants.ungiven().records();
            let why = records.first().map(|one| one["answerRefused"].clone());
            (hidden, skiff_want(&inputs, later).is_none(), why)
        };
        assert_eq!(
            (says(chosen), says(unchosen)),
            (
                (true, true, Some(json!("its session ended"))),
                (true, true, None)
            ),
            "an answer kept for a session listed ended, by choice and not, as (whether \
             its ask was off his list once he answered, whether it is six minutes on, \
             what a record of the answer says then of why it wasn't given)"
        );
    }

    /// An answer of his that reached nobody is served by every making
    /// as a record of its own kind, under its key, until he clears it:
    /// the loop is then told, and the next making, a light one too,
    /// serves it no more.
    #[test]
    fn an_answer_that_reached_nobody_is_served_until_he_clears_it() {
        let folder = std::env::temp_dir().join(format!("agents-ungiven-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let mut inputs = Inputs::default();
        let why = "no session goes by YAWL";
        let want = "question@2026-12-15T12:00:00.000Z";
        let answer = json!({"want": want, "value": "ebb", "unreached": why});
        let kept = Heard::KeptAnswer("YAWL".to_owned(), answer, NOON);
        let _ = heard_at(&mut inputs, &paths, kept, NOON);
        let key = format!("answer-ungiven:agents:YAWL:{want}:{NOON}");
        let mut served = crate::served::Served::default();
        served.take(inputs.made_as(u128::try_from(NOON + 1).unwrap_or(0)));
        let shown = served
            .get(&key)
            .map(|one| (one["kind"].clone(), one["answerRefused"].clone()));
        let records = inputs.kept_wants.ungiven();
        let cleared = records.cleared(std::slice::from_ref(&key)).ok();
        let moved = inputs.hear(Heard::UngivenRead, &paths);
        let light = inputs.made_light(u128::try_from(NOON + 2).unwrap_or(0), &served);
        let gone = light.map(|made| {
            served.take(made);
            served.get(&key).is_none()
        });
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            (shown, cleared, moved, gone),
            (
                Some((json!("answer-ungiven"), json!(why))),
                Some(1),
                true,
                Some(true)
            ),
            "an answer that reached nobody, as (the kind and why a making serves under \
             its key, how many his clearing took, whether the loop makes the rows \
             again, whether a light making then serves it no more)"
        );
    }

    /// What SKIFF asks is let go once the node lists its session ended
    /// by a last word that names the ask no more: the session took it
    /// back as it ended for good, and three such rows stood on his list
    /// with nobody to take an answer (2026-12-16). One the last word
    /// still names stands, unheard; so does one asked since that end,
    /// which is another session's; and one a session running under the
    /// address says, whose word is the newer; and one the word names
    /// as held for a wake, which a session started again raises anew.
    /// A record closed says the same as one of no standing.
    #[test]
    fn an_ask_its_session_took_back_as_it_ended_is_let_go() {
        let after = "2026-12-15T12:00:03.000Z";
        let asked = skiff_asking()["presence"]["wants"].clone();
        let naming = json!({"wants": asked});
        let holding = json!({"heldAsks": [{"want": "question@2026-12-15T12:00:00.000Z",
            "raised": 1}]});
        let none = json!({});
        let mut closed = skiff_ended(after, &none);
        closed["standing"] = json!("closed");
        let mut running = skiff_asking();
        running["key"] = json!("session:b");
        // An end nobody chose, as a session beginning again says one.
        let mut unchosen = skiff_ended(after, &none);
        unchosen["presence"]["endChosen"] = Value::Null;
        // Its own session heard no more, and another's chosen end.
        let unheard = json!({"key": "session:a", "standing": "closed", "presence": null});
        let mut another = skiff_ended(after, &none);
        another["key"] = json!("session:b");
        let stands = Some((json!("question"), json!(true), 0));
        assert_eq!(
            (
                skiff_after(&skiff_asking(), &[skiff_ended(after, &none)]),
                skiff_after(&skiff_asking(), &[closed]),
                skiff_after(&skiff_asking(), &[skiff_ended(after, &naming)]),
                skiff_after(&skiff_asking(), &[skiff_ended(after, &holding)]),
                skiff_after(
                    &skiff_asking(),
                    &[skiff_ended("2026-12-15T11:59:00.000Z", &none)]
                ),
                skiff_after(&skiff_asking(), &[skiff_ended(after, &none), running]),
                skiff_after(&skiff_asking(), &[unchosen]),
                skiff_after(&skiff_asking(), &[unheard, another]),
            ),
            (
                None,
                None,
                stands.clone(),
                stands.clone(),
                stands.clone(),
                Some((json!("question"), Value::Null, 0)),
                stands.clone(),
                stands,
            ),
            "what is served of an ask once its session is listed ended, as (kind, unheard, \
             how many beside), by a last word: naming it no more, the same of a closed \
             record, naming it still, naming it held for a wake, said before it was \
             asked, with a session running under the address that says it, saying no \
             end was chosen, and the word of another session than asked it"
        );
    }

    /// A session that ends for good settles what waited on his yes and
    /// leaves its question in its last word (the harness): the yes is
    /// taken back and the question stands, served first, unheard, as
    /// the very ask it was beside.
    #[test]
    fn a_question_its_ended_session_still_names_stands_as_its_approval_goes() {
        let question = json!({"kind": "question", "said": "Which tide?", "forPerson": true,
            "since": "2026-12-15T12:00:01.000Z",
            "ask": {"choices": [{"value": "ebb", "label": "Ebb"}]}});
        let approval = json!({"kind": "approval", "said": "Land it?", "forPerson": true,
            "since": "2026-12-15T12:00:00.000Z",
            "ask": {"choices": [{"value": "yes", "label": "Yes"}]}});
        let asking = json!({"key": "session:a", "standing": "running",
            "presence": {"addresses": ["SKIFF"], "wants": approval,
                "wanting": [approval, question]}});
        let both = skiff_after(&asking, &[]);
        let last = json!({"wants": question, "wanting": [question]});
        let ended = skiff_ended("2026-12-15T12:00:03.000Z", &last);
        // A look with choices is the harness's to resolve: no last
        // word names one, so none is taken back for being unnamed.
        let look = json!({"kind": "look", "said": "The page", "forPerson": true,
            "since": "2026-12-15T12:00:01.000Z",
            "ask": {"choices": [{"value": "keep", "label": "Keep It"}]}});
        let looking = json!({"key": "session:a", "standing": "running",
            "presence": {"addresses": ["SKIFF"], "wants": approval,
                "wanting": [approval, look]}});
        let emptied = skiff_ended("2026-12-15T12:00:03.000Z", &json!({}));
        assert_eq!(
            (
                both,
                skiff_after(&asking, &[ended]),
                skiff_after(&looking, &[emptied])
            ),
            (
                Some((json!("approval"), Value::Null, 1)),
                Some((json!("question"), json!(true), 0)),
                Some((json!("look"), json!(true), 0))
            ),
            "what is served of a session asking his yes and a question, as (kind, \
             unheard, how many beside), while it runs and once its last word names the \
             question alone; and of one asking his yes and a look with choices, once \
             its last word names nothing"
        );
    }

    /// What SKIFF asks says since when no session record has named
    /// SKIFF, once the node's listing, read whole, has named none for a
    /// quarter of an hour, and stands on unheard all the same: absence
    /// alone ends no ask, a machine stopped for a night showing the
    /// same, but three rows of ended sessions stood on his list saying
    /// only that their session wasn't heard (2026-12-16). It says
    /// nothing short of the quarter hour, which a session moving or
    /// started again comes back inside, nor while the node's watch is
    /// away, whose last list is no reading of who is left.
    #[test]
    fn an_ask_no_whole_listing_names_says_since_when_and_stands_on() {
        let folder = std::env::temp_dir().join(format!("agents-unlisted-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let quarter = 15 * 60_000;
        let kelp = |heard: i64| {
            Heard::Sessions(
                json!({"changed": [{"key": "session:b", "standing": "running",
                "heard": heard, "presence": {"addresses": ["KELP"]}}]}),
            )
        };
        let since = |inputs: &Inputs, ms: i64| {
            skiff_want(inputs, ms)
                .map(|want| (want["unheard"].clone(), want["unlistedSince"].clone()))
        };
        let left = |away: bool| {
            let mut inputs = Inputs::default();
            let said = Heard::Sessions(json!({"records": [skiff_asking()]}));
            let _ = heard_at(&mut inputs, &paths, said, NOON);
            let gone = Heard::Sessions(json!({"gone": ["session:a"]}));
            let _ = heard_at(&mut inputs, &paths, gone, NOON + 1_000);
            if away {
                let hung_up = Stands::Away("ended: the daemon hung up".to_owned());
                let _ = heard_at(
                    &mut inputs,
                    &paths,
                    Heard::SessionsStand(hung_up),
                    NOON + 2_000,
                );
            }
            let within = NOON + quarter;
            let _ = heard_at(&mut inputs, &paths, kelp(1), within);
            let short = since(&inputs, within);
            let past = NOON + 1_000 + quarter;
            let _ = heard_at(&mut inputs, &paths, kelp(2), past);
            (short, since(&inputs, past))
        };
        let (listed, away) = (left(false), left(true));
        let _ = fs::remove_dir_all(&folder);
        let unsaid = Some((json!(true), Value::Null));
        assert_eq!(
            (listed, away),
            (
                (
                    unsaid.clone(),
                    Some((json!(true), json!("2026-12-15T12:00:01.000Z")))
                ),
                (unsaid.clone(), unsaid)
            ),
            "an ask whose session left a whole listing, as (unheard, unlisted since) a second \
             short of the quarter hour and at it, then the same with the node's watch away"
        );
    }

    /// What a session asks him is served on, saying its session is
    /// unheard, once the node says that session no more, and is read
    /// back by a daemon started again; his answer to it then takes it
    /// out of what is served and is marked to hand the node as the
    /// session says the ask again, which shows it to him no more
    /// (wants/kept.rs). Made from a presence alone, the record left
    /// with its session's, and a question was off his list for the
    /// seven minutes of a session's move (2026-12-15).
    #[test]
    fn what_a_session_asks_stands_and_is_answered_while_the_node_says_it_no_more() {
        let folder = std::env::temp_dir().join(format!("agents-kept-wants-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let noon = NOON;
        let asking = skiff_asking();
        let want = skiff_want;
        let heard = |inputs: &mut Inputs, said: Heard, ms: i64| heard_at(inputs, &paths, said, ms);
        let mut inputs = Inputs::default();
        let said = Heard::Sessions(json!({"records": [asking.clone()]}));
        let _ = heard(&mut inputs, said, noon);
        let asked = want(&inputs, noon).expect("a want served of a session that asks");
        assert!(
            asked["unheard"].is_null(),
            "a session heard was said unheard: {asked}"
        );

        let gone = Heard::Sessions(json!({"gone": ["session:a"]}));
        let _ = heard(&mut inputs, gone, noon + 1_000);
        let stood = want(&inputs, noon + 1_000).expect("the ask left with its session's record");
        assert_eq!(
            (
                &stood["unheard"],
                &stood["rings"],
                &stood["known"],
                &stood["asked"]
            ),
            (
                &json!(true),
                &json!(false),
                &asked["known"],
                &asked["asked"]
            ),
            "the ask kept says its session unheard, rings for nothing and is the ask it was"
        );
        let file = paths.kept.with_file_name(wants::kept::FILE);
        let (read, _) = wants::kept::Kept::read(&file);
        assert_eq!(
            read, inputs.kept_wants,
            "a daemon started again reads otherwise than is held"
        );

        let answer = json!({"want": asked["answers"]["want"], "value": "ebb"});
        let kept = Heard::KeptAnswer("SKIFF".to_owned(), answer, noon + 2_000);
        let _ = heard(&mut inputs, kept, noon + 2_000);
        assert_eq!(
            (
                want(&inputs, noon + 2_000),
                inputs.kept_wants.to_give(noon + 2_000)
            ),
            (None, Vec::new()),
            "an ask he answered stood on, or his answer was handed to a session unheard"
        );

        let back = Heard::Sessions(json!({"records": [asking]}));
        let _ = heard(&mut inputs, back, noon + 3_000);
        assert_eq!(
            want(&inputs, noon + 3_000),
            None,
            "an ask he answered was shown again"
        );
        let give = inputs.kept_wants.to_give(noon + 3_000);
        assert_eq!(
            give.len(),
            1,
            "his answer wasn't handed as its session said the ask again"
        );
        let steer = wants::handed_of(&give[0].ask, &give[0].record, 0);
        let steer = steer
            .expect("an answer")
            .expect("one the ask as said now takes");
        assert_eq!(
            (
                &steer["address"],
                &steer["steer"]["value"],
                &steer["steer"]["want"]
            ),
            (&json!("SKIFF"), &json!("ebb"), &asked["answers"]["want"]),
            "the steer handed the node isn't his answer to that ask"
        );
        let took = Heard::WantGiven("SKIFF".to_owned(), wants::kept::Gave::Took);
        let _ = heard(&mut inputs, took, noon + 4_000);
        assert_eq!(
            want(&inputs, noon + 4_000),
            None,
            "the ask was shown again once the node took his answer for its session"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// His answer kept for a session that comes back asking it no more
    /// goes as words only once that session stands quiet: not while it
    /// wants an action, which no record is made of and which may be a
    /// gate, nor while it is parked, and as one talk a minute after it
    /// runs wanting nothing. A session that has ended holds nobody
    /// back: the words go to one that runs quiet at its address, as its
    /// quest's next one does, and to nobody while only the ended one
    /// says a presence there or the one running wants something
    /// (wants/kept.rs).
    #[test]
    fn words_go_to_a_session_back_only_once_it_runs_wanting_nothing() {
        let folder = std::env::temp_dir().join(format!("agents-kept-words-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let heard = |inputs: &mut Inputs, said: Heard, ms: i64| heard_at(inputs, &paths, said, ms);
        let mut inputs = Inputs::default();
        let asking = Heard::Sessions(json!({"records": [skiff_asking()]}));
        let _ = heard(&mut inputs, asking, NOON);
        let gone = Heard::Sessions(json!({"gone": ["session:a"]}));
        let _ = heard(&mut inputs, gone, NOON + 1_000);
        let answer = json!({"want": "question@2026-12-15T12:00:00.000Z", "value": "ebb"});
        let kept = Heard::KeptAnswer("SKIFF".to_owned(), answer, NOON + 2_000);
        let _ = heard(&mut inputs, kept, NOON + 2_000);

        let one = |key: &str, standing: &str, presence: &Value| {
            let key = format!("session:{key}");
            json!({"key": key, "standing": standing, "presence": presence})
        };
        let acting = json!({"addresses": ["SKIFF"], "wants": {"kind": "action"}});
        let quiet = json!({"addresses": ["SKIFF"]});
        let ended = one("a", "closed", &quiet);
        let mut at = NOON + 3_000;
        for (records, talks, stood) in [
            (
                json!([one("a", "running", &acting)]),
                0,
                "ran wanting an action",
            ),
            (json!([one("a", "parked", &quiet)]), 0, "was parked"),
            (
                json!([one("a", "running", &quiet)]),
                1,
                "ran wanting nothing",
            ),
            (json!([ended]), 0, "had ended, nobody else there"),
            (
                json!([ended, one("b", "running", &acting)]),
                0,
                "had ended, the next one there wanting an action",
            ),
            (
                json!([ended, one("b", "running", &quiet)]),
                1,
                "had ended, the next one there running quiet",
            ),
        ] {
            let back = || Heard::Sessions(json!({"records": records}));
            let _ = heard(&mut inputs, back(), at);
            at += 61_000;
            let _ = heard(&mut inputs, back(), at);
            let give = inputs.kept_wants.to_give(at);
            let said = give.iter().filter(|give| give.ask["ask"] == "talk").count();
            assert_eq!(
                (give.len(), said),
                (talks, talks),
                "a minute after its session {stood}"
            );
            at += 1_000;
        }
        let _ = fs::remove_dir_all(&folder);
    }

    /// The shell's word that he read a session's answer is said in the
    /// talk's own file, where the session asks him at length as where
    /// it asks in a line: its Talk, Go To and Switch say that word as
    /// its drawer's stay does, and refused for one asking at length
    /// they marked nothing read.
    #[test]
    fn an_answer_he_read_is_said_so_whatever_its_session_asks() {
        let folder = std::env::temp_dir().join(format!("agents-folded-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let replied = "{\"stage\":\"replied\",\"text\":\"Yes.\"}\n";
        let session = |address: &str, wants: Value| {
            json!({"key": format!("session:{address}"), "standing": "running", "here": true,
                "presence": {"addresses": [address], "session": format!("s-{address}"),
                    "wants": wants}})
        };
        let talk = |address: &str| {
            json!({"key": format!("talk:{address}/talk-1"), "address": address, "id": "talk-1",
                "lines": [{"stage": "delivered", "from": "joel", "text": "still lit?"},
                    {"stage": "replied", "text": "Yes."}]})
        };
        let mut inputs = Inputs::default();
        inputs.sessions.took(&json!({"records": [
            session("SKIFF", json!({"kind": "question", "said": "Which way?",
                "asked": "Left or right?\n\nWhich way?"})),
            session("MAST", json!({"kind": "question", "said": "Which way?"}))]}));
        inputs
            .talks
            .took(&json!({"records": [talk("SKIFF"), talk("MAST")]}));
        let file = |address: &str| {
            paths
                .steer
                .join(address)
                .join("replies")
                .join("talk-1.jsonl")
        };
        for address in ["SKIFF", "MAST"] {
            fs::create_dir_all(file(address).parent().expect("its folder")).expect("made");
            fs::write(file(address), replied).expect("written");
            inputs.hear(Heard::Opened(address.to_owned(), 1_794_414_593_809), &paths);
        }
        let lines = |address: &str| fs::read_to_string(file(address)).expect("its lines");
        let said = (lines("SKIFF"), lines("MAST"));
        fs::remove_dir_all(&folder).expect("cleaned");
        let read = |lines: &str| lines.contains("\"stage\":\"read\"");
        assert_eq!(
            (read(&said.0), read(&said.1)),
            (true, true),
            "an answer he read isn't said so: of one asking at length, then of one in a line"
        );
    }

    #[test]
    fn what_joel_says_of_the_sessions_to_reopen_is_kept() {
        let folder = std::env::temp_dir().join(format!("agents-kept-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        let paths = paths_in(&folder);
        fs::write(
            &paths.restore,
            r#"{"boot": "the-last", "sessions": [{"id": "01-a", "cwd": "/tmp"}]}"#,
        )
        .expect("the restore list");
        let mut inputs = Inputs::default();
        inputs.hear(Heard::Files(paths.all()), &paths);
        inputs.hear(Heard::PutOff, &paths);
        inputs.hear(Heard::Forget("01-a".into()), &paths);
        let kept = Kept {
            put_off: "the-last".into(),
            forgotten: vec!["01-a".into()],
            shut: vec![],
        };
        assert_eq!(
            inputs.kept, kept,
            "the boot offered put off, and the one forgotten"
        );
        assert_eq!(Kept::read(&paths.kept), kept, "written for the next start");
        let _ = fs::remove_dir_all(&folder);
    }

    // A row made of the node's record is one the file names no more, so
    // forgetting it against the file alone forgot nothing.
    #[test]
    fn one_the_node_holds_in_no_window_is_forgotten_as_the_files_own_is() {
        let folder = std::env::temp_dir().join(format!("agents-forgets-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        let paths = paths_in(&folder);
        fs::write(&paths.restore, r#"{"boot": "the-last", "sessions": []}"#)
            .expect("the restore list");
        let mut inputs = Inputs::default();
        inputs.hear(Heard::Files(paths.all()), &paths);
        inputs.boot = "this-one".into();
        inputs.arrangement = Arrangement::of(&json!({"v": 1, "boots": {"the-last": {
            "s-held": {"workspace": 2, "column": 1}
        }}}));
        inputs.sessions.took(&json!({"changed": [
            {"key": "session:h", "standing": "running", "here": true, "held": "hold-7",
             "presence": {"addresses": ["HELD01"], "session": "s-held", "cwd": "/tmp"}}
        ]}));
        let offered = |inputs: &Inputs| {
            inputs
                .reopens()
                .iter()
                .any(|one| one["key"] == "reopen:agents:s-held")
        };
        assert!(offered(&inputs), "offered by the node's record alone");
        inputs.hear(Heard::Forget("s-held".into()), &paths);
        assert_eq!(
            (inputs.kept.forgotten.clone(), offered(&inputs)),
            (vec!["s-held".to_owned()], false),
            "he forgets it, and it is offered no more"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    // His laptop fell from wire to wifi, the windows he had on two rooms'
    // sessions shut, and nothing said which they were (Joel, 2026-12-09).
    #[test]
    fn a_window_shut_under_a_session_elsewhere_is_offered_until_its_joined_again() {
        let folder = std::env::temp_dir().join(format!("agents-shut-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        let paths = paths_in(&folder);
        let mut inputs = Inputs::default();
        let session = |id: &str, address: &str, here: bool| {
            json!({"key": format!("session:{id}"), "standing": "running", "here": here,
                "machine": "harbour", "attach": ["mycelium", "attach", id],
                "presence": {"session": id, "addresses": [address]}})
        };
        let both = [
            session("r-skiff", "SKIFF1", false),
            session("s-near", "NEAR02", true),
        ];
        inputs.hear(Heard::Sessions(json!({"records": both})), &paths);
        let offered = |inputs: &Inputs| -> Vec<String> {
            inputs
                .reopens()
                .iter()
                .filter_map(|one| one["session"]["id"].as_str().map(str::to_owned))
                .collect()
        };
        // Only one the node says another machine runs is kept: no ask
        // names a session into what Reopen runs.
        let heard: Vec<bool> = ["NEAR02", "NOBODY", "SKIFF1"]
            .into_iter()
            .map(|address| inputs.hear(Heard::JoinShut(address.into(), 1_796_779_447_000), &paths))
            .collect();
        assert_eq!(heard, [false, false, true]);
        assert_eq!(offered(&inputs), ["r-skiff"]);
        let kept = Kept::read(&paths.kept);
        assert_eq!(kept, inputs.kept, "written for the next start");
        assert_eq!(
            (
                kept.shut[0].get("attach"),
                &inputs.reopens()[0]["session"]["attach"]
            ),
            (None, &json!(["mycelium", "attach", "r-skiff"])),
            "the node's words as it's offered, none kept and none an ask's"
        );
        // Joined again it's offered no more, and the file says so.
        assert!(
            !inputs.hear(Heard::Joined("NEAR02".into()), &paths),
            "one never kept changes nothing"
        );
        assert!(
            inputs.hear(Heard::Joined("SKIFF1".into()), &paths),
            "the one kept is let go"
        );
        assert_eq!(offered(&inputs), Vec::<String>::new());
        assert_eq!(Kept::read(&paths.kept), Kept::default());
        // Shut again and ended where it ran, it's offered no more either.
        assert!(
            inputs.hear(Heard::JoinShut("SKIFF1".into(), 1_796_779_448_000), &paths),
            "shut again it's kept again"
        );
        assert_eq!(offered(&inputs), ["r-skiff"]);
        let mut closed = session("r-skiff", "SKIFF1", false);
        closed["standing"] = json!("closed");
        inputs.hear(Heard::Sessions(json!({"changed": [closed]})), &paths);
        assert_eq!(offered(&inputs), Vec::<String>::new());
        assert_eq!(
            Kept::read(&paths.kept),
            Kept::default(),
            "one that ended is let go, and the file says so"
        );
        // One the node only stops saying is hidden, and offered again
        // once it's said again: a record may leave with a machine lost.
        let skiff = session("r-skiff", "SKIFF1", false);
        inputs.hear(Heard::Sessions(json!({"changed": [skiff.clone()]})), &paths);
        assert_eq!(offered(&inputs), Vec::<String>::new(), "not back by itself");
        assert!(
            inputs.hear(Heard::JoinShut("SKIFF1".into(), 1_796_779_449_000), &paths),
            "shut a third time"
        );
        inputs.hear(
            Heard::Sessions(json!({"gone": ["session:r-skiff"]})),
            &paths,
        );
        assert_eq!(
            offered(&inputs),
            Vec::<String>::new(),
            "hidden while unsaid"
        );
        inputs.hear(Heard::Sessions(json!({"changed": [skiff]})), &paths);
        assert_eq!(offered(&inputs), ["r-skiff"], "and back with its record");
        let _ = fs::remove_dir_all(&folder);
    }

    // The daemon starts again at each switch and takes asks before the
    // node has answered, so a cut the shell said again at its hello was
    // placed against no sessions, refused, and never offered (#9073's
    // round).
    #[test]
    fn a_window_told_shut_before_the_node_says_its_sessions_is_held_until_it_has() {
        let folder = std::env::temp_dir().join(format!("agents-held-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        let paths = paths_in(&folder);
        let mut inputs = Inputs::default();
        let session = |id: &str, address: &str, state: &str| {
            json!({"key": format!("session:{id}"), "standing": "running", "here": false,
                "machine": "harbour", "attach": ["mycelium", "attach", id], "state": state,
                "presence": {"session": id, "addresses": [address]}})
        };
        let offered = |inputs: &Inputs| -> Vec<String> {
            let id = |one: &Value| one["session"]["id"].as_str().map(str::to_owned);
            inputs.reopens().iter().filter_map(id).collect()
        };
        let heard: Vec<bool> = ["SKIFF1", "NOBODY", "DORY02", "LOST03"]
            .into_iter()
            .map(|address| inputs.hear(Heard::JoinShut(address.into(), 1_796_779_447_000), &paths))
            .collect();
        assert_eq!(heard, [false; 4], "none can be placed yet");
        assert_eq!(Kept::read(&paths.kept), Kept::default(), "and none is kept");
        // One joined again before the node answers is no cut by then.
        inputs.hear(Heard::Joined("DORY02".into()), &paths);
        let all = [
            session("r-skiff", "SKIFF1", "running"),
            session("r-dory", "DORY02", "running"),
            session("r-lost", "LOST03", "unreachable"),
        ];
        assert!(
            inputs.hear(Heard::Sessions(json!({"records": all})), &paths),
            "placed as the node says its sessions"
        );
        // The one out of reach is kept and waits unseen, its record's
        // words unrun; in reach again, it's offered.
        assert_eq!(offered(&inputs), ["r-skiff"]);
        let kept = Kept::read(&paths.kept);
        let ids: Vec<&str> = kept
            .shut
            .iter()
            .filter_map(|one| one["id"].as_str())
            .collect();
        assert_eq!(ids, ["r-skiff", "r-lost"], "written for the next start");
        let back = session("r-lost", "LOST03", "running");
        inputs.hear(Heard::Sessions(json!({"changed": [back]})), &paths);
        assert_eq!(offered(&inputs), ["r-lost", "r-skiff"]);
        // Once the node has said its sessions, one it names none at is
        // none, as before.
        assert!(
            !inputs.hear(Heard::JoinShut("LATER4".into(), 1_796_779_448_000), &paths),
            "none is held once the node has said its sessions"
        );
        let late = session("r-later", "LATER4", "running");
        inputs.hear(Heard::Sessions(json!({"changed": [late]})), &paths);
        assert_eq!(offered(&inputs), ["r-lost", "r-skiff"]);
        let _ = fs::remove_dir_all(&folder);
    }

    // A presence keeps a session's newest five landings, and the node
    // serves the landing records of this machine's sessions alone, so one
    // by a session elsewhere left Landed and To Try five landings on.
    #[test]
    fn a_landing_said_in_a_presence_outlives_the_five_it_keeps() {
        let folder = std::env::temp_dir().join(format!("agents-seen-heard-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let now = i64::try_from(clock::now_ms()).expect("a time");
        let landing = |number: i64| {
            json!({"ref": format!("o#{number}"), "what": format!("Change {number}"),
                "person": "Open Agents and try the new bar.", "at": now - 600_000 + number})
        };
        let said = |landings: Vec<Value>| {
            Heard::Sessions(json!({"changed": [{"key": "session:p", "presence": {
                "addresses": ["P"], "session": "s-p", "landings": landings}}]}))
        };
        let mut inputs = Inputs::default();
        inputs.hear(
            Heard::Sessions(
                json!({"records": [{"key": "session:p", "standing": "running",
                "here": false, "presence": {"addresses": ["P"], "session": "s-p",
                "landings": [landing(1)]}}]}),
            ),
            &paths,
        );
        inputs.hear(said(vec![landing(3), landing(2)]), &paths);
        let moved = [
            inputs.hear(said((4..=8).rev().map(landing).collect()), &paths),
            inputs.hear(said((4..=8).rev().map(landing).collect()), &paths),
        ];
        assert_eq!(
            moved,
            [true, false],
            "new landings move the rows, and the same presence said again moves none"
        );
        // The node serves one of them too, as it does a landing of this
        // machine's sessions, which is still the one landing.
        let mut served = landing(8);
        served["key"] = json!("landing:s-p:o#8");
        served["session"] = json!("s-p");
        inputs.hear(Heard::Landings(json!({"records": [served]})), &paths);
        let (records, _) = inputs.landed();
        let of = |kind: &str| -> Vec<bool> {
            let first = format!("s-p o#1 {}", now - 600_000 + 1);
            records
                .iter()
                .filter(|one| one["kind"] == kind)
                .map(|one| one["key"].as_str().is_some_and(|key| key.ends_with(&first)))
                .collect()
        };
        assert_eq!(
            (
                of("landed").len(),
                of("landed").iter().filter(|first| **first).count(),
                of("try").iter().filter(|first| **first).count()
            ),
            (8, 1, 1),
            "the first landing, in Landed once and waiting in To Try, seven landings on"
        );
        let kept = Seen::read(&Seen::beside(&paths.landed));
        assert_eq!(
            kept.records().count(),
            8,
            "each landing seen is written for the next start"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    // A landing a session held says is told at the watch's pace, as
    // its step is (weighed.rs's `PACED`). Made whole for at once, it
    // was what most often moved the rows by more than the sessions'
    // fields at rest (journal, 2026-12-18). It is kept as it is heard
    // all the same, so the whole making owed serves it.
    #[test]
    fn a_landing_seen_is_kept_as_heard_and_made_at_the_pace() {
        let folder = std::env::temp_dir().join(format!("agents-seen-paced-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let now = i64::try_from(clock::now_ms()).expect("a time");
        let said = |listed: &str, step: &str, landings: &[i64]| {
            let landing = |one: &i64| {
                json!({"ref": format!("o#{one}"), "what": "A change",
                    "person": "Open Agents and try the new bar.", "at": now + one})
            };
            let landings: Vec<Value> = landings.iter().map(landing).collect();
            Heard::Sessions(json!({listed: [{"key": "session:p", "standing": "running",
                "here": false, "presence": {"addresses": ["P"], "session": "s-p",
                "step": step, "landings": landings}}]}))
        };
        let mut inputs = Inputs::default();
        let (mut still, mut floor) = (Still::default(), Floor::default());
        let start = Instant::now();
        // What a turn made `after` ms on, a watch next told `told_in` ms
        // later: whether a making ran, whether the sessions moved by
        // more than their fields, whether the move was left to the
        // pace, and how many landings Landed reads.
        let mut turn = |said: Option<Heard>, (after, told_in): (u64, u64)| {
            floor.paced(Some(Duration::from_millis(told_in)));
            let at = (start + Duration::from_millis(after), now);
            let said = said.into_iter().collect();
            let made = inputs.weighed(said, (&mut still, &mut floor), &paths, at);
            let (records, _) = inputs.landed();
            let landed = records.iter().filter(|one| one["kind"] == "landed");
            let found = &inputs.weighing;
            (made.is_some(), found.beside, found.left, landed.count())
        };
        let listed = turn(Some(said("records", "reading", &[-2_000])), (0, 10_000));
        let seen = turn(
            Some(said("changed", "writing", &[-1_000, -2_000])),
            (2_000, 8_000),
        );
        let paced = turn(None, (9_500, 500));
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            (listed, seen, paced),
            (
                (true, true, false, 1),
                (false, false, true, 2),
                (true, false, false, 2)
            ),
            "the sessions first listed are made for at once; a landing one of them \
             says then, with a step, makes nothing, is left to the pace and is \
             read by Landed all the same; and the whole making owed is made as \
             the watch is next told"
        );
    }

    #[test]
    fn what_joel_reads_of_the_landings_is_kept() {
        let folder = std::env::temp_dir().join(format!("agents-landed-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        let paths = paths_in(&folder);
        let mut inputs = Inputs::default();
        inputs.hear(
            Heard::Landings(json!({"records": [{"key": "landing:s:o#1", "session": "s",
                "ref": "o#1", "at": "2026-11-11T01:00:00Z", "what": "One"}]})),
            &paths,
        );
        inputs.hear(
            Heard::Read(vec!["s o#1 2026-11-11T01:00:00Z".into(), "gone".into()], 7),
            &paths,
        );
        let (records, _) = inputs.landed();
        assert_eq!(records[0]["landed"]["read"], 7, "read when Joel read it");
        assert_eq!(
            crate::landed::Reading::read(&paths.landed),
            Some(inputs.read.clone()),
            "written for the next start"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    // On 17 December 2026 a read named three keys no landing had: three
    // marks of nothing were written and sixteen older ones let go.
    #[test]
    fn a_read_of_no_landing_writes_nothing_and_lets_nothing_go() {
        let folder =
            std::env::temp_dir().join(format!("agents-read-nothing-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let mut inputs = Inputs::default();
        inputs.hear(
            Heard::Landings(json!({"records": [{"key": "landing:s:o#1", "session": "s",
                "ref": "o#1", "at": "2026-11-11T01:00:00Z", "what": "One"}]})),
            &paths,
        );
        inputs.read.at.insert("an older one".into(), Some(1));
        let before = inputs.read.clone();
        let sent = vec![
            "landed:agents:s o#1 2026-11-11T01:00:00Z".to_owned(),
            "s o#1".to_owned(),
        ];
        let moved = inputs.hear(Heard::Read(sent, 7), &paths);
        assert_eq!(
            (
                moved,
                &inputs.read,
                crate::landed::Reading::read(&paths.landed)
            ),
            (false, &before, None),
            "a read of keys no landing has moved the rows, changed what he read or wrote \
             the file"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// A session at `address` going by `id`, as the node says it, its
    /// presence saying it landed `landings` and withdrew `withdrawn`.
    fn landing_session(id: &str, address: &str, landings: &Value, withdrawn: &Value) -> Value {
        json!({"key": format!("session:{address}"), "standing": "running", "here": false,
            "presence": {"addresses": [address], "session": id, "landings": landings,
                "landingsWithdrawn": withdrawn}})
    }

    /// Each landing served, by its ref, when he read it and when it was
    /// withdrawn; and the refs of those waiting in To Try.
    fn landings_and_tries(inputs: &Inputs) -> (Vec<Value>, Vec<Value>) {
        let (records, _) = inputs.landed();
        let of = |kind: &'static str| records.iter().filter(move |one| one["kind"] == kind);
        let rows = of("landed")
            .map(|one| &one["landed"])
            .map(|one| json!([one["ref"], one["read"], one["withdrawn"].is_number()]));
        let tries = of("try")
            .filter(|one| one["try"]["read"].is_null())
            .filter_map(|one| {
                records
                    .iter()
                    .find(|row| row["key"] == one["try"]["landing"])
            })
            .map(|row| row["landed"]["ref"].clone());
        (rows.collect(), tries.collect())
    }

    // Until 17 December 2026 a landing left his list only by his reading
    // it, so a session took three of its own off by sending his read.
    #[test]
    fn a_landing_its_own_session_withdraws_leaves_to_try_with_nothing_read() {
        let folder = std::env::temp_dir().join(format!("agents-withdrawn-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let now = i64::try_from(clock::now_ms()).expect("a time");
        let landing = |number: i64| {
            json!({"ref": format!("o#{number}"), "what": format!("Change {number}"),
                "person": "Open Agents and try the new bar.", "at": now - 600_000 + number})
        };
        let withdraws = |number: i64| {
            json!([{"ref": format!("o#{number}"), "at": now - 600_000 + number,
                "withdrawn": clock::text_of(now - 60_000)}])
        };
        let both = json!([landing(2), landing(1)]);
        let mut inputs = Inputs::default();
        let theirs = landing_session("s-p", "P", &both, &json!([]));
        inputs.hear(Heard::Sessions(json!({"records": [theirs]})), &paths);
        assert_eq!(
            landings_and_tries(&inputs).1,
            [json!("o#2"), json!("o#1")],
            "both landings wait in To Try before either is withdrawn"
        );
        // Another session names the second landing, which isn't its own.
        let other = landing_session("s-q", "Q", &json!([]), &withdraws(2));
        let theirs = landing_session("s-p", "P", &both, &withdraws(1));
        let said = || Heard::Sessions(json!({"changed": [theirs.clone(), other.clone()]}));
        let moved = [inputs.hear(said(), &paths), inputs.hear(said(), &paths)];
        assert_eq!(
            moved,
            [true, false],
            "a withdrawal moves the rows once, and said again moves none"
        );
        assert_eq!(
            landings_and_tries(&inputs),
            (
                vec![json!(["o#2", null, false]), json!(["o#1", null, true])],
                vec![json!("o#2")]
            ),
            "the landing its own session withdrew says so, unread, and waits no more; the \
             one another session named still waits"
        );
        let kept = crate::landed::Reading::read(&paths.landed).expect("written");
        let first = format!("s-p o#1 {}", now - 600_000 + 1);
        assert_eq!(
            (&kept, kept.at.len(), kept.withdrawn.get(&first)),
            (&inputs.read, 0, Some(&(now - 60_000))),
            "written for the next start as withdrawn when its session says, and nowhere \
             as read"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_withdrawal_heard_before_its_landing_is_kept_once_the_node_says_the_landing() {
        let folder = std::env::temp_dir().join(format!("agents-withdrew-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let at = "2026-11-11T01:00:00Z";
        let withdrawn = json!([{"ref": "o#9", "at": at, "withdrawn": "2026-11-11T02:00:00Z"}]);
        let mut inputs = Inputs::default();
        let theirs = landing_session("s-p", "P", &json!([]), &withdrawn);
        inputs.hear(Heard::Sessions(json!({"records": [theirs]})), &paths);
        assert_eq!(
            (inputs.read.withdrawn.len(), paths.landed.exists()),
            (0, false),
            "a withdrawal of a landing nothing has said yet was kept or written"
        );
        inputs.hear(
            Heard::Landings(
                json!({"records": [{"key": "landing:s-p:o#9", "session": "s-p",
                "ref": "o#9", "at": at, "what": "Nine",
                "person": "Open Agents and try the new bar."}]}),
            ),
            &paths,
        );
        let (rows, _) = landings_and_tries(&inputs);
        assert_eq!(
            (rows, crate::landed::Reading::read(&paths.landed)),
            (vec![json!(["o#9", null, true])], Some(inputs.read.clone())),
            "the landing the node said after isn't served withdrawn and written so"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn what_joel_said_of_a_landing_is_served_on_it_as_its_talk_goes() {
        let paths = paths_in(&std::env::temp_dir().join("agents-fed-back-unwritten"));
        let mut inputs = Inputs::default();
        inputs.hear(
            Heard::Landings(json!({"records": [{"key": "landing:s:o#1", "session": "s",
                "ref": "o#1", "at": "2026-11-11T01:00:00Z", "what": "One"}]})),
            &paths,
        );
        inputs.hear(
            Heard::FedBack(
                json!({"at": 7, "landing": "landed:agents:s o#1 2026-11-11T01:00:00Z",
                "words": "too dim", "by": "talk", "sent": "talk-7000", "to": "The Skiff"}),
            ),
            &paths,
        );
        inputs.hear(
            Heard::Talks(
                json!({"records": [{"key": "talk:S:talk-7000", "address": "S",
                "id": "talk-7000", "lines": [{"stage": "delivered", "text": "too dim",
                "at": "2026-11-11T01:02:00Z"}]}]}),
            ),
            &paths,
        );
        let (records, _) = inputs.landed();
        assert_eq!(
            (
                &records[0]["landed"]["saying"],
                &records[0]["landed"]["said"][0]["stage"]
            ),
            (&json!("delivered"), &json!("delivered")),
            "the talk's stage on the landing's row and in its drawer"
        );
    }

    #[test]
    fn where_the_shell_says_the_moving_sessions_sat_is_kept_and_served() {
        let folder = std::env::temp_dir().join(format!("agents-places-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        let paths = paths_in(&folder);
        let said = KeptPlaces::said(&json!({"01-a": {"workspace": 3, "column": 2, "at": 7}}))
            .expect("places");
        let mut inputs = Inputs::default();
        inputs.hear(Heard::KeepPlaces(said.clone()), &paths);
        assert_eq!(inputs.kept_places, said, "held");
        assert_eq!(
            KeptPlaces::read(&paths.kept_places),
            Some(said.clone()),
            "written for the next start"
        );
        let mut served = crate::served::Served::default();
        served.take(inputs.made());
        assert_eq!(
            served.get("kept-places:agents"),
            Some(&said.record()),
            "served with the sessions to reopen"
        );
        // Written by another hand, as a test does with the shell stopped.
        let elsewhere = KeptPlaces::default();
        elsewhere.write(&paths.kept_places).expect("written");
        inputs.hear(Heard::Files(vec![paths.kept_places.clone()]), &paths);
        assert_eq!(inputs.kept_places, elsewhere, "heard as it lands");
        let _ = fs::remove_dir_all(&folder);
    }

    // A keep is skipped while nothing it reads has moved since one that
    // changed nothing (arranged_from.rs), which the file read back
    // otherwise is no longer: the places stayed as another hand wrote
    // them until a window moved.
    #[test]
    fn places_written_by_another_hand_are_worked_out_over_once_still() {
        let folder =
            std::env::temp_dir().join(format!("agents-rest-elsewhere-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let mut inputs = Inputs {
            boot: "this-one".into(),
            ..Inputs::default()
        };
        inputs.sessions.took(&json!({"records": [
            {"key": "session:o", "standing": "running", "here": true,
             "window": {"terminal": "kitty", "within": "unix:@kitty-4", "id": 2,
                "app_id": "pi-session.2"},
             "presence": {"addresses": ["O"], "session": "s-o"}}
        ]}));
        inputs.windows.took(&json!({"records": [
            {"key": "window:2", "id": 2, "pid": 4, "opened": "pi-session.2"}
        ]}));
        let (mut still, start) = (Still::default(), Instant::now());
        // Whether what's kept reads otherwise once windows that moved
        // `after` seconds on have been still.
        let mut moved = Vec::new();
        let mut rested = |inputs: &mut Inputs, moved: &mut Vec<bool>, after: u64| {
            still.moved(start + Duration::from_secs(after));
            let still_at = start + Duration::from_secs(after) + arrangement::STILL;
            moved.push(inputs.keep_when_still(&mut still, &paths, still_at));
        };
        rested(&mut inputs, &mut moved, 0);
        rested(&mut inputs, &mut moved, 10);
        let kept = inputs.arrangement.clone();
        let elsewhere = Arrangement::of(&json!({"v": 1, "boots": {"this-one": {}}}));
        elsewhere.write(&paths.arrangement).expect("written");
        moved.push(inputs.hear(Heard::Files(vec![paths.arrangement.clone()]), &paths));
        rested(&mut inputs, &mut moved, 20);
        assert_eq!(
            (moved, inputs.arrangement == kept, elsewhere == kept),
            (vec![true, false, true, true], true, false),
            "kept, at rest where kept, read as another hand wrote it, kept over that"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn places_heard_written_while_a_write_has_failed_leave_memory_as_it_is() {
        let folder = std::env::temp_dir().join(format!("agents-stale-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let stale = Arrangement::of(&json!({"v": 1, "boots": {"this": {"s-shut": {}}}}));
        stale.write(&paths.arrangement).expect("written");
        let ahead = Arrangement::of(&json!({"v": 1, "boots": {"this": {}}}));
        let mut inputs = Inputs {
            arrangement: ahead.clone(),
            unwritten: Some(crate::inputs::Unwritten {
                why: "No space left on device".into(),
                since: 0,
                said: 0,
            }),
            ..Inputs::default()
        };
        inputs.hear(Heard::Files(vec![paths.arrangement.clone()]), &paths);
        assert_eq!(
            inputs.arrangement, ahead,
            "memory ahead of the file isn't thrown back to it, let-gos and all"
        );
        assert_eq!(
            inputs.left_unread,
            Some(format!(
                "agents: ignored a change to {}, as its write is behind and memory goes over it",
                paths.arrangement.display()
            )),
            "and the journal hears the change left unread"
        );
        inputs.unwritten = None;
        inputs.hear(Heard::Files(vec![paths.arrangement.clone()]), &paths);
        assert_eq!(
            (&inputs.arrangement, &inputs.left_unread),
            (&stale, &None),
            "with no write failed, a file written by another hand is read as it lands, \
             and the journal hears nothing of it"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn kept_places_heard_written_while_their_write_has_failed_leave_memory_as_it_is() {
        // A folder of its own, as cases run side by side.
        let folder =
            std::env::temp_dir().join(format!("agents-kept-unwritten-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        let paths = paths_in(&folder);
        // A file where the places' folder would be, so their write fails.
        fs::write(folder.join("agents"), "").expect("a file in the folder's way");
        let said = KeptPlaces::said(&json!({"01-a": {"workspace": 3, "column": 2, "at": 7}}))
            .expect("places");
        let mut inputs = Inputs::default();
        inputs.hear(Heard::KeepPlaces(said.clone()), &paths);
        assert!(
            inputs.kept_places_unwritten.is_some(),
            "the failed write is held, so the file isn't read back over memory"
        );
        // The file as it stood before, landing as the folder comes back.
        fs::remove_file(folder.join("agents")).expect("the way cleared");
        KeptPlaces::default()
            .write(&paths.kept_places)
            .expect("written");
        inputs.hear(Heard::Files(vec![paths.kept_places.clone()]), &paths);
        assert_eq!(
            inputs.kept_places, said,
            "memory ahead of the file isn't thrown back to it"
        );
        assert_eq!(
            inputs.left_unread,
            Some(format!(
                "agents: ignored a change to {}, as its write is behind and memory goes over it",
                paths.kept_places.display()
            )),
            "and the journal hears the change left unread"
        );
        // Written by the next try, as the loop's case has it.
        inputs.keep_kept_places(&paths.kept_places);
        let by_hand = KeptPlaces::said(&json!({"01-b": {"workspace": 4, "column": 1, "at": 8}}))
            .expect("places");
        by_hand.write(&paths.kept_places).expect("written");
        inputs.hear(Heard::Files(vec![paths.kept_places.clone()]), &paths);
        assert_eq!(
            (&inputs.kept_places, &inputs.left_unread),
            (&by_hand, &None),
            "and once they're written, a file another hand writes is read as it lands, \
             and the journal hears nothing of it"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn kept_places_whose_write_failed_are_written_again_though_nothing_moves() {
        let folder = std::env::temp_dir().join(format!("agents-kept-again-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        let paths = paths_in(&folder);
        // A file where the places' folder would be, so their write fails.
        fs::write(folder.join("agents"), "").expect("a file in the folder's way");
        let said = KeptPlaces::said(&json!({"01-a": {"workspace": 3, "column": 2, "at": 7}}))
            .expect("places");
        let mut inputs = Inputs::default();
        let mut still = Still::default();
        let start = Instant::now();
        let ten = Duration::from_secs(10);
        inputs.hear(Heard::KeepPlaces(said.clone()), &paths);
        inputs.keep_when_still(&mut still, &paths, start);
        assert_eq!(
            still.wait(start),
            Some(ten),
            "a failed write asks to be woken in 10 s, though no window moved"
        );
        let woken = start + ten;
        inputs.keep_when_still(&mut still, &paths, woken);
        assert_eq!(
            (inputs.kept_places_unwritten.is_some(), still.wait(woken)),
            (true, Some(ten)),
            "failing again when woken, it asks to be woken 10 s on again"
        );
        // Windows moving all the while: kept places don't hang on where
        // they are, so their try isn't put off until they're still.
        still.moved(woken + Duration::from_secs(9));
        assert_eq!(
            still.wait(woken + Duration::from_secs(9)),
            Some(Duration::from_secs(1)),
            "windows moving put off no try of the kept places"
        );
        fs::remove_file(folder.join("agents")).expect("the way cleared");
        inputs.keep_when_still(&mut still, &paths, woken + Duration::from_secs(9));
        assert_eq!(
            (
                inputs.kept_places_unwritten.is_some(),
                KeptPlaces::read(&paths.kept_places)
            ),
            (true, None),
            "woken sooner, as by a source, it tries nothing until the 10 s are up"
        );
        let tried = woken + ten;
        inputs.keep_when_still(&mut still, &paths, tried);
        assert_eq!(
            (
                inputs.kept_places_unwritten.clone(),
                KeptPlaces::read(&paths.kept_places)
            ),
            (None, Some(said)),
            "woken then, it writes them though the windows still move and the shell said \
             nothing more"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_files_are_handed_over_once_as_they_stand_at_the_start() {
        let folder = std::env::temp_dir().join(format!("agents-start-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("a folder");
        let paths = paths_in(&folder);
        let (to, heard) = mpsc::channel();
        follow_files(&paths, to).expect("the files are followed");
        let Ok(Heard::Files(first)) = heard.recv() else {
            panic!("the files first");
        };
        assert_eq!(first, paths.all());
        let _ = fs::remove_dir_all(&folder);
    }

    /// His answer to a session that reads heard, which the node
    /// refused to hand on (unreached.rs), is kept as one to a session
    /// nothing hears is: its ask is shown no more, and the answer is
    /// handed the node as the rows are made of it, which is at once,
    /// stays owed where the node still can't hand it on, and is handed
    /// again once `MISSED_AGAIN_MS` have passed, until the node takes
    /// it. Refused him, it was kept nowhere and the ask stood on, to
    /// be answered again.
    #[test]
    fn an_answer_the_node_refused_to_hand_on_is_owed_until_the_node_takes_it() {
        let folder =
            std::env::temp_dir().join(format!("agents-kept-unreached-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let heard = |inputs: &mut Inputs, said: Heard, ms: i64| heard_at(inputs, &paths, said, ms);
        let mut inputs = Inputs::default();
        // Its session is listed with its ask the whole way: out of
        // reach, the node keeps its record and its presence.
        let asking = |changed: i64| {
            let mut record = skiff_asking();
            record["changed"] = json!(changed);
            Heard::Sessions(json!({"records": [record]}))
        };
        let _ = heard(&mut inputs, asking(1), NOON);
        assert!(
            skiff_want(&inputs, NOON).is_some(),
            "a session heard that asks had no want served"
        );
        let why = "skiff is out of reach, so SKIFF can't be told now";
        let answer = json!({"want": "question@2026-12-15T12:00:00.000Z", "value": "ebb",
            "unreached": why});
        let kept = Heard::KeptAnswer("SKIFF".to_owned(), answer, NOON + 1_000);
        let _ = heard(&mut inputs, kept, NOON + 1_000);
        assert_eq!(
            skiff_want(&inputs, NOON + 1_000),
            None,
            "an ask he answered stood on though the node refused only to hand it on"
        );
        let mut at = NOON + 1_000;
        for (gave, stood) in [
            (
                wants::kept::Gave::Missed(why.to_owned()),
                "still out of reach",
            ),
            (wants::kept::Gave::Took, "in reach again"),
        ] {
            let give = inputs.kept_wants.to_give(at);
            assert_eq!(
                give.iter().map(|one| &one.ask).collect::<Vec<_>>(),
                vec![&json!({"ask": "answer", "address": "SKIFF", "value": "ebb",
                    "want": "question@2026-12-15T12:00:00.000Z",
                    "talk": crate::receipts::minted(at)})],
                "{stood}: his answer wasn't handed the node, once, as he gave it"
            );
            let _ = heard(
                &mut inputs,
                Heard::WantGiven("SKIFF".to_owned(), gave),
                at + 100,
            );
            assert_eq!(
                skiff_want(&inputs, at + 100),
                None,
                "{stood}: the ask he answered was shown again"
            );
            at += wants::kept::MISSED_AGAIN_MS;
            let _ = heard(&mut inputs, asking(at), at);
        }
        assert_eq!(
            inputs.kept_wants.to_give(at),
            Vec::new(),
            "an answer the node took was handed it again"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// An answer the node took and its session then turned back marks
    /// its ask through the loop (wants/kept/turned.rs): the node's
    /// taking tells the keep which talk the answer named, the talk's
    /// failed line is read as the rows are next made, and the ask is
    /// served saying so, the journal's line said by the same making.
    #[test]
    fn an_answer_its_session_turned_back_marks_the_ask_served() {
        let folder = std::env::temp_dir().join(format!("agents-turned-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let heard = |inputs: &mut Inputs, said: Heard, ms: i64| heard_at(inputs, &paths, said, ms);
        let mut inputs = Inputs::default();
        let asking = |changed: i64| {
            let mut record = skiff_asking();
            record["changed"] = json!(changed);
            Heard::Sessions(json!({"records": [record]}))
        };
        let _ = heard(&mut inputs, asking(1), NOON);
        let want = "question@2026-12-15T12:00:00.000Z";
        let talk = "answer-1797336001000-1";
        let chose = json!({"want": want, "value": "yes"});
        let took = Heard::WantTaken(
            "SKIFF".to_owned(),
            want.to_owned(),
            Some(talk.to_owned()),
            chose,
        );
        let _ = heard(&mut inputs, took, NOON + 1_000);
        assert_eq!(
            skiff_want(&inputs, NOON + 1_000).map(|one| one["turnedBack"].clone()),
            Some(Value::Null),
            "an ask whose answer the node took, with no word of its session, says it was \
             turned back, or is served no more"
        );
        let why = "raised again since";
        let talks = Heard::Talks(json!({"records": [{"key": format!("talk:SKIFF/{talk}"),
            "address": "SKIFF", "id": talk, "lines": [{"stage": "failed", "why": why}]}]}));
        let _ = heard(&mut inputs, talks, NOON + 2_000);
        let _ = heard(&mut inputs, asking(2), NOON + 3_000);
        let marked = skiff_want(&inputs, NOON + 3_000).map(|one| one["turnedBack"].clone());
        assert_eq!(
            marked.as_ref().map(|mark| (&mark["why"], &mark["times"])),
            Some((&json!(why), &json!(1))),
            "an answer its session turned back didn't mark the ask served: {marked:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// An answer in reach its session took holds its ask through the
    /// loop until that session's presence is written after the taking
    /// (`wants/kept/answer_held.rs`): the talk's line times the taking,
    /// the listing's presence says when it was written, and a presence
    /// older than the taking leaves the ask said held, where one
    /// written after it that asks the same still ends that.
    #[test]
    fn an_answer_its_session_took_holds_the_ask_until_its_presence_is_written_after() {
        let folder = std::env::temp_dir().join(format!("agents-read-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let heard = |inputs: &mut Inputs, said: Heard, ms: i64| heard_at(inputs, &paths, said, ms);
        let mut inputs = Inputs::default();
        let asking = |changed: i64, written: i64| {
            let mut record = skiff_asking();
            record["changed"] = json!(changed);
            record["presence"]["at"] = json!(clock::text_of(written));
            Heard::Sessions(json!({"records": [record]}))
        };
        let want = "question@2026-12-15T12:00:00.000Z";
        let held = |inputs: &Inputs, ms: i64| {
            let mut served = crate::served::Served::default();
            served.take(inputs.made_as(u128::try_from(ms).unwrap_or(0)));
            let record = served.get(&format!("answer-held:agents:SKIFF:{want}"));
            (record.is_some(), served.get("want:agents:SKIFF").is_some())
        };
        let _ = heard(&mut inputs, asking(1, NOON), NOON);
        let talk = "answer-1797336001000-1";
        let chose = json!({"want": want, "value": "ebb"});
        let took = Heard::WantTaken(
            "SKIFF".to_owned(),
            want.to_owned(),
            Some(talk.to_owned()),
            chose,
        );
        let _ = heard(&mut inputs, took, NOON + 1_000);
        let talks = Heard::Talks(json!({"records": [{"key": format!("talk:SKIFF/{talk}"),
            "address": "SKIFF", "id": talk,
            "lines": [{"stage": "delivered", "at": clock::text_of(NOON + 2_000)}]}]}));
        let _ = heard(&mut inputs, talks, NOON + 2_100);
        let _ = heard(&mut inputs, asking(2, NOON + 1_500), NOON + 2_200);
        let older = held(&inputs, NOON + 2_200);
        let _ = heard(&mut inputs, asking(3, NOON + 2_500), NOON + 3_000);
        assert_eq!(
            (older, held(&inputs, NOON + 3_000)),
            ((true, true), (false, true)),
            "as (the ask said held, its want served) once its session said it took his \
             answer: its presence written before the taking, and one written after it \
             asking the same still"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// A refusal of his kept answer that says nothing of reach ends
    /// the keep only while the listing reads every live session of
    /// its address running on one machine in reach
    /// (`wants/kept/let_go.rs`): the ask then stands again saying
    /// when he answered and why. Read out of reach, or on two machines as a session
    /// moves, the answer is owed however long the node refuses it.
    #[test]
    fn a_kept_answer_refused_ends_its_keep_only_while_its_session_is_listed_in_reach() {
        const MINUTE: i64 = 60_000;
        let why = "no session goes by SKIFF";
        let on = |machine: &str, state: &str| {
            let mut record = skiff_asking();
            record["machine"] = json!(machine);
            record["state"] = json!(state);
            record
        };
        let moving = || {
            let mut beside = on("yawl", "");
            beside["key"] = json!("session:b");
            vec![on("skiff", ""), beside]
        };
        for (name, listed, ends) in [
            ("in-reach", vec![on("skiff", "")], true),
            ("out-of-reach", vec![on("skiff", "unreachable")], false),
            ("two-machines", moving(), false),
        ] {
            let folder = std::env::temp_dir()
                .join(format!("agents-kept-refused-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&folder);
            let paths = paths_in(&folder);
            let mut inputs = Inputs::default();
            let asking = |changed: i64| {
                let mut records = listed.clone();
                records[0]["changed"] = json!(changed);
                Heard::Sessions(json!({"records": records}))
            };
            let _ = heard_at(&mut inputs, &paths, asking(1), NOON);
            let answer = json!({"want": "question@2026-12-15T12:00:00.000Z", "value": "ebb",
                "unreached": why});
            let kept = Heard::KeptAnswer("SKIFF".to_owned(), answer, NOON + 1_000);
            let _ = heard_at(&mut inputs, &paths, kept, NOON + 1_000);
            for round in 0..=8 {
                let at = NOON + 1_000 + round * MINUTE;
                let _ = heard_at(&mut inputs, &paths, asking(at), at);
                let refused = wants::kept::Gave::Unhanded(why.to_owned());
                let given = Heard::WantGiven("SKIFF".to_owned(), refused);
                let _ = heard_at(&mut inputs, &paths, given, at + 100);
            }
            let stands = skiff_want(&inputs, NOON + 10 * MINUTE).unwrap_or_default();
            let back = (
                stands["answeredAt"] == json!(NOON + 1_000),
                stands["answerRefused"] == json!(why),
            );
            assert_eq!(
                back,
                (ends, ends),
                "{name}: whether the ask stands again, saying when he answered and why, \
                 once the node refused his answer nine times in nine minutes: {stands}"
            );
            let _ = fs::remove_dir_all(&folder);
        }
    }

    /// The sessions the cases of answers taken lightly are heard of:
    /// SKIFF here and asking, FAR and LOST elsewhere and asking, each
    /// with words that join it, one parked, and one closed that said
    /// it ended by choice.
    fn kinds() -> Vec<Value> {
        let far = |address: &str| {
            let mut one = skiff_asking();
            one["key"] = json!(format!("session:{}", address.to_lowercase()));
            one["here"] = json!(false);
            one["machine"] = json!("reef");
            one["attach"] = json!(["ssh", "reef"]);
            one["presence"]["addresses"] = json!([address]);
            one["presence"]["session"] = json!(format!("s-{address}"));
            one
        };
        vec![
            skiff_asking(),
            far("FAR"),
            far("LOST"),
            json!({"key": "session:park", "standing": "parked",
                "presence": {"addresses": ["PARK"]}}),
            json!({"key": "session:done", "standing": "closed",
                "presence": {"addresses": ["DONE"], "endChosen": true,
                    "ended": "2026-12-15T11:59:00.000Z"}}),
        ]
    }

    /// Those sessions as heard, and when they last were: LOST out of
    /// reach past a redial, so what it asks is kept unheard, FAR kept
    /// to reopen, and all of them read whole since anything else was
    /// heard.
    fn held_lightly(paths: &Paths) -> (Inputs, i64) {
        let mut inputs = Inputs::default();
        let mut hear = |said: Value, ms: i64| {
            let _ = heard_at(&mut inputs, paths, Heard::Sessions(said), ms);
        };
        hear(json!({"records": kinds()}), NOON);
        let mut lost = kinds().remove(2);
        lost["state"] = json!("unreachable");
        lost["presence"]["unreachableSince"] = json!(NOON + 1_000);
        hear(json!({"changed": [lost]}), NOON + 1_000);
        let past = NOON + 2_000 + crate::ride::REDIAL_MS;
        hear(json!({"changed": []}), past);
        hear(
            json!({"changed": [{"key": "session:a", "changed": 2}]}),
            past + 500,
        );
        inputs.kept.shut(&kinds()[1], &clock::text_of(NOON));
        (inputs, past + 500)
    }

    /// `key`'s session saying `field` as `value`, as the node says a
    /// session `inputs` hold again.
    fn saying(inputs: &Inputs, key: &str, field: &str, value: &Value) -> Heard {
        let mut record = json!({"key": key});
        match field.strip_prefix("presence.") {
            Some(under) => {
                let mut presence = inputs.sessions.get(key).expect("held")["presence"].clone();
                presence[under] = value.clone();
                record["presence"] = presence;
            }
            None => record[field] = value.clone(),
        }
        Heard::Sessions(json!({"changed": [record]}))
    }

    /// Whether `one` reads as `other` does at `ms`: who can be joined,
    /// what the sessions ask as kept and who asked it, and every
    /// record a whole making serves.
    fn alike(one: &Inputs, other: &Inputs, ms: i64) -> bool {
        let now = u128::try_from(ms).unwrap_or(0);
        let mut served = crate::served::Served::default();
        served.take(other.made_as(now));
        served.take(one.made_as(now)).is_empty()
            && one.joined == other.joined
            && one.kept_wants == other.kept_wants
            && one.want_askers == other.want_askers
    }

    // Sessions that answer lightly are taken in with none of them read
    // again, and what they ask left as kept (weighed.rs's `Spared`).
    // So each field told at a pace or saying whether a session works
    // or listens, said each way of each kind of session, must leave
    // who is joined, what is kept of their asks and every record
    // served as reading them all again does; and once FAR's machine is
    // then lost, FAR must read last in reach as their answer was
    // heard, whichever way that answer was taken.
    #[test]
    fn sessions_that_answer_lightly_read_as_those_read_whole() {
        let named = |name: &str| {
            std::env::temp_dir().join(format!("agents-lightly-{name}-{}", std::process::id()))
        };
        let paths = ["spared", "whole"].map(|name| paths_in(&named(name)));
        let said = ["tide", "parked", "ended", "busy"].map(Value::from);
        // A job waited on long past its time among them, which marks
        // its cell stuck.
        let late = json!([{"job": "j7", "until": 1_000}]);
        // And a landing of now, which Landed keeps and reads.
        let landing = json!([{"ref": "o#1", "what": "A change", "at": clock::now_ms(),
            "person": "Open Agents and try the new bar."}]);
        let others = [json!(7), json!(true), late, landing, Value::Null];
        let keys = ["a", "far", "lost", "park", "done"].map(|key| format!("session:{key}"));
        let fields = crate::weighed::PACED.iter().chain(&crate::weighed::STANDS);
        let (mut spared, mut unspared, mut differ) = (0, Vec::new(), Vec::new());
        for (field, key) in fields.flat_map(|field| keys.iter().map(move |key| (*field, key))) {
            for value in said.iter().chain(&others) {
                let (mut lightly, at) = held_lightly(&paths[0]);
                let (mut whole, _) = held_lightly(&paths[1]);
                whole.spared.owed = true;
                let mut both = |said: &dyn Fn(&Inputs) -> Heard, ms: i64| {
                    let (one, other) = (said(&lightly), said(&whole));
                    let moved = heard_at(&mut lightly, &paths[0], one, ms).0;
                    let _ = heard_at(&mut whole, &paths[1], other, ms);
                    (moved, lightly.spared.behind, alike(&lightly, &whole, ms))
                };
                let (moved, behind, same) =
                    both(&|held| saying(held, key, field, value), at + 1_000);
                let since = json!(at + 2_500);
                let lost = |held: &Inputs| {
                    let Heard::Sessions(mut gone) =
                        saying(held, "session:far", "presence.unreachableSince", &since)
                    else {
                        unreachable!("a session's answer")
                    };
                    gone["changed"][0]["state"] = json!("unreachable");
                    Heard::Sessions(gone)
                };
                let (_, _, same_since) = both(&lost, at + 3_000);
                spared += usize::from(behind);
                if moved && !behind {
                    unspared.push((field, key.as_str()));
                }
                if !(same && same_since && lightly.reached == whole.reached) {
                    differ.push((field, key.as_str(), value.clone()));
                }
            }
        }
        for name in ["spared", "whole"] {
            let _ = fs::remove_dir_all(named(name));
        }
        assert_eq!(
            differ,
            Vec::new(),
            "each field told at a pace or saying whether a session works or listens, \
             said each way of a session here that asks, one elsewhere, one out of \
             reach, one parked and one ended, taken in with no session read again, \
             reads as it does with all of them read again"
        );
        unspared.dedup();
        assert_eq!(
            (spared > 0, unspared),
            (true, vec![("state", "session:lost")]),
            "and each that moved was so taken, but a state said of the session out \
             of reach, which says it is in reach again"
        );
    }

    // What the sessions ask is kept before any making, where it was
    // left as kept for answers taken lightly. His answer the node
    // missed is handed again at the first keeping a minute on
    // (wants/kept.rs's `said_again`), which no wait says: a step said
    // then keeps nothing and hands nothing, and the whole making the
    // watch's pace owes hands it, at that making's own moment.
    #[test]
    fn an_answer_the_node_missed_is_handed_again_before_the_next_making() {
        let folder = std::env::temp_dir().join(format!("agents-kept-pace-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let mut inputs = Inputs::default();
        let asking = Heard::Sessions(json!({"records": [skiff_asking()]}));
        let _ = heard_at(&mut inputs, &paths, asking, NOON);
        let why = "skiff is out of reach, so SKIFF can't be told now";
        let answer = json!({"want": "question@2026-12-15T12:00:00.000Z", "value": "ebb",
            "unreached": why});
        let kept = Heard::KeptAnswer("SKIFF".to_owned(), answer, NOON + 1_000);
        let _ = heard_at(&mut inputs, &paths, kept, NOON + 1_000);
        let handed = inputs.kept_wants.to_give(NOON + 1_000).len();
        let missed = wants::kept::Gave::Missed(why.to_owned());
        let given = Heard::WantGiven("SKIFF".to_owned(), missed);
        let _ = heard_at(&mut inputs, &paths, given, NOON + 1_100);
        let (mut still, mut floor) = (Still::default(), Floor::default());
        let start = Instant::now();
        // What a batch has made at `ms`, a watch next told so long on,
        // with how many of his answers are handed the node then and
        // whether what the sessions ask is left as kept.
        let mut turn = |step: Option<&str>, (after, told_in): (u64, u64), ms: i64| {
            let said = step.map(|step| saying(&inputs, "session:a", "presence.step", &json!(step)));
            floor.paced(Some(Duration::from_millis(told_in)));
            let at = (start + Duration::from_millis(after), ms);
            let said = said.into_iter().collect();
            let made = inputs.weighed(said, (&mut still, &mut floor), &paths, at);
            let handed = inputs.kept_wants.to_give(ms).len();
            (made.is_some(), handed, inputs.spared.behind)
        };
        let first = turn(Some("reading"), (0, 10_000), NOON + 30_000);
        let minute_on = NOON + 1_000 + wants::kept::MISSED_AGAIN_MS;
        let stepped = turn(Some("writing"), (2_000, 8_000), minute_on);
        let owed = turn(None, (9_500, 500), minute_on + 1_000);
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            (handed, first, stepped, owed),
            (1, (true, 0, false), (false, 0, true), (true, 1, false)),
            "his answer is handed as he gives it; the first making keeps what is \
             asked and hands nothing half a minute on; a step a minute on makes \
             nothing, keeps nothing and hands nothing; and the whole making owed \
             keeps it first, which hands his answer again"
        );
    }

    // Only sessions answering lightly leave what they ask as kept: the
    // node's word that it took an answer of his moves no row, and the
    // keep reads it at the next turn that does, however light; and a
    // window that moved has the sessions' next answer read whole, for
    // which kept to reopen ended.
    #[test]
    fn more_heard_than_sessions_answering_lightly_has_them_read_whole() {
        let folder = std::env::temp_dir().join(format!("agents-spared-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = paths_in(&folder);
        let (mut inputs, at) = held_lightly(&paths);
        let mut step = 0;
        let mut stepped = |inputs: &mut Inputs, before: Option<Heard>| {
            step += 1;
            if let Some(said) = before {
                let _ = heard_at(inputs, &paths, said, at + step * 1_000);
            }
            let said = saying(inputs, "session:a", "presence.step", &json!(step));
            let _ = heard_at(inputs, &paths, said, at + step * 1_000 + 500);
            (inputs.spared.behind, inputs.spared.owed)
        };
        let alone = stepped(&mut inputs, None);
        let want = "question@2026-12-15T12:00:00.000Z".to_owned();
        let took = Heard::WantTaken("SKIFF".to_owned(), want, None, Value::Null);
        let taken = stepped(&mut inputs, Some(took));
        let window = Heard::Windows(json!({"changed": [{"key": "window:1", "title": "a"}]}));
        let moved = stepped(&mut inputs, Some(window));
        let again = stepped(&mut inputs, None);
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            [alone, taken, moved, again],
            [(true, false), (false, false), (false, false), (true, false)],
            "a step alone leaves what is asked as kept; one after the node took an \
             answer, and one after a window moved, keeps it and owes nothing more; \
             and the step after is left as kept again"
        );
    }
}
