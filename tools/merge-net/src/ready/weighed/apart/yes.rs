//! What a yes that stands past a move of main says, and the word
//! its line of `through.jsonl` is kept under (`apart.rs`).

use crate::ready::plainly;
use crate::state::short;

/// The word a line of `through.jsonl` bears for a yes that stood.
pub(in crate::ready::weighed) const YES: &str = "yes";

/// How many files a head moves; whether one is the crate's, one the
/// harness's and one a `Cargo.toml` or `Cargo.lock`; and the pages
/// of its own that main moved too.
pub(super) type Moves = (usize, [bool; 3], Vec<String>);

/// The word a line of `through.jsonl` bears for the yes of a head
/// that moves `moves`. A head of the harness's has a word of its
/// own, since its suite's red on main after a merge is laid beside
/// those lines. So has a yes that stood past a page both moved: it
/// is the one whose joined file nothing read before the merge, and
/// the first to look at where a page's check is red on main.
pub(super) fn kept_under((_, [_, gated, _], pages): &Moves) -> &'static str {
    match (*gated, pages.is_empty()) {
        (false, true) => YES,
        (false, false) => "yes-page",
        (true, true) => "yes-harness",
        (true, false) => "yes-harness-page",
    }
}

/// What is said of a head that moves `files` files, one `of_crate`
/// where it moves the crate's, one `gated` where it moves the
/// harness's and one a `builder` where it moves a `Cargo.toml` or
/// `Cargo.lock`, and isn't weighed again though main, `at` as it
/// was weighed, is now `is` and moved `pages` of the head's too:
/// what main did move of the head's, what it didn't, and which main
/// the yes is said for.
pub(super) fn line(
    (files, [of_crate, gated, builder], pages): &Moves,
    at: &str,
    is: &str,
) -> String {
    let (own, them) = if *files == 1 {
        ("the one file the head moves".to_owned(), "it")
    } else {
        (format!("the {files} files the head moves"), "one of them")
    };
    let above = "a Cargo.toml or Cargo.lock in a folder above";
    let below = if *builder {
        ", a file under the folder of a Cargo.toml or Cargo.lock the head moves"
    } else {
        ""
    };
    let named: Vec<String> = pages.iter().map(|page| plainly(page)).collect();
    // A head of pages alone, each of which main moved, is told so:
    // main moved no "only" of files it moved every one of.
    let only = |pages: &str| {
        if named.len() == *files {
            format!(". It moved {own}, the {pages}, and none of these: {above} {them}{below}")
        } else {
            format!(
                ". Of {own} it moved only the {pages}, and it moved none of these: {above} \
                 one of the head's files{below}"
            )
        }
    };
    let (moved, among, joined) = match named.as_slice() {
        [] => (
            format!(", and moved none of these: {own}, {above} {them}{below}"),
            "",
            "",
        ),
        [page] => (
            only(&format!("page {page}")),
            ", that page among them",
            ", the joined page in it,",
        ),
        [first @ .., last] => (
            only(&format!("pages {} and {last}", first.join(", "))),
            ", those pages among them",
            ", the joined pages in it,",
        ),
    };
    let lock = if *of_crate {
        ", a Cargo.lock under mycelium/, a file the crate's gate is made of"
    } else {
        ""
    };
    let read = if *gated {
        ", a file the harness is installed from, or one its gate reads from main for every \
         head, judges by or refuses"
    } else {
        ""
    };
    let on = short(at);
    format!(
        "origin's main moved from {on} to {} while this was weighed{moved}, flake.nix, \
         a list of modules or the `lib` outputs the flake reads, \
         flake.lock, a file of merge-net's own{lock}{read}. No file either moved names a \
         path the other took away, and git merges the two with no conflict{among}, so the \
         yes stands, said for {on}, the main that was weighed; what the two make \
         together{joined} is the net's to judge after the merge",
        short(is),
    )
}
