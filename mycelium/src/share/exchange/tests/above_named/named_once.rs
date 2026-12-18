//! Which hypha a README names above its own, as the walks up the
//! READMEs ask it: read from the README only where it wasn't read
//! before, or where it or its folder is another since, or it was
//! read too soon after its last change to be sure of. What it
//! names is asked of the disk at each ask all the same, since a
//! record comes and goes under a README that stands.

use std::path::{Path, PathBuf};

use super::super::super::above_kept::words::NAMED_READ;
use super::read_again::{long_written, readme_of};
use super::*;
use crate::store::folders::rows::tests::asked;

/// How many hyphae [`chained`] shares, each under the one before.
const DEEP: usize = 8;

/// A hypha no README names, of an id that sorts before the others'.
const UNNAMED: &str = "QEST-20260101-NONAME";

/// The id of the hypha `at` places down the chain [`chained`]
/// shares, the topmost first: each sorts before [`QUEST`], so a walk
/// over every hypha shared comes to these first.
fn chain_of(at: usize) -> String {
    format!("QEST-20260102-CHAIN{at}")
}

/// Skiff sharing [`DEEP`] hyphae in their own right, each under the
/// one before and the first under none, every README read as
/// written long since.
fn chained() -> Machine {
    let skiff = Machine::new("skiff");
    for at in 0..DEEP {
        let above = at
            .checked_sub(1)
            .map_or_else(|| "null".to_owned(), chain_of);
        shared(&skiff, &chain_of(at), &under(&above, ""));
    }
    let ids: Vec<String> = (0..DEEP).map(chain_of).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    long_written(&skiff, &ids);
    skiff
}

/// Whether any hypha `skiff` shares may name `id` above it, asked of
/// each in the order of their ids as the ask of what is spent walks
/// them, and how many READMEs that read.
fn walked_up(skiff: &Machine, id: &str) -> (bool, usize) {
    let shared = skiff.places.ledgers().quests().expect("its ledgers listed");
    let shared: BTreeSet<String> = shared.into_iter().collect();
    NAMED_READ.set(0);
    let named = shared
        .iter()
        .any(|quest| skiff.places.may_name_above(quest, id, &shared));
    (named, NAMED_READ.get())
}

/// How many READMEs `asks` asks of which hypha stands above `id`
/// on `skiff` read, each answering `above`.
fn asked_which(skiff: &Machine, id: &str, asks: usize, above: Option<&str>) -> usize {
    NAMED_READ.set(0);
    for _ in 0..asks {
        let named = skiff.places.named_above(id);
        assert_eq!(
            named.map_err(|error| error.to_string()),
            Ok(above.map(str::to_owned)),
            "what it names above"
        );
    }
    NAMED_READ.get()
}

// An ask of whether a hypha shared for those under it is spent walks
// from every hypha a machine shares up to its root, and read each
// README on the way whole: at a node sharing 1,022 hyphae one ask
// read some 5,700 of them, 60 MB, in the second a worker's hypha
// was taken up. Each is read once, and none again while it stands.
#[test]
fn an_ask_of_what_is_spent_reads_each_readme_once_and_none_while_it_stands() {
    let skiff = chained();
    assert_eq!(
        walked_up(&skiff, UNNAMED),
        (false, DEEP),
        "each README is read once, however many walks pass it"
    );
    assert_eq!(
        walked_up(&skiff, UNNAMED),
        (false, 0),
        "none was written since, so the next ask reads none"
    );
    assert_eq!(
        walked_up(&skiff, &chain_of(0)),
        (true, 0),
        "and an ask of another hypha is answered by what they said"
    );
}

#[test]
fn an_ask_of_what_is_spent_reads_again_a_readme_written_since() {
    let skiff = chained();
    assert_eq!(walked_up(&skiff, UNNAMED), (false, DEEP), "each read first");
    written(&skiff, &chain_of(DEEP - 1), &under(UNNAMED, ""));
    assert_eq!(
        walked_up(&skiff, UNNAMED),
        (true, 1),
        "the one written since is read again, and names the hypha asked of"
    );
}

// Most writers put a file whole in the place of the one before.
#[test]
fn an_ask_of_what_is_spent_reads_again_a_readme_put_in_anothers_place() {
    let skiff = chained();
    assert_eq!(walked_up(&skiff, UNNAMED), (false, DEEP), "each read first");
    let readme = readme_of(&skiff, &chain_of(DEEP - 1));
    let staged = readme.with_extension("staged");
    fs::write(&staged, under(UNNAMED, "")).expect("staged");
    fs::rename(&staged, &readme).expect("put in its place");
    assert_eq!(
        walked_up(&skiff, UNNAMED),
        (true, 1),
        "another file stands there, so it is read again"
    );
}

