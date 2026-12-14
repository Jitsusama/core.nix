//! The record of kind `read`: when a place's reading was taken and
//! until when it stands, served beside a headline read and never
//! beside one said unread.

use std::cell::Cell;
use std::time::UNIX_EPOCH;

use daemon_serve::asks::Ask;

use super::reading::reading;
use super::*;

/// A headline cadence made, read or saying itself unread.
fn headed(unread: bool) -> Made {
    let mut head = json!({"key": "head:spec", "place": "spec", "said": "1 due"});
    if unread {
        head["unread"] = json!(true);
        head["why"] = json!("none read");
    }
    Made {
        rows: Some(vec![
            json!({"key": "row:spec:a"}),
            json!({"key": "row:spec:b"}),
        ]),
        head: json!({"key": "head:spec", "kind": "head", "head": head}),
    }
}

/// The launcher's words for Spec unread, as the loop reads them.
fn unread() -> Value {
    json!({"key": "head:spec", "kind": "head",
        "head": {"key": "head:spec", "place": "spec", "said": "can't read what's in spec now",
            "glyph": "failed", "unread": true, "why": "failed"}})
}

/// What a read of Spec begun at `at` came to, what it made, or nothing
/// where it stopped, taken into `kept` as the loop takes it.
fn read_at(kept: &mut Kept, made: Option<Made>, at: SystemTime) -> Took {
    served(kept, made, || Some(unread()), &PLACES[1], at)
}

/// The keys `kept` serves, in key order, as one line.
fn keys(kept: &Kept) -> String {
    let keys: Vec<&str> = kept
        .all()
        .filter_map(|record| record["key"].as_str())
        .collect();
    keys.join(" ")
}

// A place's reading stands for its fresh time, then for as long as the
// next read may take to come, and ten seconds over: the places are
// read one after the other, so every place's deadline, not its own
// alone. Whole seconds, the part of one dropped from when it was
// taken, so that never says a second not yet come.
#[test]
fn a_reading_says_when_it_was_taken_and_until_when_it_stands() {
    let [asked, spec] = &PLACES;
    let at = UNIX_EPOCH + Duration::from_millis(1_000_900);
    assert_eq!(
        [reading(asked, at), reading(spec, at)],
        [
            json!({"key": "read:asked", "kind": "read", "read": {"key": "read:asked",
                "place": "asked", "made": 1000, "until": 1140}}),
            json!({"key": "read:spec", "kind": "read", "read": {"key": "read:spec",
                "place": "spec", "made": 1000, "until": 1380}}),
        ],
        "a reading wasn't said as its place, the second it was taken and the second it \
         stands until: its fresh time, every place's deadline and ten seconds on"
    );
}

// A clock behind the epoch has no second to say, so the reading says
// none it stands until either: what reads it takes it as long over.
#[test]
fn a_reading_taken_by_a_clock_behind_the_epoch_stands_until_nothing() {
    let at = UNIX_EPOCH - Duration::from_secs(5);
    assert_eq!(
        reading(&PLACES[1], at)["read"],
        json!({"key": "read:spec", "place": "spec", "made": 0, "until": 0}),
        "a reading with no second to say was said to stand past the epoch"
    );
}

// A well daemon renews a reading before it is over, at its slowest:
// each read ending just inside its deadline, which takes the deadline,
// the poll that sees it ended and the least its output is waited for,
// and the other place going stale a moment before, so its read is
// waited out first. Spec's renewal waits out Asked For's read in the
// same pass; Asked For's, a moment short of stale as Spec's read
// begins, waits that out and is read in the next. With the fresh time
// and the deadlines alone the renewal came a part of a second after
// the reading was over (round 000389, F1 and F9), so what judges by it
// called a well daemon hung in its busiest minute.
#[test]
fn a_reading_stands_past_the_slowest_renewal_a_well_daemon_makes() {
    let slowest = |place: &Place| place.deadline + Duration::from_millis(120);
    let clock = Cell::new(UNIX_EPOCH);
    let pass = |stood: &mut [Stood; 2], from: SystemTime| {
        clock.set(from.max(clock.get()));
        for (n, place) in PLACES.iter().enumerate() {
            let now = (true, clock.get());
            let read = |kept: &mut Kept| {
                clock.set(now.1 + slowest(place));
                served(kept, Some(headed(false)), || None, place, now.1)
            };
            looked(&mut stood[n], now, place.fresh, read, || clock.get());
        }
    };
    let over = |stood: &Stood, key: &str| {
        let read = stood.kept.get(key).expect("a reading");
        UNIX_EPOCH + Duration::from_secs(read["read"]["until"].as_u64().expect("a second"))
    };
    let (asked, spec) = (&PLACES[0], &PLACES[1]);
    let began = UNIX_EPOCH + Duration::from_millis(1_000_999);
    let moment = Duration::from_millis(1);
    let mut stood: [Stood; 2] = Default::default();
    pass(&mut stood, began);
    let last = over(&stood[1], "read:spec");
    let stale = stood[1].made.expect("Spec was read") + spec.fresh - moment;
    pass(&mut stood, stale - asked.fresh);
    pass(&mut stood, stale);
    let spec_renewed = (clock.get() <= last, over(&stood[1], "read:spec") > last);
    clock.set(UNIX_EPOCH);
    let mut stood: [Stood; 2] = Default::default();
    pass(&mut stood, began);
    let stale = stood[1].made.expect("Spec was read") + spec.fresh;
    pass(&mut stood, stale + moment - asked.fresh);
    let last = over(&stood[0], "read:asked");
    pass(&mut stood, stale);
    pass(&mut stood, clock.get());
    let asked_renewed = (clock.get() <= last, over(&stood[0], "read:asked") > last);
    assert_eq!(
        (spec_renewed, asked_renewed),
        ((true, true), (true, true)),
        "a reading was over before the slowest renewal a well daemon makes was served, \
         or the walk renewed none: Spec's, then Asked For's"
    );
}

