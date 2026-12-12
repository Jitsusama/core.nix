//! The cases of what a guard owes of a measure (`src/holders/owed.rs`).

use super::{AsRead, CLEARED, Cleared, Owed, WAITED, WEEK};
use crate::holders::Holder;
use crate::hours::Hours;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Disks healthy at each step a measure read through.
const HEALTHY: AsRead = AsRead {
    pressed: false,
    filled: None,
};

/// A disk pressed at a step of a measure's, none filling as it
/// read.
const PRESSED: AsRead = AsRead {
    pressed: true,
    filled: None,
};

/// A disk that filled at `at` as a measure read.
fn filled(at: f64) -> AsRead {
    AsRead {
        pressed: true,
        filled: Some(at),
    }
}

/// A holder at `path`, as a status tells one no clear was asked of.
fn holder(path: &str) -> Holder {
    serde_json::from_value(serde_json::json!({
        "path": path, "bytes": 4096, "owner": { "kind": "other", "name": "held" },
        "name": path, "clearable": true, "clears": 4096, "why": null, "kept": null,
        "says": ""
    }))
    .unwrap()
}

/// A folder cleared at `at`.
fn cleared(path: &str, at: f64) -> Cleared {
    Cleared {
        path: PathBuf::from(path),
        at,
    }
}

// A disk that filled by day and that the guard's passes brought
// back to healthy before its hours was pressed outside them and
// not inside, so no measure ever began.
#[test]
fn a_disk_pressed_at_any_step_is_owed_a_measure_until_one_ends_whole() {
    let mut owed = Owed::default();
    assert!(
        !owed.notes(false, 100.0) && owed.is_nothing(),
        "a healthy disk is owed a measure"
    );
    assert!(
        owed.notes(true, 200.0),
        "a disk first pressed changes nothing"
    );
    assert!(
        !owed.notes(true, 300.0) && !owed.notes(false, 400.0),
        "a measure owed already is noted again"
    );
    assert_eq!(
        owed.since,
        Some(200.0),
        "one is owed from when a disk was first pressed, healthy since or not"
    );
    owed.begins(450.0);
    assert_eq!(
        (owed.since, owed.began),
        (Some(200.0), Some(450.0)),
        "one begun, and not ended, is owed no more, or isn't kept as begun"
    );
    owed.fails(460.0);
    owed.ends(500.0, PRESSED);
    assert!(owed.is_nothing(), "one ended whole is owed still");
}

// The measure under way was handed the clears as of its beginning:
// ended whole on disks healthy by then, it took the ask with it,
// and status said the cleared folder's old size until a disk was
// next pressed.
#[test]
fn a_clear_asked_for_while_a_measure_reads_is_owed_one_as_it_ends_whole() {
    let mut owed = Owed::default();
    owed.notes(true, 200.0);
    owed.begins(300.0);
    owed.asked = true;
    owed.ends(500.0, HEALTHY);
    assert_eq!(
        (owed.since, owed.asked, owed.for_clear),
        (Some(500.0), true, true),
        "the measure that ended whole took with it the ask made while it read"
    );
    // On a disk pressed by the step after, it reads at once.
    let mut pressed = owed.clone();
    assert!(
        pressed.notes(true, 505.0) && pressed.asked && !pressed.for_clear,
        "the ask ended on a disk pressed by the step after"
    );
    // On disks healthy by then it is the night's.
    assert!(
        owed.notes(false, 505.0) && !owed.asked,
        "the ask stood on disks healthy by the step after, to read by day"
    );
    assert_eq!(owed.since, Some(500.0), "the night is owed nothing for it");
    owed.begins(510.0);
    owed.ends(900.0, HEALTHY);
    assert!(
        owed.is_nothing(),
        "the measure the clear asked for owes another"
    );
}

