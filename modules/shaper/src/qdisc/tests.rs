//! The queues' commands and the layouts they make, each checked against
//! what tc takes and gives.

use super::*;

/// Every command of a move from `was` to `now`, its steps run together.
fn moves(dev: &str, ifb: &str, was: Way, now: Way) -> Vec<Vec<String>> {
    steps(dev, ifb, was, now)
        .into_iter()
        .flat_map(|(_, commands)| commands)
        .collect()
}

#[test]
fn each_tin_s_rate_is_what_it_sent_over_a_second() {
    let mut rates = TinRates::default();
    rates.take(vec![0, 1_000, 2_000, 3_000], 10.0);
    assert_eq!(rates.kbit(), None, "one read has no rate");
    rates.take(vec![500_000, 251_000, 2_000, 15_500], 10.6);
    assert_eq!(rates.kbit(), None, "under a second has no rate yet");
    rates.take(vec![500_000, 251_000, 2_000, 15_500], 12.0);
    assert_eq!(
        rates.kbit(),
        Some(Tins {
            bulk: 2_000,
            best: 1_000,
            video: 0,
            voice: 50,
        })
    );
}

#[test]
fn a_cake_made_again_counts_nothing_rather_than_a_wrapped_rate() {
    let mut rates = TinRates::default();
    rates.take(vec![9_000_000; 4], 0.0);
    rates.take(vec![125_000, 0, 0, 0], 1.0);
    assert_eq!(rates.kbit(), Some(Tins::default()));
    rates.take(vec![250_000, 0, 0, 0], 2.0);
    assert_eq!(rates.kbit().map(|t| t.bulk), Some(1_000));
}

#[test]
fn no_cake_with_four_tins_says_no_rate() {
    let mut rates = TinRates::default();
    rates.take(vec![0; 4], 0.0);
    rates.take(vec![125_000; 4], 1.0);
    rates.take(Vec::new(), 2.0);
    assert_eq!(rates.kbit(), None);
}

#[test]
fn a_vpn_leaves_the_connection_s_bulk_its_sixteenth() {
    // CAKE on the VPN counts its headers, so its rate is what its
    // packets cost the connection: under what the connection's best
    // effort gets while bulk outside the VPN takes its sixteenth, the
    // VPN's queue stays its own.
    let link = 8_800;
    let vpn = vpn_rate(link);
    assert!(
        vpn * 16 <= link * 15,
        "a VPN at {vpn} of {link} fills the connection"
    );
    assert!(
        vpn * 100 >= link * 85,
        "a VPN at {vpn} of {link} leaves too much unused"
    );
}

#[test]
fn the_video_tin_s_packets_are_read() {
    let json = r#"[{"kind":"htb"},{"kind":"cake","tins":[
        {"sent_packets":1},{"sent_packets":2},{"sent_packets":3},{"sent_packets":4}]}]"#;
    assert_eq!(video_packets(json), 3);
    assert_eq!(video_packets("[]"), 0);
}

