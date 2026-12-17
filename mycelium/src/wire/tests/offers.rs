//! The needs a node places by, said with its offers, and what an
//! older node that says none is read as.

use crate::placement::Need;
use crate::wire::Offers;

#[test]
fn the_needs_a_node_places_by_are_said_with_its_offers_and_an_older_node_says_none() {
    let placed = Offers {
        needs: vec![Need::Cloud],
        ..Offers::default()
    };
    assert_eq!(
        serde_json::to_string(&placed).expect("offers write"),
        r#"{"offers":[],"unanswered":{},"needs":["cloud"]}"#
    );
    let older: Offers =
        serde_json::from_str(r#"{"offers":[],"unanswered":{}}"#).expect("an older answer reads");
    assert!(older.needs.is_empty(), "an older node places by none");
}
