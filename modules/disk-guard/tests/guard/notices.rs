use disk_guard::band::Band;
use disk_guard::daemon::{FilesystemStatus, LastPass, Passing, Status, Writing};
use disk_guard::giving_way::Way;
use disk_guard::notices::{Change, Notice, Urgency, change, standing};
use disk_guard::pass::Failing;
use std::path::PathBuf;

const GIB: u64 = 1 << 30;

pub(crate) fn status(bands: &[(&str, Band, u64)], last: Option<LastPass>) -> Status {
    Status {
        filesystems: bands
            .iter()
            .map(|&(path, band, free)| FilesystemStatus {
                waiting: false,
                held: false,
                path: PathBuf::from(path),
                band,
                free: free * GIB,
                total: 1000 * GIB,
                size: 1000 * GIB,
                used: (1000 - free) * GIB,
                forecast: None,
                fill_per_hour: None,
                full_at: None,
                nix_floor: None,
                floor_at: None,
                says: String::new(),
                exhausted: false,
            })
            .collect(),
        failed: last.clone().filter(|last| last.failing.is_some()),
        last,
        ..crate::daemon::blank(0.0)
    }
}

pub(crate) fn pass(at: f64, band: Band, end: &str, freed: u64) -> LastPass {
    LastPass {
        at,
        path: PathBuf::from("/"),
        band,
        end: end.to_owned(),
        freed: freed * GIB,
        unmeasured: 0,
        failing: None,
        gave_way: None,
        way: None,
    }
}

/// `status` while an earlier pass's failing still stands, as the guard
/// keeps it through passes that don't clear it.
fn still(mut status: Status, failed: &LastPass) -> Status {
    status.failed = Some(failed.clone());
    status
}

/// A pass whose six deletes all failed, freeing nothing.
fn refused(at: f64) -> LastPass {
    LastPass {
        failing: Some(Failing {
            tried: 6,
            failed: 6,
            timed_out: false,
            last: "error: unable to download 'https://cache.example/x.narinfo'".to_owned(),
        }),
        ..pass(at, Band::Filling, "exhausted", 0)
    }
}

// On 11 November a laptop's system guard spent 90 minutes with every
// delete refused, telling only that nothing was left to clear; a filling
// disk is otherwise never a desktop notice.
#[test]
fn a_filling_disk_whose_clearing_fails_is_told_once_with_why() {
    let spent = status(
        &[("/", Band::Filling, 140)],
        Some(pass(1.0, Band::Filling, "exhausted", 0)),
    );
    let failing = status(&[("/", Band::Filling, 140)], Some(refused(2.0)));
    let notice = shown(change(&spent, &failing));
    assert_eq!(notice.summary, "Clearing the disk is failing");
    assert_eq!(
        notice.body,
        "Nothing cleared, with 140.0 GiB free: 6 of the 6 things the guard tried failed. The \
         last said: error: unable to download 'https://cache.example/x.narinfo'. disk-guard \
         journal says more."
    );
    assert_eq!(notice.urgency, Urgency::Normal);
    assert_eq!(
        standing(&failing),
        Some(notice),
        "and it stands for the status file"
    );
    let again = status(&[("/", Band::Filling, 139)], Some(refused(3.0)));
    assert_eq!(
        change(&failing, &again),
        None,
        "told once while it goes on failing"
    );
}

// On 16 November a pass at 21:36 told Joel clearing was failing, and he
// read it at 21:44 though the passes at 21:36 and 21:38 had freed 33 GiB:
// a notice says how the guard stands now, so the next pass that works
// takes it away.
#[test]
fn a_pass_that_works_after_failing_takes_the_failing_notice_away() {
    let failing = status(&[("/", Band::Filling, 140)], Some(refused(2.0)));
    let cleared = status(
        &[("/", Band::Filling, 173)],
        Some(pass(3.0, Band::Filling, "reached", 33)),
    );
    assert_eq!(change(&failing, &cleared), Some(Change::Withdraw));
    assert_eq!(standing(&cleared), None, "and nothing stands");
    let calm = status(
        &[("/", Band::Filling, 174)],
        Some(pass(4.0, Band::Filling, "exhausted", 1)),
    );
    assert_eq!(change(&cleared, &calm), None, "taken away once");
}

