//! How fast a copy goes up, with Joel at the machine and away from it.
//!
//! A run sends whatever has settled since the last, and after a busy day
//! that is hundreds of megabytes: on 3 December one run sent 254 MB in ten
//! minutes, up to 39 MB a minute, over a home line a call shares. So while
//! he is at the machine a copy goes up at `bytesPerMinute` at most.
//!
//! While he is away it goes up at `awayBytesPerMinute` at most: the line
//! is still shared then, by the links his agents work over and by
//! everything else at home, and on 5 December a run with him away sent
//! 93 MB of sealed logs, up to 43 MB a minute. Sealed logs aren't urgent,
//! and the line is.
//!
//! Each rate stands alone: without one, a copy goes as fast as the line
//! takes it while that rate would hold, and the other still holds in its
//! turn. Nothing keeps his rate under the away rate. Where it is above,
//! every answer below that keeps the line his sends faster than the away
//! rate with him away from this machine, which the module warns of.
//!
//! He is at the machine while swayidle-away's mark is there, which it
//! keeps for two minutes after a key or a touch; while rhythm's last
//! minute of him there is within `afterSeconds`; and while a call is on,
//! as the call program says by exiting 0. A call program that won't start,
//! answers anything else or doesn't answer within `CALL_ANSWERS_WITHIN`
//! counts as a call, so a probe that can't tell keeps the line his.
//!
//! The call program is the one child the backup starts but age's plugins,
//! and it is asked only while a copy goes up, never while one is sealed,
//! so sealing's reaping of every child (seal.rs) never takes it unasked.
//!
//! The pacer asks whether he's there at most once a `ASKED_EVERY`, and the
//! call program at most once a `CALL_ASKED_EVERY`, since running a program
//! for each read would cost more than the answer is worth. Time and the
//! answer reach it through `Clock` and `Presence`, so its tests drive both
//! and judge bytes against the time they gave it, never the wall clock's.

use std::cmp::min;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How often the pacer asks whether Joel is at the machine.
pub const ASKED_EVERY: Duration = Duration::from_secs(1);

/// How long the pacer waits for its allowance to grow before it looks
/// again, which is also how much it may send at once: a second's worth.
pub const STEP: Duration = Duration::from_secs(1);

/// How often the call program is asked while nothing cheaper says he's
/// there.
const CALL_ASKED_EVERY: Duration = Duration::from_secs(30);

/// How long the call program may take before it counts as a call and is
/// stopped.
const CALL_ANSWERS_WITHIN: Duration = Duration::from_secs(10);

/// How often a call program still running is looked at.
const CALL_LOOKED_AT_EVERY: Duration = Duration::from_millis(50);

/// What the pacer measures time by.
pub trait Clock {
    /// How long since the clock began.
    fn now(&self) -> Duration;
    /// Let `wait` go by.
    fn sleep(&mut self, wait: Duration);
}

/// Whether Joel is at the machine now.
pub trait Presence {
    fn here(&mut self) -> bool;
}

/// The machine's own clock.
pub struct Wall(Instant);

impl Wall {
    /// A clock beginning now.
    #[must_use]
    pub fn started() -> Wall {
        Wall(Instant::now())
    }
}

impl Clock for Wall {
    fn now(&self) -> Duration {
        self.0.elapsed()
    }

    fn sleep(&mut self, wait: Duration) {
        thread::sleep(wait);
    }
}

/// How a run says how long its copies waited on the pace: in seconds
/// under two minutes, since every paced copy waits a second for its first
/// step and a run that sent two small logs didn't wait a minute, and in
/// whole minutes from there.
#[must_use]
pub fn waited(held: Duration) -> String {
    match held.as_secs() {
        1 => "1 second".to_owned(),
        seconds @ ..120 => format!("{seconds} seconds"),
        seconds => format!("{} minutes", seconds / 60),
    }
}

/// How the settings say a copy is paced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pace {
    /// The most a copy sends in a minute while Joel is at the machine, or
    /// `None` for as fast as the line takes it.
    pub per_minute: Option<u64>,
    /// The most it sends in a minute while he's away, or `None` for as
    /// fast as the line takes it.
    pub away_per_minute: Option<u64>,
    /// swayidle-away's mark of someone at the machine.
    pub mark: Option<PathBuf>,
    /// rhythm's minutes he was at the machine, the last line the latest,
    /// in seconds since 1970.
    pub seen: Option<PathBuf>,
    /// How long after rhythm last saw him he still counts as there.
    pub after: Duration,
    /// A program and its arguments, exiting 0 while a call is on and 1
    /// without one. Empty asks about no call.
    pub call: Vec<String>,
}

impl Pace {
    /// Whether Joel is at the machine, as these settings tell.
    #[must_use]
    pub fn presence(&self) -> AtTheMachine {
        AtTheMachine {
            pace: self.clone(),
            call_asked: None,
            call_on: false,
        }
    }
}

/// Joel at the machine, by the mark, rhythm's minutes and the calls.
pub struct AtTheMachine {
    pace: Pace,
    call_asked: Option<Instant>,
    call_on: bool,
}

