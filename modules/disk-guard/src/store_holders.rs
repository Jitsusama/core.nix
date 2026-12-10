//! What keeps the Nix store: every root Nix's collector starts from,
//! sorted into the kinds of holder a machine declares by the root
//! link's own path, and each kind's closure said as what it alone keeps
//! and what it keeps with another kind. A root no kind names is said
//! by its own link, so a holder nobody declared still shows by what it
//! costs. Sizes are Nix's own, of each path unpacked: they sum to more
//! than the store takes on a disk that compresses or links its files,
//! and say which holder to look at, not what letting it go would free.

use regex_lite::Regex;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};

/// The kind for what a running program holds: its own files, what it
/// has open or mapped, and what a build or an evaluation has in hand.
pub const RUNNING: &str = "running programs";
/// The kind for each root no declared kind names.
pub const OTHER: &str = "other roots";
/// The most kinds a machine may declare: a path's holders are a bit
/// each, with these two kinds' beside them.
pub const KINDS: usize = 62;
/// Why a read ended where the count's stop was set, which the guard
/// says by what set it.
pub const STOOD_DOWN: &str = "it was stood down";

/// What no root keeps, as the account names it beside the kinds.
pub const NO_ROOT: &str = "no root";

/// One kind of holder as a machine declares it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declaration {
    /// Patterns over a root link's own path, as Nix names it: a root
    /// whose link one of them holds is this kind's.
    pub links: Vec<String>,
    /// Whether its patterns name a link wherever it lies, as a build's
    /// result link does. Such a kind is asked after those bound to a
    /// place, so a result link in a quest's scratch is the quest's.
    #[serde(default)]
    pub anywhere: bool,
    /// Who makes its roots, and what they're for: said beside what it
    /// keeps, so whoever reads the account can judge it.
    #[serde(default)]
    pub made_by: String,
    #[serde(default, rename = "for")]
    pub what_for: String,
}

/// What a machine declares of its store: the kinds of holder, by name.
/// With none declared, the store's holders aren't read.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declared {
    #[serde(default)]
    pub holders: BTreeMap<String, Declaration>,
}

impl Declared {
    /// Refuses a kind with no name, or one the account says by itself;
    /// one naming no link, which would hold nothing with nothing saying
    /// so; a pattern that isn't one; and more kinds than are told apart.
    ///
    /// # Errors
    ///
    /// With what is refused and why.
    pub fn check(&self) -> Result<(), String> {
        if self.holders.len() > KINDS {
            return Err(format!(
                "the store has {} kinds of holder, and at most {KINDS} are told apart",
                self.holders.len()
            ));
        }
        for (name, kind) in &self.holders {
            if name.trim().is_empty() || [RUNNING, OTHER, NO_ROOT].contains(&name.as_str()) {
                return Err(format!(
                    "a kind of the store's holders can't be named {name:?}"
                ));
            }
            if kind.links.is_empty() {
                return Err(format!(
                    "the store's holder {name:?} names no link, so it would hold nothing"
                ));
            }
            for link in &kind.links {
                Regex::new(link).map_err(|error| {
                    format!("the store's holder {name:?} names links by {link:?}: {error}")
                })?;
            }
        }
        Ok(())
    }

    /// The kinds in the order a root is asked of them: by name, those
    /// bound to a place before those naming a link anywhere. A pattern
    /// that isn't one names nothing; `check` refuses it at the build.
    #[must_use]
    pub fn kinds(&self) -> Vec<Kind> {
        let mut kinds: Vec<(bool, Kind)> = self
            .holders
            .iter()
            .map(|(name, kind)| {
                let links = kind.links.iter().filter_map(|link| Regex::new(link).ok());
                let kind_of = Kind {
                    name: name.clone(),
                    links: links.collect(),
                };
                (kind.anywhere, kind_of)
            })
            .collect();
        // Stable, so each half stays in name order.
        kinds.sort_by_key(|(anywhere, _)| *anywhere);
        kinds.into_iter().map(|(_, kind)| kind).collect()
    }
}