// The notice says the failing disk is failing, so only that disk's pass
// can say it isn't: one on another disk, or one on it that freed nothing,
// leaves it standing, and the pass that clears it later still takes it
// away; with a writer frozen, or another disk nearly full, that notice
// goes back in the failing one's place rather than nothing.
#[test]
fn only_a_pass_that_frees_room_on_the_failing_disk_takes_its_notice_away() {
    let refusal = refused(2.0);
    let failing = status(&[("/", Band::Filling, 140)], Some(refusal.clone()));
    let elsewhere = still(
        status(
            &[("/", Band::Filling, 140)],
            Some(LastPass {
                path: PathBuf::from("/var/cache/builds"),
                ..pass(3.0, Band::Filling, "reached", 33)
            }),
        ),
        &refusal,
    );
    assert_eq!(change(&failing, &elsewhere), None, "a pass on another disk");
    let fruitless = still(
        status(
            &[("/", Band::Filling, 140)],
            Some(pass(3.0, Band::Filling, "exhausted", 0)),
        ),
        &refusal,
    );
    assert_eq!(
        change(&failing, &fruitless),
        None,
        "a pass that freed nothing"
    );
    let freed = status(
        &[("/", Band::Filling, 173)],
        Some(pass(4.0, Band::Filling, "reached", 33)),
    );
    assert_eq!(
        change(&elsewhere, &freed),
        Some(Change::Withdraw),
        "a freeing pass after one on another disk"
    );
    let roomy = status(
        &[("/", Band::Healthy, 300)],
        Some(pass(4.0, Band::Healthy, "reached", 0)),
    );
    assert_eq!(
        change(&fruitless, &roomy),
        Some(Change::Withdraw),
        "a pass finding the disk no longer filling, after one that freed nothing"
    );
    let other_full = status(
        &[("/", Band::Filling, 173), ("/home", Band::NearlyFull, 20)],
        Some(pass(4.0, Band::Filling, "reached", 33)),
    );
    assert!(
        matches!(change(&elsewhere, &other_full), Some(Change::Show(_))),
        "another disk nearly full is told in its place"
    );
    let mut frozen = status(
        &[("/", Band::Filling, 173)],
        Some(pass(3.0, Band::Filling, "reached", 33)),
    );
    let mut was_frozen = failing.clone();
    let writer = disk_guard::writers::Frozen {
        unit: "disk-guard-freeze-700.scope".to_owned(),
        pid: 700,
        start: 500,
        name: "dd".to_owned(),
        path: PathBuf::from("/"),
        at: 1.0,
    };
    was_frozen.frozen.push(writer.clone());
    frozen.frozen.push(writer);
    assert_eq!(
        shown(change(&was_frozen, &frozen)).summary,
        "Froze \"dd\", which was filling the disk",
        "the frozen writer's notice goes back in its place"
    );
}

pub(crate) fn shown(change: Option<Change>) -> Notice {
    match change {
        Some(Change::Show(notice)) => notice,
        other => panic!("expected a notice, got {other:?}"),
    }
}

#[test]
fn a_writer_frozen_is_told_at_once_with_how_to_let_it_go_on() {
    let short = status(
        &[("/", Band::CriticallyFull, 2)],
        Some(pass(1.0, Band::CriticallyFull, "exhausted", 0)),
    );
    let mut frozen = short.clone();
    frozen.frozen.push(disk_guard::writers::Frozen {
        unit: "disk-guard-freeze-700.scope".to_owned(),
        pid: 700,
        start: 500,
        name: "dd".to_owned(),
        path: PathBuf::from("/"),
        at: 2.0,
    });
    let notice = shown(change(&short, &frozen));
    assert_eq!(notice.summary, "Froze \"dd\", which was filling the disk");
    assert_eq!(
        notice.body,
        "The disk had 2.0 GiB free and nothing else was safe to clear. \"dd\" carries on by \
         itself once there's room, or now if you run disk-guard thaw."
    );
    assert_eq!(notice.urgency, Urgency::Critical);
    assert_eq!(change(&frozen, &frozen), None, "told once");
    assert_eq!(
        standing(&frozen),
        Some(notice),
        "and it stands while frozen"
    );
}

