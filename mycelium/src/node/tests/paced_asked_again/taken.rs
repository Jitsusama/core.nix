//! What skiff's log says as a look takes a carry to bring that
//! carry's session back: one its node made itself, to ease its
//! machine, and one a cell ordered, which a stopped run left untold.

use super::super::carry_failed::carried_on;
use super::*;

/// The lines skiff's node said in its log since `before` of them
/// that open as a look's taking of a carry does.
fn taken_since(before: usize) -> Vec<String> {
    let said = crate::lines::said();
    let since = said.into_iter().skip(before);
    since
        .filter(|line| line.starts_with("a look takes "))
        .collect()
}

// A carry the node made itself is brought back as an agent in the
// fence the carry's own line keeps, none on the line laid here, with
// no judgement kept beside it of who asked. The log is where the
// node says it took that line's word: the session, as whom, and
// when the line says the carry was carried on, which is when the
// case ordered it.
#[tokio::test]
async fn a_look_that_takes_the_nodes_own_carry_says_in_the_log_as_whom_and_from_when() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = Box::pin(return_paced(dir.path())).await;
    let before = crate::lines::said().len();

    let (_, vouched) = owed_one(&skiff, began);

    assert_eq!(
        vouched.by,
        By::Agent(crate::declared::Kind::None),
        "wanted the carry taken as an agent in the fence its line keeps, none"
    );
    let wanted = format!(
        "a look takes \"s-harbour\" to bring back as an agent unfenced, as this node carried \
         it on at {began}"
    );
    assert_eq!(
        taken_since(before),
        [wanted],
        "wanted one line that says the session, as whom, and when its line says it was \
         carried on"
    );
}

// A carry a cell ordered is brought back as whoever asked it was
// judged while it ran, which the node kept beside its failure. The
// log is where the node says it took that record's word: the
// session, as whom, and when the line says the carry was carried on.
#[test]
fn a_look_that_takes_a_carry_a_cell_ordered_says_in_the_log_as_whom_and_from_when() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "OSPREY");
    let failure = json!({"failed": format!("s-harbour:{began}"), "step": "push",
                         "said": jiff::Timestamp::now().to_string(), "why": "it failed",
                         "asked": {"by": {"Agent": "fence"}, "charged": "s-osprey"}});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    let since = began - jiff::SignedDuration::from_secs(1);
    let untold = kept::untold(&skiff.carries, since).expect("its record reads");
    let [one] = untold.as_slice() else {
        panic!("wanted the one carry left untold: {untold:?}");
    };
    let before = crate::lines::said().len();

    let vouched = skiff
        .stopped_here(one)
        .expect("wanted the carry taken as who asked it was judged");

    assert_eq!(
        vouched.by,
        By::Agent(crate::declared::Kind::Fence),
        "wanted the carry taken as the agent its record keeps, in its fence"
    );
    let wanted = format!(
        "a look takes \"s-harbour\" to bring back as an agent fenced, as its record of carries \
         keeps who asked its carry of {began}: a stop ended the task that judged them"
    );
    assert_eq!(
        taken_since(before),
        [wanted],
        "wanted one line that says the session, as whom, and when its line says it was \
         carried on"
    );
}
