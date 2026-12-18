//! A program's carry of a session whose hypha ended rides its
//! machine's own word, as a session's own does, so it is held to the
//! same count: skiff's node refuses one hypha more than a machine
//! takes on one machine's word by its own record of carries, with
//! the session told nothing and the machine beside asked nothing.

use super::*;
use crate::node::tests::weighed::its_words_bound::{carried_each, hyphae};
use crate::share::exchange::HELD_ON_ONE_WORD;

#[tokio::test]
async fn a_programs_carry_of_an_ended_hypha_past_the_bound_tells_its_session_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    quest_reads(
        dir.path(),
        "---\nrealm: work\nstatus: concluded\n---\n# Carried\n",
    );
    carried_each(dir.path(), "heron", &hyphae(HELD_ON_ONE_WORD));
    let record = dir.path().join("carries.jsonl");
    let before = fs::read_to_string(&record).expect("skiff's record of carries");
    let mut weighed = weighs_beside(&machine, "heron", Some(WEIGHED)).await;
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks("heron"))).await;
    stops(&machine);
    let why = refused(&told);
    assert!(
        why.starts_with(&format!(
            "skiff has sent heron {HELD_ON_ONE_WORD} hyphae on its own word"
        )) && why.ends_with("so it isn't carried: ask for another machine"),
        "wanted the program's carry refused by skiff's own count: {told:?}"
    );
    assert!(
        weighed.try_recv().is_err(),
        "heron is asked nothing of a carry skiff refuses itself"
    );
    assert!(
        told_its_session(dir.path()).is_empty(),
        "its session is told nothing"
    );
    assert_eq!(
        fs::read_to_string(&record).expect("skiff's record of carries"),
        before,
        "and no line of the carry refused is kept"
    );
}
