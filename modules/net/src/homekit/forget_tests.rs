//! What `forget` forgets here, and what it says and offers, by each
//! answer the accessory can give.

use std::io;

use ring::rand::SystemRandom;

use super::super::http::unlike;
use super::super::pairing::Controller;
use super::super::session::Session;
use super::super::tests::{Scripted, device, over, scripted, sealed};
use super::*;

fn unreached() -> Unverified {
    Unverified::Unreached(Failure::new(
        Exit::Unavailable,
        "living-room can't be reached",
    ))
}

fn broke_off() -> Missed {
    Missed::Unreached(io::Error::from(io::ErrorKind::ConnectionReset))
}

/// The accessory's answer to `path` with the HTTP `status`.
fn answered(path: &str, status: u16) -> Missed {
    Missed::Answered {
        path: path.to_owned(),
        status,
    }
}

#[test]
fn forget_takes_here_alone_after_it() {
    assert_eq!(here(&[]), Some(false), "plain forget asks the accessory");
    assert_eq!(
        here(&["here"]),
        Some(true),
        "forget here forgets here alone"
    );
    for words in [&["there"][..], &["here", "now"]] {
        assert_eq!(here(words), None, "forget took {words:?}");
    }
}

#[test]
fn forget_forgets_here_only_where_the_accessory_cant_still_hold_the_pairing() {
    let device = device("mac:02:00:00:00:a0:00", "living-room");
    let forgets = |asked, here| forgetting(&device, asked, here);
    assert_eq!(
        forgets(Ok(()), false).expect("it forgets"),
        Forgot::Both,
        "an accessory that forgot this machine isn't said to have kept it"
    );
    assert_eq!(
        forgets(Err(Unverified::Missed(Missed::Forgotten)), false).expect("it forgets here"),
        Forgot::Before,
        "one that proved itself and refused this machine holds nothing net can use"
    );
    for (unasked, what) in [
        (unreached(), "one that can't be reached"),
        (Unverified::Missed(broke_off()), "one that broke off"),
        (
            Unverified::Missed(Missed::Forged),
            "an impostor signing as another",
        ),
        (
            Unverified::Missed(Missed::Said(Missed::AUTHENTICATION)),
            "an impostor refusing before it proves itself",
        ),
        (
            Unverified::Missed(answered("/pair-verify", 503)),
            "one putting verify off",
        ),
        (
            Unverified::Removing(Missed::Said(Missed::AUTHENTICATION)),
            "one that proved itself and refused to forget",
        ),
        (
            Unverified::Removing(Missed::Said(Missed::BUSY)),
            "one that proved itself and put forgetting off",
        ),
        (
            Unverified::Removing(broke_off()),
            "one whose answer to forgetting was lost",
        ),
    ] {
        let kept = forgets(Err(unasked), false);
        assert!(kept.is_err(), "{what} made net forget: {kept:?}");
    }
    let here = forgets(Err(unreached()), true).expect("told to forget here");
    assert!(
        matches!(&here, Forgot::Here(why) if why.contains("can't be reached")),
        "forget here says why the accessory didn't forget: {here:?}"
    );
}

/// What forget offers once it kept a pairing.
enum Offer {
    Again,
    Here,
    Nothing,
}

