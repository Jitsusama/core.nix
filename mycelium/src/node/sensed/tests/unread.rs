//! What a record does as it stands again, by whether its cell read
//! it: at its count where it did, and told as it was at the node's
//! next count where it didn't, so a cell that read on meanwhile
//! reads it.

use super::again::{resting, resting_tray, started_again};
use super::*;

/// The senses these cases say: of change 12's state, and of change
/// 13's.
fn senses() -> [String; 2] {
    [12, 13].map(|number| format!("{TERN}/{number} on=state"))
}

/// AAAAAA saying both senses, and saying its second alone, as a cell
/// does whose first is yet to be taken: each by the id it goes by.
fn both_and_second() -> [BTreeMap<String, Cell>; 2] {
    let [first, second] = senses();
    let both = cell("AAAAAA", &[&first, &second]);
    let mut alone = both.clone();
    alone.taken.remove(0);
    [both, alone].map(|cell| cells(&[("aaaaaa", cell)]))
}

/// A tray that rests, whose one cell said both senses and was told
/// that change 12 opened, at the count 3, and then that change 13
/// did, at 4; with its folder.
fn told_of_both() -> (tempfile::TempDir, Tray) {
    let (dir, tray) = resting_tray();
    let [both, _] = both_and_second();
    tray.stand(&both, 1_000);
    found(&tray, &[line(12, json!({"state": "open"}))], 2);
    found(&tray, &[line(13, json!({"state": "open"}))], 3);
    assert_eq!(tray.seq(), 4, "two senses taken and two moves");
    (dir, tray)
}

/// The count AAAAAA's record of its first sense stands at.
fn first_at(tray: &Tray) -> Value {
    let told = read(tray, 0);
    let first = told.iter().find(|record| record["want"] == "sense@1");
    first.expect("its first sense's record")["seq"].clone()
}

#[test]
fn a_record_that_rested_read_stands_at_its_count_though_its_cell_reads_on_meanwhile() {
    let (dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(read(&tray, 0).len(), 2, "its cell read both");

    let again = started_again(&dir, &tray, |_| {});
    again.stand(&second, 61_000);
    found(&again, &[line(13, json!({"state": "closed"}))], 62);
    let on = read(&again, 4);
    assert_eq!(on.len(), 1, "its cell reads on, past its first: {on:?}");
    again.stand(&both, 63_000);
    assert_eq!(
        first_at(&again),
        json!(3),
        "a record its cell read is no word to it: it stands at its count"
    );
}

#[test]
fn a_record_that_rested_under_a_node_that_said_no_read_of_it_stands_at_its_count() {
    let (dir, tray) = told_of_both();
    let [both, _] = both_and_second();
    let unsaid = |rested: &mut Value| {
        for record in rested["records"].as_array_mut().expect("its records") {
            record.as_object_mut().expect("a record").remove("read");
        }
    };
    let again = started_again(&dir, &tray, unsaid);
    again.stand(&both, 61_000);
    assert_eq!(
        first_at(&again),
        json!(3),
        "what an older node rested stands as that node would have had it"
    );
}

/// The key AAAAAA's first sense goes by, as a gathering judges it
/// wanted though no cell holds it.
fn first_asked() -> BTreeSet<(String, String)> {
    BTreeSet::from([("aaaaaa".to_owned(), "sense@1".to_owned())])
}

#[test]
fn a_record_that_rested_unread_stands_past_the_count_its_cell_read_to_meanwhile() {
    let (dir, tray) = told_of_both();
    let [both, second] = both_and_second();

    let again = started_again(&dir, &tray, |_| {});
    again.stand(&second, 61_000);
    let shown = read(&again, 0);
    assert_eq!(shown.len(), 1, "its second sense alone stands: {shown:?}");
    let top = shown[0]["seq"].as_u64().expect("a count");
    again.stand(&both, 62_000);
    let told = read(&again, top);
    assert_eq!(
        told.len(),
        1,
        "the record it had not read is past the count it read to: {told:?}"
    );
    assert_eq!(
        (&told[0]["want"], &told[0]["told"][0]["fields"]["state"]),
        (&json!("sense@1"), &json!("open")),
        "and tells the move it had not read"
    );
}

#[test]
fn a_record_its_cell_read_stands_at_its_count_though_it_reads_from_nought_meanwhile() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    let before = read(&tray, 0);
    assert_eq!(before.len(), 2, "its cell read both");

    tray.stand_asked(&second, &first_asked(), 4_000);
    let meanwhile = read(&tray, 0);
    assert_eq!(meanwhile.len(), 1, "its first is set aside: {meanwhile:?}");
    tray.stand(&both, 5_000);
    assert_eq!(
        read(&tray, 0),
        before,
        "a read from nought is no reason to tell a cell what it read: each stands as it stood"
    );
}

