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

/// Where every ureq agent net builds begins: one taking no proxy from the
/// environment, as ureq's own default takes one from `HTTP_PROXY` and the
/// like. Every box net asks is on the home network, so a proxy would
/// only answer in its place: the switch's status pages, and the TV's
/// proof, its apps and an act sent to one, while the checks judged the
/// box at the address. Redirects and timeouts are each caller's to set.
pub fn unproxied() -> ConfigBuilder<AgentScope> {
    ureq::Agent::config_builder().proxy(None)
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
