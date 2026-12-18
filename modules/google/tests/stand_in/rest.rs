//! The rest of the unread inbox: asked of Gmail only while something
//! says it is wanted, each piece once, and let go after.

use google::api::Google;
use google::rest;
use google::watch::Watch;
use jiff::{SignedDuration, Zoned};

use super::{StandIn, credentials, gmail, now};

/// The stand-in's Gmail, with one unread piece a list sent that Gmail
/// didn't mark important.
fn unmarked(path: &str, body: &str) -> (u16, String) {
    if path.starts_with("GET /gmail/v1/users/me/messages?") && path.contains("-is%3Aimportant") {
        return (
            200,
            r#"{"messages": [{"id": "listed", "threadId": "t9"}]}"#.into(),
        );
    }
    if path.starts_with("GET /gmail/v1/users/me/messages/listed?") {
        return (
            200,
            r#"{"id": "listed", "threadId": "t9", "internalDate": "1793046000000",
                "payload": {"headers": [{"name": "From", "value": "A List <list@example.com>"},
                {"name": "List-Id", "value": "<planted.example.com>"},
                {"name": "Subject", "value": "Planted"}]}}"#
                .into(),
        );
    }
    gmail(path, body)
}

/// How many times the stand-in was asked what `line` opens.
fn asked(stand_in: &StandIn, line: &str) -> usize {
    stand_in
        .heard()
        .iter()
        .filter(|heard| heard.line.starts_with(line))
        .count()
}

/// `now` and this many milliseconds.
fn later(milliseconds: i64) -> Zoned {
    now().saturating_add(SignedDuration::from_millis(milliseconds))
}

#[test]
fn the_rest_is_asked_of_gmail_only_while_it_is_wanted() {
    let stand_in = StandIn::new(unmarked);
    let path = credentials("rest", now().timestamp().as_millisecond() + 3_600_000);
    let mut watch = Watch::new(Google::new(stand_in.origins()), path, None);
    let searches = |stand_in: &StandIn| {
        stand_in
            .heard()
            .iter()
            .filter(|heard| heard.line.contains("-is%3Aimportant"))
            .count()
    };

    let unasked = watch.look(&now()).clone();
    assert_eq!(unasked.rest, None);
    assert_eq!(searches(&stand_in), 0, "Gmail was asked for it unwanted");

    // Wanted, it is held from the next look, and asked nothing here.
    assert_eq!(watch.want_rest(&now()).rest, None);
    assert_eq!(searches(&stand_in), 0);
    let held = watch.look(&later(60_000)).clone();
    let rest = held.rest.expect("the rest is held");
    let said: Vec<_> = rest
        .iter()
        .map(|mail| (mail.id.as_str(), mail.sort.word()))
        .collect();
    assert_eq!(said, [("listed", "list")]);
    assert_eq!(held.mail.len(), 2, "what wants him is held as it was");
    assert_eq!(searches(&stand_in), 1);

    // Still wanted a round on, it is listed again and no piece asked
    // for twice.
    watch.want_rest(&later(60_000));
    watch.look(&later(120_000));
    assert_eq!(searches(&stand_in), 2);
    assert_eq!(
        asked(&stand_in, "GET /gmail/v1/users/me/messages/listed?"),
        1
    );

    // Unsaid for longer than it lasts, it is let go and Gmail left be.
    let gone = watch.look(&later(61_000 + rest::LASTS)).clone();
    assert_eq!(gone.rest, None);
    assert_eq!(searches(&stand_in), 2);
    assert_eq!(gone.mail.len(), 2);
}