#[test]
fn a_record_set_aside_unread_stands_again_told_as_it_was_at_the_nodes_next_count() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    found(&tray, &[line(12, json!({"state": "closed"}))], 4);
    let count = tray.seq();

    tray.stand_asked(&second, &first_asked(), 5_000);
    tray.stand(&both, 6_000);
    assert_eq!(
        (first_at(&tray), tray.seq()),
        (json!(count + 1), count + 1),
        "one its cell had not read takes the next count, so a wait after any count is answered"
    );
    let told = read(&tray, count);
    assert_eq!(
        told[0]["told"][0]["changed"],
        json!(["state"]),
        "and is told what moved, as it was: {told:?}"
    );
}

#[test]
fn a_record_that_moved_since_its_cell_read_it_stands_again_as_one_unread() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(read(&tray, 0).len(), 2, "its cell read both");
    found(&tray, &[line(12, json!({"state": "closed"}))], 4);
    let count = tray.seq();

    tray.stand_asked(&second, &first_asked(), 5_000);
    tray.stand(&both, 6_000);
    assert_eq!(
        first_at(&tray),
        json!(count + 1),
        "what its cell read of it was before the move, so it takes the next count"
    );
}

#[test]
fn a_refusal_that_rested_unread_is_told_at_the_nodes_next_count() {
    let (dir, tray) = resting_tray();
    let refused = Refused {
        id: "sense@1".to_owned(),
        why: "no row of the table opens it".to_owned(),
        named: None,
    };
    let cell = Cell {
        address: "AAAAAA".to_owned(),
        taken: Vec::new(),
        refused: vec![refused],
        unshown: Vec::new(),
        fence: crate::declared::Kind::Strict,
        untold: None,
    };
    let refusing = cells(&[("aaaaaa", cell)]);
    tray.stand(&refusing, 1_000);

    let again = started_again(&dir, &tray, |_| {});
    again.stand(&refusing, 61_000);
    let told = read(&again, 1);
    assert_eq!(told.len(), 1, "past the count it was refused at: {told:?}");
    assert_eq!(
        (&told[0]["state"], &told[0]["seq"], again.seq()),
        (&json!("refused"), &json!(2), 2),
        "a refusal its cell had not read is told as any record unread is"
    );
}

/// What AAAAAA's records say after the count `after`, in an answer
/// its reader may never get: nothing asks on past it.
pub(super) fn shown(tray: &Tray, after: u64) -> Vec<Value> {
    tray.of("aaaaaa", "AAAAAA", after, Proof::Alone)
}

// Pins of what stands. A reader's ask by a count past a record set
// aside is its word that it has it, as much as one that comes while
// the record stands; the person's read is no read of the cell's; and
// what a read marks rests, so a read leaves the file behind.
#[test]
fn a_record_set_aside_as_its_reader_asks_on_past_it_stands_at_its_count() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    let before = shown(&tray, 0);
    assert_eq!(before.len(), 2, "its cell is shown both");

    tray.stand_asked(&second, &first_asked(), 4_000);
    assert_eq!(shown(&tray, 4).len(), 0, "and asks on past both");
    tray.stand(&both, 5_000);
    assert_eq!(shown(&tray, 0), before, "each stands as it stood");
}

#[test]
fn the_persons_read_of_a_cell_leaves_its_records_unread() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    let person = Reader::Person("AAAAAA".to_owned());
    let reads = |after: u64| tray.read(&person, "AAAAAA", after).len();
    assert_eq!(reads(0), 2, "the person reads both");
    assert_eq!(reads(4), 0, "and asks on past both");

    tray.stand_asked(&second, &first_asked(), 4_000);
    tray.stand(&both, 5_000);
    assert_eq!(
        first_at(&tray),
        json!(5),
        "its cell read nothing, so the record takes the node's next count"
    );
}