/// Each of `rows` kept: the answer, the exit, the offer, what the
/// accessory did by the line's opening, and words of the reason said.
fn holds(rows: Vec<(Unverified, Exit, Offer, &str, &str)>) {
    let device = device("mac:02:00:00:00:a0:00", "living-room");
    for (unasked, exit, offer, did, because) in rows {
        let row = format!("{unasked:?}");
        let again = matches!(offer, Offer::Again);
        // Inside the session the accessory has proved itself, so every
        // reason it gave is its own word, opening with its name; a break
        // or a lost frame is none of its saying. Before the session, what
        // only it could say is hedged as what answered at its address.
        let own = match &unasked {
            Unverified::Removing(Missed::Unreached(error)) => http::is_unlike(error),
            Unverified::Removing(_) => true,
            _ => false,
        };
        let hedged = matches!(
            unasked,
            Unverified::Missed(
                Missed::Forged
                    | Missed::Said(Missed::UNAVAILABLE | Missed::MAX_TRIES | Missed::MAX_PEERS)
            )
        );
        let kept = kept_because(&device, unasked);
        let offered = match offer {
            Offer::Again => Some("net devices mac:02:00:00:00:a0:00 forget"),
            Offer::Here => Some("net devices mac:02:00:00:00:a0:00 forget here"),
            Offer::Nothing => None,
        };
        assert_eq!(
            (kept.exit, kept.then.as_deref(), kept.what.as_str()),
            (
                exit,
                offered,
                format!("living-room {did}, so its pairing is kept").as_str()
            ),
            "{row} exits, offers or says otherwise: {kept}"
        );
        let why = kept.why.expect("a kept pairing says why");
        assert!(why.contains(because), "{row} says why as {why:?}");
        assert!(
            !own || why.starts_with("living-room "),
            "{row} says the proven accessory's word after something: {why:?}"
        );
        assert!(
            !hedged || why.starts_with("what answered at living-room's address "),
            "{row} says what an unproven answer claims as the accessory's word: {why:?}"
        );
        // Offered the same ask again, it's told the way out where the
        // accessory keeps on, which no other offer needs, in words: the
        // only command to type is the try line, which the kit draws
        // whole.
        let named = why.ends_with(
            "; if it keeps on, the same ask with the word \"here\" added forgets it here alone",
        );
        assert!(
            !why.contains("net devices"),
            "{row} names a command outside the try line: {why:?}"
        );
        assert_eq!(
            named, again,
            "{row} names forget here otherwise than where forget is offered again: {why:?}"
        );
    }
}

#[test]
fn a_pairing_kept_where_the_accessory_couldnt_be_asked_offers_forget_here_or_nothing() {
    holds(vec![
        (
            unreached(),
            Exit::Unavailable,
            Offer::Here,
            "couldn't be asked to forget this machine",
            "can't be reached",
        ),
        // The kept key is mended only by pairing anew.
        (
            Unverified::Missed(Missed::Unkept),
            Exit::Failed,
            Offer::Here,
            "couldn't be asked to forget this machine",
            "net keeps for living-room doesn't open",
        ),
        // Reset on its own screen, it signs with a new key.
        (
            Unverified::Missed(Missed::Forged),
            Exit::Refused,
            Offer::Here,
            "couldn't prove it's the accessory paired here (one reset since can't)",
            "isn't the accessory it says it is",
        ),
        (
            Unverified::Missed(Missed::Unlike("its answer isn't TLV8")),
            Exit::Refused,
            Offer::Nothing,
            "couldn't prove it's the accessory paired here",
            "its answer isn't TLV8",
        ),
        (
            Unverified::Missed(Missed::Unrandom),
            Exit::Failed,
            Offer::Nothing,
            "wasn't asked to forget this machine",
            "couldn't make a HomeKit key",
        ),
        (
            Unverified::Missed(Missed::Unsealed),
            Exit::Failed,
            Offer::Nothing,
            "wasn't asked to forget this machine",
            "seal a message",
        ),
    ]);
}

