//! The cases of what a round that ended hands the next: its head is
//! the next round's base whatever it came to, and what it left red,
//! unrun, unheard or unpassed at a folder's gate runs at the next
//! round's head beside what main moved.

use super::*;

/// A head after `merges`, the last of them, that moved `moved`.
fn at(head: &str, merges: &str, moved: &str) -> Stand {
    Stand {
        head: head.into(),
        merges: names(merges),
        changed: changed(moved),
        ..Stand::default()
    }
}

/// The round at `h`, which moved vm-a, ends red: vm-a fails twice.
fn red_at_h(state: &State) {
    let world = at("h", "h", "vm-a").exits("h", "vm-a", &[1, 1]);
    assert_eq!(
        round(&world, state, "s"),
        Ok(Round::Failed("h".into())),
        "the round at h, where vm-a fails twice, didn't fail"
    );
}

/// The runs no builder takes, as often as a run is sent.
fn no_builder() -> Vec<i32> {
    vec![UNSENT; SENDS as usize]
}

#[test]
fn a_test_left_red_and_untouched_since_runs_at_the_next_head_until_it_passes() {
    // 17 December: a round that ended red kept its base, and the next
    // ran all main had moved since it, some 470 checks. The base moves
    // now, so what was left red is all that is owed again.
    let state = state("carried-red");
    red_at_h(&state);
    let still = at("i", "h i", "vm-b").exits("i", "vm-a", &[1, 1]);
    let came = round(&still, &state, "s");
    assert_eq!(
        (came, state.heads().0.as_deref(), green(&state)),
        (Ok(Round::Failed("i".into())), Some("i"), Value::Null),
        "a head no merge moved vm-a at passed its round with vm-a red still, or isn't the \
         next round's base, or was said green: {}",
        said(&state)
    );
    assert_eq!(
        (told(&state, "failed").len(), built_at(&still, "i").len()),
        (1, 3),
        "a test red already was searched for a merge again, or the round ran more than \
         vm-b once and vm-a twice at i: {:?}",
        still.built()
    );
    let mended = at("j", "h i j", "vm-c");
    let came = round(&mended, &state, "s");
    assert_eq!(
        (came, built_at(&mended, "j"), green(&state)),
        (
            Ok(Round::Passed("j".into())),
            names("vm-a vm-c"),
            json!("j")
        ),
        "a head vm-a passes at didn't run it, or didn't pass, or isn't green: {}",
        said(&state)
    );
    let after = at("k", "h i j k", "vm-d");
    assert_eq!(
        (round(&after, &state, "s"), built_at(&after, "k")),
        (Ok(Round::Passed("k".into())), names("vm-d")),
        "a test that passed where it was handed to was run at the head after too"
    );
}

#[test]
fn a_round_cut_short_is_begun_again_with_the_whole_of_what_it_was_handed() {
    // Nothing is taken as judged that didn't end: what a round was
    // handed stays kept until it ends, so one no builder took a test
    // of, or a restart cut, begins again with all of it.
    let state = state("carried-cut");
    red_at_h(&state);
    let cut = at("i", "h i", "").exits("i", "vm-a", &no_builder());
    assert_eq!(
        round(&cut, &state, "s"),
        Ok(Round::Unfinished("i".into())),
        "a round no builder took its handed test in ended, or wasn't handed it"
    );
    let again = at("n", "h i n", "").exits("i", "vm-a", &[1, 1]);
    let ended = round(&again, &state, "s");
    assert_eq!(
        (ended, built_at(&again, "i")),
        (Ok(Round::Failed("i".into())), names("vm-a vm-a")),
        "a round begun again at the head it was cut at didn't run what it was handed there"
    );
}

#[test]
fn green_moves_only_once_what_a_round_was_handed_passed_too() {
    let state = state("carried-green");
    red_at_h(&state);
    let waits = at("i", "h i", "vm-b").exits("i", "vm-a", &no_builder());
    assert_eq!(
        (round(&waits, &state, "s"), green(&state)),
        (Ok(Round::Unfinished("i".into())), Value::Null),
        "a head whose own tests passed was called good or green with a handed test unrun"
    );
    let passes = at("i", "h i", "vm-b");
    assert_eq!(
        (round(&passes, &state, "s"), green(&state)),
        (Ok(Round::Passed("i".into())), json!("i")),
        "a head whose own tests and handed test all passed isn't green: {}",
        said(&state)
    );
}

#[test]
fn a_test_that_fails_behind_its_round_runs_in_the_round_that_reads_it() {
    // A test behind its round ends after it, so the round's end never
    // heard it: the next round reads the record of the head it ran at.
    let state = long("carried-behind");
    let world = long_at("h").exits("h", "vm-long", &[1, 1]);
    assert_eq!(
        round(&world, &state, "s"),
        Ok(Round::Passed("h".into())),
        "a round whose long test fails behind it didn't pass"
    );
    let next = at("i", "h i", "vm-b").exits("i", "vm-long", &[1, 1]);
    assert_eq!(
        (round(&next, &state, "s"), built_at(&next, "i")),
        (Ok(Round::Failed("i".into())), names("vm-b vm-long vm-long")),
        "a test that failed twice behind the round before wasn't run in this one, at its \
         head, though no merge moved it"
    );
}

