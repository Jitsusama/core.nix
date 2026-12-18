//! What a node keeps of a file of the record named for another
//! machine that stands on its disk other than it holds it, before
//! that machine's copy is laid over it or its deletion is taken.
//!
//! No look says such a file, whatever left it so: a stop, or a
//! hand. What a hand wrote is in no ledger and on no other machine,
//! so it is copied first into the node's own folder of what went at
//! another machine's word, where a session can read it. Nothing is
//! kept of a file that stands empty or only begins the copy laid:
//! that copy holds all of it.

use super::emptied_here::{
    DAY, KESTRELS, MANY, NEXT, TERNS, begun_again, begun_again_lent, both, each_holds,
    lent_to_tern, taken_by, two_sharing, whole_of_many,
};
use super::*;

/// What a hand wrote into kestrel's day on skiff, which neither
/// begins a day kestrel wrote nor is begun by one.
const HANDS: &str = "what a hand wrote into the day on skiff\n";

/// Skiff and kestrel, skiff holding the day kestrel wrote, with
/// each one's end of their link.
fn skiff_holding_kestrels_day() -> (Machine, Machine, Exchange, Exchange) {
    let (skiff, kestrel, mut near, mut far) = two_sharing();
    taken_by(&skiff, &kestrel, KESTRELS, &mut near, &mut far);
    (skiff, kestrel, near, far)
}

/// Where skiff's node keeps what went of the hypha at another
/// machine's word, a folder a second.
fn lots_of(skiff: &Machine) -> PathBuf {
    skiff.places.state.join("before-share/deleted").join(QUEST)
}

// Skiff says nothing of what a hand wrote into kestrel's day, so
// kestrel's next copy is newer than the one skiff holds and is laid
// over it. What stood is in no ledger: it is kept first, and the
// log says where.
#[test]
fn what_was_written_into_another_nodes_day_here_is_kept_before_theirs_is_laid_over_it() {
    let (skiff, kestrel, mut near, mut far) = skiff_holding_kestrels_day();
    let before = crate::lines::said().len();
    skiff.write(KESTRELS, HANDS);
    kestrel.write(KESTRELS, NEXT);
    talked_out(&mut near, &mut far);
    assert_eq!(
        (
            each_holds(&kestrel, &skiff, KESTRELS),
            kept_of(&skiff, KESTRELS)
        ),
        (both(NEXT), vec![HANDS.to_owned()]),
        "wanted kestrel's next day on kestrel and on skiff, and what a hand wrote on \
         skiff kept whole in skiff's node's own folder"
    );
    let said = said_since(before, "kept what stood here");
    let opens = format!(
        "kept what stood here as record/{KESTRELS} of {QUEST} under {}/",
        lots_of(&skiff).display()
    );
    let ends = format!(
        "/record/{KESTRELS} before kestrel's copy was laid over it: the file is another \
         machine's to write, and what stood was not what this machine's ledger holds of it"
    );
    assert!(
        matches!(said.as_slice(), [line] if line.starts_with(&opens) && line.ends_with(&ends)),
        "wanted the log saying once where what stood is kept, and why: {said:?}"
    );
}

// Kestrel's deletion of its day is newer than the copy skiff holds
// too, and is taken where a session of the hypha lives on kestrel,
// with nothing kept of a copy held. What a hand wrote is no copy
// held, and is kept first.
#[test]
fn what_was_written_into_another_nodes_day_here_is_kept_before_its_deletion_is_taken() {
    let (skiff, kestrel, mut near, mut far) = skiff_holding_kestrels_day();
    near.living_there(BTreeSet::from([QUEST.to_owned()]));
    let before = crate::lines::said().len();
    skiff.write(KESTRELS, HANDS);
    fs::remove_file(kestrel.places.quests.join(QUEST).join(KESTRELS))
        .expect("the day removed on kestrel");
    talked_out(&mut near, &mut far);
    assert_eq!(
        (
            each_holds(&kestrel, &skiff, KESTRELS),
            kept_of(&skiff, KESTRELS)
        ),
        ((None, None), vec![HANDS.to_owned()]),
        "wanted the day gone from kestrel and from skiff, and what a hand wrote on \
         skiff kept whole in skiff's node's own folder"
    );
    let said = said_since(before, "kept what stood here");
    let ends = format!(
        "/record/{KESTRELS} before it was taken away at kestrel's word: the file is \
         another machine's to write, and what stood was not what this machine's ledger \
         holds of it"
    );
    assert!(
        matches!(said.as_slice(), [line] if line.ends_with(&ends)),
        "wanted the log saying once where what stood is kept, and how it went: {said:?}"
    );
}

