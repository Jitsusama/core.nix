//! A pull request someone holds is refused by its number, with why,
//! until the hour its hold names.
//!
//! Until 16 December the only word that a pull request wasn't to be
//! taken was a file beside the scripts of whoever merged by hand, read
//! by those scripts alone. `ready` knew nothing of it: that day it said
//! yes to #13205 after its writer took the change back, and to #13130
//! after the owner of the folder it moved struck it, and a writer who
//! merges at `ready`'s yes on another machine was bound by neither word.
//!
//! So a hold is a line `ready` reads, `PULL UNTIL WHY`: the pull
//! request's number, the hour the hold is void from, written as
//! `2026-12-17T03Z`, and why it stands. It is read from two places.
//! One is `tools/merge-net/held-pulls.txt` as origin's main has it,
//! never the head's own copy, so a head can't lift its own hold and
//! every machine that asks reads the same holds. The other is the file
//! `MERGE_NET_HOLDS` names, where it is set: a hold through main waits
//! on main's gate, and one said by a writer or a desk has to bind
//! within the minute on the machine that merges.
//!
//! A hold names a pull request and no commit, so a new head pushed to
//! a held pull request is held as the old one was. Every hold has its
//! hour: a line with none doesn't read, here and in the test that holds
//! main's list as this tree has it, so no hold outlives the reason
//! someone remembered to take it off for.
//!
//! While no hold stands nothing is asked of GitHub. While one does,
//! GitHub is asked which pull request the head is of, and where it
//! can't say, the head is refused as unlearnt and told to ask again:
//! a hold is rare, and letting a held head by because GitHub was
//! silent is the one way this could be wrong. What that gives up is
//! every ask on a machine that can't reach GitHub while a hold stands
//! anywhere. A list that doesn't read refuses the same way, as does a
//! file `MERGE_NET_HOLDS` names that isn't there: the variable says
//! holds are kept there, so an empty file says none stands and a
//! missing one says nothing.

use std::fs;
use std::path::{Path, PathBuf};

use crate::state::short;

/// The list of holds every machine reads, as origin's main has it.
const LIST: &str = "tools/merge-net/held-pulls.txt";

/// The variable that names this machine's own list of holds.
const BESIDE: &str = "MERGE_NET_HOLDS";

/// One hold: the pull request's number, the second it is void from,
/// that hour as its line writes it, why it stands, and the list that
/// holds the line, as a refusal names it.
#[derive(Debug, PartialEq, Eq)]
struct Hold {
    pull: u64,
    until: u64,
    hour: String,
    why: String,
    list: String,
}

/// What `commit` is refused with where a hold that still stands names
/// its pull request, and nothing where none does: `Err` where a list
/// didn't read or GitHub couldn't name the pull request of a head while
/// a hold stood, which judges nothing of the head.
pub fn told(commit: &str, main: &str) -> Result<Option<String>, String> {
    let beside = std::env::var_os(BESIDE)
        .filter(|named| !named.is_empty())
        .map(PathBuf::from);
    let holds = read(Path::new("."), main, beside.as_deref())?;
    refused(&holds, crate::state::now(), commit, || {
        // A tree on no branch, as a gate's often is, is asked by its commit.
        let branch =
            crate::git(&["symbolic-ref", "--quiet", "--short", "HEAD"]).unwrap_or_default();
        crate::pulls::numbered(&branch, commit).map(|pull| pull.map(|(_, number)| number))
    })
}

/// Every hold of origin's `main`'s list in the repository at `repo`,
/// and of the file `beside` where one is named. A main with no list
/// holds nothing: it is a main from before the list came.
fn read(repo: &Path, main: &str, beside: Option<&Path>) -> Result<Vec<Hold>, String> {
    let unread = |list: &str, why: String| format!("{list} couldn't be read ({why}): ask again");
    let mains = format!("{LIST} on origin's main");
    let named = crate::git_at(repo, &["ls-tree", "--name-only", main, "--", LIST])
        .map_err(|why| unread(&mains, why))?;
    let mut holds = if named.is_empty() {
        Vec::new()
    } else {
        let text = crate::git_at(repo, &["cat-file", "blob", &format!("{main}:{LIST}")])
            .map_err(|why| unread(&mains, why))?;
        listed(&text, &mains)?
    };
    if let Some(file) = beside {
        let list = format!("the file {BESIDE} names, {}", file.display());
        let text = fs::read_to_string(file).map_err(|why| unread(&list, why.to_string()))?;
        holds.extend(listed(&text, &list)?);
    }
    Ok(holds)
}

