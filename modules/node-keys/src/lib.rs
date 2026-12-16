//! What sshd lets in on a machine a provider made for mycelium, decided
//! once, on its first boot.
//!
//! The provider puts two keys in the VM's metadata, each made for that VM
//! alone: the link's, for mycelium, and the run's, for worker. Anyone
//! holding the project's account may change a VM's metadata at any time, so
//! a key read at each login could be one put there after the provider made
//! the machine; one read at the first boot, before sshd starts, is the
//! provider's. The machine runs `node-keys` as root then, and sshd reads only
//! the files it writes, root's and open to nobody to write, deciding
//! nothing at login. They're kept on the boot disk, so a reset after the
//! metadata was changed reads nothing again.
//!
//! - mycelium's key runs nothing but `mycelium --realm REALM ssh --steer
//!   STEER --from FROM`, its end of the link, of the realm and from the
//!   machine the metadata names, writing the steers it carries into the
//!   lanes' inboxes, [`STEER`], as the node's own `--steer` does: that end
//!   is a process apart from the node and takes its inboxes from its own
//!   flags, else mycelium's home, where no lane reads (KP0L6A 53e42e0a).
//!   Its program is the one the machine names, the system's own mycelium: a
//!   later run makes a kept line run it where the line names another, as
//!   the first boot's line names that boot's system's ([`following`]); the
//!   key, its options and its end stay as the first boot kept them.
//! - worker's is held to a terminal, with nothing forwarded.
//! - A key is let in only when it is one ed25519 key alone on one line:
//!   sshd reads each line of the file as a key of its own, so a second line
//!   would let in anyone's key with no options at all.
//! - A realm or a machine's name of more than plain words, which sshd would
//!   read as more of its options, lets mycelium in by no key.
//! - Any other account has no file, so no key lets it in.
//! - The metadata is asked again until it says the realm, the machine and
//!   both keys, since the provider always says all four: a read that failed
//!   at boot, kept as saying nothing, would let nobody in for the VM's life.

use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

/// What the VM's metadata said at boot, each attribute as its bytes, or
/// empty where it said nothing.
#[derive(Debug, Default)]
pub struct Said {
    pub link_key: Vec<u8>,
    pub run_key: Vec<u8>,
    pub realm: Vec<u8>,
    pub from: Vec<u8>,
}

/// The two files sshd reads, by account: each its one line, or empty when
/// nothing lets that account in.
#[derive(Debug, PartialEq, Eq)]
pub struct Kept {
    pub mycelium: String,
    pub worker: String,
}

/// What the metadata says, each attribute asked of `ask` by name, asked
/// again with `wait` between, `tries` times at most, until it says all four:
/// an attribute `ask` fails to read counts as one it didn't say. It answers
/// why it gave up when the last try still left one unsaid.
pub fn read(
    mut ask: impl FnMut(&str) -> Result<Vec<u8>, String>,
    tries: u32,
    mut wait: impl FnMut(),
) -> Result<Said, String> {
    let mut failed = None;
    for tried in 1..=tries {
        let mut asked = |name: &str| {
            ask(name).unwrap_or_else(|why| {
                failed = Some(why);
                Vec::new()
            })
        };
        let read = Said {
            link_key: asked("mycelium-link-key"),
            run_key: asked("mycelium-run-key"),
            realm: asked("mycelium-realm"),
            from: asked("mycelium-from"),
        };
        let unsaid = read.link_key.is_empty()
            || read.run_key.is_empty()
            || read.realm.is_empty()
            || read.from.is_empty();
        if !unsaid {
            return Ok(read);
        }
        if tried < tries {
            wait();
        }
    }
    let why = if let Some(why) = failed {
        format!(", the last failure: {why}")
    } else {
        String::new()
    };
    Err(format!(
        "the metadata server didn't say the realm, the machine and both keys in {tries} tries{why}"
    ))
}

/// An attribute as text, less the one new line a file of it ends with, as
/// a provider that sets a public key from its file puts it; anything else
/// it holds stays,
/// so a second line or a carriage return is still there to refuse.
fn text(said: &[u8]) -> Option<&str> {
    let said = std::str::from_utf8(said).ok()?;
    Some(said.strip_suffix('\n').unwrap_or(said))
}

