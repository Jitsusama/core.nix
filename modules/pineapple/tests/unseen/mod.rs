//! What Joel is told of a stop whose record couldn't be read where no
//! resume's line says it, run as the command: after the stops it
//! lists, and by a resume that found no stop its scope names.
//!
//! Run from an agent's shell the resume's case checks only that it is
//! refused, and says so.

use std::fs;
use std::path::{Path, PathBuf};

use super::{in_agents_cgroup, pineapple, scratch};

/// Puts a folder in a record's place among the stops of `state`, which
/// reads as no record and as nothing gone, and answers its path.
fn unread(state: &Path) -> PathBuf {
    let unread = state.join("pineapple/stops/folder.json");
    fs::create_dir_all(&unread).expect("a folder in a record's place");
    unread
}

/// What is said of the folder `unread` in a record's place.
fn may_stand(unread: &Path) -> String {
    format!(
        "a stop that couldn't be read here may stand ({}: Is a directory (os error 21))",
        unread.display()
    )
}

/// Takes away the one stop a scratch state is made with.
fn none_read(state: &Path) {
    fs::remove_file(state.join("pineapple/stops/slack-C1-1.0.json")).expect("the stop taken away");
}

#[test]
fn a_stop_that_couldnt_be_read_is_said_after_the_stops_listed() {
    let state = scratch("unseen-listed");
    let may = may_stand(&unread(&state));
    let beside = pineapple(&state, &["stops"], false);
    none_read(&state);
    let alone = pineapple(&state, &["stops"], false);
    let (beside, alone) = (
        String::from_utf8_lossy(&beside.stdout),
        String::from_utf8_lossy(&alone.stdout),
    );
    assert!(
        beside.starts_with("slack:C1:1.0  (noted only: nothing was stopped)\n")
            && beside.ends_with(&format!("\n{may}\n"))
            && beside.matches("may stand").count() == 1
            && alone == format!("no stop that could be read stands\n{may}\n"),
        "a record that couldn't be read is said once, by its path and why, after the \
         stops that were, and where none was read no stop is said to stand of those \
         read only: {beside:?} {alone:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_listing_with_every_record_read_says_nothing_of_one_unread() {
    let state = scratch("unseen-none");
    let beside = pineapple(&state, &["stops"], false);
    none_read(&state);
    let alone = pineapple(&state, &["stops"], false);
    let (beside, alone) = (
        String::from_utf8_lossy(&beside.stdout),
        String::from_utf8_lossy(&alone.stdout),
    );
    assert!(
        !beside.contains("couldn't be read") && alone == "no stop stands\n",
        "where every record was read the listing is as it was, and with none it says \
         no stop stands: {beside:?} {alone:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_that_finds_no_stop_says_one_that_couldnt_be_read_may_stand() {
    let state = scratch("unseen-resumed");
    none_read(&state);
    let may = may_stand(&unread(&state));
    let case = "the resume that finds only a record unread";
    let under_pi = std::env::var_os("PI_SESSION_ID").is_some() || in_agents_cgroup(case);
    let said = pineapple(&state, &["resume", "all"], false);
    // However the kit wraps what failed and why, its words stay in order.
    let unspaced = |words: &str| words.split_whitespace().collect::<String>();
    let why = unspaced(&String::from_utf8_lossy(&said.stderr));
    let expected = unspaced(&format!(
        "no stop standing is named by all {may}; the resume is still kept, so"
    ));
    assert!(
        (under_pi && said.status.code() == Some(77))
            || (said.status.code() == Some(66) && why.contains(&expected)),
        "out of pi's reach a resume that found no stop its scope names says first \
         that one which couldn't be read may stand, by its path and why, and then \
         what it says of the resume kept; under pi it is refused: {said:?}"
    );
    let _ = fs::remove_dir_all(&state);
}
