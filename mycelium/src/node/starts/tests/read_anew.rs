//! Who started each hold and what its newest start named of it, read
//! again after the book changed: each reading here is made after an
//! earlier one, so a reading kept from before the change would show.

use super::*;

/// A start by the agent `cell` at `at` that landed on kestrel as
/// `held`.
fn landed(cell: &str, at: i64, held: &str) -> Kept {
    Kept {
        machine: Some("kestrel".to_owned()),
        held: Some(held.to_owned()),
        title: Some(format!("{cell}'s {held}")),
        ..agent(cell, at)
    }
}

/// Who `starts` names the starter of `held` on kestrel, and what it
/// says that hold's newest start called it.
fn read(starts: &Starts, held: &str) -> (Option<String>, Option<String>) {
    let starter = starts.starters().of("kestrel", held).map(str::to_owned);
    let named = starts.named();
    let title = named
        .of("kestrel", held)
        .and_then(|naming| naming.title.clone());
    (starter, title)
}

#[test]
fn a_start_kept_after_a_reading_is_named_at_the_next() {
    let (_dir, starts) = book();
    assert_eq!(
        read(&starts, "h-1"),
        (None, None),
        "an empty book names nothing"
    );
    started(&starts, landed("OSPREY", NOW, "h-1"), "h-1");
    assert_eq!(
        read(&starts, "h-1"),
        (Some("OSPREY".to_owned()), Some("OSPREY's h-1".to_owned())),
        "a start kept since the last reading is named at this one"
    );
    started(&starts, asked(By::Person, None, NOW + 1), "h-1");
    assert_eq!(
        read(&starts, "h-1"),
        (None, None),
        "and the person's start under the same hold, kept since, takes both away"
    );
    started(&starts, landed("TERN", NOW + 2, "h-2"), "h-2");
    assert_eq!(
        (read(&starts, "h-1"), read(&starts, "h-2").0),
        ((None, None), Some("TERN".to_owned())),
        "a start of another hold is named beside it"
    );
}

#[test]
fn a_start_the_bound_lets_go_is_named_until_a_newer_one_of_its_hold_is_kept() {
    let (_dir, starts) = book();
    starts
        .lock()
        .hold(landed("OSPREY", NOW - 2 * HOUR, "h-old"));
    assert_eq!(
        read(&starts, "h-old").0.as_deref(),
        Some("OSPREY"),
        "named while it is within the bound"
    );
    {
        let mut book = starts.lock();
        for one in 0..KEPT_MOST {
            book.hold(agent("TERN", NOW + i64::try_from(one).expect("few")));
        }
        assert!(
            book.kept.iter().all(|one| one.held.is_none()),
            "the bound let the one that landed go"
        );
    }
    assert_eq!(
        read(&starts, "h-old"),
        (Some("OSPREY".to_owned()), Some("OSPREY's h-old".to_owned())),
        "let go by the bound, it is held past it and named still"
    );
    starts.lock().hold(Kept {
        machine: Some("kestrel".to_owned()),
        held: Some("h-old".to_owned()),
        ..asked(By::Person, None, NOW + HOUR)
    });
    assert_eq!(
        read(&starts, "h-old"),
        (None, None),
        "a newer start of its hold, the person's, takes its place and names none"
    );
}

#[test]
fn a_start_held_past_the_bound_that_no_session_names_goes_from_the_next_reading() {
    let (_dir, starts) = book();
    {
        let mut book = starts.lock();
        book.hold(landed("OSPREY", NOW - 2 * HOUR, "h-old"));
        for one in 0..KEPT_MOST {
            book.hold(agent("TERN", NOW + i64::try_from(one).expect("few")));
        }
    }
    let day = 24 * HOUR;
    assert_eq!(
        starts.lives([], NOW),
        0,
        "the first telling of what lives thins nothing"
    );
    assert_eq!(
        read(&starts, "h-old").0.as_deref(),
        Some("OSPREY"),
        "held past the bound and named, within its day"
    );
    starts.lives([("kestrel", "h-old")], NOW + 2 * HOUR);
    starts.lives([], NOW + 2 * HOUR + 1);
    assert_eq!(
        read(&starts, "h-old").0.as_deref(),
        Some("OSPREY"),
        "named by a session within the day, it stays"
    );
    starts.lives([], NOW + 2 * day);
    starts.lives([], NOW + 2 * day + 2 * HOUR);
    assert_eq!(
        read(&starts, "h-old"),
        (None, None),
        "a day past its start and its last naming, it is let go and named no more"
    );
}

#[test]
fn a_reading_held_to_what_sessions_claim_leaves_the_next_reading_whole() {
    let (_dir, starts) = book();
    started(&starts, landed("OSPREY", NOW, "h-1"), "h-1");
    started(&starts, landed("TERN", NOW + 1, "h-2"), "h-2");
    let twice = [("kestrel", "h-1"), ("kestrel", "h-1"), ("kestrel", "h-2")];
    let starters = starts.starters().but_shared(twice);
    let named = starts.named().but_shared(twice);
    assert_eq!(
        (starters.of("kestrel", "h-1"), starters.of("kestrel", "h-2")),
        (None, Some("TERN")),
        "a hold two sessions claim has no starter in the reading held to their claims"
    );
    assert_eq!(
        (
            named.of("kestrel", "h-1").is_some(),
            named.of("kestrel", "h-2").is_some()
        ),
        (false, true),
        "nor a naming"
    );
    assert_eq!(
        read(&starts, "h-1"),
        (Some("OSPREY".to_owned()), Some("OSPREY's h-1".to_owned())),
        "and the book's next reading, held to no claim, names it whole"
    );
    let once = [("kestrel", "h-1"), ("kestrel", "h-2")];
    assert_eq!(
        starts.starters().but_shared(once).of("kestrel", "h-1"),
        Some("OSPREY"),
        "as does one held to claims that name it once"
    );
}
