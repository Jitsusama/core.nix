//! A pass that fails at a step: what it is failed in, and that no
//! later step is taken for it. A node's refusal is said in the
//! node's own words, and these hands' own name a machine first, end
//! on a way and stay under their bound whatever fills them.

use super::super::{Asked, Laid, Outcome, Unpacked, pass, refusals};
use super::{Told, asked, fared, laid, named, packed};

/// The outcome of a pass over `road`, as failed, and its words.
fn failed(road: &mut Told) -> String {
    match pass(road, &asked()) {
        Outcome::Failed(why) => why,
        other => panic!("the pass ended {other:?} where it was to fail"),
    }
}

#[test]
fn a_harness_that_packs_no_pass_fails_it_in_its_words_and_nothing_is_asked_of_the_node() {
    let mut road = Told::packing([Err(Unpacked {
        why: "No pass of 0193-ab's scratch was written: its parts couldn't be written".to_owned(),
        whole_next: false,
    })]);

    let why = failed(&mut road);

    assert_eq!(
        why,
        "skiff packed no pass ahead of 0193-ab: No pass of 0193-ab's scratch was written: its \
         parts couldn't be written; ask for it again, or carry the session with no pass",
        "a pass the harness didn't pack is said otherwise"
    );
    assert_eq!(road.did(), "pack", "a pass never packed is taken further");
}

#[test]
fn a_bind_the_node_refuses_fails_the_pass_in_the_nodes_words_and_nothing_is_sent() {
    let refusal = "skiff binds no pass ahead of 0193-ab to tern: tern holds its most hyphae on \
                   skiff's word; ask again once one of them landed";
    let mut road = Told::packing([packed(3, 1)]);
    road.binds = Err(refusal.to_owned());

    let why = failed(&mut road);

    assert_eq!(why, refusal, "the node's refusal is said in other words");
    assert_eq!(
        road.did(),
        "pack, bind",
        "a pass the node bound to no machine is sent or laid"
    );
}

#[test]
fn a_send_the_node_refuses_fails_the_pass_in_the_nodes_words_and_nothing_is_laid() {
    let refusal = "skiff sends no pass ahead of 0193-ab to tern: no ahead file of it here \
                   stands at that pass, bound there; send it ahead again and ask again";
    let mut road = Told::packing([packed(3, 1)]);
    road.sends = [Err(refusal.to_owned())].into();

    let why = failed(&mut road);

    assert_eq!(why, refusal, "the node's refusal is said in other words");
    assert_eq!(
        road.did(),
        "pack, bind, send 3",
        "a pass the node sent none of is looked at or laid"
    );
}

#[test]
fn a_part_refused_fails_the_pass_in_the_words_it_was_given_up_in_and_nothing_is_laid() {
    let refusal = "tern takes no part of this size: its disk would pass 63 hundredths; free \
                   room on tern and carry again";
    let mut road = Told::packing([packed(3, 2)]);
    let mut given_up = fared(3, 2, 0, false);
    given_up.refused = Some(refusal.to_owned());
    road.sends = [Ok(vec![fared(3, 1, 0, false), fared(3, 2, 0, false)])].into();
    road.looks = [Ok(vec![fared(3, 1, 300, true), given_up])].into();

    let why = failed(&mut road);

    assert_eq!(why, refusal, "a part's refusal is said in other words");
    assert_eq!(
        road.did(),
        "pack, bind, send 3, wait moved, fared 3",
        "a pass with a part refused is waited on further, or laid"
    );
}

#[test]
fn a_lay_the_node_refuses_fails_the_pass_in_its_words_and_nothing_is_kept() {
    let refusal = "skiff reaches tern by no link now, so no pass was asked laid there; ask \
                   again once a link holds";
    let mut road = Told::packing([packed(4, 0)]);
    road.lays = [Err(refusal.to_owned())].into();

    let why = failed(&mut road);

    assert_eq!(why, refusal, "the node's refusal is said in other words");
    assert_eq!(
        road.did(),
        "pack, bind, lay",
        "a pass never laid is kept as landed"
    );
}

