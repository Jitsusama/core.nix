//! The chain: the backup's history as age-encrypted git bundles on a
//! carrier, a history of its own whose only files are the bundles, so
//! pushing it publishes nothing else.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use regex::Regex;
use sha2::{Digest, Sha256};

use crate::away;
use crate::error::{Doing, Error, Result};
use crate::presence::{Sign, Waiting};
use crate::publish::Remote;
use crate::repository::{BRANCH, Repository};
use crate::run::Tools;
use crate::scratch::Scratch;

// The published side of the local repository. CARRIER is the carrier;
// BUNDLED is the last backup commit a bundle carries, and PUSHED the carrier
// as the remote last took it.
pub const CARRIER: &str = "refs/age/carrier";
pub const BUNDLED: &str = "refs/age/bundled";
pub const PUSHED: &str = "refs/age/pushed";
// Beneath REPLACED, each carrier a chain that started again took the place
// of while it was ahead of PUSHED: the remote may hold a commit of it that
// no run lived to record, which the push must know for this machine's own
// (publish/). Kept until a push lands, when the remote holds the new chain.
pub const REPLACED: &str = "refs/age/replaced";
// Kept from the run that finds the remote holding less of the chain than
// PUSHED says, until the remote holds it all again: PUSHED moves only as a
// push lands, so until the first does it still names the carrier, and a
// run that can't ask the remote must not read that as nothing to send
// (publish/).
pub const OWED: &str = "refs/age/owed";
const BUNDLES: &str = "bundles";

// A bundle is one file, or numbered pieces of one when it's too big for the
// remote to take whole: joined in order, the pieces are the sealed bundle.
pub static BUNDLE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(bundles/\d{6}\.bundle\.age)(?:\.(\d{3}))?\n?$")
        .expect("the bundle pattern is valid")
});

// Beside the bundles, a fingerprint of the recipients they were sealed to:
// when the recipients change, everything is sealed again for the new ones.
pub const RECIPIENTS: &str = "recipients";
// Each chain has a key of its own, sealed to the recipients, and its bundles
// are sealed to that key alone. A restore opens the key once and every
// bundle with it, so a YubiKey asks for its PIN and a touch once rather than
// once a bundle, and the hourly run seals with its public half.
pub const CHAIN_KEY: &str = "key.age";
pub const CHAIN_RECIPIENT: &str = "key.pub";

/// The age plugin a YubiKey answers through. Its recipients carry
/// everything needed to open what's sealed to them, so the key and its PIN
/// are enough.
pub const YUBIKEY_PLUGIN: &str = "fido2-hmac";

// A fetch into a scratch repository, with no maintenance left running behind
// it to race the scratch folder's removal.
pub const FETCH: [&str; 6] = [
    "-c",
    "gc.auto=0",
    "-c",
    "maintenance.auto=false",
    "fetch",
    "--quiet",
];

/// How long a chain grows and how its bundles are cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// How many bundles a chain carries before a seal starts it again from
    /// one full bundle, once Joel has been away `away_before_checkpoint`.
    pub checkpoint_after: usize,
    /// How many bundles a chain carries before the next seal starts it
    /// again whether he is away or not.
    pub checkpoint_by: usize,
    /// How long Joel has been away before a long chain starts again.
    pub away_before_checkpoint: Duration,
    /// How many runs a bundle too heavy for one push waits for him to be
    /// away before it lands whether he is or not.
    pub heavy_waits_runs: u32,
    /// The most a piece of a bundle holds.
    pub piece_size: u64,
    /// The most pieces a bundle may be cut into.
    pub most_pieces: usize,
    /// The most a run's pushes carry in any span of time.
    pub pace: Pace,
    /// How long a push that carries a piece may run before it is ended
    /// as one that hangs.
    pub push_ends_by: Duration,
    /// How long asking the remote what a branch holds, or a push that
    /// carries nothing, may run before it is ended the same way.
    pub ask_ends_by: Duration,
}

