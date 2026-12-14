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
//! An answer the asks' folder didn't take is owed until it does,
//! and while one is owed, or the folder can't be listed, the tidy
//! names a time soon to look again by: nothing in the folder moves
//! as such a fault clears, so no watch wakes the daemon for it. An
//! answer owed is tried again no sooner than that time after its
//! last try: a try that fails once its file is made moves the
//! folder the daemon watches, and tried at every look it woke the
//! next look itself, with no pause (a council, 2026-12-13).
//!
//! What a folder failing before the look can't lay of an answer
//! owed is in owed.rs: a try that fails again in a look that
//! listed, an ask put up again once listed, and the clock running
//! or set back.
//!
//! Not held here: that the daemon is woken after the yes has said
//! its own lines. A case sees the lines and the wake by two roads,
//! with no order between them.

use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::Ordering;

use secret_asks::engine::LOOKS_AGAIN_MS;
use secret_asks::row::STAYS_MS;

use super::Stood;
use super::unread::{UNREADABLE, kept, no_folder_said};

mod owed;

/// The longest the daemon may leave before it looks again while a
/// fault of the folder's stands. The engine's own time is shorter;
/// held to this, a case fails for a daemon that waits out a row's
/// five minutes or an ask's ten, not for a time tuned.
const SOON_MS: i64 = 60_000;
/// The least it may leave: a time tuned down to nothing would have
/// the daemon list the folder without pause while a fault stands.
const NO_SPIN_MS: i64 = 1_000;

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

    /// The time on the engine's clock.
    fn at(&self) -> i64 {
        self.now.load(Ordering::SeqCst)
    }

    /// Whether `next`, a tidy's answer, is a time soon after now,
    /// and no sooner than a spin's.
    fn soon(&self, next: Option<i64>) -> bool {
        next.is_some_and(|at| at >= self.at() + NO_SPIN_MS && at <= self.at() + SOON_MS)
    }

    /// Where something left in the asks' folder under `name` stands.
    fn left(&self, name: &str) -> std::path::PathBuf {
        self.folder.join("asks").join(name)
    }

    /// How many asks are drawn.
    fn drawn(&self) -> usize {
        self.engine.rows().0.len()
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
    stood.now.fetch_add(LOOKS_AGAIN_MS, Ordering::SeqCst);
    stood.woken();
    assert_eq!(
        (
            stood.told_asker(&stood.id).0.as_deref(),
            stood.file().exists()
        ),
        (Some("ended"), false),
        "what the asker of such an ask was answered once its folder was back, and whether \
         the ask's file still stands"
    );
}

