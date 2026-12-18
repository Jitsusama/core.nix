//! What the guard keeps between runs: files written whole by rename, so a
//! crash leaves the old file or the new one, each carrying a version and
//! any field a newer guard wrote, so going back a release loses nothing.

use crate::band::Band;
use crate::clock::Awake;
use crate::pass::Learned;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

pub mod paths;

/// The version this guard writes.
pub const VERSION: u32 = 1;

/// The file in a guard's state folder its memory is kept in.
pub const MEMORY: &str = "memory.json";

/// What the guard has learned and when it last did its upkeep.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    #[serde(default = "version")]
    pub version: u32,
    #[serde(default)]
    pub awake: Awake,
    #[serde(default)]
    pub learned: Learned,
    /// When routine upkeep last ran, in wall seconds.
    #[serde(default)]
    pub upkept: Option<f64>,
    /// When the machine could last spare routine work, on the charger,
    /// in wall seconds, or where it never has, when a guard first
    /// looked: what the three days upkeep and the count wait for the
    /// charger are counted from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spare_at: Option<f64>,
    /// When a guard first found `spare_at` dated ahead of the clock,
    /// which the three days are counted from for as long as it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spare_found: Option<f64>,
    /// When an upkeep pass last ended, in wall seconds, which nothing
    /// that makes upkeep due at once forgets: what upkeep's own three
    /// days off the charger are counted from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upkeep_ran: Option<f64>,
    /// What the last step's power kept routine work waiting for, for
    /// the status. Never saved, as a guard started reads it afresh.
    #[serde(skip)]
    pub waits: Option<crate::daemon::Waits>,
    /// Whether the last upkeep kept what only the system daemon could
    /// vouch for and went unheard, so it was due again in minutes; a
    /// second such upkeep in a row counts as done.
    #[serde(default)]
    pub upkeep_unheard: bool,
    /// When the last whole survey ended, in wall seconds, and how long it
    /// walked, which spaces the next on disks no worse than filling.
    #[serde(default)]
    pub surveyed: Option<(f64, f64)>,
    /// How long a pass reaching for the target takes, in seconds,
    /// averaged over recent passes.
    #[serde(default)]
    pub pass_seconds: Option<f64>,
    /// When each source's command last ran, in wall seconds, by name.
    #[serde(default)]
    pub ran: std::collections::BTreeMap<String, f64>,
    /// What each producer's watch said as its command last ran, by name,
    /// so only something new makes it due again.
    #[serde(default)]
    pub said: std::collections::BTreeMap<String, u64>,
    /// When each producer's news last set off a survey that offered it
    /// nothing, by name, in wall seconds: its folder gone, no folder,
    /// kept or holding a keep. What it heard is kept, so it runs once it
    /// can, but heard again only an hour on, as after a run, rather than
    /// surveyed for nothing each minute. Kept, so a guard started
    /// meanwhile waits too.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub unrun: std::collections::BTreeMap<String, f64>,
    /// Why each command its last survey offered nothing didn't run, by
    /// the name its offer goes by: a producer in `unrun`, or one a
    /// whole survey offered nothing, podman's prunes among them, which
    /// isn't rested. The survey's own word, the keep that held it or
    /// what its folder was. What the guard's log said when it last
    /// changed, kept so a guard started meanwhile doesn't say it again,
    /// and so it can be read here once the log is gone; it goes when a
    /// whole or a producers' survey next offers the command, and a
    /// whole survey replaces it with what it finds now. Apart from
    /// `unrun`, so a guard from before it was kept reads that as it did.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub unrun_why: std::collections::BTreeMap<String, String>,
    /// The last run linking the store's identical files that finished.
    #[serde(default)]
    pub deduped: Option<crate::dedupe::Deduped>,
    /// The writers frozen now, kept so the next guard thaws them.
    #[serde(default)]
    pub frozen: Vec<crate::writers::Frozen>,
    /// Writers somebody thawed by hand, by pid and start, never frozen
    /// again while they live.
    #[serde(default)]
    pub spared: Vec<(u32, u64)>,
    /// Writers a failed freeze left running in a scope of their own, or a
    /// freeze was under way for as the guard stopped, by pid and start, with
    /// the wall time of the last try: only these are ever frozen where they
    /// stand, so one thawed stays thawed, and one its unit calls frozen is
    /// taken as frozen.
    #[serde(default)]
    pub unfrozen: Vec<(u32, u64, f64)>,
    /// The frozen writers systemd last didn't say were frozen or not, by
    /// unit, with the monotonic time it was asked and why: each is asked
    /// again a minute on, not at every step, and told of once for each
    /// reason. Never saved, as a guard started asks afresh.
    #[serde(skip)]
    pub unanswered: std::collections::BTreeMap<String, (f64, String)>,
    /// The frozen writers put off while the manager is away, as two asks
    /// before them went unanswered, by unit: each is owed its ask half a
    /// minute on, and told of only once while the manager stays away.
    /// Never saved, as a guard started asks afresh.
    #[serde(skip)]
    pub put_off: std::collections::BTreeMap<String, PutOff>,
    /// The frozen writers whose thaw systemd refused while calling them
    /// frozen still, by unit, with the monotonic time of the last refusal
    /// and how many there have been: one refused twice or more is tried
    /// again a minute on, not at every step. Never saved, as a guard
    /// started tries afresh.
    #[serde(skip)]
    pub thaws_refused: std::collections::BTreeMap<String, (f64, u32)>,
    /// The frozen writers taken with no record that are held on while
    /// a fault of the moment keeps their open files from being read,
    /// by unit, with the wall time that was last said and the
    /// monotonic time the files were last asked for: said as it
    /// begins and a day on, and asked a minute on, not at every
    /// step. Never saved, as a guard started reads afresh.
    #[serde(skip)]
    pub files_unread: std::collections::BTreeMap<String, (f64, f64)>,
    /// The owners the last look found ended, so one ending since makes
    /// upkeep due, even across a restart.
    #[serde(default)]
    pub owners: Option<Owners>,
    /// Each filling or nearly full disk left with nothing to clear twice
    /// running, by where it's mounted, and the wall time its rest ends. A guard
    /// started meanwhile rests it too: on 27 November one restarted by a
    /// switch walked every source again, reading 40 GB in ten minutes to
    /// find the nothing its last pass had found.
    #[serde(default, with = "paths::keys")]
    pub emptied: std::collections::BTreeMap<PathBuf, f64>,
    /// How long each rest kept in `emptied` was, by the same mount, so a
    /// guard started meanwhile takes up no more than was left of it: a wall
    /// clock set back would otherwise leave a minute's rest reading as
    /// hours, holding a filling disk that long. Apart from `emptied`, so a
    /// guard from before it was kept reads that as it always did.
    #[serde(default, with = "paths::keys")]
    pub emptied_for: std::collections::BTreeMap<PathBuf, f64>,
    /// The band each rest kept in `emptied` was given in, by the same
    /// mount, so a guard started meanwhile rests a nearly full disk too: as
    /// filling's, its band's pass ended the rest and walked every source,
    /// about 10 GB a switch on 3 December. Apart from `emptied`, so a
    /// guard from before it was kept reads a rest as filling's.
    ///
    /// Each carries the end of the rest it was kept with, so one a guard
    /// from before it left behind, keeping it unread while it wrote a
    /// later rest's end, is told apart and read as filling's. Each is read
    /// on its own, so a band a newer guard names fails that entry alone,
    /// not the whole memory. Kept under a name of its own, as the guard
    /// before kept bare bands as `emptied_band` and can't read this shape:
    /// going back to it would set aside its whole memory, frozen writers
    /// included.
    #[serde(default, with = "paths::keys")]
    pub emptied_bands: std::collections::BTreeMap<PathBuf, serde_json::Value>,
    /// Whether builds whose owner ended, or that went an hour unused, wait
    /// to be judged on some disk, which goes past a survey's spacing until
    /// a pass there has. Kept, so a guard restarted before a pass judged
    /// them still takes them within a minute rather than after the
    /// spacing's hours; which disks it was isn't, so that guard judges
    /// every disk's again.
    #[serde(default)]
    pub spent_due: bool,
    /// The trees whose owners ended since the last look, whose builds no
    /// pass of their own has judged yet. Kept, so a guard restarted first
    /// still takes them within a minute, as it would have.
    #[serde(
        default,
        with = "paths::each",
        skip_serializing_if = "BTreeSet::is_empty"
    )]
    pub ended: BTreeSet<PathBuf>,
    /// Since when each quest whose README says nothing has, and each
    /// folder of quests that won't list, by its folder, in wall
    /// seconds: its last write as the look that first found it so
    /// saw it, which a later write doesn't move. Kept for the
    /// account, which says a quest unread for more than a day as a
    /// failure, and so a guard started again dates none anew.
    #[serde(
        default,
        with = "paths::keys",
        skip_serializing_if = "std::collections::BTreeMap::is_empty"
    )]
    pub quests_unread: std::collections::BTreeMap<PathBuf, f64>,
    /// Each folder of quests the guard has listed: one that listed
    /// once and isn't there later was lost, as a volume that didn't
    /// mount leaves it, and is held as one that won't list. Kept, so
    /// a guard started with the folder gone knows that it stood.
    #[serde(
        default,
        with = "paths::each",
        skip_serializing_if = "BTreeSet::is_empty"
    )]
    pub quests_listed: BTreeSet<PathBuf>,
    /// When what holds the disks was last measured, how full each disk
    /// was then and how long it took. Kept, so a guard started again waits
    /// for the next measure as the last guard would have: on 3 December
    /// each switch's restart measured anew, reading 24 to 34 GB over 12 to
    /// 30 minutes with the person at the desk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holders_measured: Option<crate::holders::LastMeasure>,
    /// What the guard owes of measuring what holds the disks: since
    /// when a disk was pressed with no whole measure since, whether a
    /// clear asked for one, and when it last said one waits. Kept, so
    /// a disk that filled by day is measured in the measure's hours
    /// though healthy by then, and a guard started again owes, asks
    /// and says as the last would have.
    #[serde(
        default,
        skip_serializing_if = "crate::holders::owed::Owed::is_nothing"
    )]
    pub holders_owed: crate::holders::owed::Owed,
    /// What a newer guard wrote that this one doesn't know.
    #[serde(flatten)]
    pub rest: serde_json::Map<String, serde_json::Value>,
}

