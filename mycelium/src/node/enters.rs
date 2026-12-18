//! Whether the account a fence's launcher runs what the node starts as
//! can enter the folder it begins in. A worker machine's node runs as one
//! account and its sessions and runs as another (`worker`), so a folder
//! the node finds, such as its own home, may be one that account can't
//! reach: begun there, pi can't start its shell, and fails each minute
//! with nothing saying why. The node judges each such folder for that
//! account first, as the kernel would, and refuses it plainly.

use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::{Shared, refused};
use crate::hold::start;
use crate::store::Store;
use crate::wire::By;

/// Where the machine keeps its accounts, and its groups with their
/// members.
const ACCOUNTS: &str = "/etc/passwd";
const GROUPS: &str = "/etc/group";

/// What a machine, named before it, answers a start or a run it won't
/// begin in a folder its launcher's account can't enter, or in one its
/// own can't, or a run in what is no folder, the folder after it
/// ([`Account::refusal`], [`held_refusal`], `run_stands_in`).
pub(super) const CANT_BEGIN_IN: &str = " can't begin this in ";

/// The home the machine's records give account `uid`: none where they
/// can't be read, don't hold it, or name no home for it.
pub(super) fn home_of(uid: u32) -> Option<PathBuf> {
    home_in(uid, &fs::read_to_string(ACCOUNTS).ok()?)
}

/// The home `accounts`, read as `/etc/passwd` is, gives account `uid`.
fn home_in(uid: u32, accounts: &str) -> Option<PathBuf> {
    accounts.lines().find_map(|line| {
        let fields: Vec<&str> = line.split(':').collect();
        let said = fields.get(2)?.parse::<u32>().ok()?;
        let home = fields.get(5).filter(|home| !home.is_empty())?;
        (said == uid).then(|| PathBuf::from(*home))
    })
}

/// The first folder from `/` down to `folder`, as it is named, that the
/// node's own account can't enter: none where it enters each, or where
/// one isn't there, which is another refusal's to say. A start's holder
/// runs as this account and stands in the start's folder before any
/// launcher runs, so one it can't enter fails as it begins. The kernel
/// is asked, for this process, so a list of who may enter a folder
/// counts as its bits do: a worker machine opens its worker's home to
/// the node by such a list.
pub(super) fn bars_the_node(folder: &Path) -> Option<PathBuf> {
    let mut way: Vec<&Path> = folder.ancestors().collect();
    way.reverse();
    way.into_iter()
        .find(|each| {
            rustix::fs::access(*each, rustix::fs::Access::EXEC_OK) == Err(rustix::io::Errno::ACCESS)
        })
        .map(Path::to_owned)
}

/// What `machine` answers a start it won't hold in `folder`, since
/// `barred` stops the node's own account, which its holder runs as, on
/// its way there.
pub(super) fn held_refusal(machine: &str, folder: &Path, barred: &Path) -> String {
    barred_refusal(machine, folder, barred, Begin::Start)
}

/// What `why` comes to, the refusal of the start that begins a
/// session again in `folder` on `machine`, this one, after a boot or
/// at a regrow: said back as it is where it lasts as long as this
/// boot, since the machine has no such folder, which no later ask
/// mends; else an error, a refusal that may pass while the boot
/// lasts. That is any other, as it is: no machine takes it now, the
/// hour's limits on agents' starts hold it, a start of it is still
/// going, or this node couldn't start what holds it. And it is one
/// for a folder the machine is said not to have that a folder on the
/// way there closes to the node's own account: a start counts a
/// folder its node can't look at as none
/// ([`start::begins_strictly`]), but one only closed may be opened,
/// so it is said as closed ([`Begin::Again`]), behind whatever the
/// refusal opened with.
///
/// # Errors
///
/// The refusal that may pass, in the words its line keeps.
pub(super) fn lasts(why: String, machine: &str, folder: &Path) -> Result<String, String> {
    let lacking = start::no_folder(machine, folder);
    let wraps = |before: &&str| before.is_empty() || before.ends_with(": ");
    let Some(before) = why.strip_suffix(lacking.as_str()).filter(wraps) else {
        return Err(why);
    };
    // Where the folder itself is the first that stops the node, it
    // could be looked at from the one above, so it is truly none.
    let Some(barred) = bars_the_node(folder).filter(|barred| barred != folder) else {
        return Ok(why);
    };
    let closed = barred_refusal(machine, folder, &barred, Begin::Again);
    Err(format!("{before}{closed}"))
}

