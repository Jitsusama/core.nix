//! What `disk-guard account` says: a disk's own lines, which sum to its
//! size, and what holds the data it stores, class by class, with what no
//! class has counted said beside them.

use super::{Env, failed};
use crate::accounting::Account;
use crate::units::{float, shown as size};
use std::io::Write;
use std::path::Path;
use terminal_kit::layout::{self, Align};
use terminal_kit::{Context, Exit, Failure, Help};

/// The disk's own lines, each with its share of the disk.
const LINES: [(&str, Align); 3] = [
    ("THE DISK", Align::Left),
    ("SIZE", Align::Right),
    ("SHARE", Align::Right),
];

/// The classes: what only each holds, what it shares, and where it is.
const CLASSES: [(&str, Align); 4] = [
    ("HOLDS THE DATA", Align::Left),
    ("OWN", Align::Right),
    ("SHARED", Align::Right),
    ("WHERE", Align::Left),
];

/// What no class has counted, as the classes' last line names it.
const UNCOUNTED: &str = "not yet counted";

/// `account`'s help.
pub(super) fn help() -> Help {
    Help::new("account", "where a disk's bytes are, by its own count")
        .example("disk-guard account", "the disk / is on")
        .example("disk-guard account ~ --json", "as disk-guard.account/1")
        .argument("[path]", "anything on the disk to account for")
        .exit(Exit::NotFound, "the path isn't there")
}

/// A share of a whole, to a tenth of a percent.
fn share(part: u64, whole: u64) -> String {
    if whole == 0 {
        return "-".to_owned();
    }
    format!("{:.1}%", float(part) / float(whole) * 100.0)
}

/// The account of the disk `path` is on.
pub(super) fn account(
    env: &Env,
    path: &Path,
    context: &Context,
    out: &mut dyn Write,
) -> Result<(), Failure> {
    let account = Account::read(path, &env.processes.join("swaps")).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            Failure::new(Exit::NotFound, format!("{} isn't there", path.display()))
        } else {
            failed(error)
        }
    })?;
    if context.format().is_json() {
        return context.answer_to(out, &account.json()).map_err(failed);
    }
    let whole = account.lines().iter().map(|(_, bytes)| bytes).sum();
    let opening = format!(
        "{} is on a {} disk: {} used as the guard counts it ({}), {} free for files.",
        path.display(),
        size(account.size),
        size(account.used()),
        share(account.used(), account.size),
        size(account.free),
    );
    let mut blocks = vec![layout::paragraph(&opening, 0, context.room.for_prose())];
    let lines: Vec<Vec<String>> = account
        .lines()
        .into_iter()
        .map(|(name, bytes)| vec![name.to_owned(), size(bytes), share(bytes, whole)])
        .collect();
    blocks.push(layout::table_in(
        &LINES,
        &lines,
        &context.out,
        context.room,
        &[],
    ));
    if account.pool.is_some() {
        let free = "Free for files is the data chunks' empty room and what's unallocated. \
                    The metadata chunks' empty room counts as used: only a balance hands \
                    those chunks back.";
        blocks.push(layout::paragraph(free, 0, context.room.for_prose()));
    }
    let mut classes: Vec<Vec<String>> = account
        .classes
        .iter()
        .map(|class| {
            let roots: Vec<String> = class
                .roots
                .iter()
                .map(|root| root.display().to_string())
                .collect();
            vec![
                class.name.to_owned(),
                size(class.own),
                size(class.shared),
                roots.join(layout::ITEMS),
            ]
        })
        .collect();
    classes.push(vec![
        UNCOUNTED.to_owned(),
        size(account.uncounted()),
        String::new(),
        String::new(),
    ]);
    blocks.push(layout::table_in(
        &CLASSES,
        &classes,
        &context.out,
        context.room,
        &[3],
    ));
    let swapping: Vec<String> = account
        .swap
        .iter()
        .map(|swap| {
            format!(
                "{} holds {} of swapped memory now, of the {} it may.",
                swap.path.display(),
                size(swap.used),
                size(swap.bytes)
            )
        })
        .collect();
    blocks.push(swapping);
    out.write_all(layout::joined(blocks).as_bytes())
        .map_err(failed)
}
