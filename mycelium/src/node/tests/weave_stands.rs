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

// A weaving past its few seconds parsed every tie record of the day,
// though a message moves its sender's talk and the ties it makes and
// no other record, and a fold of the day whole hands again the bytes
// of every record that said the same.
#[tokio::test]
async fn a_weaving_reads_again_only_the_tie_records_that_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let present = [
        ("s-kelp", "KELP01", json!({}), true),
        ("s-tern", "TERN01", json!({}), true),
        ("s-reef", "REEF01", json!({}), true),
        ("s-gull", "GULL01", json!({}), true),
    ];
    let (shared, store) = skiff_woven(dir.path(), &present);
    let now = jiff::Timestamp::now().as_millisecond();
    let who = shared.who();
    shared.woven_at(|| now + 6_000);
    let before = Arc::clone(&shared.ties_named(&who, now + 6_000).ties);

    talked(&store, "REEF01", "GULL01");
    shared.read_messages();
    let after = Arc::clone(&shared.ties_named(&who, now + 12_000).ties);
    let moved = |then: &woven::Ties, next: &woven::Ties| {
        let anew = next
            .iter()
            .filter(|(key, record)| then.get(*key) != Some(*record));
        anew.count()
    };
    let heard = moved(&before, &after);
    assert!(
        0 < heard && heard < after.len(),
        "the message moved some of the tie records and not every one: {heard} of {}",
        after.len()
    );
    woven::read_once::READ.set(0);
    shared.woven_at(|| now + 12_000);
    assert_eq!(
        usize::try_from(woven::read_once::READ.get()),
        Ok(heard),
        "the weaving after a message reads the records it moved and no other"
    );

    let folded = Arc::clone(&shared.ties_named(&who, now + 72_000).ties);
    assert!(
        !Arc::ptr_eq(&after, &folded),
        "a minute on the day is folded whole, into ties of its own"
    );
    let faded = moved(&after, &folded);
    woven::read_once::READ.set(0);
    shared.woven_at(|| now + 72_000);
    assert_eq!(
        usize::try_from(woven::read_once::READ.get()),
        Ok(faded),
        "and the weaving of that fold reads only the records whose bytes are others"
    );
}
