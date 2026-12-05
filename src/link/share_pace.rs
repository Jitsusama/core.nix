//! How fast this machine's links send quests' files while the person is
//! at the machine, so a share leaves room on the line they work over.
//!
//! Long because the pace, the person's presence it asks and the tests
//! that drive both by hand are one concern, and split they would each
//! need the others' fakes.
//!
//! A share sends a file a piece to a frame as the other end asks, as fast
//! as the link takes them. From a person's machine at home that is the
//! line their calls and their own work go over: on 4 December 2026 a
//! quest's 67 MB handover went up to a cloud machine unpaced, 106 MB in
//! three minutes, on a line carrying about 11 Mbit/s up. So where the node
//! is given a pace (`mycelium node --pace-shares`), every link it keeps
//! sends a file's bytes only as one allowance across all of them earns
//! them: `bytesPerMinute` while the person is there, and while they are
//! away `awayBytesPerMinute`, so agents' own sends keep room overnight,
//! or as fast as the line takes them where it names none.
//!
//! The person is there while a mark file is, as an idle watcher keeps one
//! while someone is at the machine; while the last minute a record of
//! their minutes names is within `afterSeconds`; and while a call program
//! says a call is on by exiting 0. One that won't start, answers anything
//! else or takes past [`CALL_ANSWERS_WITHIN`] counts as a call, so a probe
//! that can't tell keeps the line theirs. So does a mark that can't be
//! looked at, and a record whose last line isn't a minute. A call on is
//! taken as on for half a minute after the program said so, and a no is
//! asked again seconds after it came, so a call begun since is soon seen
//! and a program slow to answer isn't run back to back. And where a link
//! asking after the person hasn't come back, as one reading a record on
//! a disk that hangs wouldn't, the last answer holds only until that ask
//! has been out [`ANSWER_HOLDS_FOR`]: past it the person is taken as
//! there until an answer comes.
//!
//! A send is counted as it goes and never waits on its own bytes, only on
//! what was sent before it, so the first after a quiet second or a change
//! of rate goes at once, a frame of at most a piece's 64 KiB.
//!
//! Only what carries a file's bytes is counted: a [`Say::Piece`], or a
//! [`Say::File`] with a body, by that body's length as it crosses. What
//! waits is kept in its link's outbox (`link::outbox`) and sent by the
//! link's loop once the pace lets it go, so the link's other words, its
//! messages, its answers and its machine each keep, go meanwhile. A
//! share that carries no file goes at once, but for one said after a
//! file still waiting, which keeps its place behind it, as does a start
//! or a carry this end asks of the other: a carried session's start
//! must find the shares said before it written. Any other ask goes
//! ahead of the shares that wait.
//!
//! A paced link reads one file's bytes at a time. Until 4 December 2026
//! it read each file as it was asked for and kept the body until its
//! turn, so a link asked for a thousand pieces held 64 MiB of them, and
//! sent each as it stood when asked, however long ago. Now the outbox
//! keeps the ask, and the file is read once all said before it has
//! gone: as it stands then, and only if this end still shares it. Where
//! a link's ask after the person hasn't come back [`ANSWER_HOLDS_FOR`]
//! and a second more, the piece waiting on it is counted without
//! asking after them ([`Pace::owed_unasked`]) and goes as that lets
//! it, so a pace that can't answer never holds a link's shares for
//! good, nor lets them go uncounted.
//!
//! A file crosses a piece to a frame because the other end asks for it
//! by place. Which way is the asker's choice: an end that asks for a
//! file with no place, as one from before pieces does, is sent it whole
//! in one frame where it holds no more than 32 MiB on disk and
//! crosses as no more, and not at all otherwise; a worker asking so
//! for one over 16 MiB on disk is sent it in pieces all the same. The
//! frame is counted, so what follows waits out its bytes, but it
//! isn't split, so it goes as fast as the link takes it. So the pace
//! holds against an end that asks as every end since pieces does, and
//! the ends a node links are trusted to: they are the person's own
//! machines, which could as well ask for every file at once.
//!
//! The allowance is the node process's, since its links are tasks of
//! that one process and the line is one line. A link another machine
//! dialled runs in a process SSH starts, which is given no pace, so it
//! sends unpaced: only the links this node keeps are paced.
//!
//! The node reads its settings again every [`READ_AGAIN_EVERY`] as it
//! runs ([`read_again`]), and what they change to is told to the one
//! pace its links already hold ([`Pace::retold`]). Until 5 December
//! 2026 it read them once, so a pace lowered because the line hurt
//! reached it only as it was restarted, which ends every lend and run
//! its links carry. At a start and read again, the file is held to
//! what a links file is, since it names a program the node runs: one
//! another user owns, or its group or anyone may write, is not taken,
//! nor one longer than 64 KiB, far past what settings take, which is
//! refused unread. Only the file's
//! own owner and mode are judged, not the folders on the way to it,
//! so the rule holds where those are the person's own: whoever may
//! write one can point the path at any file this user owns.
//! A file root owns passes as the person's own does, so where any
//! account can have root's store keep a file of its choosing, whoever
//! may write such a folder supplies the settings too.
//! Nor is one taken that isn't a plain file or isn't these settings.
//! A start ends naming why. Read again, each leaves the pace last
//! read, said once two reads running
//! refuse it, so a file caught half written says nothing and one
//! written over and over is still said. It is said again once it is
//! refused for something else, or the file is written again, has its
//! mode or owner changed or its link pointed at another, or a file
//! was taken between; and each time only after twice the reads of
//! the time before, from five up to an hour's, so a file a script
//! keeps writing, or one refused and taken by turns, is said some
//! thirty times a day and fills no journal. Taking a file leaves
//! that wait as it was, so one refused for something new inside it
//! is said only once it has passed. So each refusal says how long
//! the next goes unsaid, and so does the line saying a file is
//! taken, the first time one is after a refusal said, its settings
//! changed or not, where more than ten seconds of the wait are
//! left: a person who writes a file still refused every few
//! minutes is answered later each time, an hour later at the most,
//! and is told so. The wait starts at five reads again only once
//! the wait and an hour more have gone since a refusal was said,
//! so a file written again, or taken and then refused two reads
//! running, at least once an hour never earns it; one on a slower
//! beat is said at each. The most that can be said is a spell of
//! seven refusals, each as soon as its wait allows, then the wait
//! and an hour left alone: some hundred and twenty-five lines a
//! day, and as many saying a file is taken. The waits are counted
//! in reads, and nothing is read while the machine sleeps, so the
//! seconds a line names and the hour are of time awake: a night
//! asleep earns none of either. A refusal gives its reason first,
//! then what it means for the next start and the wait it begins.
//! Settings that change by turns among ones the node takes are
//! each said, with whether the way the person is asked after
//! changed. Where it did, the next send asks anew, a call program
//! run again however lately one answered. Where only a rate did,
//! the ask stands as it was: until this was told apart, a file
//! whose rate moved at every read ran its call program at every
//! read, and never learnt of a person who took longer than that to
//! find. A node given a pace keeps one: taking the file away as it
//! runs leaves it paced as it last read.
//!
//! A file put right by a change of its mode where it lies can still
//! be written by whoever opened it while others could, and is taken
//! all the same: written anew and moved into place, it can't be,
//! which a refusal of one others may write says.
//! And only its owner and mode are read. On a Mac a file can carry
//! a list of others who may write it, which its mode need not
//! show, so one such a list opens to another user may be taken. No
//! Mac was tried.
//!
//! Until the change after 5 December 2026's a start read the file
//! held to nothing but being these settings, so the rule kept a
//! running node from being pointed at another program and no more:
//! a file others may write was taken, program and all, by the next
//! start, which also waited on a pipe for as long as nothing wrote
//! to it. Now a start opens the file as a read of a running node
//! does and ends where that would refuse it, so a refusal says a
//! node would not start with it, and a node that started on a file
//! no longer taken ends at its next start, saying why.
//!
//! Where the node couldn't read the file for a fault of its own, as
//! being out of open files or of memory is, nothing is said of the
//! file: a bout of such reads is said apart, the second time running
//! one is met and then after twice the reads of the bout before, and
//! leaves how long a refusal of the file goes unsaid as it was. A
//! start that met the same would end.

use std::fmt;
use std::fs;
use std::io;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rustix::process::{Pid, Signal};
use serde::Deserialize;

use crate::share::exchange::Say;

/// How often the pace asks whether the person is at the machine.
pub const ASKED_EVERY: Duration = Duration::from_secs(1);

/// How long after the call program said a call is on it is asked again,
/// while nothing cheaper says the person is there.
const CALL_ASKED_EVERY: Duration = Duration::from_secs(30);

/// How long after it said no call is on it is asked again: sooner, since
/// a call begun since meets sends at the away rate until it is. Counted
/// from its answer, so one that takes this long to say no still leaves
/// this long between its runs.
const NO_CALL_ASKED_EVERY: Duration = Duration::from_secs(5);

/// How long an ask after the person may be out before the last answer
/// no longer holds: past the ten seconds the call program is given, an
/// ask still out can't tell, so the line is kept the person's.
pub const ANSWER_HOLDS_FOR: Duration = Duration::from_secs(15);

/// How long after an ask of the pace was said late the next goes
/// unsaid, where the settings weren't told again between and no ask
/// answered in time: a mark that takes a little too long at every ask
/// would otherwise fill a journal. It bounds a way that answers late
/// each time, to 24 lines a day and as many saying it answered, and
/// one that never answers again, which is said anew each hour that a
/// send still finds it out.
const GIVEN_UP_SAID_EVERY: Duration = Duration::from_secs(60 * 60);

/// The least between two such lines where an ask answered in time
/// since the last: a way that works and then stops is news, said
/// inside the hour, but one that stalls now and then stops as often
/// as it is asked, each second files are sent. It bounds that way to
/// 96 lines a day, and as many saying it answered. A stop inside it
/// is said once it has passed, should the ask still be out; one that
/// answered meanwhile goes unsaid. Only settings told again waive it,
/// since each telling is itself said and the way asked is another.
const GIVEN_UP_SAID_APART: Duration = Duration::from_secs(15 * 60);

/// How long an ask after the person is out before the pace says so
/// for itself, where a send finds it so: twice what an answer holds
/// for, so a link still waiting on that ask, which gives up a second
/// past [`ANSWER_HOLDS_FOR`] while its loop turns, says it first and
/// names itself; one whose loop is held meanwhile, as in a write the
/// other end isn't taking, finds the pace has said it. It is what
/// says an ask whose link ended before it gave up, and one given up
/// on inside the hour or the quarter that is still out after it.
const SAID_BY_THE_PACE_AFTER: Duration = Duration::from_secs(2 * ANSWER_HOLDS_FOR.as_secs());

/// How long the call program may take before it counts as a call and is
/// stopped.
pub const CALL_ANSWERS_WITHIN: Duration = Duration::from_secs(10);

/// How often a call program still running is looked at.
const CALL_LOOKED_AT_EVERY: Duration = Duration::from_millis(50);

/// The most an allowance holds unspent: what a second earns, so a link
/// quiet for an hour can't send a minute's worth at once.
const MOST_HELD: Duration = Duration::from_secs(1);

/// How long after the record of the person's minutes last saw them they
/// still count as there, where the settings name none.
const AFTER: u64 = 600;

/// A minute, in milliseconds, which rates are said per.
const MINUTE_MS: u128 = 60_000;

/// How often a node reads its settings again as it runs: soon, since a
/// pace is lowered because the line hurts now, and the read is of one
/// small file.
pub const READ_AGAIN_EVERY: Duration = Duration::from_secs(2);

/// The most bytes a settings file holds, far past what settings
/// take: a path that came to name a longer file is refused unread,
/// not read whole every [`READ_AGAIN_EVERY`].
const MOST_READ: u64 = 64 * 1024;

/// How the node's settings say shares are paced, as `--pace-shares`
/// names them in JSON.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    /// The most every link together sends of files in a minute while the
    /// person is at the machine.
    pub bytes_per_minute: u64,
    /// The most they send in a minute while the person is away; none
    /// sends them unpaced then.
    #[serde(default)]
    pub away_bytes_per_minute: Option<u64>,
    /// How long after the record of their minutes last saw them they
    /// still count as there, in seconds.
    #[serde(default = "after")]
    pub after_seconds: u64,
    /// A file there while someone is at the machine.
    #[serde(default)]
    pub mark: Option<PathBuf>,
    /// The record of the person's minutes at the machine: a line a
    /// minute, the last the latest, in seconds since 1970.
    #[serde(default)]
    pub seen: Option<PathBuf>,
    /// A program and its words, exiting 0 while a call is on and 1 while
    /// none is. Empty asks about no call.
    #[serde(default)]
    pub call: Vec<String>,
}

/// [`AFTER`], as serde asks for a default.
const fn after() -> u64 {
    AFTER
}

impl Settings {
    /// The settings `file` holds, as a node starting takes them: held
    /// to what a read of a running node is ([`read_again`]), since the
    /// file names a program the node runs.
    ///
    /// # Errors
    ///
    /// When it can't be read, isn't a plain file of at most
    /// [`MOST_READ`] bytes that this user or root owns and no other
    /// may write, isn't the JSON these settings are, or names no rate,
    /// since a pace of nothing would send nothing at all.
    pub fn read(file: &Path) -> io::Result<Self> {
        use crate::link::discovery::{Untaken, read_within};
        let refused = |kind: io::ErrorKind, why: &dyn fmt::Display| {
            io::Error::new(kind, format!("{} paces no share: {why}", file.display()))
        };
        let text = read_within(file, MOST_READ).map_err(|why| match why {
            Untaken::Unread(error) => refused(error.kind(), &error),
            // The mode named alone invites setting it where the file
            // lies, as it does of a running node's refusal.
            why @ (Untaken::OthersOwn | Untaken::OthersMayWrite) => refused(
                io::ErrorKind::InvalidInput,
                &format_args!("{why}; {WRITE_ANEW}"),
            ),
            why => refused(io::ErrorKind::InvalidInput, &why),
        })?;
        Self::of(&text).map_err(|why| refused(io::ErrorKind::InvalidInput, &why))
    }

    /// The settings `text` is, or why it isn't any: it isn't the JSON
    /// these settings are, or it names no rate.
    fn of(text: &str) -> Result<Self, String> {
        let settings: Self = serde_json::from_str(text).map_err(|error| error.to_string())?;
        if settings.bytes_per_minute == 0 {
            return Err("bytesPerMinute is 0".to_owned());
        }
        if settings.away_bytes_per_minute == Some(0) {
            return Err("awayBytesPerMinute is 0".to_owned());
        }
        Ok(settings)
    }

    /// The rates these settings pace at.
    #[must_use]
    pub fn rates(&self) -> Rates {
        Rates {
            here: self.bytes_per_minute,
            away: self.away_bytes_per_minute,
        }
    }

    /// Whether these settings ask after the person as `other` do,
    /// whatever the rates of each. A path is held as it was written:
    /// one with a slash after it names only a folder, where paths
    /// held alike by their parts take it for the file before the
    /// slash.
    fn ask_as(&self, other: &Self) -> bool {
        // Each word named, so one added is weighed here before this
        // compiles.
        let Self {
            bytes_per_minute: _,
            away_bytes_per_minute: _,
            after_seconds,
            mark,
            seen,
            call,
        } = self;
        let written =
            |path: &Option<PathBuf>| path.as_ref().map(|path| path.as_os_str().to_owned());
        (*after_seconds, written(mark), written(seen), call)
            == (
                other.after_seconds,
                written(&other.mark),
                written(&other.seen),
                &other.call,
            )
    }

    /// Whether the person is at the machine, as these settings tell.
    #[must_use]
    pub fn presence(&self) -> AtTheMachine {
        AtTheMachine {
            settings: self.clone(),
            call_answered: None,
            call_on: false,
        }
    }
}

/// Whether the person is at the machine now.
pub trait Presence: Send {
    /// Whether they are.
    fn here(&mut self) -> bool;
}

/// The person at the machine, by the mark, the record of their minutes
/// and the calls.
pub struct AtTheMachine {
    settings: Settings,
    /// When the call program last answered.
    call_answered: Option<Instant>,
    call_on: bool,
}

impl Presence for AtTheMachine {
    fn here(&mut self) -> bool {
        self.here_by(Instant::now)
    }
}

impl AtTheMachine {
    /// Whether the person is at the machine, by the time `clock` reads.
    fn here_by(&mut self, clock: impl Fn() -> Instant) -> bool {
        // A mark that can't be looked at can't say the person is away.
        if self
            .settings
            .mark
            .as_ref()
            .is_some_and(|mark| mark.try_exists().unwrap_or(true))
            || self.seen_lately()
        {
            return true;
        }
        if self.settings.call.is_empty() {
            return false;
        }
        let every = if self.call_on {
            CALL_ASKED_EVERY
        } else {
            NO_CALL_ASKED_EVERY
        };
        let now = clock();
        if self
            .call_answered
            .is_none_or(|answered| now.saturating_duration_since(answered) >= every)
        {
            self.call_on = call_on(&self.settings.call, |waited| waited >= CALL_ANSWERS_WITHIN);
            // Read again, since the program may have taken seconds.
            self.call_answered = Some(clock());
        }
        self.call_on
    }