// A disk pressed by day begins a measure with a first clear; a
// second, made as it reads, eases the disk. Owed for the clear
// alone, since no disk filled after a step that found none
// pressed, it waited for the night, minutes after a disk was
// short of room, where fresh sizes are most wanted.
#[test]
fn a_clear_asked_for_as_a_measure_reads_on_a_pressed_disk_reads_at_once_and_once() {
    let mut owed = Owed::default();
    owed.notes(true, 200.0);
    owed.begins(300.0);
    owed.asked = true;
    owed.ends(500.0, PRESSED);
    assert_eq!(
        (owed.since, owed.asked, owed.for_clear),
        (Some(500.0), true, false),
        "a clear asked for as a measure read on a pressed disk is owed for the clear alone"
    );
    assert!(
        !owed.notes(false, 505.0) && owed.asked,
        "the ask ended for the night on a disk eased as the measure read"
    );
    // The one it asks for reads on disks healthy throughout: two
    // clears asked for as that one reads are the night's, and
    // the night is owed one for them both.
    owed.begins(510.0);
    owed.clears(Path::new("/a"), 600.0);
    owed.clears(Path::new("/b"), 700.0);
    owed.ends(900.0, HEALTHY);
    assert!(
        owed.notes(false, 905.0) && !owed.asked && owed.for_clear,
        "clears asked for as the second measure read began one more by day"
    );
    assert_eq!(
        owed.since,
        Some(900.0),
        "the night is owed nothing for them"
    );
}

// A measure's end let go of what was owed whatever the disks did
// as it read: a disk that filled and was cleared back to healthy
// inside a measure's run, half an hour of one, owed nothing, each
// place walked before it filled sized before what filled it.
#[test]
fn a_disk_that_filled_as_a_measure_read_is_owed_one_from_then_as_it_ends_whole() {
    let mut owed = Owed {
        since: Some(200.0),
        ..Owed::default()
    };
    owed.begins(300.0);
    owed.ends(500.0, filled(400.0));
    assert_eq!(
        (owed.since, owed.began),
        (Some(400.0), None),
        "the measure that ended whole took with it the disk that filled as it read"
    );
    // None filling as the next reads, it pays what is owed.
    owed.begins(600.0);
    owed.ends(800.0, HEALTHY);
    assert!(
        owed.is_nothing(),
        "what was owed from before a measure outlives it"
    );
    // A clear asked for as it read is owed one from its end, the
    // later of the two.
    let mut asked = Owed {
        since: Some(200.0),
        asked: true,
        ..Owed::default()
    };
    asked.ends(500.0, filled(400.0));
    assert_eq!(
        (asked.since, asked.asked, asked.for_clear),
        (Some(500.0), true, false),
        "a disk that filled as a measure read ended a clear's ask, or dated what it owes, \
         or left it owed for the clear alone"
    );
    assert!(
        !asked.notes(false, 505.0) && asked.asked,
        "a clear asked for as a disk filled waits for the night on disks eased since"
    );
}

// A guard from before this was kept carried it through untouched,
// measuring whole each night by its own rule, so the guard brought
// forward again warned of a measure owed for a week.
#[test]
fn a_measure_owed_since_before_the_last_whole_one_began_is_let_go_at_a_guards_first_step() {
    let stale = Owed {
        since: Some(200.0),
        asked: true,
        for_clear: true,
        waited: Some(250.0),
        began: Some(260.0),
        failed: Some(270.0),
        cleared: vec![cleared("/a", 200.0)],
        week_said: true,
    };
    let mut owed = stale.clone();
    assert!(
        !owed.settles(199.0) && owed == stale,
        "one owed since after the last whole measure began is let go"
    );
    assert!(owed.settles(200.0), "one as old as the last whole stands");
    let ask = Owed {
        asked: true,
        cleared: vec![cleared("/a", 200.0)],
        ..Owed::default()
    };
    assert_eq!(
        owed, ask,
        "more than the clear's ask, and the folder cleared as it began, outlives a whole \
         measure"
    );
    owed.settles(201.0);
    assert!(
        owed.cleared.is_empty(),
        "a folder cleared before the last whole measure began is kept as sized before"
    );
}

