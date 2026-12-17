//! The routes, routing rules and addresses the shaper follows every
//! second, read over netlink in its own process rather than by starting
//! `ip` for each. Once the queues and counters were read so (src/kernel/),
//! the `ip` programs its look started, four or five a second, were half of
//! the 2% of a core it still spent. Each read answers in the shape `ip -j`
//! prints, so src/links.rs and src/cost.rs read it as before.

use std::ffi::CStr;
use std::net::{Ipv4Addr, Ipv6Addr};

use serde_json::{Map, Value, json};

use super::{attributes, dump, index_of, word_at};

/// The address families a read asks for (`linux/socket.h`).
pub const V4: u8 = 2;
pub const V6: u8 = 10;

/// A route's message before its attributes, `struct rtmsg`; an address's,
/// `struct ifaddrmsg`; and a rule's, `struct fib_rule_hdr`, in bytes.
const RTMSG: usize = 12;
const IFADDRMSG: usize = 8;
const FIB_RULE_HDR: usize = 12;

/// Asks for routes, addresses and rules (`linux/rtnetlink.h`).
const RTM_GETADDR: u16 = 22;
const RTM_GETROUTE: u16 = 26;
const RTM_GETRULE: u16 = 34;

/// A route's attributes, and the type of one that carries packets.
const RTA_DST: u16 = 1;
const RTA_OIF: u16 = 4;
const RTA_GATEWAY: u16 = 5;
const RTA_TABLE: u16 = 15;
const RTN_UNICAST: u8 = 1;

/// An address's attributes (`linux/if_addr.h`).
const IFA_ADDRESS: u16 = 1;
const IFA_LOCAL: u16 = 2;

/// A rule's attributes, and the action of one that looks in a table
/// (`linux/fib_rules.h`).
const FRA_PRIORITY: u16 = 6;
const FRA_FWMARK: u16 = 10;
const FRA_TABLE: u16 = 15;
const FRA_FWMASK: u16 = 16;
const FR_ACT_TO_TBL: u8 = 1;

/// The tables `ip` names rather than numbers (`linux/rtnetlink.h`).
const TABLES: [(u32, &str); 3] = [(253, "default"), (254, "main"), (255, "local")];
const MAIN: u32 = 254;

/// The default routes of `family` in the main table, as `ip -j route show
/// default` prints them: each one's device and gateway. Only a route that
/// carries packets is one, so an unreachable default names no link.
pub fn defaults(family: u8) -> Result<String, String> {
    let all = routes(family).map_err(|e| format!("reading the default routes: {e}"))?;
    let found = all
        .into_iter()
        .filter(|r| r.table == MAIN && r.length == 0 && r.unicast)
        .map(|r| r.said)
        .collect();
    Ok(Value::Array(found).to_string())
}

/// The IPv4 routes in the table `ip` calls `table`, a name or a number, as
/// `ip -j route show table` prints them.
pub fn in_table(table: &str) -> Result<String, String> {
    let number = TABLES
        .iter()
        .find(|(_, name)| *name == table)
        .map(|(number, _)| *number)
        .or_else(|| table.parse().ok())
        .ok_or_else(|| {
            format!("Error: argument \"{table}\" is wrong: table id value is invalid")
        })?;
    let all = routes(V4).map_err(|e| format!("reading table {table}'s routes: {e}"))?;
    let found = all
        .into_iter()
        .filter(|r| r.table == number)
        .map(|r| r.said);
    Ok(Value::Array(found.collect()).to_string())
}

/// The IPv4 routing rules, as `ip -j rule show` prints them: each one's
/// priority, the mark it matches, and the table it looks in.
pub fn rules() -> Result<String, String> {
    let mut ask = [0; FIB_RULE_HDR];
    ask[0] = V4;
    let answers =
        dump(libc::NETLINK_ROUTE, RTM_GETRULE, &ask).map_err(|e| format!("reading rules: {e}"))?;
    let found = answers.iter().filter_map(|body| rule(body)).collect();
    Ok(Value::Array(found).to_string())
}