/// The most a run's pushes carry in any span of time: so many bytes of
/// bundles within any span this long.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pace {
    pub bytes: u64,
    pub within: Duration,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            // A restore opens every bundle of a chain, so the longer a
            // chain may grow the more it opens: 400 as a rule, and up to
            // `checkpoint_by` where no run found Joel away. How long 400
            // take hasn't been timed. It was 100 on the first remote. The
            // one since deletes no
            // repository, and whether it drops a bundle no branch reaches
            // any more isn't known, so each checkpoint is taken to stay
            // there for good: at an hourly bundle, 100 kept a new 940 MiB
            // about every four days, and 400 keeps one about every
            // seventeen.
            //
            // Lowering either number is not quiet: a chain already past
            // the new `checkpoint_by` starts again at its next seal,
            // whoever is at the machine.
            checkpoint_after: 400,
            // A checkpoint is the whole history in one bundle, 940 MiB by
            // December 2026, and on 4 December one went up Joel's home line
            // at 14:00, in his working day. So a long chain keeps growing a
            // small bundle an hour until he has been away an hour, as at
            // night, when the checkpoint has the line to itself: ten
            // minutes away is a coffee, and a checkpoint begun then would
            // meet him back with most of its pieces still to land, holding
            // every hour's bundle behind it (publish/). One that never
            // finds him away starts again at twice the length, so a sign
            // of him stuck on costs a restore twice the bundles, not the
            // bound.
            checkpoint_by: 800,
            away_before_checkpoint: Duration::from_hours(1),
            // A heavy bundle that 24 hourly runs in a row have found him
            // in front of has met no run of him away, which on a machine
            // that runs through the night is a sign stuck on rather than
            // a day at the desk. Runs rather than hours, since a laptop
            // sleeps: a bundle held on a Friday evening is not a day late
            // on Monday morning, when hours would send it up as he sits
            // down. A run that finds him away starts the count again.
            heavy_waits_runs: 24,
            // The remote these numbers were set for refuses a push whose
            // whole request is over 32 MiB, pack
            // and framing together, and a full bundle holds a machine's
            // whole history, so it is cut. Each piece goes up in a push of
            // its own, and half the bound leaves the framing room. It was
            // 16 MiB before that remote: on 26 November, over an uplink the
            // house's queue kept full, a 32 MiB piece took about 22
            // minutes, and GitHub, the remote then, ended pushes of a piece
            // with HTTP 408 after 25 minutes and more, each costing the
            // whole piece. At 16 MiB one takes about half that, so a push
            // the remote ends or the run's limit costs less, and a full
            // piece stays over the repository's delta limit (repository.rs),
            // so git never searches its ciphertext for deltas. How the
            // remote since
            // ends a slow push, if it does, hasn't been seen. One that
            // stops moving altogether git gives up after ten minutes, on
            // either machine (publish's push).
            piece_size: 16 * 1024 * 1024,
            // Three digits number the pieces.
            most_pieces: 999,
            // Joel's rule for his home line is that the laptop sends no
            // more than 100 MB in any minute. Pieces go back to back, and
            // so do the steps of a chain a new remote is sent whole, so
            // without a pace of its own a run sends as fast as the line
            // gives. On 8 December 2026 the laptop's uplink shaper kept
            // the line to about 81 MB a minute, but a shaper can be off or
            // changed. 60 MB is three pieces a minute, leaving the rule
            // room for what else a machine sends: a 940 MiB checkpoint
            // then takes about twenty minutes at the least.
            pace: Pace {
                bytes: 60_000_000,
                within: Duration::from_mins(1),
            },
            // On 8 December 2026 the remote's push service was killed for
            // want of memory about every two minutes. A push it was
            // killed before answering failed with HTTP 503 and was tried
            // again; one it was killed partway through answering got the
            // banner and nothing after, and git waited for the rest for
            // good, with no transfer running for its own patience to time
            // (publish's push). Twice in three runs on the laptop that held
            // the backup's lock until the unit was stopped by hand; the
            // unit's two hours would have ended it, and on the Mac,
            // whose job has no limit, nothing would. So a push still
            // running at this time is ended and tried again. It ends one
            // that still moves too, which then never lands, so the time
            // is well past any push seen: a push carries one piece at
            // most, 16 MiB, a step heavier than that going up a piece a
            // push, and the slowest seen took 32 MiB up in about 22
            // minutes, which is a piece in eleven.
            push_ends_by: Duration::from_mins(30),
            // An ask, or a push that only moves a branch, carries a few
            // kilobytes. Git gives up an ask whose connection moves
            // nothing for a minute, so five minutes is only ever an ask
            // that hangs as those pushes did; the push that moves a
            // branch is the landing branch's being taken away, which is
            // left for the next run where it fails.
            ask_ends_by: Duration::from_mins(5),
        }
    }
}