/// What a machine won't begin in a folder an account can't enter: a
/// run, which may name a folder every account can enter, a start,
/// which names the folder its work lies in, or a session its node
/// begins again of itself, after a boot or at a regrow, whose asker
/// names no folder.
#[derive(Clone, Copy)]
pub(super) enum Begin {
    Run,
    Start,
    Again,
}

impl Begin {
    /// How the refusal of what `machine` won't begin ends, `barred`
    /// stopping an account on its way: for a run, on the call that
    /// works whether it named a folder or none; for a start, on what
    /// it may name, then on what mends it where that is nothing,
    /// whose that is and who is told ([`crate::acts::TELLS`]); for a
    /// session begun again, on that alone, since nothing it could
    /// ask again names a folder. The account is the node's own
    /// `too`, beside the launcher's, where it is the one stopped.
    fn mends(self, machine: &str, barred: &Path, too: &str) -> String {
        // One piece for both, so the two can't come to differ.
        let opened = format!(
            "opened to that account on {machine}, which is for whoever keeps {machine} to \
             bring about: {}",
            crate::acts::TELLS
        );
        let barred = barred.display();
        match self {
            Self::Run => format!(
                "ask again naming a folder that account can enter{too}: --folder /var/empty \
                 names one"
            ),
            Self::Start => format!(
                "ask again naming a folder that account can enter{too}. Where the work lies \
                 in none, or the start named none and {machine} chose this one, what mends it \
                 is {barred} {opened}"
            ),
            Self::Again => format!("it is begun once {barred} is {opened}"),
        }
    }
}

/// What `machine` answers what it won't begin in `folder`, since
/// `barred` stops the node's own account on its way there: a start,
/// which its node holds, or a run, which it starts, as `begin` says.
fn barred_refusal(machine: &str, folder: &Path, barred: &Path, begin: Begin) -> String {
    let does = match begin {
        Begin::Run => "starts",
        Begin::Start | Begin::Again => "holds",
    };
    let uid = rustix::process::geteuid().as_raw();
    let account = match Account::of(uid).and_then(|own| own.name) {
        Some(name) => format!("{uid} ({name})"),
        None => uid.to_string(),
    };
    format!(
        "{machine}{CANT_BEGIN_IN}{}, since its node {does} it as account {account}, which \
         can't enter {}; {}",
        folder.display(),
        barred.display(),
        begin.mends(machine, barred, " too")
    )
}

/// `folder`, where a run on `machine` begins, as one its node can
/// start the run in. The node starts a run's process itself, as its
/// own account, standing in that folder, whatever account a launcher
/// then runs it as: so one its own account can't enter, or that is no
/// folder, is refused before anything runs, since a run taken there
/// ends in the kernel's words alone, which name no folder that works.
/// A file standing at its name answers the kernel as a closed folder
/// does, and is said for what it is: no folder.
fn run_stands_in(machine: &str, folder: PathBuf) -> Result<PathBuf, String> {
    let barred = bars_the_node(&folder).filter(|barred| *barred != folder || folder.is_dir());
    if let Some(barred) = barred {
        return Err(barred_refusal(machine, &folder, &barred, Begin::Run));
    }
    if !folder.is_dir() {
        return Err(format!(
            "{machine}{CANT_BEGIN_IN}{}, which is no folder there; ask again naming a folder \
             that is: --folder /var/empty names one",
            folder.display()
        ));
    }
    Ok(folder)
}

/// An account, as the kernel judges it entering a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Account {
    /// Its number.
    uid: u32,
    /// Its name, where the machine's records name it.
    name: Option<String>,
    /// Its groups: its primary group and every group naming it a member.
    groups: Vec<u32>,
}

/// A folder, as an account entering it is judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Folder {
    /// Its permission bits.
    mode: u32,
    /// The account that owns it.
    owner: u32,
    /// Its group.
    group: u32,
}

