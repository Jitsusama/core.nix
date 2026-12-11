//! layout.rs's cases, kept beside it so the layout reads whole in one file: each lays an
//! answer as the desktop gives it in a room of so many cells and reads the lines back.

use super::*;
fn plain() -> Look {
    Look::plain()
}

fn words() -> Words {
    Words::from_value(
        &serde_json::from_str(r#"{"terminal":{"waiting":"\u2026"},"field":{"home":"Home"}}"#)
            .expect("parses"),
    )
}

fn laid(json: &str, across: usize) -> String {
    shown(
        &serde_json::from_str(json).expect("the answer parses"),
        &plain(),
        Room(across),
        &words(),
        false,
    )
}

fn with_drawers(json: &str, across: usize) -> String {
    shown(
        &serde_json::from_str(json).expect("the answer parses"),
        &plain(),
        Room(across),
        &words(),
        true,
    )
}

const HOME: &str = r#"{"in":[],"path":[],"row":null,"rows":[
    {"id":"on","name":"Now","glyph":"\u25c8","hue":"voice","count":"2 need you"},
    {"id":"computer","name":"Machine","glyph":"\u25c6","hue":"machine",
     "count":"Disk \u00b7 Power \u00b7 Sound"},
    {"id":"disk","name":"Disk","glyph":"\u25c6","side":"412 GB free \u00b7 nvme0n1"}]}"#;

#[test]
fn home_lists_its_rows_their_sides_in_one_column() {
    assert_eq!(
        laid(HOME, 100),
        "Home\n\n\
         \u{25c8} Now  2 need you\n\
         \u{25c6} Machine  Disk \u{b7} Power \u{b7} Sound\n\
         \u{25c6} Disk    412 GB free \u{b7} nvme0n1\n"
    );
}

#[test]
fn what_find_typed_heads_what_it_found() {
    assert_eq!(
        laid(
            r#"{"found":"reviews","in":[],"path":[],"row":null,"rows":[
                {"id":"caught:jsama/tern#12","name":"Review asked on jsama/tern#12",
                 "glyph":"\u25c6","side":"asked on GitHub"}]}"#,
            100
        ),
        "reviews\n\n\u{25c6} Review asked on jsama/tern#12  asked on GitHub\n"
    );
}

#[test]
fn a_row_from_outside_stays_on_its_line() {
    assert_eq!(
        laid(
            r#"{"found":"reviews","in":[],"path":[],"row":null,"rows":[
                {"id":"notice:1","name":"reviews\n\u25c6 Review evil/x#1",
                 "glyph":"\n\u25c6","count":"1\nmore","side":"asked\nof you"}]}"#,
            100
        ),
        "reviews\n\n \u{25c6} reviews \u{25c6} Review evil/x#1  1 more  asked of you\n"
    );
}

#[test]
fn a_count_gives_way_first_then_a_side_by_whole_items() {
    assert_eq!(
        laid(HOME, 24),
        "Home\n\n\
         \u{25c8} Now  2 need you\n\
         \u{25c6} Machine  Disk \u{b7} Power\n\
         \u{25c6} Disk       412 GB free\n"
    );
}

// Now's row read as nothing at its right on 2026-12-11 while three
// sessions needed Joel: its one long item gave way whole. The row is as
// tests/showing.qml reads Showing.shaped saying it.
const WAITING: &str = r#"{"in":[],"path":[],"row":null,"rows":[
    {"id":"on","name":"Now","glyph":"\u25c8","hue":"voice",
     "side":"Chart the Whole Reef needs you \u00b7 2 min \u00b7 1 more",
     "sideItems":[{"said":"Chart the Whole Reef needs you","stays":true,"words":true,"keep":1},
        {"said":"2 min","stays":true,"keep":2},{"said":"1 more","stays":true,"keep":3}]},
    {"id":"disk","name":"Disk","glyph":"\u25c6","side":"412 GB free \u00b7 nvme0n1"}]}"#;