impl Presence for AtTheMachine {
    fn here(&mut self) -> bool {
        if self.pace.mark.as_ref().is_some_and(|mark| mark.exists()) || self.seen_lately() {
            return true;
        }
        if self.pace.call.is_empty() {
            return false;
        }
        if self
            .call_asked
            .is_none_or(|asked| asked.elapsed() >= CALL_ASKED_EVERY)
        {
            self.call_on = call_on(&self.pace.call);
            self.call_asked = Some(Instant::now());
        }
        self.call_on
    }
}

impl AtTheMachine {
    /// Whether rhythm's last minute of him there is within `after`.
    fn seen_lately(&self) -> bool {
        let Some(last) = self
            .pace
            .seen
            .as_ref()
            // rhythm's minutes unread, gone or not kept on this machine,
            // say nothing of him, and the mark and the calls still do.
            .and_then(|seen| fs::read_to_string(seen).ok())
            .and_then(|text| {
                text.lines()
                    .last()
                    .and_then(|line| line.trim().parse().ok())
            })
        else {
            return false;
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        now.saturating_sub(last) <= self.pace.after.as_secs()
    }
}

/// Whether the call program says a call is on: anything but a plain no
/// counts as one.
fn call_on(call: &[String]) -> bool {
    let Some((program, arguments)) = call.split_first() else {
        return false;
    };
    let Ok(mut child) = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return true;
    };
    let asked = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.code() != Some(1),
            Ok(None) if asked.elapsed() < CALL_ANSWERS_WITHIN => {
                thread::sleep(CALL_LOOKED_AT_EVERY);
            }
            _ => {
                // A call program that hangs is stopped and counts as a call;
                // one already gone by the kill has nothing left to stop.
                let _ = child.kill();
                let _ = child.wait();
                return true;
            }
        }
    }
}

/// A reader that hands out what `inner` holds no faster than `per_minute`
/// while `presence` says Joel is at the machine, and while not, no faster
/// than its away rate; without either rate, at once while it would hold.
pub struct Paced<R, P, C> {
    inner: R,
    presence: P,
    clock: C,
    per_minute: Option<u64>,
    away_per_minute: Option<u64>,
    allowed: u64,
    filled_at: Duration,
    asked_at: Option<Duration>,
    here: bool,
    held: Duration,
}

impl<R: Read, P: Presence, C: Clock> Paced<R, P, C> {
    /// `inner`, paced to `per_minute` while `presence` says he's there
    /// and to `away_per_minute` while he's away, and not at all for
    /// `None`. A rate of nothing is no rate, since a copy held to it
    /// would never end.
    #[must_use]
    pub fn new(
        inner: R,
        presence: P,
        clock: C,
        per_minute: Option<u64>,
        away_per_minute: Option<u64>,
    ) -> Self {
        let filled_at = clock.now();
        Paced {
            inner,
            presence,
            clock,
            per_minute: per_minute.filter(|rate| *rate > 0),
            away_per_minute: away_per_minute.filter(|rate| *rate > 0),
            allowed: 0,
            filled_at,
            asked_at: None,
            here: false,
            held: Duration::ZERO,
        }
    }

    /// How long the copy has waited on its pace, so a run can say what
    /// leaving the line to others cost it.
    #[must_use]
    pub fn held(&self) -> Duration {
        self.held
    }

    /// The rate a copy goes at now, or `None` for as fast as the line
    /// takes it.
    fn rate(&self) -> Option<u64> {
        if self.here {
            self.per_minute
        } else {
            self.away_per_minute
        }
    }

    /// Grow the allowance by what the time since it last grew earned at
    /// `per_minute`, and hold it to a step's worth of that rate, at least
    /// a byte. Holding it on every look, not only when it grows, keeps a
    /// step earned at the away rate from being spent at his.
    fn fill(&mut self, now: Duration, per_minute: u64) {
        let step = u128::from(per_minute) * STEP.as_millis() / 60_000;
        let most = u64::try_from(step).unwrap_or(u64::MAX).max(1);
        let earned =
            u128::from(per_minute) * now.saturating_sub(self.filled_at).as_millis() / 60_000;
        if earned > 0 {
            let earned = u64::try_from(earned).unwrap_or(u64::MAX);
            self.allowed = self.allowed.saturating_add(earned);
            self.filled_at = now;
        }
        self.allowed = min(self.allowed, most);
    }
}

impl<R: Read, P: Presence, C: Clock> Read for Paced<R, P, C> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            let now = self.clock.now();
            if self
                .asked_at
                .is_none_or(|asked| now.saturating_sub(asked) >= ASKED_EVERY)
            {
                self.here = self.presence.here();
                self.asked_at = Some(now);
            }
            let Some(per_minute) = self.rate() else {
                self.filled_at = now;
                return self.inner.read(buf);
            };
            self.fill(now, per_minute);
            if self.allowed > 0 {
                let most = usize::try_from(self.allowed)
                    .map_or(buf.len(), |allowed| min(allowed, buf.len()));
                let read = self.inner.read(&mut buf[..most])?;
                self.allowed = self
                    .allowed
                    .saturating_sub(u64::try_from(read).unwrap_or(u64::MAX));
                return Ok(read);
            }
            self.clock.sleep(STEP);
            self.held = self.held.saturating_add(STEP);
        }
    }
}
