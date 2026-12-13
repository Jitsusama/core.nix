//! What a node that eases its machine says of its day: how many
//! sessions its looks carry away in one at most.

/// What a node says in its log once it eases: how many sessions its
/// looks carry away in a day at most, `daily`, one of them said as one
/// session, and whether it makes the carries they choose, `carries`, or
/// only says which.
pub(super) fn eases_said(daily: usize, carries: bool) -> String {
    let sessions = if daily == 1 { "session" } else { "sessions" };
    if carries {
        format!("to ease its machine this node carries at most {daily} {sessions} away in a day")
    } else {
        format!(
            "to ease its machine this node would carry at most {daily} {sessions} away in a day, \
             and only says which"
        )
    }
}
