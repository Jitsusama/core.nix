//! The hands of a pass: the five steps taken in their order over a
//! [`Road`], once, and once more whole where only a whole pass can
//! stand next.

use super::{Asked, Outcome, Road};

/// Takes one pass of `of`'s scratch to its end over `road`, and once
/// more, holding the scratch whole, where the harness or the landing
/// says only such a pass can stand next.
pub fn pass(_road: &mut impl Road, _of: &Asked) -> Outcome {
    // No step is taken yet, and no pass is numbered nothing.
    Outcome::Stands(0)
}