#[test]
fn an_ask_ended_while_its_folder_takes_no_answer_is_answered_once_it_does() {
    // The tidy ended an ask at its ten minutes while a file stood
    // where the asks' folder did: no answer could be written, the
    // ask's file stayed, and the engine kept neither. Its asker
    // heard nothing until the row had gone and something else woke
    // a look, which read the file as a new ask and told the day it
    // ran out a second time (a council, 2026-12-13). Whether the
    // row has gone by the time the folder is back changes nothing.
    for (name, row_gone) in [("owed-row-stands", false), ("owed-row-gone", true)] {
        let stood = Stood::with_an_ask(name);
        let past = stood.past_its_wait();
        let back = stood.no_folder();
        stood.now.store(past, Ordering::SeqCst);
        let next = stood.woken();
        stood.waits_no_more();
        assert_eq!(
            stood.told_holding("can't answer").len(),
            1,
            "how many times the journal was told an ask ended in no folder couldn't be \
             answered ({name})"
        );
        assert!(
            stood.soon(next),
            "the daemon would not look again soon with an answer unwritten and its folder \
             unlisted ({name}): it would look at {next:?}, and it is {}",
            stood.at()
        );
        if row_gone {
            stood.now.fetch_add(STAYS_MS + 1, Ordering::SeqCst);
            stood.woken();
            assert_eq!(
                stood.drawn(),
                0,
                "the asks drawn once an ended ask's row had stayed its time ({name})"
            );
        }
        back();
        if !row_gone {
            // The folder is back inside five seconds of the try that
            // failed: the answer waits its turn.
            let next = stood.woken();
            assert_eq!(
                (stood.told_asker(&stood.id).0, stood.soon(next)),
                (None, true),
                "what the asker of an ask ended in no folder was answered by a look inside \
                 five seconds of the try that failed, and whether the daemon would look \
                 again soon (it would look at {next:?}, and it is {})",
                stood.at()
            );
            stood.now.fetch_add(LOOKS_AGAIN_MS, Ordering::SeqCst);
        }
        stood.woken();
        assert_eq!(
            (
                stood.told_asker(&stood.id),
                stood.file().exists(),
                stood.told_holding("is answered now")
            ),
            (
                (
                    Some("ended".to_owned()),
                    Some("ended unanswered".to_owned())
                ),
                false,
                vec![format!("<6>secret-asks: {} is answered now", stood.id)]
            ),
            "what the asker of an ask ended in no folder was answered once the folder was \
             back, whether the ask's file still stands, and each line the journal was told \
             of it being answered now ({name})"
        );
        // Nothing of it is taken in again once its row has gone.
        stood.now.fetch_add(STAYS_MS + 1, Ordering::SeqCst);
        let next = stood.woken();
        let told = stood.read_nothing();
        assert_eq!(
            (
                told.matches("ASK_OUTCOME=expired\n").count(),
                stood.drawn(),
                next
            ),
            (1, 0, None),
            "how many times the day's readings hold that such an ask ran out, the asks \
             drawn after it, and when the daemon would look again ({name}): {told}"
        );
    }
}

#[test]
fn a_no_given_while_its_folder_takes_no_answer_is_answered_and_never_waits_again() {
    // A row stays five minutes and an ask waits ten, so a no whose
    // answer couldn't be written left a file that was taken in
    // again inside its wait, and drawn as waiting after he had
    // refused it.
    let stood = Stood::with_an_ask("owed-no");
    let yes = stood.yes();
    let back = stood.no_folder();
    let no = stood.engine.refuse(&yes);
    assert_eq!(
        no["refused"], true,
        "what a no to an ask whose folder is no folder is told: {no}"
    );
    stood.woken();
    stood.now.fetch_add(STAYS_MS + 1, Ordering::SeqCst);
    stood.woken();
    back();
    stood.woken();
    stood.woken();
    let told = stood.read_nothing();
    assert_eq!(
        (
            stood.told_asker(&stood.id),
            stood.file().exists(),
            stood.drawn(),
            told.matches("ASK_OUTCOME=").count()
        ),
        (
            (
                Some("refused".to_owned()),
                Some("refused by Joel".to_owned())
            ),
            false,
            0,
            1
        ),
        "what the asker of an ask refused in no folder was answered once the folder was \
         back and its row had gone, whether its file still stands, the asks drawn, and how \
         many readings the day holds of it: {told}"
    );
}

#[test]
fn an_answer_owed_to_an_ask_taken_away_since_is_forgotten() {
    // Its asker took the ask's file away and waits on nothing.
    // Written all the same, the answer stood in the folder for
    // nobody; kept owed, it had the daemon look again for good.
    // The mark of an ask that ran goes with it: left, the next
    // daemon to start said of an ask that had run to its end that
    // a restart ended it. One is laid by hand here, since an ask
    // can't be marked where its folder is no folder. The journal
    // is told the answer is let go: its last word on the ask was
    // that it couldn't be answered, with nothing to say that ended.
    // And the daemon next looks as the ended row's time is up,
    // which is held to the moment: held only to be no time soon,
    // a time a millisecond away passed.
    let stood = Stood::with_an_ask("owed-taken-away");
    let past = stood.past_its_wait();
    let back = stood.no_folder();
    stood.now.store(past, Ordering::SeqCst);
    stood.woken();
    let away = kept(&stood.folder.join("asks"));
    std::fs::remove_file(away.join(format!("{}.ask.json", stood.id)))
        .expect("the ask's file is taken away");
    std::fs::write(away.join(format!("{}.releasing", stood.id)), "")
        .expect("a mark is laid for the ask");
    back();
    let next = stood.woken();
    assert_eq!(
        (
            next,
            stood.told_asker(&stood.id).0,
            stood.left(&format!("{}.releasing", stood.id)).exists(),
            stood.told_holding("is gone")
        ),
        (
            Some(past + STAYS_MS),
            None,
            false,
            vec![format!(
                "<6>secret-asks: {}'s ask is gone, so the answer owed it is let go",
                stood.id
            )]
        ),
        "when the daemon would look again once an ask with an answer owed was taken away \
         (it is {}), what was written for its asker, whether its mark still stands, and \
         each line the journal was told of the ask being gone",
        stood.at()
    );
}

