//! A window's ask to be joined back: which words are taken as what
//! they name, how a window and a link's end write it, and which
//! refusals read as a build from before it.

use crate::wire::Request;
use crate::wire::join_back::{JoinBack, from_before};

/// The token a window waits by, as these tests say one.
const TOKEN: &str = "0123456789abcdef";

/// An ask as a window says one, of the session held as `ab12` on
/// tern, with nothing said of the machine the window waits on.
fn asked() -> JoinBack {
    JoinBack {
        machine: "tern".to_owned(),
        held: "ab12".to_owned(),
        token: TOKEN.to_owned(),
        from: None,
    }
}

// Each word ends up in a command line some machine runs, on this one
// or over SSH, so a word that could read there as an option, a path
// or a second command is taken by no node.
#[test]
fn an_ask_is_shaped_only_where_each_word_is_what_it_names() {
    assert!(asked().shaped(), "a window's own ask");
    let from_a_link = JoinBack {
        from: Some("kestrel".to_owned()),
        ..asked()
    };
    assert!(from_a_link.shaped(), "and one a link's end hands on");
    let unshaped = [
        JoinBack {
            machine: "-oProxyCommand=sh".to_owned(),
            ..asked()
        },
        JoinBack {
            machine: String::new(),
            ..asked()
        },
        JoinBack {
            held: "ab12; reboot".to_owned(),
            ..asked()
        },
        JoinBack {
            held: String::new(),
            ..asked()
        },
        JoinBack {
            token: "../ab12.sock".to_owned(),
            ..asked()
        },
        JoinBack {
            token: TOKEN.to_uppercase(),
            ..asked()
        },
        JoinBack {
            token: TOKEN[..15].to_owned(),
            ..asked()
        },
        JoinBack {
            from: Some("kestrel wren".to_owned()),
            ..asked()
        },
    ];
    for join in unshaped {
        assert!(!join.shaped(), "{join:?} is shaped as no such ask");
    }
}

// A window names no machine it waits on: only a link's end knows
// which machine its far end is, and a node starts a stream only for
// an ask that says one. So a window's ask writes no such key, and
// one that says it is read with it.
#[test]
fn a_window_writes_no_machine_it_waits_on_and_a_links_end_is_read_with_one() {
    let said = format!(r#"{{"JoinBack":{{"machine":"tern","held":"ab12","token":"{TOKEN}"}}}}"#);
    let written = serde_json::to_string(&Request::JoinBack(asked())).expect("it writes");
    assert_eq!(written, said, "a window's ask");
    let handed = said.replace(r#""}}"#, r#"","from":"kestrel"}}"#);
    let Request::JoinBack(read) = serde_json::from_str(&handed).expect("it reads") else {
        panic!("{handed} reads as another ask");
    };
    assert_eq!(read.from.as_deref(), Some("kestrel"));
}

// A window falls back to the words it joined by before only where
// this machine itself says the other is a build from before the ask.
// What the far machine says is its own word and may be anything, so
// nothing but these two sentences, whole and about that machine,
// reads as one.
#[test]
fn only_this_machines_own_word_of_a_build_from_before_reads_as_one() {
    let older = [
        "tern's link here is too old to carry an ask to join a window back",
        "tern's mycelium is too old to join a window back",
    ];
    for why in older {
        assert!(from_before("tern", why), "{why}");
        assert!(!from_before("wren", why), "said of another machine: {why}");
        let more = format!("{why}; and more");
        assert!(!from_before("tern", &more), "with words after it: {more}");
    }
    let other = [
        "tern's mycelium is too old to say what its sessions use",
        "tern reads no session held as ab12 on tern now",
        "",
    ];
    for why in other {
        assert!(!from_before("tern", why), "{why}");
    }
}
