//! A maker's word that it released a machine: the make let go and
//! the book's line of it written once, and a release said once more
//! of a place whose make the book says is released already.

use super::{forget_kept, keeps_copies, kept, unkept};
use crate::link;
use crate::made::{self, Made};
use crate::node::Shared;
use crate::store::Store;
use crate::wire::{MadeKept, MadeSaid, MadeWord, Reply, Response};

impl<S: Store> Shared<S> {
    /// Answers a release said of `place` where no make stands
    /// there, no line cut short may hide one there and the newest
    /// line this realm's book keeps of the place is a release:
    /// unkept, whoever asks, since the book says it already and a
    /// maker whose first answer was lost says it once more. Any
    /// other word and a book that can't be read are `refused` as
    /// they were, and so is a release of a place the book never
    /// held, or one a line cut short may hide a make at, but where
    /// a link over this node's provider's way named a machine
    /// there, whose provider is asked ([`Self::gone_beside`]). The
    /// answer names the place its asker said and no machine, so
    /// all it tells one who guesses a place is that a make there
    /// was released.
    pub(super) async fn said_once_more(
        &self,
        asked: &MadeSaid,
        place: &str,
        who: &str,
        refused: String,
    ) -> Reply {
        if asked.said != MadeWord::Released {
            return Err(refused);
        }
        let (book, at) = (self.book.clone(), place.to_owned());
        let read = tokio::task::spawn_blocking(move || book.released_at(&at)).await;
        let machine = match read {
            Ok(Ok(Some(machine))) => machine,
            Ok(Ok(None)) => {
                let again = asked.said.call(place);
                return self.gone_beside(place, who, (refused, &again)).await;
            }
            _ => return Err(refused),
        };
        said!(
            "{} said {machine} is released once more, and the book says so already, so \
             nothing is kept",
            who.escape_debug()
        );
        let words = format!(
            "the make at \"{}\" is released already, so nothing more is kept",
            place.escape_debug()
        );
        Ok(Response::MadeSaid(unkept(words)))
    }

    /// Lets `made` go on its maker's word that it is released, said
    /// in `by`, where `who` may say so and the node doesn't write
    /// the book's line of it itself
    /// ([`Self::written_by_its_keeper`]), so the book says it once.
    /// Where a `later` make of its name stands in the book, the book
    /// alone lets this one go, the name and its machine being that
    /// one's.
    pub(super) async fn released_said(
        &self,
        made: &Made,
        later: bool,
        (by, who): (&str, &str),
        again: &str,
    ) -> Result<MadeKept, String> {
        let machine = &made.machine;
        if let Some(why) = self.written_by_its_keeper(made) {
            return Ok(unkept(why));
        }
        let its = made.asker.as_deref();
        if who != made::PERSON && (who == made::UNKNOWN || its != Some(who)) {
            let may = match its {
                Some(asker) if asker != made::PERSON && asker != made::UNKNOWN => {
                    format!("the person or {asker}, which it was made for,")
                }
                _ => "the person".to_owned(),
            };
            let why = format!(
                "only {may} may say {machine} is released, and {who} asks, so nothing is \
                 kept: one who may says it by {again}"
            );
            said!("{who} said {machine} is released, refused: {why}");
            return Err(why);
        }
        let why = format!("its maker says it is released ({})", by.escape_debug());
        // Nothing kept under the copies machine's name is a make's
        // to move, the name its way kept among it.
        let copies = link::copies::says_its_name(&self.store, machine);
        let ours = if copies {
            false
        } else if later {
            forget_kept(&self.store, made);
            false
        } else {
            self.leaves(made, jiff::Timestamp::now(), &mut || ())
        };
        let place = made.place.escape_debug();
        let beside = if copies {
            format!(
                "nothing else is kept of it, since {}",
                keeps_copies(machine)
            )
        } else {
            format!("the later make of {machine} stands as it was")
        };
        if ours {
            said!("{machine} was let go: {why}");
        } else {
            said!("the make of {machine} at \"{place}\" is released in the book alone: {why}");
        }
        let (book, released) = (self.book.clone(), made.clone());
        tokio::task::spawn_blocking(move || book.released(&released, &why))
            .await
            .map_err(|error| error.to_string())
            .and_then(|kept| kept.map_err(|error| error.to_string()))
            .map_err(|error| {
                said!("the book couldn't keep that {machine} is released: {error}");
                format!(
                    "the book couldn't be written ({error}), so it holds the make of \
                     {machine} at \"{place}\" standing yet: ask again, {again}"
                )
            })?;
        Ok(kept(if ours {
            format!("{machine} was let go, and the book says so")
        } else {
            format!("the book says the make of {machine} at \"{place}\" is released, and {beside}")
        }))
    }
}