/// A store path as Nix describes it.
#[derive(Clone, Debug, Default, PartialEq)]
struct Kept {
    /// Its size unpacked, in bytes; none for a path only referred to,
    /// which Nix doesn't hold valid.
    size: Option<u64>,
    /// The paths it refers to, by their place.
    refers: Vec<u32>,
}

/// The store's paths and what each refers to, each named once.
#[derive(Debug, Default)]
pub struct Store {
    places: HashMap<String, u32>,
    paths: Vec<Kept>,
}

impl Store {
    /// The place of the path named `name`, given one where it is new.
    fn place(&mut self, name: &str) -> u32 {
        if let Some(&place) = self.places.get(name) {
            return place;
        }
        // Places count in u32, as references hold them; no store comes
        // near four billion paths.
        let place = u32::try_from(self.paths.len()).unwrap_or(u32::MAX);
        self.places.insert(name.to_owned(), place);
        self.paths.push(Kept::default());
        place
    }

    /// How many valid paths it holds, and their bytes unpacked.
    pub fn whole(&self) -> (usize, u64) {
        let sizes = self.paths.iter().filter_map(|path| path.size);
        (sizes.clone().count(), sizes.sum())
    }
}

/// Where a reading of `nix-store --dump-db` stands among a path's lines.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Line {
    Path,
    Hash,
    Size,
    Deriver,
    Count,
    /// With how many references still to come.
    Reference(usize),
}

/// The longest line taken: a store path is far shorter, so what runs
/// past it isn't Nix's registration and is refused before it is held.
const LONGEST: usize = 4096;

/// The store as `nix-store --dump-db` prints it, read as it comes: for
/// each valid path its name, its hash, its size unpacked, the
/// derivation recorded as building it or an empty line, how many paths
/// it refers to and each of those, a line each. A large store's is
/// hundreds of megabytes, so it is taken a piece at a time and only
/// each path's name, size and references are kept. With `derivers`, a
/// path keeps the derivation Nix recorded as building it, as Nix's
/// collector has it under `keep-derivations`.
#[derive(Debug)]
pub struct Dump {
    store: Store,
    derivers: bool,
    /// Whether a derivation keeps what it built, and each derivation
    /// recorded so far with the path it built.
    outputs: bool,
    built: Vec<(u32, u32)>,
    next: Line,
    /// The line begun and not yet ended.
    begun: Vec<u8>,
    /// The path being read: its place, its size and what it refers to.
    place: u32,
    size: u64,
    refers: Vec<u32>,
}

impl Dump {
    #[must_use]
    pub fn new(derivers: bool) -> Dump {
        Dump {
            store: Store::default(),
            derivers,
            outputs: false,
            built: Vec::new(),
            next: Line::Path,
            begun: Vec::new(),
            place: 0,
            size: 0,
            refers: Vec::new(),
        }
    }

    /// With `kept`, a derivation keeps each path recorded as built by
    /// it, as Nix's collector has it under `keep-outputs`. Nix keeps a
    /// path there for every valid derivation that builds it, and
    /// records one: what such a reading finds unkept is the most a
    /// collection takes, not what it takes.
    #[must_use]
    pub fn keeping_outputs(mut self, kept: bool) -> Dump {
        self.outputs = kept;
        self
    }

    /// Takes the next piece of what Nix printed, cut wherever it was.
    ///
    /// # Errors
    ///
    /// When a line isn't what Nix prints there.
    pub fn take(&mut self, piece: &[u8]) -> Result<(), String> {
        let mut rest = piece;
        while let Some(end) = rest.iter().position(|byte| *byte == b'\n') {
            let (line, after) = rest.split_at(end);
            rest = &after[1..];
            if self.begun.is_empty() {
                self.line(line)?;
            } else {
                self.begun.extend_from_slice(line);
                let whole = std::mem::take(&mut self.begun);
                self.line(&whole)?;
            }
        }
        self.begun.extend_from_slice(rest);
        if self.begun.len() > LONGEST {
            return Err(unread("a line longer than any path"));
        }
        Ok(())
    }

