//! The store's holders as a machine's guard reads them of Nix and keeps
//! them: what Nix describes of every path, the roots its collector
//! starts from, and the account of them every account reads.
//!
//! Read once with the night's count, at idle priority, by two of Nix's
//! own listings and no lock of its: `nix-store --dump-db`, taken as it
//! comes since a large store's is hundreds of megabytes, then the
//! roots, so a path added between the two is either described or
//! rooted to nothing known, which keeps nothing. With no lock, a
//! collection may delete a path the dump was about to describe, which
//! fails it: it is asked once more.

use crate::garbage::{LIST_TIMEOUT, streamed};
use crate::store_holders::{
    Declared, Dump, Held, Holder, Listing, Owner, Root, Shape, Store, held,
};
use serde::{Deserialize, Serialize};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// The file in the machine's state folder the holders are kept in.
pub const FILE: &str = "store.json";

/// How many of the roots no kind names are kept by their own link: the
/// ones keeping most alone. The rest are kept as how many they are and
/// what they keep alone together.
pub const LISTED: usize = 40;

/// One holder as it is kept: what it keeps, and for a kind what the
/// machine declared of who makes its roots and what they're for. Its
/// name is a kind's declared word among `kinds` and a root's own link
/// among `other_roots`: the disk-account daemon tells the first and
/// never the second, so a lone root is listed only among the others.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Said {
    pub name: String,
    pub roots: usize,
    pub alone_bytes: u64,
    pub shared_bytes: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub made_by: String,
    #[serde(default, rename = "for", skip_serializing_if = "String::is_empty")]
    pub what_for: String,
}

impl Said {
    fn of(holder: &Holder, declared: &Declared) -> Said {
        let kind = declared.holders.get(&holder.name);
        Said {
            name: holder.name.clone(),
            roots: holder.roots,
            alone_bytes: holder.alone,
            shared_bytes: holder.shared,
            made_by: kind.map(|kind| kind.made_by.clone()).unwrap_or_default(),
            what_for: kind.map(|kind| kind.what_for.clone()).unwrap_or_default(),
        }
    }
}

/// One owner of roots no kind names as it is kept: its shape, its
/// name by that shape (a quest's id, a tree's folder or a folder's
/// path), and what all its roots keep as one holder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Owned {
    pub shape: Shape,
    pub name: String,
    pub roots: usize,
    pub alone_bytes: u64,
    pub shared_bytes: u64,
}

impl Owned {
    fn of(owner: &Owner) -> Owned {
        Owned {
            shape: owner.shape,
            name: owner.held.name.clone(),
            roots: owner.held.roots,
            alone_bytes: owner.held.alone,
            shared_bytes: owner.held.shared,
        }
    }
}

/// What keeps a store, as it is kept for every account to read. Sizes
/// are Nix's, of each path unpacked.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    /// When it was read, in seconds since 1970.
    pub at: f64,
    /// The store read.
    pub store: PathBuf,
    pub paths: usize,
    pub bytes: u64,
    /// Each kind with a root, the one keeping most alone first.
    pub kinds: Vec<Said>,
    /// The roots no kind names that keep most alone, by their links.
    pub other_roots: Vec<Said>,
    /// How many more such roots there are, and what they keep alone.
    pub more_roots: usize,
    pub more_alone_bytes: u64,
    /// The owners of the roots no kind names, every one of them: none
    /// where an earlier guard kept this.
    #[serde(default)]
    pub owners: Vec<Owned>,
    /// How many of Nix's links to roots made anywhere name a link
    /// that is gone, so keep nothing.
    #[serde(default)]
    pub gone_links: usize,
    /// What no root keeps, which a collection would take.
    pub unrooted_paths: usize,
    pub unrooted_bytes: u64,
    /// What more than one kind keeps.
    pub shared_bytes: u64,
    /// Whether the machine keeps what a kept derivation built, so a
    /// collection takes less than no root keeps: Nix keeps a path for
    /// every derivation that builds it, and its listing names one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keeps_outputs: bool,
}

impl Kept {
    /// What `held` says of the store at `store`, read at `at`, with
    /// what `declared` says of each kind.
    #[must_use]
    pub fn of(held: &Held, declared: &Declared, store: &Path, at: f64) -> Kept {
        let said = |holder: &Holder| Said::of(holder, declared);
        let more = held.others.iter().skip(LISTED);
        Kept {
            at,
            store: store.to_owned(),
            paths: held.paths,
            bytes: held.bytes,
            kinds: held.kinds.iter().map(said).collect(),
            other_roots: held.others.iter().take(LISTED).map(said).collect(),
            more_roots: more.clone().count(),
            more_alone_bytes: more.map(|holder| holder.alone).sum(),
            owners: held.owners.iter().map(Owned::of).collect(),
            gone_links: 0,
            unrooted_paths: held.unrooted_paths,
            unrooted_bytes: held.unrooted,
            shared_bytes: held.by_many,
            keeps_outputs: false,
        }
    }
}

