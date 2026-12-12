//! A worker's README refused where this machine holds none of the
//! quest, as its worker says it again: on the link that refused it,
//! to a link made again, changed, mended, once this machine holds a
//! README of the quest, and once its ledger keeps a state of one.

use super::*;

/// A quest tern, a worker, began.
const BEGAN: &str = "QEST-20261015-TERNQS";

/// What the log says of a README passed over as one refused before.
const PASSED: &str = "which this machine refused before and doesn't ask for again";

/// A README of [`BEGAN`] whose front matter closes past the 262,144
/// bytes a worker's must close in, with `body`.
fn open(body: &str) -> String {
    format!(
        "---\nid: {BEGAN}\npad: {}\n---\n# {body}\n",
        "x".repeat(1 << 18)
    )
}

/// Skiff's end of a link to tern, a worker, and tern's end of it, made
/// anew as a link made again is.
fn linked(skiff: &Machine, tern: &Machine) -> (Exchange, Exchange) {
    (skiff.exchange(tern).for_worker(), tern.exchange(skiff))
}

/// Has `near` and `far` talk until each has heard the other out, as
/// [`talked_out`] does, answering how often `near` asked for the
/// README of [`BEGAN`] from its start.
fn asked_talking(near: &mut Exchange, far: &mut Exchange) -> usize {
    let asks = |says: &[Say]| {
        let readme = |say: &&Say| {
            matches!(say, Say::Want { quest, file, at: Some(0) | None }
                if quest == BEGAN && file == README)
        };
        says.iter().filter(readme).count()
    };
    let mut asked = 0;
    for _ in 0..4 {
        near.watch.hear_anything();
        far.watch.hear_anything();
        let mut to_far = near.look().expect("near looks");
        let mut to_near = far.look().expect("far looks");
        asked += asks(&to_far);
        for _ in 0..20 {
            if to_near.is_empty() && to_far.is_empty() {
                break;
            }
            let mut next_far = Vec::new();
            for say in to_far.drain(..) {
                next_far.extend(far.hear(say).expect("far hears"));
            }
            let mut next_near = Vec::new();
            for say in to_near.drain(..) {
                next_near.extend(near.hear(say).expect("near hears"));
            }
            asked += asks(&next_near);
            to_near = next_far;
            to_far = next_near;
        }
        assert!(
            to_near.is_empty() && to_far.is_empty(),
            "the two ends never stopped talking"
        );
    }
    asked
}

/// Tern, which began [`BEGAN`] with the README `readme`, one that is
/// refused, and skiff, with skiff's end of the link that asked for
/// that README once and refused it.
fn refused_once(readme: &str) -> (Machine, Machine, Exchange) {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&tern, BEGAN, readme);
    let (mut near, mut far) = linked(&skiff, &tern);
    assert_eq!(
        (asked_talking(&mut near, &mut far), near.waiting()),
        (1, 1),
        "the control: asked for once, refused, and its worker waited on for it"
    );
    (skiff, tern, near)
}

/// Whether what `near` says it waits on holds `words`.
fn waits_saying(near: &mut Exchange, words: &str) -> bool {
    let (_, why) = near.waiting_on();
    why.iter().any(|quest| quest.contains(words))
}

// A README refused where this machine holds none of the quest was
// asked for again each time its worker said it, and a worker says a
// quest whole as a link is made: on 11 December 2026 home saw
// thirty-three links made again in eleven minutes, each of which
// would cross such a README whole, as much as 16 MiB, to be refused
// again. The link made again asks for nothing, waits on the worker
// for the reason the first did, and says so once.
#[test]
fn a_readme_refused_is_not_asked_for_again_by_a_link_made_again() {
    let (skiff, tern, _) = refused_once(&open("Begun there"));
    let before = said_holding(PASSED).len();
    for link in ["a link made again", "and a third"] {
        let (mut near, mut far) = linked(&skiff, &tern);
        assert_eq!(
            (asked_talking(&mut near, &mut far), near.waiting()),
            (0, 1),
            "{link}: not asked for, and its worker waited on as before"
        );
        assert!(
            waits_saying(&mut near, "closing its front matter"),
            "{link}: for the reason it was refused"
        );
    }
    let said = said_holding(PASSED);
    assert_eq!(said.len(), before + 2, "said once a link: {said:?}");
    assert!(
        skiff
            .places
            .quests
            .join(BEGAN)
            .join("README.md")
            .symlink_metadata()
            .is_err(),
        "and nothing of it is written here"
    );
}

