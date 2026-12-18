//! Whose a README above says it is, as a link's look asks it of
//! each hypha kept above one a worker writes: read from the README
//! only where it didn't say it is the realm's when a look last read
//! it, or where it, its folder or the realm this machine records
//! is another since, or it was read too soon after its last change
//! to be sure of.

use std::path::PathBuf;

use super::super::super::above_kept::READ;
use super::*;
use crate::store::folders::rows::tests::{aged, asked, settled};

/// A README that names no realm.
const OF_NONE: &str = "---\nparent: null\n---\n# Top, since\n";

/// Where `skiff` keeps the README of hypha `id`.
pub(super) fn readme_of(skiff: &Machine, id: &str) -> PathBuf {
    skiff.places.quests.join(id).join("README.md")
}

/// Has the README of each of `ids` on `skiff` say it was written an
/// hour ago, and this thread's asks come later than the clock says,
/// so each reads as written long since and its next write moves its
/// times.
pub(super) fn long_written(skiff: &Machine, ids: &[&str]) {
    for id in ids {
        aged(&readme_of(skiff, id));
    }
    settled();
}

/// Skiff holding [`QUEST`] under [`TWO_ABOVE`] alone, whose README
/// reads as written long since, and tern, a worker given a session
/// on [`QUEST`], with each one's end of their link, having talked.
fn one_above() -> (Machine, Machine, Exchange, Exchange) {
    let skiff = Machine::new("skiff");
    under_top(&skiff, TWO_ABOVE, QUEST);
    let (tern, near, far) = session_on_tern(&skiff);
    long_written(&skiff, &[TWO_ABOVE]);
    (skiff, tern, near, far)
}

/// The hyphae a look of `skiff`'s link to tern finds above what
/// tern writes, in the order of their ids, and how many READMEs it
/// read to ask whose each says it is.
fn asked_above(skiff: &Machine) -> (Vec<String>, usize) {
    READ.set(0);
    let above = skiff.places.above_kept_for("tern");
    let above = above.expect("what is kept above is listed");
    (above.into_iter().collect(), READ.get())
}

/// [`one_above`], its README above read by one look and found
/// unread by the next.
fn one_above_kept() -> (Machine, Machine, Exchange, Exchange) {
    let held = one_above();
    let above = vec![TWO_ABOVE.to_owned()];
    assert_eq!(asked_above(&held.0), (above.clone(), 1), "first read");
    assert_eq!(
        asked_above(&held.0),
        (above, 0),
        "it stands as it was read, so the next look reads none"
    );
    held
}

// Each look of each link to a worker read the README of every hypha
// kept above one that worker writes, twice over, to ask whose it
// says it is: a twelfth of what a node's whole looks cost, by its
// perf records. One that said it is the realm's is read again only
// once it is another, and the one beside it that isn't stays unread.
#[test]
fn a_look_reads_a_readme_above_again_only_once_it_was_written() {
    let skiff = Machine::new("skiff");
    under_two(&skiff, TOP_README, "");
    let _held = session_on_tern(&skiff);
    long_written(&skiff, &[ONE_ABOVE, TWO_ABOVE]);
    let both = vec![TWO_ABOVE.to_owned(), ONE_ABOVE.to_owned()];
    assert_eq!(asked_above(&skiff), (both.clone(), 2), "each read first");
    assert_eq!(
        asked_above(&skiff),
        (both, 0),
        "neither was written since, so the next look reads none"
    );
    written(&skiff, TWO_ABOVE, OF_NONE);
    assert_eq!(
        asked_above(&skiff),
        (vec![ONE_ABOVE.to_owned()], 1),
        "the one written since is read again, and is the realm's no longer"
    );
}

