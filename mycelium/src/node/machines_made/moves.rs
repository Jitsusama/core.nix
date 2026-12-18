//! The moves this node holds, said to a machine it made.
//!
//! `mycelium timings --moves` reads the folders of the account that
//! runs it, and a session on a worker machine runs as an account
//! whose folders hold none. This node keeps those folders for the
//! machine that made the workers, so a worker's node asks it over
//! its link ([`crate::link::starts::Asks::moves_of`]), and the end of
//! that link here hands this node the ask
//! ([`crate::wire::Request::MovesFor`]).
//!
//! The lines name each machine of the realm and each session moved,
//! so they are said to a machine this node's book says it made, to
//! the end of this node's link with it, and to nobody else. They
//! are read as the ask is answered and written as the command
//! writes them ([`Kept::said`]); nothing is kept, counted or read
//! for it between asks.

use std::path::PathBuf;

use super::super::{Shared, asker};
use crate::moves::asked::{Asked, Kept, Said};
use crate::store::Store;
use crate::wire::{Reply, Response};

/// The most characters of a machine's name a refusal quotes: as
/// long as a mesh name gets.
const NAMED_MOST: usize = 64;

/// Why the book of the machines this node made doesn't say it made
/// the one that asks, or why its moves couldn't be read.
enum Unsaid {
    /// The book holds none standing by that name.
    NotMade,
    /// The book couldn't be read, and why.
    BookUnread(String),
    /// The timings couldn't be read, and why.
    Unread(String),
}

impl<S: Store> Shared<S> {
    /// Answers the moves this node holds a line of over the hours
    /// `asked` says ([`Response::Moves`]), or says why it says none.
    ///
    /// It answers only a link's end, since a session's process can
    /// say a link's words at this socket and the lines are another
    /// session's doings. Where no person works here, that is the
    /// end of this node's link with the machine that asks, proved
    /// as an asker that relays a start is
    /// ([`Self::relays_as_end_of`]). Where one does, sessions run
    /// as this node's own account and no claim tells a link's end
    /// from them, so it is an asker judged the person's, as a
    /// link's end is there and no agent's process is
    /// ([`asker::relays`]): what hands up a worker's ask of a
    /// machine's starts is judged so too. A client that says no
    /// `from` is refused in the same words. Then its hours must be
    /// within an ask's bounds ([`Asked::within`]), refused whole
    /// where they aren't, and this node's book must hold that
    /// machine standing, made by this realm or by a make that
    /// names none. Each of those
    /// refusals says what the asker does next, and the log says
    /// nothing of one, since whoever reaches this socket chooses
    /// how often it asks; it says each ask it answers.
    pub(in crate::node) async fn moves_for(&self, asked: Asked) -> Reply {
        let here = &self.machine;
        let unproved = || {
            format!(
                "{here}'s node says the moves it holds only to the end of its link with a \
                 machine it made, which this asker isn't proved to be: run `mycelium timings \
                 --moves` on {here}"
            )
        };
        let Some(from) = asked.from.clone() else {
            return Err(unproved());
        };
        let (by, claims) = self.judged().await.map_err(|why| {
            format!("{here} couldn't judge who asks, so it says no moves; ask again: {why}")
        })?;
        let ends_a_link = if self.processes.is_unattended() {
            self.relays_as_end_of(&from, &claims).await
        } else {
            asker::relays(self.client, by)
        };
        if !ends_a_link {
            return Err(unproved());
        }
        if !asked.within() {
            return Err(asked.past(here));
        }
        let (hours, made) = (asked.hours, from.clone());
        let said = self
            .moves_read(move |kept| said_to(kept, &made, hours))
            .await;
        let named: String = from.escape_debug().take(NAMED_MOST).collect();
        match said {
            Ok(said) => {
                said!(
                    "{named}'s node asks of the moves {here} holds over {hours} hours: {} said",
                    said.moves.len()
                );
                Ok(Response::Moves(said))
            }
            Err(Unsaid::NotMade) => Err(format!(
                "{here}'s book of the machines it made holds none standing as \"{named}\", \
                 so it says its moves to none by that name: run `mycelium timings --moves` \
                 on {here}"
            )),
            Err(Unsaid::BookUnread(why)) => Err(format!(
                "{here} can't say whether it made the machine that asks, since its book of \
                 the machines it made couldn't be read; ask again: {why}"
            )),
            Err(Unsaid::Unread(why)) => Err(self.moves_unread(&why)),
        }
    }

    /// The moves this node itself holds over the last `hours`, read
    /// now, for a session of its own machine
    /// ([`super::super::worker`]).
    ///
    /// # Errors
    ///
    /// When its timings couldn't be read, in a line that says what
    /// to do.
    pub(in crate::node) async fn moves_held(&self, hours: u16) -> Result<Said, String> {
        let read = move |kept: &Kept| {
            (kept.said(hours, &jiff::Zoned::now()))
                .map_err(|error| Unsaid::Unread(error.to_string()))
        };
        self.moves_read(read).await.map_err(|unsaid| match unsaid {
            Unsaid::Unread(why) | Unsaid::BookUnread(why) => self.moves_unread(&why),
            Unsaid::NotMade => self.moves_unread("no machine asked"),
        })
    }

    /// What `read` reads of what this node keeps its moves in, apart
    /// from the node's one thread: it is files, the book, the
    /// timings and a listing of the scratch folders.
    async fn moves_read(
        &self,
        read: impl FnOnce(&Kept) -> Result<Said, Unsaid> + Send + 'static,
    ) -> Result<Said, Unsaid> {
        let kept = self.keeps_moves();
        match tokio::task::spawn_blocking(move || read(&kept)).await {
            Ok(said) => said,
            Err(error) => Err(Unsaid::Unread(error.to_string())),
        }
    }

    /// What an ask is refused with where this node's moves couldn't
    /// be read, for the reason `why`.
    fn moves_unread(&self, why: &str) -> String {
        format!(
            "{} couldn't read the moves it holds, so it says none; ask again: {why}",
            self.machine
        )
    }

    /// Where this node keeps what its moves are read from: its
    /// timings, what each machine told it of its carries and how
    /// each said they landed, beside its record of carries, the book
    /// of the machines it made, and the scratch folders it shares,
    /// none where it shares nothing.
    fn keeps_moves(&self) -> Kept {
        Kept {
            timings: (*self.timings).clone(),
            scratch: (self.shares.as_deref()).map_or_else(PathBuf::new, |at| at.scratch.clone()),
            book: self.book.clone(),
            told: self.carries.with_file_name("claims"),
            landed: self.carries.with_file_name(crate::moves::landed::TOLD),
            machine: self.machine.clone(),
        }
    }
}

/// The moves `kept` holds over the last `hours`, for the machine
/// `made`, where its book holds that machine standing.
fn said_to(kept: &Kept, made: &str, hours: u16) -> Result<Said, Unsaid> {
    let standing = (kept.book.standing()).map_err(|error| Unsaid::BookUnread(error.to_string()))?;
    let mut stands = standing.made.iter().chain(&standing.unnamed);
    if !stands.any(|one| one.machine == made) {
        return Err(Unsaid::NotMade);
    }
    kept.said(hours, &jiff::Zoned::now())
        .map_err(|error| Unsaid::Unread(error.to_string()))
}
