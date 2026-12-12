//! What refuses an act for what its machine's declaration is: one
//! that isn't taken, and one that names no act of the name asked.

use std::collections::BTreeMap;
use std::path::Path;

use super::{Act, TELLS};

/// The most names a refusal says of the acts a machine declares.
const SAID_MOST: usize = 16;

/// What refuses an act on `machine` whose declaration at `file` isn't
/// taken, for `why`: what would mend it, whose that is and who is told
/// ([`TELLS`]). A file that has given the node no answer yet is mended by
/// its disk answering, and any other by the configuration that lays it.
pub(super) fn untaken(file: &Path, why: &str, machine: &str) -> String {
    let mends = if why == crate::declared::UNANSWERED {
        format!(
            "the disk that file lies on answering {machine}'s node, which has read nothing \
             of it since it started"
        )
    } else {
        format!("{machine}'s configuration, which lays that file")
    };
    format!(
        "what {} declares can't name an act: {why}. What mends it is {mends}, and that is \
         for whoever keeps {machine} to bring about. No ask runs an act there until then: \
         {TELLS}",
        file.display()
    )
}

/// What refuses the act `name` on `machine`, which declares `all` and
/// none of that name: the names it does declare, the first
/// [`SAID_MOST`] as they sort, then the ask that works for one of
/// them, its name left for the asker to choose, so no session runs an
/// act nobody chose; where it declares none no ask works, so it says
/// what would mend that, whose it is and who is told ([`TELLS`]).
pub(super) fn undeclared(machine: &str, name: &str, all: &BTreeMap<String, Act>) -> String {
    if all.is_empty() {
        return format!(
            "{machine} declares no acts, so none named {name}. What mends it is \
             {machine}'s configuration declaring one, which is for whoever keeps \
             {machine} to bring about. No ask runs an act there until then: {TELLS}"
        );
    }
    let names: Vec<&str> = all.keys().take(SAID_MOST).map(String::as_str).collect();
    let more = match all.len() - names.len() {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    format!(
        "{machine} declares no act named {name}; it declares: {}{more}; ask one of those \
         by its name, as `mycelium act NAME --on MACHINE`",
        names.join(", ")
    )
}
