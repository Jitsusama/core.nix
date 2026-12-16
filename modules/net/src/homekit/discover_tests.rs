//! What an accessory's mDNS answers are read as, and how an ask's rounds
//! hear them, by scripted datagrams rather than a socket. Two cases run a
//! whole ask over loopback: the flood of junk, held to a clock and a
//! network for its seconds, and the advert after junk, held to a network
//! alone.
//!
//! Long because each way an answer can be malformed, late or for another
//! service is its own scripted case, and they share one set of builders.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::io;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use test_pace::Timed;

use super::{
    AGAIN, Advertised, Heard, INSTANCES, Needs, Pairable, ROUNDS, Service, TXT_ROUNDS, ask, gather,
    question, read_name, read_until, waited_past,
};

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

#[test]
fn an_ask_hears_only_the_service_it_asks_after() {
    let mut apple_tvs = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 0];
    apple_tvs.extend(name("Living Room._companion-link._tcp.local"));
    // Its SRV: no priority or weight, port 49153, the root as its target.
    apple_tvs.extend([
        0, 33, 0x80, 1, 0, 0, 0, 120, 0, 7, 0, 0, 0, 0, 0xc0, 0x01, 0,
    ]);
    let heard_by = |service| {
        let mut heard = Heard {
            service,
            ..Heard::default()
        };
        heard.hear(&apple_tvs);
        heard.hear(&ecobees());
        heard.advertised().map(|advertised| advertised.port)
    };
    assert_eq!(
        heard_by(Service::COMPANION),
        Some(49153),
        "an ask after Companion Link hears the Apple TV, not the accessory beside it"
    );
    assert_eq!(
        heard_by(Service::HAP),
        Some(0x946b),
        "an ask after HAP hears the accessory, not the Apple TV before it"
    );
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

/// An SRV record alone, owned by the name `owner`, saying `port`, in a
/// datagram of its own.
fn srv_owned(owner: &str, port: u16) -> Vec<u8> {
    let mut packet = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 0];
    packet.extend(name(owner));
    packet.extend([0, 33, 0x80, 1, 0, 0, 0, 120]);
    let srv = [
        &[0, 0, 0, 0][..],
        &port.to_be_bytes(),
        &name("ecobee-hall.local"),
    ]
    .concat();
    packet.extend(u16::try_from(srv.len()).expect("fits").to_be_bytes());
    packet.extend(srv);
    packet
}

/// The SRV of the `_hap._tcp` instance `instance` alone, saying `port`.
fn srv_of(instance: &str, port: u16) -> Vec<u8> {
    srv_owned(&format!("{instance}._hap._tcp.local"), port)
}

/// The labels of `dotted` as written, as `read_name` gives them.
fn labels(dotted: &str) -> Vec<Vec<u8>> {
    dotted
        .split('.')
        .map(|label| label.as_bytes().to_vec())
        .collect()
}

/// The names and kinds of the questions `asked` puts, in order.
fn questions_in(asked: &[u8]) -> Vec<(Vec<Vec<u8>>, u8)> {
    let mut at = 12;
    let mut out = Vec::new();
    for _ in 0..asked[5] {
        let (found, after) = read_name(asked, at).expect("a question names a name");
        out.push((found, asked[after + 1]));
        at = after + 4;
    }
    out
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
        questions_in(&asked),
        [
            (labels("_hap._tcp.local"), 12),
            (labels("Living Room._hap._tcp.local"), 16),
        ],
        "the follow-up doesn't ask every instance and then the accessory's TXT"
    );
    assert_eq!(
        &asked[asked.len() - 4..],
        [0, 16, 0x80, 1],
        "the follow-up's TXT question doesn't ask a unicast answer"
    );
}

