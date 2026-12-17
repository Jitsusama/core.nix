//! What the book takes while it holds starts past its bound: a new
//! start as ever, and an ask judged by the bound and what is landing
//! alone.

use super::*;

// A node can hold more living cells than the book's bound. Each
// keeps its line, and the book takes what it is asked as ever: a
// new start is held and listed, since what is held past the bound
// takes no room within it.
#[test]
fn a_book_full_of_living_holds_takes_starts_as_ever() {
    let (_dir, starts) = book();
    let all: Vec<String> = (0..2 * KEPT_MOST).map(crowd).collect();
    for held in &all {
        started(&starts, asked(By::Person, NOW), "kestrel", held);
    }
    let claims: Vec<(&str, &str)> = all.iter().map(|held| ("kestrel", &**held)).collect();
    lives(&starts, &claims, LATER);
    // Under a day on, so the node settles once only, and each start
    // is over a day old by then: only its naming keeps it.
    lives(&starts, &claims, LATER + DAY - 1);
    let named = starts.named();
    let unnamed = all
        .iter()
        .filter(|held| named.of("kestrel", held).is_none());
    assert_eq!(unnamed.count(), 0, "every living hold keeps its line");
    assert_eq!(past(&starts).len(), KEPT_MOST, "half past the bound");
    let more = asked(By::Person, LATER + 2 * DAY);
    started(&starts, more, "kestrel", "h-more");
    started(&starts, ospreys(LATER + 2 * DAY), "kestrel", "h-agents");
    let newest = starts.newest(KEPT_MOST);
    let held = |one: usize| newest[one].held.clone();
    assert_eq!(held(KEPT_MOST - 1).as_deref(), Some("h-agents"), "taken");
    assert_eq!(held(0), Some(crowd(KEPT_MOST + 2)), "the oldest two went");
    assert_eq!(holds(&starts), KEPT_MOST, "within the bound as ever");
    assert_eq!(past(&starts).len(), KEPT_MOST + 2, "and are held past it");
}

// An ask is judged by what is within the bound and what is landing
// still, whatever is held past the bound: a cell one start under its
// number with one landing still is refused the next, as admit
// refuses it.
#[test]
fn an_ask_is_judged_by_the_bound_and_what_is_landing() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    crowded(&starts);
    assert_eq!(past(&starts), [LIVE.1], "a start is held past the bound");
    for one in 1..CELL_AN_HOUR {
        let at = LATER + i64::try_from(one).expect("few");
        started(&starts, ospreys(at), "kestrel", "h-osprey");
    }
    let landing = starts.admit(ospreys(LATER + 100));
    assert!(landing.is_ok(), "its last may start, and is landing");
    let more = ospreys(LATER + 200);
    let would = starts.would_refuse(std::slice::from_ref(&more), 0);
    let would = would.map(|(_, why)| why);
    assert!(would.is_some(), "the start landing still counts");
    assert_eq!(would, starts.admit(more).err(), "as admit refuses it");
}
