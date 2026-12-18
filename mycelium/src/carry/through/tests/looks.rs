//! How long a carry's hands sleep between their looks at what a
//! wait is for: little at first and longer look by look, and little
//! again as the carry goes on to wait for something else. Each look
//! is read from what the share step's own wait gives back to the
//! carry's, which is exactly what it slept, so no case here is held
//! to a clock. What ends a look sooner, a done file or a refusal
//! landing in the handover or the handover being made, is read from
//! what the looks keep of how each one's sleep ended. The kernel tells of a file's close only as
//! the last to hold the file lets go, and a program started beside
//! its writer holds it until it begins: so no case here counts on a
//! close being told by any one look, nor on none being told once a
//! done file or a refusal was written. What lands between two looks
//! is landed by the looking thread itself as a look's wait begins,
//! so no case counts on another thread's turn either.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;

use super::super::looks::{Woke, as_the_next_look_waits, woke};
use super::super::{Hands, LOOK_EVERY, PATIENCE, Through};
use super::{hands_at, held_of, held_set, held_spans, hold_afresh, hold_wait};
use crate::carry::{Done, arriving};

/// How long a wait sleeps before its first look.
const FIRST: Duration = Duration::from_millis(50);

/// A look of the share step's own wait of `hands`, which has an hour
/// left, as how long it slept.
fn look(hands: &mut Through) -> Duration {
    let far = Instant::now() + Duration::from_secs(60 * 60);
    held_set(hands, far, far);
    let before = hands.until;
    assert!(hold_wait(hands), "a look within the wait");
    hands.until - before
}

/// Looks of `hands` until one's sleep is ended by what landed, and
/// what ended each, in order. Word of a close comes as the last to
/// hold its file lets go, so no one look is held to hear it: half a
/// minute of looks that hear nothing say none is told.
fn looks_until_landed(hands: &mut Through) -> Vec<Woke> {
    let by = Instant::now() + Duration::from_secs(30);
    let mut ended = Vec::new();
    while ended.last() != Some(&Woke::Landed) && Instant::now() < by {
        look(hands);
        ended.extend(woke());
    }
    ended
}

/// Lands the file `named`, holding `text`, in the handover `at` as
/// the harness lands one: written whole in a folder beside it and
/// renamed into place.
fn lands(at: &Path, named: &str, text: &str) {
    let writing = at.join(".writing");
    fs::create_dir_all(&writing).expect("a folder to write in");
    fs::write(writing.join(named), text).expect("written aside");
    fs::rename(writing.join(named), at.join(named)).expect("renamed into place");
}

/// Lands `session`'s done file in the handover `at`.
fn carries(at: &Path, session: &str) {
    let done = json!({"session": session, "trees": []});
    lands(at, &format!("{session}.done.json"), &done.to_string());
}

/// Has the handover `at` made and `session`'s done file landed in it
/// as the next look's wait begins: both between the same two looks,
/// as a session's first carry of a hypha from a machine makes them.
fn carries_first(at: &Path, session: &'static str) {
    let at = at.to_owned();
    as_the_next_look_waits(move || {
        fs::create_dir_all(&at).expect("the handover made");
        carries(&at, session);
    });
}

/// The sessions whose done files `hands` read in their handover.
fn carried(hands: &mut Through) -> Vec<String> {
    let done = hands.done().expect("the handover is read");
    done.into_iter().map(|one| one.session).collect()
}

/// Takes the handover `at` away and leaves a link in its place to a
/// folder beside `places`: a look reads through the link, and no
/// watch is laid through one.
fn linked(places: &Path, at: &Path) {
    let kept = places.join("kept");
    fs::create_dir(&kept).expect("a folder");
    fs::remove_dir(at).expect("the handover taken away");
    std::os::unix::fs::symlink(&kept, at).expect("a link in its place");
}

// Not every kernel gives a watch, and one that does may refuse it,
// so what lands in a handover no watch is laid on is found by the
// looks alone, each ended by its own time and as far from the last
// as it ever was.
#[test]
fn a_handover_no_watch_is_laid_on_is_found_by_the_looks_alone() {
    let (dir, at, mut hands) = hands_at("QEST-20261218-WOKEN0");
    linked(dir.path(), &at);
    let mut slept = vec![look(&mut hands), look(&mut hands)];
    carries(&at, "s-one");
    slept.push(look(&mut hands));
    assert_eq!(
        woke(),
        [Woke::Slept; 3],
        "each look is ended by its own time, the one the done file landed in too"
    );
    assert_eq!(
        slept,
        [50, 100, 200].map(Duration::from_millis),
        "and each is slept as long as it was to be"
    );
    assert_eq!(
        carried(&mut hands),
        ["s-one"],
        "so the look after it landed finds the done file"
    );
}

