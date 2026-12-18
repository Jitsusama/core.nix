//! Which far ends a link says no key to swear carries by and keeps
//! no telling of sworn lines from, and which key a worker a make
//! booked is said where its place is its name.
//!
//! A key lets its holder swear lines the node that said it gives
//! by, so it is said only to an end that node held to its name
//! before the end said one, and a telling is kept only from such an
//! end. Whatever else reaches a worker holds it to no name ahead of
//! its hello.

use super::placed::{PLACED_WAY, placed_key, secret_kept, until_a_key};
use super::*;

/// A connection as [`booked_by_a_make`] makes one, where the place
/// its make said is the name sand-box-1.
fn booked_at_its_name(connection: Connection) -> Connection {
    Connection {
        way: Some(PLACED_WAY.to_owned()),
        ..booked_by_a_make(connection)
    }
}

/// Sand-box-1 as a worker skiff's node dialled that a pinned key
/// proved too.
const KEYED: Far = Far {
    proved: true,
    ..MADE
};

/// Sand-box-2, a worker skiff's node dialled, as [`MADE`] is.
const ANOTHER: Far = Far {
    machine: "sand-box-2",
    ..MADE
};

// A key is said, and a telling of sworn lines kept, only where this
// node held the far end to its name before it said one. A
// program's way at another place, a way to a place of another
// name, a line of the SSH file, a key and a hello hold a worker to
// no name ahead of what it says: each is said no key, and what it
// tells of sworn lines is kept under no name.
#[tokio::test(start_paused = true)]
async fn an_end_held_to_its_name_by_nothing_is_said_no_key_and_has_no_sworn_line_kept() {
    let unheld: [(Far, Shaped, &str); 6] = [
        (MADE, dialled_by_a_program, "a way at another place"),
        (ANOTHER, placed_by_its_name, "a place of another name"),
        (MADE, dialled_by_a_line, "a line of the SSH file"),
        (KEYED, as_it_came, "a key pinned to its name"),
        (MADE, as_it_came, "its hello alone"),
        (SIBLING, as_it_came, "a hello as a worker beside"),
    ];
    for (far, shaped, by) in unheld {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (_end, mut lines, mut writing) =
            skiff_linking_as(&skiff, (dir.path(), false), far, (shaped, true)).await;
        let heard = through_keeps(&mut lines, 2).await;
        assert!(
            !said_of_sworn(&heard),
            "an end held to its name by {by} is said a key, or something of sworn carries: \
             {heard:?}"
        );
        let line = sworn("tern", far.machine, CARRIED, "s1");
        says_written(&mut writing, &json!({"Sworn": {"carries": [line]}})).await;
        heard_saying(&skiff, &mut writing, "untold").await;
        assert_eq!(
            kept_in(dir.path(), &format!("sworn-told/{}", far.machine)),
            None,
            "what an end held to its name by {by} tells of sworn lines is kept of no worker"
        );
    }
}

// An end from before the word skips the frame, so a worker at a
// place of its name that doesn't say it swears is said no key, as
// one a make booked isn't.
#[tokio::test(start_paused = true)]
async fn a_worker_at_a_place_of_its_name_from_before_the_word_is_said_no_key() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let unsaid = (placed_by_its_name as Shaped, false);
    let (_end, mut lines, _writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, unsaid).await;
    let heard = through_keeps(&mut lines, 2).await;
    assert!(
        !said_of_sworn(&heard),
        "an end that doesn't say the word is said a key: {heard:?}"
    );
}

// A make that booked a name is the newer word of whose machine
// stands under it, and its node's book keeps the way to judge its
// lines by: so a worker a make booked at a place that is its name
// is said the key of its name and that way, as any a make booked
// is, and never the key of the name alone.
#[tokio::test(start_paused = true)]
async fn a_worker_a_make_booked_at_a_place_of_its_name_is_said_the_key_of_its_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let booked = (booked_at_its_name as Shaped, true);
    let (_end, mut lines, _writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, booked).await;
    let (_, key) = until_a_key(&mut lines).await;
    let secret = secret_kept(dir.path());
    assert_eq!(
        key,
        key_over(&secret, "sand-box-1", PLACED_WAY),
        "the key is of the worker's name and the way its make booked it over"
    );
    assert_ne!(
        key,
        placed_key(&secret, "sand-box-1"),
        "and is no key of the name alone"
    );
}

// A machine swears by the key the machine that made it says, over
// a link a key a hand pinned proved. A worker this node dialled
// made nothing here: a key it says, from a place of its name or
// over a link a pinned key let in, is kept by no machine that
// dialled it.
#[tokio::test(start_paused = true)]
async fn a_key_a_worker_this_node_dialled_says_is_not_kept() {
    let dialled: [(Far, Shaped); 2] = [(MADE, placed_by_its_name), (KEYED, as_it_came)];
    for (n, (far, shaped)) in dialled.into_iter().enumerate() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (_end, _lines, mut writing) =
            skiff_linking_as(&skiff, (dir.path(), false), far, (shaped, true)).await;
        let forged = json!({"SwearBy": {"key": key_of(SECRET, "skiff")}});
        says_written(&mut writing, &forged).await;
        heard_saying(&skiff, &mut writing, &format!("forged-{n}")).await;
        assert!(
            !places_in(dir.path()).state.join("sworn-by").exists(),
            "a key worker {n} says, one skiff dialled, is kept"
        );
    }
}
