//! That each refusal of the landing end is one line a person reads
//! whole: under 240 characters whatever names and figures fill it,
//! and opening with the machine that refuses.

use super::super::refusals::{self, MOST, short};
use super::super::unsent;

#[test]
fn every_refusal_stays_under_its_bound_with_the_longest_names_and_figures() {
    // Longer than any name a machine, a quest or a session bears.
    let here = format!("tern-{}", "n".repeat(250));
    let from = format!("kestrel-{}", "l".repeat(250));
    let quest = format!("QEST-20261216-{}", "A".repeat(250));
    let file = format!("{}.scratch.9999.tar", "0193-ab".repeat(40));
    let why = "No space left on device (os error 28) ".repeat(20);
    let all = u64::MAX;
    let said = [
        refusals::no_line(&here),
        refusals::no_done_file(&here, &from, &file),
        refusals::disk_first(&here, (all - 1, all), (all, all)),
        refusals::disk_each(&here, &file, (all - 1, all), all),
        refusals::a_link(&here, &quest),
        refusals::not_owned(&here, &quest),
        refusals::all_taken(&here),
        refusals::one_a_pair(&here, &from),
        refusals::not_there(&here, &file, all),
        refusals::another_sum(&here, &file),
        refusals::unwritten(&here, &file, &why),
    ];

    let opens = short(&here, 36);
    for words in said {
        let many = words.chars().count();
        assert!(many < MOST, "{many} characters: {words}");
        assert!(
            words.starts_with(&opens),
            "it opens with its machine: {words}"
        );
        assert!(!words.contains('\n'), "one line: {words}");
    }
}

#[test]
fn every_word_a_part_is_unsent_in_stays_under_the_bound_with_the_longest_names() {
    let here = format!("kestrel-{}", "l".repeat(250));
    let to = format!("tern-{}", "n".repeat(250));
    let session = "0193-ab".repeat(40);
    let file = format!("{session}.scratch.9999.tar");
    let why = "Input/output error (os error 5) ".repeat(20);
    let all = u64::MAX;
    let said = [
        unsent::old_node(&to),
        unsent::unproved(&to),
        unsent::by_program(&to),
        unsent::no_way(&to),
        unsent::no_parts_said(&here, &session),
        unsent::another_length(&here, &file, all, all),
        unsent::unread(&here, &file, &why),
        unsent::ended_often(&to, &file),
        unsent::chunk_refused(&to, &file),
    ];

    for words in said {
        let many = words.chars().count();
        assert!(many < MOST, "{many} characters: {words}");
        assert!(!words.contains('\n'), "one line: {words}");
    }
    assert_eq!(
        unsent::ended_often("tern", "0193-ab.scratch.1.tar"),
        "the bulk stream to tern ended 5 times with no more of 0193-ab.scratch.1.tar staged; \
         see that tern is in reach and carry again, which goes on from what is staged"
    );
    assert_eq!(
        unsent::old_node("tern"),
        "tern's node is from before the bulk ask, so no part crosses to it; update tern's node \
         and carry again"
    );
}

#[test]
fn a_name_past_its_bound_is_said_by_its_two_ends() {
    assert_eq!(short("tern", 36), "tern", "a name within it whole");
    assert_eq!(
        short("0193-ab-0193-ab.scratch.12.tar", 20),
        "0193-ab-0..ch.12.tar",
        "its start and its end, so a part's number is still read"
    );
    assert_eq!(short("skiff", 4).chars().count(), 4);
}