    /// Takes one whole line, as the one before it says to read it.
    fn line(&mut self, line: &[u8]) -> Result<(), String> {
        // Wherever its piece was cut, and so however much of it came at once.
        if line.len() > LONGEST {
            return Err(unread("a line longer than any path"));
        }
        let line = std::str::from_utf8(line).map_err(|_| unread("what isn't text"))?;
        let number = || line.parse::<u64>().map_err(|_| unread(line));
        self.next = match self.next {
            Line::Path if line.starts_with('/') => {
                self.place = self.store.place(line);
                self.refers.clear();
                Line::Hash
            }
            Line::Path => return Err(unread(line)),
            Line::Hash => Line::Size,
            Line::Size => {
                self.size = number()?;
                Line::Deriver
            }
            Line::Deriver => {
                if !line.is_empty() && (self.derivers || self.outputs) {
                    let deriver = self.store.place(line);
                    if self.derivers {
                        self.refers.push(deriver);
                    }
                    if self.outputs {
                        self.built.push((deriver, self.place));
                    }
                }
                Line::Count
            }
            Line::Count => {
                let left = usize::try_from(number()?).map_err(|_| unread(line))?;
                self.described_or(left)
            }
            Line::Reference(left) => {
                self.refer(line);
                self.described_or(left - 1)
            }
        };
        Ok(())
    }

    /// The path being read refers to the one named `name`: itself too,
    /// as most paths do, which following them takes once like any.
    fn refer(&mut self, name: &str) {
        let place = self.store.place(name);
        self.refers.push(place);
    }

    /// With `left` references still to come, the next line is one;
    /// with none, the path is described and the next line is a path's.
    fn described_or(&mut self, left: usize) -> Line {
        if left > 0 {
            return Line::Reference(left);
        }
        self.store.paths[self.place as usize] = Kept {
            size: Some(self.size),
            refers: std::mem::take(&mut self.refers),
        };
        Line::Path
    }

    /// The store read, once Nix has printed all of it.
    ///
    /// # Errors
    ///
    /// When what was taken ends within a path's lines: a listing cut
    /// short would have a path keep less than it does.
    pub fn end(self) -> Result<Store, String> {
        if self.next != Line::Path || !self.begun.is_empty() {
            return Err(unread("no more, within a path's lines"));
        }
        let mut store = self.store;
        // Only now, since a path's own lines replace what it refers to.
        for (deriver, built) in self.built {
            store.paths[deriver as usize].refers.push(built);
        }
        Ok(store)
    }
}

/// Why a reading of Nix's registration ended, given what it met.
fn unread(met: &str) -> String {
    let met: String = met.chars().take(120).collect();
    format!("nix-store --dump-db printed {met:?} where a path's lines don't have it")
}

/// One root as Nix's collector reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Root {
    /// The link's own path, or what Nix says in its place of a root
    /// that is no link: a process's file, or a path a build has in hand.
    pub link: String,
    /// The store path it keeps.
    pub path: String,
}

/// Where a reading of the roots stands within one root's line.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Within {
    Start,
    Plain,
    Quoted,
    Escaped,
}

/// The longest line a root takes: its link with a backslash before
/// every letter, and the path it keeps.
const LONGEST_ROOT: usize = 4 * LONGEST;

/// The most of the roots' listing held: two million short links.
const ROOTS_MOST: usize = 256 << 20;