impl Folder {
    fn of(metadata: &fs::Metadata) -> Self {
        Self {
            mode: metadata.mode(),
            owner: metadata.uid(),
            group: metadata.gid(),
        }
    }
}

impl Account {
    /// Account `uid`, with its groups: the node's own process's where it
    /// is the node's own account, and otherwise as the machine's records
    /// say, its primary group and every group naming it. None where those
    /// records can't be read or don't hold it, since its groups are then
    /// unknown and it may enter by one of them.
    pub(super) fn of(uid: u32) -> Option<Self> {
        let accounts = fs::read_to_string(ACCOUNTS);
        if uid == rustix::process::geteuid().as_raw() {
            let name = accounts
                .ok()
                .and_then(|accounts| Self::recorded(uid, &accounts, "").and_then(|own| own.name));
            let mut groups = rustix::process::getgroups().ok()?;
            groups.push(rustix::process::getegid());
            return Some(Self {
                uid,
                name,
                groups: groups.into_iter().map(rustix::fs::Gid::as_raw).collect(),
            });
        }
        Self::recorded(uid, &accounts.ok()?, &fs::read_to_string(GROUPS).ok()?)
    }

    /// Account `uid` as `accounts`, read as `/etc/passwd` is, and
    /// `groups`, read as `/etc/group` is, hold it; none where `accounts`
    /// has no line for it.
    fn recorded(uid: u32, accounts: &str, groups: &str) -> Option<Self> {
        let (name, primary) = accounts.lines().find_map(|line| {
            let mut fields = line.split(':');
            let name = fields.next()?;
            let said = fields.nth(1)?.parse::<u32>().ok()?;
            let primary = fields.next()?.parse::<u32>().ok()?;
            (said == uid).then(|| (name.to_owned(), primary))
        })?;
        let mut held = vec![primary];
        held.extend(groups.lines().filter_map(|line| {
            let mut fields = line.split(':');
            let gid = fields.nth(2)?.parse::<u32>().ok()?;
            let members = fields.next()?;
            members
                .split(',')
                .any(|member| member == name)
                .then_some(gid)
        }));
        Some(Self {
            uid,
            name: Some(name),
            groups: held,
        })
    }

    /// Whether it may search `folder`, so pass through it or begin there:
    /// by its owner's bits where it owns it, else by its group's where
    /// the folder's group is one of its own, else by everyone's. The
    /// system's account searches any.
    fn searches(&self, folder: Folder) -> bool {
        let bit = if folder.owner == self.uid {
            0o100
        } else if self.groups.contains(&folder.group) {
            0o010
        } else {
            0o001
        };
        self.uid == 0 || folder.mode & bit != 0
    }

    /// The first folder from `/` down to `folder` itself, as its path
    /// resolves now, that it can't search, so can't begin in `folder`;
    /// none where it can, or where the node can't look at one of them,
    /// since then nothing says it can't.
    pub(super) fn first_barred(&self, folder: &Path) -> Option<PathBuf> {
        let resolved = folder.canonicalize().ok()?;
        self.barred_on(&resolved, |each| {
            fs::metadata(each).map(|kept| Folder::of(&kept))
        })
    }

    /// As [`Self::first_barred`], for `folder` resolved already, each
    /// folder on its way as `look` finds it.
    fn barred_on(
        &self,
        folder: &Path,
        look: impl Fn(&Path) -> io::Result<Folder>,
    ) -> Option<PathBuf> {
        let mut way: Vec<&Path> = folder.ancestors().collect();
        way.reverse();
        for each in way {
            if !self.searches(look(each).ok()?) {
                return Some(each.to_owned());
            }
        }
        None
    }

    /// What `machine` answers a start or a run, as `begin` says, that
    /// it won't begin in `folder`, since `barred` stops this account,
    /// which its launcher runs it as, on its way there.
    pub(super) fn refusal(
        &self,
        machine: &str,
        folder: &Path,
        barred: &Path,
        begin: Begin,
    ) -> String {
        format!(
            "{}; {}",
            self.stopped(machine, folder, barred),
            begin.mends(machine, barred, "")
        )
    }

