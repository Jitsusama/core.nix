//! One more wanted in the band the half rule opens: more taken than
//! half of what is left with the overhead set aside, though as many
//! cores are free as are set aside.

use super::{THOSE, Verdict, packing, three_packing};

/// Three machines of ninety-six cores with one's worth set aside
/// may fill ninety-six: a hundred and fifty taken leave more free
/// than are set aside, and are still more than may be filled.
#[test]
fn one_more_says_how_much_is_taken_past_the_half_that_may_be_filled() {
    let mut more = three_packing();
    more.verdict = Some(Verdict::OneMore);
    more.cores_taken = Some(150.0);
    let shown = packing(more.clone());
    let said = format!(
        "pack: this minute {THOSE} want one more, since 150 of their 288 cores are taken, \
         more than 96, half of those left with 96 set aside"
    );
    assert!(shown.trim_end().ends_with(&said), "{shown}");
    more.cores_taken = Some(96.0);
    let shown = packing(more);
    let plain = format!(
        "pack: this minute {THOSE} want one more; \
         96 of their 288 cores are taken, with 96 kept free"
    );
    assert!(
        shown.trim_end().ends_with(&plain),
        "as many as may be filled aren't more:\n{shown}"
    );
}