/// Cases of the watch on a handover, which Linux alone gives.
#[cfg(target_os = "linux")]
mod woken {
    use std::fs;
    use std::time::Duration;

    use super::{
        LOOK_EVERY, Woke, carried, carries, hands_at, lands, linked, look, looks_until_landed, woke,
    };

    // A session takes seconds to write its handover, so its done file
    // lands once its carry's looks stand as far apart as they come:
    // found by the look alone, it waits out what is left of one. It
    // lands here between two looks, where the kernel keeps word of it
    // for the next, so no thread's turn decides what ends that look.
    #[test]
    fn a_done_file_landing_late_in_a_long_wait_ends_the_look_at_once() {
        let (_dir, at, mut hands) = hands_at("QEST-20261218-WOKEN1");
        for _ in 0..6 {
            look(&mut hands);
        }
        assert_eq!(
            woke(),
            [Woke::Slept; 6],
            "a long wait, each look of it ended by its own time"
        );
        carries(&at, "s-late");
        let slept = look(&mut hands);
        assert_eq!(
            woke(),
            [Woke::Landed],
            "the look the done file lands ahead of is ended by it, not by its own time, \
             {LOOK_EVERY:?} off"
        );
        assert!(
            slept <= LOOK_EVERY,
            "and gives back no more than it was to sleep: {slept:?}"
        );
        assert_eq!(
            carried(&mut hands),
            ["s-late"],
            "so the carry reads the done file at once"
        );
    }

