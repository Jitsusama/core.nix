//! Where a sprout that says why its session stays may start, at
//! either socket of the node: on a machine a person works at, which
//! its start names, and nowhere else.
//!
//! The why is for a session that must not leave the machine it
//! starts on. Only a machine a person works at sends its sessions
//! away and keeps the ones that say why they stay; a machine made to
//! work is emptied whole, whatever a session on it says, so a why
//! said there would promise what nothing keeps. And a sprout left to
//! placement names no machine for its session to stay on. So the
//! node judges one thing by the word, where its start lands, and
//! reads no letter of the why itself: it keeps none, counts none and
//! holds nothing of one between asks.

use super::{DeskStart, Shared};
use crate::placement::Need;
use crate::store::Store;
use crate::wire::Start;

/// The machine `start` names for its work to begin on, where it
/// names one: the one its sprout named, or this one where its folder
/// keeps it here. None where placement chooses.
fn lands_on(start: &Start) -> Option<&str> {
    start.work.needs.iter().find_map(|need| match need {
        Need::Machine(on) => Some(on.as_str()),
        _ => None,
    })
}

impl<S: Store> Shared<S> {
    /// What refuses the `start` a sprout at the node's own socket
    /// makes, once it is judged and before it is asked: where the
    /// node asks it itself for what a desk was `fed`, that its
    /// first words can't be told so ([`DeskStart::untold`]), which
    /// are then told it; and where its sprout says why its session
    /// `stays`, that it lands where nothing keeps one
    /// ([`Self::stays_refused`]), by the machine the start names
    /// ([`lands_on`]) and the name, `once`, it is asked under.
    pub(super) fn start_refused(
        &self,
        fed: Option<&DeskStart>,
        start: &mut Start,
        stays: bool,
        once: Option<&str>,
    ) -> Option<String> {
        let untold = DeskStart::untold(fed, &mut start.command, &self.machine);
        let unkept = || stays.then(|| self.stays_refused(lands_on(start), once));
        untold.or_else(|| unkept().flatten())
    }

    /// What refuses a sprout that says why its session stays, where
    /// its start lands on `on`, or on whichever machine placement
    /// chooses where it names none: nothing where `on` is a machine
    /// a person works at. This machine is one unless it was made to
    /// work ([`Self::is_made`]), and another is one where a link
    /// spoke of it since this node began and it is no worker by
    /// what it declares ([`Self::is_the_persons_own`]): a machine
    /// this node can't read so is refused, since a why said where
    /// nothing keeps it is worse than none. The one sentence says
    /// which it is and ends on what its asker can do.
    ///
    /// Nothing either where the sprout is asked again under a name,
    /// `once`, that this node holds a start by
    /// ([`Self::name_held`]): it is answered that start, which was
    /// judged as it began, and what the node reads of a machine now
    /// takes no session back.
    pub(in crate::node) fn stays_refused(
        &self,
        on: Option<&str>,
        once: Option<&str>,
    ) -> Option<String> {
        let here = &self.machine;
        let none = match on {
            _ if self.name_held(once) => return None,
            None => "this sprout names no machine".to_owned(),
            Some(on) if on == here && !self.is_made() => return None,
            Some(on) if on != here && self.is_the_persons_own(on) => return None,
            Some(on) => format!("reads {on} as none"),
        };
        Some(format!(
            "{here} starts a session that says why it stays only on a machine a person works \
             at, and {none}, so nothing was started: name one with --on, or leave `stays` out"
        ))
    }
}
