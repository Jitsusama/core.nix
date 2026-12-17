//! The tests of checks.rs.

use super::*;
use crate::scratch::Scratch;

#[test]
fn the_system_with_the_most_checks_is_compared_and_this_one_wins_a_tie() {
    let counts = |pairs: &[(&str, u64)]| {
        pairs
            .iter()
            .map(|&(system, count)| (system.to_owned(), count))
            .collect::<BTreeMap<_, _>>()
    };
    let core = counts(&[("aarch64-darwin", 136), ("x86_64-linux", 444)]);
    assert_eq!(busiest(&core, "aarch64-darwin"), "x86_64-linux");
    assert_eq!(busiest(&core, "x86_64-linux"), "x86_64-linux");
    let even = counts(&[("aarch64-darwin", 3), ("x86_64-linux", 3)]);
    assert_eq!(busiest(&even, "aarch64-darwin"), "aarch64-darwin");
    assert_eq!(busiest(&BTreeMap::new(), "riscv64-linux"), "riscv64-linux");
}

fn derivations(pairs: &[(&str, Option<&str>)]) -> Derivations {
    pairs
        .iter()
        .map(|(name, path)| ((*name).to_owned(), path.map(str::to_owned)))
        .collect()
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn a_check_whose_derivation_differs_has_changed() {
    let moved = compare(
        &derivations(&[("a", Some("a.drv")), ("b", Some("b.drv"))]),
        &derivations(&[("a", Some("a2.drv")), ("b", Some("b.drv"))]),
    );
    assert_eq!(moved.changed, names(&["a"]));
}

#[test]
fn a_check_only_in_the_working_tree_is_added() {
    let moved = compare(&derivations(&[]), &derivations(&[("new", Some("new.drv"))]));
    assert_eq!(moved.added, names(&["new"]));
}

#[test]
fn a_check_only_at_the_base_is_removed() {
    let moved = compare(&derivations(&[("old", Some("old.drv"))]), &derivations(&[]));
    assert_eq!(moved.removed, names(&["old"]));
}

#[test]
fn a_check_that_stops_evaluating_is_broken_not_changed() {
    let moved = compare(
        &derivations(&[("a", Some("a.drv"))]),
        &derivations(&[("a", None)]),
    );
    assert_eq!(
        moved,
        Comparison {
            broken: names(&["a"]),
            ..Comparison::default()
        }
    );
}

#[test]
fn a_check_that_evaluates_again_has_changed() {
    let moved = compare(
        &derivations(&[("a", None)]),
        &derivations(&[("a", Some("a.drv"))]),
    );
    assert_eq!(moved.changed, names(&["a"]));
}

#[test]
fn a_check_that_never_evaluated_is_named_nowhere() {
    let moved = compare(
        &derivations(&[("a", None)]),
        &derivations(&[("a", None), ("b", None)]),
    );
    assert_eq!(moved, Comparison::default());
}

#[test]
fn the_vm_tests_are_left_out_when_asked() {
    let moved = compare(
        &derivations(&[("vm-a", Some("1")), ("b", Some("1"))]),
        &derivations(&[("vm-a", Some("2")), ("b", Some("2")), ("c", Some("1"))]),
    );
    assert_eq!(moved.to_build(true), ["c", "b", "vm-a"]);
    assert_eq!(moved.to_build(false), ["c", "b"]);
}

#[test]
fn every_name_is_in_one_chunk_in_its_order() {
    let all: Vec<String> = (0..85).map(|at| format!("check-{at}")).collect();
    let chunks = chunks(&all);
    assert_eq!(sizes(&chunks), [40, 40, 5]);
    assert_eq!(chunks.concat(), all);
}

fn sizes(chunks: &[&[String]]) -> Vec<usize> {
    chunks.iter().map(|chunk| chunk.len()).collect()
}

#[test]
fn a_vm_test_weighs_four_ordinary_checks() {
    let all: Vec<String> = (0..12).map(|at| format!("vm-{at}")).collect();
    assert_eq!(sizes(&chunks(&all)), [10, 2]);
}

#[test]
fn ordinary_checks_and_vm_tests_share_a_chunk_by_weight() {
    let mut all: Vec<String> = (0..30).map(|at| format!("check-{at}")).collect();
    all.extend((0..5).map(|at| format!("vm-{at}")));
    // Thirty and two VM tests weigh 38; a third would bring it to 42.
    assert_eq!(sizes(&chunks(&all)), [32, 3]);
}

#[test]
fn a_builder_with_little_memory_free_evaluates_two_at_once() {
    assert_eq!(at_once(16, 0, 11 << 30, true), 2);
}

#[test]
fn an_idle_builder_of_32_cores_evaluates_sixteen_at_once() {
    assert_eq!(at_once(32, 0, 122 << 30, true), 16);
}

#[test]
fn a_builder_with_room_for_more_than_eight_evaluates_as_many_as_it_has_room_for() {
    assert_eq!(at_once(20, 0, 300 << 30, true), 10);
    assert_eq!(at_once(40, 0, 406 << 30, true), 20);
    assert_eq!(at_once(96, 0, 354 << 30, true), 24);
}

#[test]
fn no_builder_evaluates_more_than_twenty_four_at_once() {
    assert_eq!(at_once(256, 0, 2 << 40, true), 24);
}

#[test]
fn a_builder_takes_past_eight_only_for_the_cores_nothing_else_keeps_busy() {
    assert_eq!(at_once(96, 60, 354 << 30, true), 18);
    assert_eq!(at_once(96, 78, 354 << 30, true), 9);
}

#[test]
fn a_busy_builder_still_evaluates_the_eight_it_has_room_for() {
    assert_eq!(at_once(96, 90, 354 << 30, true), 8);
    assert_eq!(at_once(48, 40, 300 << 30, true), 8);
    assert_eq!(at_once(8, 8, 122 << 30, true), 4);
    assert_eq!(at_once(96, 200, 11 << 30, true), 2);
    assert_eq!(at_once(48, 200, 300 << 30, true), 8);
}

#[test]
fn the_cores_busy_are_the_whole_part_of_the_last_minute_s_load() {
    assert_eq!(busy("21.15 15.33 12.08 9/4125 3901442\n"), Some(21));
    assert_eq!(busy("0.98 1.20 1.31 1/812 77\n"), Some(0));
    assert_eq!(busy("132 15.33 12.08"), Some(132));
}

// A minute's load lags: a gate begun seconds after another read an idle
// builder and took as many again. What runs at the read is counted too,
// less the reader itself.
#[test]
fn what_runs_now_counts_as_busy_where_it_is_more_than_the_last_minute_s_load() {
    assert_eq!(busy("0.98 1.20 1.31 41/812 77\n"), Some(40));
    assert_eq!(busy("21.15 15.33 12.08 9/4125 3901442\n"), Some(21));
    assert_eq!(busy("0.00 0.00 0.00 0/812 77\n"), Some(0));
    assert_eq!(busy("3.40 1.20 1.31 many/812 77\n"), Some(3));
}

#[test]
fn a_load_that_opens_with_no_figure_says_nothing_of_the_cores_busy() {
    assert_eq!(busy(""), None);
    assert_eq!(busy("load 21.15"), None);
    assert_eq!(busy("-3.00 1.00 1.00"), None);
}

#[test]
fn a_run_given_its_cores_counts_none_of_them_busy_with_other_work() {
    assert_eq!(
        busy_beside(true, Some("61.40 58.02 44.91 9/4125 3901442\n")),
        0
    );
    assert_eq!(
        busy_beside(false, Some("61.40 58.02 44.91 9/4125 3901442\n")),
        61
    );
}

#[test]
fn only_a_whole_number_of_cores_past_none_is_cores_given() {
    assert_eq!(cores_given(Some("32")), Some(32));
    assert_eq!(cores_given(Some(" 88\n")), Some(88));
    for said in [
        None,
        Some(""),
        Some("many"),
        Some("0"),
        Some("-4"),
        Some("8.5"),
    ] {
        assert_eq!(cores_given(said), None, "{said:?} was taken as cores given");
    }
}

#[test]
fn a_builder_that_says_no_load_takes_the_eight_it_always_took() {
    for said in [None, Some("")] {
        let busy = busy_beside(false, said);
        assert_eq!(
            at_once(96, busy, 354 << 30, true),
            8,
            "a load of {said:?} counted {busy} cores busy"
        );
    }
}

#[test]
fn the_scarcer_of_cores_and_memory_sets_how_many() {
    assert_eq!(at_once(32, 0, 24 << 30, true), 4);
    assert_eq!(at_once(12, 0, 122 << 30, true), 6);
}

#[test]
fn a_machine_that_says_nothing_still_evaluates_two_at_once() {
    assert_eq!(at_once(0, 0, 0, true), AT_ONCE);
}

#[test]
fn the_person_s_own_machine_evaluates_two_however_much_is_free() {
    assert_eq!(at_once(16, 0, 35 << 30, false), AT_ONCE);
    assert_eq!(at_once(32, 0, 122 << 30, false), AT_ONCE);
}

#[test]
fn the_available_memory_is_read_from_meminfo() {
    let meminfo = "MemTotal:       131072000 kB\nMemAvailable:   127926272 kB\n";
    assert_eq!(available(meminfo), Some(127_926_272 * 1024));
    assert_eq!(available("MemTotal: 1 kB\n"), None);
}

#[test]
fn memory_is_said_in_gib_to_the_tenth_and_cut() {
    assert_eq!(gib(24 << 30), "24.0");
    assert_eq!(
        gib((24 << 30) - 1),
        "23.9",
        "a figure is cut, never rounded up"
    );
    assert_eq!(
        gib(u64::MAX),
        "17179869183.9",
        "a figure past any machine's overflowed"
    );
}

#[test]
fn work_done_at_once_is_answered_in_its_items_order() {
    let items: Vec<usize> = (0..7).collect();
    let answered = each_at_once(&items, AT_ONCE, || true, |item| Ok::<_, ()>(item * 10));
    assert_eq!(answered, Ok(vec![0, 10, 20, 30, 40, 50, 60]));
}

#[test]
fn while_memory_stalls_one_item_goes_at_a_time_and_every_one_is_done() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let items: Vec<usize> = (0..5).collect();
    let (running, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let answered = each_at_once(
        &items,
        AT_ONCE,
        || false,
        |item| {
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            most.fetch_max(now, Ordering::SeqCst);
            thread::sleep(std::time::Duration::from_millis(20));
            running.fetch_sub(1, Ordering::SeqCst);
            Ok::<_, ()>(*item)
        },
    );
    assert_eq!(answered, Ok(vec![0, 1, 2, 3, 4]));
    assert_eq!(most.load(Ordering::SeqCst), 1);
}

#[test]
fn with_room_the_items_go_at_once() {
    use std::sync::Barrier;
    // Both items wait on each other, so this ends only if both run at once.
    let together = Barrier::new(2);
    let answered = each_at_once(
        &[0, 1],
        AT_ONCE,
        || true,
        |item| {
            together.wait();
            Ok::<_, ()>(*item)
        },
    );
    assert_eq!(answered, Ok(vec![0, 1]));
}

#[test]
fn the_first_failure_in_order_is_answered() {
    let items: Vec<usize> = (0..7).collect();
    let answered = each_at_once(
        &items,
        1,
        || true,
        |item| {
            if *item >= 3 { Err(*item) } else { Ok(*item) }
        },
    );
    assert_eq!(answered, Err(3));
}

#[test]
fn work_begun_in_another_order_is_answered_in_its_items_order() {
    let begun = Mutex::new(Vec::new());
    let answered = each_at_once_in(
        &[0, 1, 2],
        &[2, 0, 1],
        1,
        || true,
        |item| {
            begun.lock().expect("not poisoned").push(*item);
            Ok::<_, ()>(item * 10)
        },
    );
    assert_eq!(answered, Ok(vec![0, 10, 20]));
    assert_eq!(begun.into_inner().expect("not poisoned"), [2, 0, 1]);
}

#[test]
fn chunks_holding_the_most_vm_tests_begin_first() {
    let mut all: Vec<String> = (0..45).map(|at| format!("check-{at}")).collect();
    all.extend((0..12).map(|at| format!("vm-{at}")));
    let chunks = chunks(&all);
    // Forty checks; five checks and eight VM tests, weighing 37; four
    // VM tests.
    assert_eq!(sizes(&chunks), [40, 13, 4]);
    assert_eq!(begin_order(&chunks), [1, 2, 0]);
}

#[test]
fn no_work_is_no_answers() {
    let answered = each_at_once(&[] as &[usize], AT_ONCE, || true, |item| Ok::<_, ()>(*item));
    assert_eq!(answered, Ok(vec![]));
}

#[test]
fn no_checks_need_no_evaluation() {
    assert_eq!(chunks(&[]), [] as [&[std::string::String]; 0]);
}

#[test]
fn a_chunk_names_each_of_its_checks() {
    let function = selecting(&names(&["a", "vm-b.c+d_e"])).expect("good names");
    assert!(function.contains(r#"["a" "vm-b.c+d_e"]"#), "{function}");
}

#[test]
fn a_name_nix_would_read_as_code_is_refused() {
    for name in ["a\" ++ builtins.abort \"", "", "a b"] {
        assert!(selecting(&names(&["fine", name])).is_err(), "{name:?}");
    }
}

#[test]
fn the_first_run_evaluates_and_keeps_what_it_found() {
    let scratch = Scratch::new("first");
    let path = scratch.join("kept").join("abc-x86_64-linux.json");
    let found = kept(&path, || {
        Ok(derivations(&[("a", Some("a.drv")), ("broken", None)]))
    });
    assert_eq!(
        found,
        Ok(derivations(&[("a", Some("a.drv")), ("broken", None)]))
    );
    assert!(
        path.exists(),
        "what it found wasn't kept at {}",
        path.display()
    );
    assert!(
        !path.with_extension("writing").exists(),
        "the half-written copy beside {} was left behind",
        path.display()
    );
}

#[test]
fn a_later_run_reads_what_was_kept_without_evaluating() {
    let scratch = Scratch::new("later");
    let path = scratch.join("abc-x86_64-linux.json");
    kept(&path, || Ok(derivations(&[("a", Some("a.drv"))]))).expect("kept");
    let found = kept(&path, || panic!("it evaluated again"));
    assert_eq!(found, Ok(derivations(&[("a", Some("a.drv"))])));
}

#[test]
fn a_copy_cut_short_is_evaluated_again_and_kept_whole() {
    let scratch = Scratch::new("cut");
    fs::create_dir_all(&scratch).expect("scratch made");
    let path = scratch.join("abc-x86_64-linux.json");
    fs::write(&path, r#"{"a":"a.d"#).expect("cut copy written");
    assert_eq!(read_kept(&path), Ok(None));
    assert!(
        !path.exists(),
        "the cut copy at {} was left",
        path.display()
    );
    // A cut through a character leaves bytes that aren't text at all.
    fs::write(&path, b"{\"a\":\"\xc3").expect("cut copy written");
    assert_eq!(read_kept(&path), Ok(None), "a cut through a character");
    assert!(!path.exists(), "a cut through a character was left");
    fs::write(&path, r#"{"a":"a.d"#).expect("cut copy written");
    let found = kept(&path, || Ok(derivations(&[("a", Some("a.drv"))])));
    assert_eq!(found, Ok(derivations(&[("a", Some("a.drv"))])));
    assert_eq!(
        read_kept(&path),
        Ok(Some(derivations(&[("a", Some("a.drv"))])))
    );
}

#[test]
fn runs_wanting_one_commit_at_once_evaluate_it_once() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let scratch = Scratch::new("at-once");
    let path = scratch.join("abc-x86_64-linux.json");
    let evaluations = AtomicUsize::new(0);
    let found: Vec<_> = thread::scope(|scope| {
        let runs: Vec<_> = (0..4)
            .map(|_| {
                scope.spawn(|| {
                    kept(&path, || {
                        evaluations.fetch_add(1, Ordering::SeqCst);
                        // Long enough that the other runs arrive while
                        // this one holds the lock.
                        thread::sleep(std::time::Duration::from_millis(200));
                        Ok(derivations(&[("a", Some("a.drv"))]))
                    })
                })
            })
            .collect();
        runs.into_iter()
            .map(|run| run.join().expect("ran"))
            .collect()
    });
    assert_eq!(evaluations.load(Ordering::SeqCst), 1);
    assert!(
        found
            .iter()
            .all(|found| *found == Ok(derivations(&[("a", Some("a.drv"))]))),
        "a run didn't get the one evaluation's checks: {found:?}"
    );
}

#[test]
fn a_run_that_waits_for_anothers_evaluation_says_so_while_it_waits() {
    // A keep gives way to gates, but not to one that waits for the
    // record it evaluates, which holds the gates' lock while it waits.
    let scratch = Scratch::new("awaited");
    let path = scratch.join("abc-x86_64-linux.json");
    let mut waited_on = false;
    let found = thread::scope(|scope| {
        kept(&path, || {
            let other = scope.spawn(|| kept(&path, || panic!("it evaluated again")));
            // The other run says it waits within moments of starting;
            // a while allows for a loaded machine, and the case fails
            // rather than waits on where it never says so.
            waited_on = crate::scratch::soon(|| {
                crate::gating::awaited() && crate::gating::is_awaited(&path)
            });
            drop(other);
            Ok(derivations(&[("a", Some("a.drv"))]))
        })
    });
    assert_eq!(found, Ok(derivations(&[("a", Some("a.drv"))])));
    assert!(
        waited_on,
        "a run waited a while for a record this one evaluated and was never seen to"
    );
    // A program another test starts meanwhile holds a copy of the
    // marker's file until it runs, and the lock with it, so it's let go
    // once that copy is.
    let let_go = crate::scratch::soon(|| !crate::gating::is_awaited(&path));
    assert!(
        let_go,
        "the record was still seen awaited a while after the run that waited had it"
    );
}

#[test]
fn an_evaluation_that_fails_keeps_nothing() {
    let scratch = Scratch::new("failed");
    let path = scratch.join("abc-x86_64-linux.json");
    assert_eq!(kept(&path, || Err("no".to_owned())), Err("no".to_owned()));
    assert!(
        !path.exists(),
        "a failed evaluation was kept at {}",
        path.display()
    );
}

#[test]
fn a_commits_derivations_are_kept_by_commit_and_system() {
    assert_eq!(
        keeping(Path::new("/cache"), "abc", "x86_64-linux"),
        Path::new("/cache/changed-checks/abc-x86_64-linux.json")
    );
}
