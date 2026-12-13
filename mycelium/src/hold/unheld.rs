//! Whether the hold a wake file wakes has lost its holder: the one
//! judge of it, for every reader that says a park ended for want of
//! one.
//!
//! A holder killed where it stands takes away neither its record
//! nor what its session said of the park, so each reader that tells
//! a park judges for itself whether a holder is left to wake it. Two
//! readers that judged apart could say two things of one park; both
//! ask here, and a steer goes by the same reading
//! ([`crate::steer::wake_among`]), so a park is told as ended exactly
//! where a line sent to it would wake nothing. A folder of holds
//! that can't be read ([`super::can_be_read`]) is the one place they
//! part: nothing is said here of a hold in it, since nothing was
//! read of its holder.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::Held;
use crate::steer;

/// The folders of holds listed for one telling, each read once
/// however many wake files in it are judged.
#[derive(Default)]
pub struct Listed(HashMap<PathBuf, Option<Vec<Held>>>);

impl Listed {
    /// The id of the hold `wake` wakes, where that hold has lost its
    /// holder: `wake` is the wake file of a hold in a folder beside
    /// `held` ([`steer::holder_of`]), that folder lists, and no
    /// holder found running there is that hold's
    /// ([`steer::its_holder_among`]). None of any other file, as a
    /// host's wake, nor of a hold whose folder can't be read
    /// ([`super::can_be_read`]): a folder unread says nothing of its
    /// holders, and read as none running it would end every park in
    /// the folder at once.
    pub fn lost<'a>(&mut self, wake: &'a Path, held: &Path) -> Option<&'a str> {
        let (folder, id) = steer::holder_of(wake, held)?;
        if !self.0.contains_key(folder) {
            let holders = super::can_be_read(folder).then(|| super::held(folder));
            self.0.insert(folder.to_owned(), holders);
        }
        let holders = self.0.get(folder)?.as_ref()?;
        (steer::its_holder_among(id, holders).is_none() && super::is_an_id(id)).then_some(id)
    }
}
