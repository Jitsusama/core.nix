//! The lines of the notes a look can't go by, at the lengths they
//! are said at: whole at a home's state folder, and with the way out
//! kept where a longer folder has a line lose its middle.

use std::fs;
use std::path::Path;

use super::super::look::BROKE;
use super::super::note;
use super::{CARRIED, SHAPE, TAKEN_AWAY, afresh, of_note, of_plan, unowed};
use crate::pause::one_line;

/// A stop on everything, named by the millisecond it was pressed
/// at, and one heard from Slack, named by its channel and when it
/// was said there: each as long as its kind gets.
const NAMES: [&str; 2] = [
    "stop-all-1796412993123",
    "slack-C0123ABCDEF-1796412993.123456",
];

/// A long one of the machine's words for a file it can't open or
/// read, as a note's reason gives it.
const UNOPENED: &str = "not read: Value too large for defined data type (os error 75)";

/// Each reason the reader words for a note that reads as none, an
/// entry's by a place of two digits, read from notes written so
/// under a folder of the name `scratch`, and then [`UNOPENED`].
fn worded(scratch: &str) -> Vec<String> {
    let state = std::env::temp_dir().join(format!("pineapple-{scratch}-{}", std::process::id()));
    // One a run cut short left is taken away first.
    let _ = fs::remove_dir_all(&state);
    let folder = state.join(CARRIED);
    fs::create_dir_all(&folder).expect("a folder of notes");
    let twelfth = |last: &str| {
        let mut all = vec![r#"{"machine": "mac"}"#; 11];
        all.push(last);
        format!(r#"{{"machines": [{}]}}"#, all.join(", ")).into_bytes()
    };
    let kept = [
        b"{".to_vec(),
        vec![0xff],
        b"[]".to_vec(),
        twelfth(r#"{"name": "mini"}"#),
        twelfth(r#"{"machine": "mini", "realm": 3}"#),
    ];
    let read = |kept: &Vec<u8>| {
        fs::write(folder.join("n.json"), kept).expect("a note");
        note::unread(&state, "n").unwrap_or_default()
    };
    let mut whys: Vec<String> = kept.iter().map(read).collect();
    let _ = fs::remove_dir_all(&state);
    whys.push(UNOPENED.to_owned());
    whys
}

/// Each line told of the notes under the state folder `home` holds,
/// beside how it opens: the folder's with its way out, and a note's
/// for each of [`NAMES`], each of `whys` and each thing that
/// follows, which opens with its path and its reason.
fn lines(home: &str, whys: &[String]) -> Vec<(String, String)> {
    let folder = Path::new(home).join("pineapple").join(CARRIED);
    let of_folder = format!("{}: the plan this daemon read", folder.display());
    let mut lines = vec![(of_folder, of_plan(&folder, TAKEN_AWAY))];
    for name in NAMES {
        let note = folder.join(format!("{name}.json"));
        for why in whys {
            let opens = format!("{}: it reads as no note ({why}), so ", note.display());
            let follows = [afresh(name), unowed("the resume"), unowed("the end")];
            lines.extend(follows.map(|follows| (opens.clone(), of_note(&note, why, &follows))));
        }
    }
    lines
}

#[test]
fn each_line_is_said_whole_at_a_homes_state_folder_each_stops_name_and_each_reason() {
    let whys = worded("unseen-whole");
    assert_eq!(
        whys,
        [
            "no JSON",
            "no UTF-8 text",
            "no list of machines",
            "entry 12 names no machine",
            "the realm of entry 12 is no text",
            UNOPENED,
        ],
        "the reader words each way a note reads as none, one that was read and \
         is no text apart from one not to be read"
    );
    let cut: Vec<String> = lines("/home/a-longer-name/.local/state", &whys)
        .into_iter()
        .map(|(_, line)| line)
        .filter(|line| one_line(line, BROKE) != *line)
        .collect();
    assert!(
        cut.is_empty(),
        "the folder's line with its way out, and a note's line for each kind of \
         stop's name, each reason the reader words, a long one of the machine's, \
         and each thing that follows, is said whole under a home's state folder: \
         none loses its middle to the most a line keeps of one path's words: \
         {cut:#?}"
    );
}

#[test]
fn a_line_that_loses_its_middle_to_a_longer_folder_keeps_its_reason_and_its_way_out() {
    let whys = worded("unseen-cut");
    // A state folder under a name four times as long as a login's gets.
    let home = format!(
        "/home/{}/.local/state",
        "a-name-as-long-as-a-login-gets-x".repeat(4)
    );
    let ends = [
        TAKEN_AWAY.trim_start_matches("; ").to_owned(),
        "this line ends once a machine is noted for it, or the note is taken away".to_owned(),
        "this line ends once a machine is noted for it, as none its press holds is, or the \
         note is taken away"
            .to_owned(),
        format!("a note there gives it, naming each as {SHAPE}"),
    ];
    let lines = lines(&home, &whys);
    let lost: Vec<String> = lines
        .iter()
        .filter_map(|(opens, line)| {
            let said = one_line(line, BROKE);
            let kept = said != *line
                && said.starts_with(opens)
                && ends.iter().any(|end| said.ends_with(end));
            (!kept).then_some(said)
        })
        .collect();
    assert!(
        lost.is_empty(),
        "each line under a state folder long enough that it loses its middle \
         still opens with its path and its reason, and ends with its way out \
         whole: what ends the line, or the shape a note names a machine in, \
         which a person copies: {lost:#?}"
    );
}

#[test]
fn what_follows_a_note_that_reads_as_none_is_worded_the_same_wherever_the_cases_run() {
    let note = Path::new("/s/carried/n.json");
    assert_eq!(
        [
            of_note(note, "no JSON", &unowed("the end")),
            afresh("stop-all-1"),
            afresh("n"),
        ],
        [
            "/s/carried/n.json: it reads as no note (no JSON), so no machine noted in it \
             is given the end of its stop: taking the note away ends this line and gives \
             none, and a note there gives it, naming each as {\"machines\": \
             [{\"machine\": \"NAME\", \"realm\": \"REALM\" or null}]}",
            "its stop is owed afresh to each machine it goes to now, and one it goes to no \
             longer is given no more of it; this line ends once a machine is noted for it, \
             as none its press holds is, or the note is taken away",
            "its stop is owed afresh to each machine it goes to now, and one it goes to no \
             longer is given no more of it; this line ends once a machine is noted for it, \
             or the note is taken away",
        ],
        "the look cases compare a line as the journal keeps it, which under a long \
         scratch folder is without its middle: its words are held whole here, at a \
         path that cuts none"
    );
}
