//! What a node shows and keeps of the carries another machine's node
//! told it of while a link carries that machine, whatever the link's
//! mark says: a link just made keeps its mark where the last one
//! left it, maybe days back, until its catch-up has stood, and what
//! the machine tells meanwhile is its own.

use super::*;

/// Skiff's node over `store`, with nothing given it but a folder to
/// keep its own under.
fn skiff_over(dir: &Path, store: Memory) -> Shared<Memory> {
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let hello = (membership.hello(), dir.join("node"));
    let (shared, _) = Shared::of(store, hello, bare(dir.join("steer"), None), to_dial);
    shared
}

#[tokio::test]
async fn what_a_machine_told_is_shown_and_stands_while_a_link_carries_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    // No link has marked kestrel or osprey for two days.
    let two_days = 2 * 24 * 60 * 60 * 1000;
    let marked = jiff::Timestamp::now().as_millisecond() - two_days;
    for teller in ["kestrel", "osprey"] {
        store.mark_linked(teller, marked).expect("the time is kept");
        tells(&store, teller, &[left_for(teller, "tern", QUEST)]);
    }
    // A link carries kestrel now, its mark yet to move.
    let linked = facts::measure("kestrel", &facts::Sources::nowhere());
    store.put_machine(&linked).expect("the machine is known");
    let skiff = skiff_over(dir.path(), store.clone());

    let shown: Vec<String> = skiff.carry_records().into_keys().collect();
    assert!(
        shown.len() == 1 && shown[0].starts_with("carry:kestrel:"),
        "kestrel's carry alone is shown, a link carrying it: {shown:?}"
    );
    skiff.tell_carries();
    let kept: Vec<String> = store.told_carries().into_keys().collect();
    assert_eq!(
        kept,
        ["kestrel"],
        "and what it told stands, where osprey's, a day unlinked, is let go"
    );
}
