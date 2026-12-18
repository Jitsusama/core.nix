//! The membership of an end whose key was pinned to its machine's
//! name from a way passed on, which `../membership.rs` keeps apart
//! from itself for its length.

use super::{Hello, Membership, Pinned};

/// A membership whose far end a key proves ([`super::Proven`]), where
/// that key was pinned to its machine's name from a way passed on to this
/// one. Whatever lets keys in by the ways a machine keeps lets in the
/// key each way says under the name it says, and a way is the word of
/// whichever machine passed it on: a sibling may be the first to say
/// one under a name no machine holds. Such a key holds its far end to
/// that machine's word and no more, so what is rested on as one
/// machine's own word is asked over none ([`Membership::pinned`]);
/// all else it admits and proves as `by` does.
#[derive(Debug, Clone)]
pub struct FromAWay<M>(pub M);

impl<M: Membership> Membership for FromAWay<M> {
    fn hello(&self) -> Hello {
        self.0.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.0.admit(other)
    }

    fn proves(&self) -> bool {
        self.0.proves()
    }

    fn pinned(&self) -> Pinned {
        Pinned::FromAWay
    }

    fn keyed_to(&self) -> Option<&str> {
        self.0.keyed_to()
    }

    fn passed_on_by(&self) -> Option<&str> {
        self.0.passed_on_by()
    }

    fn withdrawn(&self) -> Option<String> {
        self.0.withdrawn()
    }
}
