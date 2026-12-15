//! The asks for a session's entries a worker socket refused, as
//! the node counts them for its log: each case counts at instants
//! it names, so none waits out a minute.

use std::ops::Range;
use std::time::{Duration, Instant};

use crate::node::entries::Turns;

/// The hold the cases of one hold ask in.
const ASKS_IN: &str = "5e551011";

/// The hold numbered `n`, in the shape of a hold's id.
fn hold(n: usize) -> String {
    format!("{n:08x}")
}

/// What the log says of an ask refused in `hold` as its minute
/// begins with nothing counted before it.
fn first(hold: &str) -> String {
    format!("an ask for a session's entries made in {hold} was refused")
}

/// What the log says of the `asks`, in its own words for how many,
/// made in `holds`, in its own words too, that no line of their
/// own could be said of.
fn summed(asks: &str, holds: &str) -> String {
    format!("{asks} for a session's entries, made in {holds} refused since the log last said so")
}

/// The lines the log is due as `node` counts an ask refused in
/// `hold`, `at` an instant, in the order they are said.
fn refused_at(node: &Turns, hold: &str, at: Instant) -> Vec<String> {
    node.refused.counted(hold, at)
}

/// Counts in `node` an ask refused in each hold numbered in
/// `holds`, `at` an instant, and answers every line the log was
/// due for them, in order.
fn refused_in_each(node: &Turns, holds: Range<usize>, at: Instant) -> Vec<String> {
    let due = holds.flat_map(|n| refused_at(node, &hold(n), at));
    due.collect()
}

// A hold that is refused every two seconds would write thirty
// lines a minute. The log says one line of it, counts what it is
// refused for a minute after, and says the count beside its next
// line, so the minute is over at sixty seconds and not before.
#[test]
fn a_hold_is_said_once_and_its_asks_within_the_minute_are_counted_beside_its_next_line() {
    let node = Turns::default();
    let began = Instant::now();

    let due = [0, 1, 59_999, 60_000, 60_001]
        .map(|after| refused_at(&node, ASKS_IN, began + Duration::from_millis(after)));

    assert_eq!(
        due,
        [
            vec![first(ASKS_IN)],
            vec![],
            vec![],
            vec![format!(
                "{}, and 2 more since the log last said so",
                first(ASKS_IN)
            )],
            vec![],
        ],
        "wanted one line, nothing for a minute, then a line with the two counted beside it"
    );
}

// Two asks can read the clock in one order and count in the other,
// so an ask can be counted at an instant before its hold's line.
// It is one more of that minute and no line of its own.
#[test]
fn an_ask_counted_at_an_instant_before_its_holds_line_is_one_more_of_its_minute() {
    let node = Turns::default();
    let before = Instant::now();
    let began = before + Duration::from_secs(10);

    let line = refused_at(&node, ASKS_IN, began);
    let earlier = refused_at(&node, ASKS_IN, before);
    let next = refused_at(&node, ASKS_IN, began + Duration::from_secs(60));

    assert_eq!(line, [first(ASKS_IN)], "wanted the hold's first line");
    assert_eq!(
        earlier, [""; 0],
        "wanted no line of an ask counted before its hold's line"
    );
    assert_eq!(
        next,
        [format!(
            "{}, and 1 more since the log last said so",
            first(ASKS_IN)
        )],
        "wanted the earlier ask counted beside the hold's next line"
    );
}

// A hold that asks no more has no next line to carry its count.
// The count is said as the next ask of any hold is refused once
// its minute is over, the hold said longest ago first, whatever
// order they asked in since, in the words of one ask or of many.
// A hold with nothing counted is let go with no line, and each
// begins anew at its next ask.
#[test]
fn a_hold_that_asks_no_more_has_its_count_said_as_another_holds_ask_is_refused() {
    let node = Turns::default();
    let began = Instant::now();
    let at = |secs| began + Duration::from_secs(secs);
    let (heron, kite, gull, tern) = (hold(1), hold(2), hold(3), hold(4));
    for (asked_in, secs) in [
        (&heron, 0),
        (&kite, 1),
        (&kite, 2),
        (&heron, 3),
        (&heron, 4),
        (&gull, 5),
    ] {
        refused_at(&node, asked_in, at(secs));
    }

    let due = refused_at(&node, &tern, at(70));
    let anew = refused_at(&node, &heron, at(71));

    assert_eq!(
        due,
        [
            format!(
                "2 asks for a session's entries made in {heron} were refused since the log last \
                 said so"
            ),
            format!(
                "1 ask for a session's entries made in {kite} was refused since the log last \
                 said so"
            ),
            first(&tern),
        ],
        "wanted each count said, the hold said longest ago first, then the ask's own line"
    );
    assert_eq!(
        anew,
        [first(&heron)],
        "wanted a hold whose count was said to begin anew, nothing counted beside its line"
    );
}

