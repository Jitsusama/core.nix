//! Who a node tells of a failed carry a stop left untold: whoever
//! ordered it, once, and of none that another machine's node
//! carried on.

use super::*;

// Whoever ordered a carry a stop left untold hears once, as who
// ordered it. And a line of a carry another machine's node carried
// on, should this record keep one, is that node's to tell of: skiff
// says nothing of it.
#[tokio::test]
async fn who_ordered_a_carry_left_untold_hears_once_and_of_none_from_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "OSPREY");
    failed_and_stopped(&skiff, began, Some("it failed"));
    let far = jiff::Timestamp::now();
    let carry = json!({"at": far.to_string(), "by": "KESTRL", "session": "s-reef",
                       "address": "REEF01", "quest": QUEST, "from": "heron",
                       "to": "tern", "why": "heron is short of memory",
                       "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("heron's carry is kept");
    let failure = json!({"failed": format!("s-reef:{far}"), "step": "push",
                         "said": far.to_string(), "why": "it failed"});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    skiff.settle_carries();
    let told = said_to(&skiff, "OSPREY");
    let [told] = told.as_slice() else {
        panic!("who ordered it is told once, of skiff's alone: {told:?}");
    };
    let words = format!(
        "The carry of HARBOR ({QUEST}) to tern that you ordered failed at its push step, and \
         skiff's node carries it no further: it failed.{UNBROUGHT}"
    );
    assert!(told.text.ends_with(&words), "{words}: {}", told.text);
    let told = said_to(&skiff, "KESTRL");
    assert!(
        told.is_empty(),
        "who ordered heron's carry hears nothing of it from skiff: {told:?}"
    );
}
