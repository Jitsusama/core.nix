//! The line a cell's own program would draw under it, as that program
//! says it in its presence: `footer`, an object whose `drawn` says
//! whether the program draws the line itself, and whose `left` and
//! `right` are the line's parts in the order they're laid out, each
//! its `text` and its `rank`, and its `tone` where it wants him:
//! `warning`, a look when he can, or `alert`, one now. The portal
//! says them on its own line
//! only while the program draws none, which that program does once
//! every window on it has said it will (Joel, 2026-12-12, of what
//! reads unlike his editor: "i have a lot of details as part of pi
//! and not part of the vi interface still"): two lines, one over
//! the other, became the one his editor has.
//!
//! The shape is the program's word and is held to whole. No `footer`
//! is a program too old to say one, and one that fails the shape is
//! dropped rather than drawn in part, since half a line would read
//! as all of it. A key the shape doesn't name is passed over here,
//! though none reaches it yet: the node says a footer in a cell's
//! record only in this exact shape (mycelium/src/networks/window.rs),
//! so one with a key more is not said at all until the node learns it.
//! A `tone` that is neither of its two is passed over the same way,
//! and its part drawn as one that says none: a line that lost a
//! colour says more than no line.

use serde_json::Value;

use super::{Part, Pi, Tone};

/// The most parts a side holds, by that program's word.
const MOST: usize = 12;

/// What a cell's own program says of its line, kept as parts only
/// while the portal is the one to draw them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Footer {
    left: Vec<Part>,
    right: Vec<Part>,
}

impl Footer {
    /// What `said` holds, the `footer` of a cell's presence where it
    /// has one: nothing where it has none, where the program draws
    /// its own line, and where the shape isn't the one agreed.
    #[must_use]
    pub fn of(said: Option<&Value>) -> Self {
        said.and_then(read).unwrap_or_default()
    }

    /// The parts as the line draws them.
    #[must_use]
    pub fn pi(&self) -> Pi<'_> {
        Pi {
            left: &self.left,
            right: &self.right,
        }
    }
}

fn read(said: &Value) -> Option<Footer> {
    let drawn = said.get("drawn")?.as_bool()?;
    let footer = Footer {
        left: parts(said.get("left")?)?,
        right: parts(said.get("right")?)?,
    };
    (!drawn).then_some(footer)
}

fn parts(said: &Value) -> Option<Vec<Part>> {
    let said = said.as_array().filter(|said| said.len() <= MOST)?;
    said.iter().map(part).collect()
}

fn part(said: &Value) -> Option<Part> {
    let rank = said.get("rank")?.as_u64()?;
    Some(Part {
        words: said.get("text")?.as_str()?.to_owned(),
        rank: u8::try_from(rank).ok()?,
        tone: match said.get("tone").and_then(Value::as_str) {
            Some("warning") => Tone::Warning,
            Some("alert") => Tone::Alert,
            _ => Tone::Quiet,
        },
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::line::tests::{part, toned};

    fn said() -> Value {
        json!({
            "drawn": false,
            "left": [{"text": "~/src/core", "rank": 9}, {"text": "opus high", "rank": 255}],
            "right": [{"text": "23%", "rank": 0}],
        })
    }

    /// `said` with the value at `pointer` made `value`.
    fn with(pointer: &str, value: Value) -> Value {
        let mut said = said();
        *said.pointer_mut(pointer).expect("the shape has it") = value;
        said
    }

    #[test]
    fn a_footer_the_program_doesn_t_draw_is_its_parts_in_their_order() {
        let footer = Footer::of(Some(&said()));
        let pi = footer.pi();
        assert_eq!(
            pi.left,
            [part("~/src/core", 9), part("opus high", 255)],
            "the left's parts, as they were said"
        );
        assert_eq!(pi.right, [part("23%", 0)], "the right's parts");
    }

    #[test]
    fn a_part_says_its_tone_and_any_other_is_read_as_none() {
        let mut wants = said();
        wants["left"][1]["tone"] = json!("warning");
        wants["right"][0]["tone"] = json!("alert");
        let footer = Footer::of(Some(&wants));
        let pi = footer.pi();
        assert_eq!(
            pi.left,
            [
                part("~/src/core", 9),
                toned("opus high", 255, Tone::Warning)
            ],
            "a part that warns, after one that says no tone"
        );
        assert_eq!(pi.right, [toned("23%", 0, Tone::Alert)], "one that alerts");
        for other in [json!("urgent"), json!("Alert"), json!(2), json!(null)] {
            let mut odd = said();
            odd["right"][0]["tone"] = other;
            assert_eq!(
                Footer::of(Some(&odd)),
                Footer::of(Some(&said())),
                "a tone that is neither of the two cost the line more than its colour: {odd}"
            );
        }
    }

    #[test]
    fn a_footer_the_program_draws_itself_and_none_at_all_say_nothing() {
        let drawn = with("/drawn", json!(true));
        assert_eq!(
            Footer::of(Some(&drawn)),
            Footer::default(),
            "a line the program draws is said here too"
        );
        assert_eq!(
            Footer::of(None),
            Footer::default(),
            "a program too old to say its line had one said for it"
        );
    }

    #[test]
    fn a_key_the_shape_doesn_t_name_is_passed_over() {
        let mut more = said();
        more["later"] = json!(1);
        more["left"][0]["ink"] = json!("accent");
        assert_eq!(
            Footer::of(Some(&more)),
            Footer::of(Some(&said())),
            "a key said beside the shape's own changed what was read"
        );
    }

    #[test]
    fn a_side_holds_as_many_as_a_dozen_parts() {
        let dozen = vec![json!({"text": "x", "rank": 1}); 12];
        let full = Footer::of(Some(&with("/right", json!(dozen))));
        assert_eq!(full.pi().right.len(), 12, "a dozen parts aren't read");
        let mut over = dozen;
        over.push(json!({"text": "x", "rank": 1}));
        assert_eq!(
            Footer::of(Some(&with("/right", json!(over)))),
            Footer::default(),
            "a side of more parts than the shape holds was drawn"
        );
    }

    #[test]
    fn a_footer_that_fails_the_shape_is_dropped_whole() {
        let mut textless = said();
        let first = textless["left"][0].as_object_mut().expect("a part");
        first.remove("text");
        let mut sideless = said();
        sideless.as_object_mut().expect("the shape").remove("right");
        for (what, failed) in [
            ("a part with no text", textless),
            ("a footer with no right", sideless),
            ("text that's no words", with("/left/0/text", json!(7))),
            ("a rank past 255", with("/left/1/rank", json!(256))),
            ("a rank under nothing", with("/right/0/rank", json!(-1))),
            (
                "a rank that's no whole number",
                with("/right/0/rank", json!(1.5)),
            ),
            ("a rank in words", with("/right/0/rank", json!("1"))),
            ("a part that's no object", with("/right/0", json!("23%"))),
            ("a side that's no list", with("/left", json!({}))),
            (
                "a drawn that's no yes or no",
                with("/drawn", json!("false")),
            ),
            ("a footer that's no object", json!([])),
        ] {
            assert_eq!(
                Footer::of(Some(&failed)),
                Footer::default(),
                "{what} was drawn in part"
            );
        }
    }
}
