//! A run and the input it came with that disagree, and what a log
//! has said of runs refused so.
//!
//! Only a node's own code can ask a run so, and each is answered
//! where it is asked. Whoever asks names the machine, so what the log
//! says is bounded by more than once a machine: [`Said`] holds the
//! machines it was said of, and a process keeps one for its whole
//! life.

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

use super::{asked_with_input_unfed, asked_with_no_input};

/// How a run to be asked of another machine and the input it came
/// with disagree. Only this node's own code can make either, so each
/// is answered where it is asked ([`Self::refused`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unmatched {
    /// The run says it is fed and came with no input.
    NoInput,
    /// The run doesn't say it is fed and came with input.
    NotFed,
}

/// The most machines a refusal of one kind is said of by name in the
/// log while the process runs ([`Unmatched::refused`]).
pub const MACHINES_SAID: usize = 16;

/// The most bytes of a machine's name such a line says, and that are
/// kept of it.
pub const NAME_SAID: usize = 64;

/// The machines each kind of refusal was said of in a log
/// ([`Unmatched::refused_as`]), each by the bytes of its name that
/// were said, and the one the closing line was said at: 17 a kind
/// at most, so 34, kept in memory alone.
#[derive(Debug, Default)]
pub struct Said(Mutex<BTreeSet<(Unmatched, String)>>);

impl Said {
    /// A log that has said nothing yet.
    #[must_use]
    pub const fn new() -> Self {
        Self(Mutex::new(BTreeSet::new()))
    }

    /// How many machines `kind` was said of before `name`, where the
    /// log is to say this one too, which it then holds: none where
    /// it has said `name` of that kind or has closed the kind. The
    /// list is held only to decide, so a log slow to write keeps no
    /// other refusal waiting on it.
    fn said_before(&self, kind: Unmatched, name: &str) -> Option<usize> {
        let mut said = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let of_this = said.iter().filter(|(of, _)| *of == kind).count();
        (of_this <= MACHINES_SAID && said.insert((kind, name.to_owned()))).then_some(of_this)
    }
}

/// What this process's log has said, kept until the process ends.
static SAID_OF: Said = Said::new();

impl Unmatched {
    /// How a run that says it is fed where `fed`, come with input
    /// where `input`, disagrees with it: none where they agree.
    #[must_use]
    pub const fn of(fed: bool, input: bool) -> Option<Self> {
        match (fed, input) {
            (true, false) => Some(Self::NoInput),
            (false, true) => Some(Self::NotFed),
            (true, true) | (false, false) => None,
        }
    }

    /// What the asker of such a run is answered, the run to be asked
    /// of `machine`, said first in the log where it is the first of
    /// its kind for that machine since the process started
    /// ([`Self::refused_as`], with what this process's log has said).
    #[must_use]
    pub fn refused(self, machine: &str) -> String {
        self.refused_as(&SAID_OF, machine)
    }

    /// What the asker of such a run is answered, the run to be asked
    /// of `machine`, said first in the log where it is the first of
    /// its kind for that machine that `said` holds. The asker names
    /// the machine, and nothing here knows yet whether a link reaches
    /// one of that name, so the log is bounded by more than once a
    /// machine: a name is said by its first [`NAME_SAID`] bytes,
    /// [`MACHINES_SAID`] machines a kind are said by name, the next
    /// by one closing line that says its kind, and those after it by
    /// nothing.
    #[must_use]
    pub fn refused_as(self, said: &Said, machine: &str) -> String {
        let mut name = crate::take::told::plain(machine);
        let cut = (0..=NAME_SAID.min(name.len()))
            .rev()
            .find(|at| name.is_char_boundary(*at));
        name.truncate(cut.unwrap_or(0));
        if let Some(of_this) = said.said_before(self, &name) {
            let how = match self {
                Self::NoInput => "says it is fed and came with no input",
                Self::NotFed => "does not say it is fed and came with input",
            };
            if of_this == MACHINES_SAID {
                said!(
                    "runs asked of more machines were refused here so, each as one that {how}; \
                     no more is said of them while this process runs"
                );
            } else {
                said!(
                    "a run to be asked of {name} was refused here and nothing was asked of \
                     it: it {how}, which only this node's own code can make; said once of \
                     {name} while this process runs"
                );
            }
        }
        match self {
            Self::NoInput => asked_with_no_input(machine),
            Self::NotFed => asked_with_input_unfed(machine),
        }
    }
}
