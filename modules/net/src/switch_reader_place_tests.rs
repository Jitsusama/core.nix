//! The tests of where the switch's reader takes a round as made, from the
//! kernel's routes as a little-endian machine lists them and each link's
//! kind, and of a round read both before and after.

use super::*;

/// The kernel's routes' first line, naming their columns.
const HEADER: &str =
    "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n";

/// The switch's address in every case.
const SWITCH: &str = "10.0.0.30";

/// A route the kernel lists: its link, where it goes, through what, its
/// flags, metric and mask, each as the kernel prints it.
fn route(link: &str, to: &str, through: &str, flags: &str, metric: &str, mask: &str) -> String {
    format!("{link}\t{to}\t{through}\t{flags}\t0\t0\t{metric}\t{mask}\t0\t0\t0\n")
}

/// The routes `rows` under the header.
fn table(rows: &[String]) -> String {
    rows.iter()
        .fold(HEADER.to_owned(), |table, row| table + row)
}

/// Routes at home, on the switch's network of 10.0.0.0: reached directly
/// over Wi-Fi, and the rest through the gateway at 10.0.0.1.
fn home() -> Vec<String> {
    vec![
        route("wlan0", "00000000", "0100000A", "0003", "600", "00000000"),
        route("wlan0", "0000000A", "00000000", "0001", "600", "00FFFFFF"),
    ]
}

/// The same away, on a network of 10.9.8.0, through its gateway at
/// 10.9.8.1.
fn away() -> Vec<String> {
    vec![
        route("wlan0", "00000000", "0108090A", "0003", "600", "00000000"),
        route("wlan0", "0008090A", "00000000", "0001", "600", "00FFFFFF"),
    ]
}

/// Each link as the kernel says it: Ethernet and Wi-Fi cards alike, a
/// bridge made in the machine, one whose device can't be read, a tunnel,
/// a modem, and a link gone since the routes were read.
fn kind(link: &str) -> Option<Link> {
    let (kind, hardware) = match link {
        "wlan0" | "eth0" => (1, Some(true)),
        "br0" => (1, Some(false)),
        "hid0" => (1, None),
        "wg0" => (65_534, Some(false)),
        "ppp0" => (512, Some(false)),
        _ => return None,
    };
    Some(Link { kind, hardware })
}

/// `rows` with `more` after them.
fn with(rows: Vec<String>, more: &[String]) -> Vec<String> {
    rows.into_iter().chain(more.iter().cloned()).collect()
}

/// What a round there is taken as, by name.
const fn which(place: &Place) -> &'static str {
    match place {
        Place::Home(_) => "home",
        Place::Away(_) => "away",
        Place::Untold(_) => "untold",
    }
}

/// Asserts each of `cases`, a case, its routes, the address read and what
/// a round there is taken as, by name.
fn each_taken_as<const N: usize>(cases: [(&str, Vec<String>, &str, &str); N]) {
    for (case, rows, address, taken) in cases {
        let place = on_link(&table(&rows), address, kind);
        assert_eq!(
            which(&place),
            taken,
            "a round {case} was taken as made elsewhere than it is: {place:?}"
        );
    }
}

/// The line said of a round where the routes are `rows`.
fn said(rows: &[String]) -> Place {
    on_link(&table(rows), SWITCH, kind)
}

/// A place away, said for `why`.
fn away_for(why: &str) -> Place {
    Place::Away(format!(
        "rounds don't count toward the switch's silence while {why}"
    ))
}

#[test]
fn a_round_is_at_home_where_a_wired_or_wifi_link_reaches_the_switch_directly() {
    assert_eq!(
        said(&home()),
        Place::Home(
            "rounds count toward the switch's silence: the routes reach 10.0.0.30 directly over \
             wlan0"
                .into()
        ),
        "a round on the switch's own network wasn't said as at home"
    );
    each_taken_as([
        ("read with a port", home(), "10.0.0.30:8080", "home"),
        ("away on another network", away(), SWITCH, "away"),
        ("with no network at all", Vec::new(), SWITCH, "away"),
    ]);
}

#[test]
fn the_route_a_round_takes_is_the_narrowest_then_the_cheapest() {
    each_taken_as([
        (
            "where a narrower route goes through a gateway",
            with(
                home(),
                &[route(
                    "wlan0", "1E00000A", "0100000A", "0007", "0", "FFFFFFFF",
                )],
            ),
            SWITCH,
            "away",
        ),
        (
            "where a cheaper route as wide goes through a gateway",
            with(
                home(),
                &[route(
                    "eth0", "0000000A", "0100000A", "0003", "100", "00FFFFFF",
                )],
            ),
            SWITCH,
            "away",
        ),
        (
            "where a dearer route as wide, listed after, goes through a gateway",
            vec![
                route("wlan0", "0000000A", "00000000", "0001", "100", "00FFFFFF"),
                route("eth0", "0000000A", "0100000A", "0003", "600", "00FFFFFF"),
            ],
            SWITCH,
            "home",
        ),
        (
            "where a cheaper default goes through a gateway on a wire",
            vec![
                route("wlan0", "0000000A", "00000000", "0001", "600", "00FFFFFF"),
                route("eth0", "00000000", "0100000A", "0003", "100", "00000000"),
            ],
            SWITCH,
            "home",
        ),
        (
            "where its own network's metric is past 2^31, printed negative",
            vec![
                route("eth0", "00000000", "0100000A", "0003", "0", "00000000"),
                route("wlan0", "0000000A", "00000000", "0001", "-1", "00FFFFFF"),
            ],
            SWITCH,
            "home",
        ),
        (
            "where that metric is dearer than a gateway's route as wide",
            vec![
                route("wlan0", "0000000A", "00000000", "0001", "-1", "00FFFFFF"),
                route("eth0", "0000000A", "0100000A", "0003", "600", "00FFFFFF"),
            ],
            SWITCH,
            "away",
        ),
    ]);
}

