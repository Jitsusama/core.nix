//! What an end has said in its log of the asks it refused while its
//! link stands, which `mod.rs` keeps apart from itself for its
//! length. The other end chooses how often it asks, so the log says
//! each reason an ask is refused for once a link, and of the
//! arrivals refused as they are weighed no more than a few.

/// What an end has said in its log of the asks it refused while its
/// link stands, each kind of ask by itself.
#[derive(Default)]
pub(super) struct SaidRefused {
    /// The reasons it has said it refused an ask after an arrival
    /// or a regrow, each a bit ([`super::End::unbegun`],
    /// [`super::End::regrow`]).
    pub(super) once: u8,
    /// How many arrivals weighed before their carries it has said
    /// it refused ([`super::End::weigh`]).
    pub(super) weigh: u8,
    /// The reasons it has said it refused an ask, each a bit: how
    /// sessions stand, what they use ([`super::End::stands`]), and
    /// to join a window back.
    pub(super) stands: u8,
    /// The reasons it has said it refused a secret's value, each a
    /// bit ([`super::End::secret`]).
    pub(super) secret: u8,
    /// The reasons it has said it refused an ask to settle a carry,
    /// each a bit ([`super::End::settle`]).
    pub(super) settle: u8,
    /// The reasons it has said it refused an ask to lay a pass ahead,
    /// each a bit (`End::lay_ahead`).
    pub(super) lay_ahead: u8,
    /// The reasons it has said it refused an ask to take the scratch
    /// a carry left, each a bit (`End::settle_landed`).
    pub(super) settle_landed: u8,
    /// What it keeps of the other end's asks of the moves this
    /// machine holds: whether one is with its node, and the reasons
    /// it has said it refused one ([`super::End::moves_here`]).
    pub(super) moves: super::asks::moves::Asked,
    /// The reasons it has said it refused an ask whether a carry
    /// would land, each a bit (`End::lands`).
    pub(super) lands: u8,
}
