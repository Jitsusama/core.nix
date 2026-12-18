//! The tests of the kernel's reads: messages as the kernel sends them,
//! made here byte by byte, read into the shapes tc and nft print, which
//! the shaper's readers then read as they read the programs'.

use super::*;
use crate::{cost, held, qdisc};

/// An attribute of `kind` holding `payload`, padded as the kernel pads it.
fn attribute(kind: u16, payload: &[u8]) -> Vec<u8> {
    let mut made = Vec::new();
    put(&mut made, kind, payload);
    made
}

#[test]
fn a_ruleset_generation_is_big_endian_and_never_guessed() {
    let mut body = vec![0; 4];
    body.extend(attribute(2, &90_u32.to_be_bytes()));
    assert_eq!(generation_in(&body), None, "only the writer's pid");
    body.extend(attribute(1, &123_456_u32.to_be_bytes()));
    assert_eq!(generation_in(&body), Some(123_456));
    body.pop();
    assert_eq!(generation_in(&body), None, "short generation");
}

#[test]
fn a_vpn_flow_reads_its_two_ports_in_network_order_with_word_padding() {
    let flow = |bytes: &[u8]| {
        let mut elem = attribute(1, &attribute(1, bytes));
        elem.extend(attribute(4, &300_000_u64.to_be_bytes()));
        let mut body = vec![1, 0, 0, 4];
        body.extend(attribute(3, &attribute(1, &elem)));
        body
    };
    let key = [192, 0, 2, 7, 1, 187, 0, 0, 0x10, 0x20, 0, 0];
    let answer = flow(&key);
    let json = flows_in(&[answer.clone(), answer]).expect("two records");
    assert_eq!(
        crate::pin::ends(&json),
        Some(vec![crate::pin::End {
            to: [192, 0, 2, 7].into(),
            port: 443,
            from_port: 4128,
        }])
    );
    assert_eq!(flows_in(&[flow(&key[..9])]), None, "a short key");
    assert_eq!(flows_in(&[vec![1; 4]]), None, "no list");
    assert_eq!(
        flows_in(&[]).as_deref().and_then(crate::pin::ends),
        Some(vec![])
    );
}

/// A tin of CAKE's, as the kernel nests it, by its number from one.
fn tin(number: u16, sent: (u32, u64), backlog: u32, drops: (u32, u32), video: bool) -> Vec<u8> {
    let mut counts = Vec::new();
    counts.extend(attribute(2, &sent.0.to_ne_bytes()));
    counts.extend(attribute(3, &sent.1.to_ne_bytes()));
    counts.extend(attribute(4, &drops.0.to_ne_bytes()));
    counts.extend(attribute(6, &drops.1.to_ne_bytes()));
    counts.extend(attribute(8, &1_u32.to_ne_bytes()));
    counts.extend(attribute(11, &backlog.to_ne_bytes()));
    counts.extend(attribute(19, &u32::from(video).to_ne_bytes()));
    attribute(number, &counts)
}

/// The body of the kernel's message for a queue on device `on`.
fn queue_message(on: u32, own: u32, parent: u32, kind: &str, app: Option<Vec<u8>>) -> Vec<u8> {
    let mut body = vec![0; TCMSG];
    body[4..8].copy_from_slice(&on.to_ne_bytes());
    body[8..12].copy_from_slice(&own.to_ne_bytes());
    body[12..16].copy_from_slice(&parent.to_ne_bytes());
    let mut named = kind.as_bytes().to_vec();
    named.push(0);
    body.extend(attribute(TCA_KIND, &named));
    let mut basic = 7_000_u64.to_ne_bytes().to_vec();
    basic.extend(70_u32.to_ne_bytes());
    basic.extend([0; 4]);
    let mut stats = attribute(STATS_BASIC, &basic);
    let queue: Vec<u8> = [0_u32, 3_000, 9, 0, 0]
        .iter()
        .flat_map(|n| n.to_ne_bytes())
        .collect();
    stats.extend(attribute(STATS_QUEUE, &queue));
    if let Some(app) = app {
        stats.extend(attribute(STATS_APP, &app));
    }
    body.extend(attribute(TCA_STATS2, &stats));
    body
}

