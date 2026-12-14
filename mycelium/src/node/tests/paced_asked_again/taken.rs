//! What skiff's log says as a look takes a carry its node made
//! itself, to ease its machine, to bring that carry's session back.

use super::*;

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
    let said = crate::lines::said();
    let since = said.get(before..).unwrap_or_default();
    let taken: Vec<&String> = (since.iter())
        .filter(|line| line.starts_with("a look takes "))
        .collect();
    let wanted = format!(
        "a look takes \"s-harbour\" to bring back as an agent unfenced, as this node carried \
         it on at {began}"
    );
    assert_eq!(
        taken,
        [&wanted],
        "wanted one line that says the session, as whom, and when its line says it was \
         carried on"
    );
}
