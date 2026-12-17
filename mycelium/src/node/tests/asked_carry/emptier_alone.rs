//! A machine that names a node as the one that empties it takes a
//! program's carry from that node's machine alone: its record says
//! which node it takes, a carry any other machine's program asks is
//! refused before a session is told, and an order is taken back
//! whoever empties, since that moves nothing.

use std::time::Duration;

use super::*;
use crate::facts::StopsAndStarts;

/// Has skiff take heron's node as the one that empties it: heron,
/// a machine kestrel made as it made skiff, is heard at two of
/// skiff's readings saying that root armed it and that it empties
/// skiff, its word changed between them. The readings are ten
/// seconds apart by a clock held still, since skiff's node reads
/// anew which node it takes no oftener than that.
async fn takes_heron_as_its_emptier(skiff: &Shared<Memory>) {
    let heard_saying = |minute: i64| {
        let mut heron = (skiff.store.machines().into_iter())
            .find(|one| one.name == "heron")
            .expect("heron stands in skiff's realm");
        let looked = jiff::Timestamp::now() + jiff::SignedDuration::from_mins(minute);
        let word = StopsAndStarts::cordoning(looked, Vec::new());
        heron.stops_and_starts = Some(StopsAndStarts {
            armed: Some(true),
            ..word.emptying(Some(vec!["skiff".to_owned()]))
        });
        heron.made_by = Some("kestrel".to_owned());
        skiff.store.put_machine(&heron).expect("its word is kept");
        let now = jiff::Timestamp::now().as_millisecond();
        skiff.store.mark_linked("heron", now).expect("its link");
    };
    tokio::time::pause();
    heard_saying(0);
    tokio::time::advance(Duration::from_secs(10)).await;
    assert_eq!(
        skiff.emptied_by(),
        None,
        "heron is met at this reading and not yet seen to change"
    );
    heard_saying(1);
    tokio::time::advance(Duration::from_secs(10)).await;
    assert_eq!(
        skiff.emptied_by().as_deref(),
        Some("heron"),
        "skiff takes heron, which asks, is heard and is a machine its maker made"
    );
    tokio::time::resume();
}

/// The carry of skiff's session to tern that [`UNIT`] on kestrel
/// asks for `why`, said with `more` beside its words.
fn asks_more(why: &str, more: &Value) -> Request {
    let mut said =
        json!({"quest": QUEST, "to": "tern", "from": "kestrel", "unit": UNIT, "why": why});
    for (word, value) in more.as_object().expect("words beside the ask's own") {
        said[word.as_str()] = value.clone();
    }
    serde_json::from_value(json!({"CarryAsked": said})).expect("a node of this build reads it")
}

// Every node that would empty a machine, or stop it, reads which
// node the machine takes in the machine's own record, so its node
// says it there: nothing while no node asks, and the asking node's
// machine once it takes one.
#[tokio::test]
async fn a_machines_record_says_the_node_it_takes_as_its_emptier() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let said = || serde_json::to_value(machine.measure()).expect("a record")["emptied_by"].clone();
    let before = said();
    takes_heron_as_its_emptier(&machine).await;
    let after = said();
    stops(&machine);
    assert_eq!(
        before,
        Value::Null,
        "wanted nothing said of an emptier while no node asks"
    );
    assert_eq!(
        after,
        json!("heron"),
        "wanted skiff's record to name heron once its node takes heron's"
    );
}

// Two nodes that judged themselves the one to empty a machine each
// ran a program over its sessions. While the machine names one of
// them, a carry a program on any other machine asks is refused
// before a session is told, in words that name the machine, the
// node it takes and what to wait for.
#[tokio::test]
async fn a_programs_carry_is_refused_while_the_machine_names_another_node_its_emptier() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    takes_heron_as_its_emptier(&machine).await;
    let told = answered(&end, Ok(asks("tern"))).await;
    stops(&machine);
    assert_eq!(
        refused(&told),
        "skiff is being emptied by heron's node, which alone moves its sessions until that \
         ends: ask again once skiff's own record names no emptier",
        "wanted kestrel's program refused while skiff names heron's node: {told:?}"
    );
    assert!(untold(dir.path()), "and its session is told nothing");
}

// A taking back moves no session, and a program that stood down
// must be able to take back what it ordered: so it is taken while
// the machine names another node, as it is while it names none.
#[tokio::test]
async fn an_order_is_taken_back_while_the_machine_names_another_node_its_emptier() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    takes_heron_as_its_emptier(&machine).await;
    let back = answered(&end, Ok(asks_more("", &json!({"withdrawn": true})))).await;
    stops(&machine);
    let Answer::Ok(Response::Carried(taken)) = &back else {
        panic!("wanted the taking back answered as one while skiff names heron: {back:?}");
    };
    assert_eq!(
        (&taken["step"], &taken["machine"]),
        (&json!("withdrawn"), &json!("tern")),
        "wanted it answered as taken back: {taken}"
    );
}