// A guard from before a staying ask was kept as made lowered the
// ask while the file stayed. Stopped between a measure's end and
// its next step, its memory reached the guard started next with
// the folder kept and nothing owed or asked, which settled it as
// it stood: marked, with no measure to come.
#[test]
fn a_folder_left_cleared_with_nothing_owed_is_asked_for_at_a_guards_first_step() {
    let mut owed = Owed {
        since: Some(200.0),
        began: Some(300.0),
        cleared: vec![cleared("/a", 400.0)],
        ..Owed::default()
    };
    assert!(
        owed.settles(300.0) && owed.asks_for_kept(),
        "settling a folder left cleared with nothing owed changed nothing to keep"
    );
    assert_eq!(
        (owed.since, owed.asked, owed.cleared.len()),
        (None, true, 1),
        "a folder cleared since the last whole measure began, nothing owed, isn't asked for"
    );
    owed.notes(false, 500.0);
    assert_eq!(
        (owed.since, owed.asked, owed.for_clear),
        (Some(500.0), false, true),
        "on healthy disks the ask so raised isn't the hours' one measure"
    );
    // Nothing owed to let go of, the ask raised is still a change
    // to keep.
    let mut left = Owed {
        cleared: vec![cleared("/a", 400.0)],
        ..Owed::default()
    };
    assert!(
        !left.settles(300.0) && left.asks_for_kept() && left.asked,
        "an ask raised for a folder left cleared, nothing owed before, isn't kept"
    );
    assert!(
        !left.asks_for_kept() && left.asked,
        "a folder asked for already is said to be asked for anew"
    );
    // One cleared before the last whole measure began was sized
    // by it, and one owed since is asked for no second time.
    let mut sized = Owed {
        since: Some(200.0),
        cleared: vec![cleared("/a", 250.0)],
        ..Owed::default()
    };
    assert!(
        sized.settles(300.0) && !sized.asks_for_kept() && sized.is_nothing(),
        "a folder cleared before the last whole measure began is asked for"
    );
    let mut owing = Owed {
        since: Some(450.0),
        for_clear: true,
        cleared: vec![cleared("/a", 400.0)],
        ..Owed::default()
    };
    assert!(
        !owing.settles(300.0) && !owing.asks_for_kept() && !owing.asked,
        "a folder whose clear is owed its measure already is asked for again"
    );
}

// With no hours a clear waiting on the spacing was unread only
// while a measure was owed for it alone: a disk pressed since
// made the debt its own, and the clear counted as movement no
// more.
#[test]
fn a_clear_is_kept_by_when_it_was_made_whatever_is_owed_since() {
    let mut owed = Owed::default();
    owed.clears(Path::new("/a"), 100.0);
    owed.notes(false, 110.0);
    assert_eq!(
        (owed.clear_unread(), owed.clear_kept()),
        (Some(110.0), Some(100.0)),
        "a clear on healthy disks isn't owed a measure for it alone, or isn't kept as made"
    );
    owed.notes(true, 120.0);
    assert_eq!(
        (owed.clear_unread(), owed.clear_kept()),
        (None, Some(100.0)),
        "a disk pressed since: the clear's debt isn't the disk's own, or the clear is \
         kept as made no more"
    );
    // One made in the second a measure begins: before it began, it
    // is dated before it, and after, as the measure is, which a
    // guard reads as unread (`Asks::why`).
    owed.clears(Path::new("/b"), 130.0);
    owed.begins(130.0);
    assert!(
        owed.clear_kept().is_some_and(|made| made < 130.0),
        "a clear made before a measure began isn't dated before it"
    );
    owed.clears(Path::new("/c"), 130.0);
    assert_eq!(
        owed.clear_kept(),
        Some(130.0),
        "a clear made in the step a measure began, after it, isn't the newest kept"
    );
    assert_eq!(
        (Owed::default().clear_unread(), Owed::default().clear_kept()),
        (None, None),
        "nothing cleared is unread"
    );
}

