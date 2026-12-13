//! What the node's log says of a hold's starting line going: why it
//! went, how long it stood, and the start of what took it away.

use std::time::Duration;

/// The most bytes of what took a starting line away that the log
/// quotes: a sentence, as a program that ends at once says why in
/// one, and 48 cut that one mid-word.
const SHOWN_LOGGED: usize = 200;

/// What the node's log says of `id`'s starting line going after it
/// `stood`, as `why`, quoting the start of what was `shown` with its
/// escapes, since a program wrote it, or saying it quotes none where
/// nothing is, as once keys were typed. A quote cut at its bound says
/// so after it, with how many bytes came, counted as the bound is,
/// before any is escaped. The id is escaped too, as `holder --id`
/// takes any words.
pub(super) fn starting_line_went(
    id: &str,
    stood: Duration,
    why: &str,
    shown: Option<&[u8]>,
) -> String {
    let id = id.as_bytes().escape_ascii();
    match shown {
        Some(shown) => {
            let quoted = &shown[..shown.len().min(SHOWN_LOGGED)];
            let cut = match shown.len() {
                came if came > SHOWN_LOGGED => {
                    format!(", cut at {SHOWN_LOGGED} of the {came} bytes that came")
                }
                _ => String::new(),
            };
            format!(
                "mycelium: {id}'s starting line went after {stood:?}, as {why}: \"{}\"{cut}",
                quoted.escape_ascii()
            )
        }
        None => format!(
            "mycelium: {id}'s starting line went after {stood:?}, as {why}, \
             unquoted as keys were typed"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_log_says_why_the_starting_line_went_quoting_the_start_of_what_came() {
        // A quote, a backslash and a right-to-left override, each of which
        // could end or turn the log's own quote, and controls.
        let drawn = [
            b"\x1b]0;\"\\\xe2\x80\xae\x07\n".as_slice(),
            &[b'x'; SHOWN_LOGGED],
        ]
        .concat();
        let stood = Duration::from_millis(5);
        let said = starting_line_went("HELD", stood, "its program drew", Some(&drawn));
        assert_eq!(
            starting_line_went("HELD", stood, "its program drew", None),
            "mycelium: HELD's starting line went after 5ms, as its program drew, \
             unquoted as keys were typed",
            "one quoting nothing says why, never as though nothing came"
        );
        assert_eq!(
            said,
            format!(
                "mycelium: HELD's starting line went after 5ms, as its program drew: \
                 \"\\x1b]0;\\\"\\\\\\xe2\\x80\\xae\\x07\\n{}\", cut at {SHOWN_LOGGED} of the {} \
                 bytes that came",
                "x".repeat(SHOWN_LOGGED - 11),
                drawn.len()
            ),
            "escaped, so nothing a program writes ends the quote or reaches whoever reads the \
             log, and cut to its bound, which it says in the bytes that came"
        );
        let split = [[b'y'; SHOWN_LOGGED - 1].as_slice(), "\u{e9}".as_bytes()].concat();
        assert!(
            starting_line_went("HELD", stood, "its program drew", Some(&split)).ends_with(
                &format!(
                    "{}\\xc3\", cut at 200 of the 201 bytes that came",
                    "y".repeat(199)
                )
            ),
            "cut by bytes before it's escaped, so a character the cut splits is half escaped \
             on the one line, and a sentence of 200 bytes is quoted whole"
        );
        assert!(
            starting_line_went("HELD", stood, "its program drew", Some(&[0x07; 60]))
                .ends_with(&format!(": \"{}\"", "\\x07".repeat(60))),
            "all controls and under its bound, it's quoted whole, each escaped, and says no cut"
        );
        assert!(
            starting_line_went("H\x1b\n", stood, "its program drew", None)
                .starts_with("mycelium: H\\x1b\\n's starting line went"),
            "an id given with controls is escaped too"
        );
    }
}
