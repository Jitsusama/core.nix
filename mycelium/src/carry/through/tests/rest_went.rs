//! What a carry's hands answer, asked whether what no session of a
//! hypha carried went already: the word of the node they are of, of
//! the run it asked, and never that it went where they have no node
//! to ask, as hands a command made have none.

use std::time::Duration;

use super::super::{Hands, Through};
use super::places_under;
use crate::carry::Arriving;

/// The hypha the case carries.
const QUEST: &str = "QEST-20261218-AAAAAA";

/// What a node says to the hands it made: nothing of any arrival,
/// and, as `went` says of the hypha it is asked of, whether what no
/// session carried went already.
fn node(went: fn(&str) -> bool) -> Arriving {
    Arriving {
        said: Box::new(|_, _, _| None),
        end: Box::new(|_, _, _| Ok(())),
        lands_parked: Box::new(|_| false),
        rest_went: Box::new(went),
    }
}

#[test]
fn hands_say_the_rest_went_only_as_their_node_says_it_of_the_hypha_they_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let hands = || {
        let socket = dir.path().join("work.sock");
        Through::new(socket, places_under(dir.path()), QUEST, Duration::ZERO)
    };
    assert!(
        (hands().arriving(node(|hypha| hypha == QUEST))).rest_went(QUEST),
        "their node's yes, asked of the hypha they carry, is theirs"
    );
    assert!(
        !hands().arriving(node(|_| false)).rest_went(QUEST),
        "and so is its no"
    );
    assert!(
        !hands().rest_went(QUEST),
        "hands with no node to ask never say it went"
    );
}
