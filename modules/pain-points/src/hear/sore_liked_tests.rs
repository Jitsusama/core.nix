//! A swear naming the stuff he says he loves the look of is no hurt: the
//! cases for `at_nothing`'s spare of it, each word of its two lists said.

use super::kinds;

const AT: i64 = 1_800_000_000_000;

// His words of 12 December, closed as no hurt by the session they were
// sent to: said of a bar after a restart, the swear his ordinary word
// for a thing he likes.
#[test]
fn a_filler_for_what_he_loves_the_look_of_hurts_nothing() {
    let none: Vec<&str> = Vec::new();
    let his = "I also love how the mode and the needs me shit looks way more like vim now";
    assert_eq!(kinds(his, AT, &[]), none, "heard a hurt in: {his}");
    // Each word of the two lists, said, so one dropped fails here.
    for opening in ["i love how", "i also love how"] {
        for looks in ["looks", "look"] {
            for filler in ["shit", "crap"] {
                let said = format!("{opening} the tabs and {filler} {looks} now");
                assert_eq!(kinds(&said, AT, &[]), none, "heard a hurt in: {said}");
            }
        }
    }
    let later = "nice work. i love how the row and shit looks now";
    assert_eq!(
        kinds(later, AT, &[]),
        none,
        "liking that opens a later sentence was heard as a hurt"
    );
}

// The spare is the shape of those words and no wider: a swear that isn't
// the stuff looked at, a sentence that doesn't open with his liking, one
// that turns with a "but" or into another clause, or one that blames.
#[test]
fn a_swear_beside_liking_that_isn_t_its_shape_still_hurts() {
    for hurt in [
        "i love how this shit breaks every time",
        "i love how fucking slow it looks",
        "i love how the shitshow looks now",
        "i hate how the needs me shit looks",
        "the needs me shit looks way more like vim now",
        "i love how it was but the new shit looks worse",
        "i love how it was, the new shit looks worse",
        "i also love how you made the shit look",
        "i love how the shit looks broken",
        "i love the shit that looks way more like vim",
        "do i love how the shit looks",
    ] {
        assert!(
            kinds(hurt, AT, &[]).contains(&"swore"),
            "a swear outside the shape of his liking was spared: {hurt}"
        );
    }
}
