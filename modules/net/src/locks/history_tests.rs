use super::*;

/// A time packed as the lock packs it.
fn packed(year: u32, month: u32, day: u32, clock: (u32, u32, u32)) -> u32 {
    let (hour, minute, second) = clock;
    ((year - 2000) << 26) | (month << 22) | (day << 17) | (hour << 12) | (minute << 6) | second
}

/// One entry's frame as the lock sends it, padded to its block's end.
fn framed(number: u32, asked: u32, event: (u8, u8), argument: u32) -> Vec<u8> {
    let mut body = vec![ANSWERED, 0];
    body.extend_from_slice(&asked.to_le_bytes());
    body.extend_from_slice(&number.to_le_bytes());
    body.extend_from_slice(&packed(2026, 1, 2, (3, 4, number)).to_le_bytes());
    body.extend_from_slice(&[event.0, event.1]);
    body.extend_from_slice(&argument.to_le_bytes());
    let mut frame = vec![START, 21, 0];
    frame.extend_from_slice(&body);
    frame.push(crc(&body));
    frame.resize(32, 0);
    frame
}

#[test]
fn a_read_asks_from_the_newest_for_every_kind_of_entry() {
    assert_eq!(
        asking(ASKED),
        [0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 10, 0, 0, 0],
        "from the newest, every kind, a page of ten"
    );
}

#[test]
fn more_than_a_page_is_asked_and_awaited_as_one_page() {
    assert_eq!(
        asking(20),
        asking(PAGE),
        "the lock answers one page to one ask, and waits on a cursor past it"
    );
    let mut log = Log::new(20);
    for sequence in 1..=PAGE {
        log.take(&framed(sequence, PAGE, (0x26, 7), 0))
            .expect("each entry of the page is taken");
    }
    assert!(
        log.whole(),
        "a page of ten is the whole of an ask for twenty"
    );
}

#[test]
fn a_time_is_said_as_the_locks_clock_says_it() {
    assert_eq!(
        clock(packed(2026, 1, 2, (3, 4, 5))),
        Some("2026-01-02T03:04:05".to_owned()),
        "the packed parts are read back"
    );
    assert_eq!(clock(0), None, "a month of nought is no time");
}

#[test]
fn entries_are_read_across_notices_until_as_many_as_asked_have_come() {
    let mut sent = framed(1, 2, (0x23, 0x83), OWNER);
    sent.extend(framed(2, 2, (0x27, 7), 0));
    let mut log = Log::new(2);
    let mut whole = Vec::new();
    for notice in sent.chunks(20) {
        log.take(notice).expect("each notice is read");
        whole.push(log.whole());
    }
    assert_eq!(
        whole,
        [false, false, true, true],
        "whole once the second entry came"
    );
    let whats: Vec<_> = log
        .entries
        .iter()
        .map(|entry| entry.what.as_str())
        .collect();
    assert_eq!(whats, ["lock allowed", "unlocked"], "newest first, as sent");
    assert_eq!(
        log.entries[1].at.as_deref(),
        Some("2026-01-02T03:04:02"),
        "with its time"
    );
}

#[test]
fn a_log_shorter_than_asked_ends_where_the_lock_says_so() {
    let mut log = Log::new(5);
    log.take(&framed(1, 5, (0x26, 6), 0))
        .expect("the entry is read");
    let mut ended = vec![START, 21, 0, ANSWERED, ENDED];
    ended.extend_from_slice(&[0; 18]);
    ended.push(crc(&ended[3..]));
    log.take(&ended).expect("the end is read");
    assert!(log.whole(), "it ends with one entry of five");
    assert_eq!(log.entries.len(), 1, "the one that came is kept");
}

#[test]
fn a_garbled_frame_or_one_out_of_turn_is_said_unread() {
    let mut garbled = framed(1, 1, (0x26, 7), 0);
    garbled[20] ^= 1;
    assert_eq!(
        Log::new(1).take(&garbled),
        Err(Unread::Garbled),
        "its checksum fails"
    );
    assert_eq!(
        Log::new(1).take(&framed(2, 1, (0x26, 7), 0)),
        Err(Unread::Other(ANSWERED)),
        "a second entry before a first is out of turn"
    );
}

#[test]
fn each_entry_says_what_happened_how_and_who_asked() {
    let cases = [
        (
            (0x23, 0x83),
            OWNER,
            "lock allowed",
            Some("bluetooth"),
            Some("owner"),
        ),
        (
            (0x21, 0x80),
            3,
            "unlock allowed",
            Some("code"),
            Some("user 3"),
        ),
        (
            (0x22, 0x81),
            u32::MAX,
            "unlock refused",
            Some("fingerprint"),
            None,
        ),
        (
            (0x25, 0x00),
            7,
            "unlock refused, owner only",
            Some("code"),
            None,
        ),
        ((0x27, 7), 0, "unlocked", Some("by hand"), None),
        ((0x26, 6), 0, "locked", Some("by itself"), None),
        ((0x10, 0x0e), 0, "set to owner only", None, None),
        ((0x99, 0), 0, "entry 0x99", None, None),
    ];
    for ((event, source), argument, what, how, who) in cases {
        let said = entry(0, event, source, argument);
        assert_eq!(said.what, what, "{event:#04x} from {source:#04x}");
        assert_eq!(said.how, how, "{what} is how it says");
        assert_eq!(said.who.as_deref(), who, "{what} is who it says");
    }
}