impl Default for Memory {
    fn default() -> Self {
        Memory {
            version: VERSION,
            awake: Awake::default(),
            learned: Learned::default(),
            upkept: None,
            spare_at: None,
            spare_found: None,
            upkeep_ran: None,
            waits: None,
            upkeep_unheard: false,
            surveyed: None,
            pass_seconds: None,
            ran: std::collections::BTreeMap::new(),
            said: std::collections::BTreeMap::new(),
            unrun: std::collections::BTreeMap::new(),
            unrun_why: std::collections::BTreeMap::new(),
            deduped: None,
            frozen: Vec::new(),
            spared: Vec::new(),
            unfrozen: Vec::new(),
            unanswered: std::collections::BTreeMap::new(),
            put_off: std::collections::BTreeMap::new(),
            thaws_refused: std::collections::BTreeMap::new(),
            files_unread: std::collections::BTreeMap::new(),
            owners: None,
            emptied: std::collections::BTreeMap::new(),
            emptied_for: std::collections::BTreeMap::new(),
            emptied_bands: std::collections::BTreeMap::new(),
            spent_due: false,
            ended: BTreeSet::new(),
            quests_unread: std::collections::BTreeMap::new(),
            quests_listed: BTreeSet::new(),
            holders_measured: None,
            holders_owed: crate::holders::owed::Owed::default(),
            rest: serde_json::Map::new(),
        }
    }
}