// Most writers put a file whole in the place of the one before.
#[test]
fn a_look_reads_a_readme_above_again_once_another_is_put_in_its_place() {
    let (skiff, ..) = one_above_kept();
    let readme = readme_of(&skiff, TWO_ABOVE);
    let staged = readme.with_extension("staged");
    fs::write(&staged, OF_NONE).expect("staged");
    fs::rename(&staged, &readme).expect("put in its place");
    assert_eq!(
        asked_above(&skiff),
        (Vec::new(), 1),
        "another file stands there, so it is read again"
    );
}

// A README that can't be read says the same as one that names no
// realm, and may be readable at the next ask: only one that said
// it is the realm's is kept.
#[test]
fn a_look_keeps_what_a_readme_above_said_only_once_it_says_it_is_the_realms() {
    let (skiff, ..) = one_above();
    written(&skiff, TWO_ABOVE, OF_NONE);
    long_written(&skiff, &[TWO_ABOVE]);
    assert_eq!(asked_above(&skiff), (Vec::new(), 1), "first read");
    assert_eq!(
        asked_above(&skiff),
        (Vec::new(), 1),
        "one that didn't say it is the realm's is read at each look"
    );
    written(&skiff, TWO_ABOVE, TOP_README);
    long_written(&skiff, &[TWO_ABOVE]);
    let above = vec![TWO_ABOVE.to_owned()];
    assert_eq!(asked_above(&skiff), (above.clone(), 1), "read as written");
    assert_eq!(
        asked_above(&skiff),
        (above, 0),
        "it says it is the realm's now, so the next look reads none"
    );
}

// Two writes within one tick of the clock a file's times are
// stamped from may bear one stamp.
#[test]
fn a_look_keeps_what_a_readme_above_said_only_once_it_has_settled() {
    let (skiff, ..) = one_above();
    let readme = readme_of(&skiff, TWO_ABOVE);
    let above = vec![TWO_ABOVE.to_owned()];
    asked(&[&readme], 50);
    assert_eq!(asked_above(&skiff), (above.clone(), 1), "first read");
    assert_eq!(
        asked_above(&skiff),
        (above.clone(), 1),
        "read so soon after it last changed, it wasn't kept"
    );
    asked(&[&readme], 3000);
    assert_eq!(asked_above(&skiff), (above.clone(), 1), "read once more");
    assert_eq!(
        asked_above(&skiff),
        (above, 0),
        "read once it had settled, it was kept"
    );
}

// A README is opened from its hypha's folder and never through a
// link, so a folder that is a link says nothing, though the README
// the link leads to bears the stamp it bore.
#[test]
fn a_look_reads_a_readme_above_again_once_its_folder_is_a_link() {
    let (skiff, ..) = one_above_kept();
    let folder = skiff.places.quests.join(TWO_ABOVE);
    let aside = skiff.places.quests.with_file_name("aside");
    fs::rename(&folder, &aside).expect("moved aside");
    std::os::unix::fs::symlink(&aside, &folder).expect("a link in its place");
    assert_eq!(
        asked_above(&skiff),
        (Vec::new(), 1),
        "its folder is a link now, so it is read again and says nothing"
    );
}

#[test]
fn a_look_reads_a_readme_above_again_once_the_machine_records_another_realm() {
    let (skiff, ..) = one_above_kept();
    fs::write(skiff.places.state.join("realm"), "home\n").expect("another realm recorded");
    assert_eq!(
        asked_above(&skiff),
        (Vec::new(), 1),
        "it said it is the realm this machine recorded then, and is asked of this one"
    );
}

// The same, by a link's own looks: a README above is served as it
// stands no more from the look after it says it is the realm's no
// longer, as before.
#[test]
fn a_links_look_reads_no_readme_above_that_stands_as_a_look_read_it() {
    let (skiff, tern, mut near, mut far) = one_above();
    talk(&mut near, &mut far);
    near.watch.hear_anything();
    READ.set(0);
    near.look().expect("skiff looks");
    assert_eq!(
        READ.get(),
        0,
        "the README above stands as the look before read it, so this one reads none"
    );
    written(&skiff, TWO_ABOVE, OF_NONE);
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "naming no realm since, it is sent as it now stands no more"
    );
}
