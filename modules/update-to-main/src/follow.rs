//! The asker that follows main: an account's service that asks for an
//! update as soon as main moves, so a merge doesn't wait for someone to
//! ask. It reads where each repository's branch is with `git ls-remote`,
//! which costs the host one small answer, and asks when one moved since its
//! last update ended. A hosted main's head moves far more often than the
//! flake's folder in it, so its head is the newest commit that changed the
//! folder, as the account's own `changed` command says, run on each look
//! like `git ls-remote` is. It also asks every so often, in case that
//! command can't be run, which the daemon answers without a fetch while the
//! folder is where it was.
//!
//! Everything that may stop a switch stays the daemon's to judge: a call,
//! a hold, a low battery, a daemon whose restart needs a hold, and asks
//! that come while an update runs join it. The asker only chooses when to
//! ask: again soon after a refusal for any reason but a hold, unless the
//! machine runs the heads already, not again at heads that failed until
//! they move or a while has passed, sooner when what failed was a builder
//! going away mid-build, and not at all after a refusal for a held daemon
//! until the machine's last ending changes, since only a person's ask,
//! with a hold sent, gets that one through.
//!
//! Long because half of it is the tests of when to ask, each a timeline
//! of asks and endings that reads only beside the `Follower` it drives.

use crate::config::{Config, Hosted};
use crate::follows::Followed;
use crate::git;
use crate::hosted;
use crate::line::Line;
use crate::tell::{Given, Telling, Told};
use crate::update::NEEDS_HOLD;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Read};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

/// How often the branches are read.
pub const LOOK_EVERY: Duration = Duration::from_secs(30);

/// How soon an ask refused for being busy, such as during a call, is made
/// again.
const BUSY_AGAIN: Duration = Duration::from_secs(60);

/// The longest a refused ask at heads the machine runs waits before it's
/// made again, however seldom the follower is told to ask: under the half
/// hour that ends a stretch of refusals (`busy`), so a busy command that can
/// never tell still lets one ask through at its two hours.
const BUSY_AT_MOST: Duration = Duration::from_mins(20);

/// How long heads whose update failed wait before they're asked for
/// again, in case what failed was the builders and not the commit.
pub const FAILED_AGAIN: Duration = Duration::from_mins(30);

/// The least time between a switch, whoever asked for it, and the next
/// the follower asks for while someone is at the machine. A home switch
/// restarts the desktop's shell: on 9 November a launcher stopped taking
/// keys after five switches the follower asked for in half an hour, one at
/// each core merge, so main's newest head waits for the next. The first
/// opening after a restart is the slow one a person feels, too.
const SWITCH_EVERY: Duration = Duration::from_mins(30);

/// The least time between switches once nobody has been at the machine for
/// `AWAY_AFTER`, since a restart nobody's hands are under costs nobody that
/// slow first opening. On 11 November the launcher took keys after each of
/// five shell restarts in ten minutes (`modules/quickshell/tests/opening-on-niri-test.py`).
const SWITCH_EVERY_AWAY: Duration = Duration::from_mins(10);

/// How long the machine must have gone untouched, as the follower's looks
/// see it, before it counts as left, so a step away for a coffee keeps the
/// spacing for someone there.
const AWAY_AFTER: Duration = Duration::from_mins(10);

/// The mark, in the account's runtime folder, that someone touched a key
/// or the pointer in the last two minutes (`../../swayidle/home.nix`).
const SOMEONE_HERE: &str = "someone-at-the-machine";

/// Whether the mark says someone is at the machine now. A machine without
/// the marks has nobody at it. This is the spacing's reading alone: the
/// daemon's wait also counts someone there until the lock has the screens
/// (`../someone-is-here.sh`), so the follower may ask at the away pace
/// while a switch still waits, which only asks sooner what then waits.
pub fn someone_here() -> bool {
    std::env::var_os("XDG_RUNTIME_DIR")
        .is_some_and(|runtime| Path::new(&runtime).join(SOMEONE_HERE).exists())
}

/// How soon heads whose build lost its builders are asked for again, and
/// how many times in a row before they wait `FAILED_AGAIN` like any other
/// failure. On 8 November a lent builder's tunnel dropped and its service
/// restarted in the middle of a switch Joel waited on, and nothing asked
/// again for 30 minutes, though a builder stood again within one.
pub const DROPPED_AGAIN: Duration = Duration::from_mins(2);
pub const DROPPED_TRIES: u32 = 5;

/// What a build that lost its builders, rather than one that failed on its
/// own, says: no builder could be reached, or the one it was on went away.
/// A piece that fails to compile says none of these.
const DROPPED: [&str; 5] = [
    "Failed to find a machine for remote build",
    "disconnected unexpectedly",
    "Connection reset by peer",
    "closed by remote host",
    "said nothing for",
];

/// Whether a failed update failed because its builders went away, which
/// asking again soon may get past, rather than for something in the
/// commit.
pub fn builders_dropped(why: &str, lines: &[String]) -> bool {
    why.contains("builders")
        && std::iter::once(why)
            .chain(lines.iter().map(String::as_str))
            .any(|line| DROPPED.iter().any(|said| line.contains(said)))
}

/// How long an update may fetch heads main has since moved past before
/// it's stopped, so the next ask fetches the new ones.
const STALE_AFTER: Duration = Duration::from_mins(30);

/// Whether an update asked for at `asked`, still fetching since `since`,
/// is fetching heads main has moved past for long enough to stop it.
///
/// A build is never stopped for main moving: it finishes and switches,
/// and the next ask follows main's newer heads. Main takes about twenty
/// merges an hour, so a build stopped whenever main had moved past it for
/// half an hour could never finish one past that: on 9 November the
/// 1,718 pieces of an inputs update were stopped 30 minutes in and
/// planned again. A build that stops working is the daemon's to stop,
/// by its quiet limits; one a revert made moot, as a kernel was on 8
/// November, costs a switch that the next one follows.
pub fn stale(asked: &Followed, now: &Followed, latest: Option<&Line>, since: Duration) -> bool {
    asked != now && since >= STALE_AFTER && matches!(latest, Some(Line::Fetching))
}

/// The key main's own head is kept under among the inputs', which no
/// flake input can be named.
pub const MAIN: &str = "";

/// What the machine runs, as the follower last learnt it: the heads, as
/// its own looks name them, and the system the machine ran then. It holds
/// only while the machine still runs that system, so a switch or rollback
/// someone else made ends it at once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Runs {
    pub heads: Followed,
    pub system: PathBuf,
}

/// Where a follower keeps what the machine runs for the next one, which a
/// switch, a login or a boot starts: in the account's own state, since
/// root's is closed to it. None without a home to keep it in.
pub fn runs_file() -> Option<PathBuf> {
    let state = std::env::var_os("XDG_STATE_HOME")
        .filter(|state| !state.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|home| !home.is_empty())
                .map(|home| PathBuf::from(home).join(".local/state"))
        })?;
    Some(state.join("update-to-main/follower-runs.json"))
}

/// What the last follower kept of what the machine runs: none when
/// nothing was kept or it can't be read, which only costs a minute's asks.
pub fn kept_runs(file: &Path) -> Option<Runs> {
    serde_json::from_str(&fs::read_to_string(file).ok()?).ok()
}

/// Keeps what the machine runs for the next follower.
pub fn keep_runs(file: &Path, runs: &Runs) -> Result<(), String> {
    keep(file, runs)
}

/// Where a follower keeps the pause it told for the next one, and what
/// that file holds, so it's written only when what was told changes.
#[derive(Debug, Default)]
struct ToldFile {
    file: Option<PathBuf>,
    holds: Option<Told>,
    /// Whether the last write failed, so a file that can't be written is
    /// said once, not at each look.
    failing: bool,
}

impl ToldFile {
    /// The file beside the one for what the machine runs (`runs_file`),
    /// read: none told when it kept none or can't be read, which costs
    /// one notice told again. With no such file nothing is kept.
    fn beside(runs_file: Option<&Path>) -> Self {
        let file = runs_file.map(|runs| runs.with_file_name("follower-told.json"));
        // A file never written holds no pause told, and one that can't
        // be read is taken so too, which tells a pause again at worst.
        let read = |file: &Path| serde_json::from_str(&fs::read_to_string(file).ok()?).ok()?;
        let holds = file.as_deref().and_then(read);
        Self {
            file,
            holds,
            failing: false,
        }
    }

    /// The pause the file holds as told.
    fn told(&self) -> Option<Told> {
        self.holds.clone()
    }

    /// Keeps the pause `told`, or that none is, where the file holds
    /// otherwise, and says why it couldn't, once while it can't. It's
    /// tried again at each call until it's kept, since a pause the file
    /// holds as told after it ended would hold off the notice of an
    /// unreadable held file, which comes back as the same pause.
    fn keep(&mut self, told: Option<Told>) -> Option<String> {
        let file = self.file.as_deref()?;
        if self.holds == told {
            return None;
        }
        match keep(file, &told) {
            Ok(()) => {
                self.holds = told;
                self.failing = false;
                None
            }
            Err(why) => (!std::mem::replace(&mut self.failing, true)).then_some(why),
        }
    }
}

/// Keeps `what` in `file` for the next follower, whole: written beside
/// the file, then moved into place.
fn keep<T: Serialize>(file: &Path, what: &T) -> Result<(), String> {
    let named = |e: std::io::Error| format!("{}: {e}", file.display());
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder).map_err(named)?;
    }
    let text = serde_json::to_string(what).map_err(|e| e.to_string())?;
    let making = file.with_extension("new");
    fs::write(&making, text)
        .and_then(|()| fs::rename(&making, file))
        .map_err(named)
}

