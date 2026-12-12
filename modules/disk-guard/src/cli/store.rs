//! What `disk-guard account` says of what keeps the Nix store, from
//! what the machine's guard kept of it at its last count
//! (`crate::store_kept`).

use super::Env;
use crate::config::{Config, Source};
use crate::store_holders::{NO_ROOT, OTHER, Shape};
use crate::store_kept::{Kept, Owned, Said};
use crate::units::shown as size;
use crate::workspaces::Quest;
use serde_json::Value;
use std::collections::BTreeSet;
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

/// The owners of the roots no kind names, each told by its links'
/// paths: what no kind and no other owner keeps, what another keeps
/// too, and whether it has ended. A table of their own, since they
/// say again, owner by owner, what the kinds' table says of those
/// roots together.
const OWNERS: [(&str, Align); 6] = [
    ("OWNER OF OTHER ROOTS", Align::Left),
    ("BY ITS", Align::Left),
    ("ROOTS", Align::Right),
    ("ALONE", Align::Right),
    ("WITH OTHERS", Align::Right),
    ("ENDED", Align::Left),
];

/// An owner that has ended, one that hasn't, and one nothing this
/// account reads says either of.
const ENDED: &str = "yes";
const GOING: &str = "no";
const NOT_SAID: &str = "not said";

/// The quests this account's guard reads, which say whether an owner
/// has ended, and why they couldn't be read where they couldn't.
#[derive(Default)]
pub(super) struct Quests {
    /// Each quest: whether it's over and the trees it lists, or why
    /// its README says neither.
    read: Vec<Quest>,
    /// Why the account's config, which names the quests' folders, says
    /// none: it is there and isn't one the guard reads.
    config_unread: Option<String>,
    /// Each folder of quests that is there and couldn't be listed,
    /// with why: the quests in it may be going, and may name any owner.
    unlisted: Vec<String>,
}

impl Quests {
    /// The quests the account's guard reads, where `kept` names an
    /// owner they could say anything of: a store with no quest and no
    /// tree among its owners costs no listing of the quests' folders.
    pub(super) fn of(env: &Env, kept: Option<&Kept>) -> Quests {
        let asked = |owner: &Owned| owner.shape != Shape::Folder;
        if !kept.is_some_and(|kept| kept.owners.iter().any(asked)) {
            return Quests::default();
        }
        let unread = |why: &dyn std::fmt::Display| Quests {
            config_unread: Some(format!("{}: {why}", env.config.display())),
            ..Quests::default()
        };
        let text = match std::fs::read_to_string(&env.config) {
            Ok(text) => text,
            // An account with no guard of its own has no config, and
            // so names no quest: no owner is said to have ended or not.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Quests::default();
            }
            Err(error) => return unread(&error),
        };
        match Config::parse(&text) {
            Ok(config) => Quests::named_by(&config),
            Err(why) => unread(&why),
        }
    }

    /// The quests the guard's `config` names the folders of.
    fn named_by(config: &Config) -> Quests {
        let mut quests = Quests::default();
        // A folder two sources name is read, and said, once.
        let folders: BTreeSet<_> = config
            .sources
            .values()
            .filter_map(|source| match source {
                Source::Workspaces { quests, .. } => Some(quests),
                _ => None,
            })
            .collect();
        for folder in folders {
            match crate::workspaces::standing(folder) {
                Ok(standing) => quests.read.extend(standing),
                Err(why) => {
                    let unlisted = format!("{}: {why}", crate::quoted(folder));
                    quests.unlisted.push(unlisted);
                }
            }
        }
        quests
    }

    /// What of the quests went unread and what that leaves unsaid, a
    /// sentence each, none where all were read: without them a table
    /// of owners not said would read as an account that has no quests.
    fn unread(&self) -> Vec<String> {
        let mut said = Vec::new();
        if let Some(why) = &self.config_unread {
            said.push(format!(
                "This account's quests couldn't be read, so no owner is said to have ended \
                 or not: {why}."
            ));
        }
        for why in &self.unlisted {
            said.push(format!(
                "A folder of this account's quests couldn't be listed, so no owner is said \
                 to have ended: {why}."
            ));
        }
        let unread = self.read.iter().filter_map(|quest| {
            let why = quest.said.as_ref().err()?;
            Some((quest.id.as_str(), why))
        });
        let unread: Vec<(&str, &String)> = unread.collect();
        // A quest there under both spellings of its folder is one
        // quest, and the one said with why is the least of their ids,
        // so it never turns on how their folder lists them.
        let ends: BTreeSet<&str> = unread
            .iter()
            .filter_map(|(id, _)| id.rsplit('-').next())
            .collect();
        match (ends.len(), unread.iter().min()) {
            (_, None) => {}
            (1, Some((_, why))) => said.push(format!(
                "One of this account's quests couldn't be read, so it isn't said to have \
                 ended, nor is any tree: {why}."
            )),
            (many, Some((_, why))) => said.push(format!(
                "{many} of this account's quests couldn't be read, so none of them is said \
                 to have ended, nor is any tree: the first, {why}."
            )),
        }
        said
    }
}

