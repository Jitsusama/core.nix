//! The store's holders as a machine's guard reads them of Nix and keeps
//! them: what Nix describes of every path, the roots its collector
//! starts from, and the account of them every account reads.
//!
//! Read once with the night's count, at idle priority, by two of Nix's
//! own listings and no lock of its: `nix-store --dump-db`, taken as it
//! comes since a large store's is hundreds of megabytes, then the
//! roots, so a path added between the two is either described or
//! rooted to nothing known, which keeps nothing.

use crate::garbage::{LIST_TIMEOUT, ran, streamed};
use crate::store_holders::{Declared, Dump, Held, Holder, held, roots};
use serde::{Deserialize, Serialize};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// The file in the machine's state folder the holders are kept in.
pub const FILE: &str = "store.json";

/// How many of the roots no kind names are kept by their own link: the
/// ones keeping most alone. The rest are kept as how many they are and
/// what they keep alone together.
pub const LISTED: usize = 40;

/// One holder as it is kept: what it keeps, and for a kind what the
/// machine declared of who makes its roots and what they're for.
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
    /// What no root keeps, which a collection would take.
    pub unrooted_paths: usize,
    pub unrooted_bytes: u64,
    /// What more than one kind keeps.
    pub shared_bytes: u64,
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
            unrooted_paths: held.unrooted_paths,
            unrooted_bytes: held.unrooted,
            shared_bytes: held.by_many,
        }
    }
}

/// What keeps the store at `store`, as `nix-store` beside `nix` lists
/// it now, sorted into the kinds `declared` names. The commands run at
/// idle priority with `idle`, and end when `stop` is set.
///
/// # Errors
///
/// When Nix fails a listing, one isn't what Nix prints, or the roots
/// name none of the store's paths though it has some: every path would
/// read as kept by nothing.
pub fn read(
    nix: &Path,
    store: &Path,
    declared: &Declared,
    (idle, stop): (bool, &AtomicBool),
    at: f64,
) -> Result<Kept, String> {
    let nix_store = nix.with_file_name("nix-store");
    let asking = |words: &[&'static str]| -> Vec<std::ffi::OsString> {
        let program = std::iter::once(nix_store.clone().into_os_string());
        program.chain(words.iter().map(Into::into)).collect()
    };
    // As Nix's collector keeps a path's derivation, unless told not to.
    let derivers = !crate::dead::said_off(nix, "keep-derivations", idle);
    let mut dump = Dump::new(derivers);
    let argv = asking(&["--dump-db"]);
    let argv: Vec<&OsStr> = argv.iter().map(AsRef::as_ref).collect();
    let mut take = |piece: &[u8]| dump.take(piece);
    streamed(&argv, LIST_TIMEOUT, idle, stop, &mut take)?;
    let described = dump.end()?;
    let argv = asking(&["--gc", "--print-roots"]);
    let argv: Vec<&OsStr> = argv.iter().map(AsRef::as_ref).collect();
    let listed = ran(&argv, LIST_TIMEOUT, idle)?;
    let roots = roots(&listed, &store.to_string_lossy());
    let held = held(&described, &roots, &declared.kinds());
    if held.paths > 0 && held.unrooted_paths == held.paths {
        return Err(format!(
            "nix-store --gc --print-roots named no root in {}, so nothing would read as kept",
            store.display()
        ));
    }
    Ok(Kept::of(&held, declared, store, at))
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
