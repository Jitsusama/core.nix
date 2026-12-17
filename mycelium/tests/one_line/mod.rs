//! What a command asked for JSON printed, read as the one line it is:
//! a test that reads a second line, or none, is told what was printed.

use serde_json::Value;

/// The one line of JSON `printed` is.
pub fn line(printed: &str) -> Value {
    assert_eq!(printed.lines().count(), 1, "one line is printed: {printed}");
    serde_json::from_str(printed).expect("a line of JSON")
}