#[test]
fn a_link_not_a_wired_or_wifi_card_is_said_as_away_and_one_unread_as_untold() {
    let over = |link: &str| {
        with(
            away(),
            &[route(link, "0000000A", "00000000", "0001", "0", "00FFFFFF")],
        )
    };
    assert_eq!(
        said(&over("wg0")),
        away_for("the routes reach 10.0.0.30 over wg0, which isn't a wired or Wi-Fi link"),
        "a tunnel's route over the switch's addresses, away, was taken as home"
    );
    assert_eq!(
        said(&over("br0")),
        away_for(
            "the routes reach 10.0.0.30 over br0, a link made in the machine, as a bridge or a \
             tap is, not a wired or Wi-Fi one"
        ),
        "a bridge's route over the switch's addresses, away, was taken as home"
    );
    for link in ["hid0", "gone0"] {
        assert_eq!(
            said(&over(link)),
            Place::Untold(format!(
                "the kind of {link}, the link the routes reach 10.0.0.30 over, can't be read, so \
                 every round counts toward the switch's silence as if made at home"
            )),
            "a link not wholly read wasn't said as untold"
        );
    }
    assert_eq!(
        which(&on_link(&table(&away()), "switch.home", kind)),
        "untold",
        "an address by name wasn't said as untold"
    );
}

#[test]
fn a_default_a_refusal_and_a_route_on_no_link_are_each_said_as_away() {
    for (case, rows, why) in [
        (
            "a default with no gateway over a wire",
            vec![route(
                "eth0", "00000000", "00000000", "0001", "0", "00000000",
            )],
            "the routes reach 10.0.0.30 only by eth0's default",
        ),
        (
            "a modem's default",
            vec![route(
                "ppp0", "00000000", "00000000", "0001", "0", "00000000",
            )],
            "the routes reach 10.0.0.30 only by ppp0's default",
        ),
        // The kernel lists a refusal on no link, as a host route.
        (
            "a refusal",
            with(
                home(),
                &[route("*", "1E00000A", "00000000", "0205", "0", "FFFFFFFF")],
            ),
            "the routes refuse 10.0.0.30",
        ),
        (
            "a blackhole",
            with(
                home(),
                &[route("*", "1E00000A", "00000000", "0005", "0", "FFFFFFFF")],
            ),
            "the routes list 10.0.0.30 on no link, as a blackhole is",
        ),
    ] {
        assert_eq!(
            said(&rows),
            away_for(why),
            "{case} wasn't said as away for what it is"
        );
    }
}

#[test]
fn routes_that_cant_be_read_are_said_as_untold() {
    let denied = io::Error::from(io::ErrorKind::PermissionDenied);
    assert_eq!(
        placed(Err(denied), SWITCH, kind),
        Place::Untold(
            "the kernel's routes can't be read (permission denied), so every round counts \
             toward the switch's silence as if made at home"
                .into()
        ),
        "routes that couldn't be read weren't said as untold, with why"
    );
    assert_eq!(
        placed(Ok(table(&home())), SWITCH, kind),
        said(&home()),
        "routes read weren't placed as the table says"
    );
}

#[test]
fn a_round_read_away_before_or_after_it_is_away() {
    let at = |word: &str| Place::Home(word.into());
    let gone = Place::Away("gone".into());
    let untold = Place::Untold("untold".into());
    for (case, before, after, taken) in [
        ("away after", at("here"), gone.clone(), gone.clone()),
        ("away before", gone.clone(), at("here"), gone.clone()),
        ("home both times", at("then"), at("now"), at("now")),
        ("untold before", untold.clone(), gone.clone(), gone.clone()),
        ("untold after", at("here"), untold.clone(), untold.clone()),
    ] {
        assert_eq!(
            before.either(after),
            taken,
            "a round {case} was taken as made elsewhere than it was"
        );
    }
}

#[test]
fn where_rounds_are_made_is_journalled_at_the_first_and_at_each_change() {
    let at = |word: &str| Place::Home(word.into());
    let gone = || Place::Away("gone".into());
    let mut placed = Placed::default();
    let rounds: Vec<(bool, Option<String>)> = [
        (at("home"), at("home")),
        (at("home"), at("home")),
        (at("home"), gone()),
        (gone(), at("home")),
        (gone(), gone()),
        (at("home"), at("home")),
        (at("home"), Place::Untold("untold".into())),
    ]
    .into_iter()
    .map(|(before, after)| placed.after(before, after))
    .collect();
    let line = |word: &str| Some(word.to_owned());
    assert_eq!(
        rounds,
        vec![
            (true, line("home")),
            (true, None),
            (false, line("gone")),
            (false, None),
            (false, None),
            (true, line("home")),
            (true, line("untold")),
        ],
        "a round's place wasn't counted as read, or was journalled other than at a change"
    );
}
