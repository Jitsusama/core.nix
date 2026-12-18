//! A machine declares that its launcher lands a carried session
//! parked, and a node reads that of the machine it would carry to.

use serde_json::json;

use super::super::lands_parked;
use super::one_word::{read_saying, said_again, unsaid};

// A session at rest lands parked only through a launcher that runs
// `pi-carry arrive` where its sessions begin and starts no pi, which
// the machine's built configuration alone can say: `lands_parked`,
// said as `true`. Its node says the word on to its realm as it read
// it, and the node a session leaves reads it of that machine's own
// record before it gives the arrival the shape that lands parked.
#[test]
fn a_machine_that_says_its_launcher_lands_a_session_parked_is_read_so_and_says_it_again() {
    let read = read_saying("lands_parked", Some(&json!(true)));
    assert_eq!(
        said_again(&read).get("lands_parked"),
        Some(&json!(true)),
        "wanted the word said again as it was declared"
    );
    assert!(
        lands_parked(Some(&read)),
        "wanted a machine that declares the word read as landing a session parked"
    );
}

// A machine built before the word says nothing of it, and a later
// build may say it in a shape this one doesn't read. Read as landing
// a session parked, either would be sent nine words its launcher
// runs as any command, and the session would end where it was and
// begin nowhere, so each lands none; a machine nothing is known of
// lands none either. The odd shape spoils nothing else the machine
// declares, and isn't said on.
//
// A node tells its realm only the words its own build reads, which
// the last lines hold with a word no build reads: so a node from
// before this word tells none of it, whatever its machine's
// configuration declares, and a session carried to it lands awake.
#[test]
fn a_machine_that_says_no_such_word_or_whose_node_reads_none_lands_no_session_parked() {
    assert!(
        !lands_parked(None),
        "wanted a machine nothing is known of read as landing none parked"
    );
    let declares = read_saying("lands_parked", Some(&json!(true)));
    assert!(
        lands_parked(Some(&declares)),
        "wanted the word read where it is said as true, the one shape that says it"
    );
    for (what, word) in unsaid() {
        let read = read_saying("lands_parked", word.as_ref());
        assert!(
            !lands_parked(Some(&read)),
            "wanted a machine that says {what} read as landing no session parked"
        );
        let said = said_again(&read);
        assert_eq!(
            said.get("lands_parked"),
            None,
            "wanted nothing said on of landing a session parked by {what}"
        );
        assert_eq!(
            said.get("reach"),
            Some(&json!(["internet"])),
            "wanted the rest to stand beside {what}"
        );
    }
    let later = read_saying("lands_asleep", Some(&json!(true)));
    assert_eq!(
        said_again(&later).get("lands_asleep"),
        None,
        "wanted a word this build doesn't read told to nobody, as a node from before \
         `lands_parked` tells none of it"
    );
    assert!(
        !lands_parked(Some(&later)),
        "wanted a machine whose node read no such word read as landing none parked"
    );
}