#[test]
fn what_stands_now_is_kept_for_whoever_reads_the_status_file() {
    let calm = status(&[("/", Band::Healthy, 400)], None);
    assert_eq!(standing(&calm), None, "a healthy disk has nothing to say");
    let pressed = status(&[("/", Band::Filling, 140)], None);
    assert_eq!(
        standing(&pressed),
        None,
        "filling before a pass, nothing yet"
    );
    let spent = status(
        &[("/", Band::Filling, 140)],
        Some(pass(1.0, Band::Filling, "exhausted", 0)),
    );
    let notice = standing(&spent).unwrap();
    assert_eq!(
        notice.summary,
        "The disk is filling, with nothing left to clear"
    );
    assert_eq!(
        notice.body,
        "Nothing cleared, and only 140.0 GiB is free and nothing else is safe to clear. \
         Delete something you don't need; disk-guard plan lists what's left."
    );
    assert_eq!(notice.urgency, Urgency::Normal);
    assert_eq!(
        change(&pressed, &spent),
        None,
        "still never a desktop notice"
    );
    let nearly_full = status(&[("/", Band::NearlyFull, 60)], None);
    assert_eq!(
        standing(&nearly_full).unwrap().summary,
        "The disk is nearly full"
    );
    let short = status(
        &[("/", Band::NearlyFull, 60)],
        Some(pass(1.0, Band::NearlyFull, "exhausted", 0)),
    );
    assert_eq!(
        standing(&short).unwrap().summary,
        "The disk is still nearly full"
    );
    let reached = status(
        &[("/", Band::Filling, 200)],
        Some(pass(1.0, Band::Filling, "reached", 40)),
    );
    assert_eq!(standing(&reached), None, "a pass that made room");
    let eased = status(
        &[("/", Band::Healthy, 300)],
        Some(pass(1.0, Band::Filling, "exhausted", 0)),
    );
    assert_eq!(standing(&eased), None, "once the disk is healthy again");
    let worse = status(
        &[("/", Band::NearlyFull, 60)],
        Some(pass(1.0, Band::Filling, "exhausted", 0)),
    );
    assert_eq!(
        standing(&worse).unwrap().summary,
        "The disk is nearly full",
        "a pass in a milder band says nothing of this one"
    );
}

#[test]
fn nothing_changing_says_nothing() {
    let calm = status(&[("/", Band::Healthy, 400)], None);
    assert_eq!(change(&calm, &calm), None);
    let nearly_full = status(
        &[("/", Band::NearlyFull, 60)],
        Some(pass(1.0, Band::NearlyFull, "exhausted", 1)),
    );
    assert_eq!(change(&nearly_full, &nearly_full), None);
}

#[test]
fn filling_is_the_launchers_to_show_and_never_a_notice() {
    let calm = status(&[("/", Band::Healthy, 400)], None);
    let pressed = status(&[("/", Band::Filling, 140)], None);
    assert_eq!(change(&calm, &pressed), None, "entering it");
    let passed = status(
        &[("/", Band::Filling, 140)],
        Some(pass(1.0, Band::Filling, "exhausted", 0)),
    );
    assert_eq!(
        change(&pressed, &passed),
        None,
        "a pass there that took nothing, as most do every half hour"
    );
    let freed = status(
        &[("/", Band::Healthy, 300)],
        Some(pass(2.0, Band::Filling, "reached", 160)),
    );
    assert_eq!(change(&passed, &freed), None, "nor one that made room");
}

#[test]
fn nearly_full_says_what_the_guard_does_and_that_nothing_is_needed_yet() {
    let pressed = status(&[("/", Band::Filling, 140)], None);
    let nearly_full = status(&[("/", Band::NearlyFull, 60)], None);
    let notice = shown(change(&pressed, &nearly_full));
    assert_eq!(notice.summary, "The disk is nearly full");
    assert_eq!(
        notice.body,
        "60.0 GiB free. The guard is clearing everything it safely can; nothing is needed \
         from you yet."
    );
    assert_eq!(notice.urgency, Urgency::Normal);
}

