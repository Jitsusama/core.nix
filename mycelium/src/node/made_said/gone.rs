//! A maker's word that it released a machine at a place this node's
//! book holds no make at, where a link over the way this node's
//! provider has to the place named a machine there: one made beside
//! the node, which a links file named.
//!
//! The book keeps no make of such a machine, so nothing judges who
//! may say it released, and a false word would cost: the book lets
//! a released machine go for good, the ledgers then drop what it
//! held, and one only stopped would link again holding files the
//! realm deleted. So the word proves nothing and has the node ask:
//! it dials the place once by its own provider's program, as it
//! dials any way, sends nothing, and reads what that program says
//! of the machine before any link ([`crate::link::refused::Said`]).
//! Only its line that the machine is gone has the book keep the
//! machine released ([`crate::made::Book::released_beside`]);
//! one that says it stopped, or nothing of it within
//! [`SAID_WITHIN`], keeps nothing, whoever asked.
//!
//! A maker's program waits two seconds on the node's answer, so
//! the word is answered by [`ANSWERED_WITHIN`]: with what the
//! provider said where it has, and otherwise that it is asked, the
//! asking going on apart and the node's log saying how it ended.
//! One place is asked of at a time: a word of a place being asked
//! of is answered as not kept. The machine's record is left as it
//! reads, out of reach, and no way is kept or let go for the asker.

use std::time::Duration;

use super::{AtEnd, kept, unkept};
use crate::link::dial::{Connection, Dial as _, Program};
use crate::link::{self, refused};
use crate::node::Shared;
use crate::store::Store;
use crate::wire::{Reply, Response};

/// How long a provider's program is given to say its machine is
/// gone, which it says before it reaches for the machine: one that
/// says nothing by then is reaching for a machine that is there.
const SAID_WITHIN: Duration = Duration::from_secs(20);

/// How long a release said is kept waiting on what the provider
/// says, under the two seconds a maker's program gives the node's
/// answer.
// In tests long enough that a stand-in's shell, slow on a loaded
// machine, is waited out and each case reads the provider's own
// answer, and short of the asking itself, so a case of a silent
// provider is answered before its asking ends.
const ANSWERED_WITHIN: Duration = if cfg!(test) {
    Duration::from_secs(10)
} else {
    Duration::from_millis(1500)
};

/// What `way`'s program says of its machine, dialled once into
/// `realm`: none where it says no word of the machine within
/// [`SAID_WITHIN`] or can't be run. Nothing is sent, so no link
/// comes up, and what was dialled is let go as this ends.
async fn said_by(way: &Program, realm: &str) -> Option<refused::Said> {
    let Connection {
        keep,
        reading,
        writing,
        said,
        ..
    } = way.dial(realm).await.ok()?;
    let _held = (keep, reading, writing);
    tokio::time::timeout(SAID_WITHIN, said?).await.ok()?.ok()?
}

impl<S: Store> Shared<S> {
    /// Answers a release said of `place`, `who` saying it, where
    /// the book holds no make standing there and says none
    /// released there. Where a link over this node's provider's
    /// way to the place named a machine, that provider is asked by
    /// one dial, and its line that the machine is gone has the
    /// book keep it released, made beside the book, so the book
    /// lets it go for good; any other answer keeps nothing, which
    /// is no refusal, and one not said within [`ANSWERED_WITHIN`]
    /// is answered as asked for, and kept or not apart. Where no
    /// machine is known at the place, or its name is the one the
    /// machine that keeps copies goes by, the word is `refused` as
    /// it was. `again` is the call that says the word once more.
    ///
    /// # Errors
    ///
    /// The refusal as it was, or that the book couldn't be
    /// written.
    pub(super) async fn gone_beside(
        &self,
        place: &str,
        who: &str,
        (refused, again): (String, &str),
    ) -> Reply {
        let Some((machine, way)) = self.reached_at(place) else {
            return Err(refused);
        };
        if link::copies::says_its_name(&self.store, &machine) {
            return Err(refused);
        }
        if !self.lock().makers.asking_gone.insert(place.to_owned()) {
            let words = format!(
                "{machine}'s provider is already being asked whether it is gone, so nothing \
                 more is kept"
            );
            return Ok(Response::MadeSaid(unkept(words)));
        }
        let asked = (place.to_owned(), who.to_owned(), again.to_owned());
        let mut asking = tokio::spawn(self.clone().asked_gone((machine.clone(), way), asked));
        match tokio::time::timeout(ANSWERED_WITHIN, &mut asking).await {
            Ok(Ok(answered)) => answered,
            Ok(Err(error)) => Err(format!(
                "asking {machine}'s provider whether it is gone ended early ({error}), so \
                 nothing is kept: ask again, {again}"
            )),
            Err(_) => Ok(Response::MadeSaid(unkept(format!(
                "{machine}, no make of this node's book, is let go only on its provider's \
                 word that it is gone, which is being asked for: the book lets it go once \
                 its provider says so, as this node's log tells"
            )))),
        }
    }

    /// Asks the provider whose `way` reached `machine` whether it
    /// is gone, a release being said of its `place` by `who`, and
    /// has the book keep it released where the provider says so,
    /// as [`Self::gone_beside`] answers it. The place is marked as
    /// asked of until this ends, however it ends.
    async fn asked_gone(
        self,
        (machine, way): (String, Program),
        (place, who, again): (String, String, String),
    ) -> Reply {
        let (asking, asked) = (self.clone(), place.clone());
        let _asked = AtEnd::of(move || {
            asking.lock().makers.asking_gone.remove(&asked);
        });
        let (shown, by) = (place.escape_debug(), who.escape_debug());
        let why = match said_by(&way, &self.realm).await {
            Some(refused::Said::Gone(why)) => why,
            said => {
                let says = match said {
                    Some(refused::Said::Stopped(_)) => "says it is stopped",
                    _ => "says nothing of that",
                };
                said!(
                    "{machine}, no make of the book's, is said released at \"{shown}\", {by} \
                     saying it, but its provider doesn't say it is gone: asked now it {says}, \
                     so nothing is kept"
                );
                return Ok(Response::MadeSaid(unkept(format!(
                    "{machine}, no make of this node's book, is let go only on its \
                     provider's word that it is gone, and its provider, asked now, {says}, \
                     so nothing is kept"
                ))));
            }
        };
        let (book, name, at) = (self.book.clone(), machine.clone(), place.clone());
        let line = format!("its provider says it is gone ({why})");
        tokio::task::spawn_blocking(move || book.released_beside(&name, &at, &line))
            .await
            .map_err(|error| error.to_string())
            .and_then(|kept| kept.map_err(|error| error.to_string()))
            .map_err(|error| {
                said!("the book couldn't keep that {machine} is released: {error}");
                format!(
                    "the book couldn't be written ({error}), so it doesn't say {machine} is \
                     released: ask again, {again}"
                )
            })?;
        said!(
            "{machine}, no make of the book's, is said released at \"{shown}\", {by} saying \
             it, and its provider says it is gone ({why}), so the book lets it go for good"
        );
        Ok(Response::MadeSaid(kept(format!(
            "{machine}, no make of this node's book, is let go for good: its provider says \
             it is gone, and the book says so"
        ))))
    }
}
