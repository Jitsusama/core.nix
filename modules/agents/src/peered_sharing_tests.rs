//! Who may say the screen is shared and who takes it back: the one
//! that said it, while it runs, with a table nothing can read held as
//! shared.

use serde_json::json;

use super::*;

/// A stand-in process: told by a number, and running until a case
/// says it ended.
#[derive(Debug)]
struct Stood(u32, std::rc::Rc<std::cell::Cell<bool>>);

impl Sharer for Stood {
    fn runs(&self) -> bool {
        self.1.get()
    }

    fn is(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

#[test]
fn only_who_said_the_screen_shared_takes_it_back() {
    assert!(
        PEERED.contains(&SHARING),
        "who says the screen's sharing is asked of its connection"
    );
    let runs = std::rc::Rc::new(std::cell::Cell::new(true));
    let shell = || Some(Stood(7, std::rc::Rc::clone(&runs)));
    let other = || Some(Stood(9, std::rc::Rc::new(std::cell::Cell::new(true))));
    let mut sharing = Sharing::default();
    assert!(!sharing.said(other(), false), "nobody said it shared");
    assert!(sharing.said(shell(), true), "the shell says it shared");
    assert!(sharing.said(shell(), true), "and says so again");
    assert!(
        sharing.said(other(), false),
        "another's word takes back nothing of the shell's"
    );
    assert!(
        sharing.said(None, false),
        "nor does one whose sender couldn't be told"
    );
    assert!(
        !sharing.said(shell(), false),
        "the shell takes back its own, said twice, at once"
    );
    assert!(sharing.said(other(), true), "another may say it shared");
    assert!(sharing.said(shell(), true), "beside the shell");
    assert!(
        sharing.said(shell(), false),
        "the shell's taking back leaves the other's standing"
    );
    assert!(!sharing.said(other(), false), "which the other takes back");
    assert!(
        sharing.said(shell(), true),
        "the shell says it shared once more"
    );
    runs.set(false);
    assert!(
        !sharing.said(other(), false),
        "one that ended holds it shared no longer, as the next word is heard"
    );
    assert!(
        sharing.said(None, true),
        "shared is taken from a sender that couldn't be told"
    );
    assert!(
        !sharing.said(None, false),
        "and is held only until the next word"
    );
}

#[test]
fn the_loop_is_told_of_sharing_while_the_table_is_held() {
    let sharers = Mutex::new(Sharing::default());
    let shell = Stood(7, std::rc::Rc::new(std::cell::Cell::new(true)));
    let mut told = Vec::new();
    let sharing = said_and_told(&sharers, Some(shell), true, |sharing| {
        let held = matches!(sharers.try_lock(), Err(std::sync::TryLockError::WouldBlock));
        told.push((sharing, held));
    });
    assert_eq!(
        (sharing, told),
        (true, vec![(true, true)]),
        "told once as shared, the table held as it was told"
    );
}

#[test]
fn a_table_nothing_can_read_holds_the_screen_shared() {
    let sharers = Mutex::new(Sharing::<Stood>::default());
    // Unwound past the held table without the panic's line, which
    // is what leaves it unreadable.
    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _held = sharers.lock();
        std::panic::resume_unwind(Box::new(()));
    }));
    let mut told = Vec::new();
    let sharing = said_and_told(&sharers, None, false, |sharing| told.push(sharing));
    assert_eq!(
        (unwound.is_err(), sharers.is_poisoned(), sharing, told),
        (true, true, true, vec![true]),
        "«not shared» said to a table nothing can read is answered and told as shared"
    );
}

#[test]
fn an_ask_says_the_screen_shared_unless_it_says_it_isnt() {
    for (said, shared) in [
        (json!({"ask": "sharing", "sharing": true}), true),
        (json!({"ask": "sharing", "sharing": false}), false),
        (json!({"ask": "sharing"}), true),
        (json!({"ask": "sharing", "sharing": "false"}), true),
        (json!({"ask": "sharing", "sharing": 0}), true),
        (json!({"ask": "sharing", "sharing": null}), true),
    ] {
        assert_eq!(
            says_shared(&said),
            shared,
            "{said} says the screen shared: {shared}"
        );
    }
}
