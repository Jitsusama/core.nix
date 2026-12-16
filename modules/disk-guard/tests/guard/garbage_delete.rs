//! The guard's Nix deletes: what it gives `nix store delete`, what it does
//! when paths come alive or another process writes Nix's database, and what
//! it says it did. Apart from the rest of `garbage`'s scenarios so neither
//! file passes 800 lines.

use crate::garbage::script;
use disk_guard::garbage::delete;
use std::fs;
use std::path::Path;

/// A `nix` whose `store delete` refuses the whole call in Nix's words when
/// any path it's given is marked alive, deleting none, as Determinate Nix
/// 3.21 does, or in the words the mark holds where it holds any, and
/// otherwise deletes them in turn; it notes each time it's
/// run. Like Nix it looks at the paths in order of their names, which in
/// the store is their hashes', and names the first it finds alive. A path
/// marked refused stops it there as the system refusing Nix does, and one
/// marked as breaking stops it failing otherwise, each keeping what it
/// deleted before, and one marked slow takes a second to go. The paths
/// come on its standard input, one a line, and nowhere else.
pub(crate) fn deleting_nix(dir: &Path) -> std::path::PathBuf {
    script(
        &dir.join("nix"),
        &format!(
            "[ \"$1 $2\" = '--extra-experimental-features nix-command' ] || exit 9\nshift 2\n\
             [ \"$*\" = 'store delete --offline --stdin' ] || exit 9\nset -- $(cat)\n\
             echo \"$*\" >> {}\n\
             for p in $(printf '%s\\n' \"$@\" | sort); do\n\
               [ -e \"$p\" ] || {{ echo \"error: path '$p' is not valid\" >&2; exit 1; }}\n\
               if [ -e \"$p.alive\" ]; then\n\
                 why=$(cat \"$p.alive\")\n\
                 echo \"error: Cannot delete path '$p' ${{why:-since it is still alive. To find \
                 out why, use: nix-store --query --roots and nix-store --query --referrers}}\" \
                 >&2\n\
                 exit 1\n\
               fi\n\
             done\n\
             for p in $(printf '%s\\n' \"$@\" | sort); do\n\
               if [ -e \"$p.refused\" ]; then\n\
                 echo \"error: fchmodat \\\"$p/Applications/X.app\\\": Operation not \
                 permitted\" >&2\n\
                 exit 1\n\
               fi\n\
               [ -e \"$p.breaks\" ] && {{ echo 'error: unexpected end-of-file' >&2; exit 1; }}\n\
               [ -e \"$p.slow\" ] && sleep 1\n\
               rm -r \"$p\"\n\
             done\n",
            dir.join("runs").display()
        ),
    );
    dir.join("nix")
}

#[test]
fn a_batch_is_deleted_without_what_came_alive_or_is_already_gone() {
    let dir = tempfile::tempdir().unwrap();
    let nix = deleting_nix(dir.path());
    let path = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
    for name in ["a", "live", "b"] {
        fs::create_dir(path(name)).unwrap();
    }
    fs::write(path("live.alive"), "").unwrap();
    let batch = [path("gone"), path("a"), path("live"), path("b")];
    let deleted = delete(&nix, &dir.path().join("roots"), &batch, false, || false).unwrap();
    assert!(deleted.ran && !deleted.put_off, "{deleted:?}");
    assert!(
        !Path::new(&path("a")).exists() && !Path::new(&path("b")).exists(),
        "the paths that never came alive were kept"
    );
    assert!(Path::new(&path("live")).exists(), "alive, so kept");
    let runs = fs::read_to_string(dir.path().join("runs")).unwrap();
    assert_eq!(
        runs,
        format!(
            "{a} {live} {b}\n{a} {b}\n",
            a = path("a"),
            live = path("live"),
            b = path("b")
        )
    );
}

