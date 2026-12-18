//! A machine held off for a while: where its hold is kept, how long
//! one may last, and the fixed parts of the words a link is refused
//! by while it stands, with their reading on the machine held off,
//! and `Holding`, the wrap of a membership that refuses by them.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::{fs, io, process};

use jiff::{SignedDuration, Timestamp};

use super::{Hello, Membership, Pinned};
use crate::store::folders::safe;

/// The most minutes a machine is held off at one word, so a hold a
/// hand forgot ends by itself within the half hour.
pub const HELD_OFF_MOST: u32 = 30;

/// The machines this one holds off for a while: a file a machine, by
/// its name, in a folder of the node's own, holding the time its hold
/// ends as RFC 3339 says it to the second. A time that has passed,
/// that doesn't read or that is further off than any word could have
/// set holds nothing, so no file there outlasts [`HELD_OFF_MOST`]
/// minutes, whoever wrote it, and a hold ends by itself through any
/// restart.
#[derive(Debug, Clone)]
pub struct HeldOff(pub PathBuf);

impl HeldOff {
    /// Until when `machine` is held off as of `now`, if it is.
    #[must_use]
    pub fn until(&self, machine: &str, now: Timestamp) -> Option<Timestamp> {
        // A machine never held has no file. A file that can't be
        // read is let go as none too: a hold ends by itself, and
        // one kept on a doubt would hold a machine with no end of
        // its own.
        let kept = fs::read_to_string(self.0.join(safe(machine).ok()?)).ok()?;
        let until: Timestamp = kept.trim().parse().ok()?;
        (now < until && until <= furthest(now)?).then_some(until)
    }

    /// Holds `machine` off for `minutes` from `now`, whatever it was
    /// held for before: answers until when it was, if it was, and
    /// until when it is.
    ///
    /// # Errors
    ///
    /// When `minutes` are none or more than [`HELD_OFF_MOST`], the
    /// name is none a machine goes by, or the hold can't be written.
    pub fn hold(
        &self,
        machine: &str,
        minutes: u32,
        now: Timestamp,
    ) -> io::Result<(Option<Timestamp>, Timestamp)> {
        if minutes == 0 || minutes > HELD_OFF_MOST {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "a machine is held off for 1 to {HELD_OFF_MOST} minutes at a word, and \
                     {minutes} were asked"
                ),
            ));
        }
        let file = self.0.join(safe(machine)?);
        let stood = self.until(machine, now);
        let until = Timestamp::from_second(now.as_second() + i64::from(minutes) * 60)
            .map_err(io::Error::other)?;
        fs::create_dir_all(&self.0)?;
        // Written whole beside it and moved over, so no hello reads
        // half a time; a name no machine goes by, so none is held by it.
        let staged = self.0.join(format!(".{machine}.{}", process::id()));
        fs::write(&staged, format!("{until}\n"))
            .and_then(|()| fs::rename(&staged, &file))
            .inspect_err(|_| {
                let _ = fs::remove_file(&staged);
            })?;
        Ok((stood, until))
    }

    /// Holds `machine` off no longer: answers until when it was held,
    /// if it was.
    ///
    /// # Errors
    ///
    /// When the name is none a machine goes by, or its hold can't be
    /// taken away.
    pub fn end(&self, machine: &str, now: Timestamp) -> io::Result<Option<Timestamp>> {
        let file = self.0.join(safe(machine)?);
        let stood = self.until(machine, now);
        match fs::remove_file(file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(stood),
        }
    }
}

/// The furthest off a hold set at `now` ends.
fn furthest(now: Timestamp) -> Option<Timestamp> {
    now.checked_add(SignedDuration::from_mins(i64::from(HELD_OFF_MOST)))
        .ok()
}

/// What follows the machine held off in the words it is refused by
/// ([`Holding`]), before the time its hold ends.
const HELD_OFF_UNTIL: &str = " is held off until ";

/// What follows that time, before the machine the hold was said on.
const BY_A_WORD_ON: &str = " by a word said on ";

/// What ends the words a machine held off is refused by, so its
/// refusal is told from any other.
pub const HOLD_OFF: &str = "(mycelium hold-off)";

/// Until when `said`, the words a link was refused by, say the machine
/// `held` is held off by a word said on the machine `by`, as of `now`:
/// the words [`Holding`] refuses by, read on the machine held off. As
/// on the machine that holds ([`HeldOff::until`]), a time that has
/// come, or one further off than a hold can be set, holds nothing, so
/// words kept from an earlier hold, or made up, hold no longer than a
/// word could.
#[must_use]
pub fn held_off_until(said: &str, held: &str, by: &str, now: Timestamp) -> Option<Timestamp> {
    let rest = said.strip_prefix(held)?.strip_prefix(HELD_OFF_UNTIL)?;
    let (until, on) = rest.split_once(BY_A_WORD_ON)?;
    let until: Timestamp = until.parse().ok()?;
    let named = on.strip_suffix(HOLD_OFF)?.trim_end() == by;
    (named && now < until && until <= furthest(now)?).then_some(until)
}

/// A membership that admits what `by` admits but for a machine held
/// off ([`HeldOff`]), which it refuses in words saying until when, and
/// which withdraws the machine it admitted once that is held off.
/// Each is one link's: a clone has heard none yet.
#[derive(Debug)]
pub struct Holding<M> {
    by: M,
    holds: HeldOff,
    /// The link's other end, once `by` admitted it: held off as it
    /// said hello or not.
    other: OnceLock<String>,
}

impl<M> Holding<M> {
    /// What `by` admits, less each machine `holds` holds off.
    pub const fn new(by: M, holds: HeldOff) -> Self {
        Self {
            by,
            holds,
            other: OnceLock::new(),
        }
    }
}

impl<M: Clone> Clone for Holding<M> {
    fn clone(&self) -> Self {
        Self::new(self.by.clone(), self.holds.clone())
    }
}

impl<M: Membership> Holding<M> {
    /// Why `machine` is refused as of now, if it is held off.
    fn held_off(&self, machine: &str) -> Option<String> {
        let until = self.holds.until(machine, Timestamp::now())?;
        Some(format!(
            "{machine}{HELD_OFF_UNTIL}{until}{BY_A_WORD_ON}{} {HOLD_OFF}",
            self.by.hello().machine
        ))
    }
}

impl<M: Membership> Membership for Holding<M> {
    fn hello(&self) -> Hello {
        self.by.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.by.admit(other)?;
        // The first `by` admits is the link's other end, kept though it
        // is held off now, so the link's end can be read as a hold's.
        let _ = self.other.set(other.machine.clone());
        self.held_off(&other.machine).map_or(Ok(()), Err)
    }

    fn proves(&self) -> bool {
        self.by.proves()
    }

    fn pinned(&self) -> Pinned {
        self.by.pinned()
    }

    fn keeps_copies(&self) -> bool {
        self.by.keeps_copies()
    }

    fn keyed_to(&self) -> Option<&str> {
        self.by.keyed_to()
    }

    fn passed_on_by(&self) -> Option<&str> {
        self.by.passed_on_by()
    }

    fn withdrawn(&self) -> Option<String> {
        (self.other.get())
            .and_then(|other| self.held_off(other))
            .or_else(|| self.by.withdrawn())
    }
}
