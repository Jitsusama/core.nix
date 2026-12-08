//! Who dirtied the pages the drive wrote, by command and slice. The
//! block layer charges a write to whoever submits it, and a filesystem
//! that compresses submits from its own workers, so on 8 December one
//! laptop's kernel charged 73% of what its drive took to no slice. The
//! task that dirties a page is the one that wrote to it, so a workstation
//! counts those for three minutes each hour and leaves the count in a
//! file, and the day's writes name who dirtied most in the last of them.
//!
//! A count is one dirtying, not a byte written, so each is said as its
//! share of the count's whole. Its rows are by cgroup; here they are
//! summed by the nearest slice, since a session's or a build's cgroup is
//! new each time and its slice is what stays. A slice is taken only
//! where systemd's tree puts one, and one of an account's own manager is
//! said as the user's, so a cgroup an account makes and names as the
//! system's slice isn't said as it.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use jiff::Timestamp;
use serde_json::Value;

use crate::hour::measures::{Measure, ruled};

/// Where a workstation leaves its last count.
pub const LEFT: &str = "/run/drive-dirtiers/last.json";

/// The shape of the file this reads.
const VERSION: u64 = 1;

/// The furthest from this hour a count is said, in seconds: one is left
/// each hour, so one two hours off is a count missed since, and what it
/// names may have ended.
const FRESH_WITHIN: i64 = 2 * 3600;

/// How many dirtiers are named.
const NAMED: usize = 3;

/// The most of a name that is said, in characters: a command's is at
/// most fifteen bytes, and a cgroup's whatever its maker chose.
const LONGEST: usize = 40;

/// The marks a name may hold beside letters and digits and still be said
/// bare, as systemd's names and most commands' do.
const BARE: &str = "._@:+-/";

/// What the line opens with where the count can't be said.
const UNREAD: &str = "who dirtied its pages unread";

/// How systemd ends a slice's name, which no other cgroup's ends with.
const SLICE: &str = ".slice";

/// Said for a cgroup under no slice, as the root's own is.
const NO_SLICE: &str = "no slice";

/// Said for a cgroup made and gone inside the count, which has no name.
const GONE: &str = "a cgroup gone before it was named";

/// Says who dirtied the pages behind `written`, the day's writes, from
/// the count left at `left`, second among its lines, after the day's
/// total. A count left that can't be said is said last, with why, and
/// in the hour's own log, so the lines the day had keep their places. A
/// count never left says nothing, as on a machine that keeps none and in
/// a boot's first hour, and a day unread says nothing more, as its own
/// reason is the news.
pub fn say(written: &mut Measure, left: &Path, now: i64) {
    if written.target.is_none() {
        return;
    }
    // A count never left adds no line, and one left that didn't read is
    // said as that, so neither reads as an hour in which none dirtied.
    let read = match fs::read_to_string(left) {
        Ok(text) => line(&text, now),
        Err(e) if e.kind() == ErrorKind::NotFound => return,
        Err(e) => Err(format!("the count left didn't read: {e}")),
    };
    match read {
        Ok(named) => {
            let after = written.behind.len().min(1);
            written.behind.insert(after, named);
        }
        Err(why) => {
            eprintln!("cadence: who dirtied the drive's pages is unread: {why}");
            written.behind.push(format!("{UNREAD}: {why}"));
        }
    }
}