// A clear on a healthy disk left its ask standing for as long as
// the guard ran, and the step a disk next filled a measure began
// by day, for a clear days old. Ended with nothing owed, the
// folder cleared said its old size until a disk was next pressed.
#[test]
fn a_clears_ask_where_no_disk_has_been_pressed_owes_the_night_one_measure() {
    let mut owed = Owed::default();
    owed.clears(Path::new("/a"), 90.0);
    assert!(
        owed.notes(false, 100.0) && !owed.asked,
        "an ask on disks healthy since the last measure stands"
    );
    assert_eq!(
        (owed.since, owed.for_clear),
        (Some(100.0), true),
        "a clear on disks that owed nothing owes the night no measure"
    );
    // A second the same day owes no second, and reads none by day.
    owed.clears(Path::new("/b"), 190.0);
    assert!(
        owed.notes(false, 200.0) && !owed.asked,
        "a second clear's ask stands, the night owed one for the first alone"
    );
    assert_eq!(
        owed.since,
        Some(100.0),
        "the second clear moved what is owed"
    );
    // A disk pressed after is owed its own, and an ask then stands.
    assert!(
        owed.notes(true, 250.0),
        "a disk pressed changes nothing where a clear alone was owed for"
    );
    assert_eq!(
        (owed.since, owed.for_clear),
        (Some(250.0), false),
        "a disk pressed where a clear alone was owed for isn't owed its own from then"
    );
    owed.asked = true;
    owed.notes(false, 300.0);
    assert!(
        owed.asked,
        "an ask ended on a disk pressed since the last whole measure"
    );
    owed.waited = Some(250.0);
    owed.begins(260.0);
    assert_eq!(
        (owed.asked, owed.waited),
        (false, None),
        "a measure begun is asked for still, or said to wait"
    );
}

#[test]
fn a_measure_owed_from_ahead_of_now_is_owed_from_now() {
    let mut owed = Owed {
        since: Some(900.0),
        ..Owed::default()
    };
    assert!(
        owed.notes(true, 500.0),
        "the clock set back changes nothing"
    );
    assert_eq!(owed.since, Some(500.0), "it waits for the clock to pass it");
    // Healthy by then, as a disk pressed by day is by night.
    owed.since = Some(900.0);
    assert!(
        owed.notes(false, 500.0),
        "the clock set back changes nothing on disks healthy since"
    );
    assert_eq!(
        owed.since,
        Some(500.0),
        "on healthy disks it waits for the clock to pass it"
    );
}

// What a clear by day changed is read by night, so until then the
// folder is kept as sized before it: the last clear of each, in
// the place of its first, the newest few, until a measure begun
// after its clear ends whole.
#[test]
fn a_folder_cleared_is_kept_until_a_measure_begun_after_ends_whole() {
    let mut owed = Owed::default();
    owed.clears(Path::new("/a"), 100.0);
    owed.clears(Path::new("/b"), 200.0);
    owed.clears(Path::new("/a"), 220.0);
    assert_eq!(
        owed.cleared,
        [cleared("/a", 220.0), cleared("/b", 200.0)],
        "a folder cleared twice is kept twice, by its first clear, or out of its place"
    );
    // One cleared in the step a measure begins is cleared after
    // it began, and may have been sized before its clear.
    owed.begins(250.0);
    owed.clears(Path::new("/c"), 250.0);
    owed.clears(Path::new("/d"), 300.0);
    owed.ends(400.0, HEALTHY);
    assert_eq!(
        owed.cleared,
        [cleared("/c", 250.0), cleared("/d", 300.0)],
        "a measure let go of a folder cleared as it began or read, or kept one cleared \
         before it"
    );
    for nth in 0..=CLEARED {
        let at = 500.0 + f64::from(u8::try_from(nth).unwrap());
        owed.clears(Path::new(&format!("/many/{nth}")), at);
    }
    assert_eq!(
        (owed.cleared.len(), owed.cleared.first()),
        (CLEARED, Some(&cleared("/many/1", 501.0))),
        "more are kept than the most, or the newest were let go"
    );
    // One cleared again keeps its place and is dated anew, so the
    // next past the most lets go of the one cleared longest ago.
    owed.clears(Path::new("/many/1"), 600.0);
    owed.clears(Path::new("/many/new"), 601.0);
    assert_eq!(
        (
            owed.cleared.len(),
            owed.cleared.first(),
            owed.cleared.get(1)
        ),
        (
            CLEARED,
            Some(&cleared("/many/1", 600.0)),
            Some(&cleared("/many/3", 503.0))
        ),
        "a folder cleared again lost its place, or was let go as the one cleared longest ago"
    );
    // The clock set back as a measure reads, every folder kept is
    // dated ahead of the next cleared: let go as the one cleared
    // longest ago, its holder showed its old size as current.
    owed.clears(Path::new("/many/set-back"), 100.0);
    assert_eq!(
        (
            owed.cleared.len(),
            owed.cleared.first(),
            owed.cleared.last()
        ),
        (
            CLEARED,
            Some(&cleared("/many/1", 600.0)),
            Some(&cleared("/many/set-back", 100.0))
        ),
        "a folder cleared with every kept one dated ahead of it was let go itself"
    );
}