/// The roots `nix-store --gc --print-roots` lists, read as they come:
/// a line each as `link -> path`, those naming a path in the store
/// alone. Nix from 2.35 says the link in quotes, with a backslash
/// before a quote or a backslash of the link's own and a line break of
/// its own as it is, so a line ends only outside them: a link holding
/// a line break stays one root, where cut at every break its second
/// half reads as a root by whatever link it spells, a system's own
/// among them. An older Nix quotes nothing, and there it still does.
/// A link that isn't text is taken with U+FFFD where it isn't, since
/// it is only matched and shown.
#[derive(Debug)]
pub struct Listing {
    /// The store's own folder, with the stroke after it.
    store: String,
    roots: Vec<Root>,
    /// The line begun and not yet ended, and where it stands.
    line: Vec<u8>,
    at: Within,
    held: usize,
}

impl Listing {
    /// A reading of the roots that keep a path in `store`.
    #[must_use]
    pub fn new(store: &str) -> Listing {
        Listing {
            store: format!("{}/", store.trim_end_matches('/')),
            roots: Vec::new(),
            line: Vec::new(),
            at: Within::Start,
            held: 0,
        }
    }

    /// Takes the next piece of what Nix printed, cut wherever it was.
    ///
    /// # Errors
    ///
    /// When a line runs past any root's, or the roots past what is held.
    pub fn take(&mut self, piece: &[u8]) -> Result<(), String> {
        for &byte in piece {
            self.at = match (self.at, byte) {
                (Within::Start | Within::Plain, b'\n') => {
                    self.root();
                    continue;
                }
                (Within::Start, b'"') | (Within::Escaped, _) => Within::Quoted,
                (Within::Start, _) | (Within::Quoted, b'"') => Within::Plain,
                (Within::Quoted, b'\\') => Within::Escaped,
                (at, _) => at,
            };
            self.line.push(byte);
            if self.line.len() > LONGEST_ROOT {
                return Err(unlisted("a line longer than any root's"));
            }
        }
        if self.held > ROOTS_MOST {
            return Err(unlisted("more roots than are held"));
        }
        Ok(())
    }

    /// Takes the line just ended as one root, where it names a path in
    /// the store.
    fn root(&mut self) {
        let ended = String::from_utf8_lossy(&std::mem::take(&mut self.line)).into_owned();
        self.at = Within::Start;
        let Some((link, path)) = ended.rsplit_once(" -> ") else {
            return;
        };
        // A root may name a file within a store path.
        let name = path
            .strip_prefix(&self.store)
            .and_then(|within| within.split('/').next());
        if let Some(name) = name.filter(|name| !name.is_empty()) {
            let root = Root {
                link: unquoted(link),
                path: format!("{}{name}", self.store),
            };
            self.held += root.link.len() + root.path.len();
            self.roots.push(root);
        }
    }

    /// The roots read, once Nix has printed all of them.
    ///
    /// # Errors
    ///
    /// When what was taken ends within a line: a listing cut short
    /// would have the store kept by fewer roots than it is.
    pub fn end(self) -> Result<Vec<Root>, String> {
        if !self.line.is_empty() {
            return Err(unlisted("no more, within a root's line"));
        }
        Ok(self.roots)
    }
}

/// Why a reading of Nix's roots ended, given what it met.
fn unlisted(met: &str) -> String {
    format!("nix-store --gc --print-roots printed {met}, which isn't its listing")
}

/// A link as Nix names it, out of the quotes Nix from 2.35 puts it in:
/// within them a backslash stands before a quote or a backslash of the
/// link's own. One Nix didn't quote is as it is.
fn unquoted(link: &str) -> String {
    let within = link
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'));
    let Some(within) = within else {
        return link.to_owned();
    };
    let mut plain = String::with_capacity(within.len());
    let mut letters = within.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '\\' => plain.extend(letters.next()),
            _ => plain.push(letter),
        }
    }
    plain
}

/// One kind of holder: its name, and the patterns one of which a root
/// link's path holds.
#[derive(Clone, Debug)]
pub struct Kind {
    pub name: String,
    pub links: Vec<Regex>,
}