// A file standing where skiff holds kestrel's day deleted is no
// change of skiff's either, and the day kestrel writes anew is laid
// over it. Skiff holds the day deleted for as long as a machine it
// shares the hypha with may hold it, as osprey does here, which
// hears nothing of the deletion.
#[test]
fn what_was_written_where_another_nodes_day_is_held_deleted_is_kept_before_theirs_is_laid() {
    let (skiff, kestrel, mut near, mut far) = skiff_holding_kestrels_day();
    let osprey = Machine::new("osprey");
    let (mut third, mut thirds) = (skiff.exchange(&osprey), osprey.exchange(&skiff));
    talked_out(&mut third, &mut thirds);
    assert_eq!(
        osprey.read(KESTRELS).as_deref(),
        Some(DAY),
        "wanted osprey holding kestrel's day from skiff before it is deleted"
    );
    near.living_there(BTreeSet::from([QUEST.to_owned()]));
    fs::remove_file(kestrel.places.quests.join(QUEST).join(KESTRELS))
        .expect("the day removed on kestrel");
    talked_out(&mut near, &mut far);
    assert_eq!(
        (skiff.read(KESTRELS), kept_of(&skiff, KESTRELS)),
        (None, Vec::new()),
        "wanted skiff holding kestrel's day deleted, and nothing kept of the copy it held"
    );
    skiff.write(KESTRELS, HANDS);
    kestrel.write(KESTRELS, NEXT);
    talked_out(&mut near, &mut far);
    assert_eq!(
        (
            each_holds(&kestrel, &skiff, KESTRELS),
            kept_of(&skiff, KESTRELS)
        ),
        (both(NEXT), vec![HANDS.to_owned()]),
        "wanted the day kestrel wrote anew on kestrel and on skiff, and what a hand \
         wrote on skiff kept whole in skiff's node's own folder"
    );
}

// A stop leaves the name empty, cut short, or holding a copy older
// than the one held. Each only begins the copy laid over it, which
// holds all of it, so nothing is kept.
#[test]
fn a_file_that_only_begins_the_copy_laid_over_it_keeps_nothing() {
    let (skiff, kestrel, mut near, mut far) = skiff_holding_kestrels_day();
    kestrel.write(KESTRELS, NEXT);
    talked_out(&mut near, &mut far);
    for stood in ["", "- 09:14 a li", DAY] {
        assert_eq!(
            each_holds(&kestrel, &skiff, KESTRELS),
            both(NEXT),
            "wanted skiff holding kestrel's next day before it is left as {stood:?}"
        );
        skiff.write(KESTRELS, stood);
        let (mut near, mut far) = begun_again(&skiff, &kestrel);
        talked_out(&mut near, &mut far);
        assert_eq!(
            (
                each_holds(&kestrel, &skiff, KESTRELS),
                kept_of(&skiff, KESTRELS)
            ),
            (both(NEXT), Vec::new()),
            "wanted kestrel's day whole on both again, and nothing kept of {stood:?}, \
             which only begins it"
        );
    }
}

/// An older copy of the file at `path`, which doesn't begin the
/// one its writer holds.
fn stale(path: &str) -> String {
    format!("an older copy of {path}\n")
}

// A stop that outruns the ledger may leave every file taken in its
// last seconds holding another copy than the one held, and a file
// written whole each time begins no later copy of itself: each is
// kept as its writer's copy is laid over it.
#[test]
fn many_stale_copies_laid_over_at_once_are_each_kept_first() {
    let (skiff, tern, mut near, mut far) = lent_to_tern();
    for path in MANY {
        tern.write(path, &format!("{path}\n"));
    }
    talked_out(&mut near, &mut far);
    assert_eq!(
        whole_of_many(&skiff),
        MANY.len(),
        "wanted skiff holding each of tern's files before any is left stale"
    );
    for path in MANY {
        skiff.write(path, &stale(path));
    }
    let (mut near, mut far) = begun_again_lent(&skiff, &tern);
    talked_out(&mut near, &mut far);
    let kept = |path: &&str| kept_of(&skiff, path) == [stale(path)];
    assert_eq!(
        (
            whole_of_many(&tern),
            whole_of_many(&skiff),
            MANY.into_iter().filter(kept).count()
        ),
        (MANY.len(), MANY.len(), MANY.len()),
        "wanted each of tern's files standing on tern as it wrote it and whole on skiff \
         again, and each stale copy kept once in skiff's node's own folder"
    );
}

