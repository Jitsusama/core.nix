//! Where a run says it was asked: the word a machine says of a run
//! it hands on for a worker it dialled, and what the machine that
//! hears it keeps beside the machine its link proved.
//!
//! On 16 December 2026 a session on a worker asked an act of a third
//! machine through the machine that made its worker. The third
//! machine's record kept it as that machine's own: a link's end
//! knows who dialled and no more, so nothing there said which worker
//! had asked.

use super::*;

/// Skiff keeps wren as a machine paid for that says it runs Linux,
/// so a run that names it is placed there and not held to skiff.
pub(super) fn keeps_wren_paid_for(link: &Shared<Memory>) {
    let mut wren = fenced_each_way("wren", false);
    wren.system = Some("linux".to_owned());
    wren.declared.as_mut().expect("it declares").costs_money = true;
    link.store.put_machine(&wren).expect("what it said is kept");
}

/// What crosses to wren of `asked`, a run skiff hands on to it that
/// ends well there, as wren reads it.
pub(super) async fn crossed_to_wren(link: &Shared<Memory>, asked: Run) -> Value {
    let wren = link.asks.running_as("wren", vec![Ran::Exited(0)]);
    let (on, said) = (link.run(asked).await).expect("skiff hands it on to wren");
    assert_eq!(on, "wren", "it runs on the machine it names");
    assert_eq!(heard(said).await.1, Ran::Exited(0), "and ends as wren says");
    let crossed = wren.lock().expect("what wren was asked");
    let [(crossed, _)] = crossed.as_slice() else {
        panic!("wren is asked one run: {}", crossed.len());
    };
    serde_json::to_value(crossed).expect("a run writes")
}

// Skiff hands on what a worker it dialled asks, and says which
// worker: its link proved that machine, so the word is skiff's own
// and never the one the worker said of itself.
#[tokio::test]
async fn a_dialled_workers_run_handed_on_says_the_worker_it_was_asked_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    keeps_wren_paid_for(&link);
    let mut asked = saying_asked_on(&asked_from(WORKER, "true"), "gull");
    asked.work.needs = vec![Need::Machine("wren".to_owned())];
    let crossed = crossed_to_wren(&link, asked).await;
    assert_eq!(
        crossed["asked_on"],
        json!(WORKER),
        "what crosses says the worker skiff's link proved, whatever the worker said: {crossed}"
    );
}

// The machine a run reaches keeps where the machine that sent it
// says it was asked, beside the machine its link proved, and only in
// a machine's name's shape, so no other machine puts a sentence in
// its record. A run asked here says no such thing that is kept.
#[tokio::test]
async fn the_record_keeps_where_a_run_from_another_machine_says_it_was_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let here = Run {
        by: Some(By::Person),
        ..run_of("skiff", "true")
    };
    let each = [
        saying_asked_on(&asked_from(WORKER, "true"), "gull"),
        saying_asked_on(&asked_from(WORKER, "true"), "gull\nand a line more"),
        saying_asked_on(&here, "gull"),
    ];
    for asked in each {
        let (_, said) = link.run(asked).await.expect("it is taken");
        assert_eq!(heard(said).await.1, Ran::Exited(0), "and it runs");
    }
    let kept = begun(&link);
    let [named, unshaped, here] = kept.as_slice() else {
        panic!("one line of the record a run: {kept:?}");
    };
    assert_eq!(
        (&named["from"], &named["asked_on"]),
        (&json!(WORKER), &json!("gull")),
        "the machine its link proved, and where that machine says it was asked: {named}"
    );
    assert_eq!(
        (&unshaped["from"], &unshaped["asked_on"]),
        (&json!(WORKER), &Value::Null),
        "what is no machine's name is kept nowhere: {unshaped}"
    );
    assert_eq!(
        (&here["from"], &here["asked_on"]),
        (&json!("skiff"), &Value::Null),
        "and a run asked here was asked here, whatever it says: {here}"
    );
}