// A later Determinate Nix says a path came alive four other ways than
// Nix does, by what refers to it or has it in use. Known by Nix's own
// words alone, each failed the whole delete: on 16 December a Mac's
// collections freed nothing of 2.7 GiB offered while an evaluation
// wrote derivations that named dead ones. The words are those of
// Determinate Nix's `src/libstore/gc.cc`, each after "Cannot delete path
// '%s' ", with what it names filled in.
#[test]
fn a_path_come_alive_is_passed_over_however_nix_words_it() {
    let words = [
        "because it's referenced by path '/nix/store/58q7w-spend-watch-0.1.0.drv'.",
        "because it's referenced by the GC root '/nix/var/nix/gcroots/auto/held'.",
        "because it's in use by '/nix/var/nix/temproots/4711'.",
        "because it's in use by another process or path.",
    ];
    let found = words.map(|why| {
        let dir = tempfile::tempdir().unwrap();
        let nix = deleting_nix(dir.path());
        let path = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
        for name in ["a", "live", "b"] {
            fs::create_dir(path(name)).unwrap();
        }
        fs::write(path("live.alive"), why).unwrap();
        let batch = [path("a"), path("live"), path("b")];
        let deleted = delete(&nix, &dir.path().join("roots"), &batch, false, || false);
        let alive = deleted.map(|deleted| deleted.alive == [path("live")]);
        let rest_went = !Path::new(&path("a")).exists() && !Path::new(&path("b")).exists();
        (alive, rest_went, Path::new(&path("live")).exists())
    });
    assert_eq!(
        found,
        words.map(|_| (Ok(true), true, true)),
        "for each way Determinate Nix says a path came alive: whether the delete named \
         that path alone as alive, whether the batch's other two went, and whether it \
         stands"
    );
}

#[test]
fn a_batch_that_keeps_coming_alive_is_given_up_at_the_fourth_refusal() {
    // Each refusal cost Nix a whole look for roots and deleted nothing, so
    // a batch that meets many is left for a pass that makes them afresh.
    // Those it met are named still, as given up they went unheld and were
    // offered again at once, four looks for roots each time.
    let dir = tempfile::tempdir().unwrap();
    let nix = deleting_nix(dir.path());
    let path = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
    let names = ["a", "b", "c", "d", "e"];
    for name in names {
        fs::create_dir(path(name)).unwrap();
        fs::write(path(&format!("{name}.alive")), "").unwrap();
    }
    let batch: Vec<String> = names.iter().map(|name| path(name)).collect();
    let deleted = delete(&nix, &dir.path().join("roots"), &batch, false, || false).unwrap();
    assert!(deleted.stale, "not given up: {deleted:?}");
    assert_eq!(deleted.alive, batch[..4], "what came alive");
    let why = disk_guard::garbage::gave_up();
    // As many as it met, as the guard's journal tells it.
    assert_eq!(why, "4 paths came alive since the listing");
    let stale = disk_guard::garbage::stale(&why);
    assert!(stale, "not read back as stale: {why}");
    let runs = fs::read_to_string(dir.path().join("runs")).unwrap();
    assert_eq!(runs.lines().count(), 4, "{runs}");
}

#[test]
fn what_an_evaluation_begun_since_the_batch_holds_is_never_offered_to_nix() {
    // Each refusal costs Nix a whole look for roots and deletes nothing, and
    // a temporary root read just before costs a folder's read. On 28
    // October every batch of 2,000 derivations met more than three that an
    // evaluation begun since held, and the system guard spent a core
    // giving them up and listing again, freeing nothing for hours.
    let dir = tempfile::tempdir().unwrap();
    let nix = deleting_nix(dir.path());
    let path = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
    let names = ["p0", "p1", "p2", "p3", "p4", "p5", "p6", "p7", "p8", "p9"];
    let held = ["p1", "p3", "p5", "p7"];
    for name in names {
        fs::create_dir(path(name)).unwrap();
    }
    let roots = dir.path().join("roots");
    fs::create_dir(&roots).unwrap();
    let mut rooted = String::new();
    for name in held {
        fs::write(path(&format!("{name}.alive")), "").unwrap();
        rooted.push_str(&path(name));
        rooted.push('\0');
    }
    fs::write(roots.join("4242"), rooted).unwrap();
    let batch: Vec<String> = names.iter().map(|name| path(name)).collect();
    delete(&nix, &roots, &batch, false, || false).unwrap();
    let left: Vec<&str> = names
        .into_iter()
        .filter(|name| Path::new(&path(name)).exists())
        .collect();
    assert_eq!(left, held, "only the held stay");
    let runs = fs::read_to_string(dir.path().join("runs")).unwrap();
    assert_eq!(runs.lines().count(), 1, "one call, without them: {runs}");
}

