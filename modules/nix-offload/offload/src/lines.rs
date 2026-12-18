//! `nix-offload lines --config PATH`: copies the lender's builder lines
//! into the files root's Nix reads, passing only lines naming a builder
//! root may trust.
//!
//! A machines line names a host, the key root reaches it with and the host
//! key root believes, so whoever writes the file root reads chooses whose
//! outputs root's build hook takes back, unchecked. The lender runs in a
//! person's account, where every program they run could write it, so this
//! runs as an account of its own and is the only writer of what root
//! reads. The lender goes on choosing which builders to list, its proofs,
//! stand-ins and floors included; this only refuses a line whose URI, key
//! or host key it can't vouch for, or that asks a standing builder for a
//! system or more builds at once than the machine trusts it with.
//!
//! A line passes when its URI, compared whole since an `ssh-ng` query
//! parameter overrides the line's own fields, its key and its host key
//! match a triple trusted here: a standing builder's, from the machine's
//! own settings, or a lent builder's, whose host key this reads from the
//! cloud itself. The lender names the instance behind each lent builder in
//! a file of its own; this checks the name and zone against its settings,
//! asks the cloud whether the instance is still the one its maker made
//! (`src/vet.rs`), every [`ASK_AGAIN`], and asks the instance's guest
//! attributes for its host key, which only the instance can write. Its
//! other fields pass as written, since none of them changes who root
//! trusts, but only in plain characters: Nix reads `;` as the start of
//! another machine and `#` as the end of the line.
//!
//! It also writes [`LENT`], every lent builder root vouches for now, each
//! lender's whether or not root's own files name it, and each one a
//! lender handed over from while its relay keeps its way (`ways.rs`),
//! which the fence's ssh agent reads to sign a login to that builder
//! alone.
//!
//! A switch that changes the builders' startup script would leave every
//! builder running the old one untrusted, what it was finishing with it;
//! so those trusted before it are carried over, for bringing back what
//! they built alone, on the terms `carry.rs` sets.
//!
//! Long because its tests, nearly half of it, stay beside the private
//! pieces they prove: the clock each instance is asked again by, and what
//! is kept of what the cloud last said.

use crate::carry::{self, Carried, Kept, Trusting};
use crate::vet::{self, Pinned};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How often the lender's files are read again. A builder named a few
/// seconds late only builds a few seconds less; this is the same pace the
/// keeper writes at.
const PACE: Duration = Duration::from_secs(2);

/// How often the cloud is asked again whether an instance is still the
/// one root trusted, and for a host key it didn't give or gave one a line
/// doesn't carry: a builder's guest agent publishes its key a few seconds
/// after it boots, and a lender names it only once that's done. So a
/// builder reset onto another startup script may be sent builds for up
/// to this long before its line goes; asking more often costs a gcloud
/// process per lent builder each time.
const ASK_AGAIN: Duration = Duration::from_secs(30);

/// How long what the cloud last vouched for stands while it can't be
/// heard, so a few calls lost to the network don't drop every lent
/// builder. A cloud refusing to answer, or a token that isn't one, stands
/// for nothing: the lender's account writes the token, so either could
/// otherwise buy this long for a change made unseen.
const STANDS: Duration = Duration::from_secs(120);

/// How often the cloud is asked again of a builder only [`LENT`] names,
/// while it vouches for it: one asked every [`ASK_AGAIN`] costs a gcloud
/// or two each time, and on 12 November 8 such builders took half a core.
/// What it last vouched for stands this much longer, and a builder it
/// didn't answer for is asked again at [`ASK_AGAIN`], so a call lost
/// drops nothing; a lender naming a builder anew is asked of at once, and
/// its helper gives back one changed once made within a minute.
const ASK_LENT: Duration = Duration::from_secs(300);

/// The file of every lent builder root vouches for now, one a line as
/// `<lender> <instance> ssh-ed25519 <base64-key>`, the lender named as its
/// ssh host is; empty while none is.
pub const LENT: &str = "lent";

/// How long after first trust the audit log is read once more, for what
/// it hadn't shown yet: a change logged late, or an insert made with a
/// script of its own and set back, whose entries don't say what metadata
/// it was made with. Its entries took seconds to show on 10 November.
const REREAD: Duration = Duration::from_secs(600);

/// How long gcloud has to answer, about thrice its slowest seen, so one
/// hung call never holds every line.
const PATIENCE: Duration = Duration::from_secs(60);

/// A builder root may trust, by the three fields of its line that say
/// who root reaches and believes, and what its line may ask of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trusted {
    pub uri: String,
    pub key: String,
    pub host_key: String,
    /// The systems its line may name, a standing builder's from the
    /// machine's settings, since its owner lent it for those alone; a lent
    /// builder is the lender's own, made for whatever it names.
    pub systems: Option<Vec<String>>,
    /// The most jobs its line may ask of it at once, where the machine
    /// says.
    pub max_jobs: Option<u64>,
}

/// A lent builder: its URI, and the files its lender names its instance
/// and its cloud token in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lent {
    pub uri: String,
    pub instance: PathBuf,
    pub token: PathBuf,
}

/// What a machine says this may pass, from its settings file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Where the lender writes its lines.
    pub from: PathBuf,
    /// Where root's Nix reads them.
    pub into: PathBuf,
    /// The files, by name, in both.
    pub files: Vec<String>,
    /// The one of `files` the agents' door names, which no standing or
    /// beside builder passes into; named by the machine, as the door is,
    /// so the two can't name different files.
    pub for_any_work: String,
    /// The key root reaches every lent builder with.
    pub key: String,
    pub standing: Vec<Trusted>,
    pub lent: Vec<Lent>,
    /// The cloud project lent builders are made in.
    pub project: String,
    /// What a lent builder's name starts with.
    pub prefix: String,
    /// The zones a lent builder may be in.
    pub zones: Vec<String>,
    pub gcloud: String,
    /// The startup script every lent builder runs, whole; with none, a
    /// lent builder is trusted on its host key alone.
    pub startup_script: Option<PathBuf>,
    /// Root's public key, the one a lent builder's hook takes.
    pub hook_key: PathBuf,
    /// What a lent builder's boot image may start with.
    pub images: Vec<String>,
}

/// What `settings` hold a lent builder to, read from the files they name,
/// when they pin a startup script.
fn pinned(settings: &Settings) -> Result<Option<Pinned>, String> {
    let read = |path: &Path| {
        fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
    };
    let Some(script) = &settings.startup_script else {
        return Ok(None);
    };
    Ok(Some(Pinned {
        script: read(script)?,
        hook_key: read(&settings.hook_key)?,
        images: settings.images.clone(),
    }))
}

/// The terms `settings` hold a lent builder to beside its startup script,
/// as one text: a switch changing any revokes what was trusted before it
/// (`carry.rs`), since a builder carried over one is never vetted
/// against them again.
fn terms(settings: &Settings) -> String {
    // A hook key that can't be read is noted as none, which differs from
    // any key read, so a switch from or to one unread carries nothing;
    // and with none read, no builder is vetted (`pinned`).
    let hook_key = fs::read_to_string(&settings.hook_key).unwrap_or_default();
    json!({
        "images": settings.images,
        "zones": settings.zones,
        "prefix": settings.prefix,
        "project": settings.project,
        "hook_key": hook_key.trim(),
    })
    .to_string()
}

/// The settings in `text`, a JSON object, or what's wrong with them.
pub fn settings(text: &str) -> Result<Settings, String> {
    let value: Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let text = |name: &str| {
        value[name]
            .as_str()
            .map(str::to_owned)
            .ok_or(format!("{name} is missing"))
    };
    let texts = |name: &str| -> Result<Vec<String>, String> {
        value[name]
            .as_array()
            .ok_or(format!("{name} is missing"))?
            .iter()
            .map(|item| item.as_str().map(str::to_owned))
            .collect::<Option<_>>()
            .ok_or(format!("{name} holds more than text"))
    };
    let field = |item: &Value, name: &str| {
        item[name]
            .as_str()
            .map(str::to_owned)
            .ok_or(format!("an entry lacks {name}"))
    };
    let standing = value["standing"]
        .as_array()
        .ok_or("standing is missing")?
        .iter()
        .map(|item| {
            let systems = item["systems"]
                .as_array()
                .ok_or("a standing entry lacks systems")?
                .iter()
                .map(|system| system.as_str().map(str::to_owned))
                .collect::<Option<_>>()
                .ok_or("a standing entry's systems hold more than text")?;
            let max_jobs = match &item["maxJobs"] {
                Value::Null => None,
                jobs => Some(
                    jobs.as_u64()
                        .filter(|&jobs| jobs > 0)
                        .ok_or("a standing entry's maxJobs isn't a count")?,
                ),
            };
            Ok(Trusted {
                uri: field(item, "uri")?,
                key: field(item, "key")?,
                host_key: field(item, "hostKey")?,
                systems: Some(systems),
                max_jobs,
            })
        })
        .collect::<Result<_, String>>()?;
    let lent = value["lent"]
        .as_array()
        .ok_or("lent is missing")?
        .iter()
        .map(|item| {
            Ok(Lent {
                uri: field(item, "uri")?,
                instance: PathBuf::from(field(item, "instance")?),
                token: PathBuf::from(field(item, "token")?),
            })
        })
        .collect::<Result<_, String>>()?;
    let files = texts("files")?;
    // Each file is joined onto both folders, so one naming a path rather
    // than a file, as `../x`, would copy from, and point the agents' door
    // at, a folder outside the copier's own; and the door names its list in
    // a builders setting, where a `;` or `#` would start a builder or a
    // comment.
    if let Some(file) = files.iter().find(|file| !plain_name(file)) {
        return Err(format!(
            "files names {file:?}, which isn't a plain file name"
        ));
    }
    let for_any_work = text("forAnyWork")?;
    // A list for any work outside the files would go uncopied while the
    // agents' door names it, so its builders would be whatever was left
    // there last; settings that disagree with themselves copy nothing.
    if !files.contains(&for_any_work) {
        return Err(format!("forAnyWork, {for_any_work}, isn't one of files"));
    }
    Ok(Settings {
        from: PathBuf::from(text("from")?),
        into: PathBuf::from(text("into")?),
        files,
        for_any_work,
        key: text("key")?,
        standing,
        lent,
        project: text("project")?,
        prefix: text("prefix")?,
        zones: texts("zones")?,
        gcloud: text("gcloud")?,
        startup_script: value["startupScript"].as_str().map(PathBuf::from),
        hook_key: PathBuf::from(text("hookKey")?),
        images: texts("images")?,
    })
}

/// Whether `file` names a file in the folder it's joined onto, and no
/// other, and reads as one name in a builders setting: letters, digits
/// and `_-` alone, and not empty. It's none of the copier's own files
/// either: not [`LENT`], and with no `.`, since a file's draft is its name
/// with its extension made `draft`, so `a.b`'s would be `a.draft`'s.
fn plain_name(file: &str) -> bool {
    !file.is_empty()
        && file != LENT
        && file
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
}

/// Whether a field passed as written holds only what Nix reads as one
/// field: letters, digits and `-_.,=:/+`, so no `;`, `#` or `@` can start
/// another machine, end the line or name a file of them.
fn plain(field: &str) -> bool {
    !field.is_empty()
        && field
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.,=:/+".contains(c))
}

impl Trusted {
    /// Whether this names the builder `uri`, reached with `key`, whose host
    /// key is `host_key`.
    fn names(&self, uri: &str, key: &str, host_key: &str) -> bool {
        self.uri == uri && self.key == key && self.host_key == host_key
    }

    /// Whether a line may ask this builder for `systems`, comma-separated,
    /// and `jobs` at once, read as Nix reads them: `-` for the systems is
    /// this machine's own, and for the jobs is one.
    fn allows(&self, systems: &str, jobs: &str) -> bool {
        let own = own_system();
        let systems = if systems == "-" {
            own.as_str()
        } else {
            systems
        };
        let jobs = if jobs == "-" { "1" } else { jobs };
        let systems_held = self.systems.as_ref().is_none_or(|held| {
            systems
                .split(',')
                .all(|system| held.iter().any(|trusted| trusted == system))
        });
        let jobs_held = self
            .max_jobs
            .is_none_or(|most| jobs.parse::<u64>().is_ok_and(|asked| asked <= most));
        systems_held && jobs_held
    }
}

/// This machine's system as Nix names it, which a line's `-` stands for.
fn own_system() -> String {
    let os = match env::consts::OS {
        "macos" => "darwin",
        os => os,
    };
    format!("{}-{os}", env::consts::ARCH)
}

/// The eight fields Nix reads of a machines line, or none when it has
/// another number of them.
fn fields(line: &str) -> Option<[&str; 8]> {
    line.split_whitespace().collect::<Vec<_>>().try_into().ok()
}

/// Whether `line` names a builder `trusted` holds but asks it for a system
/// or more builds at once than it's trusted with, which says the machine's
/// settings and the lender's disagree rather than that the line is forged.
fn asks_more(line: &str, trusted: &[Trusted]) -> bool {
    fields(line).is_some_and(|[uri, systems, key, jobs, .., host_key]| {
        trusted
            .iter()
            .any(|one| one.names(uri, key, host_key) && !one.allows(systems, jobs))
    })
}

/// Whether `line` names one of `builders`, by the fields that say who it
/// is, whatever it asks of it.
fn names_one(line: &str, builders: &[Trusted]) -> bool {
    fields(line).is_some_and(|[uri, _, key, .., host_key]| {
        builders.iter().any(|one| one.names(uri, key, host_key))
    })
}

/// What's said of `file` when lines of it are left out: `untrusted` naming
/// a builder root can't trust, `named` naming a standing or beside builder
/// in the list for any work, and `asking` asking one for more than it's
/// trusted with, which a person mends in different places.
fn left_out(file: &str, untrusted: usize, named: usize, asking: usize) -> Option<String> {
    let untrusted = (untrusted > 0)
        .then(|| format!("{untrusted} of {file}'s lines name a builder root can't trust"));
    let standing = (named > 0).then(|| {
        format!("{named} of {file}'s lines name a standing or beside builder, which it never may")
    });
    let asking = (asking > 0).then(|| {
        format!(
            "{asking} of {file}'s lines ask a standing builder for a system or more builds \
             at once than the machine trusts it with"
        )
    });
    let said: Vec<String> = [untrusted, standing, asking]
        .into_iter()
        .flatten()
        .collect();
    (!said.is_empty()).then(|| format!("{}, so they're left out", said.join(", and ")))
}

/// Whether `line` names a builder `trusted` holds, in Nix's eight fields,
/// asking it only for what it's trusted with, each of the rest plain.
pub fn passes(line: &str, trusted: &[Trusted]) -> bool {
    let Some(
        [
            uri,
            systems,
            key,
            jobs,
            speed,
            features,
            mandatory,
            host_key,
        ],
    ) = fields(line)
    else {
        return false;
    };
    [systems, jobs, speed, features, mandatory]
        .iter()
        .all(|field| plain(field))
        && trusted
            .iter()
            .any(|one| one.names(uri, key, host_key) && one.allows(systems, jobs))
}

/// The lines of `text` that pass, one a line, each ending in a newline.
pub fn passing(text: &str, trusted: &[Trusted]) -> String {
    text.lines()
        .filter(|line| passes(line, trusted))
        .fold(String::new(), |mut kept, line| {
            kept.push_str(line);
            kept.push('\n');
            kept
        })
}