/// The age plugins that open a chain without an identity file, as a
/// YubiKey's does, and whether they may ask at the terminal.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plugins {
    names: Vec<String>,
    interactive: bool,
}

impl Plugins {
    /// No plugins: identity files alone open the chain.
    pub fn none() -> Plugins {
        Plugins::default()
    }

    /// A YubiKey's plugin, asking for its PIN and a touch at the terminal.
    pub fn yubikey() -> Plugins {
        Plugins {
            names: vec![YUBIKEY_PLUGIN.to_owned()],
            interactive: true,
        }
    }

    /// These plugins, asking nothing at the terminal.
    #[cfg(test)]
    pub(crate) fn quiet(names: &[&str]) -> Plugins {
        Plugins {
            names: names.iter().map(|name| (*name).to_owned()).collect(),
            interactive: false,
        }
    }

    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    pub fn interactive(&self) -> bool {
        self.interactive
    }
}

/// A chain's own key: its recipient, and its secret half sealed to every
/// recipient.
struct ChainKey {
    recipient: String,
    sealed: Vec<u8>,
}

/// A new key for a chain, sealed to every recipient. Its secret half passes
/// from age-keygen to age through memory and is never written down
/// unsealed.
fn new_chain_key(tools: &Tools, recipients: &[String]) -> Result<ChainKey> {
    let made = tools.tool("age-keygen").output()?;
    let mut secret = Vec::new();
    for line in made.split(|byte| *byte == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.starts_with(b"AGE-SECRET") {
            secret.extend_from_slice(line);
            secret.push(b'\n');
        }
    }
    let recipient = tools
        .tool("age-keygen")
        .arg("-y")
        .input(secret.clone())
        .text()?;
    let mut age = tools.tool("age");
    for each in recipients {
        age = age.arg("-r").arg(each);
    }
    let sealed = age.input(secret).output()?;
    Ok(ChainKey {
        recipient: recipient.trim().to_owned(),
        sealed,
    })
}

/// A piece number, or None for a bundle in one file, beside its blob.
type Piece = (Option<u32>, String);

/// A carrier's bundles by name, each with its files in order: one
/// unnumbered file, or its numbered pieces.
pub fn chain_bundles(entries: &BTreeMap<String, String>) -> BTreeMap<String, Vec<Piece>> {
    let mut bundles: BTreeMap<String, Vec<Piece>> = BTreeMap::new();
    for (path, blob) in entries {
        if let Some(matched) = BUNDLE_NAME.captures(path) {
            let piece = matched
                .get(2)
                .and_then(|number| number.as_str().parse().ok());
            bundles
                .entry(matched[1].to_owned())
                .or_default()
                .push((piece, blob.clone()));
        }
    }
    for files in bundles.values_mut() {
        files.sort_by_key(|(piece, _)| piece.unwrap_or(0));
    }
    bundles
}

/// The sealed bundle laid out as it goes on the carrier: itself when it
/// fits in one piece, and otherwise cut into pieces of at most the piece
/// size beside it.
fn in_pieces(sealed: &Path, limits: Limits) -> Result<Vec<PathBuf>> {
    let reading = || format!("reading {}", sealed.display());
    let size = fs::metadata(sealed).doing(reading)?.len();
    if size <= limits.piece_size {
        return Ok(vec![sealed.to_owned()]);
    }
    let name = sealed
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut whole = fs::File::open(sealed).doing(reading)?;
    let mut pieces = Vec::new();
    loop {
        let mut chunk = Vec::new();
        (&mut whole)
            .take(limits.piece_size)
            .read_to_end(&mut chunk)
            .doing(reading)?;
        if chunk.is_empty() {
            return Ok(pieces);
        }
        if pieces.len() == limits.most_pieces {
            return Err(Error::TooManyPieces(limits.most_pieces));
        }
        let piece = sealed.with_file_name(format!("{name}.{:03}", pieces.len() + 1));
        fs::File::create(&piece)
            .and_then(|mut file| file.write_all(&chunk))
            .doing(|| format!("writing {}", piece.display()))?;
        pieces.push(piece);
    }
}