// The reason kept is the reason it was refused for: one refused for
// a first line no look reads the end of is waited on for that line
// by a link made again, not for a front matter.
#[test]
fn a_readme_refused_for_its_first_line_is_waited_on_for_that_line_by_a_link_made_again() {
    let long = format!("{}\n# Begun there\n", "x".repeat(1 << 20));
    let (skiff, tern, _) = refused_once(&long);
    let (mut near, mut far) = linked(&skiff, &tern);
    assert_eq!(
        (asked_talking(&mut near, &mut far), near.waiting()),
        (0, 1),
        "not asked for, and its worker waited on"
    );
    assert!(
        waits_saying(&mut near, "ending that line sooner")
            && !waits_saying(&mut near, "closing its front matter"),
        "for its first line, and not for a front matter"
    );
}

// On the link that refused it the same README said again, as a
// worker's node says one whose ask lapsed, is passed over too: no
// ask, the worker waited on still, and one line however often it
// is said.
#[test]
fn a_readme_refused_said_again_on_the_link_that_refused_it_is_passed_over_and_said_once() {
    let readme = open("Begun there");
    let (_skiff, _tern, mut near) = refused_once(&readme);
    let before = said_holding(PASSED).len();
    let said = BTreeMap::from([(README.to_owned(), terns(&readme, 1))]);
    for saying in ["said again", "and once more"] {
        let asked = near.written_by_worker(BEGAN, &said);
        assert_eq!(asked, Vec::new(), "{saying}: not asked for");
        assert_eq!(near.waiting(), 1, "{saying}: its worker is waited on still");
    }
    let lines = said_holding(PASSED);
    assert_eq!(lines.len(), before + 1, "said once on that link: {lines:?}");
}

// Another README is judged anew: one still open is asked for once
// and refused, and it is then the one not asked for again; one
// mended is asked for once and taken.
#[test]
fn a_readme_refused_and_then_changed_is_asked_for_once_more_and_judged_anew() {
    let (skiff, tern, _) = refused_once(&open("Begun there"));
    let (mut near, mut far) = linked(&skiff, &tern);
    assert_eq!(
        asked_talking(&mut near, &mut far),
        0,
        "the same one: not asked for"
    );

    put(
        &tern.places.quests,
        &format!("{BEGAN}/README.md"),
        &open("Open still"),
    );
    assert_eq!(
        (asked_talking(&mut near, &mut far), near.waiting()),
        (1, 1),
        "another, open still, is asked for once and refused"
    );
    let (mut near, mut far) = linked(&skiff, &tern);
    assert_eq!(
        asked_talking(&mut near, &mut far),
        0,
        "and is then the one a link made again doesn't ask for"
    );

    let mended = format!("---\nid: {BEGAN}\n---\n# Mended\n");
    put(&tern.places.quests, &format!("{BEGAN}/README.md"), &mended);
    assert_eq!(
        (asked_talking(&mut near, &mut far), near.waiting()),
        (1, 0),
        "one mended is asked for once, and nothing is waited on"
    );
    assert!(
        fs::read_to_string(skiff.places.quests.join(BEGAN).join("README.md")).ok() == Some(mended),
        "and is taken"
    );
}

// Once this machine holds a README of the quest the worker's goes
// beside it, so the same one said again is asked for, and the
// worker is waited on for it no more.
#[test]
fn a_readme_refused_is_asked_for_once_this_machine_holds_one_to_put_it_beside() {
    let (skiff, tern, _) = refused_once(&open("Begun there"));
    let (mut near, mut far) = linked(&skiff, &tern);
    assert_eq!(
        asked_talking(&mut near, &mut far),
        0,
        "the control: not asked for"
    );

    put(
        &skiff.places.quests,
        &format!("{BEGAN}/README.md"),
        "# Kept here\n",
    );
    let (mut near, mut far) = linked(&skiff, &tern);
    assert_eq!(
        (asked_talking(&mut near, &mut far), near.waiting()),
        (1, 0),
        "asked for once this machine holds a README of the quest, and waited on no more"
    );
    let here = |name: &str| fs::read_to_string(skiff.places.quests.join(BEGAN).join(name)).ok();
    assert!(
        here("README.md").as_deref() == Some("# Kept here\n")
            && here(&theirs_beside("README.md", "tern")) == Some(open("Begun there")),
        "this machine's stands and the worker's is beside it"
    );
}