/// A host key as a guest agent publishes it, with its type in front or
/// without, as a machines line carries it: base64 of `ssh-ed25519 KEY`.
pub fn carried(published: &str) -> Option<String> {
    let key = published.trim();
    let key = key.strip_prefix("ssh-ed25519 ").unwrap_or(key).trim();
    let plain = !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "+/=".contains(c));
    plain.then(|| base64(format!("ssh-ed25519 {key}").as_bytes()))
}

/// `bytes` in standard base64, padded, as `base64 -w0` writes it.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let joined = chunk.iter().enumerate().fold(0u32, |all, (at, byte)| {
            all | u32::from(*byte) << (16 - 8 * at)
        });
        for at in 0..4 {
            if at <= chunk.len() {
                let index = (joined >> (18 - 6 * at)) & 0x3f;
                out.push(char::from(ALPHABET[index as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The instance a lender names in `text`, `<name> <zone>`, when its name
/// starts with `prefix` and its zone is one of `zones`; why not otherwise.
pub fn instance(text: &str, prefix: &str, zones: &[String]) -> Result<(String, String), String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let [name, zone] = words[..] else {
        return Err("names no `<name> <zone>`".to_owned());
    };
    let named = name.len() > prefix.len()
        && name.starts_with(prefix)
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !named {
        return Err(format!("names {name}, which isn't one of {prefix}'s"));
    }
    if !zones.iter().any(|one| one == zone) {
        return Err(format!("names the zone {zone}, where no builder is made"));
    }
    Ok((name.to_owned(), zone.to_owned()))
}

/// What the cloud last said of an instance, and when it was asked.
#[derive(Default)]
struct Asked {
    /// Its host key, while root trusts it.
    host_key: Option<String>,
    at: Option<Instant>,
    /// When it had last started when root first trusted it, kept once
    /// it's refused too, so a reset is never trusted.
    started: Option<String>,
    /// Its fingerprints when root first trusted it, which any change to it
    /// moves, even one undone before the next look.
    marks: Option<String>,
    /// The lender's instance file and the host keys its lines carried when
    /// this was asked, so an answer for others is asked again at once.
    named: String,
    wanted: Vec<String>,
    /// The lender's instance file it was asked for, so a way in another
    /// lender's folder never names it.
    lender: PathBuf,
    /// When the cloud last vouched for it.
    vouched: Option<Instant>,
    /// When root first trusted it, and whether its audit log has been read
    /// again since, [`REREAD`] on.
    trusted_at: Option<Instant>,
    reread: bool,
    /// Whether it was refused once root had trusted it, which is for good:
    /// what it ran while changed may still be there once it's set back.
    spoiled: bool,
    /// Whether only [`LENT`] names it, no file root's Nix reads, so it's
    /// asked of every [`ASK_LENT`].
    lent_only: bool,
    /// The startup script it was trusted on.
    on: Script,
}

/// Which startup script a builder was trusted on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Script {
    /// The one the machine pins now.
    #[default]
    Pinned,
    /// The one before the last switch, so it's vetted against that one,
    /// named only for its way and never lent anew (`carry.rs`).
    Before,
}

impl Asked {
    /// How long since this was asked before it's asked again, `lent_only`
    /// saying whether only [`LENT`] names it now: such a builder, last
    /// vouched for when last asked, waits [`ASK_LENT`]; any other
    /// [`ASK_AGAIN`].
    fn every(&self, lent_only: bool) -> Duration {
        if lent_only && self.vouched.is_some() && self.vouched == self.at {
            ASK_LENT
        } else {
            ASK_AGAIN
        }
    }
}

/// Why the cloud didn't vouch for an instance.
enum Unvouched {
    /// It wasn't heard in time, or the network to it failed: what it said
    /// last stands a while, since nothing running as Joel can bring that
    /// about.
    Silent,
    /// It wasn't asked, its token being no token, or it refused to answer:
    /// nothing stands, though the instance isn't known to be changed, and
    /// its pinned fingerprints show anything done to it meanwhile once the
    /// cloud answers again.
    Unanswered(String),
    /// It answered, and the instance isn't as made.
    Refused(String),
}

impl From<String> for Unvouched {
    fn from(why: String) -> Self {
        Self::Refused(why)
    }
}

/// The most a cloud token may hold.
const TOKEN_BYTES: u64 = 4096;

/// The most of a lender's instance file read: a builder's name and zone,
/// with room to spare.
const INSTANCE_BYTES: u64 = 1024;

/// The most of a lender's list of builders read: thousands of lines, far
/// past any lender's handful.
const LIST_BYTES: u64 = 1 << 20;

/// What the lender's account wrote in its instance file at `path`, as
/// [`lenders_text`] reads it.
fn lenders_word(path: &Path) -> String {
    // One refused names no builder, as one not there does: the builder it
    // would name is then given back, and nothing is lent through it.
    lenders_text(path, INSTANCE_BYTES).unwrap_or_default()
}

/// What the lender's account wrote at `path`, read without waiting, without
/// following a link and only as far as `at_most`, cut back to its last
/// whole line when it runs past; empty when nothing is there. A pipe there
/// would hold lines up for good, and with it every builder the cloud
/// stopped vouching for, and a link would have the copier read a file the
/// lender's account can't: it runs as its own account with no
/// capabilities, so that's what that account can read, such as its state.
/// One that's a link, isn't a plain file or isn't text is refused, saying
/// which.
fn lenders_text(path: &Path, at_most: u64) -> Result<String, String> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    let refused = |why: &str| Err(format!("{} {why}", path.display()));
    let file = match fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_CLOEXEC)
        .open(path)
    {
        Ok(file) => file,
        // None there is a lender naming nothing in it, as when it has no
        // builder up.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(String::new()),
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => return refused("is a link"),
        Err(error) => return refused(&format!("couldn't be opened: {error}")),
    };
    if !file.metadata().is_ok_and(|held| held.is_file()) {
        return refused("isn't a plain file");
    }
    let mut said = Vec::new();
    if let Err(error) = file.take(at_most + 1).read_to_end(&mut said) {
        return refused(&format!("couldn't be read: {error}"));
    }
    // Past the most read, what's kept ends at a whole line, so neither half
    // a line nor half a character is read as the lender's.
    if said.len() as u64 > at_most {
        said.truncate(usize::try_from(at_most).unwrap_or(usize::MAX));
        let whole = said
            .iter()
            .rposition(|byte| *byte == b'\n')
            .map_or(0, |at| at + 1);
        said.truncate(whole);
    }
    String::from_utf8(said).or_else(|_| refused("isn't text"))
}

/// What gcloud says when the network to the cloud failed, as its HTTP
/// library words it. Each holds a space or a capital, which no instance's
/// name, the one thing of Joel's a refusal can quote, may hold.
const UNREACHED: [&str; 10] = [
    "(ConnectionError)",
    "(SSLError)",
    "(Timeout)",
    "Max retries exceeded",
    "Connection reset by peer",
    "Connection refused",
    "Read timed out",
    "Temporary failure in name resolution",
    "Network is unreachable",
    "Failed to establish a new connection",
];

/// What a failed gcloud's `complaint` on standard error makes of it: a
/// failed network is silence, and anything else, a refused token, a
/// missing permission or instance, is the cloud not answering.
fn failed(complaint: &str) -> Unvouched {
    if UNREACHED.iter().any(|said| complaint.contains(said)) {
        return Unvouched::Silent;
    }
    let said = complaint
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .unwrap_or("nothing");
    Unvouched::Unanswered(format!("gcloud failed, saying {said}"))
}

/// The host keys asked of the cloud, by instance, and what was last said
/// of each thing that can be refused.
pub struct HostKeys {
    asked: HashMap<(String, String), Asked>,
    config: PathBuf,
    said: HashMap<String, String>,
    /// Whether the project's metadata holds, and when that was asked.
    project: Option<(Instant, Result<(), String>)>,
    /// The folder what's trusted is noted in, so a switch can carry it
    /// over, and what was noted last.
    state: Option<PathBuf>,
    noted: Option<Vec<Kept>>,
    /// What the last switch carried over.
    carried: Option<Carried>,
}

impl HostKeys {
    /// None asked yet, with gcloud keeping its state in `config`.
    pub fn new(config: PathBuf) -> Self {
        Self {
            asked: HashMap::new(),
            config,
            said: HashMap::new(),
            project: None,
            state: None,
            noted: None,
            carried: None,
        }
    }

    /// These, noting what's trusted in `state` as they go.
    pub fn noting(self, state: PathBuf) -> Self {
        Self {
            state: Some(state),
            ..self
        }
    }

    /// Takes up, at `now`, what the last switch carried over, as the state
    /// folder noted it (`carry.rs`): each builder trusted then is kept as it
    /// was first trusted, so the cloud is asked of it as it was before.
    pub fn after_start(&mut self, settings: &Settings, now: u64) {
        let (Some(state), Some(script)) = (&self.state, &settings.startup_script) else {
            return;
        };
        // A script that can't be read trusts no builder, so carries none.
        let Ok(text) = fs::read_to_string(script) else {
            return;
        };
        let terms = terms(settings);
        let (carried, said) = carry::at_start(state, (script, &text, &terms), now);
        if let Some(said) = said {
            eprintln!("nix-offload: {said}");
        }
        let Some(carried) = carried else {
            return;
        };
        let started = Instant::now();
        for kept in &carried.from.builders {
            // One whose audit log is still to be read again is due for it
            // at once, since when it was first trusted isn't known here.
            let trusted_at = if kept.reread {
                started
            } else {
                started.checked_sub(REREAD).unwrap_or(started)
            };
            let asked = Asked {
                started: Some(kept.started.clone()),
                marks: Some(kept.marks.clone()),
                named: kept.named.clone(),
                wanted: kept.wanted.clone(),
                lender: kept.lender.clone(),
                trusted_at: Some(trusted_at),
                reread: kept.reread,
                lent_only: true,
                on: Script::Before,
                ..Asked::default()
            };
            self.asked
                .insert((kept.name.clone(), kept.zone.clone()), asked);
        }
        self.carried = Some(carried);
    }

    /// Notes the script `settings` pin and the builders trusted on it now,
    /// when they differ from what was noted last; none carried over is
    /// noted, so a second switch never carries the first's.
    fn note(&mut self, settings: &Settings) {
        let Some(state) = self.state.clone() else {
            return;
        };
        let Some(script) = &settings.startup_script else {
            // Round -000028's E: a run pinning no script trusts on none, so
            // the note of the last is forgotten, or a later switch back to
            // it would carry builders from two switches before.
            carry::forget(&state);
            self.noted = None;
            return;
        };
        self.keep_carried(&state);
        let mut kept: Vec<Kept> = self
            .asked
            .iter()
            .filter(|(_, asked)| {
                asked.host_key.is_some()
                    && asked.trusted_at.is_some()
                    && !asked.spoiled
                    && asked.on == Script::Pinned
            })
            .filter_map(|((name, zone), asked)| {
                Some(Kept {
                    name: name.clone(),
                    zone: zone.clone(),
                    lender: asked.lender.clone(),
                    named: asked.named.clone(),
                    wanted: asked.wanted.clone(),
                    started: asked.started.clone()?,
                    marks: asked.marks.clone()?,
                    reread: asked.reread,
                })
            })
            .collect();
        kept.sort_by(|one, other| one.name.cmp(&other.name));
        if self.noted.as_ref() == Some(&kept) {
            return;
        }
        let text = match fs::read_to_string(script) {
            Ok(text) => text,
            Err(error) => {
                // Unnoted, a switch carries none of them: it fails closed,
                // the note before forgotten so it doesn't carry instead,
                // and what was noted last with it (round -000028's A), so
                // the same set trusted again is noted anew.
                carry::forget(&state);
                self.noted = None;
                self.say(
                    "noting",
                    Some(format!(
                        "couldn't read {}, so no builder's trust is noted to carry over a \
                         switch: {error}",
                        script.display()
                    )),
                );
                return;
            }
        };
        let trusting = Trusting {
            script: script.clone(),
            text,
            terms: terms(settings),
            builders: kept.clone(),
        };
        match carry::note(&state, &trusting) {
            Ok(()) => {
                self.noted = Some(kept);
                // Round -000003's C: cleared once noted, so the same
                // read failing again is said again.
                self.say("noting", None);
            }
            Err(error) => {
                carry::forget(&state);
                self.noted = None;
                eprintln!(
                    "nix-offload: couldn't note what root trusts, so a switch carries none of \
                     it: {error}"
                );
            }
        }
    }

    /// Drops from what the last switch carried each builder since refused
    /// for good, noting it in `state`, so a start again on the same script
    /// doesn't bring it back unspoiled.
    fn keep_carried(&mut self, state: &Path) {
        let Some(carried) = &mut self.carried else {
            return;
        };
        let asked = &self.asked;
        let before = carried.from.builders.len();
        carried.from.builders.retain(|kept| {
            asked
                .get(&(kept.name.clone(), kept.zone.clone()))
                .is_none_or(|asked| !asked.spoiled)
        });
        if carried.from.builders.len() == before {
            return;
        }
        if let Err(error) = carry::keep(state, carried) {
            // Unnoted, a start again could bring a refused one back, so
            // none is carried from here on: it fails closed.
            let _ = fs::remove_file(state.join(carry::CARRIED));
            self.carried = None;
            eprintln!(
                "nix-offload: couldn't note which builders are still carried over the switch, \
                 so none is: {error}"
            );
        }
    }

    /// Whether the builder `key` names, by its name and zone, was trusted
    /// on the script before the last switch.
    fn trusted_before(&self, key: &(String, String)) -> bool {
        self.asked
            .get(key)
            .is_some_and(|asked| asked.on == Script::Before)
    }

    /// What `settings` hold a builder to, against the script it was
    /// trusted on `on`.
    fn pinned_for(&self, settings: &Settings, on: Script) -> Result<Option<Pinned>, String> {
        let pinned = pinned(settings)?;
        Ok(match (&self.carried, on) {
            (Some(before), Script::Before) => pinned.map(|pinned| Pinned {
                script: before.from.text.clone(),
                ..pinned
            }),
            _ => pinned,
        })
    }

    /// Says `what` of `about` when it isn't what was last said of it, so a
    /// refusal read every two seconds is journalled once; none says nothing
    /// and clears it.
    fn say(&mut self, about: &str, what: Option<String>) {
        match what {
            Some(what) if self.said.get(about) != Some(&what) => {
                eprintln!("nix-offload: {what}");
                self.said.insert(about.to_owned(), what);
            }
            Some(_) => {}
            None => {
                self.said.remove(about);
            }
        }
    }

    /// The host key of `lent`'s instance as its line carries it, while the
    /// cloud vouches for the instance, asking again every [`ASK_AGAIN`], or
    /// at once when the lender names it or its host key anew: after each
    /// switch on 10 November, an answer kept for the key before dropped
    /// the line for up to 30 s. `named` is what the lender's instance file
    /// held this pass ([`lenders_word`]).
    fn of(
        &mut self,
        lent: &Lent,
        settings: &Settings,
        named: String,
        (wanted, lent_only): (&[String], bool),
    ) -> Option<(String, String)> {
        let about = lent.instance.display().to_string();
        // None named is a lender with nothing lent, which says nothing.
        if named.trim().is_empty() {
            self.say(&about, None);
            return None;
        }
        let (name, zone) = match instance(&named, &settings.prefix, &settings.zones) {
            Ok(instance) => instance,
            Err(why) => {
                self.say(&about, Some(format!("{about} {why}")));
                return None;
            }
        };
        // One trusted before the switch is sent nothing new, so nothing
        // builds on the old script but what was started on it.
        let key = (name.clone(), zone.clone());
        if self.trusted_before(&key) {
            let why = format!(
                "{about} names {name}, which root trusted on the startup script before the \
                 switch, so it's lent nothing new and only brings back what it built"
            );
            self.say(&about, Some(why));
            return None;
        }
        self.say(&about, None);
        self.asked_of(lent, settings, (name, zone), named, (wanted, lent_only))
    }

    /// The host key of instance `name` in `zone`, lent by `lent`, while
    /// the cloud vouches for it, as [`HostKeys::of`] says: `named` is what
    /// the lender's instance file held of it, and `wanted` the host keys
    /// its lines carried, asked again at once when either is new.
    fn asked_of(
        &mut self,
        lent: &Lent,
        settings: &Settings,
        (name, zone): (String, String),
        named: String,
        (wanted, lent_only): (&[String], bool),
    ) -> Option<(String, String)> {
        let key = (name.clone(), zone.clone());
        let due = self.asked.get(&key).is_none_or(|asked| {
            let anew = asked.named != named || asked.wanted != wanted;
            let every = asked.every(lent_only);
            asked.at.is_none_or(|at| anew || at.elapsed() >= every)
        });
        if due {
            let mut before = self.asked.remove(&key).unwrap_or_default();
            before.lent_only = lent_only;
            let mut asked = self.vet(settings, &name, &zone, &lent.token, wanted, before);
            (asked.named, asked.wanted, asked.lent_only) = (named, wanted.to_vec(), lent_only);
            asked.lender.clone_from(&lent.instance);
            self.asked.insert(key.clone(), asked);
        }
        self.asked
            .get(&key)
            .and_then(|asked| asked.host_key.clone())
            .map(|host_key| (name, host_key))
    }

    /// Each builder `lent`'s lender handed over from whose relay still
    /// keeps its own way (`ways.rs`), with its host key, while the cloud
    /// vouches for it: a copy back of what it built goes through that way,
    /// and a fenced run's login there is signed only for a builder [`LENT`]
    /// names. Only one root trusted, and never refused since, while this
    /// same lender named it is asked of, again as [`ASK_LENT`] has it,
    /// since a way names no zone and the lender's account writes it; one
    /// lines didn't hear of before it last started, or that another lender
    /// named, stays unnamed, and its copy back fails as before. A machine
    /// that pins no startup script never notes when root trusted a builder,
    /// so it keeps none handed over, and those copies back fail as before.
    /// `named` is what the lender's instance file held this pass, the same
    /// read [`HostKeys::of`] is given, so a hand-over between two reads
    /// can't leave the builder handed over from out of both.
    fn handed_over(
        &mut self,
        lent: &Lent,
        settings: &Settings,
        (named, carried_only): (&str, bool),
    ) -> Vec<(String, String)> {
        let Some(folder) = lent.instance.parent() else {
            return Vec::new();
        };
        let carry_stands = self.carried.as_ref().is_some_and(Carried::stands);
        // A lender whose instance file can't be read names no builder now,
        // so each it named before has been handed over from, and is kept
        // only while its way stands and the cloud still vouches for it.
        let now = named.split_whitespace().next().unwrap_or_default();
        let mut handed = Vec::new();
        for builder in crate::ways::standing_builders(folder) {
            // One carried over a switch is named here even while its
            // lender names it still, as a lender adopting the builder its
            // last run left does, since it's lent nothing new
            // ([`HostKeys::of`]); and only while the carry stands, from
            // its last second on rather than at its next ask.
            let then = self
                .asked
                .iter()
                .find(|((name, _), asked)| {
                    let carried = asked.on == Script::Before;
                    *name == builder
                        && (builder != now || carried)
                        && (carry_stands || !carried)
                        && (!carried_only || carried)
                        && asked.lender == lent.instance
                        && asked.trusted_at.is_some()
                        && !asked.spoiled
                })
                .map(|(key, asked)| (key.clone(), asked.named.clone(), asked.wanted.clone()));
            let Some((key, named, wanted)) = then else {
                continue;
            };
            let carried = self.trusted_before(&key);
            let kept = self.asked_of(lent, settings, key, named, (&wanted, true));
            if carried {
                // Each builder vouched for over a switch is said, with the
                // script it was trusted on; what it brings back, the run
                // that brings it says (`there.rs`).
                let from = self
                    .carried
                    .as_ref()
                    .map(|carried| carried.from.script.clone());
                let vouched = kept.as_ref().zip(from).map(|(_, from)| {
                    format!(
                        "root vouches for {builder}, trusted on {} before the switch, for \
                         bringing back what it built through its own way alone",
                        from.display()
                    )
                });
                self.say(&format!("carried {builder}"), vouched);
            }
            handed.extend(kept);
        }
        handed
    }

    /// What the cloud says of instance `name` in `zone` now, `before` being
    /// what it said last: its host key, kept while one `wanted` holds, once
    /// the instance is vetted, and none once it isn't. A machine that pins
    /// no startup script has its instances vetted by host key alone.
    fn vet(
        &mut self,
        settings: &Settings,
        name: &str,
        zone: &str,
        token: &Path,
        wanted: &[String],
        before: Asked,
    ) -> Asked {
        let now = Instant::now();
        let lapsed =
            before.on == Script::Before && !self.carried.as_ref().is_some_and(Carried::stands);
        if lapsed && !before.spoiled {
            let hours = carry::CARRIED_FOR.as_secs() / 3600;
            let why = format!("{name} in {zone} was trusted before a switch {hours} h ago");
            self.say(name, Some(format!("{why}, so root trusts it no more")));
        }
        if before.spoiled || lapsed {
            return Asked {
                host_key: None,
                at: Some(now),
                spoiled: true,
                ..before
            };
        }
        let (trusted_at, reread) = (before.trusted_at, before.reread);
        let again = !reread && trusted_at.is_some_and(|at| at.elapsed() >= REREAD);
        let verdict = self
            .copied(token)
            .map_err(Unvouched::Unanswered)
            .and_then(|token| {
                let verdict = match self.pinned_for(settings, before.on) {
                    Ok(None) => Ok(None),
                    Ok(Some(pinned)) => {
                        let first = (before.started.as_deref().zip(before.marks.as_deref()))
                            .map(|(started, marks)| (started, marks, again));
                        self.vouched(settings, name, zone, &token, &pinned, first)
                            .map(Some)
                    }
                    Err(why) => Err(Unvouched::Refused(why)),
                };
                verdict.map(|vouched| (token, vouched))
            });
        let (token, (started, marks)) = match verdict {
            Ok((token, vouched)) => (token, vouched.unzip()),
            Err(Unvouched::Silent) => {
                self.say(
                    name,
                    Some(format!("the cloud didn't describe {name} in {zone}")),
                );
                let window = if before.lent_only {
                    STANDS + ASK_LENT
                } else {
                    STANDS
                };
                let stands = before.vouched.is_some_and(|at| at.elapsed() < window);
                return Asked {
                    host_key: before.host_key.filter(|_| stands),
                    at: Some(now),
                    ..before
                };
            }
            Err(Unvouched::Unanswered(why)) => {
                self.say(
                    name,
                    Some(format!(
                        "{name} in {zone} lends nothing until the cloud answers for it: {why}"
                    )),
                );
                return Asked {
                    host_key: None,
                    at: Some(now),
                    ..before
                };
            }
            Err(Unvouched::Refused(why)) => {
                self.say(
                    name,
                    Some(format!("{name} in {zone} {why}, so root trusts it no more")),
                );
                return Asked {
                    host_key: None,
                    at: Some(now),
                    spoiled: before.started.is_some(),
                    ..before
                };
            }
        };
        let host_key = match before.host_key {
            Some(host_key) if wanted.contains(&host_key) => Some(host_key),
            _ => self.host_key(settings, name, zone, &token),
        };
        let none = format!("the cloud gave no host key for {name} in {zone}");
        self.say(name, host_key.is_none().then_some(none));
        Asked {
            host_key,
            at: Some(now),
            vouched: started.is_some().then_some(now),
            trusted_at: started.is_some().then(|| trusted_at.unwrap_or(now)),
            reread: reread || again,
            started,
            marks,
            spoiled: false,
            on: before.on,
            ..Asked::default()
        }
    }

    /// When instance `name` in `zone` last started, and its fingerprints,
    /// while the cloud says it's as `pinned` holds it, in a project whose
    /// metadata holds, and that neither moved since `first`, when root
    /// first trusted it; why not otherwise. At first trust, its boot disk's
    /// image is asked, it must have started once, soon after its making,
    /// and the audit log must hold its making alone, as it must still when
    /// `first` says it's read again.
    fn vouched(
        &mut self,
        settings: &Settings,
        name: &str,
        zone: &str,
        token: &Path,
        pinned: &Pinned,
        first: Option<(&str, &str, bool)>,
    ) -> Result<(String, String), Unvouched> {
        let described = self.describe(settings, "instances", name, zone, token)?;
        let started = vet::vetted(&described, pinned)?;
        let marks = vet::marks(&described).ok_or("says nothing of its fingerprints".to_owned())?;
        self.project_holds(settings, token)?;
        match first {
            Some((first, _, _)) if first != started => Err(Unvouched::Refused(format!(
                "started again at {started}, after root first trusted it at {first}"
            ))),
            Some((_, was, _)) if was != marks => Err(Unvouched::Refused(format!(
                "was changed since root first trusted it, its fingerprints moving from {was} \
                 to {marks}"
            ))),
            Some((_, _, again)) => {
                if again {
                    let disk = vet::boot_disk(&described).ok_or("names no boot disk".to_owned())?;
                    let history = self.history(settings, name, zone, &disk, token)?;
                    vet::made_alone(&history)
                        .map_err(|why| format!("{why}, as its audit log said once read again"))?;
                }
                Ok((started, marks))
            }
            None => {
                vet::started_once(&described)?;
                let disk = vet::boot_disk(&described).ok_or("names no boot disk".to_owned())?;
                let described = self.describe(settings, "disks", &disk, zone, token)?;
                vet::imaged(&described, pinned)?;
                vet::made_alone(&self.history(settings, name, zone, &disk, token)?)?;
                Ok((started, marks))
            }
        }
    }

    /// Whether the project's metadata holds, as [`vet::project_holds`]
    /// says, asked again every [`ASK_AGAIN`] while the cloud answers.
    fn project_holds(&mut self, settings: &Settings, token: &Path) -> Result<(), Unvouched> {
        if let Some((at, holds)) = &self.project
            && at.elapsed() < ASK_AGAIN
        {
            return holds.clone().map_err(Unvouched::Refused);
        }
        let words = ["compute", "project-info", "describe", "--format=json"];
        let said = self.gcloud(settings, &words, token)?;
        let described: Value = serde_json::from_str(&said)
            .map_err(|_| Unvouched::Unanswered("its project's answer wasn't JSON".to_owned()))?;
        let holds = vet::project_holds(&described);
        self.project = Some((Instant::now(), holds.clone()));
        holds.map_err(Unvouched::Refused)
    }

    /// A copy of the token in `token`, which the lender's account writes,
    /// kept where only this service reads, once it's a file holding one
    /// token. A pipe there would make gcloud wait and garbage would make it
    /// fail, and either could keep a line standing while the cloud said
    /// nothing; a copy can't change while gcloud reads it.
    fn copied(&self, token: &Path) -> Result<PathBuf, String> {
        use std::io::{Read, Write};
        use std::os::unix::fs::OpenOptionsExt;
        let whose = token.display();
        let unread = |_: std::io::Error| format!("its token at {whose} can't be read");
        // Opened without waiting, so a pipe is seen for what it is.
        let file = fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY)
            .open(token)
            .map_err(unread)?;
        let held = file.metadata().map_err(unread)?;
        if !held.is_file() || held.len() > TOKEN_BYTES {
            return Err(format!("its token at {whose} isn't a file of one token"));
        }
        let mut said = String::new();
        file.take(TOKEN_BYTES)
            .read_to_string(&mut said)
            .map_err(unread)?;
        let said = said.trim();
        let fits = |byte: u8| byte.is_ascii_alphanumeric() || b"._~+/=-".contains(&byte);
        if said.is_empty() || !said.bytes().all(fits) {
            return Err(format!("its token at {whose} isn't one"));
        }
        let unwritten = |_: std::io::Error| "its token couldn't be copied".to_owned();
        let copies = self.config.join("tokens");
        fs::create_dir_all(&copies).map_err(unwritten)?;
        let copy = copies.join(whose.to_string().replace('/', "_"));
        fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&copy)
            .and_then(|mut written| written.write_all(said.as_bytes()))
            .map_err(unwritten)?;
        Ok(copy)
    }

    /// What the audit log says was done to instance `name` in `zone` and
    /// its boot disk `disk`, as JSON, newest first: the last day's, since
    /// no builder lives longer.
    fn history(
        &self,
        settings: &Settings,
        name: &str,
        zone: &str,
        disk: &str,
        token: &Path,
    ) -> Result<Value, Unvouched> {
        let project = &settings.project;
        let resource = |kind: &str, name: &str| {
            format!("protoPayload.resourceName=\"projects/{project}/zones/{zone}/{kind}/{name}\"")
        };
        let filter = format!(
            "logName=\"projects/{project}/logs/cloudaudit.googleapis.com%2Factivity\" \
             AND ({} OR {})",
            resource("instances", name),
            resource("disks", disk)
        );
        let words = [
            "logging",
            "read",
            &filter,
            "--freshness=1d",
            "--format=json",
        ];
        serde_json::from_str(&self.gcloud(settings, &words, token)?)
            .map_err(|_| Unvouched::Unanswered("its audit log's answer wasn't JSON".to_owned()))
    }

    /// What the cloud says of the instance or disk (`kind`) `name` in
    /// `zone`, as JSON.
    fn describe(
        &self,
        settings: &Settings,
        kind: &str,
        name: &str,
        zone: &str,
        token: &Path,
    ) -> Result<Value, Unvouched> {
        let said = self.gcloud(
            settings,
            &[
                "compute",
                kind,
                "describe",
                name,
                &format!("--zone={zone}"),
                "--format=json",
            ],
            token,
        )?;
        serde_json::from_str(&said)
            .map_err(|_| Unvouched::Unanswered(format!("its {kind} answer wasn't JSON")))
    }

    /// Asks the cloud for `name`'s host key, with the token in `token`.
    fn host_key(
        &self,
        settings: &Settings,
        name: &str,
        zone: &str,
        token: &Path,
    ) -> Option<String> {
        let said = self
            .gcloud(
                settings,
                &[
                    "compute",
                    "instances",
                    "get-guest-attributes",
                    name,
                    &format!("--zone={zone}"),
                    "--query-path=hostkeys/ssh-ed25519",
                    "--format=value(value)",
                ],
                token,
            )
            .ok()?;
        carried(&said)
    }

    /// What gcloud says to `words` in the settings' project, with the token
    /// in `token`, when it succeeds in time; otherwise whether it was
    /// silent or refused, as [`failed`] tells.
    fn gcloud(
        &self,
        settings: &Settings,
        words: &[&str],
        token: &Path,
    ) -> Result<String, Unvouched> {
        let unrun = || Unvouched::Unanswered("gcloud couldn't be run".to_owned());
        let mut asking = Command::new(&settings.gcloud)
            .args(words)
            .arg(format!("--project={}", settings.project))
            .arg(format!("--access-token-file={}", token.display()))
            .args(["--quiet", "--verbosity=error"])
            .env("CLOUDSDK_CONFIG", &self.config)
            .env("CLOUDSDK_CORE_DISABLE_PROMPTS", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| unrun())?;
        // Read as it comes, since an instance described with its startup
        // script runs to tens of kilobytes, near what a pipe holds unread.
        let read = |mut from: Box<dyn std::io::Read + Send>| {
            std::thread::spawn(move || {
                let mut said = String::new();
                std::io::Read::read_to_string(&mut from, &mut said).map(|_| said)
            })
        };
        let out = read(Box::new(asking.stdout.take().ok_or_else(unrun)?));
        let complaint = read(Box::new(asking.stderr.take().ok_or_else(unrun)?));
        let status = crate::there::finished_within(&mut asking, PATIENCE);
        let said = out.join().ok().and_then(Result::ok);
        let complaint = complaint
            .join()
            .ok()
            .and_then(Result::ok)
            .unwrap_or_default();
        if !complaint.is_empty() {
            eprint!("{complaint}");
        }
        match (status, said) {
            (None, _) => Err(Unvouched::Silent),
            (Some(status), Some(said)) if status.success() => Ok(said),
            _ => Err(failed(&complaint)),
        }
    }
}

