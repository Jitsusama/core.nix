//! A run as the socket reads it and writes it back: where the
//! machine that passes it on says it was asked.

use crate::wire::Request;

// The person's words, 11 December 2026: "we need to support running
// commands across machines connected to the mycelium." On 16 December
// a session on a worker asked an act of a third machine through the
// machine that made its worker, and the third machine's record kept
// it as that machine's: a link's end knows only who dialled. So the
// node that passes an ask on for a worker says which worker.
#[test]
fn a_run_saying_where_it_was_asked_reads_and_writes_as_said() {
    let said = r#"{"Run":{"work":{},"command":["true"],"from":"tern","asked_on":"osprey"}}"#;
    let request = serde_json::from_str::<Request>(said).expect("a run reads");
    let written = serde_json::to_string(&request).expect("a run writes");
    assert!(
        written.contains(r#""asked_on":"osprey""#),
        "the machine it was asked on is written as it was read: {written}"
    );
    assert_eq!(
        serde_json::from_str::<Request>(&written).expect("it reads back"),
        request
    );
    let plain = r#"{"Run":{"work":{},"command":["true"],"from":"tern"}}"#;
    let plain = serde_json::from_str::<Request>(plain).expect("a run reads");
    assert!(
        !serde_json::to_string(&plain)
            .expect("a run writes")
            .contains("asked_on"),
        "a run no node passed on says nothing of it, as nodes before it wrote runs"
    );
}
