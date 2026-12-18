//! The quests above a quest a worker writes, as the READMEs on the
//! machine that made it name them, whoever wrote each: the README
//! alone of each is served the worker, a quest it began or one whose
//! README a worker writes among them, as far up as the first quest
//! that doesn't say it is the realm's. Each machine here records
//! the realm `work`, as a node's start does.

use super::*;

mod named_once;
mod read_again;

/// A quest tern began.
const BEGAN: &str = "QEST-20261015-TERNQS";

/// Another quest skiff shares, under none of the others.
const OTHER: &str = "QEST-20261026-IZH11J";

/// The README of [`OTHER`], which names the machines' realm.
const OF_OTHER: &str = "---\nrealm: work\nparent: null\n---\n# Another's\n";

/// A README that names the machines' realm and `above` as the quest
/// above its own, with `more` lines of front matter between them.
fn under(above: &str, more: &str) -> String {
    format!("---\nrealm: work\n{more}parent: {above}\n---\n# Under\n")
}

/// Takes from `machine`'s state the realm it records, leaving it
/// as one whose node never started.
fn no_realm(machine: &Machine) {
    fs::remove_file(machine.places.state.join("realm")).expect("its realm forgotten");
}

/// Puts [`QUEST`] on `skiff` under [`ONE_ABOVE`], and that under
/// [`TWO_ABOVE`], whose README is `top` and whose record holds a
/// journey too, the middle one's README saying `middle` in its front
/// matter.
fn under_two(skiff: &Machine, top: &str, middle: &str) {
    let quests = &skiff.places.quests;
    put(quests, &format!("{TWO_ABOVE}/README.md"), top);
    put(quests, &format!("{TWO_ABOVE}/JOURNEY.md"), "# Journey\n");
    written(skiff, ONE_ABOVE, &under(TWO_ABOVE, middle));
    written(skiff, QUEST, &under(ONE_ABOVE, ""));
}

/// Gives tern a session on [`QUEST`], which `skiff` shares with it,
/// and has the two talk: tern, and each one's end of their link.
fn session_on_tern(skiff: &Machine) -> (Machine, Exchange, Exchange) {
    let tern = Machine::new("tern");
    skiff
        .places
        .offer_to("tern", QUEST, &[])
        .expect("shared with tern");
    skiff
        .places
        .give_a_session("tern", QUEST)
        .expect("a session given");
    let mut near = skiff.exchange(&tern).for_worker();
    let mut far = tern.exchange(skiff);
    talk(&mut near, &mut far);
    (tern, near, far)
}

// A session carried to a worker read none of what orchestrates its
// quest where a worker had begun that quest: its README, a worker's
// from the first, was walked for no quest above.
#[test]
fn a_session_on_a_quest_a_worker_began_is_served_the_readme_alone_above_it() {
    let skiff = Machine::new("skiff");
    under_top(&skiff, TWO_ABOVE, QUEST);
    skiff
        .places
        .begun_beside("osprey", QUEST)
        .expect("marked as a worker's");
    let (tern, _near, _far) = session_on_tern(&skiff);
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "the README its own, a worker's, names above is on the worker"
    );
    for beside in BESIDE_ITS_README {
        assert_eq!(
            there(&tern, TWO_ABOVE, beside),
            None,
            "{beside} of the quest above stays here"
        );
    }
}

#[test]
fn a_gift_under_a_quest_a_worker_began_is_served_each_readme_above_that_one() {
    let skiff = Machine::new("skiff");
    under_two(&skiff, TOP_README, "");
    skiff
        .places
        .begun_beside("osprey", ONE_ABOVE)
        .expect("marked as a worker's");
    let (tern, _near, _far) = session_on_tern(&skiff);
    assert_eq!(
        there(&tern, ONE_ABOVE, "README.md"),
        Some(under(TWO_ABOVE, "")),
        "the quest above, which a worker began, is served"
    );
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "and the one its README, a worker's, names above it"
    );
}

// The known wrong of serving what a worker's README names: a worker
// names what is above a quest it writes, so it reads the README of
// any quest of the realm this machine holds by naming it there.
#[test]
fn a_worker_that_names_a_quest_above_one_it_writes_is_served_that_readme_alone() {
    let skiff = Machine::new("skiff");
    let wren = Machine::new("wren");
    shared(&skiff, QUEST, &under(TWO_ABOVE, ""));
    shared(&skiff, OTHER, OF_OTHER);
    put(
        &skiff.places.quests,
        &format!("{OTHER}/JOURNEY.md"),
        "a day\n",
    );
    skiff
        .places
        .give_to_write("wren", QUEST)
        .expect("given to write");
    let mut near = skiff.exchange(&wren).for_worker();
    let mut far = wren.exchange(&skiff);
    talk(&mut near, &mut far);
    written(&wren, QUEST, &under(OTHER, ""));
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        there(&skiff, QUEST, "README.md"),
        Some(under(OTHER, "")),
        "what the worker wrote of its quest came here"
    );
    assert_eq!(
        there(&wren, OTHER, "README.md").as_deref(),
        Some(OF_OTHER),
        "the README of the quest it named above is on the worker"
    );
    assert_eq!(
        there(&wren, OTHER, "JOURNEY.md"),
        None,
        "and nothing else of that quest"
    );
}

