//! What the journal is told once what a stop couldn't hold is held
//! again, and the looks that say nothing of it.

use super::*;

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
            "none of agents' work is left unfrozen",
            "agents' work is listed again",
        ),
        (
            "work's freeze",
            "work",
            "none of agents' work is left unfrozen",
            "none of agents' work or timers started since the stop is left unnoted",
        ),
        (
            "starts in late",
            "record",
            "agents' starts in late stand refused",
            "what a stop notes of agents' starts is written again",
        ),
        (
            "starts",
            "record",
            "agents' starts stand refused",
            "what a stop notes of agents' starts is written again",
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
            "none of agents' work is left unfrozen",
        ),
        (
            "work's freeze",
            "timers",
            "none of agents' work is left unfrozen",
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
            "what a stop notes of agents' starts is written again",
        ),
        (
            "record",
            "work",
            "what a stop notes of agents' starts is written again",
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
    let mut tending = Tending::default();
    tending.lines(&failing(&["timers"]), 0);
    assert!(
        tending.lines(&asked("stop-all-2", &[]), 2000).is_empty()
            && tending.lines(&Tended::default(), 4000).is_empty(),
        "another stop standing, or none, says nothing of what the first couldn't hold"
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
fn starts_refused_in_the_look_that_couldnt_refuse_them_end_on_refused() {
    // Two stops asking in one look: the first's ask of a realm times
    // out, and the second's is taken.
    for realm in ["late", ""] {
        let what = starts_of(realm);
        let both = Tended {
            unheld: vec![fails(&what), fails("starts in work")],
            ..asked("stop-all-1", &[realm])
        };
        let mut tending = Tending::default();
        let told = tending.lines(&both, 0);
        assert!(
            told.len() == 2
                && told[0].starts_with("refused agents' starts again")
                && told[1] == told_of("starts in work", 1),
            "a realm refused in the look that also failed to refuse it is told as \
             refused and not as open, which would be the journal's last word on it; \
             another realm's failure is still told: {told:?}"
        );
        let told = tending.lines(&both, MINUTE);
        assert!(
            told.len() == 1 && told[0].starts_with("<4>refused agents' starts again"),
            "as it is where the refusal is the warning that something keeps letting \
             them go: {told:?}"
        );
        assert!(
            tending.lines(&both, 2 * MINUTE).is_empty(),
            "and where that warning is held back, since they are refused all the same"
        );
        let mut tending = Tending::default();
        tending.lines(&failing(&[&what]), 0);
        let told = tending.lines(&asked("stop-all-1", &[realm]), MINUTE);
        assert!(
            told.len() == 1 && told[0].starts_with("refused agents' starts again"),
            "starts told as refused again aren't said to stand refused beside it: \
             {told:?}"
        );
    }
}
