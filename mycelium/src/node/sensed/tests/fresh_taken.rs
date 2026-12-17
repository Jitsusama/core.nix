//! A sense newly taken of a change that nothing here sensed since a
//! receptor last said it: what the tray still holds of the change was
//! read for an earlier asker, and the change may have moved since
//! with no reader to see it. So the sense is told nothing of it as
//! it is taken, and how the change stands once a receptor says it
//! again, by what was read then.

use super::*;

/// The head a reader said while an earlier asker sensed the change.
const BEFORE: &str = "5ff7e2a1ad7e0add97545b5087c2b610996ae540";

/// The head its branch moved to while nothing sensed the change.
const SINCE: &str = "35a4570ec8ab98cd7468d7ca6ac4477e9bfc789d";

#[test]
fn a_sense_newly_taken_is_told_no_head_read_before_anything_sensed_its_change() {
    let tray = tray();
    let change = format!("{TERN}/12");
    let sense = format!("{change} on=state,head,conflicts");
    // An earlier asker senses the change, is told its head, and goes.
    tray.stand(&cells(&[("bbbbbb", cell("BBBBBB", &[&sense]))]), 1_000);
    let read_then = json!({"state": "open", "head": BEFORE, "updated": "2026-12-16T10:39:47Z"});
    found(&tray, &[line(12, read_then)], 2);
    tray.stand(&BTreeMap::new(), 3_000);
    // Its branch moves on, and nothing reads it: no cell senses it.
    tray.stand(&one(&[&sense]), 4_000);
    let taken = read(&tray, 0);
    assert_eq!(
        (&taken[0]["state"], &taken[0]["told"]),
        (&json!("taken"), &json!([])),
        "a sense taken of a change nothing sensed is told nothing an earlier asker's \
         reading held: its cell would judge a head the branch has left"
    );
    let read_now = json!({"state": "open", "head": SINCE, "updated": "2026-12-16T11:21:08Z"});
    found(&tray, &[line(12, read_now)], 60);
    let told = &read(&tray, 0)[0]["told"];
    assert_eq!(
        (&told[0]["unit"], &told[0]["at"], &told[0]["changed"]),
        (&json!(change), &json!("1970-01-01T00:01:00Z"), &json!([])),
        "once a receptor reads the change again the sense is told how it stands, as of \
         that reading and as no change"
    );
    assert_eq!(
        told[0]["fields"],
        json!({"state": "open", "head": SINCE, "updated": "2026-12-16T11:21:08Z"}),
        "by the head read then"
    );
}