/// Which recipients a chain is sealed to, without naming them.
fn fingerprint(recipients: &[String]) -> Vec<u8> {
    let mut unique: Vec<&str> = recipients.iter().map(String::as_str).collect();
    unique.sort_unstable();
    unique.dedup();
    let digest = Sha256::digest(unique.join("\n").as_bytes());
    format!("{digest:x}\n").into_bytes()
}

/// What a seal added to the carrier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sealed {
    /// The bundle's name, or None when nothing was new and a long chain
    /// only waits.
    pub name: Option<String>,
    /// How many bundles the chain carries, when that is enough to start it
    /// again and it waits for Joel to be away to, and the sign of him.
    pub waits: Option<Waiting>,
    /// How many bundles the chain carried, when it started again for
    /// reaching `checkpoint_by`, whoever was at the machine.
    pub at_longest: Option<usize>,
}

/// Bundle the commits since the last bundle, seal it, and add it to the
/// carrier, returning what it added, or None when there was nothing to
/// seal.
///
/// It's sealed to the chain's own key, which is sealed to every recipient.
/// The bundle's name is its place in the chain, so the published history
/// says nothing of what it holds.
///
/// The chain starts again from one full bundle, on a carrier with no past,
/// when it's long or its recipients have changed: so a restore and the
/// remote stay bounded, and a recipient added, such as a YubiKey, can open
/// everything rather than only what came after it. A long chain waits for
/// Joel to be away to (`Limits`), and then starts again though nothing is
/// new, since a night with no change is as good a time as any; a machine
/// that keeps no sign of him waits for a change, as it always did. Changed
/// recipients seal at once, since a new one can open nothing until they
/// have, and what they seal goes up as any heavy bundle does (publish/).
pub fn seal(repository: &Repository, remote: &Remote) -> Result<Option<Sealed>> {
    let Some(head) = repository.head()? else {
        return Ok(None);
    };
    let bundled = repository.rev(BUNDLED)?;
    let carrier = repository.rev(CARRIER)?;
    let entries = repository.blobs(carrier.as_deref())?;
    let mark = fingerprint(&remote.recipients);
    let rekeyed = match (&carrier, entries.get(RECIPIENTS)) {
        (None, _) => false,
        (Some(_), Some(recipients)) if entries.contains_key(CHAIN_RECIPIENT) => {
            repository.read(recipients)? != mark
        }
        (Some(_), _) => true,
    };
    let quiet = bundled.as_deref() == Some(head.as_str());
    let count = chain_bundles(&entries).len();
    let length = if rekeyed {
        Length::default()
    } else {
        length_of(repository, remote, count, quiet)?
    };
    if quiet && !rekeyed && !length.due {
        // Nothing to seal; a long chain a sign of him keeps growing says
        // which, so a sign stuck on shows on a quiet night too.
        return Ok(length.kept_by.map(|sign| Sealed {
            name: None,
            waits: Some(Waiting {
                bundles: count,
                sign,
            }),
            at_longest: None,
        }));
    }
    let restart = carrier.is_none() || bundled.is_none() || rekeyed || length.due;
    let mut tree: BTreeMap<String, String> = BTreeMap::new();
    if restart {
        let key = new_chain_key(repository.tools(), &remote.recipients)?;
        tree.insert(CHAIN_KEY.to_owned(), repository.store_bytes(&key.sealed)?);
        tree.insert(
            CHAIN_RECIPIENT.to_owned(),
            repository.store_bytes(format!("{}\n", key.recipient).as_bytes())?,
        );
    } else {
        tree.extend(
            entries
                .iter()
                .filter(|(path, _)| BUNDLE_NAME.is_match(path))
                .map(|(path, blob)| (path.clone(), blob.clone())),
        );
        for kept in [CHAIN_KEY, CHAIN_RECIPIENT] {
            let blob = entries
                .get(kept)
                .ok_or_else(|| Error::Unexpected(format!("the carrier has no {kept}")))?;
            tree.insert(kept.to_owned(), blob.clone());
        }
    }
    let chain_recipient = String::from_utf8_lossy(&repository.read(&tree[CHAIN_RECIPIENT])?)
        .trim()
        .to_owned();
    let name = format!(
        "{BUNDLES}/{:06}.bundle.age",
        if restart { 0 } else { count } + 1
    );

    let since = bundled.as_deref().filter(|_| !restart);
    let stored = stored_bundle(repository, &chain_recipient, since, remote.limits)?;
    if let [whole] = stored.as_slice() {
        tree.insert(name.clone(), whole.clone());
    } else {
        for (number, blob) in stored.into_iter().enumerate() {
            tree.insert(format!("{name}.{:03}", number + 1), blob);
        }
    }
    tree.insert(RECIPIENTS.to_owned(), repository.store_bytes(&mark)?);
    let written = repository.write_tree(&tree)?;
    let parent = if restart { None } else { carrier.as_deref() };
    let commit = repository.commit_tree(&written, parent, &format!("add {name}"))?;
    // Before the carrier moves, so a run that dies between the two leaves
    // the old carrier named twice rather than not at all.
    let pushed = repository.rev(PUSHED)?;
    let ahead = carrier
        .as_deref()
        .filter(|old| restart && pushed.as_deref() != Some(*old));
    if let Some(old) = ahead {
        repository.git(["update-ref", &format!("{REPLACED}/{old}"), old])?;
    }
    repository.update_refs(&[
        (CARRIER, &commit, carrier.as_deref()),
        (BUNDLED, &head, bundled.as_deref()),
    ])?;
    Ok(Some(Sealed {
        name: Some(name),
        waits: length.kept_by.filter(|_| !restart).map(|sign| Waiting {
            bundles: count + 1,
            sign,
        }),
        at_longest: length.at_longest.then_some(count),
    }))
}