/// Now, in seconds since 1970, as what the follower tells counts its age.
/// A clock before 1970 reads as 1970 itself.
pub fn wall() -> u64 {
    SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// The system the machine runs, as its profile leads to it; none when the
/// profile can't be followed.
pub fn system(profile: &Path) -> Option<PathBuf> {
    fs::canonicalize(profile).ok()
}

/// What the asker knows from its last ask.
#[derive(Debug, Default)]
pub struct Follower {
    /// When it last asked.
    asked: Option<Instant>,
    /// The heads its last ask was made at.
    last: Option<Followed>,
    /// The heads whose update failed, when, and how long they wait.
    failed: Option<(Followed, Instant, Duration)>,
    /// How many updates in a row lost their builders at the heads that
    /// failed.
    dropped: u32,
    /// Whether the last ask was refused, for any reason but a hold: a
    /// load, a call, a pause, a battery, or a daemon it couldn't reach.
    busy: bool,
    /// What the machine runs, from the last ask that ended done or
    /// unchanged, its own or kept by the follower before it. A refusal
    /// there isn't asked again each minute, since there's nothing to
    /// build: on 21 November a Mac over its load refused 26 asks in half
    /// an hour for what it ran.
    current: Option<Runs>,
    /// The system the machine ran at its last look.
    system: Option<PathBuf>,
    /// The machine's last ending as its file held it when last read, so
    /// an ending someone else's update wrote is told from one already
    /// counted.
    ended: Option<String>,
    /// Whether main is a host's, whose endings name main's head while the
    /// follower's looks name where its folder last changed.
    hosted: bool,
    /// The inputs that move only when asked, which its looks leave out,
    /// so an ending that names one is read without it.
    only_asked: Vec<String>,
    /// When the machine last switched, for an ask of its own or as its
    /// system profile says.
    switched: Option<Instant>,
    /// The machine's last ending when an ask was refused for a held
    /// daemon, so it waits until that changes.
    held: Option<String>,
    /// Since when its looks have found nobody at the machine; none while
    /// someone is, or before it has looked, since it can't know how long
    /// they've been gone.
    nobody_since: Option<Instant>,
    /// What the person is told of the machine not updating.
    telling: Telling,
    /// Where the pause told is kept for the follower after this one.
    told_file: ToldFile,
    /// The heads whose system built elsewhere was last had ahead, while a
    /// switch spaced the next ask, so it's had once and not at each look.
    built_ahead: Option<Followed>,
    /// The heads behind the look's a system built elsewhere was last had
    /// ahead at, so it's said once while the one at the look's is waited
    /// for.
    had_behind: Option<Followed>,
    /// Whether the last ask went through for a system built behind the
    /// heads it looked at, so those heads are still asked at once the
    /// spacing after a switch ends, though they're the last looked at.
    took_behind: bool,
}

impl Follower {
    /// A follower knowing what the machine ran when the last one stopped,
    /// as it kept it (`kept_runs`).
    pub fn knowing(runs: Option<Runs>) -> Self {
        Self {
            current: runs,
            ..Self::default()
        }
    }

    /// The same follower keeping the pause it tells beside `runs_file`,
    /// and knowing the one the follower before it kept there.
    #[must_use]
    pub fn keeping_told(mut self, runs_file: Option<&Path>) -> Self {
        self.told_file = ToldFile::beside(runs_file);
        let told = self.told_file.told();
        self.having_told(told)
    }

    /// The same follower knowing the pause the last one told, as it kept
    /// it (`ToldFile`), so a pause that still stands isn't told as one
    /// never told each time a switch, a login or a boot starts a follower.
    #[must_use]
    pub fn having_told(mut self, told: Option<Told>) -> Self {
        self.telling = Telling::knowing(told);
        self
    }

    /// The pause told, to keep for the next follower (`ToldFile`).
    pub fn told_kept(&self) -> Option<Told> {
        self.telling.kept()
    }

    /// Counts whether main is a host's, as the config read last says.
    pub fn hosted(&mut self, hosted: bool) {
        self.hosted = hosted;
    }

    /// Counts the inputs that move only when asked, as the config read
    /// last names them.
    pub fn only_asked(&mut self, names: Vec<String>) {
        self.only_asked = names;
    }

    /// Counts the system the machine runs now, as its profile leads to it.
    pub fn saw_system(&mut self, system: Option<PathBuf>) {
        self.system = system;
    }

    /// Counts the machine's last ending as its file holds it at a look at
    /// `heads`. One that changed since the last read was written by an
    /// update someone else asked for, and when it ended done or unchanged
    /// the machine runs what it names, so a refusal there isn't asked
    /// again each minute, and the machine is current, so a run of systems
    /// not taken starts its hour again. A pause told stays told, since a
    /// person's ask runs through a pause and doesn't end it. The first
    /// read may be from before a rollback, which writes no ending, so it's
    /// only kept to compare with.
    pub fn saw_ended(&mut self, heads: &Followed, ended: &str) {
        if self.ended.as_deref() == Some(ended) {
            return;
        }
        if self.ended.is_some()
            && let Ok(
                Line::Done {
                    commit, followed, ..
                }
                | Line::Unchanged {
                    commit, followed, ..
                },
            ) = serde_json::from_str(ended.trim())
        {
            self.current = self.ran(heads, &commit, &followed);
            self.telling.someone_updated();
        }
        self.ended = Some(ended.to_owned());
    }

    /// What the machine runs, as the follower knows it, to keep for the
    /// next one.
    pub fn runs(&self) -> Option<&Runs> {
        self.current.as_ref()
    }

    /// The heads the machine runs, as the follower knows them from an
    /// ending that went through, while the system it runs is still the one
    /// that ending left; none otherwise. Not the profile's word alone,
    /// which a switch cut off midway has moved already, so a system whose
    /// switch never ended is asked for again and the daemon makes it.
    pub fn runs_heads(&self) -> Option<&Followed> {
        self.current
            .as_ref()
            .filter(|runs| self.system.as_ref() == Some(&runs.system))
            .map(|runs| &runs.heads)
    }

    /// What the machine runs after an ask at `heads` ended naming `commit`
    /// and `followed`, when the follower can say. A main not a host's is
    /// named by the ending, since the daemon fetches for itself and may
    /// have found heads the follower's look didn't, or joined a person's
    /// update at others. A hosted main's ending names main's head, which
    /// the follower's looks never do, so the heads it asked at stand in,
    /// when the ending's inputs agree with them.
    fn ran(&self, heads: &Followed, commit: &str, followed: &Followed) -> Option<Runs> {
        let system = self.system.clone()?;
        // An ending names an input kept where it was asked for, which the
        // looks leave out: counted, the machine would never run what they
        // find, and a busy one would be asked again and again.
        let followed: Followed = followed
            .iter()
            .filter(|(name, _)| !self.only_asked.contains(name))
            .map(|(name, commit)| (name.clone(), commit.clone()))
            .collect();
        let mut ran = followed.clone();
        if self.hosted {
            let inputs: Followed = heads
                .iter()
                .filter(|(name, _)| name.as_str() != MAIN)
                .map(|(name, commit)| (name.clone(), commit.clone()))
                .collect();
            if inputs != followed {
                return None;
            }
            if let Some(main) = heads.get(MAIN) {
                ran.insert(MAIN.to_owned(), main.clone());
            }
        } else {
            ran.insert(MAIN.to_owned(), commit.to_owned());
        }
        Some(Runs { heads: ran, system })
    }

    /// Counts a switch the machine made at `at`, whoever asked for it. On
    /// 9 November a person's switch at 18:03 restarted the follower, which
    /// asked again a minute later and built a switch by 18:08 that only
    /// Joel's hands held back, since what it remembered of switches had
    /// gone with it and that one wasn't its own.
    pub fn saw_switch(&mut self, at: Instant) {
        if self.switched.is_none_or(|switched| at > switched) {
            self.switched = Some(at);
        }
    }

    /// Counts when the machine last switched, as its system profile says
    /// at `now`, whoever asked for it: as an instant, for the spacing
    /// after a switch (`saw_switch`), and in seconds since 1970, for what
    /// it tells of a pause (`crate::tell`), since a switch before this
    /// boot is no instant. A switch someone asked for under a pause
    /// starts the follower again, so the profile is what keeps a pause
    /// not yet told from being told at each such switch. A rollback, and
    /// the way back from a switch that failed, move the profile too and
    /// count the same: someone was at the machine's updates inside the
    /// day.
    pub fn saw_profile(&mut self, profile: &Path, now: Instant) {
        if let Some(at) = profile_changed(profile, now) {
            self.saw_switch(at);
        }
        if let Some(wall) = switched_at(profile) {
            self.saw_switched_at(wall);
        }
    }

    /// Counts when the machine last switched, in seconds since 1970, as
    /// `saw_profile` read it.
    pub(crate) fn saw_switched_at(&mut self, wall: u64) {
        self.telling.switched(wall);
    }

    /// Counts whether someone is at the machine at a look made at `at`.
    pub fn saw(&mut self, someone: bool, at: Instant) {
        if someone {
            self.nobody_since = None;
        } else if self.nobody_since.is_none() {
            self.nobody_since = Some(at);
        }
    }

    /// The least time after a switch before it asks for the next, at `now`.
    fn spacing(&self, now: Instant) -> Duration {
        if self
            .nobody_since
            .is_some_and(|since| now.duration_since(since) >= AWAY_AFTER)
        {
            SWITCH_EVERY_AWAY
        } else {
            SWITCH_EVERY
        }
    }

    /// Whether to ask now, at these heads, with the machine's last ending
    /// as its file holds it, given how often a hosted main is asked for.
    pub fn should_ask(
        &mut self,
        heads: &Followed,
        ended: &str,
        now: Instant,
        every: Duration,
    ) -> bool {
        self.wants(heads, ended, now, every) && !self.spaced(now)
    }

    /// Whether to have a system built elsewhere at these heads now, though
    /// it may not ask for it yet: it would ask but for the spacing after a
    /// switch. On 5 December the door was asked for nothing for 37
    /// minutes after a switch Joel was at the machine for, since the
    /// spacing held the command that asks it too, so each build began
    /// only as the spacing ended and the switch waited on it. A build
    /// elsewhere restarts nothing here, so only the ask waits. It's had
    /// once at each heads, only at heads the machine doesn't run, and not
    /// after a refusal for a load, a call or a battery, which a copy into
    /// the store would add to. A command that holds its system back for
    /// the ask (`HELD`) counts them as had too (`held_ahead`); one that
    /// names nothing is run again at each look, as none is built yet.
    pub fn should_build_ahead(
        &mut self,
        heads: &Followed,
        ended: &str,
        now: Instant,
        every: Duration,
    ) -> bool {
        self.wants(heads, ended, now, every)
            && self.spaced(now)
            && !self.busy
            && self.behind(heads)
            && self.built_ahead.as_ref() != Some(heads)
    }

    /// Which look, if any, the command for a system built elsewhere is
    /// run in at these heads, where `elsewhere` says the machine has one:
    /// the ask where it would ask, else ahead where the spacing after a
    /// switch holds the ask and it has these heads built elsewhere then.
    pub fn look(
        &mut self,
        heads: &Followed,
        ended: &str,
        now: Instant,
        every: Duration,
        elsewhere: bool,
    ) -> Option<Look> {
        if self.should_ask(heads, ended, now, every) {
            return Some(Look::Ask);
        }
        (elsewhere && self.should_build_ahead(heads, ended, now, every)).then_some(Look::Ahead)
    }

    /// Counts these heads as had ahead where the command held its system
    /// back for the ask (`Answer::Held`), so it isn't run again at them
    /// until the ask, and says whether to say so: once at each heads.
    pub fn held_ahead(&mut self, heads: &Followed) -> bool {
        if self.built_ahead.as_ref() == Some(heads) {
            return false;
        }
        self.built_ahead = Some(heads.clone());
        true
    }

    /// Counts what the daemon said holds (`crate::held::HOLDS`), asked
    /// before a look ahead at `heads`, and says whether a pause stops it.
    /// A pause is kept as an ask refused for it would be, so the follower
    /// waits as it would after one, looking ahead at no heads until an
    /// ask of its own goes through; anything else leaves it looking.
    pub fn paused_ahead(
        &mut self,
        heads: &Followed,
        said: &Line,
        ended: &str,
        now: Instant,
        wall: u64,
    ) -> bool {
        let Line::Refused { why, .. } = said else {
            return false;
        };
        if crate::held::paused_by(why).is_none() {
            return false;
        }
        let system = self.system.clone();
        self.answered(heads.clone(), said, ended, system, now, wall);
        true
    }

    /// Counts a system built elsewhere at `at` as had ahead at a look at
    /// `heads`, and says whether to say so. One at the heads isn't had
    /// again until they move. One behind them is had again at each look,
    /// since the command is run again for the system at the heads, so
    /// it's said once at each `at` and the one at the heads is still had
    /// when it comes.
    pub fn had_ahead(&mut self, heads: &Followed, at: &Followed) -> bool {
        if at == heads {
            self.built_ahead = Some(heads.clone());
            return true;
        }
        if self.had_behind.as_ref() == Some(at) {
            return false;
        }
        self.had_behind = Some(at.clone());
        true
    }

    /// Whether the machine runs other heads, or another system, than
    /// `heads`, or isn't known to run any.
    fn behind(&self, heads: &Followed) -> bool {
        self.current
            .as_ref()
            .is_none_or(|runs| runs.heads != *heads || self.system.as_ref() != Some(&runs.system))
    }

    /// Whether a switch was too recent to ask for the next, at `now`.
    fn spaced(&self, now: Instant) -> bool {
        self.switched
            .is_some_and(|switched| now.duration_since(switched) < self.spacing(now))
    }

    /// Whether these heads want asking for, the spacing after a switch
    /// aside.
    fn wants(&mut self, heads: &Followed, ended: &str, now: Instant, every: Duration) -> bool {
        if let Some(when_held) = &self.held {
            if when_held == ended {
                return false;
            }
            self.held = None;
        }
        let Some(asked) = self.asked else {
            return true;
        };
        let since = now.duration_since(asked);
        if let Some((failed, when, wait)) = &self.failed
            && failed == heads
        {
            return now.duration_since(*when) >= *wait;
        }
        let behind = self.behind(heads);
        self.last.as_ref() != Some(heads)
            || since >= every
            || (self.took_behind && behind)
            || (self.busy && (behind || since >= BUSY_AT_MOST) && since >= BUSY_AGAIN)
    }

    /// Counts `why`, which `to_tell` gave at `wall`, as not told, since
    /// its notice couldn't be given, so it's tried again (`crate::tell`).
    pub fn not_told(&mut self, why: &str, wall: u64) {
        self.telling.not_told(why, wall);
    }

    /// Counts what `to_tell` gave as told by a command.
    pub fn told(&mut self) {
        self.telling.told(true);
    }

    /// Why the machine can't update, once each time it stops being able
    /// to, at `wall`, in seconds since 1970 (`crate::tell`).
    pub fn to_tell(&mut self, wall: u64) -> Option<String> {
        self.telling.take(wall)
    }

    /// Gives anything there is to tell at `wall` to `told`, which says
    /// how its notice was given, and counts it so: the follower's loop
    /// calls this each look, so a notice that failed is tried again
    /// though nothing asks. The pause told is then kept for the follower
    /// after this one, which a switch may start at any look.
    pub fn tell(&mut self, wall: u64, told: impl FnOnce(&str) -> Given) {
        if let Some(why) = self.to_tell(wall) {
            match told(&why) {
                Given::Not => self.not_told(&why, wall),
                given => self.telling.told(given == Given::ByCommand),
            }
        }
        if let Some(why) = self.told_file.keep(self.told_kept()) {
            eprintln!("update-to-main: couldn't keep the pause it told: {why}");
        }
    }

    /// Keeps how an ask ended, as `asked` does, and counts it at `wall`, in
    /// seconds since 1970, for what is told by its age: a refusal for a
    /// pause a day old (`crate::tell`). The follower's loop calls this
    /// rather than `asked`, so the two are never paired by hand.
    pub fn answered(
        &mut self,
        heads: Followed,
        ending: &Line,
        ended: &str,
        system: Option<PathBuf>,
        now: Instant,
        wall: u64,
    ) -> Option<String> {
        let at = heads.clone();
        self.answered_at(heads, &at, ending, ended, system, now, wall)
    }

    /// Keeps how an ask made at a look at `heads` ended, as `answered`
    /// does, where the system asked for was built at `at`, which may be
    /// behind them (`built_at`). Its waits are kept at `heads`, where the
    /// next look asks, so a failure waits there as one at the heads does;
    /// what the machine runs is kept at `at`, so the system at `heads` is
    /// still asked for once it's built.
    #[expect(
        clippy::too_many_arguments,
        reason = "answered's own, with the heads asked at beside the look's"
    )]
    pub fn answered_at(
        &mut self,
        heads: Followed,
        at: &Followed,
        ending: &Line,
        ended: &str,
        system: Option<PathBuf>,
        now: Instant,
        wall: u64,
    ) -> Option<String> {
        let waits = self.asked_at(heads, at, ending, ended, system, now);
        if let Line::Refused { why, .. } = ending {
            self.telling.refused(why, wall);
        }
        waits
    }

    /// Keeps how an ask made at `heads` ended, with the machine's last
    /// ending as its file holds it afterwards and the `system` it runs
    /// then, which a switch the ask made has changed. Says why it now
    /// waits for a person, when it does. Only the tests call it, so
    /// nothing outside can keep an ending without its age; the loop goes
    /// through `answered`.
    #[cfg(test)]
    pub(crate) fn asked(
        &mut self,
        heads: Followed,
        ending: &Line,
        ended: &str,
        system: Option<PathBuf>,
        now: Instant,
    ) -> Option<String> {
        let at = heads.clone();
        self.asked_at(heads, &at, ending, ended, system, now)
    }

    /// Keeps how an ask at a look at `heads`, for a system built at `at`,
    /// ended, as `answered_at` says.
    fn asked_at(
        &mut self,
        heads: Followed,
        at: &Followed,
        ending: &Line,
        ended: &str,
        system: Option<PathBuf>,
        now: Instant,
    ) -> Option<String> {
        self.took_behind = false;
        self.system = system;
        self.ended = Some(ended.to_owned());
        self.asked = Some(now);
        self.busy = false;
        self.last = Some(heads.clone());
        if matches!(ending, Line::Done { .. }) {
            self.switched = Some(now);
        }
        if let Line::Failed { why, .. } | Line::Refused { why, .. } = ending {
            self.telling.ended(why);
        }
        match ending {
            Line::Done {
                commit, followed, ..
            }
            | Line::Unchanged {
                commit, followed, ..
            } => {
                self.current = self.ran(at, commit, followed);
                self.took_behind = *at != heads;
                self.failed = None;
                self.dropped = 0;
                self.telling.went_through();
                None
            }
            Line::Failed { why, lines, .. } => {
                let same = self.failed.as_ref().is_some_and(|(h, _, _)| *h == heads);
                self.dropped = if builders_dropped(why, lines) {
                    if same { self.dropped + 1 } else { 1 }
                } else {
                    0
                };
                let wait = if (1..=DROPPED_TRIES).contains(&self.dropped) {
                    DROPPED_AGAIN
                } else {
                    self.telling.failed(&heads, why);
                    FAILED_AGAIN
                };
                self.failed = Some((heads, now, wait));
                None
            }
            Line::Refused { why, .. } if why.starts_with(NEEDS_HOLD) => {
                self.held = Some(ended.to_owned());
                self.telling.waits(why);
                Some(why.clone())
            }
            _ => {
                self.busy = true;
                None
            }
        }
    }
}

/// When the system profile last changed, which every switch does, as an
/// instant: none when it can't be read, or changed before this boot or in
/// what the clock says is the future.
pub fn profile_changed(profile: &Path, now: Instant) -> Option<Instant> {
    let made = fs::symlink_metadata(profile).ok()?.modified().ok()?;
    now.checked_sub(SystemTime::now().duration_since(made).ok()?)
}

/// When the system profile last changed, which every switch does, in
/// seconds since 1970, so a follower knows it across a boot and a start
/// of its own: none when it can't be read. One the clock says is yet to
/// come is given as it is, for what reads it to pass over
/// (`crate::tell`), since the clock may be put right while it stands.
pub fn switched_at(profile: &Path) -> Option<u64> {
    let made = fs::symlink_metadata(profile).ok()?.modified().ok()?;
    let since = made.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(since.as_secs())
}

/// The update-to-main a follower started as `started` should start in its
/// place: the config's `program` where it is one that exists and isn't
/// this one. A program that leads nowhere yet, as midway through a switch,
/// or a follower that can't name itself, starts nothing, since starting a
/// missing file would end the follower and starting itself again would
/// never pause. It's the program as resolved, so what was compared is what
/// runs.
pub fn newer(program: Option<&Path>, started: Option<&Path>) -> Option<PathBuf> {
    let program = fs::canonicalize(program?).ok()?;
    (program != started?).then_some(program)
}

/// Where main and each followed input's branch are, as their hosts say,
/// given where they were at the last look. A hosted main is where its
/// folder last changed instead, since its host wants a token only root
/// holds.
pub fn heads(config: &Config, was: Option<&Followed>) -> Result<Followed, String> {
    let mut heads = Followed::new();
    match &config.hosted {
        None => {
            heads.insert(
                MAIN.to_owned(),
                remote_head(config, &config.repository, &config.branch)?,
            );
        }
        Some(hosted) => {
            if let Some(folder) = folder_head(hosted, was) {
                heads.insert(MAIN.to_owned(), folder);
            }
        }
    }
    // One that moves only when asked is no reason to ask.
    for (name, follow) in config.follows.iter().filter(|(_, follow)| !follow.asked) {
        heads.insert(
            name.clone(),
            remote_head(config, &follow.repository, &follow.branch)?,
        );
    }
    Ok(heads)
}

/// The newest commit that changed a hosted main's folder, as its `changed`
/// command says. A read that fails, or says no commit, keeps the last
/// look's answer, so a host away a moment isn't taken for a move.
fn folder_head(hosted: &Hosted, was: Option<&Followed>) -> Option<String> {
    let read = || {
        let (program, args) = hosted.changed.as_ref()?.split_first()?;
        let mut command = Command::new(program);
        let output = asking_nobody(&mut command)
            .args(args)
            .env("PATH", std::env::join_paths(&hosted.path).ok()?)
            .current_dir(&hosted.checkout)
            .stderr(Stdio::null())
            .output()
            .ok()?;
        let said = String::from_utf8_lossy(&output.stdout);
        let commit = said.lines().last()?.trim();
        (output.status.success() && hosted::is_commit(commit)).then(|| commit.to_owned())
    };
    read().or_else(|| was?.get(MAIN).cloned())
}

