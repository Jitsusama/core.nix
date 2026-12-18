//! That each refusal of a bulk stream's two ends is one line a
//! person reads whole: under 240 characters whatever names and
//! figures fill it, the landing end's opening with the machine that
//! refuses, as a node's does that asks no lay; and that the end of
//! a lay a node asked is said by what its code means.

use super::super::refusals::{self, MOST, short};
use super::super::unlaid::{self, End};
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

// A fetch is refused in a sentence that says both machines twice,
// so each is said shorter than where it is said once.
#[test]
fn a_fetch_is_refused_under_the_bound_in_words_that_open_with_the_machine_asked() {
    let here = format!("kestrel-{}", "l".repeat(250));
    let from = format!("tern-{}", "n".repeat(250));
    let session = "0193-ab".repeat(40);

    let words = refusals::no_carry_going(&here, &from, &session);

    let many = words.chars().count();
    assert!(many < MOST, "{many} characters: {words}");
    assert!(
        words.starts_with(&short(&here, 23)),
        "it opens with its machine: {words}"
    );
    assert!(!words.contains('\n'), "one line: {words}");
}

#[test]
fn every_word_a_part_is_unsent_in_stays_under_the_bound_with_the_longest_names() {
    let here = format!("kestrel-{}", "l".repeat(250));
    let to = format!("tern-{}", "n".repeat(250));
    let session = "0193-ab".repeat(40);
    let file = format!("{session}.scratch.9999.tar");
    let why = "Input/output error (os error 5) ".repeat(20);
    let program = format!("moorage-link-{}", "k".repeat(250));
    let all = u64::MAX;
    let said = [
        unsent::old_node(&to),
        unsent::unproved(&to),
        unsent::by_program(&to, &program, u8::MAX),
        unsent::unnamed(&to),
        unsent::old_fetch_node(&to),
        unsent::no_parts_held(&here, &to, &session),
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

// What is said of a provider's program says what was seen of it and
// no more: nothing here reads why it ended, since a program with no
// word for a stream and a far node that can't land one end alike.
#[test]
fn a_way_that_is_a_providers_program_is_given_up_on_in_words_that_end_on_a_way() {
    assert_eq!(
        unsent::by_program("tern", "moorage-link", 64),
        "tern is reached by moorage-link, which ended with code 64 before any of a bulk stream \
         crossed, as a program with no word for one or a node down or older would; carry \
         again, or to a machine linked over SSH"
    );
    assert_eq!(
        unsent::unnamed("tern"),
        "tern is reached by a provider's program its machine has said no name over yet, so no \
         bulk stream is dialled to it; carry again once tern's link stands"
    );
    let fixed = unsent::by_program("", "", 0).chars().count();
    assert!(fixed < 200, "{fixed} characters before a name is said");
}

#[test]
fn every_word_a_send_is_not_taken_in_stays_under_the_bound_and_opens_with_its_machine() {
    let here = format!("kestrel-{}", "l".repeat(250));
    let to = format!("tern-{}", "n".repeat(250));
    let session = "0193-ab".repeat(40);
    let why = "Permission denied (os error 13) ".repeat(20);
    let said = [
        unsent::no_send_said(&here),
        unsent::not_going(&here, &session, &to),
        unsent::in_hand_most(&here),
        unsent::uncounted(&here, &why),
        unsent::none_asked(&here, &session, &to),
        unsent::shares_none(&here),
    ];

    for words in said {
        let many = words.chars().count();
        assert!(many < MOST, "{many} characters: {words}");
        assert!(
            words.starts_with("kestrel-l"),
            "it opens with its machine: {words}"
        );
        assert!(!words.contains('\n'), "one line: {words}");
    }
    assert_eq!(
        unsent::not_going("kestrel", "0193-ab", "tern"),
        "kestrel sends no part of 0193-ab to tern: no carry of it here is marked as going \
         there; carry it there, which marks it, and ask again"
    );
    assert_eq!(
        unsent::uncounted("kestrel", "Permission denied (os error 13)"),
        "kestrel couldn't count a send among what it holds (Permission denied (os error \
         13)), so it sends nothing that could be stopped under; see that folder's owner, \
         group and mode on kestrel and ask again"
    );
    assert_eq!(
        unsent::none_asked("kestrel", "0193-ab", "tern"),
        "kestrel's node holds no send of 0193-ab to tern: none was asked since it started; \
         ask the send again, which goes on from what is staged"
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

#[test]
fn every_word_a_node_asks_no_lay_in_stays_under_the_bound_and_opens_with_its_machine() {
    let here = format!("tern-{}", "n".repeat(250));
    let from = format!("kestrel-{}", "l".repeat(250));
    let session = "0193-ab".repeat(40);
    let said = [
        unlaid::no_landing_said(&here),
        unlaid::shares_none(&here),
        unlaid::not_whole(&here, &from, &session),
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

// The codes are the harness's own, so each is said by what its lay
// did, and every end that leaves the scratch for the session's own
// turn says so. A lay that ended 0 beside parts still lying says
// their count alone: its harness may have kept them on purpose.
#[test]
fn a_lays_end_is_said_by_what_its_code_means_and_who_lays_what_it_left() {
    let own = "so the session's own turn lays";
    let ends = [
        (End::Code(0), "ended 0: laid, or laid already".to_owned()),
        (
            End::Code(75),
            format!("ended 75: not every part had landed as it read them, {own} it"),
        ),
        (
            End::Code(1),
            format!(
                "ended 1: not laid whole, or laid with its record unwritten, {own} what is left"
            ),
        ),
        (End::Code(64), format!("ended 64: asked wrongly, {own} it")),
        (
            End::Code(137),
            format!("ended 137, which this node reads nothing by, {own} it"),
        ),
        (
            End::Left(3),
            "ended 0 with 3 of its parts still lying where they landed".to_owned(),
        ),
        (
            End::ByLife(720),
            format!("was ended by its life of 720 s, {own} what is left"),
        ),
        (
            End::Runs(720),
            "still runs past its life of 720 s, so this node says no more of it and the \
             session's own turn lays what is left"
                .to_owned(),
        ),
        (
            End::NotKept,
            format!("ended, and nothing kept how, {own} what is left"),
        ),
    ];
    for (end, said) in ends {
        assert_eq!(
            unlaid::ended("0193-ab", "tern:abcdefghijklmnop", end, None),
            format!("the lay of 0193-ab's scratch, tern:abcdefghijklmnop, {said}"),
            "a lay that stands as {end:?} is said otherwise"
        );
    }

    let long = format!("pi-carry: lays 0193-ab: \"{}\"", "é".repeat(300));
    let last = unlaid::ended(
        "0193-ab",
        "tern:abcdefghijklmnop",
        End::Code(1),
        Some(&long),
    );
    let said = last.rsplit("; it said last: ").next().unwrap_or_default();
    assert_eq!(
        said,
        format!("\"pi-carry: lays 0193-ab: \\\"{}\"", "é".repeat(107)),
        "a lay's last line isn't said after its end, quoted and cut at 240 bytes"
    );
}