/// `device`'s addresses, as `ip -j addr show dev` prints them: each one's
/// family, address, prefix and scope. A device that isn't there is said as
/// `ip` says it.
pub fn addresses(device: &str) -> Result<String, String> {
    let index = index_of(device).ok_or_else(|| format!("Device \"{device}\" does not exist."))?;
    let answers = dump(libc::NETLINK_ROUTE, RTM_GETADDR, &[0; IFADDRMSG])
        .map_err(|e| format!("reading {device}'s addresses: {e}"))?;
    let found: Vec<Value> = answers
        .iter()
        .filter_map(|body| address(body))
        .filter(|(on, _)| *on == index)
        .map(|(_, address)| address)
        .collect();
    Ok(json!([{ "ifname": device, "addr_info": found }]).to_string())
}

/// A route as the kernel gave it: what it says as `ip -j` prints it, and
/// what tells which `ip` would show.
struct Route {
    table: u32,
    length: u8,
    unicast: bool,
    said: Value,
}

/// Every route of `family`, in every table.
fn routes(family: u8) -> std::io::Result<Vec<Route>> {
    let mut ask = [0; RTMSG];
    ask[0] = family;
    let answers = dump(libc::NETLINK_ROUTE, RTM_GETROUTE, &ask)?;
    Ok(answers
        .iter()
        .filter_map(|body| route(body, name_of))
        .collect())
}

/// A route from the body of the kernel's message for it, its device named
/// by `named`.
fn route(body: &[u8], named: impl Fn(u32) -> Option<String>) -> Option<Route> {
    let header = body.get(..RTMSG)?;
    let length = header[1];
    let mut table = u32::from(header[4]);
    let mut said = Map::new();
    if length == 0 {
        said.insert("dst".into(), json!("default"));
    }
    for (attribute, payload) in attributes(&body[RTMSG..]) {
        match attribute {
            RTA_DST => {
                if let Some(to) = address_in(payload) {
                    said.insert("dst".into(), json!(format!("{to}/{length}")));
                }
            }
            RTA_GATEWAY => {
                if let Some(gateway) = address_in(payload) {
                    said.insert("gateway".into(), json!(gateway));
                }
            }
            RTA_OIF => {
                if let Some(dev) = word_at(payload, 0).and_then(&named) {
                    said.insert("dev".into(), json!(dev));
                }
            }
            RTA_TABLE => table = word_at(payload, 0).unwrap_or(table),
            _ => {}
        }
    }
    Some(Route {
        table,
        length,
        unicast: header[7] == RTN_UNICAST,
        said: Value::Object(said),
    })
}

/// A rule from the body of the kernel's message for it.
fn rule(body: &[u8]) -> Option<Value> {
    let header = body.get(..FIB_RULE_HDR)?;
    let mut table = u32::from(header[4]);
    // The mark a rule matches, and the bits of a packet's mark it keeps
    // before comparing.
    let (mut mark, mut kept) = (None, None);
    let mut said = Map::new();
    for (attribute, payload) in attributes(&body[FIB_RULE_HDR..]) {
        match attribute {
            FRA_PRIORITY => {
                said.insert("priority".into(), json!(word_at(payload, 0)));
            }
            FRA_FWMARK => mark = word_at(payload, 0),
            FRA_FWMASK => kept = word_at(payload, 0),
            FRA_TABLE => table = word_at(payload, 0).unwrap_or(table),
            _ => {}
        }
    }
    if mark.is_some() || kept.is_some() {
        let mark = mark.unwrap_or(0);
        let marked = match kept {
            Some(kept) if kept != u32::MAX => format!("{mark:#x}/{kept:#x}"),
            _ => format!("{mark:#x}"),
        };
        said.insert("fwmark".into(), json!(marked));
    }
    if header[7] == FR_ACT_TO_TBL {
        let named = TABLES.iter().find(|(number, _)| *number == table);
        let table = named.map_or_else(|| json!(table), |(_, name)| json!(name));
        said.insert("table".into(), table);
    }
    Some(Value::Object(said))
}

