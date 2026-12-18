//! Whether a park steered here asks what is already so: every session
//! here that says its address rests parked, and nothing is on its way
//! to wake any of them. The node answers such a park and writes it
//! nowhere, since a file of it would lie unread until something else
//! woke its session, and be judged then against a clock that may have
//! moved since.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::Shared;
use crate::hold;
use crate::record::Session;
use crate::steer::{self, Steer};
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Puts `steer` here as [`Self::steer_here`] does, its line bearing
    /// that the person asked it by the surface `asked` where the node
    /// proved one, and answers that surface. A park that asks what is
    /// already so, judged of the sessions as the node holds them then
    /// ([`Self::all_rest_parked`]), is written nowhere instead and
    /// answers no surface, since no line bears who asked. Such a park
    /// never reaches [`Self::steer_here`], which reads the clock for
    /// itself before it wakes: a clock set back between the two
    /// readings could otherwise wake a session for a park put nowhere.
    /// A steer that wakes none and yet tells its session something
    /// ([`Steer::tells_one_asleep`]) is written as any other is.
    pub(super) fn steer_here_or_nowhere(
        &self,
        steer: &mut Steer,
        sessions: &[Session],
        asked: Option<String>,
    ) -> Result<Option<String>, String> {
        let asks_what_is_so = steer.leaves_asleep() && !steer.tells_one_asleep();
        if asks_what_is_so && self.all_rest_parked(&steer.address) {
            return Ok(None);
        }
        let at = jiff::Timestamp::now().as_millisecond();
        let surface = asked.filter(|surface| steer.asked_by(surface, at));
        self.steer_here(steer, sessions)?;
        Ok(surface)
    }

    /// Whether the sessions the node holds rest parked for `address`
    /// ([`Self::rest_parked`]) and its last reading of the presences
    /// neither came up short nor left one out
    /// ([`super::ended::every::Ends::short`]): such a reading says
    /// nothing of the sessions it missed, and one of them may say
    /// `address`. The sessions and that word are read under the lock a
    /// reading sets both under, so no reading lands between the two.
    fn all_rest_parked(&self, address: &str) -> bool {
        let (all, short) = {
            let inner = self.lock();
            (inner.state.sessions(), self.ends.short())
        };
        !short && self.rest_parked(&all, address)
    }

    /// Whether one of `all` at least is on this machine and says
    /// `address`, listed by it or not, since each such session reads
    /// its inbox, and each that is rests parked: parked this boot with
    /// a holder, as a start is refused for it ([`Self::parked_here`]),
    /// and in no host, with nothing on its way to wake it
    /// ([`Self::nothing_wakes`]). One parked in a host is its host's to
    /// wake, by what the node reads none of. Each wake file is found
    /// from one look, which is let go before any holder's record is
    /// read again.
    pub(super) fn rest_parked(&self, all: &[Session], address: &str) -> bool {
        let reads = |one: &&Session| one.machine == self.machine && one.goes_by(address);
        let here: Vec<Session> = all.iter().filter(reads).cloned().collect();
        let wakes: Vec<Option<PathBuf>> = {
            let looked = self.looked(&here);
            let boot = self.boot.id.as_deref();
            let holder = |folder: &Path, id: &str| looked.holder(folder, id);
            here.iter()
                .map(|session| {
                    let hosted = session.presence.get("hosted");
                    steer::wake_among(session, boot, &self.held, holder)
                        .or_else(|| Self::marked_wake(session, &looked.marked))
                        .filter(|_| !hosted.is_some_and(Value::is_object))
                })
                .collect()
        };
        !wakes.is_empty()
            && here
                .iter()
                .zip(wakes)
                .all(|(session, wake)| wake.is_some_and(|wake| self.nothing_wakes(session, &wake)))
    }

    /// Whether nothing is on its way to wake `session`, whose holder
    /// reads the wake file `wake`: none stands and its holder's record
    /// says its program is parked ([`lies_parked`]), the node's turns
    /// hold no place for it, and no steer waits unread in the inbox of
    /// any name it goes by, as [`steer::unread`] counts them. A name
    /// whose inbox can't be listed, or that names no inbox, counts as
    /// one where a steer waits.
    pub(super) fn nothing_wakes(&self, session: &Session, wake: &Path) -> bool {
        let parked = || {
            let id = wake.file_stem()?.to_str()?;
            steer::its_holder_among(id, &hold::held(wake.parent()?))
        };
        // A turn whose hold lives ends only as the turns are looked
        // at, so one its session is done with would hold its place
        // until another holder asked. They are passed only where one
        // is held, since passing them gives none a place that had none.
        let coming_back = || {
            let mut inner = self.lock();
            if inner.turns.holds(&session.id) {
                let all = inner.state.sessions();
                inner.turns.pass(&all, tokio::time::Instant::now());
            }
            inner.turns.holds(&session.id)
        };
        let listed = session.presence["addresses"].as_array();
        let mut goes_by = (listed.into_iter().flatten())
            .filter_map(Value::as_str)
            .chain([session.address.as_str()]);
        lies_parked(wake, parked)
            && !coming_back()
            && goes_by.all(|each| matches!(steer::unread(&self.steers, each), Ok(0)))
    }
}

/// Whether no wake file stands at `wake` and the record of the holder
/// that reads it says its program is parked, as `parked` reads it:
/// none where no holder that runs keeps one. The file is looked for
/// first: a holder takes its wake away as it starts its program, so
/// a record read before the file was looked for could say parked of
/// a program a wake has since started. A holder that is starting its
/// program, and whose record doesn't yet say it runs, still reads as
/// lying parked.
pub(super) fn lies_parked(wake: &Path, parked: impl FnOnce() -> Option<bool>) -> bool {
    !wake.exists() && parked() == Some(true)
}
