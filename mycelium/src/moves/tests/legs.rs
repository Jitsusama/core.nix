//! Cases of a session carried to one machine more than once inside
//! the minute two clocks may differ by: its arrivals there leave one
//! file, which names no carry, so it is read as the carry's it is
//! stamped nearest and as no other's.

use super::*;

/// When the session was asked to tern again, and when that carry
/// ended: a minute and five seconds after the first was asked.
const ASKED_AGAIN: &str = "2026-11-28T20:01:05Z";
const ENDED_AGAIN: &str = "2026-11-28T20:01:20Z";

/// The line of a carry of the session 01b2 from skiff to tern, asked
/// at `asked`, that ran until `ended`.
fn leg(asked: &str, ended: &str) -> Value {
    let mut leg = line("node@skiff", &[json!({"session": "01b2", "asked": asked})]);
    leg["at"] = json!(ended);
    leg
}

/// Lays under `dir` the one file 01b2's arrivals on tern send home,
/// saying one came whole at `at`.
fn arrived(dir: &Path, at: &str) {
    let mut arrival = whole("01b2");
    arrival["at"] = json!(at);
    let landed = quest(dir).join("outbox.from-tern");
    put(&landed, "01b2.arrival.json", &arrival.to_string());
}

/// What skiff reads of `legs`, the carries its timings keep, with the
/// one file under `dir`: how each landed and its last step.
fn read_of(dir: &Path, legs: &[Value]) -> Vec<(Landed, String)> {
    let own: Vec<Carry> = legs.iter().map(carry).collect();
    landings(&moves(&own, dir, "skiff"))
}

/// A carry whose arrival's file was read: it landed whole, and its
/// answer is opened as far as the pi's start.
fn read_whole() -> (Landed, String) {
    (Landed::Whole, "answer.pi".to_owned())
}

/// A carry no arrival's file was read for.
fn unread() -> (Landed, String) {
    (Landed::Unknown, "answer".to_owned())
}

// A session bounced between two machines lands on one of them again
// within the minute. The file there then says the later landing,
// stamped after the earlier carry ended and inside the later one.
#[test]
fn a_file_stamped_inside_a_later_carry_is_not_an_earlier_carrys() {
    let dir = tempfile::tempdir().expect("a folder");
    arrived(dir.path(), "2026-11-28T20:01:15Z");
    let legs = [leg(ASKED, ENDED), leg(ASKED_AGAIN, ENDED_AGAIN)];

    let read = read_of(dir.path(), &legs);

    assert_eq!(
        read,
        [unread(), read_whole()],
        "the later carry's landing is said of that carry alone"
    );
}

// The later carry's line may say no end yet: it is laid as its
// answer begins, and its node tells of it as it is ordered.
#[test]
fn a_file_stamped_after_a_later_carry_was_asked_is_not_an_earlier_carrys() {
    let dir = tempfile::tempdir().expect("a folder");
    arrived(dir.path(), "2026-11-28T20:01:15Z");
    let mut on_its_way = leg(ASKED_AGAIN, "2026-11-28T20:01:07Z");
    on_its_way["steps"].as_array_mut().expect("its steps").pop();
    let legs = [leg(ASKED, ENDED), on_its_way];

    let read = read_of(dir.path(), &legs);

    assert_eq!(
        read,
        [unread(), (Landed::Whole, "close".to_owned())],
        "a carry whose end wasn't said is nearer a file stamped after it was asked"
    );
}

// An order refused while the session is on its way carried nothing
// to tern, so the file there is not its, however near it is stamped.
#[test]
fn a_file_is_not_an_orders_that_failed_at_find() {
    let dir = tempfile::tempdir().expect("a folder");
    arrived(dir.path(), "2026-11-28T20:00:40Z");
    let mut on_its_way = leg(ASKED, "2026-11-28T20:00:09Z");
    on_its_way["steps"].as_array_mut().expect("its steps").pop();
    let again = json!({"session": "01b2", "asked": "2026-11-28T20:00:30Z"});
    let mut order = refused(&[again]);
    order["at"] = json!("2026-11-28T20:00:30.04Z");

    let read = read_of(dir.path(), &[on_its_way, order]);

    assert_eq!(
        read,
        [(Landed::Whole, "close".to_owned())],
        "the file is the carry's that began, the one move read"
    );
}

// Until the later carry's own file comes home, the file there is
// still the earlier landing's, stamped less than a minute before the
// later carry was asked.
#[test]
fn a_file_stamped_inside_an_earlier_carry_is_not_a_later_carrys() {
    let dir = tempfile::tempdir().expect("a folder");
    arrived(dir.path(), "2026-11-28T20:00:40Z");
    let legs = [leg(ASKED, ENDED), leg(ASKED_AGAIN, ENDED_AGAIN)];

    let read = read_of(dir.path(), &legs);

    assert_eq!(
        read,
        [read_whole(), unread()],
        "the earlier carry's landing is said of that carry alone"
    );
}