/// What one holder keeps.
#[derive(Clone, Debug, PartialEq)]
pub struct Holder {
    /// The kind's name, or a root's own link.
    pub name: String,
    /// How many roots are its.
    pub roots: usize,
    /// The bytes nothing else keeps: no other kind for a kind, and no
    /// other root at all for a root said by its link.
    pub alone: u64,
    /// The bytes it keeps that something else keeps too.
    pub shared: u64,
}

/// What keeps a store, by holder.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    /// The store's valid paths, and their bytes unpacked.
    pub paths: usize,
    pub bytes: u64,
    /// Each kind with a root, the one keeping most alone first.
    pub kinds: Vec<Holder>,
    /// Each root no kind names, the one keeping most alone first.
    pub others: Vec<Holder>,
    /// The paths no root keeps, which a collection would take, and
    /// their bytes.
    pub unrooted_paths: usize,
    pub unrooted: u64,
    /// The bytes more than one kind keeps.
    pub by_many: u64,
}

/// Whether Nix names `link` for a root that is no link on the disk: a
/// running program's, or one a build holds.
fn runs(link: &str) -> bool {
    link.starts_with("/proc/") || link.starts_with('{')
}

/// Marks with `mark` every path the paths `from` keep, themselves
/// included, each once: `mark` says whether a path was new to it.
fn reach(store: &Store, from: &[u32], mut mark: impl FnMut(u32) -> bool) {
    let mut ahead: Vec<u32> = from.iter().copied().filter(|place| mark(*place)).collect();
    while let Some(place) = ahead.pop() {
        for &reference in &store.paths[place as usize].refers {
            if mark(reference) {
                ahead.push(reference);
            }
        }
    }
}

/// Roots sorted by kind: for each kind, then for running programs and
/// for the roots no kind names, how many roots are its and the places
/// of the paths they keep; and each of the last by its link.
struct Sorted<'a> {
    counts: Vec<usize>,
    starts: Vec<Vec<u32>>,
    lone: Vec<(&'a str, u32)>,
}

/// Sorts `roots` by the first of `kinds` that names each one's link.
fn sorted<'a>(store: &Store, roots: &'a [Root], kinds: &[Kind]) -> Sorted<'a> {
    let (running, other) = (kinds.len(), kinds.len() + 1);
    let mut sorted = Sorted {
        counts: vec![0; other + 1],
        starts: vec![Vec::new(); other + 1],
        lone: Vec::new(),
    };
    for root in roots {
        let kind = if runs(&root.link) {
            running
        } else {
            let named = |kind: &Kind| kind.links.iter().any(|link| link.is_match(&root.link));
            kinds.iter().position(named).unwrap_or(other)
        };
        sorted.counts[kind] += 1;
        // A root naming a path Nix doesn't know keeps nothing, and is
        // counted all the same.
        let Some(&place) = store.places.get(&root.path) else {
            continue;
        };
        sorted.starts[kind].push(place);
        if kind == other {
            sorted.lone.push((&root.link, place));
        }
    }
    sorted
}

