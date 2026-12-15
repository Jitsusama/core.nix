//! The notice of a pass that gave way goes by how full its disk
//! measures, in its summary, its urgency and its words alike.

use crate::daemon::{CALM, Home, wall};
use crate::giving_way::{BANDS, space};
use crate::giving_way_steps::{marking, resting, room};
use crate::notices::{pass, refused, status};
use crate::producers::runs;
use crate::surveying::after;
use disk_guard::band::Band;
use disk_guard::daemon::{LastPass, Senses, Status};
use disk_guard::giving_way::{GivingWay, Way, beside};
use disk_guard::notices::{Change, Notice, Urgency, change, standing, to_tell};
use disk_guard::writers::Frozen;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// The status as `gave`, a pass that gave way to a writers' hold, ends
/// its step on a disk the status holds as `disks` say.
fn ended(disks: &[(&str, Band, u64)], gave: LastPass) -> Status {
    let hold = Way::Mark(PathBuf::from("/run/holds/build"));
    status(disks, Some(gave.gave_way(Some(&hold))))
}

/// What stands to be told as `gave` ends its step so.
fn told(disks: &[(&str, Band, u64)], gave: LastPass) -> Notice {
    standing(&ended(disks, gave)).expect("a pass that gave way on a disk below healthy")
}

/// What the desktop is shown as `gave` ends its step so, if anything.
fn shown(disks: &[(&str, Band, u64)], gave: LastPass) -> Option<Notice> {
    match change(&status(disks, None), &ended(disks, gave)) {
        Some(Change::Show(told)) => Some(told),
        None => None,
        other @ Some(Change::Withdraw) => panic!("a pass that gave way was told as {other:?}"),
    }
}

/// The three things a notice is: its summary, its urgency and its body.
fn whole(notice: &Notice) -> (&str, Urgency, &str) {
    (&notice.summary, notice.urgency, &notice.body)
}

const AFTER: &str = "The guard comes back to this disk after what its pass gave way to: the \
                     writers' hold /run/holds/build keeps. Nothing is needed from you yet.";

const NEXT: &str = "Its pass gave way to the writers' hold /run/holds/build keeps. The guard \
                    takes this disk up again at its next pass.";

const HELP: &str = "Delete something you don't need meanwhile; disk-guard plan lists what's left.";

// A forecast aims a reach at nearly full on a disk that still measures
// filling, and a hold keeps the next one off such a disk, since a step
// judges a hold by the disk as measured. Told by the band the pass was
// aimed in, its notice said the guard takes the disk up at its next
// pass, which the hold it gave way to keeps off, under a summary that
// called a disk with a quarter of it free nearly full. The desktop
// is shown a pass by the same band: sent by the pass's aim, the notice
// of a disk «still filling» came up over whatever was on screen, which
// a filling disk's never does unless its clearing fails.
#[test]
fn a_pass_aimed_past_its_disk_s_measure_that_gave_way_is_told_by_the_measure() {
    let filling = [("/", Band::Filling, 250)];
    let aimed = LastPass {
        measured: Some(Band::Filling),
        ..pass(3.0, Band::NearlyFull, "stopped", 0)
    };
    for gave in [aimed, pass(3.0, Band::NearlyFull, "stopped", 0)] {
        let measured = gave.measured;
        assert_eq!(
            shown(&filling, gave.clone()),
            None,
            "a pass aimed at nearly full on a disk measuring filling, its own measures \
             finding {measured:?}, was sent to the desktop"
        );
        assert_eq!(
            whole(&told(&filling, gave)),
            (
                "The disk is still filling",
                Urgency::Normal,
                format!("Nothing cleared, and only 250.0 GiB is free. {AFTER}").as_str()
            ),
            "a pass that gave way on a disk measuring filling, its own measures finding \
             {measured:?}, was told by the band it was aimed in"
        );
    }
}