/// Every triple trusted now: the standing builders', and each lent one's
/// whose instance the cloud vouches for; and what [`LENT`] holds. `wanted`
/// is what root's files carry, and `own` what each lender's own do.
fn trusted(
    settings: &Settings,
    keys: &mut HostKeys,
    wanted: &HashMap<String, Vec<String>>,
    own: &HashMap<String, Vec<String>>,
) -> (Vec<Trusted>, String) {
    let mut trusted = settings.standing.clone();
    let mut lent_text = String::new();
    for lent in &settings.lent {
        // A builder no line names could pass nothing, so it's never asked
        // of; one only its lender's own files name is asked of less often
        // ([`ASK_LENT`]). A line naming it later changes what's wanted, so
        // it's asked of at once then.
        let root_wants = wanted.get(&lent.uri);
        let mut keys_wanted = root_wants.cloned().unwrap_or_default();
        keys_wanted.extend(own.get(&lent.uri).into_iter().flatten().cloned());
        // Read once a pass, without waiting or following a link, for both
        // what's handed over and what's lent now: a pipe planted there
        // would hold a plain read, and every line with it, for good.
        let named = lenders_word(&lent.instance);
        // One carried over a switch is named for bringing back what it
        // built even when no line names its lender, as once the lender
        // has nothing more to lend.
        let unwanted = keys_wanted.is_empty();
        for (instance, host_key) in keys.handed_over(lent, settings, (&named, unwanted)) {
            lent_text.extend(lent_line(&lent.uri, &instance, &host_key));
        }
        if unwanted {
            continue;
        }
        let Some((instance, host_key)) =
            keys.of(lent, settings, named, (&keys_wanted, root_wants.is_none()))
        else {
            continue;
        };
        if let Some(line) = lent_line(&lent.uri, &instance, &host_key) {
            lent_text.push_str(&line);
        }
        trusted.push(Trusted {
            uri: lent.uri.clone(),
            key: settings.key.clone(),
            host_key,
            systems: None,
            max_jobs: None,
        });
    }
    (trusted, lent_text)
}

