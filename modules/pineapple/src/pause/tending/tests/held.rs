//! What the journal is told once what a stop couldn't hold is held
//! again, and the looks that say nothing of it.

use super::*;
use crate::pause::standing::{Asked, gather};

/// What a tend couldn't hold of `what`.
fn fails(what: &str) -> Unheld {
    Unheld {
        what: what.to_owned(),
        why: format!("couldn't hold {what}"),
    }
}

/// A tend that listed agents' starts while `stop-all-1` stood and
/// couldn't hold each of `whats`.
fn failing(whats: &[&str]) -> Tended {
    Tended {
        unheld: whats.iter().map(|what| fails(what)).collect(),
        ..asked("stop-all-1", &[])
    }
}

/// The line told of `what` that couldn't be held, as the hour's `nth`.
fn told_of(what: &str, nth: usize) -> String {
    rationed(&format!("<4>couldn't hold {what}"), nth)
}

#[test]
fn a_look_where_what_it_rests_on_fails_says_nothing_of_what_couldnt_be_held() {
    for (what, on, over, back) in [
        (
            "work",
            "work's list",
            "none of agents' work or timers started since the stop is left unnoted",
            "agents' work is listed again",
        ),
        (
            "work",
            "timers' list",
            "none of agents' work or timers started since the stop is left unnoted",
            "agents' timers are listed again",
        ),
        (
            "timers",
            "timers' list",
            "none of agents' timers is left running",
            "agents' timers are listed again",
        ),
        (
            "timers",
            "work",
            "none of agents' timers is left running",
            "none of agents' work or timers started since the stop is left unnoted",
        ),
        (
            "work's freeze",
            "work's list",
            "none of agents' work systemd lists as running is left unfrozen",
            "agents' work is listed again",
        ),
        (
            "work's freeze",
            "work",
            "none of agents' work systemd lists as running is left unfrozen",
            "none of agents' work or timers started since the stop is left unnoted",
        ),
        (
            "starts in late",
            "record",
            "agents' starts in late stand refused",
            "what a stop notes of agents' starts can be written again",
        ),
        (
            "starts",
            "record",
            "agents' starts stand refused",
            "what a stop notes of agents' starts can be written again",
        ),
    ] {
        let mut tending = Tending::default();
        assert_eq!(
            tending.lines(&failing(&[what]), 0),
            vec![told_of(what, 1)],
            "{what} that couldn't be held is told"
        );
        assert_eq!(
            tending.lines(&failing(&[on]), MINUTE),
            vec![told_of(on, 1)],
            "a look where {on} fails looked at none of {what}, so nothing says it is \
             held again"
        );
        assert!(
            tending.lines(&failing(&[what, on]), 2 * MINUTE).is_empty(),
            "nor has it ended: failing after in the same words, it is held back as \
             told within the hour"
        );
        let mut both = tending.lines(&failing(&[]), 3 * MINUTE);
        both.sort();
        let mut each = vec![over.to_owned(), back.to_owned()];
        each.sort();
        assert_eq!(
            both, each,
            "and a look where neither fails says each is held again"
        );
        assert!(tending.lines(&failing(&[]), 4 * MINUTE).is_empty(), "once");
    }
}

#[test]
fn a_look_where_something_else_fails_still_says_what_is_held_again() {
    for (what, other, over) in [
        (
            "work's freeze",
            "timers' list",
            "none of agents' work systemd lists as running is left unfrozen",
        ),
        (
            "work's freeze",
            "timers",
            "none of agents' work systemd lists as running is left unfrozen",
        ),
        (
            "timers",
            "work's list",
            "none of agents' timers is left running",
        ),
        (
            "timers",
            "work's freeze",
            "none of agents' timers is left running",
        ),
        (
            "work's list",
            "work's freeze",
            "agents' work is listed again",
        ),
        ("work's list", "work", "agents' work is listed again"),
        ("timers' list", "timers", "agents' timers are listed again"),
        ("timers' list", "work", "agents' timers are listed again"),
        (
            "work",
            "timers",
            "none of agents' work or timers started since the stop is left unnoted",
        ),
        (
            "work",
            "record",
            "none of agents' work or timers started since the stop is left unnoted",
        ),
        (
            "record",
            "starts in late",
            "what a stop notes of agents' starts can be written again",
        ),
        (
            "record",
            "work",
            "what a stop notes of agents' starts can be written again",
        ),
        (
            "starts in late",
            "starts in work",
            "agents' starts in late stand refused",
        ),
        (
            "starts in late",
            "work's list",
            "agents' starts in late stand refused",
        ),
    ] {
        let mut tending = Tending::default();
        tending.lines(&failing(&[what]), 0);
        assert_eq!(
            tending.lines(&failing(&[other]), MINUTE),
            vec![over.to_owned(), told_of(other, 1)],
            "{what} rests on nothing of {other}, so a look where that fails says \
             {what} is held again, before what fails"
        );
    }
}

