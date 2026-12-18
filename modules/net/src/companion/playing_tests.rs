//! What an Apple TV says it plays, read from keyed archives shaped as
//! `tvOS` 18 sends them, and asked over a scripted session
//! (`session_tests.rs`).

use plist::Uid;

use super::*;
use crate::companion::session::tests::{response, sent, session, told};

/// A moment by Apple's clock, and the same a minute on by the Unix one.
const AT: f64 = 787_000_000.0;
const A_MINUTE_ON: f64 = AT + APPLES_EPOCH + 60.0;

fn uid(at: u64) -> Plist {
    Plist::Uid(Uid::new(at))
}

fn dictionary<const N: usize>(fields: [(&str, Plist); N]) -> Plist {
    Plist::Dictionary(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

fn class(name: &str) -> Plist {
    dictionary([
        ("$classname", Plist::String(name.to_owned())),
        (
            "$classes",
            Plist::Array(vec![Plist::String(name.to_owned()), "NSObject".into()]),
        ),
    ])
}

/// A keyed archive of `objects`, the root first after null, written as
/// the binary property list it comes in.
fn archived(objects: Vec<Plist>) -> Vec<u8> {
    let mut all = vec![Plist::String("$null".to_owned())];
    all.extend(objects);
    let whole = dictionary([
        ("$version", Plist::Integer(100_000.into())),
        ("$archiver", "NSKeyedArchiver".into()),
        ("$top", dictionary([("root", uid(1))])),
        ("$objects", Plist::Array(all)),
    ]);
    let mut bytes = Vec::new();
    whole
        .to_writer_binary(&mut bytes)
        .expect("the case's archive writes");
    bytes
}

/// An episode playing, made up, as a show's app tells it.
fn an_episode(rate: f64) -> Vec<u8> {
    archived(vec![
        dictionary([
            ("playbackRate", uid(2)),
            ("metadata", uid(3)),
            ("rawTimedMetadata", uid(0)),
            ("$class", uid(13)),
        ]),
        Plist::Real(rate),
        dictionary([
            ("title", uid(4)),
            ("episodeTitle", uid(5)),
            ("genre", uid(6)),
            ("seasonNumber", uid(7)),
            ("episodeNumber", uid(8)),
            ("duration", uid(9)),
            ("timeOffset", uid(10)),
            ("timestamp", uid(11)),
            ("bundleID", uid(12)),
            ("showID", uid(0)),
            ("isAppleOriginal", Plist::Boolean(false)),
            ("$class", uid(14)),
        ]),
        "The Show".into(),
        "The Episode".into(),
        "Drama".into(),
        Plist::Integer(2.into()),
        Plist::Integer(4.into()),
        Plist::Real(1800.0),
        Plist::Real(600.0),
        Plist::Real(AT),
        "com.example.shows".into(),
        class("TVRCNowPlayingInfo"),
        class("TVRCNowPlayingMetadata"),
    ])
}

#[test]
fn an_episode_says_its_title_place_and_where_it_stands_now() {
    let playing = playing_in(&an_episode(1.0), A_MINUTE_ON).expect("it reads");
    assert_eq!(
        playing,
        Playing {
            title: Some("The Show".to_owned()),
            episode: Some("The Episode".to_owned()),
            season: Some(2),
            number: Some(4),
            genre: Some("Drama".to_owned()),
            app: Some("com.example.shows".to_owned()),
            moving: true,
            position_s: Some(660.0),
            duration_s: Some(1800.0),
        },
        "a minute on, it has played a minute past where it said"
    );
    assert_eq!(
        titled(&playing).as_deref(),
        Some("The Show: The Episode, S2 E4"),
        "its title, episode and place"
    );
    assert_eq!(
        standing(&playing),
        "playing, 11:00 of 30:00",
        "how far through"
    );
}

#[test]
fn a_paused_title_stands_where_it_said() {
    let playing = playing_in(&an_episode(0.0), A_MINUTE_ON).expect("it reads");
    assert!(!playing.moving, "a rate of nought is paused");
    assert_eq!(
        playing.position_s,
        Some(600.0),
        "paused, it hasn't moved on"
    );
    assert_eq!(standing(&playing), "paused, 10:00 of 30:00", "said paused");
}

#[test]
fn a_rate_alone_says_only_that_it_plays() {
    let archive = archived(vec![
        dictionary([("playbackRate", uid(2)), ("$class", uid(3))]),
        Plist::Real(1.0),
        class("TVRCNowPlayingInfo"),
    ]);
    let playing = playing_in(&archive, A_MINUTE_ON).expect("it reads");
    assert!(
        playing.moving && playing.title.is_none(),
        "it plays, untitled: {playing:?}"
    );
    assert_eq!(titled(&playing), None, "no title is no line");
    assert_eq!(standing(&playing), "playing", "nor any place");
}

#[test]
fn what_isnt_a_keyed_archive_says_nothing() {
    assert_eq!(playing_in(b"not a plist", AT), None, "not a property list");
    let mut bytes = Vec::new();
    Plist::Array(vec![])
        .to_writer_binary(&mut bytes)
        .expect("it writes");
    assert_eq!(
        playing_in(&bytes, AT),
        None,
        "a property list but no archive"
    );
}

#[test]
fn a_clock_says_hours_only_past_one() {
    assert_eq!(clock(5.4), "0:05", "seconds");
    assert_eq!(clock(3723.0), "1:02:03", "past an hour");
}

fn tells(id: &str, content: Opack) -> Opack {
    Opack::map([
        ("_i", Opack::Text(id.to_owned())),
        ("_t", Opack::Int(1)),
        ("_c", content),
    ])
}

#[test]
fn it_asks_for_now_playing_then_reads_what_it_tells_past_all_else() {
    let mut session = session(told(&[
        response(1, Opack::map([("state", Opack::Int(3))])),
        response(3, Opack::map([])),
        tells("SystemStatus", Opack::map([])),
        tells(
            "NowPlayingInfo",
            Opack::map([("NowPlayingInfoKey", Opack::Data(an_episode(1.0)))]),
        ),
    ]));
    let (awake, playing) = asked(&mut session, A_MINUTE_ON).expect("it answers");
    assert_eq!(awake, Some(true), "a state of 3 is awake");
    assert_eq!(
        playing.and_then(|playing| playing.title).as_deref(),
        Some("The Show"),
        "what it told was read"
    );
    let asks: Vec<_> = sent(&session)
        .iter()
        .map(|message| {
            message
                .get("_i")
                .and_then(Opack::text)
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert_eq!(
        asks,
        [
            "FetchAttentionState",
            "_interest",
            "FetchCurrentNowPlayingInfoEvent"
        ],
        "awake asked, now playing wanted, then fetched"
    );
    let wanted = sent(&session)[1]
        .get("_c")
        .and_then(|c| c.get("_regEvents"))
        .cloned();
    assert_eq!(
        wanted,
        Some(Opack::List(vec![Opack::Text("NowPlayingInfo".to_owned())])),
        "it wants now playing told"
    );
}

#[test]
fn an_apple_tv_that_wont_fetch_now_playing_says_nothing_plays() {
    let refused = Opack::map([
        ("_t", Opack::Int(3)),
        ("_x", Opack::Int(3)),
        ("_em", Opack::Text("No request handler".to_owned())),
    ]);
    let mut session = session(told(&[
        response(1, Opack::map([("state", Opack::Int(1))])),
        refused,
    ]));
    let (awake, playing) = asked(&mut session, AT).expect("it answers");
    assert_eq!(awake, Some(false), "a state of 1 is asleep");
    assert_eq!(playing, None, "an older Apple TV tells nothing of it");
}
