//! What the daemon does once it is woken, which is a look at the
//! asks' folder and then a tidy, and which yes wakes it.
//!
//! A yes past its ask's wait whose two readings differ ends nothing
//! and wakes the daemon to end the ask. The cases that held that
//! called the tidy alone, and the look that comes before it read a
//! folder it couldn't list as an empty one: every waiting ask was
//! let go unanswered, at the one moment a yes had just found the
//! folder failing (a council, 2026-12-13). Here each wake is
//! answered as the daemon answers it.
//!
//! Not held here: that the daemon is woken after the yes has said
//! its own lines. A case sees the lines and the wake by two roads,
//! with no order between them.

use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::Ordering;

use super::Stood;
use super::unread::{UNREADABLE, no_folder_said};

impl Stood {
    /// Answers a wake as the daemon's loop does: a look, then a
    /// tidy, whose answer is when it would next look.
    fn woken(&self) -> Option<i64> {
        self.engine.look();
        self.engine.tidy()
    }

    /// How many times the daemon was woken since that was last read.
    fn wakes(&self) -> usize {
        std::iter::from_fn(|| self.heard.try_recv().ok()).count()
    }

    /// Each line the journal was told of the asks' folder.
    fn told_of_folder(&self) -> Vec<String> {
        self.told_holding("the asks' folder")
    }
}

/// What the journal is told once of a folder that is no folder.
fn unlisted_said() -> String {
    format!(
        "<4>secret-asks: the asks' folder can't be listed, so each ask held waits on: {}",
        no_folder_said()
    )
}

#[test]
fn a_look_that_cant_list_the_asks_folder_lets_go_of_no_ask_and_says_so_once() {
    let stood = Stood::with_an_ask("unlisted");
    let back = stood.no_folder();
    stood.engine.look();
    stood.engine.look();
    let (rows, _) = stood.engine.rows();
    assert_eq!(
        rows.len(),
        1,
        "the asks drawn after two looks that couldn't list their folder: {rows:?}"
    );
    assert_eq!(
        stood.told_of_folder(),
        [unlisted_said()],
        "what two looks that couldn't list the asks' folder told the journal of it"
    );
    back();
    stood.engine.look();
    stood.engine.look();
    assert_eq!(
        stood.told_of_folder(),
        [
            unlisted_said(),
            "<6>secret-asks: the asks' folder lists again".to_owned()
        ],
        "what the journal was told of the asks' folder once it listed again, at two looks"
    );
    // The ask held through the fault is the one a yes then runs.
    let answer = stood.engine.release(&stood.yes());
    assert_eq!(
        answer["releasing"], true,
        "a yes to an ask held through looks that couldn't list its folder: {answer}"
    );
    let written = stood.released();
    assert_eq!(
        written["state"], "ran",
        "what came of an ask held through looks that couldn't list its folder: {written}"
    );
}

#[test]
fn a_fault_of_the_folders_that_comes_again_is_told_again() {
    // Told once for as long as it stands, not once for good: a
    // look that kept the fault's words past its end kept the next
    // fault, in the same words, to itself.
    let stood = Stood::with_an_ask("unlisted-twice");
    for _ in 0..2 {
        let back = stood.no_folder();
        stood.engine.look();
        back();
        stood.engine.look();
    }
    let again = "<6>secret-asks: the asks' folder lists again".to_owned();
    assert_eq!(
        stood.told_of_folder(),
        [unlisted_said(), again.clone(), unlisted_said(), again],
        "what the journal was told of an asks' folder that failed, listed, failed and listed"
    );
}

