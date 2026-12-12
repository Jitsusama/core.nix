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
use std::path::{Path, PathBuf};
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

/// What says whether an owner has ended: the quests this account's
/// guard reads and who holds the trees its broker cut, and why either
/// couldn't be read where it couldn't.
#[derive(Default)]
pub(super) struct Ends {
    /// Each quest: whether it's over and the trees it lists, or why
    /// its README says neither.
    read: Vec<Quest>,
    /// When the quests were read, by the wall clock's seconds.
    at: f64,
    /// Why the account's config, which names the quests' folders, says
    /// none: it is there and isn't one the guard reads.
    config_unread: Option<String>,
    /// Each folder of quests that is there and couldn't be listed,
    /// with why: the quests in it may be going, and may name any owner.
    unlisted: Vec<String>,
    /// Each tree someone holds: a process that still runs, or a
    /// session a host holds or a marker parks.
    held: Vec<PathBuf>,
    /// Each place that says who holds a tree and couldn't be read,
    /// with why, the least first: a tree it named a holder of may be
    /// any.
    holders_unread: Vec<String>,
    /// Whether a tree owns roots and no source of the config names
    /// the broker's records: nothing read says who holds any tree.
    holders_unnamed: bool,
}

/// What an account reads of its guard's memory: when the machine was
/// awake, none yet where the guard has kept no span.
#[derive(serde::Deserialize)]
struct Remembered {
    #[serde(default)]
    awake: crate::clock::Awake,
}