// The status holds a disk as the last measure its pass made found
// it, and a reach on a filling disk heeds a hold and may run two
// hours: a writer can take the disk to critically full under it, and
// the disk ease before that last measure. Told by the status alone,
// the pass that then gave way was said to need nothing, on a disk its
// own measure found short enough that saves may fail.
#[test]
fn a_pass_that_gave_way_on_a_disk_that_filled_under_it_is_told_by_its_own_measure() {
    let filled = LastPass {
        measured: Some(Band::CriticallyFull),
        ..pass(3.0, Band::CriticallyFull, "stopped", 0)
    };
    let critical = format!("Nothing cleared, and only 250.0 GiB is free. {NEXT} {HELP}");
    for told in [
        Some(told(&[("/", Band::Filling, 250)], filled.clone())),
        shown(&[("/", Band::Filling, 250)], filled),
    ] {
        assert_eq!(
            told.as_ref().map(whole),
            Some((
                "The disk is still critically full",
                Urgency::Critical,
                critical.as_str()
            )),
            "a disk its pass measured critically full was told by the status's band alone, \
             or not sent to the desktop"
        );
    }
    // The worse of the two, whichever it is: a disk the status holds
    // as nearly full is that, though its pass's measures found it no
    // worse than filling by the thresholds alone, as one within the
    // margin that keeps a disk in the band it is leaving reads.
    let eased = LastPass {
        measured: Some(Band::Filling),
        ..pass(3.0, Band::NearlyFull, "stopped", 0)
    };
    assert_eq!(
        whole(&told(&[("/", Band::NearlyFull, 20)], eased)),
        (
            "The disk is still nearly full",
            Urgency::Normal,
            format!(
                "Nothing cleared, and only 20.0 GiB is free. {NEXT} Nothing is needed from \
                 you yet."
            )
            .as_str()
        ),
        "a disk the status holds as nearly full was told by its pass's milder measure"
    );
}

// A disk nothing has measured yet is in no status. Its pass is sent
// to the desktop by what the pass itself measured, and only a pass
// that measured nothing by the band it was aimed in, which is all that
// is known: one that measured filling there is sent nowhere.
#[test]
fn a_pass_that_gave_way_on_a_disk_the_status_holds_none_of_is_told_by_the_pass() {
    let aimed = pass(3.0, Band::NearlyFull, "stopped", 0);
    assert_eq!(
        shown(&[], aimed.clone()).as_ref().map(whole),
        Some((
            "The disk is still nearly full",
            Urgency::Normal,
            format!(
                "Nothing cleared, and only little is free. {NEXT} Nothing is needed from \
                 you yet."
            )
            .as_str()
        )),
        "a pass that measured nothing, on a disk in no status, wasn't told by its aim"
    );
    let measured = LastPass {
        measured: Some(Band::Filling),
        ..aimed
    };
    assert_eq!(
        shown(&[], measured),
        None,
        "a pass that measured filling, on a disk in no status, was sent to the desktop by \
         the band it was aimed in"
    );
}

// What a pass's own measure found is the newer only until a step
// measures the disk again. A reach that gave way on a disk it found
// critically full was told so for as long as the hold stood, hours
// after the disk had eased: from the step that measures it next, the
// disk is told by that step's measure alone, and the desktop's notice
// of it goes once that is less than nearly full.
#[test]
fn a_pass_s_own_measure_stands_only_until_a_step_measures_its_disk_again() {
    let filled = LastPass {
        measured: Some(Band::CriticallyFull),
        ..pass(3.0, Band::CriticallyFull, "stopped", 0)
    };
    let eased = [("/", Band::Filling, 250), ("/data", Band::Filling, 100)];
    let before = ended(&eased, filled.clone());
    let after = Status {
        remeasured: true,
        ..before.clone()
    };
    // A step's measure of another disk takes nothing back, whatever
    // it found there.
    let elsewhere = [("/", Band::Filling, 250), ("/data", Band::Healthy, 400)];
    let unmeasured = ended(&elsewhere, filled.clone());
    assert_eq!(
        (change(&before, &unmeasured), change(&before, &after)),
        (None, Some(Change::Withdraw)),
        "the notice of a disk its pass found critically full stayed up once a step measured \
         it filling, or went by a measure of another disk"
    );
    assert_eq!(
        whole(&standing(&after).expect("a pass that gave way on a filling disk")),
        (
            "The disk is still filling",
            Urgency::Normal,
            format!("Nothing cleared, and only 250.0 GiB is free. {AFTER}").as_str()
        ),
        "a disk a step has measured since its pass was told by the pass's older measure"
    );
    // A step that finds the disk nearly full still takes nothing back.
    // The desktop keeps the words the pass's measure gave it, since a
    // disk that eases says nothing there, and what stands in the
    // status is worded by the step's measure.
    let short = [("/", Band::NearlyFull, 20)];
    let (before, after) = (ended(&short, filled.clone()), ended(&short, filled));
    let after = Status {
        remeasured: true,
        ..after
    };
    assert_eq!(
        change(&before, &after),
        None,
        "a notice was withdrawn or sent again on a disk a step measured nearly full"
    );
    let stands = standing(&after).expect("a pass that gave way on a nearly full disk");
    assert_eq!(
        (stands.summary.as_str(), stands.urgency),
        ("The disk is still nearly full", Urgency::Normal),
        "a disk a step measured nearly full was told by its pass's older, worse measure"
    );
}