/// An address from the body of the kernel's message for it, with the
/// index of the device it's on. A link's own address is its local one
/// where it has one, as `ip` says it, and else the one it's given.
fn address(body: &[u8]) -> Option<(u32, Value)> {
    let header = body.get(..IFADDRMSG)?;
    let family = match header[0] {
        V4 => "inet",
        V6 => "inet6",
        _ => return None,
    };
    let (mut local, mut given) = (None, None);
    for (attribute, payload) in attributes(&body[IFADDRMSG..]) {
        match attribute {
            IFA_LOCAL => local = address_in(payload),
            IFA_ADDRESS => given = address_in(payload),
            _ => {}
        }
    }
    let scope = match header[3] {
        0 => json!("global"),
        200 => json!("site"),
        253 => json!("link"),
        254 => json!("host"),
        other => json!(other),
    };
    let address = json!({
        "family": family,
        "local": local.or(given)?,
        "prefixlen": header[1],
        "scope": scope,
    });
    Some((word_at(header, 4)?, address))
}

/// An address the kernel gives, four bytes or sixteen, as text.
fn address_in(payload: &[u8]) -> Option<String> {
    match payload.len() {
        4 => Some(Ipv4Addr::from(<[u8; 4]>::try_from(payload).ok()?).to_string()),
        16 => Some(Ipv6Addr::from(<[u8; 16]>::try_from(payload).ok()?).to_string()),
        _ => None,
    }
}