/// CAKE's statistics with its four tins, the video tin's packets 40.
fn cake_app() -> Vec<u8> {
    let tins: Vec<u8> = (1..=4)
        .flat_map(|n| {
            let packets = if n == 3 { 40 } else { 10 };
            tin(n, (packets, 1_000 * u64::from(n)), 3_000, (5, 2), n == 3)
        })
        .collect();
    let mut app = attribute(1, &[0; 8]);
    app.extend(attribute(CAKE_STATS_TIN_STATS, &tins));
    app
}

#[test]
fn a_cake_reads_as_tc_prints_it_to_every_reader_of_tcs() {
    let body = queue_message(5, 0x0002_0000, 0x0001_0002, "cake", Some(cake_app()));
    let (on, read) = queue(&body).expect("the message reads");
    assert_eq!(on, 5, "the queue's device was lost");
    assert_eq!(
        (
            &read["kind"],
            &read["handle"],
            &read["parent"],
            &read["root"]
        ),
        (&json!("cake"), &json!("2:"), &json!("1:2"), &Value::Null),
        "its kind, handle and parent aren't tc's: {read}"
    );
    let json = Value::Array(vec![read]).to_string();
    let tins = qdisc::tins(&json);
    assert_eq!(
        tins.iter().map(|tin| tin.bytes).collect::<Vec<_>>(),
        vec![1_000, 2_000, 3_000, 4_000],
        "its tins' bytes aren't each tin's, in order: {json}"
    );
    assert_eq!(
        qdisc::video_packets(&json),
        40,
        "the video tin's packets weren't read"
    );
    assert_eq!(
        held::holding(&json).map(|now| (now.held, now.lost)),
        Some((3_000, 9 - 2 * 4 + 4)),
        "what it holds, and what it dropped less its thinned ACKs and with its marks, aren't \
         read as from tc"
    );
    assert_eq!(
        qdisc::shaped_bytes(&json),
        Some(7_000),
        "its bytes aren't its basic count"
    );
}

#[test]
fn a_root_and_its_kinds_own_statistics_read_as_tc_prints_them() {
    let body = queue_message(
        5,
        0x0001_0000,
        ROOT,
        "htb",
        Some(vec![1, 2, 3, 4, 5, 6, 7, 8]),
    );
    let (_, read) = queue(&body).expect("the message reads");
    assert_eq!(
        (
            &read["handle"],
            &read["root"],
            &read["parent"],
            &read["tins"]
        ),
        (&json!("1:"), &json!(true), &Value::Null, &Value::Null),
        "a root HTB isn't said as tc says one, or another kind's statistics were read as \
         CAKE's: {read}"
    );
    assert_eq!(
        (handle(0xffff_fff1), handle(0x0000_0003)),
        ("ffff:fff1".to_owned(), ":3".to_owned()),
        "an ingress parent, or a handle with no major, isn't tc's"
    );
}

#[test]
fn a_message_cut_short_reads_as_what_it_holds_or_nothing() {
    let body = queue_message(5, 0x0002_0000, 0x0001_0002, "cake", Some(cake_app()));
    assert!(
        queue(&body[..12]).is_none(),
        "a queue with no parent was read"
    );
    let (_, read) = queue(&body[..body.len() - 9]).expect("its header is whole");
    assert_eq!(
        read["kind"], "cake",
        "a cut statistics lost the kind before it"
    );
}