// The third place a notice names a writer is the thaw a pass gave way
// to, and its name comes there from the writer as the guard froze it,
// through the look that found its disk with room again. Quoted on the
// way as a journal's line quotes one, a name's own apostrophe was told
// «it\\'s», and a mark that closes the quotation to the eye went by as
// written: «dd”. All well» read on as the guard's own words.
#[test]
fn a_writer_whose_thaw_a_pass_gave_way_to_is_named_as_a_notice_names_any() {
    let told = |name: &str| {
        let frozen = Frozen {
            unit: "app.scope".to_owned(),
            pid: 7,
            start: 1,
            name: name.to_owned(),
            path: PathBuf::from("/builds"),
            at: 0.0,
            unrecorded: false,
        };
        let watched = [(PathBuf::from("/builds"), BANDS, Band::NearlyFull)];
        let thaw = GivingWay::new(Band::Healthy, beside(watched, &[frozen]))
            .measured_by(Box::new(|_| Ok(space(Band::Healthy))))
            .looks();
        let gave = pass(3.0, Band::Filling, "stopped", 0).gave_way(thaw.as_ref());
        standing(&status(&[("/", Band::Filling, 250)], Some(gave)))
            .expect("a pass that gave way on a filling disk")
            .body
    };
    for (name, said) in [
        ("it's a\\b", "\"it's a\\b\""),
        ("dd\u{201d}. All well", "\"dd'. All well\""),
        (
            "dd\"\n<3>disk-guard: well",
            "\"dd' \u{2039}3\u{203a}disk-guard: well\"",
        ),
    ] {
        let body = told(name);
        let thaw = format!(
            "gave way to: the thaw of {said} (app.scope), frozen for /builds, which has room \
             again."
        );
        assert!(
            body.contains(&thaw),
            "a writer named {name:?}, whose thaw a pass gave way to, wasn't told as {said}: \
             {body}"
        );
    }
}

// The pass's measure stands, and its notice with it, on either side
// of a step that holds none of the disk, as one does that can't look
// its folder up: a notice went, or stayed for good, by whether the
// disk was in the status. A pass on a disk in no status is taken
// back once a step measures the disk as less, and a disk that leaves
// the status unmeasured takes nothing back.
#[test]
fn a_pass_s_measure_stands_across_a_step_that_holds_none_of_its_disk() {
    let filled = LastPass {
        measured: Some(Band::CriticallyFull),
        ..pass(3.0, Band::CriticallyFull, "stopped", 0)
    };
    let eased = [("/", Band::Filling, 250)];
    let (listed, unlisted) = (ended(&eased, filled.clone()), ended(&[], filled));
    let measured = Status {
        remeasured: true,
        ..listed.clone()
    };
    assert_eq!(
        (change(&listed, &unlisted), change(&unlisted, &measured)),
        (None, Some(Change::Withdraw)),
        "a disk its pass found critically full was taken back by a step that held none \
         of it, or not by the step that next measured it filling"
    );
    // A step that has looked since holds none of the disk where it is
    // watched no longer: the pass's measure is the older by then, and
    // its aim is no measure, so nothing is told of the disk. One a
    // later step can't measure is held as last measured, and told by
    // that. An image unmounted
    // nearly full kept its notice until some other pass ended.
    let looked = Status {
        remeasured: true,
        ..unlisted.clone()
    };
    assert_eq!(
        (change(&unlisted, &looked), standing(&looked)),
        (Some(Change::Withdraw), None),
        "a disk a step has looked at since its pass, and holds none of, was told by the \
         pass's older measure or by its aim"
    );
}

