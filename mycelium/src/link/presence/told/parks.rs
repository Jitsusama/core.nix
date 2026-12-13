//! How a link reads a word of this machine's own that says its
//! session parked or ended.

use serde_json::Value;

/// Whether the word `body` says its session ended: it names an `ended`
/// that isn't null. A pi that goes on to another session, a new one,
/// one resumed or one it rolls over to, says so of the one it left, as
/// that session's last word, and runs on; and the store reads a word
/// of this machine's as living while the process that wrote it runs,
/// and another machine's as living whatever it says. So a link reads
/// the word itself: a session that says it ended is said to no end as
/// living, has no stub told of it and holds no address, whatever the
/// store makes of its writer. Its id alone it holds for as long as
/// the store keeps it standing ([`crate::link::kept_standing`]): a word of this
/// machine's while its writer runs or, where it says it parked, for
/// the rest of this boot, however long the word's file is kept
/// after, and never as one a pi host woke, which reads the end.
/// Where this machine names no boot, or the word none, any park is
/// taken as this boot's ([`parked_in`]), so there a word that says
/// it parked holds its id for as long as its file is kept.
pub(in crate::link) fn says_ended(body: &Value) -> bool {
    body.get("ended").is_some_and(|ended| !ended.is_null())
}

/// Whether a presence saying `body` was parked in this machine's `boot`,
/// for its holder to start again. A park of an earlier boot has no holder
/// left to start it; where the machine names no boot, or the presence
/// none, any park is taken as this boot's, as a carry takes it.
pub(in crate::link) fn parked_in(body: &Value, boot: Option<&str>) -> bool {
    body.get("state").and_then(Value::as_str) == Some("parked")
        && match (boot, body.pointer("/owner/bootId").and_then(Value::as_str)) {
            (Some(boot), Some(began)) => boot == began,
            _ => true,
        }
}