#[test]
fn what_is_held_again_is_said_only_where_it_was_looked_at_and_told() {
    let mut tending = Tending::default();
    tending.lines(&failing(&["record", "starts in late", "timers"]), 0);
    let between = Tended {
        unheld: Vec::new(),
        ..waiting("stop-all-1")
    };
    assert_eq!(
        tending.lines(&between, 2000),
        vec!["none of agents' timers is left running".to_owned()],
        "a look between two asks says timers are held again, looked at as they are in \
         every look, and nothing of starts or the record, which it didn't ask"
    );
    for after in [asked("stop-all-2", &[]), Tended::default()] {
        let mut tending = Tending::default();
        tending.lines(&failing(&["timers"]), 0);
        assert_eq!(
            tending.lines(&after, 2000),
            Vec::<String>::new(),
            "another stop standing in the first's place, or none, as after a resume \
             that starts them, says nothing of what the first couldn't hold: {:?}",
            after.stood
        );
    }
    let mut tending = Tending::default();
    tending.lines(&failing(&["timers"]), 0);
    let beside = Tended {
        stood: ["stop-all-1", "stop-all-2"].map(str::to_owned).to_vec(),
        ..Tended::default()
    };
    assert_eq!(
        tending.lines(&beside, 2000),
        vec!["none of agents' timers is left running".to_owned()],
        "a stop said beside the first, which still stands, leaves the end of what the \
         first couldn't hold said: the journal's last word would otherwise be that it \
         couldn't"
    );
    let mut tending = Tending::default();
    tending.lines(&failing(&["timers"]), 0);
    let still = Tended {
        unheld: vec![fails("timers")],
        ..beside
    };
    let grown = tending.lines(&still, 2000);
    let left = tending.lines(&asked("stop-all-2", &[]), 4000);
    assert_eq!(
        (grown, left),
        (
            Vec::new(),
            vec!["none of agents' timers is left running".to_owned()]
        ),
        "and the first resumed beside the second, which stood at the last look, leaves \
         it said too"
    );
    let mut tending = Tending::default();
    tending.lines(&failing(&["a thing unknown"]), 0);
    let ended = tending.lines(&asked("stop-all-1", &[]), MINUTE);
    let back = tending.lines(&failing(&["a thing unknown"]), 2 * MINUTE);
    assert_eq!(
        (ended, back),
        (Vec::new(), vec![told_of("a thing unknown", 1)]),
        "the end of a thing no words are kept for goes unsaid, never said as a realm's \
         starts standing refused, and it is told afresh if it comes back"
    );
    let mut tending = Tending::default();
    let ways: Vec<Tended> = (0..5)
        .map(|way| Tended {
            unheld: vec![Unheld {
                what: "timers".to_owned(),
                why: format!("couldn't stop them, try {way}"),
            }],
            ..waiting("stop-all-1")
        })
        .collect();
    let told: usize = ways
        .iter()
        .zip(0..)
        .map(|(way, look)| tending.lines(way, look * 2000).len())
        .sum();
    assert_eq!(
        told, 4,
        "five ways of failing on end cost the hour's four lines"
    );
    assert_eq!(
        tending.lines(&between, 10_000),
        vec![spent(
            "none of agents' timers is left running",
            "that failing"
        )],
        "their end says the hour's lines are spent"
    );
    assert!(
        tending.lines(&ways[4], 12_000).is_empty() && tending.lines(&between, 14_000).is_empty(),
        "so a failure after it goes untold, and its end with it, said only of what \
         was told"
    );
}