/// The line [`LENT`] holds for `instance`, lent through `uri` with
/// `host_key` as a machines line carries it, when that key is an ed25519
/// key, the only kind the fence's agent signs a login for.
fn lent_line(uri: &str, instance: &str, host_key: &str) -> Option<String> {
    let lender = lender_of(uri);
    let key = crate::there::decoded(host_key)?;
    let blob = key.trim().strip_prefix("ssh-ed25519 ")?;
    // Each field is one word of its own characters, so no line can hold
    // another's fields.
    let made_of = |text: &str, also: &str| {
        !text.is_empty()
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || also.contains(c))
    };
    (made_of(lender, "-.") && made_of(instance, "-") && made_of(blob, "+/="))
        .then(|| format!("{lender} {instance} ssh-ed25519 {blob}\n"))
}

/// The lender a builder's `uri` is lent through: the URI's host without
/// its user, as `there` reaches it by name, and as [`LENT`] and root's
/// bringing back (`bring.rs`) name it.
pub(crate) fn lender_of(uri: &str) -> &str {
    let after = uri.split_once("://").map_or(uri, |(_, rest)| rest);
    let host = after.split(['?', '/']).next().unwrap_or(after);
    host.rsplit('@').next().unwrap_or(host)
}

/// What each lender's own files carry, read from the folder it names its
/// instance in, by the URI it lends through.
fn own_wanted(settings: &Settings, keys: &mut HostKeys) -> HashMap<String, Vec<String>> {
    let mut own = HashMap::new();
    for lent in &settings.lent {
        let Some(folder) = lent.instance.parent() else {
            continue;
        };
        let texts = lenders_lists(settings, keys, folder);
        if let Some(keys) = wanted(&texts).remove(&lent.uri) {
            own.insert(lent.uri.clone(), keys);
        }
    }
    own
}

/// The host keys the lender's lines carry for each URI, so a key the
/// cloud gave earlier and a line no longer carries is asked again.
fn wanted(texts: &[String]) -> HashMap<String, Vec<String>> {
    let mut wanted: HashMap<String, Vec<String>> = HashMap::new();
    for line in texts.iter().flat_map(|text| text.lines()) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if let [uri, .., host_key] = fields[..] {
            wanted
                .entry(uri.to_owned())
                .or_default()
                .push(host_key.to_owned());
        }
    }
    wanted
}

/// Writes `text` to `path` whole, through a file beside it, so Nix never
/// reads half a list; only when it differs from what's there.
fn put(path: &Path, text: &str) -> std::io::Result<()> {
    if fs::read_to_string(path).is_ok_and(|there| there == text) {
        return Ok(());
    }
    let draft = path.with_extension("draft");
    fs::write(&draft, text)?;
    fs::rename(draft, path)
}

/// Each of the lender's lists in `folder`, as [`lenders_text`] reads it:
/// one refused names no builder, and why is said once, while it stays so.
fn lenders_lists(settings: &Settings, keys: &mut HostKeys, folder: &Path) -> Vec<String> {
    settings
        .files
        .iter()
        .map(|file| {
            let path = folder.join(file);
            let read = lenders_text(&path, LIST_BYTES);
            let why = read
                .as_ref()
                .err()
                .map(|why| format!("the lender's list {why}, so it names no builder"));
            keys.say(&path.to_string_lossy(), why);
            read.unwrap_or_default()
        })
        .collect()
}

/// Copies what passes once: each of the lender's files into root's.
pub fn copy_once(settings: &Settings, keys: &mut HostKeys) {
    let texts = lenders_lists(settings, keys, &settings.from);
    let own = own_wanted(settings, keys);
    let (every, lent_text) = trusted(settings, keys, &wanted(&texts), &own);
    keys.note(settings);
    if let Err(error) = put(&settings.into.join(LENT), &lent_text) {
        eprintln!("nix-offload: couldn't write {LENT}: {error}");
    }
    // The agents' door names the list for any work and passes the
    // credentials a private fetch needs, so no builder the machine names,
    // standing or beside, passes into it, whoever wrote the lender's; the
    // lender names neither there. A builder is matched by the fields that
    // name it, so no lent entry sharing those carries it through.
    let lent: Vec<Trusted> = every
        .iter()
        .filter(|one| {
            !settings
                .standing
                .iter()
                .any(|named| named.names(&one.uri, &one.key, &one.host_key))
        })
        .cloned()
        .collect();
    for (file, text) in settings.files.iter().zip(&texts) {
        let (trusted, kept_out): (&[Trusted], &[Trusted]) = if *file == settings.for_any_work {
            (&lent, &settings.standing)
        } else {
            (&every, &[])
        };
        let passed = passing(text, trusted);
        let (mut untrusted, mut named, mut asking) = (0, 0, 0);
        for line in text.lines() {
            if line.trim().is_empty() || passes(line, trusted) {
                continue;
            }
            if names_one(line, kept_out) {
                named += 1;
            } else if asks_more(line, trusted) {
                asking += 1;
            } else {
                untrusted += 1;
            }
        }
        keys.say(file, left_out(file, untrusted, named, asking));
        if let Err(error) = put(&settings.into.join(file), &passed) {
            eprintln!("nix-offload: couldn't write {file}: {error}");
        }
    }
}

