//! What an accessory's mDNS answers are read as, and how an ask's rounds
//! hear them, by scripted datagrams rather than a socket.

use std::collections::VecDeque;
use std::io;
use std::net::{IpAddr, Ipv4Addr};

use super::{Advertised, Heard, Needs, Pairable, ROUNDS, gather, question, read_name};

/// The accessory's address in these cases.
const HALL: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 30));

/// `dotted` as DNS writes a name, each label its length then its bytes.
fn name(dotted: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for label in dotted.split('.') {
        out.push(u8::try_from(label.len()).expect("a label of ours fits"));
        out.extend(label.as_bytes());
    }
    out.push(0);
    out
}

/// What the answer `packet` alone says of the accessory, if it says its
/// port; its TXT, when there, says the rest.
fn read(packet: &[u8]) -> Option<Advertised> {
    let mut heard = Heard::default();
    heard.hear(packet);
    heard.advertised()
}

/// An answer as an ecobee gave one, its PTR, SRV and TXT, the SRV's
/// target compressed as a pointer.
fn ecobees() -> Vec<u8> {
    answered(Some(&["c#=5", "id=02:00:00:00:A0:01", "md=ECB501", "sf=1"]))
}

/// An ecobee's answer with `txt` as its TXT record's strings, or with no
/// TXT record at all.
fn answered(txt: Option<&[&str]>) -> Vec<u8> {
    let records = if txt.is_some() { 3 } else { 2 };
    let mut packet = vec![0, 0, 0x84, 0, 0, 0, 0, records, 0, 0, 0, 0];
    let service_at = packet.len();
    packet.extend(name("_hap._tcp.local"));
    packet.extend([0, 12, 0, 1, 0, 0, 0x11, 0x94]);
    let mut instance = vec![11];
    instance.extend(b"Living Room");
    instance.extend([0xc0, u8::try_from(service_at).expect("fits")]);
    let instance_at = packet.len() + 2;
    packet.extend(u16::try_from(instance.len()).expect("fits").to_be_bytes());
    packet.extend(&instance);
    let pointer = [0xc0, u8::try_from(instance_at).expect("fits")];
    packet.extend(pointer);
    packet.extend([0, 33, 0x80, 1, 0, 0, 0, 120]);
    let srv = [&[0, 0, 0, 0, 0x94, 0x6b][..], &name("ecobee-hall.local")].concat();
    packet.extend(u16::try_from(srv.len()).expect("fits").to_be_bytes());
    packet.extend(srv);
    let Some(txt) = txt else {
        return packet;
    };
    packet.extend(pointer);
    packet.extend([0, 16, 0x80, 1, 0, 0, 0x11, 0x94]);
    packet.extend(strings_of(txt));
    packet
}

/// `txt` as a TXT record's data, its length first.
fn strings_of(txt: &[&str]) -> Vec<u8> {
    let strings: Vec<u8> = txt
        .iter()
        .flat_map(|pair| {
            [
                &[u8::try_from(pair.len()).expect("fits")][..],
                pair.as_bytes(),
            ]
            .concat()
        })
        .collect();
    [
        &u16::try_from(strings.len()).expect("fits").to_be_bytes()[..],
        &strings,
    ]
    .concat()
}

/// A TXT record alone, for the instance `instance`, in a datagram of its
/// own.
fn txt_of(instance: &str, txt: &[&str]) -> Vec<u8> {
    let mut packet = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 0];
    packet.extend(name(&format!("{instance}._hap._tcp.local")));
    packet.extend([0, 16, 0x80, 1, 0, 0, 0x11, 0x94]);
    packet.extend(strings_of(txt));
    packet
}

/// The ecobee's own TXT alone.
fn txt_alone(txt: &[&str]) -> Vec<u8> {
    txt_of("Living Room", txt)
}

/// The labels of `dotted`, lowered, as `read_name` gives them.
fn labels(dotted: &str) -> Vec<Vec<u8>> {
    dotted
        .split('.')
        .map(|label| label.to_ascii_lowercase().into_bytes())
        .collect()
}

#[test]
fn the_question_asks_every_hap_instance_for_a_unicast_answer() {
    let question = question();
    assert_eq!(&question[4..6], [0, 1], "one question");
    assert_eq!(
        &question[question.len() - 4..],
        [0, 12, 0x80, 1],
        "PTR, IN, unicast"
    );
    assert_eq!(
        read_name(&question, 12).map(|(found, _)| found),
        Some(labels("_hap._tcp.local")),
        "the question names another service"
    );
}