#[test]
fn a_delete_that_fails_otherwise_says_why() {
    let dir = tempfile::tempdir().unwrap();
    script(
        &dir.path().join("nix"),
        "echo 'error: unexpected end-of-file' >&2; exit 1\n",
    );
    let real = dir.path().join("x");
    fs::create_dir(&real).unwrap();
    let failed = delete(
        &dir.path().join("nix"),
        &dir.path().join("roots"),
        &[real.to_str().unwrap().to_owned()],
        false,
        || false,
    );
    assert_eq!(
        failed.unwrap_err(),
        "nix failed: error: unexpected end-of-file"
    );
    // A refusal is a path come alive only where it names one the delete
    // gave: the path a refusal says refers to it is never taken for it.
    let elsewhere = format!(
        "error: Cannot delete path '/nix/store/elsewhere' because it's referenced by path '{}'.",
        real.display()
    );
    script(
        &dir.path().join("nix"),
        &format!("echo \"{elsewhere}\" >&2; exit 1\n"),
    );
    let named_elsewhere = delete(
        &dir.path().join("nix"),
        &dir.path().join("roots"),
        &[real.to_str().unwrap().to_owned()],
        false,
        || false,
    );
    assert_eq!(
        named_elsewhere.unwrap_err(),
        format!("nix failed: {elsewhere}"),
        "a refusal naming a path the delete never gave"
    );
    let nothing = delete(
        &dir.path().join("nix"),
        &dir.path().join("roots"),
        &["/nowhere/at/all".to_owned()],
        false,
        || false,
    )
    .unwrap();
    assert!(nothing.refused.is_empty(), "refused what had gone");
    assert!(!nothing.ran, "ran Nix with nothing left to delete");
}

#[test]
fn a_delete_nix_ran_whose_paths_then_came_alive_says_it_ran() {
    let dir = tempfile::tempdir().unwrap();
    let nix = deleting_nix(dir.path());
    let live = dir.path().join("live").to_str().unwrap().to_owned();
    fs::create_dir(&live).unwrap();
    fs::write(format!("{live}.alive"), "").unwrap();
    let deleted = delete(&nix, &dir.path().join("roots"), &[live], false, || false).unwrap();
    assert!(
        deleted.ran,
        "a delete that cost Nix a run said it never ran"
    );
}

#[test]
fn a_delete_stops_before_running_nix_again_while_another_process_writes() {
    // What comes alive since the batch was made, an evaluation roots, and
    // the same evaluation writes Nix's database.
    let dir = tempfile::tempdir().unwrap();
    let nix = deleting_nix(dir.path());
    let path = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
    for name in ["a", "live"] {
        fs::create_dir(path(name)).unwrap();
    }
    fs::write(path("live.alive"), "").unwrap();
    let asked = std::cell::Cell::new(0);
    let writing = || {
        asked.set(asked.get() + 1);
        true
    };
    let batch = [path("a"), path("live")];
    let deleted = delete(&nix, &dir.path().join("roots"), &batch, false, writing).unwrap();
    assert!(deleted.put_off && deleted.ran, "{deleted:?}");
    assert!(
        Path::new(&path("a")).exists(),
        "Nix ran again under a writer"
    );
    let runs = fs::read_to_string(dir.path().join("runs")).unwrap();
    assert_eq!(runs.lines().count(), 1, "{runs}");
    assert_eq!(asked.get(), 1, "asked about a writer before the first run");
}

#[test]
fn a_batch_left_with_nothing_isnt_put_off_for_a_writer() {
    // Nix's first run names the batch's only path alive, so with nothing
    // left to delete a writer holding the database changes nothing.
    let dir = tempfile::tempdir().unwrap();
    let nix = deleting_nix(dir.path());
    let live = dir.path().join("live").to_str().unwrap().to_owned();
    fs::create_dir(&live).unwrap();
    fs::write(format!("{live}.alive"), "").unwrap();
    let deleted = delete(&nix, &dir.path().join("roots"), &[live], false, || true).unwrap();
    assert!(
        !deleted.put_off,
        "put off a batch with nothing left: {deleted:?}"
    );
    assert!(deleted.ran, "Nix ran: {deleted:?}");
}

#[test]
fn a_name_holding_a_space_is_never_given_to_nix() {
    // Nix reads its paths one a line, and the fake one a word, so such a
    // name would reach it as two.
    let dir = tempfile::tempdir().unwrap();
    let nix = deleting_nix(dir.path());
    let path = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
    let spaced = ["b c", "d\te", "f\ng"];
    for name in std::iter::once("a").chain(spaced) {
        fs::create_dir(path(name)).unwrap();
    }
    let batch: Vec<String> = std::iter::once("a").chain(spaced).map(path).collect();
    delete(&nix, &dir.path().join("roots"), &batch, false, || false).unwrap();
    for name in spaced {
        assert!(Path::new(&path(name)).exists(), "{name:?} went to Nix");
    }
    let runs = fs::read_to_string(dir.path().join("runs")).unwrap();
    assert_eq!(runs, format!("{}\n", path("a")));
}