#[test]
fn a_landing_that_lays_none_fails_the_pass_in_its_words_and_it_isnt_kept_or_packed_again() {
    let mut road = Told::packing([packed(4, 0)]);
    road.lays = [Ok(Laid {
        pass: None,
        whole_next: false,
        why: Some("another process lays a pass of this session's".to_owned()),
        ..Laid::default()
    })]
    .into();

    let why = failed(&mut road);

    assert_eq!(
        why,
        "tern laid no pass 4 of 0193-ab: another process lays a pass of this session's; ask \
         for it again, or carry the session with no pass",
        "a pass the landing didn't lay is said otherwise"
    );
    assert_eq!(
        road.did(),
        "pack, bind, lay",
        "a pass the landing didn't lay is kept as landed, or packed again"
    );
}

#[test]
fn a_landing_that_says_another_pass_stands_fails_the_pass_and_it_isnt_kept() {
    let mut road = Told::packing([packed(4, 0)]);
    road.lays = [laid(3)].into();

    let why = failed(&mut road);

    assert_eq!(
        why,
        "tern says pass 3 of 0193-ab stands there, not pass 4, which skiff sent; ask for it \
         again, or carry the session with no pass",
        "a landing that laid another pass is said otherwise"
    );
    assert_eq!(
        road.did(),
        "pack, bind, lay",
        "a pass the landing doesn't say stands is kept as landed"
    );
}

#[test]
fn a_harness_that_keeps_no_pass_as_landed_fails_it_though_the_landing_laid_it() {
    let mut road = Told::packing([packed(3, 1)]);
    road.names = Ok(vec![named(3, 1)]);
    road.sends = [Ok(vec![fared(3, 1, 300, true)])].into();
    road.lays = [laid(3)].into();
    road.keeps = Err("Pass 3 is none this machine sent tern of 0193-ab's scratch.".to_owned());

    let why = failed(&mut road);

    assert_eq!(
        why,
        "skiff's harness kept no pass 3 of 0193-ab as landed: Pass 3 is none this machine \
         sent tern of 0193-ab's scratch.; ask for it again, or carry the session with no pass",
        "a pass the harness didn't keep as landed is said to stand"
    );
}

// Each of these hands' own refusals names a machine first, ends on
// the way and stays under its bound, whatever names and words fill
// it: the longest a machine and a session go by, the highest number
// and words past any bound.
#[test]
fn each_refusal_of_the_hands_names_a_machine_first_ends_on_a_way_and_keeps_its_bound() {
    let here = "h".repeat(64);
    let of = Asked {
        quest: "q".repeat(64),
        session: "s".repeat(64),
        to: "t".repeat(64),
    };
    let long = "why ".repeat(200);
    let most = u64::MAX;
    // A name of 64 is said by its two ends, 36 characters in all.
    let ends = |letter: &str| format!("{0}..{0}", letter.repeat(17));
    let (from_here, from_there) = (ends("h"), ends("t"));
    let each = [
        (refusals::unpacked(&here, &of, &long), &from_here),
        (refusals::unlaid(&of, most, &long), &from_there),
        (
            refusals::another_laid(&here, &of, (most, most)),
            &from_there,
        ),
        (refusals::another_pass(&here, &of, most), &from_there),
        (refusals::stood_still(&here, &of, most), &from_here),
        (refusals::unkept(&here, &of, most, &long), &from_here),
        (refusals::unnamed(&here, &of, most), &from_here),
        (refusals::in_hand(&here, &of), &from_here),
        (refusals::broke_off(&here, &of), &from_here),
    ];
    for (refusal, machine) in each {
        let length = refusal.chars().count();
        assert!(
            length < refusals::MOST,
            "a refusal of {length} characters is past its bound: {refusal}"
        );
        assert!(
            refusal.starts_with(machine.as_str()),
            "a refusal names no machine first, by its two ends: {refusal}"
        );
        assert!(
            refusal.ends_with("; ask for it again, or carry the session with no pass"),
            "a refusal ends on no way: {refusal}"
        );
    }
}

// Another program's words are quoted with no control character as
// itself, so none of them starts a line of the log or of an answer.
#[test]
fn a_refusal_quotes_another_programs_words_with_no_control_character_as_itself() {
    let refusal = refusals::unlaid(&asked(), 2, "its folder\nis\tgone\u{1b}[0m");

    assert_eq!(
        refusal,
        "tern laid no pass 2 of 0193-ab: its folder\\nis\\tgone\\u{1b}[0m; ask for it again, \
         or carry the session with no pass",
        "a landing's words reach a refusal with a control character as itself"
    );
}