#[test]
fn a_mark_that_cant_be_taken_away_as_an_answer_owed_is_let_go_is_said() {
    // A mark's removal that failed was passed over, and the journal
    // told the answer was let go as of a clean end, while the mark
    // left has the next daemon to start answer the gone ask as
    // ended by a restart. A folder that holds something is laid at
    // the mark's name, which the removal of a file doesn't take.
    let stood = Stood::with_an_ask("owed-mark-stays");
    let past = stood.past_its_wait();
    let back = stood.no_folder();
    stood.now.store(past, Ordering::SeqCst);
    stood.woken();
    let away = kept(&stood.folder.join("asks"));
    std::fs::remove_file(away.join(format!("{}.ask.json", stood.id)))
        .expect("the ask's file is taken away");
    std::fs::create_dir_all(away.join(format!("{}.releasing", stood.id)).join("held"))
        .expect("a folder stands at the mark's name");
    back();
    stood.woken();
    assert_eq!(
        stood.told_holding("'s mark away"),
        vec![format!(
            "<4>secret-asks: can't take {}'s mark away: {}; the next daemon to start will \
             say a restart ended that ask",
            stood.id,
            std::io::Error::from_raw_os_error(libc::EISDIR)
        )],
        "each line the journal was told of a mark it couldn't take away, a folder that \
         holds something standing at the mark's name as the answer owed its ask was let go"
    );
}

#[test]
fn an_answer_owed_has_the_daemon_look_again_soon_though_its_folder_lists() {
    // Each case that owed an answer did so with its folder unlisted
    // at the last look, so that alone named the time, and a daemon
    // that looked again for no answer owed passed them all. A no
    // given in no folder, the folder back before any look, is owed
    // with the last look's listing whole: the row of it stays five
    // minutes, which is no time soon.
    let stood = Stood::with_an_ask("owed-lists");
    let yes = stood.yes();
    let back = stood.no_folder();
    stood.engine.refuse(&yes);
    back();
    let next = stood.engine.tidy();
    assert!(
        stood.soon(next),
        "the daemon would not look again soon with an answer owed and its folder listing: \
         it would look at {next:?}, and it is {}",
        stood.at()
    );
}

