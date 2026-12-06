use super::*;
use crate::measure::NAMED;

#[test]
fn a_folder_owned_but_holding_no_file_is_astray() {
    let folders: BTreeMap<String, String> = [
        ("modules/net", "someone"),
        ("modules/ne", "a typo"),
        ("modules/gone", "another"),
        ("modules/net/switch", "a third"),
        (
            "modules/odd:name",
            "a fourth, whose entries by_owner cuts at the colon",
        ),
        ("", "a fifth, given the empty folder"),
    ]
    .into_iter()
    .map(|(folder, whose)| (folder.to_owned(), whose.to_owned()))
    .collect();
    let paths = [
        "modules/net/home.nix".to_owned(),
        "modules/net/switch/main.rs".to_owned(),
        "modules/gone.nix".to_owned(),
        "modules/odd:name/home.nix".to_owned(),
    ];
    assert_eq!(
        astray(&folders, &paths),
        ["", "modules/gone", "modules/ne", "modules/odd:name"],
        "a folder by_owner gives entries to was called astray, or one it gives none wasn't"
    );
}

fn figures(each: &[(&str, &'static str, f64)]) -> BTreeMap<String, BTreeMap<&'static str, f64>> {
    let mut figures: BTreeMap<String, BTreeMap<&'static str, f64>> = BTreeMap::new();
    for (repo, measure, figure) in each {
        figures
            .entry((*repo).to_owned())
            .or_default()
            .insert(measure, *figure);
    }
    figures
}

fn judged(targets: &[(&str, f64)], owner: Option<&str>) -> Judged {
    Judged {
        targets: targets
            .iter()
            .map(|(measure, figure)| ((*measure).to_owned(), *figure))
            .collect(),
        owner: owner.map(str::to_owned),
        ..Judged::default()
    }
}

/// The hour of `read` and `named`, with no targets or hour before, since
/// the day `earlier` counted by file.
fn since_earlier(
    read: &BTreeMap<String, BTreeMap<&'static str, f64>>,
    named: &BTreeMap<String, BTreeMap<&'static str, Vec<String>>>,
    earlier: &Value,
) -> Value {
    hour(
        "now",
        read,
        named,
        &BTreeMap::new(),
        None,
        Some(earlier),
        &[],
    )
}

/// `records`, each a day's, dated from 24 November 2026 a day apart.
fn dated(records: Vec<Value>) -> Vec<(jiff::civil::Date, Value)> {
    let first = jiff::civil::date(2026, 11, 24);
    records
        .into_iter()
        .zip(0..)
        .map(|(record, after)| (first + jiff::Span::new().days(after), record))
        .collect()
}

fn measure<'a>(hour: &'a Value, repo: &str, measure: &str) -> &'a Value {
    hour["measures"]
        .as_array()
        .expect("no measures")
        .iter()
        .find(|each| each["repo"] == repo && each["measure"] == measure)
        .unwrap_or_else(|| panic!("{repo}'s {measure} wasn't in the hour"))
}

#[test]
fn each_measure_says_its_target_the_hour_before_its_owner_and_files() {
    let read = figures(&[
        ("core", "long-files", 98.0),
        ("core", "suppressions", 487.0),
    ]);
    let named = BTreeMap::from([(
        "core".to_owned(),
        BTreeMap::from([(
            "long-files",
            (0..30).map(|n| format!("f{n}.rs")).collect::<Vec<_>>(),
        )]),
    )]);
    let mut core = judged(&[("long-files", 96.0)], Some("someone"));
    core.owners
        .insert("suppressions".to_owned(), "another".to_owned());
    let judged = BTreeMap::from([("core".to_owned(), core)]);
    let before = json!({"at": "then", "measures": [
        {"repo": "core", "measure": "long-files", "now": 97.0},
    ]});
    let hour = hour("now", &read, &named, &judged, Some(&before), None, &[]);
    assert_eq!(hour["at"], "now", "the hour didn't say when it was read");
    let long = measure(&hour, "core", "long-files");
    assert_eq!(
        (&long["now"], &long["target"], &long["was"], &long["owner"]),
        (&json!(98.0), &json!(96.0), &json!(97.0), &json!("someone")),
        "a measure's figure, target, hour before or owner was lost: {long}"
    );
    assert_eq!(
        long["files"].as_array().map(Vec::len),
        Some(FILES),
        "the hour didn't name the first of a measure's files: {long}"
    );
    let suppressions = measure(&hour, "core", "suppressions");
    assert_eq!(
        (&suppressions["target"], &suppressions["was"]),
        (&Value::Null, &Value::Null),
        "a measure with no target or no hour before wasn't said as none: {suppressions}"
    );
    assert_eq!(
        suppressions["owner"], "another",
        "a measure's own owner didn't come before its repository's"
    );
    assert_eq!(
        suppressions["files"],
        json!([]),
        "a measure naming nothing didn't say so"
    );
}

#[test]
fn a_measure_a_read_left_out_is_in_the_hour_with_why_and_no_figure() {
    let read = figures(&[
        ("core", "edit-to-merge", 40.0),
        ("core", "shared-files", 2.0),
    ]);
    let mut core = judged(&[("edit-to-merge", 30.0)], Some("someone"));
    core.owners
        .insert("files-per-change".to_owned(), "another".to_owned());
    let judged = BTreeMap::from([("core".to_owned(), core)]);
    let mut hour = hour("now", &read, &BTreeMap::new(), &judged, None, None, &[]);
    let worst = hour["worst"].clone();
    let left = BTreeMap::from([
        (
            "core".to_owned(),
            BTreeMap::from([
                (
                    "files-per-change",
                    "its week unread: git said no".to_owned(),
                ),
                ("shared-files", "said of a measure that was read".to_owned()),
            ]),
        ),
        (
            "unjudged".to_owned(),
            BTreeMap::from([("tf-invalid", "terraform: not found".to_owned())]),
        ),
    ]);
    unread(&mut hour, &left, &judged);
    assert_eq!(
        measure(&hour, "core", "files-per-change"),
        &json!({"repo": "core", "measure": "files-per-change", "now": null,
            "owner": "another", "unread": "its week unread: git said no"}),
        "a measure left out wasn't said with why, its own owner and no figure"
    );
    assert_eq!(
        measure(&hour, "unjudged", "tf-invalid"),
        &json!({"repo": "unjudged", "measure": "tf-invalid", "now": null,
            "owner": null, "unread": "terraform: not found"}),
        "a measure left out of a repository nothing judges wasn't said"
    );
    let shared: Vec<&Value> = hour["measures"]
        .as_array()
        .expect("no measures")
        .iter()
        .filter(|each| each["measure"] == "shared-files")
        .collect();
    assert_eq!(
        shared.len(),
        1,
        "a measure the hour read was said again as unread: {shared:?}"
    );
    assert_eq!(shared[0]["now"], json!(2.0), "its figure was lost");
    assert_eq!(
        (
            hour["worst"].clone(),
            hour["measures"].as_array().map(Vec::len)
        ),
        (worst, Some(4)),
        "an unread measure moved the worst, or the hour holds more than was read and left"
    );
}

#[test]
fn the_worst_is_furthest_past_its_target_for_its_size() {
    // 7,227 lines past 7,000 is 3% over; 43 tests past 21 is double.
    let read = figures(&[
        ("core", "duplicated-lines", 7227.0),
        ("core", "quarantined-tests", 43.0),
        ("core", "suppressions", 900.0),
        ("pi", "long-files", 1.0),
    ]);
    let judged = BTreeMap::from([
        (
            "core".to_owned(),
            judged(
                &[("duplicated-lines", 7000.0), ("quarantined-tests", 21.0)],
                None,
            ),
        ),
        ("pi".to_owned(), judged(&[("long-files", 0.0)], None)),
    ]);
    let hour = hour("now", &read, &BTreeMap::new(), &judged, None, None, &[]);
    assert_eq!(
        (&hour["worst"]["repo"], &hour["worst"]["measure"]),
        (&json!("core"), &json!("quarantined-tests")),
        "the worst wasn't the measure furthest past its target: {}",
        hour["worst"]
    );
    assert_eq!(
        hour["worst"]["owner"],
        Value::Null,
        "a measure no one owns was given an owner"
    );
}

#[test]
fn a_stray_owner_is_held_to_none_unless_a_target_is_set() {
    let read = figures(&[
        ("core", STRAY_OWNERS, 1.0),
        ("pi", STRAY_OWNERS, 0.0),
        ("set", STRAY_OWNERS, 1.0),
    ]);
    let judged = BTreeMap::from([("set".to_owned(), judged(&[(STRAY_OWNERS, 2.0)], None))]);
    let hour = hour("now", &read, &BTreeMap::new(), &judged, None, None, &[]);
    let targets = ["core", "pi", "set"].map(|repo| &measure(&hour, repo, STRAY_OWNERS)["target"]);
    assert_eq!(
        targets,
        [&json!(0.0), &json!(0.0), &json!(2.0)],
        "a stray owner wasn't held to none, or a target set for it was lost"
    );
    assert_eq!(
        (&hour["worst"]["repo"], &hour["worst"]["measure"]),
        (&json!("core"), &json!(STRAY_OWNERS)),
        "a stray owner with no target set wasn't the worst: {}",
        hour["worst"]
    );
}

#[test]
fn no_measure_is_worst_when_none_is_past_its_target() {
    let read = figures(&[
        ("core", "long-files", 96.0),
        ("core", "suppressions", 900.0),
    ]);
    let judged = BTreeMap::from([("core".to_owned(), judged(&[("long-files", 96.0)], None))]);
    let hour = hour("now", &read, &BTreeMap::new(), &judged, None, None, &[]);
    assert_eq!(
        hour["worst"],
        Value::Null,
        "a measure at its target, or with none, was called the worst"
    );
}

#[test]
fn an_hour_before_that_cant_be_read_leaves_was_unsaid() {
    let read = figures(&[("core", "long-files", 96.0)]);
    let before = json!({"measures": "not a list"});
    let hour = hour(
        "now",
        &read,
        &BTreeMap::new(),
        &BTreeMap::new(),
        Some(&before),
        None,
        &[],
    );
    assert_eq!(
        measure(&hour, "core", "long-files")["was"],
        Value::Null,
        "an hour before out of shape gave a figure"
    );
}

#[test]
fn what_a_file_gained_since_the_day_before_is_named_first() {
    let read = figures(&[("core", "suppressions", 4.0), ("core", "tf-invalid", 1.0)]);
    let named = BTreeMap::from([(
        "core".to_owned(),
        BTreeMap::from([
            (
                "suppressions",
                ["a.sh:3", "b.rs:4", "b.rs:9", "c.py:2"]
                    .map(str::to_owned)
                    .to_vec(),
            ),
            ("tf-invalid", vec!["ws: Missing provider".to_owned()]),
        ]),
    )]);
    let earlier = json!({"core": {"suppressions": {"a.sh": 1, "b.rs": 1}, "tf-invalid": 3}});
    let hour = since_earlier(&read, &named, &earlier);
    assert_eq!(
        measure(&hour, "core", "suppressions")["files"],
        json!(["b.rs:4", "b.rs:9", "c.py:2", "a.sh:3"]),
        "what files gained since the day before wasn't named first, in order"
    );
    assert_eq!(
        measure(&hour, "core", "tf-invalid")["files"],
        json!(["ws: Missing provider"]),
        "an earlier record out of shape lost a measure's files"
    );
}

#[test]
fn a_file_past_the_days_named_is_named_first_when_it_gained() {
    let read = figures(&[("core", "suppressions", 251.0)]);
    let mut every: Vec<String> = (0..250).map(|line| format!("a.rs:{line}")).collect();
    every.push("z.rs:1".to_owned());
    let named = BTreeMap::from([("core".to_owned(), BTreeMap::from([("suppressions", every)]))]);
    let earlier = json!({"core": {"suppressions": {"a.rs": 250}}});
    let hour = since_earlier(&read, &named, &earlier);
    assert_eq!(
        measure(&hour, "core", "suppressions")["files"][0],
        "z.rs:1",
        "a file past the first {NAMED} names wasn't named first when it gained"
    );
}

#[test]
fn each_gained_entry_goes_to_the_owner_of_its_deepest_folder() {
    let read = figures(&[("core", "suppressions", 5.0)]);
    let entries = [
        "modules/net/a.rs:1",
        "modules/net/switch/b.py:2",
        "modules/netting.rs:3",
        "c.sh:4",
        "old.rs:5",
    ];
    let named = BTreeMap::from([(
        "core".to_owned(),
        BTreeMap::from([("suppressions", entries.map(str::to_owned).to_vec())]),
    )]);
    let mut core = judged(&[], Some("me"));
    core.folders = BTreeMap::from([
        ("modules/net".to_owned(), "net".to_owned()),
        ("modules/net/switch".to_owned(), "switch".to_owned()),
    ]);
    let judged = BTreeMap::from([("core".to_owned(), core)]);
    let earlier = json!({"core": {"suppressions": {"old.rs": 1}}});
    let hour = hour("now", &read, &named, &judged, None, Some(&earlier), &[]);
    assert_eq!(
        measure(&hour, "core", "suppressions")["by_owner"],
        json!({
            "net": ["modules/net/a.rs:1"],
            "switch": ["modules/net/switch/b.py:2"],
            "me": ["modules/netting.rs:3", "c.sh:4"],
        }),
        "a gained entry wasn't given to its deepest folder's owner, or the measure's"
    );
}

#[test]
fn with_no_counts_the_day_before_no_owner_is_given_entries() {
    let read = figures(&[("core", "suppressions", 1.0)]);
    let named = BTreeMap::from([(
        "core".to_owned(),
        BTreeMap::from([("suppressions", vec!["a.rs:1".to_owned()])]),
    )]);
    let judged = BTreeMap::from([("core".to_owned(), judged(&[], Some("me")))]);
    let hour = hour("now", &read, &named, &judged, None, None, &[]);
    assert_eq!(
        measure(&hour, "core", "suppressions").get("by_owner"),
        None,
        "entries were given owners with nothing to say what they gained"
    );
}

/// A change a merges' measure names, placed by `files`, its own figure
/// `own`.
fn change(entry: &str, own: f64, files: &[&str]) -> Named {
    Named {
        entry: entry.to_owned(),
        own: Some(own),
        files: files.iter().map(|file| (*file).to_owned()).collect(),
    }
}

/// A change goes to whoever holds most of the files that place it, the
/// measure's owner where two hold as many or no folder holds them, and
/// only when it is itself past the measure's target; a shared file to
/// its folder's owner though it gained nothing. The worst says the same,
/// and with no owner to name an entry is left out.
#[test]
fn a_merges_entry_goes_to_whoever_holds_most_of_what_places_it() {
    let (net, shell) = ("modules/net/a.rs", "modules/shell/a.qml");
    let wide = vec![
        change(
            "aaa Shell: 8 of 9 files",
            8.0,
            &[shell, "modules/shell/b.qml", net],
        ),
        change("bbb Even: 6 of 6 files", 6.0, &[shell, net]),
        change(
            "ccc Loose: 5 of 5 files",
            5.0,
            &["flake.nix", net, "lib.nix"],
        ),
        change(
            "ddd Net: 5 of 7 files",
            5.0,
            &[net, "modules/net/b.rs", "x.rs"],
        ),
        change("eee Narrow: 4 of 4 files", 4.0, &[net]),
    ];
    let shared = vec![Named {
        entry: format!("{net}: 7 of 9 changes"),
        own: None,
        files: vec![net.to_owned()],
    }];
    let entries =
        |named: &[Named]| -> Vec<String> { named.iter().map(|one| one.entry.clone()).collect() };
    let named = BTreeMap::from([
        (
            "core".to_owned(),
            BTreeMap::from([
                ("files-per-change", entries(&wide)),
                ("shared-files", entries(&shared)),
            ]),
        ),
        (
            "lone".to_owned(),
            BTreeMap::from([("shared-files", entries(&shared))]),
        ),
    ]);
    let by_files = BTreeMap::from([
        (
            "core".to_owned(),
            BTreeMap::from([("files-per-change", wide), ("shared-files", shared.clone())]),
        ),
        (
            "lone".to_owned(),
            BTreeMap::from([("shared-files", shared)]),
        ),
    ]);
    let read = figures(&[
        ("core", "files-per-change", 5.0),
        ("core", "shared-files", 1.0),
        ("lone", "shared-files", 1.0),
    ]);
    let mut core = judged(
        &[("files-per-change", 4.0), ("shared-files", 0.0)],
        Some("me"),
    );
    core.folders = BTreeMap::from([
        ("modules/net".to_owned(), "net".to_owned()),
        ("modules/shell".to_owned(), "shell".to_owned()),
    ]);
    let judged = BTreeMap::from([("core".to_owned(), core)]);
    // The day before held the shared file, so nothing of it gained,
    // and no change, so each gained under a name no folder holds.
    let earlier = json!({"core": {"files-per-change": {}, "shared-files": {net: 1}}});
    let mut hour = hour("now", &read, &named, &judged, None, Some(&earlier), &[]);
    placed(&mut hour, &by_files, &judged);
    assert_eq!(
        measure(&hour, "core", "files-per-change")["by_owner"],
        json!({
            "shell": ["aaa Shell: 8 of 9 files"],
            "me": ["bbb Even: 6 of 6 files", "ccc Loose: 5 of 5 files"],
            "net": ["ddd Net: 5 of 7 files"],
        }),
        "a change past the target wasn't given to whoever holds most of its files, or one \
         within it was said"
    );
    let to_net = json!({"net": [format!("{net}: 7 of 9 changes")]});
    assert_eq!(
        (
            &measure(&hour, "core", "shared-files")["by_owner"],
            &hour["worst"]["measure"],
            &hour["worst"]["by_owner"],
            &measure(&hour, "lone", "shared-files")["by_owner"],
        ),
        (&to_net, &json!("shared-files"), &to_net, &json!({})),
        "a shared file that gained nothing wasn't its folder's owner's, the worst didn't \
         say so too, or one with no owner to name was given to somebody"
    );
}

#[test]
fn a_figure_held_two_days_running_is_the_lowest_held() {
    let days = |each: &[Option<f64>]| {
        dated(
            each.iter()
                .map(|figure| figure.map_or(json!({}), |f| json!({"core": {"long-files": f}})))
                .collect(),
        )
    };
    let cases = [
        (
            days(&[Some(10.0), Some(10.0), Some(0.0), Some(0.0)]),
            Some(0.0),
        ),
        (
            days(&[Some(10.0), Some(0.0), Some(10.0), Some(0.0)]),
            Some(10.0),
        ),
        (days(&[Some(9.0), None, Some(3.0)]), None),
        (days(&[Some(4.0)]), None),
    ];
    for (given, lowest) in cases {
        assert_eq!(
            held(&given, None, "core", "long-files"),
            lowest,
            "the lowest held two records running wasn't found in {given:?}"
        );
    }
}

#[test]
fn a_target_ratchets_down_to_what_was_held_but_not_a_merges_figure() {
    let read = figures(&[
        ("dots", "duplicated-lines", 3.0),
        ("dots", "edit-to-merge", 3.0),
    ]);
    let set = judged(&[("duplicated-lines", 10.0), ("edit-to-merge", 10.0)], None);
    let judged = BTreeMap::from([("dots".to_owned(), set)]);
    let day = json!({"dots": {"duplicated-lines": 0.0, "edit-to-merge": 1.0}});
    let hour = hour(
        "now",
        &read,
        &BTreeMap::new(),
        &judged,
        None,
        None,
        &dated(vec![day.clone(), day]),
    );
    let lines = measure(&hour, "dots", "duplicated-lines");
    assert_eq!(
        (&lines["target"], &lines["set"]),
        (&json!(0.0), &json!(10.0)),
        "the target wasn't ratcheted to what was held, beside the one set"
    );
    assert_eq!(
        hour["worst"]["measure"], "duplicated-lines",
        "a figure past its ratcheted target wasn't the worst"
    );
    let merges = measure(&hour, "dots", "edit-to-merge");
    assert_eq!(
        (&merges["target"], merges.get("set")),
        (&json!(10.0), None),
        "a merges figure was ratcheted"
    );
}

#[test]
fn a_target_set_on_a_day_ratchets_only_by_the_records_from_then() {
    let read = figures(&[
        ("core", "duplicated-lines", 10761.0),
        ("core", "suppressions", 565.0),
    ]);
    let mut core = judged(
        &[("duplicated-lines", 10761.0), ("suppressions", 564.0)],
        None,
    );
    core.set_on.insert(
        "duplicated-lines".to_owned(),
        jiff::civil::date(2026, 11, 27),
    );
    let judged = BTreeMap::from([("core".to_owned(), core)]);
    // 24 to 27 November, lower before the 27th, the day it was set.
    let day = |lines: f64| json!({"core": {"duplicated-lines": lines, "suppressions": 539.0}});
    let days = dated(vec![day(10598.0), day(10598.0), day(10650.0), day(10761.0)]);
    let target = |days: &[(jiff::civil::Date, Value)], measure: &str| {
        let hour = hour("now", &read, &BTreeMap::new(), &judged, None, None, days);
        hour_target(&hour, measure)
    };
    assert_eq!(
        target(&days, "duplicated-lines"),
        json!(10761.0),
        "a target set on a day was undercut by the records before it"
    );
    assert_eq!(
        target(&days, "suppressions"),
        json!(539.0),
        "a target with no day set wasn't ratcheted by every record"
    );
    // Then lower on the set day itself and the day after, which a
    // ratchet keeps, the set day's record among those it reads.
    let mut lower = days[..3].to_vec();
    lower.push((jiff::civil::date(2026, 11, 27), day(10700.0)));
    lower.push((jiff::civil::date(2026, 11, 28), day(10700.0)));
    assert_eq!(
        target(&lower, "duplicated-lines"),
        json!(10700.0),
        "a figure held lower from the day it was set, that day's own record \
         among them, didn't lower its target"
    );
}

fn hour_target(hour: &Value, measure_named: &str) -> Value {
    measure(hour, "core", measure_named)["target"].clone()
}

#[test]
fn a_note_is_said_only_on_the_measure_it_names() {
    let read = figures(&[("dots", "suppressions", 9.0), ("dots", "long-files", 9.0)]);
    let mut set = judged(&[("suppressions", 9.0)], None);
    set.notes
        .insert("suppressions".to_owned(), "held where it is".to_owned());
    let judged = BTreeMap::from([("dots".to_owned(), set)]);
    let hour = hour("now", &read, &BTreeMap::new(), &judged, None, None, &[]);
    assert_eq!(
        (
            measure(&hour, "dots", "suppressions").get("note"),
            measure(&hour, "dots", "long-files").get("note"),
        ),
        (Some(&json!("held where it is")), None),
        "a note was lost, or said on a measure it doesn't name"
    );
}
