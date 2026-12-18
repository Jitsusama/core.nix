//! What a head is told where a move of main has it weighed again,
//! and the word each such move is kept under (`apart.rs`). Each line
//! opens with the two mains. One that carries more than the next
//! line does ends on what follows for the head: it is weighed
//! again, that gate with it or with what is asked of it, or, of an
//! ask's last weighing, nothing. A stop by a path ends on what
//! stopped the yes: the next line says the head is weighed again,
//! or to ask again, and said twice it read as two things.

use crate::ready::harness::met::Met;
use crate::ready::merged::held::recount::{Counted, uncounted};
use crate::ready::plainly;
use crate::state::short;

/// The word a move of main is kept under where it came under a
/// weighing one of whose gates judged nothing of the head.
pub const UNJUDGED: &str = "leant";

/// The word a move of main is kept under where something other than
/// the harness's gate or a gate that judged nothing stopped the yes:
/// a path, a merge git can't make, a name of a path taken away, a
/// held count made again past a move of the figures.
pub const STOPPED: &str = "stopped";

/// What stops a yes where git makes no tree of the head and main.
/// Two that conflict are the usual cause, and a git that failed
/// another way reads the same here (`merged_tree`), so the line
/// says what is known: the weighing made again says which it was
/// and what the head is to do.
pub(super) const CLASH: &str = "git made no merge of the head and it, as where the two conflict";

/// What stops a yes where `page`, which both moved, lies in a
/// crate.
pub(super) fn shared_in_a_crate(page: &str) -> String {
    // A path is the tree's own text.
    format!(
        "both moved the page {}, which lies in a crate, whose build or suite may read it",
        plainly(page)
    )
}

/// What the held counts, made again as `counted` past a move of the
/// file of figures, say of a yes that stands, or `Err` with what
/// stops it, as the head is told it: a count the head raises over
/// its figure, and, under a head that `heads` says moves the
/// figures itself, a count that couldn't be made. Past a move of
/// main's alone such a count leaves the yes standing and said
/// uncounted, as a kept yes is: main's own run counts every head,
/// and a head that moves the figures is the one nothing else read
/// against the main that is.
pub(super) fn counts_said(heads: bool, counted: Counted) -> Result<String, String> {
    match counted {
        Counted::Stands(said) => Ok(said),
        Counted::Unmade(said) if heads => Err(format!(
            "{said}; the head moves the figures every head is held to, so no yes stands \
             uncounted for it"
        )),
        Counted::Unmade(said) => Ok(uncounted(&said)),
        Counted::Crossed(why) => Err(format!(
            "the held counts, made again at what the head lands as on it, stop the yes: {why}"
        )),
    }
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
pub(super) fn stopped_line(why: &str, (at, is): (&str, &str)) -> String {
    format!(
        "origin's main moved from {} to {} while this was weighed and {why}",
        short(at),
        short(is)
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
