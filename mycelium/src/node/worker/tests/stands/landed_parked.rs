//! A session that rests parked on a worker it has only just come to,
//! and the lines sent it before it came. A link sends a machine each
//! line of the last hour for a session that comes to live there, and
//! what a node settled for its sessions is kept beside its own holds
//! and crosses no link, so the node such a session lands on reads
//! every one of those lines as landing for it now, but for those
//! the node it left said it took, on the start that landed it.

use std::fs;

use super::super::message;
use super::rouse::{hold_of, lands, parked_worker_machine, parks_again, woken_for};
use crate::wire::LinesSettled;

/// How long before now the line of these cases says it was sent, in
/// milliseconds: well inside the hour a link holds a line back for a
/// session that comes to live at its far end.
const SENT_BEFORE_IT_CAME: i64 = 20 * 60 * 1000;

// A parked session moved between two workers lands parked, with no
// program started to take what waits for it. The machine it left read
// it running long after a question reached it there, so that node
// settled the question; the node it lands on kept nothing of that.
// When a link then sends the question to the machine the session has
// come to, that node owes it the session and wakes its hold: one
// start for a line the session took already. What the node it left
// settled has to cross with the session for this to end.
#[tokio::test]
async fn a_line_sent_before_a_session_came_to_rest_here_wakes_it_as_it_lands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let sent = jiff::Timestamp::now().as_millisecond() - SENT_BEFORE_IT_CAME;
    let taken_where_it_was = message(sent, &["@3WRKR5"], "question");

    let landed = lands(&shared, &taken_where_it_was).await;

    assert_eq!(
        woken_for(&wake),
        Some(landed.clone()),
        "a question sent twenty minutes before its session rested here wakes that session \
         as the line lands, since this node settled nothing for it"
    );

    // Once this node has woken it for the line, the line is settled
    // here, and no further park is woken for it.
    fs::remove_file(&wake).expect("its holder takes the wake");
    parks_again(&shared, &holdings).await;
    shared.read_sessions();
    assert_eq!(
        woken_for(&wake),
        None,
        "the line {landed} wakes its session once on this machine and no more"
    );
}

// The same landing, where the node the session left said on its
// arrival that it took the question there: this node settles the
// line before it judges any, so the link's sending of it wakes
// nothing, and a line the session never took still wakes it.
#[tokio::test]
async fn a_line_the_node_it_left_said_its_session_took_wakes_it_for_nothing_as_it_lands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let sent = jiff::Timestamp::now().as_millisecond() - SENT_BEFORE_IT_CAME;
    let taken_where_it_was = message(sent, &["@3WRKR5"], "question");
    let taken = taken_where_it_was["id"]
        .as_str()
        .expect("its id")
        .to_owned();
    shared.rouse_carried("05f6", &LinesSettled::of([taken]));

    let landed = lands(&shared, &taken_where_it_was).await;

    assert_eq!(
        woken_for(&wake),
        None,
        "the question {landed}, which the node its session left said it took there, \
         wakes nothing as a link sends it here"
    );
    let untaken = lands(&shared, &message(sent + 1, &["@3WRKR5"], "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(untaken),
        "a question nobody said it took wakes it as before"
    );
}