// So is it asked for where a README was written here since this
// link last looked, which its ledger knows nothing of yet: it is
// the file here that the worker's would go beside, whatever the
// ledger holds.
#[test]
fn a_readme_refused_is_asked_for_once_one_is_written_here_though_no_look_has_seen_it() {
    let readme = open("Begun there");
    let (skiff, _tern, mut near) = refused_once(&readme);
    let said = BTreeMap::from([(README.to_owned(), terns(&readme, 1))]);
    assert_eq!(
        near.written_by_worker(BEGAN, &said),
        Vec::new(),
        "the control: said again with none here, it is passed over"
    );

    put(
        &skiff.places.quests,
        &format!("{BEGAN}/README.md"),
        "# Kept here\n",
    );
    let asked = near.written_by_worker(BEGAN, &said);
    assert_eq!(asked.len(), 1, "asked for, a README being here: {asked:?}");
}

// A README is refused where the ledger settles on taking it, and
// is passed over only for as long as it would settle so. Where this
// machine held a README of the quest since and took it away, with
// nothing said by the worker between, its ledger keeps a state of
// one, and the worker's settles against that: the same one said
// again is asked for, as it was before any was kept. Here it
// settles as it did and is refused once more, so this is the cost
// main has, kept where the ledger keeps such a state.
#[test]
fn a_readme_refused_is_asked_for_once_this_machine_held_one_and_took_it_away() {
    let (skiff, tern, _) = refused_once(&open("Begun there"));
    let (mut near, mut far) = linked(&skiff, &tern);
    assert_eq!(
        asked_talking(&mut near, &mut far),
        0,
        "the control: not asked for"
    );

    let readme = format!("{BEGAN}/README.md");
    put(&skiff.places.quests, &readme, "# Kept here\n");
    near.watch.hear_anything();
    near.look().expect("skiff looks, holding one");
    fs::remove_file(skiff.places.quests.join(&readme)).expect("removed");
    near.watch.hear_anything();
    near.look().expect("skiff looks, holding none");
    let (mut near, mut far) = linked(&skiff, &tern);
    assert_eq!(
        (asked_talking(&mut near, &mut far), near.waiting()),
        (1, 1),
        "asked for, its ledger keeping a state of a README, and refused once more"
    );
    let here = |name: &str| {
        let path = skiff.places.quests.join(BEGAN).join(name);
        path.symlink_metadata().is_ok()
    };
    assert!(
        !here("README.md") && !here(&theirs_beside("README.md", "tern")),
        "nothing of it is written here"
    );
}

// What the ledger's state is read for: once the worker has held
// this machine's README, one it writes after is built on that, and
// with this machine's taken away it settles beside, never refused.
// So the README refused before, written again by its worker, is
// asked for and lands beside where this machine's was: passed over
// for none being here, it would be lost to this machine.
#[test]
fn a_readme_refused_lands_beside_once_its_worker_held_this_machines_and_that_was_taken_away() {
    let (skiff, tern, _) = refused_once(&open("Begun there"));
    let readme = format!("{BEGAN}/README.md");
    let beside = theirs_beside("README.md", "tern");
    let here = |name: &str| fs::read_to_string(skiff.places.quests.join(BEGAN).join(name)).ok();

    put(&skiff.places.quests, &readme, "# Kept here\n");
    let (mut near, mut far) = linked(&skiff, &tern);
    assert_eq!(
        (asked_talking(&mut near, &mut far), here(&beside)),
        (1, Some(open("Begun there"))),
        "the control: with one here the worker's is asked for and put beside"
    );
    put(&tern.places.quests, &readme, "# Kept here\n");
    assert_eq!(
        asked_talking(&mut near, &mut far),
        0,
        "the control: the worker holds this machine's, which is not asked for"
    );
    fs::remove_file(skiff.places.quests.join(&readme)).expect("removed");
    fs::remove_file(skiff.places.quests.join(BEGAN).join(&beside)).expect("removed");
    asked_talking(&mut near, &mut far);
    assert!(
        here("README.md").is_none() && here(&beside).is_none(),
        "the control: no README of the quest is here, nor any beside"
    );

    put(&tern.places.quests, &readme, &open("Begun there"));
    let (mut near, mut far) = linked(&skiff, &tern);
    assert_eq!(
        (asked_talking(&mut near, &mut far), near.waiting()),
        (1, 0),
        "asked for, and its worker waited on for it no more"
    );
    assert!(
        here("README.md").is_none() && here(&beside) == Some(open("Begun there")),
        "it lands beside where this machine's was"
    );
}