    // A handover takes a session's log, each tree's bundle and the
    // carry's own marks beside the two files a carry's wait is for,
    // and a look ended by one of those would find nothing new.
    #[test]
    fn only_a_done_file_or_a_refusal_landing_ends_a_look() {
        let (_dir, at, mut hands) = hands_at("QEST-20261218-WOKEN2");
        lands(&at, "s-one.jsonl.gz", "a log");
        lands(&at, "s-one.going", "a mark");
        look(&mut hands);
        assert_eq!(
            woke(),
            [Woke::Slept],
            "neither a log nor a mark ends a look"
        );
        let refusal = r#"{"session": "s-one", "why": "busy", "at": "2026-12-18T05:00:00Z"}"#;
        lands(&at, "s-one.refused.json", refusal);
        look(&mut hands);
        assert_eq!(woke(), [Woke::Landed], "a refusal ends one");
        fs::write(at.join("s-two.done.json"), r#"{"session": "s-two"}"#).expect("written");
        let ended = looks_until_landed(&mut hands);
        assert_eq!(
            ended.last(),
            Some(&Woke::Landed),
            "and so does a done file written where it stands, once it is closed and \
             the last to hold it has let go: {ended:?}"
        );
    }

    // A carry whose handover takes no watch moves at the looks' own
    // pace, and nothing else tells whoever reads its seconds why.
    #[test]
    fn a_watch_that_cant_be_laid_is_said_once_a_carry() {
        let (dir, at, mut hands) = hands_at("QEST-20261218-WOKEN3");
        linked(dir.path(), &at);
        for _ in 0..3 {
            look(&mut hands);
        }
        let said = crate::lines::said_holding("a watch couldn't be laid");
        assert_eq!(said.len(), 1, "said once, however many looks: {said:?}");
        assert!(
            said[0].contains(&at.display().to_string()) && said[0].contains("2 s"),
            "naming the handover and how late its looks may find what lands: {said:?}"
        );
    }

    // A handover is made as the first session carries into it, which
    // may be after its carry's hands are: the watch is laid at the
    // first look that finds the folder, and tells nothing of what
    // landed before it. Word of that done file's close may yet come
    // to it, and end the look after sooner than its own time would.
    #[test]
    fn a_watch_laid_late_is_followed_by_a_look_at_once() {
        let (_dir, at, mut hands) = hands_at("QEST-20261218-WOKEN4");
        fs::remove_dir(&at).expect("no handover yet");
        look(&mut hands);
        look(&mut hands);
        fs::create_dir(&at).expect("the handover made");
        carries(&at, "s-one");
        let slept = look(&mut hands);
        assert_eq!(
            (slept, woke()),
            (Duration::ZERO, vec![Woke::Slept, Woke::Slept, Woke::Laid]),
            "the look the watch is laid at is slept for no time"
        );
        assert_eq!(
            carried(&mut hands),
            ["s-one"],
            "so what landed ahead of the watch is read at once"
        );
        let (slept, ended) = (look(&mut hands), woke());
        let due = 4 * Duration::from_millis(50);
        assert!(
            slept <= due,
            "and the look after it comes no later for it: {slept:?}"
        );
        assert!(
            slept == due || ended == [Woke::Landed],
            "nor sooner, but where word of the done file's close ends it: {slept:?}, \
             ended by {ended:?}"
        );
        assert_eq!(
            carried(&mut hands),
            ["s-one"],
            "and a look so ended finds nothing new"
        );
        let said = crate::lines::said_holding("a watch couldn't be laid");
        assert!(
            said.is_empty(),
            "a handover not yet made is no watch refused: {said:?}"
        );
    }

    // The kernel tells of a file's close only as the last to hold the
    // file lets go, and a program started beside the file's writer
    // holds it until it begins. So word of a done file's close may
    // come once the file has landed, a watch is laid on its handover
    // and the carry has read it: it is held open here until then, in
    // such a program's place. The look that word ends finds nothing
    // new.
    #[test]
    fn a_close_told_to_a_watch_laid_since_ends_a_look_that_finds_nothing_new() {
        let (_dir, at, mut hands) = hands_at("QEST-20261218-WOKEN5");
        fs::remove_dir(&at).expect("no handover yet");
        look(&mut hands);
        fs::create_dir(&at).expect("the handover made");
        carries(&at, "s-held");
        let held = fs::OpenOptions::new()
            .append(true)
            .open(at.join("s-held.done.json"))
            .expect("the done file held open");
        look(&mut hands);
        assert_eq!(
            woke(),
            [Woke::Slept, Woke::Laid],
            "the watch is laid with the done file landed and still held"
        );
        assert_eq!(carried(&mut hands), ["s-held"], "and the carry reads it");
        drop(held);
        let ended = looks_until_landed(&mut hands);
        assert_eq!(
            ended.last(),
            Some(&Woke::Landed),
            "word of its close reaches the watch laid since, and ends a look: {ended:?}"
        );
        assert_eq!(
            carried(&mut hands),
            ["s-held"],
            "and that look finds nothing new"
        );
    }

    // Hands a node makes read their sessions' handover under the name
    // the node goes by, whatever name its folder records: a watch on
    // another name's handover tells nothing of the one they read.
    #[test]
    fn hands_filed_under_a_name_watch_the_handover_they_read_there() {
        let (_dir, at, hands) = hands_at("QEST-20261218-WOKEN6");
        let at = at.with_file_name("tern");
        fs::create_dir(&at).expect("tern's handover");
        let mut hands = hands.filed_under("tern");
        carries(&at, "s-one");
        look(&mut hands);
        assert_eq!(
            woke(),
            [Woke::Landed],
            "a done file landing in the handover the hands read ends the look"
        );
        assert_eq!(
            carried(&mut hands),
            ["s-one"],
            "so the carry reads it at once"
        );
    }
}

/// Cases of the watch kept above a handover not yet made, which
/// Linux alone gives.
#[cfg(target_os = "linux")]
mod above {
    use std::fs;
    use std::path::Path;
    use std::time::Duration;

    use super::{
        FIRST, Through, Woke, as_the_next_look_waits, carried, carries, carries_first, hands_at,
        look, woke,
    };

    /// Takes away the handover `at` of `hands` and the `above` folders
    /// next above it, each empty, and looks once: the watch laid on
    /// the handover as the hands were made ends with it, and the look
    /// that finds it ended is slept out.
    fn unmade(hands: &mut Through, at: &Path, above: usize) {
        for folder in at.ancestors().take(above + 1) {
            fs::remove_dir(folder).expect("a folder taken away");
        }
        look(hands);
        assert_eq!(
            woke(),
            [Woke::Slept],
            "a look whose handover went is ended by its own time"
        );
    }

    /// Holds `hands` to have slept out the look `session`'s handover
    /// was made in, by `why`, and to find its done file by the look
    /// after, which lays the watch as it begins.
    fn found_by_the_look_after(hands: &mut Through, session: &str, why: &str) {
        look(hands);
        assert_eq!(woke(), [Woke::Slept], "{why}");
        let slept = look(hands);
        assert_eq!(
            (slept, woke()),
            (Duration::ZERO, vec![Woke::Laid]),
            "the look after lays its watch on the handover, as it finds it made"
        );
        assert_eq!(
            carried(hands),
            [session],
            "and reads what landed there ahead of the watch"
        );
    }