/// One row called Now with this side and these items, laid in `across`
/// cells, its line alone.
fn sided(side: &str, items: &str, across: usize) -> String {
    let row = format!(
        r#"{{"in":[],"path":[],"row":null,"rows":[
            {{"id":"on","name":"Now","side":"{side}","sideItems":{items}}}]}}"#
    );
    let laid = laid(&row, across);
    laid.trim_start_matches("Home\n\n").trim_end().to_string()
}

#[test]
fn a_side_that_stays_is_cut_at_a_whole_word_and_keeps_what_follows() {
    assert_eq!(
        laid(WAITING, 40),
        "Home\n\n\
         \u{25c8} Now  Chart the Whole\u{2026} \u{b7} 2 min \u{b7} 1 more\n\
         \u{25c6} Disk             412 GB free \u{b7} nvme0n1\n",
        "its words give way, never how long or how many more"
    );
    assert_eq!(
        laid(WAITING, 24),
        "Home\n\n\
         \u{25c8} Now    Chart\u{2026} \u{b7} 1 more\n\
         \u{25c6} Disk       412 GB free\n",
        "short of room for all that stays, the least kept goes: how long before how many more"
    );
    assert_eq!(
        laid(WAITING, 13),
        "Home\n\n\u{25c8} Now  1 more\n\u{25c6} Disk\n",
        "how many more wait is said while it fits, even alone"
    );
    assert_eq!(
        laid(WAITING, 12),
        "Home\n\n\u{25c8} Now\n\u{25c6} Disk\n",
        "and nothing only where not even that fits"
    );
}

#[test]
fn a_side_of_one_long_item_is_cut_at_a_whole_word() {
    let one = r#"[{"said":"Chart the Whole Reef needs you","stays":true,"words":true,"keep":1}]"#;
    let side = "Chart the Whole Reef needs you";
    assert_eq!(sided(side, one, 21), "Now  Chart the Whole\u{2026}");
    assert_eq!(sided(side, one, 11), "Now  Chart\u{2026}");
    assert_eq!(sided(side, one, 10), "Now", "its first word is never cut");
}

#[test]
fn a_side_whose_first_word_is_too_long_still_says_what_stays() {
    let items = r#"[{"said":"tern/a-very-long-branch-name-indeed needs you","stays":true,
        "words":true,"keep":1},{"said":"2 min","stays":true,"keep":2},
        {"said":"1 more","stays":true,"keep":3}]"#;
    let side = "tern/a-very-long-branch-name-indeed needs you \u{b7} 2 min \u{b7} 1 more";
    assert_eq!(
        sided(side, items, 40),
        "Now                       2 min \u{b7} 1 more",
        "a row with something waiting never reads as calm while what stays fits"
    );
    assert_eq!(sided(side, items, 12), "Now   1 more");
}

#[test]
fn an_item_that_doesnt_stay_goes_before_one_that_does_wherever_it_stands() {
    // Timers' row in Now, as Timing.nowItems says it either way round.
    let running = r#"[{"said":"3 running"},{"said":"10:00","stays":true}]"#;
    assert_eq!(
        sided("3 running \u{b7} 10:00", running, 14),
        "Now      10:00"
    );
    let rang = r#"[{"said":"rang 03:27","stays":true},{"said":"1 running"}]"#;
    assert_eq!(
        sided("rang 03:27 \u{b7} 1 running", rang, 16),
        "Now   rang 03:27"
    );
    // The least kept of those that may go is the first to.
    let ranked = r#"[{"said":"aa","keep":2},{"said":"bb","keep":1},{"said":"cc","keep":3},
        {"said":"10:00","stays":true}]"#;
    let side = "aa \u{b7} bb \u{b7} cc \u{b7} 10:00";
    assert_eq!(sided(side, ranked, 23), "Now     aa \u{b7} cc \u{b7} 10:00");
    assert_eq!(sided(side, ranked, 17), "Now    cc \u{b7} 10:00");
}

