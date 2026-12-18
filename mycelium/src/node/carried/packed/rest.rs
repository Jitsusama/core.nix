//! Whether the pack of a session carried what no session of its
//! hypha holds too, so the carry runs no second program for it.
//!
//! A whole carry has the harness carry the hypha's rest in a run of
//! its own once the sessions' done files stand. A pack asked with
//! the word for the hypha has done that before it wrote its
//! session's done file, and the carry passes that run over only on
//! the node's own record: the run it laid for this carry with that
//! word ended, with the code that says all of it went. Still
//! running, unread, or any other code, the carry runs the rest as
//! it always did. Two such programs at once stage the same names,
//! so a no is said only once the pack is seen ended.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use super::super::super::Shared;
use crate::run::{self, laid};
use crate::store::Store;

/// The packs laid with the word for the hypha that no carry has
/// asked after: the folder of holds of the node that laid each, the
/// hypha and the run's name. Held in memory alone, as the carry
/// that asks is.
static ASKED: Mutex<Vec<(PathBuf, String, String)>> = Mutex::new(Vec::new());

/// How long such a pack has to end once its session's done file
/// stands. It writes that file last, so its end follows at once.
const ENDS_WITHIN: Duration = Duration::from_secs(5);

impl<S: Store> Shared<S> {
    /// Keeps that the run `name` packs a session of `quest` with the
    /// word for the hypha, in the place of any kept of that hypha
    /// before.
    pub(in crate::node) fn rest_asked(&self, quest: &str, name: &str) {
        let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
        asked.retain(|(held, one, _)| *held != self.held || one != quest);
        asked.push((self.held.clone(), quest.to_owned(), name.to_owned()));
    }

    /// Whether the rest of `quest` went with the pack this node laid
    /// for the carry that asks (the module's opening), asked once of
    /// each pack. It waits on the run's end, so it is for the
    /// blocking task a carry runs on. A pack that runs on past its
    /// time is asked to end and waited for, and the answer is no.
    pub(in crate::node) fn rest_went(&self, quest: &str, runtime: &tokio::runtime::Handle) -> bool {
        let name = {
            let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
            let at = (asked.iter()).position(|(held, one, _)| *held == self.held && one == quest);
            at.map(|at| asked.swap_remove(at).2)
        };
        let Some(name) = name else {
            return false;
        };
        let Some(run) = laid::named(&name) else {
            return false;
        };
        let kept = laid::kept_in(&self.runs.journal);
        let stands = runtime.block_on(Self::pack_ended(&kept, run, ENDS_WITHIN));
        match stands {
            Some(stands) if stands.state != "runs" => stands.code == Some(laid::ENDED_WELL),
            Some(_) => {
                laid::end(&kept, run.1);
                let stands = runtime.block_on(Self::pack_ended(&kept, run, run::GRACE * 3));
                let ended = stands.is_none_or(|stands| stands.state != "runs");
                said!(
                    "the pack {name} of {quest} ran on past its session's done file and was \
                     asked to end (ended: {ended}), so the rest of the hypha is carried apart"
                );
                false
            }
            None => false,
        }
    }
}
