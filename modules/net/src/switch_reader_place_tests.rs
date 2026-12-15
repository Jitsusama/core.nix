//! The tests of where the switch's reader takes a round as made, from the
//! kernel's routes as a little-endian machine lists them and each link's
//! kind, and of a round read both before and after.

use super::*;

/// The kernel's routes' first line, naming their columns.
const HEADER: &str =
    "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n";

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

/// Each link's kind as the kernel says it: Ethernet and Wi-Fi alike, a
/// tunnel's, a modem's, and a link gone since the routes were read.
fn kind(link: &str) -> Option<u32> {
    match link {
        "wlan0" | "eth0" => Some(1),
        "wg0" => Some(65_534),
        "ppp0" => Some(512),
        _ => None,
    }
}

/// `rows` with `more` after them.
fn with(rows: Vec<String>, more: &[String]) -> Vec<String> {
    rows.into_iter().chain(more.iter().cloned()).collect()
}

#[test]
fn a_round_is_at_home_where_a_wired_or_wifi_link_reaches_the_switch_directly() {
    let switch = "10.0.0.30";
    assert_eq!(
        on_link(&table(&home()), switch, kind),
        Place::Home(
            "rounds count toward the switch's silence: the routes reach 10.0.0.30 directly over \
             wlan0"
                .into()
        ),
        "a round on the switch's own network wasn't said as at home"
    );
    assert_eq!(
        on_link(
            &table(&with(
                away(),
                &[route(
                    "wg0", "0000000A", "00000000", "0001", "0", "000000FF"
                )]
            )),
            switch,
            kind
        ),
        Place::Away(
            "rounds don't count toward the switch's silence while the routes reach 10.0.0.30 \
             over wg0, which isn't a wired or Wi-Fi link"
                .into()
        ),
        "a tunnel's route over the switch's addresses, away, was taken as home"
    );
}

/// Asserts each of `rows`, a case, its routes, the address read and
/// whether a round there counts as at home, is taken as it says.
fn taken_as_said<const N: usize>(rows: [(&str, Vec<String>, &str, bool); N]) {
    for (case, rows, address, near) in rows {
        let place = on_link(&table(&rows), address, kind);
        assert_eq!(
            place.near(),
            near,
            "a round {case} wasn't taken as made at home, or away, as it is: {place:?}"
        );
    }
}

#[test]
fn the_route_a_round_takes_is_the_narrowest_then_the_cheapest() {
    let switch = "10.0.0.30";
    taken_as_said([
        ("read with a port", home(), "10.0.0.30:8080", true),
        ("away on another network", away(), switch, false),
        ("with no network at all", Vec::new(), switch, false),
        (
            "where a narrower route goes through a gateway",
            with(
                home(),
                &[route(
                    "wlan0", "1E00000A", "0100000A", "0007", "0", "FFFFFFFF",
                )],
            ),
            switch,
            false,
        ),
        (
            "where a cheaper route as wide goes through a gateway",
            with(
                home(),
                &[route(
                    "eth0", "0000000A", "0100000A", "0003", "100", "00FFFFFF",
                )],
            ),
            switch,
            false,
        ),
        (
            "where a dearer route as wide, listed after, goes through a gateway",
            vec![
                route("wlan0", "0000000A", "00000000", "0001", "100", "00FFFFFF"),
                route("eth0", "0000000A", "0100000A", "0003", "600", "00FFFFFF"),
            ],
            switch,
            true,
        ),
        (
            "where a cheaper default goes through a gateway on a wire",
            vec![
                route("wlan0", "0000000A", "00000000", "0001", "600", "00FFFFFF"),
                route("eth0", "00000000", "0100000A", "0003", "100", "00000000"),
            ],
            switch,
            true,
        ),
        (
            "where its own network's metric is past 2^31, printed negative",
            vec![
                route("eth0", "00000000", "0100000A", "0003", "0", "00000000"),
                route("wlan0", "0000000A", "00000000", "0001", "-1", "00FFFFFF"),
            ],
            switch,
            true,
        ),
        (
            "where that metric is dearer than a gateway's route as wide",
            vec![
                route("wlan0", "0000000A", "00000000", "0001", "-1", "00FFFFFF"),
                route("eth0", "0000000A", "0100000A", "0003", "600", "00FFFFFF"),
            ],
            switch,
            false,
        ),
    ]);
}

#[test]
fn a_default_a_refusal_or_an_untold_link_or_address_is_taken_as_said() {
    let switch = "10.0.0.30";
    taken_as_said([
        (
            "where the only route is a modem's default with no gateway",
            vec![route(
                "ppp0", "00000000", "00000000", "0001", "0", "00000000",
            )],
            switch,
            false,
        ),
        (
            "where the kernel refuses it",
            with(
                home(),
                &[route("*", "1E00000A", "00000000", "0201", "0", "FFFFFFFF")],
            ),
            switch,
            false,
        ),
        (
            "read by a name, which tells nothing",
            away(),
            "switch.home",
            true,
        ),
        (
            "over a link whose kind can't be read",
            vec![route(
                "gone0", "0000000A", "00000000", "0001", "0", "00FFFFFF",
            )],
            switch,
            true,
        ),
    ]);
}

#[test]
fn a_default_a_refusal_and_a_route_to_nowhere_are_each_said_as_away() {
    let why = |rows: &[String]| on_link(&table(rows), "10.0.0.30", kind).said().to_owned();
    for (case, rows, said) in [
        (
            "a default with no gateway over a wire",
            vec![route(
                "eth0", "00000000", "00000000", "0001", "0", "00000000",
            )],
            "the routes reach 10.0.0.30 only by eth0's default",
        ),
        (
            "a refusal listed on a link",
            with(
                home(),
                &[route(
                    "wlan0", "1E00000A", "00000000", "0201", "0", "FFFFFFFF",
                )],
            ),
            "the routes refuse 10.0.0.30",
        ),
        (
            "a blackhole, on no link",
            with(
                home(),
                &[route("*", "1E00000A", "00000000", "0001", "0", "FFFFFFFF")],
            ),
            "the routes send what's for 10.0.0.30 nowhere",
        ),
    ] {
        assert_eq!(
            why(&rows),
            format!("rounds don't count toward the switch's silence while {said}"),
            "{case} wasn't said as away for what it is"
        );
    }
}

#[test]
fn a_round_read_away_before_or_after_it_is_away() {
    let at = |said: &str| Place::Home(said.into());
    let gone = Place::Away("gone".into());
    for (case, before, after, taken) in [
        ("away after", at("here"), gone.clone(), gone.clone()),
        ("away before", gone.clone(), at("here"), gone.clone()),
        ("home both times", at("then"), at("now"), at("now")),
        (
            "untold before",
            Place::Untold("untold".into()),
            gone.clone(),
            gone.clone(),
        ),
    ] {
        assert_eq!(
            before.either(after),
            taken,
            "a round {case} was taken as made elsewhere than it was"
        );
    }
}
