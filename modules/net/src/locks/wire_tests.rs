use super::*;

/// A key for the cases, as an exchange might agree one.
const KEY: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("the case's hex is hex"))
        .collect()
}

fn code(digits: &str) -> Code {
    Code::new(digits).expect("the case's code is four to eight digits")
}

/// A status reply as a U-Bolt sends one, its serial made up.
const STATUS: &str = "7f2c00d0000200020000b56b236b383033303030303030303030303030310000\
                      00000000000000000000000000007c";

#[test]
fn a_frame_carries_the_owner_and_the_code_only_where_the_lock_wants_them() {
    let code = code("123456");
    let frames = [
        (Ask::Login, "7f0a0020000000f040e2016002"),
        (Ask::Lock, "7f0a0056000000f040e20160fc"),
        (Ask::Unlock, "7f0a0055000000f040e2016009"),
        (Ask::Status, "7f020050db"),
        (Ask::AutoLock, "7f02005aa5"),
    ];
    for (ask, written) in frames {
        assert_eq!(
            frame_carrying(ask, &code, &[]),
            hex(written),
            "{ask:?}, as the lock's app writes it"
        );
    }
}

#[test]
fn a_code_goes_with_how_many_digits_it_has_so_a_leading_zero_counts() {
    assert_eq!(
        frame_carrying(Ask::Login, &code("0123"), &[]),
        hex("7f0a0020000000f07b000040b1"),
        "0123 goes as 123 with four digits"
    );
}

#[test]
fn a_code_is_four_to_eight_digits() {
    for typed in ["1234", "12345678", " 8283\n"] {
        assert!(Code::new(typed).is_some(), "{typed:?} is a code");
    }
    for typed in ["123", "123456789", "12a4", ""] {
        assert!(Code::new(typed).is_none(), "{typed:?} isn't a code");
    }
}

#[test]
fn a_code_is_never_written_out() {
    assert_eq!(
        format!("{:?}", code("123456")),
        "Code(..)",
        "its digits stay unsaid"
    );
}

#[test]
fn the_checksum_is_dallas_crc8() {
    assert_eq!(crc(b"123456789"), 0xa1, "CRC-8/MAXIM's check value");
    assert_eq!(crc(&[0xa0, 0x00]), 0xee, "a login's yes, as a lock sent it");
}

#[test]
fn each_block_is_sealed_on_its_own_padded_with_zeros() {
    assert_eq!(
        seal(&KEY, &hex("7f020050db")),
        hex("75d44222dd44e929ca9da75dde3d978b"),
        "a status ask, as the lock's app seals it"
    );
    let login = seal(&KEY, &frame_carrying(Ask::Login, &code("123456"), &[]));
    assert_eq!(login, hex("7a25c651b18e0c1fbb642ecea514491f"), "one block");
}

#[test]
fn a_reply_comes_whole_from_its_notices_and_reads_its_status() {
    let sealed = seal(&KEY, &hex(STATUS));
    assert_eq!(sealed.len(), 48, "three blocks");
    let mut reply = Reply::default();
    for (at, notice) in sealed.chunks(16).enumerate() {
        assert!(!reply.whole(), "not whole before notice {at}");
        reply.take(&open(&KEY, notice));
    }
    assert!(reply.whole(), "whole once the last notice came");
    let carried = reply.carried(Ask::Status).expect("a status reply");
    assert_eq!(
        status(carried),
        Ok(Status {
            bolt: Bolt::Locked,
            battery: Some(Battery::Medium),
            mode: Some(Mode::Normal),
            muted: Some(false),
        }),
        "locked, at medium, as usual, with its sound on"
    );
}

#[test]
fn a_notice_before_a_frame_opens_is_dropped() {
    let mut reply = Reply::default();
    reply.take(&[0x00; 16]);
    reply.take(&hex("7f0300a000ee0000"));
    assert_eq!(
        reply.carried(Ask::Login),
        Ok(&[][..]),
        "the login's yes, the noise gone"
    );
}

#[test]
fn a_reply_to_another_ask_a_bad_checksum_or_a_no_is_not_read() {
    let reply = |text: &str| {
        let mut reply = Reply::default();
        reply.take(&hex(text));
        reply
    };
    assert_eq!(
        reply("7f0300a000ee").carried(Ask::Status),
        Err(Unread::Other(0xa0)),
        "a login's reply isn't a status"
    );
    assert_eq!(
        reply("7f0300a000ef").carried(Ask::Login),
        Err(Unread::Garbled),
        "its checksum is off by one"
    );
    assert_eq!(crc(&[0xa0, 0x01]), 0xb0, "the no below is checked");
    assert_eq!(
        reply("7f0300a001b0").carried(Ask::Login),
        Err(Unread::Refused(1)),
        "the lock refused the code"
    );
    assert_eq!(
        reply("7f0300").carried(Ask::Login),
        Err(Unread::Short),
        "not come whole"
    );
}

#[test]
fn a_short_status_says_only_the_bolt() {
    assert_eq!(
        status(&[1, 0]),
        Ok(Status {
            bolt: Bolt::Unlocked,
            battery: None,
            mode: None,
            muted: None
        }),
        "some firmware stops after the door"
    );
    assert_eq!(status(&[]), Err(Unread::Short), "nothing to read");
}

#[test]
fn a_setting_or_a_log_read_carries_its_value_after_the_ask() {
    let code = code("123456");
    let frames = [
        (Ask::SetMuted, vec![1], "7f0300540112"),
        (
            Ask::SetAutoLock,
            auto_lock_set(Some(30)).to_vec(),
            "7f0500591e0001ab",
        ),
        (
            Ask::History,
            super::super::history::asking(10),
            "7f0c004fffffffffff000a000000b5",
        ),
    ];
    for (ask, carried, written) in frames {
        assert_eq!(
            frame_carrying(ask, &code, &carried),
            hex(written),
            "{ask:?} carries its value, with no code"
        );
    }
}

#[test]
fn an_auto_lock_set_is_its_seconds_from_the_bolt_or_all_nought() {
    assert_eq!(
        auto_lock_set(Some(300)),
        [0x2c, 0x01, 1],
        "five minutes, from the bolt"
    );
    assert_eq!(auto_lock_set(None), [0; 3], "it doesn't lock by itself");
    assert_eq!(auto_lock_set(Some(0)), [0; 3], "nought seconds is off");
}

#[test]
fn auto_lock_is_its_seconds_or_none() {
    assert_eq!(
        auto_lock(&[0, 0, 0, 0]),
        Ok(None),
        "it doesn't lock by itself"
    );
    assert_eq!(
        auto_lock(&[0x2c, 0x01, 0, 0]),
        Ok(Some(300)),
        "five minutes"
    );
    assert_eq!(
        auto_lock(&[0]),
        Err(Unread::Short),
        "one byte isn't seconds"
    );
}
