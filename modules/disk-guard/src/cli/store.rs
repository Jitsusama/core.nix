//! What `disk-guard account` says of what keeps the Nix store, from
//! what the machine's guard kept of it at its last count
//! (`crate::store_kept`).

use crate::store_holders::{NO_ROOT, OTHER};
use crate::store_kept::{Kept, Said};
use crate::units::shown as size;
use terminal_kit::Context;
use terminal_kit::layout::{self, Align};

/// The kinds that keep the store: how many roots each has, what only
/// it keeps, what it keeps that another kind keeps too, and what the
/// machine declared of it.
const HOLDERS: [(&str, Align); 5] = [
    ("KEEPS THE STORE", Align::Left),
    ("ROOTS", Align::Right),
    ("ALONE", Align::Right),
    ("WITH OTHERS", Align::Right),
    ("MADE BY, AND FOR", Align::Left),
];

/// The roots no kind names, each by its link: what no other root at
/// all keeps, its own kind's among them, and what another keeps too.
/// A table of their own, since they say again, root by root, what the
/// kinds' table says of them together.
const ROOTS: [(&str, Align); 3] = [
    ("OTHER ROOT", Align::Left),
    ("ALONE", Align::Right),
    ("WITH ANOTHER ROOT", Align::Right),
];

/// What more than one kind keeps, as the kinds' table names it.
const BY_MANY: &str = "more than one kind";

/// A kind's row.
fn kind_said(kind: &Said) -> Vec<String> {
    let declared: Vec<&str> = [kind.made_by.as_str(), kind.what_for.as_str()]
        .into_iter()
        .filter(|said| !said.is_empty())
        .collect();
    vec![
        kind.name.clone(),
        kind.roots.to_string(),
        size(kind.alone_bytes),
        size(kind.shared_bytes),
        declared.join(layout::ITEMS),
    ]
}

/// The kinds' rows: each kind, what more than one keeps, and what no
/// root keeps.
fn kinds(kept: &Kept) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = kept.kinds.iter().map(kind_said).collect();
    // A row of no kind: what it keeps alone, or with others.
    let beside = |name: &str, alone: Option<u64>, shared: Option<u64>| {
        let said = |bytes: Option<u64>| bytes.map_or_else(String::new, size);
        let roots = String::new();
        vec![
            name.to_owned(),
            roots,
            said(alone),
            said(shared),
            String::new(),
        ]
    };
    if kept.shared_bytes > 0 {
        rows.push(beside(BY_MANY, None, Some(kept.shared_bytes)));
    }
    rows.push(beside(NO_ROOT, Some(kept.unrooted_bytes), None));
    rows
}

/// The rows of the roots no kind names: each said by its link, then how
/// many more there are and what they keep alone.
fn roots(kept: &Kept) -> Vec<Vec<String>> {
    let said = |root: &Said| {
        vec![
            root.name.clone(),
            size(root.alone_bytes),
            size(root.shared_bytes),
        ]
    };
    let mut rows: Vec<Vec<String>> = kept.other_roots.iter().map(said).collect();
    if kept.more_roots > 0 {
        let more = format!("{} more such roots", kept.more_roots);
        rows.push(vec![more, size(kept.more_alone_bytes), String::new()]);
    }
    rows
}

/// What `kept` holds, as the account's blocks: when the store was read
/// and what it holds, the kinds that keep it, the roots no kind names,
/// and what the sizes are; none where the machine's guard kept nothing
/// of the store, as where the machine declares no kinds.
pub(super) fn blocks(kept: Option<&Kept>, context: &Context) -> Vec<Vec<String>> {
    let Some(kept) = kept else {
        return Vec::new();
    };
    // A wall clock's seconds fit; one that doesn't names no time.
    let at = i64::try_from(crate::units::whole(kept.at)).unwrap_or(i64::MAX);
    let taken = if kept.keeps_outputs {
        ": the most a collection takes, since this machine keeps what a kept derivation \
         built, and Nix's listing names one derivation a path where more may build it."
    } else {
        ", which a collection takes."
    };
    let read = format!(
        "The store at {} held {} paths, {} unpacked, when the machine's guard last read \
         what keeps it, at {}. No root kept {} of them, {}{taken}",
        kept.store.display(),
        kept.paths,
        size(kept.bytes),
        terminal_kit::time::rfc3339(at),
        kept.unrooted_paths,
        size(kept.unrooted_bytes),
    );
    let sizes = "The store's sizes are Nix's own, of each path unpacked: they sum to more than \
                 the store takes on a disk that compresses or links its files, so they say \
                 which kind to look at, not what letting one go would free.";
    let prose = |words: &str| layout::paragraph(words, 0, context.room.for_prose());
    let table = |columns: &[(&str, Align)], rows: &[Vec<String>], gives_way: &[usize]| {
        layout::table_in(columns, rows, &context.out, context.room, gives_way)
    };
    let mut blocks = vec![prose(&read), table(&HOLDERS, &kinds(kept), &[4, 3])];
    if !kept.other_roots.is_empty() {
        let which = if kept.more_roots > 0 {
            "those that keep most alone, each"
        } else {
            "each"
        };
        let other = format!(
            "Of the {OTHER}, {which} by its link, with what no other root at all keeps and \
             what another root keeps too:"
        );
        blocks.push(prose(&other));
        blocks.push(table(&ROOTS, &roots(kept), &[2]));
    }
    blocks.push(prose(sizes));
    blocks
}