fn remote_head(config: &Config, repository: &str, branch: &str) -> Result<String, String> {
    let mut command = Command::new(&config.tools.git);
    let output = asking_nobody(&mut command)
        .args([
            "ls-remote",
            "--exit-code",
            repository,
            &format!("refs/heads/{branch}"),
        ])
        .stderr(Stdio::null())
        .output()
        .map_err(|e| format!("{}: {e}", config.tools.git.display()))?;
    let said = String::from_utf8_lossy(&output.stdout);
    match said.split_whitespace().next() {
        Some(commit) if output.status.success() => Ok(commit.to_owned()),
        _ => Err(format!("{repository} names no {branch}")),
    }
}

/// The system built elsewhere at `heads`, as the config's command says
/// once it has brought it into the store: its last line names its store
/// path, or nothing while none is built at those heads yet. A command that
/// fails, or names something other than a store path, says why, so the
/// follower asks nothing at those heads rather than having them built
/// here. Each head is given as NAME=COMMIT after the command's own
/// arguments, as an ask names it (`named`). The follower waits on it, so
/// a command still running `within` is ended, and whatever it started is
/// ended once it ends, as `ended` ends them, so nothing it left behind
/// holds the follower by its streams; each stream is read for at most
/// `END_GRACE` after that, and only its last `SAID_AT_MOST` bytes or so
/// are kept. It's told which look runs it by `LOOK` in its environment.
pub fn built_elsewhere(
    said: &[String],
    heads: &Followed,
    within: Duration,
    look: Look,
) -> Result<Option<String>, String> {
    let (program, args) = said
        .split_first()
        .ok_or("the command for a system built elsewhere is empty")?;
    let mut command = Command::new(program);
    let mut child = asking_nobody(&mut command)
        .env(LOOK, look.word())
        .args(args)
        .args(
            named(heads)
                .into_iter()
                .map(|(name, commit)| format!("{name}={commit}")),
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let stdout = kept(child.stdout.take());
    let stderr = kept(child.stderr.take());
    let ended = ended_within(&mut child, within).map_err(|e| {
        format!("{program}: the wait on it failed, so what it started was ended: {e}")
    })?;
    let until = Instant::now() + END_GRACE;
    let (stdout, stderr) = (said_by(stdout, until), said_by(stderr, until));
    let Some(status) = ended else {
        return Err(format!(
            "{program} still ran after {} seconds, so it was ended: {}",
            within.as_secs(),
            last_said(&stderr)
        ));
    };
    if !status.success() {
        return Err(format!("{program} ended {status}: {}", last_said(&stderr)));
    }
    match stdout.lines().map(str::trim).rfind(|line| !line.is_empty()) {
        None => Ok(None),
        // Its why, at the ask, is the last it said on its error stream.
        Some(HELD) if stderr.trim().is_empty() => Ok(Some(HELD.to_owned())),
        Some(HELD) => Ok(Some(format!("{HELD_BECAUSE}{}", last_said(&stderr)))),
        Some(path) if crate::elsewhere::is_store_path(path) => Ok(Some(path.to_owned())),
        Some(other) => Err(format!("{program} named {other:?}, not a store path")),
    }
}

/// The name of the word in its environment that tells a command for a
/// system built elsewhere which look runs it (`Look`). Only `ahead` may
/// hold a copy back: none, or any other word, is the ask, since a
/// follower from before this sets none.
pub const LOOK: &str = "UPDATE_TO_MAIN_LOOK";

/// What a command for a system built elsewhere prints, looking ahead,
/// where it has the system built and signed elsewhere and holds the copy
/// back for the ask. Printing nothing still says none is built yet, as
/// it did before the word, so a command that never prints this is run
/// again at each look ahead, as before; one that does isn't run again
/// at those heads until the ask. `built_elsewhere` passes it through as
/// said, and `Look::answer` judges it. At the ask, it says the command
/// holds its system on its door until the switch may go, as a door that
/// copies only then does (`update-to-main clear`), and the follower
/// asks again at its next look: nothing is copied for a switch that
/// would wait, so nothing crosses a home line for a system main may move
/// past before it runs.
pub const HELD: &str = "held";

/// How `built_elsewhere` gives `HELD` with the last line the command
/// said on its error stream, its why.
const HELD_BECAUSE: &str = "held: ";

/// What the follower makes of a command's answer at a look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It named this system.
    Named(String),
    /// Looking ahead, it holds its system back for the ask (`HELD`).
    Held,
    /// At the ask, it holds its system until its switch may go, for this
    /// why, so nothing is asked, and the time it holds it is counted
    /// (`HeldAtTheAsk`).
    Holds(String),
    /// Nothing is asked, for this why, said once until it changes.
    Unbuilt(String),
}

/// How long a command for a system built elsewhere has held its system
/// at the ask on a check the follower's switch waits on for a while at
/// most, such as someone at the machine: from the first held ask of a
/// stretch to its last, ended by thirty minutes with none, as a busy
/// check's stretch is (`crate::busy::A_STRETCH_ENDS_AFTER`). The next ask
/// names it (`with_system`) and spends it, whatever that ask comes to, so
/// the switch's own wait counts it as waited and someone staying at the
/// machine holds the switch no longer than a check may, while no other
/// system is asked for with time this one was held. It lives only in the
/// follower, so a follower started again forgets it and the switch waits
/// its whole time, as before any was counted.
#[derive(Clone, Copy, Debug, Default)]
pub struct HeldAtTheAsk {
    stretch: Option<(Instant, Instant)>,
}

impl HeldAtTheAsk {
    /// Counts what the command answered now, when it held its system at
    /// the ask on a check in `config` (`heard_at`), and gives it back.
    pub fn heard(&mut self, answer: Answer, config: &Config) -> Answer {
        self.heard_at(answer, &config.refuse_while, Instant::now())
    }

    /// Counts what the command answered at `now`, when it held its system
    /// at the ask (`held`), and gives the answer back unchanged.
    pub fn heard_at(
        &mut self,
        answer: Answer,
        refuse_while: &[crate::config::Busy],
        now: Instant,
    ) -> Answer {
        if let Answer::Holds(why) = &answer {
            self.held(why, refuse_while, now);
        }
        answer
    }

    /// Counts an ask the command held at `now` for `why`, only when `why`
    /// names a check in `refuse_while` the follower's switch waits on for
    /// a while at most: time held for anything else, as a call, isn't time
    /// spent waiting on what root would wait on, so the switch waits its
    /// whole time for that.
    pub fn held(&mut self, why: &str, refuse_while: &[crate::config::Busy], now: Instant) {
        let waited_on = refuse_while.iter().any(|busy| {
            busy.follower_waits
                && busy.follower_waits_at_most.is_some()
                && !busy.why.is_empty()
                && why.contains(busy.why.as_str())
        });
        if !waited_on {
            return;
        }
        self.stretch = Some(match self.going(now) {
            Some((began, _)) => (began, now),
            None => (now, now),
        });
    }

    /// How long the stretch going at `now` held the system, to its last
    /// held ask, when `look` is the ask: nothing looking ahead, which asks
    /// nothing, nor when no stretch is going.
    pub fn for_how_long(&self, look: Look, now: Instant) -> Duration {
        match look {
            Look::Ask => self.going(now).map_or(Duration::ZERO, |(began, last)| {
                last.saturating_duration_since(began)
            }),
            Look::Ahead => Duration::ZERO,
        }
    }

    /// Spends the stretch once `look`'s ask named it: an ask a daemon
    /// refused, one from before `held` was read among them, is asked next
    /// without it, and the next system counts from nothing.
    pub fn asked(&mut self, look: Look) {
        if matches!(look, Look::Ask) {
            self.stretch = None;
        }
    }

    /// The stretch, while its last held ask is within thirty minutes of
    /// `now`.
    fn going(&self, now: Instant) -> Option<(Instant, Instant)> {
        self.stretch.filter(|&(_, last)| {
            now.saturating_duration_since(last)
                <= Duration::from_secs(crate::busy::A_STRETCH_ENDS_AFTER)
        })
    }
}

/// Which look runs a command for a system built elsewhere, told it as
/// `LOOK`. On 6 December a machine's home line took ten copies of signed
/// systems in under three hours, two over 100 MB in their minute, and
/// one was copied while the spacing held its ask and never run, since a
/// newer one overtook it. So a command may have a system built and
/// signed elsewhere ahead, and bring it in only when it's asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// The spacing after a switch holds the ask: the command may bring
    /// nothing in, and name nothing, until it's asked for.
    Ahead,
    /// The follower asks at once for what the command names.
    Ask,
}

impl Look {
    /// The word `LOOK` says.
    fn word(self) -> &'static str {
        match self {
            Look::Ahead => "ahead",
            Look::Ask => "ask",
        }
    }

    /// What this look makes of what the command said
    /// (`built_elsewhere`). `HELD` is an answer only ahead: at the ask
    /// it names no system, so nothing is asked.
    pub fn answer(self, said: Result<Option<String>, String>) -> Answer {
        match said {
            Ok(Some(word)) if word == HELD || word.starts_with(HELD_BECAUSE) => match self {
                Look::Ahead => Answer::Held,
                Look::Ask => Answer::Holds(match word.strip_prefix(HELD_BECAUSE) {
                    Some(why) => {
                        format!("the command holds its system until its switch may go: {why}")
                    }
                    None => format!("the command said {HELD} at the ask"),
                }),
            },
            Ok(Some(path)) => Answer::Named(path),
            Ok(None) => {
                Answer::Unbuilt("no system is built elsewhere at these heads yet".to_owned())
            }
            Err(why) => Answer::Unbuilt(why),
        }
    }
}

/// Says the command held a system built elsewhere at `heads` back for
/// the ask, looking ahead.
pub fn held_ahead_at(heads: &Followed) -> String {
    let at = asking_at(heads, None);
    let at = at.strip_prefix("asking at ").unwrap_or(&at);
    format!("held ahead at {at}; the command brings it in at the ask")
}

/// The most of each stream a command for a system built elsewhere says
/// that's kept: its end, where the path and the why are; the rest is read
/// and dropped, so the command never waits on a full pipe.
const SAID_AT_MOST: usize = 64 * 1024;

/// The most of a failing command's last line of its error stream the
/// follower says, as busy's checks keep their last word short: enough
/// for a why, not a log.
const WHY_AT_MOST: usize = 200;

/// How long a command for a system built elsewhere, and what it started,
/// has to end once asked to, and its streams to be read once it has:
/// long enough to let go of a lock or a connection, short beside a look.
pub const END_GRACE: Duration = Duration::from_secs(5);

/// How often the follower looks whether a command it waits on has ended.
const ENDED_EVERY: Duration = Duration::from_millis(100);

/// A stream read on a thread of its own: what it has kept so far, and
/// word once it has ended, so the follower can stop waiting on a stream
/// something it never started still holds open.
struct Kept {
    said: Arc<Mutex<Vec<u8>>>,
    ended: mpsc::Receiver<()>,
}

/// Reads `stream` on a thread of its own, keeping its last
/// `SAID_AT_MOST` bytes or so.
fn kept(stream: Option<impl Read + Send + 'static>) -> Option<Kept> {
    let mut stream = stream?;
    let said = Arc::new(Mutex::new(Vec::new()));
    let (ends, ended) = mpsc::channel();
    let keeping = Arc::clone(&said);
    thread::spawn(move || {
        let mut piece = [0; 8192];
        while let Ok(read) = stream.read(&mut piece) {
            if read == 0 {
                break;
            }
            let mut kept = keeping.lock().unwrap_or_else(PoisonError::into_inner);
            kept.extend_from_slice(&piece[..read]);
            if kept.len() > 2 * SAID_AT_MOST {
                let over = kept.len() - SAID_AT_MOST;
                kept.drain(..over);
            }
        }
        let _ = ends.send(());
    });
    Some(Kept { said, ended })
}

/// What a stream `kept` read said, as text: all of it once it ended, or
/// what it had kept by `until` where something still holds it open.
fn said_by(reading: Option<Kept>, until: Instant) -> String {
    let Some(reading) = reading else {
        return String::new();
    };
    let _ = reading
        .ended
        .recv_timeout(until.saturating_duration_since(Instant::now()));
    let said = reading.said.lock().unwrap_or_else(PoisonError::into_inner);
    String::from_utf8_lossy(&said).into_owned()
}

/// The last line of `said` that isn't blank, as the follower's journal
/// carries it: quoted, so nothing in it reads as a line of the
/// follower's own or moves a terminal reading the log, and cut to its
/// first `WHY_AT_MOST` bytes.
fn last_said(said: &str) -> String {
    let Some(last) = said.lines().map(str::trim).rfind(|line| !line.is_empty()) else {
        return "it said nothing".to_owned();
    };
    let end = (0..=last.len().min(WHY_AT_MOST))
        .rev()
        .find(|&at| last.is_char_boundary(at))
        .unwrap_or(0);
    format!("{:?}", &last[..end])
}

/// How `child` ended, or none once it ran `within`; either way what is
/// left of its group is ended after (`ended`), so nothing it started
/// runs on or keeps its streams open.
fn ended_within(child: &mut Child, within: Duration) -> io::Result<Option<ExitStatus>> {
    let group = libc::pid_t::try_from(child.id()).unwrap_or(libc::pid_t::MAX);
    let until = Instant::now() + within;
    // A wait that fails still ends the group, so nothing the command
    // started outlives the error.
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(Some(status)),
            Ok(None) if Instant::now() >= until => break Ok(None),
            Ok(None) => thread::sleep(ENDED_EVERY),
            Err(error) => break Err(error),
        }
    };
    ended(group, child);
    status
}

/// Ends what is left of `group`, the command's own (`process_group(0)`),
/// whose leader is `child`: asked with SIGTERM first, so a command can let
/// go of what it holds and a copy stop between paths, then made to with
/// SIGKILL once `END_GRACE` has passed. A leader that can't be ended even
/// so is left unreaped rather than waited on for good. A leader already
/// reaped leaves its number on the group while anything in it lives, so
/// the number names no other process; with nothing left the first signal
/// finds no group, and nothing is waited on.
fn ended(group: libc::pid_t, child: &mut Child) {
    let signal = |signal| {
        // SAFETY: kill only sends a signal, to the command's own group.
        unsafe { libc::kill(-group, signal) == 0 }
    };
    if !signal(libc::SIGTERM) {
        return;
    }
    let until = Instant::now() + END_GRACE;
    while Instant::now() < until {
        let leader_ended = !matches!(child.try_wait(), Ok(None));
        if leader_ended && !signal(0) {
            return;
        }
        thread::sleep(ENDED_EVERY);
    }
    signal(libc::SIGKILL);
    let until = Instant::now() + END_GRACE;
    while matches!(child.try_wait(), Ok(None)) && Instant::now() < until {
        thread::sleep(ENDED_EVERY);
    }
}

/// The line the follower says as it asks, before its stamp: the heads,
/// each `name@` and its first twelve, as cadence and to-do read the line
/// by them (main's name is empty), and after them the system built
/// elsewhere it asks for, if any.
pub fn asking_at(heads: &Followed, system: Option<&str>) -> String {
    let mut at: Vec<String> = heads
        .iter()
        .map(|(name, commit)| format!("{name}@{}", crate::git::short(commit)))
        .collect();
    if let Some(system) = system {
        at.push(format!("{}@{system}", crate::update::SYSTEM));
    }
    format!("asking at {}", at.join(" "))
}

/// What the follower says when a system built elsewhere at `heads` is
/// had ahead of its ask, as an ask's line says its heads.
pub fn had_ahead_at(heads: &Followed, system: Option<&str>) -> String {
    let asking = asking_at(heads, system);
    let at = asking.strip_prefix("asking at ").unwrap_or(&asking);
    format!("had ahead at {at}, and asks for it once the spacing after a switch ends")
}

/// Each head as an ask names it: main as `self`, each followed input by
/// its own name.
pub fn named(heads: &Followed) -> Vec<(String, String)> {
    heads
        .iter()
        .map(|(name, commit)| {
            let name = if name == MAIN {
                crate::update::OWN
            } else {
                name
            };
            (name.to_owned(), commit.clone())
        })
        .collect()
}