impl Ends {
    /// What the account's guard reads of them: the quests whoever
    /// owns the store's roots and whether anything of the store was
    /// `kept`, since one that won't read stops the guard clearing any
    /// tree's builds, and who holds a tree only where a tree is among
    /// the owners.
    pub(super) fn of(env: &Env, kept: Option<&Kept>) -> Ends {
        let tree = |owner: &Owned| owner.shape == Shape::Tree;
        let trees = kept.is_some_and(|kept| kept.owners.iter().any(tree));
        let unread = |why: &dyn std::fmt::Display| Ends {
            config_unread: Some(format!("{}: {why}", env.config.display())),
            ..Ends::default()
        };
        let text = match std::fs::read_to_string(&env.config) {
            Ok(text) => text,
            // An account with no guard of its own has no config, and
            // so names no quest: no owner is said to have ended or not.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ends::default();
            }
            Err(error) => return unread(&error),
        };
        match Config::parse(&text) {
            Ok(config) => {
                let mut ends = Ends::named_by(&config);
                if trees {
                    ends.hold(&config, env);
                }
                ends
            }
            Err(why) => unread(&why),
        }
    }

    /// The quests the guard's `config` names the folders of.
    fn named_by(config: &Config) -> Ends {
        let mut ends = Ends {
            at: super::wall(),
            ..Ends::default()
        };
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
                Ok(standing) => ends.read.extend(standing),
                Err(why) => {
                    let unlisted = format!("{}: {why}", crate::quoted(folder));
                    ends.unlisted.push(unlisted);
                }
            }
        }
        ends
    }

    /// Reads who holds the trees the broker's records name, for each
    /// source of the guard's `config` that names records, as the guard
    /// reads them before it clears a tree's builds: a holder runs
    /// where its process started within two seconds of when its record
    /// says, by the boot `env`'s processes date. What a marker held
    /// until a moment ago isn't held here, as the guard holds it for
    /// five minutes more: an account reads once, and remembers no
    /// reading before.
    fn hold(&mut self, config: &Config, env: &Env) {
        let named = |(name, source): (&String, &Source)| match source {
            Source::Workspaces {
                trees: Some(records),
                rosters,
                parked,
                ..
            } => Some((
                name.clone(),
                records.clone(),
                rosters.clone(),
                parked.clone(),
            )),
            _ => None,
        };
        let sources: Vec<_> = config.sources.iter().filter_map(named).collect();
        if sources.is_empty() {
            self.holders_unnamed = true;
            return;
        }
        let failed =
            |path: &Path, why: &dyn std::fmt::Display| format!("{}: {why}", crate::quoted(path));
        let stat = env.processes.join("stat");
        let boot = match crate::sys::boot(&stat) {
            Ok(boot) => boot,
            // With no boot dated, whether a record's process is the
            // one that runs under its number can't be told.
            Err(error) => return self.holders_unread.push(failed(&stat, &error)),
        };
        let running = |pid: u32, started: f64| {
            crate::sys::started(&env.processes, pid).is_some_and(|ticks| {
                let since = boot.wall + crate::units::float(ticks) / boot.ticks;
                (since - started).abs() <= 2.0
            })
        };
        let (awake, memory_unread) = awake(env);
        // Only a marker is aged by when the machine was awake.
        if sources.iter().any(|source| source.3.is_some()) {
            self.holders_unread.extend(memory_unread);
        }
        let parks = crate::parks::read_each(config, (boot.wall, super::wall()), &awake);
        let none = crate::parks::Parks::default();
        // A link to a folder that is gone is there and won't list.
        let gone = |folder: &PathBuf| {
            std::fs::symlink_metadata(folder).is_ok() && std::fs::metadata(folder).is_err()
        };
        for (name, records, rosters, parked) in sources {
            let parks = parks.get(&name).unwrap_or(&none);
            // A folder of markers that wouldn't list told of no
            // session parked, and a parked session runs no process.
            let untold = |parked: &PathBuf| parks.untold.contains(parked) || gone(parked);
            if let Some(parked) = parked.filter(untold) {
                let why = std::fs::read_dir(&parked).err().map_or_else(
                    || "its listing ended part way".to_owned(),
                    |error| error.to_string(),
                );
                self.holders_unread.push(failed(&parked, &why));
            }
            let resting = (rosters.as_deref(), parks);
            let holds = crate::workspaces::holds(&records, resting, running);
            self.held.extend(holds.held);
            self.holders_unread.extend(holds.unread);
        }
        // A place two sources name is said once, and the first said is
        // the least, however a folder lists.
        self.holders_unread.sort();
        self.holders_unread.dedup();
    }

    /// What of who holds the trees went unread and what that leaves
    /// unsaid, one sentence, none where all was read: a tree whose
    /// holder went unread would else read as ended by its quests.
    fn unread_holders(&self) -> Vec<String> {
        if self.holders_unnamed {
            return vec![
                "Nothing this account's guard reads says who holds a tree, so no tree is \
                 said to have ended."
                    .to_owned(),
            ];
        }
        match (self.holders_unread.len(), self.holders_unread.first()) {
            (_, None) => Vec::new(),
            (1, Some(why)) => vec![format!(
                "One of the places that say who holds this account's trees couldn't be \
                 read, so no tree is said to have ended: {why}."
            )],
            (many, Some(why)) => vec![format!(
                "{many} of the places that say who holds this account's trees couldn't be \
                 read, so no tree is said to have ended: the first, {why}."
            )],
        }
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
            let unread = quest.said.as_ref().err()?;
            Some((quest.id.as_str(), &unread.why))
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

impl Ends {
    /// What `unread_long` says, as the account's answer says it: a
    /// list of its sentences, or null where it says none.
    pub(super) fn long_unread(&self) -> Value {
        let long = self.unread_long();
        if long.is_empty() {
            Value::Null
        } else {
            long.into()
        }
    }

    /// A sentence for each quest whose README has said nothing for
    /// more than a day, by when it was last written, its folder
    /// where it has none: with its path and why, since when, and
    /// what the guard keeps until it reads. A day leaves out the
    /// README a session is part way through mending; past it nobody
    /// is, and every tree's builds stand uncleared for it.
    fn unread_long(&self) -> Vec<String> {
        let long = self.read.iter().filter_map(|quest| {
            let unread = quest.said.as_ref().err()?;
            let since = unread.since.filter(|since| self.at - since > UNREAD_LONG)?;
            // One quest under both spellings of its folder is said
            // once, by the least of its ids.
            let end = quest.id.rsplit('-').next().unwrap_or(&quest.id);
            Some((end, (quest.id.as_str(), since, &unread.why)))
        });
        let mut least: std::collections::BTreeMap<&str, (&str, f64, &String)> =
            std::collections::BTreeMap::new();
        for (end, quest) in long {
            let said = least.entry(end).or_insert(quest);
            if quest.0 < said.0 {
                *said = quest;
            }
        }
        let said = |(_, since, why): &(&str, f64, &String)| {
            // A wall clock's seconds fit; one that doesn't names no time.
            let since = i64::try_from(crate::units::whole(*since)).unwrap_or(i64::MAX);
            format!(
                "A quest has been unread since {}, and until it reads no source that reads \
                 its folder clears a tree's builds as nobody's or as idle: {why}.",
                terminal_kit::time::rfc3339(since),
            )
        };
        let mut said: Vec<String> = least.values().map(said).collect();
        said.sort();
        said
    }
}

/// How long a quest's README says nothing before the account says so
/// as a failure, in seconds: a day.
const UNREAD_LONG: f64 = 86_400.0;

/// When the machine was awake, as the account's guard remembers it,
/// which says how long a parked session's marker has held, and why
/// its memory says nothing of that where it is there and won't read.
fn awake(env: &Env) -> (crate::clock::Awake, Option<String>) {
    let path = env.state.join(crate::state::MEMORY);
    // Wall time stands in for a memory unread, and is never less than
    // the time awake: by it a marker the guard still holds by may
    // read as aged out, so the memory is said unread.
    let unread = |why: &dyn std::fmt::Display| {
        let why = format!("{}: {why}", crate::quoted(&path));
        (crate::clock::Awake::default(), Some(why))
    };
    let memory = match std::fs::read(&path) {
        Ok(memory) => memory,
        // With no memory no guard has run here, and the clock is all
        // there is: a marker then ages by it, asleep or not.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (crate::clock::Awake::default(), None);
        }
        Err(error) => return unread(&error),
    };
    match serde_json::from_slice::<Remembered>(&memory) {
        Ok(memory) => (memory.awake, None),
        Err(error) => unread(&error),
    }
}

