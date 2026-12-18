//! The journal's followers heard a beat at a time, asleep between beats.
//!
//! journald marks a journal file changed a few times a second, whoever's
//! line it took, and each mark wakes every journalctl following that
//! file, whatever it asked for, to find nothing of its own. On 18
//! December health's nine cost 18 CPU seconds an hour between them on a
//! laptop at rest, each waking 2.3 times a second over a journal taking
//! 6.6 lines a second, 5 of them warnings in ten minutes; the two that
//! had found no line yet sought theirs again at every wake, and cost
//! five times the others. One held stopped and let run a fifth of a second
//! each half minute cost nothing a tick could count, and said every line.
//!
//! So the followers are stopped, by the signal a terminal's suspend
//! sends, and each beat lets them run until they've said what was written
//! since the last. A beat's lines are sent on in the order journald wrote
//! them, as the day's replay is (`replay.rs`), since each follower says
//! its own all at once. The day is written each half minute and a beat
//! comes each half minute, so a line is in the day's file within a minute
//! of being written. As health ends, the followers are asked to end,
//! which has each say what it held (`Children::end`), and the run hears
//! them out before it writes the day (`Children::heard_out`).
//!
//! A health killed outright, which ends nothing, leaves its followers
//! stopped: a service manager ends them with its unit, but those of a
//! `health follow` run by hand stay, asleep, until they're killed.

use std::io;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use super::Hears;
use super::children::Children;
use crate::replay;

/// How the beat is paced.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pace {
    /// How long the followers are held between beats.
    pub(super) every: Duration,
    /// How long no follower says a line before a beat's lines are taken
    /// as all said: one let run says what it held within milliseconds,
    /// and a line it says later, as on a machine too busy to run it,
    /// only waits for the next beat, heard after lines written since.
    pub(super) quiet: Duration,
    /// How long a beat lets the followers run at most, under a journal
    /// whose lines never pause.
    pub(super) at_most: Duration,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            every: Duration::from_secs(30),
            quiet: Duration::from_millis(250),
            at_most: Duration::from_secs(2),
        }
    }
}

/// What a follower says: which it is, and its line or its end.
type Said = (usize, Option<String>);

/// The beat the followers are heard at, which ends once every `Voice` of
/// it, and this, is dropped.
pub(super) struct Beat {
    said: Sender<Said>,
}

/// Where one follower says its lines, for the beat to send on.
pub(super) struct Voice {
    of: usize,
    said: Sender<Said>,
}

impl Hears for Voice {
    fn hear(&self, said: Option<String>) -> bool {
        self.said.send((self.of, said)).is_ok()
    }
}

impl Beat {
    /// Start the beat that holds `children`, at the pace they keep, what
    /// the followers say sent on to `lines`.
    ///
    /// # Errors
    ///
    /// When its thread can't start.
    pub(super) fn start(lines: Sender<Option<String>>, children: &Children) -> io::Result<Self> {
        let (said, heard) = mpsc::channel();
        let held = children.clone();
        let pace = children.pace();
        let beat = thread::Builder::new().spawn(move || keep(&heard, &lines, &held, pace))?;
        children.keep(beat);
        Ok(Self { said })
    }

    /// Where the follower numbered `of` says its lines.
    pub(super) fn voice(&self, of: usize) -> Voice {
        Voice {
            of,
            said: self.said.clone(),
        }
    }
}

/// Keep the beat until every follower has ended or nothing hears `lines`.
/// The followers run on from their start until the first beat, a pace
/// after it. A line said between beats, by a follower started since the
/// last or as the followers end, opens a hearing of its own, so it's
/// sent on in order with what's said beside it.
fn keep(heard: &Receiver<Said>, lines: &Sender<Option<String>>, children: &Children, pace: Pace) {
    let mut next = Instant::now() + pace.every;
    loop {
        let mut hearing = Hearing::default();
        let let_run = match heard.recv_timeout(next.saturating_duration_since(Instant::now())) {
            Ok(said) => {
                hearing.take(said);
                false
            }
            Err(RecvTimeoutError::Timeout) => {
                children.release();
                true
            }
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let ended = hearing.fill(heard, pace);
        if let_run {
            children.hold();
            next = Instant::now() + pace.every;
        }
        if !hearing.send(lines) || ended {
            return;
        }
    }
}

/// What the followers said in one hearing: each one's lines, in the order
/// it said them, and how many of them ended.
#[derive(Default)]
struct Hearing {
    lines: Vec<Vec<String>>,
    ends: usize,
}

impl Hearing {
    fn take(&mut self, (of, said): Said) {
        match said {
            Some(line) => {
                if self.lines.len() <= of {
                    self.lines.resize_with(of + 1, Vec::new);
                }
                self.lines[of].push(line);
            }
            None => self.ends += 1,
        }
    }

    /// Take what's said until nothing is for `pace.quiet`, or for
    /// `pace.at_most`: whether every follower has ended.
    fn fill(&mut self, heard: &Receiver<Said>, pace: Pace) -> bool {
        let by = Instant::now() + pace.at_most;
        loop {
            let left = by.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            match heard.recv_timeout(pace.quiet.min(left)) {
                Ok(said) => self.take(said),
                Err(RecvTimeoutError::Timeout) => return false,
                Err(RecvTimeoutError::Disconnected) => return true,
            }
        }
    }

    /// Send the lines on in the order journald wrote them, then the ends:
    /// whether `lines` still hears.
    fn send(self, lines: &Sender<Option<String>>) -> bool {
        let mut heard = true;
        let each = self.lines.into_iter().map(Vec::into_iter).collect();
        replay::merged(each, None, |line| {
            heard = lines.send(Some(line)).is_ok();
            heard
        });
        heard && (0..self.ends).all(|_| lines.send(None).is_ok())
    }
}
