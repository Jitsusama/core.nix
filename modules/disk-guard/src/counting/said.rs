//! What a count says: the notes its account carries beside the classes,
//! why the guard stands one down, and what it says of a night that
//! counted no disk. Each is words alone, so a case holds them without a
//! disk to count.

use std::collections::BTreeSet;
use std::path::Path;

/// Why the guard stands a count under way down: whether a writers' hold
/// stands (`held`), whether the count may go on by its hours and that
/// hold (`may`), and whether the machine is `powered`. The first that
/// holds is the one said, a hold before the hours before power, which
/// is none to spare off the charger or while it's saved, and a
/// nearly full disk is the one cause left when none of them does.
#[must_use]
pub fn stands_down_for(held: bool, may: bool, powered: bool) -> &'static str {
    match (held, may, powered) {
        (true, ..) => "a writers' hold",
        (_, false, _) => "the end of its hours",
        (.., false) => "no power to spare",
        _ => "a nearly full disk",
    }
}

/// What the guard says of a count that counted no disk where one at
/// least could have been: each failed or had no root there. A root on a
/// disk mounted after the guard started leaves no other line, and the
/// night is otherwise lost without a word. Not said where every root is
/// on a disk and each disk is of another kind than a count reads: there
/// is none to count there, and a line each night would name a mend that
/// mends nothing. It is said once for the night, so it names no disk:
/// the path it asks for is one on the disk meant, which the line of a
/// count that failed names before it.
pub const NOTHING_COUNTED: &str = "disk-guard: no disk was counted for the account, each \
                                   having failed or had no root there: it is left until \
                                   tomorrow, and `sudo disk-guard account --count PATH`, \
                                   with a path on the disk meant, or starting the guard \
                                   again counts now";

/// What a count answers that the night's count goes by, as the
/// payload of its error: a kind of its own each, since the kind of
/// error one comes as is also what any call beneath a real count gives,
/// as where the kernel doesn't offer it or a filter refuses it as
/// unimplemented, and such a failure is a count that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The path is on a disk the count asked reads nothing of: to a
    /// count of a disk's trees any kind but Btrfs, and to the count of
    /// either kind (`super::of_any_kind`) a Btrfs disk whose trees are
    /// out of reach.
    AnotherKind,
    /// The path is none to count a disk through, whatever its disk is:
    /// a link or reached through one, in a folder on another disk,
    /// neither a file nor a folder, or not there. Another root on its
    /// disk counts it.
    NoRoot,
    /// Another count of the disk is under way, and holds it.
    UnderWay,
}

/// An answer and the words it is said in.
#[derive(Debug)]
struct Answered(Answer, String);

impl std::fmt::Display for Answered {
    fn fmt(&self, said: &mut std::fmt::Formatter) -> std::fmt::Result {
        said.write_str(&self.1)
    }
}

impl std::error::Error for Answered {}

/// The error a count ends with for `answer`, of the `kind` its caller
/// by hand goes by, in the words `said`.
#[must_use]
pub fn answered(answer: Answer, kind: std::io::ErrorKind, said: String) -> std::io::Error {
    std::io::Error::new(kind, Answered(answer, said))
}

/// What `error` is of a count's answers, where it is one.
#[must_use]
pub fn answer(error: &std::io::Error) -> Option<Answer> {
    let within = error.get_ref()?.downcast_ref::<Answered>()?;
    Some(within.0)
}

/// The error a count ends with for `path`, on a disk of another kind.
#[must_use]
pub fn another_kind(path: &std::path::Path) -> std::io::Error {
    let said = format!(
        "{} isn't on a Btrfs disk, the one kind counted",
        path.display()
    );
    answered(Answer::AnotherKind, std::io::ErrorKind::Unsupported, said)
}

/// The error a count of either kind ends with for a Btrfs disk whose
/// trees can't be reached, as with no sysfs to read: one it reads
/// nothing of, since a walk in the trees' place would count what its
/// subvolumes share once in each class.
#[must_use]
pub fn unreached() -> std::io::Error {
    let said = "its Btrfs trees can't be reached from here, and a walk in their place would \
                count what its subvolumes share in each class";
    answered(
        Answer::AnotherKind,
        std::io::ErrorKind::Unsupported,
        said.to_owned(),
    )
}

/// Whether `error` is a count's answer of a disk of another kind.
#[must_use]
pub fn is_another_kind(error: &std::io::Error) -> bool {
    answer(error) == Some(Answer::AnotherKind)
}

/// The error a count ends with for a path that is none to count a disk
/// through, in the words `said`.
#[must_use]
pub fn no_root(said: String) -> std::io::Error {
    answered(Answer::NoRoot, std::io::ErrorKind::InvalidInput, said)
}

/// The error a count ends with for `path`, a link or reached through
/// one.
#[must_use]
pub fn linked(path: &Path) -> std::io::Error {
    no_root(format!(
        "{} is reached through a link, so no disk is counted through it: name the path \
         the link leads to",
        path.display()
    ))
}

/// The error a count ends with for `path`, a pipe, a socket or a
/// device: none of them a disk is counted through.
#[must_use]
pub fn neither(path: &Path) -> std::io::Error {
    no_root(format!("{} is neither a file nor a folder", path.display()))
}

/// The error a count ends with for `path`, a file whose folder is on
/// another disk than its own.
#[must_use]
pub fn apart(path: &Path) -> std::io::Error {
    no_root(format!(
        "{} lies in a folder on another disk, so no disk is counted through it: declare \
         a path on its own disk",
        path.display()
    ))
}

/// What a count ends with where taking hold of `path` failed with
/// `error`: one that isn't there is none to count a disk through, as
/// a root removed between a night's look and its count is, and stays
/// of the kind a count by hand says it by. Any other failure is the
/// count's own.
#[must_use]
pub fn unfound(path: &Path, error: std::io::Error) -> std::io::Error {
    if error.kind() != std::io::ErrorKind::NotFound {
        return error;
    }
    let said = format!(
        "{} isn't there, so no disk is counted through it: {error}",
        path.display()
    );
    answered(Answer::NoRoot, std::io::ErrorKind::NotFound, said)
}

/// The error a count ends with where another count holds its disk.
#[must_use]
pub fn under_way() -> std::io::Error {
    let said = "a count of this disk is already under way".to_owned();
    answered(Answer::UnderWay, std::io::ErrorKind::WouldBlock, said)
}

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

/// The account's note for `root`, which a class declares and which is
/// reached through a link, so that nothing is counted as it.
#[must_use]
pub fn root_linked(root: &Path) -> String {
    format!(
        "{} is reached through a link, so nothing is counted as it: declare the path the \
         link leads to",
        root.display()
    )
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