#[test]
fn critically_full_says_saves_may_fail_and_is_urgent() {
    let nearly_full = status(&[("/", Band::NearlyFull, 60)], None);
    let critically_full = status(&[("/", Band::CriticallyFull, 20)], None);
    let notice = shown(change(&nearly_full, &critically_full));
    assert_eq!(notice.summary, "The disk is critically full");
    assert_eq!(
        notice.body,
        "20.0 GiB free, and saves may fail. The guard is clearing what it can, and freezes \
         whatever is filling the disk if that isn't enough."
    );
    assert_eq!(notice.urgency, Urgency::Critical);
    assert_eq!(
        change(&critically_full, &nearly_full),
        None,
        "easing says nothing"
    );
}

#[test]
fn the_worst_of_several_disks_is_told_by_its_name() {
    let calm = status(
        &[("/", Band::Healthy, 400), ("/data", Band::Healthy, 400)],
        None,
    );
    let both = status(
        &[("/", Band::Filling, 140), ("/data", Band::NearlyFull, 60)],
        None,
    );
    assert_eq!(shown(change(&calm, &both)).summary, "/data is nearly full");
}

#[test]
fn room_made_when_nearly_full_says_how_much_and_that_nothing_is_needed() {
    let before = status(&[("/", Band::NearlyFull, 60)], None);
    let reached = status(
        &[("/", Band::Healthy, 200)],
        Some(pass(1.0, Band::NearlyFull, "reached", 140)),
    );
    let notice = shown(change(&before, &reached));
    assert_eq!(notice.summary, "Made room on the disk");
    assert_eq!(
        notice.body,
        "Cleared 140.0 GiB of builds and caches; 200.0 GiB free now. Nothing is needed from you."
    );
    assert_eq!(notice.urgency, Urgency::Normal);
}

// On 23 November a pass reaching for room cleared for 15 hours while the
// status still carried the pass before it and told Joel to delete
// something by hand.
#[test]
fn a_pass_at_work_on_the_disk_takes_the_one_before_its_notice_away() {
    let mut spent = status(
        &[("/", Band::NearlyFull, 60)],
        Some(pass(1.0, Band::NearlyFull, "exhausted", 0)),
    );
    assert!(
        standing(&spent).is_some_and(|notice| notice.body.starts_with("Nothing cleared")),
        "the pass before told while none is at work"
    );
    spent.passing = Some(Passing {
        since: 2.0,
        path: PathBuf::from("/"),
        band: Band::NearlyFull,
        why: "reach".to_owned(),
    });
    let notice = standing(&spent).expect("a nearly full disk is still told");
    assert_eq!(
        notice.summary, "The disk is nearly full",
        "the band told, not the pass before"
    );
    spent.passing = Some(Passing {
        path: PathBuf::from("/var/cache/cargo-builds"),
        ..spent.passing.clone().expect("set just above")
    });
    assert!(
        standing(&spent).is_some_and(|notice| notice.body.starts_with("Nothing cleared")),
        "a pass on another disk leaves this one's told"
    );
}

#[test]
fn a_pass_left_short_says_what_to_do_and_who_is_filling_the_disk() {
    let before = status(&[("/", Band::NearlyFull, 60)], None);
    let mut short = status(
        &[("/", Band::CriticallyFull, 25)],
        Some(pass(1.0, Band::CriticallyFull, "exhausted", 5)),
    );
    let notice = shown(change(&before, &short));
    assert_eq!(notice.summary, "The disk is still critically full");
    assert_eq!(
        notice.body,
        "Cleared 5.0 GiB, but only 25.0 GiB is free and nothing else is safe to clear. \
         Delete something you don't need; disk-guard plan lists what's left."
    );
    assert_eq!(notice.urgency, Urgency::Critical);
    short.writer = Some(Writing {
        name: "cargo".to_owned(),
        pid: 4242,
        rate: 120.0 * f64::from(1 << 20),
    });
    let body = shown(change(&before, &short)).body;
    assert!(
        body.ends_with(" \"cargo\" (pid 4242) is writing most, at 120.0 MiB a second."),
        "the writer isn't named: {body}"
    );
    let nearly = status(
        &[("/", Band::NearlyFull, 60)],
        Some(pass(1.0, Band::NearlyFull, "exhausted", 0)),
    );
    let notice = shown(change(&before, &nearly));
    assert_eq!(notice.summary, "The disk is still nearly full");
    assert!(
        notice
            .body
            .starts_with("Nothing cleared, and only 60.0 GiB is free"),
        "{}",
        notice.body
    );
}

