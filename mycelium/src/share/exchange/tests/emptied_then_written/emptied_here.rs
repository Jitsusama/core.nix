//! What two ends hold of a file of the record named for a machine,
//! as the harness names what each machine's sessions write, once the
//! copy on one of them is emptied: a day of a journey here, which is
//! `attachments/journey/2026-12-18-from-tern.md` for tern.

use super::*;

/// The day of skiff's own journey.
const SKIFFS: &str = "attachments/journey/2026-12-18-from-skiff.md";
/// The same day of kestrel's.
const KESTRELS: &str = "attachments/journey/2026-12-18-from-kestrel.md";
const DAY: &str = "- 09:14 a line of the day\n";

/// Skiff and kestrel sharing the hypha, each holding its README,
/// with each one's end of their link.
fn two_sharing() -> (Machine, Machine, Exchange, Exchange) {
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    skiff.write("README.md", "# Shared\n");
    share(&skiff, QUEST);
    let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
    talked_out(&mut near, &mut far);
    assert_eq!(
        kestrel.read("README.md").as_deref(),
        Some("# Shared\n"),
        "wanted kestrel holding the hypha before anything of it is written"
    );
    (skiff, kestrel, near, far)
}

/// Each one's end of a link of skiff's to kestrel made anew, as
/// after their nodes begin again.
fn begun_again(skiff: &Machine, kestrel: &Machine) -> (Exchange, Exchange) {
    (skiff.exchange(kestrel), kestrel.exchange(skiff))
}

/// Has `writer` write the file at `path` as [`DAY`], and the two
/// ends talk until `taker` holds it.
fn taken_by(
    taker: &Machine,
    writer: &Machine,
    path: &str,
    near: &mut Exchange,
    far: &mut Exchange,
) {
    writer.write(path, DAY);
    talked_out(near, far);
    assert_eq!(
        taker.read(path).as_deref(),
        Some(DAY),
        "wanted {} holding the day {} wrote before anything is emptied",
        taker.name,
        writer.name
    );
}

/// What each of `one` and `two` holds of the file at `path`.
fn each_holds(one: &Machine, two: &Machine, path: &str) -> (Option<String>, Option<String>) {
    (one.read(path), two.read(path))
}

/// What two machines that each hold a file as `text` read of it.
fn both(text: &str) -> (Option<String>, Option<String>) {
    (Some(text.to_owned()), Some(text.to_owned()))
}

// What skiff's own sessions write is skiff's to change: a day of its
// own emptied there is the day as skiff holds it, on kestrel too.
#[test]
fn a_machines_own_day_emptied_there_is_taken_empty_by_the_other() {
    let (skiff, kestrel, mut near, mut far) = two_sharing();
    skiff.write(SKIFFS, DAY);
    talked_out(&mut near, &mut far);
    assert_eq!(
        kestrel.read(SKIFFS).as_deref(),
        Some(DAY),
        "wanted kestrel holding skiff's day before it is emptied"
    );
    skiff.write(SKIFFS, "");
    talked_out(&mut near, &mut far);
    assert_eq!(
        each_holds(&skiff, &kestrel, SKIFFS),
        both(""),
        "wanted the day skiff emptied of its own held empty on skiff and on kestrel"
    );
}

// A stop leaves a name it took a copy under holding something, and
// takes no name away: a file gone from the disk was taken away here,
// and is said deleted as any file is. Nothing brings it back from
// the machine that wrote it.
#[test]
fn another_nodes_day_taken_away_here_is_not_taken_again() {
    let (skiff, kestrel, mut near, mut far) = two_sharing();
    taken_by(&skiff, &kestrel, KESTRELS, &mut near, &mut far);
    let day = skiff.places.quests.join(QUEST).join(KESTRELS);
    fs::remove_file(day).expect("the day taken away on skiff");
    let (mut near, mut far) = begun_again(&skiff, &kestrel);
    talked_out(&mut near, &mut far);
    assert_eq!(
        skiff.read(KESTRELS),
        None,
        "wanted no day standing on skiff, where it was taken away, once the nodes begin again"
    );
}