impl Memory {
    /// Keeps `band` as the one the emptied rest on the disk mounted at
    /// `path`, ending at the wall time `until`, was given in.
    pub fn keep_band(&mut self, path: &Path, until: f64, band: Band) {
        // The guard before kept bare bands, tied to no rest, which it would
        // pair with this one's later rests were it brought back.
        self.rest.remove("emptied_band");
        self.emptied_bands.insert(
            path.to_path_buf(),
            serde_json::json!({ "until": until, "band": band }),
        );
    }

    /// The band kept for the emptied rest on the disk mounted at `path`,
    /// when it was kept with the rest `emptied` holds and names a band this
    /// guard knows.
    pub fn kept_band(&self, path: &Path) -> Option<Band> {
        let kept = self.emptied_bands.get(path)?;
        let until = self.emptied.get(path)?;
        // Written and read back exactly, as serde_json's float_roundtrip
        // reads them, so one kept with this rest has its end to the bit.
        if kept.get("until")?.as_f64()?.to_bits() != until.to_bits() {
            return None;
        }
        serde_json::from_value(kept.get("band")?.clone()).ok()
    }
}

/// Where a frozen writer put off while the manager is away stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PutOff {
    /// Owed its ask a minute after this monotonic time, set half a minute
    /// before it was first put off, and asked once it's among the two
    /// owed longest, whatever else goes unanswered, or sooner while a
    /// step has a wait to spare.
    Owed(f64),
    /// Asked since, and told of already.
    Told,
}

