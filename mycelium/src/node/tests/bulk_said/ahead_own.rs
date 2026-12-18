//! What a session's own ask for a pass ahead is held to on skiff's
//! node: what its own carry is. The hypha is the one the node reads
//! the session as extending, and a machine its carry would be
//! refused is refused its pass in that carry's words, with the
//! harness run for neither.
//!
//! A `pi-carry` the test writes stands in for the harness's
//! ([`stands_in`]), and tern's link is a connection the test holds
//! that answers each lay asked of it ([`tern_lays`]).

use super::super::carries_itself::PlayedSession;
use super::super::run_whole::QUEST;
use super::super::weighed::{skiff_given_a_session, stopped};
use super::ahead_sent::{given, stands_in};
use super::*;

/// The session skiff's node holds, by its id.
const SESSION: &str = "01b2";

/// What a stand-in answers where pass 3 stands whole on tern and
/// nothing changed since.
const STANDS_THREE: &str = r#"echo '{"kind":"ahead","session":"01b2","stands":3}'"#;

/// Skiff with its session, where tern and heron each let an arrival
/// it weighs, all it keeps being in `dir`, the `pi-carry` there
/// answering that pass 3 stands. Tern declares that it takes a bulk
/// stream, and answers each lay asked of it that pass 3 stands laid.
async fn skiff_with_its_session(dir: &Path) -> PlayedSession {
    let store = Memory::default();
    let machine = skiff_given_a_session(dir, &store).await;
    drop(tern_lays(&machine, vec![laid(3)]).await);
    let others = machine.as_carried(machine.others());
    let tern = others.into_iter().find(|one| one.name == "tern");
    let tern = taking_bulk(tern.expect("skiff hears tern"));
    store.put_machine(&tern).expect("what tern said is kept");
    stands_in(dir, STANDS_THREE);
    machine
}

// A session that could ask a pass of any scratch to any machine
// would send another hypha's files, or its own to a machine its
// carry is refused. So its ask is held to what its own carry is:
// the hypha is the one its node reads it as extending, and a worker machine
// beside that the machine that made skiff said nothing of is sent
// it only where skiff may carry the session there on its own word.
#[tokio::test]
async fn a_sessions_ask_for_a_pass_is_held_to_what_its_own_carry_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_with_its_session(dir.path()).await;
    let of = |quest: &str, to: &str| crate::ahead::Asked {
        quest: quest.to_owned(),
        session: SESSION.to_owned(),
        to: to.to_owned(),
    };

    assert_eq!(
        machine.held_as_its_carry(&of(QUEST, "tern")),
        Ok(()),
        "a pass to the machine kestrel said was given the hypha is refused"
    );
    let unheld = machine.held_as_its_carry(&of("QEST-20261115-HARBOR", "tern"));
    assert_eq!(
        unheld,
        Err(
            "skiff reads 7WRKR1 as extending another hypha than the one named, so it takes \
             no pass ahead of that scratch; name the hypha that session extends"
                .to_owned()
        ),
        "a pass of a hypha skiff doesn't read the session as extending is taken"
    );
    let unsaid = machine.held_as_its_carry(&of(QUEST, "heron"));
    assert!(
        (unsaid.as_ref()).is_err_and(|why| why.contains("nothing shows its words may leave")),
        "a pass to a machine its carry is refused is taken, or refused in other words than \
         that carry's: {unsaid:?}"
    );
    stopped(&machine);
    assert_eq!(
        given(dir.path()),
        [""; 0],
        "the harness is run for an ask only judged"
    );
}