/// The line for the count a file holds as `text`, read at `now`: the
/// dirtiers with the largest shares, most first, and the share of those
/// the count left unnamed, or why it can't be said.
fn line(text: &str, now: i64) -> Result<String, String> {
    let count: Value =
        serde_json::from_str(text).map_err(|e| format!("the count left isn't JSON: {e}"))?;
    if count["v"].as_u64() != Some(VERSION) {
        return Err(format!(
            "the count left is of version {}, and version {VERSION} is read here",
            count["v"]
        ));
    }
    let at = count["at"]
        .as_str()
        .and_then(|at| at.parse::<Timestamp>().ok())
        .map(Timestamp::as_second)
        .ok_or_else(|| "the count left doesn't say when it was laid".to_owned())?;
    let off = (now - at).abs();
    if off > FRESH_WITHIN {
        return Err(format!(
            "the last count is dated {} hours off this hour",
            off / 3600
        ));
    }
    let seconds = count["seconds"]
        .as_u64()
        .ok_or_else(|| "the last count doesn't say how long it ran".to_owned())?;
    let whole = count["pages"]
        .as_u64()
        .filter(|pages| *pages > 0)
        .ok_or_else(|| "the last count holds no page dirtied".to_owned())?;
    let rows = count["dirtiers"]
        .as_array()
        .ok_or_else(|| "the last count lists no dirtiers".to_owned())?;
    // The count names its first forty rows and sums the rest, so what it
    // left unnamed is said too: the three named are of the rows named.
    let unnamed = count["rest"]["pages"]
        .as_u64()
        .ok_or_else(|| "the last count doesn't say what it left unnamed".to_owned())?;
    let named = most(rows, whole)?;
    let torn = count["unread"]
        .as_u64()
        .filter(|unread| *unread > 0)
        .map_or_else(String::new, |unread| {
            format!(", {unread} of the tracer's lines unread")
        });
    let rest = if unnamed > 0 {
        format!(
            "; {}% by dirtiers the count left unnamed",
            unnamed.saturating_mul(100) / whole
        )
    } else {
        String::new()
    };
    Ok(format!(
        "of {whole} pages dirtied in a {seconds} s count{torn}: {}{rest}",
        named.join(", ")
    ))
}

/// The dirtiers of `rows` with the most pages, summed by command and
/// slice, each with its share of `whole`, most first.
fn most(rows: &[Value], whole: u64) -> Result<Vec<String>, String> {
    let mut summed: BTreeMap<(String, String), u64> = BTreeMap::new();
    for row in rows {
        let (Some(command), Some(pages)) = (row["command"].as_str(), row["pages"].as_u64()) else {
            return Err("a dirtier in the last count has no command or no pages".to_owned());
        };
        let place = row["cgroup"]
            .as_str()
            .map_or_else(|| GONE.to_owned(), slice);
        let held = summed.entry((plain(command), place)).or_default();
        *held = held.saturating_add(pages);
    }
    let mut by_pages: Vec<(&(String, String), u64)> =
        summed.iter().map(|(who, pages)| (who, *pages)).collect();
    // Sorting is stable, so dirtiers level in pages stay in name order.
    by_pages.sort_by_key(|(_, pages)| std::cmp::Reverse(*pages));
    let named: Vec<String> = by_pages
        .iter()
        .take(NAMED)
        .map(|((command, place), pages)| {
            format!(
                "{command} in {place} {}%",
                pages.saturating_mul(100) / whole
            )
        })
        .collect();
    if named.is_empty() {
        return Err("the last count names no dirtier".to_owned());
    }
    Ok(named)
}

/// The nearest slice a cgroup's path is under, as systemd lays its tree:
/// slices hold slices from the root down, and an account's manager holds
/// that account's own, said as the user's. The walk ends at the first
/// cgroup that is neither, so a folder named as a slice under a unit,
/// which whoever runs the unit can make, names nothing.
fn slice(cgroup: &str) -> String {
    let mut nearest = None;
    let mut users = false;
    for part in cgroup.split('/').filter(|part| !part.is_empty()) {
        if part.ends_with(SLICE) {
            nearest = Some((users, part));
        } else if !users && part.starts_with("user@") && part.ends_with(".service") {
            users = true;
        } else {
            break;
        }
    }
    match nearest {
        Some((true, name)) => format!("the user's {}", plain(name)),
        Some((false, name)) => plain(name),
        None => NO_SLICE.to_owned(),
    }
}

