//! The cases of `delivered.rs`: what a cell's page says its own quest
//! delivered, from files as the harness's daily measure writes them.

use std::fs::File;
use std::time::Duration;

use super::*;
use crate::contract;

const QUEST: &str = "QEST-20261203-TIDE01";
const ROW: &str = "row:cell/TIDE01:spend:delivered";

/// A change as the measure lists one, `at` so many hours before the
/// contract's moment.
fn change(named: &str, hours: i64, title: Option<&str>) -> Value {
    let at = contract::now_ms() - hours * 3_600_000;
    let mut change = json!({"url": format!("https://example.test/{named}"), "at": at,
        "ref": named});
    if let Some(title) = title {
        change["title"] = json!(title);
    }
    change
}

/// The measure's file of the contract's moment, saying of the tide
/// cell's quest what `says` does over a row read whole with nothing
/// in it.
fn file(says: Value) -> Value {
    let mut row = json!({"quest": QUEST, "live": [], "merged": [], "unknown": [], "open": 0,
        "unread": 0, "whole": true});
    if let Value::Object(said) = says {
        row.as_object_mut().expect("a row").extend(said);
    }
    json!({"v": 2, "at": contract::now_ms(), "machine": "harbour", "rows": [row]})
}

/// The tide cell's Delivered row where the realm is changed by
/// `change`.
fn delivered_but(change: impl FnOnce(&mut Value)) -> Value {
    let inputs = contract::inputs_but(change);
    let page = contract::made_of(&inputs, "cell/TIDE01", &[]);
    page[ROW]["row"].clone()
}

/// The same, where the measure's file is `file`.
fn delivered(file: Value) -> Value {
    delivered_but(|realm| realm["missions"] = file)
}

fn saids(row: &Value) -> Vec<&str> {
    let side = row["side"].as_array().map_or(&[][..], Vec::as_slice);
    side.iter()
        .filter_map(|item| item["said"].as_str())
        .collect()
}

fn facts(row: &Value) -> Vec<(&str, &str)> {
    let facts = row["drawer"]["facts"].as_array().expect("a drawer's facts");
    facts
        .iter()
        .filter_map(|fact| Some((fact["name"].as_str()?, fact["said"].as_str()?)))
        .collect()
}

#[test]
fn a_quest_read_whole_says_what_is_live_what_is_merged_and_what_is_open() {
    let row = delivered(file(json!({
        "live": [change("reef#38", 30, None), change("reef#41", 3, Some("Chart the Channel"))],
        "merged": [change("reef#44", 1, Some("Mark the Shoals"))],
        "open": 1,
    })));
    assert_eq!(
        (&row["name"], &row["parent"], &row["side"], &row["acts"]),
        (
            &json!("Delivered"),
            &json!("row:cell/TIDE01:spend"),
            &json!([
                {"said": "2 live", "keep": 3},
                {"said": "1 merged, not live", "keep": 2},
                {"said": "1 open", "keep": 1},
            ]),
            &json!([
                {"key": "verb:copy", "copy": "2 live \u{b7} 1 merged, not live \u{b7} 1 open"},
                {"key": "verb:details", "step": "drawer"},
            ]),
        ),
        "a figure under AI Spend: the counts, the first kept longest, copied whole"
    );
    assert_eq!(
        (&row["drawer"]["title"], facts(&row)),
        (
            &json!("Delivered"),
            vec![
                ("Merged, Not Live", "reef#44 \u{b7} Mark the Shoals"),
                ("Live", "reef#41 \u{b7} Chart the Channel"),
                ("Live", "reef#38"),
                ("Open Changes", "1 open"),
                ("Counted Over", "the last seven days, as of 2026-12-14"),
            ]
        ),
        "its drawer names each change by its state, the newest first, then what is open \
         and the days the counts are of"
    );
}