    /// Whether the last minute the record names is within `after`, or the
    /// record is there and can't say.
    fn seen_lately(&self) -> bool {
        let Some(seen) = &self.settings.seen else {
            return false;
        };
        let text = match fs::read_to_string(seen) {
            Ok(text) => text,
            // A record not kept yet says nothing of the person, and the
            // mark and the calls still do.
            Err(error) if error.kind() == io::ErrorKind::NotFound => return false,
            // One there but unreadable can't tell, so the line stays the
            // person's.
            Err(_) => return true,
        };
        // A last line half written, or none, can't tell, so the line stays
        // the person's.
        let Some(last) = text
            .lines()
            .last()
            .and_then(|line| line.trim().parse::<u64>().ok())
        else {
            return true;
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        now.saturating_sub(last) <= self.settings.after_seconds
    }
}

/// Whether the call program says a call is on: anything but a plain no
/// counts as one, as does one still running once `given_up` says it was
/// waited on long enough, told how long that is so far.
fn call_on(call: &[String], given_up: impl Fn(Duration) -> bool) -> bool {
    let Some((program, words)) = call.split_first() else {
        return false;
    };
    let Ok(mut child) = Command::new(program)
        .args(words)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
    else {
        return true;
    };
    // A process id past an i32 can't be a group to stop, and the child is
    // still stopped alone.
    let group = i32::try_from(child.id()).ok().and_then(Pid::from_raw);
    let asked = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                // What it started and left behind goes with it; a group
                // already empty has nothing to stop.
                if let Some(group) = group {
                    let _ = rustix::process::kill_process_group(group, Signal::KILL);
                }
                return status.code() != Some(1);
            }
            Ok(None) if !given_up(asked.elapsed()) => {
                thread::sleep(CALL_LOOKED_AT_EVERY);
            }
            _ => {
                // A call program that hangs is stopped, with all it
                // started, and counts as a call; one gone by the kill has
                // nothing left to stop, and its wait then reaps it.
                if let Some(group) = group {
                    let _ = rustix::process::kill_process_group(group, Signal::KILL);
                }
                let _ = child.kill();
                let _ = child.wait();
                return true;
            }
        }
    }
}

/// What every link may send of files: earned at a rate, held up to what a
/// second earns, and spent as each send is counted, owing what it spends
/// past it, so the send after waits until the debt is paid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allowance {
    per_minute: u64,
    held: i128,
    filled_at: Duration,
}

impl Allowance {
    /// An allowance of `per_minute`, empty at `now`.
    #[must_use]
    pub fn new(per_minute: u64, now: Duration) -> Self {
        Self {
            per_minute: per_minute.max(1),
            held: 0,
            filled_at: now,
        }
    }

    /// How long a send of `bytes` at `now` waits before it goes. It is
    /// counted at once, so a send asked after it waits behind it.
    pub fn take(&mut self, bytes: u64, now: Duration) -> Duration {
        self.fill(now);
        let owed = if self.held >= 0 {
            Duration::ZERO
        } else {
            self.time_for(self.held.unsigned_abs())
        };
        self.held -= i128::from(bytes);
        owed
    }

    /// Earns at `per_minute` from `now` on. What it owes stands and is
    /// paid off at the new rate, so a rate lowered lets go of nothing
    /// sent at the one before, and one put right is waited on no
    /// longer than its bytes take at it.
    fn repaced(&mut self, per_minute: u64, now: Duration) {
        self.fill(now);
        // Time that earned nothing at the rate before earns nothing at
        // this one either: a fill leaves its mark where it earned none.
        self.filled_at = self.filled_at.max(now);
        self.per_minute = per_minute.max(1);
        self.held = self.held.min(self.most());
    }

    /// The most it holds unspent: what [`MOST_HELD`] earns, a byte at
    /// least.
    fn most(&self) -> i128 {
        let most = u128::from(self.per_minute) * MOST_HELD.as_millis() / MINUTE_MS;
        i128::try_from(most).unwrap_or(i128::MAX).max(1)
    }

    /// Grows what it holds by what the time since it last grew earned.
    fn fill(&mut self, now: Duration) {
        let elapsed = now.saturating_sub(self.filled_at).as_millis();
        let earned = u128::from(self.per_minute) * elapsed / MINUTE_MS;
        if earned > 0 {
            let earned = i128::try_from(earned).unwrap_or(i128::MAX);
            self.held = self.held.saturating_add(earned).min(self.most());
            self.filled_at = now;
        }
    }

    /// How long the rate takes to earn `bytes`, to the millisecond above.
    fn time_for(&self, bytes: u128) -> Duration {
        let ms = bytes
            .saturating_mul(MINUTE_MS)
            .div_ceil(u128::from(self.per_minute));
        Duration::from_millis(u64::try_from(ms).unwrap_or(u64::MAX))
    }
}

/// The most every link together sends of files in a minute: while the
/// person is at the machine, and while they are away, where `away` is
/// none when nothing paces them then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rates {
    /// While the person is there.
    pub here: u64,
    /// While they are away.
    pub away: Option<u64>,
}

impl Rates {
    /// The rate while the person is there or not, as `here` says.
    fn of(self, here: bool) -> Option<u64> {
        if here { Some(self.here) } else { self.away }
    }
}

/// The rates as a node says them of its links' shares, after "go".
impl fmt::Display for Rates {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "at most {} bytes a minute while the person is at the machine and ",
            self.here
        )?;
        match self.away {
            Some(away) => write!(f, "{away} bytes a minute while away"),
            None => f.write_str("unpaced while away"),
        }
    }
}

/// The pace every link of this process sends files at: one allowance at a
/// time, the person's while they are there and the one for while they are
/// away otherwise, each begun afresh as they come or go.
pub struct Pace {
    began: Instant,
    /// The way the person is asked after, behind a lock of its own,
    /// which a link due to ask only tries: while a call program takes
    /// its time, only the link asking it waits, and every other goes on
    /// the last answer. Which way that is sits behind a lock held only
    /// to take or change it, so a way that never answers holds up no
    /// change of it.
    presence: Mutex<Way>,
    state: Mutex<State>,
}

/// A way the person is asked after, held by the pace and by each link
/// asking it.
type Way = Arc<Mutex<Box<dyn Presence>>>;

/// A pace's state, behind its lock.
struct State {
    /// The rates sends go at, until the node's settings change them.
    rates: Rates,
    allowance: Option<Allowance>,
    asked_at: Option<Duration>,
    /// When the ask after the person now out began, while one is.
    asking_since: Option<Duration>,
    here: bool,
    /// How many times the settings were told again. An ask begun
    /// before a telling answers nothing after it: it asked the way
    /// before.
    told: u64,
    /// Whether the ask now out is late: a link gave up on it, or a
    /// send found it out past [`SAID_BY_THE_PACE_AFTER`]. One that
    /// answers after all answered late, and tells nothing of a way
    /// that works.
    late: bool,
    /// When an ask of this pace was last said late, until the
    /// settings are told again: the next after that is news.
    said_given_up: Option<Duration>,
    /// Whether an ask answered in time since one was last said late,
    /// by the pace's own clock and whoever waited on it: the next
    /// late is news, and waits out [`GIVEN_UP_SAID_APART`] alone.
    worked_since: bool,
    /// When the ask last said late began, until an ask answers: that
    /// answer is said, so a line saying an ask is out is never the
    /// last word on a way that answers. It is kept apart from the ask
    /// out, since one said late may panic and another answer.
    unanswered: Option<Duration>,
}

impl Pace {
    /// Sends paced to `rates` as `presence` says the person is at the
    /// machine or away.
    #[must_use]
    pub fn new(rates: Rates, presence: Box<dyn Presence>) -> Self {
        Self {
            began: Instant::now(),
            presence: Mutex::new(Arc::new(Mutex::new(presence))),
            // The person is taken as there until first told, so the line
            // stays theirs while a call program can't yet say.
            state: Mutex::new(State {
                rates,
                allowance: Some(Allowance::new(rates.here, Duration::ZERO)),
                asked_at: None,
                asking_since: None,
                here: true,
                told: 0,
                late: false,
                said_given_up: None,
                unanswered: None,
                worked_since: false,
            }),
        }
    }

    /// The way the person is asked after now, as a link that panicked
    /// holding it left it: it is only ever whole.
    fn way(&self) -> std::sync::MutexGuard<'_, Way> {
        self.presence
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The state, as a link that panicked holding it left it: a count, not
    /// a lie, so the next takes it as it stands.
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Paces every send from here on to `rates`, as `presence` says the
    /// person is at the machine or away: what the links holding this
    /// pace are told once the node's settings change. It waits on no
    /// link: one still asking after the person the old way, as one
    /// reading a record on a disk that hangs may be for good, is left
    /// to it, and what it comes to answer is taken for nothing, since
    /// the next send asks the new way, however lately the old was
    /// asked. What the sends before it owe stands and is paid off at
    /// the rate that applies now, so a rate lowered lets go of
    /// nothing; only between paced and unpaced is it let go or begun
    /// afresh. A wait a link was already told stands too: that link
    /// sends when it was told to, whatever the rate has become. And
    /// whether the person is there stands as the way before last
    /// said, until the new way answers: taken as there meanwhile, a
    /// person away would seem to come and go, and each lets go of
    /// what is owed.
    pub fn retold(&self, rates: Rates, presence: Box<dyn Presence>) {
        self.retold_at(rates, presence, self.began.elapsed());
    }

    /// Paces every send from `now`, since the pace began, to `rates`,
    /// as `presence` says the person is there.
    fn retold_at(&self, rates: Rates, presence: Box<dyn Presence>, now: Duration) {
        let mut state = self.state();
        *self.way() = Arc::new(Mutex::new(presence));
        Self::rated(&mut state, rates, now);
        state.asked_at = None;
        // The ask out the old way is no longer waited on, and what
        // was said of it says nothing of the new.
        state.asking_since = None;
        state.late = false;
        state.said_given_up = None;
        state.unanswered = None;
        state.worked_since = false;
        state.told = state.told.wrapping_add(1);
    }

    /// Paces every send from here on to `rates`, the person asked
    /// after as they were: what the links are told where the node's
    /// settings change their rates and nothing of how the person is
    /// asked after. When they were last asked stands, and so does an
    /// ask out, so settings whose rate moves at every read still
    /// learn where the person is, and run a call program no oftener.
    /// What is owed stands as it does where a pace is told again
    /// ([`Self::retold`]).
    pub fn rerated(&self, rates: Rates) {
        Self::rated(&mut self.state(), rates, self.began.elapsed());
    }

    /// Has `state` pace its sends to `rates` from `now`, since the
    /// pace began: what is owed is paid off at the rate that applies
    /// now, and let go or begun afresh only between paced and unpaced.
    fn rated(state: &mut State, rates: Rates, now: Duration) {
        let applies = rates.of(state.here);
        match (state.allowance.as_mut(), applies) {
            (Some(allowance), Some(per_minute)) => allowance.repaced(per_minute, now),
            (_, per_minute) => {
                state.allowance = per_minute.map(|per_minute| Allowance::new(per_minute, now));
            }
        }
        state.rates = rates;
    }

    /// How long a link waits before it sends `bytes` of a file now. It may
    /// run the call program, so a link asks it away from its own work.
    /// `told` is what [`Self::told`] said as the link began to ask.
    /// Where the settings were told again since, this asks after
    /// nobody and goes on what was last learned, so the count a link
    /// keeps of its ask is the count of the way that ask is of.
    pub fn owed(&self, bytes: u64, told: u64) -> Duration {
        self.owed_by(bytes, told, self.began.elapsed(), &|| self.began.elapsed())
    }

    /// How many times the settings were told again ([`Self::retold`]):
    /// what a link keeps as it asks ([`Self::owed`]), so that giving
    /// up on that ask after another telling says nothing of the way
    /// told since ([`Self::say_given_up`]).
    #[must_use]
    pub fn told(&self) -> u64 {
        self.state().told
    }

    /// How long a link waits before it sends `bytes` of a file now, going
    /// on what the pace last learned of the person and asking after
    /// nobody, so it waits on nothing but the state's own lock: for a
    /// link whose ask of [`Self::owed`] never came back, whose bytes are
    /// counted all the same. While any ask after the person is out they
    /// are taken as there, however long it has been out: the link gave
    /// up by its own clock, begun before the ask was. Where they were
    /// last away, that lets go what the away rate was owed, as their
    /// coming back does. Should that ask come back after all it counts
    /// them again, which errs toward the person; where it comes back
    /// saying they are away, what was counted at their rate is let go,
    /// as at any change of rate.
    pub fn owed_unasked(&self, bytes: u64) -> Duration {
        self.owed_unasked_at(bytes, self.began.elapsed())
    }

    /// Whether a link that gave up on its ask of this pace says so
    /// now, which this takes it to do. `told` is what [`Self::told`]
    /// said as the link asked. It is kept here and by no link, since
    /// the ask that never came back is the node's: its links say it
    /// once between them, and a link made anew says it no sooner.
    ///
    /// The first late ask is said. After it one goes unsaid for
    /// [`GIVEN_UP_SAID_EVERY`], unless the next is news: the settings
    /// were told again since, the way asked being another, or an ask
    /// answered in time since, the way having worked between, and
    /// then [`GIVEN_UP_SAID_APART`] has passed since the last line.
    /// In time is the pace's to judge, by its own clock from when the
    /// ask began: one that takes [`ANSWER_HOLDS_FOR`] or longer
    /// answered late whether or not a link waited on it to say so,
    /// as one whose link ended first didn't, and makes nothing news.
    /// That keeps a way a little too slow at every ask to a line an
    /// hour, and one that now works and now doesn't to four, each
    /// with one more as the ask answers ([`Self::ask`]).
    ///
    /// A late ask unsaid for either wait, or whose link ended before
    /// it gave up, is said by the pace itself, once the wait has
    /// passed and a send finds it out [`SAID_BY_THE_PACE_AFTER`] or
    /// longer. So an ask that never answers again is said, and said
    /// anew each hour, while this node's links send files; while
    /// none does, nothing looks, and nothing is paced by it either.
    ///
    /// With no ask of the pace's way out, nothing is said: it
    /// answered as its link gave up. Nor where the settings were told
    /// again since the link asked: its ask was of a way before, which
    /// nothing waits on, and says nothing of the way told since,
    /// whether or not an ask of that one is out. The settings are
    /// told again only as a file that changes them is taken, which
    /// is itself said, so settings changed over and over earn no
    /// more of these lines than of those.
    ///
    /// `say` says it, with the state held: the ask's answer is said
    /// with it held too, so the line that it answered never comes
    /// before the line that it was out.
    pub fn say_given_up(&self, told: u64, say: impl FnOnce()) {
        let now = self.began.elapsed();
        let mut state = self.state();
        if Self::given_up(&mut state, now, told) {
            say();
        }
        drop(state);
    }

    /// Whether a link that gave up at `now`, since the pace began,
    /// on an ask begun when the settings had been told again `told`
    /// times, says so.
    #[cfg(test)]
    fn says_given_up_at(&self, now: Duration, told: u64) -> bool {
        Self::given_up(&mut self.state(), now, told)
    }

    /// Whether a link that gave up at `now` on an ask begun when the
    /// settings had been told again `told` times says so, which this
    /// takes it to do ([`Self::say_given_up`]).
    fn given_up(state: &mut State, now: Duration, told: u64) -> bool {
        state.told == told && state.asking_since.is_some() && Self::says_late(state, now)
    }

    /// Takes the ask out as late at `now`, and says whether that is
    /// said: where none was said since the settings were last told,
    /// or the last was [`GIVEN_UP_SAID_EVERY`] ago, or an ask answered
    /// in time since it and it was [`GIVEN_UP_SAID_APART`] ago.
    fn says_late(state: &mut State, now: Duration) -> bool {
        state.late = true;
        let apart = if state.worked_since {
            GIVEN_UP_SAID_APART
        } else {
            GIVEN_UP_SAID_EVERY
        };
        let says = state
            .said_given_up
            .is_none_or(|said| now.saturating_sub(said) >= apart);
        if says {
            state.said_given_up = Some(now);
            state.worked_since = false;
            state.unanswered = state.unanswered.or(state.asking_since);
        }
        says
    }

    /// How long the ask after the person has been out at `now`, where
    /// a send that found it out is to say so for the pace: one out
    /// [`SAID_BY_THE_PACE_AFTER`] or longer that is said late now
    /// ([`Self::say_given_up`]).
    fn still_out(state: &mut State, now: Duration) -> Option<Duration> {
        let out = now.saturating_sub(state.asking_since?);
        (out >= SAID_BY_THE_PACE_AFTER && Self::says_late(state, now)).then_some(out)
    }

    /// How long a send of `bytes` at `now` waits, asking after nobody.
    fn owed_unasked_at(&self, bytes: u64, now: Duration) -> Duration {
        self.counted(bytes, now, None, Some(Duration::ZERO))
    }

    /// How long a send of `bytes` at `now`, since the pace began, waits,
    /// an ask after the person answering the moment it is asked.
    #[cfg(test)]
    fn owed_at(&self, bytes: u64, now: Duration) -> Duration {
        self.owed_by(bytes, self.told(), now, &|| now)
    }

    /// How long a send of `bytes` at `now`, since the pace began, waits,
    /// asked by a link that began to when the settings had been told
    /// again `told` times. `clock` says how long since the pace began
    /// it is once an ask after the person answers.
    fn owed_by(
        &self,
        bytes: u64,
        told: u64,
        now: Duration,
        clock: &dyn Fn() -> Duration,
    ) -> Duration {
        // The link that finds the person due to be asked asks with the
        // state let go, so the others send meanwhile on the last answer
        // rather than wait on a call program. One that began to ask
        // before the settings were last told asks nobody: the way it
        // would ask is no longer the one it kept the count of.
        let due = {
            let mut state = self.state();
            let due = state.told == told
                && state
                    .asked_at
                    .is_none_or(|asked| now.saturating_sub(asked) >= ASKED_EVERY);
            if due {
                state.asked_at = Some(now);
            }
            due
        };
        let answer = if due {
            let way = Arc::clone(&self.way());
            match way.try_lock() {
                Ok(mut presence) => self.ask(&mut **presence, now, told, clock),
                // A link that panicked while asking left the presence as it
                // was, so this one asks it as it stands.
                Err(std::sync::TryLockError::Poisoned(poisoned)) => {
                    self.ask(&mut **poisoned.into_inner(), now, told, clock)
                }
                // Another link is still asking, so this one goes on the
                // last answer rather than wait on it.
                Err(std::sync::TryLockError::WouldBlock) => {
                    self.say_still_out(now);
                    None
                }
            }
        } else {
            None
        };
        self.counted(bytes, now, answer, due.then_some(ANSWER_HOLDS_FOR))
    }

