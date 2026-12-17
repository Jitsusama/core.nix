//! Which give-ups the reviver the sorter runs says into the machine's
//! count of its pains, and at which look: late, once, and no oftener
//! than a minute apart, under the one name and words the count has for
//! the kernel's give-up.

use super::watch::{APART, LATE, Telling, looked, said_by};
use super::*;
use crate::pain::Pain;
use crate::tests::own_dir;
use std::ffi::OsStr;

/// The laptop's zones with its node given up, 285 MiB short.
fn gave_up() -> String {
    laptop(23_044, 1)
}

/// The same with the node balanced again.
fn balanced() -> String {
    laptop(461_199, 0)
}

/// A reviver's looks at a zoneinfo of the case's own, from a moment it
/// began at.
struct Looks {
    folder: PathBuf,
    reviver: Reviver,
    telling: Telling,
    began: Instant,
}

impl Looks {
    fn new(name: &str) -> Looks {
        let folder = folder(name);
        Looks {
            reviver: reviver(folder.as_path()),
            folder,
            telling: Telling::default(),
            began: Instant::now(),
        }
    }

    /// One look at `zoneinfo`, so many `seconds` after the first:
    /// whether a give-up is to be said at it, and the lines it said.
    fn at(&mut self, seconds: u64, zoneinfo: &str) -> (bool, String) {
        let file = self.folder.join("zoneinfo");
        fs::write(&file, zoneinfo).unwrap();
        let mut journal = Vec::new();
        let due = looked(
            &mut self.reviver,
            &mut self.telling,
            &file,
            self.began + Duration::from_secs(seconds),
            &mut journal,
        );
        (due, String::from_utf8(journal).unwrap())
    }
}

#[test]
fn a_give_up_is_said_at_the_look_it_is_over_at_and_at_none_before() {
    let mut looks = Looks::new("told-over");
    let (due, line) = looks.at(0, &gave_up());
    assert!(
        line.starts_with("kswapd gave up reclaiming, 285 MiB short"),
        "the look a give-up begins at says its first line: {line}"
    );
    assert!(
        !due,
        "a give-up is not said at the look it begins at, when memory is shortest"
    );
    let (due, line) = looks.at(1, &gave_up());
    assert!(
        line.starts_with("kswapd gave up reclaiming and stayed so 1 s after"),
        "the look after says it stayed so: {line}"
    );
    assert!(!due, "a line that says it stayed so is no give-up to say");
    let (due, line) = looks.at(2, &balanced());
    assert!(
        line.starts_with("kswapd came back 2 s after giving up"),
        "the look it is over at says it came back: {line}"
    );
    assert!(due, "the give-up is said at the look it is over at");
    assert_eq!(
        looks.at(3, &balanced()),
        (false, String::new()),
        "and is said once: the look after has none to say"
    );
}

#[test]
fn a_give_up_that_stands_is_said_once_a_minute_after_its_first_look() {
    let mut looks = Looks::new("told-stands");
    for seconds in 0..LATE.as_secs() {
        assert!(
            !looks.at(seconds, &gave_up()).0,
            "a give-up standing {seconds} s is not yet said"
        );
    }
    assert!(
        looks.at(LATE.as_secs(), &gave_up()).0,
        "a give-up still standing a minute after its first look is said then"
    );
    for seconds in [61, 120, 121, 3_600] {
        assert!(
            !looks.at(seconds, &gave_up()).0,
            "a give-up once said is not said again while it stands, at {seconds} s"
        );
    }
    assert!(
        !looks.at(3_601, &balanced()).0,
        "nor at the look it is over at, having been said"
    );
}

#[test]
fn a_give_up_begun_within_a_minute_of_the_last_said_is_left_unsaid() {
    let mut looks = Looks::new("told-apart");
    assert!(!looks.at(0, &gave_up()).0, "the first begins");
    assert!(
        looks.at(1, &balanced()).0,
        "and is said as it is over, at 1 s"
    );
    let (due, line) = looks.at(5, &gave_up());
    assert!(
        line.starts_with("kswapd gave up reclaiming again 4 s after it came back"),
        "one begun 4 s on says it gave up again: {line}"
    );
    assert!(!due, "which is not said as it begins");
    assert!(
        !looks.at(6, &balanced()).0,
        "nor as it is over, begun within a minute of the last said"
    );
    // Begun a second short of a minute after the last was said, and
    // standing for over a minute: still left unsaid, whole.
    let short = 1 + APART.as_secs() - 1;
    for seconds in [short, short + LATE.as_secs(), short + LATE.as_secs() + 1] {
        assert!(
            !looks.at(seconds, &gave_up()).0,
            "one begun {short} s in is left unsaid however long it stands, at {seconds} s"
        );
    }
    assert!(
        !looks.at(200, &balanced()).0,
        "and when it is over, at 200 s"
    );
    assert!(
        !looks.at(201, &gave_up()).0,
        "one begun 200 s after the last said begins unsaid, as every one does"
    );
    assert!(
        looks.at(202, &balanced()).0,
        "and is said as it is over, the last said being over a minute before"
    );
}

#[test]
fn a_look_that_cant_read_the_zones_has_nothing_to_say() {
    let folder = folder("told-unread");
    let mut reviver = reviver(folder.as_path());
    let mut telling = Telling::default();
    let mut journal = Vec::new();
    let due = looked(
        &mut reviver,
        &mut telling,
        &folder.join("no-zoneinfo"),
        Instant::now(),
        &mut journal,
    );
    assert!(!due, "zones that can't be read are no give-up");
    assert!(
        journal.is_empty(),
        "and say no line: {}",
        String::from_utf8_lossy(&journal)
    );
}

#[test]
fn the_kernels_give_up_is_said_under_the_one_name_and_words_the_count_has_for_it() {
    let own = own_dir("told-words");
    let script = own.0.join("own-pain.ts");
    fs::write(&script, "").unwrap();
    let pain = Pain::by(vec![(script, PathBuf::from("/a/node"))]);
    let command = said_by(&pain).expect("a pain with a script has a command for the give-up");
    // The count knows a pain by its name and first six words, so another
    // word here would be counted as another pain, beside what any other
    // program that reads the kernel's flag says of the same event.
    assert_eq!(
        command.get_args().skip(2).collect::<Vec<_>>(),
        [
            OsStr::new("met"),
            OsStr::new("failed"),
            OsStr::new("kernel-reclaim"),
            OsStr::new("The kernel's reclaim gave up"),
        ],
        "the give-up is the kernel's, said in the count's fixed words for it"
    );
    assert!(
        said_by(&Pain::by(Vec::new())).is_none(),
        "a sorter given no script has no command for it"
    );
}
