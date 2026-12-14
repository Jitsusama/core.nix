//! A machine held off for a while: where its hold is kept, how long
//! one may last, and the fixed parts of the words a link is refused
//! by while it stands, with their reading on the machine held off.
//! The wrap that refuses by them is `Holding`, in `../membership.rs`.

use std::path::PathBuf;
use std::{fs, io, process};

use jiff::{SignedDuration, Timestamp};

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
/// ([`super::Holding`]), before the time its hold ends.
pub(super) const HELD_OFF_UNTIL: &str = " is held off until ";

/// What follows that time, before the machine the hold was said on.
pub(super) const BY_A_WORD_ON: &str = " by a word said on ";

/// What ends the words a machine held off is refused by, so its
/// refusal is told from any other.
pub const HOLD_OFF: &str = "(mycelium hold-off)";

/// Until when `said`, the words a link was refused by, say the machine
/// `held` is held off by a word said on the machine `by`, as of `now`:
/// the words [`super::Holding`] refuses by, read on the machine held off. As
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