#[test]
fn a_read_of_what_rested_unread_leaves_the_tray_to_rest_again() {
    let (_dir, tray) = told_of_both();
    tray.rest().expect("it rests");
    assert!(!tray.unrested(), "the file says what is held");
    assert_eq!(read(&tray, 0).len(), 2, "its cell reads both");
    assert!(
        tray.unrested(),
        "what its cell read rests with each record, so the file is behind"
    );
}

// A record was read as soon as an answer showed it, though the
// answer may never reach its reader: a reader that ends with its
// answer on the way starts over from nought, and a record set aside
// or resting then stood again at its count, beneath what that
// reader went on from.
#[test]
fn a_record_shown_and_never_asked_past_rests_as_one_unread() {
    let (dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");

    let again = started_again(&dir, &tray, |_| {});
    again.stand(&second, 61_000);
    let top = read(&again, 0)[0]["seq"].as_u64().expect("a count");
    again.stand(&both, 62_000);
    let told = read(&again, top);
    assert_eq!(
        told.len(),
        1,
        "the record no ask said its reader had is past the count it read to: {told:?}"
    );
    assert_eq!(told[0]["want"], json!("sense@1"));
}

// The node can't tell that ask from nought from the one a reader
// makes each time a wait of its ends, so a reader that had the
// record is told it once more here too: never once fewer.
#[test]
fn a_record_set_aside_as_its_reader_starts_over_stands_again_as_one_unread() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");

    tray.stand_asked(&second, &first_asked(), 4_000);
    let over = read(&tray, 0);
    assert_eq!(over.len(), 1, "its reader starts over, its first set aside");
    tray.stand(&both, 5_000);
    let told = read(&tray, 4);
    assert_eq!(
        told.len(),
        1,
        "an ask from nought says its reader holds no count past the record: {told:?}"
    );
    assert_eq!(told[0]["want"], json!("sense@1"));
}

// A `read` that was no yes or no read as yes: the one word of a
// rested record whose misreading keeps a move from its cell.
#[test]
fn a_record_whose_rested_read_is_no_yes_or_no_stands_as_one_unread() {
    let (dir, tray) = told_of_both();
    let [both, _] = both_and_second();
    assert_eq!(read(&tray, 0).len(), 2, "its cell read both");
    let amiss = |rested: &mut Value| {
        for record in rested["records"].as_array_mut().expect("its records") {
            record["read"] = json!("yes");
        }
    };
    let again = started_again(&dir, &tray, amiss);
    again.stand(&both, 61_000);
    assert_eq!(
        first_at(&again),
        json!(5),
        "it takes the node's next count, as one unread does"
    );
}

// An answer lost on its way is asked for again from nought, and an
// ask from nought says nothing of whether the answer before it
// reached its reader.
#[test]
fn a_record_shown_twice_from_nought_rests_as_one_unread() {
    let (dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");
    assert_eq!(shown(&tray, 0).len(), 2, "its reader starts over");

    let again = started_again(&dir, &tray, |_| {});
    again.stand(&second, 61_000);
    let top = read(&again, 0)[0]["seq"].as_u64().expect("a count");
    again.stand(&both, 62_000);
    let told = read(&again, top);
    assert_eq!(
        told.len(),
        1,
        "an ask from nought is no word that its reader had the record: {told:?}"
    );
    assert_eq!(told[0]["want"], json!("sense@1"));
}

// Pins of the read proof beside its plainest orders. A record shown
// and set aside, with no ask between, is unread as it stands again;
// an ask beneath it need not be from nought to leave it so; an ask
// that may be shown nothing of a record marks nothing of it.
#[test]
fn a_record_shown_and_set_aside_with_no_ask_between_stands_again_as_one_unread() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");

    tray.stand_asked(&second, &first_asked(), 4_000);
    tray.stand(&both, 5_000);
    assert_eq!(tray.seq(), 5, "the node counts on as it stands again");
    let told = shown(&tray, 4);
    assert_eq!(
        told.len(),
        1,
        "nothing said its reader had it, so it is past the count it read to: {told:?}"
    );
    assert_eq!(told[0]["want"], json!("sense@1"));
}

#[test]
fn an_ask_beneath_a_record_shown_and_set_aside_leaves_it_unread_though_not_from_nought() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");

    tray.stand_asked(&second, &first_asked(), 4_000);
    assert_eq!(shown(&tray, 2).len(), 1, "an ask beneath its first");
    assert_eq!(shown(&tray, 4).len(), 0, "and one on past both");
    tray.stand(&both, 5_000);
    let told = shown(&tray, 4);
    assert_eq!(
        told.len(),
        1,
        "the ask beneath it was no word that its reader had it: {told:?}"
    );
    assert_eq!(told[0]["want"], json!("sense@1"));
}

