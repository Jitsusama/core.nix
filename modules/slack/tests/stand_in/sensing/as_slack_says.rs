//! What a round of reading for cells is held to whichever way Slack is
//! reached: a conversation is read for a cell only as Slack says what
//! sort it is, so a direct message, and one Slack won't say the sort
//! of, is read for none.

use super::*;

/// Whether `heard` holds a read made for a cell of the conversation
/// `id`: its history by one message, or a thread's replies.
pub(super) fn read_for_a_cell(heard: &[Heard], id: &str) -> bool {
    times(
        heard,
        &format!("conversations.history?channel={id}&limit=1 "),
    ) > 0
        || times(heard, &format!("conversations.replies?channel={id}&")) > 0
}

/// What the stand-in heard once `sensing` has handed the node `handed`,
/// said `round` in its journal and made eight rounds more, so each unit
/// has had its turn many times; what Slack says is a direct message, and
/// a conversation it won't say the sort of, having been read for no cell.
pub(super) fn read_as_slack_says(
    sensing: &Sensing,
    stand_in: &StandIn,
    handed: &BTreeSet<String>,
    round: &str,
) -> Vec<Heard> {
    until("what was read was never handed to the node", || {
        sensing.found() == *handed
    });
    until("the round was never said in the journal", || {
        sensing.journalled(round) > 0
    });
    let rounds = sensing.asked("wants");
    until("the daemon made no more rounds", || {
        sensing.asked("wants") >= rounds + 8
    });
    let heard = stand_in.heard();
    for direct in ["D1", "G1", "C7"] {
        assert!(
            !read_for_a_cell(&heard, direct),
            "{direct} is a direct message by what Slack says, read for no cell: {heard:?}"
        );
    }
    assert!(
        times(&heard, "conversations.info?channel=C6 ") > 0 && !read_for_a_cell(&heard, "C6"),
        "a conversation Slack won't say the sort of is asked what it is and read for no \
         cell: {heard:?}"
    );
    heard
}
