use super::*;

fn bytes(hex: &str) -> [u8; 16] {
    let mut bytes = [0u8; 16];
    for (at, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[at * 2..at * 2 + 2], 16).expect("the case's hex is hex");
    }
    bytes
}

/// Two halves whose points and key a second implementation of secp128r1
/// worked out, each number little-endian as it goes over the air.
const FIRST: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f0";
const FIRST_X: &str = "f96df70217ed4cff50f760bf29838366";
const FIRST_Y: &str = "cf0c626d7a4ed152233d162839dda6d4";
const SECOND: &str = "01122334455667788990011223344556";
const SECOND_X: &str = "14da2fb84ac065fc52bb89a96e76eb99";
const SECOND_Y: &str = "3cd93ab85d28624a1dffb1e1df097077";
const AGREED: &str = "a4fca929f0df2d9d236cb39be1ab4dbe";

#[test]
fn a_secret_sends_its_point_on_the_curve() {
    let half = Half::of(number(FIRST));
    assert_eq!(
        half.public,
        (bytes(FIRST_X), bytes(FIRST_Y)),
        "the first's point"
    );
    let half = Half::of(number(SECOND));
    assert_eq!(
        half.public,
        (bytes(SECOND_X), bytes(SECOND_Y)),
        "the second's point"
    );
}

#[test]
fn both_halves_agree_the_same_key() {
    let first = Half::of(number(FIRST));
    let second = Half::of(number(SECOND));
    assert_eq!(
        first.agree(&bytes(SECOND_X), &bytes(SECOND_Y)),
        Some(bytes(AGREED)),
        "the first, from the second's point"
    );
    assert_eq!(
        second.agree(&bytes(FIRST_X), &bytes(FIRST_Y)),
        Some(bytes(AGREED)),
        "the second, from the first's point"
    );
}

#[test]
fn a_point_off_the_curve_is_refused() {
    let half = Half::of(number(FIRST));
    let mut y = bytes(SECOND_Y);
    y[0] ^= 1;
    assert_eq!(
        half.agree(&bytes(SECOND_X), &y),
        None,
        "one bit of y changed"
    );
}

#[test]
fn a_drawn_secret_agrees_with_a_known_one() {
    let random = SystemRandom::new();
    let drawn = Half::drawn(&random).expect("the system's randomness reads");
    let known = Half::of(number(SECOND));
    let (x, y) = drawn.public;
    assert_eq!(
        drawn.agree(&bytes(SECOND_X), &bytes(SECOND_Y)),
        known.agree(&x, &y),
        "the same key from each side"
    );
}