#[test]
fn none_live_is_said_only_of_a_quest_read_whole() {
    let merged = json!({"merged": [change("reef#44", 1, None)]});
    let unknown = json!({"whole": false, "unread": 3,
        "unknown": [change("reef#50", 2, None), change("reef#51", 5, None)],
        "live": [change("reef#41", 3, None)]});
    let (nothing, merged, short) = (
        delivered(file(json!({}))),
        delivered(file(merged)),
        delivered(file(unknown)),
    );
    assert_eq!(
        [saids(&nothing), saids(&merged), saids(&short)],
        [
            vec!["none live"],
            vec!["none live", "1 merged, not live"],
            vec!["\u{2026}"],
        ],
        "a quest read whole with nothing live says so; one not read whole says the \
         unread mark, never a count that may be short"
    );
    assert_eq!(
        (&short["acts"], facts(&short)),
        (
            &json!([{"key": "verb:details", "step": "drawer"}]),
            vec![
                ("Merged, Not Known", "reef#50"),
                ("Live", "reef#41"),
                ("Merged, Not Known", "reef#51"),
                (
                    "Not Known",
                    "2 merged where no machine's build could be read"
                ),
                (
                    "Not Read Yet",
                    "3 proposed and not read from their host yet"
                ),
                ("Counted Over", "the last seven days, as of 2026-12-14"),
            ]
        ),
        "the unread mark is not copied, and its drawer says what is known and what isn't"
    );
}

#[test]
fn a_drawer_names_twelve_changes_the_newest_first_and_counts_the_rest() {
    let named = |state: &str, hours: std::ops::Range<i64>| -> Vec<Value> {
        hours
            .map(|hour| change(&format!("{state}#{hour}"), hour, None))
            .collect()
    };
    let row = delivered(file(json!({"live": named("live", 6..14),
        "merged": named("merged", 0..6)})));
    let facts = facts(&row);
    assert_eq!(
        (saids(&row), facts.len(), facts[0], facts[11], facts[12]),
        (
            vec!["8 live", "6 merged, not live"],
            14,
            ("Merged, Not Live", "merged#0"),
            ("Live", "live#11"),
            ("Not Named", "2 more"),
        ),
        "fourteen changes: the twelve newest are named, then how many aren't"
    );
}

#[test]
fn a_changes_words_from_its_host_are_held_to_one_line_and_cut() {
    let long = format!("Mark the \u{202e}shoals\nat low water {}", "x".repeat(200));
    let mut unnamed = change("", 2, Some("Only a Title"));
    unnamed["ref"] = json!(7);
    let mut neither = change("", 3, None);
    neither["ref"] = Value::Null;
    let row = delivered(file(
        json!({"live": [change("reef#44", 1, Some(&long)), unnamed,
        neither]}),
    ));
    let said: Vec<&str> = facts(&row).iter().map(|(_, said)| *said).collect();
    let cut = format!(
        "reef#44 \u{b7} Mark the shoals at low water {}",
        "x".repeat(51)
    );
    assert_eq!(
        said[..3],
        [cut.as_str(), "Only a Title", "\u{2026}"],
        "a title is spaced to one line and cut at eighty letters; a change that says no \
         ref in text is named by its title, and one that says neither is unread"
    );
}