// A clear noted while the clock ran ahead was dated above every
// later measure's beginning: each ended whole and its mark stood,
// saying a time yet to come, until the clock passed it.
#[test]
fn a_clear_dated_ahead_of_now_is_held_to_the_clock_and_sized_by_the_next_measure() {
    let ahead = Owed {
        cleared: vec![cleared("/a", 900.0)],
        ..Owed::default()
    };
    let mut owed = ahead.clone();
    assert!(
        owed.notes(false, 400.0),
        "a clear held to the clock changes nothing kept"
    );
    assert_eq!(
        owed.cleared,
        [cleared("/a", 400.0)],
        "a clear dated ahead of now says a time yet to come"
    );
    assert!(
        !owed.notes(false, 400.0),
        "a clear dated as of now is kept again at each step"
    );
    // With no step between, and where the step that held it to
    // the clock is the one a measure begins at.
    for mut owed in [ahead, owed] {
        owed.begins(400.0);
        owed.ends(600.0, HEALTHY);
        assert!(
            owed.cleared.is_empty(),
            "a folder cleared before a measure began outlived it, dated at its beginning \
             or ahead of it: {owed:?}"
        );
    }
}

// A clear takes any folder: a tree's build beneath a holder, or a
// folder holding several. Proven only for a clear of the holder's
// own path, either arm could go, and the last clear be the first.
#[test]
fn a_holder_is_marked_by_the_last_clear_of_it_or_within_it_or_around_it() {
    let mut owed = Owed::default();
    owed.clears(Path::new("/a/b"), 100.0);
    owed.clears(Path::new("/a/b/c/d"), 300.0);
    owed.clears(Path::new("/elsewhere"), 400.0);
    owed.clears(Path::new("/a/b/e"), 200.0);
    let paths = ["/a", "/a/b/e/f", "/a/bc", "/z"];
    let mut holders = paths.map(holder);
    owed.marks(&mut holders, None, 500.0, None);
    assert_eq!(
        holders.each_ref().map(|holder| holder.cleared),
        [Some(300.0), Some(200.0), None, None],
        "a holder isn't marked by the last clear within it or around it, or one beside \
         it is"
    );
    assert!(
        holders[0].says.contains("A clear was asked of it on") && !holders[3].says.is_empty(),
        "a holder marked doesn't say so, or one unmarked says nothing: {holders:?}"
    );
    assert!(
        !holders[3].says.contains("A clear was asked of it"),
        "a holder no clear was asked of says one was"
    );
}