#[test]
fn something_put_in_the_way_of_an_answer_owed_ends_what_is_owed() {
    // The folder in an answer's way was weighed as the first write
    // failed and never after, so one put there once the answer was
    // owed kept it owed for the daemon's life, tried every five
    // seconds and saying nothing: what not owing such an answer was
    // written to refuse. Where it stood at the answer's own name
    // each try made its file and took it away again, which woke
    // the daemon's own watch. Both places are laid, and the
    // journal is told as what is owed ends, in the first failure's
    // words or not: at the place the answer is written from they
    // are the same. The line of that end says it is one: counted
    // only, two lines alike passed, and read in the journal the
    // last try looked like one more. It names the place found and
    // says the ask's file went with the answer: its reader had to
    // know both names to find what to take away, and wasn't told
    // why the asker now waits out its own limit. Each line is held
    // to its level and the ask's id, which the end's was not.
    for (name, place) in [
        ("owed-then-put", "{id}.answer.json"),
        ("owed-then-written", ".{id}.answer.json.writing"),
    ] {
        let stood = Stood::with_an_ask(name);
        let past = stood.past_its_wait();
        let back = stood.no_folder();
        stood.now.store(past, Ordering::SeqCst);
        stood.woken();
        back();
        let in_the_way = stood.left(&place.replace("{id}", &stood.id));
        std::fs::create_dir_all(in_the_way.join("held")).expect("a folder stands in the way");
        stood.now.fetch_add(LOOKS_AGAIN_MS, Ordering::SeqCst);
        stood.woken();
        stood.now.fetch_add(STAYS_MS + 1, Ordering::SeqCst);
        let next = stood.woken();
        let told = stood.told_holding("can't answer");
        let said = format!("<3>secret-asks: can't answer {}: ", stood.id);
        let ending = format!(
            "; a folder stands in its way at {}, so the answer is let go and the ask's file \
             taken away",
            place.replace("{id}", &stood.id)
        );
        let names: Vec<bool> = told.iter().map(|line| line.starts_with(&said)).collect();
        let lets_go: Vec<bool> = told.iter().map(|line| line.ends_with(&ending)).collect();
        assert_eq!(
            (
                next,
                stood.drawn(),
                stood.file().exists(),
                names,
                lets_go,
                in_the_way.join("held").exists()
            ),
            (None, 0, false, vec![true, true], vec![false, true], true),
            "when the daemon would look again with something put in the way of an answer \
             owed and its row gone, the asks drawn, whether the ask's file still stands, \
             whether each line the journal was told of it not being answered is an error's \
             that names the ask, whether each says the answer is let go and where the \
             folder stands, and whether what was put there stands ({name}): {told:?}"
        );
    }
}

#[test]
fn an_answer_its_asker_left_something_in_the_way_of_is_not_owed() {
    // A folder that holds something stands where the answer is
    // written from, which only who writes the asks' folder leaves
    // there. It costs that answer alone: owed, it had the daemon
    // look again every few seconds for as long as it was left.
    let stood = Stood::with_an_ask("owed-in-the-way");
    let in_the_way = stood
        .folder
        .join("asks")
        .join(format!(".{}.answer.json.writing", stood.id));
    std::fs::create_dir_all(in_the_way.join("held")).expect("a folder stands in the way");
    stood.now.store(stood.past_its_wait(), Ordering::SeqCst);
    stood.woken();
    stood.now.fetch_add(STAYS_MS + 1, Ordering::SeqCst);
    let next = stood.woken();
    assert_eq!(
        (
            next,
            stood.drawn(),
            stood.file().exists(),
            stood.told_holding("can't answer").len(),
            stood.told_holding("so the answer is let go").len(),
            in_the_way.join("held").exists()
        ),
        (None, 0, false, 1, 1, true),
        "when the daemon would look again with something left in an answer's way and its \
         row gone, the asks drawn, whether the ask's file still stands, how many times \
         the journal was told it couldn't be answered, how many of those say the answer \
         is let go, and whether what was left stands"
    );
}

#[test]
fn a_folder_that_cant_be_listed_has_the_daemon_look_again_soon_with_nothing_held() {
    // With nothing held the tidy named no time, and the daemon
    // waited on a watch that says nothing of a fault clearing: an
    // ask put up meanwhile stood undrawn until something else moved
    // in the folder.
    let stood = Stood::with_an_ask("unlisted-none-held");
    std::fs::remove_file(stood.file()).expect("the ask's file is taken away");
    let next = stood.woken();
    assert_eq!(
        (next, stood.drawn()),
        (None, 0),
        "when the daemon would look again with nothing held and its folder listing, and \
         the asks drawn"
    );
    let back = stood.no_folder();
    let next = stood.woken();
    assert!(
        stood.soon(next),
        "the daemon would not look again soon with nothing held and its folder unlisted: it \
         would look at {next:?}, and it is {}",
        stood.at()
    );
    back();
    let next = stood.woken();
    assert_eq!(
        next, None,
        "when the daemon would look again once its folder listed, with nothing held"
    );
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
