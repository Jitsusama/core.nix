//! A return noted of a carry that began before ones noted already.
//!
//! A return is noted as its carry fails, or as a later look does
//! what the carry is owed, and a look takes each carry it finds
//! owed, the newest of its session or not. So the notes of one
//! session may be laid out of the order its carries began. The
//! count keeps them by when each began: an agent's next carry is
//! held by the most begun last, whenever each was noted.

use super::asked::ago;
use crate::node::carried::paced::Returns;

// Three carries begun within the hour are noted, and then one begun
// two hours ago. Counted by where each was noted, the last three
// would hold one outside the hour and an agent's carry would be let
// past; counted by when each began, the three within the hour hold
// it still.
#[test]
fn a_carry_begun_before_those_noted_puts_none_of_them_behind_the_count() {
    let now = jiff::Timestamp::now();
    let returns = Returns::default();
    for minutes in [30, 20, 10, 120] {
        returns.note("s-harbour", ago(now, minutes));
    }
    assert!(
        returns.again("s-harbour", now).is_some(),
        "the three begun within the hour are counted, an older one noted after them or not"
    );
}