// On healthy disks the step after a clear made as the hours' measure
// for a clear reads ends its ask for the hours' one, so the measure
// ends with the folder kept and no ask: taken only from what was
// asked, its end let go of what the hours were owed and left the
// folder marked with no measure to come.
#[test]
fn a_folder_cleared_as_a_measure_read_is_owed_one_though_its_memory_asks_for_none() {
    let mut owed = Owed {
        since: Some(200.0),
        for_clear: true,
        began: Some(300.0),
        asked: true,
        cleared: vec![cleared("/a", 400.0)],
        ..Owed::default()
    };
    owed.notes(false, 405.0);
    assert_eq!(
        (owed.asked, owed.for_clear),
        (false, true),
        "the step after a clear on healthy disks kept its ask, or not for the hours"
    );
    owed.ends(500.0, HEALTHY);
    assert_eq!(
        (owed.since, owed.asked, owed.for_clear),
        (Some(500.0), true, true),
        "a folder cleared as a measure read, kept with no ask, is owed no measure"
    );
}

// The memory of a guard that owes nothing says no word of it, and
// one written before it was kept reads as owing nothing.
#[test]
fn what_is_owed_is_kept_only_where_there_is_any() {
    let owed = Owed {
        since: Some(200.0),
        asked: true,
        ..Owed::default()
    };
    let kept = serde_json::to_value(&owed).unwrap();
    assert_eq!(kept, serde_json::json!({"since": 200.0, "asked": true}));
    assert_eq!(serde_json::from_value::<Owed>(kept).unwrap(), owed);
    let none: Owed = serde_json::from_value(serde_json::json!({})).unwrap();
    assert!(none.is_nothing(), "nothing kept reads as something owed");
    // That the week's line was said is kept under the name a guard
    // from before it was `week_said` wrote and reads.
    let said = serde_json::json!({"since": 1.0, "for_clear": true, "aged": true});
    let read: Owed = serde_json::from_value(said.clone()).unwrap();
    assert!(read.week_said, "an older guard's memory reads as not said");
    let kept = serde_json::to_value(&read).unwrap();
    assert_eq!(kept, said, "and is kept under another name");
}

// On a machine asleep through its hours each night a clear by hand
// on healthy disks is owed its measure for as long as the disks stay
// so, and its folder's holder said «it's sized again at the next
// measure» the while: the one line the account and the page show.
#[test]
fn a_holder_cleared_says_what_its_measure_waits_for_once_owed_two_days_for_the_clear_alone() {
    let mut owed = Owed::default();
    owed.clears(Path::new("/a"), 90.0);
    owed.notes(false, 100.0);
    let hours = Hours::parse("01:30-07:00").unwrap();
    let said = |owed: &Owed, now: f64, hours: Option<Hours>| {
        let mut holders = [holder("/a"), holder("/z")];
        owed.marks(&mut holders, None, now, hours);
        let marked = holders.clone().map(|holder| holder.says);
        // The heartbeat and the command line mark each holder anew,
        // with no word of what is owed.
        crate::holders::mark(&mut holders, &BTreeMap::new(), &[], None);
        let anew = holders.map(|holder| holder.says);
        assert_eq!(anew, marked, "a holder marked anew says otherwise");
        marked
    };
    let comes = "after it was sized: it's sized again at the next measure.";
    let [soon, _] = said(&owed, 100.0 + WAITED - 1.0, Some(hours));
    assert!(
        soon.ends_with(comes),
        "a clear owed its measure under two days, which a night may yet bring, says: {soon}"
    );
    let [late, beside] = said(&owed, 100.0 + WAITED, Some(hours));
    assert!(
        late.contains("A clear was asked of it on 1970-01-01 at 00:01 UTC, and it isn't sized")
            && late.ends_with(
                "for a clear alone it waits for the measure's hours, 01:30-07:00, and none \
                 began in them, the guard not up in them or a writers' hold lasting through \
                 them."
            )
            && !late.contains("next measure"),
        "a holder whose clear is owed its measure two days doesn't say what that waits \
         for, with the day and the hours: {late}"
    );
    assert!(
        !beside.contains("A clear was asked"),
        "a holder no clear was asked of says one was: {beside}"
    );
    let [unkept, _] = said(&owed, 100.0 + WAITED, None);
    assert!(
        unkept.ends_with(
            "isn't sized since: its measure keeps to no hours and none began, kept by a \
             writers' hold."
        ) && !unkept.contains("waits for the measure's hours"),
        "a guard with no hours says hours keep its clear waiting, or nothing of a hold: \
         {unkept}"
    );
    // One tried since, reading yet, cut short or failed, waits for
    // no hours: a machine awake in them was told it never was.
    let mut begun = owed.clone();
    begun.begins(100.0 + WAITED - 60.0);
    let mut failed = owed.clone();
    failed.fails(150.0);
    for tried in [&begun, &failed] {
        let [kept, _] = said(tried, 100.0 + WAITED, Some(hours));
        let [unkept, _] = said(tried, 100.0 + WAITED, None);
        assert!(
            kept.ends_with("it isn't sized since: no measure tried since has ended whole.")
                && kept == unkept,
            "a holder whose clear's measure was tried says it waits: {kept}, or: {unkept}"
        );
    }
    // A disk pressed since owes its own, which the status warns of
    // by itself: the folder's line says as it did.
    owed.notes(true, 100.0 + WAITED);
    let [pressed, _] = said(&owed, 100.0 + 2.0 * WAITED, Some(hours));
    assert!(
        pressed.ends_with(comes),
        "a holder cleared, its measure owed for a disk pressed since, says: {pressed}"
    );
}

