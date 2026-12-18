//! A wait told no time, as `mycelium share` asks one typed with no
//! `--within`: how long it goes on while files land, and when it
//! gives up. Each case moves the wait's clock by its own steps, so
//! no second that passes decides one.

use super::*;

/// Kestrel sharing the quest with four attachments more, and the six
/// files it holds of it, by key.
fn kestrel_with_six(dir: &std::path::Path) -> (Places, BTreeMap<String, State>) {
    let places = kestrel(dir);
    for name in ["a.md", "b.md", "c.md", "d.md"] {
        put(places.record(QUEST).join("attachments").join(name), name);
    }
    let here = holds_here(&places, QUEST, "kestrel").expect("read");
    assert_eq!(here.len(), 6, "the README, a carry and four attachments");
    (places, here)
}

/// Skiff says it holds the first `many` of `here`, by key.
fn lands(places: &Places, here: &BTreeMap<String, State>, many: usize) {
    let held = here.iter().take(many);
    says_skiff_holds(
        places,
        held.map(|(key, state)| (key.clone(), state.clone()))
            .collect(),
    );
}

/// A clock with a link to skiff that moves on `step` seconds at each
/// pause, doing `between` there.
fn stepping<F: FnMut(Duration)>(step: u64, between: F) -> Clock<F> {
    Clock {
        step: Duration::from_secs(step),
        ..doing(between)
    }
}

/// A wait for the quest to reach skiff that is told no time.
fn untold(places: &Places, watching: &mut impl Watching) -> Reached {
    reach(
        places,
        QUEST,
        ("kestrel", "skiff"),
        Bound::of(None),
        watching,
    )
    .expect("waited")
}

/// How long whoever waits on a share told no time gives it, counted
/// from before its offer, once its wait, begun `spent` seconds in,
/// has made `looks`: how many seconds into the wait each was, and how
/// many files it found lacked.
fn given(spent: u64, looks: &[(u64, usize)]) -> Duration {
    let share = Bound::of(None);
    let mut wait = share.left_after(Duration::from_secs(spent));
    for (at, lacked) in looks {
        wait.looked(*lacked, Duration::from_secs(*at));
    }
    let none = Duration::ZERO;
    share.left(none, none).unwrap_or_default()
}

// A hypha of 8,514 files crossing 58 a second was said behind at 120
// seconds holding 7,009, a file landing at every look: its wait was
// told no time, and gave up by the clock alone.
#[test]
fn a_wait_told_no_time_goes_on_past_two_minutes_while_a_file_lands_at_every_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, here) = kestrel_with_six(dir.path());
    says_skiff_holds(&places, BTreeMap::new());
    let mut watching = stepping(30, |at: Duration| {
        let many = usize::try_from(at.as_secs() / 30).expect("a few looks");
        lands(&places, &here, many);
    });

    let reached = untold(&places, &mut watching);

    assert!(
        reached.held,
        "held once the last file landed, though that was past 120 s: {reached:?}"
    );
    assert_eq!(
        (reached.holding, reached.files),
        (6, 6),
        "every file counted and held: {reached:?}"
    );
    assert!(
        (reached.waited - 180.0).abs() < f64::EPSILON,
        "at the look the sixth file landed by, 180 s in: {reached:?}"
    );
}

#[test]
fn a_wait_told_no_time_ends_behind_two_minutes_after_the_last_file_it_saw_land() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, here) = kestrel_with_six(dir.path());
    says_skiff_holds(&places, BTreeMap::new());
    // A file lands 40, 80 and 120 s in, and none after.
    let mut watching = stepping(10, |at: Duration| {
        assert!(at.as_secs() < 600, "the wait goes on with nothing landing");
        let many = usize::try_from(at.as_secs() / 40).expect("a few looks");
        lands(&places, &here, many.min(3));
    });

    let reached = untold(&places, &mut watching);

    assert_eq!(
        (reached.reason, reached.holding, reached.files),
        (Some(Reason::Behind), 3, 6),
        "behind, holding the three that landed: {reached:?}"
    );
    assert!(
        (reached.waited - 240.0).abs() < f64::EPSILON,
        "120 s after the third landed 120 s in, and no sooner: {reached:?}"
    );
    assert_eq!(
        reached.why.as_deref(),
        Some(
            "skiff holds 3 of QEST-20261115-5XF89V's 6 files at kestrel's versions after \
             240 s; it lacks record/attachments/c.md and 2 more"
        ),
        "said in the words a wait behind is always said in"
    );
}