#[test]
fn the_accessory_stays_the_first_srvs_instance_and_no_other_is_kept() {
    let mut heard = Heard::default();
    heard.hear(&srv_of("Living Room", 37995));
    heard.hear(&srv_of("Kitchen", 40000));
    heard.hear(&txt_of("Kitchen", &["sf=1"]));
    heard.hear(&srv_of("Living Room", 40001));
    assert_eq!(
        heard
            .advertised()
            .map(|advertised| (advertised.port, advertised.pairable)),
        Some((37995, Pairable::Untold)),
        "a later SRV moved the accessory, or lent it its TXT"
    );
    assert!(
        !heard.enough(Needs::Flags),
        "another instance's TXT completed the accessory's advert"
    );
    assert_eq!(heard.instances.len(), 1, "another instance was kept");
    assert_eq!(
        questions_in(&heard.question())[1].0,
        labels("Living Room._hap._tcp.local"),
        "the follow-up asks another instance's TXT"
    );
    // An instance heard before the accessory keeps its slot, but takes
    // nothing more once the accessory is known.
    let mut heard = Heard::default();
    heard.hear(&txt_of("Kitchen", &["sf=1"]));
    heard.hear(&srv_of("Living Room", 37995));
    heard.hear(&srv_of("Kitchen", 40000));
    assert_eq!(
        heard.instances[0].1.port, None,
        "an instance heard before the accessory took its SRV after it"
    );
}

#[test]
fn names_sent_ahead_of_the_accessorys_srv_cant_crowd_it_out() {
    let mut heard = Heard::default();
    for each in 0..=INSTANCES {
        heard.hear(&txt_of(&format!("bridged {each}"), &["sf=0"]));
    }
    assert_eq!(
        heard.instances.len(),
        INSTANCES,
        "more names were kept than the cap allows"
    );
    heard.hear(&srv_of("Living Room", 37995));
    assert_eq!(
        heard.advertised().map(|advertised| advertised.port),
        Some(37995),
        "an SRV found every slot taken by a TXT alone and was dropped"
    );
    assert_eq!(heard.instances.len(), INSTANCES, "the SRV grew the cap");
    heard.hear(&txt_alone(&["sf=1"]));
    assert_eq!(
        heard.advertised().map(|advertised| advertised.pairable),
        Some(Pairable::Open),
        "the accessory's own TXT, after the crowd, wasn't joined"
    );
    // Its TXT ahead of its SRV in the one datagram, the window full.
    let mut heard = Heard::default();
    for each in 0..INSTANCES {
        heard.hear(&txt_of(&format!("bridged {each}"), &["sf=0"]));
    }
    let both = [
        &[0, 0, 0x84, 0, 0, 0, 0, 2, 0, 0, 0, 0][..],
        &txt_alone(&["sf=1"])[12..],
        &srv_of("Living Room", 37995)[12..],
    ]
    .concat();
    heard.hear(&both);
    assert_eq!(
        heard
            .advertised()
            .map(|advertised| (advertised.port, advertised.pairable)),
        Some((37995, Pairable::Open)),
        "a TXT ahead of its SRV in one datagram was turned away by a full window"
    );
}

#[test]
fn an_srv_and_a_txt_join_whatever_case_each_writes_the_name_in() {
    let mut heard = Heard::default();
    heard.hear(&srv_of("Living Room", 37995));
    heard.hear(&txt_of("living room", &["sf=1"]));
    assert_eq!(
        heard.advertised().map(|advertised| advertised.pairable),
        Some(Pairable::Open),
        "names differing only in case weren't joined"
    );
    let mut heard = Heard::default();
    heard.hear(&srv_owned("Living Room._HAP._TCP.LOCAL", 37995));
    assert_eq!(
        questions_in(&heard.question())[1].0,
        labels("Living Room._HAP._TCP.LOCAL"),
        "the TXT isn't asked by the name as the accessory wrote it"
    );
}