#[test]
fn a_pairing_kept_where_verify_was_refused_offers_forget_here() {
    holds(vec![
        (
            Unverified::Missed(Missed::Said(Missed::AUTHENTICATION)),
            Exit::Refused,
            Offer::Here,
            "wouldn't be asked to forget this machine",
            "before proving it's the accessory",
        ),
        // At verify nothing has proved itself, so each is what answered.
        (
            Unverified::Missed(Missed::Said(Missed::UNAVAILABLE)),
            Exit::Refused,
            Offer::Here,
            "wouldn't be asked to forget this machine",
            "what answered at living-room's address says it's paired with another HomeKit home",
        ),
        // It takes no more tries until it's reset, so a second ask can't
        // land.
        (
            Unverified::Missed(Missed::Said(Missed::MAX_TRIES)),
            Exit::Refused,
            Offer::Here,
            "wouldn't be asked to forget this machine",
            "what answered at living-room's address says it takes no more tries: \
             the accessory takes them again once it's reset on its own screen",
        ),
        (
            Unverified::Missed(answered("/pair-verify", 470)),
            Exit::Refused,
            Offer::Here,
            "wouldn't be asked to forget this machine",
            "refused /pair-verify, answering HTTP 470",
        ),
        (
            Unverified::Missed(Missed::Said(Missed::MAX_PEERS)),
            Exit::Refused,
            Offer::Here,
            "wouldn't be asked to forget this machine",
            "what answered at living-room's address says it holds as many pairings as it takes",
        ),
        // Inside the session each is the proven accessory's own word, said
        // as the code it said, since pair's reading of it can't be true of
        // one that has just taken this machine's pairing.
        (
            Unverified::Removing(Missed::Said(Missed::MAX_TRIES)),
            Exit::Refused,
            Offer::Here,
            "refused to forget this machine",
            "living-room refused, with HomeKit's error 5: HomeKit gives that error when \
             pairing anew",
        ),
        (
            Unverified::Removing(Missed::Said(Missed::UNAVAILABLE)),
            Exit::Refused,
            Offer::Here,
            "refused to forget this machine",
            "living-room refused, with HomeKit's error 6: HomeKit gives that error",
        ),
        (
            Unverified::Removing(Missed::Said(Missed::MAX_PEERS)),
            Exit::Refused,
            Offer::Here,
            "refused to forget this machine",
            "living-room refused, with HomeKit's error 4: HomeKit gives that error",
        ),
    ]);
}

#[test]
fn a_pairing_kept_where_the_accessory_broke_off_or_put_it_off_offers_forget_again() {
    let yet = "wasn't asked to forget this machine yet";
    holds(vec![
        (
            Unverified::Missed(broke_off()),
            Exit::TryAgain,
            Offer::Again,
            "broke off before being asked",
            "broke off",
        ),
        // An answer that isn't HTTP is a connection broken as far as
        // forget can tell, and why tells of forgetting it here for one
        // that keeps on.
        (
            Unverified::Missed(Missed::Unreached(unlike(
                "it doesn't start with an HTTP status",
            ))),
            Exit::TryAgain,
            Offer::Again,
            "broke off before being asked",
            "doesn't start with an HTTP status",
        ),
        (
            Unverified::Missed(Missed::Said(Missed::BUSY)),
            Exit::TryAgain,
            Offer::Again,
            yet,
            "pairing with something else",
        ),
        (
            Unverified::Missed(Missed::Said(Missed::BACKOFF)),
            Exit::TryAgain,
            Offer::Again,
            yet,
            "waits before taking another",
        ),
        (
            Unverified::Missed(answered("/pair-verify", 429)),
            Exit::TryAgain,
            Offer::Again,
            yet,
            "put off answering /pair-verify, with HTTP 429",
        ),
        (
            Unverified::Missed(answered("/pair-verify", 503)),
            Exit::TryAgain,
            Offer::Again,
            yet,
            "HTTP 503",
        ),
        // The next ask finds out whether it forgot.
        (
            Unverified::Removing(broke_off()),
            Exit::TryAgain,
            Offer::Again,
            "was asked to forget this machine, but its answer was lost",
            "broke off",
        ),
        // A sealed answer that opened yet isn't HTTP came, so it isn't
        // lost, and may follow a forgetting.
        (
            Unverified::Removing(Missed::Unreached(unlike(
                "it doesn't start with an HTTP status",
            ))),
            Exit::TryAgain,
            Offer::Again,
            "was asked to forget this machine, but its answer can't be read",
            "living-room answered with what net can't read as HTTP: \
             it doesn't start with an HTTP status;",
        ),
        (
            Unverified::Removing(Missed::Said(Missed::BUSY)),
            Exit::TryAgain,
            Offer::Again,
            "put off forgetting this machine",
            "pairing with something else",
        ),
        (
            Unverified::Removing(answered("/pairings", 503)),
            Exit::TryAgain,
            Offer::Again,
            "put off forgetting this machine",
            "put off answering /pairings",
        ),
    ]);
}