    /// Counts a send of `bytes` at `now` and says how long it waits, the
    /// person being there as `answer` says where one just came, and
    /// otherwise as last learned. `out_for` is how long an ask may have
    /// been out before they are taken as there: [`ANSWER_HOLDS_FOR`] to
    /// a link due to ask, no time to one that gave up on its own ask,
    /// and to the others no ask is ever out too long.
    fn counted(
        &self,
        bytes: u64,
        now: Duration,
        answer: Option<bool>,
        out_for: Option<Duration>,
    ) -> Duration {
        let mut state = self.state();
        // The link asking has been out past any answer a probe is given,
        // so it can't tell, and the line is kept the person's until an
        // answer comes. How long that ask has been out, not how old the
        // last answer is: after a quiet spell every answer is old.
        let unanswered = out_for.is_some_and(|most| {
            state
                .asking_since
                .is_some_and(|since| now.saturating_sub(since) >= most)
        });
        if let Some(here) = answer.or_else(|| unanswered.then_some(true)) {
            // What one rate owed is let go as the other begins, so the
            // person coming back waits on nothing sent while away.
            if here != state.here {
                state.here = here;
                state.allowance = state
                    .rates
                    .of(here)
                    .map(|per_minute| Allowance::new(per_minute, now));
            }
        }
        state
            .allowance
            .as_mut()
            .map_or(Duration::ZERO, |allowance| allowance.take(bytes, now))
    }

    /// Asks `presence` whether the person is there, at `now`, keeping
    /// when the ask began for as long as it is out. One that panics
    /// leaves it kept, so the person is taken as there until the next
    /// ask answers. `told` is how many times the settings had been
    /// told again when the link found the ask due: once they are told
    /// again ([`Self::retold`]) the way asked is no longer the pace's,
    /// so it is not asked, or what it answers says nothing. `clock`
    /// says how long since the pace began it is once the ask answers.
    /// An ask that answers after one was said late says so in the
    /// log, once, with how long after that one began: the same ask
    /// most often, or the next where that one panicked.
    fn ask(
        &self,
        presence: &mut dyn Presence,
        now: Duration,
        told: u64,
        clock: &dyn Fn() -> Duration,
    ) -> Option<bool> {
        {
            let mut state = self.state();
            if state.told != told {
                return None;
            }
            state.asking_since = Some(now);
            state.late = false;
        }
        let here = presence.here();
        let ended = clock();
        let took = ended.saturating_sub(now);
        let mut state = self.state();
        if state.told != told {
            return None;
        }
        state.asking_since = None;
        // An answer in time shows the way works, so the next late is
        // news. Whether it was is judged here and not left to a link
        // to have said: one whose link ended, or was busy elsewhere
        // as it answered, was late all the same.
        if !std::mem::take(&mut state.late) && took < ANSWER_HOLDS_FOR {
            state.worked_since = true;
        }
        // The line that an ask is out no longer coming isn't left to
        // mean either that it answered or that nothing was sent. It
        // is said with the state held, as the late lines are, so it
        // comes after the one it answers.
        if let Some(began) = state.unanswered.take() {
            said!(
                "the node's ask after the person has answered, {}s after the one said to be \
                 out began, so every link of this node paces files by what it answers again",
                ended.saturating_sub(began).as_secs()
            );
        }
        drop(state);
        Some(here)
    }

    /// Says for the pace that the ask after the person is still out at
    /// `now`, where it is to ([`Self::still_out`]).
    fn say_still_out(&self, now: Duration) {
        let mut state = self.state();
        if let Some(out) = Self::still_out(&mut state, now) {
            said!(
                "the node's ask after the person has been out {}s and hasn't answered, so every \
                 link of this node sends files at the person's rate until it does; what the \
                 pace file names as mark, seen and call is what it asks",
                out.as_secs()
            );
        }
        drop(state);
    }
}

/// The pace this process's links send files at, once given.
static GIVEN: OnceLock<Arc<Pace>> = OnceLock::new();

/// Gives this process's links `pace`, as the node does as it starts.
/// Whether it took: a pace is given once.
pub fn give(pace: Pace) -> bool {
    GIVEN.set(Arc::new(pace)).is_ok()
}

/// The pace this process's links send files at, if one was given.
#[must_use]
pub fn given() -> Option<Arc<Pace>> {
    GIVEN.get().cloned()
}

/// Has the pace this process's links were given follow `file` from here
/// on: read again every [`READ_AGAIN_EVERY`], on a thread of its own,
/// and told what it changes to from `taken`, the settings the pace was
/// made of. With no pace given, nothing is read.
///
/// # Errors
///
/// When the thread can't be started.
pub fn read_again(file: &Path, taken: Settings) -> io::Result<()> {
    let Some(pace) = given() else {
        return Ok(());
    };
    let mut followed = Followed::of(file, taken);
    thread::Builder::new()
        .name("pace read again".to_owned())
        .spawn(move || {
            loop {
                thread::sleep(READ_AGAIN_EVERY);
                followed.read(&pace);
            }
        })
        .map(drop)
}

/// A node's settings file, followed as the node runs.
struct Followed {
    file: PathBuf,
    /// The settings its pace last took.
    taken: Settings,
    /// How many reads running couldn't take the file.
    refused: u32,
    /// The refusal last said, kept until a file is taken, so the read
    /// that takes one says so whatever was refused between.
    said: Option<Said>,
    /// How many reads must follow a refusal said before another is:
    /// none until one is said. A take leaves it, so a file refused
    /// and taken by turns is said no oftener than one refused
    /// throughout.
    wait: u64,
    /// How many reads, taken or refused, have followed the refusal
    /// last said.
    since: u64,
    /// The reads this process itself couldn't make.
    faults: Faults,
}

/// The node's own faults reading its settings, as being out of open
/// files is, counted apart from refusals of the file: a bout of them
/// says nothing of the file, and leaves how long a refusal of it goes
/// unsaid as it was.
#[derive(Default)]
struct Faults {
    /// How many reads running met one.
    running: u32,
    /// Whether one was said since a read last met none, so the read
    /// that meets none says the file is read again.
    said: bool,
    /// How many reads must follow a fault said before another is, as
    /// [`Followed::wait`] is for a refusal.
    wait: u64,
    /// How many reads have followed the fault last said.
    since: u64,
}

/// A refusal said: why, and of which file where that can be told.
struct Said {
    why: String,
    of: Option<Stood>,
}

/// Which file a path named and how it stood: its device and its
/// number there, when it was written and when it last changed, each
/// to the nanosecond. When it was written alone tells too little:
/// where settings are built every file carries one such time, and a
/// change of mode or owner moves only the other.
#[derive(PartialEq, Eq)]
struct Stood {
    file: (u64, u64),
    written: (i64, i64),
    changed: (i64, i64),
}

/// What a refusal of a file another owns or may write says to do. The
/// mode named alone invites setting it where the file lies, which
/// leaves it open to whoever had it open to write.
const WRITE_ANEW: &str = "write it anew and move it into place, as one put right where it lies \
                          can still be written by whoever has it open";

/// How many reads follow the first refusal said before another is:
/// ten seconds' worth.
const SAID_AGAIN_AFTER: u64 = 10 / READ_AGAIN_EVERY.as_secs();

/// The most reads a refusal waits on the one said before it: an
/// hour's worth. Each waits twice what the one before did, so a file
/// written over and over, or refused and taken by turns, fills no
/// journal. Only one said more than its wait and this many reads
/// after the one before it waits [`SAID_AGAIN_AFTER`] again. A
/// refusal isn't always said at the read its wait ends, a take
/// and the first refusal running saying none, so a bound of this
/// many reads alone was met by a file refused and taken by turns;
/// past the wait as well, none written again, or taken and then
/// refused two reads running, once in this many reads meets it.
const SAID_AGAIN_AT_MOST: u64 = 3600 / READ_AGAIN_EVERY.as_secs();

// No wait is what a file not yet refused has, and a first wait as
// long as the longest would never double: a time between reads that
// made either so would say a refusal at every read, or none.
const _: () = assert!(SAID_AGAIN_AFTER > 0 && SAID_AGAIN_AFTER < SAID_AGAIN_AT_MOST);

impl Followed {
    /// The settings file `file`, whose settings `taken` its pace has.
    fn of(file: &Path, taken: Settings) -> Self {
        Self {
            // From the root, so it is the same file wherever the node
            // comes to stand.
            file: std::path::absolute(file).unwrap_or_else(|_| file.to_owned()),
            taken,
            refused: 0,
            said: None,
            wait: 0,
            since: 0,
            faults: Faults::default(),
        }
    }

    /// Reads the file again and tells `pace` what it changed to. One
    /// that can't be taken leaves the pace last read, which is said.
    /// Nothing here waits on the file: it is opened once, without
    /// waiting, as a start opens it.
    fn read(&mut self, pace: &Pace) {
        use crate::link::discovery::read_within;
        self.heard(read_within(&self.file, MOST_READ), pace);
    }

    /// Takes what a read of the file gave, and tells `pace` what it
    /// changed to. A start is held to what this is, so what is
    /// refused here stops the next start too, and a refusal says so.
    fn heard(&mut self, read: Result<String, crate::link::discovery::Untaken>, pace: &Pace) {
        use crate::link::discovery::Untaken;
        self.since = self.since.saturating_add(1);
        self.faults.since = self.faults.since.saturating_add(1);
        let read = match read {
            Err(Untaken::Unread(error)) if own_fault(&error) => {
                self.faulted(&error.to_string());
                return;
            }
            read => read,
        };
        self.faults.running = 0;
        if std::mem::take(&mut self.faults.said) && read.is_ok() {
            self.read_again();
        }
        match read.map(|text| Settings::of(&text)) {
            Ok(Ok(settings)) => self.took(settings, pace),
            Ok(Err(why)) => self.refused(why, "and a node would not start with it"),
            // The mode named invites setting it where the file lies,
            // which leaves it open to whoever had it open to write.
            Err(why @ (Untaken::OthersOwn | Untaken::OthersMayWrite)) => self.refused(
                why.to_string(),
                &format!("and a node would not start with it; {WRITE_ANEW}"),
            ),
            // The file may be gone, or one this user may not read.
            Err(Untaken::Unread(error)) => self.refused(
                error.to_string(),
                "and a node that couldn't read it would not start",
            ),
            // Which a pipe is, and a folder, a device, and a file too
            // long to be settings.
            Err(why) => self.refused(why.to_string(), "and a node would not start with it"),
        }
    }

    /// Counts a read this process couldn't make for `why`, a fault
    /// of its own, and says so the second time running one is met;
    /// and after that, in the same bout or the next, only once twice
    /// the reads have followed the one said, as a refusal is
    /// ([`Self::refused`]). A bout that runs on is said again by
    /// those reads alone, whatever became of the file, since nothing
    /// of the file can be told while it lasts: a pace changed an hour
    /// into one is not left behind a line from its start. The file's
    /// own refusals stand as they were, but for the reads gone by.
    fn faulted(&mut self, why: &str) {
        let faults = &mut self.faults;
        faults.running = faults.running.saturating_add(1);
        if faults.running < 2 || faults.since < faults.wait {
            return;
        }
        faults.wait = wait_after(faults.wait, faults.since);
        said!(
            "{} couldn't be read as this node's pace: {why}; shares keep the pace last \
             read, and a node that couldn't read it would not start",
            self.file.display()
        );
        faults.since = 0;
        faults.said = true;
    }

    /// Says the file is read again, at the first read made since a
    /// fault of the node's own was said, so the log's last word of a
    /// bout isn't that the file can't be read; and how long another
    /// bout would go unsaid where that is more than the first wait.
    fn read_again(&self) {
        let left = self.faults.wait.saturating_sub(self.faults.since);
        let unsaid = if left > SAID_AGAIN_AFTER {
            format!(
                "; another such fault in the next {} seconds is said only once they have \
                 passed",
                left.saturating_mul(READ_AGAIN_EVERY.as_secs())
            )
        } else {
            String::new()
        };
        said!(
            "{} is read as this node's pace again{unsaid}",
            self.file.display()
        );
    }

    /// Tells `pace` what `settings`, just read, changed to; and where
    /// a refusal was said since a file was last taken, says this one
    /// is, changed or not, and how long a refusal of it would go
    /// unsaid where that is more than the first wait.
    fn took(&mut self, settings: Settings, pace: &Pace) {
        let file = self.file.display();
        self.refused = 0;
        let was_said = self.said.take().is_some();
        let left = self.wait.saturating_sub(self.since);
        let unsaid = |of: &str| {
            if was_said && left > SAID_AGAIN_AFTER {
                format!(
                    "; a refusal of {of} in the next {} seconds is said only once they \
                     have passed",
                    left.saturating_mul(READ_AGAIN_EVERY.as_secs())
                )
            } else {
                String::new()
            }
        };
        // Settings that ask after the person as before leave the ask
        // as it stands: told anew at every take, a file whose rate
        // moves each read would run its call program each read, and
        // never learn of a person who takes longer than that to find.
        let asks_as = settings.ask_as(&self.taken);
        let rates = settings.rates();
        if asks_as && rates == self.taken.rates() {
            if was_said {
                said!("{file} is taken as this node's pace again{}", unsaid("it"));
            }
            return;
        }
        if asks_as {
            pace.rerated(rates);
        } else {
            pace.retold(rates, Box::new(settings.presence()));
        }
        if rates == self.taken.rates() {
            said!(
                "shares over this node's links still go {rates}, the person now \
                 asked after as {file} says{}",
                unsaid("the file")
            );
        } else {
            // The file names a program the node runs, so a change of
            // rate never goes without word of that changing with it.
            let asked = if asks_as {
                ","
            } else {
                ", the person now asked after"
            };
            // The outbox asks the pace once for each send, so a wait it
            // was told at the rate before is not shortened by this one.
            said!(
                "shares over this node's links now go {rates}{asked} as {file} says; a \
                 share already told how long to wait still waits that long{}",
                unsaid("the file")
            );
        }
        self.taken = settings;
    }

    /// Counts a read that couldn't take the file for `why`, and says
    /// so, with what it means for the `next` start, the second time
    /// running one is refused, whatever was written between; and
    /// after that only where the reason or the file is no longer the
    /// one said, or a file was taken since, once [`SAID_AGAIN_AFTER`]
    /// reads have followed the refusal said, then twice as many, and
    /// so on up to [`SAID_AGAIN_AT_MOST`]. One said more than its
    /// wait and [`SAID_AGAIN_AT_MOST`] reads after the one before
    /// found the file left alone an hour, so the next waits
    /// [`SAID_AGAIN_AFTER`] again. Each says the wait it begins where
    /// that is more than the first.
    fn refused(&mut self, why: String, next: &str) {
        self.refused = self.refused.saturating_add(1);
        if self.refused < 2 || self.since < self.wait {
            return;
        }
        let of = stood(&self.file);
        if self
            .said
            .as_ref()
            .is_some_and(|said| said.why == why && said.of == of)
        {
            return;
        }
        self.wait = wait_after(self.wait, self.since);
        let unsaid = if self.wait > SAID_AGAIN_AFTER {
            format!(
                "; another refusal of it in the next {} seconds is said only once they \
                 have passed",
                self.wait.saturating_mul(READ_AGAIN_EVERY.as_secs())
            )
        } else {
            String::new()
        };
        // The reason first: it is what whoever wrote the file acts on.
        said!(
            "{} can't be taken as this node's pace: {why}; shares keep the pace last \
             read, {next}{unsaid}",
            self.file.display()
        );
        self.since = 0;
        self.said = Some(Said { why, of });
    }
}

/// How many reads the next refusal waits to be said, where the last
/// waited `wait` and `since` reads have followed it: twice as many,
/// up to [`SAID_AGAIN_AT_MOST`], and [`SAID_AGAIN_AFTER`] for the
/// first, or once the wait and [`SAID_AGAIN_AT_MOST`] more went by
/// with none said.
fn wait_after(wait: u64, since: u64) -> u64 {
    let quiet = since > wait.saturating_add(SAID_AGAIN_AT_MOST);
    if wait == 0 || quiet {
        SAID_AGAIN_AFTER
    } else {
        wait.saturating_mul(2).min(SAID_AGAIN_AT_MOST)
    }
}

/// Whether `error` is this process's own and says nothing of the
/// file it met: out of open files, its own or the machine's, or of
/// memory, which a read that can't grow what it reads into says by
/// its kind alone, with no number.
fn own_fault(error: &io::Error) -> bool {
    use rustix::io::Errno;
    error.kind() == io::ErrorKind::OutOfMemory
        || [Errno::MFILE, Errno::NFILE, Errno::NOMEM]
            .iter()
            .any(|own| error.raw_os_error() == Some(own.raw_os_error()))
}

/// Which file `file` names now and how it stands, where that can be
/// told. It asks about the file and opens nothing, so it waits on
/// none.
fn stood(file: &Path) -> Option<Stood> {
    use std::os::unix::fs::MetadataExt as _;
    let about = fs::metadata(file).ok()?;
    Some(Stood {
        file: (about.dev(), about.ino()),
        written: (about.mtime(), about.mtime_nsec()),
        changed: (about.ctime(), about.ctime_nsec()),
    })
}