#[test]
fn an_srv_of_another_service_says_nothing() {
    assert_eq!(
        read(&srv_owned("Living Room._airplay._tcp.local", 7000)),
        None,
        "an AirPlay SRV was taken as the HomeKit accessory's"
    );
    assert_eq!(
        read(&srv_owned("_hap._tcp.local", 37995)),
        None,
        "the service's own name was taken as an instance"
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
        (Service::HAP, needs),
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
fn an_srv_coming_late_still_has_its_txt_asked_for() {
    // The SRV comes in the last round, so its TXT rounds follow that.
    let rounds = ROUNDS + TXT_ROUNDS;
    let srv = Some((srv_of("Living Room", 37995), HALL));
    let late = || {
        let mut script = vec![None; ROUNDS - 1];
        script.push(srv.clone());
        script
    };
    let (answer, sent) = asked(Needs::Flags, late());
    assert_eq!(
        (
            answer.map(|advertised| advertised.pairable).ok(),
            sent.len()
        ),
        (Some(Pairable::Untold), rounds),
        "an SRV in the last round wasn't given rounds to ask its TXT"
    );
    for question in &sent[ROUNDS..] {
        assert_eq!(
            questions_in(question).len(),
            2,
            "a round after the late SRV didn't ask its TXT"
        );
    }
    let mut script = late();
    script.extend([None, None, Some((txt_alone(&["sf=1"]), HALL))]);
    let (answer, sent) = asked(Needs::Flags, script);
    assert_eq!(
        (
            answer.map(|advertised| advertised.pairable).ok(),
            sent.len()
        ),
        (Some(Pairable::Open), rounds),
        "a TXT answering the late SRV's last asking wasn't heard"
    );
}

#[test]
fn an_srv_sent_again_each_round_holds_the_ask_no_longer_than_the_first() {
    // The accessory answers every instance each round with its SRV and
    // never its TXT, from round `first`, for more rounds than any ask.
    let srv = Some((srv_of("Living Room", 37995), HALL));
    let held: [usize; ROUNDS] = [4, 4, 5, 6];
    for (first, sends) in held.into_iter().enumerate() {
        let mut script = vec![None; first];
        for _ in first..ROUNDS + TXT_ROUNDS + 4 {
            script.extend([srv.clone(), None]);
        }
        let (answer, sent) = asked(Needs::Flags, script);
        assert_eq!(
            (
                answer.map(|advertised| advertised.pairable).ok(),
                sent.len()
            ),
            (Some(Pairable::Untold), sends),
            "an SRV first in round {first} and sent again held the ask otherwise"
        );
    }
}

#[test]
fn every_read_in_a_round_waits_for_the_one_deadline() {
    let junk = || Some((vec![1, 2, 3], HALL));
    let mut script = VecDeque::new();
    for _ in 0..ROUNDS {
        script.extend([junk(), junk(), None]);
    }
    let sends = RefCell::new(Vec::new());
    let reads = RefCell::new(Vec::new());
    let answer = gather(
        HALL,
        (Service::HAP, Needs::Port),
        |_| {
            sends.borrow_mut().push(Instant::now());
            Ok(())
        },
        |until| {
            reads.borrow_mut().push((sends.borrow().len(), until));
            Ok(script.pop_front().flatten())
        },
    );
    assert!(answer.is_err(), "junk was taken for an advert");
    let (sends, reads) = (sends.into_inner(), reads.into_inner());
    assert_eq!(sends.len(), ROUNDS, "the ask made other rounds");
    for (round, sent) in sends.iter().enumerate() {
        let deadlines: Vec<Instant> = reads
            .iter()
            .filter(|(of, _)| *of == round + 1)
            .map(|(_, until)| *until)
            .collect();
        assert_eq!(deadlines.len(), 3, "round {round} read otherwise");
        assert!(
            deadlines.iter().all(|until| *until == deadlines[0]),
            "round {round}'s reads waited for deadlines of their own"
        );
        assert!(
            deadlines[0] >= *sent + AGAIN,
            "round {round} ends before its question had its time"
        );
    }
}

#[test]
fn a_flood_of_junk_from_the_accessorys_address_ends_the_ask_on_time() {
    // A flood that kept stretching the rounds would hold the ask until
    // it stopped, ten seconds on; an ask on time ends after its rounds,
    // which take their whole time under junk, given two rounds more for
    // the reads and wake-ups between them. A read the kernel wakes short
    // of its round's deadline waits out the rest, so the floor is the
    // rounds' whole time.
    const FLOOD: Duration = Duration::from_secs(10);
    let rounds = AGAIN * u32::try_from(ROUNDS).expect("a few rounds");
    let idle = rounds + AGAIN * 2;
    // A datagram a millisecond through the rounds, even with every sleep
    // stretched twentyfold by a loaded machine.
    let flooded = usize::try_from(rounds.as_millis() / 20).expect("a count");
    let responder = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("a loopback port");
    responder
        .set_read_timeout(Some(FLOOD))
        .expect("a read timeout");
    let at = responder.local_addr().expect("the responder's port");
    let done = Arc::new(AtomicBool::new(false));
    let flooding = thread::spawn({
        let done = Arc::clone(&done);
        move || {
            let mut buffer = [0; 512];
            let Ok((_, asker)) = responder.recv_from(&mut buffer) else {
                return (0, false);
            };
            let (began, mut sent) = (Instant::now(), 0_usize);
            while !done.load(Ordering::Relaxed)
                && began.elapsed() < FLOOD
                && responder.send_to(b"junk", asker).is_ok()
            {
                sent += 1;
                thread::sleep(Duration::from_millis(1));
            }
            (sent, done.load(Ordering::Relaxed))
        }
    });
    let timed = Timed::start().short_of(FLOOD);
    let answer = ask(at, Service::HAP, Needs::Port);
    let (on_time, took) = (timed.within(idle), timed.elapsed());
    done.store(true, Ordering::Relaxed);
    let (sent, outlasted) = flooding.join().expect("the flood ran to its end");
    assert_eq!(
        answer.as_ref().map_err(io::Error::kind).err(),
        Some(io::ErrorKind::TimedOut),
        "a flood of junk ended the ask otherwise than unanswered: {answer:?}"
    );
    // Judged before the flood's own figures: a flood that ran its whole
    // ten seconds and ended first is what a stretched ask looks like.
    assert!(
        on_time,
        "a flood stretched the ask's rounds: {}",
        timed.said(idle)
    );
    assert!(
        sent >= flooded && outlasted,
        "the flood sent {sent} datagrams and outlasted the ask: {outlasted}, \
         so the case didn't flood the whole ask"
    );
    assert!(
        took >= rounds,
        "the ask ended in {took:?}, short of its rounds' time, so it didn't wait them out"
    );
}

#[test]
fn an_ask_over_a_socket_hears_the_advert_after_junk() {
    let responder = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("a loopback port");
    responder
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("a read timeout");
    let at = responder.local_addr().expect("the responder's port");
    let answering = thread::spawn(move || {
        let mut buffer = [0; 512];
        let Ok((length, asker)) = responder.recv_from(&mut buffer) else {
            return None;
        };
        let answered = (0..3).all(|_| responder.send_to(b"junk", asker).is_ok())
            && responder.send_to(&ecobees(), asker).is_ok();
        answered.then(|| buffer[..length].to_vec())
    });
    let answer = ask(at, Service::HAP, Needs::Port);
    assert_eq!(
        answering.join().expect("the responder ran"),
        Some(question()),
        "the responder wasn't asked the question, or couldn't answer"
    );
    assert_eq!(
        answer.map(|advertised| advertised.port).ok(),
        Some(37995),
        "an advert after junk over a socket wasn't heard"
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
    // Whole, so it's refused for its kind rather than for running off.
    let whole = [&[0x41][..], &[b'a'; 65], &[0]].concat();
    assert_eq!(
        read_name(&whole, 0),
        None,
        "a whole label of a kind DNS never settled was read"
    );
}

#[test]
fn a_name_is_read_as_written_up_to_dnss_255_bytes() {
    assert_eq!(
        read_name(&name("Living Room._hap._tcp.local"), 0).map(|(found, _)| found),
        Some(labels("Living Room._hap._tcp.local")),
        "a name wasn't read as written"
    );
    let long = |last: usize| {
        let labels = [
            "a".repeat(63),
            "b".repeat(63),
            "c".repeat(63),
            "d".repeat(last),
        ];
        name(&labels.join("."))
    };
    // Three labels of 63 and one of 61, each with its length, and the
    // zero ending them, are 255 bytes.
    assert!(
        read_name(&long(61), 0).is_some(),
        "a name of 255 bytes was refused"
    );
    assert_eq!(
        read_name(&long(62), 0),
        None,
        "a name of 256 bytes was read"
    );
}

#[test]
fn a_read_timed_out_or_broken_off_is_waited_past_and_any_other_failure_isnt() {
    for (kind, past) in [
        (io::ErrorKind::WouldBlock, true),
        (io::ErrorKind::TimedOut, true),
        (io::ErrorKind::Interrupted, true),
        (io::ErrorKind::ConnectionRefused, false),
    ] {
        assert_eq!(
            waited_past(kind),
            past,
            "a read failing with {kind:?} was read otherwise"
        );
    }
}

#[test]
fn a_round_whose_reads_are_each_woken_at_once_ends_at_its_deadline() {
    // A socket that never waits stands for a kernel waking every read at
    // once, so the round's loop, not one read, holds it to `until`.
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("a socket of ours binds");
    socket
        .set_nonblocking(true)
        .expect("a socket of ours stops waiting");
    let until = Instant::now() + Duration::from_millis(50);
    let read = read_until(&socket, &mut [0; 64], until);
    assert!(
        matches!(read, Ok(None)) && Instant::now() >= until,
        "a read woken short ended its round early, or heard something: {read:?}"
    );
}