#[test]
fn an_ask_that_may_be_shown_nothing_of_a_record_leaves_it_unread() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    let named = |after: u64| tray.of("aaaaaa", "AAAAAA", after, Proof::Named);
    assert_eq!(named(0).len(), 0, "one only named is shown no sense");
    assert_eq!(named(4).len(), 0, "and asks on past both");

    tray.stand_asked(&second, &first_asked(), 4_000);
    tray.stand(&both, 5_000);
    assert_eq!(
        first_at(&tray),
        json!(5),
        "an ask shown nothing of it read nothing of it"
    );
}

/// What a session told only by the name its process gives is
/// shown of AAAAAA's records after the count `after`: none of a
/// sense taken of a unit its node's table opens to no cell but
/// some, and none taken at all where the node has read no table.
pub(super) fn asked_by_name(tray: &Tray, after: u64) -> Vec<Value> {
    tray.of("aaaaaa", "AAAAAA", after, Proof::Named)
}

/// Another source's changes, which the table of these cases opens
/// to fenced cells alone.
pub(super) const OSPREY: &str = "changes/git.example/jsama/osprey";

/// A table that opens tern's changes to every cell and osprey's to
/// fenced cells alone, as a node reads it, with its folder.
pub(super) fn tern_open_to_every_cell() -> (tempfile::TempDir, Open) {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("senses.json");
    let table = json!({"open": [TERN], "fenced": [OSPREY]}).to_string();
    fs::write(&file, table).expect("written");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).expect("its folder shut");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    let (open, why) = Open::read(Some(&file), &declarers);
    assert_eq!(why, None, "the table is taken");
    (dir, open)
}

/// A tray that rests, under a table it read, whose one cell senses
/// a change of tern's, told at the count 3 that it opened, and one
/// of osprey's, told so at 4; with its folder, its table's, and
/// what the cell says.
fn told_of_tern_and_osprey() -> (
    tempfile::TempDir,
    tempfile::TempDir,
    Tray,
    BTreeMap<String, Cell>,
) {
    told_under_a_table(true)
}

/// Such a tray, whose cell is told of tern's change before
/// osprey's where `tern_first` and of osprey's at 3 and tern's at 4
/// where not.
pub(super) fn told_under_a_table(
    tern_first: bool,
) -> (
    tempfile::TempDir,
    tempfile::TempDir,
    Tray,
    BTreeMap<String, Cell>,
) {
    let (dir, tray) = resting_tray();
    let (table, open) = tern_open_to_every_cell();
    tray.opened(&open);
    let osprey = format!("{OSPREY}/13");
    let said = [format!("{TERN}/12 on=state"), format!("{osprey} on=state")];
    let sensing = cells(&[("aaaaaa", cell("AAAAAA", &[&said[0], &said[1]]))]);
    tray.stand(&sensing, 1_000);
    let moves = [
        line(12, json!({"state": "open"})),
        json!({"unit": osprey, "fields": {"state": "open"}}),
    ];
    let [earlier, later] = if tern_first { [0, 1] } else { [1, 0] };
    found(&tray, &moves[earlier..=earlier], 2);
    found(&tray, &moves[later..=later], 3);
    assert_eq!(tray.seq(), 4, "two senses taken and two moves");
    (dir, table, tray, sensing)
}

// An ask by a count at or past a record's was its reader's word
// that it has it, whatever the asker could be shown: one proved
// only by name, asking on past a record its cell's own reader was
// shown and never got, marked it read.
#[test]
fn an_ask_only_named_is_no_word_that_a_cells_own_reader_has_what_rests() {
    let (dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");
    assert_eq!(asked_by_name(&tray, 4).len(), 0, "one named asks on");

    let again = started_again(&dir, &tray, |_| {});
    again.stand(&second, 61_000);
    let top = read(&again, 0)[0]["seq"].as_u64().expect("a count");
    again.stand(&both, 62_000);
    let told = read(&again, top);
    assert_eq!(
        told.len(),
        1,
        "an ask that could be shown neither says nothing of who has them: {told:?}"
    );
    assert_eq!(told[0]["want"], json!("sense@1"));
}

#[test]
fn an_ask_only_named_is_no_word_that_a_cells_own_reader_has_what_is_set_aside() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");

    tray.stand_asked(&second, &first_asked(), 4_000);
    assert_eq!(asked_by_name(&tray, 3).len(), 0, "one named, by its count");
    tray.stand(&both, 5_000);
    let told = shown(&tray, 4);
    assert_eq!(
        told.len(),
        1,
        "its own reader never asked on past it, so it is told once more: {told:?}"
    );
    assert_eq!(told[0]["want"], json!("sense@1"));
}

