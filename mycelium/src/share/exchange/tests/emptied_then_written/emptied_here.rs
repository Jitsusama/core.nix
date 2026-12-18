//! What two ends hold of a file of the record named for a machine,
//! as the harness names what each machine's sessions write, once the
//! copy on one of them is emptied: a day of a journey here, which is
//! `attachments/journey/2026-12-18-from-tern.md` for tern.
//!
//! A machine stopped dead as it lays a file it took comes back
//! holding the name with none of its bytes, some of them, or all of
//! them under the ledger's entry of the copy before. Each case here
//! leaves a file so by hand and has the two nodes begin again, as
//! they do after such a stop: what stands on the machine that took
//! the file is no change of its own, so nothing of it reaches the
//! machine that wrote the file or any other, and the writer's copy
//! is taken again.

use super::*;

/// The day of skiff's own journey.
const SKIFFS: &str = "attachments/journey/2026-12-18-from-skiff.md";
/// The same day of kestrel's.
pub(super) const KESTRELS: &str = "attachments/journey/2026-12-18-from-kestrel.md";
/// The same day of tern's.
pub(super) const TERNS: &str = "attachments/journey/2026-12-18-from-tern.md";
pub(super) const DAY: &str = "- 09:14 a line of the day\n";
/// The day as its writer wrote it next.
pub(super) const NEXT: &str = "- 09:14 a line of the day\n- 09:20 and one more\n";
/// The day as its writer wrote it after that, which neither begins
/// with [`NEXT`] nor begins it.
const LAST: &str = "- 09:14 a line of the day\n- 09:21 one more, said again\n";