// A README that can't be read may be readable at the next ask, and
// one that is no longer there may be laid again: neither is kept.
#[test]
fn an_ask_of_what_is_spent_keeps_no_word_of_a_readme_it_couldnt_read() {
    let skiff = chained();
    let readme = readme_of(&skiff, &chain_of(DEEP - 1));
    fs::remove_file(&readme).expect("taken away");
    fs::create_dir(&readme).expect("a folder in its place");
    assert_eq!(
        walked_up(&skiff, UNNAMED),
        (true, DEEP),
        "each is read once, and the one that can't be read may name it"
    );
    assert_eq!(
        walked_up(&skiff, UNNAMED),
        (true, 1),
        "the one that couldn't be read is read again, and no other"
    );
    fs::remove_dir(&readme).expect("the folder taken away");
    assert_eq!(
        walked_up(&skiff, UNNAMED),
        (true, 1),
        "one that isn't there is asked for again, its hypha shared still"
    );
}

// A README is read through a link at its name, and a link's own
// stamp says nothing of the file it leads to.
#[test]
fn an_ask_of_what_is_spent_keeps_no_word_of_a_readme_that_is_a_link() {
    let skiff = chained();
    let readme = readme_of(&skiff, &chain_of(DEEP - 1));
    let aside = skiff.places.quests.with_file_name("aside.md");
    fs::rename(&readme, &aside).expect("moved aside");
    std::os::unix::fs::symlink(&aside, &readme).expect("a link in its place");
    assert_eq!(
        walked_up(&skiff, UNNAMED),
        (false, DEEP),
        "each is read once, the one that is a link through it"
    );
    assert_eq!(
        walked_up(&skiff, UNNAMED),
        (false, 1),
        "the one that is a link is read again, and no other"
    );
    fs::write(&aside, under(UNNAMED, "")).expect("written where the link leads");
    assert_eq!(
        walked_up(&skiff, UNNAMED),
        (true, 1),
        "so what it names since is heard"
    );
}

// Two writes within one tick of the clock a file's times are
// stamped from may bear one stamp.
#[test]
fn an_ask_of_what_is_spent_keeps_a_readmes_word_only_once_it_has_settled() {
    let skiff = chained();
    let readmes: Vec<PathBuf> = (0..DEEP)
        .map(|at| readme_of(&skiff, &chain_of(at)))
        .collect();
    let readmes: Vec<&Path> = readmes.iter().map(PathBuf::as_path).collect();
    asked(&readmes, 50);
    assert_eq!(
        walked_up(&skiff, &chain_of(0)),
        (true, 2),
        "the first two read"
    );
    assert_eq!(
        walked_up(&skiff, &chain_of(0)),
        (true, 2),
        "read so soon after they last changed, they weren't kept"
    );
    asked(&readmes, 3000);
    assert_eq!(walked_up(&skiff, &chain_of(0)), (true, 2), "read once more");
    assert_eq!(
        walked_up(&skiff, &chain_of(0)),
        (true, 0),
        "read once they had settled, they were kept"
    );
}

// What is kept is the README's own word, never which record it
// stands for: a hypha renamed since is named by the id its record
// is kept under now, with the README unread.
#[test]
fn a_readme_kept_names_the_hypha_above_by_the_id_its_record_bears_now() {
    let skiff = chained();
    let (was, now) = (chain_of(0), "HYPH-20260102-CHAIN0");
    let under_it = chain_of(1);
    assert_eq!(
        asked_which(&skiff, &under_it, 1, Some(&was)),
        1,
        "read first, it names the hypha above by the id it wrote"
    );
    let quests = &skiff.places.quests;
    fs::rename(quests.join(&was), quests.join(now)).expect("its record renamed");
    assert_eq!(
        asked_which(&skiff, &under_it, 1, Some(now)),
        0,
        "unread, it names the hypha by the id its record is kept under now"
    );
}

// A link's judging rounds ask which hypha stands above another of
// one README many times over.
#[test]
fn many_asks_of_which_hypha_a_readme_names_above_read_it_once_while_it_stands() {
    let skiff = chained();
    let (above, under_it) = (chain_of(2), chain_of(3));
    assert_eq!(
        asked_which(&skiff, &under_it, 12, Some(&above)),
        1,
        "twelve asks of one README that stands read it once"
    );
    written(&skiff, &under_it, &under(UNNAMED, ""));
    assert_eq!(
        asked_which(&skiff, &under_it, 12, Some(UNNAMED)),
        1,
        "written since, it is read once more, whatever it names"
    );
}

// The ask as a link makes it. A hypha a worker began is taken up
// under the one its README names above, which is shared for that
// README alone from then on: so each look that decides asks whether
// it is spent, of every hypha this machine shares.
#[test]
fn a_take_up_reads_no_readme_twice_to_ask_which_hyphae_above_are_spent() {
    let skiff = chained();
    let tern = Machine::new("tern");
    put(
        &skiff.places.quests,
        &format!("{TWO_ABOVE}/README.md"),
        TOP_README,
    );
    shared(&tern, BEGAN, &under(TWO_ABOVE, ""));
    let mut near = skiff.exchange(&tern).for_worker();
    let mut far = tern.exchange(&skiff);
    NAMED_READ.set(0);
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    let read = NAMED_READ.get();
    assert!(
        there(&skiff, BEGAN, "README.md").is_some(),
        "the control: the hypha the worker began is taken up here"
    );
    assert!(read > 0, "the control: a look asked what is spent");
    let readmes = DEEP + 2;
    assert!(
        read <= 2 * readmes,
        "{read} READMEs read where {readmes} stand, one of them written as it came"
    );
}
