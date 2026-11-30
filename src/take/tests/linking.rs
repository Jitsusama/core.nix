//! A node that stood linked with another machine when it took a build
//! of mycelium: the build has proved itself only once a link stands
//! again, since one that serves its own socket and links with nothing
//! leaves its machine out of reach of the next take.

use std::sync::atomic::{AtomicI64, Ordering};

use super::*;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// What a machine called `name` says of itself.
fn machine(name: &str) -> crate::facts::Machine {
    crate::facts::measure(name, &crate::facts::Sources::nowhere())
}

/// Now, in milliseconds, as a store marks a link.
fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

#[tokio::test]
async fn a_take_records_whether_its_node_stood_linked_as_it_was_asked() {
    for linked in [true, false] {
        let mut tern = stood();
        let since = Arc::new(AtomicI64::new(0));
        let asked = Arc::clone(&since);
        tern.given.linked = Arc::new(move |since| {
            asked.store(since, Ordering::SeqCst);
            linked
        });
        let path = tern.build("aaa-mycelium", true);
        let before = now();
        here(&tern.given, &mycelium_at(&path))
            .await
            .expect("it is taken");
        let silent = i64::try_from(crate::link::SILENT_AFTER.as_millis()).expect("a few minutes");
        let since = since.load(Ordering::SeqCst);
        assert!(
            (before - silent..=now() - silent).contains(&since),
            "a link that said nothing for as long as one may is no link that stands: {since}"
        );
        assert_eq!(
            pointed::read(&tern.given.links).map(|was| was.linked),
            Some(linked),
            "what waits to be proved says whether the node stood linked"
        );
    }
}

#[test]
fn a_node_stands_linked_where_a_link_with_another_machine_was_marked_since() {
    let store = Memory::default();
    for name in ["tern", "kestrel"] {
        store.put_machine(&machine(name)).expect("it is kept");
    }
    assert!(
        !started::linked_since(&store, "tern", 0),
        "a machine known and never linked is no link"
    );
    store.mark_admitted("tern", 2000).expect("marked");
    assert!(
        !started::linked_since(&store, "tern", 1000),
        "nor is a mark of the machine itself"
    );
    store.mark_admitted("kestrel", 2000).expect("marked");
    assert!(started::linked_since(&store, "tern", 2000), "a link let in");
    assert!(
        !started::linked_since(&store, "tern", 2001),
        "one let in before then is none since"
    );
    store.mark_linked("kestrel", 3000).expect("marked");
    assert!(
        started::linked_since(&store, "tern", 2001),
        "and a link that stood since is one"
    );
}

#[tokio::test]
async fn a_link_standing_again_is_waited_on_as_the_store_tells_what_changes() {
    let store = Memory::default();
    store.put_machine(&machine("kestrel")).expect("it is kept");
    let changes = store.changes().expect("its changes are told");
    let stands = || started::linked_since(&store, "tern", 1000);
    let waiting = started::linked_again(changes, stands);
    tokio::pin!(waiting);
    // A machine that says itself over no link let in since is no link.
    store.put_machine(&machine("kestrel")).expect("it is kept");
    tokio::select! {
        biased;
        ended = &mut waiting => panic!("no link stands yet: {ended:?}"),
        () = tokio::task::yield_now() => {}
    }
    store.mark_admitted("kestrel", 1000).expect("marked");
    store.put_machine(&machine("kestrel")).expect("it is kept");
    assert_eq!(waiting.await, Ok(()), "a link let in and heard stands");
}
