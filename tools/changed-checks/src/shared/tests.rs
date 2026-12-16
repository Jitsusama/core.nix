use super::*;
use crate::scratch::Scratch;

const EIGHT_MINUTES: Duration = Duration::from_mins(8);

#[test]
fn a_keep_begun_a_while_ago_is_waited_for_what_is_left_of_a_keeps_time() {
    assert_eq!(
        left_to_wait(1000, 1030, EIGHT_MINUTES),
        (30, Some(Duration::from_secs(450)))
    );
}

#[test]
fn a_keep_begun_as_long_ago_as_one_takes_is_not_waited_for() {
    assert_eq!(left_to_wait(1000, 1480, EIGHT_MINUTES), (480, None));
    assert_eq!(left_to_wait(1000, 4600, EIGHT_MINUTES), (3600, None));
}

#[test]
fn a_mark_from_a_clock_ahead_reads_as_begun_now() {
    assert_eq!(
        left_to_wait(1090, 1000, EIGHT_MINUTES),
        (0, Some(EIGHT_MINUTES))
    );
}

#[test]
fn what_is_laid_takes_its_name_whole_and_leaves_nothing_beside_it() {
    let folder = Scratch::new("shared-laid");

    laid(&folder, "abc-x86_64-linux.json", "{}").expect("laid");

    let held: Vec<String> = std::fs::read_dir(&*folder)
        .expect("the folder, made")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(held, ["abc-x86_64-linux.json"]);
    assert_eq!(
        std::fs::read_to_string(folder.join("abc-x86_64-linux.json")).expect("read"),
        "{}"
    );
}

#[test]
fn a_mark_is_named_for_its_base_and_system_beside_the_records() {
    assert_eq!(
        mark(Path::new("/cache"), "abc", "x86_64-linux"),
        Path::new("/cache/changed-checks/abc-x86_64-linux.coming")
    );
}
