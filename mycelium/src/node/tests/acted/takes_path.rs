//! An act whose machine says its one word is a path (`takes.path`):
//! handed that word as its program's last, where it is a path from
//! the root under a folder the row names, and refused before
//! anything runs where it is not and where none is said.
//!
//! A session shows the person a file of the machine he sits at, so
//! an act there is told which file. The node judges the word by its
//! text alone: from the root, no part that stays or climbs, under a
//! folder the row names. Where a link in it leads is the act's
//! program's to follow, since no text says.

use super::*;

/// The act these cases ask.
const ACT: &str = "opens-a-file";

/// Has the node on `socket` declare [`ACT`] as words that say their
/// last, for a path under `/srv/notes` or `/home/someone/work`.
fn declares_a_file_opened(socket: &Path) {
    declares_acts(
        socket,
        &json!({
            ACT: {
                "runs": [stored("printf"), "%s"],
                "takes": {"path": ["/srv/notes", "/home/someone/work"]},
            },
        }),
    );
}

/// Asks skiff's node at `socket` for [`ACT`] with `word`, as a
/// client says it, and reads all it says or why it won't run.
async fn file_asked(socket: &Path, word: &str) -> Result<Came, String> {
    let asked = serde_json::from_value(json!({"Act": {"name": ACT, "on": "skiff", "with": word}}))
        .map_err(|error| error.to_string())?;
    asked_through(socket.to_owned(), asked).await
}

/// How many runs the node on `socket` kept a record of.
fn kept_runs(socket: &Path) -> usize {
    fs::read_to_string(socket.with_file_name("runs.jsonl")).map_or(0, |kept| kept.lines().count())
}

/// What refuses a word that is no path from the root under a folder
/// the row names.
const NO_SUCH_PATH: &str = "skiff's act opens-a-file takes one path from the root under \
                            one of: /srv/notes, /home/someone/work. This ask's word is no \
                            such path, so nothing is run: ask it as `mycelium act \
                            opens-a-file --on skiff -- /FOLDER/FILE`";

#[tokio::test]
async fn an_act_that_takes_a_path_is_handed_it_as_its_last_and_the_record_keeps_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_file_opened(&socket);
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let longest = format!("/srv/notes/{}", "a".repeat(2048 - 11));
    for word in [
        "/srv/notes/today.md",
        "/srv/notes/a/b/c.d-e_f+g,h",
        "/home/someone/work/.kept/...",
        "/srv/notes/--under",
        longest.as_str(),
    ] {
        let came = file_asked(&socket, word)
            .await
            .unwrap_or_else(|why| panic!("a path under a folder the row names runs: {why}"));
        assert_eq!(
            (String::from_utf8_lossy(&came.out).as_ref(), came.ended),
            (word, Some(Ran::Exited(0))),
            "the program is handed the path whole, as its one last word"
        );
    }
    let kept = first_kept(&socket);
    assert_eq!(
        (&kept["act"], &kept["command"]),
        (
            &json!(ACT),
            &json!([stored("printf"), "%s", "/srv/notes/today.md"])
        ),
        "the record keeps the act by its name and the words it ran, its path the last: {kept}"
    );
}

// The row's folders are the grant: a word that is under none of
// them by its text, or that says a part a reader must follow to
// know where it leads, runs nothing. The word is never said back,
// since a refusal is read by a model.
#[tokio::test]
async fn a_word_that_is_no_whole_path_under_a_folder_its_row_names_is_refused_and_nothing_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_file_opened(&socket);
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    for word in [
        "/srv/notes",
        "/srv/notes/",
        "/srv/notes/a/",
        "/srv/notesx/a",
        "/srv/notes.md",
        "/srv/a",
        "/etc/passwd",
        "/",
        "srv/notes/a",
        "./srv/notes/a",
        "~/work/a",
        "/srv/notes/../a",
        "/srv/notes/a/..",
        "/srv/notes/./a",
        "/srv/notes/a/.",
        "/srv/notes//a",
        "//srv/notes/a",
        "/home/someone/../someone/work/a",
        "https://pages.example/srv/notes/a",
        "file:///srv/notes/a",
        "--under",
    ] {
        assert_eq!(
            file_asked(&socket, word).await.map(|came| came.ended),
            Err(NO_SUCH_PATH.to_owned()),
            "{word:?} is no path from the root under a folder the row names"
        );
    }
    assert_eq!(
        (asked_through(socket.clone(), act_of(ACT, "skiff")).await).map(|came| came.ended),
        Err(
            "skiff's act opens-a-file takes one word, a path from the root, and this ask \
             hands it none, so nothing is run: ask it as `mycelium act opens-a-file --on \
             skiff -- /FOLDER/FILE`"
                .to_owned()
        ),
        "and one that takes a path is never run without it"
    );
    assert_eq!(kept_runs(&socket), 0, "and nothing was run or kept as run");
}

// A refusal names the folders a path may be under, so its asker
// picks one, and a long declaration fills no refusal: the first
// eight are said, and how many more there are.
#[tokio::test]
async fn a_refused_path_is_told_the_first_eight_folders_its_row_names_and_how_many_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let folders: Vec<String> = (1..=10).map(|one| format!("/srv/f{one}")).collect();
    declares_acts(
        &socket,
        &json!({ACT: {"runs": [stored("printf"), "%s"], "takes": {"path": folders}}}),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    assert_eq!(
        (file_asked(&socket, "/srv/notes/a").await).map(|came| came.ended),
        Err(
            "skiff's act opens-a-file takes one path from the root under one of: /srv/f1, \
             /srv/f2, /srv/f3, /srv/f4, /srv/f5, /srv/f6, /srv/f7, /srv/f8 and 2 more. This \
             ask's word is no such path, so nothing is run: ask it as `mycelium act \
             opens-a-file --on skiff -- /FOLDER/FILE`"
                .to_owned()
        ),
        "ten folders are said as the first eight and two more"
    );
    let came = file_asked(&socket, "/srv/f10/a").await;
    assert_eq!(
        came.map(|came| came.ended),
        Ok(Some(Ran::Exited(0))),
        "and a folder past the eighth is one its path may be under all the same"
    );
}
