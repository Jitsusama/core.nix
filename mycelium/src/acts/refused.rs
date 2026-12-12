//! What refuses an act for what its machine's declaration is: one
//! that isn't taken, and one that names no act of the name asked,
//! with the rows of it the node leaves out.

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

/// The first [`SAID_MOST`] of `names` as a refusal says them, in the
/// order they come, then how many more there are.
fn listed<'a>(names: impl ExactSizeIterator<Item = &'a str>) -> String {
    let all = names.len();
    let said: Vec<&str> = names.take(SAID_MOST).collect();
    let more = match all - said.len() {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    format!("{}{more}", said.join(", "))
}

/// What refuses the act `name` on `machine`, which declares `all` and
/// none of that name: the names it does declare, the first
/// [`SAID_MOST`] as they sort, then the ask that works for one of
/// them, its name left for the asker to choose, so no session runs an
/// act nobody chose; where it declares none no ask works, so it says
/// what would mend that, whose it is and who is told ([`TELLS`]).
///
/// `unread` are the names it declares in rows its node leaves out for
/// a cause it says, as they sort. They are no acts to ask, and the
/// machine declares them: so they are said apart, after the acts read
/// and before the ask that works, which a refusal an ask mends ends
/// by and which is then said of the acts its node reads; and where no
/// row is read they are said in place of «declares no acts», which is
/// false of such a machine. Either way it says an ask for one of them
/// is told what its row holds, which is where the cause is said.
pub(super) fn undeclared(
    machine: &str,
    name: &str,
    all: &BTreeMap<String, Act>,
    unread: &[&str],
) -> String {
    let left_out = listed(unread.iter().copied());
    match (all.is_empty(), unread.is_empty()) {
        (true, true) => format!(
            "{machine} declares no acts, so none named {name}. What mends it is \
             {machine}'s configuration declaring one, which is for whoever keeps \
             {machine} to bring about. No ask runs an act there until then: {TELLS}"
        ),
        (true, false) => format!(
            "{machine} declares no act named {name}, and its node reads none of the acts \
             it does declare: {left_out}. What mends it is {machine}'s configuration \
             declaring each as its node reads it, which is for whoever keeps {machine} to \
             bring about; an ask for one of those by its name says what its row holds. \
             No ask runs an act there until then: {TELLS}"
        ),
        (false, true) => format!(
            "{machine} declares no act named {name}; it declares: {}; ask one of those \
             by its name, as `mycelium act NAME --on MACHINE`",
            listed(all.keys().map(String::as_str))
        ),
        (false, false) => format!(
            "{machine} declares no act named {name}; it declares: {}. It declares these \
             too, in rows its node doesn't read, so none of them is run, and an ask for \
             one says what its row holds: {left_out}. Ask one its node reads by its \
             name, as `mycelium act NAME --on MACHINE`",
            listed(all.keys().map(String::as_str))
        ),
    }
}