#[test]
fn what_the_connection_carried_is_its_cake_s_bytes_not_the_local_class_s() {
    let json = r#"[{"kind":"htb","handle":"1:","bytes":9000},
                  {"kind":"cake","handle":"2:","parent":"1:2","bytes":6000},
                  {"kind":"fq_codel","handle":"10:","parent":"1:1","bytes":3000}]"#;
    assert_eq!(shaped_bytes(json), Some(6000));
    assert_eq!(shaped_bytes(r#"[{"kind":"fq_codel","bytes":3000}]"#), None);
    assert_eq!(shaped_bytes(""), None);
}

#[test]
fn what_a_vpns_cake_counted_is_its_bytes_and_a_header_a_packet() {
    let json = r#"[{"kind":"cake","handle":"2:","bytes":13000,"packets":10}]"#;
    assert_eq!(counted_bytes(json), Some(13_800));
    assert_eq!(counted_bytes(r#"[{"kind":"fq_codel","bytes":3000}]"#), None);
    assert_eq!(counted_bytes(""), None);
}

#[test]
fn an_ifbs_name_fits_the_kernels_limit() {
    let name = ifb(4_000_000_000);
    assert!(
        name.len() <= 15,
        "{name} is longer than the kernel's 15 bytes"
    );
}

#[test]
fn installing_puts_the_lanes_up_and_cake_under_the_default_class_down() {
    let split = crate::lanes::Split::default();
    let all: Vec<String> = install("enp1", "shaper3", (9_000, &split), 80_000)
        .iter()
        .map(|c| c.join(" "))
        .collect();
    let out = "tc class replace dev enp1 parent 1: classid 1:2 htb \
               rate 9000kbit ceil 9000kbit prio 0 quantum 1514";
    assert!(
        all.contains(&"tc qdisc replace dev enp1 root handle 1: htb default 3".to_string()),
        "what nothing claims doesn't go to Joel's lane in {all:?}"
    );
    let back = "tc qdisc replace dev shaper3 parent 1:20 handle 2: \
                cake bandwidth 80000kbit diffserv4 nat ingress fwmark 0x7000000";
    assert!(all.contains(&out.to_string()), "no upload CAKE in {all:?}");
    assert!(
        all.contains(&back.to_string()),
        "no download CAKE in Joel's class in {all:?}"
    );
    assert!(
        all.contains(&"tc qdisc replace dev shaper3 root handle 1: htb default 20".to_string()),
        "what nothing claims doesn't go to Joel's download class in {all:?}"
    );
    for queue in [
        "parent 1:30 handle 30: fq_codel",
        "parent 1:40 handle 40: fq_codel",
    ] {
        assert!(
            all.contains(&format!("tc qdisc replace dev shaper3 {queue}")),
            "no {queue} on the IFB in {all:?}"
        );
    }
    // The upload's lanes sort agents by a basic filter on the link itself
    // (lanes.rs); only the IFB's filters are the way's to put up.
    assert!(
        !all.iter()
            .any(|c| c.contains("dev shaper3") && (c.contains("police") || c.contains(" basic "))),
        "installing put a filter up on the IFB that the way it goes puts up: {all:?}"
    );
    assert!(
        all.iter()
            .any(|c| c.contains("handle 0x8000000/0x8000000 fw classid 1:1")),
        "local traffic isn't sent past the IFB's CAKE in {all:?}"
    );
    assert!(
        !all.iter().any(|c| c.contains("ffff:")),
        "installing turned downloads to the IFB before a limit asked: {all:?}"
    );
}

#[test]
fn a_turn_copies_the_class_and_sends_what_arrives_to_the_ifb() {
    let all: Vec<String> = turn("enp1", "shaper3")
        .iter()
        .map(|c| c.join(" "))
        .collect();
    assert_eq!(
        all,
        [
            "tc qdisc replace dev enp1 handle ffff: ingress",
            "tc filter replace dev enp1 parent ffff: protocol all prio 1 matchall \
             action ctinfo cpmark 0x1f000000 pipe action mirred egress redirect dev shaper3",
        ],
        "the turn's commands"
    );
}

// Under a limit, agents' class is assured a sixteenth of the line, as
// CAKE's bulk tin kept, Joel's the rest, and agents' may take no more
// than the cap; on a line under the cap, agents' may take the line, as
// CAKE's bulk tin could.
#[test]
fn agents_download_class_is_held_to_the_cap_and_lent_what_joel_leaves() {
    let at = |kbit: u64| -> Vec<String> {
        down_classes("change", "shaper3", kbit)
            .iter()
            .map(|c| c.join(" "))
            .collect()
    };
    assert_eq!(
        at(80_000),
        [
            "tc class change dev shaper3 parent 1: classid 1:2 htb \
             rate 80000kbit ceil 80000kbit prio 0 quantum 60000",
            "tc class change dev shaper3 parent 1:2 classid 1:20 htb \
             rate 75000kbit ceil 80000kbit prio 0 quantum 60000",
            "tc class change dev shaper3 parent 1:2 classid 1:30 htb \
             rate 5000kbit ceil 13333kbit prio 1 quantum 60000",
        ],
        "a line over the cap"
    );
    assert_eq!(
        at(8_000)[2],
        "tc class change dev shaper3 parent 1:2 classid 1:30 htb \
         rate 500kbit ceil 8000kbit prio 1 quantum 60000",
        "a line under the cap"
    );
    assert!(
        at(0).iter().all(|c| !c.contains(" 0kbit")),
        "a line of nothing held a class at nothing: {:#?}",
        at(0)
    );
}

fn joined(all: &[Vec<String>]) -> Vec<String> {
    all.iter().map(|c| c.join(" ")).collect()
}

// Every way a download goes is reached from every other, and what
// nothing limits is never sent through the CAKE on the way: what
// passes is let pass before the turn and stops only once it's gone.
#[test]
fn the_way_a_download_goes_moves_without_sending_the_unlimited_through_the_cake() {
    let pass = "tc filter replace dev shaper3 parent 1: protocol all prio 3 handle 1 \
                basic classid 1:40";
    let police = "tc actions replace action police rate 13333kbit burst 512k mtu 256k \
                  conform-exceed drop/ok index 1300";
    let cap = "tc filter replace dev shaper3 parent 1: protocol all prio 2 \
               handle 0x1000000/0x1f000000 fw classid 1:30 action police index 1300";
    let turn_at = "tc qdisc replace dev enp1 handle ffff: ingress";
    let redirect = "tc filter replace dev enp1 parent ffff: protocol all prio 1 matchall \
                    action ctinfo cpmark 0x1f000000 pipe action mirred egress redirect \
                    dev shaper3";
    let unturn_at = "tc qdisc del dev enp1 ingress";
    let uncap = "tc filter del dev shaper3 parent 1: prio 2";
    let unpass = "tc filter del dev shaper3 parent 1: prio 3";
    let off = Way::installed(false);
    let unlimited = Way::of(true, true);
    let limited = Way::of(false, true);
    assert_eq!(
        (unlimited, limited),
        (
            Way {
                turned: true,
                passing: true,
                capped: true
            },
            Way {
                turned: true,
                passing: false,
                capped: true
            }
        ),
        "the cap's ways"
    );
    assert_eq!(
        Way::of(true, false),
        off,
        "switched off and unlimited goes straight"
    );
    assert_eq!(
        Way::of(false, false),
        Way::installed(true),
        "switched off and limited goes through the CAKE alone, as before the cap"
    );
    assert_eq!(
        joined(&moves("enp1", "shaper3", off, unlimited)),
        [pass, police, cap, turn_at, redirect],
        "what passes is let pass first, and the cap goes up on its policer before the turn"
    );
    let back_off = joined(&moves("enp1", "shaper3", unlimited, off));
    assert_eq!(
        back_off,
        [unturn_at, uncap, unpass],
        "switching it off from unlimited"
    );
    assert_eq!(
        joined(&moves("enp1", "shaper3", unlimited, limited)),
        [unpass],
        "a limit takes only the passing away"
    );
    assert_eq!(
        joined(&moves("enp1", "shaper3", limited, unlimited)),
        [pass],
        "a limit let go adds only the passing"
    );
    assert_eq!(
        joined(&moves("enp1", "shaper3", limited, Way::of(false, false))),
        [uncap],
        "switching it off under a limit takes only the cap away"
    );
    for way in [off, unlimited, limited] {
        assert!(
            moves("enp1", "shaper3", way, way).is_empty(),
            "{way:?} to itself moved"
        );
    }
}

// A move that fails part way is known to have left what arrives where
// its last whole step put it, and with the cap off it goes as it did
// before the cap.
#[test]
fn each_step_says_the_way_it_leaves() {
    let off = Way::installed(false);
    let reached: Vec<Way> = steps("enp1", "shaper3", off, Way::of(true, true))
        .into_iter()
        .map(|(way, _)| way)
        .collect();
    let way = |turned, passing, capped| Way {
        turned,
        passing,
        capped,
    };
    assert_eq!(
        reached,
        [
            way(false, true, false),
            way(false, true, true),
            way(true, true, true)
        ],
        "the ways an unlimited download passes on its way to the cap"
    );
    assert_eq!(
        steps("enp1", "shaper3", Way::of(true, true), off)
            .last()
            .map(|(way, _)| *way),
        Some(off),
        "the last step didn't reach where it was going"
    );
    assert_eq!(
        (
            Way::of(true, true).uncapped(),
            Way::of(false, true).uncapped()
        ),
        (off, Way::installed(true)),
        "the cap's ways without it"
    );
    assert_eq!(
        reached
            .iter()
            .copied()
            .map(Way::holds_cap)
            .collect::<Vec<_>>(),
        [false, false, true],
        "the cap was said to hold before what arrives was turned to it"
    );
}

#[test]
fn going_straight_leaves_the_ifb_in_place() {
    assert_eq!(
        unturn("enp1").join(" "),
        "tc qdisc del dev enp1 ingress",
        "going straight took more than the link's ingress"
    );
}

#[test]
fn a_change_down_keeps_the_ifb_s_options() {
    let all = joined(&change_down("shaper3", 8_000));
    assert_eq!(
        all[..3],
        joined(&down_classes("change", "shaper3", 8_000))[..],
        "the classes weren't changed with the CAKE"
    );
    assert_eq!(
        all[3],
        "tc qdisc change dev shaper3 parent 1:20 handle 2: \
         cake bandwidth 8000kbit diffserv4 nat ingress fwmark 0x7000000"
    );
}

const LANES: &str = r#"[{"kind":"htb","handle":"1:","root":true,"bytes":99,"backlog":99},
    {"kind":"cake","handle":"2:","parent":"1:3","bytes":6000,"backlog":100,"drops":1,
     "tins":[{"sent_packets":0,"sent_bytes":0},{"sent_packets":4,"sent_bytes":6000,
     "ecn_mark":1},{},{}]},
    {"kind":"fq_codel","handle":"4:","parent":"1:4","bytes":8000,"backlog":3000,
     "drops":2,"ecn_mark":3},
    {"kind":"fq_codel","handle":"10:","parent":"1:1","bytes":5000,"backlog":7000,"drops":9},
    {"kind":"cake","handle":"5:","parent":"1:5","bytes":2000,"backlog":4000,"drops":4,
     "tins":[{"sent_packets":2,"sent_bytes":2000,"backlog_bytes":4000,"drops":4,
     "sparse_flows":1,"bulk_flows":6,"avg_delay_us":9000}]}]"#;

#[test]
fn one_queue_read_supplies_all_the_upload_counts() {
    let queues: Vec<Value> = serde_json::from_str(LANES).unwrap();
    let (held, drops) = crate::held::counts(&queues).unwrap();
    assert_eq!((held.held, held.lost, drops), (7100, 11, 7));
    assert_eq!(
        crate::classes::sent::in_queues(&queues).unwrap().all,
        16_000
    );
    assert_eq!(tins_in(&queues), tins(LANES));
    assert!(crate::held::counts(&[]).is_none());
    assert!(crate::classes::sent::in_queues(&[]).is_none());
}

#[test]
fn the_lanes_together_are_what_the_connection_carried_and_held() {
    use crate::held::{drops, holding};
    assert_eq!(
        shaped_bytes(LANES),
        Some(16_000),
        "all three lanes, not the local class"
    );
    let held = holding(LANES).expect("the lanes' CAKEs");
    assert_eq!(
        (held.held, held.lost),
        (7_100, 11),
        "every lane's backlog, drops and marks"
    );
    assert_eq!(
        held.before_the_vpn, 3_100,
        "Joel's lane and the VPN's, not agents' behind them or the local class"
    );
    assert_eq!(held.agents_sent, 2_000, "what agents' CAKE alone sent");
    assert_eq!(holding("[]"), None, "no CAKE");
    assert_eq!(drops(LANES), Some(7), "every lane's drops");
}

#[test]
fn joel_s_tins_take_in_agents_bulk() {
    let t = tins(LANES);
    assert_eq!(t.len(), 4, "Joel's CAKE's four tins");
    assert_eq!(
        (t[0].bytes, t[0].backlog, t[0].flows, t[0].average_us),
        (2_000, 4_000, 7, 9_000),
        "agents' bulk"
    );
    assert_eq!(t[1].bytes, 6_000, "Joel's best effort");
    let nodes = LANES.replace(
        "]}]",
        r#"]},
        {"kind":"cake","handle":"6:","parent":"1:6","bytes":9000,"backlog":8000,"drops":45,
         "tins":[{"sent_bytes":9000,"backlog_bytes":8000,"drops":3,"ecn_mark":2,
         "ack_drops":40,"bulk_flows":30}]}]"#,
    );
    assert_eq!(
        tins(&nodes),
        t,
        "the nodes' tunnels were taken for agents' bulk, whose wait sizes agents' share"
    );
    assert_eq!(
        shaped_bytes(&nodes),
        Some(25_000),
        "what the nodes sent isn't counted as the connection carrying it"
    );
    assert_eq!(
        node_queue(&nodes),
        Some(crate::lanes::NodeQueue {
            bytes: 9_000,
            dropped: 5
        }),
        "the nodes' CAKE wasn't read for their floor, or its thinned ACKs were counted"
    );
    assert_eq!(
        node_queue(LANES),
        None,
        "a link with no nodes' CAKE read as one"
    );
    assert_eq!(node_queue(""), None, "a failed read gave the nodes' counts");
}

#[test]
fn what_agents_class_brings_in_is_counted_in_the_ifb_s_bulk() {
    let ifb = r#"[{"kind":"htb","handle":"1:","root":true},
        {"kind":"cake","handle":"2:","parent":"1:20","bytes":5100,"tins":[
         {"sent_packets":1,"sent_bytes":100},{"sent_bytes":5000},{},{}]},
        {"kind":"fq_codel","handle":"30:","parent":"1:30","packets":9,"bytes":9000,
         "backlog":1500,"drops":2,"ecn_mark":1,"new_flows_len":1,"old_flows_len":2},
        {"kind":"fq_codel","handle":"40:","parent":"1:40","bytes":7000},
        {"kind":"fq_codel","handle":"10:","parent":"1:1","bytes":3000}]"#;
    let t = tins(ifb);
    assert_eq!(
        (
            t[0].packets,
            t[0].bytes,
            t[0].backlog,
            t[0].drops,
            t[0].marks,
            t[0].flows
        ),
        (10, 9_100, 1_500, 2, 1, 3),
        "agents' class's queue wasn't taken into bulk"
    );
    assert_eq!(
        t[1].bytes, 5_000,
        "what passes, or local, was counted as a tin"
    );
    assert_eq!(
        shaped_bytes(ifb),
        Some(21_100),
        "what the connection carried is every class's but the local one"
    );
}

