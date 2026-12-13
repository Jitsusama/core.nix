//! The cases of a head the script judged nothing of beside a line of
//! main's own: that the head is asked once more, what it is told
//! where that second ask judges, and the no it gets where it doesn't.

use super::tests::{KEEPS, LANDS, MAIN, MOVES, not, weighed};
use super::*;

#[test]
fn nothing_judged_of_the_head_beside_mains_own_line_is_asked_once_more_and_gets_no_yes() {
    let refuses = |sha: &str| not(&format!("merge-gate: counts.sh refuses {}", &sha[..NAMED]));
    let yes = Said::Yes(KEEPS.to_owned());
    let rose = not("merge-gate: a count rose");
    let lost = Said::Nothing("it ended 4".to_owned());
    // A head whose second ask judges is told what that ask said.
    let (told, asks) = weighed(&[&lost, &yes], &[&refuses(MAIN)], true);
    assert!(
        matches!(&told, Ok(Some(told)) if told.ends_with(KEEPS)),
        "a head the script says yes of at its second ask, beside main's own line, wasn't \
         told so: {told:?}"
    );
    assert_eq!(asks, (2, 1), "the head wasn't asked of exactly once more");
    let (told, asks) = weighed(&[&lost, &rose], &[&refuses(MAIN)], true);
    assert!(
        told.as_ref().is_err_and(|no| no.judged
            && no.why.contains("saying «merge-gate: a count rose»")
            && no
                .why
                .contains("where of main itself it ends 1 on another line")),
        "a rise at the head's second ask, beside another line of main's, wasn't refused \
         as judged: {told:?}"
    );
    assert_eq!(
        asks,
        (2, 1),
        "a head that rose wasn't asked of exactly twice"
    );
    let (told, asks) = weighed(&[&lost, &refuses(LANDS)], &[&refuses(MAIN)], true);
    assert!(
        matches!(&told, Ok(Some(told)) if told.contains("so that is main's own")),
        "a head that ends on main's own line at its second ask was held for it: {told:?}"
    );
    assert_eq!(
        asks,
        (2, 1),
        "a head on main's own line wasn't asked of exactly twice"
    );
    // A head that can end the script with nothing judged gets no yes
    // by it while main is red by its own counts.
    let (told, asks) = weighed(&[&lost], &[&refuses(MAIN)], true);
    assert_eq!(
        told,
        Err(No {
            why: format!(
                "{MOVES} judged nothing of what 19d3faf73563 lands as (it ended 4), twice, \
                 where it ended 1 of main itself, saying «merge-gate: counts.sh refuses \
                 414af48a954e»: nothing is judged of the head, and main's own line is no \
                 yes of it, so ask once more, from another machine or once main is mended"
            ),
            judged: false,
        }),
        "a head the script twice judged nothing of, beside main's own line, was let by \
         unjudged or refused as judged"
    );
    assert_eq!(asks, (2, 1), "the head wasn't asked of exactly twice");
}