// A session can begin holds, so a pace kept by the hold alone is
// bounded only by how many holds there are. Sixteen lines are said
// within any minute over all holds. An ask whose line would be one
// more is summed, an ask of a hold already summed is counted for
// that hold's own line, and the sum is said in one line as soon as
// a line said a minute ago makes way, in the words of one or many.
#[test]
fn no_more_than_sixteen_lines_are_said_in_a_minute_and_the_asks_past_them_are_summed() {
    let node = Turns::default();
    let began = Instant::now();
    let at = |millis| began + Duration::from_millis(millis);
    let lines: Vec<_> = (0..16_u8)
        .flat_map(|n| refused_at(&node, &hold(n.into()), at(n.into())))
        .collect();

    let past = [(16, 1_000), (17, 2_000), (16, 3_000), (18, 59_999)]
        .map(|(n, millis)| refused_at(&node, &hold(n), at(millis)));
    let made_way = refused_at(&node, &hold(19), at(60_000));
    let again = refused_at(&node, &hold(19), at(60_001));

    assert_eq!(
        lines,
        (0..16).map(|n| first(&hold(n))).collect::<Vec<_>>(),
        "wanted a line of each of sixteen holds"
    );
    assert_eq!(
        past,
        [vec![], vec![], vec![], vec![""; 0]],
        "wanted no line of an ask past sixteen within the minute"
    );
    assert_eq!(
        made_way,
        [summed("3 more asks", "3 holds, were")],
        "wanted the three holds' first asks summed in the one line that could be said"
    );
    assert_eq!(
        again,
        [summed("1 more ask", "1 hold, was")],
        "wanted the one ask summed since said as the next line made way"
    );
}

// A count let go while no line may be said joins the sum, and its
// hold is kept until the sum is said, so a hold whose count joined
// the sum and that then asks again is one hold of the sum, not two.
#[test]
fn a_count_let_go_while_no_line_may_be_said_is_summed_and_its_hold_counted_once() {
    let node = Turns::default();
    let began = Instant::now();
    let at = |secs| began + Duration::from_secs(secs);
    let heron = hold(90);
    refused_in_each(&node, 0..16, began);
    refused_at(&node, &heron, at(1));
    refused_at(&node, &heron, at(2));
    let filled = refused_in_each(&node, 20..35, at(60));

    let let_go = refused_at(&node, &hold(40), at(61));
    let asked_again = refused_at(&node, &heron, at(62));
    let said = refused_at(&node, &hold(41), at(120));

    assert_eq!(
        filled.len(),
        16,
        "wanted the sum of the first minute and fifteen holds' lines to fill the second"
    );
    assert_eq!(
        [let_go, asked_again],
        [vec![], vec![""; 0]],
        "wanted no line while sixteen were said within the minute"
    );
    assert_eq!(
        said,
        [summed("3 more asks", "2 holds, were"), first(&hold(41))],
        "wanted the hold whose count joined the sum counted once among its holds"
    );
}

// Sixty-four holds are remembered. One more pushes out the hold
// whose minute began first, whenever it last asked, and that
// hold's count is let go as it leaves, so no refused ask goes
// unsaid: here into the sum, since no line may be said. Asking
// again, it begins anew.
#[test]
fn no_more_than_sixty_four_holds_are_remembered_and_one_pushed_out_has_its_count_let_go() {
    let node = Turns::default();
    let began = Instant::now();
    let at = |millis| began + Duration::from_millis(millis);
    let first_said = hold(0);
    refused_in_each(&node, 0..1, began);
    refused_in_each(&node, 1..16, at(1_000));
    refused_in_each(&node, 16..64, at(2_000));
    refused_at(&node, &first_said, at(2_500));

    let one_more = refused_at(&node, &hold(64), at(3_000));
    let said = refused_at(&node, &first_said, at(61_000));

    assert_eq!(
        one_more, [""; 0],
        "wanted no line of the hold past sixty-four or of the one it pushed out"
    );
    assert_eq!(
        said,
        [summed("50 more asks", "50 holds, were"), first(&first_said)],
        "wanted the pushed-out hold's count in the sum beside the forty-nine first asks, and \
         the hold begun anew"
    );
}

// A hold is remembered by its id and named by it in each line, so
// an id of any length would make both as long as it liked. One of
// sixty-four letters and digits is counted, and one a byte longer
// or of any other byte is counted by nothing: no line then, and
// none beside a later one.
#[test]
fn a_hold_whose_id_is_in_no_ids_shape_is_counted_by_nothing() {
    let node = Turns::default();
    let began = Instant::now();
    let (longest, longer) = ("k".repeat(64), "k".repeat(65));

    let counted = refused_at(&node, &longest, began);
    let past = [longer.as_str(), "../5e551011", ""].map(|hold| refused_at(&node, hold, began));
    let next = refused_at(&node, &longer, began + Duration::from_secs(60));

    assert_eq!(
        counted,
        [first(&longest)],
        "wanted a hold of sixty-four letters counted"
    );
    assert_eq!(
        past,
        [vec![], vec![], vec![""; 0]],
        "wanted no line of a hold whose id is longer, names a path or is empty"
    );
    assert_eq!(
        next, [""; 0],
        "wanted nothing remembered of a hold whose id is in no id's shape"
    );
}

// Each connection is answered by a copy of the node's state. The
// copies count into one memory, so a hold refused on one
// connection and then on another is said once.
#[test]
fn every_copy_of_a_nodes_turns_counts_refused_asks_into_the_one_memory() {
    let node = Turns::default();
    let copy = node.clone();
    let began = Instant::now();

    let line = refused_at(&node, ASKS_IN, began);
    let on_the_copy = refused_at(&copy, ASKS_IN, began + Duration::from_secs(1));

    assert_eq!(line, [first(ASKS_IN)], "wanted the hold's first line");
    assert_eq!(
        on_the_copy, [""; 0],
        "wanted an ask counted on a copy to be one more of the hold's minute"
    );
}