#[test]
fn two_stops_asking_in_one_look_leave_each_realm_its_last_word() {
    for realm in ["late", ""] {
        let what = starts_of(realm);
        let failed = || Asked {
            listed: true,
            open: vec![realm.to_owned(), "work".to_owned()],
            failed: vec![fails(&what), fails("starts in work")],
            ..Asked::default()
        };
        let refused = || Asked {
            listed: true,
            refused: vec![realm.to_owned()],
            ..Asked::default()
        };
        // The first stop's ask of the realm times out, and the second's
        // is taken.
        let mut look = waiting("stop-all-1");
        gather(&mut look, failed());
        gather(&mut look, refused());
        let told = Tending::default().lines(&look, 0);
        assert!(
            look.asked_starts
                && told.len() == 2
                && told[0].starts_with("refused agents' starts again")
                && told[1] == told_of("starts in work", 1),
            "a realm refused after the look failed to refuse it is told as refused and \
             not as open, which would be the journal's last word on it; another realm's \
             failure is still told: {told:?}"
        );
        // The first's is taken, something lets the starts go, and the
        // second's fails.
        let mut look = waiting("stop-all-1");
        gather(&mut look, refused());
        gather(&mut look, failed());
        let told = Tending::default().lines(&look, 0);
        assert_eq!(
            (look.refused.len(), told),
            (0, vec![told_of(&what, 1), told_of("starts in work", 1)]),
            "a realm whose ask fails after the look refused it is told as open, as it \
             was left"
        );
        // Both are taken, the starts let go in between.
        let mut look = waiting("stop-all-1");
        gather(&mut look, refused());
        gather(&mut look, refused());
        assert_eq!(
            look.refused,
            [realm],
            "and one refused twice in a look is told refused once"
        );
        // The first's hold lands after its node failed to answer, and
        // the second's list says so.
        let mut look = waiting("stop-all-1");
        gather(&mut look, failed());
        let stand = Asked {
            listed: true,
            stand: vec![realm.to_owned()],
            ..Asked::default()
        };
        gather(&mut look, stand);
        assert_eq!(
            Tending::default().lines(&look, 0),
            vec![told_of("starts in work", 1)],
            "a realm listed as refused after the look failed to refuse it isn't told as \
             open, which the look's own later list showed it isn't"
        );
        // The first's is taken, and the second's list doesn't answer.
        let mut look = waiting("stop-all-1");
        gather(&mut look, refused());
        let unlisted = Asked {
            listed: true,
            failed: vec![fails(&what)],
            ..Asked::default()
        };
        gather(&mut look, unlisted);
        let told = Tending::default().lines(&look, 0);
        assert!(
            told.len() == 2
                && told[0].starts_with("refused agents' starts again")
                && told[1] == told_of(&what, 1),
            "a list that didn't answer after the look refused a realm says nothing of how \
             it stands, so both are told: {told:?}"
        );
        // The first's is taken, something lets the starts go, and the
        // second lists them open and can't keep the realm to ask it.
        let mut look = waiting("stop-all-1");
        gather(&mut look, refused());
        let unkept = Asked {
            listed: true,
            open: vec![realm.to_owned()],
            failed: vec![fails("record")],
            ..Asked::default()
        };
        gather(&mut look, unkept);
        assert_eq!(
            Tending::default().lines(&look, 0),
            vec![told_of("record", 1)],
            "a realm listed open and left unasked after the look refused it isn't told \
             as refused, which is no longer how it stands"
        );
    }
}

#[test]
fn starts_refused_where_the_warning_is_held_back_still_end_what_was_told_of_them() {
    for realm in ["late", ""] {
        let what = starts_of(realm);
        let refused = asked("stop-all-1", &[realm]);
        let mut tending = Tending::default();
        let plain = tending.lines(&refused, 0);
        let warned = tending.lines(&refused, MINUTE);
        let open = tending.lines(&failing(&[&what]), 2 * MINUTE);
        assert!(
            plain.len() == 1
                && warned.len() == 1
                && warned[0].starts_with("<4>refused agents' starts again")
                && open == [told_of(&what, 1)],
            "starts refused, refused again as a warning and then failing are each \
             told: {plain:?} {warned:?} {open:?}"
        );
        assert_eq!(
            tending.lines(&refused, 3 * MINUTE),
            vec![format!("agents' {what} stand refused")],
            "refused again while the warning is held back, they are said to stand \
             refused: the journal's last word would otherwise be that they are open"
        );
        let mut tending = Tending::default();
        tending.lines(&failing(&[&what]), 0);
        let told = tending.lines(&refused, MINUTE);
        assert!(
            told.len() == 1 && told[0].starts_with("refused agents' starts again"),
            "starts told as refused again aren't said to stand refused beside it: \
             {told:?}"
        );
    }
}