/// The body of `nf_tables`' message for an object.
fn object(table: &str, name: &str, kind: u32, bytes: u64) -> Vec<u8> {
    let mut body = vec![NFPROTO_INET, NFNETLINK_V0, 0, 0];
    let mut called = table.as_bytes().to_vec();
    called.push(0);
    put(&mut body, NFTA_OBJ_TABLE, &called);
    let mut called = name.as_bytes().to_vec();
    called.push(0);
    put(&mut body, NFTA_OBJ_NAME, &called);
    put(&mut body, NFTA_OBJ_TYPE, &kind.to_be_bytes());
    let mut data = attribute(NFTA_COUNTER_BYTES, &bytes.to_be_bytes());
    data.extend(attribute(NFTA_COUNTER_PACKETS, &9_u64.to_be_bytes()));
    put(&mut body, NFTA_OBJ_DATA, &data);
    body
}

#[test]
fn a_counter_reads_as_nft_prints_it_to_every_reader_of_nfts() {
    let read = counted(&object("shaper", "relayvpn", NFT_OBJECT_COUNTER, 12_345))
        .expect("a counter reads");
    let printed = json!({ "nftables": [{ "counter": read }] }).to_string();
    assert_eq!(
        cost::counter_bytes(&printed),
        Some(12_345),
        "its bytes aren't read as from nft: {printed}"
    );
    assert_eq!(
        crate::classes::agents::counter_named(&printed, "relayvpn"),
        Some(12_345),
        "it isn't found by its name: {printed}"
    );
    assert!(
        counted(&object("shaper", "quota", 2, 1)).is_none(),
        "an object that isn't a counter was read as one"
    );
}

/// A message as the kernel frames it, of `kind`, in the dump `sequence`.
fn framed(kind: u16, sequence: u32, body: &[u8]) -> Vec<u8> {
    let total = u32::try_from(HEADER + body.len()).expect("a small message");
    let mut message = total.to_ne_bytes().to_vec();
    message.extend(kind.to_ne_bytes());
    message.extend(0_u16.to_ne_bytes());
    message.extend(sequence.to_ne_bytes());
    message.extend(0_u32.to_ne_bytes());
    message.extend(body);
    message.resize(aligned(message.len()), 0);
    message
}

#[test]
fn a_dump_takes_its_own_messages_until_done_and_answers_an_error_as_one() {
    let mut read = framed(36, 7, &[1, 2, 3]);
    read.extend(framed(36, 6, &[9]));
    read.extend(framed(36, 7, &[4]));
    let mut bodies = Vec::new();
    assert!(
        !take(&read, 7, &mut bodies).expect("it reads"),
        "a read with no end was taken for the dump's end"
    );
    assert_eq!(
        bodies,
        vec![vec![1, 2, 3], vec![4]],
        "its own messages weren't taken, or another dump's was"
    );
    assert!(
        take(&framed(NLMSG_DONE, 7, &[0; 4]), 7, &mut bodies).expect("it reads"),
        "the dump's end wasn't taken as its end"
    );
    let mut interrupted = framed(NLMSG_DONE, 7, &[0; 4]);
    interrupted[6..8].copy_from_slice(&0x10_u16.to_ne_bytes());
    take(&interrupted, 7, &mut bodies).expect_err("an interrupted dump is incomplete");
    let failed = framed(NLMSG_DONE, 7, &(-2_i32).to_ne_bytes());
    take(&failed, 7, &mut bodies).expect_err("the dump ended with an error");
    let refused = framed(NLMSG_ERROR, 7, &(-1_i32).to_ne_bytes());
    let error = take(&refused, 7, &mut bodies).expect_err("an error was taken as an end");
    assert_eq!(
        error.raw_os_error(),
        Some(1),
        "the kernel's error wasn't answered as its own"
    );
    assert!(
        take(&read[..10], 7, &mut bodies).is_ok_and(|done| !done),
        "a header cut short was read"
    );
}

#[test]
fn a_device_that_isnt_there_is_said_as_tc_says_it() {
    let said = qdiscs("no-such-device").expect_err("a device was found that isn't there");
    assert!(
        said.contains("Cannot find device"),
        "it isn't said as tc says it, which reads as no queues: {said}"
    );
}