/// What has ended, as the guard last saw it: the boot it ran in, the guard
/// it was, and the trees whose builds were spent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Owners {
    pub boot: String,
    #[serde(default, with = "paths::maybe")]
    pub guard: Option<PathBuf>,
    #[serde(with = "paths::each")]
    pub spent: BTreeSet<PathBuf>,
}

pub fn version() -> u32 {
    VERSION
}

/// Writes `value` to `path` whole: to a file in a `.writing` folder beside
/// it, flushed to disk, then renamed over it, and the directory flushed so
/// the rename lasts. The shell watches the folders its status files are in,
/// and a file made, written and renamed there woke it three times a write;
/// made in a folder of its own, only the rename is heard (2026-10-31).
/// The file is its owner's alone: any account may pass through the
/// machine's guard's state folder to read its journal, and nothing else
/// there is theirs to read.
pub fn save<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    write(path, value, 0o600, true)
}

/// Writes `value` to `path` whole, as `save` does, but flushes nothing to
/// disk: the rename outlasts the process that made it, though not the
/// machine, so a record that need only outlive a guard stopped mid-step
/// isn't put off behind the writes of whatever is filling the disk.
pub fn save_unflushed<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    write(path, value, 0o600, false)
}

/// Writes `value` to `path` whole, as `save` does, for anyone to read: a
/// status file, which the desktop and every account's `disk-guard status`
/// read.
pub fn share<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    write(path, value, 0o644, true)
}

/// Writes `value` to `path` whole for anyone to read, as `share` does,
/// but flushes nothing to disk, as `save_unflushed` doesn't: for what
/// the heartbeat's thread keeps, which must never wait on a full disk.
pub fn share_unflushed<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    write(path, value, 0o644, false)
}