/// The holds `text` lists, a line each, as the holds of `list`. Blank
/// lines and those that open with `#` are passed over; `Err` names the
/// first line that isn't a hold.
fn listed(text: &str, list: &str) -> Result<Vec<Hold>, String> {
    text.lines()
        .map(str::trim)
        .enumerate()
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .map(|(at, line)| {
            hold(line, list).map_err(|why| {
                format!(
                    "line {} of {list} ({line}) {why}, so no hold of the list is read: \
                     write it as `13130 2026-12-23T21Z why it is held`",
                    at + 1
                )
            })
        })
        .collect()
}

/// The hold `line` writes, or what it lacks.
fn hold(line: &str, list: &str) -> Result<Hold, &'static str> {
    let (pull, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let rest = rest.trim_start();
    let (hour, why) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let why = why.trim();
    let Some(pull) = number(pull) else {
        return Err("opens with no pull request's number");
    };
    let Some(until) = opens(hour) else {
        return Err("names no hour its hold is void from, and a hold with no end isn't one");
    };
    if why.is_empty() {
        return Err("says no why");
    }
    Ok(Hold {
        pull,
        until,
        hour: hour.to_owned(),
        why: why.to_owned(),
        list: list.to_owned(),
    })
}

/// The number `digits` write, where they are digits alone and at
/// least one: no sign, which a number read by `parse` may open with.
fn number(digits: &str) -> Option<u64> {
    if digits.is_empty() {
        return None;
    }
    digits.bytes().try_fold(0_u64, |so_far, digit| {
        let digit = digit.is_ascii_digit().then(|| u64::from(digit - b'0'))?;
        so_far.checked_mul(10)?.checked_add(digit)
    })
}

/// The second the hour `word` opens, written as `2026-12-17T03Z`: an
/// hour of a day the calendar has, in UTC. Nothing else is an hour
/// here, so a line's second word can't be read as one by chance.
fn opens(word: &str) -> Option<u64> {
    let (date, hour) = word.strip_suffix('Z')?.split_once('T')?;
    let mut parts = date.split('-');
    let written = [parts.next()?, parts.next()?, parts.next()?, hour];
    if parts.next().is_some() || written.map(str::len) != [4, 2, 2, 2] {
        return None;
    }
    let [year, month, day, hour] = written.map(number);
    let (year, month, day, hour) = (year?, month?, day?, hour?);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let length = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    if year < 1970 || day == 0 || day > length || hour > 23 {
        return None;
    }
    // The count is made with March opening the year, so that a leap
    // day ends one and each month's days before it follow one rule.
    let year = if month < 3 { year - 1 } else { year };
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let of_era = (year % 400) * 365 + (year % 400) / 4 - (year % 400) / 100 + of_year;
    let days = (year / 400) * 146_097 + of_era - 719_468;
    Some(days * 86_400 + hour * 3_600)
}