/// Whether `owner` has ended, as `quests` say: a quest once it is
/// concluded or retired, and a tree once every quest that lists it, or
/// a folder under it, is. A tree one quest still going lists hasn't,
/// whoever else is over. One no quest read here names is not said, as
/// a folder never is: it may be another account's, or nobody's to end.
/// Nor is a quest whose README won't read, or a tree while one won't,
/// since that quest may be going and may list it; nor a quest or a
/// tree while a folder of quests won't list. It says the quests are
/// over, and not that nobody works there.
fn ended(owner: &Owned, quests: &Quests) -> &'static str {
    // A quest's owner is named by the end of its id, as its folder
    // may be.
    let short = |id: &str| id.rsplit('-').next() == Some(&owner.name);
    // What each quest that may name the owner says: whether it is
    // over, or nothing where its README won't read.
    let named: Vec<Option<bool>> = quests
        .read
        .iter()
        .filter_map(|quest| match (owner.shape, &quest.said) {
            (Shape::Quest, said) => {
                short(&quest.id).then_some(said.as_ref().ok().map(|(over, _)| *over))
            }
            (Shape::Tree, Err(_)) => Some(None),
            (Shape::Tree, Ok((over, trees))) => trees
                .iter()
                .any(|tree| tree.starts_with(&owner.name))
                .then_some(Some(*over)),
            (Shape::Folder, _) => None,
        })
        .collect();
    // A folder of quests that wouldn't list may hold one that names
    // the owner.
    let unlisted = !quests.unlisted.is_empty();
    if named.contains(&Some(false)) {
        GOING
    } else if named.is_empty() || unlisted || named.contains(&None) {
        NOT_SAID
    } else {
        ENDED
    }
}

/// What an owner is told by, as a word.
fn shape(owner: &Owned) -> &'static str {
    match owner.shape {
        Shape::Quest => "quest",
        Shape::Tree => "tree",
        Shape::Folder => "folder",
    }
}

/// The owners' rows. A table's first column never shortens, so a
/// long name is shortened here, in its middle, to leave room for
/// whether it has ended; into a pipe it's whole.
fn owners(kept: &Kept, quests: &Quests, context: &Context) -> Vec<Vec<String>> {
    let room = context.room.cells();
    let room = room.map(|cells| (cells * 2 / 5).max(layout::SHORTENED));
    let said = |owner: &Owned| {
        vec![
            room.map_or_else(
                || owner.name.clone(),
                |room| layout::shortened(&owner.name, room),
            ),
            shape(owner).to_owned(),
            owner.roots.to_string(),
            size(owner.alone_bytes),
            size(owner.shared_bytes),
            ended(owner, quests).to_owned(),
        ]
    };
    kept.owners.iter().map(said).collect()
}

/// Says in `store`, the account's answer of what keeps the store,
/// whether each owner of `kept` has ended, and as `quests_unread`
/// what of the quests went unread, a sentence each, or null where
/// nothing did: the kept file carries none of it, since only an
/// account knows its quests.
pub(super) fn say_ended(store: &mut Value, kept: &Kept, quests: &Quests) {
    let unread = quests.unread();
    store["quests_unread"] = if unread.is_empty() {
        Value::Null
    } else {
        unread.into()
    };
    let Some(said) = store.get_mut("owners").and_then(Value::as_array_mut) else {
        return;
    };
    for (said, owner) in said.iter_mut().zip(&kept.owners) {
        said["ended"] = ended(owner, quests).into();
    }
}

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
/// their owners with whether `quests` say each has ended, and what
/// the sizes are; none where the machine's guard kept nothing
/// of the store, as where the machine declares no kinds.
pub(super) fn blocks(kept: Option<&Kept>, quests: &Quests, context: &Context) -> Vec<Vec<String>> {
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
    if !kept.owners.is_empty() {
        let owned = format!(
            "Of the {OTHER}, each owner as its links' paths alone tell it: the quest one \
             names, else the tree it lies under, else its folder. Alone is what no kind and \
             no other owner keeps, and an owner has ended where this account's quests say \
             they are over, which isn't to say nobody works there:"
        );
        blocks.push(prose(&owned));
        blocks.push(table(&OWNERS, &owners(kept, quests, context), &[1, 4, 2]));
        for unread in quests.unread() {
            blocks.push(prose(&unread));
        }
    }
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
