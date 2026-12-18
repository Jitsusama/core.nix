//! The cases of `delivered.rs`: what a cell's page says its own quest
//! delivered, from files as the harness's daily measure writes them.

use std::collections::BTreeMap;
use std::fs::File;
use std::time::Duration;

use super::*;
use crate::contract;

const QUEST: &str = "QEST-20261203-TIDE01";
const ROW: &str = "row:cell/TIDE01:spend:delivered";

/// A change as the measure lists one, `at` so many hours before the
/// contract's moment.
pub(super) fn change(named: &str, hours: i64, title: Option<&str>) -> Value {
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
/// in it. It is of before the measure counted what is under a quest.
pub(super) fn file(says: Value) -> Value {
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

pub(super) fn saids(row: &Value) -> Vec<&str> {
    let side = row["side"].as_array().map_or(&[][..], Vec::as_slice);
    side.iter()
        .filter_map(|item| item["said"].as_str())
        .collect()
}

pub(super) fn facts(row: &Value) -> Vec<(&str, &str)> {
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
                {"key": "verb:agents:landed:change", "side": "reef#41 \u{b7} Chart the Channel",
                    "open": "https://example.test/reef#41"},
                {"key": "verb:agents:landed:change", "side": "reef#38",
                    "open": "https://example.test/reef#38"},
            ]),
        ),
        "a figure under AI Spend: the counts, the first kept longest, copied whole, then \
         each live change, the newest first, which opens its page"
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
fn none_live_is_said_only_of_a_quest_read_whole_and_one_short_says_a_floor() {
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
            vec!["1+ live"],
        ],
        "a quest read whole with nothing live says so; one not read whole says the one \
         known live as a floor, and nothing of those merged or open, which may be short"
    );
    let misshapen = [
        json!({"whole": null}),
        json!({"whole": "true"}),
        json!({"unknown": [change("reef#50", 2, None)]}),
        json!({"unread": 2}),
        json!({"live": null}),
        json!({"open": "1"}),
    ];
    assert_eq!(
        misshapen.map(|says| saids(&delivered(file(says))).join("")),
        ["\u{2026}"; 6],
        "a row that doesn't say whole as true, one that says it and lists a change as \
         unknown or counts one unread, and one that leaves a list or a count out are \
         each read as not whole, and say the unread mark with none known live"
    );
    let floors = [
        json!({"whole": false}),
        json!({"unknown": [change("reef#50", 2, None)]}),
        json!({"unread": 2}),
        json!({"open": "1"}),
    ];
    let live = |mut says: Value| {
        says["live"] = json!([change("reef#41", 3, None), change("reef#38", 9, None)]);
        says["merged"] = json!([change("reef#44", 1, None)]);
        delivered(file(says))
    };
    assert_eq!(
        floors.map(|says| saids(&live(says)).join(" \u{b7} ")),
        ["2+ live"; 4],
        "each with two known live says them as a floor: a figure in hand is never \
         hidden behind the mark"
    );
    let named = |says: Value| -> Vec<String> {
        let row = live(says);
        let names = facts(&row).into_iter().map(|(name, _)| name.to_owned());
        names.skip(3).collect()
    };
    assert_eq!(
        (named(json!({"whole": false})), named(json!({"unread": 2}))),
        (
            vec!["Read in Part".to_owned(), "Counted Over".to_owned()],
            vec!["Not Read Yet".to_owned(), "Counted Over".to_owned()],
        ),
        "the drawer of one the measure didn't read all of says so, and that of one it \
         did says only what isn't known"
    );
    assert_eq!(
        (&short["acts"], facts(&short)),
        (
            &json!([
                {"key": "verb:details", "step": "drawer"},
                {"key": "verb:agents:landed:change", "side": "reef#41",
                    "open": "https://example.test/reef#41"},
            ]),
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
                ("Read in Part", "not all this hypha proposed was read"),
                ("Counted Over", "the last seven days, as of 2026-12-14"),
            ]
        ),
        "a floor is not copied, the one known live still opens, and its drawer says what \
         is known and what isn't"
    );
}