#[test]
fn deletes_are_spaced_short_of_nearly_full_but_not_for_the_guards_own_forecast() {
    use disk_guard::band::{Band, spaces_deletes};
    assert!(
        spaces_deletes(Band::Filling, None, false),
        "an ask or upkeep on a filling disk went unspaced"
    );
    assert!(
        spaces_deletes(Band::Filling, Some(Band::Filling), false),
        "the guard's own pass on a filling disk went unspaced"
    );
    assert!(
        !spaces_deletes(Band::Filling, Some(Band::NearlyFull), false),
        "a forecast of nearly full was spaced, using up its lead"
    );
    assert!(
        !spaces_deletes(Band::NearlyFull, None, false),
        "a nearly full disk was spaced after a delete that paid"
    );
}

#[test]
fn nearly_full_deletes_are_spaced_after_ones_that_took_too_little_but_not_critically_full() {
    use disk_guard::band::{Band, spaces_deletes};
    assert!(
        spaces_deletes(Band::NearlyFull, None, true),
        "a nearly full disk deleted again at once after deletes that took too little"
    );
    assert!(
        spaces_deletes(Band::NearlyFull, Some(Band::NearlyFull), true),
        "the guard's own nearly full pass deleted again at once after ones that took too little"
    );
    assert!(
        !spaces_deletes(Band::NearlyFull, Some(Band::CriticallyFull), true),
        "a forecast of critically full was spaced, using up its lead"
    );
    assert!(
        !spaces_deletes(Band::CriticallyFull, None, true),
        "a critically full disk was spaced"
    );
    assert!(
        !spaces_deletes(Band::Healthy, Some(Band::CriticallyFull), true),
        "a forecast of critically full on a healthy disk was spaced"
    );
    // A forecast's lead is used up by a rest, and the flag is never set
    // short of nearly full, so a filling disk forecast to cross goes at once.
    assert!(
        !spaces_deletes(Band::Filling, Some(Band::NearlyFull), true),
        "a forecast of nearly full from a filling disk was spaced"
    );
}

#[test]
fn only_a_delete_made_nearly_full_that_took_little_starts_the_rest_and_one_that_pays_ends_it() {
    use disk_guard::band::{Band, DELETE_PAYS, unpaid_after};
    let little = Some(4096);
    assert!(
        unpaid_after(false, Band::NearlyFull, little),
        "a nearly full delete that took little left the next unrested"
    );
    for band in [Band::Healthy, Band::Filling, Band::CriticallyFull] {
        assert!(
            !unpaid_after(false, band, little),
            "a delete made {band:?} started a nearly full rest, arriving there untold"
        );
        assert!(
            !unpaid_after(true, band, None),
            "a rest carried on through a pass made {band:?}"
        );
    }
    assert!(
        !unpaid_after(true, Band::NearlyFull, Some(DELETE_PAYS)),
        "a delete the listing sized at the floor kept the rest"
    );
    assert!(
        unpaid_after(false, Band::NearlyFull, Some(DELETE_PAYS - 1)),
        "just under the floor paid"
    );
    // A delete that failed, was refused, put off, or held or come alive
    // whole took nothing, and so says nothing of what the garbage frees.
    assert!(
        unpaid_after(true, Band::NearlyFull, None),
        "a pass whose delete took nothing ended the rest"
    );
    assert!(
        !unpaid_after(false, Band::NearlyFull, None),
        "a pass whose delete took nothing started a rest, blaming what the guard doesn't take"
    );
}

#[test]
fn a_rest_for_little_is_four_times_the_delete_at_most_half_an_hour_and_one_short_of_it_isnt_cut() {
    use disk_guard::band::{DELETE_REST, UNPAID_LONGEST_REST, delete_rest};
    crate::assert_exactly(delete_rest(2.0, true), 8.0);
    crate::assert_exactly(delete_rest(449.0, true), 1796.0);
    crate::assert_exactly(delete_rest(1800.0, true), UNPAID_LONGEST_REST);
    crate::assert_exactly(UNPAID_LONGEST_REST, 1800.0);
    // Short of nearly full a delete that ran to its limit rests its four
    // times, a fifth of the store's time, however long that is.
    crate::assert_exactly(delete_rest(1800.0, false), DELETE_REST * 1800.0);
    crate::assert_exactly(DELETE_REST, 4.0);
}