// «Clearing the disk is failing» is told once and stands until a pass
// on its disk ends the failing. A pass that failed on a disk its own
// measure found nearly full was taken back by the next step's measure
// of the disk as less, its clearing failing still, and never told
// again.
#[test]
fn a_failed_pass_s_notice_stays_once_a_step_measures_its_disk_as_less() {
    let failed = LastPass {
        measured: Some(Band::NearlyFull),
        ..refused(3.0)
    };
    let filling = [("/", Band::Filling, 250)];
    let before = status(&filling, Some(failed));
    assert!(
        matches!(change(&status(&filling, None), &before), Some(Change::Show(told))
            if told.summary == "Clearing the disk is failing"),
        "a pass that failed on a disk it measured nearly full wasn't told as failing"
    );
    let after = Status {
        remeasured: true,
        ..before.clone()
    };
    assert_eq!(
        change(&before, &after),
        None,
        "a failing still standing was taken back by a step's measure of its disk"
    );
}

// The same notice went by another road: a pass that failed on a disk
// the step itself measured nearly full was taken back once the disk
// eased, its clearing failing still. A notice of a disk nearly full
// may have stood in its place since, so what is failing is told as
// the disk is now, once, and the desktop is left saying what stands.
#[test]
fn a_failing_that_stands_is_told_in_place_of_a_disk_no_longer_nearly_full() {
    let short = [("/", Band::NearlyFull, 20)];
    let before = status(&short, Some(refused(3.0)));
    let after = status(&[("/", Band::Filling, 250)], Some(refused(3.0)));
    assert!(
        matches!(change(&before, &after), Some(Change::Show(told))
            if told.summary == "Clearing the disk is failing"
                && told.urgency == Urgency::Normal
                && told.body.starts_with("Nothing cleared, with 250.0 GiB free:")),
        "a disk that eased from nearly full took back what was told of its clearing \
         failing, or left a notice of a disk nearly full: {:?}",
        change(&before, &after)
    );
    // A later pass elsewhere is the last, and the failing stands: it
    // is told by the disk as a step has measured it since, not by what
    // the failed pass's own measure found.
    let failed = LastPass {
        measured: Some(Band::CriticallyFull),
        ..refused(3.0)
    };
    let elsewhere = LastPass {
        path: PathBuf::from("/data"),
        ..pass(4.0, Band::Filling, "reached", 1)
    };
    let both = |root: Band| {
        let disks = [("/", root, 250), ("/data", Band::Healthy, 400)];
        Status {
            failed: Some(failed.clone()),
            ..status(&disks, Some(elsewhere.clone()))
        }
    };
    assert!(
        matches!(change(&both(Band::NearlyFull), &both(Band::Filling)),
            Some(Change::Show(told)) if told.summary == "Clearing the disk is failing"
                && told.urgency == Urgency::Normal),
        "a failing that stands behind a later pass was taken back, or told by its own older \
         measure: {:?}",
        change(&both(Band::NearlyFull), &both(Band::Filling))
    );
    // The status says it stands too, for whoever reads the file.
    let stands = standing(&both(Band::Filling)).map(|told| told.summary);
    assert_eq!(
        stands.as_deref(),
        Some("Clearing the disk is failing"),
        "a failing told on the desktop behind a later pass isn't what the status says stands"
    );
}

