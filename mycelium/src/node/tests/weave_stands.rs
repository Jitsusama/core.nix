//! How long a weaving stands as the node asks for one: past the few
//! seconds every weaving stands, for as long as the ties it was woven
//! of are the very ties the node holds, and no longer than that.

use super::*;

// A node of five hundred sessions is asked for its networks and its
// cells every few seconds, as one session or another moves, and wove
// its ties anew for each ask more than five seconds after the last,
// though no message had come and no minute had gone: what it wove
// them of was what it had woven them of before.
#[tokio::test]
async fn a_weaving_stands_past_its_few_seconds_while_the_ties_are_the_very_ties() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let present = [
        ("s-kelp", "KELP01", json!({}), true),
        ("s-tern", "TERN01", json!({}), true),
        ("s-reef", "REEF01", json!({}), true),
    ];
    let (shared, store) = skiff_woven(dir.path(), &present);
    let now = jiff::Timestamp::now().as_millisecond();
    let first = shared.woven_at(|| now);
    let later = shared.woven_at(|| now + 6_000);
    assert!(
        Arc::ptr_eq(&first, &later),
        "six seconds on, no message come and no minute gone, the weaving that stood is taken"
    );

    talked(&store, "REEF01", "KELP01");
    shared.read_messages();
    let heard = shared.woven_at(|| now + 12_000);
    assert!(
        !Arc::ptr_eq(&later, &heard),
        "a message heard since is woven in at the next ask past those seconds"
    );
    let faded = shared.woven_at(|| now + 72_000);
    assert!(
        !Arc::ptr_eq(&heard, &faded),
        "and a minute on the ties are folded and woven anew, each having faded"
    );
    assert_eq!(
        said_of(&shared, cell::KIND, "REEF01")["woven"],
        json!("kelp01"),
        "and the cell the message tied says the network it joined"
    );
}