#[test]
fn one_item_that_stays_with_no_words_to_cut_gives_way_as_its_string_does() {
    let paused = r#"[{"said":"paused \u00b7 1:00","stays":true}]"#;
    assert_eq!(sided("paused \u{b7} 1:00", paused, 12), "Now   paused");
}

#[test]
fn a_pipe_has_room_for_every_record_whole_unless_a_width_is_asked_for() {
    let says = || Some(132);
    assert_eq!(Room::from(None, false, says), Room::WHOLE, "a pipe");
    assert_eq!(
        Room::from(Some(60), false, says),
        Room(60),
        "a pipe, a width asked"
    );
    assert_eq!(
        Room::from(Some(60), true, says),
        Room(60),
        "a terminal, a width asked"
    );
    assert_eq!(Room::from(Some(0), true, says), Room(132), "a terminal");
    assert_eq!(
        Room::from(None, true, || None),
        Room(80),
        "a terminal that says none"
    );
    assert_eq!(
        laid(WAITING, Room::WHOLE.0),
        "Home\n\n\
         \u{25c8} Now  Chart the Whole Reef needs you \u{b7} 2 min \u{b7} 1 more\n\
         \u{25c6} Disk                           412 GB free \u{b7} nvme0n1\n",
        "so through a pipe Now's side is said whole"
    );
}

#[test]
fn a_side_whose_items_arent_what_it_says_gives_way_as_any_side() {
    let row = r#"{"in":[],"path":[],"row":null,"rows":[
        {"id":"on","name":"Now","side":"Chart the Reef \u00b7 1 more",
         "sideItems":[{"said":"Another thing","stays":true,"words":true}]}]}"#;
    assert_eq!(laid(row, 19), "Home\n\nNow  Chart the Reef\n");
}

#[test]
fn a_name_is_cut_only_at_a_whole_word() {
    assert_eq!(cut("Sessions to Reopen", 14), "Sessions to\u{2026}");
    assert_eq!(cut("Sessions to Reopen", 5), "Sessions\u{2026}");
    assert_eq!(cut("Disk", 5), "Disk");
}

#[test]
fn a_place_with_no_drawer_heads_its_rows_with_where_it_is() {
    let place = r#"{"in":["Machine","Disk"],"path":["computer","disk"],
        "row":{"id":"computer\u203adisk","name":"Disk","side":"412 GB free"},
        "rows":[{"id":"s","name":"Space","side":"412 GB free"}]}"#;
    assert_eq!(
        laid(place, 80),
        "Machine \u{203a} Disk\n\nSpace  412 GB free\n"
    );
}

#[test]
fn a_place_leaves_its_acts_to_launcher_do() {
    let place = r#"{"in":["Machine","Disk"],"path":["computer","disk"],
        "row":{"id":"computer\u203adisk","name":"Disk"},
        "rows":[{"id":"s","name":"Space","kind":"figure","side":"412 GB free"}],
        "acts":[{"id":"c","name":"Copy","kind":"action"}]}"#;
    assert_eq!(
        laid(place, 80),
        "Machine \u{203a} Disk\n\nSpace  412 GB free\n"
    );
}

#[test]
fn a_row_holding_nothing_says_itself() {
    let row = r#"{"in":["Machine","Uptime"],"path":["a","b"],
        "row":{"id":"a\u203ab","name":"Uptime","side":"2 hours"},"rows":[]}"#;
    assert_eq!(
        laid(row, 80),
        "Machine \u{203a} Uptime\n\nUptime  2 hours\n"
    );
}

#[test]
fn a_drawer_heads_with_its_eyebrow_and_title_then_its_facts() {
    let thing = r#"{"in":["Machine","Disk","nvme0n1"],"path":[],
        "row":{"id":"x","name":"nvme0n1","drawer":{"eyebrow":"Disk","title":"Samsung PM9A1",
          "facts":[{"label":"Size","value":"1 TB"},{"label":"Temperature","value":null},
            {"heading":"Health"},{"label":"Wear","value":"3","qualifier":"%"}],
          "body":"Read and written since it was made."}},
        "rows":[{"id":"y","name":"Copy"}]}"#;
    assert_eq!(
        laid(thing, 80),
        "Disk\nSamsung PM9A1\n\n\
         Size         1 TB\n\
         Temperature  \u{2026}\n\n\
         Health\n\
         Wear         3 %\n\n\
         Read and written since it was made.\n\n\
         Copy\n"
    );
}