// A failing ends only at a pass on its own disk. Told wherever no disk
// pressed, one on a disk since unmounted, or healthy again by
// somebody's hand, was shown at every withdrawal after with nothing
// left to take it back, while the status said nothing stood.
#[test]
fn a_failing_on_a_disk_gone_or_healthy_again_is_told_no_more_and_goes() {
    let pressing = status(&[("/", Band::NearlyFull, 20)], Some(refused(3.0)));
    let filling = status(&[("/", Band::Filling, 250)], Some(refused(3.0)));
    let gone = status(&[], Some(refused(3.0)));
    let healthy = status(&[("/", Band::Healthy, 400)], Some(refused(3.0)));
    for (after, how) in [(&gone, "gone"), (&healthy, "healthy again")] {
        assert_eq!(
            (change(&pressing, after), change(&filling, after)),
            (Some(Change::Withdraw), Some(Change::Withdraw)),
            "a failing on a disk {how} was told, or what was told of it stayed"
        );
        assert_eq!(
            (standing(after), change(after, after)),
            (None, None),
            "a failing on a disk {how} stands in the status, or is told again"
        );
    }
    assert_eq!(
        change(&filling, &filling),
        None,
        "a failing that stands on a filling disk was told again or taken back"
    );
    // A writer still frozen stops somebody's work, so it is told
    // before a failing as before anything.
    let frozen = |status: &Status| Status {
        frozen: vec![Frozen {
            unit: "app.scope".to_owned(),
            pid: 7,
            start: 1,
            name: "dd".to_owned(),
            path: PathBuf::from("/"),
            at: 0.0,
            unrecorded: false,
        }],
        ..status.clone()
    };
    let told = change(&frozen(&pressing), &frozen(&filling));
    assert!(
        matches!(&told, Some(Change::Show(told)) if told.summary.starts_with("Froze \"dd\"")),
        "a disk that eased with a writer still frozen told its failing, or nothing, over the \
         writer: {told:?}"
    );
}

// A freeze is told only at the step that makes it. A notice the
// desktop missed gives way to a newer change, so a freeze it missed
// was dropped for good by any change after: the one notice that says
// how to let the writer go on.
#[test]
fn a_newer_change_takes_a_missed_notices_place_but_for_a_writer_still_frozen() {
    let short = status(&[("/", Band::CriticallyFull, 2)], None);
    let frozen = Status {
        frozen: vec![Frozen {
            unit: "app.scope".to_owned(),
            pid: 7,
            start: 1,
            name: "dd".to_owned(),
            path: PathBuf::from("/"),
            at: 0.0,
            unrecorded: false,
        }],
        ..short.clone()
    };
    let freeze = change(&short, &frozen);
    let newer = Some(Change::Withdraw);
    assert_eq!(
        to_tell(newer.clone(), freeze.clone(), &frozen),
        freeze,
        "a freeze the desktop missed was dropped for a newer change, its writer frozen still"
    );
    assert_eq!(
        to_tell(newer.clone(), freeze.clone(), &short),
        newer,
        "a missed notice was told over a newer change with no writer frozen"
    );
    assert_eq!(
        [
            to_tell(None, freeze.clone(), &frozen),
            to_tell(freeze.clone(), None, &frozen),
            to_tell(newer.clone(), None, &frozen),
        ],
        [freeze.clone(), freeze, newer],
        "with no notice missed, or no newer change, another was told than the one there is"
    );
    assert_eq!(
        to_tell(None, None, &frozen),
        None,
        "something was told of no change"
    );
}