/// Bundle the branch, or only its commits since the last bundle, seal it
/// to the chain's recipient and store it in the repository, returning its
/// blob, or its pieces' when it is cut into them.
fn stored_bundle(
    repository: &Repository,
    chain_recipient: &str,
    since: Option<&str>,
    limits: Limits,
) -> Result<Vec<String>> {
    let scratch = Scratch::new()?;
    let plain = scratch.join("bundle");
    let sealed = scratch.join("bundle.age");
    let mut span = vec![BRANCH.to_owned()];
    if let Some(bundled) = since {
        span.push(format!("^{bundled}"));
    }
    repository
        .command(["bundle", "create", "--quiet"])
        .arg(&plain)
        .args(&span)
        .output()?;
    repository
        .tools()
        .tool("age")
        .args(["-r", chain_recipient, "-o"])
        .arg(&sealed)
        .arg(&plain)
        .output()?;
    let pieces = in_pieces(&sealed, limits)?;
    repository.store_files(&pieces.iter().map(PathBuf::as_path).collect::<Vec<_>>())
}

/// What a chain's length asks of a run.
#[derive(Default)]
struct Length {
    /// Start again: it is long and Joel is away, or it is at its longest.
    due: bool,
    /// The sign of him that keeps a long chain growing.
    kept_by: Option<Sign>,
    /// It is at its longest, and starts again whoever is at the machine.
    at_longest: bool,
}

/// What a chain of this many bundles asks of a run, which has something
/// new to seal unless it is quiet.
///
/// A chain at its longest doesn't ask who is there, unless nothing is new:
/// then there is only the checkpoint to seal, which still waits for him to
/// be away. A quiet run starts a long chain again only on a machine that
/// keeps a sign of him; one that keeps none waits for something new, as it
/// always did, and is asked nothing.
///
/// He has been away long enough once no sign of him is that recent and
/// the machine was awake to watch (away.rs): a night asleep is not a
/// night away.
fn length_of(
    repository: &Repository,
    remote: &Remote,
    count: usize,
    quiet: bool,
) -> Result<Length> {
    let limits = remote.limits;
    if count < limits.checkpoint_after {
        // Only a long chain is watched for, so what was noted for the
        // last one can't count for the next.
        if remote.presence.known() {
            away::forget(repository)?;
        }
        return Ok(Length::default());
    }
    let at_longest = count >= limits.checkpoint_by && !quiet;
    let kept_by = if at_longest || !remote.presence.known() {
        None
    } else {
        away::kept_by(repository, &remote.presence, limits.away_before_checkpoint)?
    };
    Ok(Length {
        due: kept_by.is_none() && (!quiet || remote.presence.known()),
        kept_by,
        at_longest,
    })
}