    /// How both of its refusals open: the folder `machine` won't begin
    /// in, this account, and `barred`, which stops it on its way there.
    fn stopped(&self, machine: &str, folder: &Path, barred: &Path) -> String {
        let account = match &self.name {
            Some(name) => format!("{} ({name})", self.uid),
            None => self.uid.to_string(),
        };
        format!(
            "{machine}{CANT_BEGIN_IN}{}, since its launcher runs it as account {account}, which \
             can't enter {}",
            folder.display(),
            barred.display()
        )
    }

    /// What `machine` answers a run a machine beside handed on that it
    /// won't begin in `folder`, the scratch it chose for that run, since
    /// `barred` stops this account on its way there. Such a run may name
    /// no folder, so [`Self::refusal`]'s ending would send its asker to
    /// a call that is refused: this one says that no ask mends it, what
    /// does and whose that is, and what a session that meets it does.
    fn handed_on_refusal(&self, machine: &str, folder: &Path, barred: &Path) -> String {
        format!(
            "{}; a run handed on from a machine beside names no folder, so asking again mends \
             nothing: what does is {} opened to that account on {machine}, which is for \
             whoever keeps {machine} to bring about: {}",
            self.stopped(machine, folder, barred),
            barred.display(),
            crate::acts::TELLS
        )
    }
}

