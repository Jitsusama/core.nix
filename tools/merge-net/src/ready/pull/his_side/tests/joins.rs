//! Cases for a reader's yes that names the main it read the head
//! joined with: how far along main it covers, and where it covers no
//! more than a yes that names none.

use std::fs;

use super::super::joined::named;
use super::super::{Read, Said, judged, refusal};
use super::{BY, LINES, cut, outcome, sided};
use crate::state::short;

/// The listed file the cases' heads and mains move.
const FILE: &str = "side/whole.rs";

/// A GitHub that holds one yes, on `bears`, whose status says `said`.
fn saying<'a>(bears: &'a str, said: &'a str) -> impl Fn(&str) -> Result<Said, String> + 'a {
    move |sha| Ok((sha == bears).then(|| ("success".to_owned(), said.to_owned())))
}

/// What a reader's status says where it names `main` as the one read.
fn joined_with(main: &str) -> String {
    format!("{BY}, joined with {main}")
}

// On 18 December one merge that moved two listed files ended six
// standing yeses of heads git joins with main with no clash, each of
// which then owed a new head and its whole road again. A reader who
// read the head as git joins it with that main says which main, and
// the yes stands on the head as it is, past that main's move of the
// file and past what main moves beside it afterwards.
#[test]
fn a_yes_that_names_the_main_read_stands_past_that_mains_move_of_a_listed_file() {
    let (repo, main) = sided("his-side-joined");
    let head = cut(&repo, ("topic", &main), &[FILE], LINES[1]);
    let moved = cut(&repo, ("mains", &main), &[FILE], LINES[2]);
    let beside = cut(&repo, ("mains", &moved), &["other.rs"], LINES[1]);
    let said = joined_with(&moved);
    let rows = [&moved, &beside].map(|at| outcome(judged(&repo, &head, at, &saying(&head, &said))));
    fs::remove_dir_all(&repo).unwrap();
    let stands = format!("{FILE} read at {head}");
    assert_eq!(
        rows,
        [stands.clone(), stands],
        "a yes that names the main its reader read the head joined with didn't stand at \
         that main, which moved a listed file the head moves, or past a file main moved \
         beside it afterwards"
    );
}

// What the reader saw ends at the main named: a listed file main
// moves after it is in no join anybody read, and the refusal says
// how far the read went, which commit of main's moved the file, and
// the command that names the newer main, with no push asked.
#[test]
fn a_yes_that_names_a_main_is_outrun_by_a_listed_file_main_moves_after_it() {
    let (repo, main) = sided("his-side-joined-after");
    let head = cut(&repo, ("topic", &main), &[FILE], LINES[1]);
    let moved = cut(&repo, ("mains", &main), &[FILE], LINES[2]);
    let again = cut(&repo, ("mains", &moved), &[FILE], "A\nb\nC\nd\ne\n");
    let said = joined_with(&moved);
    let read = judged(&repo, &head, &again, &saying(&head, &said));
    fs::remove_dir_all(&repo).unwrap();
    let told = read.as_ref().ok().and_then(|read| refusal(&head, read));
    let told = told.unwrap_or_default();
    let files = vec![FILE.to_owned()];
    let last = Some(short(&again).to_owned());
    let covers = format!(
        "covers origin's main as far as {}, since when main moved {FILE} too, last in {}, so",
        short(&moved),
        short(&again)
    );
    let way = format!("merge-net his-side-read {head} \"ID, joined with {again}\", ID being");
    assert!(
        told.contains(&covers) && told.contains(&way) && !told.contains("push, then ask"),
        "a head whose read main outran wasn't told how far the read went, the commit that \
         moved the file and the command that names main as it is: {told}"
    );
    assert_eq!(
        read,
        Ok(Read::Outrun {
            files: files.clone(),
            at: head,
            since: files,
            past: (moved, last, again),
        }),
        "a yes that names a main wasn't outrun by a listed file main moved after it, from \
         that main on and by that commit"
    );
}

// A yes covers a main it names only where what lands is what its
// reader read. One that names none saw its commit alone. One found
// under the head speaks for a head that may have taken main in and
// kept its own side. A commit origin's main doesn't hold is no main.
// And a head git joins with main only with a clash is made again.
// Each is held to where its commit left main, as before.
#[test]
fn a_yes_covers_no_main_it_names_where_what_lands_isnt_what_was_read() {
    let (repo, main) = sided("his-side-joined-not");
    let head = cut(&repo, ("topic", &main), &[FILE], LINES[1]);
    let over = cut(&repo, ("above", &head), &["other.rs"], LINES[1]);
    let clash = cut(&repo, ("clash", &main), &[FILE], "X\nb\nc\nd\ne\n");
    let moved = cut(&repo, ("mains", &main), &[FILE], LINES[2]);
    let off = cut(&repo, ("off", &moved), &["other.rs"], LINES[2]);
    let (names, aside) = (joined_with(&moved), joined_with(&off));
    let rows = [
        outcome(judged(&repo, &head, &moved, &saying(&head, BY))),
        outcome(judged(&repo, &over, &moved, &saying(&head, &names))),
        outcome(judged(&repo, &head, &moved, &saying(&head, &aside))),
        outcome(judged(&repo, &clash, &moved, &saying(&clash, &names))),
    ];
    fs::remove_dir_all(&repo).unwrap();
    let outrun = |at: &str| format!("{FILE} read at {at} before main moved {FILE}");
    assert_eq!(
        rows,
        [outrun(&head), outrun(&head), outrun(&head), outrun(&clash)],
        "a yes covered main's move of a listed file though it names no main, stands \
         under the head and not on it, names a commit origin's main doesn't hold, or is \
         of a head git joins with main only with a clash"
    );
}

// One fixed shape names a main: forty hex in small letters, last,
// after «, joined with ». A carried yes ends in the commit it was
// carried from, and names none.
#[test]
fn a_main_is_named_by_forty_small_hex_at_the_end_and_by_nothing_else() {
    let main = "0123456789abcdef0123456789abcdef01234567";
    let rows = [
        joined_with(main),
        format!("{BY}, joined with {}", main.to_uppercase()),
        format!("{BY}, joined with {}", &main[..39]),
        format!("{BY}, joined with {main}, carried from {main}"),
        format!("{BY} joined with {main}"),
        BY.to_owned(),
    ];
    assert_eq!(
        rows.each_ref().map(|said| named(said)),
        [Some(main), None, None, None, None, None],
        "a main was named by something other than its forty small hex at the end, after \
         a comma and the words joined with"
    );
}