    // A hypha never carried from a machine has no handover there: its
    // session makes the folder as it carries, moments ahead of its
    // done file, so both land between the same two looks. A watch
    // laid only at a look is laid after both, and the look they land
    // in sleeps its whole time first: two seconds, once a wait has
    // run three.
    #[test]
    fn a_handover_made_between_two_looks_ends_the_look_and_is_watched_from_then() {
        let (_dir, at, mut hands) = hands_at("QEST-20261218-ABOVE1");
        unmade(&mut hands, &at, 1);
        look(&mut hands);
        assert_eq!(
            woke(),
            [Woke::Slept],
            "no handover is made, so the look is ended by its own time"
        );
        carries_first(&at, "s-first");
        let slept = look(&mut hands);
        assert_eq!(
            woke(),
            [Woke::Laid],
            "the look the handover is made in is ended by the watch laid on it, not by \
             its own time"
        );
        assert!(
            slept <= 4 * FIRST,
            "and gives back no more than it was to sleep: {slept:?}"
        );
        assert_eq!(
            carried(&mut hands),
            ["s-first"],
            "so the done file that landed with the handover is read at once"
        );
        carries(&at, "s-second");
        look(&mut hands);
        assert_eq!(
            woke(),
            [Woke::Landed],
            "and the watch stands on the handover from then: what lands there ends a look"
        );
        assert_eq!(
            carried(&mut hands),
            ["s-first", "s-second"],
            "which finds the done file that ended it"
        );
    }

    // A hypha no session has yet written scratch for has no folder
    // of its own in the scratch either, and a session makes each
    // folder down to its handover in turn. One made on the way ends
    // no look, since nothing a carry waits for has landed, and the
    // watch goes down with them.
    #[test]
    fn a_handover_made_a_folder_at_a_time_is_followed_down_to() {
        let (_dir, at, mut hands) = hands_at("QEST-20261218-ABOVE2");
        unmade(&mut hands, &at, 2);
        for above in [2, 1] {
            let folder = at
                .ancestors()
                .nth(above)
                .expect("a folder above")
                .to_owned();
            as_the_next_look_waits(move || fs::create_dir(&folder).expect("a folder made"));
            look(&mut hands);
        }
        assert_eq!(
            woke(),
            [Woke::Slept; 2],
            "a folder made on the way to the handover ends no look"
        );
        carries_first(&at, "s-first");
        look(&mut hands);
        assert_eq!(
            woke(),
            [Woke::Laid],
            "and the look the handover itself is made in is ended by the watch laid on it"
        );
        assert_eq!(
            carried(&mut hands),
            ["s-first"],
            "so the done file that landed with it is read at once"
        );
    }