// Delivered counted a cell's live changes and its drawer named them, and
// nothing on the page led to one.
#[test]
fn only_a_live_change_with_a_page_is_an_act_and_a_quest_with_none_has_no_door() {
    let opens = |row: &Value| -> Vec<(String, String)> {
        let acts = row["acts"].as_array().expect("its acts").iter();
        let opens = acts.filter(|act| act["key"] == "verb:agents:landed:change");
        let text = |act: &Value, field: &str| act[field].as_str().unwrap_or("").to_owned();
        opens
            .inspect(|act| assert_eq!(act.get("name"), None, "an act's name is its verb"))
            .map(|act| (text(act, "side"), text(act, "open")))
            .collect()
    };
    let mut unpaged = change("reef#39", 4, None);
    unpaged["url"] = json!("http://example.test/reef#39");
    let mut split = change("reef#40", 5, None);
    split["url"] = json!("https://example.test/reef 40");
    let mut pageless = change("reef#37", 6, None);
    pageless.as_object_mut().expect("a change").remove("url");
    let row = delivered(file(json!({
        "live": [unpaged, split, pageless, change("reef#41", 3, None)],
        "merged": [change("reef#44", 1, None)],
    })));
    assert_eq!(
        opens(&row),
        [(
            "reef#41".to_owned(),
            "https://example.test/reef#41".to_owned()
        )],
        "a change merged and not live, and one whose page is no secure address in one \
         piece or isn't given, open nothing"
    );
    let many: Vec<Value> = (0..15)
        .map(|hours| change(&format!("reef#{hours}"), hours, None))
        .collect();
    let row = delivered(file(json!({"live": many})));
    assert_eq!(
        (opens(&row).len(), opens(&row)[0].0.as_str()),
        (12, "reef#0"),
        "twelve are acts at the most, the newest first, as its drawer names them"
    );
    let unnamed = delivered_but(|realm| realm["missions"]["rows"] = json!([]));
    assert_eq!(
        (opens(&delivered(file(json!({})))), opens(&unnamed)),
        (Vec::new(), Vec::new()),
        "a quest with nothing live, and one the measure says nothing of, lead nowhere"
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
    let lengthy = change(&"r".repeat(60), 4, Some(""));
    let row = delivered(file(
        json!({"live": [change("reef#44", 1, Some(&long)), unnamed,
        neither, lengthy]}),
    ));
    let said: Vec<&str> = facts(&row).iter().map(|(_, said)| *said).collect();
    let cut = format!(
        "reef#44 \u{b7} Mark the shoals at low water {}",
        "x".repeat(51)
    );
    assert_eq!(
        said[..4],
        [
            cut.as_str(),
            "Only a Title",
            "\u{2026}",
            "r".repeat(48).as_str()
        ],
        "a title is spaced to one line and cut at eighty letters; a change that says no \
         ref in text is named by its title, and one that says neither is unread; a ref is \
         cut at forty-eight, and a title of no words is none"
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
                "the daily measure says nothing of this hypha"
            ),
            unread.clone(),
            unread,
            says("not counted", "counted only for a cell on its own hypha"),
        ],
        "yesterday's file is read; one two days old, one of the first version, one whose \
         moment is text and none at all are a figure unread; a file that leaves the \
         quest out and a cell on a quest that isn't its own have no figure, said in words"
    );
    assert_eq!(
        (saids(&made[0]), &made[1]["acts"]),
        (
            vec!["none live", "2 open"],
            &json!([{"key": "verb:details", "step": "drawer"}])
        ),
        "yesterday's file says its counts, and a row that says nothing opens its drawer \
         and copies nothing"
    );
}

#[test]
fn today_or_yesterday_is_by_the_utc_day_and_not_by_hours() {
    let inputs = contract::inputs();
    let spoken = &inputs.words.places;
    // Half past midnight, UTC.
    let now = contract::now_ms().div_euclid(DAY_MS) * DAY_MS + 30 * 60_000;
    let said = |ago: i64| {
        let mut file = file(json!({}));
        file["at"] = json!(now - ago);
        let under = ("cell/TIDE01", "row:cell/TIDE01:spend");
        let asked = Asked {
            quest: Some(QUEST),
            now_ms: now,
            sharing: false,
        };
        let rows = rows(spoken, &Kept::saying(file), &asked, under);
        saids(&rows[0]).join("")
    };
    let (minute, hour) = (60_000, 3_600_000);
    assert_eq!(
        [
            said(24 * hour + 20 * minute),
            said(24 * hour + 40 * minute),
            said(-hour)
        ],
        ["none live", "\u{2026}", "none live"],
        "at half past midnight a file of ten past midnight yesterday, over a day old, is \
         read; one of ten to midnight the day before, twenty minutes older, is not; and \
         one a clock ahead wrote an hour from now is"
    );
}

#[test]
fn it_says_no_amount_so_it_stands_while_the_screen_is_shared() {
    let mut inputs = contract::inputs();
    inputs.sharing = true;
    let page = contract::made_of(&inputs, "cell/TIDE01", &[]);
    assert_eq!(
        (
            saids(&page[ROW]["row"]),
            saids(&page["row:cell/TIDE01:spend:today"]["row"])
        ),
        (vec!["2 live", "1 merged, not live", "1 open"], vec![]),
        "the counts stand beside a Today that says nothing while the screen is shared"
    );
    let costs = |page: &BTreeMap<String, Value>| {
        let said = facts(&page[ROW]["row"]).into_iter();
        let costs: Vec<String> = said
            .filter(|(name, _)| *name == "Spent a Landing")
            .map(|(_, said)| said.to_owned())
            .collect();
        costs
    };
    assert_eq!(
        (costs(&contract::made("cell/TIDE01", &[])), costs(&page)),
        (vec!["about $30".to_owned()], vec![]),
        "its drawer says what a landing cost, an amount, only while the screen isn't"
    );
}