/// Copies what passes for as long as it runs, at [`PACE`], keeping gcloud's
/// state and what root trusts in `state`, and taking up first what the
/// last switch carried over.
pub fn serve(settings: &Settings, state: &Path) -> ! {
    let mut keys = HostKeys::new(state.join("gcloud")).noting(state.to_path_buf());
    keys.after_start(settings, carry::now());
    loop {
        copy_once(settings, &mut keys);
        std::thread::sleep(PACE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::executable;
    use serde_json::json;

    /// What `base64 -w0` makes of `ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHost`.
    const HOST: &str = "c3NoLWVkMjU1MTkgQUFBQUMzTnphQzFsWkRJMU5URTVBQUFBSUhvc3Q=";
    /// And of `ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOther`.
    const OTHER: &str = "c3NoLWVkMjU1MTkgQUFBQUMzTnphQzFsWkRJMU5URTVBQUFBSU90aGVy";
    const URI: &str = "ssh-ng://nix-offload?compress=true";
    const KEY: &str = "/etc/nix/offload_ed25519";
    /// The list for any work, as the machine names it.
    const FOR_ANY_WORK: &str = "machines-for-anything";

    fn line(uri: &str, key: &str, host_key: &str) -> String {
        format!("{uri} x86_64-linux {key} 8 1 big-parallel,benchmark big-parallel {host_key}")
    }

    fn lent() -> Vec<Trusted> {
        vec![Trusted {
            uri: URI.to_owned(),
            key: KEY.to_owned(),
            host_key: HOST.to_owned(),
            systems: None,
            max_jobs: None,
        }]
    }

    /// A standing builder the machine lets build `systems`, `max_jobs` at once.
    fn standing(systems: &[&str], max_jobs: Option<u64>) -> Vec<Trusted> {
        vec![Trusted {
            systems: Some(systems.iter().map(|&system| system.to_owned()).collect()),
            max_jobs,
            ..lent().remove(0)
        }]
    }

    #[test]
    fn a_standing_line_passes_for_the_systems_and_jobs_it_is_trusted_with() {
        let both = standing(&["x86_64-linux", "aarch64-linux"], Some(8));
        assert!(
            passes(&line(URI, KEY, HOST), &both),
            "a trusted line was refused"
        );
        let two = format!("{URI} aarch64-linux,x86_64-linux {KEY} 4 1 - - {HOST}");
        assert!(
            passes(&two, &both),
            "a line naming both its systems was refused"
        );
        let unpinned = standing(&["x86_64-linux"], None);
        let many = format!("{URI} x86_64-linux {KEY} 64 1 - - {HOST}");
        assert!(
            passes(&many, &unpinned),
            "jobs were held to a count no one set"
        );
    }

    #[test]
    fn a_standing_line_naming_a_system_it_isnt_trusted_with_is_refused() {
        let linux = standing(&["x86_64-linux"], None);
        for systems in [
            "aarch64-darwin",
            "x86_64-linux,aarch64-darwin",
            "x86_64-linux,",
        ] {
            let text = format!("{URI} {systems} {KEY} 4 1 - - {HOST}");
            assert!(
                !passes(&text, &linux),
                "{systems} passed for a Linux builder"
            );
        }
    }

    #[test]
    fn a_standing_line_asking_more_jobs_than_it_is_trusted_with_is_refused() {
        let four = standing(&["x86_64-linux"], Some(4));
        for jobs in ["5", "4x", "0x4"] {
            let text = format!("{URI} x86_64-linux {KEY} {jobs} 1 - - {HOST}");
            assert!(
                !passes(&text, &four),
                "{jobs} jobs passed where 4 are allowed"
            );
        }
    }

    #[test]
    fn a_dash_is_read_as_nix_reads_it_this_machines_system_and_one_job() {
        let own = standing(&[&own_system()], Some(1));
        let dashed = format!("{URI} - {KEY} - 1 - - {HOST}");
        assert!(
            passes(&dashed, &own),
            "a dash asking what's trusted was refused"
        );
        let other = standing(&["riscv64-none"], Some(1));
        assert!(
            !passes(&dashed, &other),
            "a dash passed for a builder not trusted with this machine's system"
        );
    }

    #[test]
    fn a_lent_builder_is_held_to_no_systems_or_jobs() {
        let text = format!("{URI} aarch64-darwin,x86_64-linux {KEY} 64 1 - - {HOST}");
        assert!(
            passes(&text, &lent()),
            "a lent builder's line was held to a pin"
        );
    }

    #[test]
    fn a_line_asking_more_is_told_apart_from_one_naming_an_untrusted_builder() {
        let four = standing(&["x86_64-linux"], Some(4));
        let more = format!("{URI} x86_64-linux {KEY} 8 1 - - {HOST}");
        let forged = line(URI, KEY, OTHER);
        assert!(asks_more(&more, &four), "a line asking 8 of 4 wasn't told");
        assert!(
            !asks_more(&forged, &four),
            "a line naming another host key was told as asking more"
        );
        assert_eq!(left_out("machines", 0, 0, 0), None);
        assert_eq!(
            left_out("machines", 1, 0, 1).as_deref(),
            Some(
                "1 of machines's lines name a builder root can't trust, and 1 of machines's \
                 lines ask a standing builder for a system or more builds at once than the \
                 machine trusts it with, so they're left out"
            )
        );
        assert_eq!(
            left_out("machines", 0, 2, 0).as_deref(),
            Some(
                "2 of machines's lines name a standing or beside builder, which it never may, \
                 so they're left out"
            )
        );
    }

    #[test]
    fn a_line_naming_a_trusted_builder_passes() {
        assert!(
            passes(&line(URI, KEY, HOST), &lent()),
            "the trusted line was refused"
        );
    }

    #[test]
    fn a_line_naming_another_host_key_is_refused() {
        assert!(
            !passes(&line(URI, KEY, OTHER), &lent()),
            "a host key the cloud didn't give passed"
        );
    }

    #[test]
    fn a_line_naming_another_host_or_key_is_refused() {
        let elsewhere = line("ssh-ng://someone@localhost?compress=true", KEY, HOST);
        assert!(
            !passes(&elsewhere, &lent()),
            "a builder of nobody's choosing passed"
        );
        let theirs = line(URI, "/home/someone/.ssh/id_ed25519", HOST);
        assert!(!passes(&theirs, &lent()), "a key other than root's passed");
    }

    #[test]
    fn a_query_overriding_the_host_key_is_refused() {
        let overriding = format!("{URI}&base64-ssh-public-host-key={OTHER}");
        assert!(
            !passes(&line(&overriding, KEY, HOST), &lent()),
            "a URI whose query overrides the host key passed"
        );
    }

    #[test]
    fn a_field_starting_another_machine_or_ending_the_line_is_refused() {
        for smuggled in [
            "big-parallel;ssh-ng://evil",
            "big-parallel#",
            "@/home/someone/machines",
        ] {
            let text = format!("{URI} x86_64-linux {KEY} 8 1 {smuggled} - {HOST}");
            assert!(!passes(&text, &lent()), "{smuggled} passed as a feature");
        }
    }

    #[test]
    fn a_line_of_other_than_eight_fields_is_refused() {
        let short = format!("{URI} x86_64-linux {KEY} 8 1 - {HOST}");
        assert!(!passes(&short, &lent()), "a seven-field line passed");
        let long = format!("{} extra", line(URI, KEY, HOST));
        assert!(!passes(&long, &lent()), "a nine-field line passed");
    }

    #[test]
    fn only_the_lines_that_pass_are_kept() {
        let text = format!("{}\n\n{}\n", line(URI, KEY, HOST), line(URI, KEY, OTHER));
        assert_eq!(
            passing(&text, &lent()),
            format!("{}\n", line(URI, KEY, HOST)),
            "the wrong lines were kept"
        );
    }

    #[test]
    fn a_host_key_is_carried_as_base64_writes_it() {
        let bare = "AAAAC3NzaC1lZDI1NTE5AAAAIHost";
        assert_eq!(
            carried(bare).as_deref(),
            Some(HOST),
            "a bare key was carried wrongly"
        );
        let typed = format!("ssh-ed25519 {bare}\n");
        assert_eq!(
            carried(&typed).as_deref(),
            Some(HOST),
            "a typed key was carried wrongly"
        );
        assert_eq!(base64(b"ab"), "YWI=", "two bytes weren't padded once");
        assert_eq!(carried(""), None, "nothing was carried as a key");
        assert_eq!(carried("AAAA;evil"), None, "a key holding `;` was carried");
    }

    #[test]
    fn an_instance_is_taken_only_by_its_prefix_and_zone() {
        let zones = vec!["us-east1-b".to_owned()];
        assert_eq!(
            instance("offload-1a2b us-east1-b\n", "offload-", &zones),
            Ok(("offload-1a2b".to_owned(), "us-east1-b".to_owned())),
            "a builder of the lender's was refused"
        );
        for wrong in [
            "theirs-1 us-east1-b",
            "offload-1 elsewhere-a",
            "offload- us-east1-b",
            "offload-1",
            "offload-X us-east1-b",
        ] {
            assert!(
                instance(wrong, "offload-", &zones).is_err(),
                "{wrong} was taken"
            );
        }
    }

    /// Settings for a lender in `dir`, whose gcloud is `gcloud`.
    fn settings_in(dir: &Path, gcloud: &Path) -> Settings {
        Settings {
            from: dir.join("from"),
            into: dir.join("into"),
            files: vec!["machines".to_owned(), "machines-with-standing".to_owned()],
            for_any_work: FOR_ANY_WORK.to_owned(),
            key: KEY.to_owned(),
            standing: vec![Trusted {
                uri: "ssh-ng://builder@home".to_owned(),
                key: "/etc/nix/home_ed25519".to_owned(),
                host_key: OTHER.to_owned(),
                systems: Some(vec!["x86_64-linux".to_owned()]),
                max_jobs: Some(4),
            }],
            lent: vec![Lent {
                uri: URI.to_owned(),
                instance: dir.join("from/instance"),
                token: dir.join("from/token"),
            }],
            project: "a-lab".to_owned(),
            prefix: "offload-".to_owned(),
            zones: vec!["us-east1-b".to_owned()],
            gcloud: gcloud.display().to_string(),
            startup_script: Some(dir.join("startup-script")),
            hook_key: dir.join("offload_ed25519.pub"),
            images: vec![format!("{IMAGES}debian-12-")],
        }
    }

    const IMAGES: &str = "https://compute.example/projects/debian-cloud/global/images/";
    const MADE: &str = "2026-11-10T05:14:21.390-08:00";
    const STARTED: &str = "2026-11-10T05:14:27.724-08:00";
    const ROOT_KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIRoot";
    /// The startup script the machine pins and its builders run.
    const SCRIPT: &str = "#!/bin/bash\n# The builder.\necho the builder\n";

    /// Writes what the cloud says of instance offload-1a2b into `dir`: that
    /// it started at `started`, carrying `extra` metadata beside its maker's.
    fn instance_in(dir: &Path, started: &str, extra: &[(&str, &str)]) {
        marked_in(dir, started, extra, "Kk2h");
    }

    /// As [`instance_in`], with `mark` for its own fingerprint.
    fn marked_in(dir: &Path, started: &str, extra: &[(&str, &str)], mark: &str) {
        let mut items = vec![
            json!({"key": "block-project-ssh-keys", "value": "TRUE"}),
            json!({"key": "offload-hook-key", "value": ROOT_KEY}),
            json!({"key": "startup-script", "value": SCRIPT}),
        ];
        items.extend(
            extra
                .iter()
                .map(|(key, value)| json!({"key": key, "value": value})),
        );
        let described = json!({
            "status": "RUNNING",
            "creationTimestamp": MADE,
            "lastStartTimestamp": started,
            "fingerprint": mark,
            "metadata": {"items": items, "fingerprint": "MQpH"},
            "disks": [{"boot": true, "source": "https://compute.example/disks/offload-1a2b"}],
        });
        fs::write(dir.join("instance.json"), described.to_string()).expect("the instance");
    }

    /// A cloud in `dir` that describes the instance, its disk and its
    /// project from `instance.json`, `disk.json` and `project.json`, reads
    /// its audit log from `history.json`, gives the host key `HOST`
    /// carries, and logs what it's asked to `asked`; that can't be reached
    /// while `unreachable` is there, and refuses the token while `refusing`
    /// is; and the files root pins a lent builder to, with its boot disk
    /// made from `image`.
    fn cloud_in(dir: &Path, image: &str) -> PathBuf {
        let gcloud = dir.join("gcloud");
        let dir = dir.display();
        executable(
            &gcloud,
            &format!(
                "#!/bin/sh\necho \"$*\" >> '{dir}/asked'\n\
                 if [ -e '{dir}/unreachable' ]; then\n\
                 echo 'ERROR: gcloud crashed (ConnectionError): Max retries exceeded' >&2\n\
                 exit 1\nfi\n\
                 if [ -e '{dir}/refusing' ]; then\n\
                 echo 'ERROR: Request had invalid authentication credentials.' >&2\n\
                 exit 1\nfi\n\
                 case \"$1 $2 $3\" in\n\
                 'compute instances describe') exec cat '{dir}/instance.json' ;;\n\
                 'compute disks describe') exec cat '{dir}/disk.json' ;;\n\
                 'compute project-info describe') exec cat '{dir}/project.json' ;;\n\
                 logging\\ read*) exec cat '{dir}/history.json' ;;\n\
                 *) echo AAAAC3NzaC1lZDI1NTE5AAAAIHost ;;\nesac\n"
            ),
        );
        let dir = gcloud.parent().expect("the cloud's folder");
        fs::write(dir.join("startup-script"), SCRIPT).expect("the startup script");
        fs::write(
            dir.join("offload_ed25519.pub"),
            "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIRoot root@machine\n",
        )
        .expect("root's key");
        fs::write(
            dir.join("disk.json"),
            json!({"sourceImage": image}).to_string(),
        )
        .expect("the disk");
        let project = json!({"commonInstanceMetadata": {"items": [
            {"key": "enable-oslogin", "value": "TRUE"},
            {"key": "ssh-keys", "value": "me:ssh-ed25519 AAAA me"},
        ]}});
        fs::write(dir.join("project.json"), project.to_string()).expect("the project");
        history_in(dir, &["v1.compute.instances.insert"; 2]);
        instance_in(dir, STARTED, &[]);
        gcloud
    }

    /// Writes the audit log of offload-1a2b into `dir`: an entry for each of
    /// `methods`, newest first.
    fn history_in(dir: &Path, methods: &[&str]) {
        let entries: Vec<Value> = methods
            .iter()
            .map(|method| {
                json!({
                    "timestamp": "2026-11-10T13:14:20Z",
                    "protoPayload": {
                        "methodName": method,
                        "resourceName": "projects/a-lab/zones/us-east1-b/instances/offload-1a2b",
                    },
                })
            })
            .collect();
        fs::write(dir.join("history.json"), Value::from(entries).to_string()).expect("the log");
    }

    /// A lender in a new folder lending instance offload-1a2b, whose line
    /// carries `HOST`, from a cloud whose boot disk was made from `image`.
    fn lender(image: &str) -> (tempfile::TempDir, Settings, HostKeys) {
        let dir = tempfile::tempdir().expect("a folder");
        for folder in ["from", "into"] {
            fs::create_dir(dir.path().join(folder)).expect("a folder for the files");
        }
        let settings = settings_in(dir.path(), &cloud_in(dir.path(), image));
        fs::write(dir.path().join("from/token"), "ya29.a0-x_y\n").expect("the token");
        fs::write(
            dir.path().join("from/machines"),
            format!("{}\n", line(URI, KEY, HOST)),
        )
        .expect("the lender's machines");
        fs::write(
            dir.path().join("from/instance"),
            "offload-1a2b us-east1-b\n",
        )
        .expect("the instance");
        let keys = HostKeys::new(dir.path().join("config"));
        (dir, settings, keys)
    }

    /// What root's machines file holds in `dir`.
    fn lent_to_root(dir: &tempfile::TempDir) -> String {
        fs::read_to_string(dir.path().join("into/machines")).expect("root's machines")
    }

    /// Makes every instance due to be asked of again, as [`ASK_AGAIN`] on.
    fn due(keys: &mut HostKeys) {
        for asked in keys.asked.values_mut() {
            asked.at = None;
        }
    }

    #[test]
    fn lines_pass_once_the_cloud_vouches_for_the_instance() {
        let dir = tempfile::tempdir().expect("a folder");
        for folder in ["from", "into"] {
            fs::create_dir(dir.path().join(folder)).expect("a folder for the files");
        }
        let asked = dir.path().join("asked");
        let gcloud = cloud_in(dir.path(), &format!("{IMAGES}debian-12-bookworm-v1"));
        let settings = settings_in(dir.path(), &gcloud);
        fs::write(dir.path().join("from/token"), "ya29.a0-x_y\n").expect("the token");
        let standing =
            format!("ssh-ng://builder@home x86_64-linux /etc/nix/home_ed25519 4 1 - - {OTHER}");
        fs::write(
            dir.path().join("from/machines"),
            format!("{}\n{}\n", line(URI, KEY, HOST), line(URI, KEY, OTHER)),
        )
        .expect("the lender's machines");
        fs::write(
            dir.path().join("from/machines-with-standing"),
            format!("{standing}\n"),
        )
        .expect("the lender's standing");
        fs::write(
            dir.path().join("from/instance"),
            "offload-1a2b us-east1-b\n",
        )
        .expect("the instance");
        let mut keys = HostKeys::new(dir.path().join("config"));
        copy_once(&settings, &mut keys);
        let read = |name: &str| {
            fs::read_to_string(dir.path().join("into").join(name)).expect("a written file")
        };
        assert_eq!(
            read("machines"),
            format!("{}\n", line(URI, KEY, HOST)),
            "root's machines hold the wrong lines"
        );
        assert_eq!(
            read("machines-with-standing"),
            format!("{standing}\n"),
            "the standing builder was lost"
        );
        let said = fs::read_to_string(&asked).expect("gcloud was asked");
        let from = dir.path().join("from/token").display().to_string();
        let copy = dir
            .path()
            .join("config/tokens")
            .join(from.replace('/', "_"));
        assert!(
            said.contains("instances describe offload-1a2b --zone=us-east1-b --format=json")
                && said.contains("disks describe offload-1a2b --zone=us-east1-b")
                && said.contains("compute project-info describe --format=json")
                && said.contains(
                    "logging read logName=\"projects/a-lab/logs/\
                     cloudaudit.googleapis.com%2Factivity\" AND (protoPayload.resourceName=\"\
                     projects/a-lab/zones/us-east1-b/instances/offload-1a2b\" OR \
                     protoPayload.resourceName=\"projects/a-lab/zones/us-east1-b/disks/\
                     offload-1a2b\") --freshness=1d"
                )
                && said.contains("instances get-guest-attributes offload-1a2b --zone=us-east1-b")
                && said.contains("--project=a-lab")
                && said.contains(&format!("--access-token-file={}", copy.display())),
            "gcloud was asked otherwise: {said}"
        );
        assert_eq!(
            fs::read_to_string(&copy).expect("the token's copy"),
            "ya29.a0-x_y",
            "gcloud was given another token"
        );
        copy_once(&settings, &mut keys);
        assert_eq!(
            fs::read_to_string(&asked)
                .expect("gcloud's log")
                .lines()
                .count(),
            5,
            "the cloud was asked again before it was due"
        );
    }

    // The machine's standing setting names its standing and beside
    // builders alike, so a line naming one passes into every list but the
    // one for any work, whose door passes the credentials a private fetch
    // needs, whoever wrote it there; the lent builder passes into all, and
    // what's left out is said for what it is.
    #[test]
    fn a_standing_or_beside_builder_never_passes_into_the_list_for_any_work() {
        let (dir, mut settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        settings
            .files
            .extend(["machines-beside".to_owned(), FOR_ANY_WORK.to_owned()]);
        let lent = line(URI, KEY, HOST);
        let named =
            format!("ssh-ng://builder@home x86_64-linux /etc/nix/home_ed25519 4 1 - - {OTHER}");
        let both = format!("{lent}\n{named}\n");
        for file in [
            "machines",
            "machines-with-standing",
            "machines-beside",
            FOR_ANY_WORK,
        ] {
            fs::write(dir.path().join("from").join(file), &both).expect("the lender's lines");
        }
        copy_once(&settings, &mut keys);
        let read = |name: &str| {
            fs::read_to_string(dir.path().join("into").join(name)).expect("a written file")
        };
        for file in ["machines", "machines-with-standing", "machines-beside"] {
            assert_eq!(read(file), both, "{file} lost a builder it may name");
        }
        assert_eq!(
            read(FOR_ANY_WORK),
            format!("{lent}\n"),
            "the list for any work didn't hold the lent builder and it alone"
        );
        assert_eq!(
            keys.said.get(FOR_ANY_WORK),
            left_out(FOR_ANY_WORK, 0, 1, 0).as_ref(),
            "the line left out wasn't said to name a standing or beside builder"
        );
    }

    // The list standing builders are kept out of is the one the settings
    // name, as the agents' door does, and no name the copier holds itself.
    #[test]
    fn the_list_kept_apart_is_the_one_the_settings_name() {
        let (dir, mut settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        settings.standing = vec![Trusted {
            uri: URI.to_owned(),
            key: KEY.to_owned(),
            host_key: HOST.to_owned(),
            systems: Some(vec!["x86_64-linux".to_owned()]),
            max_jobs: Some(8),
        }];
        settings.for_any_work = "machines".to_owned();
        let lent = line(URI, KEY, HOST);
        for file in ["machines", "machines-with-standing"] {
            fs::write(dir.path().join("from").join(file), format!("{lent}\n"))
                .expect("the lender's list");
        }
        copy_once(&settings, &mut keys);
        let read = |name: &str| {
            fs::read_to_string(dir.path().join("into").join(name)).expect("a written file")
        };
        assert_eq!(
            (read("machines"), read("machines-with-standing")),
            (String::new(), format!("{lent}\n")),
            "the standing builder was kept from a list other than the one the settings name"
        );
    }

    // A builder the machine names standing is kept out of the list for any
    // work even when the cloud vouches for it as lent too, since what
    // matches is the fields that name it, not the whole entry.
    #[test]
    fn a_builder_both_lent_and_standing_is_kept_from_the_list_for_any_work() {
        let (dir, mut settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        settings.standing = vec![Trusted {
            uri: URI.to_owned(),
            key: KEY.to_owned(),
            host_key: HOST.to_owned(),
            systems: Some(vec!["x86_64-linux".to_owned()]),
            max_jobs: Some(8),
        }];
        settings.files.push(FOR_ANY_WORK.to_owned());
        let lent = line(URI, KEY, HOST);
        fs::write(
            dir.path().join("from").join(FOR_ANY_WORK),
            format!("{lent}\n"),
        )
        .expect("the lender's list for any work");
        copy_once(&settings, &mut keys);
        let read = |name: &str| {
            fs::read_to_string(dir.path().join("into").join(name)).expect("a written file")
        };
        assert!(
            read(LENT).contains("offload-1a2b"),
            "the cloud didn't vouch for the lent builder, so nothing was shown"
        );
        assert_eq!(
            read(FOR_ANY_WORK),
            "",
            "a standing builder passed into the list for any work as lent"
        );
        assert_eq!(
            keys.said.get(FOR_ANY_WORK),
            left_out(FOR_ANY_WORK, 0, 1, 0).as_ref(),
            "the line kept out wasn't said to name a standing or beside builder"
        );
    }

    // A line that passes on one entry and asks more than another entry
    // naming the same builder allows is counted for neither reason: only a
    // line left out is counted, once, so the counts can't run below none.
    #[test]
    fn a_line_that_passes_is_never_counted_as_left_out() {
        let (dir, mut settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        settings.standing = vec![Trusted {
            uri: URI.to_owned(),
            key: KEY.to_owned(),
            host_key: HOST.to_owned(),
            systems: Some(vec!["x86_64-linux".to_owned()]),
            max_jobs: Some(4),
        }];
        let lent = line(URI, KEY, HOST);
        fs::write(
            dir.path().join("from").join("machines"),
            format!("{lent}\n"),
        )
        .expect("the lender's machines");
        copy_once(&settings, &mut keys);
        let read = |name: &str| {
            fs::read_to_string(dir.path().join("into").join(name)).expect("a written file")
        };
        assert_eq!(
            read("machines"),
            format!("{lent}\n"),
            "the line the cloud vouches for wasn't passed on its lent entry"
        );
        assert_eq!(
            keys.said.get("machines"),
            None,
            "a line that passed was said to be left out"
        );
    }

    #[test]
    fn an_instance_changed_before_root_first_trusted_it_lends_nothing() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        let made = "v1.compute.instances.insert";
        history_in(dir.path(), &["v1.compute.instances.reset", made, made]);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "an instance reset once made was trusted"
        );
        fs::write(dir.path().join("history.json"), "not json").expect("the log");
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "an instance of unread history was trusted"
        );
    }

    #[test]
    fn an_instance_under_a_project_setting_more_lends_nothing() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        let project = json!({"commonInstanceMetadata": {"items": [
            {"key": "startup-script-url", "value": "gs://mine/script"},
        ]}});
        fs::write(dir.path().join("project.json"), project.to_string()).expect("the project");
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "a project's startup script was let run"
        );
    }

    #[test]
    fn a_trusted_instance_whose_fingerprint_moved_is_refused_for_good() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        let trusted = format!("{}\n", line(URI, KEY, HOST));
        assert_eq!(lent_to_root(&dir), trusted, "never trusted");
        marked_in(dir.path(), STARTED, &[], "Zz9q");
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "an instance changed and set back stayed trusted"
        );
        instance_in(dir.path(), STARTED, &[]);
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "its first fingerprint trusted it again"
        );
    }

    #[test]
    fn a_line_naming_a_new_host_key_is_asked_of_at_once() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        let asked = || fs::read_to_string(dir.path().join("asked")).expect("gcloud's log");
        let before = asked().lines().count();
        fs::write(
            dir.path().join("from/machines"),
            format!("{}\n", line(URI, KEY, OTHER)),
        )
        .expect("the lender's machines");
        copy_once(&settings, &mut keys);
        assert!(
            asked().lines().count() > before,
            "a line naming a new key waited for its answer's 30 s"
        );
        let after = asked().lines().count();
        copy_once(&settings, &mut keys);
        assert_eq!(
            asked().lines().count(),
            after,
            "an unchanged line was asked of again"
        );
    }

    #[test]
    fn a_trusted_instance_changed_is_refused_for_good() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            format!("{}\n", line(URI, KEY, HOST)),
            "never trusted"
        );
        instance_in(
            dir.path(),
            STARTED,
            &[("ssh-keys", "me:ssh-ed25519 AAAA me")],
        );
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "an instance given ssh keys stayed trusted"
        );
        instance_in(dir.path(), STARTED, &[]);
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "an instance set back was trusted again"
        );
    }

    #[test]
    fn an_instance_started_again_before_root_first_trusted_it_lends_nothing() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        instance_in(dir.path(), "2026-11-10T06:00:00.000-08:00", &[]);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "an instance started again long after its making was trusted"
        );
    }

    #[test]
    fn a_trusted_instance_whose_audit_log_grows_is_refused_for_good() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        let trusted = format!("{}\n", line(URI, KEY, HOST));
        assert_eq!(lent_to_root(&dir), trusted, "never trusted");
        let made = "v1.compute.instances.insert";
        history_in(
            dir.path(),
            &["v1.compute.instances.setMetadata", made, made],
        );
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            trusted,
            "the audit log was read again before it was due"
        );
        for asked in keys.asked.values_mut() {
            asked.trusted_at = Instant::now().checked_sub(REREAD);
        }
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "a change the audit log showed late was missed"
        );
        history_in(dir.path(), &[made, made]);
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "a spoiled instance was trusted again"
        );
    }

    #[test]
    fn a_trusted_instance_started_again_is_refused() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            format!("{}\n", line(URI, KEY, HOST)),
            "never trusted"
        );
        instance_in(dir.path(), "2026-11-10T06:00:00.000-08:00", &[]);
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(lent_to_root(&dir), "", "an instance reset stayed trusted");
    }

    #[test]
    fn a_machine_pinning_no_script_trusts_the_host_key_alone() {
        let (dir, mut settings, mut keys) = lender("");
        settings.startup_script = None;
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            format!("{}\n", line(URI, KEY, HOST)),
            "never trusted"
        );
        let asked = fs::read_to_string(dir.path().join("asked")).expect("gcloud's log");
        assert!(
            !asked.contains("describe"),
            "an instance was described with nothing pinned: {asked}"
        );
    }

    #[test]
    fn an_instance_booted_from_another_image_lends_nothing() {
        let (dir, settings, mut keys) =
            lender("https://compute.example/projects/mine/global/images/debian-12-mine");
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "a disk from another image was trusted"
        );
    }

    #[test]
    fn a_lenders_list_that_is_a_link_names_no_builder() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        let trusted = format!("{}\n", line(URI, KEY, HOST));
        assert_eq!(
            lent_to_root(&dir),
            trusted,
            "the lender's own list didn't pass"
        );

        // The same lines, through a link to a file elsewhere.
        let list = dir.path().join("from/machines");
        let elsewhere = dir.path().join("elsewhere");
        fs::rename(&list, &elsewhere).expect("the list moved");
        std::os::unix::fs::symlink(&elsewhere, &list).expect("a link");
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "a list the lender linked to was read through its link"
        );
    }

    // Round -000015's A: a lender's own lists, in the folder it names its
    // instance in, go through the same guarded read as root's copy does.
    #[test]
    fn a_second_lenders_own_list_that_is_a_link_carries_no_key() {
        let (dir, mut settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        let uri = beside(&dir, &mut settings);
        assert!(
            own_wanted(&settings, &mut keys).contains_key(&uri),
            "the second lender's own list carried no key"
        );
        let list = dir.path().join("vm/machines");
        let elsewhere = dir.path().join("vm-elsewhere");
        fs::rename(&list, &elsewhere).expect("the list moved");
        std::os::unix::fs::symlink(&elsewhere, &list).expect("a link");
        assert!(
            !own_wanted(&settings, &mut keys).contains_key(&uri),
            "a second lender's list was read through its link"
        );
    }

    // Round -000015's B: what's kept past the most read ends at a whole
    // line, and a character cut in two there is dropped with its line.
    #[test]
    fn a_lenders_list_past_the_most_read_is_cut_at_its_last_whole_line() {
        let dir = tempfile::tempdir().expect("a folder");
        let list = dir.path().join("machines");
        fs::write(&list, "aa\nbb\ncc\n").expect("a list");
        assert_eq!(
            lenders_text(&list, 7),
            Ok("aa\nbb\n".to_owned()),
            "a list past the most read kept half a line"
        );
        assert_eq!(
            lenders_text(&list, 9),
            Ok("aa\nbb\ncc\n".to_owned()),
            "a list just at the most read was cut"
        );
        // Round -000022's A: a line ending just past the most read isn't
        // kept, so what's kept never passes the most.
        assert_eq!(
            lenders_text(&list, 5),
            Ok("aa\n".to_owned()),
            "a line ending one byte past the most read was kept"
        );
        fs::write(&list, "a\n\u{e9}\n").expect("a list with a character of two bytes");
        assert_eq!(
            lenders_text(&list, 3),
            Ok("a\n".to_owned()),
            "a character cut at the most read refused the whole list"
        );
        // Round -000026's A: with no whole line in the most read, none is kept.
        fs::write(&list, "aaaa\nbb\n").expect("a list");
        assert_eq!(
            lenders_text(&list, 3),
            Ok(String::new()),
            "a list with no whole line in the most read kept part of one"
        );
    }

    #[test]
    fn a_lenders_list_that_is_a_pipe_is_refused_without_waiting() {
        let dir = tempfile::tempdir().expect("a folder");
        let list = dir.path().join("machines");
        pipe_at(&list);
        // Asked on a thread, so a read held up by the pipe fails the test
        // rather than hanging it.
        let (said, heard) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = said.send(lenders_text(&list, LIST_BYTES));
        });
        let read = heard
            .recv_timeout(Duration::from_secs(10))
            .expect("reading the list waited on the pipe");
        assert!(
            read.as_ref()
                .is_err_and(|why| why.contains("isn't a plain file")),
            "a pipe was read as the lender's list: {read:?}"
        );
    }

    #[test]
    fn what_the_cloud_vouched_for_stands_a_while_when_it_stops_answering() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        fs::write(dir.path().join("unreachable"), "").expect("the network gone");
        due(&mut keys);
        copy_once(&settings, &mut keys);
        let trusted = format!("{}\n", line(URI, KEY, HOST));
        assert_eq!(
            lent_to_root(&dir),
            trusted,
            "one unanswered call dropped the line"
        );
        for asked in keys.asked.values_mut() {
            asked.vouched = Instant::now().checked_sub(STANDS);
        }
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "a line stood long after the cloud last vouched"
        );
    }

    #[test]
    fn a_cloud_refusing_the_token_drops_the_line_at_once_until_it_answers() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        let trusted = format!("{}\n", line(URI, KEY, HOST));
        assert_eq!(lent_to_root(&dir), trusted, "the instance wasn't trusted");
        fs::write(dir.path().join("refusing"), "").expect("the token refused");
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            "",
            "a line stood while the cloud refused to answer"
        );
        fs::remove_file(dir.path().join("refusing")).expect("the token taken again");
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            trusted,
            "an instance its fingerprints show unchanged wasn't trusted again"
        );
    }

    #[test]
    fn a_token_that_isnt_one_drops_the_line_at_once() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        let token = dir.path().join("from/token");
        fs::write(&token, "ya29 --impersonate-service-account=x\n").expect("garbage");
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(lent_to_root(&dir), "", "a line stood on a garbage token");
        fs::remove_file(&token).expect("the garbage gone");
        let made = Command::new("mkfifo")
            .arg(&token)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "no pipe was made for the token");
        let began = Instant::now();
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(lent_to_root(&dir), "", "a line stood on a pipe for a token");
        assert!(
            began.elapsed() < Duration::from_secs(5),
            "a pipe for a token kept lines waiting"
        );
    }

    #[test]
    fn only_a_failed_network_is_silence() {
        for (complaint, silent) in [
            (
                "ERROR: gcloud crashed (ConnectionError): Max retries exceeded",
                true,
            ),
            ("Read timed out. (read timeout=300)", true),
            (
                "ERROR: Request had invalid authentication credentials.",
                false,
            ),
            (
                "The resource 'projects/a/instances/offload-connectionerror' was not found",
                false,
            ),
            ("", false),
        ] {
            assert_eq!(
                matches!(failed(complaint), Unvouched::Silent),
                silent,
                "{complaint:?} was misjudged"
            );
        }
    }

    #[test]
    fn an_instance_outside_the_prefix_lends_nothing() {
        let dir = tempfile::tempdir().expect("a folder");
        for folder in ["from", "into"] {
            fs::create_dir(dir.path().join(folder)).expect("a folder for the files");
        }
        let gcloud = dir.path().join("gcloud");
        executable(&gcloud, "#!/bin/sh\necho AAAAC3NzaC1lZDI1NTE5AAAAIHost\n");
        let settings = settings_in(dir.path(), &gcloud);
        fs::write(
            dir.path().join("from/machines"),
            format!("{}\n", line(URI, KEY, HOST)),
        )
        .expect("the lender's machines");
        fs::write(dir.path().join("from/instance"), "theirs-1 us-east1-b\n").expect("the instance");
        copy_once(&settings, &mut HostKeys::new(dir.path().join("config")));
        let machines =
            fs::read_to_string(dir.path().join("into/machines")).expect("root's machines");
        assert_eq!(
            machines, "",
            "a builder outside the prefix was named to root"
        );
    }

    #[test]
    fn a_lender_with_nothing_lent_asks_the_cloud_nothing() {
        let dir = tempfile::tempdir().expect("a folder");
        for folder in ["from", "into"] {
            fs::create_dir(dir.path().join(folder)).expect("a folder for the files");
        }
        let asked = dir.path().join("asked");
        let gcloud = dir.path().join("gcloud");
        executable(
            &gcloud,
            &format!("#!/bin/sh\necho asked >> '{}'\n", asked.display()),
        );
        let settings = settings_in(dir.path(), &gcloud);
        fs::write(
            dir.path().join("from/machines"),
            format!("{}\n", line(URI, KEY, HOST)),
        )
        .expect("the lender's machines");
        fs::write(dir.path().join("from/instance"), "\n").expect("the instance");
        copy_once(&settings, &mut HostKeys::new(dir.path().join("config")));
        assert!(
            !asked.exists(),
            "the cloud was asked with no instance named"
        );
        let machines =
            fs::read_to_string(dir.path().join("into/machines")).expect("root's machines");
        assert_eq!(
            machines, "",
            "a builder no instance vouches for was named to root"
        );
    }

    #[test]
    fn a_builder_no_line_names_is_never_asked_of_until_one_does() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        let asked = dir.path().join("asked");
        let elsewhere = "ssh-ng://hook@elsewhere?compress=true";
        fs::write(
            dir.path().join("from/machines"),
            format!("{}\n", line(elsewhere, KEY, HOST)),
        )
        .expect("the lender's machines");
        for _ in 0..3 {
            copy_once(&settings, &mut keys);
            due(&mut keys);
        }
        assert!(
            !asked.exists(),
            "the cloud was asked of a builder no line root reads names"
        );
        fs::write(
            dir.path().join("from/machines"),
            format!("{}\n", line(URI, KEY, HOST)),
        )
        .expect("the lender's machines");
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_to_root(&dir),
            format!("{}\n", line(URI, KEY, HOST)),
            "a line naming the builder waited to be vouched for"
        );
    }

    /// The lent file in `dir`.
    fn lent_file(dir: &tempfile::TempDir) -> String {
        fs::read_to_string(dir.path().join("into").join(LENT)).expect("the lent file")
    }

    /// What [`LENT`] says of `instance`, lent by `lender` with `HOST`.
    fn named(lender: &str, instance: &str) -> String {
        format!("{lender} {instance} ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHost\n")
    }

    #[test]
    fn a_lent_builder_root_vouches_for_is_named_in_the_lent_file_until_it_changes() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            named("nix-offload", "offload-1a2b"),
            "the lent file doesn't name the builder root vouches for"
        );
        marked_in(dir.path(), STARTED, &[], "Zz9y");
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            "",
            "the lent file still names a changed builder"
        );
    }

    /// Notes a way for `builder` in `dir`'s lender, held locked, as its
    /// relay holds it while it runs, until what's given is dropped.
    fn way_held(dir: &tempfile::TempDir, builder: &str) -> fs::File {
        way_held_in(dir, "from", builder)
    }

    /// Notes a way for `builder` in the lender in `dir`'s `folder`, as
    /// [`way_held`] does.
    fn way_held_in(dir: &tempfile::TempDir, folder: &str, builder: &str) -> fs::File {
        let ways = dir.path().join(folder).join(crate::ways::FOLDER);
        fs::create_dir_all(&ways).expect("the lender's ways");
        let path = ways.join(format!("{builder}.{}", std::process::id()));
        fs::write(&path, "127.0.0.1:40001\n").expect("the way");
        let file = fs::File::open(&path).expect("the way, opened");
        file.lock().expect("the way, locked");
        file
    }

    #[test]
    fn a_builder_handed_over_stays_in_the_lent_file_while_its_way_stands() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        let handed = named("nix-offload", "offload-1a2b");
        assert_eq!(
            lent_file(&dir),
            handed,
            "the builder wasn't vouched for first"
        );
        let held = way_held(&dir, "offload-1a2b");
        fs::write(
            dir.path().join("from/instance"),
            "offload-5e6f us-east1-b\n",
        )
        .expect("the lender hands over");
        copy_once(&settings, &mut keys);
        assert!(
            lent_file(&dir).contains(&handed),
            "the builder handed over left the lent file while its way stands: {}",
            lent_file(&dir)
        );
        drop(held);
        // A process another test spawns holds a copy of every open file
        // until it starts its program, the way's lock with it, so on a busy
        // builder the way can stand a moment after it's let go; lines would
        // see it gone a pass later, as this does.
        let deadline = Instant::now() + Duration::from_secs(10);
        copy_once(&settings, &mut keys);
        while lent_file(&dir).contains(&handed) && Instant::now() < deadline {
            std::thread::yield_now();
            copy_once(&settings, &mut keys);
        }
        assert!(
            !lent_file(&dir).contains(&handed),
            "the builder handed over stayed in the lent file once its way was let go: {}",
            lent_file(&dir)
        );
    }

    // A way kept for the builder its lender still names is no hand-over:
    // the builder is named once, as lent, and never asked of again as one
    // only its way keeps. Once the lender names none, its way keeps it,
    // still once.
    #[test]
    fn a_builder_still_lent_is_named_once_while_its_way_stands() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        let lent = named("nix-offload", "offload-1a2b");
        assert_eq!(
            lent_file(&dir),
            lent,
            "the builder wasn't vouched for first"
        );
        let _held = way_held(&dir, "offload-1a2b");
        for pass in ["kept", "asked again"] {
            copy_once(&settings, &mut keys);
            assert_eq!(
                lent_file(&dir),
                lent,
                "a builder still lent with its way standing wasn't named once, {pass}"
            );
            due(&mut keys);
        }
        fs::write(dir.path().join("from/instance"), "").expect("the lender names none");
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            lent,
            "a builder whose lender names none wasn't kept once for its way"
        );
    }

    #[test]
    fn a_builder_handed_over_leaves_the_lent_file_once_the_cloud_stops_vouching() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        copy_once(&settings, &mut keys);
        let handed = named("nix-offload", "offload-1a2b");
        assert_eq!(
            lent_file(&dir),
            handed,
            "the builder wasn't vouched for first"
        );
        let _held = way_held(&dir, "offload-1a2b");
        fs::write(
            dir.path().join("from/instance"),
            "offload-5e6f us-east1-b\n",
        )
        .expect("the lender hands over");
        copy_once(&settings, &mut keys);
        assert!(
            lent_file(&dir).contains(&handed),
            "the builder handed over wasn't kept first: {}",
            lent_file(&dir)
        );
        // Started again since, so the cloud no longer vouches for it, while
        // its way still stands.
        marked_in(dir.path(), STARTED, &[], "Zz9y");
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert!(
            !lent_file(&dir).contains(&handed),
            "a builder handed over stayed named once the cloud stopped vouching: {}",
            lent_file(&dir)
        );
    }

    #[test]
    fn a_builder_first_asked_of_while_the_cloud_refused_is_never_named_for_its_way() {
        let (dir, settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        fs::write(dir.path().join("refusing"), "").expect("the token refused");
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            "",
            "a builder was named while the cloud refused"
        );
        let _held = way_held(&dir, "offload-1a2b");
        fs::write(
            dir.path().join("from/instance"),
            "offload-5e6f us-east1-b\n",
        )
        .expect("the lender hands over");
        fs::remove_file(dir.path().join("refusing")).expect("the token taken again");
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert!(
            !lent_file(&dir).contains("offload-1a2b"),
            "a builder root never trusted while its lender named it was vetted for its way: {}",
            lent_file(&dir)
        );
    }

    #[test]
    fn a_way_in_another_lenders_folder_never_names_a_builder() {
        let (dir, mut settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        beside(&dir, &mut settings);
        copy_once(&settings, &mut keys);
        assert!(
            lent_file(&dir).contains(&named("nix-offload", "offload-1a2b")),
            "the builder wasn't vouched for first: {}",
            lent_file(&dir)
        );
        // Its own lender hands over and keeps no way for it; the other
        // lender's account notes one.
        let _held = way_held_in(&dir, "vm", "offload-1a2b");
        fs::write(
            dir.path().join("from/instance"),
            "offload-5e6f us-east1-b\n",
        )
        .expect("the lender hands over");
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert!(
            !lent_file(&dir).contains("offload-1a2b"),
            "a way in another lender's folder named a builder it never lent: {}",
            lent_file(&dir)
        );
    }

    /// The script a switch moves the machine to, its comments alone moved.
    const SWITCHED: &str = "#!/bin/bash\n# The builder, said again.\necho the builder\n";

    /// Keys for the lender in `dir` noting what's trusted, as `lines`
    /// started does.
    fn noting(dir: &tempfile::TempDir) -> HostKeys {
        let state = dir.path().join("state");
        fs::create_dir_all(&state).expect("the state folder");
        HostKeys::new(dir.path().join("config")).noting(state)
    }

    /// Switches the machine in `dir` to `script`, at a store path of its
    /// own, and starts `lines` again on it: the keys it starts with.
    fn switched_to(dir: &tempfile::TempDir, settings: &mut Settings, script: &str) -> HostKeys {
        let path = dir.path().join("startup-script-switched");
        fs::write(&path, script).expect("the new script");
        settings.startup_script = Some(path);
        let mut keys = noting(dir);
        keys.after_start(settings, carry::now());
        keys
    }

    /// Writes `script` as the one the cloud says offload-1a2b runs.
    fn running_in(dir: &Path, script: &str) {
        let path = dir.join("instance.json");
        let mut described: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("the instance"))
                .expect("the instance, as JSON");
        for item in described["metadata"]["items"]
            .as_array_mut()
            .expect("its metadata")
        {
            if item["key"] == "startup-script" {
                item["value"] = json!(script);
            }
        }
        fs::write(&path, described.to_string()).expect("the instance, rewritten");
    }

    /// The lender in `dir`, trusted with offload-1a2b, its way held, after
    /// a switch to `script`, once it has handed over to offload-5e6f.
    fn handed_over_after_a_switch_to(
        script: &str,
    ) -> (tempfile::TempDir, Settings, HostKeys, fs::File) {
        let (dir, mut settings, _) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        let mut keys = noting(&dir);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            named("nix-offload", "offload-1a2b"),
            "the builder wasn't vouched for before the switch"
        );
        let mut keys = switched_to(&dir, &mut settings, script);
        copy_once(&settings, &mut keys);
        assert_eq!(
            (lent_file(&dir), lent_to_root(&dir)),
            (String::new(), String::new()),
            "a builder trusted before the switch was lent anew"
        );
        let held = way_held(&dir, "offload-1a2b");
        fs::write(
            dir.path().join("from/instance"),
            "offload-5e6f us-east1-b\n",
        )
        .expect("the lender hands over");
        copy_once(&settings, &mut keys);
        (dir, settings, keys, held)
    }

    // The builder made after the switch is described as running the old
    // script too, so it's refused: only what root trusted before is
    // carried, and only for its way.
    #[test]
    fn a_builder_trusted_before_a_switch_brings_back_through_its_way_alone() {
        let (dir, _settings, _keys, _held) = handed_over_after_a_switch_to(SWITCHED);
        assert_eq!(
            lent_file(&dir),
            named("nix-offload", "offload-1a2b"),
            "a builder trusted before the switch wasn't named for its way, or one made after \
             it on the old script was"
        );
        assert_eq!(
            lent_to_root(&dir),
            "",
            "root's machines name a builder on the old script"
        );
    }

    // Both halves, so the revoking one can't pass by naming nothing after
    // any hand-over.
    #[test]
    fn a_builder_trusted_before_a_revoking_switch_is_never_named() {
        let (dir, ..) = handed_over_after_a_switch_to(SWITCHED);
        assert_eq!(
            lent_file(&dir),
            named("nix-offload", "offload-1a2b"),
            "a switch moving only comments didn't carry the builder over"
        );
        let moved = "#!/bin/bash\n# The builder.\necho the new builder\n";
        let (dir, ..) = handed_over_after_a_switch_to(moved);
        assert_eq!(
            lent_file(&dir),
            "",
            "a switch changing a line that runs carried a builder over"
        );
    }

    // Round -000015's A: a lender adopting the builder its last run left
    // names it still, and it's carried as one handed over from.
    #[test]
    fn a_carried_builder_its_lender_names_still_is_in_the_lent_file_alone() {
        let (dir, mut settings, _) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        let mut keys = noting(&dir);
        copy_once(&settings, &mut keys);
        let mut keys = switched_to(&dir, &mut settings, SWITCHED);
        let _held = way_held(&dir, "offload-1a2b");
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            named("nix-offload", "offload-1a2b"),
            "a carried builder its lender names still wasn't named for its way"
        );
        assert_eq!(
            lent_to_root(&dir),
            "",
            "root's machines name a carried builder"
        );
    }

    // Round -000015's B: a carry that lapses is dropped from its last
    // second, not at the builder's next ask.
    #[test]
    fn a_lapsed_carry_is_named_nowhere_before_its_builder_is_asked_again() {
        let (dir, settings, mut keys, _held) = handed_over_after_a_switch_to(SWITCHED);
        let carried = keys.carried.as_mut().expect("what's carried");
        carried.switched -= carry::CARRIED_FOR.as_secs();
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            "",
            "a carried builder was named past its hours until its next ask"
        );
    }

    // Round -000015's F7: the lender's lines going leaves the builder it
    // handed over from to bring back what it built.
    #[test]
    fn a_carried_builder_is_named_when_no_line_names_its_lender() {
        let (dir, settings, mut keys, _held) = handed_over_after_a_switch_to(SWITCHED);
        fs::write(dir.path().join("from/machines"), "").expect("no line");
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            named("nix-offload", "offload-1a2b"),
            "a carried builder wasn't named once no line named its lender"
        );
    }

    // Round -000015's F: one refused since the switch stays refused when
    // lines starts again on the same script, though the cloud says it
    // runs the script it was trusted on once more.
    #[test]
    fn a_carried_builder_refused_since_isnt_brought_back_by_a_start_again() {
        let (dir, settings, mut keys, _held) = handed_over_after_a_switch_to(SWITCHED);
        let described = dir.path().join("instance.json");
        let trusted = fs::read_to_string(&described).expect("the instance");
        running_in(
            dir.path(),
            "#!/bin/bash\n# An older builder.\necho the builder\n",
        );
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(lent_file(&dir), "", "the refused builder was named");
        fs::write(&described, trusted).expect("the script it was trusted on");
        let mut keys = noting(&dir);
        keys.after_start(&settings, carry::now());
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            "",
            "a start again brought back a carried builder refused since the switch"
        );
    }

    // Round -000015's B: a note that can't be written forgets the one
    // before, so a switch carries none rather than what it said.
    #[test]
    fn a_note_that_cant_be_written_leaves_none_to_carry() {
        let (dir, settings, _) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        let mut keys = noting(&dir);
        copy_once(&settings, &mut keys);
        let note = dir.path().join("state").join(carry::TRUSTING);
        assert!(note.exists(), "what root trusts wasn't noted");
        // The draft a note goes through can't be written where a folder is.
        fs::create_dir(note.with_extension("draft")).expect("a folder in the draft's way");
        let mut keys = noting(&dir);
        copy_once(&settings, &mut keys);
        assert!(
            !note.exists(),
            "the note before stood once a newer one couldn't be written"
        );
        // Round -000028's A: what was noted last goes with its note, so
        // the set it named, trusted again, is noted anew.
        let mut keys = noting(&dir);
        keys.noted = Some(gone());
        copy_once(&settings, &mut keys);
        assert!(
            keys.noted.is_none(),
            "what was noted last stood once its note couldn't be written"
        );
    }

    /// What was noted last, as a set no run trusts now: so a pass notes
    /// anew, rather than finding what it trusts noted already.
    fn gone() -> Vec<Kept> {
        vec![Kept {
            name: "offload-gone".to_owned(),
            zone: "us-east1-b".to_owned(),
            lender: PathBuf::new(),
            named: String::new(),
            wanted: Vec::new(),
            started: String::new(),
            marks: String::new(),
            reread: false,
        }]
    }

    // Round -000003's B and C: a script that can't be read forgets what was
    // noted with the note, so the same set is noted anew once it reads, and
    // is said each time it fails, not only the first.
    #[test]
    fn a_script_that_cant_be_read_leaves_none_to_carry_until_it_reads() {
        let (dir, mut settings, _) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        let mut keys = noting(&dir);
        copy_once(&settings, &mut keys);
        let note = dir.path().join("state").join(carry::TRUSTING);
        assert!(note.exists(), "what root trusts wasn't noted");
        let script = settings.startup_script.clone();
        settings.startup_script = Some(dir.path().join("no-script"));
        // A set trusted unchanged is noted already, and its script not read,
        // so the set changes while the script can't be read, and is the
        // same again once it can: noted still, it wouldn't be noted anew.
        let spoil = |keys: &mut HostKeys, spoiled: bool| {
            for asked in keys.asked.values_mut() {
                asked.spoiled = spoiled;
            }
        };
        spoil(&mut keys, true);
        keys.note(&settings);
        assert!(
            !note.exists(),
            "the note stood once its script couldn't be read"
        );
        assert!(keys.noted.is_none(), "what was noted last stood");
        assert!(
            keys.said.contains_key("noting"),
            "the unread script wasn't said"
        );
        settings.startup_script = script;
        spoil(&mut keys, false);
        keys.note(&settings);
        assert!(
            note.exists(),
            "the same set wasn't noted anew once its script read"
        );
        assert!(
            !keys.said.contains_key("noting"),
            "a failure said before stood once the note was written"
        );
    }

    // Round -000028's E: a run pinning no script forgets the note of the
    // last, so a switch back to it carries nothing from two switches before.
    #[test]
    fn a_run_pinning_no_script_leaves_none_to_carry() {
        let (dir, mut settings, _) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        let mut keys = noting(&dir);
        copy_once(&settings, &mut keys);
        let note = dir.path().join("state").join(carry::TRUSTING);
        assert!(note.exists(), "what root trusts wasn't noted");
        settings.startup_script = None;
        copy_once(&settings, &mut keys);
        assert!(
            !note.exists(),
            "the note of the last script stood through a run pinning none"
        );
        assert!(keys.noted.is_none(), "what was noted last stood");
    }

    #[test]
    fn a_carried_builder_on_another_script_or_past_its_hours_is_refused() {
        let (dir, settings, mut keys, _held) = handed_over_after_a_switch_to(SWITCHED);
        running_in(
            dir.path(),
            "#!/bin/bash\n# An older builder.\necho the builder\n",
        );
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            "",
            "a carried builder running a script but the one it was trusted on was named"
        );
        let (dir, settings, mut keys, _held) = handed_over_after_a_switch_to(SWITCHED);
        let carried = keys.carried.as_mut().expect("what's carried");
        carried.switched -= carry::CARRIED_FOR.as_secs();
        due(&mut keys);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            "",
            "a carried builder was named past its hours"
        );
    }

    /// Settings beside [`lender`]'s for a second lender, `vm`, in a folder
    /// of its own, lending instance offload-3c4d through `ssh-ng://hook@
    /// nix-offload-vm`, whose line only its own files carry.
    fn beside(dir: &tempfile::TempDir, settings: &mut Settings) -> String {
        let uri = "ssh-ng://hook@nix-offload-vm?compress=true";
        let vm = dir.path().join("vm");
        fs::create_dir(&vm).expect("the second lender's folder");
        fs::write(vm.join("token"), "ya29.a0-x_y\n").expect("its token");
        fs::write(vm.join("instance"), "offload-3c4d us-east1-b\n").expect("its instance");
        fs::write(vm.join("machines"), format!("{}\n", line(uri, KEY, HOST)))
            .expect("its machines");
        settings.lent.push(Lent {
            uri: uri.to_owned(),
            instance: vm.join("instance"),
            token: vm.join("token"),
        });
        uri.to_owned()
    }

    #[test]
    fn a_builder_only_its_own_lender_names_is_in_the_lent_file_alone() {
        let (dir, mut settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        fs::write(dir.path().join("from/instance"), "\n").expect("nothing lent first");
        fs::write(dir.path().join("from/machines"), "").expect("no line first");
        beside(&dir, &mut settings);
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            named("nix-offload-vm", "offload-3c4d"),
            "the lent file doesn't name the builder only its lender's files name"
        );
        assert_eq!(
            lent_to_root(&dir),
            "",
            "root was given a builder its files don't name"
        );
    }

    #[test]
    fn a_builder_only_the_lent_file_names_is_asked_of_less_often_while_vouched_for() {
        let now = Instant::now();
        let vouched = Asked {
            at: Some(now),
            vouched: Some(now),
            ..Asked::default()
        };
        assert_eq!(
            vouched.every(true),
            ASK_LENT,
            "a lent-only builder was asked of as often"
        );
        assert_eq!(
            vouched.every(false),
            ASK_AGAIN,
            "a builder root reads was asked of less"
        );
        let unheard = Asked {
            at: Some(now),
            vouched: now.checked_sub(Duration::from_secs(40)),
            ..Asked::default()
        };
        assert_eq!(
            unheard.every(true),
            ASK_AGAIN,
            "a lent-only builder the cloud didn't answer for waited to be asked again"
        );
    }

    #[test]
    fn what_the_cloud_vouched_for_stands_longer_for_a_builder_only_the_lent_file_names() {
        let (dir, mut settings, mut keys) = lender(&format!("{IMAGES}debian-12-bookworm-v1"));
        fs::write(dir.path().join("from/instance"), "\n").expect("nothing lent first");
        fs::write(dir.path().join("from/machines"), "").expect("no line first");
        beside(&dir, &mut settings);
        copy_once(&settings, &mut keys);
        for asked in keys.asked.values_mut() {
            asked.vouched = Instant::now().checked_sub(STANDS + Duration::from_secs(60));
            asked.at = None;
        }
        fs::write(dir.path().join("unreachable"), "").expect("the network down");
        copy_once(&settings, &mut keys);
        assert_eq!(
            lent_file(&dir),
            named("nix-offload-vm", "offload-3c4d"),
            "a lent-only builder was dropped for one call lost"
        );
    }

    #[test]
    fn a_lent_line_is_made_only_of_plain_words_and_an_ed25519_key() {
        let uri = "ssh-ng://hook@nix-offload-vm-3?compress=true";
        assert_eq!(
            lent_line(uri, "offload-3c4d", HOST),
            Some(named("nix-offload-vm-3", "offload-3c4d")),
            "a lent line was misread"
        );
        let rsa = "c3NoLXJzYSBBQUFBQjNOemFDMXljMkVBQUFBREFRQUI=";
        assert_eq!(
            lent_line(uri, "offload-3c4d", rsa),
            None,
            "an RSA key was named"
        );
        assert_eq!(
            lent_line(uri, "offload 3c4d", HOST),
            None,
            "an instance of two words was named"
        );
    }

    #[test]
    fn settings_are_read_from_json() {
        let text = r#"{"from":"/run/nix-offload","into":"/run/nix-offload-lines","files":["machines"],
            "forAnyWork":"machines","key":"/etc/nix/offload_ed25519","standing":[
                {"uri":"u","key":"k","hostKey":"h","systems":["x86_64-linux"],"maxJobs":4},
                {"uri":"v","key":"k","hostKey":"h","systems":["aarch64-linux"],"maxJobs":null}],
            "lent":[{"uri":"l","instance":"/run/nix-offload/instance","token":"/run/nix-offload/token"}],
            "project":"p","prefix":"offload-","zones":["z"],"gcloud":"/bin/gcloud",
            "startupScript":"/etc/startup","hookKey":"/etc/nix/offload_ed25519.pub",
            "images":["i"]}"#;
        let read = settings(text).expect("the settings");
        assert_eq!(
            read.lent[0].token,
            PathBuf::from("/run/nix-offload/token"),
            "the token's path was misread"
        );
        assert_eq!(
            read.standing[0].host_key, "h",
            "the standing host key was misread"
        );
        assert_eq!(
            (&read.standing[0].systems, read.standing[0].max_jobs),
            (&Some(vec!["x86_64-linux".to_owned()]), Some(4)),
            "what a standing builder may build was misread"
        );
        assert_eq!(
            read.standing[1].max_jobs, None,
            "a standing builder with no count was held to one"
        );
        let unpinned = text.replacen(r#""systems":["x86_64-linux"],"#, "", 1);
        assert!(
            settings(&unpinned).is_err(),
            "a standing builder with no systems was taken"
        );
        let negative = text.replacen(r#""maxJobs":4"#, r#""maxJobs":-1"#, 1);
        assert!(
            settings(&negative).is_err(),
            "a standing builder of -1 jobs was taken"
        );
        assert_eq!(
            read.for_any_work, "machines",
            "the list for any work was misread"
        );
        let elsewhere = text.replacen(r#""forAnyWork":"machines""#, r#""forAnyWork":"m""#, 1);
        assert!(
            settings(&elsewhere).is_err(),
            "a list for any work outside the files was taken, though it would go uncopied"
        );
        for path in [
            "../lender",
            "a/b",
            "..",
            ".",
            "",
            "a;b",
            "a#b",
            "a b",
            LENT,
            "machines.draft",
            "a.b",
        ] {
            let outside = text
                .replacen(
                    r#""files":["machines"]"#,
                    &format!(r#""files":["{path}"]"#),
                    1,
                )
                .replacen(
                    r#""forAnyWork":"machines""#,
                    &format!(r#""forAnyWork":"{path}""#),
                    1,
                );
            assert_eq!(
                settings(&outside).err(),
                Some(format!(
                    "files names {path:?}, which isn't a plain file name"
                )),
                "a list named {path:?}, not a plain file's name, was taken"
            );
        }
        let unnamed = text.replacen(r#""forAnyWork":"machines","#, "", 1);
        assert_eq!(
            settings(&unnamed).err().as_deref(),
            Some("forAnyWork is missing"),
            "settings naming no list for any work were taken, or refused for another reason"
        );
        assert_eq!(
            (read.startup_script, read.hook_key, read.images),
            (
                Some(PathBuf::from("/etc/startup")),
                PathBuf::from("/etc/nix/offload_ed25519.pub"),
                vec!["i".to_owned()]
            ),
            "what a lent builder is pinned to was misread"
        );
        assert!(settings("{}").is_err(), "empty settings were taken");
    }

    #[test]
    fn a_lenders_instance_file_that_isnt_a_plain_file_names_no_builder() {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let dir = tempfile::tempdir().expect("a folder");
        let at = |name: &str| dir.path().join(name);
        fs::write(at("instance"), "lend-1 us-central1-a\n").expect("an instance file");
        assert_eq!(lenders_word(&at("instance")), "lend-1 us-central1-a\n");
        std::os::unix::fs::symlink(at("instance"), at("linked")).expect("a link");
        let pipe = std::ffi::CString::new(at("pipe").as_os_str().as_encoded_bytes())
            .expect("a path without a NUL");
        // SAFETY: the path is a NUL-ended string that outlives the call.
        let made = unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) };
        assert_eq!(made, 0, "the pipe wasn't made");
        // The pipe holds a name, as a planted one would, so only its not
        // being a plain file keeps it from being read as the lender's word;
        // opening it to read and write never waits, here or on a Mac.
        let mut holding = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(at("pipe"))
            .expect("the pipe opened to write into");
        holding
            .write_all(b"lend-9 us-central1-a\n")
            .expect("a name written into the pipe");
        // Asked on a thread, so a read held up by the pipe fails the test
        // rather than hanging it.
        let (said, heard) = std::sync::mpsc::channel();
        let (linked, piped) = (at("linked"), at("pipe"));
        std::thread::spawn(move || {
            let _ = said.send((lenders_word(&linked), lenders_word(&piped)));
        });
        let words = heard
            .recv_timeout(Duration::from_secs(10))
            .expect("reading the instance file waited on the pipe");
        assert_eq!(
            words,
            (String::new(), String::new()),
            "a link or a pipe was read as the lender's instance file"
        );
        drop(holding);
    }

    /// Makes a pipe at `path`.
    fn pipe_at(path: &Path) {
        let pipe = std::ffi::CString::new(path.as_os_str().as_encoded_bytes())
            .expect("a path without a NUL");
        // SAFETY: the path is a NUL-ended string that outlives the call.
        let made = unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) };
        assert_eq!(made, 0, "the pipe wasn't made");
    }

    // Each guard on its own: a pipe nothing writes to would hold a plain
    // open up for good, which only opening without waiting stops; and a
    // pipe whose writer wrote a name and closed reads to its end like a
    // file, which only its not being a plain file stops.
    #[test]
    fn a_pipe_nothing_writes_to_or_whose_writer_closed_names_no_builder() {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let dir = tempfile::tempdir().expect("a folder");
        let (bare, spoken) = (dir.path().join("bare"), dir.path().join("spoken"));
        pipe_at(&bare);
        pipe_at(&spoken);
        // A reader held open keeps what's written once its writer closes,
        // and lets the writer open without waiting.
        let _reading = fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&spoken)
            .expect("the pipe opened to read");
        let mut writing = fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&spoken)
            .expect("the pipe opened to write");
        writing
            .write_all(b"lend-9 us-central1-a\n")
            .expect("a name written into the pipe");
        drop(writing);
        // Asked on a thread, so an open held up by the pipe fails the test
        // rather than hanging it.
        let (said, heard) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = said.send((lenders_word(&bare), lenders_word(&spoken)));
        });
        let words = heard
            .recv_timeout(Duration::from_secs(10))
            .expect("reading the instance file waited on a pipe nothing writes to");
        assert_eq!(
            words,
            (String::new(), String::new()),
            "a pipe nothing writes to, or one whose writer closed, was read as the lender's word"
        );
    }

    // Round -000020's J: the terms are the one guard that revokes a carry
    // when the builders' place or image moves, so each setting they hold
    // moves them.
    #[test]
    fn the_terms_move_with_each_setting_a_lent_builder_is_held_to() {
        type Moving = fn(&mut Settings);
        let dir = tempfile::tempdir().expect("a folder");
        let given = settings_in(dir.path(), Path::new("gcloud"));
        fs::write(&given.hook_key, ROOT_KEY).expect("the hook key");
        let held = terms(&given);
        let moved: [(&str, Moving); 5] = [
            ("the zones", |moved| {
                moved.zones = vec!["us-central1-a".to_owned()];
            }),
            ("the prefix", |moved| moved.prefix = "lend-".to_owned()),
            ("the project", |moved| moved.project = "b-lab".to_owned()),
            ("the images", |moved| moved.images = vec![IMAGES.to_owned()]),
            ("the hook key", |moved| {
                moved.hook_key = PathBuf::from("/nonexistent");
            }),
        ];
        for (what, move_it) in moved {
            let mut moved = settings_in(dir.path(), Path::new("gcloud"));
            move_it(&mut moved);
            assert_ne!(
                terms(&moved),
                held,
                "moving {what} left the terms as they were"
            );
        }
        assert_eq!(
            terms(&settings_in(dir.path(), Path::new("gcloud"))),
            held,
            "the same settings read as other terms"
        );
    }
}