#[test]
fn a_pass_that_ran_out_while_the_store_is_listed_again_asks_nothing_short_of_critically_full() {
    // Through the passes a listing spares, a nearly full disk's notice
    // asked its owner to delete something after each, a minute or two
    // apart, while the guard held that more was about to be named.
    let before = status(&[("/", Band::NearlyFull, 60)], None);
    let relisting = status(
        &[("/", Band::NearlyFull, 60)],
        Some(pass(1.0, Band::NearlyFull, disk_guard::pass::RELISTING, 0)),
    );
    assert_eq!(
        shown(change(&before, &relisting)).body,
        "Nothing cleared, and only 60.0 GiB is free. Nix's garbage is to be listed again, \
         which may name more for the guard to take; nothing is needed from you yet."
    );
    // Critically full, the owner's help can't wait on the listing.
    let critical = status(
        &[("/", Band::CriticallyFull, 6)],
        Some(pass(
            1.0,
            Band::CriticallyFull,
            disk_guard::pass::RELISTING,
            0,
        )),
    );
    let body = shown(change(&before, &critical)).body;
    assert!(
        body.ends_with(
            "Delete something you don't need meanwhile; disk-guard plan lists what's left."
        ),
        "a critically full disk's owner wasn't asked to delete anything: {body}"
    );
}

// A pass stopped or failed before its measure took what it took: its
// notice says that, and a failing one's too. Such a pass ends stopped
// or failed, and fails only where a try ran out of time.
#[test]
fn a_pass_that_took_without_measuring_isnt_said_to_have_cleared_nothing() {
    let before = status(&[("/", Band::NearlyFull, 60)], None);
    let took = |freed| LastPass {
        unmeasured: GIB / 2,
        ..pass(1.0, Band::NearlyFull, "stopped", freed)
    };
    let stopped = status(&[("/", Band::NearlyFull, 60)], Some(took(0)));
    assert_eq!(
        shown(change(&before, &stopped)).body,
        "Took 512.0 MiB as listed, unmeasured, and only 60.0 GiB is free. The guard stopped. \
         disk-guard journal says more."
    );
    let late = LastPass {
        unmeasured: GIB / 2,
        failing: Some(Failing {
            tried: 2,
            failed: 1,
            timed_out: true,
            last: "nix ran past 10 minutes".to_owned(),
        }),
        ..pass(2.0, Band::Filling, "stopped", 0)
    };
    let failing = status(&[("/", Band::Filling, 140)], Some(late));
    assert_eq!(
        standing(&failing).expect("a failing pass stands").body,
        "Took 512.0 MiB as listed, unmeasured, with 140.0 GiB free: 1 of the 2 things the \
         guard tried failed, one running out of time. The last said: nix ran past 10 minutes. \
         disk-guard journal says more."
    );
    let measured = status(&[("/", Band::NearlyFull, 60)], Some(took(2)));
    assert!(
        shown(change(&before, &measured))
            .body
            .starts_with("Cleared 2.0 GiB, but only 60.0 GiB is free"),
        "a pass that measured some said what it never measured in its place"
    );
}