#[test]
fn an_ask_only_named_is_a_word_of_the_records_every_cell_may_read_and_no_other() {
    let (dir, _table, tray, _) = told_of_tern_and_osprey();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");
    assert_eq!(
        asked_by_name(&tray, 0).len(),
        1,
        "one named is shown tern's"
    );
    assert_eq!(asked_by_name(&tray, 4).len(), 0, "and asks on");

    let read = resting(&dir, &tray);
    let read: Vec<&Value> = read.iter().map(|record| &record["read"]).collect();
    assert_eq!(
        read,
        [&json!(true), &json!(false)],
        "it has the one it was shown, and says nothing of the one it wasn't"
    );
}

// Pins of four edges of the read proof. An ask by exactly the count
// of a record set aside is its reader's word that it has it. An ask
// by a count past the node's own, read as one after nought, is no
// such word of a record, standing or set aside. And an ask from
// beneath leaves a record set aside unread again whoever asks, one
// only named too: that costs a telling and never loses one, where
// the cell's own reader, proved by name alone for a while, starts
// over after an answer it never got.
#[test]
fn an_ask_by_the_count_of_a_record_set_aside_is_its_readers_word_that_it_has_it() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");

    tray.stand_asked(&second, &first_asked(), 4_000);
    assert_eq!(shown(&tray, 3).len(), 1, "an ask by its first's count");
    tray.stand(&both, 5_000);
    assert_eq!(first_at(&tray), json!(3), "it stands as it stood");
}

#[test]
fn an_ask_by_a_count_past_the_nodes_own_is_no_word_that_its_reader_has_a_record() {
    let (dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");
    assert_eq!(shown(&tray, 9).len(), 2, "one past the node's count");

    let again = started_again(&dir, &tray, |_| {});
    again.stand(&second, 61_000);
    let top = read(&again, 0)[0]["seq"].as_u64().expect("a count");
    again.stand(&both, 62_000);
    let told = read(&again, top);
    assert_eq!(
        told.len(),
        1,
        "a count the node never gave is read as nought, which says nothing: {told:?}"
    );
    assert_eq!(told[0]["want"], json!("sense@1"));
}

#[test]
fn an_ask_by_a_count_past_the_nodes_own_leaves_a_record_set_aside_unread_again() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");

    tray.stand_asked(&second, &first_asked(), 4_000);
    assert_eq!(shown(&tray, 9).len(), 1, "one past the node's count");
    assert_eq!(shown(&tray, 4).len(), 0, "its reader asks on");
    tray.stand(&both, 5_000);
    let told = shown(&tray, 4);
    assert_eq!(
        told.len(),
        1,
        "read as one after nought, it is beneath what was set aside: {told:?}"
    );
    assert_eq!(told[0]["want"], json!("sense@1"));
}

#[test]
fn an_ask_only_named_from_beneath_leaves_a_record_set_aside_unread_again() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");

    tray.stand_asked(&second, &first_asked(), 4_000);
    assert_eq!(asked_by_name(&tray, 0).len(), 0, "one named starts over");
    assert_eq!(shown(&tray, 4).len(), 0, "its own reader asks on");
    tray.stand(&both, 5_000);
    let told = shown(&tray, 4);
    assert_eq!(
        told.len(),
        1,
        "an ask from beneath, whoever made it, tells it once more: {told:?}"
    );
    assert_eq!(told[0]["want"], json!("sense@1"));
}

/// Has a gathering find AAAAAA saying neither of its two senses,
/// each judged wanted still, so the records of both are set aside.
fn set_both_aside(tray: &Tray) {
    let neither = cells(&[("aaaaaa", cell("AAAAAA", &[]))]);
    let wants = ["sense@1", "sense@2"].map(|want| ("aaaaaa".to_owned(), want.to_owned()));
    tray.stand_asked(&neither, &BTreeSet::from(wants), 4_000);
}

