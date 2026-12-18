//! The words that open, from a terminal here, the session a stub's
//! row is of: a session held on a machine no link of this node's
//! reaches, so nothing here joins it, where the node that told the
//! stub does reach it and opens it for a plain login of its own
//! (`mycelium attach --on MACHINE ID --through-here`), or for a
//! link key pinned there, which reads the same ask without that
//! last word and no other.
//!
//! A stub told whole says what joins its session
//! ([`crate::link::stubs`]): `joins`, an object that says `held`,
//! the id its machine's holder keeps it by, and no other word. One
//! that is no object, says any word beside, or says a hold that is
//! no id a holder gives is read as none, and its row stands with no
//! words to open it.
//!
//! The words name the machine and the hold, so they join no hold of
//! this machine's whatever id it keeps: they ask the node that told
//! the stub, in the words this node's dial says run a command
//! there, to join that hold by what its own node says reaches the
//! machine. They join again here each time the way drops, as the
//! words of any session elsewhere do.
//!
//! A dial over SSH is let in there by a pinned key, so its ask is
//! the one such a key reads; a provider's program runs a plain
//! command, which says `--through-here`. Which it is is read off
//! the program the dial's words run, as `attach --through` reads
//! it.

use std::path::Path;

use serde_json::Value;

use crate::hold::{self, start};
use crate::{rejoin, ssh};

/// The word a stub says what joins its session in.
const JOINS: &str = "joins";

/// The one word a stub's `joins` says: its hold's id.
const HELD: &str = "held";

/// The hold `body`, a stub, says its session is held as on its own
/// machine: none where its `joins` is no object, says any word
/// beside `held`, or names what is no id a holder gives.
pub(super) fn held(body: &Value) -> Option<&str> {
    let joins = body.get(JOINS)?.as_object()?;
    let held = joins.get(HELD)?.as_str()?;
    (joins.len() == 1 && hold::is_an_id(held)).then_some(held)
}

/// How this node's link with a machine says a command is run
/// there: given the machine and the command's words.
pub(super) type Runs<'link> = &'link dyn Fn(&str, &[String]) -> Vec<String>;

/// The words that open, from a terminal here in `realm`, the
/// session held as `held` on `machine`, through `teller`, the
/// machine whose node told its stub, given `there`, how this
/// node's link says a session there is joined. None where
/// `machine` is shaped as no machine's name: it is a stub's word,
/// and one of the command the teller runs.
pub(super) fn words(
    realm: &str,
    (machine, held): (&str, &str),
    (teller, there): (&str, Runs<'_>),
) -> Option<Vec<String>> {
    if !ssh::shaped_as_a_machine(machine) {
        return None;
    }
    let keyed = [
        "mycelium", "--realm", realm, "attach", "--on", machine, held,
    ];
    let keyed: Vec<String> = keyed.into_iter().map(str::to_owned).collect();
    // A way that says it dropped wraps what it is given in a join
    // again of the teller's own, which this ask is none of: the wrap
    // is taken off, and the ask is wrapped as a join of the hold.
    let asked = |asks: &[String]| {
        let said = there(teller, asks);
        let wrap = rejoin::served(teller, asks, Vec::new());
        said.strip_prefix(wrap.as_slice()).unwrap_or(&said).to_vec()
    };
    let way = asked(&keyed);
    let program = way.first().map(Path::new).and_then(Path::file_name);
    let way = if program.is_some_and(|program| program == "ssh") {
        way
    } else {
        let plainly = keyed.into_iter().chain(["--through-here".to_owned()]);
        asked(&plainly.collect::<Vec<_>>())
    };
    Some(rejoin::served(
        machine,
        &start::attach_here(realm, held),
        way,
    ))
}
