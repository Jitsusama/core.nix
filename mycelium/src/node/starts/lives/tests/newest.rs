//! Which start of a hold stands for it: its newest, within the
//! bound or past it, on its own machine and between two machines'
//! holds of one id.

use super::*;

// Only the newest start of a hold says what it is now: an older
// one goes for room as ever, and one held past the bound goes as
// its hold is started again.
#[test]
fn the_newest_start_of_a_hold_is_the_one_kept() {
    let (_dir, starts) = book();
    let called = |title: &str, at: i64| Kept {
        title: Some(title.to_owned()),
        ..ospreys(at)
    };
    started(&starts, called("Nets Cut", NOW), LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW + 1), LIVE.0, LIVE.1);
    crowds(&starts, 0..KEPT_MOST - 1, LATER);
    assert_eq!(holds(&starts), KEPT_MOST, "the book holds its most");
    assert!(past(&starts).is_empty(), "and isn't held: it isn't newest");
    crowds(&starts, KEPT_MOST - 1..KEPT_MOST, LATER);
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    assert_eq!(past(&starts), [LIVE.1], "the newer is, once it goes too");
    started(&starts, called("Nets Dried", LATER), LIVE.0, LIVE.1);
    let named = starts.named();
    let title = named.of(LIVE.0, LIVE.1).and_then(|one| one.title.clone());
    assert_eq!(title.as_deref(), Some("Nets Dried"), "started again");
    assert_eq!(past(&starts), [crowd(0)], "and the one held past it went");
}

// An agent's start that counts within the hour stays within the
// bound while the person's later start of the same hold goes for
// room. The person's is the newest of the hold all the same, and
// it un-names the agent's starter: it is read so while the older
// one is within the bound, by a node started again from a file
// written whole, and once the older has gone for room too.
#[test]
fn a_start_held_past_the_bound_gives_way_to_no_older_one_of_its_hold() {
    let (dir, starts) = book();
    started(&starts, ospreys(LATER), LIVE.0, LIVE.1);
    started(&starts, persons("Nets Dried", LATER), LIVE.0, LIVE.1);
    crowded(&starts);
    let persons_words = [None, Some("Nets Dried".to_owned()), None, None];
    assert_eq!(past(&starts), [crowd(0).as_str(), LIVE.1]);
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        persons_words,
        "while the agent's older start is within the bound"
    );
    starts.lock().written = WRITTEN_MOST;
    started(&starts, asked(By::Person, LATER), "kestrel", "h-more");
    let again = Starts::at(dir.path().join("starts.jsonl"));
    assert_eq!(
        said_of(&again, LIVE.0, LIVE.1),
        persons_words,
        "read back from a file written whole"
    );
    started(
        &starts,
        asked(By::Person, LATER + 2 * HOUR),
        "kestrel",
        "h-last",
    );
    let agents = starts.newest(KEPT_MOST).into_iter();
    let agents = agents.filter(|one| one.started_by.is_some());
    assert_eq!(agents.count(), 0, "the book holds no start of the agent's");
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        persons_words,
        "and took the place of nothing held past the bound"
    );
}

// Every reader of a hold's newest start reads it past the bound:
// where a start was relayed from, which gates an end from afar,
// and the fence it ran its session in.
#[test]
fn a_start_past_the_bound_says_where_it_was_relayed_from_and_its_fence() {
    let (_dir, starts) = book();
    let relayed = Kept {
        relayed_from: Some("tern".to_owned()),
        resumes: Some("s-nets".to_owned()),
        ..ospreys(NOW)
    };
    started(&starts, relayed, "kestrel", "h-relayed");
    crowded(&starts);
    assert_eq!(past(&starts), ["h-relayed"]);
    let from = starts.relayed_from("h-relayed", "kestrel");
    assert_eq!(from.as_deref(), Some("tern"));
    let fence = starts.fence_of("s-nets", "kestrel", &[]);
    assert_eq!(fence, Some(Kind::Fence));
}