#[test]
fn a_test_still_unheard_behind_an_earlier_round_is_carried_and_run_nowhere_twice() {
    let state = long("carried-unheard");
    let world = long_at("h");
    let settler = Settler::new(&world, &state);
    let first = round_beside(&world, &state, "s", &settler);
    let next = at("i", "h i", "vm-b");
    let second = round_beside(&next, &state, "s", &settler);
    let behind = crate::watch::handed::read(&state).behind;
    let behind: Vec<(String, String)> = behind
        .into_iter()
        .map(|test| (test.name, test.from))
        .collect();
    assert_eq!(
        (first, second, built_at(&next, "i"), behind),
        (
            Ok(Round::Passed("h".into())),
            Ok(Round::Passed("i".into())),
            names("vm-b"),
            vec![("vm-long".to_owned(), "h".to_owned())]
        ),
        "a test whose run behind h hasn't ended was run at i as well, or is carried no more"
    );
}

#[test]
fn a_test_no_builder_took_is_searched_from_the_base_it_first_belonged_to() {
    // The round at h ended red on vm-b with vm-a unrun: where vm-a
    // fails at i, what broke it lies between s and i, not h and i.
    let state = state("carried-since");
    let first = at("h", "a h", "vm-a vm-b");
    let first = first.exits("h", "vm-a", &no_builder());
    let first = first.exits("h", "vm-b", &[1, 1]);
    assert_eq!(
        round(&first, &state, "s"),
        Ok(Round::Failed("h".into())),
        "the round at h, where vm-b fails twice, didn't fail"
    );
    let next = at("i", "a h i", "").exits("i", "vm-a", &[1, 1]);
    let ended = round(&next, &state, "s");
    let searched = next.ranges.lock().unwrap().clone();
    assert_eq!(
        (ended, searched.contains(&("s".to_owned(), "i".to_owned()))),
        (Ok(Round::Failed("i".into())), true),
        "a test first run at i, handed unrun from the round that compared s with h, wasn't \
         searched for from s: {searched:?}"
    );
}

#[test]
fn a_main_after_one_refused_owes_what_that_one_left_though_the_list_was_thinned() {
    // The refused head took gate-b off the list and is the next
    // round's base: gate-b is owed still, by the list that named it,
    // and what passed at the refused head isn't run again for it.
    let state = state("gate-kept");
    let refused = Stand {
        missing: vec![("h".into(), "gate-b".into())],
        ..folded_at("h")
    };
    assert_eq!(
        round(&refused, &state, "s"),
        Ok(Round::Failed("h".into())),
        "the first main, with no check of gate-b, wasn't refused"
    );
    let next = Stand {
        head: "i".into(),
        merges: names("h i"),
        folder_moved: vec![("s".into(), "i".into()), ("h".into(), "i".into())],
        texts: vec![listing("h", "gate-a")],
        missing: vec![("i".into(), "gate-b".into())],
        ..Stand::default()
    };
    assert_eq!(
        (round(&next, &state, "s"), built_at(&next, "i")),
        (Ok(Round::Failed("i".into())), names("gate-a")),
        "a main after a refused one passed with the name that one left unpassed no check \
         still, or didn't run what its own base's list names"
    );
    let mended = Stand {
        head: "j".into(),
        merges: names("h i j"),
        folder_moved: vec![("s".into(), "j".into())],
        ..Stand::default()
    };
    assert_eq!(
        (round(&mended, &state, "s"), built_at(&mended, "j")),
        (Ok(Round::Passed("j".into())), names("gate-b")),
        "a main with a check of the name left unpassed didn't run it alone, or didn't pass"
    );
    assert_eq!(
        left_of_gates(&state),
        Vec::new(),
        "a round that passed what it was handed of a gate handed it on again"
    );
}

#[test]
fn a_state_an_older_build_left_is_taken_up_as_it_stands_with_nothing_handed() {
    // Until 18 December a round a gate refused kept its base, and no
    // file said what a round left: the first round of this build
    // compares from that base, as the older one would have.
    let state = state("carried-older");
    state.set_heads("s", "h").unwrap();
    let world = at("i", "h i", "vm-a");
    assert_eq!(
        (round(&world, &state, "s"), built_at(&world, "i")),
        (Ok(Round::Passed("i".into())), names("vm-a")),
        "a state with a kept base and no handed file wasn't taken up as it stands"
    );
    let log = said(&state);
    assert!(
        log.contains("comparing s with i"),
        "the first round of this build didn't compare from the base the older one kept: {log}"
    );
}

#[test]
fn a_handed_file_that_doesnt_read_hands_nothing_and_says_so() {
    let state = state("carried-unread");
    fs::write(state.root.join("handed.json"), "{").unwrap();
    let world = at("h", "h", "vm-a");
    let ended = round(&world, &state, "s");
    let log = said(&state);
    assert_eq!(
        (ended, log.contains("handed.json doesn't read")),
        (Ok(Round::Passed("h".into())), true),
        "a file the net can't read stopped the round, or was taken for nothing unsaid: {log}"
    );
}