/// The follower's ask for `system`, built elsewhere at `heads`: main's
/// commit as `self` and the system, since an ask naming a system names no
/// other input (its own `built-with` says those), and the whole seconds
/// the command `held` it before, when any (`HeldAtTheAsk`); none when
/// main's head isn't known.
pub fn with_system(
    heads: &Followed,
    system: &str,
    held: Duration,
) -> Option<Vec<(String, String)>> {
    let main = heads.get(MAIN)?;
    let mut ask = vec![
        (crate::update::OWN.to_owned(), main.clone()),
        (crate::update::SYSTEM.to_owned(), system.to_owned()),
    ];
    if held.as_secs() > 0 {
        ask.push((
            crate::update::HELD_FOR.to_owned(),
            held.as_secs().to_string(),
        ));
    }
    Some(ask)
}

/// The heads `system`, built elsewhere, was built at by its own files,
/// where they name other commits than `heads`, the ones the follower
/// looked at: the command answers the newest system it has signed, which
/// while main lands faster than a build is a merge or two behind. On 5
/// December two systems were signed and overtaken by main before either
/// was asked for, so the machine stayed on one generation for an hour
/// while each landing waited on the next. Asked for at its own heads, the
/// ask names the commit the system says, and the follower counts what the
/// machine runs at those heads (`Follower::answered_at`), so its next look
/// asks at main's again. The daemon judges such a system as any other:
/// signed, this machine's, on main's line and newer than what runs, so an
/// older one is refused, never taken. `heads` itself where the system's
/// files name no other heads, can't be read whole, or name something that
/// isn't a whole commit, since the daemon judges and refuses those as
/// before. An error where it names others and they're `runs`, the heads
/// the follower knows the machine runs (`Follower::runs_heads`), so what
/// it already took isn't asked for again while the newer builds.
pub fn built_at(
    heads: &Followed,
    system: &Path,
    runs: Option<&Followed>,
) -> Result<Followed, String> {
    let Some(said) = said_heads(heads, system) else {
        return Ok(heads.clone());
    };
    if said != *heads && runs == Some(&said) {
        return Err(format!(
            "the newest system built elsewhere, {}, is the one that runs, and none is built \
             at these heads yet",
            system.display()
        ));
    }
    Ok(said)
}

/// The commit `system` says it was built at for each of `heads`' names:
/// main's from its `built-from`, each input's from its `built-with`. None
/// where a file can't be read, or names none for one of them, or names
/// one that isn't a whole commit in lowercase: the system's word, which
/// nothing has checked the signature of yet, so nothing else of it
/// reaches an ask or a line the follower says.
fn said_heads(heads: &Followed, system: &Path) -> Option<Followed> {
    // Unread is none: the ask is made at the look's heads, and the daemon
    // reads this same file and refuses with its own words why.
    let from = fs::read_to_string(system.join(crate::elsewhere::BUILT_FROM)).ok()?;
    // Unread but for one not there, which follows nothing, is none, as
    // built-from is: the daemon reads it too and says why it refuses.
    let with = match fs::read_to_string(system.join(crate::elsewhere::BUILT_WITH)) {
        Ok(text) => serde_json::from_str::<Followed>(&text).ok()?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Followed::new(),
        Err(_) => return None,
    };
    heads
        .keys()
        .map(|name| {
            let commit = if name == MAIN { &from } else { with.get(name)? };
            crate::elsewhere::is_lowercase_commit(commit).then(|| (name.clone(), commit.clone()))
        })
        .collect()
}

/// Why a system built elsewhere isn't asked for when main's head isn't
/// known.
pub fn no_main() -> String {
    "main's head isn't known, and a system built elsewhere is asked for at it".to_owned()
}

/// How long the command for a system built elsewhere may run, as the
/// follower waits on it: long enough to copy a system in. It is asked to
/// end first (`END_GRACE`), so a copy cut short is taken up again at the
/// next look where the command's copy resumes path by path.
pub const BUILT_ELSEWHERE_WITHIN: Duration = Duration::from_mins(15);

/// How long a system built elsewhere that the daemon refused is held back
/// at the heads it was refused at, with its command not run again
/// meanwhile: long enough that a refusal of the system itself (its key,
/// its machine, its commits) isn't judged again at each look, and shorter
/// than a busy check's stretch (`crate::busy::A_STRETCH_ENDS_AFTER`) by
/// the door command's own allowance and a look, so a check that may refuse
/// only so long still lets the ask through at the stretch's end. The wait
/// doesn't grow with each refusal, since most refusals (a call, a pause, a
/// load) lift by themselves and the next ask should follow soon after.
pub const REFUSED_AGAIN: Duration = Duration::from_mins(5);
const _: () = assert!(
    REFUSED_AGAIN.as_secs()
        + BUILT_ELSEWHERE_WITHIN.as_secs()
        + END_GRACE.as_secs()
        + LOOK_EVERY.as_secs()
        < crate::busy::A_STRETCH_ENDS_AFTER,
    "a refused system held back past a busy check's stretch would start a new stretch each ask"
);

/// The system built elsewhere the daemon last refused, held back at the
/// heads it was asked at until `REFUSED_AGAIN` has passed, and how many
/// asks running it was refused for the same words, so a refusal that
/// never lifts is said as one.
#[derive(Debug, Default)]
pub struct Refused {
    held: Option<Held>,
    /// The system built behind the heads whose ask last failed or was
    /// refused, held back by its path whatever heads are looked at, since
    /// the command names it again at each landing on main until a newer
    /// one is signed.
    behind: Option<HeldBehind>,
}

#[derive(Debug)]
struct HeldBehind {
    system: String,
    /// How its ask ended, as the follower says it: "failed" or "was
    /// refused".
    ended: &'static str,
    why: String,
    when: Instant,
    wait: Duration,
}

#[derive(Debug)]
struct Held {
    heads: Followed,
    system: String,
    why: String,
    when: Instant,
    times: u32,
}

impl Refused {
    /// Why nothing is asked at `heads` at `now`, while the system refused
    /// at them is held back; the same words for the whole wait, since the
    /// follower says why it asks nothing once until it changes.
    pub fn holding(&self, heads: &Followed, now: Instant) -> Option<String> {
        let held = self.held.as_ref()?;
        (held.heads == *heads && now.duration_since(held.when) < REFUSED_AGAIN).then(|| {
            let times = match held.times {
                1 => String::new(),
                times => format!(" {times} times running"),
            };
            format!(
                "{} was refused{times} at these heads, so it's asked for again {} minutes \
                 after: {}",
                held.system,
                REFUSED_AGAIN.as_secs() / 60,
                held.why
            )
        })
    }

    /// Keeps how an ask for `system` at `heads` ended at `now`: a refusal,
    /// other than for a held change a person may grant, holds it back; an
    /// ask that never reached the daemon (no `ending`) changes nothing,
    /// since nothing was judged; any other ending lets it go.
    pub fn answered(
        &mut self,
        heads: &Followed,
        system: &str,
        ending: Option<&Line>,
        now: Instant,
    ) {
        match ending {
            None => {}
            Some(Line::Refused { why, .. }) if !why.starts_with(NEEDS_HOLD) => {
                let times = self
                    .held
                    .as_ref()
                    .filter(|held| {
                        held.heads == *heads && held.system == system && held.why == *why
                    })
                    .map_or(1, |held| held.times.saturating_add(1));
                self.held = Some(Held {
                    heads: heads.clone(),
                    system: system.to_owned(),
                    why: why.clone(),
                    when: now,
                    times,
                });
            }
            Some(_) => self.held = None,
        }
    }

    /// Why `system`, built behind the heads, isn't asked for at `now`,
    /// while its last ask's failure or refusal holds it back: a refusal
    /// for `REFUSED_AGAIN`, a failure for `FAILED_AGAIN`, as one at the
    /// heads waits at them.
    pub fn holding_behind(&self, system: &str, now: Instant) -> Option<String> {
        let held = self.behind.as_ref()?;
        (held.system == system && now.duration_since(held.when) < held.wait).then(|| {
            format!(
                "{} was asked for behind these heads and {}, so it's asked for again {} \
                 minutes after: {}",
                held.system,
                held.ended,
                held.wait.as_secs() / 60,
                held.why
            )
        })
    }

    /// Keeps how an ask for `system`, built behind the heads, ended at
    /// `now`: a failure or a refusal, other than for a held change a
    /// person may grant, holds it back by its path; an ask that never
    /// reached the daemon changes nothing; any other ending lets it go.
    pub fn answered_behind(&mut self, system: &str, ending: Option<&Line>, now: Instant) {
        let wait = match ending {
            None => return,
            Some(Line::Refused { why, .. }) if !why.starts_with(NEEDS_HOLD) => {
                Some(("was refused", why, REFUSED_AGAIN))
            }
            Some(Line::Failed { why, .. }) => Some(("failed", why, FAILED_AGAIN)),
            Some(_) => None,
        };
        self.behind = wait.map(|(ended, why, wait)| HeldBehind {
            system: system.to_owned(),
            ended,
            why: why.clone(),
            when: now,
            wait,
        });
    }
}

