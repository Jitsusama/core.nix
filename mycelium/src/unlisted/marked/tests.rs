//! Cases of a provider's answer to which places bear a mark: what
//! its program is asked and told, how each line is read, and that
//! an answer wrong anywhere says no place at all.

use jiff::Timestamp;

use super::*;

/// A program under `dir` that keeps what it was asked and who it
/// was told asks in `asked`, and ends as `ends` says.
fn program(dir: &std::path::Path, ends: &str) -> String {
    let program = dir.join("provider");
    crate::stand_in::program(
        &program,
        &format!(
            "#!/bin/sh\necho \"$* for $MYCELIUM_ASKER\" > '{asked}'\n{ends}\n",
            asked = dir.join("asked").display()
        ),
    );
    program.display().to_string()
}

// A place that bears the mark is read as a machine of the list is:
// its name, its place and whether it is stopped, any other state
// being one that stands started, with the second it last stopped
// where it is stopped and the program says when.
#[test]
fn a_place_that_bears_the_mark_is_read_stopped_or_standing() {
    let said = concat!(
        r#"{"place":"kestrel-vm","machine":"kestrel","state":"running","asker":"TERN02"}"#,
        "\n\n",
        r#"{"place":"osprey-vm","machine":"osprey","state":"stopped","#,
        r#""stopped_since":"2026-12-18T07:00:00.000-08:00"}"#,
        "\n",
        r#"{"place":"tern-vm","machine":"tern","state":"stopped","stopped_since":"then"}"#,
        "\n",
        r#"{"place":"wren-vm","machine":"wren","state":"starting","#,
        r#""stopped_since":"2026-12-18T07:00:00.000-08:00"}"#,
        "\n"
    );
    let place = |machine: &str, stopped, stopped_since| Marked {
        machine: machine.to_owned(),
        place: format!("{machine}-vm"),
        stopped,
        stopped_since,
    };
    let at = "2026-12-18T15:00:00Z".parse::<Timestamp>().expect("a time");
    assert_eq!(
        read("p", said),
        Ok(vec![
            place("kestrel", false, None),
            place("osprey", true, Some(at.as_second())),
            place("tern", true, None),
            place("wren", false, None),
        ]),
        "in the order written, a time that is none read as none said"
    );
    assert_eq!(read("p", ""), Ok(Vec::new()), "no place bears the mark");
}

// A node counts from one answer how many machines stand started by
// the mark, so an answer wrong anywhere says no place: a line that
// is no place, a name that is no machine's, and a name said twice,
// which whoever starts one couldn't tell apart.
#[test]
fn an_answer_wrong_anywhere_says_no_place() {
    let good = r#"{"place":"wren-vm","machine":"wren","state":"stopped"}"#;
    for (bad, why) in [
        ("wren is stopped", "isn't a place that bears a mark"),
        (r#"{"machine":"wren","state":"stopped"}"#, "isn't a place"),
        (r#"{"place":"wren-vm","machine":"wren"}"#, "isn't a place"),
        (
            r#"{"place":"x","machine":"w ren","state":"stopped"}"#,
            "is no machine's name",
        ),
        (good, "listed wren twice"),
    ] {
        let said = read("p", &format!("{good}\n{bad}\n")).expect_err("no place is said");
        assert!(said.contains(why), "{bad:?} is refused saying why: {said}");
    }
}

// The program is asked its list with the mark after it, and told
// who asks as it is at a start; one that fails says no place.
#[tokio::test]
async fn the_program_is_asked_its_list_by_the_mark_and_told_who_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let good = r#"echo '{"place":"wren-vm","machine":"wren","state":"stopped"}'"#;
    let provider = program(dir.path(), good);
    let listed = marked(&provider, "stock", "TERN02").await;
    assert_eq!(
        listed.map(|(all, passed)| (all.len(), passed)),
        Ok((1, String::new())),
        "the place it says is read, and it passed none over"
    );
    assert_eq!(
        std::fs::read_to_string(dir.path().join("asked"))
            .ok()
            .as_deref(),
        Some("list --mark stock for TERN02\n"),
        "what it is asked, and who it is told asks"
    );
    let provider = program(dir.path(), &format!("{good}\necho no >&2\nexit 1"));
    let failed = marked(&provider, "stock", "TERN02").await;
    assert!(
        failed.as_ref().is_err_and(|why| why.contains("no")),
        "a program that fails says no place, and why: {failed:?}"
    );
}

// A program that passes over a machine bearing the mark names it
// on its error output and ends well: its places are read as ever,
// and what it wrote beside them is answered with them, for whoever
// asked to show.
#[tokio::test]
async fn what_a_program_says_beside_a_good_answer_is_answered_with_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let over = "wren bears the mark stock and is no place made here, so it is passed over";
    let good = r#"echo '{"place":"kestrel-vm","machine":"kestrel","state":"stopped"}'"#;
    let provider = program(dir.path(), &format!("{good}\necho '{over}' >&2"));
    let listed = marked(&provider, "stock", "TERN02").await;
    assert_eq!(
        listed.map(|(all, passed)| (machines(&all), passed)),
        Ok((vec!["kestrel".to_owned()], over.to_owned())),
        "the place that holds, and the line of the one passed over"
    );
}

/// The machines of `places`, by name.
fn machines(places: &[Marked]) -> Vec<String> {
    places.iter().map(|one| one.machine.clone()).collect()
}
