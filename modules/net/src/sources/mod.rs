//! The sources: each vendor's way of saying what its devices are, read
//! into net's words (model.rs) and kept whole beside them.

use ureq::config::ConfigBuilder;
use ureq::typestate::AgentScope;

pub mod airplay;
pub mod eero;
pub mod homekit;
pub mod hp;
pub mod modem;
pub mod samsung;
pub mod sony;
pub mod switch;

/// Where every agent net asks a box at home through begins: one taking no
/// proxy from the environment. ureq takes one from `HTTP_PROXY` and the
/// like by default, and every box net asks is on the home network, so a
/// proxy would only carry the switch's password, the TV's proof and its
/// act to a third box, which would answer for the one whose address the
/// check read.
pub fn at_home() -> ConfigBuilder<AgentScope> {
    ureq::Agent::config_builder().proxy(None)
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
