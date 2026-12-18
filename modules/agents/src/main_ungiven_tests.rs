//! Cases of the ask that clears an answer of his that reached nobody,
//! on the daemon's own socket: it is taken from a connection proved
//! the shell's and from no other, as a read of a landing is. What the
//! ask answers of its keys is in wants/kept/ungiven.rs. Beside
//! `main_pressed_tests.rs`, which is near its length.

use agents::wants::kept::ungiven;

use super::*;

/// What a clearing of the one answer that reached nobody is answered
/// on the daemon's socket, where a stand-in says `shell` of the
/// connection it came on; how many such answers stand after; and how
/// many times the loop was told he cleared one.
fn cleared_as(name: &str, shell: Proof) -> (Value, usize, usize) {
    let Stood {
        folder,
        socket,
        heard,
        mut kept_wants,
        ..
    } = stood(name, Some(shell));
    // An answer the node refused that finds no ask reached nobody.
    let answer = json!({"want": "question@2026-12-15T12:00:00.000Z", "value": "ebb",
        "unreached": "no session goes by YAWL"});
    let _ = kept_wants.laid("YAWL", &answer, 1_797_336_000_000);
    let stand = kept_wants.ungiven().records();
    let keys: Vec<&Value> = stand.iter().map(|one| &one["key"]).collect();
    let ask = json!({"id": 1, "ask": ungiven::READ, "keys": keys});
    let answer = asked_alone(&socket, &ask);
    let _ = std::fs::remove_dir_all(&folder);
    let told = heard
        .try_iter()
        .filter(|said| matches!(said, Heard::UngivenRead));
    (answer, kept_wants.ungiven().records().len(), told.count())
}

/// The launcher's clearing of an answer that reached nobody takes it
/// away, is answered its count and is told the loop. The same ask
/// from another program of his account is refused, the answer stands
/// and the loop is told nothing: only he says he read it.
#[test]
fn the_daemons_socket_takes_a_clearing_from_its_shell_alone() {
    let cleared = cleared_as("ungiven-by-shell", |_| Ok(()));
    assert_eq!(
        (&cleared.0["read"], cleared.1, cleared.2),
        (&json!(1), 0, 1),
        "the shell's clearing wasn't counted, taken and told the loop once: {cleared:?}"
    );
    let another: Proof = |_| Err(agents::asker::REFUSED.to_string());
    let refused = cleared_as("ungiven-by-another", another);
    assert_eq!(
        (&refused.0["error"]["code"], refused.1, refused.2),
        (&json!("refused"), 1, 0),
        "a clearing another program sent wasn't refused with the answer standing and \
         the loop told nothing: {refused:?}"
    );
}
