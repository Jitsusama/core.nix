//! The cases of the flag by which `mycelium carry` takes one pass of
//! a session's scratch ahead and carries nothing: what it names, and
//! beside which flags it is taken. A module of the command's cases,
//! whose imports they share.

use clap::error::ErrorKind;

use super::*;

/// The session whose pass `words` ask taken ahead, typed after a
/// carry of a hypha to tern, or how the command refuses them.
fn ahead(words: &[&str]) -> Result<Option<String>, ErrorKind> {
    let carry = ["mycelium", "carry", "QEST-20261112-HARBOR", "--to", "tern"];
    let typed = carry.iter().chain(words).copied();
    let line = Command::try_parse_from(typed).map_err(|refused| refused.kind())?;
    match line.action {
        Some(Action::Carry { order, .. }) => Ok(order.ahead),
        _ => panic!("the words typed are a carry's"),
    }
}

#[test]
fn a_pass_ahead_names_its_session_and_a_carry_with_none_asks_no_pass() {
    assert_eq!(
        ahead(&["--ahead", "0193-ab"]),
        Ok(Some("0193-ab".to_owned())),
        "the session typed isn't the one whose pass is asked"
    );
    assert_eq!(ahead(&[]), Ok(None), "a plain carry asks a pass ahead");
    assert_eq!(
        ahead(&["--ahead"]),
        Err(ErrorKind::InvalidValue),
        "a pass ahead of no session is taken"
    );
}

// A pass ahead carries nothing, so it is typed beside no word that
// says how a carry is ordered or taken back: each would be dropped
// unsaid where both were taken.
#[test]
fn a_pass_ahead_is_typed_beside_no_word_of_a_carrys_order() {
    let beside: [&[&str]; 5] = [
        &["--why", "its machine is let go"],
        &["--why", "its machine is let go", "--stands", "60"],
        &["--withdrawn"],
        &["--why", "its machine is let go", "--itself"],
        &["--though-unshown"],
    ];
    for words in beside {
        let typed = [&["--ahead", "0193-ab"], words].concat();
        assert_eq!(
            ahead(&typed),
            Err(ErrorKind::ArgumentConflict),
            "a pass ahead is taken beside {words:?}"
        );
    }
}