// A held id is drawn by chance, so two machines can each hold one
// under the same id. The start read as the newest under it is the
// later one, whichever of the two is held past the bound.
#[test]
fn the_newest_start_under_a_held_id_is_read_across_machines() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), "osprey", "h-twin");
    crowded(&starts);
    started(&starts, asked(By::Person, LATER), "tern", "h-twin");
    let held = past(&starts);
    assert!(held.iter().any(|held| held == "h-twin"), "osprey's is held");
    let landed = starts.landed_on("h-twin");
    assert_eq!(
        landed.as_deref(),
        Some("tern"),
        "the later, within the bound"
    );
    crowds(&starts, KEPT_MOST..2 * KEPT_MOST, LATER + 1);
    let landed = starts.landed_on("h-twin");
    assert_eq!(landed.as_deref(), Some("tern"), "and with both past it");
}

// A start held past the bound stays while an older start of its hold
// is within it, named or not, or the older would be read as the
// newest again: the person's start un-names the agent's for as long
// as the agent's line stands, and goes by the day once that has gone
// for room.
#[test]
fn a_start_past_the_bound_stays_while_an_older_one_of_its_hold_is_within() {
    let (_dir, starts) = book();
    started(&starts, ospreys(LATER), LIVE.0, LIVE.1);
    started(&starts, persons("Nets Dried", LATER), LIVE.0, LIVE.1);
    crowded(&starts);
    // Judged within each day, as a node that never slept a day
    // through is.
    lives(&starts, &[], LATER);
    lives(&starts, &[], LATER + DAY - 1);
    lives(&starts, &[], LATER + 2 * DAY - 2);
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        [None, Some("Nets Dried".to_owned()), None, None],
        "two days unnamed, the agent's start within the bound still"
    );
    let last = asked(By::Person, LATER + 2 * DAY);
    started(&starts, last, "kestrel", "h-last");
    lives(&starts, &[], LATER + 2 * DAY + 1);
    assert_eq!(
        said_of(&starts, LIVE.0, LIVE.1),
        NOTHING,
        "the agent's gone for room, it goes too"
    );
}

// Of one hold the start held past the bound is the newest, whatever
// the two are dated: an agent's start relayed from tern stays within
// the bound while the person's later start of its hold, asked a
// moment earlier by its clock, goes past it, and that one says the
// hold was relayed from nowhere, which gates an end from afar. An
// older start under the same id on another machine changes nothing.
#[test]
fn a_start_past_the_bound_is_its_holds_newest_whatever_its_date() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), "osprey", "h-split");
    let relayed = Kept {
        relayed_from: Some("tern".to_owned()),
        ..ospreys(LATER)
    };
    started(&starts, relayed, "kestrel", "h-split");
    let after = persons("Nets Dried", LATER - 1);
    started(&starts, after, "kestrel", "h-split");
    let from = starts.relayed_from("h-split", "kestrel");
    assert_eq!(from, None, "the one kept last, with both within the bound");
    crowded(&starts);
    assert_eq!(
        past(&starts),
        [crowd(0).as_str(), "h-split", "h-split"],
        "the person's and osprey's are held past the bound"
    );
    let from = starts.relayed_from("h-split", "kestrel");
    assert_eq!(from, None, "the person's start, relayed from nowhere");
    let landed = starts.landed_on("h-split");
    assert_eq!(landed.as_deref(), Some("kestrel"));
}

// Our council 000125 (F10): which machine relayed a hold's start was
// read of the newest start under its id on any machine, so another
// machine's later start under that id, which a far end may choose,
// left this machine's hold relayed from nowhere and gated every end
// of it from afar. It is read of this machine's hold alone.
#[test]
fn where_a_hold_was_relayed_from_is_read_of_its_own_machine_alone() {
    let (_dir, starts) = book();
    let relayed = Kept {
        relayed_from: Some("tern".to_owned()),
        ..ospreys(NOW)
    };
    started(&starts, relayed, "kestrel", "h-twin");
    started(&starts, ospreys(LATER), "osprey", "h-twin");
    let from = starts.relayed_from("h-twin", "kestrel");
    assert_eq!(from.as_deref(), Some("tern"), "whatever osprey holds");
    crowded(&starts);
    let from = starts.relayed_from("h-twin", "kestrel");
    assert_eq!(from.as_deref(), Some("tern"), "past the bound too");
    let landed = starts.landed_on("h-twin");
    assert_eq!(landed.as_deref(), Some("osprey"), "an end goes as it did");
}