/// Whether `owner` has ended, as `ends` say: a quest once it is
/// concluded or retired, and a tree once every quest that lists it, or
/// a folder under it, is, and nobody holds it. A tree one quest still
/// going lists hasn't, whoever else is over; nor has one someone
/// holds, or that lies in or around a tree someone holds, whatever its
/// quests say, since a session goes on in the tree of a quest it
/// concluded. One no quest read here names is not said, as
/// a folder never is: it may be another account's, or nobody's to end.
/// Nor is a quest whose README won't read, or a tree while one won't,
/// since that quest may be going and may list it; nor a quest or a
/// tree while a folder of quests won't list or a place that says who
/// holds a tree won't read, or none is named. Of a quest it says the
/// quests are over,
/// and not that nobody works there.
fn ended(owner: &Owned, ends: &Ends) -> &'static str {
    // A quest's owner is named by the end of its id, as its folder
    // may be.
    let short = |id: &str| id.rsplit('-').next() == Some(&owner.name);
    // What each quest that may name the owner says: whether it is
    // over, or nothing where its README won't read.
    let named: Vec<Option<bool>> = ends
        .read
        .iter()
        .filter_map(|quest| match (owner.shape, &quest.said) {
            (Shape::Quest, said) => {
                short(&quest.id).then_some(said.as_ref().ok().map(|quest| quest.over))
            }
            (Shape::Tree, Err(_)) => Some(None),
            (Shape::Tree, Ok(quest)) => quest
                .trees
                .iter()
                .any(|tree| tree.starts_with(&owner.name))
                .then_some(Some(quest.over)),
            (Shape::Folder, _) => None,
        })
        .collect();
    // A folder of quests that wouldn't list may hold one that names
    // the owner.
    let unlisted = !ends.unlisted.is_empty();
    let tree = owner.shape == Shape::Tree;
    let around =
        |held: &PathBuf| held.starts_with(&owner.name) || Path::new(&owner.name).starts_with(held);
    let held = tree && ends.held.iter().any(around);
    // A record that wouldn't read may name a holder of any tree, as
    // may one that nothing read names the folder of.
    let holders_unread = tree && (ends.holders_unnamed || !ends.holders_unread.is_empty());
    if held || named.contains(&Some(false)) {
        GOING
    } else if named.is_empty() || unlisted || named.contains(&None) || holders_unread {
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
fn owners(kept: &Kept, ends: &Ends, context: &Context) -> Vec<Vec<String>> {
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
            ended(owner, ends).to_owned(),
        ]
    };
    kept.owners.iter().map(said).collect()
}

/// Says in `store`, the account's answer of what keeps the store,
/// whether each owner of `kept` has ended, and as `quests_unread`
/// and `trees_unread` what of the quests and of who holds the trees
/// went unread, a sentence each, or null where nothing did: the kept
/// file carries none of it, since only an account knows its quests
/// and its trees.
pub(super) fn say_ended(store: &mut Value, kept: &Kept, ends: &Ends) {
    let sentences = |unread: Vec<String>| {
        if unread.is_empty() {
            Value::Null
        } else {
            unread.into()
        }
    };
    store["quests_unread"] = sentences(ends.unread());
    store["trees_unread"] = sentences(ends.unread_holders());
    let Some(said) = store.get_mut("owners").and_then(Value::as_array_mut) else {
        return;
    };
    for (said, owner) in said.iter_mut().zip(&kept.owners) {
        said["ended"] = ended(owner, ends).into();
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
/// their owners with whether `ends` say each has ended, and what
/// the sizes are; none of those where the machine's guard kept
/// nothing of the store, as where the machine declares no kinds.
/// Above the owners, or alone where nothing was kept, a line for each
/// quest long unread, which wears a failure's mark.
pub(super) fn blocks(kept: Option<&Kept>, ends: &Ends, context: &Context) -> Vec<Vec<String>> {
    // A failure's mark opens each, and its words hang under its own.
    let failed = |words: &String| {
        let hung = layout::hung(words, context.out.lead(), context.room.for_prose());
        format!("{}{hung}", context.out.marked("failed", "alert"))
    };
    let long = ends.unread_long();
    let long: Option<Vec<String>> = (!long.is_empty()).then(|| long.iter().map(failed).collect());
    let Some(kept) = kept else {
        return long.into_iter().collect();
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
    blocks.extend(long);
    if !kept.owners.is_empty() {
        let owned = format!(
            "Of the {OTHER}, each owner as its links' paths alone tell it: the quest one \
             names, else the tree it lies under, else its folder. Alone is what no kind and \
             no other owner keeps, and an owner has ended where this account's quests say \
             they are over, a tree only where no session holds it, which isn't to say \
             nobody works there:"
        );
        blocks.push(prose(&owned));
        blocks.push(table(&OWNERS, &owners(kept, ends, context), &[1, 4, 2]));
        for unread in ends.unread().into_iter().chain(ends.unread_holders()) {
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
