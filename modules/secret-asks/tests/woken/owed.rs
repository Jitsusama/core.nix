//! The turns of an answer owed that a folder failing before the
//! look can't lay: a try that fails again in a look that listed, an
//! ask put up again in the moment after the listing, a clock that
//! runs while the tidy works, and one set back.
//!
//! Each was read from the source alone until the engine took
//! something to do once a look has listed
//! (`Engine::with_once_listed`), and a pause of one millisecond, a
//! second failure left unstamped and a failure said at every try
//! each passed every case (a council, 2026-12-13).
//!
//! A try that fails again in words unlike the first's is laid one
//! folder up: whatever stands where the asks' folder did, the system
//! fails the making of it in the same words, and a file where that
//! folder's own folder stood fails it in others (a council,
//! 2026-12-13).

use std::sync::atomic::Ordering;

use secret_asks::engine::LOOKS_AGAIN_MS;

use super::super::Stood;
use super::super::unread::{kept, no_folder_said, put_back, taken_away};

impl Stood {
    /// Has the asks' folder made no folder once the next look has
    /// listed it, and answers what puts it back.
    fn no_folder_once_listed(&self) -> impl FnOnce() {
        let asks = self.folder.join("asks");
        let stands = asks.clone();
        self.once_listed(move || taken_away(&stands));
        move || put_back(&asks)
    }

    /// Has the folder the asks' folder stands in made no folder once
    /// the next look has listed, and answers what puts it back.
    fn nowhere_once_listed(&self) -> impl FnOnce() {
        let (stands, folder) = (self.folder.clone(), self.folder.clone());
        self.once_listed(move || taken_away(&stands));
        move || put_back(&folder)
    }

    /// Ends the ask at its wait in a folder that is no folder, so
    /// its answer is owed, and puts the folder back.
    fn owed_an_answer(&self) {
        let past = self.past_its_wait();
        let back = self.no_folder();
        self.now.store(past, Ordering::SeqCst);
        self.woken();
        self.waits_no_more();
        back();
    }

    /// What the ask's asker was answered, and how many times the
    /// journal was told it couldn't be.
    fn answered_and_refusals(&self) -> (Option<String>, usize) {
        (
            self.told_asker(&self.id).0,
            self.told_holding("can't answer").len(),
        )
    }
}

#[test]
fn a_try_of_an_answer_owed_that_fails_again_waits_five_seconds_more_and_says_no_second_line() {
    // The first failure is stamped as the answer is owed. The
    // second was stamped by a line no case reached: without it
    // every look after the first retry tried again, each try
    // moving the folder the daemon watches, which is the spin the
    // pause was written to end, five seconds late.
    let stood = Stood::with_an_ask("owed-fails-twice");
    stood.owed_an_answer();
    stood.now.fetch_add(LOOKS_AGAIN_MS, Ordering::SeqCst);
    let back = stood.no_folder_once_listed();
    stood.woken();
    back();
    let next = stood.woken();
    assert_eq!(
        (stood.answered_and_refusals(), stood.soon(next)),
        ((None, 1), true),
        "what the asker of an answer whose second try failed in a folder that listed was \
         answered by a look at the same moment, how many times the journal was told it \
         couldn't be answered, and whether the daemon would look again soon (it would \
         look at {next:?}, and it is {})",
        stood.at()
    );
    stood.now.fetch_add(LOOKS_AGAIN_MS - 1, Ordering::SeqCst);
    stood.woken();
    assert_eq!(
        stood.answered_and_refusals(),
        (None, 1),
        "what such an asker was answered a millisecond short of five seconds after the \
         second try, and how many times the journal was told it couldn't be answered"
    );
    stood.now.fetch_add(1, Ordering::SeqCst);
    stood.woken();
    assert_eq!(
        (
            stood.answered_and_refusals(),
            stood.told_holding("is answered now").len()
        ),
        ((Some("ended".to_owned()), 1), 1),
        "what such an asker was answered five seconds after the second try, how many \
         times the journal was told it couldn't be answered, and how many times that it \
         is answered now"
    );
}

#[test]
fn a_try_that_fails_again_in_other_words_says_them_once() {
    // A fault whose cause changes while an answer is owed is said
    // as it changes and not at each try after: with the line that
    // says it dropped, or the words kept left as the first's, every
    // case passed.
    let stood = Stood::with_an_ask("owed-other-words");
    stood.owed_an_answer();
    for _ in 0..2 {
        stood.now.fetch_add(LOOKS_AGAIN_MS, Ordering::SeqCst);
        let back = stood.nowhere_once_listed();
        stood.woken();
        back();
    }
    let said = |why: String| format!("<3>secret-asks: can't answer {}: {why}", stood.id);
    assert_eq!(
        stood.told_holding("can't answer"),
        vec![
            said(std::io::Error::from_raw_os_error(libc::EEXIST).to_string()),
            said(no_folder_said())
        ],
        "each line the journal was told of an answer that couldn't be written: one try \
         with a file where the asks' folder stood, then two with a file where that \
         folder's own folder stood"
    );
    stood.now.fetch_add(LOOKS_AGAIN_MS, Ordering::SeqCst);
    stood.woken();
    assert_eq!(
        stood.answered_and_refusals(),
        (Some("ended".to_owned()), 2),
        "what the asker of such an answer was answered once both folders were back, and \
         how many times the journal was told it couldn't be answered"
    );
}

