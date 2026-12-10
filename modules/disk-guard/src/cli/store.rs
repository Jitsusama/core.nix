//! What `disk-guard account` says of what keeps the Nix store, from
//! what the machine's guard kept of it at its last count
//! (`crate::store_kept`).

use crate::store_holders::NO_ROOT;
use crate::store_kept::{Kept, Said};
use crate::units::shown as size;
use terminal_kit::Context;
use terminal_kit::layout::{self, Align};

/// The store's holders: how many roots each has, what only it keeps,
/// what it keeps that another holder keeps too, and what the machine
/// declared of it.
const HOLDERS: [(&str, Align); 5] = [
    ("KEEPS THE STORE", Align::Left),
    ("ROOTS", Align::Right),
    ("ALONE", Align::Right),
    ("WITH OTHERS", Align::Right),
    ("MADE BY, AND FOR", Align::Left),
];

/// What more than one kind keeps, as the holders' table names it.
const BY_MANY: &str = "more than one kind";

/// A holder's row.
fn holder_said(holder: &Said) -> Vec<String> {
    let declared: Vec<&str> = [holder.made_by.as_str(), holder.what_for.as_str()]
        .into_iter()
        .filter(|said| !said.is_empty())
        .collect();
    vec![
        holder.name.clone(),
        holder.roots.to_string(),
        size(holder.alone_bytes),
        size(holder.shared_bytes),
        declared.join(layout::ITEMS),
    ]
}

/// A row that holds only a name, how many roots where it has any,
/// and what is kept alone.
fn row(name: String, roots: Option<usize>, alone: u64) -> Vec<String> {
    vec![
        name,
        roots.map_or_else(String::new, |roots| roots.to_string()),
        size(alone),
        String::new(),
        String::new(),
    ]
}

/// The holders' rows: each kind, each root no kind names by its link,
/// how many more such roots there are, what more than one kind keeps,
/// and what no root keeps.
fn rows(kept: &Kept) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = kept.kinds.iter().map(holder_said).collect();
    rows.extend(kept.other_roots.iter().map(holder_said));
    if kept.more_roots > 0 {
        let more = format!("{} more roots no kind names", kept.more_roots);
        rows.push(row(more, Some(kept.more_roots), kept.more_alone_bytes));
    }
    if kept.shared_bytes > 0 {
        rows.push(vec![
            BY_MANY.to_owned(),
            String::new(),
            String::new(),
            size(kept.shared_bytes),
            String::new(),
        ]);
    }
    rows.push(row(NO_ROOT.to_owned(), None, kept.unrooted_bytes));
    rows
}

/// What `kept` holds, as the account's blocks: when the store was read
/// and what it holds, its holders, and what the sizes are; none where
/// the machine's guard kept nothing of the store, as where the machine
/// declares no kinds.
pub(super) fn blocks(kept: Option<&Kept>, context: &Context) -> Vec<Vec<String>> {
    let Some(kept) = kept else {
        return Vec::new();
    };
    // A wall clock's seconds fit; one that doesn't names no time.
    let at = i64::try_from(crate::units::whole(kept.at)).unwrap_or(i64::MAX);
    let read = format!(
        "The store at {} held {} paths, {} unpacked, when the machine's guard last read \
         what keeps it, at {}. No root kept {} of them, {}, which a collection takes.",
        kept.store.display(),
        kept.paths,
        size(kept.bytes),
        terminal_kit::time::rfc3339(at),
        kept.unrooted_paths,
        size(kept.unrooted_bytes),
    );
    let sizes = "The store's sizes are Nix's own, of each path unpacked: they sum to more than \
                 the store takes on a disk that compresses or links its files, so they say \
                 which holder to look at, not what letting one go would free.";
    let table = layout::table_in(&HOLDERS, &rows(kept), &context.out, context.room, &[4, 3]);
    vec![
        layout::paragraph(&read, 0, context.room.for_prose()),
        table,
        layout::paragraph(sizes, 0, context.room.for_prose()),
    ]
}