// A failure stands until a pass on its disk frees some by its own
// measure or finds the disk better than filling. What a pass took and
// never measured is the survey's figure of what went, and ends none.
#[test]
fn only_a_measured_freeing_or_a_better_band_ends_a_standing_failure() {
    let refusal = refused(2.0);
    let stands = Some(refusal.clone());
    let stopped = |unmeasured| LastPass {
        unmeasured,
        ..pass(3.0, Band::Filling, "stopped", 0)
    };
    assert_eq!(
        refusal.leaves(None),
        stands,
        "a failing pass wasn't kept as the failure"
    );
    assert_eq!(
        stopped(GIB / 2).leaves(stands.clone()),
        stands,
        "a take never measured ended a failure"
    );
    assert_eq!(
        stopped(0).leaves(stands.clone()),
        stands,
        "a pass that took nothing ended a failure"
    );
    assert_eq!(
        pass(3.0, Band::Filling, "reached", 1).leaves(stands.clone()),
        None,
        "a pass that freed some left the failure standing"
    );
    assert_eq!(
        pass(3.0, Band::Healthy, "exhausted", 0).leaves(stands.clone()),
        None,
        "a pass that found the disk healthy left the failure standing"
    );
    let elsewhere = LastPass {
        path: PathBuf::from("/var/cache/builds"),
        ..pass(3.0, Band::Filling, "reached", 33)
    };
    assert_eq!(
        elsewhere.leaves(stands.clone()),
        stands,
        "a pass on another disk ended a failure"
    );
    let again = refused(5.0);
    assert_eq!(
        again.leaves(stands),
        Some(again.clone()),
        "a later failing pass didn't take the earlier one's place"
    );
    assert_eq!(
        stopped(0).leaves(None),
        None,
        "a pass that didn't fail left a failure where none stood"
    );
}

#[test]
fn a_pass_that_stalled_waited_or_failed_says_so_plainly() {
    let before = status(&[("/", Band::NearlyFull, 60)], None);
    let stalled = status(
        &[("/", Band::NearlyFull, 60)],
        Some(pass(1.0, Band::NearlyFull, "stalled", 0)),
    );
    assert_eq!(
        shown(change(&before, &stalled)).body,
        "Nothing cleared, and only 60.0 GiB is free. Deleting stopped freeing space, so the \
         guard waits a little before trying again; nothing is needed from you yet."
    );
    let waiting = status(
        &[("/", Band::NearlyFull, 60)],
        Some(pass(1.0, Band::NearlyFull, "waiting", 0)),
    );
    assert_eq!(
        shown(change(&before, &waiting)).body,
        "Nothing cleared, and only 60.0 GiB is free. Nix's store holds more to delete, which \
         the guard takes once Nix's database is free and its last delete has rested; nothing \
         is needed from you yet."
    );
    // A filling disk raises no notice of its own, but what stands is
    // kept in the status for whoever reads it.
    let unfinished = status(
        &[("/", Band::Filling, 60)],
        Some(pass(1.0, Band::Filling, "unfinished", 0)),
    );
    assert_eq!(
        standing(&unfinished)
            .map(|notice| notice.body)
            .unwrap_or_default(),
        "Nothing cleared, and only 60.0 GiB is free. The guard ran as long as one pass may \
         and takes up the rest at its next look; nothing is needed from you yet.",
        "a pass its length cut short, told as a word for a failure"
    );
    let failed = status(
        &[("/", Band::NearlyFull, 60)],
        Some(pass(
            1.0,
            Band::NearlyFull,
            "failed: reading space: gone",
            0,
        )),
    );
    assert_eq!(
        shown(change(&before, &failed)).body,
        "Nothing cleared, and only 60.0 GiB is free. The guard failed: reading space: gone. \
         disk-guard journal says more."
    );
}

#[test]
fn routine_upkeep_says_nothing() {
    let before = status(&[("/", Band::Healthy, 400)], None);
    let upkept = status(
        &[("/", Band::Healthy, 410)],
        Some(pass(1.0, Band::Healthy, "reached", 10)),
    );
    assert_eq!(change(&before, &upkept), None);
}