/// How many bytes of a file `say` carries, as they cross: its body's
/// length, or none for what carries no file.
#[must_use]
pub fn carried(say: &Say) -> u64 {
    let (Say::Piece { body, .. }
    | Say::File {
        body: Some(body), ..
    }) = say
    else {
        return 0;
    };
    u64::try_from(body.len()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::io::{BufRead as _, BufReader, Read as _};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use super::*;

    /// Six thousand bytes a minute: a hundred a second.
    const RATE: u64 = 6_000;

    fn at(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    /// A person there while `here` says, counting each time they are
    /// asked.
    struct Told {
        here: Arc<AtomicBool>,
        asked: Arc<AtomicUsize>,
    }

    impl Presence for Told {
        fn here(&mut self) -> bool {
            self.asked.fetch_add(1, Ordering::SeqCst);
            self.here.load(Ordering::SeqCst)
        }
    }

    /// A pace at [`RATE`] while the person is there and `away` while not,
    /// with a person there as long as the flag it hands back says.
    fn told(here: bool, away: Option<u64>) -> (Pace, Arc<AtomicBool>, Arc<AtomicUsize>) {
        let (flag, asked) = (
            Arc::new(AtomicBool::new(here)),
            Arc::new(AtomicUsize::new(0)),
        );
        let presence = Told {
            here: Arc::clone(&flag),
            asked: Arc::clone(&asked),
        };
        let rates = Rates { here: RATE, away };
        (Pace::new(rates, Box::new(presence)), flag, asked)
    }

    #[test]
    fn a_send_within_what_is_held_goes_at_once() {
        let mut allowance = Allowance::new(RATE, at(0));
        assert_eq!(allowance.take(100, at(1)), Duration::ZERO);
    }

    #[test]
    fn a_send_past_what_is_held_waits_out_the_debt_before_it() {
        let mut allowance = Allowance::new(RATE, at(0));
        // A second earns 100; two of 100 spend it and owe 100 more.
        assert_eq!(allowance.take(100, at(1)), Duration::ZERO);
        assert_eq!(allowance.take(100, at(1)), Duration::ZERO);
        assert_eq!(allowance.take(1, at(1)), at(1));
    }

    #[test]
    fn a_debt_is_paid_as_time_goes() {
        let mut allowance = Allowance::new(RATE, at(0));
        assert_eq!(allowance.take(500, at(0)), Duration::ZERO);
        assert_eq!(allowance.take(1, at(0)), at(5));
        assert_eq!(allowance.take(1, at(6)), Duration::ZERO);
    }

    #[test]
    fn a_quiet_hour_earns_a_second_and_no_more() {
        let mut allowance = Allowance::new(RATE, at(0));
        let waits: Vec<Duration> = (0..7).map(|_| allowance.take(100, at(3_600))).collect();
        // A second's 100 sends the first, the next goes on it, and the
        // seventh waits for five sends' worth, as a link never quiet
        // would.
        assert_eq!(waits[0], Duration::ZERO);
        assert_eq!(waits[1], Duration::ZERO);
        assert_eq!(waits[6], at(5));
    }

    #[test]
    fn nothing_waits_while_the_person_is_away_and_nothing_is_owed_after() {
        let (pace, flag, _) = told(false, None);
        assert_eq!(pace.owed_at(10_000_000, at(0)), Duration::ZERO);
        assert_eq!(pace.owed_at(10_000_000, at(0)), Duration::ZERO);
        flag.store(true, Ordering::SeqCst);
        // What went while away is owed for nothing once they're back: the
        // person's allowance begins empty as they come, and the send past
        // their first waits for that first's 200 alone.
        assert_eq!(pace.owed_at(200, at(1)), Duration::ZERO);
        assert_eq!(pace.owed_at(1, at(1)), at(2));
    }

    #[test]
    fn sends_wait_on_the_away_rate_while_the_person_is_away() {
        let (pace, flag, _) = told(false, Some(12 * RATE));
        assert_eq!(pace.owed_at(12 * RATE, at(0)), Duration::ZERO);
        assert_eq!(pace.owed_at(1, at(0)), at(60));
        flag.store(true, Ordering::SeqCst);
        // Coming back, the away rate's debt is let go for the person's.
        assert_eq!(pace.owed_at(RATE, at(1)), Duration::ZERO);
        assert_eq!(pace.owed_at(1, at(1)), at(60));
    }

    #[test]
    fn sends_wait_while_the_person_is_there() {
        let (pace, _, _) = told(true, Some(12 * RATE));
        assert_eq!(pace.owed_at(6_000, at(0)), Duration::ZERO);
        assert_eq!(pace.owed_at(1, at(0)), at(60));
    }

    #[test]
    fn the_person_is_asked_no_oftener_than_a_second() {
        let (pace, _, asked) = told(true, None);
        for millis in [0, 200, 400, 999] {
            pace.owed_at(1, Duration::from_millis(millis));
        }
        assert_eq!(asked.load(Ordering::SeqCst), 1);
        pace.owed_at(1, Duration::from_millis(1_000));
        assert_eq!(asked.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn only_what_carries_a_files_bytes_counts() {
        let state = crate::share::settle::State::default();
        let piece = Say::Piece {
            quest: "q".to_owned(),
            file: "f".to_owned(),
            state: state.clone(),
            at: 0,
            len: 9,
            body: "abcd".to_owned(),
            mode: None,
        };
        let file = Say::File {
            quest: "q".to_owned(),
            file: "f".to_owned(),
            state: state.clone(),
            body: Some("abcdef".to_owned()),
            mode: None,
        };
        let deleted = Say::File {
            quest: "q".to_owned(),
            file: "f".to_owned(),
            state,
            body: None,
            mode: None,
        };
        let want = Say::Want {
            quest: "q".to_owned(),
            file: "f".to_owned(),
            at: Some(0),
        };
        let holds = Say::Holds {
            quest: "q".to_owned(),
            files: BTreeMap::new(),
        };
        assert_eq!(
            [&piece, &file, &deleted, &want, &holds].map(carried),
            [4, 6, 0, 0, 0]
        );
    }

    fn settings(text: &str) -> io::Result<Settings> {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("pace.json");
        // Its mode set, as a start refuses one the runner's own way of
        // writing files left its group able to write.
        pace_file(&file, text, 0o644);
        Settings::read(&file)
    }

    #[test]
    fn settings_are_read_as_the_flag_names_them() {
        let read = settings(
            r#"{"bytesPerMinute": 6000000, "awayBytesPerMinute": 40000000, "mark": "/run/mark",
                "seen": "/s", "call": ["c", "--x"]}"#,
        )
        .expect("settings");
        assert_eq!(
            read.rates(),
            Rates {
                here: 6_000_000,
                away: Some(40_000_000)
            }
        );
        assert_eq!(
            read,
            Settings {
                bytes_per_minute: 6_000_000,
                away_bytes_per_minute: Some(40_000_000),
                after_seconds: AFTER,
                mark: Some(PathBuf::from("/run/mark")),
                seen: Some(PathBuf::from("/s")),
                call: vec!["c".to_owned(), "--x".to_owned()],
            }
        );
    }

    #[test]
    fn settings_of_no_rate_or_an_unknown_word_are_refused() {
        for (text, why) in [
            (r#"{"bytesPerMinute": 0}"#, "bytesPerMinute is 0"),
            (
                r#"{"bytesPerMinute": 6000, "awayBytesPerMinute": 0}"#,
                "awayBytesPerMinute is 0",
            ),
            (
                r#"{"bytesPerMinute": 6000, "pace": 1}"#,
                "unknown field `pace`",
            ),
            ("{}", "missing field `bytesPerMinute`"),
        ] {
            let refused = settings(text).expect_err(text);
            assert_eq!(refused.kind(), io::ErrorKind::InvalidInput, "{text}");
            // Refused for what it says, not for how the test wrote it.
            assert!(refused.to_string().contains(why), "{text}: {refused}");
        }
    }

    /// Settings naming no mark, no record and the call `words`.
    fn calling(words: &[&str]) -> AtTheMachine {
        Settings {
            bytes_per_minute: RATE,
            away_bytes_per_minute: None,
            after_seconds: AFTER,
            mark: None,
            seen: None,
            call: words.iter().map(|word| (*word).to_owned()).collect(),
        }
        .presence()
    }

    fn shell() -> String {
        std::env::var("BASH").unwrap_or_else(|_| "/bin/sh".to_owned())
    }

    #[test]
    fn a_call_program_saying_no_leaves_the_person_away() {
        let shell = shell();
        assert!(!calling(&[shell.as_str(), "-c", "exit 1"]).here());
    }

    #[test]
    fn a_call_on_or_a_program_that_cannot_tell_keeps_the_person_there() {
        let shell = shell();
        assert!(calling(&[shell.as_str(), "-c", "exit 0"]).here());
        assert!(calling(&[shell.as_str(), "-c", "exit 3"]).here());
        assert!(calling(&["/nonexistent/call-program"]).here());
    }

    #[test]
    fn the_mark_or_a_recent_minute_says_the_person_is_there() {
        let dir = tempfile::tempdir().expect("a folder");
        let (mark, seen) = (dir.path().join("mark"), dir.path().join("seen"));
        let mut presence = Settings {
            bytes_per_minute: RATE,
            away_bytes_per_minute: None,
            after_seconds: AFTER,
            mark: Some(mark.clone()),
            seen: Some(seen.clone()),
            call: Vec::new(),
        }
        .presence();
        assert!(!presence.here(), "with neither there");
        fs::write(&mark, "").expect("marked");
        assert!(presence.here(), "with the mark there");
        fs::remove_file(&mark).expect("unmarked");
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("after 1970")
            .as_secs();
        fs::write(&seen, format!("{}\n{}\n", now - 7_200, now - 60)).expect("seen");
        assert!(presence.here(), "seen a minute ago");
        fs::write(&seen, format!("{}\n", now - 7_200)).expect("seen");
        assert!(!presence.here(), "seen two hours ago");
        fs::write(&seen, format!("{}\n17", now - 7_200)).expect("seen");
        assert!(!presence.here(), "its last minute long ago");
        fs::write(&seen, format!("{}\nhalf", now - 7_200)).expect("seen");
        assert!(
            presence.here(),
            "a last line that isn't a minute can't tell"
        );
        fs::write(&seen, "").expect("seen");
        assert!(presence.here(), "a record of no minutes can't tell");
    }

    #[test]
    fn sends_wait_on_the_away_rate_once_the_person_leaves() {
        let (pace, flag, _) = told(true, Some(12 * RATE));
        assert_eq!(pace.owed_at(RATE, at(0)), Duration::ZERO);
        assert_eq!(pace.owed_at(1, at(0)), at(60));
        flag.store(false, Ordering::SeqCst);
        // Leaving, the person's debt is let go for the away rate's.
        assert_eq!(pace.owed_at(12 * RATE, at(1)), Duration::ZERO);
        assert_eq!(pace.owed_at(1, at(1)), at(60));
    }

    /// A person asked who answers only once let to, saying first that
    /// they were asked.
    struct Slow {
        asked: std::sync::mpsc::Sender<()>,
        answer: std::sync::mpsc::Receiver<bool>,
    }

    impl Presence for Slow {
        fn here(&mut self) -> bool {
            self.asked.send(()).expect("the test waits on the asking");
            // A test gone before it answers has nothing left to judge.
            self.answer.recv().unwrap_or(true)
        }
    }

    #[test]
    fn a_link_sends_on_the_last_answer_while_another_asks_the_person() {
        use std::sync::mpsc;
        let (asked, asking) = mpsc::channel();
        let (answer, answering) = mpsc::channel();
        let presence = Slow {
            asked,
            answer: answering,
        };
        let rates = Rates {
            here: RATE,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(presence)));
        let first = thread::spawn({
            let pace = Arc::clone(&pace);
            move || pace.owed_at(1, at(0))
        });
        asking.recv().expect("the first link asks");
        // While the first is still asking, and past the second it would
        // be asked again, a second link goes on the answer before it: the
        // person there until told, so at their rate. It earned a second's
        // 100 by then, so a minute's worth goes and the next waits out
        // the rest of that minute. The bound is a guard against a hang,
        // not a time judged.
        let (said, saying) = mpsc::channel();
        thread::spawn({
            let pace = Arc::clone(&pace);
            move || said.send((pace.owed_at(RATE, at(2)), pace.owed_at(1, at(2))))
        });
        let second = saying.recv_timeout(Duration::from_secs(60));
        answer
            .send(false)
            .expect("the first link waits on its answer");
        // Told the person is away, with no away rate, the first goes
        // unpaced.
        assert_eq!(first.join().expect("the first link"), Duration::ZERO);
        assert_eq!(second, Ok((Duration::ZERO, at(59))));
    }

    // Round council-20261204T164050278-000001: an ask that never came
    // back left every link on its last answer for good, away among them,
    // though a probe that can't tell keeps the line the person's. Its
    // first half is that round's too: a link going on the last answer
    // was only ever shown going on the pace's first, the person there.
    #[test]
    fn an_answer_gone_stale_while_a_link_still_asks_takes_the_person_as_there() {
        use std::sync::mpsc;
        let (asked, asking) = mpsc::channel();
        let (answer, answering) = mpsc::channel();
        let presence = Slow {
            asked,
            answer: answering,
        };
        let rates = Rates {
            here: RATE,
            away: Some(12 * RATE),
        };
        let pace = Arc::new(Pace::new(rates, Box::new(presence)));
        answer.send(false).expect("the pace holds the person asked");
        assert_eq!(pace.owed_at(1, at(0)), Duration::ZERO);
        asking.recv().expect("the first send asks");
        let stuck = thread::spawn({
            let pace = Arc::clone(&pace);
            move || pace.owed_at(1, at(1))
        });
        asking.recv().expect("a link asks again");
        // While that link asks, another goes on the last answer: away, so
        // a minute's worth at the away rate goes, on the second's worth it
        // earned, and the next waits out the rest of that minute.
        assert_eq!(
            (pace.owed_at(12 * RATE, at(2)), pace.owed_at(1, at(2))),
            (Duration::ZERO, at(59)),
            "told away, links go at the away rate while one asks again"
        );
        // Twenty seconds on the link still asks, past any answer a call
        // program is given: the person is taken as there, at their rate,
        // whose allowance begins empty as the rates change.
        assert_eq!(
            (pace.owed_at(RATE, at(20)), pace.owed_at(1, at(20))),
            (Duration::ZERO, at(60)),
            "an answer that old says nothing of the person now"
        );
        answer.send(true).expect("the link waits on its answer");
        stuck.join().expect("the link that asked");
    }

    /// The person a pace asks after, slow to answer, with what hears
    /// them asked and what lets them answer.
    fn slow() -> (
        Box<dyn Presence>,
        std::sync::mpsc::Receiver<()>,
        std::sync::mpsc::Sender<bool>,
    ) {
        let (asked, asking) = std::sync::mpsc::channel();
        let (answer, answering) = std::sync::mpsc::channel();
        let presence = Slow {
            asked,
            answer: answering,
        };
        (Box::new(presence), asking, answer)
    }

    /// A link's ask of `pace` at `now`, out once this returns. The
    /// bound is a guard against a hang, not a time judged.
    fn out(
        pace: &Arc<Pace>,
        asking: &std::sync::mpsc::Receiver<()>,
        now: Duration,
    ) -> thread::JoinHandle<Duration> {
        let pace = Arc::clone(pace);
        let link = thread::spawn(move || pace.owed_at(1, now));
        asking
            .recv_timeout(Duration::from_secs(60))
            .expect("the link asks after the person");
        link
    }

    /// An ask of `pace` at `now` that answers at once, as `answer`
    /// lets its person: one in time, which no link gave up on.
    fn answered_in_time(
        pace: &Pace,
        asking: &std::sync::mpsc::Receiver<()>,
        answer: &std::sync::mpsc::Sender<bool>,
        now: Duration,
    ) {
        answer.send(true).expect("the pace holds the person asked");
        let _: Duration = pace.owed_at(1, now);
        // Asked on this thread, so its word is here by now, and one
        // never asked fails here rather than hang.
        asking.try_recv().expect("the person was asked");
    }

    /// `minutes` since a pace began.
    fn minutes(minutes: u64) -> Duration {
        at(60 * minutes)
    }

    // Holds a pace to when a link that gave up on its ask of it says
    // so: whether one is said is the pace's, the links asking it. Our
    // council on the outbox's bound of its asks (F26, F27, F32): each
    // link kept its own mark that it gave up, so an unbroken run of
    // give-ups was said once in a link's life, a way told since that
    // hung as the last did went unsaid, and every link said the
    // node's one trouble. Its second round (F21, F22, F27): an ask of
    // the way before, given up on after a telling, spent the new
    // way's line, and a way that worked and then never answered again
    // went unsaid inside the hour. Its third (F20, F21, F23): this
    // rode in another test, unseen by the red-first gate; its answer
    // in time fell an hour after the last line, so nothing held that
    // it made the next news; and a way that stalled now and then was
    // said at every stall.
    #[test]
    fn an_ask_given_up_on_is_said_as_it_is_news() {
        let rates = Rates {
            here: RATE,
            away: None,
        };
        let (person, asking, answer) = slow();
        let pace = Arc::new(Pace::new(rates, person));
        let says = |now: Duration| pace.says_given_up_at(now, pace.told());
        assert!(!says(at(0)), "with no ask out, none is");

        let link = out(&pace, &asking, at(0));
        assert!(says(at(16)), "the first is said");
        assert!(!says(at(17)), "once, whoever gives up");
        answer.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");

        // The answer came late, so the next given up on isn't news,
        // however long past the quarter it is.
        let link = out(&pace, &asking, minutes(30));
        assert!(!says(minutes(30) + at(16)));
        assert!(!says(minutes(60) + at(15)));
        assert!(
            says(minutes(60) + at(16)),
            "one an hour after the last said is said"
        );
        assert!(!says(minutes(60) + at(17)), "and once");
        answer.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");

        // An ask no link gave up on answers: the way works again. The
        // next given up on is half an hour after the last line, so only
        // that answer has it said.
        answered_in_time(&pace, &asking, &answer, minutes(91));
        let link = out(&pace, &asking, minutes(92));
        assert!(
            says(minutes(92) + at(16)),
            "one after an answer that came in time is said inside the hour"
        );
        answer.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");

        // A way that works and stops by turns is news each time, and
        // is held to a line a quarter of an hour all the same.
        answered_in_time(&pace, &asking, &answer, minutes(93));
        let old = out(&pace, &asking, minutes(94));
        assert!(
            !says(minutes(94) + at(16)),
            "one a quarter of an hour or less after the last line goes unsaid, news or not"
        );
        assert!(!says(minutes(107) + at(15)));
        assert!(
            says(minutes(107) + at(16)),
            "and is said once the quarter has passed, its ask still out"
        );

        let (person, asking, again) = slow();
        pace.retold_at(rates, person, minutes(108));
        assert!(
            !says(minutes(108)),
            "with no ask of the way told since out, none is"
        );
        let link = out(&pace, &asking, minutes(109));
        assert!(
            says(minutes(109) + at(16)),
            "one of the way told since is said inside the quarter"
        );
        assert!(!says(minutes(109) + at(17)), "and once");
        assert!(!says(minutes(169) + at(15)));
        assert!(
            says(minutes(169) + at(16)),
            "the hour runs from the one said of the way told since"
        );
        answer
            .send(true)
            .expect("the old way's link waits on its answer");
        old.join().expect("the link that asked the way before");
        again.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");

        an_answer_the_pace_finds_late_makes_nothing_news();
        a_give_up_on_an_ask_of_the_way_before_says_nothing_of_the_way_told_since();
    }

    /// An ask that answers late makes nothing news though no link gave
    /// up on it, as where its link ended first or was busy elsewhere
    /// as it answered: the pace judges it by its own clock (the same
    /// council, F22). It rides in the test above for the red-first
    /// gate, since it names a clock only the fix gives a pace. What it
    /// holds is that an ask is judged by the clock it is handed. The
    /// clock a running node hands it ([`Pace::owed`]), the time since
    /// the pace began read again as the ask answers, is one line no
    /// test reaches: nothing moves a pace's own clock for a test,
    /// short of the real wait a test may not make.
    fn an_answer_the_pace_finds_late_makes_nothing_news() {
        let rates = Rates {
            here: RATE,
            away: None,
        };
        let (person, asking, answer) = slow();
        let pace = Arc::new(Pace::new(rates, person));
        let link = out(&pace, &asking, at(0));
        assert!(pace.says_given_up_at(at(16), pace.told()));
        answer.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");

        answer.send(true).expect("the pace holds the person asked");
        let late = minutes(20) + ANSWER_HOLDS_FOR;
        let _: Duration = pace.owed_by(1, pace.told(), minutes(20), &|| late);
        asking.try_recv().expect("the person was asked");
        let link = out(&pace, &asking, minutes(21));
        assert!(
            !pace.says_given_up_at(minutes(21) + at(16), pace.told()),
            "an answer that took as long as one holds for made nothing news"
        );
        answer.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");

        answer.send(true).expect("the pace holds the person asked");
        let sooner = minutes(22) + ANSWER_HOLDS_FOR.saturating_sub(Duration::from_millis(1));
        let _: Duration = pace.owed_by(1, pace.told(), minutes(22), &|| sooner);
        asking.try_recv().expect("the person was asked");
        let link = out(&pace, &asking, minutes(23));
        assert!(
            pace.says_given_up_at(minutes(23) + at(16), pace.told()),
            "and one a millisecond sooner did"
        );
        answer.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");
    }

    /// A link that gives up on an ask of the way before, while an ask
    /// of the way told since is out, says nothing and leaves that ask
    /// to answer in time (the same council, F25). It rides in the
    /// test above for the red-first gate, since it names what a link
    /// keeps of a pace as it asks, which only the fix gives it.
    fn a_give_up_on_an_ask_of_the_way_before_says_nothing_of_the_way_told_since() {
        let rates = Rates {
            here: RATE,
            away: None,
        };
        let (person, asking, answer) = slow();
        let pace = Arc::new(Pace::new(rates, person));
        let old = out(&pace, &asking, at(0));
        let before = pace.told();
        let (person, asking, again) = slow();
        pace.retold_at(rates, person, at(5));
        assert_ne!(pace.told(), before, "a telling is counted");
        // A line is said of the way told since, whose ask then answers
        // late.
        let link = out(&pace, &asking, at(6));
        assert!(
            pace.says_given_up_at(at(22), pace.told()),
            "the first of the way told since is said"
        );
        again.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");

        // Its next ask is out as the link that asked the way before
        // gives up, and then answers.
        let link = out(&pace, &asking, minutes(1));
        assert!(
            !pace.says_given_up_at(minutes(1) + at(1), before),
            "one of the way before isn't said while one of the way told since is out"
        );
        again.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");

        // That ask answered in time, the give-up on the way before
        // having marked nothing of it, and no other did since the line
        // above: the next late is news, said inside the hour.
        let link = out(&pace, &asking, minutes(20));
        assert!(
            pace.says_given_up_at(minutes(20) + at(16), pace.told()),
            "an ask out as the way before was given up on answered in time all the same"
        );
        answer
            .send(true)
            .expect("the old way's link waits on its answer");
        old.join().expect("the link that asked the way before");
        again.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");

        // Our council on what an outbox says anew (F29): a link read
        // the count and its ask read it again, so a telling between
        // had the link keep the way before's count of an ask of the
        // way told since, whose give-up then went unsaid.
        let told = pace.told();
        let (person, asking, answer) = slow();
        pace.retold_at(rates, person, minutes(30));
        // Answered beforehand, so an ask made after all fails this
        // rather than hang.
        answer.send(true).expect("the pace holds the person asked");
        let _: Duration = pace.owed_by(1, told, minutes(31), &|| minutes(31));
        assert!(
            asking.try_recv().is_err(),
            "an ask a link began before a telling asks nobody the way told since"
        );
        // Second round (F58): nor does it stand as an ask made, so the
        // next of the way told since asks at once.
        let _: Duration = pace.owed_at(1, minutes(31));
        assert!(
            asking.try_recv().is_ok(),
            "and holds back no ask of the way told since"
        );
    }

    /// How many lines the pace said for itself of an ask still out, on
    /// this test's thread.
    fn still_out_said() -> Vec<String> {
        crate::lines::said()
            .into_iter()
            .filter(|line| line.contains("the node's ask after the person has been out"))
            .collect()
    }

    /// What comes of an ask of the person while it is out.
    enum Late {
        /// It answers, with nothing given up on.
        Answers,
        /// A link gives up on it at this time, which is said or
        /// isn't as this says.
        GivenUpOn(Duration, bool),
        /// A link gives up on it at the first time, which is
        /// said, and a send finds it still out at the second,
        /// which is said too.
        SaidTwice(Duration, Duration),
        /// A link gives up on it at this time, which is said,
        /// and the way asked panics.
        Panics(Duration),
    }

    /// A person away, whose asks go as `outs` say, in turn.
    struct AskedLate {
        pace: Arc<OnceLock<std::sync::Weak<Pace>>>,
        outs: std::collections::VecDeque<Late>,
    }

    impl Presence for AskedLate {
        fn here(&mut self) -> bool {
            let pace = self.pace.get().and_then(std::sync::Weak::upgrade);
            let pace = pace.expect("the pace that asks");
            let given_up = |at: Duration| pace.says_given_up_at(at, pace.told());
            match self.outs.pop_front().expect("an ask the test names") {
                Late::Answers => {}
                Late::GivenUpOn(at, said) => {
                    assert_eq!(given_up(at), said, "whether its link says it gave up");
                }
                Late::SaidTwice(first, again) => {
                    assert!(given_up(first), "its link says it gave up");
                    let before = still_out_said().len();
                    let _: Duration = pace.owed_at(1, again);
                    assert_eq!(
                        still_out_said().len(),
                        before + 1,
                        "and a send says it is still out"
                    );
                }
                Late::Panics(at) => {
                    assert!(given_up(at), "its link says it gave up");
                    panic!("the way asked panics");
                }
            }
            false
        }
    }

    // Our council on the lines an outbox says anew (F62): an ask said
    // late is said again each hour it stays out, so the line stopping
    // meant either that it answered or that no file was being sent,
    // and nothing said which.
    #[test]
    fn an_ask_said_late_says_that_it_answered() {
        let rates = Rates {
            here: RATE,
            away: None,
        };
        let hour = minutes(60);
        let asks = Arc::new(OnceLock::new());
        let person = AskedLate {
            pace: Arc::clone(&asks),
            outs: [
                Late::GivenUpOn(at(16), true),
                Late::Answers,
                Late::GivenUpOn(minutes(2) + at(16), false),
                Late::SaidTwice(2 * hour + at(16), 3 * hour + at(16)),
                Late::Panics(6 * hour + at(16)),
                Late::Answers,
                Late::Answers,
            ]
            .into(),
        };
        let pace = Arc::new(Pace::new(rates, Box::new(person)));
        assert!(asks.set(Arc::downgrade(&pace)).is_ok(), "set once");
        let answered = || -> Vec<String> {
            crate::lines::said()
                .into_iter()
                .filter(|line| line.contains("the node's ask after the person has answered"))
                .collect()
        };
        // An ask begun at one time that answers at another.
        let asked = |began: Duration, ended: Duration| {
            let _: Duration = pace.owed_by(1, pace.told(), began, &|| ended);
        };

        asked(at(0), at(40));
        let said = answered();
        assert_eq!(said.len(), 1, "an ask said late says it answered: {said:?}");
        assert!(
            said[0].contains("has answered, 40s after"),
            "saying how long it took: {said:?}"
        );
        asked(minutes(1), minutes(1));
        assert_eq!(answered().len(), 1, "one that answers in time says nothing");
        asked(minutes(2), minutes(2) + at(40));
        assert_eq!(
            answered().len(),
            1,
            "nor one given up on unsaid, however long it took"
        );

        asked(2 * hour, 3 * hour + at(20));
        let said = answered();
        assert_eq!(
            said.len(),
            2,
            "one said twice while it was out says once that it answered: {said:?}"
        );
        assert!(
            said[1].contains("has answered, 3620s after"),
            "from when it began: {said:?}"
        );

        // One said late that never answers leaves that as the last
        // word on the way, so the next ask to answer says it.
        let panics = || asked(6 * hour, 6 * hour);
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(panics)).is_err(),
            "the way asked panics"
        );
        assert_eq!(answered().len(), 2, "an ask that panicked says nothing");
        asked(6 * hour + at(100), 6 * hour + at(100));
        let said = answered();
        assert_eq!(
            said.len(),
            3,
            "the next to answer says so for the one said late: {said:?}"
        );
        assert!(
            said[2].contains("has answered, 100s after"),
            "from when the one said late began: {said:?}"
        );
        asked(6 * hour + at(200), 6 * hour + at(200));
        assert_eq!(answered().len(), 3, "and the ask after it says nothing");
    }

    // Our council on the outbox's bound of its asks, third round (F24):
    // a link that ended while it waited on its ask gave up nowhere, so
    // a way that then never answered was never said, each later send
    // finding the ask out and waiting on nothing.
    #[test]
    fn an_ask_no_link_gives_up_on_is_said_by_the_pace_as_a_send_finds_it_still_out() {
        let rates = Rates {
            here: RATE,
            away: None,
        };
        let (person, asking, answer) = slow();
        let pace = Arc::new(Pace::new(rates, person));
        let link = out(&pace, &asking, at(0));
        let _: Duration = pace.owed_at(1, at(29));
        assert_eq!(
            still_out_said(),
            Vec::<String>::new(),
            "an ask out under twice what an answer holds for is left to its link to say"
        );
        let _: Duration = pace.owed_at(1, at(31));
        let said = still_out_said();
        assert_eq!(said.len(), 1, "one out that long is said: {said:?}");
        assert!(
            said[0].contains("has been out 31s") && said[0].contains("mark, seen and call"),
            "saying how long, and what it asks: {said:?}"
        );
        let _: Duration = pace.owed_at(1, at(32));
        let _: Duration = pace.owed_at(1, minutes(60) + at(30));
        assert_eq!(still_out_said().len(), 1, "and once an hour");
        let _: Duration = pace.owed_at(1, minutes(60) + at(31));
        assert_eq!(still_out_said().len(), 2, "anew each hour it is still out");
        answer.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");
    }

    // The same round (F19): a way that answered late and then, inside
    // the hour, never answered again was given up on once, unsaid, and
    // nothing gave up on it again.
    #[test]
    fn an_ask_given_up_on_unsaid_is_said_by_the_pace_once_the_hour_has_passed() {
        let rates = Rates {
            here: RATE,
            away: None,
        };
        let (person, asking, answer) = slow();
        let pace = Arc::new(Pace::new(rates, person));
        let link = out(&pace, &asking, at(0));
        assert!(pace.says_given_up_at(at(16), pace.told()));
        answer.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");

        let link = out(&pace, &asking, minutes(30));
        assert!(
            !pace.says_given_up_at(minutes(30) + at(16), pace.told()),
            "its link gives up inside the hour, unsaid"
        );
        let _: Duration = pace.owed_at(1, minutes(45));
        assert_eq!(still_out_said(), Vec::<String>::new(), "as it is to a send");
        let _: Duration = pace.owed_at(1, minutes(60) + at(16));
        let said = still_out_said();
        assert_eq!(said.len(), 1, "until the hour has passed: {said:?}");
        assert!(
            said[0].contains("has been out 1816s"),
            "saying how long: {said:?}"
        );
        answer.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");
    }

    // Our council on what an outbox says anew (F27): no test failed
    // if a line said left standing the answer in time that made it
    // news, which would hold a way that worked once and then stopped
    // for good to a line each quarter of an hour, where it is to have
    // one an hour. Nor was the quarter's line said as a node says it:
    // by the pace, as a send finds the ask still out.
    #[test]
    fn a_way_that_worked_and_then_stops_for_good_is_said_each_hour_after_its_first_line() {
        let rates = Rates {
            here: RATE,
            away: None,
        };
        let (person, asking, answer) = slow();
        let pace = Arc::new(Pace::new(rates, person));
        let link = out(&pace, &asking, at(0));
        let _: Duration = pace.owed_at(1, at(31));
        assert_eq!(still_out_said().len(), 1, "an ask out that long is said");
        answer.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");

        // The way works, and then stops for good.
        answered_in_time(&pace, &asking, &answer, minutes(1));
        let link = out(&pace, &asking, minutes(2));
        let _: Duration = pace.owed_at(1, minutes(15) + at(30));
        assert_eq!(
            still_out_said().len(),
            1,
            "inside the quarter it goes unsaid, news or not"
        );
        let _: Duration = pace.owed_at(1, minutes(15) + at(31));
        assert_eq!(
            still_out_said().len(),
            2,
            "and the pace says it once the quarter has passed, the ask still out"
        );
        let _: Duration = pace.owed_at(1, minutes(30) + at(31));
        let _: Duration = pace.owed_at(1, minutes(75) + at(30));
        assert_eq!(
            still_out_said().len(),
            2,
            "no ask answered in time since that line, so the next waits out the hour"
        );
        let _: Duration = pace.owed_at(1, minutes(75) + at(31));
        assert_eq!(still_out_said().len(), 3, "and is said as it passes");
        answer.send(true).expect("the link waits on its answer");
        link.join().expect("the link that asked");
    }

    // Round judge-20261204T190917618-000012: a link whose own ask never
    // came back sent its file's bytes uncounted. Counted on what the pace
    // last learned, they ask after nobody, so the link can count them
    // without waiting on anything.
    #[test]
    fn bytes_counted_unasked_are_owed_by_the_next_and_ask_after_nobody() {
        let (pace, _here, asked) = told(true, None);
        assert_eq!(
            (
                pace.owed_unasked_at(RATE, at(0)),
                pace.owed_unasked_at(1, at(0))
            ),
            (Duration::ZERO, at(60)),
            "bytes counted unasked are waited out by the send after them"
        );
        assert_eq!(asked.load(Ordering::SeqCst), 0, "and nobody is asked after");
    }

    // Round council-20261204T200358558-000013: both tests of bytes
    // counted unasked had the person there, as a pace begins, so a count
    // that always took them as there would have passed.
    #[test]
    fn bytes_counted_unasked_go_at_the_away_rate_where_the_person_was_last_away() {
        let (pace, _here, asked) = told(false, Some(12 * RATE));
        assert_eq!(pace.owed_at(1, at(0)), Duration::ZERO);
        // A minute's worth at the away rate goes on the second's worth
        // two seconds earned, and the next waits out the rest of it.
        assert_eq!(
            (
                pace.owed_unasked_at(12 * RATE, at(2)),
                pace.owed_unasked_at(1, at(2))
            ),
            (Duration::ZERO, at(59)),
            "bytes counted unasked go on the last answer, which was away"
        );
        assert_eq!(asked.load(Ordering::SeqCst), 1, "only the first send asked");
    }

    // The same round: nothing held the pace to what its notes say of an
    // ask that comes back after its link counted the bytes unasked.
    #[test]
    fn bytes_counted_unasked_are_counted_again_should_their_ask_come_back() {
        use std::sync::mpsc;
        let (asked, asking) = mpsc::channel();
        let (answer, answering) = mpsc::channel();
        let presence = Slow {
            asked,
            answer: answering,
        };
        let rates = Rates {
            here: RATE,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(presence)));
        let stuck = thread::spawn({
            let pace = Arc::clone(&pace);
            move || pace.owed_at(RATE, at(0))
        });
        asking.recv().expect("the send asks");
        // Sixteen seconds on its link counts the minute's worth unasked,
        // on the second's worth the pace holds at most.
        assert_eq!(pace.owed_unasked_at(RATE, at(16)), Duration::ZERO);
        answer.send(true).expect("the link waits on its answer");
        assert_eq!(
            stuck.join().expect("the link that asked"),
            at(59),
            "the ask come back counts the bytes again, behind their first count"
        );
        assert_eq!(
            pace.owed_unasked_at(1, at(16)),
            at(119),
            "and the send after waits both counts out"
        );
    }

    // The same round as the first: the link counting them is one whose ask
    // is out, so the line is kept the person's, and what the away rate
    // held is left for their rate's allowance.
    #[test]
    fn bytes_counted_unasked_leave_the_away_rate_for_the_persons_while_an_ask_is_out() {
        use std::sync::mpsc;
        let (asked, asking) = mpsc::channel();
        let (answer, answering) = mpsc::channel();
        let presence = Slow {
            asked,
            answer: answering,
        };
        let rates = Rates {
            here: RATE,
            away: Some(12 * RATE),
        };
        let pace = Arc::new(Pace::new(rates, Box::new(presence)));
        answer.send(false).expect("the pace holds the person asked");
        assert_eq!(pace.owed_at(1, at(0)), Duration::ZERO);
        asking.recv().expect("the first send asks");
        let slow = thread::spawn({
            let pace = Arc::clone(&pace);
            move || pace.owed_at(1, at(30))
        });
        asking.recv().expect("a link asks again");
        // Sixteen seconds into that ask the person is taken as there, at
        // their rate, whose allowance begins empty.
        assert_eq!(
            (
                pace.owed_unasked_at(RATE, at(46)),
                pace.owed_unasked_at(1, at(46))
            ),
            (Duration::ZERO, at(60)),
            "bytes counted unasked leave the away rate for the person's while an ask is out"
        );
        answer.send(true).expect("the link waits on its answer");
        slow.join().expect("the link that asked");
    }

    // Round judge-20261204T201458807-000014: a link gives up on its ask
    // by its own clock, begun as it handed the ask to a thread, so an ask
    // that thread began a moment late was not yet out too long by the
    // pace's reckoning, and the bytes went on the last answer: uncounted
    // where that was away and away has no pace.
    #[test]
    fn bytes_counted_unasked_take_the_person_as_there_whenever_an_ask_is_out() {
        use std::sync::mpsc;
        let (asked, asking) = mpsc::channel();
        let (answer, answering) = mpsc::channel();
        let presence = Slow {
            asked,
            answer: answering,
        };
        let rates = Rates {
            here: RATE,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(presence)));
        answer.send(false).expect("the pace holds the person asked");
        assert_eq!(pace.owed_at(1, at(0)), Duration::ZERO);
        asking.recv().expect("the first send asks");
        let slow = thread::spawn({
            let pace = Arc::clone(&pace);
            move || pace.owed_at(1, at(30))
        });
        asking.recv().expect("a link asks again");
        // Ten seconds into that ask, short of the time an answer holds
        // for, its link has given up on it all the same.
        assert_eq!(
            (
                pace.owed_unasked_at(RATE, at(40)),
                pace.owed_unasked_at(1, at(40))
            ),
            (Duration::ZERO, at(60)),
            "bytes counted unasked go at the person's rate while any ask is out"
        );
        answer.send(true).expect("the link waits on its answer");
        slow.join().expect("the link that asked");
    }

    // Round judge-20261204T173654299-000004: the rule went by how old the
    // last answer was, not by how long the ask now out had been out, so
    // an ask a second old was taken as stale after any quiet spell, and
    // sends at the away rate met the person's rate while a call program
    // took its seconds to say no.
    #[test]
    fn an_ask_begun_after_a_quiet_spell_is_stale_only_once_it_has_been_out_too_long() {
        use std::sync::mpsc;
        let (asked, asking) = mpsc::channel();
        let (answer, answering) = mpsc::channel();
        let presence = Slow {
            asked,
            answer: answering,
        };
        let rates = Rates {
            here: RATE,
            away: Some(12 * RATE),
        };
        let pace = Arc::new(Pace::new(rates, Box::new(presence)));
        answer.send(false).expect("the pace holds the person asked");
        assert_eq!(pace.owed_at(1, at(0)), Duration::ZERO);
        asking.recv().expect("the first send asks");
        // Half a minute with nothing to send, then a link asks and its
        // answer is slow to come.
        let slow = thread::spawn({
            let pace = Arc::clone(&pace);
            move || pace.owed_at(1, at(30))
        });
        asking.recv().expect("a link asks again");
        // A second into that ask the last answer still holds: away, so a
        // minute's worth at the away rate goes on the second's worth the
        // quiet earned, and the next waits out the rest of that minute.
        assert_eq!(
            (pace.owed_at(12 * RATE, at(31)), pace.owed_at(1, at(31))),
            (Duration::ZERO, at(59)),
            "an ask a second old says nothing against the last answer"
        );
        // Sixteen seconds into it, it can't tell: the person is taken as
        // there, at their rate, whose allowance begins empty.
        assert_eq!(
            (pace.owed_at(RATE, at(46)), pace.owed_at(1, at(46))),
            (Duration::ZERO, at(60)),
            "an ask out that long leaves the line the person's"
        );
        answer.send(true).expect("the link waits on its answer");
        slow.join().expect("the link that asked");
    }

    // Round council-20261204T160207924-000019: a no was trusted as long as
    // a yes, so a call begun just after one met half a minute of sends at
    // the away rate.
    #[test]
    fn a_call_program_saying_no_is_asked_again_sooner_than_one_saying_a_call_is_on() {
        let dir = tempfile::tempdir().expect("a folder");
        let asked = dir.path().join("asked");
        let (shell, record) = (shell(), asked.display().to_string());
        let counted = || fs::read_to_string(&asked).map_or(0, |text| text.lines().count());
        let began = Instant::now();
        let later = |seconds| began + Duration::from_secs(seconds);

        let no = r#"echo asked >> "$1"; exit 1"#;
        let mut none_on = calling(&[shell.as_str(), "-c", no, "call", record.as_str()]);
        assert!(!none_on.here_by(|| began));
        assert!(!none_on.here_by(|| later(4)));
        assert_eq!(counted(), 1, "a no holds four seconds on");
        assert!(!none_on.here_by(|| later(6)));
        assert_eq!(counted(), 2, "a no is asked again six seconds on");

        fs::remove_file(&asked).expect("the count begun again");
        let yes = r#"echo asked >> "$1"; exit 0"#;
        let mut one_on = calling(&[shell.as_str(), "-c", yes, "call", record.as_str()]);
        assert!(one_on.here_by(|| began));
        assert!(one_on.here_by(|| later(6)));
        assert_eq!(counted(), 1, "a call on is taken as on for half a minute");
        assert!(one_on.here_by(|| later(31)));
        assert_eq!(counted(), 2, "and asked again past it");
    }

    // Round judge-20261204T173654299-000004: the seconds to a no's next
    // ask ran from when the ask began, so a call program that took that
    // long to say no was run again as soon as it answered, each run
    // holding the asking link's files.
    #[test]
    fn a_call_program_slow_to_say_no_is_asked_again_only_after_its_answer_has_held() {
        let dir = tempfile::tempdir().expect("a folder");
        let asked = dir.path().join("asked");
        let (shell, record) = (shell(), asked.display().to_string());
        let counted = || fs::read_to_string(&asked).map_or(0, |text| text.lines().count());
        let began = Instant::now();
        let later = |seconds| began + Duration::from_secs(seconds);
        let no = r#"echo asked >> "$1"; exit 1"#;
        let mut none_on = calling(&[shell.as_str(), "-c", no, "call", record.as_str()]);

        // A clock that reads six seconds on once the ask has begun, as
        // one would whose call program took six seconds to answer.
        let read = std::cell::Cell::new(false);
        let slow = || if read.replace(true) { later(6) } else { began };
        assert!(!none_on.here_by(slow));
        assert!(!none_on.here_by(|| later(10)));
        assert_eq!(counted(), 1, "its no holds four seconds after it came");
        assert!(!none_on.here_by(|| later(11)));
        assert_eq!(counted(), 2, "and is asked again five seconds after");
    }

    /// How long a test waits on what should come at once before it fails
    /// rather than hang.
    const GUARD: Duration = Duration::from_secs(30);

    /// A pipe made in `folder` for a call program to write to. Its name
    /// comes with whether the program has begun, set once it writes a
    /// line, and with all it wrote, sent once every hand that held the
    /// pipe open has let go: a process left running holds it, so nothing
    /// comes while one is.
    fn pipe_in(folder: &Path) -> (String, Arc<AtomicBool>, std::sync::mpsc::Receiver<String>) {
        let pipe = folder.join("pipe");
        let made = Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "the pipe is made");
        let began = Arc::new(AtomicBool::new(false));
        let (writing, written) = std::sync::mpsc::channel();
        let (reading, wrote) = (pipe.clone(), Arc::clone(&began));
        thread::spawn(move || {
            let mut pipe = BufReader::new(fs::File::open(reading).expect("the pipe opens"));
            let mut all = String::new();
            let _ = pipe.read_line(&mut all);
            wrote.store(true, Ordering::SeqCst);
            let _ = pipe.read_to_string(&mut all);
            let _ = writing.send(all);
        });
        (pipe.display().to_string(), began, written)
    }

    /// A call program that starts a long sleep holding the pipe named as
    /// its first word, says it began, then does `last`.
    fn leaving_a_sleep(pipe: &str, last: &str) -> Vec<String> {
        let script = format!("exec 3>\"$1\"; sleep 600 >&3 3>&- & echo began >&3; {last}");
        [shell().as_str(), "-c", script.as_str(), "call", pipe]
            .map(str::to_owned)
            .to_vec()
    }

    #[test]
    fn what_a_call_program_left_running_is_stopped_once_it_answers() {
        let dir = tempfile::tempdir().expect("a folder");
        let (pipe, _, written) = pipe_in(dir.path());
        let call = leaving_a_sleep(&pipe, "exit 1");
        assert!(!call_on(&call, |_| false), "its no is still its answer");
        assert_eq!(
            written.recv_timeout(GUARD).as_deref(),
            Ok("began\n"),
            "the sleep it left still holds the pipe"
        );
    }

    #[test]
    fn a_call_program_that_hangs_is_stopped_with_all_it_started_and_counts_as_a_call() {
        let dir = tempfile::tempdir().expect("a folder");
        let (pipe, began, written) = pipe_in(dir.path());
        let call = leaving_a_sleep(&pipe, "wait");
        // Given up on once it has begun, whatever time that took.
        assert!(
            call_on(&call, |_| began.load(Ordering::SeqCst)),
            "a program given up on counts as a call"
        );
        assert_eq!(
            written.recv_timeout(GUARD).as_deref(),
            Ok("began\n"),
            "the sleep it started still holds the pipe"
        );
    }

    #[test]
    fn a_pace_file_not_there_is_refused_by_its_name() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("pace.json");
        let refused = Settings::read(&file).expect_err("no file");
        assert_eq!(refused.kind(), io::ErrorKind::NotFound);
        assert!(
            refused.to_string().contains(&file.display().to_string()),
            "it names the file: {refused}"
        );
    }

    // Round judge-20261205T043740847-000048 (F2): a rate told again was
    // held by tests of a node alone, which could not tell a debt paid
    // at the new rate from one that time earning nothing had let go.
    #[test]
    fn a_debt_is_paid_at_a_rate_told_again_from_when_it_was_told() {
        // A thousand bytes at six a minute, then nine seconds that earn
        // nothing at it.
        let mut allowance = Allowance::new(6, at(0));
        assert_eq!(allowance.take(1000, at(0)), Duration::ZERO);
        allowance.repaced(6_000_000, at(9));
        // At a hundred thousand a second the thousand take ten
        // milliseconds from the telling, the nine seconds before it
        // earning nothing at this rate either.
        assert_eq!(allowance.take(1, at(9)), Duration::from_millis(10));
    }

    #[test]
    fn what_a_rate_held_is_not_kept_past_a_lower_one() {
        // Ten seconds hold the second's worth a rate may: a hundred
        // thousand bytes.
        let mut allowance = Allowance::new(6_000_000, at(0));
        allowance.repaced(6, at(10));
        // At six a minute a second earns less than a byte, so one is
        // held: two go, and the next waits out the one owed.
        assert_eq!(allowance.take(2, at(10)), Duration::ZERO);
        assert_eq!(allowance.take(1, at(10)), at(10));
    }

    /// A person who says they are there, or away, whenever asked.
    fn saying(here: bool) -> Box<dyn Presence> {
        Box::new(Told {
            here: Arc::new(AtomicBool::new(here)),
            asked: Arc::new(AtomicUsize::new(0)),
        })
    }

    // The same round (F3): nothing let the way before answer after a
    // pace was told again, so an answer taken then, which lets go of
    // all that is owed, failed nothing.
    #[test]
    fn an_ask_out_the_way_before_answers_nothing_once_a_pace_is_told_again() {
        use std::sync::mpsc;
        let (asked, asking) = mpsc::channel();
        let (answer, answering) = mpsc::channel();
        let presence = Slow {
            asked,
            answer: answering,
        };
        let rates = Rates {
            here: RATE,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(presence)));
        let first = thread::spawn({
            let pace = Arc::clone(&pace);
            move || pace.owed_at(RATE, at(0))
        });
        asking.recv().expect("the first link asks");
        let twice = Rates {
            here: 2 * RATE,
            away: None,
        };
        pace.retold_at(twice, saying(true), at(0));
        // The way before says the person is away, where nothing is
        // paced: taken, the minute's worth the first link sends would
        // be owed by nobody.
        answer
            .send(false)
            .expect("the first link waits on its answer");
        assert_eq!(first.join().expect("the first link"), Duration::ZERO);
        assert_eq!(
            pace.owed_unasked_at(1, at(0)),
            at(30),
            "what the first link sent is owed at the rate told, the person still there"
        );
    }

    #[test]
    fn a_pace_told_again_while_the_person_is_away_goes_by_its_rate_for_away() {
        let (pace, _, _) = told(false, Some(RATE));
        assert_eq!(pace.owed_at(RATE, at(0)), Duration::ZERO);
        let rates = Rates {
            here: 100 * RATE,
            away: Some(2 * RATE),
        };
        pace.retold_at(rates, saying(false), at(0));
        assert_eq!(
            pace.owed_unasked_at(1, at(0)),
            at(30),
            "the minute's worth sent while away is owed at the rate for away"
        );
    }

    #[test]
    fn a_pace_told_again_begins_afresh_where_nothing_was_paced() {
        let (pace, _, _) = told(false, None);
        assert_eq!(pace.owed_at(100 * RATE, at(0)), Duration::ZERO);
        let rates = Rates {
            here: RATE,
            away: Some(RATE),
        };
        pace.retold_at(rates, saying(false), at(5));
        assert_eq!(
            (
                pace.owed_unasked_at(RATE, at(5)),
                pace.owed_unasked_at(1, at(5))
            ),
            (Duration::ZERO, at(60)),
            "what went unpaced is owed by nobody, and what goes from here is counted"
        );
    }

    #[test]
    fn a_pace_told_again_lets_go_of_what_is_owed_where_nothing_is_paced_now() {
        let (pace, _, _) = told(false, Some(RATE));
        assert_eq!(pace.owed_at(RATE, at(0)), Duration::ZERO);
        assert_eq!(pace.owed_unasked_at(1, at(0)), at(60));
        let rates = Rates {
            here: RATE,
            away: None,
        };
        pace.retold_at(rates, saying(false), at(0));
        assert_eq!(pace.owed_unasked_at(1, at(0)), Duration::ZERO);
    }

    // Round judge-20261205T052054061-000054 (F1): the rates told were
    // tried only while the person stayed where they were, so a pace
    // that forgot them the next time the person came or went failed
    // nothing.
    #[test]
    fn a_pace_told_again_goes_by_the_rates_told_once_the_person_leaves() {
        let (pace, _, _) = told(true, Some(RATE));
        let here = Arc::new(AtomicBool::new(true));
        let person = Told {
            here: Arc::clone(&here),
            asked: Arc::new(AtomicUsize::new(0)),
        };
        let rates = Rates {
            here: RATE,
            away: Some(2 * RATE),
        };
        pace.retold_at(rates, Box::new(person), at(0));
        here.store(false, Ordering::SeqCst);
        assert_eq!(pace.owed_at(2 * RATE, at(0)), Duration::ZERO);
        assert_eq!(
            pace.owed_unasked_at(1, at(0)),
            at(60),
            "the minute's worth sent once they left is owed at the rate told for away"
        );
    }

    // The same round (F8): nothing asked through a pace just told
    // again, so one that went on what the way before answered, until
    // that answer was a second old, failed nothing.
    #[test]
    fn a_pace_told_again_asks_the_way_told_at_its_next_send() {
        let (pace, _, before) = told(true, None);
        assert_eq!(pace.owed_at(1, at(0)), Duration::ZERO);
        let after = Arc::new(AtomicUsize::new(0));
        let person = Told {
            here: Arc::new(AtomicBool::new(true)),
            asked: Arc::clone(&after),
        };
        let rates = Rates {
            here: RATE,
            away: None,
        };
        pace.retold_at(rates, Box::new(person), at(0));
        pace.owed_at(1, at(0));
        assert_eq!(
            (before.load(Ordering::SeqCst), after.load(Ordering::SeqCst)),
            (1, 1),
            "the way before was asked once, and the way told at the send after it"
        );
    }

    /// Writes `text` as the pace file `file`, with the mode `mode`.
    fn pace_file(file: &Path, text: &str, mode: u32) {
        use std::os::unix::fs::PermissionsExt as _;
        fs::write(file, text).expect("the pace file is written");
        fs::set_permissions(file, fs::Permissions::from_mode(mode)).expect("its mode set");
    }

    /// Says `file` was written `seconds` into 1970, which no clock's
    /// coarseness can make the time it was said to be before.
    fn written_at(file: &Path, seconds: u64) {
        fs::File::options()
            .write(true)
            .open(file)
            .and_then(|file| file.set_modified(UNIX_EPOCH + Duration::from_secs(seconds)))
            .expect("its time set");
    }

    /// Sets the mode of `file` to `mode` until the time the file last
    /// changed has moved, which a clock that ticks coarsely shows only
    /// a moment later.
    fn mode_changed(file: &Path, mode: u32) {
        use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
        let changed = |file: &Path| {
            let about = fs::metadata(file).expect("the file is there");
            (about.ctime(), about.ctime_nsec())
        };
        let before = changed(file);
        while changed(file) == before {
            thread::sleep(Duration::from_millis(1));
            fs::set_permissions(file, fs::Permissions::from_mode(mode)).expect("its mode set");
        }
    }

    // The reads these tests count are a read every two seconds, five
    // to the first wait and eighteen hundred to the longest: a beat
    // changed fails here by name, before every count below does.
    const _: () = assert!(
        READ_AGAIN_EVERY.as_secs() == 2 && SAID_AGAIN_AFTER == 5 && SAID_AGAIN_AT_MOST == 1800
    );

    /// The lines said on this thread that refuse a pace file.
    fn refusals() -> Vec<String> {
        crate::lines::said()
            .into_iter()
            .filter(|line| line.contains("can't be taken as this node's pace"))
            .collect()
    }

    /// Which of `reads` reads of its file running, counted from one,
    /// `followed` said a refusal at, `before` run ahead of each.
    fn refused_at(followed: &mut Followed, reads: u32, mut before: impl FnMut(u32)) -> Vec<u32> {
        let (pace, _, _) = told(true, None);
        (1..=reads)
            .filter(|read| {
                before(*read);
                let already = refusals().len();
                followed.read(&pace);
                refusals().len() > already
            })
            .collect()
    }

    /// A pace file others may write in a folder of its own, and it
    /// followed since settings of its rate were taken.
    fn others_may_write() -> (tempfile::TempDir, PathBuf, Followed) {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("pace.json");
        let settings = r#"{"bytesPerMinute": 6000}"#;
        pace_file(&file, settings, 0o644);
        let taken = Settings::read(&file).expect("settings");
        pace_file(&file, settings, 0o666);
        let followed = Followed::of(&file, taken);
        (dir, file, followed)
    }

    // Round judge-20261205T052054061-000054 (F3): the reads ended at
    // forty, long before the most a refusal waits came to bear, so a
    // wait doubled without end failed nothing.
    #[test]
    fn a_refused_pace_file_written_before_every_read_is_said_each_hour_at_the_least() {
        let (_dir, file, mut followed) = others_may_write();
        let said = refused_at(&mut followed, 6200, |read| {
            written_at(&file, u64::from(read));
        });
        assert_eq!(
            said.get(9..),
            Some(&[2557, 4357, 6157][..]),
            "once the wait has doubled to an hour's reads it stays there: {said:?}"
        );
    }

    // The same round (F2): the wait was let go as a file was taken, so
    // one refused and taken by turns was said at every turn for good.
    #[test]
    fn a_pace_file_refused_and_taken_by_turns_is_said_ever_less_often() {
        let (_dir, file, mut followed) = others_may_write();
        let said = refused_at(&mut followed, 60, |read| {
            let mode = if read % 3 == 0 { 0o644 } else { 0o666 };
            pace_file(&file, r#"{"bytesPerMinute": 6000}"#, mode);
        });
        assert_eq!(
            said,
            [2, 8, 20, 41],
            "a take between leaves the wait as it was: {:?}",
            crate::lines::said()
        );
    }

    // The same round (F7): the wait only ever doubled, so a file
    // written again long after it was last said waited as one written
    // over and over does. Round judge-20261205T055912355-000057 (F1,
    // F5): it then came down after twice the wait, which a file
    // written every dozen reads met each time, and no test read one
    // read short of where it comes down. Round
    // judge-20261205T063636939-000062 (F2): it then came down an hour's
    // reads after the one said, which a refusal said a read or two
    // late met, so it now comes down the wait and an hour after.
    #[test]
    fn a_refused_pace_file_waits_as_at_first_only_once_its_wait_and_an_hour_have_gone_unsaid() {
        let written_until_seven_and_at = |twice: [u32; 2], reads: u32| {
            let (_dir, file, mut followed) = others_may_write();
            refused_at(&mut followed, reads, |read| {
                if read <= 7 || twice.contains(&read) {
                    written_at(&file, u64::from(read));
                }
            })
        };
        assert_eq!(
            written_until_seven_and_at([1818, 1819], 1825),
            [2, 7, 1818, 1823],
            "1811 reads after the one said, its ten and an hour's and one, the wait is five again"
        );
        assert_eq!(
            written_until_seven_and_at([1817, 1818], 1840),
            [2, 7, 1817, 1837],
            "1810 reads after it, its wait and an hour and no more, the wait doubles as ever"
        );
    }

    // Round judge-20261205T063636939-000062 (F4): no test held a file
    // written in two spells of seven refusals, each as soon as its
    // wait allows, with the wait and an hour between: the most a
    // refusal can be said, seven in 2436 reads.
    #[test]
    fn a_refused_pace_file_left_alone_its_wait_and_an_hour_is_said_as_at_first() {
        let written_until_317_and_from = |from: u32, reads: u32| {
            let (_dir, file, mut followed) = others_may_write();
            refused_at(&mut followed, reads, |read| {
                if read <= 317 || read >= from {
                    written_at(&file, u64::from(read));
                }
            })
        };
        assert_eq!(
            written_until_317_and_from(2438, 2760),
            [
                2, 7, 17, 37, 77, 157, 317, 2438, 2443, 2453, 2473, 2513, 2593, 2753
            ],
            "2121 reads after the one said, its 320 and an hour's and one, it is said as at first"
        );
        assert_eq!(
            written_until_317_and_from(2437, 3080),
            [2, 7, 17, 37, 77, 157, 317, 2437, 3077],
            "2120 reads after it, the wait doubles as ever"
        );
    }

    // The same round (F2): a file refused and taken by turns is said a
    // read or two after its wait ends, a take or the first refusal
    // running saying nothing, which at an hour's wait read as an
    // hour left alone and put the wait back to five reads.
    #[test]
    fn a_pace_file_refused_and_taken_by_turns_keeps_an_hours_wait_once_it_has_one() {
        let (_dir, file, mut followed) = others_may_write();
        let said = refused_at(&mut followed, 8100, |read| {
            let mode = if read % 7 == 0 { 0o644 } else { 0o666 };
            pace_file(&file, r#"{"bytesPerMinute": 6000}"#, mode);
        });
        assert_eq!(
            said.get(9..),
            Some(&[2559, 4359, 6159, 7961][..]),
            "the one said two reads past an hour's wait leaves it an hour: {said:?}"
        );
    }

    // The same round (F1): a file that ended a refusal said and
    // changed the settings too said what they changed to and nothing
    // of the wait left, which stood all the same. And (F3) the one
    // wait a test named was taken a read after the refusal said, where
    // what is left is the wait less one whatever is taken off it.
    #[test]
    fn a_pace_file_taken_with_other_settings_says_what_wait_is_left_as_well() {
        let taken_at_the_48th = |text: &str| {
            let (_dir, file, mut followed) = others_may_write();
            refused_at(&mut followed, 48, |read| match read {
                ..=37 => written_at(&file, u64::from(read)),
                48 => pace_file(&file, text, 0o644),
                _ => {}
            });
            crate::lines::said().pop().expect("a line said")
        };
        // Forty reads were to follow the refusal said at the 37th, and
        // the take was the eleventh: 29 are left, two seconds each.
        let left = "in the next 58 seconds is said only once they have passed";
        let same = taken_at_the_48th(r#"{"bytesPerMinute": 6000}"#);
        assert!(
            same.ends_with(&format!("pace again; a refusal of it {left}")),
            "{same}"
        );
        let rate = taken_at_the_48th(r#"{"bytesPerMinute": 12000}"#);
        assert!(
            rate.contains("now go at most 12000 bytes")
                && rate.ends_with(&format!("; a refusal of the file {left}")),
            "{rate}"
        );
        let asked = taken_at_the_48th(r#"{"bytesPerMinute": 6000, "afterSeconds": 30}"#);
        assert!(
            asked.contains("still go at most 6000 bytes")
                && asked.ends_with(&format!("; a refusal of the file {left}")),
            "{asked}"
        );
    }

    // Round judge-20261205T071456092-000068 (F3): the wait left is
    // named by the first take after a refusal said and by none after
    // it, which the words didn't say and no test held.
    #[test]
    fn a_pace_file_taken_twice_names_the_wait_left_at_the_first_take_alone() {
        let (_dir, file, mut followed) = others_may_write();
        refused_at(&mut followed, 40, |read| match read {
            ..=37 => written_at(&file, u64::from(read)),
            38 => pace_file(&file, r#"{"bytesPerMinute": 6000}"#, 0o644),
            40 => pace_file(&file, r#"{"bytesPerMinute": 12000}"#, 0o644),
            _ => {}
        });
        let said = crate::lines::said();
        let [.., first, second] = said.as_slice() else {
            panic!("two takes said: {said:?}");
        };
        assert!(
            first.ends_with("in the next 78 seconds is said only once they have passed"),
            "{first}"
        );
        assert!(second.ends_with("still waits that long"), "{second}");
    }

    // The same round (F5): a take that changed the rate and the way
    // the person is asked after said the rate alone, so nothing said
    // a call program had changed where a rate moved with it.
    #[test]
    fn a_pace_file_taken_with_another_rate_says_where_the_person_is_asked_after_anew() {
        let taken = |text: &str| {
            let (_dir, file, mut followed) = others_may_write();
            let (pace, _, _) = told(true, None);
            pace_file(&file, text, 0o644);
            followed.read(&pace);
            crate::lines::said().pop().expect("a line said")
        };
        let both = taken(r#"{"bytesPerMinute": 12000, "call": ["true"]}"#);
        assert!(
            both.contains("now go at most 12000 bytes")
                && both.contains(", the person now asked after as "),
            "{both}"
        );
        let rate = taken(r#"{"bytesPerMinute": 12000}"#);
        assert!(
            rate.contains("now go at most 12000 bytes") && !rate.contains("asked after"),
            "{rate}"
        );
    }

    // The same round (F3): where the line saying a file is taken again
    // starts naming a wait was pinned by no test.
    #[test]
    fn a_pace_file_taken_again_names_the_wait_left_only_past_ten_seconds_of_it() {
        let taken_at = |take: u32| {
            let (_dir, file, mut followed) = others_may_write();
            refused_at(&mut followed, take, |read| {
                if read <= 7 {
                    written_at(&file, u64::from(read));
                } else if read == take {
                    pace_file(&file, r#"{"bytesPerMinute": 6000}"#, 0o644);
                }
            });
            crate::lines::said().pop().expect("a line said")
        };
        // Ten reads were to follow the refusal said at the seventh.
        let (six_left, five_left) = (taken_at(11), taken_at(12));
        assert!(
            six_left.ends_with(
                "pace again; a refusal of it in the next 12 seconds is said only once they \
                 have passed"
            ),
            "{six_left}"
        );
        assert!(
            five_left.ends_with("is taken as this node's pace again"),
            "{five_left}"
        );
    }

    // The same round (F1): a file written every dozen reads was said
    // at every writing for good, each found the file left alone for
    // twice the wait.
    #[test]
    fn a_refused_pace_file_written_every_dozen_reads_is_said_ever_less_often() {
        let (_dir, file, mut followed) = others_may_write();
        let said = refused_at(&mut followed, 200, |read| {
            if read % 12 == 0 {
                written_at(&file, u64::from(read));
            }
        });
        assert_eq!(
            said,
            [2, 12, 24, 44, 84, 164],
            "each waits twice the reads of the one before: {:?}",
            refusals()
        );
    }

    // The same round (F2): a take leaves the wait as it was, so a file
    // refused for something new just after one waits out what was left
    // unsaid, which nothing told whoever read that it was taken again.
    #[test]
    fn a_pace_file_refused_anew_just_after_a_take_waits_out_what_the_take_said_was_left() {
        let (_dir, file, mut followed) = others_may_write();
        let said = refused_at(&mut followed, 80, |read| match read {
            ..=37 => written_at(&file, u64::from(read)),
            38 => pace_file(&file, r#"{"bytesPerMinute": 6000}"#, 0o644),
            // Half written from here on, which no mode refused before.
            39 => pace_file(&file, r#"{"bytesPerMinute": 60"#, 0o644),
            _ => {}
        });
        assert_eq!(said, [2, 7, 17, 37, 77], "{:?}", crate::lines::said());
        let taken: Vec<String> = crate::lines::said()
            .into_iter()
            .filter(|line| line.contains("is taken as this node's pace again"))
            .collect();
        assert_eq!(taken.len(), 1, "{taken:?}");
        // Forty reads were to follow the refusal said at the 37th, and
        // the take was the first of them: 39 are left, two seconds each.
        assert!(
            taken[0].contains("a refusal of it in the next 78 seconds is said only once"),
            "{taken:?}"
        );
    }

    // The same round (F4): a folder where the file was is no plain
    // file too, and only the pipe had a test.
    #[test]
    fn a_pace_file_become_a_folder_is_refused_as_no_plain_file() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("pace.json");
        pace_file(&file, r#"{"bytesPerMinute": 6000}"#, 0o644);
        let mut followed = Followed::of(&file, Settings::read(&file).expect("settings"));
        fs::remove_file(&file).expect("the file is taken away");
        fs::create_dir(&file).expect("a folder in its place");
        assert_eq!(refused_at(&mut followed, 3, |_| {}), [2]);
        let refusals = refusals();
        // Round judge-20261205T071456092-000068 (F4): the reason came
        // last, after all a refusal says of the next start and of its
        // wait, where whoever reads it looks last.
        assert!(
            refusals[0].contains("can't be taken as this node's pace: it isn't a plain file; ")
                && refusals[0].ends_with("and a node would not start with it"),
            "{refusals:?}"
        );
        assert!(
            Settings::read(&file).is_err(),
            "a node starting takes no folder for its settings"
        );
    }

    // The same round (F3): no test read on after a file was taken
    // again, so that line said at every read from then on, or a count
    // of refused reads that a take never cleared, failed nothing.
    #[test]
    fn a_pace_file_taken_again_says_so_once_and_counts_refused_reads_afresh() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("pace.json");
        let whole = r#"{"bytesPerMinute": 6000}"#;
        pace_file(&file, whole, 0o644);
        let mut followed = Followed::of(&file, Settings::read(&file).expect("settings"));
        let (pace, _, _) = told(true, None);
        fs::remove_file(&file).expect("the file is taken away");
        followed.read(&pace);
        followed.read(&pace);
        pace_file(&file, whole, 0o644);
        for _ in 0..6 {
            followed.read(&pace);
        }
        // Half written, and the first read running to refuse it.
        pace_file(&file, r#"{"bytesPerMinute": 60"#, 0o644);
        followed.read(&pace);
        let said = crate::lines::said();
        assert_eq!(
            said.len(),
            2,
            "a refusal, and that the file is taken again, each once: {said:?}"
        );
        // Four of the five reads to follow the refusal were left: too
        // few to name.
        assert!(
            said[0].contains("can't be taken as this node's pace")
                && said[1].ends_with("is taken as this node's pace again"),
            "{said:?}"
        );
    }

    // The same round (F1, F8): every rule of when a refusal is said
    // but the first saying could go with nothing failing, tests of a
    // node leaving at the first line they wait for; and a file written
    // before every read was said every ten seconds for good.
    #[test]
    fn a_refused_pace_file_written_before_every_read_is_said_ever_less_often() {
        let (_dir, file, mut followed) = others_may_write();
        let said = refused_at(&mut followed, 40, |read| written_at(&file, u64::from(read)));
        assert_eq!(
            said,
            [2, 7, 17, 37],
            "at the second read, five reads on, and each time after twice as many: {:?}",
            refusals()
        );
        // Round judge-20261205T063636939-000062 (F6): a refusal said
        // nothing of how long the next would go unsaid, so whoever wrote
        // a file refused again was met with a silence nothing foretold.
        let waits: Vec<Option<String>> = refusals()
            .iter()
            .map(|line| {
                let (_, after) = line.split_once("; another refusal of it in the next ")?;
                let (seconds, rest) = after.split_once(' ')?;
                (rest == "seconds is said only once they have passed").then(|| seconds.to_owned())
            })
            .collect();
        let named = |seconds: &str| Some(seconds.to_owned());
        assert_eq!(
            waits,
            [None, named("20"), named("40"), named("80")],
            "each names the wait it begins where that is past ten seconds: {:?}",
            refusals()
        );
    }

    #[test]
    fn a_refused_pace_file_written_once_more_is_said_once_more() {
        let (_dir, file, mut followed) = others_may_write();
        let said = refused_at(&mut followed, 30, |read| {
            if read == 3 {
                written_at(&file, 3);
            }
        });
        assert_eq!(
            said,
            [2, 7],
            "once as it stood and once as written again, however often read: {:?}",
            refusals()
        );
    }

    // The same round (F9): a file was told by when it was written, so
    // a change of mode that left it refused, as one to 664 does, was
    // met with silence.
    #[test]
    fn a_refused_pace_file_whose_mode_alone_changed_is_said_again() {
        let (_dir, file, mut followed) = others_may_write();
        let said = refused_at(&mut followed, 12, |read| {
            if read == 3 {
                mode_changed(&file, 0o664);
            }
        });
        assert_eq!(said, [2, 7], "{:?}", refusals());
        // Our council on #973 (F36): the process tests now move a file
        // into place, so nothing else takes one put right where it lies.
        mode_changed(&file, 0o644);
        let (pace, _, _) = told(true, None);
        followed.read(&pace);
        let said = crate::lines::said().pop().expect("a line said");
        assert!(
            said.contains("is taken as this node's pace again"),
            "{said}"
        );
    }

    // The same round (F10): no test took the file away from under a
    // node, the one refusal with no file to tell it by.
    #[test]
    fn a_pace_file_taken_away_is_said_again_once_refused_for_something_else() {
        let dir = tempfile::tempdir().expect("a folder");
        let folder = dir.path().join("settings");
        fs::create_dir(&folder).expect("its folder");
        let file = folder.join("pace.json");
        pace_file(&file, r#"{"bytesPerMinute": 6000}"#, 0o644);
        let mut followed = Followed::of(&file, Settings::read(&file).expect("settings"));
        fs::remove_file(&file).expect("the file is taken away");
        let said = refused_at(&mut followed, 12, |read| {
            if read == 3 {
                // Its folder is now a file: no file there, for another
                // reason.
                fs::remove_dir(&folder).expect("the folder is taken away");
                fs::write(&folder, "").expect("a file in its place");
            }
        });
        assert_eq!(said, [2, 7], "{:?}", refusals());
        let refusals = refusals();
        // Round judge-20261205T071456092-000068 (F1): a file the node
        // couldn't read was said to be one no node would start with,
        // which isn't so where the fault is the node's own.
        assert!(
            refusals[0].ends_with(
                "shares keep the pace last read, and a node that couldn't read it would not start"
            ),
            "{refusals:?}"
        );
        let why = |line: &str| {
            let (_, after) = line.split_once("can't be taken as this node's pace: ")?;
            let (why, _) = after.split_once("; shares keep")?;
            Some(why.to_owned())
        };
        let (first, second) = (why(&refusals[0]), why(&refusals[1]));
        assert!(
            first.is_some() && second.is_some() && first != second,
            "each says its own reason: {refusals:?}"
        );
    }

    #[test]
    fn a_pace_file_put_back_is_taken_by_the_pace_its_links_hold() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("pace.json");
        // A byte a minute, which earns nothing in the minute this may
        // take, so what is owed is told to the millisecond: the take
        // below goes by the machine's clock, and at six a minute ten
        // seconds of it earned a byte (#954's judge, F57).
        pace_file(&file, r#"{"bytesPerMinute": 1}"#, 0o644);
        let taken = Settings::read(&file).expect("settings");
        let pace = Pace::new(taken.rates(), saying(true));
        let mut followed = Followed::of(&file, taken);
        fs::remove_file(&file).expect("the file is taken away");
        for _ in 0..3 {
            followed.read(&pace);
        }
        assert_eq!(refusals().len(), 1, "{:?}", crate::lines::said());
        // The pace stands as last read: a minute's one byte, then a
        // wait of a minute.
        assert_eq!(
            (
                pace.owed_unasked_at(1, at(0)),
                pace.owed_unasked_at(1, at(0))
            ),
            (Duration::ZERO, at(60))
        );

        pace_file(&file, r#"{"bytesPerMinute": 12000}"#, 0o644);
        followed.read(&pace);
        let said = crate::lines::said();
        assert!(
            said.last().is_some_and(|line| line.contains(
                "now go at most 12000 bytes a minute while the person is at the machine"
            )),
            "{said:?}"
        );
        // The two bytes owed are now paid at two hundred a second.
        assert_eq!(pace.owed_unasked_at(1, at(0)), Duration::from_millis(10));
    }

    // KP0L6A's read of #954 (9950c676): a node starting took a pace
    // file whoever owned it or might write it, though the file names
    // a program the node runs, and waited on a pipe for good.
    #[test]
    fn a_node_starting_takes_no_pace_file_another_may_write_and_waits_on_no_pipe() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("pace.json");
        let settings = r#"{"bytesPerMinute": 6000}"#;
        pace_file(&file, settings, 0o664);
        let refused = Settings::read(&file).expect_err("a file its group may write");
        assert!(
            refused.to_string().ends_with(
                "paces no share: its group or anyone may write it; write it anew and \
                     move it into place, as one put right where it lies can still be \
                     written by whoever has it open"
            ),
            "{refused}"
        );
        pace_file(&file, settings, 0o644);
        assert!(Settings::read(&file).is_ok(), "its owner's alone is taken");

        let pipe = dir.path().join("pipe");
        let made = Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "the pipe is made");
        let (reading, read) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let refused = Settings::read(&pipe)
                .map(drop)
                .map_err(|why| why.to_string());
            drop(reading.send(refused));
        });
        let refused = read.recv_timeout(GUARD).expect("a start waits on no pipe");
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.ends_with("paces no share: it isn't a plain file")),
            "{refused:?}"
        );
    }

    // Round judge-20261205T085658155-000002 (F58) on #954: a path that
    // came to name a large file was read whole every two seconds.
    #[test]
    fn a_pace_file_too_long_to_be_settings_is_refused_at_a_start_and_as_it_is_read_again() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("pace.json");
        let settings = r#"{"bytesPerMinute": 6000}"#;
        let padded = |bytes: usize| format!("{settings}{}", " ".repeat(bytes - settings.len()));
        pace_file(&file, &padded(64 * 1024), 0o644);
        let taken = Settings::read(&file).expect("settings of 64 KiB are taken");
        let mut followed = Followed::of(&file, taken);

        pace_file(&file, &padded(64 * 1024 + 1), 0o644);
        let refused = Settings::read(&file).expect_err("a byte past 64 KiB");
        assert!(
            refused
                .to_string()
                .ends_with("paces no share: it holds more than 65536 bytes"),
            "{refused}"
        );
        assert_eq!(refused_at(&mut followed, 3, |_| {}), [2]);
        let refusals = refusals();
        assert!(
            refusals[0]
                .contains("can't be taken as this node's pace: it holds more than 65536 bytes; ")
                && refusals[0].ends_with("and a node would not start with it"),
            "{refusals:?}"
        );
    }

    // The same round (F52 to F54): every take told the pace anew, so
    // a file whose rate alone moved had the person asked after afresh
    // at each, and one moving every read never learned where they
    // were; which settings ask after the person another way was held
    // for `call` alone, and a read of the file unchanged by nothing.
    #[test]
    fn a_pace_file_taken_asks_after_the_person_anew_only_where_it_changed_how() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("pace.json");
        let settings = |rate: u64, changed: Option<(&str, serde_json::Value)>| {
            let mut all = serde_json::json!({
                "bytesPerMinute": rate,
                "afterSeconds": 600,
                "mark": dir.path().join("mark"),
                "seen": dir.path().join("seen"),
                "call": [],
            });
            if let Some((key, value)) = changed {
                all[key] = value;
            }
            all.to_string()
        };
        // The file followed since its settings were taken, and a pace
        // that has asked once after a person the test counts.
        let followed_since_asked = || {
            pace_file(&file, &settings(RATE, None), 0o644);
            let followed = Followed::of(&file, Settings::read(&file).expect("settings"));
            let (pace, _, asked) = told(true, None);
            assert_eq!(pace.owed_at(1, at(0)), Duration::ZERO);
            (followed, pace, asked)
        };
        let times = |asked: &AtomicUsize| asked.load(Ordering::SeqCst);

        let (mut followed, pace, asked) = followed_since_asked();
        followed.read(&pace);
        pace.owed_at(1, at(2));
        assert_eq!(
            (times(&asked), crate::lines::said().len()),
            (2, 0),
            "a file read again unchanged leaves the pace asking as it did, and says nothing"
        );

        pace_file(&file, &settings(2 * RATE, None), 0o644);
        followed.read(&pace);
        let said = crate::lines::said().pop().expect("a line said");
        assert!(
            said.contains("now go at most 12000 bytes") && !said.contains("asked after"),
            "{said}"
        );
        pace.owed_at(1, at(2));
        assert_eq!(
            times(&asked),
            2,
            "a rate changed alone leaves when the person was last asked after"
        );
        pace.owed_at(1, at(4));
        assert_eq!(times(&asked), 3, "and asks after them the way it did");

        let elsewhere = |name: &str| serde_json::json!(dir.path().join(name));
        for (key, value) in [
            ("afterSeconds", serde_json::json!(60)),
            ("mark", elsewhere("another mark")),
            // Our council on #973 (F34): paths were held alike by their
            // parts, so a mark named with a slash after it, which is a
            // folder's name and no file's, changed nothing.
            ("mark", elsewhere("mark/")),
            ("seen", elsewhere("another record")),
            ("call", serde_json::json!(["true"])),
        ] {
            for (rate, words) in [
                (RATE, "still go at most 6000 bytes"),
                (2 * RATE, "now go at most 12000 bytes"),
            ] {
                let (mut followed, pace, asked) = followed_since_asked();
                pace_file(&file, &settings(rate, Some((key, value.clone()))), 0o644);
                followed.read(&pace);
                let said = crate::lines::said().pop().expect("a line said");
                assert!(
                    said.contains(words) && said.contains(", the person now asked after as "),
                    "{key} changed at {rate}: {said}"
                );
                pace.owed_at(1, at(10));
                assert_eq!(
                    times(&asked),
                    1,
                    "{key} changed at {rate} asks after the person the way now told"
                );
            }
        }
    }

    // The same round (F56): the line refusing a file others may write
    // named its mode, which invites setting the mode where the file
    // lies, and said a start may take it, which invites a restart.
    #[test]
    fn a_pace_file_others_may_write_is_said_to_be_one_to_write_anew_and_move_into_place() {
        let (_dir, _file, mut followed) = others_may_write();
        assert_eq!(refused_at(&mut followed, 3, |_| {}), [2]);
        let refusals = refusals();
        assert!(
            refusals[0].contains(
                "can't be taken as this node's pace: its group or anyone may write it; shares \
                 keep the pace last read, and a node would not start with it; write it anew \
                 and move it into place, as one put right where it lies can still be written \
                 by whoever has it open"
            ),
            "{refusals:?}"
        );
    }

    // A leftover of #938's rounds: a bout of faults that are the
    // node's own, as being out of open files is, was counted as the
    // file refused, so it doubled how long a refusal of the file then
    // went unsaid, and was said to be the file's.
    #[test]
    fn a_bout_of_the_nodes_own_faults_is_said_apart_and_leaves_a_refusals_wait_as_it_was() {
        use crate::link::discovery::Untaken;
        let (_dir, file, mut followed) = others_may_write();
        let (pace, _, _) = told(true, None);
        let out_of_files = || {
            let fault = rustix::io::Errno::MFILE.raw_os_error();
            Err(Untaken::Unread(io::Error::from_raw_os_error(fault)))
        };
        // Refused at the second read, five reads to its next.
        followed.read(&pace);
        followed.read(&pace);
        for _ in 3..=8 {
            followed.heard(out_of_files(), &pace);
        }
        written_at(&file, 9);
        followed.read(&pace);
        let said = crate::lines::said();
        let [refused, fault, again] = said.as_slice() else {
            panic!("a refusal, the fault once, and a refusal: {said:?}");
        };
        assert!(
            refused.contains("can't be taken as this node's pace: its group or anyone may write"),
            "{refused}"
        );
        assert!(
            fault.contains("couldn't be read as this node's pace: ")
                && fault.contains("(os error ")
                && fault.ends_with(
                    "shares keep the pace last read, and a node that couldn't read it \
                     would not start"
                ),
            "{fault}"
        );
        // Seven reads after the refusal said, past its five, and the
        // next waits twice that: ten reads, not the faults' as well.
        assert!(
            again.contains("can't be taken as this node's pace: its group or anyone may write")
                && again.contains("another refusal of it in the next 20 seconds"),
            "{again}"
        );
    }

    // Our council on #973 (F27): the test of a rate changed alone had
    // no ask out, so the half of the change made for a file whose rate
    // moves at every read, that an ask already out still answers, could
    // go and nothing failed.
    #[test]
    fn a_pace_file_whose_rate_alone_changed_leaves_an_ask_that_is_out_to_answer() {
        use std::sync::mpsc;
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("pace.json");
        pace_file(&file, r#"{"bytesPerMinute": 6000}"#, 0o644);
        let mut followed = Followed::of(&file, Settings::read(&file).expect("settings"));
        let (asked, asking) = mpsc::channel();
        let (answer, answering) = mpsc::channel();
        let presence = Slow {
            asked,
            answer: answering,
        };
        let rates = Rates {
            here: RATE,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(presence)));
        let first = thread::spawn({
            let pace = Arc::clone(&pace);
            move || pace.owed_at(RATE, at(0))
        });
        asking.recv().expect("the first link asks");

        pace_file(&file, r#"{"bytesPerMinute": 12000}"#, 0o644);
        followed.read(&pace);
        // The ask says the person is away, where nothing is paced: left
        // to answer, nothing the first link sent is owed by the next.
        answer
            .send(false)
            .expect("the first link waits on its answer");
        assert_eq!(first.join().expect("the first link"), Duration::ZERO);
        assert_eq!(
            pace.owed_unasked_at(RATE, at(0)),
            Duration::ZERO,
            "the ask out as the rate changed answered, and the person is away"
        );
    }

    /// A read this process couldn't make for the fault `errno` names,
    /// or for want of memory told by its kind alone where it names none.
    fn unread(errno: Option<rustix::io::Errno>) -> Result<String, crate::link::discovery::Untaken> {
        let error = errno.map_or_else(
            || io::Error::from(io::ErrorKind::OutOfMemory),
            |errno| io::Error::from_raw_os_error(errno.raw_os_error()),
        );
        Err(crate::link::discovery::Untaken::Unread(error))
    }

    /// How many lines said on this thread tell of a fault of the
    /// node's own.
    fn faults_said() -> usize {
        crate::lines::said()
            .iter()
            .filter(|line| line.contains("couldn't be read as this node's pace: "))
            .count()
    }

    // The same round (F28, F33): only one fault of the node's own was
    // ever given, so the others could go from the rule, or a file gone
    // or kept from this user join it, and nothing failed; and a read
    // that can't grow what it reads into says so by its kind, with no
    // number the rule knew.
    #[test]
    fn only_what_the_node_itself_is_out_of_is_said_as_its_own_fault() {
        use rustix::io::Errno;
        for (errno, own) in [
            (Some(Errno::MFILE), true),
            (Some(Errno::NFILE), true),
            (Some(Errno::NOMEM), true),
            (None, true),
            (Some(Errno::NOENT), false),
            (Some(Errno::ACCESS), false),
            (Some(Errno::IO), false),
        ] {
            let (_dir, _file, mut followed) = others_may_write();
            let (pace, _, _) = told(true, None);
            let (faults, refused) = (faults_said(), refusals().len());
            followed.heard(unread(errno), &pace);
            followed.heard(unread(errno), &pace);
            assert_eq!(
                (faults_said() - faults, refusals().len() - refused),
                if own { (1, 0) } else { (0, 1) },
                "{errno:?}: {:?}",
                crate::lines::said()
            );
        }
    }

    // The same round (F28, F31): a bout of the node's own faults was
    // said once however long it ran, so a pace changed an hour into one
    // went unread behind a line from the bout's start, and nothing said
    // a bout was over, nor held how soon the next is said.
    #[test]
    fn a_long_bout_of_the_nodes_own_faults_is_said_ever_less_often_and_its_end_once() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("pace.json");
        pace_file(&file, r#"{"bytesPerMinute": 6000}"#, 0o644);
        let mut followed = Followed::of(&file, Settings::read(&file).expect("settings"));
        let (pace, _, _) = told(true, None);
        let bout = |followed: &mut Followed, reads: u32| -> Vec<u32> {
            (1..=reads)
                .filter(|_| {
                    let already = faults_said();
                    followed.heard(unread(Some(rustix::io::Errno::MFILE)), &pace);
                    faults_said() > already
                })
                .collect()
        };
        assert_eq!(
            bout(&mut followed, 40),
            [2, 7, 17, 37],
            "each said twice as many reads after the one before"
        );

        // Three reads after the last said, whose wait is forty.
        followed.read(&pace);
        let said = crate::lines::said();
        let ended = said.last().expect("a line said");
        assert!(
            ended.contains("is read as this node's pace again")
                && ended.contains("in the next 72 seconds"),
            "{ended}"
        );
        followed.read(&pace);
        assert_eq!(crate::lines::said().len(), said.len(), "said once");

        // The next bout is said only once the wait of the last is out:
        // five reads of it are gone, so at the thirty-fifth.
        assert_eq!(bout(&mut followed, 40), [35]);
    }

    // A file written in place may be read half written.
    #[test]
    fn a_pace_file_one_read_alone_refuses_says_nothing_of_it() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("pace.json");
        pace_file(&file, r#"{"bytesPerMinute": 6000}"#, 0o644);
        let mut followed = Followed::of(&file, Settings::read(&file).expect("settings"));
        let (pace, _, _) = told(true, None);
        pace_file(&file, r#"{"bytesPerMinute": 12"#, 0o644);
        followed.read(&pace);
        pace_file(&file, r#"{"bytesPerMinute": 12000}"#, 0o644);
        followed.read(&pace);
        let said = crate::lines::said();
        assert_eq!(
            said.len(),
            1,
            "only the pace it changed to is said: {said:?}"
        );
        assert!(said[0].contains("now go at most 12000 bytes"), "{said:?}");
    }
}
