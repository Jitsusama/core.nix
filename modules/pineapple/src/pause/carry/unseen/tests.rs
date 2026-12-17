//! The lines of the notes a look can't go by, at the lengths they
//! are said at: whole at a home's state folder of ordinary length
//! for a stop pressed or heard from Slack, and with the way out
//! kept where a longer folder, or the longer name of a stop heard
//! from GitHub, has a line lose its middle.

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

/// A stop heard from GitHub, named by its repository, its number
/// there and the comment that said it: longer than either of
/// [`NAMES`], and the more so the longer its repository's name.
const GITHUB: &str = "github-an-owner-a-repository-12345-comment-4612345678";

/// A home's state folder of ordinary length: a login of thirteen
/// characters, where one may run to thirty-two.
const HOME: &str = "/home/a-longer-name/.local/state";

/// What ends the line of a standing stop heard here, and of one
/// pressed, whose press holds no machine to note.
const ENDS: [&str; 2] = [
    "this line ends once a machine is noted for it, or the note is taken away",
    "this line ends once a machine is noted for it, as none its press holds is, or the note \
     is taken away",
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
/// after how it opens and how it ends: the folder's with its way
/// out, and a note's for each of `names`, each of `whys` and each
/// thing that follows, which opens with its path and its reason
/// and ends with what ends that line, or with the shape a note
/// names a machine in, which a person copies.
fn lines(home: &str, names: &[&str], whys: &[String]) -> Vec<[String; 3]> {
    let folder = Path::new(home).join("pineapple").join(CARRIED);
    let of_folder = format!("{}: the plan this daemon read", folder.display());
    let taken = TAKEN_AWAY.trim_start_matches("; ").to_owned();
    let mut lines = vec![[of_folder, taken, of_plan(&folder, TAKEN_AWAY)]];
    let shape = format!("a note there gives it, naming each as {SHAPE}");
    for name in names {
        let note = folder.join(format!("{name}.json"));
        let ends = ENDS[usize::from(name.starts_with("stop-all-"))];
        for why in whys {
            let opens = format!("{}: it reads as no note ({why}), so ", note.display());
            let follows = [
                (afresh(name), ends),
                (unowed("the resume"), shape.as_str()),
                (unowed("the end"), shape.as_str()),
            ];
            lines.extend(follows.map(|(follows, ends)| {
                [
                    opens.clone(),
                    ends.to_owned(),
                    of_note(&note, why, &follows),
                ]
            }));
        }
    }
    lines
}

/// How many of `lines` the journal keeps without their middle, and
/// those of them all, whole or not, that as kept don't open with
/// their path and reason or don't end with the way out that line
/// owes: a whole line is paired with its ending as a cut one is.
fn cut(lines: &[[String; 3]]) -> (usize, Vec<String>) {
    let kept = lines.iter().map(|[opens, ends, line]| {
        let said = one_line(line, BROKE);
        let whole = said == *line;
        let kept = said.starts_with(opens) && said.ends_with(ends);
        (whole, (!kept).then_some(said))
    });
    let (whole, lost): (Vec<bool>, Vec<Option<String>>) = kept.unzip();
    let cut = whole.iter().filter(|whole| !**whole).count();
    (cut, lost.into_iter().flatten().collect())
}

#[test]
fn a_pressed_or_slack_heard_stops_lines_are_said_whole_at_a_homes_state_folder() {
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
    let cut: Vec<String> = lines(HOME, &NAMES, &whys)
        .into_iter()
        .map(|[_, _, line]| line)
        .filter(|line| one_line(line, BROKE) != *line)
        .collect();
    assert!(
        cut.is_empty(),
        "the folder's line with its way out, and a note's line for a stop pressed \
         and one heard from Slack, each reason the reader words, a long one of the \
         machine's, and each thing that follows, is said whole under a home's \
         state folder of ordinary length: none loses its middle to the most a \
         line keeps of one path's words: {cut:#?}"
    );
}

#[test]
fn a_github_heard_stops_longer_name_has_a_line_cut_at_a_homes_folder_keep_its_way_out() {
    let whys = worded("unseen-github");
    let lines = lines(HOME, &[GITHUB], &whys);
    assert_eq!(
        (lines.len(), cut(&lines)),
        (19, (2, vec![])),
        "a stop heard from GitHub is named at greater length than one pressed or \
         heard from Slack, so under a home's state folder its resume's line and its \
         end's, for a long reason of the machine's, lose their middle, and each \
         still opens with its path and its reason and ends with the shape whole, \
         as each line left whole opens and ends with what it owes: so at a \
         repository's name of this length, a longer one leaving less of the \
         reason, and the shape whole all the same"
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
    let lines = lines(&home, &NAMES, &whys);
    assert_eq!(
        (lines.len(), cut(&lines)),
        (37, (37, vec![])),
        "each line under a state folder long enough that it loses its middle \
         still opens with its path and its reason, and ends with the way out \
         that line owes, whole: what ends the folder's line, a pressed stop's \
         or a heard one's, or the shape a note names a machine in, which a \
         person copies"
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
