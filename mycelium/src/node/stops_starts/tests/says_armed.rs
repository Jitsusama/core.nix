//! What an armed node's record says of its arming: that it only
//! looks until a look acts by root's file, that root armed it from
//! then, and that it only looks again once it acts no more.

use serde_json::json;
use tokio::time::Instant;

use super::acts::{osprey, skiff_beside_osprey};
use super::{at, read, when};
use crate::node::stops_starts::Looking;
use crate::node::stops_starts::armed::May;
use crate::node::stops_starts::empties::Hands;

// Which node acts is judged by what each says in its machine's
// record, so a node says there whether root armed it: a no while
// nothing armed it, a yes from the look that acts by root's file,
// and a no again from the look at which it acts no more.
#[tokio::test]
async fn a_node_root_armed_says_so_in_its_record_and_that_it_only_looks_once_armed_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    skiff.stops_starts.lay(Some(when(0)));
    let said = || {
        let record = serde_json::to_value(skiff.measure()).expect("a record");
        record["stops_and_starts"].clone()
    };
    assert_eq!(
        said(),
        json!({"looked": at(0), "armed": false}),
        "wanted a node that looks and that nothing armed to say it only looks"
    );
    let (line, _) = Looking::default().look("skiff", &[], read(None, 0), Instant::now());
    let mut hands = Hands::default();

    skiff
        .acts_by(&line, &May::new(), &[], &mut hands, dir.path())
        .await;

    assert_eq!(
        said(),
        json!({"looked": at(0), "armed": true}),
        "wanted a node whose look acts by root's file to say root armed it"
    );
    skiff.acts_no_more(&hands);
    assert_eq!(
        said(),
        json!({"looked": at(0), "armed": false}),
        "wanted a node that acts no more to say it only looks again"
    );
}