/// What keeps `store`, given the roots Nix names and the kinds a
/// machine declares, of which the first by its place that names a
/// root's link has it. Past `KINDS` of them, the rest name nothing.
///
/// # Errors
///
/// [`STOOD_DOWN`] once `stop` says so, asked before each kind and each
/// root no kind names: any account makes such roots, and each costs a
/// walk of what it keeps.
pub fn held(
    store: &Store,
    roots: &[Root],
    kinds: &[Kind],
    stop: &dyn Fn() -> bool,
) -> Result<Held, String> {
    let stood_down = || STOOD_DOWN.to_owned();
    let kinds = &kinds[..kinds.len().min(KINDS)];
    let sorted = sorted(store, roots, kinds);
    // Which kinds keep each path, a bit a kind.
    let mut holders = vec![0u64; store.paths.len()];
    for (kind, from) in sorted.starts.iter().enumerate() {
        if stop() {
            return Err(stood_down());
        }
        let bit = 1u64 << kind;
        reach(store, from, |place| {
            let new = holders[place as usize] & bit == 0;
            holders[place as usize] |= bit;
            new
        });
    }
    let (paths, bytes) = store.whole();
    let mut held = Held {
        paths,
        bytes,
        others: others(store, &sorted.lone, &holders, kinds.len() + 1, stop)
            .ok_or_else(stood_down)?,
        ..Held::default()
    };
    // What each kind keeps alone, and with another.
    let mut sums = vec![(0u64, 0u64); sorted.counts.len()];
    for (path, &by) in store.paths.iter().zip(&holders) {
        let Some(size) = path.size else { continue };
        match by.count_ones() {
            0 => {
                held.unrooted_paths += 1;
                held.unrooted += size;
            }
            1 => sums[by.trailing_zeros() as usize].0 += size,
            _ => {
                held.by_many += size;
                for (kind, sum) in sums.iter_mut().enumerate() {
                    if by & (1u64 << kind) != 0 {
                        sum.1 += size;
                    }
                }
            }
        }
    }
    let names = kinds.iter().map(|kind| &*kind.name).chain([RUNNING, OTHER]);
    held.kinds = names
        .zip(sorted.counts)
        .zip(sums)
        .filter(|((_, roots), _)| *roots > 0)
        .map(|((name, roots), (alone, shared))| Holder {
            name: name.to_owned(),
            roots,
            alone,
            shared,
        })
        .collect();
    largest_first(&mut held.kinds);
    Ok(held)
}

/// Each of `lone`, the roots no kind names, as a holder of its own:
/// alone it keeps what no kind and no other such root keeps. `holders`
/// says which kinds keep each path, and `other` is these roots' own
/// place among the kinds. A path many of them name is walked once, so
/// the links an account makes to one path cost one walk; none once
/// `stop` says so, asked before each walk.
fn others(
    store: &Store,
    lone: &[(&str, u32)],
    holders: &[u64],
    other: usize,
    stop: &dyn Fn() -> bool,
) -> Option<Vec<Holder>> {
    // Each path these roots name, once, with how many of them name it.
    let mut named: HashMap<u32, usize> = HashMap::new();
    let mut starts: Vec<(u32, usize)> = Vec::new();
    for (_, place) in lone {
        let next = starts.len();
        let at = *named.entry(*place).or_insert(next);
        if at == next {
            starts.push((*place, 0));
        }
        starts[at].1 += 1;
    }
    // For each path: the last start that reached it, and whether more
    // than one root did.
    let mut last = vec![usize::MAX; store.paths.len()];
    let mut many = vec![false; store.paths.len()];
    let mut whole = vec![0u64; starts.len()];
    for (start, (place, roots)) in starts.iter().enumerate() {
        if stop() {
            return None;
        }
        reach(store, &[*place], |place| {
            let at = place as usize;
            if last[at] == start {
                return false;
            }
            many[at] = *roots > 1 || last[at] != usize::MAX;
            last[at] = start;
            whole[start] += store.paths[at].size.unwrap_or_default();
            true
        });
    }
    let mut alone = vec![0u64; starts.len()];
    for (at, path) in store.paths.iter().enumerate() {
        if last[at] != usize::MAX && !many[at] && holders[at] == 1u64 << other {
            alone[last[at]] += path.size.unwrap_or_default();
        }
    }
    let mut held: Vec<Holder> = lone
        .iter()
        .map(|(link, place)| {
            let start = named[place];
            Holder {
                name: (*link).to_owned(),
                roots: 1,
                alone: alone[start],
                shared: whole[start] - alone[start],
            }
        })
        .collect();
    largest_first(&mut held);
    Some(held)
}

/// Orders holders by what each keeps alone, the most first, then by
/// what it shares, then by name.
fn largest_first(holders: &mut [Holder]) {
    holders.sort_by(|one, other| {
        (other.alone, other.shared)
            .cmp(&(one.alone, one.shared))
            .then_with(|| one.name.cmp(&other.name))
    });
}
