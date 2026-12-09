//! What networkd says of a Wi-Fi card's link, from its Describe JSON: the
//! network it's on, whether it can reach beyond it, the network's own
//! DNS servers, which the check asks rather than whatever resolved would,
//! and its gateway, whose echoes say how well an access point carries.

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr};

use serde_json::Value;

/// A Wi-Fi card's link, as networkd sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub index: i32,
    pub name: String,
    /// The network the card is on, once it has joined one.
    pub ssid: Option<String>,
    /// Whether it has an address and a route beyond the network.
    pub routable: bool,
    /// The DNS servers the network itself handed out.
    pub dns: Vec<IpAddr>,
    /// The sign-in API the network advertises, under RFC 8910.
    pub portal: Option<String>,
    /// The router the card's default route goes through, on its network.
    pub gateway: Option<Ipv4Addr>,
}

/// What a check of how far a network reaches is a check of: the network,
/// the DNS servers it handed out and the sign-in API it advertises. A
/// verdict holds only while the card's standing is the one checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    ssid: Option<String>,
    dns: Vec<IpAddr>,
    portal: Option<String>,
}

impl Link {
    /// The card's standing, while it can reach beyond its network at all.
    pub fn standing(&self) -> Option<Standing> {
        self.routable.then(|| Standing {
            ssid: self.ssid.clone(),
            dns: self.dns.clone(),
            portal: self.portal.clone(),
        })
    }

    /// Reads one link's description, passing over any that isn't a Wi-Fi
    /// card joining networks.
    pub fn described(link: &Value) -> Option<Link> {
        let joining = link["Type"] == "wlan" && link["WirelessLanInterfaceTypeString"] == "station";
        if !joining || !settled(link) {
            return None;
        }
        Some(Link {
            index: i32::try_from(link["Index"].as_i64()?).ok()?,
            name: link["Name"].as_str()?.to_string(),
            ssid: text(&link["SSID"]),
            routable: link["OperationalState"] == "routable",
            dns: dns(link),
            portal: text(&link["CaptivePortal"]),
            gateway: gateway(link),
        })
    }
}

/// Whether networkd has a link settled: a card udev is still naming may
/// yet change its name, and one in linger is already gone.
fn settled(link: &Value) -> bool {
    !["pending", "linger"].contains(&link["AdministrativeState"].as_str().unwrap_or(""))
}

/// Each real Ethernet card there is, by name, not a container's or a
/// bridge's, with whether its cable reaches beyond the machine: its link
/// is routable. A card that's gone, as a dock's pulled out, is in none,
/// nor is one networkd is letting go of, so it's told from one still
/// there whose cable stopped reaching.
pub fn cables(links: &[Value]) -> BTreeMap<String, bool> {
    links
        .iter()
        .filter(|link| link["Type"] == "ether" && link["Kind"].is_null())
        .filter(|link| settled(link))
        .filter_map(|link| {
            let reaches = link["OperationalState"] == "routable";
            Some((link["Name"].as_str()?.to_owned(), reaches))
        })
        .collect()
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_string)
}

/// The servers in the network's DHCPv4 lease, which stay there when a VPN
/// sets the link's own, as WARP does; without a lease, the link's servers
/// that weren't set at runtime.
fn dns(link: &Value) -> Vec<IpAddr> {
    let options = link["DHCPv4Client"]["Lease"]["Message"]["options"].as_array();
    let leased = options
        .into_iter()
        .flatten()
        .filter(|option| option["tag"] == DNS_OPTION);
    let leased: Vec<IpAddr> = leased
        .filter_map(|option| option["data"].as_str())
        .flat_map(addresses)
        .collect();
    if !leased.is_empty() {
        return leased;
    }
    let listed = link["DNS"].as_array().into_iter().flatten();
    listed
        .filter(|server| server["ConfigSource"] != "runtime")
        .filter_map(|server| server["AddressString"].as_str()?.parse().ok())
        .collect()
}