#[test]
fn changes_of_one_moment_are_named_live_first_and_one_with_no_moment_last() {
    let mut undated = change("reef#9", 0, None);
    undated["at"] = Value::Null;
    let row = delivered(file(json!({"whole": false,
        "live": [undated, change("reef#1", 2, None)],
        "merged": [change("reef#2", 2, None)],
        "unknown": [change("reef#3", 2, None)]})));
    assert_eq!(
        facts(&row)[..4],
        [
            ("Live", "reef#1"),
            ("Merged, Not Live", "reef#2"),
            ("Merged, Not Known", "reef#3"),
            ("Live", "reef#9"),
        ],
        "three of one moment in the order of their states, then the one that says none"
    );
}

/// The day's file in `folder` as the measure names it, `days` before
/// the contract's moment.
fn day_file(folder: &Path, days: usize) -> PathBuf {
    folder.join(["2026-12-14.json", "2026-12-13.json"][days])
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

/// The measure's folder under a harness's state made for the case
/// `named`, empty but for the folder the measure stages its writes in,
/// and the files read from it.
fn measures(named: &str) -> (PathBuf, Kept) {
    let harness = std::env::temp_dir().join(format!("agents-{named}-{}", std::process::id()));
    let folder = harness.join(FOLDER);
    let _ = fs::remove_dir_all(&harness);
    fs::create_dir_all(folder.join(".writing")).expect("the folder is made");
    let orchestrators = harness.join("quest-workflow").join("orchestrators.json");
    (folder, Kept::beside(&orchestrators))
}

/// A file as the measure writes one `days` before the contract's
/// moment, the tide cell's quest read whole with `count` changes live.
fn live(count: i64, days: i64) -> String {
    let live: Vec<Value> = (0..count).map(|at| change("reef#1", at, None)).collect();
    let mut file = file(json!({"live": live}));
    file["at"] = json!(contract::now_ms() - days * DAY_MS);
    file.to_string()
}

/// What the tide cell's row says at its right, read from `kept`.
fn said_of(kept: &Kept) -> String {
    let inputs = contract::inputs();
    let under = ("cell/TIDE01", "row:cell/TIDE01:spend");
    let asked = Asked {
        quest: Some(QUEST),
        now_ms: contract::now_ms(),
        sharing: false,
    };
    let rows = rows(&inputs.words.places, kept, &asked, under);
    saids(&rows[0]).join(" \u{b7} ")
}

#[test]
fn the_newest_file_of_today_or_yesterday_that_is_the_measures_is_read() {
    let (folder, kept) = measures("delivered-newest");
    let (today, yesterday) = (day_file(&folder, 0), day_file(&folder, 1));
    let mut read = vec![said_of(&kept)];
    written(&yesterday, &live(1, 1), 100);
    read.push(said_of(&kept));
    written(&today, &live(2, 0), 100);
    read.push(said_of(&kept));
    written(&today, &live(5, 0).replace("\"v\":2", "\"v\":1"), 300);
    read.push(said_of(&kept));
    written(&today, "{\"v\":2,", 400);
    read.push(said_of(&kept));
    // A file the measure could have written, but for the room after it.
    let room = usize::try_from(LARGEST).expect("a size");
    written(&today, &format!("{}{}", live(6, 0), " ".repeat(room)), 500);
    read.push(said_of(&kept));
    // A link where the day's file should be, to a file that reads.
    let other = folder.join("other.json");
    written(&other, &live(7, 0), 600);
    fs::remove_file(&today).expect("the file goes");
    std::os::unix::fs::symlink(&other, &today).expect("the link is laid");
    read.push(said_of(&kept));
    let followed = taken(&today).map_err(|why| why.raw_os_error());
    fs::remove_file(&yesterday).expect("the file goes");
    read.push(said_of(&kept));
    let _ = fs::remove_dir_all(folder.parent().expect("the harness's folder"));
    assert_eq!(
        read,
        [
            "\u{2026}", "1 live", "2 live", "1 live", "1 live", "1 live", "1 live", "\u{2026}"
        ],
        "no file, nothing said; yesterday's; today's over it; then a today's of the first \
         version, one cut short, one past the largest read and a link each leave \
         yesterday's standing, until that is gone too"
    );
    assert_eq!(
        followed.map(|file| file.is_ok()),
        Err(Some(libc::ELOOP)),
        "a link laid between the look and the read isn't followed either"
    );
}

#[test]
fn a_file_of_some_mebibytes_is_the_measures_to_read() {
    let (folder, kept) = measures("delivered-large");
    // The measure's file passed a megabyte at 1,467 quests, having
    // near doubled in a day: four mebibytes were days away.
    let room = " ".repeat(5 * 1024 * 1024);
    written(&day_file(&folder, 0), &format!("{}{room}", live(6, 0)), 100);
    let read = said_of(&kept);
    let _ = fs::remove_dir_all(folder.parent().expect("the harness's folder"));
    assert_eq!(
        read, "6 live",
        "a file of five mebibytes is read, well short of the largest"
    );
}

#[test]
fn a_file_is_read_again_only_once_its_moment_or_its_length_has_changed() {
    let (folder, kept) = measures("delivered-kept");
    let today = day_file(&folder, 0);
    let opened = |file: String| file.replace("\"open\":0", "\"open\":7");
    let mut read = Vec::new();
    written(&today, &live(3, 0), 200);
    read.push(said_of(&kept));
    // Other words of the same length, written at the same moment: as
    // far as the look can tell, the file read already.
    written(&today, &opened(live(3, 0)), 200);
    read.push(said_of(&kept));
    written(&today, &live(4, 0), 200);
    read.push(said_of(&kept));
    written(&today, &opened(live(4, 0)), 250);
    read.push(said_of(&kept));
    let _ = fs::remove_dir_all(folder.parent().expect("the harness's folder"));
    assert_eq!(
        read,
        ["3 live", "3 live", "4 live", "4 live \u{b7} 7 open"],
        "the same moment and length is the file already read; another length at that \
         moment, and the same length at another, are each read again"
    );
}

/// What the case's thread journalled, each line from where it says why.
fn journalled() -> Vec<String> {
    let why = |line: &String| line.split("isn't read: ").nth(1).map(str::to_owned);
    JOURNALLED.with_borrow(|lines| lines.iter().filter_map(why).collect())
}

#[test]
fn a_file_seen_and_not_read_is_journalled_with_why_once_a_write() {
    let (folder, kept) = measures("delivered-journalled");
    let today = day_file(&folder, 0);
    let mut read = Vec::new();
    written(&today, &live(5, 0).replace("\"v\":2", "\"v\":1"), 100);
    read.extend([said_of(&kept), said_of(&kept)]);
    written(&today, "{\"v\":2,", 200);
    read.extend([said_of(&kept), said_of(&kept)]);
    fs::remove_file(&today).expect("the file goes");
    let made = std::process::Command::new("mkfifo").arg(&today).status();
    assert!(
        made.is_ok_and(|made| made.success()),
        "a pipe is laid where the day's file should be"
    );
    read.extend([said_of(&kept), said_of(&kept)]);
    // Nobody writes to it: an open that waited would wait for good.
    let opened = taken(&today).map_err(|why| why.kind());
    let _ = fs::remove_dir_all(folder.parent().expect("the harness's folder"));
    assert_eq!(
        (read, journalled(), opened),
        (
            vec!["\u{2026}".to_owned(); 6],
            vec![
                "it is of a version this doesn't read".to_owned(),
                "it isn't JSON".to_owned(),
                "it is no plain file".to_owned(),
            ],
            Ok(Err("it is no plain file")),
        ),
        "each is passed over at both askings and journalled at the first alone; a pipe \
         put there between the look and the read opens at once and is refused"
    );
}

#[test]
fn a_file_that_couldnt_be_read_is_asked_for_again_and_journalled_once() {
    use std::os::unix::fs::PermissionsExt;
    let (folder, kept) = measures("delivered-unreadable");
    let today = day_file(&folder, 0);
    written(&today, &live(2, 0), 100);
    let allowed = |mode| {
        let held = File::options().write(true).open(&today);
        let mode = fs::Permissions::from_mode(mode);
        fs::set_permissions(&today, mode).expect("its mode is set");
        drop(held);
    };
    allowed(0o000);
    // Root reads whatever its mode: nothing fails to read for it.
    let shut = File::open(&today).is_err();
    let mut read = vec![said_of(&kept), said_of(&kept)];
    // The mode alone changed: its written time and its length stand.
    allowed(0o644);
    read.push(said_of(&kept));
    let told = journalled().len();
    let _ = fs::remove_dir_all(folder.parent().expect("the harness's folder"));
    assert!(
        !shut || (read == ["\u{2026}", "\u{2026}", "2 live"] && told == 1),
        "a file that can't be opened says nothing at each asking, is journalled at the \
         first alone, and is read once it can be: {read:?}, {told} journalled"
    );
}