#[test]
fn every_drawer_follows_the_rows_two_empty_lines_apart() {
    let place = r#"{"in":["Machine"],"path":["computer"],
        "row":{"id":"computer","name":"Machine"},
        "rows":[{"id":"d","name":"Disk","side":"412 GB free",
            "drawer":{"title":"Disk","facts":[{"label":"Size","value":"1 TB"}]}},
          {"id":"u","name":"Uptime","side":"2 hours"},
          {"id":"p","name":"Power","drawer":{"eyebrow":"Machine","title":"Power",
            "body":"On the charger."}}]}"#;
    assert_eq!(
        with_drawers(place, 80),
        "Machine\n\n\
         Disk  412 GB free\n\
         Uptime    2 hours\n\
         Power\n\n\n\
         Disk\n\n\
         Size  1 TB\n\n\n\
         Machine\nPower\n\n\
         On the charger.\n"
    );
    assert!(
        !laid(place, 80).contains("On the charger."),
        "a row's drawer is laid only where every drawer is asked for"
    );
}

#[test]
fn a_long_value_wraps_under_itself() {
    let thing = r#"{"in":["A"],"path":[],"row":{"id":"a","name":"A","drawer":{"title":"A",
        "facts":[{"label":"Says","value":"one two three four"}]}},"rows":[]}"#;
    assert_eq!(laid(thing, 16), "A\n\nSays  one two\n      three four\n");
}

#[test]
fn labels_too_wide_for_the_room_set_values_under_them() {
    let thing = r#"{"in":["A"],"path":[],"row":{"id":"a","name":"A","drawer":{"title":"A",
        "facts":[{"label":"A long label","value":"1"}]}},"rows":[]}"#;
    assert_eq!(laid(thing, 20), "A\n\nA long label\n  1\n");
}

#[test]
fn words_wrap_at_whole_words_and_never_break_one() {
    assert_eq!(wrapped("one two three", 7), vec!["one two", "three"]);
    assert_eq!(wrapped("unbreakable", 4), vec!["unbreakable"]);
    // One measure reads whole, wherever the room ends; an item with a
    // line's room breaks at its dot instead.
    let modes = "1 \u{b7} preferred 1272 \u{d7} 768 at 60 Hz";
    for room in [20, 22, 27] {
        assert_eq!(
            wrapped(modes, room),
            vec!["1 \u{b7} preferred", "1272 \u{d7} 768 at 60 Hz"],
            "at {room}"
        );
    }
    assert_eq!(
        wrapped(modes, 29),
        vec!["1", "preferred 1272 \u{d7} 768 at 60 Hz"]
    );
}

#[test]
fn a_run_gives_way_at_its_dots_first_and_the_dot_goes_with_the_break() {
    assert_eq!(
        wrapped("one two \u{b7} three four \u{b7} five", 18),
        vec!["one two", "three four \u{b7} five"]
    );
    let wrapped_lines = wrapped("a \u{b7} bb \u{b7} ccc \u{b7} dddd \u{b7} eeeee", 9);
    assert_eq!(wrapped_lines, vec!["a \u{b7} bb", "ccc", "dddd", "eeeee"]);
    assert!(
        wrapped_lines
            .iter()
            .all(|line| !line.starts_with('\u{b7}') && !line.ends_with('\u{b7}')),
        "no line ends or starts on a dot: {wrapped_lines:?}"
    );
    assert_eq!(
        wrapped("one \u{b7} two three four five six", 14),
        vec!["one \u{b7} two", "three four", "five six"]
    );
    assert_eq!(wrapped("", 4), vec![""]);
}
