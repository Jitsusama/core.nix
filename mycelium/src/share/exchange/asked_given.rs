//! One machine kept as given one quest on the asking of the machine
//! that made this one, beside what that machine says of every
//! machine it gave its quests ([`Places::sibling_given`]).
//!
//! The machine that made this one says which others it gave each
//! quest as its link looks, whole, and it looks into its own gifts
//! only once in some looks. It asks a carry to a machine only once
//! it gave that machine the quest, so its ask may come before its
//! word, by a quarter of a second where the gift was just made, and
//! a machine that waits for the word refuses to carry a session
//! that could go. The ask is that machine's word of the same gift,
//! so the machine asked keeps it as that word, by the steps that
//! keep the rest, and what its maker says next stands over it as
//! over any pair: a machine it doesn't name then is taken out.

use std::fs;
use std::io;

use super::{MOST_SIBLINGS, Places, SIBLING_GIVEN, is_quest, sibling_name};

/// What became of a gift that the machine that made this one said
/// by asking for it ([`Places::given_as_asked`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AskedGiven {
    /// The machine was kept as given the quest already, as that
    /// machine said it.
    Said,
    /// The machine is kept as given the quest by this asking.
    Kept,
    /// The machine named is none this one keeps as beside it: this
    /// one, the one that made it or no machine's mesh name; or no
    /// machine is kept as having made this one.
    NoneBeside,
    /// As many machines are kept as given the quest as one quest
    /// keeps, which this says, and the one named is none of them.
    Past(usize),
}

impl Places {
    /// Whether the end that made this machine said `word` of
    /// `machine` and `quest`, as [`Self::sibling_given`] reads it.
    pub(super) fn sibling_said(&self, machine: &str, quest: &str, word: &str) -> io::Result<bool> {
        if !sibling_name(machine) || !is_quest(quest) || !self.siblings_stand()? {
            return Ok(false);
        }
        self.sibling_marked(machine, quest, word)
    }

    /// Whether `machine` is kept as given `quest`, as
    /// [`Self::sibling_given`] reads it, for an asking of the machine
    /// that made this one, `here`, that says it was: where it isn't
    /// kept so, it is kept by that asking, the mark written as what
    /// that machine says of every pair is written
    /// ([`Self::keep_siblings_given`]), in a record that stands. Only
    /// a name that record would keep is kept: a machine's mesh name
    /// that is neither `here` nor the one that made it, under a
    /// quest's id, and no more machines a quest than that record
    /// keeps. The mark is read back before this answers that it
    /// stands, so one a link stands in for is none.
    ///
    /// # Errors
    ///
    /// When this machine can't say, as [`Self::sibling_given`]; and
    /// when the mark can't be written or doesn't read back as kept.
    /// Nothing is left that says the record wasn't kept: what this
    /// leaves short of a mark is folders, which name no pair.
    pub fn given_as_asked(&self, here: &str, machine: &str, quest: &str) -> io::Result<AskedGiven> {
        if machine == here || !sibling_name(machine) || !is_quest(quest) {
            return Ok(AskedGiven::NoneBeside);
        }
        if !self.siblings_stand()? || self.maker()?.as_deref() == Some(machine) {
            return Ok(AskedGiven::NoneBeside);
        }
        if self.sibling_marked(machine, quest, SIBLING_GIVEN)? {
            return Ok(AskedGiven::Said);
        }
        if self.given_beside_here(quest)? >= MOST_SIBLINGS {
            return Ok(AskedGiven::Past(MOST_SIBLINGS));
        }
        let pair = self.state.join("siblings").join(machine).join(quest);
        fs::create_dir_all(&pair)?;
        fs::write(pair.join(SIBLING_GIVEN), "")?;
        if self.sibling_marked(machine, quest, SIBLING_GIVEN)? {
            return Ok(AskedGiven::Kept);
        }
        let unkept = format!("siblings/{machine}/{quest}: its mark was written and reads as none");
        Err(io::Error::other(unkept))
    }

    /// How many machines this one keeps as given `quest`, by the
    /// marks [`Self::sibling_given`] reads.
    fn given_beside_here(&self, quest: &str) -> io::Result<usize> {
        let named = |error: &io::Error| io::Error::new(error.kind(), format!("siblings: {error}"));
        let machines = match fs::read_dir(self.state.join("siblings")) {
            Ok(machines) => machines,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
            Err(error) => return Err(named(&error)),
        };
        let mut given = 0;
        for machine in machines {
            let machine = machine.map_err(|error| named(&error))?.file_name();
            let Some(machine) = machine.to_str().filter(|name| sibling_name(name)) else {
                continue;
            };
            if self.sibling_marked(machine, quest, SIBLING_GIVEN)? {
                given += 1;
            }
        }
        Ok(given)
    }
}
