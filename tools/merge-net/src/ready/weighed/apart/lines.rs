//! What a head is told where a move of main has it weighed again,
//! and the word each such move is kept under (`apart.rs`). Each line
//! opens with the two mains and ends on what follows for the head:
//! it is weighed again, or, of an ask's last weighing, nothing, the
//! next line telling it to ask again.

use crate::ready::harness::met::Met;
use crate::ready::plainly;
use crate::state::short;

/// The word a move of main is kept under where it came under a
/// weighing one of whose gates judged nothing of the head.
pub const UNJUDGED: &str = "leant";

/// The word a move of main is kept under where something other than
/// the harness's gate or a gate that judged nothing stopped the yes:
/// a path, a merge git can't make, a name of a path taken away.
pub const STOPPED: &str = "stopped";

/// What stops a yes where git merges the head and main only with a
/// conflict: no tree lands of the two, and the weighing made again
/// says what the head is to do.
pub(super) const CLASH: &str = "git merges the head and it only with a conflict";

/// What stops a yes where one of `pages`, which both moved, lies in
/// a crate.
pub(super) fn shared_in_a_crate(pages: &[String]) -> String {
    // A path is the tree's own text.
    format!(
        "of the pages both moved ({}) one lies in a crate, whose build or suite may read it",
        plainly(&pages.join(", "))
    )
}

/// What follows for a head main's move to `is` stopped: nothing is
/// said of an ask's `last` weighing.
fn again(is: &str, last: bool) -> String {
    if last {
        String::new()
    } else {
        format!("; so the head is weighed again at {}", short(is))
    }
}

/// What is told of a head weighed again past main's move from `at`
/// to `is` because the gate for `of` judged nothing in its weighing,
/// said as [`met_line`] is.
pub(super) fn leant_line(of: &str, (at, is): (&str, &str), last: bool) -> String {
    let then = if last { "" } else { ", that gate with it" };
    format!(
        "origin's main moved from {} to {} while this was weighed, and in that weighing \
         the gate for {of} judged nothing{}{then}",
        short(at),
        short(is),
        again(is, last)
    )
}

/// What is told of a head whose yes main's move from `at` to `is`
/// stopped, `why`: until 17 December such a head heard only that
/// main moved, so nobody could tell which of main's files had every
/// head in flight weighed again.
pub(super) fn stopped_line(why: &str, (at, is): (&str, &str), last: bool) -> String {
    format!(
        "origin's main moved from {} to {} while this was weighed and {why}{}",
        short(at),
        short(is),
        again(is, last)
    )
}

/// What is told of a head of the harness's that main's move from
/// `at` to `is` met, `how`: said before the line that says the head
/// is weighed again, or, of a weighing that is its ask's `last`,
/// that it is to be asked again. It promises nothing of what that
/// weighing asks: one made past a main that moved the harness's
/// folder refuses the gate's pass, and the writer gates again.
/// Where the harness's gate asks nothing of the head at that
/// weighing, the line doesn't send it there, and a head met by a
/// list that can't say is told what ends such meetings.
pub(super) fn met_line(how: &Met, (at, is): (&str, &str), last: bool) -> String {
    let asked = if last || !how.asks() {
        ""
    } else {
        ", and that weighing says what is asked of you"
    };
    let cure = how
        .cure()
        .map_or_else(String::new, |cure| format!(". {cure}"));
    format!(
        "origin's main moved from {} to {} while this was weighed and met the harness's \
         gate: {}{}{asked}{cure}",
        short(at),
        short(is),
        how.said(),
        again(is, last)
    )
}
