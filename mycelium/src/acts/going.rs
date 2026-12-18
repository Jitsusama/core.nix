//! The acts running on a machine now: what holds it to one act of a
//! name at a time, and holds the runs of one apart where its machine
//! declares that (`apart_s`, [`super::apart`]). Nothing is queued
//! and nothing is asked again: an act is taken as running or its
//! asker is told why not, in one step under one lock.

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, PoisonError};

use super::{apart, asked_as};

/// The acts running on this machine now, each by its name with who
/// asked it: what holds a machine to one act of a name at a time.
/// With them, when each last ended here, which holds apart the runs
/// of an act whose machine declares that (`apart_s`).
#[derive(Debug, Default)]
pub struct Going(Mutex<Kept>, Keepers);

/// The acts asked kept that this node asks now
/// ([`super::kept`]), each by the letters of its name with what
/// tells its keeper it was taken back: so each is asked by one
/// keeper, and one taken back is asked no more.
#[derive(Debug, Default)]
struct Keepers(Mutex<BTreeMap<String, Arc<tokio::sync::Notify>>>);

impl Going {
    /// Takes the act asked kept that `letters` name as this node's
    /// to ask, answering what tells its keeper it was taken back;
    /// nothing where a keeper here asks it already.
    #[must_use]
    pub fn keeps(&self, letters: &str) -> Option<Arc<tokio::sync::Notify>> {
        let mut keepers = self.1.0.lock().unwrap_or_else(PoisonError::into_inner);
        if keepers.contains_key(letters) {
            return None;
        }
        let back = Arc::new(tokio::sync::Notify::new());
        keepers.insert(letters.to_owned(), Arc::clone(&back));
        Some(back)
    }

    /// Lets go of the act asked kept that `letters` name: its
    /// keeper asks it no more.
    pub fn kept_no_more(&self, letters: &str) {
        let mut keepers = self.1.0.lock().unwrap_or_else(PoisonError::into_inner);
        keepers.remove(letters);
    }

    /// Tells the keeper of the act asked kept that `letters` name,
    /// where one asks it here, that it was taken back.
    pub fn taken_back(&self, letters: &str) {
        let keepers = self.1.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(back) = keepers.get(letters) {
            back.notify_one();
        }
    }
}

/// What [`Going`] keeps under its one lock, so an act is taken as
/// running and judged by when its last ended in one step.
#[derive(Debug, Default)]
struct Kept {
    /// Who asked each act running now, by its name.
    asked_by: BTreeMap<String, String>,
    /// When this node started and when each act last ended.
    ends: apart::Ends,
}

impl Going {
    /// Takes the act `name` as running here on `machine`, asked by
    /// `asker`, as a refusal says who asked: a cell's address, or the
    /// person. It runs until what this answers is dropped, and its
    /// end is kept then. `apart` is the seconds its machine declares
    /// its runs are held apart, where it names any.
    ///
    /// # Errors
    ///
    /// When an act of that name runs here now, saying who asked that
    /// one, or when fewer seconds than `apart` have passed since its
    /// last ended here, or since this node started where it has run
    /// none, saying which it counts from, when that was and the
    /// second to ask it again at. Each ends with the ask that works
    /// ([`asked_as`]): it is never queued and never begun twice.
    pub fn begin(
        self: &Arc<Self>,
        name: &str,
        asker: &str,
        machine: &str,
        apart: Option<NonZeroU32>,
    ) -> Result<Held, String> {
        let mut going = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(first) = going.asked_by.get(name) {
            // «Once that one ends» alone would send an act held apart
            // straight into the refusal below, and no second can be
            // said of an end that hasn't come. The run going may mend
            // what this ask met, so it is told to look again first:
            // told only when to ask, each cell refused would ask.
            let then = apart.map_or_else(
                || "so ask it again once that one ends".to_owned(),
                |apart| {
                    format!(
                        "and that run may mend what this ask is for, so look again once \
                         it ends; where it still stands it runs no sooner than {apart} s \
                         after that end, and an ask before then is told the second"
                    )
                },
            );
            return Err(format!(
                "{machine} runs {name} now, asked by {first}: nothing is queued, {then}, {}",
                asked_as(name, machine)
            ));
        }
        let now = jiff::Timestamp::now();
        if let Some(why) = apart.and_then(|apart| going.ends.refuses(machine, name, apart, now)) {
            return Err(why);
        }
        going.asked_by.insert(name.to_owned(), asker.to_owned());
        Ok(Held {
            going: Arc::clone(self),
            name: name.to_owned(),
        })
    }
}

/// An act taken as running ([`Going::begin`]), until this is dropped,
/// which is kept as when the act ended.
#[derive(Debug)]
pub struct Held {
    going: Arc<Going>,
    name: String,
}

impl Drop for Held {
    fn drop(&mut self) {
        let mut going = self.going.0.lock().unwrap_or_else(PoisonError::into_inner);
        going.asked_by.remove(&self.name);
        going.ends.ended(&self.name, jiff::Timestamp::now());
    }
}
