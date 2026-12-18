//! Cases of the read ask on the daemon's own socket: that he read a
//! landing is taken from a connection proved the shell's and from no
//! other. What the ask answers of its keys is in read.rs. Beside
//! `main_pressed_tests.rs`, which is near its length.

use super::*;

/// A landing's own key, as the launcher reads it by.
const KEY: &str = "s core.nix#12505 2026-12-17T01:58:11.204Z";

/// What a read of the one landing served is answered on the daemon's
/// socket, where a stand-in says `shell` of the connection it came on,
/// and the landings the loop was told he read.
fn read_as(name: &str, shell: Proof) -> (Value, Vec<Vec<String>>) {
    let Stood {
        folder,
        socket,
        heard,
        landings,
        ..
    } = stood(name, Some(shell));
    let served = json!({"key": format!("landed:agents:{KEY}"), "kind": "landed",
        "landed": {"key": KEY, "read": null}});
    landings.hold([served].into_iter());
    let answer = asked_alone(&socket, &json!({"id": 1, "ask": "read", "keys": [KEY]}));
    let _ = std::fs::remove_dir_all(&folder);
    let read = heard.try_iter().filter_map(|said| match said {
        Heard::Read(keys, _) => Some(keys),
        _ => None,
    });
    (answer, read.collect())
}

/// The launcher's read of a landing is told the loop and answered its
/// count. The same ask from another program of his account, as a shell
/// sent it on 17 December 2026, is refused and tells the loop nothing,
/// so his record of what he read says only what he did.
#[test]
fn the_daemons_socket_takes_a_read_from_its_shell_alone() {
    let (answer, read) = read_as("read-by-shell", |_| Ok(()));
    assert_eq!(
        (&answer["read"], read),
        (&json!(1), vec![vec![KEY.to_owned()]]),
        "the shell's read of a landing wasn't told the loop once and counted: {answer}"
    );
    let another: Proof = |_| Err(agents::asker::REFUSED.to_string());
    let (answer, read) = read_as("read-by-another", another);
    assert_eq!(
        (&answer["error"]["code"], read.len()),
        (&json!("refused"), 0),
        "a read another program sent wasn't refused with the loop told nothing: {answer}"
    );
}