#[test]
fn what_a_vpn_brings_in_is_sorted_by_class_in_an_ifb_of_its_own() {
    let all = joined(&vpn_ingress("shaper9", 45_000));
    assert!(
        all.contains(
            &"tc qdisc replace dev shaper9 parent 1:20 handle 2: \
          cake bandwidth 45000kbit diffserv4 nat ingress fwmark 0x7000000 overhead 80"
                .to_string()
        ),
        "shaper9 gets a 45000kbit CAKE sorting by the VPN's class marks: {all:#?}"
    );
    assert!(
        all.contains(&"tc qdisc replace dev shaper9 root handle 1: htb default 20".to_string())
            && all
                .iter()
                .any(|c| c.contains("parent 1:30 handle 30: fq_codel")),
        "shaper9 has no HTB holding agents beside the CAKE: {all:#?}"
    );
    assert!(
        !all.iter().any(|c| c.contains("classid 1:1 ")),
        "a VPN, which reaches nothing local, got a local class: {all:#?}"
    );
    assert!(
        !all.iter()
            .any(|c| c.contains("ffff:") || c.contains("filter")),
        "making a VPN's IFB turned to it or filtered, which its way does: {all:#?}"
    );
    assert_eq!(
        joined(&vpn_ingress_change("shaper9", 40_000))[3],
        "tc qdisc change dev shaper9 parent 1:20 handle 2: \
         cake bandwidth 40000kbit diffserv4 nat ingress fwmark 0x7000000 overhead 80"
    );
    let back = r#"[{"kind":"htb","handle":"1:","root":true},
        {"kind":"cake","handle":"2:","parent":"1:20"},
        {"kind":"fq_codel","handle":"30:","parent":"1:30"},
        {"kind":"fq_codel","handle":"40:","parent":"1:40"}]"#;
    assert!(
        vpn_back_ours(back),
        "this version's VPN IFB wasn't taken as ours"
    );
    assert!(
        !vpn_back_ours(r#"[{"kind":"cake","handle":"2:","root":true}]"#),
        "a VPN IFB from before agents' class was kept, so its agents would go uncapped"
    );
    assert!(
        !ours(back),
        "a VPN's IFB, with no local class, was taken for a link's"
    );
}