/// Open a machine's chain into a repository holding the backup history it
/// carries.
///
/// The chain's key is opened with the identities, or with a plugin that
/// needs no identity file, such as a YubiKey's; then each bundle is
/// decrypted with it and fetched in order, each one building on the last.
/// An interactive plugin may ask for a PIN and a touch at the terminal.
pub fn open_chain(
    tools: &Tools,
    url: &str,
    branch: &str,
    identities: &[PathBuf],
    git_dir: &Path,
    plugins: &Plugins,
) -> Result<Repository> {
    let repository = Repository::new(git_dir, tools);
    repository.ensure()?;
    let fetched = repository
        .command(FETCH)
        .args([url, &format!("+refs/heads/{branch}:{CARRIER}")])
        .output();
    refused_if_failed(fetched, |why| format!("can't fetch {branch}: {why}"))?;
    let entries = repository.blobs(repository.rev(CARRIER)?.as_deref())?;
    let Some(sealed_key) = entries.get(CHAIN_KEY) else {
        return Err(Error::Refused(format!("{branch} has no key of its own")));
    };

    let scratch = Scratch::new()?;
    let sealed = scratch.join("sealed");
    let plain = scratch.join("bundle");
    fs::write(&sealed, repository.read(sealed_key)?)
        .doing(|| format!("writing {}", sealed.display()))?;
    let mut opening = tools.tool("age").arg("-d");
    for identity in identities {
        opening = opening.arg("-i").arg(identity);
    }
    for plugin in plugins.names() {
        opening = opening.arg("-j").arg(plugin);
    }
    if plugins.interactive() {
        opening = opening.showing_errors();
    }
    let key = refused_if_failed(opening.arg(&sealed).output(), |why| {
        format!("can't open {branch}'s key: {why}")
    })?;

    for (name, files) in chain_bundles(&entries) {
        let numbers: Vec<Option<u32>> = files.iter().map(|(number, _)| *number).collect();
        let whole = numbers == [None];
        let counted = (1..=u32::try_from(files.len()).unwrap_or(u32::MAX))
            .map(Some)
            .eq(numbers.iter().copied());
        if !whole && !counted {
            return Err(Error::Refused(format!("{name} is missing a piece")));
        }
        let mut joined =
            fs::File::create(&sealed).doing(|| format!("writing {}", sealed.display()))?;
        for (_, blob) in &files {
            joined
                .write_all(&repository.read(blob)?)
                .doing(|| format!("writing {}", sealed.display()))?;
        }
        drop(joined);
        let opened = tools
            .tool("age")
            .args(["-d", "-i", "-", "-o"])
            .arg(&plain)
            .arg(&sealed)
            .input(key.clone())
            .output()
            .and_then(|_| {
                repository
                    .command(FETCH)
                    .arg(&plain)
                    .arg(format!("+{BRANCH}:{BRANCH}"))
                    .output()
            });
        refused_if_failed(opened, |why| format!("can't open {name}: {why}"))?;
        fs::remove_file(&plain).doing(|| format!("removing {}", plain.display()))?;
    }
    if repository.head()?.is_none() {
        return Err(Error::Refused(format!("{branch} carries no bundles")));
    }
    Ok(repository)
}

/// A tool's failure as a refusal, saying why with its last line.
fn refused_if_failed<T>(result: Result<T>, why: impl FnOnce(String) -> String) -> Result<T> {
    result.map_err(|error| match error {
        Error::Failed(failure) => Error::Refused(why(failure.last_line())),
        other => other,
    })
}

#[cfg(test)]
mod away_tests;
#[cfg(test)]
mod replaced_tests;
#[cfg(test)]
mod tests;
