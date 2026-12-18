//! A machine's records as its claim is let go by a store that writes
//! what moved in its claims together, and whether the file of what
//! moved is written then.
//!
//! A link ends with its claim. Each of its machine's records is
//! written whole as it now says, so a link apart that claims the
//! machine next reads records that say everything. The file of what
//! moved waits its turn. Written for each claim let go, it was made
//! anew 64 times by one laptop's node in six minutes that ended as
//! the node stopped, which ends each of its links, where its turn
//! alone would have made it twelve times. What the file holds of a
//! record written whole since follows another whole than the one
//! lying there, and every reader passes such a word over
//! ([`super::Since::over`]), so the file left as it lies says
//! nothing of that machine that is read.
//!
//! The file is written at once where waiting would leave a reader
//! wrong or a file behind. A record may have come back to what its
//! whole says since the file was last written: the word the file
//! holds of it follows the very whole that lies there, and a reader
//! would lay it over. A record may not have been settled. And where
//! nothing is said of any machine any more the file is taken away,
//! so a node that stops in order, which ends every link, leaves
//! none.
//!
//! Known wrong: until the file is next written, a record that
//! another store writes whole in the very bytes a word of the file
//! follows is read by a store apart with that word laid over it. A
//! list of what is older than the hour can come back to such bytes.
//! The hour's record says when it was listed, a mark and a tally
//! say a time and a machine's record says when it was measured, so
//! those don't.

use std::io;

use super::super::held_pair::HELD;
use super::super::{Folders, HELD_LONG, SAID, read_plain};
use super::{SMALL, named};

/// Each of `machine`'s five records, by its file's name.
fn records_of(machine: &str) -> impl Iterator<Item = String> {
    let endings = [HELD_LONG, HELD, SAID].into_iter().chain(SMALL);
    endings.map(move |ending| format!("{machine}{ending}"))
}

impl Folders {
    /// Whether anything is held of `machine`'s records: said of one
    /// since its whole, or kept of what it holds back.
    fn says_of(&self, machine: &str) -> bool {
        self.held_keeps.pair(machine).is_some()
            || records_of(machine).any(|file| self.together.says(&file))
    }

    /// Whether the file of what moved, as it was last written, holds
    /// a word of one of `machine`'s records that follows the whole
    /// lying there, which a reader lays over it. A record that isn't
    /// there has none laid over it, and one that can't be read is
    /// taken as followed.
    fn filed_over(&self, machine: &str) -> bool {
        records_of(machine).any(|file| {
            let Some(follows) = self.together.filed(&file) else {
                return false;
            };
            match read_plain(&self.claims.join(&file)) {
                Ok(whole) => named(&whole) == follows,
                Err(error) => error.kind() != io::ErrorKind::NotFound,
            }
        })
    }

    /// Settles `machine`'s records as its claim is let go, and
    /// leaves the file of what moved to its turn but where the
    /// module's own note says it is written at once. A claim let go
    /// that nothing was said under writes nothing, as one taken for
    /// the moment of a look is each second.
    pub(in crate::store::folders) fn unclaimed(&self, machine: &str) {
        let said = self.says_of(machine);
        let settled = self.settle(machine);
        let at_once =
            said && (settled.is_err() || self.together.says_nothing() || self.filed_over(machine));
        let written = if at_once {
            self.write_together()
        } else {
            Ok(())
        };
        if let Err(why) = settled.and(written) {
            said!("what moved in the claims isn't written as a link ends: {why}");
        }
        self.write_due();
    }
}