#[test]
fn an_ecobees_answer_says_its_port_name_and_pairability() {
    assert_eq!(
        read(&ecobees()),
        Some(Advertised {
            port: 37995,
            id: Some("02:00:00:00:A0:01".to_owned()),
            pairable: Pairable::Open,
            model: Some("ECB501".to_owned()),
        }),
        "the SRV's port and the TXT's id, sf and md"
    );
}

#[test]
fn only_an_accessory_whose_flags_say_it_s_paired_with_nothing_is_open_to_pairing() {
    let pairable =
        |txt: Option<&[&str]>| read(&answered(txt)).map(|advertised| advertised.pairable);
    let rows: [(&[&str], Pairable); 18] = [
        (&["sf=1"], Pairable::Open),
        // A fault found, or no Wi-Fi set up, says nothing of pairing.
        (&["sf=5"], Pairable::Open),
        (&["sf=3"], Pairable::Open),
        (&["SF=1"], Pairable::Open),
        (&["sf=01"], Pairable::Open),
        (&["sf=255"], Pairable::Open),
        (&["sf=0"], Pairable::Closed),
        (&["sf=4"], Pairable::Closed),
        // The first of a key given twice is its value.
        (&["sf=0", "sf=1"], Pairable::Closed),
        (&["id=02:00:00:00:A0:01"], Pairable::Unsaid),
        (&["sf="], Pairable::Unread),
        (&["sf=0x1"], Pairable::Unread),
        (&["sf=-1"], Pairable::Unread),
        (&["sf=+1"], Pairable::Unread),
        (&["sf= 1"], Pairable::Unread),
        (&["sf=1 "], Pairable::Unread),
        // HAP's flags are a byte; a number past one isn't its flags.
        (&["sf=256"], Pairable::Unread),
        (&["sf=257"], Pairable::Unread),
    ];
    for (txt, reads) in rows {
        assert_eq!(pairable(Some(txt)), Some(reads), "{txt:?} misread");
    }
    assert_eq!(
        pairable(None),
        Some(Pairable::Untold),
        "no TXT is said apart from a TXT without flags"
    );
    assert_eq!(
        read(&answered(None)).map(|advertised| advertised.port),
        Some(37995),
        "the SRV alone still says where it listens"
    );
}

#[test]
fn an_srv_and_a_txt_sent_apart_are_heard_as_one_advert_in_either_order() {
    let txt = ["id=02:00:00:00:A0:01", "md=ECB501", "sf=1"];
    assert_eq!(read(&txt_alone(&txt)), None, "a TXT alone says no port");
    for order in [
        [answered(None), txt_alone(&txt)],
        [txt_alone(&txt), answered(None)],
    ] {
        let mut heard = Heard::default();
        heard.hear(&order[0]);
        assert!(
            !heard.enough(Needs::Flags),
            "half an advert was taken for all of it"
        );
        heard.hear(&order[1]);
        assert!(
            heard.enough(Needs::Flags),
            "the second half didn't complete the advert"
        );
        assert_eq!(
            heard.advertised(),
            read(&ecobees()),
            "the two halves don't say what the whole advert says"
        );
    }
}

#[test]
fn another_instances_txt_lends_the_accessory_nothing() {
    // A bridge's child, at the same address, says it's open; the
    // accessory whose SRV came first said nothing of its own.
    let mut heard = Heard::default();
    heard.hear(&answered(None));
    heard.hear(&txt_of("Kitchen", &["sf=1"]));
    assert!(
        !heard.enough(Needs::Flags),
        "another instance's TXT completed the accessory's advert"
    );
    assert_eq!(
        heard.advertised().map(|advertised| advertised.pairable),
        Some(Pairable::Untold),
        "the accessory took another instance's flags"
    );
    // A half once heard stays as it came: a later TXT of its own
    // doesn't overwrite it.
    heard.hear(&txt_alone(&["sf=0"]));
    heard.hear(&txt_alone(&["sf=1"]));
    assert_eq!(
        heard.advertised().map(|advertised| advertised.pairable),
        Some(Pairable::Closed),
        "a later TXT overwrote the one heard first"
    );
}