/// The name of the device whose index is `index`, or none where there's
/// none.
fn name_of(index: u32) -> Option<String> {
    let mut name = [0; libc::IF_NAMESIZE];
    // SAFETY: the buffer holds IF_NAMESIZE bytes, as the call needs.
    let named = unsafe { libc::if_indextoname(index, name.as_mut_ptr()) };
    if named.is_null() {
        return None;
    }
    // SAFETY: on success the call wrote a NUL-terminated name there.
    let name = unsafe { CStr::from_ptr(name.as_ptr()) };
    Some(name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::super::put;
    use super::*;
    use crate::{cost, links};

    /// The body of the kernel's message for a route: its header, then
    /// each attribute.
    fn message(header: &[u8], attributes: &[(u16, &[u8])]) -> Vec<u8> {
        let mut body = header.to_vec();
        for (kind, payload) in attributes {
            put(&mut body, *kind, payload);
        }
        body
    }

    /// A route's header: its family, prefix length, table and type.
    fn route_header(family: u8, length: u8, table: u8, kind: u8) -> [u8; RTMSG] {
        let mut header = [0; RTMSG];
        (header[0], header[1], header[4], header[7]) = (family, length, table, kind);
        header
    }

    /// Device 3 is wlan0 and device 7 is wg0; there are no others.
    fn named(index: u32) -> Option<String> {
        match index {
            3 => Some("wlan0".into()),
            7 => Some("wg0".into()),
            _ => None,
        }
    }

    fn read(body: &[u8]) -> Route {
        route(body, named).expect("a whole route reads")
    }

    #[test]
    fn a_default_route_says_its_device_and_gateway_as_ip_does() {
        let body = message(
            &route_header(V4, 0, 254, RTN_UNICAST),
            &[
                (RTA_GATEWAY, &[10, 0, 0, 1]),
                (RTA_OIF, &3_u32.to_ne_bytes()),
            ],
        );
        let said = read(&body).said.to_string();
        let found = links::uplinks(&format!("[{said}]"), "[]");
        assert_eq!(found.len(), 1, "one uplink wasn't found in {said}");
        assert_eq!(found[0].name, "wlan0", "its device was lost: {said}");
        assert_eq!(
            found[0].gateway.as_deref(),
            Some("10.0.0.1"),
            "its gateway was lost: {said}"
        );
    }

    #[test]
    fn an_ipv6_gateway_and_a_table_past_255_read_whole() {
        let gateway = "2001:db8::1"
            .parse::<Ipv6Addr>()
            .expect("an address")
            .octets();
        let body = message(
            &route_header(V6, 0, 252, RTN_UNICAST),
            &[(RTA_GATEWAY, &gateway), (RTA_TABLE, &MAIN.to_ne_bytes())],
        );
        let route = read(&body);
        assert_eq!(
            route.table, MAIN,
            "the table attribute wasn't read over the header's"
        );
        assert_eq!(
            route.said["gateway"], "2001:db8::1",
            "the gateway read wrong"
        );
    }

    #[test]
    fn a_route_to_a_network_names_it_and_is_no_default() {
        let body = message(
            &route_header(V4, 24, 254, RTN_UNICAST),
            &[(RTA_DST, &[10, 0, 0, 0]), (RTA_OIF, &3_u32.to_ne_bytes())],
        );
        let route = read(&body);
        assert_eq!(route.length, 24, "its prefix length was lost");
        assert_eq!(
            route.said["dst"], "10.0.0.0/24",
            "its destination read wrong"
        );
    }

    #[test]
    fn a_vpns_mark_is_found_through_the_rules_and_its_table() {
        let mut header = [0; FIB_RULE_HDR];
        (header[0], header[7]) = (V4, FR_ACT_TO_TBL);
        let marked = message(
            &header,
            &[
                (FRA_PRIORITY, &32_764_u32.to_ne_bytes()),
                (FRA_FWMARK, &0x51_u32.to_ne_bytes()),
                (FRA_FWMASK, &u32::MAX.to_ne_bytes()),
                (FRA_TABLE, &77_u32.to_ne_bytes()),
            ],
        );
        let main = message(&header, &[(FRA_TABLE, &MAIN.to_ne_bytes())]);
        let rules = json!([rule(&main), rule(&marked)]).to_string();
        let routed = message(
            &route_header(V4, 0, 77, RTN_UNICAST),
            &[(RTA_OIF, &7_u32.to_ne_bytes())],
        );
        let table = format!("[{}]", read(&routed).said);
        let mark = cost::mark_of(&rules, "wg0", |asked| {
            assert_eq!(asked, "77", "the table was named wrong in {rules}");
            table.clone()
        });
        assert_eq!(
            mark.as_deref(),
            Some("0x51"),
            "the mark wasn't found in {rules}"
        );
    }

    #[test]
    fn a_masked_mark_says_its_mask_and_a_rule_to_main_names_it() {
        let mut header = [0; FIB_RULE_HDR];
        (header[0], header[4], header[7]) = (V4, 254, FR_ACT_TO_TBL);
        let body = message(
            &header,
            &[
                (FRA_FWMARK, &0xca6c_u32.to_ne_bytes()),
                (FRA_FWMASK, &0xffff_u32.to_ne_bytes()),
            ],
        );
        let said = rule(&body).expect("a whole rule reads");
        assert_eq!(said["fwmark"], "0xca6c/0xffff", "its mask was lost: {said}");
        assert_eq!(said["table"], "main", "its table wasn't named: {said}");
    }

    #[test]
    fn a_links_networks_read_from_its_addresses_as_from_ips() {
        let mut v4 = [0; IFADDRMSG];
        (v4[0], v4[1]) = (V4, 24);
        v4[4..8].copy_from_slice(&3_u32.to_ne_bytes());
        let v4 = message(
            &v4,
            &[(IFA_ADDRESS, &[10, 0, 0, 9]), (IFA_LOCAL, &[10, 0, 0, 7])],
        );
        let mut v6 = [0; IFADDRMSG];
        (v6[0], v6[1], v6[3]) = (V6, 64, 253);
        v6[4..8].copy_from_slice(&3_u32.to_ne_bytes());
        let local = "fe80::1".parse::<Ipv6Addr>().expect("an address").octets();
        let v6 = message(&v6, &[(IFA_ADDRESS, &local)]);
        let found: Vec<Value> = [v4, v6]
            .iter()
            .filter_map(|body| address(body))
            .map(|(on, address)| {
                assert_eq!(on, 3, "the device's index read wrong");
                address
            })
            .collect();
        let json = json!([{ "ifname": "wlan0", "addr_info": found }]).to_string();
        let (v4, v6) = links::local_networks(&json);
        assert_eq!(
            v4,
            ["10.0.0.0/24"],
            "the local address wasn't read over the given one"
        );
        assert!(v6.is_empty(), "a link-local network was said: {v6:?}");
    }

    #[test]
    fn a_table_with_no_number_or_name_is_refused() {
        let refused = in_table("nowhere").expect_err("a table with no number was asked");
        assert!(
            refused.contains("nowhere"),
            "the refusal didn't name it: {refused}"
        );
    }
}
