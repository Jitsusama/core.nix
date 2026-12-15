//! The tests of where the switch's reader takes a round as made, from the
//! kernel's routes as a little-endian machine lists them and each link's
//! kind, of each link read from a folder laid out as `/sys/class/net` is,
//! and of a round read both before and after.

use std::os::unix::fs::symlink;
use std::path::PathBuf;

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
/// bridge over a card, a container's bridge made in the machine, a VXLAN
/// and a bridge over it, one whose device can't be read, a VPN's tunnel, a modem, and a link
/// gone since the routes were read.
fn kind(link: &str) -> Option<Link> {
    let (sort, beneath) = match link {
        "wlan0" | "eth0" => (1, Under::Card),
        "br0" => (1, Under::Over("eth0".into())),
        "docker0" => (1, Under::Made),
        "vx0" | "br9" => (
            1,
            Under::Tunnel {
                sort: "vxlan".into(),
                link: "vx0".into(),
            },
        ),
        "hid0" => (1, Under::Unread("hid0's device, permission denied".into())),
        "wg0" => (65_534, Under::Made),
        "ppp0" => (512, Under::Made),
        _ => return None,
    };
    Some(Link {
        kind: sort,
        under: beneath,
    })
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
fn a_link_on_no_card_or_a_vxlan_is_said_as_away_and_one_unread_as_untold() {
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
        said(&over("docker0")),
        away_for(
            "the routes reach 10.0.0.30 over docker0, with no card among the links the kernel \
             lists beneath it, as a container's bridge, a veth or a tap has"
        ),
        "a container bridge's route over the switch's addresses, away, was taken as home"
    );
    assert_eq!(
        said(&over("vx0")),
        away_for(
            "the routes reach 10.0.0.30 over vx0, which carries a vxlan tunnel's network \
             rather than a card's"
        ),
        "a VXLAN over a card, another network, was taken as home"
    );
    assert_eq!(
        said(&over("br9")),
        away_for(
            "the routes reach 10.0.0.30 over br9, which stands on no card but on vx0, a vxlan \
             tunnel, so carries the tunnel's network"
        ),
        "a bridge over a VXLAN and no card wasn't said with the tunnel beneath it"
    );
    assert_eq!(
        said(&over("br0")),
        Place::Home(
            "rounds count toward the switch's silence: the routes reach 10.0.0.30 directly over \
             br0, which stands on eth0"
                .into()
        ),
        "a bridge over a card, as a machine bridging its guests holds its address on, was \
         taken as away"
    );
    assert_eq!(
        said(&over("hid0")),
        Place::Untold(
            "what hid0, the link the routes reach 10.0.0.30 over, stands on can't be read \
             (hid0's device, permission denied), so every round counts toward the switch's \
             silence as if made at home"
                .into()
        ),
        "a link whose device can't be read wasn't said as untold, naming what"
    );
    assert_eq!(
        said(&over("gone0")),
        Place::Untold(
            "the kind of gone0, the link the routes reach 10.0.0.30 over, can't be read, so \
             every round counts toward the switch's silence as if made at home"
                .into()
        ),
        "a link gone since the routes were wasn't said as untold"
    );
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
        (at("wired"), at("wired")),
        (at("wired"), gone()),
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
            (true, line("wired")),
            (false, line("gone")),
            (false, None),
            (false, None),
            (true, line("home")),
            (true, line("untold")),
        ],
        "a round's place wasn't counted as read, or was journalled other than at a change"
    );
}

