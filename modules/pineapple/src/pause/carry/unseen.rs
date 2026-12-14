//! What of its notes a look of the carrier can't go by, as the journal
//! is told it (`look.rs`). A note of what each machine was given of a
//! stop (`note.rs`) that is there and reads as none names no machine:
//! the look gives no machine that stop's resume, or its end, and a
//! stop that stands is owed afresh to each machine it goes to now,
//! its note written anew with those alone. The notes' folder where
//! it doesn't list whole shows no stop as kept here no longer, so the
//! look ends none. And a plan that names no mycelium reaches no
//! machine a note names, which is said once, of the folder, and not
//! of each note in it, and only while a machine is owed something by
//! what is noted: a machine that reaches no other, or whose notes say
//! each machine holds each stop as it is kept here, is told nothing.
//! Until this was said, each passed in silence at
//! every look, and only a resume typed, or `pineapple stops`, named
//! such a note by its path (`resume_owed` in `kept.rs`).
//!
//! Each is told again hourly while it stays so, and a path's words
//! that change at most four times an hour (`Rations` in `look.rs`). A
//! note is one stop's, kept only while a machine holds the stop or is
//! owed something of it, so an hour's lines are a few for each such
//! stop at most. Nothing is said of a note this daemon holds in mind
//! where it took no write, whatever stands in its file's place: the
//! look goes by what is in mind, and the journal was told when the
//! write failed.

use std::path::Path;

use serde_json::Value;

use super::kept::{listed, stands};
use super::note;
use super::{CARRIED, Carrier};
use crate::pause::tending::TELLS_AN_HOUR;

impl Carrier {
    /// What a look can't go by of the notes under `state`, where the
    /// live stops kept there are `stops`, those kept no longer are
    /// `gone`, and the plan names a mycelium or not (`reaches`).
    /// Each opens with the path it is of and ": ", which is what its
    /// lines are rationed by, and says what follows for the machines
    /// given a stop. A note that reads as none under a record that
    /// is there and isn't live says nothing: no machine is given
    /// anything of that stop while its record reads so, whatever its
    /// note says.
    pub(super) fn cant_go_by(
        &self,
        reaches: bool,
        state: &Path,
        stops: &[(String, Value)],
        gone: &[String],
    ) -> Vec<String> {
        let folder = state.join(CARRIED);
        let unread = |name: &str| !self.unwritten.contains_key(name) && note::unread(state, name);
        let mut whys = Vec::new();
        if !reaches {
            // Owed something: the end of a stop kept here no longer,
            // or a stop as it stands now, by a note that names a
            // machine holding anything else or that reads as none.
            let owed = |(name, record): &(String, Value)| {
                let held = self.given(state, name).machines;
                unread(name) || held.iter().any(|(_, holds)| holds != record)
            };
            if !gone.is_empty() || stops.iter().any(owed) {
                whys.push(format!(
                    "{}: the plan names no mycelium to reach a machine by, so no machine \
                     noted there is given what it is owed of a stop",
                    folder.display()
                ));
            }
            return whys;
        }
        if let Err(error) = listed(&folder) {
            whys.push(format!(
                "{}: it doesn't list whole, so a stop kept here no longer may be ended on \
                 no machine given it: {error}",
                folder.display()
            ));
        }
        // Each stop the look gives, and then each it ends, in order
        // of name: what it reads a note for.
        let live = stops.iter().map(|(name, record)| (name, Some(record)));
        let ended = gone.iter().map(|name| (name, None));
        for (name, record) in live.chain(ended).filter(|(name, _)| unread(name)) {
            let follows = match record {
                Some(record) if stands(record) => format!(
                    "the stop {name} is owed afresh to each machine it goes to now, and one \
                     given it before that it goes to no longer is given no more of it"
                ),
                Some(_) => {
                    format!("no machine is given the resume of {name} until it reads as one")
                }
                None => format!("no machine is given the end of {name} until it reads as one"),
            };
            let note = folder.join(format!("{name}.json"));
            whys.push(format!(
                "{}: it reads as no note, so {follows}",
                note.display()
            ));
        }
        whys
    }

    /// What of its notes the last look couldn't go by, once: asked
    /// again before another look, it answers nothing.
    pub fn take_unseen(&mut self) -> Vec<String> {
        std::mem::take(&mut self.unseen)
    }
}

/// The journal line for `why`, one thing a look couldn't go by, the
/// `nth` told of its path within the hour: it says both ways it is
/// rationed, as the
/// line of a realm that couldn't be listed does.
pub(super) fn told(nth: usize, why: &str) -> String {
    format!(
        "<4>couldn't go by what is noted of the stops other machines were given, told again \
         hourly while it stays so, line {nth} of at most {TELLS_AN_HOUR} in the last hour for \
         its path: {why}"
    )
}
