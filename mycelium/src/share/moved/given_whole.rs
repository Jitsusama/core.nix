//! Who was given what, whole: every machine's marks read into one
//! table, by hypha and by machine, which every link of a state
//! reads its own hyphae of.
//!
//! Each link of a node named, for the hyphae it serves, the other
//! machines given each, and built for that its own sets of every
//! machine's marks: of a node with 47 links, 87 machines with
//! marks and 1,541 marks, each link asked 87 machines of each of
//! its hyphae and laid 1,541 names in sets of its own, at every
//! look that read the marks. The marks are the node's, the same
//! for every link, so they are read into this once and kept with
//! what the marks last said ([`super::Marks`]): a link looks its
//! hyphae up in it, and it is forgotten as a gift is heard to
//! move. It is never changed once made: a look reads the one it
//! took, whole, whatever is made meanwhile.
//!
//! It says which machines hold a hypha and not which write it:
//! that is read from what a mark holds, and a mark is opened as
//! any file is, so a pipe laid in one's place would hold the look
//! that made the table, and with it every link, where it holds
//! the one link that asks of that mark. A link asks it of the few
//! machines that hold its own hyphae, as it did.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::SystemTime;

/// Who was given what under one state, as its marks said when
/// this was made. A machine's marks were read whole into it where
/// `named` names the machine and `unsure` doesn't: of such a one,
/// `holds` says each hypha it holds and no other. Of any other
/// machine this says nothing, and the marks are asked.
#[derive(Debug, Default)]
pub(crate) struct Whole {
    /// When the gifts had last moved as the look that made this
    /// found it, before it read a mark: none where it found no
    /// time. A look that finds another time takes none of this.
    pub(crate) stamp: Option<SystemTime>,
    /// The hyphae each machine's marks name, by the machine's
    /// name, standing or not: a machine whose marks were listed
    /// whole is named though they name none, and one whose marks
    /// were listed in part by what was listed.
    pub(crate) named: Arc<BTreeMap<String, BTreeSet<String>>>,
    /// The machines whose mark of each hypha stands, by its id:
    /// those whose marks were listed whole.
    pub(crate) holds: BTreeMap<String, BTreeSet<String>>,
    /// The machines whose marks couldn't be listed whole: what
    /// they hold is not said here, and is asked of the marks
    /// themselves.
    pub(crate) unsure: BTreeSet<String>,
}