#[test]
fn a_gift_under_a_quest_a_worker_writes_is_served_what_that_readme_names_above() {
    let skiff = Machine::new("skiff");
    under_two(&skiff, TOP_README, "");
    shared(&skiff, OTHER, OF_OTHER);
    let wren = Machine::new("wren");
    skiff
        .places
        .offer_to("wren", ONE_ABOVE, &[])
        .expect("shared with wren");
    skiff
        .places
        .give_to_write("wren", ONE_ABOVE)
        .expect("given to write");
    let mut to_wren = skiff.exchange(&wren).for_worker();
    let mut from_wren = wren.exchange(&skiff);
    talk(&mut to_wren, &mut from_wren);
    written(&wren, ONE_ABOVE, &under(OTHER, ""));
    for _ in 0..3 {
        talk(&mut to_wren, &mut from_wren);
    }
    let (tern, mut near, mut far) = session_on_tern(&skiff);
    talk(&mut near, &mut far);
    assert_eq!(
        there(&tern, ONE_ABOVE, "README.md"),
        Some(under(OTHER, "")),
        "the quest above is served as its writer has it"
    );
    assert!(
        there(&tern, OTHER, "README.md").is_some(),
        "and past it the quest its writer names above it now"
    );
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md"),
        None,
        "not the one that README named before"
    );
}

// A mark made by an older build kept nothing, and where it was the
// only other writer's nothing was kept for the next.
#[test]
fn a_gift_beside_a_writer_that_kept_nothing_is_served_the_readme_above() {
    let skiff = Machine::new("skiff");
    under_top(&skiff, TWO_ABOVE, QUEST);
    let marks = skiff.places.state.join("given/osprey");
    fs::create_dir_all(&marks).expect("a folder of marks");
    fs::write(marks.join(QUEST), "write\n").expect("a mark that kept nothing");
    let wren = Machine::new("wren");
    skiff
        .places
        .give_to_write("wren", QUEST)
        .expect("given to write");
    let mut near = skiff.exchange(&wren).for_worker();
    let mut far = wren.exchange(&skiff);
    talk(&mut near, &mut far);
    assert_eq!(
        there(&wren, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "the READMEs here are walked for it, whoever else writes the quest"
    );
}

// A quest made on a worker has no README on the machine that made
// the worker as that machine first takes it up, so nothing stood
// above it for as long as its gift stood.
#[test]
fn a_quest_a_worker_began_is_served_what_it_names_above_once_its_readme_is_here() {
    let skiff = Machine::new("skiff");
    let tern = Machine::new("tern");
    let quests = &skiff.places.quests;
    put(quests, &format!("{TWO_ABOVE}/README.md"), TOP_README);
    put(quests, &format!("{TWO_ABOVE}/JOURNEY.md"), "# Journey\n");
    shared(&tern, BEGAN, &under(TWO_ABOVE, ""));
    let mut near = skiff.exchange(&tern).for_worker();
    let mut far = tern.exchange(&skiff);
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        there(&skiff, BEGAN, "README.md"),
        Some(under(TWO_ABOVE, "")),
        "the quest the worker began is taken up here"
    );
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "and the README of the quest it names above is on the worker"
    );
    assert_eq!(
        there(&tern, TWO_ABOVE, "JOURNEY.md"),
        None,
        "with nothing else of that quest"
    );
    written(&tern, TWO_ABOVE, "# Rewritten there\n");
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        there(&skiff, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "and what the worker then writes of that README stays there"
    );
}

// A person's stop of a quest is theirs to lift: a worker that names
// the quest above one it writes shares it with no machine again.
#[test]
fn a_quest_a_person_stopped_sharing_is_shared_again_by_no_worker_that_names_it() {
    let skiff = Machine::new("skiff");
    let wren = Machine::new("wren");
    shared(&skiff, QUEST, "---\nparent: null\n---\n# Written there\n");
    shared(&skiff, OTHER, OF_OTHER);
    skiff
        .places
        .ledgers()
        .stop(OTHER)
        .expect("stopped by a person");
    skiff
        .places
        .give_to_write("wren", QUEST)
        .expect("given to write");
    let mut near = skiff.exchange(&wren).for_worker();
    let mut far = wren.exchange(&skiff);
    talk(&mut near, &mut far);
    written(&wren, QUEST, &under(OTHER, ""));
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        there(&skiff, QUEST, "README.md"),
        Some(under(OTHER, "")),
        "what the worker wrote of its quest came here"
    );
    assert!(
        !skiff.places.ledgers().shares(OTHER),
        "the quest it named above stays stopped here"
    );
    assert_eq!(
        there(&wren, OTHER, "README.md"),
        None,
        "and its README is served to the worker by nothing"
    );
}