// A wait counts the files this end held as it began, so one judged by
// how many skiff says it holds would go on for as long as a session
// here wrote files and skiff took them, a file it waits for never
// crossing. Nor does a file skiff held before and says again buy
// anything, as one does where its link began again: only a look that
// finds fewer lacked than any before it moves the bound.
#[test]
fn a_file_written_here_and_held_there_while_a_wait_told_no_time_goes_on_buys_it_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, here) = kestrel_with_six(dir.path());
    says_skiff_holds(&places, BTreeMap::new());
    // A file the wait counts lands 50 and 100 s in. From then a file
    // is written here at every look, and skiff says it holds it, with
    // one and two of those the wait counts by turns.
    let mut watching = stepping(10, |at: Duration| {
        let secs = at.as_secs();
        assert!(secs < 600, "the wait goes on for what skiff took since");
        if secs <= 100 {
            let many = usize::try_from(secs / 50).expect("a few looks");
            lands(&places, &here, many);
        } else {
            let written = format!("attachments/written-{secs}.md");
            put(places.record(QUEST).join(written), "written since\n");
            let mut held = holds_here(&places, QUEST, "kestrel").expect("read");
            let counted = if secs.is_multiple_of(20) { 2 } else { 1 };
            for key in here.keys().skip(counted) {
                held.remove(key);
            }
            says_skiff_holds(&places, held);
        }
    });

    let reached = untold(&places, &mut watching);

    assert_eq!(
        (reached.reason, reached.holding, reached.files),
        (Some(Reason::Behind), 2, 6),
        "behind, holding two of the six it counted as it began: {reached:?}"
    );
    assert!(
        (reached.waited - 220.0).abs() < f64::EPSILON,
        "120 s after the second of those landed 100 s in, whatever skiff took since: {reached:?}"
    );
}

// Whoever tells a wait how long it may take is answered by then:
// 120 seconds typed are kept whole, as any time told is.
#[test]
fn a_wait_told_two_minutes_ends_at_them_though_a_file_lands_at_every_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, here) = kestrel_with_six(dir.path());
    says_skiff_holds(&places, BTreeMap::new());
    let mut watching = stepping(30, |at: Duration| {
        let many = usize::try_from(at.as_secs() / 30).expect("a few looks");
        lands(&places, &here, many);
    });

    let told = Duration::from_secs(120);
    let reached = reach(&places, QUEST, ("kestrel", "skiff"), told, &mut watching).expect("waited");

    assert_eq!(
        (reached.reason, reached.holding, reached.files),
        (Some(Reason::Behind), 4, 6),
        "behind, holding the four that landed by then: {reached:?}"
    );
    assert!(
        (reached.waited - 120.0).abs() < f64::EPSILON,
        "at the 120 s it was told, a file landing at each look or not: {reached:?}"
    );
}

// A share answers whoever asked it a little past its bound whatever
// holds its wait up, so that bound has to move out as the wait's does.
#[test]
fn whoever_waits_on_a_share_told_no_time_gives_it_two_minutes_past_the_last_file_held() {
    assert_eq!(
        given(20, &[(0, 6), (50, 5), (100, 5), (130, 4), (170, 4)]),
        Duration::from_secs(20 + 130 + 120),
        "120 s past the look 130 s into a wait begun 20 s in, the last to find fewer lacked"
    );
    assert_eq!(
        given(20, &[(0, 6), (60, 6), (90, 7)]),
        WITHIN,
        "and the 120 s it began with where no look found fewer"
    );
}

// Whoever waits on a share's wait reads its bound again each time
// it runs out, since a look may have moved it while they waited:
// read once, a share whose files went on landing would be said to
// have never ended at two minutes, its wait going on behind it.
#[test]
fn whoever_waits_on_a_wait_hears_it_past_a_bound_its_looks_moved_while_they_waited() {
    let share = Bound::of(None);
    let mut wait = share.left_after(Duration::ZERO);
    // A second short of the two minutes the share began with, on a
    // clock that only what is waited out below moves.
    let second = Duration::from_secs(1);
    let spent = std::cell::Cell::new(WITHIN.saturating_sub(second));
    let mut given = Vec::new();
    let waited = |left| {
        given.push(left);
        if given.len() > 1 {
            return Ok("held");
        }
        // The wait's looks find fewer lacked while whoever waits is
        // in the second the share's first bound had left, which
        // runs out with nothing said.
        wait.looked(2, spent.get());
        wait.looked(1, spent.get());
        spent.set(spent.get().saturating_add(left));
        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
    };
    let heard = share.heard_by(waited, || spent.get(), Duration::ZERO);
    assert_eq!(
        heard,
        Ok("held"),
        "what the wait said past the bound the share began with is heard"
    );
    assert_eq!(
        given,
        [second, WITHIN.saturating_sub(second)],
        "the second its first bound had left, and what the looks left of the one they moved it to"
    );
}

// A wait told how long is given that and what whoever waits adds
// past it, whole, and nothing more where nothing is said.
#[test]
fn whoever_waits_on_a_wait_told_how_long_gives_up_once_that_and_what_is_past_it_are_gone() {
    let bound = Bound::told(Duration::from_millis(40));
    let (_tell, told) = std::sync::mpsc::channel::<()>();
    let began = Instant::now();
    let heard = bound.heard(&told, began, Duration::from_millis(40));
    assert_eq!(
        heard,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout),
        "the control: nothing was said"
    );
    assert!(
        began.elapsed() >= Duration::from_millis(80),
        "it gave up {:?} in, short of the bound and what is past it",
        began.elapsed()
    );
}
