//! A holder's wait for its parked program to be woken: until
//! something wakes it, or, where its pi host was gone, until the pause
//! before its holder tries it again by itself is up. What ended the
//! wait is said on the holder's log, since its hold's files are
//! written again at the next park and nothing else says it after.
//!
//! A wait under its node's claim ends at none of those: while a mark
//! that holds stands on the hold ([`super::claimed`]), what comes is
//! kept and the wait goes on, and it ends on what came once the mark
//! goes.

use std::fs;
use std::path::Path;
use std::time::Duration;

use tokio::sync::{mpsc, watch};

use super::super::steering::{Heard, Steers, Watching};
use super::claimed::Honoured;
use super::record::Record;
use super::{Files, Shown, Terminal, WAKE_LOOK};

/// What woke a parked program.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Woke {
    /// A key typed in a joined window, which starts it now.
    Key,
    /// Its wake file, or a steer landing in an inbox it named: a word
    /// sent to it, which waits its turn where its node gives turns.
    Word,
}

/// Waits as [`Wait::woken`] does for the program of the hold `record`
/// and `shown` are of, looking each [`WAKE_LOOK`], or until `after`
/// has passed, if given: a program whose pi host is gone tries again
/// by itself, as the host may be back. What woke it, or nothing where
/// it tries again by itself, which is no resume; either is said on
/// the hold's log as the wait ends, in one line.
pub(super) async fn woken_within(
    record: &Record,
    shown: &Shown,
    parked: watch::Receiver<bool>,
    terminal: &Terminal,
    files: &Files,
    after: Option<Duration>,
) -> Option<Woke> {
    let wait = Wait {
        record,
        shown,
        terminal,
        waking: &files.waking,
        steering: &files.steering,
        look: WAKE_LOOK,
    };
    let woke = wait.woken(parked, after).await;
    said!("hold {}'s parked program {}", shown.id, said_of(woke));
    woke
}

/// What the log says of a parked program that is to start again, by
/// what `woke` it. A holder is handed one name for its wake file and
/// a steer, so the line says neither which of the two it was nor who
/// wrote the file, which is taken away unread.
fn said_of(woke: Option<Woke>) -> &'static str {
    match woke {
        Some(Woke::Key) => "is woken by a key or a focus in a joined window",
        Some(Woke::Word) => {
            "is woken by its wake file or a steer: the file appeared beside its record, \
             or a steer that wakes it landed in an inbox it named"
        }
        None => {
            "starts again with nothing having woken it: its pi host was gone, \
             and its holder tries it again by itself"
        }
    }
}

/// A holder's wait for its parked program to be woken.
pub(super) struct Wait<'a> {
    /// The hold's record, where a claim on it is answered.
    pub(super) record: &'a Record,
    /// What its windows are shown, and told of a wake kept.
    pub(super) shown: &'a Shown,
    /// The program's terminal, which says whether a key was typed.
    pub(super) terminal: &'a Terminal,
    /// The file that wakes the program as it appears.
    pub(super) waking: &'a Path,
    /// Where the program may have said which steers wake it.
    pub(super) steering: &'a Path,
    /// How often the wait looks for the wake file and for a claim's
    /// mark, which it hears of sooner where the system gives a watch.
    pub(super) look: Duration,
}

/// What has come to wake a parked program since its wait began.
#[derive(Default)]
struct Came {
    /// A key typed, or a focus, in a joined window.
    key: bool,
    /// Its wake file, or a steer that wakes it.
    word: bool,
    /// The end of the pause before its holder tries it by itself.
    pause: bool,
}

impl Came {
    /// Takes in whether a word has come by `now`, answering whether
    /// it is the first.
    fn worded(&mut self, now: bool) -> bool {
        let first = now && !self.word;
        self.word = self.word || now;
        first
    }

    /// Whether anything has come.
    fn any(&self) -> bool {
        self.key || self.word || self.pause
    }
}

impl Wait<'_> {
    /// Waits while the program is `parked`, as [`Terminal::parks`]
    /// answered, until a key is typed in a joined terminal, the wake
    /// file appears, a steer that wakes it lands in an inbox it
    /// named, or `after` has passed, if given; then spends the wake,
    /// answering which it was, or nothing where the pause ended the
    /// wait. A key typed since it parked wakes it at once, and counts
    /// as the key however else it woke.
    ///
    /// While a mark that holds stands on the hold, the wait ends at
    /// none of them ([`Honoured::holds`]): the record answers the
    /// claim, what comes is kept, the wake file where it is and the
    /// terminal parked again after a key, so the next key is a wake
    /// too and never typed to no program, and the windows are told
    /// once. The wait ends on what came as the mark goes, heard as it
    /// goes or found at the next look, and goes on where nothing
    /// came. A holder told to end drops the wait, claim or no claim.
    pub(super) async fn woken(
        &self,
        mut parked: watch::Receiver<bool>,
        after: Option<Duration>,
    ) -> Option<Woke> {
        let id = self.shown.id.as_str();
        let mut claim = Honoured::beside(self.record);
        let steers = Steers::read(self.steering);
        let (mut watching, mut heard) = steers
            .as_ref()
            .and_then(Watching::of)
            .map_or((None, None), |(watching, heard)| {
                (Some(watching), Some(heard))
            });
        // Looked at once the watch is set, so a steer that landed as the
        // program parked, which no watch heard, wakes it too.
        let mut steered = watching.as_mut().is_some_and(Watching::arm);
        let mut look = tokio::time::interval(self.look);
        let pause = pausing(after);
        tokio::pin!(pause);
        let mut came = Came::default();
        loop {
            // Whether a wake came this turn that hadn't before.
            let woken = tokio::select! {
                _ = parked.wait_for(|parked| !*parked) => {
                    came.key = true;
                    true
                }
                _ = look.tick() => {
                    // An inbox made since, or made again, is watched from now.
                    steered = steered || watching.as_mut().is_some_and(Watching::arm);
                    came.worded(steered || self.waking.exists())
                }
                event = hearing(&mut heard) => {
                    steered = steered
                        || watching
                            .as_mut()
                            .is_some_and(|watching| watching.heard(&event));
                    came.worded(steered)
                }
                () = &mut pause, if !came.pause => {
                    came.pause = true;
                    true
                }
                () = claim.moved() => false,
            };
            let held = claim.holds(self.record, id, woken);
            if !came.any() {
                continue;
            }
            if !held {
                break;
            }
            if woken {
                claim.keeps(self.shown, id);
            }
            if !self.terminal.is_parked() {
                parked = self.terminal.parks();
            }
        }
        let keyed = !self.terminal.parked.send_replace(false);
        let woke = match came {
            Came { key: true, .. } => Some(Woke::Key),
            Came { word: true, .. } if keyed => Some(Woke::Key),
            Came { word: true, .. } => Some(Woke::Word),
            Came { .. } => None,
        };
        // The wake is spent once it has woken the program. One that can't be
        // taken away would only wake it again at its next park.
        if woke.is_some() {
            let _ = fs::remove_file(self.waking);
        }
        woke
    }
}

/// Waits `after`, if given, and without end where it isn't.
async fn pausing(after: Option<Duration>) {
    match after {
        Some(after) => tokio::time::sleep(after).await,
        None => std::future::pending().await,
    }
}

/// What the watch of a parked program's inboxes hears next; never, for a
/// program with none watched.
async fn hearing(heard: &mut Option<mpsc::UnboundedReceiver<Heard>>) -> Heard {
    if let Some(heard) = heard
        && let Some(event) = heard.recv().await
    {
        return event;
    }
    std::future::pending().await
}