/// The gateway of the link's default IPv4 route.
fn gateway(link: &Value) -> Option<Ipv4Addr> {
    let routes = link["Routes"].as_array()?;
    let default = routes
        .iter()
        .find(|route| route["Family"] == 2 && route["DestinationPrefixLength"] == 0)?;
    let octets: Option<Vec<u8>> = default["Gateway"]
        .as_array()?
        .iter()
        .map(|octet| u8::try_from(octet.as_u64()?).ok())
        .collect();
    let octets: [u8; 4] = octets?.try_into().ok()?;
    Some(Ipv4Addr::from(octets))
}

/// DHCP's option for DNS servers: IPv4 addresses, four bytes each.
const DNS_OPTION: u8 = 6;

/// The addresses in an option's data, written as hex.
fn addresses(hex: &str) -> Vec<IpAddr> {
    let bytes: Option<Vec<u8>> = (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok())
        .collect();
    let bytes = bytes.unwrap_or_default();
    let (octets, _) = bytes.as_chunks::<4>();
    octets.iter().map(|octets| IpAddr::from(*octets)).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn cable(state: &str) -> Value {
        json!({"Index": 2, "Name": "eth0", "Type": "ether", "OperationalState": state})
    }

    /// The tests' one cable, reaching or not.
    fn eth0(reaches: bool) -> BTreeMap<String, bool> {
        BTreeMap::from([("eth0".to_owned(), reaches)])
    }

    #[test]
    fn a_cable_reaching_beyond_the_machine_is_wired() {
        let links = [card(), cable("routable")];

        assert_eq!(
            cables(&links),
            eth0(true),
            "a routable cable wasn't taken as reaching, or a card was taken as one"
        );
    }

    #[test]
    fn a_cable_plugged_into_nothing_is_there_but_reaches_nowhere() {
        let links = [card(), cable("no-carrier")];

        assert_eq!(
            cables(&links),
            eth0(false),
            "a cable with no carrier wasn't taken as there and not reaching"
        );
    }

    #[test]
    fn a_container_s_link_isn_t_a_cable_nor_is_a_card_networkd_lets_go_of() {
        let mut veth = cable("routable");
        veth["Kind"] = json!("veth");
        let mut going = cable("routable");
        going["AdministrativeState"] = json!("linger");

        assert_eq!(
            (cables(&[veth]), cables(&[going])),
            (BTreeMap::new(), BTreeMap::new()),
            "a container's veth, or a dock's card in linger, was taken as a cable"
        );
    }

    fn card() -> Value {
        json!({
            "Index": 3,
            "Name": "wlan2",
            "Type": "wlan",
            "WirelessLanInterfaceTypeString": "station",
            "SSID": "Roadside Inn",
            "OperationalState": "routable",
            "DNS": [{
                "Family": 2,
                "Address": [10, 43, 0, 1],
                "AddressString": "10.43.0.1",
                "ConfigSource": "DHCPv4",
                "ConfigProvider": [10, 43, 0, 1],
                "ConfigProviderString": "10.43.0.1",
            }],
            "CaptivePortal": "https://front-desk.inn/api",
            "Routes": [
                {"Family": 2, "Destination": [10, 43, 0, 0], "DestinationPrefixLength": 24},
                {
                    "Family": 2,
                    "Destination": [0, 0, 0, 0],
                    "DestinationPrefixLength": 0,
                    "Gateway": [10, 43, 0, 1],
                },
            ],
            "DHCPv4Client": {
                "Lease": {
                    "Message": {
                        "options": [
                            {"tag": 1, "data": "ffffff00"},
                            {"tag": 6, "data": "0a2b0001"},
                        ],
                    },
                },
            },
        })
    }

    #[test]
    fn a_wifi_card_s_link_is_read_with_its_network_and_how_far_it_reaches() {
        let link = Link::described(&card());

        assert_eq!(
            link,
            Some(Link {
                index: 3,
                name: "wlan2".to_string(),
                ssid: Some("Roadside Inn".to_string()),
                routable: true,
                dns: vec!["10.43.0.1".parse().unwrap()],
                portal: Some("https://front-desk.inn/api".to_string()),
                gateway: Some(Ipv4Addr::new(10, 43, 0, 1)),
            })
        );
    }

    #[test]
    fn a_card_without_a_default_route_has_no_gateway() {
        let mut described = card();
        described["Routes"] = json!([
            {"Family": 2, "Destination": [10, 43, 0, 0], "DestinationPrefixLength": 24,
                "Gateway": [10, 43, 0, 9]},
            {"Family": 10, "DestinationPrefixLength": 0, "Gateway": [254, 128, 0, 0]},
        ]);

        let link = Link::described(&described).unwrap();

        assert_eq!(
            link.gateway, None,
            "neither a narrower route nor IPv6's is the default"
        );
    }

    #[test]
    fn a_card_moved_to_another_network_stands_elsewhere() {
        let inn = Link::described(&card()).unwrap();
        let mut lantern = inn.clone();
        lantern.ssid = Some("Lantern".to_string());

        assert_ne!(inn.standing(), lantern.standing());
        assert_eq!(inn.standing(), inn.clone().standing());
    }

    #[test]
    fn a_card_reaching_no_further_than_its_network_has_no_standing() {
        let mut link = Link::described(&card()).unwrap();
        link.routable = false;

        assert_eq!(link.standing(), None);
    }

    #[test]
    fn a_card_on_no_network_yet_has_none_of_one_s_details() {
        let link = json!({
            "Index": 3,
            "Name": "wlan2",
            "Type": "wlan",
            "WirelessLanInterfaceTypeString": "station",
            "OperationalState": "no-carrier",
        });

        let link = Link::described(&link).unwrap();

        assert_eq!(link.ssid, None);
        assert!(
            !link.routable,
            "a link with no carrier was taken as routable"
        );
        assert_eq!(link.dns, Vec::<IpAddr>::new());
        assert_eq!(link.portal, None);
        assert_eq!(link.gateway, None);
    }

    #[test]
    fn the_network_s_servers_come_from_its_lease_when_another_program_set_the_link_s() {
        let mut described = card();
        described["DNS"] = json!([{
            "Family": 2,
            "AddressString": "172.64.36.1",
            "ConfigSource": "runtime",
        }]);
        described["DHCPv4Client"]["Lease"]["Message"]["options"][1]["data"] =
            json!("0a2b00010a2b0002");

        let link = Link::described(&described).unwrap();

        let servers: Vec<IpAddr> = vec!["10.43.0.1".parse().unwrap(), "10.43.0.2".parse().unwrap()];
        assert_eq!(link.dns, servers);
    }

    #[test]
    fn without_a_lease_the_link_s_servers_are_the_network_s_unless_set_at_runtime() {
        let mut described = card();
        described.as_object_mut().unwrap().remove("DHCPv4Client");
        described["DNS"] = json!([
            {"Family": 10, "AddressString": "fe80::1", "ConfigSource": "NDisc"},
            {"Family": 2, "AddressString": "172.64.36.1", "ConfigSource": "runtime"},
        ]);

        let link = Link::described(&described).unwrap();

        assert_eq!(link.dns, vec!["fe80::1".parse::<IpAddr>().unwrap()]);
    }

    #[test]
    fn links_that_arent_a_card_joining_networks_are_passed_over() {
        let cable = json!({"Index": 2, "Name": "enp0s31f6", "Type": "ether"});
        let mut access_point = card();
        access_point["WirelessLanInterfaceTypeString"] = json!("ap");

        assert_eq!(Link::described(&cable), None);
        assert_eq!(Link::described(&access_point), None);
    }

    #[test]
    fn a_card_still_being_named_or_going_away_is_passed_over_too() {
        let mut arriving = card();
        arriving["AdministrativeState"] = json!("pending");
        let mut leaving = card();
        leaving["AdministrativeState"] = json!("linger");

        assert_eq!(Link::described(&arriving), None);
        assert_eq!(Link::described(&leaving), None);
    }
}