/// Keeps a command the follower runs from asking anyone for a login. It
/// runs in the account's session from the moment the account signs in,
/// before the credential broker that hands out its host's tokens is up,
/// so a credential helper that gives nothing yet sent git to the session's
/// askpass, and the desktop showed a sign-in nobody could answer (Joel, 8
/// November: "everytime i boot it asks me for a delta git login"). Git
/// asks an askpass whether or not terminal prompts are off, so both go,
/// with git told not to ask at all; a look that gets no answer is taken
/// again in `LOOK_EVERY`, once the broker can give one. A look whose host
/// stops answering ends once it has stalled, and is taken again too.
fn asking_nobody(command: &mut Command) -> &mut Command {
    git::ending_stalls(command)
        .env_remove("SSH_ASKPASS")
        .env_remove("GIT_ASKPASS")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "credential.interactive")
        .env("GIT_CONFIG_VALUE_0", "false")
        .stdin(Stdio::null())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn what_it_runs_can_ask_nobody_for_a_login() {
        let mut command = Command::new("git");
        command
            .env("SSH_ASKPASS", "/the/desktops/askpass")
            .env("GIT_ASKPASS", "/another/askpass");
        asking_nobody(&mut command);
        let envs: Vec<_> = command.get_envs().collect();
        for askpass in ["SSH_ASKPASS", "GIT_ASKPASS"] {
            assert!(
                envs.contains(&(OsStr::new(askpass), None)),
                "{askpass} reaches it: {envs:?}"
            );
        }
        for (key, value) in [
            ("GIT_TERMINAL_PROMPT", "0"),
            ("GIT_CONFIG_KEY_0", "credential.interactive"),
            ("GIT_CONFIG_VALUE_0", "false"),
            ("GIT_HTTP_LOW_SPEED_TIME", "60"),
        ] {
            assert!(
                envs.contains(&(OsStr::new(key), Some(OsStr::new(value)))),
                "{key} isn't {value}: {envs:?}"
            );
        }
    }

    #[test]
    fn a_hosted_mains_folder_is_read_without_a_login_prompt() {
        let hosted = hosted_saying(&format!(
            "[ -z \"${{SSH_ASKPASS-}}\" ] && [ \"$GIT_TERMINAL_PROMPT\" = 0 ] \
             && [ \"$GIT_CONFIG_VALUE_0\" = false ] && echo {COMMIT}"
        ));
        assert_eq!(folder_head(&hosted, None).as_deref(), Some(COMMIT));
    }

    #[test]
    fn an_update_is_stale_once_main_moves_past_a_long_fetch_but_a_build_runs_on() {
        let long = STALE_AFTER;
        assert!(stale(&at("a"), &at("b"), Some(&Line::Fetching), long));
        assert!(
            !stale(&at("a"), &at("a"), Some(&Line::Fetching), long),
            "main hasn't moved"
        );
        assert!(
            !stale(
                &at("a"),
                &at("b"),
                Some(&Line::Fetching),
                Duration::from_mins(29)
            ),
            "a short fetch finishes rather than start again at each merge"
        );
        let building = Line::Building {
            commit: "c".to_owned(),
        };
        assert!(
            !stale(&at("a"), &at("b"), Some(&building), Duration::from_hours(2)),
            "a build finishes and switches, however long main has moved past it"
        );
        let switching = Line::Switching {
            commit: "c".to_owned(),
        };
        assert!(
            !stale(&at("a"), &at("b"), Some(&switching), long),
            "a switch runs on"
        );
    }

    const EVERY: Duration = Duration::from_secs(600);

    pub(crate) fn at(commit: &str) -> Followed {
        Followed::from([("core".to_owned(), commit.to_owned())])
    }

    fn done() -> Line {
        Line::Unchanged {
            commit: "c".to_owned(),
            followed: Followed::new(),
            boots: None,
        }
    }

    pub(crate) fn refused(why: &str) -> Line {
        Line::Refused {
            commit: None,
            why: why.to_owned(),
        }
    }

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    fn hosted_saying(script: &str) -> Hosted {
        Hosted {
            user: "someone".to_owned(),
            checkout: std::env::temp_dir(),
            directory: "flake".to_owned(),
            token: Vec::new(),
            changed: Some(vec!["sh".to_owned(), "-c".to_owned(), script.to_owned()]),
            api: None,
            may_fetch: None,
            fetched: None,
            path: std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect(),
            inputs: Vec::new(),
        }
    }

    #[test]
    fn a_hosted_main_is_where_its_folder_last_changed() {
        let hosted = hosted_saying(&format!("echo a warning first; echo {COMMIT}"));
        assert_eq!(folder_head(&hosted, None).as_deref(), Some(COMMIT));
    }

    /// A command for a system built elsewhere that runs `script`, which
    /// reads the heads as its arguments.
    fn built_by(script: &str) -> Vec<String> {
        ["sh", "-c", script, "built"].map(str::to_owned).to_vec()
    }

    /// Long enough for any stand-in command but the one that runs too long.
    const WITHIN: Duration = Duration::from_secs(30);

    #[test]
    fn a_system_built_elsewhere_is_the_one_its_command_names_at_the_heads() {
        let other = "b".repeat(40);
        let heads = Followed::from([
            (MAIN.to_owned(), COMMIT.to_owned()),
            ("core".to_owned(), other.clone()),
        ]);
        let system = format!("/nix/store/{}-nixos-system-here", "n".repeat(32));
        let script = format!(
            "[ \"$1\" = self={COMMIT} ] && [ \"$2\" = core={other} ] && [ $# = 2 ] || exit 9; \
             echo copying it in first; echo {system}; echo"
        );
        assert_eq!(
            built_elsewhere(&built_by(&script), &heads, WITHIN, Look::Ask),
            Ok(Some(system)),
            "the command wasn't given main as self and core by name, or its path wasn't taken"
        );
        assert_eq!(
            built_elsewhere(&built_by("true"), &heads, WITHIN, Look::Ask),
            Ok(None),
            "a command naming nothing was taken for a system"
        );
        let system = format!("/nix/store/{}-nixos-system-here", "n".repeat(32));
        assert_eq!(
            with_system(&heads, &system, Duration::ZERO),
            Some(vec![
                ("self".to_owned(), COMMIT.to_owned()),
                ("system".to_owned(), system.clone()),
            ]),
            "the ask for a built system didn't name main as self and the system alone"
        );
        assert_eq!(
            with_system(&heads, &system, Duration::from_millis(900_400)),
            Some(vec![
                ("self".to_owned(), COMMIT.to_owned()),
                ("system".to_owned(), system.clone()),
                ("held".to_owned(), "900".to_owned()),
            ]),
            "the ask for a system held before didn't say for how many whole seconds"
        );
        let no_main = Followed::from([("core".to_owned(), other)]);
        assert_eq!(
            with_system(&no_main, &system, Duration::ZERO),
            None,
            "a system was asked for with no main head"
        );
    }

    /// The checks a door's held answers are read against: someone at the
    /// machine, whom a follower's switch waits on 45 minutes at most; a
    /// call, which refuses any switch, which no follower waits on though it
    /// names a cap; and an open launcher, which a follower waits on with no
    /// cap.
    fn held_on() -> Vec<crate::config::Busy> {
        let busy = |why: &str, follower_waits: bool, at_most: Option<u64>| crate::config::Busy {
            command: vec!["false".to_owned()],
            why: why.to_owned(),
            follower_waits,
            follower_waits_at_most: at_most,
            every_ask_waits: false,
            refuses_the_ask_alone: false,
            refuses_at_most: None,
            says: crate::config::Says::Beside,
        };
        vec![
            busy("someone is at the machine", true, Some(2700)),
            busy("a call is on", false, Some(2700)),
            busy("the launcher is open", true, None),
        ]
    }

    /// A command holding its system at the ask on someone at the machine
    /// is counted from its first held ask to its last while each next
    /// comes within thirty minutes, whichever systems they held, and from
    /// nothing after a longer gap; only the ask is told it.
    #[test]
    fn a_system_held_at_the_ask_counts_its_stretch() {
        let stretch = Duration::from_secs(crate::busy::A_STRETCH_ENDS_AFTER);
        let minutes = |n: u64| Duration::from_secs(n * 60);
        let checks = held_on();
        let why = "the command holds its system until its switch may go: \
                   \"someone is at the machine\"";
        let then = Instant::now();
        let mut held = HeldAtTheAsk::default();
        assert_eq!(
            held.for_how_long(Look::Ask, then),
            Duration::ZERO,
            "a system never held was counted as held"
        );
        held.held(why, &checks, then);
        held.held(why, &checks, then + minutes(20));
        held.held(why, &checks, then + minutes(45));
        assert_eq!(
            held.for_how_long(Look::Ask, then + minutes(50)),
            minutes(45),
            "held asks each within thirty minutes weren't counted from the first to the last"
        );
        assert_eq!(
            held.for_how_long(Look::Ahead, then + minutes(50)),
            Duration::ZERO,
            "a look ahead, which asks nothing, was told how long its system was held"
        );
        assert_eq!(
            held.for_how_long(Look::Ask, then + minutes(45) + stretch),
            minutes(45),
            "a stretch was ended at its thirty minutes rather than after them"
        );
        assert_eq!(
            held.for_how_long(Look::Ask, then + minutes(46) + stretch),
            Duration::ZERO,
            "a stretch whose last held ask was over thirty minutes ago was counted on"
        );
        held.held(why, &checks, then + minutes(46) + stretch);
        held.held(why, &checks, then + minutes(50) + stretch);
        assert_eq!(
            held.for_how_long(Look::Ask, then + minutes(51) + stretch),
            minutes(4),
            "a held ask after a stretch ended didn't begin another"
        );
    }

    /// What a door held its system for counts only when it names a check a
    /// follower's switch waits on for a while at most: a call's time isn't
    /// someone's at the machine, nor is an open launcher's, which holds
    /// with no cap, and words naming no check count nothing.
    #[test]
    fn only_a_hold_on_what_the_switch_waits_on_is_counted() {
        let minutes = |n: u64| Duration::from_secs(n * 60);
        let checks = held_on();
        let then = Instant::now();
        let mut held = HeldAtTheAsk::default();
        for why in [
            "the command holds its system until its switch may go: \"a call is on\"",
            "the command holds its system until its switch may go: \"the launcher is open\"",
            "the command holds its system until its switch may go: \"the door's room didn't \
             give its units, so whether its switch may go is unread\"",
            "the command said held at the ask",
        ] {
            held.held(why, &checks, then);
            held.held(why, &checks, then + minutes(20));
            assert_eq!(
                held.for_how_long(Look::Ask, then + minutes(21)),
                Duration::ZERO,
                "a hold on what no follower's switch waits on a while was counted: {why}"
            );
        }
        let mut nameless = checks.clone();
        nameless[0].why = String::new();
        held.held("anything", &nameless, then);
        held.held("anything", &nameless, then + minutes(20));
        assert_eq!(
            held.for_how_long(Look::Ask, then + minutes(21)),
            Duration::ZERO,
            "a check saying no why named every hold"
        );
    }

    /// The ask that names a stretch spends it, whatever it comes to, so a
    /// refused ask is asked again without it and the next system counts
    /// from nothing; a look ahead spends nothing.
    #[test]
    fn an_ask_spends_the_stretch_it_names() {
        let minutes = |n: u64| Duration::from_secs(n * 60);
        let checks = held_on();
        let why = "held: someone is at the machine";
        let then = Instant::now();
        let mut held = HeldAtTheAsk::default();
        // Only a hold at the ask is heard as one, not a word unbuilt.
        held.heard_at(Answer::Unbuilt(why.to_owned()), &checks, then);
        assert_eq!(
            held.heard_at(Answer::Holds(why.to_owned()), &checks, then),
            Answer::Holds(why.to_owned()),
            "a hold at the ask wasn't given back as it was heard"
        );
        held.heard_at(Answer::Holds(why.to_owned()), &checks, then + minutes(10));
        held.heard_at(Answer::Unbuilt(why.to_owned()), &checks, then + minutes(10));
        held.asked(Look::Ahead);
        assert_eq!(
            held.for_how_long(Look::Ask, then + minutes(11)),
            minutes(10),
            "a look ahead spent the stretch it never named"
        );
        held.asked(Look::Ask);
        assert_eq!(
            held.for_how_long(Look::Ask, then + minutes(11)),
            Duration::ZERO,
            "a stretch an ask named was named again"
        );
        held.held(why, &checks, then + minutes(12));
        held.held(why, &checks, then + minutes(14));
        assert_eq!(
            held.for_how_long(Look::Ask, then + minutes(15)),
            minutes(2),
            "a stretch after an ask didn't count from its own first held ask"
        );
    }

    #[test]
    fn a_command_for_a_system_built_elsewhere_that_fails_says_why() {
        let heads = Followed::from([(MAIN.to_owned(), COMMIT.to_owned())]);
        let failed = built_elsewhere(
            &built_by("echo the door is away >&2; echo >&2; exit 3"),
            &heads,
            WITHIN,
            Look::Ask,
        );
        assert!(
            failed
                .as_ref()
                .is_err_and(|why| why.ends_with(": \"the door is away\"")),
            "a failed command didn't say its last words, quoted: {failed:?}"
        );
        let forged = built_elsewhere(
            &built_by(&format!(
                "printf 'asking at @x core@{COMMIT}\\033[2J%0300d\\n' 0 >&2; exit 1"
            )),
            &heads,
            WITHIN,
            Look::Ask,
        );
        assert!(
            forged.as_ref().is_err_and(|why| why.contains("\\u{1b}")
                && !why.contains('\u{1b}')
                && why.len() < WHY_AT_MOST + 100),
            "a failed command's last words weren't quoted and cut short: {forged:?}"
        );
        let wrong = built_elsewhere(
            &built_by("echo /nix/store/short"),
            &heads,
            WITHIN,
            Look::Ask,
        );
        assert!(
            wrong
                .as_ref()
                .is_err_and(|why| why.contains("not a store path")),
            "a command naming no store path wasn't refused: {wrong:?}"
        );
        assert!(
            built_elsewhere(&[], &heads, WITHIN, Look::Ask).is_err(),
            "an empty command wasn't refused"
        );
    }

    /// A system's top saying `from` in its built-from and, where given,
    /// `with` in its built-with.
    fn built_system(dir: &Path, from: &str, with: Option<&str>) -> PathBuf {
        let system = dir.join("system");
        fs::create_dir_all(&system).unwrap();
        fs::write(system.join(crate::elsewhere::BUILT_FROM), from).unwrap();
        if let Some(with) = with {
            fs::write(system.join(crate::elsewhere::BUILT_WITH), with).unwrap();
        }
        system
    }

    const BEHIND: &str = "fedcba9876543210fedcba9876543210fedcba98";

    fn looked() -> Followed {
        Followed::from([
            (MAIN.to_owned(), COMMIT.to_owned()),
            ("core".to_owned(), COMMIT.to_owned()),
        ])
    }

    /// The heads a system said at `main` and `core` was built at.
    fn own(main: &str, core: &str) -> Followed {
        Followed::from([
            (MAIN.to_owned(), main.to_owned()),
            ("core".to_owned(), core.to_owned()),
        ])
    }

    #[test]
    fn a_system_built_at_the_heads_is_asked_for_at_them() {
        let dir = tempfile::tempdir().unwrap();
        let with = format!("{{\"core\":\"{COMMIT}\"}}");
        let system = built_system(dir.path(), COMMIT, Some(&with));
        assert_eq!(
            built_at(&looked(), &system, Some(&looked())),
            Ok(looked()),
            "a system at the heads the machine runs wasn't asked for at them"
        );
    }

    #[test]
    fn a_system_built_behind_the_heads_is_asked_for_at_its_own() {
        let dir = tempfile::tempdir().unwrap();
        let with = format!("{{\"core\":\"{BEHIND}\",\"mint\":\"{COMMIT}\"}}");
        let system = built_system(dir.path(), BEHIND, Some(&with));
        let ran = own(COMMIT, BEHIND);
        for runs in [None, Some(&ran)] {
            assert_eq!(
                built_at(&looked(), &system, runs),
                Ok(own(BEHIND, BEHIND)),
                "a system behind the heads wasn't asked for at the heads it was built at, \
                 with the machine running {runs:?}"
            );
        }
    }

    #[test]
    fn a_system_behind_heads_of_main_alone_is_asked_for_at_its_own() {
        let dir = tempfile::tempdir().unwrap();
        let system = built_system(dir.path(), BEHIND, None);
        let heads = Followed::from([(MAIN.to_owned(), COMMIT.to_owned())]);
        assert_eq!(
            built_at(&heads, &system, None),
            Ok(Followed::from([(MAIN.to_owned(), BEHIND.to_owned())])),
            "a system saying only its built-from wasn't asked for at it, following nothing"
        );
    }

    #[test]
    fn a_system_behind_the_heads_that_runs_is_not_asked_for_again() {
        let dir = tempfile::tempdir().unwrap();
        let with = format!("{{\"core\":\"{COMMIT}\"}}");
        let system = built_system(dir.path(), BEHIND, Some(&with));
        let said = built_at(&looked(), &system, Some(&own(BEHIND, COMMIT)));
        assert!(
            said.as_ref()
                .is_err_and(|why| why.contains("is the one that runs")),
            "the system that runs was asked for again: {said:?}"
        );
    }

    #[test]
    fn a_system_that_doesnt_say_its_heads_whole_is_asked_for_at_the_looks() {
        let dir = tempfile::tempdir().unwrap();
        let unsaid = built_system(&dir.path().join("unsaid"), BEHIND, None);
        let unread = built_system(&dir.path().join("unread"), BEHIND, Some("not json"));
        let with = format!("{{\"core\":\"{BEHIND}\"}}");
        let unfrom = built_system(&dir.path().join("unfrom"), BEHIND, Some(&with));
        fs::remove_file(unfrom.join(crate::elsewhere::BUILT_FROM)).unwrap();
        let undir = built_system(&dir.path().join("undir"), BEHIND, None);
        fs::create_dir(undir.join(crate::elsewhere::BUILT_WITH)).unwrap();
        // Words that read but aren't whole commits: a newline as echo
        // leaves it, capitals, too short, and twelve bytes that end inside
        // a character, which git::short would cut through.
        let newline = format!("{BEHIND}\n");
        let capitals = BEHIND.to_uppercase();
        let unwhole = [
            newline.as_str(),
            capitals.as_str(),
            "fedcba98",
            "fedcba98765\u{e9}",
            "",
        ];
        let mut systems = vec![unsaid, unread, unfrom, undir, dir.path().join("none")];
        for (n, from) in unwhole.iter().enumerate() {
            systems.push(built_system(
                &dir.path().join(format!("from-{n}")),
                from,
                Some(&with),
            ));
            let with = format!("{{\"core\":{}}}", serde_json::json!(from));
            systems.push(built_system(
                &dir.path().join(format!("with-{n}")),
                BEHIND,
                Some(&with),
            ));
        }
        for system in systems {
            assert_eq!(
                built_at(&looked(), &system, Some(&own(BEHIND, BEHIND))),
                Ok(looked()),
                "{} wasn't left for the daemon to judge at the look's heads",
                system.display()
            );
        }
    }

    #[test]
    fn a_command_for_a_system_built_elsewhere_is_ended_when_it_runs_too_long() {
        let heads = Followed::from([(MAIN.to_owned(), COMMIT.to_owned())]);
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("still-ran");
        let began = Instant::now();
        let ended = built_elsewhere(
            &built_by(&format!(
                "sleep 30 & (sleep 1; touch {}) & echo copying >&2; wait",
                marker.display()
            )),
            &heads,
            Duration::from_millis(500),
            Look::Ask,
        );
        assert!(
            ended
                .as_ref()
                .is_err_and(|why| why.contains("still ran") && why.ends_with(": \"copying\"")),
            "a command running too long wasn't ended, with its last words: {ended:?}"
        );
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "the follower waited on what the command started, {:?}",
            began.elapsed()
        );
        thread::sleep(Duration::from_secs(2));
        assert!(
            !marker.exists(),
            "what the command started ran on after it was ended"
        );
    }

    #[test]
    fn an_ask_says_its_heads_then_its_system() {
        let heads = Followed::from([
            (MAIN.to_owned(), "a".repeat(40)),
            ("core".to_owned(), "c".repeat(40)),
        ]);
        let system = format!("/nix/store/{}-nixos-system-here", "n".repeat(32));
        assert_eq!(
            (asking_at(&heads, None), asking_at(&heads, Some(&system))),
            (
                format!("asking at @{} core@{}", "a".repeat(12), "c".repeat(12)),
                format!(
                    "asking at @{} core@{} system@{system}",
                    "a".repeat(12),
                    "c".repeat(12)
                )
            ),
            "an ask's line didn't name its heads first and its system after them"
        );
    }

    #[test]
    fn a_command_that_wont_end_by_its_term_is_killed() {
        // A shell and what it started, both letting SIGTERM go by, as a
        // copy stuck on a stalled disk may: only SIGKILL ends them, an
        // END_GRACE after the SIGTERM.
        let heads = Followed::from([(MAIN.to_owned(), COMMIT.to_owned())]);
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("still-ran");
        let within = Duration::from_secs(2);
        let began = Instant::now();
        // It says it is ready only once its trap is set, so a SIGTERM that
        // came before reads as a fixture's fault, not the follower's.
        let ended = built_elsewhere(
            &built_by(&format!(
                "trap '' TERM; (sleep 10; touch {}) & echo ready >&2; sleep 30",
                marker.display()
            )),
            &heads,
            within,
            Look::Ask,
        );
        let took = began.elapsed();
        assert!(
            ended
                .as_ref()
                .is_err_and(|why| why.contains("still ran") && why.ends_with(": \"ready\"")),
            "a command that let its SIGTERM go by wasn't ended once ready: {ended:?}"
        );
        assert!(
            took >= within + END_GRACE && took < within + 2 * END_GRACE,
            "a command that let its SIGTERM go by was ended {took:?} on, not by SIGKILL \
             {END_GRACE:?} after it"
        );
        thread::sleep(Duration::from_secs(11).saturating_sub(began.elapsed()));
        assert!(
            !marker.exists(),
            "what the command started outlived its SIGKILL"
        );
    }

    #[test]
    fn a_failed_wait_still_ends_what_the_command_started() {
        // The leader reaped behind the Child's back, as a SIGCHLD set to
        // be ignored would: its wait then fails, and what it started must
        // be ended all the same.
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("still-ran");
        let mut child = Command::new("sh")
            .arg("-c")
            .arg(format!("(sleep 2; touch {}) & exit 0", marker.display()))
            .process_group(0)
            .spawn()
            .unwrap();
        let leader = libc::pid_t::try_from(child.id()).unwrap();
        let mut status = 0;
        // SAFETY: waitpid only reaps this test's own child.
        assert_eq!(unsafe { libc::waitpid(leader, &raw mut status, 0) }, leader);
        let began = Instant::now();
        let ended = ended_within(&mut child, Duration::from_secs(1));
        assert!(
            ended.is_err(),
            "a wait on a reaped leader didn't fail: {ended:?}"
        );
        thread::sleep(Duration::from_secs(3).saturating_sub(began.elapsed()));
        assert!(
            !marker.exists(),
            "what the command started outlived a failed wait"
        );
    }

    #[test]
    fn a_command_for_a_system_built_elsewhere_is_not_waited_on_through_what_it_left() {
        let heads = Followed::from([(MAIN.to_owned(), COMMIT.to_owned())]);
        let system = format!("/nix/store/{}-nixos-system-here", "n".repeat(32));
        let began = Instant::now();
        assert_eq!(
            built_elsewhere(
                &built_by(&format!("sleep 30 & echo {system}")),
                &heads,
                WITHIN,
                Look::Ask,
            ),
            Ok(Some(system)),
            "a command that left something holding its streams lost its path"
        );
        assert!(
            began.elapsed() < END_GRACE + Duration::from_secs(5),
            "the follower waited on what the command left behind, {:?}",
            began.elapsed()
        );
    }

    #[test]
    fn a_stream_says_its_end_and_keeps_only_so_much() {
        let said = io::repeat(b'x')
            .take(1 << 20)
            .chain(&b"\n/nix/store/the-end\n"[..]);
        let kept = said_by(kept(Some(said)), Instant::now() + WITHIN);
        assert!(
            kept.len() <= 2 * SAID_AT_MOST && kept.ends_with("/nix/store/the-end\n"),
            "a stream kept {} bytes, or lost its end",
            kept.len()
        );
    }

    #[test]
    fn a_system_refused_at_its_heads_is_held_back_there_a_while() {
        let heads = Followed::from([(MAIN.to_owned(), COMMIT.to_owned())]);
        let other = Followed::from([(MAIN.to_owned(), "b".repeat(40))]);
        let system = format!("/nix/store/{}-nixos-system-here", "n".repeat(32));
        let refused = |why: &str| Line::Refused {
            commit: None,
            why: why.to_owned(),
        };
        let now = Instant::now();
        let mut held = Refused::default();
        held.answered(
            &heads,
            &system,
            Some(&refused("not signed by a trusted key")),
            now,
        );
        assert!(
            held.holding(&heads, now + Duration::from_secs(60))
                .is_some_and(
                    |why| why.contains(&system) && why.ends_with("not signed by a trusted key")
                ),
            "a refused system wasn't held back at its heads: {held:?}"
        );
        assert_eq!(
            held.holding(&other, now),
            None,
            "a refusal held other heads back"
        );
        assert_eq!(
            held.holding(&heads, now + REFUSED_AGAIN),
            None,
            "a refusal held its heads back past its time"
        );
        held.answered(&heads, &system, None, now);
        assert!(
            held.holding(&heads, now).is_some(),
            "an ask the daemon never heard let a refusal go"
        );
        held.answered(&heads, &system, Some(&Line::Fetching), now);
        assert_eq!(
            held.holding(&heads, now),
            None,
            "an ending other than a refusal kept it"
        );
        let mut never = Refused::default();
        never.answered(&heads, &system, None, now);
        assert_eq!(
            never.holding(&heads, now),
            None,
            "an ask the daemon never heard held a system back"
        );
        never.answered(
            &heads,
            &system,
            Some(&refused(&format!("{NEEDS_HOLD}: a change"))),
            now,
        );
        assert_eq!(
            never.holding(&heads, now),
            None,
            "a held change a person may grant held the system back"
        );
    }

    #[test]
    fn a_system_refused_for_the_same_words_says_how_often_and_waits_no_longer() {
        let heads = Followed::from([(MAIN.to_owned(), COMMIT.to_owned())]);
        let other = Followed::from([(MAIN.to_owned(), "b".repeat(40))]);
        let system = format!("/nix/store/{}-nixos-system-here", "n".repeat(32));
        let rebuilt = format!("/nix/store/{}-nixos-system-here", "r".repeat(32));
        let refused = |why: &str| Line::Refused {
            commit: None,
            why: why.to_owned(),
        };
        let unsigned = refused("not signed by a trusted key");
        let now = Instant::now();
        let mut held = Refused::default();
        for _ in 0..40 {
            held.answered(&heads, &system, Some(&unsigned), now);
            held.answered(&heads, &system, None, now);
        }
        assert_eq!(
            held.holding(&heads, now),
            Some(format!(
                "{system} was refused 40 times running at these heads, so it's asked for again \
                 5 minutes after: not signed by a trusted key"
            )),
            "a refusal that never lifts didn't say how often it was refused"
        );
        assert_eq!(
            held.holding(&heads, now + REFUSED_AGAIN),
            None,
            "a system refused again and again was held back past {REFUSED_AGAIN:?}"
        );
        let says_once = |held: &Refused, heads: &Followed| {
            held.holding(heads, now)
                .is_some_and(|why| !why.contains("times running"))
        };
        held.answered(&heads, &system, Some(&unsigned), now);
        held.answered(&heads, &rebuilt, Some(&unsigned), now);
        assert!(
            says_once(&held, &heads),
            "another system at the same heads kept the old one's count: {held:?}"
        );
        held.answered(&heads, &rebuilt, Some(&refused("a call is on")), now);
        assert!(
            says_once(&held, &heads),
            "other words kept the count of the last: {held:?}"
        );
        held.answered(&other, &rebuilt, Some(&refused("a call is on")), now);
        assert!(
            says_once(&held, &other),
            "a refusal at new heads kept the count of the old ones: {held:?}"
        );
        held.answered(&other, &rebuilt, Some(&Line::Fetching), now);
        held.answered(&other, &rebuilt, Some(&refused("a call is on")), now);
        assert!(
            says_once(&held, &other),
            "an ending other than a refusal kept the count: {held:?}"
        );
    }

    #[test]
    fn a_command_for_a_system_built_elsewhere_may_say_much_before_its_path() {
        let heads = Followed::from([(MAIN.to_owned(), COMMIT.to_owned())]);
        let system = format!("/nix/store/{}-nixos-system-here", "n".repeat(32));
        let script = format!("head -c 1000000 /dev/zero | tr '\\0' 'x'; echo; echo {system}");
        assert_eq!(
            built_elsewhere(&built_by(&script), &heads, WITHIN, Look::Ask),
            Ok(Some(system)),
            "a path said after much else wasn't kept"
        );
    }

    #[test]
    fn a_command_for_a_system_built_elsewhere_is_told_which_look_runs_it() {
        let heads = Followed::from([(MAIN.to_owned(), COMMIT.to_owned())]);
        let system = format!("/nix/store/{}-nixos-system-here", "n".repeat(32));
        // As a door may ask ahead and copy only at the ask, holding back on
        // ahead alone, so a follower that says no word still has it copy.
        // The name is spelt out, since doors read it by name.
        let script = format!("[ \"$UPDATE_TO_MAIN_LOOK\" = ahead ] || echo {system}");
        assert_eq!(
            built_elsewhere(&built_by(&script), &heads, WITHIN, Look::Ask),
            Ok(Some(system.clone())),
            "a command asked at once was told it looked ahead"
        );
        assert_eq!(
            built_elsewhere(&built_by(&script), &heads, WITHIN, Look::Ahead),
            Ok(None),
            "a command run ahead of the ask wasn't told it looked ahead"
        );
        let script = format!("[ \"$UPDATE_TO_MAIN_LOOK\" = ask ] && echo {system}; true");
        assert_eq!(
            built_elsewhere(&built_by(&script), &heads, WITHIN, Look::Ask),
            Ok(Some(system)),
            "a command asked at once heard some other word than ask"
        );
    }

    #[test]
    fn a_command_holding_its_system_back_says_held_and_naming_nothing_is_unbuilt() {
        let heads = Followed::from([(MAIN.to_owned(), COMMIT.to_owned())]);
        let system = format!("/nix/store/{}-nixos-system-here", "n".repeat(32));
        let unbuilt = Answer::Unbuilt("no system is built elsewhere at these heads yet".to_owned());
        // As a door that holds its copy back for the ask says so.
        let door = format!("[ \"$UPDATE_TO_MAIN_LOOK\" = ahead ] && echo {HELD} || echo {system}");
        let heard = |script: &str, look: Look| {
            look.answer(built_elsewhere(&built_by(script), &heads, WITHIN, look))
        };
        assert_eq!(
            heard(&door, Look::Ahead),
            Answer::Held,
            "a command holding its system back ahead wasn't heard as held"
        );
        assert_eq!(
            heard(&door, Look::Ask),
            Answer::Named(system.clone()),
            "a command holding its system back didn't name it at the ask"
        );
        // As a command from before the word, or one with none built yet.
        for look in [Look::Ahead, Look::Ask] {
            assert_eq!(
                heard("true", look),
                unbuilt,
                "a command naming nothing wasn't unbuilt at {look:?}"
            );
        }
        assert_eq!(
            heard(&format!("echo {HELD}"), Look::Ask),
            Answer::Holds(format!("the command said {HELD} at the ask")),
            "a command saying held at the ask wasn't heard as holding its system"
        );
        // As a door that copies only once the switch may go says why not.
        assert_eq!(
            heard(&format!("echo a call is on >&2; echo {HELD}"), Look::Ask),
            Answer::Holds(
                "the command holds its system until its switch may go: \"a call is on\"".to_owned()
            ),
            "a command holding its system at the ask didn't say its why"
        );
        assert_eq!(
            heard(&format!("echo a call is on >&2; echo {HELD}"), Look::Ahead),
            Answer::Held,
            "a command holding its system ahead with a why wasn't heard as held"
        );
        assert!(
            matches!(
                heard("exit 3", Look::Ahead),
                Answer::Unbuilt(why) if why.contains("exit status: 3")
            ),
            "a command that failed ahead wasn't unbuilt for its failure"
        );
        assert_eq!(
            held_ahead_at(&at("a")),
            "held ahead at core@a; the command brings it in at the ask",
            "a system held ahead didn't say its heads"
        );
    }

    #[test]
    fn the_ask_is_its_own_look_and_the_spacing_after_a_switch_looks_ahead_once() {
        let mut f = Follower::default();
        let t = Instant::now();
        for elsewhere in [true, false] {
            assert_eq!(
                f.look(&at("a"), "", t, EVERY, elsewhere),
                Some(Look::Ask),
                "heads it would ask at weren't looked at as the ask, elsewhere {elsewhere}"
            );
        }
        f.saw_switch(t);
        let soon = t + LOOK_EVERY;
        assert_eq!(
            f.look(&at("a"), "", soon, EVERY, false),
            None,
            "a machine with nothing built elsewhere looked ahead"
        );
        assert_eq!(
            f.look(&at("a"), "", soon, EVERY, true),
            Some(Look::Ahead),
            "the spacing after a switch didn't look ahead"
        );
        // A command naming nothing ahead had none built: it's run again.
        assert_eq!(
            f.look(&at("a"), "", soon + LOOK_EVERY, EVERY, true),
            Some(Look::Ahead),
            "heads whose command named nothing ahead weren't looked at again"
        );
        assert!(
            f.held_ahead(&at("a")),
            "a system first held ahead wasn't said"
        );
        assert!(
            !f.held_ahead(&at("a")),
            "a system held ahead was said twice"
        );
        assert_eq!(
            f.look(&at("a"), "", soon + LOOK_EVERY, EVERY, true),
            None,
            "heads whose system was held ahead were looked at again"
        );
        assert_eq!(
            f.look(&at("b"), "", soon + LOOK_EVERY, EVERY, true),
            Some(Look::Ahead),
            "heads that moved after a look ahead weren't looked at"
        );
        assert_eq!(
            f.look(&at("a"), "", t + SWITCH_EVERY, EVERY, true),
            Some(Look::Ask),
            "heads looked at ahead weren't asked for once the spacing ended"
        );
    }

    #[test]
    fn a_pause_heard_before_a_look_ahead_keeps_it_from_building() {
        use crate::held::{By, Held, said_of};
        let holds = |held: &Held| Line::Refused {
            commit: None,
            why: said_of(held),
        };
        let mut f = Follower::default();
        let t = Instant::now();
        f.saw_switch(t);
        let soon = t + LOOK_EVERY;
        assert!(
            !f.paused_ahead(&at("a"), &holds(&Held::default()), "", soon, 0),
            "updates that run stopped a look ahead"
        );
        assert_eq!(
            f.look(&at("a"), "", soon, EVERY, true),
            Some(Look::Ahead),
            "updates that run kept the spacing after a switch from looking ahead"
        );
        let paused = Held {
            paused: Some(By { uid: 1000, at: 1 }),
            commits: Vec::new(),
        };
        assert!(
            f.paused_ahead(&at("a"), &holds(&paused), "", soon, 0),
            "a pause didn't stop a look ahead"
        );
        for heads in ["a", "b"] {
            assert_eq!(
                f.look(&at(heads), "", soon + LOOK_EVERY, EVERY, true),
                None,
                "a paused follower looked ahead at {heads}"
            );
        }
    }

    #[test]
    fn a_folder_that_cant_be_read_stays_where_it_was() {
        let was = Followed::from([(MAIN.to_owned(), COMMIT.to_owned())]);
        for script in ["echo not-a-commit", &format!("echo {COMMIT}; exit 1")] {
            let hosted = hosted_saying(script);
            assert_eq!(folder_head(&hosted, Some(&was)).as_deref(), Some(COMMIT));
            assert_eq!(folder_head(&hosted, None), None, "{script} names no commit");
        }
    }

    #[test]
    fn a_switch_it_asked_for_waits_half_an_hour_for_the_next() {
        let mut f = Follower::default();
        let t = Instant::now();
        let switched = Line::Done {
            commit: "c".to_owned(),
            applied: crate::line::Applied::Now,
            restart: None,
            restarted: Vec::new(),
            boots: None,
            followed: Followed::new(),
        };
        f.asked(at("a"), &switched, "", None, t);
        assert!(
            !f.should_ask(&at("b"), "", t + LOOK_EVERY, EVERY),
            "main moved a minute after a switch, which waits"
        );
        assert!(
            !f.should_ask(
                &at("b"),
                "",
                t + SWITCH_EVERY.saturating_sub(LOOK_EVERY),
                EVERY
            ),
            "it asked again within half an hour of a switch"
        );
        assert!(
            f.should_ask(&at("b"), "", t + SWITCH_EVERY, EVERY),
            "half an hour after a switch, it still didn't ask"
        );
        // An ask that changed nothing leaves the next switch free to come.
        let mut f = Follower::default();
        f.asked(at("a"), &done(), "", None, t);
        assert!(
            f.should_ask(&at("b"), "", t + LOOK_EVERY, EVERY),
            "an ask that switched nothing held the next"
        );
    }

    #[test]
    fn a_system_built_elsewhere_is_had_ahead_while_a_switch_spaces_the_next() {
        let mut f = Follower::default();
        let t = Instant::now();
        f.saw_switch(t);
        let soon = t + LOOK_EVERY;
        assert!(
            !f.should_ask(&at("a"), "", soon, EVERY),
            "it asked 30 seconds after a switch"
        );
        assert!(
            f.should_build_ahead(&at("a"), "", soon, EVERY),
            "the spacing after a switch held its build elsewhere too"
        );
        assert!(
            f.had_ahead(&at("a"), &at("a")),
            "a system had ahead at the heads wasn't said"
        );
        assert!(
            !f.should_build_ahead(&at("a"), "", soon + LOOK_EVERY, EVERY),
            "heads already had ahead were had again at the next look"
        );
        assert!(
            f.should_build_ahead(&at("b"), "", soon + LOOK_EVERY, EVERY),
            "heads that moved after one was had ahead weren't had"
        );
        let later = t + SWITCH_EVERY;
        assert!(
            f.should_ask(&at("a"), "", later, EVERY),
            "half an hour after a switch, it still didn't ask"
        );
        assert!(
            !f.should_build_ahead(&at("a"), "", later, EVERY),
            "it built ahead when it could ask"
        );
        // Heads it just asked for want no build ahead, spacing or not.
        let mut f = Follower::default();
        let switched = Line::Done {
            commit: "c".to_owned(),
            applied: crate::line::Applied::Now,
            restart: None,
            restarted: Vec::new(),
            boots: None,
            followed: Followed::new(),
        };
        let system = Some(PathBuf::from("/nix/store/system-1"));
        f.asked(main_at("c"), &switched, "", system.clone(), t);
        for after in [soon, t + EVERY, t + SWITCH_EVERY.saturating_sub(LOOK_EVERY)] {
            assert!(
                !f.should_build_ahead(&main_at("c"), "", after, EVERY),
                "it built ahead at the heads it had just switched to"
            );
        }
        assert!(
            f.should_build_ahead(&main_at("d"), "", soon, EVERY),
            "main moved after a switch, and nothing was built ahead"
        );
        // A follower started again after a switch builds nothing ahead at
        // what the machine runs.
        let mut f = Follower::knowing(Some(Runs {
            heads: main_at("c"),
            system: PathBuf::from("/nix/store/system-1"),
        }));
        f.saw_system(system);
        f.saw_switch(t);
        assert!(
            !f.should_build_ahead(&main_at("c"), "", soon, EVERY),
            "a follower started after a switch built ahead at what the machine runs"
        );
        assert!(
            f.should_build_ahead(&main_at("d"), "", soon, EVERY),
            "a follower started after a switch built nothing ahead at new heads"
        );
    }

    #[test]
    fn a_system_taken_behind_the_heads_leaves_them_asked_at_once_the_spacing_ends() {
        // Asked rarely otherwise, so only having taken a system behind
        // them makes the follower ask at the look's heads again.
        let hour = Duration::from_secs(3600);
        let t = Instant::now();
        let soon = t + LOOK_EVERY;
        let mut f = Follower::default();
        f.answered_at(
            main_at("d"),
            &main_at("c"),
            &switched_to("c"),
            "",
            Some(system_n(1)),
            t,
            0,
        );
        assert_eq!(
            f.runs_heads(),
            Some(&main_at("c")),
            "a system taken behind the heads wasn't counted as running at its own"
        );
        assert!(
            !f.should_ask(&main_at("d"), "", soon, hour),
            "it asked again inside the spacing after a switch"
        );
        assert!(
            f.should_build_ahead(&main_at("d"), "", soon, hour),
            "the system at the look's heads wasn't had ahead after one behind them was taken"
        );
        assert!(
            f.should_ask(&main_at("d"), "", t + SWITCH_EVERY, hour),
            "the look's heads weren't asked at once the spacing ended"
        );
        // One taken at the heads leaves nothing more to ask at them.
        let mut f = Follower::default();
        f.answered_at(
            main_at("d"),
            &main_at("d"),
            &switched_to("d"),
            "",
            Some(system_n(1)),
            t,
            0,
        );
        assert!(
            !f.should_ask(&main_at("d"), "", t + SWITCH_EVERY, hour),
            "the heads the machine was switched to were asked at again"
        );
    }

    #[test]
    fn a_failed_ask_behind_the_heads_waits_at_them() {
        let t = Instant::now();
        let failed = Line::Failed {
            commit: None,
            why: "main couldn't be fetched".to_owned(),
            lines: Vec::new(),
        };
        let mut f = Follower::default();
        f.answered_at(main_at("d"), &main_at("c"), &failed, "", None, t, 0);
        assert!(
            !f.should_ask(&main_at("d"), "", t + LOOK_EVERY, EVERY),
            "a failed ask behind the heads was made again at the next look"
        );
        assert!(
            f.should_ask(&main_at("d"), "", t + FAILED_AGAIN, EVERY),
            "a failed ask behind the heads wasn't made again after its wait"
        );
        assert_eq!(f.runs_heads(), None, "a failed ask was counted as running");
    }

    #[test]
    fn a_system_had_behind_the_heads_is_said_once_and_the_one_at_them_still_had() {
        let t = Instant::now();
        let mut f = Follower::default();
        f.saw_switch(t);
        let soon = t + LOOK_EVERY;
        assert!(
            f.had_ahead(&main_at("d"), &main_at("c")),
            "a system had behind the heads wasn't said"
        );
        assert!(
            !f.had_ahead(&main_at("d"), &main_at("c")),
            "a system had behind the heads was said again"
        );
        assert!(
            f.should_build_ahead(&main_at("d"), "", soon, EVERY),
            "a system had behind the heads stopped the one at them being had"
        );
        assert!(
            f.had_ahead(&main_at("d"), &main_at("d")),
            "the system at the heads wasn't said once had"
        );
        assert!(
            !f.should_build_ahead(&main_at("d"), "", soon, EVERY),
            "the system at the heads was had again after it was had"
        );
    }

    #[test]
    fn what_the_machine_runs_is_known_only_while_its_system_is_the_ending_s() {
        let t = Instant::now();
        let mut f = Follower::default();
        f.asked(main_at("c"), &unchanged("c"), "", Some(system_n(1)), t);
        assert_eq!(
            f.runs_heads(),
            Some(&main_at("c")),
            "an ending that went through wasn't counted as what runs"
        );
        f.saw_system(Some(system_n(2)));
        assert_eq!(
            f.runs_heads(),
            None,
            "heads were said to run after the system changed under the follower"
        );
    }

    #[test]
    fn a_system_behind_the_heads_is_held_back_by_its_path_after_a_failure_or_refusal() {
        let t = Instant::now();
        let (one, other) = ("/nix/store/system-1", "/nix/store/system-2");
        let mut r = Refused::default();
        r.answered_behind(one, Some(&refused("its key isn't trusted")), t);
        let held = r.holding_behind(one, t + LOOK_EVERY);
        assert!(
            held.as_ref().is_some_and(
                |why| why.contains("was refused") && why.ends_with("its key isn't trusted")
            ),
            "a refused system behind the heads wasn't held back by its path: {held:?}"
        );
        assert_eq!(
            r.holding_behind(other, t + LOOK_EVERY),
            None,
            "another system was held back by one's refusal"
        );
        assert_eq!(
            r.holding_behind(one, t + REFUSED_AGAIN),
            None,
            "a refused system behind the heads was held back past its wait"
        );
        let failed = Line::Failed {
            commit: None,
            why: "main couldn't be fetched".to_owned(),
            lines: Vec::new(),
        };
        r.answered_behind(one, Some(&failed), t);
        assert!(
            r.holding_behind(one, t + REFUSED_AGAIN)
                .is_some_and(|why| why.contains("failed")),
            "a failed system behind the heads wasn't held back as long as a failure waits"
        );
        assert_eq!(
            r.holding_behind(one, t + FAILED_AGAIN),
            None,
            "a failed system behind the heads was held back past its wait"
        );
        // An ask the daemon never heard judged nothing; one that went
        // through, or waits on a person, lets it go.
        r.answered_behind(one, None, t);
        assert!(
            r.holding_behind(one, t + LOOK_EVERY).is_some(),
            "an ask the daemon never heard let a held system go"
        );
        r.answered_behind(one, Some(&unchanged("c")), t);
        assert_eq!(
            r.holding_behind(one, t + LOOK_EVERY),
            None,
            "an ask that went through left its system held back"
        );
        let why = format!("{NEEDS_HOLD} nix-daemon.service, which waits for a hold");
        r.answered_behind(one, Some(&refused(&why)), t);
        assert_eq!(
            r.holding_behind(one, t + LOOK_EVERY),
            None,
            "a refusal waiting on a person held a system back by its path"
        );
    }

    #[test]
    fn nothing_is_had_ahead_while_an_ask_is_held_failed_or_refused() {
        let t = Instant::now();
        let soon = t + LOOK_EVERY;
        // A daemon held for a hold.
        let mut f = Follower::default();
        let why = format!("{NEEDS_HOLD} nix-daemon.service, which waits for a hold");
        f.asked(at("a"), &refused(&why), "refused", None, t);
        f.saw_switch(t);
        assert!(
            !f.should_build_ahead(&at("b"), "refused", soon, EVERY),
            "it built ahead while the daemon was held"
        );
        // Heads whose update failed, inside their wait.
        let mut f = Follower::default();
        let failed = Line::Failed {
            commit: None,
            why: "it didn't evaluate".to_owned(),
            lines: Vec::new(),
        };
        f.asked(at("a"), &failed, "", None, t);
        f.saw_switch(t);
        assert!(
            !f.should_build_ahead(&at("a"), "", t + EVERY, EVERY),
            "it built ahead at heads that failed, inside their wait"
        );
        // An ask refused for a call, past the minute it waits.
        let mut f = Follower::default();
        f.asked(at("a"), &refused("a call is on"), "", None, t);
        f.saw_switch(t);
        assert!(
            !f.should_build_ahead(&at("a"), "", t + BUSY_AGAIN, EVERY),
            "it built ahead for a machine that said it was busy"
        );
    }

    #[test]
    fn a_switch_anyone_made_waits_half_an_hour_for_the_next() {
        let mut f = Follower::default();
        let earlier = Instant::now();
        let t = earlier + LOOK_EVERY;
        f.saw_switch(t);
        f.saw_switch(earlier);
        assert!(
            !f.should_ask(
                &at("a"),
                "",
                t + SWITCH_EVERY.saturating_sub(LOOK_EVERY),
                EVERY
            ),
            "it asked within half an hour of a switch it didn't ask for"
        );
        assert!(
            f.should_ask(&at("a"), "", t + SWITCH_EVERY, EVERY),
            "half an hour after a switch, it still didn't ask"
        );
    }

    #[test]
    fn a_machine_left_alone_switches_every_ten_minutes_until_someone_is_back() {
        let mut f = Follower::default();
        let t = Instant::now();
        f.saw_switch(t);
        f.saw(false, t);
        let ten = t + SWITCH_EVERY_AWAY;
        assert!(
            f.should_ask(&at("a"), "", ten, EVERY),
            "ten minutes after a switch nobody was there for, it didn't ask"
        );
        f.saw(false, ten);
        assert!(
            f.should_ask(&at("a"), "", ten, EVERY),
            "a look finding nobody again started its count over"
        );
        f.saw(true, ten);
        assert!(
            !f.should_ask(&at("a"), "", ten, EVERY),
            "someone back at the machine didn't bring the half hour back"
        );
        let mut f = Follower::default();
        f.saw_switch(t);
        let stepped_away = t + Duration::from_mins(5);
        f.saw(false, stepped_away);
        assert!(
            !f.should_ask(&at("a"), "", stepped_away + LOOK_EVERY, EVERY),
            "a few minutes away counted as having left"
        );
    }

    #[test]
    fn the_profile_says_when_the_machine_last_switched() {
        let dir = tempfile::tempdir().unwrap();
        let profile = dir.path().join("system");
        let now = Instant::now();
        assert_eq!(profile_changed(&profile, now), None);
        assert_eq!(switched_at(&profile), None);
        std::os::unix::fs::symlink("system-1-link", &profile).unwrap();
        let switched = switched_at(&profile).expect("a profile just made");
        assert!(
            wall().abs_diff(switched) < 5,
            "a profile made now switched at {switched}, and now is {}",
            wall()
        );
        let changed = profile_changed(&profile, now).expect("a profile just made");
        assert!(
            now.duration_since(changed) < Duration::from_secs(5),
            "a profile made now changed {:?} ago",
            now.duration_since(changed)
        );
        // A follower a switch started again waits out the switch's spacing.
        let mut f = Follower::default();
        f.saw_profile(&profile, now);
        assert!(
            !f.should_ask(&at("a"), "", now, EVERY),
            "a follower asked at once though its profile says the machine just switched"
        );
    }

    #[test]
    fn it_asks_once_when_it_starts_and_again_only_when_a_head_moves() {
        let mut f = Follower::default();
        let t = Instant::now();
        assert!(f.should_ask(&at("a"), "", t, EVERY));
        f.asked(at("a"), &done(), "", None, t);
        assert!(!f.should_ask(&at("a"), "", t + LOOK_EVERY, EVERY));
        assert!(f.should_ask(&at("b"), "", t + LOOK_EVERY, EVERY));
    }

    #[test]
    fn a_main_it_cant_read_is_asked_for_every_so_often() {
        let mut f = Follower::default();
        let t = Instant::now();
        f.asked(at("a"), &done(), "", None, t);
        assert!(!f.should_ask(&at("a"), "", t + EVERY / 2, EVERY));
        assert!(f.should_ask(&at("a"), "", t + EVERY, EVERY));
    }

    #[test]
    fn a_busy_machine_is_asked_again_soon() {
        let mut f = Follower::default();
        let t = Instant::now();
        assert_eq!(
            f.asked(at("a"), &refused("a call is on"), "", None, t),
            None
        );
        assert!(!f.should_ask(&at("a"), "", t + LOOK_EVERY, EVERY));
        assert!(f.should_ask(&at("a"), "", t + BUSY_AGAIN, EVERY));
    }

    /// Main, not a host's, at `commit`.
    fn main_at(commit: &str) -> Followed {
        Followed::from([(MAIN.to_owned(), commit.to_owned())])
    }

    /// An ending that switched nothing, the machine running `commit`.
    fn unchanged(commit: &str) -> Line {
        Line::Unchanged {
            commit: commit.to_owned(),
            followed: Followed::new(),
            boots: None,
        }
    }

    /// The system a profile leads to, the `n`th.
    fn system_n(n: u32) -> PathBuf {
        PathBuf::from(format!("/nix/store/system-{n}"))
    }

    const LOADED: &str = "the machine is over its load";

    #[test]
    fn a_busy_machine_running_the_heads_isnt_asked_again_soon() {
        let mut f = Follower::default();
        f.saw_system(Some(system_n(1)));
        let t = Instant::now();
        f.asked(main_at("a"), &unchanged("a"), "", Some(system_n(1)), t);
        f.asked(
            main_at("a"),
            &refused(LOADED),
            "",
            Some(system_n(1)),
            t + EVERY,
        );
        assert!(
            !f.should_ask(&main_at("a"), "", t + EVERY + BUSY_AGAIN, EVERY),
            "a busy machine was asked again each minute for the heads it runs"
        );
        assert!(
            f.should_ask(&main_at("a"), "", t + 2 * EVERY, EVERY),
            "a busy machine running the heads wasn't asked every so often"
        );
        f.asked(
            main_at("b"),
            &refused(LOADED),
            "",
            Some(system_n(1)),
            t + EVERY + LOOK_EVERY,
        );
        assert!(
            f.should_ask(
                &main_at("b"),
                "",
                t + EVERY + LOOK_EVERY + BUSY_AGAIN,
                EVERY
            ),
            "a busy machine with a new head to build wasn't asked again soon"
        );
    }

    #[test]
    fn a_follower_started_again_knows_what_the_machine_runs() {
        let mut kept = Follower::default();
        kept.saw_system(Some(system_n(1)));
        let t = Instant::now();
        kept.asked(main_at("a"), &unchanged("a"), "", Some(system_n(1)), t);
        let mut f = Follower::knowing(kept.runs().cloned());
        f.saw_system(Some(system_n(1)));
        assert!(
            f.should_ask(&main_at("a"), "", t, EVERY),
            "it didn't ask when it started"
        );
        f.asked(main_at("a"), &refused(LOADED), "", Some(system_n(1)), t);
        assert!(
            !f.should_ask(&main_at("a"), "", t + BUSY_AGAIN, EVERY),
            "a follower started again asked a busy machine each minute for what it runs"
        );
        let mut f = Follower::default();
        f.saw_system(Some(system_n(1)));
        f.asked(main_at("a"), &refused(LOADED), "", Some(system_n(1)), t);
        assert!(
            f.should_ask(&main_at("a"), "", t + BUSY_AGAIN, EVERY),
            "a follower knowing nothing of what the machine runs wasn't asked again soon"
        );
    }

    #[test]
    fn a_switch_it_didnt_make_brings_the_soon_ask_back() {
        let mut f = Follower::default();
        f.saw_system(Some(system_n(1)));
        let t = Instant::now();
        f.asked(main_at("a"), &unchanged("a"), "", Some(system_n(1)), t);
        f.asked(
            main_at("a"),
            &refused(LOADED),
            "",
            Some(system_n(1)),
            t + EVERY,
        );
        // Someone rolled the machine back, or switched it to other heads.
        f.saw_system(Some(system_n(2)));
        assert!(
            f.should_ask(&main_at("a"), "", t + EVERY + BUSY_AGAIN, EVERY),
            "a machine someone else switched still counted as running the heads"
        );
    }

    #[test]
    fn the_machine_runs_what_the_ending_names_not_what_the_follower_saw() {
        let mut f = Follower::default();
        f.saw_system(Some(system_n(1)));
        let t = Instant::now();
        // It looked at b, and joined a person's update that fetched a.
        f.asked(main_at("b"), &unchanged("a"), "", Some(system_n(1)), t);
        f.asked(
            main_at("b"),
            &refused(LOADED),
            "",
            Some(system_n(1)),
            t + EVERY,
        );
        assert!(
            f.should_ask(&main_at("b"), "", t + EVERY + BUSY_AGAIN, EVERY),
            "heads the machine doesn't run counted as running because the follower saw them"
        );
        f.asked(
            main_at("a"),
            &refused(LOADED),
            "",
            Some(system_n(1)),
            t + EVERY + BUSY_AGAIN,
        );
        assert!(
            !f.should_ask(&main_at("a"), "", t + EVERY + 2 * BUSY_AGAIN, EVERY),
            "the heads the ending named weren't counted as running"
        );
    }

    #[test]
    fn a_hosted_main_runs_the_heads_it_asked_at_when_the_inputs_agree() {
        let mut f = Follower::default();
        f.hosted(true);
        f.saw_system(Some(system_n(1)));
        let t = Instant::now();
        let mut heads = main_at("folder");
        heads.insert("core".to_owned(), "c1".to_owned());
        let ending = |core: &str| Line::Unchanged {
            commit: "mains-head".to_owned(),
            followed: Followed::from([("core".to_owned(), core.to_owned())]),
            boots: None,
        };
        f.asked(heads.clone(), &ending("c1"), "", Some(system_n(1)), t);
        f.asked(
            heads.clone(),
            &refused(LOADED),
            "",
            Some(system_n(1)),
            t + EVERY,
        );
        assert!(
            !f.should_ask(&heads, "", t + EVERY + BUSY_AGAIN, EVERY),
            "a hosted main whose inputs agree didn't count as running its folder's heads"
        );
        f.asked(
            heads.clone(),
            &ending("c0"),
            "",
            Some(system_n(1)),
            t + 2 * EVERY,
        );
        assert_eq!(
            f.runs(),
            None,
            "a hosted main whose ending named other inputs was said to run its folder's head"
        );
        f.asked(
            heads.clone(),
            &refused(LOADED),
            "",
            Some(system_n(1)),
            t + 3 * EVERY,
        );
        assert!(
            f.should_ask(&heads, "", t + 3 * EVERY + BUSY_AGAIN, EVERY),
            "a hosted main whose ending named other inputs counted as running the heads"
        );
    }

    #[test]
    fn any_refusal_but_a_hold_at_heads_the_machine_runs_waits() {
        let mut f = Follower::default();
        f.saw_system(Some(system_n(1)));
        let t = Instant::now();
        f.asked(main_at("a"), &unchanged("a"), "", Some(system_n(1)), t);
        f.asked(
            main_at("a"),
            &refused("a call is on"),
            "",
            Some(system_n(1)),
            t + EVERY,
        );
        assert!(
            !f.should_ask(&main_at("a"), "", t + EVERY + BUSY_AGAIN, EVERY),
            "a call's refusal at heads the machine runs was asked again each minute"
        );
    }

    /// An ending that switched the machine to `commit`.
    fn switched_to(commit: &str) -> Line {
        Line::Done {
            commit: commit.to_owned(),
            applied: crate::line::Applied::Now,
            restart: None,
            restarted: Vec::new(),
            boots: None,
            followed: Followed::new(),
        }
    }

    /// The ended file holding `ending`, as the daemon writes it.
    fn ended_file(ending: &Line) -> String {
        format!("{}\n", ending.json())
    }

    #[test]
    fn a_switch_its_own_ask_made_counts_as_what_the_machine_runs() {
        let mut f = Follower::default();
        f.saw_system(Some(system_n(1)));
        let t = Instant::now();
        f.asked(main_at("a"), &switched_to("a"), "", Some(system_n(2)), t);
        let later = t + SWITCH_EVERY;
        f.saw_system(Some(system_n(2)));
        f.asked(main_at("a"), &refused(LOADED), "", Some(system_n(2)), later);
        assert!(
            !f.should_ask(&main_at("a"), "", later + BUSY_AGAIN, EVERY),
            "a machine its own ask switched was asked again each minute for what it runs"
        );
    }

    #[test]
    fn an_update_someone_else_asked_for_counts_as_what_the_machine_runs() {
        let mut f = Follower::default();
        f.saw_system(Some(system_n(1)));
        let t = Instant::now();
        f.asked(main_at("a"), &unchanged("a"), "", Some(system_n(1)), t);
        // A person's update switched the machine to b.
        let theirs = ended_file(&switched_to("b"));
        f.saw_system(Some(system_n(2)));
        f.saw_ended(&main_at("b"), &theirs);
        let refused_at = t + EVERY;
        f.asked(
            main_at("b"),
            &refused(LOADED),
            &theirs,
            Some(system_n(2)),
            refused_at,
        );
        f.saw_ended(&main_at("b"), &theirs);
        assert!(
            !f.should_ask(&main_at("b"), &theirs, refused_at + BUSY_AGAIN, EVERY),
            "a machine someone else's update switched was asked again each minute for what it runs"
        );
        // Someone rolled it back, which writes no ending.
        f.saw_system(Some(system_n(3)));
        f.saw_ended(&main_at("b"), &theirs);
        assert!(
            f.should_ask(&main_at("b"), &theirs, refused_at + 2 * BUSY_AGAIN, EVERY),
            "a rollback after someone else's update counted as running what that update named"
        );
    }

    #[test]
    fn the_first_ending_it_reads_isnt_counted_as_what_the_machine_runs() {
        let mut f = Follower::default();
        f.saw_system(Some(system_n(1)));
        // A rollback since may have left the machine on another system.
        f.saw_ended(&main_at("a"), &ended_file(&unchanged("a")));
        assert_eq!(
            f.runs(),
            None,
            "an ending from before the follower started was counted as what the machine runs"
        );
    }

    #[test]
    fn an_input_kept_where_it_was_asked_for_leaves_the_machine_running_what_it_looked_at() {
        for hosted in [false, true] {
            let mut f = Follower::default();
            f.hosted(hosted);
            f.only_asked(vec!["core/mycelium".to_owned()]);
            f.saw_system(Some(system_n(1)));
            let mut heads = main_at("a");
            heads.insert("core".to_owned(), "c1".to_owned());
            let ending = Line::Done {
                commit: "a".to_owned(),
                applied: crate::line::Applied::Now,
                restart: None,
                restarted: Vec::new(),
                boots: None,
                followed: Followed::from([
                    ("core".to_owned(), "c1".to_owned()),
                    ("core/mycelium".to_owned(), "m1".to_owned()),
                ]),
            };
            f.asked(
                heads.clone(),
                &ending,
                "",
                Some(system_n(1)),
                Instant::now(),
            );
            assert_eq!(
                f.runs().map(|runs| &runs.heads),
                Some(&heads),
                "an input kept where it was asked for left the machine behind what it looked at \
                 (hosted: {hosted})"
            );
        }
    }

    #[test]
    fn a_hosted_mains_update_someone_else_asked_for_counts_when_the_inputs_agree() {
        let mut f = Follower::default();
        f.hosted(true);
        f.saw_system(Some(system_n(1)));
        let mut heads = main_at("folder");
        heads.insert("core".to_owned(), "c1".to_owned());
        f.saw_ended(&heads, "");
        let theirs = Line::Unchanged {
            commit: "mains-head".to_owned(),
            followed: Followed::from([("core".to_owned(), "c1".to_owned())]),
            boots: None,
        };
        f.saw_ended(&heads, &ended_file(&theirs));
        assert_eq!(
            f.runs().map(|runs| &runs.heads),
            Some(&heads),
            "a hosted main's update someone else asked for didn't count as running the folder's heads"
        );
    }

    #[test]
    fn a_refusal_at_heads_the_machine_runs_is_asked_again_before_its_stretch_ends() {
        let mut f = Follower::default();
        f.saw_system(Some(system_n(1)));
        let t = Instant::now();
        let seldom = Duration::from_hours(1);
        f.asked(main_at("a"), &unchanged("a"), "", Some(system_n(1)), t);
        f.asked(
            main_at("a"),
            &refused(LOADED),
            "",
            Some(system_n(1)),
            t + seldom,
        );
        let twenty = Duration::from_mins(20);
        let almost = Duration::from_secs(20 * 60 - 1);
        assert!(
            !f.should_ask(&main_at("a"), "", t + seldom + almost, seldom),
            "a refusal at heads the machine runs was asked again before twenty minutes"
        );
        assert!(
            f.should_ask(&main_at("a"), "", t + seldom + twenty, seldom),
            "a follower told to ask hourly left a refusal past the stretch that counts it"
        );
        assert!(
            BUSY_AT_MOST < Duration::from_secs(crate::busy::A_STRETCH_ENDS_AFTER),
            "the longest wait isn't under the half hour that ends a stretch of refusals"
        );
    }

    #[test]
    fn what_the_machine_runs_is_kept_for_the_next_follower() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("state/update-to-main/follower-runs.json");
        assert_eq!(kept_runs(&file), None, "nothing kept read as something");
        let runs = Runs {
            heads: main_at("a"),
            system: PathBuf::from("/nix/store/system-1"),
        };
        keep_runs(&file, &runs).unwrap();
        assert_eq!(
            kept_runs(&file),
            Some(runs),
            "what was kept didn't read back"
        );
        fs::write(&file, "not json").unwrap();
        assert_eq!(
            kept_runs(&file),
            None,
            "a file it can't read counted as something"
        );
    }

    #[test]
    fn the_pause_told_is_kept_for_the_next_follower() {
        let dir = tempfile::tempdir().unwrap();
        let runs = dir.path().join("state/update-to-main/follower-runs.json");
        let file = runs.with_file_name("follower-told.json");
        let read = || ToldFile::beside(Some(&runs)).told();
        assert_eq!(read(), None, "nothing kept read as a pause told");
        let told = Told {
            pause: crate::held::By {
                uid: 1000,
                at: 1_000,
            },
            at: 90_000,
        };
        let mut kept = ToldFile::beside(Some(&runs));
        assert_eq!(
            kept.keep(Some(told.clone())),
            None,
            "a pause told wasn't kept"
        );
        assert_eq!(
            read(),
            Some(told.clone()),
            "the pause kept as told didn't read back"
        );
        // Kept once: what the file holds is left alone until it changes.
        fs::remove_file(&file).unwrap();
        kept.keep(Some(told.clone()));
        assert!(!file.exists(), "a pause already kept was written again");
        // A write that fails is said once and tried until it's kept, so
        // a pause that ended doesn't stay kept as told.
        let mut kept = ToldFile::beside(Some(&runs));
        kept.keep(Some(told.clone()));
        fs::remove_file(&file).unwrap();
        fs::create_dir(&file).unwrap();
        assert!(
            kept.keep(None).is_some(),
            "a pause that couldn't be kept as ended wasn't said"
        );
        assert_eq!(
            kept.keep(None),
            None,
            "a file that can't be kept was said twice"
        );
        fs::remove_dir(&file).unwrap();
        fs::write(&file, serde_json::to_string(&told).unwrap()).unwrap();
        assert_eq!(
            kept.keep(None),
            None,
            "none told wasn't kept once it could be"
        );
        assert_eq!(
            read(),
            None,
            "a pause read back as told after none was kept"
        );
        fs::write(&file, "not json").unwrap();
        assert_eq!(read(), None, "a file it can't read counted as a pause told");
        // With no home there's no file, and nothing to say of it.
        let mut nowhere = ToldFile::beside(None);
        assert_eq!(
            (nowhere.keep(Some(told)), nowhere.told()),
            (None, None),
            "a follower with nowhere to keep a pause told kept one"
        );
    }

    #[test]
    fn heads_that_failed_wait_until_they_move_or_a_while_passes() {
        let mut f = Follower::default();
        let t = Instant::now();
        let failed = Line::Failed {
            commit: None,
            why: "it didn't evaluate".to_owned(),
            lines: Vec::new(),
        };
        f.asked(at("a"), &failed, "", None, t);
        assert!(!f.should_ask(&at("a"), "", t + EVERY, EVERY));
        assert!(f.should_ask(&at("a"), "", t + FAILED_AGAIN, EVERY));
        assert!(f.should_ask(&at("b"), "", t + LOOK_EVERY, EVERY));
    }

    fn dropped(line: &str) -> Line {
        Line::Failed {
            commit: None,
            why: "building the system on the machine's builders failed (exit status: 1), and \
                  CPU pressure here is 32.7%, not below 15%, so they wait"
                .to_owned(),
            lines: vec!["copying 1 paths...".to_owned(), line.to_owned()],
        }
    }

    #[test]
    fn heads_whose_builders_went_away_are_asked_for_again_soon_a_few_times() {
        let mut f = Follower::default();
        let mut t = Instant::now();
        let lost = dropped("error: Nix daemon disconnected unexpectedly (maybe it crashed?)");
        for _ in 0..DROPPED_TRIES {
            f.asked(at("a"), &lost, "", None, t);
            assert!(!f.should_ask(&at("a"), "", t + LOOK_EVERY, EVERY));
            t += DROPPED_AGAIN;
            assert!(f.should_ask(&at("a"), "", t, EVERY));
        }
        // Past its tries, it waits like any failure.
        f.asked(at("a"), &lost, "", None, t);
        assert!(!f.should_ask(&at("a"), "", t + DROPPED_AGAIN, EVERY));
        assert!(f.should_ask(&at("a"), "", t + FAILED_AGAIN, EVERY));
    }

    #[test]
    fn a_piece_that_fails_on_a_builder_isnt_asked_for_again_soon() {
        let mut f = Follower::default();
        let t = Instant::now();
        let broke =
            dropped("error: Cannot build '/nix/store/x-a.drv'. builder failed with exit code 1.");
        f.asked(at("a"), &broke, "", None, t);
        assert!(!f.should_ask(&at("a"), "", t + DROPPED_AGAIN, EVERY));
    }

    #[test]
    fn what_says_its_builders_went_away() {
        let none = "Failed to find a machine for remote build!".to_owned();
        assert!(builders_dropped(
            "building the system on the machine's builders failed",
            std::slice::from_ref(&none)
        ));
        assert!(!builders_dropped("it didn't evaluate", &[none]));
        assert!(builders_dropped(
            "building the big pieces on the machine's builders said nothing for 4 minutes, so it \
             was stopped, which never build here",
            &[]
        ));
    }

    #[test]
    fn a_held_daemon_stops_it_until_the_machines_last_ending_changes() {
        let mut f = Follower::default();
        let t = Instant::now();
        let why = format!("{NEEDS_HOLD} nix-daemon.service, which waits for a hold");
        assert_eq!(
            f.asked(at("a"), &refused(&why), "refused", None, t),
            Some(why)
        );
        assert!(!f.should_ask(&at("b"), "refused", t + FAILED_AGAIN, EVERY));
        // A person's ask, with a hold sent, ended some other way.
        assert!(f.should_ask(&at("b"), "done", t + FAILED_AGAIN, EVERY));
    }

    /// Two programs in a folder, as a switch leaves an older and a newer
    /// update-to-main in the store, and a link to the newer, as the
    /// system's path gives it.
    fn programs() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let older = dir.path().join("older");
        let newer = dir.path().join("newer");
        let linked = dir.path().join("linked");
        fs::write(&older, "").unwrap();
        fs::write(&newer, "").unwrap();
        std::os::unix::fs::symlink(&newer, &linked).unwrap();
        let (older, newer) = (older.canonicalize().unwrap(), newer.canonicalize().unwrap());
        (dir, older, newer, linked)
    }

    #[test]
    fn a_follower_starts_the_newer_program_the_system_links_to() {
        let (_dir, older, newer_one, linked) = programs();
        assert_eq!(newer(Some(&linked), Some(&older)), Some(newer_one));
    }

    #[test]
    fn a_follower_starts_nothing_when_the_system_holds_it_already() {
        let (_dir, _older, newer_one, linked) = programs();
        assert_eq!(newer(Some(&linked), Some(&newer_one)), None);
    }

    #[test]
    fn a_follower_starts_nothing_from_a_program_that_leads_nowhere() {
        let (dir, older, _newer, _linked) = programs();
        let missing = dir.path().join("not-yet");
        assert_eq!(newer(Some(&missing), Some(&older)), None);
        assert_eq!(newer(None, Some(&older)), None);
    }

    #[test]
    fn a_follower_that_cant_name_itself_starts_nothing() {
        let (_dir, _older, _newer, linked) = programs();
        assert_eq!(newer(Some(&linked), None), None);
    }
}