    // The scratch is the sessions' to write, so a folder on the way
    // to a handover may be a link one of them left, and what stands
    // above the scratch is none of a carry's to watch. So a watch
    // above a handover is laid on a folder itself, from the scratch
    // down, and a handover made anywhere else is found by the look
    // after it is made, which lays the watch on it.
    #[test]
    fn a_watch_above_a_handover_is_laid_on_folders_from_the_scratch_down_alone() {
        let (_dir, at, mut hands) = hands_at("QEST-20261218-ABOVE3");
        unmade(&mut hands, &at, 2);
        carries_first(&at, "s-first");
        look(&mut hands);
        assert_eq!(
            woke(),
            [Woke::Laid],
            "a handover made under a scratch that stands ends the look it is made in"
        );

        let (dir, at, mut hands) = hands_at("QEST-20261218-ABOVE4");
        unmade(&mut hands, &at, 1);
        let kept = dir.path().join("kept");
        fs::create_dir(&kept).expect("a folder elsewhere");
        let linked = at.parent().expect("the folder the handover is in");
        std::os::unix::fs::symlink(&kept, linked).expect("a link in its place");
        carries_first(&at, "s-linked");
        found_by_the_look_after(
            &mut hands,
            "s-linked",
            "a handover made through a link ends no look: no watch is laid on what a link \
             names",
        );

        let (_dir, at, mut hands) = hands_at("QEST-20261218-ABOVE5");
        unmade(&mut hands, &at, 3);
        carries_first(&at, "s-late");
        found_by_the_look_after(
            &mut hands,
            "s-late",
            "a handover made with its scratch ends no look: no watch is laid above the \
             scratch",
        );
    }
}

// The second council on the wait for done files (000002 of 8
// December 2026): nothing ran the hands' own wait, where its
// bounds and what it gives back to the carry's live. It found
// too that four hours of it could put a carry back's starts past
// the hour the machine that asked lets them in, by the link's
// `CARRIES_BACK_WITHIN`, read there and tied to it by this test
// alone; and that five minutes of it failed a carry whose done
// file an arrival would have waited ten for.
#[test]
fn the_wait_for_done_files_is_bounded_and_gives_back_what_it_slept() {
    let (within, most) = held_spans();
    assert_eq!(
        within,
        Duration::from_secs(10 * 60),
        "as long as an arrival waits for its done file"
    );
    assert!(
        most > within && PATIENCE + most < Duration::from_secs(60 * 60),
        "with the sessions' time to carry, inside the hour a carry back's starts \
         are let in: {most:?}"
    );
    let (_dir, _at, mut hands) = hands_at("QEST-20261208-HELD02");
    assert_eq!(held_of(&hands), None, "no wait until it first waits");
    let before = Instant::now();
    hold_afresh(&mut hands);
    let after = Instant::now();
    let (until, by) = held_of(&hands).expect("begun");
    assert!(
        until >= before + within && until <= after + within,
        "it lasts its span from when it began"
    );
    assert!(
        by >= before + most && by <= after + most,
        "and none begun afresh ends later than its most from the first"
    );
    let near = Instant::now() + Duration::from_secs(60);
    held_set(&mut hands, near, near);
    hold_afresh(&mut hands);
    assert_eq!(
        held_of(&hands),
        Some((near, near)),
        "one begun afresh near its most ends at it, and the most stays"
    );
    let carrys = hands.until;
    let slept = Instant::now();
    assert!(hold_wait(&mut hands), "a look within the wait");
    assert!(slept.elapsed() >= FIRST, "which waits a look");
    assert_eq!(
        hands.until,
        carrys + FIRST,
        "and gives the carry's own wait back what it slept"
    );
    let past = Instant::now();
    held_set(&mut hands, past, past);
    let carrys = hands.until;
    assert!(!hold_wait(&mut hands), "none once it has ended");
    assert_eq!(hands.until, carrys, "nor is a look slept");

    let (_dir, _at, hands) = hands_at("QEST-20261208-HELD03");
    let stopped = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let mut hands = hands.stopping(stopped);
    let carrys = hands.until;
    assert!(
        !hold_wait(&mut hands) && hands.until == carrys,
        "and none, slept for no look, once whoever carries has stopped"
    );
}

// A move's rehearsal read a push of thirty-two seconds as sixteen
// looks to the millisecond, and a wait that was over within moments
// still slept its two seconds: so a wait's looks begin close and
// come twice as far apart each time, and no farther than they stood.
#[test]
fn a_waits_looks_begin_close_and_come_twice_as_far_apart_up_to_the_steady_pace() {
    let (_dir, _at, mut hands) = hands_at("QEST-20261217-LOOKS1");
    let slept: Vec<Duration> = (0..7).map(|_| look(&mut hands)).collect();
    assert_eq!(
        slept,
        [50, 100, 200, 400, 800, 1600, 2000].map(Duration::from_millis),
        "each look twice as late as the last"
    );
    assert_eq!(
        slept.last(),
        Some(&LOOK_EVERY),
        "and none later than the steady pace"
    );
}

// What a carry waits for next is as likely to be so within moments
// as what it waited for first, however long that took.
#[test]
fn a_carry_that_goes_on_to_wait_for_something_else_looks_close_again() {
    let quest = "QEST-20261217-LOOKS2";
    let (_dir, _at, mut hands) = hands_at(quest);
    let lengthened = |hands: &mut Through| {
        assert_eq!(look(hands), FIRST, "the first look of a wait");
        assert_eq!(look(hands), 2 * FIRST, "and its second, twice as late");
    };
    lengthened(&mut hands);
    // No node answers these hands, so the share and the start each
    // fail: what is held to is that each was begun.
    hands.share(quest, "skiff").expect_err("no node to ask");
    lengthened(&mut hands);
    let one = Done {
        session: "s-first".to_owned(),
        started_before: None,
    };
    let start = arriving(quest, "tern", "skiff", &one, None);
    hands.start(start).expect_err("no node to ask");
    lengthened(&mut hands);
    hands.wait_afresh();
    lengthened(&mut hands);
    hands.wait_afresh();
    assert_eq!(
        look(&mut hands),
        4 * FIRST,
        "but no closer as the answer's wait begins afresh, which every move of its \
         quest does"
    );
}
