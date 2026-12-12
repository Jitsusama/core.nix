//! A worker's README that a look would read nothing of, as its link
//! refuses it: what the quest's sessions are told where it also takes
//! off the mark that keeps documents home, the bound to the byte, a
//! first line of dashes and blanks, and what the log says of one not
//! taken and then put beside on one link.

use super::*;

// A README whose first line a look reads no end of holds no
// front matter, so over a README here that holds the mark keeping
// the quest's documents home it always takes the mark off too:
// the quest's sessions are told of each.
#[test]
fn a_readme_that_drops_the_mark_for_a_first_line_too_long_is_told_of_as_both() {
    let marked = readme_marked("documents: home\n", "");
    let (skiff, kestrel, mut near, mut far) = lent_marked(&marked);
    near.findings();
    kestrel.write(
        "README.md",
        &format!("{}\n# A Quest\n", "x".repeat(1 << 20)),
    );
    talked_out(&mut near, &mut far);
    assert!(
        skiff.read("README.md").as_deref() == Some(marked.as_str()),
        "this machine's README stands, with its mark"
    );
    let told: Vec<String> = (near.findings().into_iter())
        .map(|draft| draft.text)
        .collect();
    let of = |words: &str| told.iter().filter(|text| text.contains(words)).count();
    assert_eq!(
        (
            of("without the mark that keeps"),
            of("end that line sooner")
        ),
        (1, 1),
        "the quest's sessions are told once of the mark and once of the line: {told:?}"
    );
}

// What a look reads, to the byte: a worker's README of exactly
// that length with no line's end is taken, and one a byte
// longer, with no line's end among the bytes a look reads, is
// put beside this machine's own, whether its one line's end is
// its last byte or it holds none.
#[test]
fn a_workers_readme_a_byte_past_what_a_look_reads_with_no_line_end_in_that_goes_beside() {
    let stood = readme_of(std::slice::from_ref(&session_of("old", "skiff")));
    let lands = |sent: &str| {
        let (skiff, tern, mut near, mut far) = lent("tern", &stood, &journey_of(&[]));
        talk(&mut near, &mut far);
        tern.write("README.md", sent);
        talked_out(&mut near, &mut far);
        let here = skiff.read("README.md");
        let beside = skiff.read(&theirs_beside("README.md", "tern"));
        let taken = here.as_deref() == Some(sent);
        let kept = here.as_deref() == Some(stood.as_str());
        let beside = beside.as_deref() == Some(sent);
        assert!(
            (taken && !beside) || (kept && beside),
            "this machine's README is the worker's, or its own with the worker's beside \
             it: taken {taken}, kept {kept}, beside {beside}"
        );
        taken
    };
    let line = "x".repeat(1 << 20);
    assert!(
        lands(&line),
        "the control: one of just what a look reads, taken"
    );
    let ended = format!("{line}\n");
    assert_eq!(
        ended.len(),
        (1 << 20) + 1,
        "one byte past what a look reads"
    );
    assert!(
        !lands(&ended),
        "its line's end the one byte past: put beside"
    );
    assert!(
        !lands(&format!("{line}x")),
        "and so is one of that length with no line's end at all"
    );
}

// A first line of three dashes and blanks that runs past what a
// look reads is both an open front matter and a line with no
// end in what a look reads. It is refused as the first, whose
// wait's words name the bound asked of it: ended within what a
// look reads and yet past the 262,144 bytes a worker's front
// matter closes in, that line would still land it open.
#[test]
fn dashes_and_blanks_past_what_a_look_reads_are_refused_as_an_open_front_matter() {
    const BEGAN: &str = "QEST-20261015-TERNQS";
    let skiff = Machine::new("skiff");
    let tern = Machine::new("tern");
    let open = format!(
        "---{}\nid: {BEGAN}\n---\n# Begun there\n",
        " ".repeat(1 << 20)
    );
    shared(&tern, BEGAN, &open);
    let mut near = skiff.exchange(&tern).for_worker();
    let mut far = tern.exchange(&skiff);
    talked_out(&mut near, &mut far);
    let (files, why) = near.waiting_on();
    assert_eq!(files, 1, "the control: not taken, and waited on: {why:?}");
    assert!(
        why.iter()
            .any(|quest| quest.contains("closing its front matter")),
        "the wait is for its front matter: {why:?}"
    );
    assert!(
        !why.iter()
            .any(|quest| quest.contains("ending that line sooner")),
        "and not for its first line: {why:?}"
    );
}

// The log says a refusal once a link a quest for each reason, and
// once more for the other of put beside and not taken: a README
// not taken where this machine holds none is refused again once
// both ends hold one README, each by a road of its own, and the
// worker changes its own. It then goes beside this machine's,
// which stands, and the log says that too.
#[test]
fn a_readme_not_taken_and_then_put_beside_on_one_link_is_logged_as_each() {
    const BEGAN: &str = "QEST-20261015-TERNQS";
    const OPEN: &str = "whose front matter, as it would land here, isn't closed within";
    let skiff = Machine::new("skiff");
    let tern = Machine::new("tern");
    let open = |body: &str| {
        format!(
            "---\nid: {BEGAN}\npad: {}\n---\n# {body}\n",
            "x".repeat(1 << 18)
        )
    };
    shared(&tern, BEGAN, &open("Begun there"));
    let mut near = skiff.exchange(&tern).for_worker();
    let mut far = tern.exchange(&skiff);
    let before = said_holding(OPEN).len();
    talked_out(&mut near, &mut far);
    let said = said_holding(OPEN);
    assert_eq!(said.len(), before + 1, "the control: said once: {said:?}");
    assert!(
        said.last()
            .is_some_and(|line| line.contains("holds no README of that quest")),
        "as one not taken: {said:?}"
    );

    // Each end comes to hold the same README by a road of its
    // own, so the worker's next is a change to this machine's.
    put(
        &skiff.places.quests,
        &format!("{BEGAN}/README.md"),
        "# Kept here\n",
    );
    put(
        &tern.places.quests,
        &format!("{BEGAN}/README.md"),
        "# Kept here\n",
    );
    talked_out(&mut near, &mut far);
    assert_eq!(
        said_holding(OPEN).len(),
        before + 1,
        "the control: a README both hold is refused for nothing"
    );
    put(
        &tern.places.quests,
        &format!("{BEGAN}/README.md"),
        &open("Said again"),
    );
    talked_out(&mut near, &mut far);
    let said = said_holding(OPEN);
    assert_eq!(said.len(), before + 2, "said once more: {said:?}");
    assert!(
        said.last()
            .is_some_and(|line| line.ends_with("and is put beside")),
        "as one put beside: {said:?}"
    );
    let here = |name: &str| fs::read_to_string(skiff.places.quests.join(BEGAN).join(name)).ok();
    assert!(
        here("README.md").as_deref() == Some("# Kept here\n")
            && here(&theirs_beside("README.md", "tern")) == Some(open("Said again")),
        "this machine's stands, and the worker's is beside it"
    );
}