/// A folder laid out as `/sys/class/net` is, for the test `name`: each of
/// `laid` a link's folder holding its `type`, a `device` where it's a
/// `card`, its `uevent` naming any other kind of it as the kernel does
/// (`bridge`, `bond`, `vxlan`), a `lower_` entry for each link it stands
/// on, named with commas between, and an `upper_` entry back up from each,
/// as a port has, which the walk never climbs. A link of the kind `file`
/// is laid as a plain file, whose device can't be asked after.
fn links(name: &str, laid: &[(&str, &str, &str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("net-switch-links-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the links' folder");
    for (link, sort, what, stands_on) in laid {
        let folder = root.join(link);
        if *what == "file" {
            fs::write(&folder, "").expect("a link laid as a file");
            continue;
        }
        fs::create_dir_all(&folder).expect("a link's folder");
        fs::write(folder.join("type"), format!("{sort}\n")).expect("a link's type");
        let uevent = match *what {
            "card" | "" => format!("INTERFACE={link}\n"),
            devtype => format!("DEVTYPE={devtype}\nINTERFACE={link}\n"),
        };
        fs::write(folder.join("uevent"), uevent).expect("a link's uevent");
        if *what == "card" {
            // Left dangling, since the entry alone is read, not where it
            // leads.
            symlink("../../devices/gone", folder.join("device")).expect("a card's device");
        }
        for lower in stands_on.split(',').filter(|lower| !lower.is_empty()) {
            // Where it leads back up from the lower, as the kernel lays a
            // port's; one already there, or with no folder, is left.
            let _ = symlink(
                format!("../{link}"),
                root.join(lower).join(format!("upper_{link}")),
            );
            symlink(format!("../{lower}"), folder.join(format!("lower_{lower}")))
                .expect("a link it stands on");
        }
    }
    root
}

#[test]
fn each_link_is_read_as_a_card_one_standing_on_a_card_a_tunnel_or_none() {
    let root = links(
        "read",
        &[
            ("eth0", "1", "card", ""),
            ("eth1", "1", "card", ""),
            ("br0", "1", "bridge", "eth0"),
            ("bond0", "1", "bond", "eth1,eth0"),
            ("bond1", "1", "bond", "eth0,eth1"),
            ("vlan10", "1", "vlan", "bond0"),
            // A kind the uevent doesn't name, and one it names that isn't
            // a tunnel's, are each looked under.
            ("mv0", "1", "", "eth1"),
            ("hsr0", "1", "hsr", "eth1,eth0"),
            // Named for a tunnel, it's still what its uevent says.
            ("vxlan9", "1", "bridge", "eth0"),
            ("veth1", "1", "", ""),
            ("docker0", "1", "bridge", "veth1"),
            // A bridge on no card that is a port of one over a card: its
            // upper_ entry is never climbed.
            ("brA", "1", "bridge", "veth1"),
            ("brB", "1", "bridge", "brA,eth0"),
            ("virbr0", "1", "bridge", ""),
            ("vx0", "1", "vxlan", "eth0"),
            ("vx1", "1", "vxlan", ""),
            ("a-vx", "1", "vxlan", "eth1"),
            ("ms0", "1", "macsec", "eth1"),
            ("br9", "1", "bridge", "vx0"),
            ("br8", "1", "bridge", "a-vx,eth0"),
            ("wg0", "65534", "wireguard", ""),
        ],
    );
    assert!(
        fs::symlink_metadata(root.join("brA/upper_brB")).is_ok(),
        "brA wasn't laid as a port of brB, so its row proves nothing"
    );
    let on = |card: &str| Under::Over(card.to_owned());
    let vxlan = |tunnel: &str| Under::Tunnel {
        sort: "vxlan".into(),
        link: tunnel.to_owned(),
    };
    for (link, read) in [
        ("eth0", Some((1, Under::Card))),
        ("br0", Some((1, on("eth0")))),
        // The first card by name, whichever the kernel lists first.
        ("bond0", Some((1, on("eth0")))),
        ("bond1", Some((1, on("eth0")))),
        ("vlan10", Some((1, on("eth0")))),
        ("mv0", Some((1, on("eth1")))),
        ("hsr0", Some((1, on("eth0")))),
        ("vxlan9", Some((1, on("eth0")))),
        ("docker0", Some((1, Under::Made))),
        ("brA", Some((1, Under::Made))),
        ("brB", Some((1, on("eth0")))),
        ("virbr0", Some((1, Under::Made))),
        // A VXLAN carries another network, over a card or none, and a
        // bridge holding only one carries the tunnel's; a bridge holding a
        // card too carries the card's, the tunnel first by name or not.
        ("vx0", Some((1, vxlan("vx0")))),
        ("vx1", Some((1, vxlan("vx1")))),
        ("br9", Some((1, vxlan("vx0")))),
        ("br8", Some((1, on("eth0")))),
        // A MACsec link seals its card's own network.
        ("ms0", Some((1, on("eth1")))),
        ("wg0", Some((65_534, Under::Made))),
        ("gone0", None),
    ] {
        assert_eq!(
            link_in(&root, link),
            read.map(|(sort, beneath)| Link {
                kind: sort,
                under: beneath
            }),
            "{link} wasn't read as the kernel lays it out"
        );
    }
    assert_eq!(
        under(&root, "gone0", NESTED),
        Under::Unread("gone0's uevent, entity not found".into()),
        "a link gone between its two reads wasn't said as unread"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_lower_gone_unread_or_too_deep_is_weighed_as_each_should_be() {
    // A chain of bridges each over the one before, the first over a card:
    // as deep as the kernel nests them, and one past it.
    let chain: Vec<(String, String)> = (1..=NESTED + 1)
        .map(|at| {
            let beneath = if at == 1 {
                "eth0".to_owned()
            } else {
                format!("up{}", at - 1)
            };
            (format!("up{at}"), beneath)
        })
        .collect();
    let mut laid = vec![
        ("eth0", "1", "card", ""),
        ("eth1", "1", "card", ""),
        ("veth1", "1", "", ""),
        ("bad0", "1", "file", ""),
        ("vx0", "1", "vxlan", "eth0"),
        ("a-vx", "1", "vxlan", ""),
        ("br1", "1", "bridge", "gone9"),
        ("br2", "1", "bridge", "bad0"),
        ("br3", "1", "bridge", "bad0,veth1"),
        ("bond2", "1", "bond", "bad0,eth1"),
        ("br6", "1", "bridge", "bad0,vx0"),
        ("br7", "1", "bridge", "a-vx,bad0"),
        ("br10", "1", "bridge", "veth1,vx0"),
        ("br11", "1", "bridge", "a-vx,vx0"),
        ("br12", "1", "bridge", "a-vx,veth1"),
        ("br13", "1", "bridge", "br11"),
        ("loop0", "1", "bridge", "loop1"),
        ("loop1", "1", "bridge", "loop0"),
    ];
    laid.extend(
        chain
            .iter()
            .map(|(link, beneath)| (link.as_str(), "1", "bridge", beneath.as_str())),
    );
    let root = links("weighed", &laid);
    let unread = |why: &str| Under::Unread(why.to_owned());
    let vxlan = |tunnel: &str| Under::Tunnel {
        sort: "vxlan".into(),
        link: tunnel.to_owned(),
    };
    let deepest = format!("up{}", NESTED + 1);
    let deep = format!("up{NESTED}");
    for (link, beneath) in [
        // A port gone since the listing can no longer be a card beneath.
        ("br1", Under::Made),
        ("br2", unread("bad0's device, not a directory")),
        // What can't be read outweighs a tunnel and what's made in the
        // machine, whichever comes first by name, and a card outweighs
        // them all.
        ("br3", unread("bad0's device, not a directory")),
        ("br6", unread("bad0's device, not a directory")),
        ("br7", unread("bad0's device, not a directory")),
        ("bond2", Under::Over("eth1".into())),
        // A tunnel outweighs what's made in the machine beside it, as an
        // overlay's bridge holds its tunnel and its guests' links, first
        // by name or not. Of two tunnels the first by name is said, so the
        // journal's line names the same one each round, and a bridge over
        // that bridge says the tunnel, not the bridge between.
        ("br10", vxlan("vx0")),
        ("br12", vxlan("a-vx")),
        ("br11", vxlan("a-vx")),
        ("br13", vxlan("a-vx")),
        ("loop0", unread("the links beneath loop0, nested past 8")),
        (deep.as_str(), Under::Over("eth0".into())),
        (
            deepest.as_str(),
            unread("the links beneath up1, nested past 8"),
        ),
    ] {
        assert_eq!(
            under(&root, link, NESTED),
            beneath,
            "what {link} stands on wasn't weighed as it should be"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

/// Only on Linux, whose file systems take a name in bytes that aren't
/// UTF-8, as a Mac's refuses one; the links are Linux's alone anyway.
#[cfg(target_os = "linux")]
#[test]
fn a_lower_named_in_bytes_that_arent_utf8_leaves_its_link_unread() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let root = links("bytes", &[("eth0", "1", "card", "")]);
    for (link, name) in [("br4", &b"lower_\xff"[..]), ("br5", &b"\xffstray"[..])] {
        let folder = root.join(link);
        fs::create_dir_all(&folder).expect("a link's folder");
        fs::write(folder.join("type"), "1\n").expect("a link's type");
        fs::write(folder.join("uevent"), "DEVTYPE=bridge\n").expect("a link's uevent");
        symlink("../eth0", folder.join("lower_eth0")).expect("a link it stands on");
        symlink("../eth0", folder.join(OsStr::from_bytes(name))).expect("a name in bytes");
    }
    // The one exception to a card outweighing what can't be read: a lower
    // whose name can't be read can't be walked at all, and could be the
    // card the routes reach the switch through. Such a name not of a lower
    // is let be.
    for (link, beneath) in [
        (
            "br4",
            Under::Unread("br4's entries, a link beneath named in bytes that aren't UTF-8".into()),
        ),
        ("br5", Under::Over("eth0".into())),
    ] {
        assert_eq!(
            under(&root, link, NESTED),
            beneath,
            "what {link} stands on wasn't weighed as it should be"
        );
    }
    let _ = fs::remove_dir_all(&root);
}