/// Makes everything in the state folder `state` its owner's alone but the
/// journal, the disks' count, each disk's least use by day and the
/// store's holders, which every account reads, before the folder lets other accounts through
/// to it: an earlier guard saved under the umask, readable by anyone,
/// which a folder of root's alone hid. A link is left as it is, since
/// its mode means nothing.
pub fn private(state: &Path) -> io::Result<()> {
    for entry in fs::read_dir(state)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let shared = [
            crate::accounting::KEPT,
            crate::accounting::KEPT_WHOLE,
            crate::least::FILE,
            crate::written::FILE,
            crate::store_kept::FILE,
        ];
        if name.starts_with("journal.jsonl") {
            continue;
        }
        let kind = entry.file_type()?;
        let mode = if kind.is_dir() {
            0o700
        } else if !kind.is_file() {
            continue;
        } else if shared.contains(&&*name) {
            // Made every account's again, not left as found: a guard
            // from before the file was shared, run over this folder
            // since, made it its owner's alone. Set by the name, a
            // moment after its kind was read: only this folder's
            // owner makes or renames an entry here, the machine's
            // folder being root's, so none aims the name elsewhere
            // between the two. A folder others may write to would
            // need the file's own handle for this.
            0o644
        } else {
            0o600
        };
        fs::set_permissions(entry.path(), fs::Permissions::from_mode(mode))?;
    }
    Ok(())
}

/// Writes `text` to `path` whole, as `save` writes a value: for a file
/// kept as lines, begun again in one step, so whoever reads it finds the
/// lines before or the first line of those after, never a file cut
/// between the two.
pub fn save_text(path: &Path, text: &[u8]) -> io::Result<()> {
    write_text(path, text, 0o600, true)
}

fn write<T: Serialize>(path: &Path, value: &T, mode: u32, flushed: bool) -> io::Result<()> {
    let text = serde_json::to_vec(value).map_err(io::Error::other)?;
    write_text(path, &text, mode, flushed)
}

fn write_text(path: &Path, text: &[u8], mode: u32, flushed: bool) -> io::Result<()> {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "no file to save to",
        ));
    };
    // Named for the process, since a command and the daemon both write
    // the status file, and one's rename must never take the other's
    // half-written file.
    let mut beside = std::ffi::OsString::from(name);
    beside.push(format!(".{}.new", std::process::id()));
    let writing = dir.join(".writing");
    fs::create_dir_all(&writing)?;
    let beside = writing.join(beside);
    let written = || -> io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(mode)
            .open(&beside)?;
        file.write_all(text)?;
        if flushed {
            file.sync_all()?;
        }
        drop(file);
        fs::rename(&beside, path)
    };
    written().inspect_err(|_| {
        // A folder with no room left refuses part way through, and the
        // part written held the room each later write there needed. One
        // that won't go is left for the next write to begin over: the
        // failure said is the write's.
        let _ = fs::remove_file(&beside);
    })?;
    if flushed {
        fs::File::open(dir)?.sync_all()?;
    }
    Ok(())
}

/// Clears from `folder` what a writer that ended part way through a
/// write left there: a writer killed mid-write leaves its file under
/// its own process's name, which no later writer begins over, and a
/// folder that lasts the boot kept each until the next. One named for
/// a process still running may be a write under way, so it stays.
pub fn forget_part_written(folder: &Path) {
    // A folder never written in, or one that won't list, has nothing
    // this can clear: a write there makes it or says why it can't.
    let Ok(entries) = fs::read_dir(folder.join(".writing")) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        let writer = name
            .to_str()
            .and_then(|name| name.strip_suffix(".new"))
            .and_then(|name| name.rsplit_once('.'))
            .and_then(|(_, pid)| pid.parse::<libc::pid_t>().ok())
            .filter(|pid| *pid > 0);
        if writer.is_some_and(ended) {
            // One that won't go only stays as it was.
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Whether no process `pid` runs, one this account can't signal
/// counting as running.
fn ended(pid: libc::pid_t) -> bool {
    // SAFETY: signal 0 is sent to nobody; it only asks whether the
    // process is there.
    let asked = unsafe { libc::kill(pid, 0) };
    asked != 0 && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

/// Reads what `path` holds, or nothing when there's no file. A file that
/// won't read is an error, for the caller to set aside.
pub fn load<T: DeserializeOwned>(path: &Path) -> io::Result<Option<T>> {
    let text = match fs::read(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    serde_json::from_slice(&text)
        .map(Some)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}