// The week's line is said once for as long as the measure is owed for
// the clear alone, and what ends that debt lets go of the word.
#[test]
fn that_a_clear_alone_waited_a_week_is_kept_as_said_until_what_it_is_owed_changes() {
    let alone = || {
        let mut owed = Owed::default();
        owed.clears(Path::new("/a"), 90.0);
        owed.notes(false, 100.0);
        owed
    };
    let mut owed = alone();
    owed.waits_said(100.0 + WEEK - 1.0);
    assert_eq!(
        (owed.waited, owed.week_said),
        (Some(100.0 + WEEK - 1.0), false),
        "a wait said short of a week is kept as the week's line said"
    );
    owed.waits_said(100.0 + WEEK);
    assert!(owed.week_said, "the week's line said isn't kept as said");
    let said = owed.clone();
    owed.notes(true, 200.0 + WEEK);
    assert!(
        !owed.week_said,
        "a disk pressed since, the week's line stays said"
    );
    let mut ended = said.clone();
    ended.begins(300.0 + WEEK);
    assert!(
        ended.week_said,
        "a measure begun, which may be cut short, forgets the week's line"
    );
    ended.ends(400.0 + WEEK, AsRead::default());
    assert!(
        ended.is_nothing(),
        "a measure ended whole leaves a word of the week's line: {ended:?}"
    );
    // Kept as said only of a debt a week old as the clock reads:
    // one dated again, the clock set back, or said of on a clock
    // that ran ahead for a step, is owed its line when the week is
    // up. One more clear changes nothing owed, and its holder says it.
    let mut set_back = said.clone();
    assert!(
        set_back.notes(false, 50.0) && !set_back.week_said && set_back.since == Some(50.0),
        "a measure owed anew, the clock set back, keeps the week's line as said"
    );
    let mut ran_ahead = said.clone();
    assert!(
        ran_ahead.notes(false, 100.0 + WEEK - 1.0) && !ran_ahead.week_said,
        "the week's line said on a clock that ran ahead stays said, or isn't saved"
    );
    let mut more = said.clone();
    assert!(
        !more.notes(false, 100.0 + WEEK + 5.0) && more.week_said,
        "a step past the week lets go of the week's line"
    );
    more.clears(Path::new("/b"), 100.0 + WEEK + 6.0);
    assert!(
        more.notes(false, 100.0 + WEEK + 7.0) && more.week_said && more.for_clear,
        "one more clear owed the same measure has the week's line said again"
    );
    let mut settled = said;
    assert!(
        settled.settles(500.0) && !settled.week_said,
        "a measure owed since before the last whole one is let go, the week's line kept"
    );
    let mut pressed = Owed::default();
    pressed.notes(true, 100.0);
    pressed.waits_said(100.0 + WEEK);
    assert!(
        !pressed.week_said,
        "a measure owed for a disk, said to wait, is kept as a clear's week said"
    );
}