#[test]
fn a_pairing_kept_where_the_proven_accessory_refused_to_forget_says_so_and_offers_here() {
    let rows = vec![
        (
            Unverified::Removing(Missed::Said(Missed::AUTHENTICATION)),
            Exit::Refused,
            Offer::Here,
            "refused to forget this machine",
            "won't take remove-pairing from this machine",
        ),
        (
            Unverified::Removing(answered("/pairings", 470)),
            Exit::Refused,
            Offer::Here,
            "refused to forget this machine",
            "refused /pairings, answering HTTP 470",
        ),
        // Unlike HAP is what answered, not net, so it's a refusal by
        // forget's exits.
        (
            Unverified::Removing(Missed::Unlike("it answered as another step")),
            Exit::Refused,
            Offer::Here,
            "refused to forget this machine",
            "doesn't speak HomeKit",
        ),
    ];
    holds(rows);
    let device = device("mac:02:00:00:00:a0:00", "living-room");
    let refused = Unverified::Removing(Missed::Said(Missed::AUTHENTICATION));
    let said = kept_because(&device, refused).to_string();
    assert!(
        !said.contains("before proving"),
        "a refusal after the accessory proved itself is said as one before: {said}"
    );
}

/// What remove-pairing missed over `session`.
fn removing(mut session: Session<Scripted>) -> Unverified {
    let controller = Controller::new(&SystemRandom::new()).expect("a controller");
    Unverified::Removing(pairing::remove(&mut session, &controller).expect_err("it missed"))
}

#[test]
fn only_a_sealed_answer_that_opened_and_isnt_http_is_said_as_unreadable() {
    let device = device("mac:02:00:00:00:a0:00", "living-room");
    let not_http = || removing(scripted(&[b"HTTP/1.1 099\r\n\r\n".to_vec()]));
    let unread = kept_because(&device, not_http());
    assert_eq!(
        unread.what,
        "living-room was asked to forget this machine, but its answer can't be read, \
         so its pairing is kept",
        "a proven accessory's answer that isn't HTTP is said otherwise: {unread}"
    );
    // One flipped bit on the wire, from anyone on the path, fails the
    // frame's tag, and a length past HAP's is refused before any tag is
    // read: nothing proved those bytes the accessory's, so neither names
    // it as their sender.
    let mut flipped = sealed(&[b"HTTP/1.1 200 OK\r\n\r\n".to_vec()]);
    flipped.get_mut()[4] ^= 1;
    let mut long = sealed(&[b"HTTP/1.1 200 OK\r\n\r\n".to_vec()]);
    long.get_mut()[..2].copy_from_slice(&1025u16.to_le_bytes());
    for (wire, because) in [
        (flipped, "a frame didn't open under the session's key"),
        (long, "a frame said it was longer than HAP allows"),
    ] {
        let lost = kept_because(&device, removing(over(wire)));
        assert_eq!(
            (lost.what.as_str(), lost.why.as_deref().unwrap_or_default()),
            (
                "living-room was asked to forget this machine, but its answer was lost, \
                 so its pairing is kept",
                format!(
                    "the session with living-room lost an answer: {because}; if it keeps on, \
                     the same ask with the word \"here\" added forgets it here alone"
                )
                .as_str()
            ),
            "a frame that proved nothing is said as the accessory's answer: {lost}"
        );
    }
    // Forgotten here at Joel's word, its reason still names the
    // accessory, as the record's why_not is read alone.
    let here = forgetting(&device, Err(not_http()), true).expect("forgotten here");
    assert_eq!(
        here,
        Forgot::Here(
            "living-room answered with what net can't read as HTTP: \
             it doesn't start with an HTTP status"
                .to_owned()
        ),
        "forget here says an unreadable answer without the accessory"
    );
}

#[test]
fn forget_says_what_each_side_forgot() {
    // A name from outside is said on one line, its blanks closed.
    let line = |forgot| forgot_line("living\n  room", &forgot);
    assert_eq!(
        line(Forgot::Both),
        "Forgot living room, and it forgot this machine.\n"
    );
    assert_eq!(
        line(Forgot::Before),
        "Forgot living room here; it had already forgotten this machine.\n"
    );
    assert_eq!(
        line(Forgot::Here("living room can't\nbe reached".to_owned())),
        "Forgot living room here, but it didn't say it forgot this machine: \
         living room can't be reached.\n  \
         Disconnect it from HomeKit on its own screen before pairing again.\n"
    );
}
