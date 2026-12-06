//! What the daemon freezes a runaway writer through, whatever does it on
//! this platform.

/// What a writer is frozen as, named for it.
pub fn unit_for(pid: u32) -> String {
    format!("disk-guard-freeze-{pid}.scope")
}

/// Whose scope `unit` is, when it's one the guard names for a writer: a
/// name the guard never gives, such as a pid with a sign or a leading
/// nought, is nobody's.
pub fn pid_of(unit: &str) -> Option<u32> {
    let named = unit.strip_prefix("disk-guard-freeze-")?;
    let pid = named.strip_suffix(".scope")?.parse().ok()?;
    (unit_for(pid) == unit).then_some(pid)
}

/// What the daemon freezes and thaws through: a service manager, or a
/// stand-in for one.
pub trait Freeze {
    fn freeze(&mut self, unit: &str, pids: &[u32], description: &str) -> Result<(), String>;
    /// Freezes `unit` where it stands, a scope a failed freeze left.
    fn freeze_in_place(&mut self, unit: &str) -> Result<(), String>;
    fn thaw(&mut self, unit: &str) -> Result<(), String>;
    /// Whether the last call failed by a reply on the bus, as a unit the
    /// manager no longer has or one still freezing is refused, which came
    /// within its patience; one that ran it out, or lost the connection,
    /// may have waited it out. True to its word read straight after a
    /// thaw, one call: a freeze makes several, and a reply to its first
    /// may follow waits. A stand-in, and a bare freezer, say no, which
    /// counts a refusal as a wait: a writer put off a step, no cap lost.
    #[must_use]
    fn replied(&self) -> bool {
        false
    }
    /// Whether `unit` is frozen, or on its way there: what a freeze given
    /// up on, or a scope nothing remembers, is asked.
    fn frozen(&mut self, unit: &str) -> Result<bool, String>;
    /// Whether `unit` may be frozen, after a refused thaw or with no room
    /// to thaw: in any state but running, unless the manager no longer has
    /// it, as a scope collected once its writer ends is let go by that
    /// answer. Each manager says its own, as a
    /// default answering `frozen` would let a writer thawing go unsaid.
    fn may_be_frozen(&mut self, unit: &str) -> Result<bool, String>;
    /// The scopes the guard made that the manager still has, frozen or not.
    fn ours(&mut self) -> Result<Vec<String>, String>;
}
