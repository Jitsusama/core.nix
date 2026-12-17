//! An agent's sprout at the node's own socket that names no cell as
//! its asker and says nothing of the person.
//!
//! A session told nothing of who asked is told the person sprouted
//! it, and what it ends on is then the person's to answer. An agent's
//! process is not the person. So its sprout of words that names no
//! asker, and says neither that the person is behind it nor what they
//! typed or named, is asked as one a cell asks
//! ([`Shared::names_its_cell`]): the cell the node proves asks it, or
//! the one the sprout says it comes from. With neither it starts
//! nothing, and its refusal ends on how to say the cell.
//!
//! A sprout of a link alone stands as asked, since a cell's lane has
//! no first words for a link, and so does one that asks for no screen
//! of pi's, which a cell's lane can't be given. The sprout a node asks
//! itself for a desk is never read so: its session is told what it
//! was fed.

use super::Shared;
use crate::sprout::Seed;
use crate::store::Store;
use crate::wire::{By, Sprout};

/// Why an agent's sprout that says nothing of who asks starts nothing
/// where the node proves no cell's session asks it and it names no
/// cell it comes from.
const NO_CELL: &str = "an agent's sprout that says nothing of the person is told as a cell's \
                       ask, and this node proves no cell's session asks this one, so nothing \
                       was started: say the cell that asks with `--asker ADDRESS`";

impl<S: Store> Shared<S> {
    /// Lays on `asked`, where it is asked `by` an agent and says
    /// nothing of who asks ([`says_no_asker`]), the cell that asks it:
    /// the one this node proves asks ([`Self::asking_cell`]), else the
    /// one it says it comes from where that is a cell's address. One
    /// the person asks, and one that says who asks, stands as asked.
    ///
    /// # Errors
    ///
    /// In the words its asker hears, where no cell is proved to ask
    /// it and it names none it comes from.
    pub(super) async fn names_its_cell(&self, asked: &mut Sprout, by: By) -> Result<(), String> {
        if by == By::Person || !says_no_asker(asked) {
            return Ok(());
        }
        let proved = self.asking_cell(by).await.map(|(_, address)| address);
        let from = || (asked.from.clone()).filter(|from| crate::forage::is_address(from));
        asked.asker = Some(proved.or_else(from).ok_or(NO_CELL)?);
        Ok(())
    }
}

/// Whether `asked` says nothing of who asks it that a cell's lane
/// could be told in place of: it names no asker, says nothing of the
/// person, is of words, and asks for a session pi draws.
fn says_no_asker(asked: &Sprout) -> bool {
    let of_the_person =
        asked.behind || asked.typed.is_some() || asked.typed_here || !asked.persons_model.unsaid();
    let of_words = matches!(Seed::of(&asked.words), Seed::Words(_));
    asked.asker.is_none() && !of_the_person && of_words && !asked.screen.is_absent()
}