// The stop is asked as a README above is served, not only as the
// line of what stands above was kept, and it ends the line: the
// quest marked is the nearer of two, and neither is sent again.
#[test]
fn a_quest_above_marked_to_keep_its_documents_home_since_is_served_no_longer() {
    let skiff = Machine::new("skiff");
    under_two(&skiff, TOP_README, "");
    let (tern, mut near, mut far) = session_on_tern(&skiff);
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "the README two above is on the worker"
    );
    written(&skiff, ONE_ABOVE, &under(TWO_ABOVE, "documents: home\n"));
    written(&skiff, TWO_ABOVE, &under("null", ""));
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        there(&tern, ONE_ABOVE, "README.md"),
        Some(under(TWO_ABOVE, "")),
        "marked since, it is sent as it now stands no more"
    );
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "nor is the one above it, which says nothing of the kind"
    );
}

// No README names the realm of a machine that records none: the
// READMEs above are those a machine that records `work` serves.
#[test]
fn a_quest_that_names_a_realm_ends_what_is_served_above_where_none_is_recorded() {
    let skiff = Machine::new("skiff");
    no_realm(&skiff);
    under_two(&skiff, TOP_README, "");
    let (tern, _near, _far) = session_on_tern(&skiff);
    assert!(
        there(&tern, QUEST, "README.md").is_some(),
        "the control: the quest given is on the worker"
    );
    assert_eq!(
        there(&tern, ONE_ABOVE, "README.md"),
        None,
        "and not the one above it, which names a realm this machine records none of"
    );
    assert!(
        skiff.places.above_given("tern", QUEST).is_empty(),
        "no line is kept for the worker"
    );
}

// A machine that records no realm has none a README can name: one
// that names none, or says the key with nothing after it, is no
// more that machine's than one that names a realm.
#[test]
fn a_quest_that_names_no_realm_ends_what_is_served_above_where_none_is_recorded() {
    for top in [
        "---\nparent: null\n---\n# Top\n",
        "---\nrealm:\nparent: null\n---\n# Top\n",
    ] {
        let skiff = Machine::new("skiff");
        no_realm(&skiff);
        written(&skiff, TWO_ABOVE, top);
        written(&skiff, QUEST, &under(TWO_ABOVE, ""));
        let (tern, _near, _far) = session_on_tern(&skiff);
        assert!(
            there(&tern, QUEST, "README.md").is_some(),
            "the control: the quest given is on the worker"
        );
        assert_eq!(
            there(&tern, TWO_ABOVE, "README.md"),
            None,
            "and not the one above it, which names no realm: {top:?}"
        );
        assert!(
            skiff.places.above_given("tern", QUEST).is_empty(),
            "no line is kept for the worker: {top:?}"
        );
    }
}

// A quest that names no realm may be the person's own, on a store
// that holds quests from before any named one: a worker names what
// stands above, so it is served the README of none of those.
#[test]
fn a_quest_that_names_no_realm_ends_what_is_served_above() {
    let skiff = Machine::new("skiff");
    under_two(&skiff, "---\nparent: null\n---\n# Top\n", "");
    let (tern, _near, _far) = session_on_tern(&skiff);
    assert_eq!(
        there(&tern, ONE_ABOVE, "README.md"),
        Some(under(TWO_ABOVE, "")),
        "the quest above, which names this machine's realm, is served"
    );
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md"),
        None,
        "and not the one above that, which names none"
    );
    assert_eq!(
        skiff.places.above_given("tern", QUEST),
        [ONE_ABOVE],
        "the line kept for the worker ends before it"
    );
}

// A line kept before this rule may hold a quest that names no
// realm, and a README may lose its line: neither is served on.
#[test]
fn a_quest_above_left_naming_no_realm_since_is_served_no_longer() {
    let skiff = Machine::new("skiff");
    under_two(&skiff, TOP_README, "");
    let (tern, mut near, mut far) = session_on_tern(&skiff);
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "the README two above is on the worker"
    );
    written(&skiff, TWO_ABOVE, "---\nparent: null\n---\n# Top, since\n");
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "naming no realm since, it is sent as it now stands no more"
    );
}

