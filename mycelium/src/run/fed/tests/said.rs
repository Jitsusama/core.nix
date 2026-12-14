//! What a log says of runs refused for the input they came with,
//! counted by a list each case makes for itself.
//!
//! A process keeps one list of what its log has said for its whole
//! life, and every case of the program that is refused so writes to
//! it. A case here hands in a list of its own, so what it counts
//! starts from nothing whatever ran before it, and the log's lines
//! are read on the case's own thread.

use super::*;

/// How the log says a refusal of [`Unmatched::NotFed`].
const NOT_FED: &str = "it does not say it is fed and came with input";

/// How the log says a refusal of [`Unmatched::NoInput`].
const NO_INPUT: &str = "it says it is fed and came with no input";

/// What the log says once a kind, of the machine after its sixteenth.
const NO_MORE: &str = "runs asked of more machines were refused here so";

/// Refuses a run of `kind` for each of `machines` machines, counted
/// by `said`, each machine named by its place among them.
fn refused_for(kind: Unmatched, said: &Said, machines: usize) {
    for at in 0..machines {
        let _answered = kind.refused_as(said, &format!("gull-{at:02}"));
    }
}

/// How many lines the log said on this thread that hold `words`.
fn lines_holding(words: &str) -> usize {
    crate::lines::said_holding(words).len()
}

// The sixteen machines a log names are sixteen of each kind, not
// sixteen between the two: a log that closed one kind still names
// the other's first sixteen, and closes that kind with a line of its
// own. So the two kinds write 34 lines between them and no more,
// however many machines an asker names.
#[test]
fn a_log_names_sixteen_machines_of_each_kind_and_closes_each_kind_once() {
    let said = Said::new();
    let asked = MACHINES_SAID + 3;
    refused_for(Unmatched::NotFed, &said, asked);
    assert_eq!(
        (
            lines_holding(NOT_FED),
            lines_holding(NO_INPUT),
            lines_holding(NO_MORE)
        ),
        (MACHINES_SAID, 0, 1),
        "wanted sixteen machines of the one kind named and that kind closed once"
    );
    refused_for(Unmatched::NoInput, &said, asked);
    assert_eq!(
        (
            lines_holding(NOT_FED),
            lines_holding(NO_INPUT),
            lines_holding(NO_MORE)
        ),
        (MACHINES_SAID, MACHINES_SAID, 2),
        "wanted the other kind's own sixteen named, and its own closing line"
    );
    refused_for(Unmatched::NotFed, &said, asked);
    refused_for(Unmatched::NoInput, &said, asked);
    assert_eq!(
        crate::lines::said().len(),
        2 * (MACHINES_SAID + 1),
        "wanted 34 lines and no more, each machine asked a second time"
    );
}

// A list holds what one log has said and no other's: a machine one
// list has heard of is new to the next, so a caller that hands in
// its own counts from nothing.
#[test]
fn a_list_handed_in_counts_apart_from_every_other() {
    let (first, second) = (Said::new(), Said::new());
    refused_for(Unmatched::NotFed, &first, 1);
    refused_for(Unmatched::NotFed, &first, 1);
    assert_eq!(
        lines_holding(NOT_FED),
        1,
        "wanted one list to say a machine once, asked twice"
    );
    refused_for(Unmatched::NotFed, &second, 1);
    assert_eq!(
        lines_holding(NOT_FED),
        2,
        "wanted a second list to say that machine again, having said nothing"
    );
}

// The log's bound is the log's alone: an asker past it is still
// answered in full, by the name it asked of, though the log says
// nothing of it.
#[test]
fn an_asker_past_the_logs_bound_is_answered_in_full_and_the_log_left_be() {
    let said = Said::new();
    refused_for(Unmatched::NotFed, &said, MACHINES_SAID + 1);
    let before = crate::lines::said().len();
    let answered = Unmatched::NotFed.refused_as(&said, "heron");
    assert_eq!(
        (answered, crate::lines::said().len()),
        (asked_with_input_unfed("heron"), before),
        "wanted the asker answered in full and the log left as it was"
    );
}

// Each kind closes by itself, so a kind's closing line says which
// kind it closes: whoever reads that one line knows what the
// machines past the sixteenth were refused for.
#[test]
fn a_kinds_closing_line_says_which_kind_it_closes() {
    let said = Said::new();
    refused_for(Unmatched::NotFed, &said, MACHINES_SAID + 1);
    refused_for(Unmatched::NoInput, &said, MACHINES_SAID + 1);
    let closing = crate::lines::said_holding(NO_MORE);
    let closes = |how: &str| closing.iter().filter(|line| line.contains(how)).count();
    assert_eq!(
        (
            closing.len(),
            closes("each as one that does not say it is fed and came with input"),
            closes("each as one that says it is fed and came with no input")
        ),
        (2, 1, 1),
        "wanted two closing lines, each saying the kind it closes: {closing:?}"
    );
}
