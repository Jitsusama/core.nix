//! The words a start says of its session, held against its hold's
//! id from the moment this node mints the id.
//!
//! The book keeps a start's line once its holder has answered that
//! the hold began, and the hold's program runs from before then. A
//! session reads who started it once, as it starts, and nothing
//! orders that ask after the line: one asked in between found no
//! line, read no word and took itself for attended, or for real
//! work, so what it asked reached the person. The node knows both
//! words before it mints the id, since the start it was asked says
//! them, so it holds them against the id from then and answers from
//! them wherever the book keeps no line of the hold
//! ([`Starts::says`]).
//!
//! Only a start that says a word is held, and the book's line is
//! read first wherever one is kept, so this adds no word to a hold
//! the book speaks of. A hold the book never keeps a line of, as one
//! begun for a relay whose link proved nothing, is answered from
//! here for as long as it is among the newest [`MOST`] held. Nothing
//! here is written down: a node started again holds none, and its
//! book keeps the line of every hold that outlived it.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use super::{Kept, Starts};
use crate::wire::{Maker, Start};

/// The most holds whose words are held at once, the oldest let go
/// first: a start that failed once its id was minted is never
/// booked, so nothing else lets its words go.
const MOST: usize = 256;

/// What a start says of its session beside what it asks: that
/// nobody attends it, and that it is a rehearsal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Words {
    /// Whether nobody attends the session.
    pub unattended: bool,
    /// Whether the session is a rehearsal.
    pub rehearsal: bool,
}

impl Words {
    /// The words the book's line `kept` keeps of its start.
    fn kept(kept: &Kept) -> Self {
        Self {
            unattended: kept.unattended.said(),
            rehearsal: kept.rehearsal.said(),
        }
    }
}

/// The words of the newest holds minted under one, by each hold's
/// id, oldest first.
#[derive(Debug, Default)]
pub(super) struct Minted(Mutex<VecDeque<(String, Words)>>);

impl Minted {
    /// Holds `words` against the hold `id`, letting the oldest go
    /// past [`MOST`].
    fn hold(&self, id: &str, words: Words) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.push_back((id.to_owned(), words));
        if held.len() > MOST {
            held.pop_front();
        }
    }

    /// The words held against the hold `id`, and neither where none
    /// is.
    fn of(&self, id: &str) -> Words {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let found = held.iter().rev().find(|(held, _)| held == id);
        found.map(|(_, words)| *words).unwrap_or_default()
    }
}

/// A start about to begin its hold: the words it says, to be held
/// against the hold's id as that is minted, and who asked it, as
/// the log says of a rehearsal.
#[derive(Debug)]
pub struct Minting {
    words: Words,
    minted: Arc<Minted>,
    asker: Option<Maker>,
}

impl Minting {
    /// Holds this start's words against `id`, the id just minted
    /// for its hold, where it says either, and answers the id: the
    /// hold's program is begun only after, so no ask of that hold
    /// comes before its words are held. A hold begun as a rehearsal
    /// is said in the log, in a line that opens as every such line
    /// does, so what reads a machine's log counts them: with the
    /// hold's id, which its session's row says beside its address,
    /// and who asked the start.
    #[must_use]
    pub fn minted(&self, id: String) -> String {
        if self.words != Words::default() {
            self.minted.hold(&id, self.words);
        }
        if self.words.rehearsal {
            let asker = match &self.asker {
                Some(Maker::Cell(address)) => format!("the cell {address}"),
                Some(Maker::Person) => "the person".to_owned(),
                None => "nobody its start names".to_owned(),
            };
            said!("rehearsal starts: the hold {id} begins here as a rehearsal, asked by {asker}");
        }
        id
    }
}

impl Starts {
    /// What holds `start`'s words against the id of the hold it is
    /// about to begin ([`Minting::minted`]).
    #[must_use]
    pub fn mints(&self, start: &Start) -> Minting {
        let words = Words {
            unattended: start.unattended.said(),
            rehearsal: start.rehearsal.said(),
        };
        Minting {
            words,
            minted: Arc::clone(&self.minted),
            asker: start.asked.as_ref().map(|asked| asked.by.clone()),
        }
    }

    /// What the start of the hold `held` on `here` says of its
    /// session: the words of the newest line the book keeps of it
    /// ([`Starts::started`]), and, where it keeps none, those its id
    /// was minted under.
    #[must_use]
    pub fn says(&self, held: &str, here: &str) -> Words {
        let kept = self.started(held, here);
        kept.map_or_else(|| self.minted.of(held), |kept| Words::kept(&kept))
    }
}
