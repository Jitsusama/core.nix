//! What the account says of a quest whose README has gone unread for
//! more than a day: a failure above the owners, and a field of its own.
//! `store_owners.rs` holds what it says under them of one unread less
//! long. Linux only, as those are.

use crate::cli::{Machine, write_file};
use crate::store_owners::said::{NOT_THERE, keeping, kept, one_unread, quoted, unread};
use crate::written::said::account;
use disk_guard::store_holders::Shape;
use disk_guard::store_kept::FILE;
use serde_json::{Value, json};
use terminal_kit::layout::Room;

// A README nobody mends stops every tree's builds clearing, and as
// one sentence under the owners it read as any other. It is dated
// by when it was last written, its folder where it has none.
#[test]
fn a_quest_unread_for_more_than_a_day_is_said_as_a_failure_above_the_owners() {
    // No quest and no tree owns a root: the quests are read all the same.
    let machine = keeping(&kept(&[(Shape::Folder, "/var/lib/updater/evaluated")]));
    let folder = machine.root.join("quests/QEST-20261122-CCCCCC");
    let torn = folder.join("README.md");
    write_file(&torn, "---\nstatus: active\n");
    let long = |machine: &Machine| {
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        let answer: Value = serde_json::from_str(&out).unwrap();
        answer["quests_unread_long"].clone()
    };
    let readme = quoted(&machine, "quests/QEST-20261122-CCCCCC/README.md");
    let cut_short = format!("{readme} has a frontmatter that never closes");
    assert_eq!(unread(&machine), json!([one_unread(&cut_short)]), "read");
    assert_eq!(long(&machine), Value::Null, "written this moment");
    let since = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_760_000_000);
    let dated = |path: &std::path::Path| {
        let file = std::fs::File::open(path).unwrap();
        file.set_modified(since).unwrap();
    };
    let failure = |why: &str| {
        format!(
            "A quest has been unread since 2025-10-09T08:53:20Z, and until it reads no \
             source that reads its folder clears a tree's builds as nobody's or as \
             idle: {why}."
        )
    };
    dated(&torn);
    assert_eq!(
        long(&machine),
        json!([failure(&cut_short)]),
        "written long ago"
    );
    // A terminal's line wears the failure's mark, its words hung
    // under their own, above the owners.
    let words = vec!["account".to_owned(), machine.root.display().to_string()];
    let (ended, said, _) = machine.ended_at([false, true, false], words, Room::Cells(60));
    assert!(ended.is_ok(), "the account failed");
    let opens = "\u{1b}[31m\u{2715}\u{1b}[0m A quest has been unread since \
                 2025-10-09T08:53:20Z, and\n  until it reads";
    let (line, owners) = (said.find(opens), said.find("OWNER OF OTHER ROOTS"));
    assert!(line.is_some() && line < owners, "not marked above: {said}");
    // With no README its folder dates it, and a README written
    // since is no longer long unread.
    std::fs::remove_file(&torn).unwrap();
    assert_eq!(
        long(&machine),
        Value::Null,
        "its folder written this moment"
    );
    dated(&folder);
    let absent = failure(&format!("{readme}: {NOT_THERE}"));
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
    dated(&machine.root.join("quests/CCCCCC"));
    let least = quoted(&machine, "quests/CCCCCC/README.md");
    let once = failure(&format!("{least}: {NOT_THERE}"));
    assert_eq!(long(&machine), json!([once]), "under both spellings");
}