// Pins of what an ask only named says on past a record. Under a
// table its node read it speaks for a record set aside of a unit
// open to every cell and for no other, as it does of those that
// stand; it speaks for a refusal, which it is shown; and on past a
// record it may not be shown it does nothing, so the cell's own
// reader, asking on after it, still has what it was shown.
#[test]
fn an_ask_only_named_on_past_what_is_set_aside_speaks_for_what_every_cell_may_read() {
    let (_dir, _table, tray, sensing) = told_of_tern_and_osprey();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");

    set_both_aside(&tray);
    assert_eq!(asked_by_name(&tray, 4).len(), 0, "one named asks on");
    tray.stand(&sensing, 5_000);
    let told = shown(&tray, 4);
    assert_eq!(
        told.len(),
        1,
        "it has tern's, which it may be shown, and says nothing of osprey's: {told:?}"
    );
    assert_eq!(told[0]["want"], json!("sense@2"));
}

#[test]
fn an_ask_only_named_on_past_a_refusal_is_a_word_that_its_reader_has_it() {
    let (dir, tray) = resting_tray();
    let refused = Refused {
        id: "sense@1".to_owned(),
        why: "no row of the table opens it".to_owned(),
        named: Some("it is not taken".to_owned()),
    };
    let cell = Cell {
        address: "AAAAAA".to_owned(),
        taken: Vec::new(),
        refused: vec![refused],
        unshown: Vec::new(),
        fence: crate::declared::Kind::Strict,
        untold: None,
    };
    tray.stand(&cells(&[("aaaaaa", cell)]), 1_000);
    let named = asked_by_name(&tray, 0);
    assert_eq!(named.len(), 1, "one named is shown it");
    assert_eq!(
        named[0]["why"],
        json!("it is not taken"),
        "in the words kept for a reader not known to be its cell"
    );
    assert_eq!(
        resting(&dir, &tray)[0]["read"],
        json!(false),
        "shown, and not yet asked past"
    );
    assert_eq!(asked_by_name(&tray, 1).len(), 0, "which asks on");

    assert_eq!(
        resting(&dir, &tray)[0]["read"],
        json!(true),
        "its cell's reader was shown nothing, and the ask on past it speaks for it all the same"
    );
}

#[test]
fn an_ask_only_named_on_past_what_is_set_aside_leaves_it_for_its_reader_to_have() {
    let (_dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");

    tray.stand_asked(&second, &first_asked(), 4_000);
    assert_eq!(asked_by_name(&tray, 4).len(), 0, "one named asks on");
    assert_eq!(shown(&tray, 4).len(), 0, "and then its own reader");
    tray.stand(&both, 5_000);
    assert_eq!(
        first_at(&tray),
        json!(3),
        "the named ask did nothing to it, so its reader's ask on confirmed it"
    );
}

#[test]
fn an_ask_only_named_on_past_what_stands_leaves_it_for_its_reader_to_have() {
    let (dir, tray) = told_of_both();
    let rests_read = || -> Vec<Value> {
        let rested = resting(&dir, &tray);
        rested.iter().map(|record| record["read"].clone()).collect()
    };
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");
    assert_eq!(asked_by_name(&tray, 4).len(), 0, "one named asks on");
    assert_eq!(
        rests_read(),
        [json!(false), json!(false)],
        "which confirms neither"
    );
    assert_eq!(shown(&tray, 4).len(), 0, "and then its own reader");
    assert_eq!(
        rests_read(),
        [json!(true), json!(true)],
        "the named ask left neither unread, so its reader's ask on confirmed both"
    );
}

// Under a read table too, an ask only named on past a record set
// aside of a unit it may not be shown does not leave it unread, so
// its cell's own reader, asking on after it, has both. That such
// an ask does not confirm it either is held by the pin of what it
// speaks for, above.
#[test]
fn an_ask_only_named_on_past_what_is_set_aside_leaves_a_fenced_units_for_its_reader() {
    let (_dir, _table, tray, sensing) = told_of_tern_and_osprey();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");

    set_both_aside(&tray);
    assert_eq!(asked_by_name(&tray, 4).len(), 0, "one named asks on");
    assert_eq!(shown(&tray, 4).len(), 0, "and then its own reader");
    tray.stand(&sensing, 5_000);
    let told = shown(&tray, 4);
    assert_eq!(
        told,
        [json!(null); 0],
        "the named ask spoke for tern's and left osprey's as shown, which its reader's ask on confirmed"
    );
}