// The reading is served beside a headline read, with the rows in the
// order they had, and is let go by every way a headline comes to say
// it is unread: a read that stopped, cadence's own unread headline,
// and rows gone stale with nobody watching, each met while a reading
// is served. So what holds a headline that isn't unread holds its
// reading too.
#[test]
fn a_reading_is_served_beside_a_headline_read_and_never_beside_one_unread() {
    let at = UNIX_EPOCH + Duration::from_secs(1000);
    let orders = |kept: &Kept| {
        ["row:spec:a", "row:spec:b"].map(|key| kept.get(key).map(|row| row["row"]["order"].clone()))
    };
    let mut plain = Kept::default();
    took(&mut plain, Some(headed(false)), || Some(unread()), false);
    let mut kept = Kept::default();
    let read = read_at(&mut kept, Some(headed(false)), at).moved;
    let beside = (keys(&kept), orders(&kept) == orders(&plain));
    let stopped = (read_at(&mut kept, None, at).moved, keys(&kept));
    let back = read_at(&mut kept, Some(headed(false)), at).moved;
    let held = kept.get("read:spec").is_some();
    let none_read = (
        read_at(&mut kept, Some(headed(true)), at).moved,
        kept.get("read:spec").is_none(),
    );
    let again = read_at(&mut kept, Some(headed(false)), at).moved;
    let stale = (
        unread_kept(&mut kept, "stale"),
        kept.get("read:spec").is_none(),
    );
    assert_eq!(
        (read, beside, stopped, (back, held), none_read, again, stale),
        (
            true,
            ("head:spec read:spec row:spec:a row:spec:b".to_owned(), true),
            (true, "head:spec".to_owned()),
            (true, true),
            (true, true),
            true,
            (true, true)
        ),
        "a reading wasn't served beside a headline read with its rows as they stood, or \
         stayed beside one said unread: by a stopped read, by cadence, or gone stale"
    );
}

// A read that makes what the last made moves what's served only by the
// second its reading was taken: within the same second nothing, and a
// second on the reading alone, which is never told as gone and back.
// So what a read came to says whether what's served moved, and a watch
// of the reading is told once a read and no more. Taken as the loop
// takes it, the headline and then the reading: taken with the headline
// alone the reading went and came back at every read, and every read
// was said to have moved what's served (round 000389, F8).
#[test]
fn a_reading_moves_what_is_served_only_when_it_is_taken_anew() {
    let at = UNIX_EPOCH + Duration::from_secs(1000);
    let mut kept = Kept::default();
    let mut moved = |after: Duration| {
        let took = read_at(&mut kept, Some(headed(false)), at + after);
        let read = kept.get("read:spec").expect("its reading");
        (took.moved, read["read"]["made"].clone())
    };
    assert_eq!(
        [
            moved(Duration::ZERO),
            moved(Duration::from_millis(900)),
            moved(Duration::from_secs(1)),
        ],
        [
            (true, json!(1000)),
            (false, json!(1000)),
            (true, json!(1001))
        ],
        "a read that made the same within the same second moved what's served, or one a \
         second on didn't move its reading"
    );
}

// Each place's reading bears the moment its read began, as it was
// handed in, through the taking the loop does: one stamped after the
// read would stand a read's length longer than it says.
#[test]
fn a_reading_bears_the_moment_its_read_began() {
    let at = UNIX_EPOCH + Duration::from_secs(1000);
    let borne = |place: &Place| {
        let mut kept = Kept::default();
        served(&mut kept, Some(headed(false)), || None, place, at);
        let read = kept.get(&format!("read:{}", place.name));
        read.map(|read| read["read"].clone())
    };
    assert_eq!(
        PLACES.each_ref().map(borne),
        PLACES
            .each_ref()
            .map(|place| Some(reading(place, at)["read"].clone())),
        "a place's reading didn't bear the moment its read began"
    );
}

// A watch that names no kind is told the rows and the headlines, as
// before the reading was served: it moves at every read, a minute apart
// for Asked For, and would wake every such watch. One that names it
// with the headline gets both. A watch of the reading alone is taken
// and brings no read: a place is read for a watch of its rows or its
// headline, so what wants a reading watches the headline too.
#[test]
fn the_reading_is_told_only_to_a_watch_that_names_its_kind() {
    let kinds = |line: &str| match DOMAIN.ask(line) {
        Ask::Watch { kinds, .. } => Some(kinds.join(" ")),
        _ => None,
    };
    assert_eq!(
        [
            kinds(r#"{"id":1,"ask":"watch"}"#),
            kinds(r#"{"id":1,"ask":"watch","kind":["head","read"],"place":"spec"}"#),
            kinds(r#"{"id":1,"ask":"watch","kind":"read","place":"spec"}"#),
        ],
        [
            Some("row head".to_owned()),
            Some("head read".to_owned()),
            Some("read".to_owned())
        ],
        "a watch naming no kind was told the readings, or one naming them was refused"
    );
    assert_eq!(
        ["row", "head", "read"].map(|watched| reads(|kind| kind == watched)),
        [true, true, false],
        "a place wasn't read for a watch of its rows or its headline, or was read for \
         one of its reading alone"
    );
}