pub use crate::store_holders::STOOD_DOWN;

/// One read of the store, as it is asked.
struct Asking<'a> {
    nix_store: PathBuf,
    idle: bool,
    stop: &'a AtomicBool,
}

impl Asking<'_> {
    /// Hands what `nix-store` prints for `words` to `sink` as it comes.
    fn listing(
        &self,
        words: &[&str],
        sink: &mut dyn FnMut(&[u8]) -> Result<(), String>,
    ) -> Result<(), String> {
        let program = std::iter::once(self.nix_store.clone().into_os_string());
        let argv: Vec<OsString> = program.chain(words.iter().map(Into::into)).collect();
        let argv: Vec<&OsStr> = argv.iter().map(AsRef::as_ref).collect();
        streamed(&argv, LIST_TIMEOUT, self.idle, self.stop, sink)
    }

    /// The store as Nix describes it, keeping derivations and what
    /// they built as `keeping` says.
    fn described(&self, (derivers, outputs): (bool, bool)) -> Result<Store, String> {
        let mut dump = Dump::new(derivers).keeping_outputs(outputs);
        self.listing(&["--dump-db"], &mut |piece| dump.take(piece))?;
        dump.end()
    }

    /// The roots Nix's collector starts from that keep a path in `store`.
    fn roots(&self, store: &Path) -> Result<Vec<Root>, String> {
        let mut listing = Listing::new(&store.to_string_lossy());
        self.listing(&["--gc", "--print-roots"], &mut |piece| listing.take(piece))?;
        listing.end()
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

/// What keeps the store at `store`, as `nix-store` beside `nix` lists
/// it now, sorted into the kinds `declared` names. The commands run at
/// idle priority with `idle`, and they and the sums end when `stop` is
/// set, which is told as [`STOOD_DOWN`].
///
/// # Errors
///
/// When Nix fails a listing, the dump a second time, one isn't what
/// Nix prints, or the roots name none of the store's paths though it
/// has some: every path would read as kept by nothing.
pub fn read(
    nix: &Path,
    store: &Path,
    declared: &Declared,
    (idle, stop): (bool, &AtomicBool),
    at: f64,
) -> Result<Kept, String> {
    let asking = Asking {
        nix_store: nix.with_file_name("nix-store"),
        idle,
        stop,
    };
    let stood_down = |why: String| {
        if asking.stopped() {
            STOOD_DOWN.to_owned()
        } else {
            why
        }
    };
    // As Nix's collector keeps a path's derivation, and what a kept
    // derivation built, unless told not to. A read stood down before
    // it is asked anything asks nothing.
    let keeping = |setting| !asking.stopped() && !crate::dead::said_off(nix, setting, idle);
    let keeps = (keeping("keep-derivations"), keeping("keep-outputs"));
    // Once more where it failed with nothing stopping it, as where a
    // collection deleted a path it was about to describe.
    let again = |why| {
        if asking.stopped() {
            Err(why)
        } else {
            asking.described(keeps)
        }
    };
    let described = asking.described(keeps).or_else(again).map_err(stood_down)?;
    let roots = asking.roots(store).map_err(stood_down)?;
    let held = held(&described, &roots, &declared.kinds(), &|| asking.stopped())?;
    if held.paths > 0 && held.unrooted_paths == held.paths {
        return Err(format!(
            "nix-store --gc --print-roots named no root in {}, so nothing would read as kept",
            store.display()
        ));
    }
    Ok(Kept {
        keeps_outputs: keeps.1,
        ..Kept::of(&held, declared, store, at)
    })
}

/// Keeps `kept` in the state folder `state` for every account to read.
///
/// # Errors
///
/// When the file can't be written.
pub fn keep(state: &Path, kept: &Kept) -> std::io::Result<()> {
    crate::state::share(&state.join(FILE), kept)
}

/// What the machine's guard last kept of the store in `state`, or none.
#[must_use]
pub fn load(state: &Path) -> Option<Kept> {
    // None kept on a machine that declares no kinds, and one that
    // can't be read is as none: the account says the store's holders
    // only where the guard read them.
    let kept = std::fs::read_to_string(state.join(FILE)).ok()?;
    serde_json::from_str(&kept).ok()
}