/// What `commit` is refused with at the second `now` by `holds`, where
/// `pull` says which open pull request it is of. A hold whose hour has
/// come holds nothing, and `pull` is asked only while one stands. A
/// commit of no open pull request is held by none.
fn refused(
    holds: &[Hold],
    now: u64,
    commit: &str,
    pull: impl FnOnce() -> Result<Option<u64>, String>,
) -> Result<Option<String>, String> {
    let stand: Vec<&Hold> = holds.iter().filter(|hold| now < hold.until).collect();
    let Some(first) = stand.first() else {
        return Ok(None);
    };
    let number = pull().map_err(|why| {
        format!(
            "#{} is held until {} ({}), and GitHub couldn't say which pull request {} is of \
             ({why}), so whether it is the one held is unlearnt: ask again",
            first.pull,
            first.hour,
            first.list,
            short(commit)
        )
    })?;
    let held = stand
        .iter()
        .find(|hold| Some(hold.pull) == number)
        .map(|hold| {
            format!(
                "#{} is held until {}: {} ({}); it merges once its line is taken off or the \
                 hour comes, at whatever head it then has",
                hold.pull, hold.hour, hold.why, hold.list
            )
        });
    Ok(held)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::tests::{git_in, scratch};

    /// The second 2026-12-17T03Z opens, as `date -u -d` counts it.
    const THREE: u64 = 1_797_476_400;

    /// The holds of a list named `a list`, which every line here reads as.
    fn holds(text: &str) -> Vec<Hold> {
        listed(text, "a list").expect("a list of holds didn't read")
    }

    #[test]
    fn a_hold_that_stands_refuses_its_pull_request_at_any_head_and_no_other() {
        let holds = holds(
            "# Holds, a line each.\n\n13130 2026-12-17T03Z struck by its folder's owner\n\
             13205 2026-12-17T01Z taken back by its writer\n",
        );
        let at = |now, number| refused(&holds, now, &"a".repeat(40), || Ok(number));
        let held = at(THREE - 1, Some(13130));
        // A hold names a pull request, so its next head is held too.
        let pushed = refused(&holds, THREE - 1, &"b".repeat(40), || Ok(Some(13130)));
        assert_eq!(
            held,
            Ok(Some(
                "#13130 is held until 2026-12-17T03Z: struck by its folder's owner (a list); \
                 it merges once its line is taken off or the hour comes, at whatever head it \
                 then has"
                    .to_owned()
            )),
            "a held pull request wasn't refused by its number with why and until when"
        );
        assert_eq!(pushed, held, "a new head of a held pull request was let by");
        assert_eq!(
            (
                at(THREE - 1, Some(13131)),
                at(THREE - 1, None),
                at(THREE - 1, Some(13205)),
                at(THREE, Some(13130))
            ),
            (Ok(None), Ok(None), Ok(None), Ok(None)),
            "a hold refused another pull request, a commit of none, or one past its hour"
        );
    }

    #[test]
    fn github_is_asked_only_while_a_hold_stands_and_its_silence_then_refuses_as_unlearnt() {
        let holds = holds("13130 2026-12-17T03Z struck by its folder's owner\n");
        let asked = Cell::new(0);
        let silent = || {
            asked.set(asked.get() + 1);
            Err("gh timed out".to_owned())
        };
        let void = refused(&holds, THREE, &"a".repeat(40), silent);
        let none = refused(&[], THREE - 1, &"a".repeat(40), silent);
        assert_eq!(
            (void, none, asked.get()),
            (Ok(None), Ok(None), 0),
            "GitHub was asked which pull request a head is of while no hold stood"
        );
        let unlearnt = refused(&holds, THREE - 1, &"a".repeat(40), silent);
        assert_eq!(
            unlearnt,
            Err(
                "#13130 is held until 2026-12-17T03Z (a list), and GitHub couldn't say which \
                 pull request aaaaaaaaaaaa is of (gh timed out), so whether it is the one \
                 held is unlearnt: ask again"
                    .to_owned()
            ),
            "a head was let by a standing hold because GitHub couldn't name its pull request"
        );
    }

    #[test]
    fn a_line_is_a_hold_only_with_a_pull_request_an_hour_and_a_why() {
        let lacks = |line: &str| listed(line, "a list").unwrap_err();
        // The shape the hand list had on 16 December: a second, no hour.
        let endless = lacks("# One.\n13130 1798058510 struck by its folder's owner\n");
        assert_eq!(
            endless,
            "line 2 of a list (13130 1798058510 struck by its folder's owner) names no hour \
             its hold is void from, and a hold with no end isn't one, so no hold of the \
             list is read: write it as `13130 2026-12-23T21Z why it is held`",
            "a hold with no hour was read, or its line wasn't named"
        );
        assert!(
            lacks("13130 struck by its folder's owner").contains(") names no hour its hold")
                && lacks("13130").contains(") names no hour its hold")
                && lacks("pull 2026-12-17T03Z why").contains(") opens with no pull request's")
                && lacks("+13130 2026-12-17T03Z why").contains(") opens with no pull request's")
                && lacks("13130 2026-12-17T03Z").contains(") says no why")
                && lacks("13130 2026-12-17T03Z   ").contains(") says no why"),
            "a line with no number, no hour or no why was read as a hold"
        );
        assert_eq!(
            holds("\n  # A note.\n\t13130 \t2026-12-17T03Z  why it is  held \n"),
            [Hold {
                pull: 13130,
                until: THREE,
                hour: "2026-12-17T03Z".to_owned(),
                why: "why it is  held".to_owned(),
                list: "a list".to_owned(),
            }],
            "a hold's line wasn't read as its number, hour and why"
        );
    }

    #[test]
    fn an_hour_is_read_as_the_calendar_counts_it_and_nothing_else_is_one() {
        assert_eq!(
            [
                opens("1970-01-01T00Z"),
                opens("2000-03-01T00Z"),
                opens("2026-12-17T03Z"),
                opens("2028-02-29T23Z"),
            ],
            [Some(0), Some(951_868_800), Some(THREE), Some(1_835_478_000)],
            "an hour wasn't counted as `date -u -d` counts it"
        );
        let none = [
            "1798058510",
            "2026-12-17",
            "2026-12-17T03",
            "2026-12-17T03:00Z",
            "2026-12-17t03z",
            "2026-12-17T24Z",
            "2026-13-01T00Z",
            "2026-00-10T00Z",
            "2026-11-31T00Z",
            "2026-02-29T00Z",
            "2100-02-29T00Z",
            "2026-12-00T00Z",
            "1969-12-31T23Z",
            "2026-12-+7T03Z",
            "",
        ];
        let read: Vec<&str> = none
            .into_iter()
            .filter(|word| opens(word).is_some())
            .collect();
        assert!(read.is_empty(), "each of {read:?} was read as an hour");
    }

    #[test]
    fn mains_list_is_read_and_never_the_heads_and_this_machines_file_beside_it() {
        let repo = scratch("held-pulls-read");
        let wrote = |text: &str| {
            fs::create_dir_all(repo.join("tools/merge-net")).unwrap();
            fs::write(repo.join(LIST), text).unwrap();
            git_in(&repo, &["add", LIST]);
            git_in(&repo, &["commit", "-qm", "holds"]);
            git_in(&repo, &["rev-parse", "main"])
        };
        fs::write(repo.join("base"), "b\n").unwrap();
        git_in(&repo, &["add", "base"]);
        git_in(&repo, &["commit", "-qm", "base"]);
        let before = git_in(&repo, &["rev-parse", "main"]);
        let main = wrote("13130 2026-12-17T03Z struck by its folder's owner\n");
        // The head takes its own hold off: what main lists still holds.
        git_in(&repo, &["checkout", "-q", "-b", "topic"]);
        wrote("# None.\n");
        let beside = repo.join("beside.txt");
        fs::write(&beside, "13205 2026-12-17T01Z taken back by its writer\n").unwrap();
        let numbers = |read: Result<Vec<Hold>, String>| {
            read.map(|holds| holds.iter().map(|hold| hold.pull).collect::<Vec<u64>>())
        };
        let mains = read(&repo, &main, None);
        let both = numbers(read(&repo, &main, Some(&beside)));
        let earlier = numbers(read(&repo, &before, None));
        let gone = read(&repo, &main, Some(&repo.join("none.txt")));
        fs::write(&beside, "13205 taken back by its writer\n").unwrap();
        let endless = read(&repo, &main, Some(&beside));
        let unread = read(&repo, &"0".repeat(40), None);
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            mains.as_ref().map(|holds| {
                holds
                    .iter()
                    .map(|hold| (hold.pull, hold.list.as_str()))
                    .collect::<Vec<_>>()
            }),
            Ok(vec![(
                13130,
                "tools/merge-net/held-pulls.txt on origin's main"
            )]),
            "main's list wasn't the one read, or its hold doesn't name where it is listed"
        );
        assert_eq!(
            (both, earlier),
            (Ok(vec![13130, 13205]), Ok(vec![])),
            "this machine's file wasn't read beside main's, or a main with no list held \
             something"
        );
        let names = "the file MERGE_NET_HOLDS names, ";
        assert!(
            gone.as_ref().is_err_and(|why| why.starts_with(names)
                && why.contains("none.txt couldn't be read (")
                && why.ends_with("): ask again")),
            "a file of holds that isn't there was read as holding nothing: {gone:?}"
        );
        assert!(
            endless
                .as_ref()
                .is_err_and(|why| why.starts_with(&format!("line 1 of {names}"))
                    && why.contains(") names no hour its hold is void from")),
            "a hold with no hour in this machine's file was let by: {endless:?}"
        );
        assert!(
            unread.as_ref().is_err_and(|why| why
                .starts_with("tools/merge-net/held-pulls.txt on origin's main couldn't be read (")
                && why.ends_with("): ask again")),
            "a main git can't read was taken to hold nothing: {unread:?}"
        );
    }

    #[test]
    fn every_line_of_the_list_this_tree_holds_is_a_hold_with_its_hour() {
        let read = listed(include_str!("../../../held-pulls.txt"), LIST);
        assert!(read.is_ok(), "{}", read.err().unwrap_or_default());
    }
}
