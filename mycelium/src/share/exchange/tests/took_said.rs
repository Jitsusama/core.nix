//! The line of the files an end takes from its worker, said once a
//! minute a link at the most: the first as it is taken, the rest of
//! the minute as how many once the minute has passed.

use std::time::Duration;

use super::super::rests::ahead_here;
use super::*;

/// The time an end goes between two such lines at the least.
const MINUTE: Duration = Duration::from_secs(60);

/// The lines said since the log held `before` that say a file, or
/// files, were taken from tern.
fn took_since(before: usize) -> Vec<String> {
    let said = crate::lines::said();
    let took = |line: &&String| line.starts_with("took ") && line.contains(" from tern");
    said.iter().skip(before).filter(took).cloned().collect()
}

#[test]
fn files_taken_inside_a_minute_say_one_line_and_at_the_minute_how_many_more() {
    let (skiff, tern, mut near, mut far) = given_to_a_worker(false);
    let before = crate::lines::said().len();
    let names = ["one.md", "two.md", "three.md", "four.md", "five.md"];
    for name in names {
        tern.write(&format!("attachments/{name}"), "a line\n");
    }
    talk(&mut near, &mut far);
    for name in names {
        assert_eq!(
            skiff.read(&format!("attachments/{name}")).as_deref(),
            Some("a line\n"),
            "{name} is taken"
        );
    }
    let took = took_since(before);
    assert_eq!(
        took.len(),
        1,
        "five files taken inside a minute say one line: {took:?}"
    );
    let first = took.first().map_or("", String::as_str);
    assert!(
        first.ends_with(&format!(
            " of {QUEST} from tern, a worker given it to write"
        )),
        "and it names one file, as a file taken alone is named: {first}"
    );

    near.look().expect("it looks");
    assert_eq!(
        took_since(before).len(),
        1,
        "a look inside the minute says nothing of the other four"
    );

    ahead_here(MINUTE);
    near.look().expect("it looks");
    let took = took_since(before);
    assert_eq!(
        took.len(),
        2,
        "the minute over, a look says the rest: {took:?}"
    );
    let rest = took.last().map_or("", String::as_str);
    assert!(
        rest.starts_with("took 4 files from tern since this end last said what it took, "),
        "as how many they were: {rest}"
    );
    assert!(
        rest.ends_with(&format!(
            " of {QUEST}, tern being a worker given it to write"
        )),
        "with the first of them named: {rest}"
    );

    ahead_here(MINUTE);
    near.look().expect("it looks");
    assert_eq!(
        took_since(before).len(),
        2,
        "and what was said is said no more"
    );
}

// A day's journal is kept in parts, so an entry lays a part and not
// the whole day. A worker given the quest only to read has its own
// journal taken and no other file: a part read as another file
// stays on that worker, and goes with it when the machine is unmade.
#[test]
fn a_readers_later_part_of_its_day_is_taken_and_said_as_its_own_journal() {
    let part = "attachments/journey/2026-12-09.2-from-tern.md";
    let (skiff, tern, mut near, mut far) = written_then_read_by_tern();
    near.findings();
    let before = crate::lines::said().len();
    let nearly = [
        "attachments/journey/2026-12-09.1-from-tern.md",
        "attachments/journey/2026-12-09.02-from-tern.md",
        "attachments/journey/2026-12-09.2x-from-tern.md",
        "attachments/journey/2026-12-09.2.3-from-tern.md",
        "attachments/journey/2026-12-09.-from-tern.md",
        "attachments/journey/2026-12-09.2-from-wren.md",
        "attachments/journey/more/2026-12-09.2-from-tern.md",
        "attachments/2026-12-09.2-from-tern.md",
    ];
    for path in nearly {
        tern.write(path, "none of its journal\n");
    }
    tern.write(part, "a line\n");
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        skiff.read(part).as_deref(),
        Some("a line\n"),
        "the second part of its own journal of the day is taken"
    );
    for path in nearly {
        assert_eq!(skiff.read(path), None, "{path} stays on tern");
    }
    assert_eq!(
        took_since(before),
        [format!(
            "took record/{part} of {QUEST} from tern, a worker given it only to read, its own \
             journal"
        )],
        "and the log says whose it took, and as what"
    );
}

#[test]
fn one_file_left_unsaid_at_the_minute_is_said_as_a_file_taken_alone() {
    let (_skiff, tern, mut near, mut far) = given_to_a_worker(false);
    let before = crate::lines::said().len();
    tern.write("attachments/one.md", "a line\n");
    talk(&mut near, &mut far);
    tern.write("attachments/two.md", "a line\n");
    talk(&mut near, &mut far);
    let took = took_since(before);
    assert_eq!(
        took,
        [format!(
            "took record/attachments/one.md of {QUEST} from tern, a worker given it to write"
        )],
        "the second, taken inside the minute, is not said yet"
    );

    ahead_here(MINUTE);
    near.look().expect("it looks");
    let took = took_since(before);
    assert_eq!(
        took.last().map(String::as_str),
        Some(
            format!(
                "took record/attachments/two.md of {QUEST} from tern, a worker given it to write"
            )
            .as_str()
        ),
        "the minute over, it is said as any file taken alone is"
    );
    assert_eq!(took.len(), 2, "once: {took:?}");
}

#[test]
fn files_left_unsaid_at_the_minute_are_said_with_the_first_of_them_named() {
    let (_skiff, tern, mut near, mut far) = given_to_a_worker(false);
    let before = crate::lines::said().len();
    for name in ["one.md", "two.md", "three.md"] {
        tern.write(&format!("attachments/{name}"), "a line\n");
        talk(&mut near, &mut far);
    }
    let took = took_since(before);
    assert_eq!(took.len(), 1, "only the first is said yet: {took:?}");

    ahead_here(MINUTE);
    near.look().expect("it looks");
    let took = took_since(before);
    assert_eq!(
        took.last().map(String::as_str),
        Some(
            format!(
                "took 2 files from tern since this end last said what it took, 60s ago or \
                 more, the first record/attachments/two.md of {QUEST}, tern being a worker given it \
                 to write"
            )
            .as_str()
        ),
        "the two taken since, the earlier of them named"
    );
    assert_eq!(took.len(), 2, "in one line: {took:?}");
}
