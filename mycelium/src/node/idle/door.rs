//! How a lane a notice lists is ended from the machine that tells of
//! it.

/// How a lane a notice lists is ended from the machine that tells of
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Door {
    /// `mycelium holds HELD end` here ends it.
    ByItsHold,
    /// Only its own ask ends it.
    Itself,
    /// Only its own ask ends it, and the hold its machine names isn't
    /// repeated: something of a hold on the telling machine bears that
    /// id, or that machine can't look, so it can't tell the id from
    /// a hold of its own, which an end asked there by it would end
    /// where one lives.
    ItselfUnnamed,
}
