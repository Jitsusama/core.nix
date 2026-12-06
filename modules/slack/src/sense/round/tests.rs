//! That the rounds are said in counts, and that a round reading
//! nothing a cell wants says so, as a warning where Slack is why.

use super::*;

#[test]
fn the_rounds_are_said_in_counts_that_dont_turn_with_which_units_were_asked() {
    for (wanted, unread, refused, line) in [
        (
            0,
            0,
            0,
            "<5>cells sense no unit of Slack, so it is asked nothing for them. A node opens \
             the units of Slack its machine's table of senses says only as it starts, so \
             where that table is newer than the node, the node must start again before a \
             cell can sense one",
        ),
        (
            1,
            0,
            0,
            "<5>cells sense 1 unit of Slack, read for the node as they change",
        ),
        (
            5,
            2,
            0,
            "<5>cells sense 5 units of Slack: 2 of no unit read here, the rest read for the \
             node as they change",
        ),
        (
            5,
            1,
            2,
            "<5>cells sense 5 units of Slack: 1 of no unit read here, 2 Slack wouldn't read \
             or kept failing on, the rest read for the node as they change",
        ),
        (
            3,
            1,
            2,
            "<4>cells sense 3 units of Slack, none read for the node: 1 of no unit read here, \
             2 Slack wouldn't read or kept failing on",
        ),
        (
            1,
            0,
            1,
            "<4>cells sense 1 unit of Slack, none read for the node: 1 Slack wouldn't read \
             or kept failing on",
        ),
        (
            2,
            2,
            0,
            "<5>cells sense 2 units of Slack, none read for the node: 2 of no unit read here",
        ),
    ] {
        let round = Round {
            wanted,
            unread,
            refused,
        };
        assert_eq!(
            round.line(),
            line,
            "{wanted} wanted, {unread} unread here and {refused} Slack refused"
        );
    }
}
