//! What a yes that stands past a move of main says, and the word
//! its line of `through.jsonl` is kept under (`apart.rs`).

use crate::ready::plainly;
use crate::state::short;

/// The word a line of `through.jsonl` bears for a yes that stood.
pub(in crate::ready::weighed) const YES: &str = "yes";

/// How many files a head moves; whether one is the crate's, one the
/// harness's and one a `Cargo.lock`; the pages of its own that main
/// moved too; and what main moved under a manifest it moves.
pub(super) type Moves = (usize, [bool; 3], Vec<String>, Option<Under>);

/// What main moved under the folders of the manifests a head moves.
pub(super) struct Under {
    /// The first such manifest, and how many more of the head's
    /// main moved a file under.
    pub manifest: (String, usize),
    /// How many files main moved under them, and the first.
    pub files: (usize, String),
}

/// What a yes says of the files main moved `under` the manifests
/// the head moves: they land built by a manifest no check built
/// them by, beside the lock that was weighed, since a move of that
/// lock by main stops the yes; so the writer builds the crate once
/// it lands.
fn lands_built(under: &Under) -> String {
    let ((manifest, more), (files, first)) = (&under.manifest, &under.files);
    // A path is the tree's own text.
    let (manifest, first) = (plainly(manifest), plainly(first));
    let (moved, first, they) = if *files == 1 {
        ("1 file".to_owned(), first, "it lands")
    } else {
        let among = format!("{first} among them");
        (format!("{files} files"), among, "each lands")
    };
    let (folders, crates) = if *more == 0 {
        let one = format!("the folder of {manifest}, which the head moves");
        (one, "that crate")
    } else {
        let several =
            format!("the folders of {manifest} and {more} more of the manifests the head moves");
        (several, "those crates")
    };
    format!(
        " It moved {moved} under {folders} ({first}): {they} built by the head's \
         manifest beside the lock that was weighed, so build {crates} on the merge \
         once it lands."
    )
}

/// The word a line of `through.jsonl` bears for the yes of a head
/// that moves `moves`. A head of the harness's has a word of its
/// own, since its suite's red on main after a merge is laid beside
/// those lines. So has a yes that stood past a page both moved: it
/// is the one whose joined file nothing read before the merge, and
/// the first to look at where a page's check is red on main.
/// So has one that stood past files main moved under a manifest
/// the head moves, whose word wins over a page's: what the
/// manifest builds of them is the first to look at where a build
/// is red on main.
pub(super) fn kept_under((_, [_, gated, _], pages, under): &Moves) -> &'static str {
    match (*gated, under.is_some(), pages.is_empty()) {
        (false, true, _) => "yes-manifest",
        (true, true, _) => "yes-harness-manifest",
        (false, false, true) => YES,
        (false, false, false) => "yes-page",
        (true, false, true) => "yes-harness",
        (true, false, false) => "yes-harness-page",
    }
}

/// What is said of a head that moves `files` files, one `of_crate`
/// where it moves the crate's, one `gated` where it moves the
/// harness's and one `locked` where it moves a `Cargo.lock`, and
/// isn't weighed again though main, `at` as it was weighed, is now
/// `is` and moved `pages` of the head's too, and files `under` a
/// manifest it moves: what main did move of the head's, what it
/// didn't, what lands built by the head's manifest, and which main
/// the yes is said for.
pub(super) fn line(
    (files, [of_crate, gated, locked], pages, under): &Moves,
    at: &str,
    is: &str,
) -> String {
    let (own, them) = if *files == 1 {
        ("the one file the head moves".to_owned(), "it")
    } else {
        (format!("the {files} files the head moves"), "one of them")
    };
    let above = "a Cargo.toml or Cargo.lock in a folder above";
    let below = if *locked {
        ", a file under the folder of a Cargo.lock the head moves"
    } else {
        ""
    };
    let built = under.as_ref().map_or_else(String::new, lands_built);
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
         flake.lock, a file of merge-net's own{lock}{read}.{built} No file either moved names a \
         path the other took away, and git merges the two with no conflict{among}, so the \
         yes stands, said for {on}, the main that was weighed; what the two make \
         together{joined} is the net's to judge after the merge",
        short(is),
    )
}
