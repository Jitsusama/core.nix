//! What an account says has long been unread in a folder of quests an
//! entry of which won't list, which no real folder gives on demand.

use super::Ends;
use crate::workspaces::{Quest, Stood, Unread};
use std::path::PathBuf;

const DAY: f64 = 86_400.0;

/// Something unread at `at` for `why`, last written at `since`.
fn unread(at: &str, why: &str, since: f64) -> Unread {
    Unread {
        at: PathBuf::from(at),
        why: why.to_owned(),
        since: Some(since),
    }
}

// The quests that did list beside such an entry end no owner. One of
// them unread for a week was dropped with them, so a failure that was
// showing went away as its folder got worse.
#[test]
fn a_quest_long_unread_is_still_said_beside_an_entry_that_wont_list() {
    let opens = "\"/q/AAAAAA/README.md\" opens with no frontmatter";
    let quest = Quest {
        id: "AAAAAA".to_owned(),
        said: Err(unread("/q/AAAAAA", opens, 3.0 * DAY)),
    };
    let mut ends = Ends {
        at: 10.0 * DAY,
        ..Ends::default()
    };
    ends.take(Stood {
        quests: vec![quest],
        unlisted: Some(unread("/q", "\"/q\": lost", 9.5 * DAY)),
    });
    assert!(ends.read.is_empty(), "a quest beside it could end an owner");
    let of_the_quest = format!(
        "A quest has been unread since 1970-01-04T00:00:00Z, and until it reads no tree's \
         builds are cleared as nobody's or as idle: {opens}."
    );
    assert_eq!(
        ends.unread_long(),
        std::slice::from_ref(&of_the_quest),
        "with its folder under a day unlisted"
    );
    // The guard's date stands over the folder's last write, as over
    // a README's.
    ends.dated.insert(PathBuf::from("/q"), 8.0 * DAY);
    let of_the_folder = "A folder of quests hasn't listed since 1970-01-09T00:00:00Z, and \
                         until it lists no tree's builds are cleared as nobody's or as idle: \
                         \"/q\": lost.";
    assert_eq!(
        ends.unread_long(),
        [of_the_folder.to_owned(), of_the_quest],
        "with its folder found unlisted two days ago"
    );
}