// What a quest says is asked at each look, so one that names the
// realm again is served again where its line names it still: to a
// worker this machine made too, which heeds what this end knows.
#[test]
fn a_quest_above_that_names_the_realm_again_is_served_from_the_next_look() {
    let skiff = Machine::new("skiff");
    under_two(&skiff, TOP_README, "");
    let (tern, mut near, mut far) = session_on_tern(&skiff);
    (near.made, far.made) = (Made::ByThisEnd, Made::ByTheOther);
    written(&skiff, TWO_ABOVE, "---\nparent: null\n---\n# Top, since\n");
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "the control: naming no realm, it is sent as it now stands no more"
    );
    let again = "---\nrealm: work\nparent: null\n---\n# Top, once more\n";
    written(&skiff, TWO_ABOVE, again);
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(again),
        "naming the realm again, it is served as it now stands"
    );
}

// A worker may ask for a README above between two looks: what the
// quest says is asked of its README as it stands at the ask.
#[test]
fn a_quest_above_left_naming_no_realm_is_sent_to_no_ask_before_the_next_look() {
    let skiff = Machine::new("skiff");
    under_two(&skiff, TOP_README, "");
    let (_tern, mut near, _far) = session_on_tern(&skiff);
    let want = || Say::Want {
        quest: TWO_ABOVE.to_owned(),
        file: README.to_owned(),
        at: None,
    };
    assert!(
        !near.hear(want()).expect("skiff hears").is_empty(),
        "the control: asked for while it names the realm, the README is sent"
    );
    written(&skiff, TWO_ABOVE, "---\nparent: null\n---\n# Top, since\n");
    assert!(
        near.hear(want()).expect("skiff hears").is_empty(),
        "naming no realm since, it is sent to no ask, though no look came between"
    );
}

// A worker's folder that can't be listed says nothing of what is
// kept above for it: what the last look found may say no longer
// that it is the realm's, so a look then serves no README above.
#[test]
fn a_look_that_cant_list_what_is_kept_serves_no_readme_above() {
    let skiff = Machine::new("skiff");
    under_two(&skiff, TOP_README, "");
    let (tern, mut near, mut far) = session_on_tern(&skiff);
    let kept = skiff.places.state.join("siblings/tern");
    fs::remove_dir_all(&kept).expect("its folder taken away");
    std::os::unix::fs::symlink("tern", &kept).expect("a link to itself in its place");
    assert!(
        skiff.places.above_kept_for("tern").is_err(),
        "the control: what is kept for the worker can't be listed"
    );
    assert!(
        near.serves_above(TWO_ABOVE),
        "the control: the last look found the quest served above"
    );
    let want = Say::Want {
        quest: TWO_ABOVE.to_owned(),
        file: README.to_owned(),
        at: None,
    };
    assert!(
        near.hear(want).expect("skiff hears").is_empty(),
        "an ask heard before the next look is sent nothing, what is kept being past asking"
    );
    written(&skiff, TWO_ABOVE, "---\nparent: null\n---\n# Top, since\n");
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);
    assert!(
        !near.serves_above(TWO_ABOVE),
        "the look that couldn't list serves the quest above no longer"
    );
    assert!(
        skiff.places.ledgers().shares(TWO_ABOVE),
        "and its share stands, for the look that can"
    );
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "naming no realm since, it is sent as it now stands no more"
    );
}

#[test]
fn a_quest_that_keeps_its_documents_home_ends_what_is_served_above() {
    let skiff = Machine::new("skiff");
    let home = "---\nrealm: work\nparent: null\ndocuments: home\n---\n# Top\n";
    under_two(&skiff, home, "");
    let (tern, _near, _far) = session_on_tern(&skiff);
    assert_eq!(
        there(&tern, ONE_ABOVE, "README.md"),
        Some(under(TWO_ABOVE, "")),
        "the quest above is served"
    );
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md"),
        None,
        "and not the one above that, which keeps its documents home"
    );
    assert_eq!(
        skiff.places.above_given("tern", QUEST),
        [ONE_ABOVE],
        "the line kept for the worker ends before it"
    );
}

#[test]
fn a_quest_that_names_another_realm_ends_what_is_served_above() {
    let skiff = Machine::new("skiff");
    let anothers = "---\nrealm: play\nparent: null\n---\n# Top\n";
    under_two(&skiff, anothers, "");
    let (tern, _near, _far) = session_on_tern(&skiff);
    assert_eq!(
        there(&tern, ONE_ABOVE, "README.md"),
        Some(under(TWO_ABOVE, "")),
        "the quest above, which names this machine's realm, is served"
    );
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md"),
        None,
        "and not the one above that, which names another"
    );
    assert_eq!(
        skiff.places.above_given("tern", QUEST),
        [ONE_ABOVE],
        "the line kept for the worker ends before it"
    );
}