#[test]
fn a_yes_past_the_wait_whose_folder_fails_once_read_loses_no_ask_to_the_look_it_wakes() {
    // The yes reads its ask, the folder is made no folder, and the
    // second reading fails for that. The yes ends nothing and
    // wakes the daemon, whose look can't list the folder either.
    // It keeps the ask, and the tidy ends it by its ten minutes.
    let stood = Stood::with_an_ask("late-no-folder");
    let yes = stood.yes();
    stood.now.store(stood.past_its_wait(), Ordering::SeqCst);
    let back = stood.no_folder_once_read();
    stood.wakes();
    let answer = stood.engine.release(&yes);
    assert_eq!(
        (answer["error"]["message"].as_str(), stood.wakes()),
        (Some(UNREADABLE), 1),
        "what a yes past the wait whose folder failed once it was read is told, and how many \
         times it woke the daemon: {answer}"
    );
    stood.engine.look();
    let (rows, _) = stood.engine.rows();
    assert_eq!(
        (
            rows.len(),
            rows.first().and_then(|row| row["state"].as_str())
        ),
        (1, Some("waiting")),
        "the asks drawn after the look such a yes woke: {rows:?}"
    );
    assert_eq!(
        stood.told_of_folder(),
        [unlisted_said()],
        "what the look such a yes woke told the journal of the asks' folder"
    );
    assert!(
        stood.engine.tidy().is_some(),
        "the tidy such a yes woke named no time to look again by"
    );
    stood.waits_no_more();
    let told = stood.read_nothing();
    assert!(
        told.contains("ASK_OUTCOME=expired\n"),
        "the journal isn't told the ask ran out at the tidy such a yes woke: {told}"
    );
    back();
}

#[test]
fn a_yes_at_a_locked_screen_whose_readings_differ_wakes_the_daemon_only_past_the_wait() {
    // No case laid a yes that was locked, past the wait and unlike
    // at once, so an engine that woke the daemon only where the
    // screen wasn't locked passed every one, and his row drew the
    // stale ask as waiting until the daemon's own wait ran out (a
    // council, 2026-12-13). Inside the wait such a yes wakes
    // nothing: nothing moved that a row draws.
    for (name, late, over) in [
        ("locked-late-shut", true, false),
        ("locked-late-over", true, true),
        ("locked-soon-shut", false, false),
        ("locked-soon-over", false, true),
    ] {
        let stood = Stood::with_an_ask(name);
        let yes = stood.yes();
        if late {
            stood.now.store(stood.past_its_wait(), Ordering::SeqCst);
        }
        if over {
            stood.written_over_once_read();
        } else {
            let file = stood.file();
            stood.once_read(move || {
                std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000))
                    .expect("the ask's file is shut");
            });
        }
        stood.locked.store(true, Ordering::SeqCst);
        stood.wakes();
        let answer = stood.engine.release(&yes);
        let row = stood.row();
        assert_eq!(
            (
                answer["error"]["said"].as_str(),
                row["state"].as_str(),
                stood.answered().as_str(),
                stood.told_of_file(),
                stood.wakes(),
            ),
            (
                Some(stood.words.fill("locked", &[]).as_str()),
                Some("waiting"),
                "",
                Vec::new(),
                usize::from(late),
            ),
            "what a yes at a locked screen whose readings differ is told, its row's state, the \
             answer written, the journal's lines of its file and how many times the daemon \
             was woken ({name}): {answer}"
        );
        let told = stood.read_nothing();
        assert!(
            told.contains("ASK_OUTCOME=locked\n") && !told.contains("ASK_OUTCOME=changed"),
            "what the day's readings hold of such a yes ({name}): {told}"
        );
        if late {
            stood.woken();
            assert_eq!(
                (
                    stood.told_asker(&stood.id).0.as_deref(),
                    stood.file().exists()
                ),
                (Some("ended"), false),
                "what the daemon such a yes woke answered the asker, and whether the ask's \
                 file still stands ({name})"
            );
        }
    }
}

#[test]
fn a_yes_past_the_wait_whose_ask_was_written_over_wakes_the_daemon_once() {
    // Such a yes is told the ask changed by the door any changed
    // ask is, which wakes the daemon itself: woken for the wait as
    // well, the daemon looked and tidied twice for one yes.
    let stood = Stood::with_an_ask("late-over");
    let yes = stood.yes();
    stood.now.store(stood.past_its_wait(), Ordering::SeqCst);
    stood.written_over_once_read();
    stood.wakes();
    let answer = stood.engine.release(&yes);
    assert_eq!(
        (answer["error"]["code"].as_str(), stood.wakes()),
        (Some("changed"), 1),
        "what a yes past the wait whose ask was written over once read is told, and how many \
         times it woke the daemon: {answer}"
    );
}