// What is kept so is held to the size a hypha's kept files are: a
// lot kept long before goes, the oldest first, once the new copy
// takes what is kept of the hypha past it.
#[test]
fn a_copy_kept_of_what_stood_counts_toward_the_size_a_hyphas_kept_files_are_held_to() {
    let (skiff, kestrel, mut near, mut far) = skiff_holding_kestrels_day();
    let old = lots_of(&skiff).join("20200101T000000Z");
    fs::create_dir_all(old.join("record/attachments")).expect("an old lot made");
    let large = fs::File::create(old.join("large.bin")).expect("a file kept long before");
    large
        .set_len(KEPT_BYTES)
        .expect("made as large as a hypha's kept files may be, holding nothing");
    drop(large);
    skiff.write(KESTRELS, HANDS);
    kestrel.write(KESTRELS, NEXT);
    talked_out(&mut near, &mut far);
    assert_eq!(
        (kept_of(&skiff, KESTRELS), old.exists()),
        (vec![HANDS.to_owned()], false),
        "wanted the copy just kept standing and the old lot taken away for it"
    );
}

// The copy is made before the write, so that nothing is laid over
// bytes that aren't kept: where it can't be made, what stood stays,
// and the failure says the file and where it couldn't be kept.
#[test]
fn another_nodes_copy_is_not_laid_where_what_stood_cant_be_kept_first() {
    let (skiff, kestrel, mut near, mut far) = skiff_holding_kestrels_day();
    // A plain file where the folder of what is kept would be.
    let kept_in = skiff.places.state.join("before-share");
    fs::create_dir_all(&kept_in).expect("the folder above it made");
    fs::write(kept_in.join("deleted"), "in the way\n").expect("a file laid in the way");
    skiff.write(KESTRELS, HANDS);
    kestrel.write(KESTRELS, NEXT);
    let unheard = talk_unheard(&mut far, &mut near);
    let unkept = format!("{KESTRELS} can't be kept as ");
    assert!(
        unheard.iter().any(|error| error.contains(&unkept)),
        "wanted the failure naming the file and where it couldn't be kept: {unheard:?}"
    );
    assert_eq!(
        skiff.read(KESTRELS).as_deref(),
        Some(HANDS),
        "wanted what stood on skiff standing where it couldn't be kept first"
    );
}

// Where the write then fails the file is whole in its place, and no
// copy stays kept of it. A worker's day here: its copy is laid over
// the name, where one written apart would go beside it.
#[test]
fn what_stood_is_kept_no_longer_where_a_workers_copy_then_cant_be_laid() {
    let (skiff, tern, mut near, mut far) = lent_to_tern();
    taken_by(&skiff, &tern, TERNS, &mut near, &mut far);
    skiff.write(TERNS, HANDS);
    // A folder where the write stages its file, which it can't take
    // away as it would a file left there.
    let (folder, name) = TERNS.rsplit_once('/').expect("a day lies in a folder");
    let staged = format!(".{name}.{}.mycelium.tmp", std::process::id());
    let journey = skiff.places.quests.join(QUEST).join(folder);
    fs::create_dir(journey.join(staged)).expect("a folder laid in the write's way");
    tern.write(TERNS, NEXT);
    let unheard = talk_unheard(&mut far, &mut near);
    assert!(
        !unheard.is_empty(),
        "wanted the taking failed where skiff couldn't write the file"
    );
    assert_eq!(
        (skiff.read(TERNS).as_deref(), kept_of(&skiff, TERNS)),
        (Some(HANDS), Vec::new()),
        "wanted what stood on skiff whole in its place and no copy kept of it"
    );
}