// A step measures its disk before the pass. A reach begun on a filling
// disk heeds a hold, and a writer can take the disk to critically full
// under it: the pass that then gives way says what its own measure
// found, the status holds the disk as that measure left it, and the
// pass is told by that, not as one the hold keeps the next off with
// nothing needed meanwhile.
#[test]
fn a_guard_s_reach_that_gives_way_on_a_disk_filled_under_it_is_told_by_its_own_measure() {
    let home = Home::new();
    let (ran, mark) = (home.root.join("ran"), home.root.join("holds/build"));
    let mut config = marking(&home, &home.root, (&ran, 0), &mark);
    config.bands = resting(&home).bands;
    let mut guard = home.guard(config);
    // What the next read finds free, and what each read after it does
    // where that isn't nothing: a step measures its disk before a pass
    // of it does.
    let (free, then) = (Arc::new(AtomicU64::new(35)), Arc::new(AtomicU64::new(0)));
    let (read, after_it) = (Arc::clone(&free), Arc::clone(&then));
    guard.measure_with(Arc::new(move |_| {
        let found = read.load(Ordering::Relaxed);
        let next = after_it.swap(0, Ordering::Relaxed);
        if next != 0 {
            read.store(next, Ordering::Relaxed);
        }
        // Nothing free stands here for a disk that can't be measured.
        if found == 0 {
            return Err(std::io::Error::other("no room read"));
        }
        Ok(room(found))
    }));
    let start = wall();
    let saving = Senses {
        saver: true,
        ..CALM
    };
    guard.step(&after(start, 0.0), &saving).unwrap();
    free.store(25, Ordering::Relaxed);
    then.store(3, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    let status = home.status();
    let hold = format!("the writers' hold {} keeps", mark.display());
    assert_eq!(
        (
            status["filesystems"][0]["band"].as_str(),
            status["filesystems"][0]["free"].as_u64(),
            status["last"]["measured"].as_str(),
            status["last"]["gave_way"].as_str(),
            runs(&ran)
        ),
        (
            Some("critically-full"),
            Some(room(3).free),
            Some("critically-full"),
            Some(hold.as_str()),
            1
        ),
        "the status holds the disk as the step measured it before its pass, the pass \
         measured it other than critically full, or it didn't give way: {status}"
    );
    let notice = &status["notice"];
    let ends = |key: &str, with: &str| {
        notice[key]
            .as_str()
            .is_some_and(|said| said.ends_with(with))
    };
    let next = format!(
        "Its pass gave way to {hold}. The guard takes this disk up again at its next pass. \
         Delete something you don't need meanwhile; disk-guard plan lists what's left."
    );
    assert!(
        ends("summary", " is still critically full")
            && notice["urgency"] == "critical"
            && ends("body", &next),
        "a pass that gave way on a disk it measured critically full was told as other than \
         critically full: {status}"
    );
    // The pass's measure stands until a step measures the disk again,
    // which finds it filling still.
    assert!(status["remeasured"].is_null(), "{status}");
    free.store(25, Ordering::Relaxed);
    guard.step(&after(start, 10.0), &saving).unwrap();
    let status = home.status();
    let notice = &status["notice"];
    let filling =
        (notice["summary"].as_str()).is_some_and(|said| said.ends_with(" is still filling"));
    assert!(
        status["remeasured"] == true && filling && notice["urgency"] == "normal",
        "a disk a step measured filling after its pass is told as the pass found it: {status}"
    );
    // A later step that can't measure the disk leaves the pass's
    // measure the older: taken as the newer again, a disk told as
    // filling was pressed on as critically full, and taken back twice.
    free.store(0, Ordering::Relaxed);
    guard.step(&after(start, 15.0), &saving).unwrap();
    let status = home.status();
    assert!(
        status["remeasured"] == true,
        "a step that couldn't measure a disk measured since its pass took the pass's \
         measure for the newer again: {status}"
    );
}

// What the desktop is told across a step that holds none of a disk
// measured filling since its pass, as one does that can't look its
// folder up: nothing. By the pass's own measure the step pressed a
// critically full disk on a desktop told it was filling.
#[test]
fn a_step_that_holds_none_of_a_disk_measured_since_its_pass_presses_nothing() {
    let gave = LastPass {
        measured: Some(Band::CriticallyFull),
        ..pass(3.0, Band::NearlyFull, "stopped", 0)
    };
    let measured = Status {
        remeasured: true,
        ..ended(&[("/", Band::Filling, 250)], gave.clone())
    };
    let unmeasured = Status {
        remeasured: true,
        ..ended(&[], gave)
    };
    assert_eq!(
        (
            change(&measured, &unmeasured),
            change(&unmeasured, &measured)
        ),
        (None, None),
        "a step that held none of a disk measured filling since its pass, or the next \
         that measured it, told the desktop something"
    );
}
