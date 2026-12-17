//! Which keys of a machine's record its node said and this build
//! read as none said, or without a part: kept with the record as it
//! is read, and told to the log by the end of the machine's link,
//! which alone knows whose record it is.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::Machine;

impl<'de> Deserialize<'de> for Machine {
    /// The record as each key's reader reads it, with the keys
    /// those readers noted as it was read
    /// ([`crate::heard::misread`]). What was noted before it, by a
    /// reader of no record, is dropped first, and nothing is left
    /// noted where the record can't be read.
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        drop(crate::heard::misread::taken());
        let read = Self::deserialize(said);
        let misread = crate::heard::misread::taken();
        read.map(|machine| Self { misread, ..machine })
    }
}

impl Serialize for Machine {
    /// The record as it is said, which names no key misread.
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, to)
    }
}

/// How long after a line told of a machine no other is: every key
/// it says past reading meanwhile waits for the next.
pub(super) const BETWEEN: Duration = Duration::from_secs(600);

/// How many machines have a line waiting or told of late at once.
/// One more is told nothing of until one of these has had no line
/// for [`BETWEEN`], so the lines an hour are bounded whatever a
/// realm's machines say: six of each of these.
pub(super) const MOST: usize = 64;

/// What is told of one machine.
#[derive(Debug)]
struct Waits {
    /// When its last line was told.
    told: Instant,
    /// The keys it said past reading since.
    keys: Vec<&'static str>,
}

/// The machines told of late, each by the name its link knows it by.
#[derive(Debug)]
pub(super) struct Told(BTreeMap<String, Waits>);

impl Told {
    /// None told of yet.
    pub(super) const fn none() -> Self {
        Self(BTreeMap::new())
    }

    /// The keys the log is to be told now that `machine` said past
    /// reading, `misread` among them: every one noted since its
    /// last line, where that was [`BETWEEN`] ago or never told, and
    /// none otherwise, as where [`MOST`] others are held.
    pub(super) fn tells(
        &mut self,
        machine: &str,
        misread: Vec<&'static str>,
        now: Instant,
    ) -> Vec<&'static str> {
        let due = |told: Instant| now.duration_since(told) >= BETWEEN;
        (self.0).retain(|_, waits| !waits.keys.is_empty() || !due(waits.told));
        if let Some(waits) = self.0.get_mut(machine) {
            for key in misread {
                if !waits.keys.contains(&key) {
                    waits.keys.push(key);
                }
            }
            if !due(waits.told) {
                return Vec::new();
            }
            waits.told = now;
            return std::mem::take(&mut waits.keys);
        }
        if misread.is_empty() || (self.0.len() >= MOST && !self.forgets(due)) {
            return Vec::new();
        }
        let (told, keys) = (now, Vec::new());
        self.0.insert(machine.to_owned(), Waits { told, keys });
        misread
    }

    /// Forgets the machine told longest ago, where that is `due`:
    /// its keys waited on a word it never said. Answers whether one
    /// was forgotten.
    fn forgets(&mut self, due: impl Fn(Instant) -> bool) -> bool {
        let oldest = (self.0.iter())
            .min_by_key(|(_, waits)| waits.told)
            .filter(|(_, waits)| due(waits.told))
            .map(|(machine, _)| machine.clone());
        oldest.is_some_and(|machine| self.0.remove(&machine).is_some())
    }
}

/// [`Told::tells`], by the list a process keeps.
#[cfg(not(test))]
fn tells(machine: &str, misread: Vec<&'static str>, now: Instant) -> Vec<&'static str> {
    static TOLD: std::sync::Mutex<Told> = std::sync::Mutex::new(Told::none());
    TOLD.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .tells(machine, misread, now)
}

/// As a process's, by a list a test's thread keeps for itself, so
/// no test spends what another counts on.
#[cfg(test)]
fn tells(machine: &str, misread: Vec<&'static str>, now: Instant) -> Vec<&'static str> {
    thread_local! {
        static TOLD: std::cell::RefCell<Told> =
            const { std::cell::RefCell::new(Told::none()) };
    }
    TOLD.with_borrow_mut(|told| told.tells(machine, misread, now))
}

/// The most bytes a line of keys holds, where each of its two
/// machines is named in the 64 a machine's name may hold or fewer
/// and its first key is a word as short as this build's are: three
/// quarters of the 512 a pipe keeps whole in one write on every
/// system. The rest is its newline's and, where a dialling node
/// says the line of an end that came in again, what that says
/// before it: `link to`, the way it dialled that end by and a
/// colon, which leaves that write whole too for a way said in 117
/// bytes or fewer.
const LINE_MOST: usize = 384;

/// The line that tells `machine` said `keys` in a way `here`
/// doesn't read: the keys named in their order for as long as the
/// line stays within [`LINE_MOST`], the first whatever it takes,
/// and the rest counted. It ends on what to do where the builds
/// differ, since a key is noted between two machines of one build
/// too, as for a word past reading.
fn line(machine: &str, here: &str, keys: &[&str]) -> String {
    let more = |left: usize| match left {
        0 => String::new(),
        left => format!(" and {left} more"),
    };
    let ends = format!(
        " in a way {here}'s build doesn't read, so each is read as none said, or without what \
         isn't read; where the two builds differ, update the older"
    );
    let mut line = format!("{machine} said ");
    let mut named = 0;
    for key in keys {
        let comma = if named == 0 { "" } else { ", " };
        let name = format!("{comma}`{key}`");
        let after = more(keys.len() - named - 1);
        if named > 0 && line.len() + name.len() + after.len() + ends.len() > LINE_MOST {
            break;
        }
        line.push_str(&name);
        named += 1;
    }
    line + &more(keys.len() - named) + &ends
}

/// Takes out of `record` the keys it was read without
/// ([`Machine::misread`]) and tells the log of them: one line of
/// `machine`, the name its link knows it by, in [`BETWEEN`], naming
/// each key noted since the last that fits it and counting the
/// rest ([`line`]), and [`MOST`] machines at once. It
/// names keys alone, each this build's own word, and never what
/// was said under one. It names `here`, the machine that reads,
/// and never «this machine»: the end of a link that came in says
/// its lines to the log of the machine that dialled it, where that
/// would name the wrong one. It writes no file and waits on nothing.
pub(crate) fn told(machine: &str, here: &str, record: &mut Machine) {
    let misread = std::mem::take(&mut record.misread);
    let keys = tells(machine, misread, Instant::now());
    if keys.is_empty() {
        return;
    }
    said!("{}", line(machine, here, &keys));
}
