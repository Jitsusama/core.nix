//! An ask of the node's socket said as the JSON a client writes, for
//! the cases that hold an ask by its words on the wire and not by a
//! type of this build: what the node answers it, as JSON too, or why
//! it refused.

use super::*;

/// What `skiff` answers `asked`, an ask of its socket written as JSON,
/// as its socket's asks are answered: what it answers as JSON, or why
/// it refused.
pub(super) async fn answer_to(skiff: &Shared<Memory>, asked: Value) -> Result<Value, String> {
    let read = serde_json::from_value::<Request>(asked).map_err(|error| error.to_string());
    let answer = tokio::time::timeout(PATIENCE, answered(skiff, read)).await;
    match answer.expect("answered within the case's patience") {
        Answer::Ok(answer) => Ok(serde_json::to_value(answer).expect("an answer is written")),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}
