//! Who started each hold and what its newest start named of it, read
//! of the book's lines once and handed out again while no line
//! changed: each test here asks whether two readings are the very
//! same map, which a reading made anew for each asking never is.

use std::borrow::Borrow;

use super::*;

/// A start by the agent `cell` at `at` that landed on kestrel as
/// `held`.
fn landed(cell: &str, at: i64, held: &str) -> Kept {
    Kept {
        machine: Some("kestrel".to_owned()),
        held: Some(held.to_owned()),
        ..agent(cell, at)
    }
}

/// Where the map a reading holds is, however the reading holds it.
fn place<K, V, M: Borrow<BTreeMap<K, V>>>(map: &M) -> *const BTreeMap<K, V> {
    std::ptr::from_ref(map.borrow())
}

#[test]
fn a_reading_is_the_one_before_while_no_line_changed() {
    let (_dir, starts) = book();
    started(&starts, landed("OSPREY", NOW, "h-1"), "h-1");
    started(&starts, landed("TERN", NOW + 1, "h-2"), "h-2");
    let (first, second) = (starts.starters(), starts.starters());
    assert_eq!(
        place(&first.0),
        place(&second.0),
        "who started each hold is read once and handed out again"
    );
    let (first, second) = (starts.named(), starts.named());
    assert_eq!(
        place(&first.0),
        place(&second.0),
        "and so is what each hold's newest start named of it"
    );
    assert_eq!(
        (second.of("kestrel", "h-1").is_some(), second.0.len()),
        (true, 2),
        "which names both holds"
    );
}

#[test]
fn a_judgement_that_tells_the_book_nothing_new_leaves_the_reading_as_it_was() {
    let (_dir, starts) = book();
    {
        let mut book = starts.lock();
        book.hold(landed("OSPREY", NOW - 2 * HOUR, "h-old"));
        for one in 0..KEPT_MOST {
            book.hold(agent("TERN", NOW + i64::try_from(one).expect("few")));
        }
    }
    started(&starts, landed("TERN", NOW + 3 * HOUR, "h-new"), "h-new");
    // What a judgement tells the book: the sessions that name a hold,
    // one of a hold within the bound and one of a hold past it, then
    // the holds that live.
    let sessions = [
        ("s-new", Some(("kestrel", "h-new"))),
        ("s-old", Some(("kestrel", "h-old"))),
        ("s-none", None),
    ];
    let claims = [("kestrel", "h-new"), ("kestrel", "h-old")];
    let judged = |now: i64| {
        drop(starts.names(sessions, now));
        starts.lives(claims, now)
    };
    assert_eq!(judged(NOW + 3 * HOUR), 0, "the first telling lets none go");
    let (starters, named) = (starts.starters(), starts.named());
    // Past the hour in which nothing is let go, so this telling
    // looks at each start held past the bound.
    assert_eq!(
        judged(NOW + 5 * HOUR),
        0,
        "nor does one that names the same"
    );
    assert_eq!(
        (place(&starts.starters().0), place(&starts.named().0)),
        (place(&starters.0), place(&named.0)),
        "a judgement that names the sessions already kept, and lets no start go, changed no \
         line, so both readings are the ones made before it"
    );
    assert_eq!(
        (
            starters.of("kestrel", "h-old"),
            starters.of("kestrel", "h-new")
        ),
        (Some("OSPREY"), Some("TERN")),
        "and they name the hold past the bound and the one within it"
    );
}

#[test]
fn a_reading_held_to_claims_that_share_no_hold_is_the_books_own() {
    let (_dir, starts) = book();
    started(&starts, landed("OSPREY", NOW, "h-1"), "h-1");
    started(&starts, landed("TERN", NOW + 1, "h-2"), "h-2");
    let once = [("kestrel", "h-1"), ("kestrel", "h-2"), ("heron", "h-1")];
    let (whole, held) = (starts.starters(), starts.starters().but_shared(once));
    assert_eq!(
        place(&held.0),
        place(&whole.0),
        "no hold is claimed twice, so the starters held to the claims are the book's own \
         reading and no copy of it"
    );
    let (whole, held) = (starts.named(), starts.named().but_shared(once));
    assert_eq!(place(&held.0), place(&whole.0), "and so are the namings");
    // A hold claimed twice that the book has no start of takes
    // nothing from the reading, so it copies nothing either.
    let twice = [("heron", "h-9"), ("heron", "h-9"), ("kestrel", "h-1")];
    let (whole, held) = (starts.starters(), starts.starters().but_shared(twice));
    assert_eq!(
        place(&held.0),
        place(&whole.0),
        "nor is one held to a hold claimed twice that the book never started"
    );
}
