//! An act a machine beside may ask, where its machine says so
//! (`beside`): what refuses one whose row doesn't.
//!
//! Where no person works a node runs an act that its link's end let
//! a machine beside it ask ([`crate::node`]). That machine is proved
//! by its link and by nothing of its sessions, any of which asks in
//! its name. So an act isn't every such machine's to ask because its
//! machine declares it: one that sets its machine aside from new
//! work, or spends for it, would be any session's on any machine
//! beside. The row says which acts are, and one that says nothing is
//! asked from beside by none.
//!
//! Where a person works nothing here is read: a link's end is judged
//! the person's there, and an act it hands on runs as any does.

/// Lets `from`, a machine beside `machine`, ask the act `name` that
/// `machine` declares, where its row `says` a machine beside may.
///
/// # Errors
///
/// Where the row doesn't say so: that the act runs for no machine
/// beside, what would mend it, whose that is to bring about and who
/// is told ([`super::TELLS`]). No ask from there mends it, so it
/// names none to make.
pub fn lets(machine: &str, name: &str, says: bool, from: &str) -> Result<(), String> {
    if says {
        return Ok(());
    }
    Err(format!(
        "{machine} runs its act {name} for no machine beside it, and {from} is one, so \
         nothing is run. What mends it is its row saying \"beside\": true, in {machine}'s \
         configuration, which is for whoever keeps {machine} to bring about. No ask from \
         a machine beside {machine} runs {name} there until then: {}",
        super::TELLS
    ))
}