#[test]
fn the_notice_goes_once_no_disk_is_nearly_full() {
    let nearly_full = status(&[("/", Band::NearlyFull, 60)], None);
    let pressed = status(&[("/", Band::Filling, 140)], None);
    assert_eq!(change(&nearly_full, &pressed), Some(Change::Withdraw));
    let calm = status(&[("/", Band::Healthy, 400)], None);
    assert_eq!(
        change(&pressed, &calm),
        None,
        "nothing was shown for filling"
    );
}

// A pass that gave way stopped as it is meant to, and its disk is due
// again once what it gave way to is over: told as the guard's own stop,
// with the journal to read, it stood for as long as a call kept the
// next pass off. What it gave way to is worded to end a line: carried
// on from, «the writers' hold … keeps, and takes this disk up again»
// read as the hold's file taking the disk up.
#[test]
fn a_pass_that_gave_way_is_told_as_one_and_asks_nothing() {
    let filling = |last| status(&[("/", Band::Filling, 250)], Some(last));
    // Each way as the guard words it, and the sentence it ends written
    // out: a stop or a capital put on one there is read here.
    let ways = [
        (
            Way::Call(PathBuf::from("/run/user/1000/calls-heard")),
            "the writers' hold /run/user/1000/calls-heard keeps",
        ),
        (
            Way::Thaw {
                path: PathBuf::from("/builds"),
                writer: "\"cargo\" (app.scope)".to_owned(),
            },
            "the thaw of \"cargo\" (app.scope), frozen for /builds, which has room again",
        ),
        (
            Way::Short(PathBuf::from("/builds")),
            "/builds grown short of room",
        ),
    ];
    for (way, words) in ways {
        let gave = pass(3.0, Band::Filling, "stopped", 0).gave_way(Some(&way));
        let told = standing(&filling(gave)).expect("a pass that gave way on a filling disk");
        assert_eq!(
            told.body,
            format!(
                "Nothing cleared, and only 250.0 GiB is free. The guard comes back to this \
                 disk after what its pass gave way to: {words}. Nothing is needed from you yet."
            ),
            "what a pass that gave way to {way:?} was told as"
        );
    }
    let cut = standing(&filling(pass(3.0, Band::Filling, "stopped", 0)));
    assert!(
        cut.is_some_and(|cut| cut.body.contains("The guard stopped.")),
        "the guard's own stop was told as a pass that gave way"
    );
}

// A forecast aims a reach at nearly full on a disk that still measures
// filling, and a hold keeps the next one off such a disk, since a step
// judges a hold by the disk as measured. Told by the band the pass was
// aimed in, its notice said the guard takes the disk up at its next
// pass, which the hold it gave way to keeps off.
#[test]
fn a_pass_aimed_past_its_disk_s_measure_that_gave_way_is_told_by_the_measure() {
    let hold = Way::Mark(PathBuf::from("/run/holds/build"));
    let gave = pass(3.0, Band::NearlyFull, "stopped", 0).gave_way(Some(&hold));
    let before = status(&[("/", Band::Filling, 250)], None);
    let after = status(&[("/", Band::Filling, 250)], Some(gave));
    let Some(Change::Show(told)) = change(&before, &after) else {
        panic!("a pass aimed at nearly full that gave way was told of by nothing");
    };
    assert_eq!(
        told.body,
        "Nothing cleared, and only 250.0 GiB is free. The guard comes back to this disk after \
         what its pass gave way to: the writers' hold /run/holds/build keeps. Nothing is needed \
         from you yet.",
        "a pass that gave way on a disk measuring filling was told by the band it was aimed in"
    );
    // A pass aimed short of what its disk has come to measure asks for
    // help, as any pass on a critically full disk that fell short does.
    let gave = pass(3.0, Band::NearlyFull, "stopped", 0).gave_way(Some(&hold));
    let worse = status(&[("/", Band::CriticallyFull, 2)], Some(gave));
    let Some(Change::Show(told)) = change(&before, &worse) else {
        panic!("a pass that gave way on a disk since critically full was told of by nothing");
    };
    assert!(
        told.body.ends_with(
            "The guard takes this disk up again at its next pass. Delete something you don't \
             need meanwhile; disk-guard plan lists what's left."
        ),
        "a disk measuring critically full was said to need nothing: {}",
        told.body
    );
}