#[test]
fn a_look_inside_an_answers_pause_has_the_tidy_name_that_answers_turn() {
    // The tidy named five seconds from its own reading at every
    // wake while an answer was owed. Woken inside the pause, by a
    // yes or another ask, it named a time up to five seconds past
    // the answer's turn, and the daemon slept through the turn.
    let stood = Stood::with_an_ask("owed-woken-in-the-pause");
    stood.owed_an_answer();
    let tried = stood.at();
    stood.now.fetch_add(LOOKS_AGAIN_MS - 100, Ordering::SeqCst);
    let next = stood.woken();
    assert_eq!(
        next,
        Some(tried + LOOKS_AGAIN_MS),
        "when the daemon would look again, woken a tenth of a second short of five \
         seconds after the try of an answer owed failed at {tried} (it is {})",
        stood.at()
    );
}

#[test]
fn a_tidy_with_the_clock_behind_an_answers_last_try_names_now() {
    // A look tries such an answer at once, so its turn has come:
    // named five seconds on, it waited them for nothing. The
    // answer is a no's, given in no folder and the folder back
    // before any look, so the last look's listing is whole: a
    // folder that can't be listed is looked at again in five
    // seconds whatever is owed.
    let stood = Stood::with_an_ask("owed-clock-back-tidy");
    let yes = stood.yes();
    let back = stood.no_folder();
    stood.engine.refuse(&yes);
    back();
    stood.now.fetch_sub(60_000, Ordering::SeqCst);
    let next = stood.engine.tidy();
    assert_eq!(
        next,
        Some(stood.at()),
        "when the daemon would look again with an answer owed and the clock a minute \
         behind the try that failed (it is {})",
        stood.at()
    );
}

#[test]
fn an_ask_put_up_again_as_its_answer_owed_is_forgotten_stands_and_is_read_by_the_look_after() {
    // The look listed no file for the ask, so what is owed it is
    // forgotten. Forgetting took away whatever stood at the ask's
    // path by then as well as its mark: an ask put up again under
    // the id in that moment was removed unread, and its asker
    // waited out its own limit. And the journal's last word on the
    // answer was that it couldn't be written.
    let stood = Stood::with_an_ask("owed-gone-put-again");
    let said = std::fs::read(stood.file()).expect("the ask reads");
    let past = stood.past_its_wait();
    let back = stood.no_folder();
    stood.now.store(past, Ordering::SeqCst);
    stood.woken();
    let away = kept(&stood.folder.join("asks"));
    std::fs::remove_file(away.join(format!("{}.ask.json", stood.id)))
        .expect("the ask's file is taken away");
    back();
    let file = stood.file();
    stood.once_listed(move || std::fs::write(&file, &said).expect("the ask is put up again"));
    stood.engine.look();
    assert_eq!(
        (
            stood.file().exists(),
            stood.told_holding("is gone"),
            stood.told_holding("'s mark away").len()
        ),
        (
            true,
            vec![format!(
                "<6>secret-asks: {}'s ask is gone, so the answer owed it is let go",
                stood.id
            )],
            0
        ),
        "whether an ask put up again once the look had listed none under its id still \
         stands, each line the journal was told of the ask being gone, and how many it \
         was told of a mark it couldn't take away, the ask having none"
    );
    // Left standing, it was passed over by every look for as long
    // as the ended row of the ask before it was held, five minutes,
    // and by the look as that row went: its asker waited out its
    // own limit all the same (a council, 2026-12-13). Put up as it
    // was, its ten minutes are over, so read it is ended at once.
    stood.woken();
    assert_eq!(
        (
            stood.told_asker(&stood.id).0,
            stood.file().exists(),
            stood.drawn()
        ),
        (Some("ended".to_owned()), false, 1),
        "what the asker of an ask put up again under an id whose answer was let go was \
         answered by the look after, whether its file still stands, and how many asks \
         are drawn, the ended row of the one before it among them"
    );
}

#[test]
fn the_tidy_that_owes_an_answer_names_a_time_at_which_its_turn_has_come() {
    // The tidy read the time once, ended the ask, and named five
    // seconds from that reading. The failed write is stamped by a
    // later one, so the look at the time named came inside the
    // pause by the difference, and the first retry waited ten
    // seconds. The clock here runs a millisecond at each reading
    // while the tidy works, and stands still for the look.
    let stood = Stood::with_an_ask("owed-stamped-late");
    let past = stood.past_its_wait();
    let back = stood.no_folder();
    stood.now.store(past, Ordering::SeqCst);
    stood.ticks.store(1, Ordering::SeqCst);
    let next = stood.woken();
    stood.ticks.store(0, Ordering::SeqCst);
    back();
    let next = next.expect("the tidy that owes an answer names a time to look again by");
    stood.now.store(next, Ordering::SeqCst);
    stood.woken();
    assert_eq!(
        stood.answered_and_refusals(),
        (Some("ended".to_owned()), 1),
        "what the asker of an ask the tidy ended in no folder was answered by the look at \
         the time that tidy named ({next}), the clock having run while it worked, and how \
         many times the journal was told it couldn't be answered"
    );
}

#[test]
fn an_answer_owed_is_tried_at_once_where_the_clock_went_back() {
    // A clock set back puts the last try in the time to come. Held
    // to wait five seconds past it, the answer waited out however
    // far the clock went.
    let stood = Stood::with_an_ask("owed-clock-back");
    stood.owed_an_answer();
    stood.now.fetch_sub(60_000, Ordering::SeqCst);
    stood.woken();
    assert_eq!(
        stood.answered_and_refusals(),
        (Some("ended".to_owned()), 1),
        "what the asker of an answer owed was answered by a look with the clock a minute \
         behind the try that failed, and how many times the journal was told it couldn't \
         be answered"
    );
}
