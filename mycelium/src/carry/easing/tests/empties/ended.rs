//! What the look of a machine told to empty says of a session that
//! has ended.
//!
//! A row says `ended`, as `true`, of a session whose record reads
//! ended and that no holder keeps parked this boot, and of no other:
//! a row without it is a session the machine holds, or one the node
//! can't tell that of. The case hands skiff's look what its node
//! would ([`node_hands`]), twice, ten minutes apart, since no look
//! says a session ended before then (`settles.rs`).

use serde_json::{Value, json};

use super::super::carriable;
use super::set_apart::{ended, node_hands, out_of_reach, parked_before};
use super::{emptying_beside, marked, settled_look, stays, worker};
use crate::carry::easing::Easing;
use crate::declared::Effect;
use crate::placement::CORDONED;

/// What is said of a session that stays, `why`, having ended.
pub(super) fn stays_ended(id: &str, why: &str) -> Value {
    let mut row = stays(id, why);
    row["ended"] = json!(true);
    row
}

#[test]
fn a_machine_told_to_empty_says_which_of_the_sessions_that_stay_have_ended() {
    let sessions = [
        carriable("s3", &json!({})),
        out_of_reach(),
        parked_before(),
        ended("s1"),
    ];
    let tern = marked(worker("tern", 4.6), CORDONED, Effect::PreferNot);
    let realm = emptying_beside(tern);
    let line = settled_look(&mut Easing::default(), &realm, &node_hands(&sessions));
    assert_eq!(
        line["empties"],
        json!([
            stays_ended("s1", "S1 isn't running"),
            stays_ended("s2", "S2 isn't running"),
            stays(
                "s3",
                "\"tern is cordoned, so being emptied, and a session carried there \
                 would move again\""
            ),
            stays("s4", "S4 isn't running"),
        ]),
        "S1, whose process went with no park, and S2, parked in the boot before, \
         have ended; S3, parked this boot, stays where tern is told to empty too \
         and is held still; whether S4, out of reach, has ended can't be told"
    );
}
