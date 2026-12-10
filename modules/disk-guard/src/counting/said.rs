//! What a count says: the notes its account carries beside the classes,
//! why the guard stands one down, and what it says of a night that
//! counted no disk. Each is words alone, so a case holds them without a
//! disk to count.

use std::collections::BTreeSet;
use std::path::Path;

/// Why the guard stands a count under way down: whether a writers' hold
/// stands (`held`), whether the count may go on by its hours and that
/// hold (`may`), and whether the machine is `powered`. The first that
/// holds is the one said, a hold before the hours before power, and a
/// nearly full disk is the one cause left when none of them does.
#[must_use]
pub fn stands_down_for(held: bool, may: bool, powered: bool) -> &'static str {
    match (held, may, powered) {
        (true, ..) => "a writers' hold",
        (_, false, _) => "the end of its hours",
        (.., false) => "low power",
        _ => "a nearly full disk",
    }
}

/// What the guard says of a count that counted no disk where one at
/// least could have been: each failed or had no root there. A root on a
/// disk mounted after the guard started leaves no other line, and the
/// night is otherwise lost without a word. Not said where every disk is
/// of another kind than a count reads: there is none to count there,
/// and a line each night would name a mend that mends nothing.
pub const NOTHING_COUNTED: &str = "disk-guard: no disk was counted for the account, each \
                                   having failed or had no root there: it is left until \
                                   tomorrow, and `sudo disk-guard account --count` or \
                                   starting the guard again counts now";

/// The account's note for a disk counted while it was read-only: no
/// commit can be asked of one, so what it had still to write as it
/// became so isn't in the count.
pub const READ_ONLY: &str = "the disk was read-only as it was counted, so it is counted as \
                             it last committed: what it had still to write isn't in this";

/// The account's note for each class in `unnamed`, a class's number
/// being where its name is in `names`: some of what it holds was
/// counted as no class's own, since a count names only so many places.
/// Each class is said once, in the order of its number.
#[must_use]
pub fn cut_short(names: &[String], unnamed: &[u32]) -> Vec<String> {
    let classes: BTreeSet<u32> = unnamed.iter().copied().collect();
    let note = |class: u32| {
        let name = names.get(class as usize).map_or("", String::as_str);
        format!(
            "some of what {name} holds is counted as the class with no name of its own: \
             a count names {} places over every class, and its classes together hold \
             more",
            crate::places::PLACES
        )
    };
    classes.into_iter().map(note).collect()
}

/// The account's note for `root`, which two classes declare, or which a
/// class declares and the kernel lists as a `swap` file: what it is
/// counted as, and what to declare instead.
#[must_use]
pub fn twice(root: &Path, swap: bool) -> String {
    let counted = if swap {
        "is a swap file, so it is counted as that and not as the class that declares it: \
         declare it in none"
    } else {
        "is the root of more than one class, so it is counted as the later of them by \
         name alone: declare it in one"
    };
    format!("{} {counted}", root.display())
}