#[test]
fn once_its_srv_is_in_the_next_question_asks_its_own_txt() {
    let mut heard = Heard::default();
    assert_eq!(
        heard.question(),
        question(),
        "the first asks every instance"
    );
    heard.hear(&answered(None));
    let asked = heard.question();
    assert_eq!(
        read_name(&asked, 12).map(|(found, _)| found),
        Some(labels("Living Room._hap._tcp.local")),
        "the follow-up names another instance"
    );
    assert_eq!(
        &asked[asked.len() - 4..],
        [0, 16, 0x80, 1],
        "the follow-up isn't a unicast TXT question"
    );
}

/// What an ask needing `needs` answers over `datagrams`, each `None`
/// ending its round as a read's deadline passing does, and the questions
/// it sent.
fn asked(
    needs: Needs,
    datagrams: Vec<Option<(Vec<u8>, IpAddr)>>,
) -> (io::Result<Advertised>, Vec<Vec<u8>>) {
    let mut script = VecDeque::from(datagrams);
    let mut sent = Vec::new();
    let answer = gather(
        HALL,
        needs,
        |question| {
            sent.push(question.to_vec());
            Ok(())
        },
        |_| Ok(script.pop_front().flatten()),
    );
    (answer, sent)
}

#[test]
fn an_ask_answers_once_it_has_what_its_caller_needs_and_no_sooner() {
    let txt = ["id=02:00:00:00:A0:01", "md=ECB501", "sf=1"];
    let pairable = |answer: io::Result<Advertised>| answer.map(|advertised| advertised.pairable);
    // Verify needs the port alone, so the SRV ends its ask.
    let (answer, sent) = asked(Needs::Port, vec![Some((answered(None), HALL))]);
    assert_eq!(
        (pairable(answer).ok(), sent.len()),
        (Some(Pairable::Untold), 1),
        "an ask for the port waited past it"
    );
    // Pair needs the flags, so it waits for the TXT, asking for it.
    let (answer, sent) = asked(
        Needs::Flags,
        vec![
            Some((answered(None), HALL)),
            None,
            Some((txt_alone(&txt), HALL)),
        ],
    );
    assert_eq!(
        (pairable(answer).ok(), sent.len()),
        (Some(Pairable::Open), 2),
        "an ask for the flags didn't join the TXT sent apart"
    );
    assert_eq!(
        sent[1][sent[1].len() - 4..],
        [0, 16, 0x80, 1],
        "the second round didn't ask the accessory's TXT"
    );
    // A TXT that never comes leaves the advert untold at the last round.
    let (answer, sent) = asked(Needs::Flags, vec![Some((answered(None), HALL))]);
    assert_eq!(
        (pairable(answer).ok(), sent.len()),
        (Some(Pairable::Untold), ROUNDS),
        "an ask without its TXT ended otherwise"
    );
}

#[test]
fn an_ask_hears_only_the_accessorys_own_address() {
    let elsewhere = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 99));
    let (answer, sent) = asked(
        Needs::Flags,
        vec![
            Some((answered(None), HALL)),
            Some((txt_alone(&["sf=0"]), elsewhere)),
        ],
    );
    assert_eq!(
        answer.map(|advertised| advertised.pairable).ok(),
        Some(Pairable::Untold),
        "a TXT from another address was joined to the accessory's SRV"
    );
    assert_eq!(sent.len(), ROUNDS, "the ask ended early");
    let (answer, _) = asked(Needs::Port, vec![Some((ecobees(), elsewhere))]);
    assert_eq!(
        answer.map_err(|error| error.kind()).err(),
        Some(io::ErrorKind::TimedOut),
        "an advert from another address was taken as the accessory's"
    );
    let (answer, _) = asked(Needs::Flags, vec![Some((txt_alone(&["sf=1"]), HALL))]);
    assert_eq!(
        answer.map_err(|error| error.kind()).err(),
        Some(io::ErrorKind::TimedOut),
        "a TXT with no SRV was taken as somewhere to listen"
    );
}

#[test]
fn an_answer_cut_short_says_nothing() {
    let packet = ecobees();
    for cut in [5, 20, packet.len() - 3] {
        assert_eq!(read(&packet[..cut]), None, "cut at {cut}");
    }
}

#[test]
fn a_name_pointing_at_itself_or_using_an_unsettled_label_kind_is_refused() {
    let looped = [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0xc0, 12];
    assert_eq!(read_name(&looped, 12), None, "a loop isn't a name");
    let extended = [0x41, b'a', 0];
    assert_eq!(
        read_name(&extended, 0),
        None,
        "a label of a kind DNS never settled was read"
    );
}