/// Whether `word` is plain: a lower-case letter or digit, then any of those
/// or hyphens, and nothing sshd could read as more of a key's options.
pub fn plain(word: &str) -> bool {
    let mut letters = word.bytes();
    letters
        .next()
        .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
        && letters
            .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == b'-')
}

/// Whether `key` is one ed25519 public key alone: `ssh-ed25519`, a space,
/// its base64, and at most a plain comment, with no new line or carriage
/// return anywhere in it.
pub fn one_key(key: &str) -> bool {
    let Some(rest) = key.strip_prefix("ssh-ed25519 ") else {
        return false;
    };
    let (encoded, comment) = rest.split_once(' ').unwrap_or((rest, ""));
    let body = encoded.trim_end_matches('=');
    let padding = encoded.len() - body.len();
    !body.is_empty()
        && padding <= 3
        && body
            .bytes()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == b'+' || letter == b'/')
        && (comment.is_empty() || plain(comment))
}

/// The sessions' steer inboxes on a made machine. The machine starts its
/// node with this folder as its `--steer`, so its module names the same
/// one.
pub const STEER: &str = "/var/lib/mycelium-steer";

/// Whether `program` can stand in sshd's `command="..."` as it is: a path
/// with no quote, backslash, new line or carriage return.
pub fn quotable(program: &str) -> bool {
    program.starts_with('/') && !program.contains(['"', '\\', '\n', '\r'])
}

/// What sshd lets in, from what the metadata said at boot, with `mycelium`
/// the program mycelium's key runs. mycelium's key may ask for a terminal,
/// for an attach to a held session over the link, and still runs only its
/// end of the link (S99IA2 3c04271d).
pub fn keys(said: &Said, mycelium: &str) -> Kept {
    let link = text(&said.link_key).filter(|key| one_key(key));
    let realm = text(&said.realm).filter(|word| plain(word));
    let from = text(&said.from).filter(|word| plain(word));
    let mycelium = match (link, realm, from) {
        (Some(key), Some(realm), Some(from)) if quotable(mycelium) => {
            format!(
                "restrict,pty,command=\"{mycelium} --realm {realm} ssh --steer {STEER} --from {from}\" {key}\n"
            )
        }
        _ => String::new(),
    };
    let worker = text(&said.run_key)
        .filter(|key| one_key(key))
        .map(|key| format!("restrict,pty {key}\n"))
        .unwrap_or_default();
    Kept { mycelium, worker }
}

/// Writes `kept` into the folder `into`, one file an account, each open to
/// read and to nobody to write, in a folder nobody else may write. It is
/// written beside `into` first and put in place whole, so sshd never reads
/// half of it; a folder already there is left as it is, since what was kept
/// earlier, in this boot or the first, is the provider's. Each file, the
/// folder and the folder holding it are synced to the disk, the files before
/// the folder is put in place, since a reset soon after could otherwise
/// leave the folder there with its files empty, kept as letting nobody in
/// for the VM's life. It answers whether it wrote.
pub fn keep(into: &Path, kept: &Kept) -> io::Result<bool> {
    if fs::symlink_metadata(into).is_ok() {
        return Ok(false);
    }
    let mut taking = into.as_os_str().to_owned();
    taking.push(format!(".taking-{}", std::process::id()));
    let taking = Path::new(&taking);
    if taking.exists() {
        fs::remove_dir_all(taking)?;
    }
    fs::create_dir(taking)?;
    for (account, line) in [("mycelium", &kept.mycelium), ("worker", &kept.worker)] {
        let file = taking.join(account);
        let mut written = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o444)
            .open(&file)?;
        written.write_all(line.as_bytes())?;
        fs::set_permissions(&file, Permissions::from_mode(0o444))?;
        written.sync_all()?;
    }
    fs::set_permissions(taking, Permissions::from_mode(0o755))?;
    File::open(taking)?.sync_all()?;
    fs::rename(taking, into)?;
    // The keys are in place by now, so a failure here says so, rather than
    // that nothing was kept, which the next run would contradict.
    synced_above(into).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("the keys are in place, but the folder above isn't synced: {error}"),
        )
    })?;
    Ok(true)
}