/// A name as the line says it: a command's name is any bytes its process
/// chose, and a cgroup's any its maker did. One made of letters, digits
/// and the marks such names use is said bare. Any other is cleaned of
/// what draws as nothing or breaks a line, cut, and said in quotes, so a
/// name holding a comma, a percent or " in " can't read as an entry of
/// its own.
fn plain(name: &str) -> String {
    let said: String = ruled::clean(name).trim().chars().take(LONGEST).collect();
    let bare = !said.is_empty()
        && said
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || BARE.contains(c));
    if bare { said } else { format!("{said:?}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hour::measures::Class;

    /// 06:00:00Z on 8 December 2026.
    const NOW: i64 = 1_796_709_600;

    /// A count laid twenty minutes before `NOW`.
    const LAID: &str = "2026-12-08T05:40:00+00:00";

    /// A session's cgroup under the account's manager, and a build's.
    const SESSION: &str = "/user.slice/user-1000.slice/user@1000.service/agents.slice/pi-7.scope";
    const BUILD: &str = "/build.slice/nix-build-12.scope";

    /// A count as the workstation leaves it, laid at `at`, holding `rows`,
    /// each a cgroup, a command and its pages, and `whole` pages in all.
    fn a_count(at: &str, whole: u64, rows: &[(Option<&str>, &str, u64)]) -> Value {
        let dirtiers: Vec<Value> = rows
            .iter()
            .map(|(cgroup, command, pages)| {
                serde_json::json!({"cgroup": cgroup, "command": command, "pages": pages})
            })
            .collect();
        serde_json::json!({
            "v": 1,
            "at": at,
            "seconds": 180,
            "pages": whole,
            "dirtiers": dirtiers,
            "rest": {"rows": 0, "pages": 0},
            "unread": 0,
        })
    }

    /// The day's writes, judged, with its total behind it and one line more.
    fn a_day() -> Measure {
        let mut day = Measure::unjudged("drive-written", Class::Functional, String::new(), "X");
        day.target = Some(0.9);
        day.behind = vec![
            "2.0 TB in the 24.0 hours since".to_owned(),
            "by slice".to_owned(),
        ];
        day
    }

    #[test]
    fn the_dirtiers_are_summed_by_command_and_nearest_slice_and_named_most_first() {
        let other = "/user.slice/user-1000.slice/user@1000.service/agents.slice/pi-9.scope";
        let count = a_count(
            LAID,
            1000,
            &[
                (Some(SESSION), "pi", 250),
                (Some(BUILD), "nix", 300),
                (Some(other), "pi", 160),
                (None, "git", 90),
                (Some("/init.scope"), "systemd", 50),
                (Some(SESSION), "git", 40),
            ],
        );
        assert_eq!(
            line(&count.to_string(), NOW),
            Ok(
                "of 1000 pages dirtied in a 180 s count: pi in the user's agents.slice 41%, \
                 nix in build.slice 30%, git in a cgroup gone before it was named 9%"
                    .to_owned()
            ),
            "two sessions' pages weren't summed under their slice, a share was of other than \
             the whole, or a fourth dirtier was named"
        );
    }

    #[test]
    fn a_slice_is_taken_only_where_systemds_tree_puts_one_and_an_accounts_is_said_as_its() {
        let count = a_count(
            LAID,
            10,
            &[
                (Some("/background.slice/a.service"), "w", 4),
                (
                    Some("/user.slice/user-1000.slice/user@1000.service/background.slice/b.scope"),
                    "w",
                    3,
                ),
                (
                    Some("/user.slice/user-1000.slice/session-3.scope/system.slice/c"),
                    "w",
                    2,
                ),
                (Some("/init.scope"), "w", 1),
            ],
        );
        assert_eq!(
            line(&count.to_string(), NOW),
            Ok(
                "of 10 pages dirtied in a 180 s count: w in background.slice 40%, w in the \
                 user's background.slice 30%, w in user-1000.slice 20%"
                    .to_owned()
            ),
            "an account's slice was summed with the system's of its name, or a folder named \
             as a slice under a unit was taken as one"
        );
        assert_eq!(
            slice("/init.scope"),
            "no slice",
            "a cgroup under no slice was named by one"
        );
    }

    #[test]
    fn a_name_of_other_than_plain_marks_is_cleaned_cut_and_said_in_quotes() {
        let long = format!("/{}.slice/x.scope", "s".repeat(50));
        let count = a_count(
            LAID,
            10,
            &[
                (Some("/init.scope"), "a\nb", 5),
                (Some("/odd\u{7}.slice/x.scope"), "x 9%, y", 3),
                (Some(long.as_str()), "kworker/u16:3", 2),
            ],
        );
        assert_eq!(
            line(&count.to_string(), NOW),
            Ok(format!(
                "of 10 pages dirtied in a 180 s count: \"a b\" in no slice 50%, \"x 9%, y\" \
                 in \"odd .slice\" 30%, kworker/u16:3 in {} 20%",
                "s".repeat(40)
            )),
            "a control character was kept, a name that could read as an entry went bare, a \
             plain name was quoted, or a long one wasn't cut"
        );
    }

    #[test]
    fn level_dirtiers_keep_name_order_and_torn_lines_and_the_unnamed_share_are_said() {
        let mut count = a_count(
            LAID,
            12,
            &[
                (Some(BUILD), "b", 3),
                (Some(BUILD), "c", 3),
                (Some(BUILD), "a", 3),
            ],
        );
        count["unread"] = serde_json::json!(2);
        count["rest"] = serde_json::json!({"rows": 7, "pages": 3});
        assert_eq!(
            line(&count.to_string(), NOW),
            Ok(
                "of 12 pages dirtied in a 180 s count, 2 of the tracer's lines unread: a in \
                 build.slice 25%, b in build.slice 25%, c in build.slice 25%; 25% by dirtiers \
                 the count left unnamed"
                    .to_owned()
            ),
            "level dirtiers left name order, or the tracer's unread lines or the share the \
             count left unnamed went unsaid"
        );
    }

    #[test]
    fn a_count_two_hours_off_this_hour_either_way_is_unread_and_one_at_the_bound_is_said() {
        let rows = [(Some(BUILD), "nix", 5)];
        for (at, said) in [
            ("2026-12-08T04:00:00+00:00", true),
            ("2026-12-08T03:59:59+00:00", false),
            ("2026-12-08T08:00:00+00:00", true),
            ("2026-12-08T08:00:01+00:00", false),
        ] {
            let read = line(&a_count(at, 5, &rows).to_string(), NOW);
            assert_eq!(
                read.is_ok(),
                said,
                "a count laid at {at} read as {read:?} at 06:00:00Z"
            );
        }
        assert_eq!(
            line(
                &a_count("2026-12-08T00:30:00+00:00", 5, &rows).to_string(),
                NOW
            ),
            Err("the last count is dated 5 hours off this hour".to_owned()),
            "an old count didn't say how far off it is"
        );
    }

    #[test]
    fn a_count_of_another_shape_says_which_part_didnt_read() {
        let whole = a_count(LAID, 5, &[(Some(BUILD), "nix", 5)]);
        let with = |key: &str, value: Value| {
            let mut count = whole.clone();
            count[key] = value;
            count.to_string()
        };
        for (text, why) in [
            (
                with("v", serde_json::json!(2)),
                "the count left is of version 2, and version 1 is read here",
            ),
            (
                with("at", serde_json::json!("yesterday")),
                "the count left doesn't say when it was laid",
            ),
            (
                with("seconds", Value::Null),
                "the last count doesn't say how long it ran",
            ),
            (
                with("pages", serde_json::json!(0)),
                "the last count holds no page dirtied",
            ),
            (
                with("dirtiers", Value::Null),
                "the last count lists no dirtiers",
            ),
            (
                with("rest", Value::Null),
                "the last count doesn't say what it left unnamed",
            ),
            (
                with("dirtiers", serde_json::json!([])),
                "the last count names no dirtier",
            ),
            (
                with(
                    "dirtiers",
                    serde_json::json!([{"cgroup": BUILD, "pages": 5}]),
                ),
                "a dirtier in the last count has no command or no pages",
            ),
        ] {
            assert_eq!(
                line(&text, NOW),
                Err(why.to_owned()),
                "a count of another shape was said, or gave another reason"
            );
        }
        let torn = line("{\"v\": 1,", NOW).expect_err("half a file read as a count");
        assert!(
            torn.starts_with("the count left isn't JSON: "),
            "half a file gave another reason: {torn}"
        );
    }

    #[test]
    fn a_day_judged_names_its_dirtiers_second_and_a_day_unread_says_nothing_more() {
        let folder = tempfile::tempdir().expect("no folder for the count");
        let left = folder.path().join("last.json");
        let count = a_count(LAID, 5, &[(Some(BUILD), "nix", 5)]);
        fs::write(&left, count.to_string()).expect("the count wasn't written");
        let named = "of 5 pages dirtied in a 180 s count: nix in build.slice 100%";
        let mut day = a_day();
        say(&mut day, &left, NOW);
        assert_eq!(
            day.behind,
            ["2.0 TB in the 24.0 hours since", named, "by slice"],
            "the dirtiers weren't said second among the day's lines"
        );
        let mut lone = a_day();
        lone.behind.clear();
        say(&mut lone, &left, NOW);
        assert_eq!(
            lone.behind,
            [named],
            "a day with no line behind it wasn't given the one"
        );
        let mut unread = a_day();
        unread.target = None;
        say(&mut unread, &left, NOW);
        assert_eq!(
            unread.behind.len(),
            2,
            "a day unread was given a line of who dirtied its pages"
        );
    }

    #[test]
    fn a_count_never_left_says_nothing_and_one_that_doesnt_read_is_said_last_with_why() {
        let folder = tempfile::tempdir().expect("no folder for the count");
        let left = folder.path().join("last.json");
        let mut absent = a_day();
        say(&mut absent, &left, NOW);
        assert_eq!(
            absent.behind,
            a_day().behind,
            "a count never left changed the day's lines"
        );
        let mut barred = a_day();
        say(&mut barred, folder.path(), NOW);
        let opens = [UNREAD, ": the count left didn't read: "].concat();
        assert!(
            barred.behind.len() == 3 && barred.behind[2].starts_with(&opens),
            "a folder where the count should be wasn't said last as unread: {:?}",
            barred.behind
        );
        fs::write(&left, "{\"v\": 3}").expect("the count wasn't written");
        let mut other = a_day();
        say(&mut other, &left, NOW);
        assert_eq!(
            other.behind,
            [
                "2.0 TB in the 24.0 hours since",
                "by slice",
                "who dirtied its pages unread: the count left is of version 3, and version 1 \
                 is read here",
            ],
            "a count of another version moved the day's lines, or wasn't said last"
        );
    }

    #[test]
    fn the_hours_two_measures_keep_the_share_used_as_it_was_and_the_day_names_its_dirtiers() {
        let folder = tempfile::tempdir().expect("no folder for the count");
        let left = folder.path().join("last.json");
        let count = a_count(LAID, 5, &[(Some(BUILD), "nix", 5)]);
        fs::write(&left, count.to_string()).expect("the count wasn't written");
        let [worn, written] = super::super::with_dirtiers([a_day(), a_day()], &left, NOW);
        assert_eq!(
            worn.behind,
            a_day().behind,
            "the share used was given the day's line of who dirtied its pages"
        );
        assert_eq!(
            written.behind.len(),
            3,
            "the day's writes weren't given who dirtied its pages"
        );
    }
}