impl<S: Store> Shared<S> {
    /// The folder a run `by` asks begins in here, whose home is `home`:
    /// the one it `named`, else the `temporary` one it is told, else
    /// home. An agent's run its launcher runs as another account is
    /// held to the folder it names, refused before anything runs where
    /// this machine hasn't it, and the log keeps the refusal. The
    /// node's own home, which stood in for one that is gone, is closed
    /// to that account and nothing the run asked for: it was refused as
    /// unable to enter a folder it never named, or run there and
    /// answered as run. Any other still begins at home, as a start
    /// begun under its asker's own home does ([`super::needs_here`]).
    ///
    /// The home of such a run is the one the machine's records give
    /// that account, where they give one, as a start's is: a folder it
    /// names from home is found under it, and one naming none, and
    /// told no temporary folder, begins in it. The node's own is
    /// closed to that account and keeps none of its checkouts: read
    /// as the run's home, one naming no folder,
    /// as the person's plain run sent to an agents' machine, an agent's
    /// there, is refused as unable to enter a home it never asked for, and
    /// a checkout named from home is looked for where the account keeps
    /// none. Where the records give that account no home the node's
    /// stands in still: refused so where that account can't enter
    /// it, and begun in where it can, or where the records don't
    /// hold the account, whose way to a folder is never judged.
    ///
    /// Whichever folder that is, as its path reads here, is one the
    /// node's own account can enter and that is a folder, or the run
    /// is refused here and the log keeps the refusal
    /// (`run_stands_in`). An agents' machine `beside`'s run alone is not
    /// judged so: it may name no folder, so words that end on naming one
    /// would send its asker to a call that is refused, and what
    /// follows here begins it in the scratch of its quest or refuses
    /// it as beginning nowhere. What a machine beside hands on is
    /// judged here for the account its launcher runs it as instead,
    /// and refused in words that name no folder to ask with
    /// ([`Account::handed_on_refusal`]), before the judging every
    /// agent's run meets would refuse it in the words that do.
    pub(super) fn run_begins_in(
        &self,
        by: By,
        named: Option<&Path>,
        temporary: Option<&Path>,
        home: &Path,
        beside: bool,
    ) -> Result<PathBuf, String> {
        let held = matches!(by, By::Agent(_)) && self.launches_as.is_some();
        let home = self
            .launches_home
            .as_deref()
            .filter(|_| held)
            .unwrap_or(home);
        let folder = match named {
            Some(named) if held => start::runs_in(named, home, &self.machine),
            _ => Ok(start::begins_in(named.or(temporary), home)),
        };
        let judged = |folder: PathBuf| {
            if !beside {
                return run_stands_in(&self.machine, folder);
            }
            let theirs = self.launches_as.filter(|_| held).and_then(Account::of);
            match theirs.and_then(|theirs| Some((theirs.first_barred(&folder)?, theirs))) {
                Some((barred, theirs)) => {
                    Err(theirs.handed_on_refusal(&self.machine, &folder, &barred))
                }
                None => Ok(folder),
            }
        };
        folder.and_then(judged).inspect_err(|why| refused(why))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::os::unix::fs::PermissionsExt;

    /// A worker's account, 1001, whose own group is 1001 and which the
    /// mesh's group, 1500, names.
    fn worker() -> Account {
        Account {
            uid: 1001,
            name: Some("worker".to_owned()),
            groups: vec![1001, 1500],
        }
    }

    /// A machine's folders, each with its mode, owner and group.
    fn machine(folders: &[(&str, u32, u32, u32)]) -> BTreeMap<PathBuf, Folder> {
        folders
            .iter()
            .map(|&(path, mode, owner, group)| {
                let folder = Folder { mode, owner, group };
                (PathBuf::from(path), folder)
            })
            .collect()
    }

    /// The first folder on the way to `folder` on `machine` that
    /// `account` can't search.
    fn barred(account: &Account, on: &BTreeMap<PathBuf, Folder>, folder: &str) -> Option<PathBuf> {
        account.barred_on(Path::new(folder), |each| {
            on.get(each)
                .copied()
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
        })
    }

    #[test]
    fn a_folder_under_another_accounts_closed_home_is_refused_naming_that_home() {
        let skiff = machine(&[
            ("/", 0o755, 0, 0),
            ("/home", 0o755, 0, 0),
            ("/home/kestrel", 0o700, 1000, 100),
            ("/home/kestrel/src", 0o755, 1000, 100),
        ]);
        assert_eq!(
            barred(&worker(), &skiff, "/home/kestrel/src"),
            Some(PathBuf::from("/home/kestrel")),
            "the home stops it, however open the folder below"
        );
        assert_eq!(
            barred(&worker(), &skiff, "/home/kestrel"),
            Some(PathBuf::from("/home/kestrel")),
            "and so does the home itself"
        );
        assert_eq!(barred(&worker(), &skiff, "/home"), None, "but not above it");
    }

    #[test]
    fn a_folder_reached_through_a_group_folder_of_the_account_passes() {
        let skiff = machine(&[
            ("/", 0o755, 0, 0),
            ("/srv", 0o755, 0, 0),
            ("/srv/mesh", 0o750, 1000, 1500),
            ("/srv/mesh/work", 0o755, 1000, 1500),
        ]);
        assert_eq!(
            barred(&worker(), &skiff, "/srv/mesh/work"),
            None,
            "the mesh's group, among its others, lets it through"
        );
        let outside = Account {
            groups: vec![1001],
            ..worker()
        };
        assert_eq!(
            barred(&outside, &skiff, "/srv/mesh/work"),
            Some(PathBuf::from("/srv/mesh")),
            "an account outside that group is judged by everyone's bits"
        );
    }

    #[test]
    fn the_root_folder_passes() {
        let skiff = machine(&[("/", 0o755, 0, 0)]);
        assert_eq!(barred(&worker(), &skiff, "/"), None);
    }

    #[test]
    fn an_account_is_judged_by_the_first_of_owner_group_and_everyone_it_is() {
        let skiff = machine(&[
            ("/", 0o755, 0, 0),
            ("/owned", 0o071, 1001, 1500),
            ("/grouped", 0o701, 1000, 1500),
        ]);
        assert_eq!(
            barred(&worker(), &skiff, "/owned"),
            Some(PathBuf::from("/owned")),
            "owning it, its owner's bits alone count"
        );
        assert_eq!(
            barred(&worker(), &skiff, "/grouped"),
            Some(PathBuf::from("/grouped")),
            "in its group, its group's bits alone count"
        );
        let system = Account {
            uid: 0,
            name: None,
            groups: vec![0],
        };
        assert_eq!(
            barred(&system, &skiff, "/grouped"),
            None,
            "the system's account searches any"
        );
    }

    #[test]
    fn a_folder_the_node_cant_look_at_refuses_nothing() {
        let skiff = machine(&[("/", 0o755, 0, 0)]);
        assert_eq!(barred(&worker(), &skiff, "/gone/work"), None);
    }

    #[test]
    fn an_accounts_groups_are_its_primary_and_those_naming_it() {
        let accounts = "root:x:0:0::/root:/bin/sh\n\
                        kestrel:x:1000:100::/home/kestrel:/bin/sh\n\
                        worker:x:1001:1001::/home/worker:/bin/sh\n";
        let groups = "users:x:100:kestrel\n\
                      worker:x:1001:\n\
                      mesh:x:1500:kestrel,worker\n\
                      wheel:x:1:kestrel\n\
                      workers:x:1600:workerish\n";
        assert_eq!(
            Account::recorded(1001, accounts, groups),
            Some(worker()),
            "its own group, and the mesh's, which names it"
        );
        assert_eq!(
            Account::recorded(1002, accounts, groups),
            None,
            "an account with no record isn't known"
        );
    }

    #[test]
    fn an_accounts_home_is_the_one_its_record_gives() {
        let accounts = "kestrel:x:1000:100::/home/kestrel:/bin/sh\n\
                        worker:x:1001:1001:a worker:/home/worker:/bin/sh\n\
                        homeless:x:1002:1002:::/bin/sh\n";
        assert_eq!(
            home_in(1001, accounts),
            Some(PathBuf::from("/home/worker")),
            "its sixth field, past its comment"
        );
        assert_eq!(home_in(1002, accounts), None, "none where it names none");
        assert_eq!(
            home_in(1003, accounts),
            None,
            "nor for an account unrecorded"
        );
    }

    #[test]
    fn a_real_folder_is_judged_as_the_kernel_would() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let closed = dir.path().join("closed");
        fs::create_dir(&closed).expect("made");
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o600)).expect("closed");
        let own = Account::of(rustix::process::geteuid().as_raw()).expect("its own account");
        assert_eq!(
            own.first_barred(dir.path()),
            None,
            "its own open folder passes"
        );
        let resolved = closed.canonicalize().expect("it resolves");
        assert_eq!(
            own.first_barred(&closed),
            (own.uid != 0).then_some(resolved),
            "but not one it can't search, even its own"
        );
    }

    /// What skiff answers a run, then a start, it won't begin in
    /// `folder` as the worker's account, which `barred` stops.
    fn refusals(folder: &Path, barred: &Path) -> [String; 2] {
        [Begin::Run, Begin::Start].map(|begin| worker().refusal("skiff", folder, barred, begin))
    }

    // No one folder suits every start, and a call a session's
    // harness refuses to type mends nothing: a run is told the folder
    // that works whether it named one or none, and a start what mends
    // it where no folder it may name does, and whose that is.
    #[test]
    fn a_refusal_names_the_folder_the_account_and_what_stops_it() {
        let (folder, barred) = (Path::new("/home/kestrel/src"), Path::new("/home/kestrel"));
        let [run, start] = refusals(folder, barred);
        let stopped = "skiff can't begin this in /home/kestrel/src, since its launcher runs it \
                       as account 1001 (worker), which can't enter /home/kestrel";
        assert_eq!(
            run,
            format!(
                "{stopped}; ask again naming a folder that account can enter: --folder \
                 /var/empty names one"
            ),
            "a run is told the call that works"
        );
        assert_eq!(
            start,
            format!(
                "{stopped}; ask again naming a folder that account can enter. Where the work \
                 lies in none, or the start named none and skiff chose this one, what mends it \
                 is /home/kestrel opened to that account on skiff, which is for whoever keeps \
                 skiff to bring about: {}",
                crate::acts::TELLS
            ),
            "a start is told what mends it and whose that is"
        );
    }

    // The folder a start's refusal says must be opened is the one
    // that stops the node's account, not the one the start named.
    #[test]
    fn a_start_the_node_cant_enter_is_told_which_folder_stops_it_to_have_opened() {
        let (folder, barred) = (Path::new("/home/worker/src"), Path::new("/home/worker"));
        let said = held_refusal("skiff", folder, barred);
        let opens = "skiff can't begin this in /home/worker/src, since its node holds it as \
                     account ";
        let ends = format!(
            ", which can't enter /home/worker; ask again naming a folder that account can \
             enter too. Where the work lies in none, or the start named none and skiff chose \
             this one, what mends it is /home/worker opened to that account on skiff, which \
             is for whoever keeps skiff to bring about: {}",
            crate::acts::TELLS
        );
        assert!(
            said.starts_with(opens) && said.ends_with(&ends),
            "it names the folder that stops the account: {said}"
        );
    }
}
