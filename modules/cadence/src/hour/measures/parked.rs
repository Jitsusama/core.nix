//! Whether the asks list parked an ask on a ruling, such as one set aside
//! until load is spread. Its keeper marked one with `parked`, the ruling's
//! message id, and an ask so marked owes no date while the ruling stands.
//! The hour counts none of the list now; the day's Asked For axis still
//! reads a parked ask as missing no date (axes/asks.rs).

use serde_json::Value;

/// The ruling `ask` is parked on, or none when it isn't parked: a
/// `parked` that is blank, or not words, parks nothing.
#[must_use]
pub fn ruling(ask: &Value) -> Option<&str> {
    ask["parked"]
        .as_str()
        .map(str::trim)
        .filter(|r| !r.is_empty())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn only_words_in_its_field_park_an_ask_and_they_are_read_trimmed() {
        assert_eq!(
            ruling(&json!({"parked": " b95ea57b "})),
            Some("b95ea57b"),
            "a ruling wasn't read trimmed"
        );
        for none in [json!({"parked": " "}), json!({"parked": 5}), json!({})] {
            assert_eq!(ruling(&none), None, "{none} parked an ask on nothing");
        }
    }
}