/// Skiff and kestrel sharing the hypha, each holding its README,
/// with each one's end of their link.
pub(super) fn two_sharing() -> (Machine, Machine, Exchange, Exchange) {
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

/// Skiff and tern, a worker lent the hypha to write, with each
/// one's end of their link.
pub(super) fn lent_to_tern() -> (Machine, Machine, Exchange, Exchange) {
    lent("tern", "# A Quest\n", &journey_of(&[]))
}

/// Each one's end of a link of skiff's to kestrel made anew, as
/// after their nodes begin again.
pub(super) fn begun_again(skiff: &Machine, kestrel: &Machine) -> (Exchange, Exchange) {
    (skiff.exchange(kestrel), kestrel.exchange(skiff))
}

/// Each one's end of a link of skiff's to its worker tern made anew.
pub(super) fn begun_again_lent(skiff: &Machine, tern: &Machine) -> (Exchange, Exchange) {
    (skiff.exchange(tern).for_worker(), tern.exchange(skiff))
}

/// Has `writer` write the file at `path` as [`DAY`], and the two
/// ends talk until `taker` holds it.
pub(super) fn taken_by(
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
pub(super) fn each_holds(
    one: &Machine,
    two: &Machine,
    path: &str,
) -> (Option<String>, Option<String>) {
    (one.read(path), two.read(path))
}

/// What two machines that each hold a file as `text` read of it.
pub(super) fn both(text: &str) -> (Option<String>, Option<String>) {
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

// Said as skiff's change, the empty file is newer than kestrel's
// own day, and kestrel takes it over what its sessions wrote.
#[test]
fn another_nodes_day_emptied_here_is_taken_again_and_theirs_stands() {
    let (skiff, kestrel, mut near, mut far) = two_sharing();
    taken_by(&skiff, &kestrel, KESTRELS, &mut near, &mut far);
    skiff.write(KESTRELS, "");
    let (mut near, mut far) = begun_again(&skiff, &kestrel);
    talked_out(&mut near, &mut far);
    assert_eq!(
        each_holds(&kestrel, &skiff, KESTRELS),
        both(DAY),
        "wanted kestrel's day standing on kestrel as it wrote it, and whole on skiff again"
    );
}

// The same of a worker's day emptied on the machine that lent it
// the hypha, whose copy is newer to a worker whatever it holds.
#[test]
fn a_workers_day_emptied_at_home_is_taken_again_and_the_workers_stands() {
    let (skiff, tern, mut near, mut far) = lent_to_tern();
    taken_by(&skiff, &tern, TERNS, &mut near, &mut far);
    skiff.write(TERNS, "");
    let (mut near, mut far) = begun_again_lent(&skiff, &tern);
    talked_out(&mut near, &mut far);
    assert_eq!(
        each_holds(&tern, &skiff, TERNS),
        both(DAY),
        "wanted tern's day standing on tern as it wrote it, and whole on skiff again"
    );
}

// A stop that outruns the ledger's line of a file taken leaves the
// writer's newer copy under the entry of the older. Said as skiff's
// change at its start, that copy stands apart from what kestrel
// wrote since, and one of the two is laid beside the other.
#[test]
fn another_nodes_newer_day_found_here_at_a_start_is_no_copy_written_apart() {
    let (skiff, kestrel, mut near, mut far) = two_sharing();
    taken_by(&skiff, &kestrel, KESTRELS, &mut near, &mut far);
    skiff.write(KESTRELS, NEXT);
    kestrel.write(KESTRELS, LAST);
    let (mut near, mut far) = begun_again(&skiff, &kestrel);
    talked_out(&mut near, &mut far);
    assert_eq!(
        each_holds(&kestrel, &skiff, KESTRELS),
        both(LAST),
        "wanted the day as kestrel wrote it last on kestrel and on skiff"
    );
    assert!(
        none_beside(&skiff, KESTRELS, "kestrel") && none_beside(&kestrel, KESTRELS, "skiff"),
        "wanted no copy of the day laid beside it on either machine"
    );
}

// The same of a worker's day on the machine that lent it the hypha.
#[test]
fn a_workers_newer_day_found_at_home_at_a_start_is_no_copy_written_apart() {
    let (skiff, tern, mut near, mut far) = lent_to_tern();
    taken_by(&skiff, &tern, TERNS, &mut near, &mut far);
    skiff.write(TERNS, NEXT);
    tern.write(TERNS, LAST);
    let (mut near, mut far) = begun_again_lent(&skiff, &tern);
    talked_out(&mut near, &mut far);
    assert_eq!(
        each_holds(&tern, &skiff, TERNS),
        both(LAST),
        "wanted the day as tern wrote it last on tern and on skiff"
    );
    assert!(
        none_beside(&skiff, TERNS, "tern") && none_beside(&tern, TERNS, "skiff"),
        "wanted no copy of the day laid beside it on either machine"
    );
}

// A machine that holds none of the hypha asks skiff for each file
// skiff says it holds. The day skiff holds emptied is answered with
// no bytes of what stands there: skiff lacks the day, and osprey
// takes it from a machine that holds it.
#[test]
fn a_day_emptied_here_reaches_no_third_machine_empty() {
    let (skiff, kestrel, mut near, mut far) = two_sharing();
    taken_by(&skiff, &kestrel, KESTRELS, &mut near, &mut far);
    skiff.write(KESTRELS, "");
    let osprey = Machine::new("osprey");
    let (mut near, mut far) = (skiff.exchange(&osprey), osprey.exchange(&skiff));
    talked_out(&mut near, &mut far);
    assert_eq!(
        (osprey.read("README.md"), osprey.read(KESTRELS)),
        (Some("# Shared\n".to_owned()), None),
        "wanted osprey holding the hypha's README from skiff, and no copy of the day \
         skiff holds emptied"
    );
}

/// The files tern's sessions write of one hypha, each named for
/// tern as the harness names it.
pub(super) const MANY: [&str; 12] = [
    "attachments/sessions-from-tern.json",
    "attachments/notes-from-tern.json",
    "attachments/changes-from-tern.json",
    "attachments/lines-from-tern.json",
    "attachments/runs-from-tern.json",
    "attachments/overlaps-from-tern.jsonl",
    "attachments/journey/2026-12-16-from-tern.md",
    "attachments/journey/2026-12-17-from-tern.md",
    "attachments/journey/2026-12-18-from-tern.md",
    "attachments/journey/lines-2026-12-16-from-tern.md",
    "attachments/journey/lines-2026-12-17-from-tern.md",
    "attachments/journey/lines-2026-12-18-from-tern.md",
];

/// How many of [`MANY`] `machine` holds, each as its own name and
/// a line.
pub(super) fn whole_of_many(machine: &Machine) -> usize {
    MANY.iter()
        .filter(|path| machine.read(path) == Some(format!("{path}\n")))
        .count()
}

// A folder synced before the bytes of the files laid in it are
// written brings each of them back empty from a stop, so a stop may
// leave every file taken in its last seconds so at once.
#[test]
fn many_of_a_workers_files_emptied_at_home_at_once_are_each_taken_again() {
    let (skiff, tern, mut near, mut far) = lent_to_tern();
    for path in MANY {
        tern.write(path, &format!("{path}\n"));
    }
    talked_out(&mut near, &mut far);
    assert_eq!(
        whole_of_many(&skiff),
        MANY.len(),
        "wanted skiff holding each of tern's files before any is emptied"
    );
    for path in MANY {
        skiff.write(path, "");
    }
    let (mut near, mut far) = begun_again_lent(&skiff, &tern);
    talked_out(&mut near, &mut far);
    assert_eq!(
        (whole_of_many(&tern), whole_of_many(&skiff)),
        (MANY.len(), MANY.len()),
        "wanted each of tern's files standing on tern as it wrote it, and whole on \
         skiff again"
    );
}
