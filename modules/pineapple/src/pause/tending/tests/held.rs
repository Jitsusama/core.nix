//! What the journal is told once what a stop couldn't hold is held
//! again, and the looks that say nothing of it.

use super::*;
use crate::pause::standing::{Asked, Gathered};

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
        (
            "record's sync",
            "record",
            "the folder a stop's record is kept in is synced again",
            "what a stop notes of agents' starts can be written again",
        ),
    ] {
        rests(what, on, over, back);
    }
}

/// Holds that `what` rests on `on`: a look where `on` fails says
/// nothing of `what`, whose end is `over`, as `back` is `on`'s.
fn rests(what: &str, on: &str, over: &str, back: &str) {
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

/// Holds that `what`, whose end is `over`, rests on nothing of `other`.
fn rests_on_none_of(what: &str, other: &str, over: &str) {
    let mut tending = Tending::default();
    tending.lines(&failing(&[what]), 0);
    assert_eq!(
        tending.lines(&failing(&[other]), MINUTE),
        vec![over.to_owned(), told_of(other, 1)],
        "{what} rests on nothing of {other}, so a look where that fails says \
         {what} is held again, before what fails"
    );
}

const UNNOTED: &str = "none of agents' work or timers started since the stop is left unnoted";
const UNFROZEN: &str = "none of agents' work systemd lists as running is left unfrozen";
const LISTED: &str = "agents' work is listed again";
const LISTED_IN_PART: &str = "but for any among the running units systemd still doesn't \
                              show, agents' work is listed again";
const SHOWN: &str = "systemd shows every running unit again";
const ONE_ASK: &str = "systemd shows the running units in one ask again";

#[test]
fn a_look_that_showed_a_part_says_no_end_of_what_it_didnt_see_whole() {
    for (what, on, over, back) in [
        ("work", "work's show", UNNOTED, SHOWN),
        ("work's freeze", "work's show", UNFROZEN, SHOWN),
        ("work's show", "work's list", SHOWN, LISTED),
        ("work's parts", "work's list", ONE_ASK, LISTED),
        ("work's parts", "work's show", ONE_ASK, SHOWN),
    ] {
        rests(what, on, over, back);
    }
}

/// What `tending` tells of a look a minute after the last, at which
/// each of `whats` fails.
fn next(tending: &mut Tending, minute: &mut u64, whats: &[&str]) -> Vec<String> {
    *minute += 1;
    tending.lines(&failing(whats), *minute * MINUTE)
}

/// Spends the hour's four lines of `what`, each told and then ended.
fn spends(tending: &mut Tending, minute: &mut u64, what: &str) {
    for nth in 1..=4 {
        assert_eq!(
            next(tending, minute, &[what]),
            vec![told_of(what, nth)],
            "{what} failing is told, as line {nth} of the hour"
        );
        let over = next(tending, minute, &[]);
        assert_eq!(over.len(), 1, "and its end said: {over:?}");
    }
}

#[test]
fn a_part_unshown_told_only_in_the_lists_end_has_its_own_end_said() {
    let (mut tending, mut minute) = (Tending::default(), 0);
    spends(&mut tending, &mut minute, "work's show");
    assert_eq!(
        next(&mut tending, &mut minute, &["timers"]),
        vec![told_of("timers", 1)],
        "timers that couldn't be stopped are told"
    );
    assert_eq!(
        next(&mut tending, &mut minute, &["work's show"]),
        vec!["none of agents' timers is left running".to_owned()],
        "a look that shows a part says the timers' end, which says nothing of the \
         part, whose own line is held back, the hour's four spent"
    );
    assert!(
        next(&mut tending, &mut minute, &[]).is_empty(),
        "so a look that shows them all says no end of a part Joel wasn't told of"
    );
    assert_eq!(
        next(&mut tending, &mut minute, &["work's list"]),
        vec![told_of("work's list", 1)],
        "work that couldn't be listed is told"
    );
    assert_eq!(
        next(&mut tending, &mut minute, &["work's show"]),
        vec![LISTED_IN_PART.to_owned()],
        "a look that shows a part says the list's end but for the part, whose own line \
         is held back"
    );
    assert_eq!(
        next(&mut tending, &mut minute, &[]),
        vec![spent(SHOWN, "that failing")],
        "so a look that shows them all says the show's end, where the journal's last \
         word would otherwise be of a part not shown"
    );
    assert!(next(&mut tending, &mut minute, &[]).is_empty(), "once");
}

#[test]
fn a_lists_end_that_goes_unsaid_tells_of_no_part_so_the_parts_end_does_too() {
    let (mut tending, mut minute) = (Tending::default(), 0);
    spends(&mut tending, &mut minute, "work's show");
    spends(&mut tending, &mut minute, "work's list");
    assert!(
        next(&mut tending, &mut minute, &["work's list"]).is_empty(),
        "work that couldn't be listed goes untold, the hour's four spent"
    );
    assert!(
        next(&mut tending, &mut minute, &["work's show"]).is_empty(),
        "a look that shows a part says no end of what wasn't told, nor its own line"
    );
    assert!(
        next(&mut tending, &mut minute, &[]).is_empty(),
        "so nothing told Joel of the part, and its end goes unsaid"
    );
}

#[test]
fn a_show_in_part_or_in_parts_holds_back_no_end_it_says_nothing_of() {
    for (what, other, over) in [
        ("work's list", "work's show", LISTED_IN_PART),
        ("work's list", "work's parts", LISTED),
        ("work's show", "work's freeze", SHOWN),
        ("work's show", "work", SHOWN),
        ("work's show", "timers' list", SHOWN),
        ("work's show", "work's parts", SHOWN),
        ("work's parts", "work's freeze", ONE_ASK),
        ("work's parts", "work", ONE_ASK),
        ("work's freeze", "work's parts", UNFROZEN),
        ("work", "work's parts", UNNOTED),
        (
            "timers",
            "work's show",
            "none of agents' timers is left running",
        ),
        (
            "timers",
            "work's parts",
            "none of agents' timers is left running",
        ),
        (
            "timers' list",
            "work's show",
            "agents' timers are listed again",
        ),
    ] {
        rests_on_none_of(what, other, over);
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
            "record",
            "record's sync",
            "what a stop notes of agents' starts can be written again",
        ),
        (
            "record's sync",
            "work",
            "the folder a stop's record is kept in is synced again",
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
        rests_on_none_of(what, other, over);
    }
}

/// What each thing a stop couldn't hold is told as being of, but its
/// own record unread, and how the end of each is said.
const THINGS: [(&str, &str); 11] = [
    ("work", UNNOTED),
    ("timers", "none of agents' timers is left running"),
    ("work's freeze", UNFROZEN),
    ("work's show", SHOWN),
    ("work's parts", ONE_ASK),
    ("work's list", LISTED),
    ("timers' list", "agents' timers are listed again"),
    (
        "record",
        "what a stop notes of agents' starts can be written again",
    ),
    (
        "record's sync",
        "the folder a stop's record is kept in is synced again",
    ),
    ("starts", "agents' starts stand refused"),
    ("starts in late", "agents' starts in late stand refused"),
];

#[test]
fn a_look_that_couldnt_read_a_stops_own_record_says_no_end_of_anything_else() {
    let read = "no stop's own record is left unread";
    for (what, over) in THINGS {
        rests(what, "stop's record", over, read);
        rests_on_none_of("stop's record", what, read);
    }
}

#[test]
fn a_stops_record_unread_by_turns_is_rationed_though_no_stop_stands_between() {
    let read = "no stop's own record is left unread";
    let what = "stop's record";
    // The look that reads it finds the stop resumed, its undo not yet
    // due: no stop stands, and nothing is told of the undo.
    let (unread, resumed) = (failing(&[what]), Tended::default());
    let mut tending = Tending::default();
    for nth in 1..=4_usize {
        let at = u64::try_from(nth - 1).expect("a small count") * 2 * MINUTE;
        assert_eq!(
            tending.lines(&unread, at),
            vec![told_of(what, nth)],
            "unread for the {nth}th time in the hour, it is told as the hour's {nth}th \
             line, though no stop stood at the look between"
        );
        let over = if nth == 4 {
            spent(read, "that failing")
        } else {
            read.to_owned()
        };
        assert_eq!(
            tending.lines(&resumed, at + MINUTE),
            vec![over],
            "and the look that reads it says so, though it finds no stop standing"
        );
    }
    assert!(
        tending.lines(&unread, 8 * MINUTE).is_empty()
            && tending.lines(&resumed, 9 * MINUTE).is_empty(),
        "the hour's lines spent, a fifth time unread goes untold, and so does its end"
    );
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

/// A look where `stop-all-1` stood and each of `asks` of agents' starts
/// was gathered in turn, as where several stops ask in it.
fn gathered(asks: Vec<Asked>) -> Tended {
    let mut look = waiting("stop-all-1");
    let mut starts = Gathered::default();
    for asked in asks {
        starts.gather(&mut look, asked);
    }
    look
}

/// An ask that listed `realm`'s starts open and asked them refused: the
/// hold `took`, or wasn't said to, as that of the realm `work` wasn't.
fn held(realm: &str, took: bool) -> Asked {
    if took {
        return Asked {
            listed: true,
            refused: vec![realm.to_owned()],
            ..Asked::default()
        };
    }
    Asked {
        listed: true,
        unrefused: vec![realm.to_owned(), "work".to_owned()],
        failed: vec![fails(&starts_of(realm)), fails("starts in work")],
        ..Asked::default()
    }
}

/// An ask whose list says `realm`'s starts stand refused already.
fn stand(realm: &str) -> Asked {
    Asked {
        listed: true,
        stand: vec![realm.to_owned()],
        ..Asked::default()
    }
}

/// An ask whose list of `realm`'s starts didn't answer.
fn unlisted(realm: &str) -> Asked {
    Asked {
        listed: true,
        failed: vec![fails(&starts_of(realm))],
        ..Asked::default()
    }
}

/// An ask that listed `realm`'s starts open and couldn't keep the realm
/// to ask it.
fn unkept(realm: &str) -> Asked {
    Asked {
        listed: true,
        open: vec![realm.to_owned()],
        failed: vec![fails("record")],
        ..Asked::default()
    }
}

/// An ask that listed `realm`'s starts open and forgot the realm, as
/// its node refused the hold and listed them open after.
fn forgot(realm: &str) -> Asked {
    Asked {
        listed: true,
        open: vec![realm.to_owned()],
        failed: vec![fails(&starts_of(realm))],
        ..Asked::default()
    }
}

#[test]
fn two_stops_asking_in_one_look_leave_each_realm_its_last_word() {
    for realm in ["late", ""] {
        let what = starts_of(realm);
        let told = |asks: Vec<Asked>| Tending::default().lines(&gathered(asks), 0);
        let look = gathered(vec![held(realm, false), held(realm, true)]);
        let said = Tending::default().lines(&look, 0);
        assert!(
            look.asked_starts
                && said.len() == 2
                && said[0].starts_with("refused agents' starts again")
                && said[1] == told_of("starts in work", 1),
            "a realm refused after the look failed to refuse it is told as refused and \
             not as open, which would be the journal's last word on it; another realm's \
             failure is still told: {said:?}"
        );
        let look = gathered(vec![held(realm, true), held(realm, false)]);
        assert_eq!(
            (look.refused.len(), Tending::default().lines(&look, 0)),
            (0, vec![told_of(&what, 1), told_of("starts in work", 1)]),
            "a realm whose ask fails after the look refused it, as where something let \
             its starts go in between, is told as open, as it was left"
        );
        assert_eq!(
            gathered(vec![held(realm, true), held(realm, true)]).refused,
            [realm],
            "and one refused twice in a look is told refused once"
        );
        let said = told(vec![held(realm, true), unlisted(realm)]);
        assert!(
            said.len() == 2
                && said[0].starts_with("refused agents' starts again")
                && said[1] == told_of(&what, 1),
            "a list that didn't answer after the look refused a realm says nothing of how \
             it stands, so both are told: {said:?}"
        );
        assert_eq!(
            told(vec![held(realm, true), unkept(realm)]),
            vec![told_of("record", 1)],
            "a realm listed open and left unasked after the look refused it isn't told \
             as refused, which is no longer how it stands"
        );
    }
}

#[test]
fn a_hold_a_later_list_of_the_look_shows_landed_is_told_as_refused_again() {
    for realm in ["late", ""] {
        let told = |asks: Vec<Asked>| Tending::default().lines(&gathered(asks), 0);
        let look = gathered(vec![held(realm, false), stand(realm)]);
        let said = Tending::default().lines(&look, 0);
        assert!(
            look.refused == [realm]
                && said.len() == 2
                && said[0].starts_with("refused agents' starts again")
                && said[1] == told_of("starts in work", 1),
            "a realm the look asked refused, wasn't told stands so and then lists as \
             refused is told as refused again and not as open: the look saw its starts \
             open while a stop stood, and its own later list showed them refused: {said:?}"
        );
        let between = [
            held(realm, false),
            unlisted(realm),
            unkept(realm),
            forgot(realm),
            stand(realm),
        ];
        for twice in between {
            let look = gathered(vec![held(realm, false), twice, stand(realm)]);
            let open = look.unheld.iter().any(|one| one.what == starts_of(realm));
            assert!(
                look.refused == [realm] && !open,
                "whatever an ask between came to, it is told refused once and not as \
                 open beside, as the first ask's stop keeps it: {:?}",
                look.refused
            );
        }
        assert_eq!(
            gathered(vec![held(realm, false), held(realm, true), stand(realm)]).refused,
            [realm],
            "as it is where an ask between refused it"
        );
        for after in [unkept(realm), forgot(realm)] {
            let look = gathered(vec![held(realm, true), after, stand(realm)]);
            let open = look.unheld.iter().any(|one| one.what == starts_of(realm));
            assert!(
                look.refused == [realm] && !open,
                "one an ask of the look refused, which another then left open, is told \
                 the same: the stop that refused it keeps it: {:?}",
                look.refused
            );
        }
        assert_eq!(
            told(vec![unlisted(realm), stand(realm)]),
            Vec::<String>::new(),
            "a realm whose list didn't answer and then says its starts stand refused was \
             never seen open, so nothing is told of it"
        );
        assert_eq!(
            told(vec![unkept(realm), stand(realm)]),
            vec![told_of("record", 1)],
            "nor is one listed open and never asked told as refused again, which the \
             look didn't do"
        );
        let look = gathered(vec![forgot(realm), stand(realm)]);
        assert_eq!(
            (look.refused.len(), Tending::default().lines(&look, 0)),
            (0, vec![told_of(&starts_of(realm), 1)]),
            "one whose node refused the hold, forgotten, stays told as that though a \
             later list shows it refused: no ask of the look keeps it, so the look \
             knows of no resume that lets that hold go"
        );
        let asks = vec![
            forgot(realm),
            held(realm, true),
            unlisted(realm),
            stand(realm),
        ];
        let look = gathered(asks);
        assert_eq!(
            (look.refused, look.unheld.len()),
            (vec![realm.to_owned()], 0),
            "until an ask of the look refuses it: a list that doesn't answer and one \
             that shows it refused after are then told as of any realm refused"
        );
        assert_eq!(
            told(vec![held(realm, true), forgot(realm)]),
            vec![told_of(&starts_of(realm), 1)],
            "and a realm forgotten after the look refused it is told as open"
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

#[test]
fn a_stops_record_unread_is_told_on_one_line_whatever_its_stop_is_called() {
    let why = std::io::Error::other("no");
    let unread = crate::pause::standing::unread(
        "stop-all-1\n<0>agents may start",
        crate::resume::Missed::Record(&why),
    );
    assert!(
        unread.why.starts_with(
            "couldn't read the record of the stop stop-all-1 <0>agents may start: no;"
        ) && !unread.why.contains('\n'),
        "a stop's name, as its record here gives it, writes no journal line of its \
         own in what is told of it: {unread:?}"
    );
}