#[test]
fn a_vpns_cake_sits_at_its_root_under_the_connections_handle() {
    assert_eq!(
        vpn("wg0", 9_000).join(" "),
        "tc qdisc replace dev wg0 root handle 2: \
         cake bandwidth 9000kbit diffserv4 ack-filter overhead 80"
    );
    assert!(
        vpn_ours(r#"[{"kind":"cake","handle":"2:","root":true}]"#),
        "a CAKE at the root with handle 2: wasn't taken as ours though it's the shaper's"
    );
    assert!(
        !vpn_ours(r#"[{"kind":"mq","handle":"0:","root":true},{"kind":"fq_codel","parent":":1"}]"#),
        "the kernel's own mq at the root was taken as ours though it has no CAKE"
    );
    assert!(
        !vpn_ours(r#"[{"kind":"cake","handle":"2:","parent":"1:2"}]"#),
        "a CAKE under 1:2 was taken as a VPN's though a VPN's sits at the root"
    );
    assert!(
        !vpn_ours(r#"[{"kind":"cake","handle":"8001:","root":true}]"#),
        "a root CAKE of handle 8001: was taken as ours though the shaper's has handle 2:"
    );
}

#[test]
fn the_kernels_own_queue_isnt_ours() {
    assert!(
        !ours(r#"[{"kind":"fq_codel","handle":"0:","root":true}]"#),
        "the kernel's fq_codel at the root was taken as ours though it has no HTB"
    );
    assert!(
        !ours(r#"[{"kind":"noqueue","handle":"0:","root":true}]"#),
        "the kernel's noqueue at the root was taken as ours though it has no HTB"
    );
}

#[test]
fn our_htb_with_cake_and_agents_beneath_is_ours() {
    let json = r#"[{"kind":"htb","handle":"1:","root":true},
                  {"kind":"fq_codel","handle":"10:","parent":"1:1"},
                  {"kind":"cake","handle":"2:","parent":"1:20"},
                  {"kind":"fq_codel","handle":"30:","parent":"1:30"},
                  {"kind":"fq_codel","handle":"40:","parent":"1:40"},
                  {"kind":"ingress","handle":"ffff:","parent":"ffff:fff1"}]"#;
    assert!(
        ours(json),
        "an HTB at the root with CAKE and agents' class wasn't taken as the shaper's"
    );
    assert!(
        turned(json),
        "a link with an ingress queue wasn't taken as turned to the IFB"
    );
    let before = r#"[{"kind":"htb","handle":"1:","root":true},
                  {"kind":"fq_codel","handle":"10:","parent":"1:1"},
                  {"kind":"cake","handle":"2:","parent":"1:2"}]"#;
    assert!(
        !ours(before),
        "an IFB from before agents' class was adopted, so its agents would go uncapped"
    );
}

#[test]
fn an_htb_without_cake_beneath_isnt_ours() {
    let json = r#"[{"kind":"htb","handle":"1:","root":true},
                  {"kind":"fq_codel","handle":"10:","parent":"1:1"},
                  {"kind":"fq_codel","handle":"30:","parent":"1:30"},
                  {"kind":"fq_codel","handle":"40:","parent":"1:40"},
                  {"kind":"fq_codel","handle":"20:","parent":"1:20"}]"#;
    assert!(
        !ours(json),
        "an HTB at the root was taken as ours though no CAKE sits under Joel's class"
    );
}

// A stop takes away the policer the cap binds, by the same index, so none
// is left behind holding nothing until the machine boots.
#[test]
fn a_stop_takes_the_policer_the_cap_binds() {
    let index = |words: &[String]| words.iter().skip_while(|w| *w != "index").nth(1).cloned();
    let made = cap("shaper3");
    assert_eq!(index(&unpolice()), index(&made[0]));
    assert_eq!(index(&made[0]), index(&made[1]));
    assert_eq!(unpolice()[..4], ["tc", "actions", "delete", "action"]);
}

#[test]
fn cakes_tins_are_read_in_order() {
    let json = r#"[{"kind":"htb"},{"kind":"cake","tins":[
        {"sent_packets":5,"sent_bytes":900,"backlog_bytes":40,"drops":1,"ecn_mark":0,
         "avg_delay_us":300,"peak_delay_us":900},
        {"sent_packets":7,"drops":0,"ecn_mark":2,"avg_delay_us":100,"peak_delay_us":400}]}]"#;
    let t = tins(json);
    assert_eq!(t.len(), 2);
    assert_eq!(t[0].packets, 5);
    assert_eq!((t[0].bytes, t[0].backlog), (900, 40));
    assert_eq!(bulk(json), Some(t[0].clone()));
    assert_eq!(t[1].marks, 2);
}