#[test]
fn a_row_with_no_count_says_unread_or_not_counted_and_its_drawer_says_why() {
    let day = 86_400_000;
    let aged = |days: i64, version: u64| {
        let mut file = file(json!({"open": 2}));
        file["at"] = json!(contract::now_ms() - days * day);
        file["v"] = json!(version);
        file
    };
    let others = |realm: &mut Value| {
        realm["missions"] = file(json!({"quest": "QEST-20261203-REEF02"}));
        realm["session"]["s-tide01"]["presence"]["questInfo"]["id"] = json!("QEST-20261203-REEF02");
    };
    let mut worded = file(json!({"open": 2}));
    worded["at"] = json!("2026-12-14T12:00:00Z");
    let made = [
        delivered(aged(1, 2)),
        delivered(aged(2, 2)),
        delivered(aged(0, 1)),
        delivered(file(json!({"quest": "QEST-20261203-REEF02"}))),
        delivered(worded),
        delivered_but(|realm| realm["missions"] = Value::Null),
        delivered_but(others),
    ];
    let why = |row: &Value| {
        let (side, facts) = (saids(row), facts(row));
        let alone = side.len() == 1 && facts.len() == 1 && facts[0].0 == "Delivered";
        alone.then(|| (side[0].to_owned(), facts[0].1.to_owned()))
    };
    let says = |side: &str, why: &str| Some((side.to_owned(), why.to_owned()));
    let unread = says(
        "\u{2026}",
        "no daily measure of today or yesterday was read",
    );
    assert_eq!(
        made.each_ref().map(why),
        [
            None,
            unread.clone(),
            unread.clone(),
            says(
                "not counted",
                "the daily measure says nothing of this quest"
            ),
            unread.clone(),
            unread,
            says("not counted", "counted only for a cell on its own quest"),
        ],
        "yesterday's file is read; one two days old, one of the first version, one whose \
         moment is text and none at all are a figure unread; a file that leaves the \
         quest out and a cell on a quest that isn't its own have no figure, said in words"
    );
    assert_eq!(
        made[1]["acts"],
        json!([{"key": "verb:details", "step": "drawer"}]),
        "a row that says nothing opens its drawer and copies nothing"
    );
}

/// The day's file in `folder` as the measure names it, `days` before
/// the contract's moment.
fn day_file(folder: &Path, days: i64) -> PathBuf {
    let day = utc_day(contract::now_ms() - days * DAY_MS).expect("a day");
    folder.join(format!("{day}.json"))
}

/// Writes `file` at `path` as written `seconds` after 1970, so that no
/// case waits on the clock for a file to read as changed.
fn written(path: &Path, file: &str, seconds: u64) {
    fs::write(path, file).expect("the file is written");
    let at = SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
    let held = File::options()
        .write(true)
        .open(path)
        .expect("the file opens");
    held.set_modified(at).expect("its time is set");
}

#[test]
fn the_newest_file_of_today_or_yesterday_is_read_and_again_once_it_is_written() {
    let harness = std::env::temp_dir().join(format!("agents-delivered-{}", std::process::id()));
    let folder = harness.join(FOLDER);
    let _ = fs::remove_dir_all(&harness);
    fs::create_dir_all(folder.join(".writing")).expect("the folder is made");
    let kept = Kept::beside(&harness.join("quest-workflow").join("orchestrators.json"));
    let inputs = contract::inputs();
    let spoken = &inputs.words.places;
    let said = || {
        let under = ("cell/TIDE01", "row:cell/TIDE01:spend");
        let row = row(spoken, &kept, Some(QUEST), contract::now_ms(), under);
        saids(&row).join(" \u{b7} ")
    };
    let live = |count: i64, days: i64| {
        let live: Vec<Value> = (0..count).map(|at| change("reef#1", at, None)).collect();
        let mut file = file(json!({"live": live}));
        file["at"] = json!(contract::now_ms() - days * DAY_MS);
        file.to_string()
    };
    let (today, yesterday) = (day_file(&folder, 0), day_file(&folder, 1));
    let mut read = vec![said()];
    written(&yesterday, &live(1, 1), 100);
    read.push(said());
    written(&today, &live(2, 0), 100);
    read.push(said());
    written(&today, &live(3, 0), 200);
    read.push(said());
    written(&today, &live(4, 0).replace("\"v\":2", "\"v\":1"), 300);
    read.push(said());
    written(&today, "{\"v\":2,", 400);
    read.push(said());
    // A file the measure could have written, but for the room after it.
    let room = usize::try_from(LARGEST).expect("a size");
    written(&today, &format!("{}{}", live(5, 0), " ".repeat(room)), 500);
    read.push(said());
    fs::remove_file(&yesterday).expect("the file goes");
    read.push(said());
    let _ = fs::remove_dir_all(&harness);
    assert_eq!(
        read,
        [
            "\u{2026}", "1 live", "2 live", "3 live", "1 live", "1 live", "1 live", "\u{2026}"
        ],
        "no file, nothing said; yesterday's; today's over it; today's written again; then a \
         today's of the first version, one cut short and one past the largest read each \
         leave yesterday's standing, until that is gone too"
    );
}
