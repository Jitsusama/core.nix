//! The tests of what `mod.rs` holds itself; each file beside it keeps
//! its own.

use super::*;

#[test]
fn amounts_read_in_billionths_without_rounding() {
    assert_eq!(nanos("0.12"), Some(120_000_000));
    assert_eq!(nanos("2"), Some(2_000_000_000));
    assert_eq!(nanos(".5"), Some(500_000_000));
    assert_eq!(nanos("1.0000000001"), None, "finer than a billionth");
    assert_eq!(nanos("1.5000000000"), Some(1_500_000_000));
    assert_eq!(nanos("one"), None);
    assert_eq!(nanos("."), None);
    assert_eq!(dollars(1_500_000_000), "1.5");
    assert_eq!(dollars(2_000_000_000), "2");
}