/// Syncs the folder holding `into` to the disk, so that `into` being put
/// there outlasts a reset. A run finding `into` kept earlier syncs it
/// again, since the run that kept it may have failed to, and a reset
/// before it's on the disk would ask the metadata afresh.
pub fn synced_above(into: &Path) -> io::Result<()> {
    let above = into
        .parent()
        .filter(|above| !above.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    File::open(above)?.sync_all()
}

/// `kept`, what a run kept for mycelium, with each line [`keys`] wrote
/// there running `mycelium`. Such a line is mycelium's key held to its end
/// of the link: `restrict,pty,command="PROGRAM --realm REALM ssh --steer
/// STEER --from FROM" KEY`, and only its PROGRAM changes. A line written
/// by the first boot names the program of the system that booted, so after
/// a switch in place home's end would run that old system's mycelium for
/// the machine's life, as one made machine did on 14 December (9R6RA6 and
/// PUR3W9). Every other line, a
/// sibling's or a way's that their own writers keep, stays byte for byte.
/// None where no line changes, or where `mycelium` can't stand quoted.
#[must_use]
pub fn following(kept: &str, mycelium: &str) -> Option<String> {
    if !quotable(mycelium) {
        return None;
    }
    let mut changed = false;
    let followed = kept
        .split_inclusive('\n')
        .map(|line| match program_of(line) {
            Some(program) if program != mycelium => {
                changed = true;
                format!("{HELD}{mycelium}{}", &line[HELD.len() + program.len()..])
            }
            _ => line.to_owned(),
        })
        .collect();
    changed.then_some(followed)
}

/// How each line [`keys`] writes for mycelium opens.
const HELD: &str = "restrict,pty,command=\"";

/// The program `line` holds mycelium's key to, where it is a line as
/// [`keys`] writes one: its opening, a program sshd can quote, then the
/// link's end of a plain realm, [`STEER`] and a plain machine, its quote
/// closed and a key after it.
fn program_of(line: &str) -> Option<&str> {
    let rest = line.strip_prefix(HELD)?;
    let (program, rest) = rest.split_once(' ')?;
    let rest = rest.strip_prefix("--realm ")?;
    let (realm, rest) = rest.split_once(' ')?;
    let rest = rest.strip_prefix("ssh --steer ")?.strip_prefix(STEER)?;
    let (from, key) = rest.strip_prefix(" --from ")?.split_once("\" ")?;
    (quotable(program) && plain(realm) && plain(from) && !key.trim_end().is_empty())
        .then_some(program)
}

/// Makes mycelium's file in the folder `into`, kept earlier, run
/// `mycelium` ([`following`]), under the lock its other writers take
/// (`into`'s `.lock`: whatever lets sibling machines in beside it), written
/// beside it, open to read and to nobody to write, and renamed over it,
/// so sshd never reads half of it. It answers the program the file named
/// before, where it changed one, and none where nothing changed.
pub fn follow(into: &Path, mycelium: &str) -> io::Result<Option<String>> {
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o644)
        .open(into.join(".lock"))?;
    lock.lock()?;
    let file = into.join("mycelium");
    let kept = fs::read_to_string(&file)?;
    let Some(followed) = following(&kept, mycelium) else {
        return Ok(None);
    };
    let before = kept
        .lines()
        .find_map(|line| program_of(line).filter(|program| *program != mycelium))
        .unwrap_or_default()
        .to_owned();
    let taking = into.join(format!(".mycelium.following-{}", std::process::id()));
    let _ = fs::remove_file(&taking);
    let put = put_whole(&taking, &file, &followed);
    if put.is_err() {
        let _ = fs::remove_file(&taking);
    }
    put?;
    File::open(into)?.sync_all()?;
    Ok(Some(before))
}

/// Writes `text` as `taking`, open to read and to nobody to write, synced,
/// and renames it over `file`.
fn put_whole(taking: &Path, file: &Path, text: &str) -> io::Result<()> {
    let mut written = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o444)
        .open(taking)?;
    written.write_all(text.as_bytes())?;
    fs::set_permissions(taking, Permissions::from_mode(0o444))?;
    written.sync_all()?;
    fs::rename(taking, file)
}

#[cfg(test)]
mod tests;