// Of two machines' holds under one held id the later dated start is
// the newest, wherever each is held and whichever was kept last, so
// the machine an end goes to never moves as a line goes for room.
#[test]
fn the_later_dated_start_under_a_held_id_is_read_wherever_each_is_held() {
    let (_dir, starts) = book();
    // Asked a millisecond later and kept first, as one that landed
    // sooner is.
    let later = persons("Nets Dried", LATER + 1);
    started(&starts, later, "osprey", "h-twin");
    started(&starts, ospreys(LATER), "tern", "h-twin");
    let landed = || starts.landed_on("h-twin");
    assert_eq!(landed().as_deref(), Some("osprey"), "both within");
    // The person's goes for room while the agent's counts its hour.
    crowded(&starts);
    assert_eq!(past(&starts), [crowd(0).as_str(), "h-twin"]);
    assert_eq!(landed().as_deref(), Some("osprey"), "the later past it");
    crowds(&starts, KEPT_MOST..2 * KEPT_MOST, LATER + 2 * HOUR);
    let twins = past(&starts).into_iter();
    assert_eq!(twins.filter(|held| held == "h-twin").count(), 2);
    assert_eq!(landed().as_deref(), Some("osprey"), "and both past it");
}

// Two machines' starts under one held id dated alike to the
// millisecond are told apart by the machines' names, the one that
// sorts last being the newest, wherever each is held and whichever
// was kept last: so the machine an end goes to doesn't move on a tie
// either, as a line goes for room.
#[test]
fn of_two_starts_under_a_held_id_dated_alike_one_machines_is_read_throughout() {
    let (_dir, starts) = book();
    // Kept first, and its machine's name sorts last.
    let first = persons("Nets Dried", LATER);
    started(&starts, first, "tern", "h-twin");
    started(&starts, ospreys(LATER), "kestrel", "h-twin");
    let landed = || starts.landed_on("h-twin");
    assert_eq!(landed().as_deref(), Some("tern"), "both within");
    // The person's goes for room while the agent's counts its hour.
    crowded(&starts);
    assert_eq!(past(&starts), [crowd(0).as_str(), "h-twin"]);
    assert_eq!(landed().as_deref(), Some("tern"), "one past it");
    crowds(&starts, KEPT_MOST..2 * KEPT_MOST, LATER + 2 * HOUR);
    let twins = past(&starts).into_iter();
    assert_eq!(twins.filter(|held| held == "h-twin").count(), 2);
    assert_eq!(landed().as_deref(), Some("tern"), "and both past it");
}

// Our hand mutant d22, which the read of a hold's relayer reaches no
// more since it reads its own machine's hold alone: between two
// machines' holds of one id each hold stands by its start past the
// bound. A clock set back is the case this stands for, and it does
// happen: the hold's older start, still within the bound, is then
// dated later than its newest, and must not make its machine the one
// an end goes to.
#[test]
fn a_holds_older_start_within_the_bound_doesnt_stand_for_it_between_machines() {
    let (_dir, starts) = book();
    started(&starts, ospreys(LATER), "kestrel", "h-twin");
    let after = persons("Nets Dried", LATER - 2);
    started(&starts, after, "kestrel", "h-twin");
    let between = persons("Hulls Scraped", LATER - 1);
    started(&starts, between, "osprey", "h-twin");
    let landed = || starts.landed_on("h-twin");
    assert_eq!(landed().as_deref(), Some("osprey"), "all within");
    // The person's two go for room while the agent's counts its hour.
    crowded(&starts);
    let twins = past(&starts).into_iter();
    assert_eq!(twins.filter(|held| held == "h-twin").count(), 2);
    assert_eq!(
        landed().as_deref(),
        Some("osprey"),
        "kestrel's hold stands by the person's start, dated before osprey's"
    );
}
