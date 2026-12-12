//! What the account says of a quest whose README has gone unread for
//! more than a day, and of a folder of quests that hasn't listed for
//! as long: a failure above the owners, and a field of its own.
//! `store_owners.rs` holds what it says under them of one unread less
//! long. Linux only, as those are.

use crate::cli::{Machine, write_file};
use crate::daemon::touch;
use crate::store_owners::said::{NOT_THERE, keeping, kept, one_unread, quoted, unread};
use crate::written::said::account;
use disk_guard::store_holders::Shape;
use disk_guard::store_kept::FILE;
use serde_json::{Value, json};
use std::path::Path;
use terminal_kit::layout::Room;

/// A machine whose store's roots no quest and no tree owns: the
/// quests are read all the same.
fn machine() -> Machine {
    keeping(&kept(&[(Shape::Folder, "/var/lib/updater/evaluated")]))
}

/// What `machine`'s account says has long been unread.
fn long(machine: &Machine) -> Value {
    let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
    let answer: Value = serde_json::from_str(&out).unwrap();
    answer["quests_unread_long"].clone()
}

/// The wall clock's second `hours` before now, and how an account
/// says it.
fn ago(hours: i64) -> (i64, String) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let at = i64::try_from(now.as_secs()).unwrap() - hours * 3600;
    (at, terminal_kit::time::rfc3339(at))
}

/// The failure of a quest unread `since` then, for `why`.
fn failure(since: &str, why: &str) -> String {
    format!(
        "A quest has been unread since {since}, and until it reads no tree's builds are \
         cleared as nobody's or as idle: {why}."
    )
}

// A README nobody mends stops every tree's builds clearing, and as
// one sentence under the owners it read as any other. It is dated
// by when it was last written, its folder where it has none, and is
// a failure a day on: an hour under says nothing, an hour over does.
#[test]
fn a_quest_unread_for_more_than_a_day_is_said_as_a_failure_above_the_owners() {
    let machine = machine();
    let folder = machine.root.join("quests/QEST-20261122-CCCCCC");
    let torn = folder.join("README.md");
    write_file(&torn, "---\nstatus: active\n");
    let readme = quoted(&machine, "quests/QEST-20261122-CCCCCC/README.md");
    let cut_short = format!("{readme} has a frontmatter that never closes");
    assert_eq!(unread(&machine), json!([one_unread(&cut_short)]), "read");
    assert_eq!(long(&machine), Value::Null, "written this moment");
    let (under, _) = ago(23);
    touch(&torn, under);
    assert_eq!(long(&machine), Value::Null, "written under a day ago");
    let (over, since) = ago(25);
    touch(&torn, over);
    let written_long_ago = json!([failure(&since, &cut_short)]);
    assert_eq!(long(&machine), written_long_ago, "written over a day ago");
    // A terminal's line wears the failure's mark, its words hung
    // under their own, above the owners.
    let words = vec!["account".to_owned(), machine.root.display().to_string()];
    let (ended, said, _) = machine.ended_at([false, true, false], words, Room::Cells(60));
    assert!(ended.is_ok(), "the account failed");
    let opens = format!(
        "\u{1b}[31m\u{2715}\u{1b}[0m A quest has been unread since {since}, and\n  until it \
         reads"
    );
    let (line, owners) = (said.find(&opens), said.find("OWNER OF OTHER ROOTS"));
    assert!(line.is_some() && line < owners, "not marked above: {said}");
    // With no README its folder dates it.
    std::fs::remove_file(&torn).unwrap();
    assert_eq!(
        long(&machine),
        Value::Null,
        "its folder written this moment"
    );
    touch(&folder, over);
    let absent = failure(&since, &format!("{readme}: {NOT_THERE}"));
    assert_eq!(
        long(&machine),
        json!([absent]),
        "its folder written long ago"
    );
    // Where the guard kept nothing of the store it is said alone.
    std::fs::remove_file(machine.env.system_state.join(FILE)).unwrap();
    assert_eq!(
        long(&machine),
        json!([absent]),
        "with nothing of the store kept"
    );
    let said = account(&machine);
    assert!(said.ends_with(&absent), "{absent:?} doesn't end: {said}");
    // One under both spellings of its folder is said once.
    std::fs::create_dir_all(machine.root.join("quests/CCCCCC")).unwrap();
    touch(&machine.root.join("quests/CCCCCC"), over);
    let least = quoted(&machine, "quests/CCCCCC/README.md");
    let once = failure(&since, &format!("{least}: {NOT_THERE}"));
    assert_eq!(long(&machine), json!([once]), "under both spellings");
}

// A going quest's README is written daily, and one that stayed cut
// short through each write was unread for under a day for ever. The
// guard's memory keeps the date its look first found it by.
#[test]
fn a_quest_written_again_and_still_unread_keeps_the_date_its_guard_found_it_by() {
    let machine = machine();
    let folder = machine.root.join("quests/QEST-20261122-CCCCCC");
    let torn = folder.join("README.md");
    write_file(&torn, "---\nstatus: active\n");
    let readme = quoted(&machine, "quests/QEST-20261122-CCCCCC/README.md");
    let cut_short = format!("{readme} has a frontmatter that never closes");
    let memory = machine.env.state.join(disk_guard::state::MEMORY);
    let remembers = |quest: &Path, since: i64| {
        let dated = json!({ "version": 1, "quests_unread": { quest.to_str().unwrap(): since } });
        write_file(&memory, &dated.to_string());
    };
    let (over, since) = ago(25);
    // A quest that reads, or isn't there, is said by no date kept.
    remembers(&machine.root.join("quests/QEST-20261122-DDDDDD"), over);
    assert_eq!(long(&machine), Value::Null, "dated for another quest");
    remembers(&folder, over);
    let found_long_ago = json!([failure(&since, &cut_short)]);
    assert_eq!(long(&machine), found_long_ago, "written this moment");
    // A memory that won't read dates nothing, and its last write does.
    write_file(&memory, "{ \"quests_unread\": ");
    assert_eq!(long(&machine), Value::Null, "with its memory cut short");
}

// A folder of quests that won't list stops the guard as a quest
// unread does, and is the one that never mends itself; so is a quest
// whose folder is a link to nothing. Each is dated by its link.
#[test]
fn a_folder_that_wont_list_and_a_quest_linked_to_nothing_are_failures_a_day_on() {
    let machine = machine();
    let quests = machine.root.join("quests");
    let gone = machine.root.join("gone");
    std::fs::remove_dir_all(&quests).unwrap();
    std::os::unix::fs::symlink(&gone, &quests).unwrap();
    assert_eq!(long(&machine), Value::Null, "linked this moment");
    let (over, since) = ago(25);
    touch(&quests, over);
    let unlisted = format!(
        "A folder of quests hasn't listed since {since}, and until it lists no tree's builds \
         are cleared as nobody's or as idle: {}: {NOT_THERE}.",
        quoted(&machine, "quests")
    );
    assert_eq!(long(&machine), json!([unlisted]), "linked long ago");
    std::fs::remove_file(&quests).unwrap();
    let quest = quests.join("QEST-20261122-CCCCCC");
    std::fs::create_dir_all(&quests).unwrap();
    std::os::unix::fs::symlink(&gone, &quest).unwrap();
    assert_eq!(long(&machine), Value::Null, "a quest linked this moment");
    touch(&quest, over);
    let linked = format!(
        "{}: {NOT_THERE}",
        quoted(&machine, "quests/QEST-20261122-CCCCCC")
    );
    let linked_long_ago = json!([failure(&since, &linked)]);
    assert_eq!(long(&machine), linked_long_ago, "a quest linked long ago");
}
