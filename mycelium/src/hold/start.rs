//! Starting a holder in a process of its own, as `mycelium hold` does and
//! as the node does when it is asked to start a session.

use std::io::{self, BufRead};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How long a holder has to say it holds before it is given up on.
const HOLDS_WITHIN: Duration = Duration::from_secs(10);

/// How soon after its holder holds it a held program's end is one that
/// ended as it started: a room's bar refusing it, or its holder unable
/// to enter its folder, ends it well within this, and pi, once running,
/// never does. No start waits on it (WCJQSG afd44ca0): a start answers
/// the moment its holder holds, and such an end is said after. A node
/// looks each time it passes, for [`PARKS_EARLY`], for a program that
/// parked instead ([`parked_early`]).
pub(crate) const ENDS_AT_ONCE: Duration = Duration::from_secs(3);

/// How soon after its holder holds it a held program's failing is
/// still said on its node's log ([`ended_early`]): a start answered as
/// started whose hold was gone inside a minute left no line on any
/// log of how (PUR3W9 3f740a7c), since only an end within
/// [`ENDS_AT_ONCE`] was said. Past it a session's end is its own
/// business, kept with its outcome.
pub(crate) const ENDS_EARLY: Duration = Duration::from_secs(60);

/// How long after a start its node looks for its program having parked
/// ([`parked_early`]): past the minute within which a program quitting
/// unasked is started again before its holder parks it, with room for a
/// login shell and a launcher on a machine at work. A program quitting
/// to park for want of room does so within seconds; one that quits
/// unasked is parked only at its fourth quit.
pub(crate) const PARKS_EARLY: Duration = Duration::from_secs(90);

/// The variable a held program is told its worker socket in
/// ([`Starter::worker_socket`]), which pi speaks on the mesh through.
pub const WORKER_SOCKET_SAID: &str = "MYCELIUM_WORKER_SOCKET";

/// How holders are started.
#[derive(Debug, Clone)]
pub struct Starter {
    /// The mycelium program that becomes each holder.
    pub program: PathBuf,
    /// Where each holder starts: in a user scope of its own, or beside
    /// whatever started it.
    pub scope: Scope,
    /// The realm's kit, the folder whose `bin` holds the tools every
    /// machine in it has, put first on the path of each program started
    /// through the person's login shell ([`login_shell`]) where it is
    /// carried, or none where the machine is given none.
    pub kit: Option<Kit>,
    /// The worker socket each program it holds is told in
    /// [`WORKER_SOCKET_SAID`], where its node serves one for the account
    /// it starts them as; none otherwise, and then none is passed on from
    /// the starter's own environment, since no socket there would answer
    /// them. The node says it, so a worker machine's image need not.
    pub worker_socket: Option<PathBuf>,
}

/// The realm's kit as a node was given it, once checked
/// ([`crate::declared::kit_checked`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kit {
    /// Carried: its folder, resolved as it was checked, goes first on
    /// each path, so a link repointed since changes nothing.
    Carried(PathBuf),
    /// On the path of nothing the node starts, since an account but its
    /// declarers could change which kit it is or what its tools are, or it
    /// couldn't be read: what it was given as, and why.
    Refused {
        /// The folder as it was given.
        given: PathBuf,
        /// Why it is left off.
        why: String,
    },
}

impl Kit {
    /// The folder that goes first on each path, where it is carried.
    #[must_use]
    pub fn carried(&self) -> Option<&Path> {
        match self {
            Self::Carried(folder) => Some(folder),
            Self::Refused { .. } => None,
        }
    }

    /// The kit as the machine record says it: its tools where it is
    /// carried, and none, with why, where it is refused, so no need for a
    /// tool is met by a kit no session is given.
    #[must_use]
    pub fn said(&self) -> Option<crate::facts::Kit> {
        match self {
            Self::Carried(folder) => crate::facts::kit(folder),
            Self::Refused { given, why } => Some(crate::facts::Kit {
                path: given.display().to_string(),
                tools: Vec::new(),
                refused: Some(why.clone()),
                made: None,
            }),
        }
    }
}

/// Where a holder starts. A scope of its own is what a stop reaches: when
/// the service manager stops it, as it does every unit at a shutdown, its
/// holder and program are each sent the terminate signal and waited on,
/// so the program saves and ends rather than being killed with the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Beside what started it, where nothing has a service manager.
    None,
    /// In the slice the machine runs its agents in, for a node that is a
    /// systemd unit, since stopping the unit would stop every session it
    /// started. Never the slice of the person's own programs: a session
    /// held there shared their memory's floor, and a call of theirs froze
    /// while it was reclaimed (23 November).
    Apart,
    /// In a scope of its own, for a hold a terminal started. A terminal's
    /// own scope signals nothing when stopped (kitty makes its with
    /// `KillMode=process` and no main process), so a holder left in it was
    /// killed only once the shutdown gave up waiting (2026-11-11). Its
    /// scope goes in the agents' slice, as [`Scope::Apart`]'s does, never
    /// the terminal's: a terminal the person opened runs in their own
    /// programs' slice, where 18 reopened sessions held 6 GiB of its
    /// memory and its floor (25 November).
    Beside,
}

impl Scope {
    /// The scope for a hold from a terminal: one of its own in the agents'
    /// slice where a user service manager answers in `runtime`, the
    /// user's runtime folder, and none otherwise, as on a Mac. Its name
    /// is from when it went beside the terminal's own slice.
    #[must_use]
    pub fn of_a_terminal(runtime: Option<&Path>) -> Self {
        let managed = runtime.is_some_and(|runtime| runtime.join("systemd/private").exists());
        if cfg!(target_os = "linux") && managed {
            Self::Beside
        } else {
            Self::None
        }
    }

    /// The words that start `program` in this scope, as the holder `id`.
    pub(crate) fn command(self, program: &Path, id: &str) -> Command {
        let slice = match self {
            Self::None => return Command::new(program),
            Self::Apart | Self::Beside => "--slice=agents.slice",
        };
        let mut scoped = Command::new("systemd-run");
        // systemd-run expands `${...}` in the command it runs unless told
        // not to, which empties a shell's own `${4#~/}` before the shell
        // sees it: a carried session started in the home folder rather
        // than its own (14 November). A scope given no policy is stopped
        // whole when the kernel kills one process in it for memory, so
        // one tool that ran out took its session with it; told to
        // continue, the holder and its program outlive that kill and
        // the tool ends by its signal (6 December).
        scoped
            .args([
                "--user",
                "--scope",
                "--collect",
                "--quiet",
                "--expand-environment=no",
                "--property=OOMPolicy=continue",
                slice,
            ])
            .arg(format!("--unit=mycelium-pi-{id}"))
            .arg("--")
            .arg(program);
        scoped
    }
}

/// Whether a holder started in `scope`, by a node or not, says what it
/// has to say on its starter's standard error. Where there is no
/// journal, as on a Mac, a holder says there how each run of its program
/// ended ([`super::journal`]), so a node's holder must say it on the
/// node's log: a carried session that never arrived on a Mac left no
/// line anywhere, its holder's end gone to nothing (23 November). A
/// holder `mycelium hold` started stays silent, a terminal's or a pipe's
/// alike, since it outlives the command: on a terminal it would write
/// over whatever runs there next, and holding a pipe open it would keep
/// whatever reads that pipe waiting until the hold ends. One in a scope
/// of its own says why the scope couldn't be made.
fn says_on_its_log(scope: Scope, by_a_node: bool) -> bool {
    scope == Scope::Apart || by_a_node
}

/// How a held program fares at a look soon after its start
/// ([`parked_early`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Early {
    /// It is parked, or has said it quits to park.
    Parked,
    /// Its hold stands and it isn't known to be parked.
    Stands,
    /// Its hold's record is gone, as its holder takes it when it ends.
    Gone,
}

/// The most of a hold's record a look reads: a command of many long
/// words fits many times over.
const RECORD_MOST: u64 = 1 << 20;

/// How the program held as `id` in `held` fares, looked at soon after
/// its start. It is parked where its holder's record says so, or the
/// program has said it quits to park ([`super::parked`]), which its
/// holder keeps it to however that quit ends, and no wake is said
/// beside it ([`super::wake`]), as one starting again by itself says.
/// Such a program ends nothing, its hold standing for whoever wakes it,
/// so [`failed_early`] never hears of it. The wake is looked for
/// first, the holder taking the program's word before it takes the
/// wake, so a look between the two reads none starting again as parked.
/// The holder takes the word before it records the park, so one look
/// may fall between the two and find neither: the next finds the
/// record. One whose record doesn't read, and that said nothing, isn't
/// known to be parked. The record is read as a program's own word is,
/// following no link and never past [`RECORD_MOST`], since the program
/// writes its words in the same folder. A record says parked of a
/// program waiting for its turn too ([`super::turn`]), which starts by
/// itself, so this is asked only of one that resumes no session.
#[must_use]
pub fn parked_early(held: &Path, id: &str) -> Early {
    use std::io::Read as _;

    let there = |file: PathBuf| file.symlink_metadata().is_ok();
    let said = !there(super::wake(held, id)) && there(super::parked(held, id));
    let record = super::open_small(&held.join(format!("{id}.json"))).and_then(|file| {
        let mut record = Vec::new();
        file.take(RECORD_MOST).read_to_end(&mut record)?;
        Ok(record)
    });
    let recorded = record.as_ref().is_ok_and(|record| {
        serde_json::from_slice::<super::Held>(record).is_ok_and(|one| one.parked)
    });
    match record {
        _ if recorded || said => Early::Parked,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Early::Gone,
        _ => Early::Stands,
    }
}

/// How the hold `id`, ended within [`ENDS_EARLY`] of its start, failed,
/// in words that follow its id, as kept in `held`, the realm's folder of
/// held sessions. None where it didn't: one ended as asked, as `holds
/// <id> end` asks, or well, or whose holder ended well keeping nothing,
/// did what it was started for. Its last words stay with its outcome
/// ([`super::outcome`]), where an attach here reads them. A holder
/// that kept no outcome, or one that won't read, says only what is
/// known of it, the code it left with or the signal that killed it:
/// whether its program had begun by then is not, so nothing is said of
/// that.
fn failed_early(held: &Path, id: &str, status: Option<std::process::ExitStatus>) -> Option<String> {
    use std::os::unix::process::ExitStatusExt as _;

    match super::outcome::read(held, id) {
        Ok(Some(ended)) if ended.asked || ended.code == Some(0) => None,
        Ok(Some(ended)) => Some(ended.how()),
        // A holder that ended well keeping no outcome failed at nothing.
        Ok(None) | Err(_) if status.is_some_and(|status| status.success()) => None,
        kept => {
            let how = match status.map(|status| (status.code(), status.signal())) {
                Some((Some(code), _)) => format!("exited {code}"),
                Some((None, Some(signal))) => format!("was killed by signal {signal}"),
                _ => "ended, how it did unread".to_owned(),
            };
            // One kept that won't read is there to be looked at.
            let kept = if kept.is_err() {
                "kept an outcome that won't read"
            } else {
                "kept no outcome"
            };
            Some(format!("{kept}, as its holder {how}"))
        }
    }
}

/// The line a node says of the hold `id`, whose holder ended as `status`
/// says `after` its start, as kept in `held`: one for a hold that failed
/// ([`failed_early`]) within [`ENDS_EARLY`] of it ([`ended_early`]), and
/// none for any other.
fn says_early(
    held: &Path,
    id: &str,
    status: Option<std::process::ExitStatus>,
    after: Duration,
) -> Option<String> {
    if after >= ENDS_EARLY {
        return None;
    }
    failed_early(held, id, status).map(|how| ended_early(id, &how, after))
}

/// The line a node says of the hold `id` that failed `how`
/// ([`failed_early`]), `after` its start: as ended at once within
/// [`ENDS_AT_ONCE`], and with the whole seconds it ran otherwise, so a
/// room's bar refusing it reads apart from a program that began and
/// fell over.
fn ended_early(id: &str, how: &str, after: Duration) -> String {
    if after < ENDS_AT_ONCE {
        format!("hold {id} {how} at once, as it was started")
    } else {
        format!("hold {id} {how}, {}s after it was started", after.as_secs())
    }
}
/// How a holder is told to hold, past where and what: whether it
/// enters its folder `exactly` as it was judged, and whether its
/// session `never_joined` a terminal before this hold, so its record
/// says no time a last one left until one joins it and leaves
/// (`--never-joined`). Only a node says the second, of a session it
/// can prove it of; a hold started from a terminal is joined from it.
/// And whether its program's first start finds the echo off
/// (`--no-echo`), which whoever asks the start says of a program
/// that draws each key itself: the holder reads no command for it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct How {
    /// Whether the folder is entered only as it was judged.
    pub exactly: bool,
    /// Whether no terminal was joined to its session before this hold.
    pub never_joined: bool,
    /// Whether its program's first start finds the echo off, as each
    /// start after it does.
    pub no_echo: bool,
}

impl Starter {
    /// Starts holding `command` in `folder` for `realm`, answering its id
    /// once a terminal can join it, the moment its holder holds: nothing
    /// waits to see whether its program lives. One a node started, with
    /// `login`, that fails within [`ENDS_EARLY`] is said on the node's
    /// log after ([`ended_early`]), since the words it ended with went to a window nobody
    /// had (PUR3W9 5a0dbe59); one started from a terminal is joined from
    /// it, or kept for an attach to show. With `login`, each start of it, the
    /// first and every one after a park, runs through the person's login
    /// shell ([`login_shell`]), as a node's must, since the holder has only
    /// the node's environment. Each runs `within` a fence's launcher too,
    /// where one is named, outside the login shell, as a run is, so a
    /// command the program names for its next start, or its profile,
    /// runs inside the fence as well. `exactly`, the folder is entered as
    /// it was judged, whole and with no link in it, and refused where it
    /// leads elsewhere by then, as a lane a session sprouted is.
    ///
    /// # Errors
    ///
    /// When the holder can't be started, ends without holding, or says
    /// nothing within ten seconds, saying why where it can.
    pub fn start(
        &self,
        realm: &str,
        folder: &Path,
        told: (&[String], &[String]),
        login: bool,
        exactly: bool,
    ) -> io::Result<String> {
        let how = How {
            exactly,
            never_joined: false,
            no_echo: false,
        };
        self.start_telling(realm, folder, told, login, how, |_| ())
            .map(|(id, _)| id)
    }

    /// Starts a hold as [`Self::start`] does, and answers beside its id
    /// what `reads` made of the holder's process where the holder is
    /// this process's own child, as it is beside what started it
    /// ([`Scope::None`]): what this process itself knows of the hold
    /// it started, read from no file. `reads` is given the holder's
    /// id once it holds and before anything waits for it, so while it
    /// runs the id is that holder's and no later process's, the
    /// holder still being this process's unwaited child even where it
    /// has ended. None where a service manager runs the holder in a
    /// scope of its own, whose process this one doesn't name. The
    /// holder is told `how` to hold ([`How`]).
    ///
    /// # Errors
    ///
    /// As [`Self::start`].
    pub fn start_telling<Read>(
        &self,
        realm: &str,
        folder: &Path,
        told: (&[String], &[String]),
        login: bool,
        how: How,
        reads: impl FnOnce(u32) -> Read,
    ) -> io::Result<(String, Option<Read>)> {
        self.start_named(super::new_id(), realm, folder, told, (login, how), reads)
    }

    /// Starts a hold as [`Self::start_telling`] does, under `id`,
    /// which its caller made ([`super::new_id`]) so that it could
    /// say something of the hold before its holder starts, as a node
    /// says the tree a hold's runs are cut ([`super::tree`]).
    ///
    /// # Errors
    ///
    /// As [`Self::start`].
    pub fn start_named<Read>(
        &self,
        id: String,
        realm: &str,
        folder: &Path,
        (within, command): (&[String], &[String]),
        (login, how): (bool, How),
        reads: impl FnOnce(u32) -> Read,
    ) -> io::Result<(String, Option<Read>)> {
        let mut holder = self.scope.command(&self.program, &id);
        // A session and its tools are given the limit on open files the
        // node was started with, not the node's own.
        crate::open_files::as_started(&mut holder);
        self.tell_worker_socket(&mut holder);
        self.name(&mut holder, realm, &id, folder, login);
        if how.exactly {
            holder.arg("--exactly");
        }
        if how.never_joined {
            holder.arg("--never-joined");
        }
        if how.no_echo {
            holder.arg("--no-echo");
        }
        if !within.is_empty() {
            // One word, so none of the launcher's is read as the holder's.
            let words = serde_json::to_string(within).map_err(io::Error::other)?;
            holder.arg("--within").arg(words);
        }
        // Only a node's start runs through the login shell, so `login`
        // says who started it.
        let on_its_log = says_on_its_log(self.scope, login);
        let mut holder = holder
            .arg("--")
            .args(command)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(if on_its_log {
                Stdio::inherit()
            } else {
                Stdio::null()
            })
            .spawn()?;
        let out = holder.stdout.take();
        let (told, said) = mpsc::channel();
        std::thread::spawn(move || {
            let mut said = String::new();
            if let Some(out) = out {
                // A holder whose pipe fails says nothing, as one that ends.
                let _ = io::BufReader::new(out).read_line(&mut said);
            }
            // Nobody hears it once the start has given up.
            let _ = told.send(said);
        });
        let said = said.recv_timeout(HOLDS_WITHIN);
        if said.is_err() {
            // It is given up on either way; one already gone can't be killed.
            let _ = holder.kill();
        }
        // Read before the wait below is started, so the id is still
        // this holder's own.
        let holds = said.as_deref().map(str::trim) == Ok("held");
        // Taken before the read, so an early end is told by when the
        // holder held and not by how long the read took.
        let since = Instant::now();
        let own = (holds && matches!(self.scope, Scope::None)).then(|| reads(holder.id()));
        // One a node holds is watched for an end as it starts, off the
        // answer's path.
        let watched = (login && holds).then(|| (crate::place::held(realm), id.clone(), since));
        // The holder stays this process's child for as long as it holds,
        // so it is waited on, or every session ended would leave a zombie.
        std::thread::spawn(move || {
            let ended = holder.wait();
            let Some((held, id, since)) = watched else {
                return;
            };
            if let Some(line) = says_early(&held, &id, ended.ok(), since.elapsed()) {
                said!("{line}");
            }
        });
        match said.as_deref().map(str::trim) {
            Ok("held") => Ok((id, own)),
            Ok("") => Err(io::Error::other("its holder ended without holding it")),
            Ok(why) => Err(io::Error::other(format!(
                "couldn't hold {}: {why}",
                command.join(" ")
            ))),
            Err(_) => Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("its holder said nothing within {HOLDS_WITHIN:?}"),
            )),
        }
    }

    /// Tells `holder` the worker socket its program speaks through, or
    /// takes away any it was left, which the holder passes on to each
    /// start of its program.
    fn tell_worker_socket(&self, holder: &mut Command) {
        match &self.worker_socket {
            Some(socket) => holder.env(WORKER_SOCKET_SAID, socket),
            None => holder.env_remove(WORKER_SOCKET_SAID),
        };
    }

    /// Gives `holder` the words that make it the holder `id` of a program
    /// in `folder` for `realm`, through the login shell with `login`, up
    /// to the program's own.
    fn name(&self, holder: &mut Command, realm: &str, id: &str, folder: &Path, login: bool) {
        holder
            .args(["--realm", realm, "holder", "--id", id, "--folder"])
            .arg(folder);
        if login {
            holder.arg("--login");
            // A terminal's hold has the person's own path already.
            if let Some(kit) = self.kit.as_ref().and_then(Kit::carried) {
                holder.arg("--kit").arg(kit);
            }
        }
    }
}

/// The folder a start asking for `folder` begins in on a machine whose
/// home is `home`: a full path as it is, a path within home, or home when
/// it names none or names no folder here, so a checkout kept at the same
/// place under each machine's home is found on either.
#[must_use]
pub fn begins_in(folder: Option<&Path>, home: &Path) -> PathBuf {
    found(folder, home).unwrap_or_else(|| home.to_owned())
}

/// The folder a run held to the `folder` it names runs in on `machine`,
/// whose home is `home`: a full path as it is, or a path within home,
/// as [`begins_in`] finds one. Home never stands in for it, since such
/// a run asked for no home and its machine's is none of its asker's.
///
/// # Errors
///
/// That machine's refusal where it has no such folder
/// ([`no_run_folder`]).
pub fn runs_in(folder: &Path, home: &Path, machine: &str) -> Result<PathBuf, String> {
    found(Some(folder), home).ok_or_else(|| no_run_folder(machine, folder, home))
}

/// The folder `folder` names on a machine whose home is `home`, where it
/// is one there; one that can't be looked at is none.
fn found(folder: Option<&Path>, home: &Path) -> Option<PathBuf> {
    // Joining a full path gives that path, so both kinds read alike.
    folder
        .map(|folder| home.join(folder))
        .filter(|wanted| wanted.is_dir())
}

/// What a start needs of the folder it begins in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Needs {
    /// Nothing: home does where it names none, or one that isn't here.
    /// What is left a start whose tree its machine cuts, a session
    /// brought back to a folder a node pinned, and, each until its
    /// caller names none, a start begun under its asker's own home and
    /// the person's own in no fence. Every other is to need the folder
    /// it names.
    Nothing,
    /// The folder it names, where it names one, since the work it's for
    /// is there; home still does where it names none.
    ItsFolder,
    /// A folder it names, and not home, since it runs where home can't
    /// be written, as within the strict fence's launcher, and begun there
    /// it would only die.
    AwayFromHome,
}

/// What a machine, named before it, answers a start [`begins_strictly`]
/// won't begin at home, said once so an asker can tell it began nothing.
pub const AT_HOME_STRICTLY: &str = " would begin this start at home, which its strict fence won't \
     let it write, so the start must name the folder of the work it's for";

/// The folder a start begins in on `machine`, as [`begins_in`] finds it,
/// or why it's refused, as it `needs`: it names a folder there is none of
/// there, which the work it's for is in, so home won't do; or it would
/// begin at home where it can't write there. The folder is looked at
/// once, so one gone in between can't send a strict start home; one it
/// can't look at counts as none.
///
/// # Errors
///
/// A start needing its folder naming one `machine` hasn't, and one
/// needing to begin away from home that would begin there.
pub fn begins_strictly(
    folder: Option<&Path>,
    needs: Needs,
    home: &Path,
    machine: &str,
) -> Result<PathBuf, String> {
    let at_home = || Err(format!("{machine}{AT_HOME_STRICTLY}"));
    match (found(folder, home), folder) {
        (Some(wanted), _) if needs == Needs::AwayFromHome && is_home(&wanted, home) => at_home(),
        (Some(wanted), _) => Ok(wanted),
        (None, Some(named)) if needs != Needs::Nothing => Err(no_folder(machine, named)),
        (None, None) if needs == Needs::AwayFromHome => at_home(),
        _ => Ok(home.to_owned()),
    }
}

/// What `machine` answers a start needing the `folder` it names, which it
/// hasn't, as [`begins_strictly`] refuses it, before anything starts.
#[must_use]
pub fn no_folder(machine: &str, folder: &Path) -> String {
    format!(
        "{machine} has no folder {}, which the start names",
        folder.display()
    )
}

/// What `machine` answers a run held to the `folder` it names, which
/// it hasn't or can't look at, as [`runs_in`] refuses it, before
/// anything runs. One named from home says the `home` it was looked
/// for under, which is that of the account its launcher runs it as
/// where the machine's records give it one, and else the node's own.
#[must_use]
pub fn no_run_folder(machine: &str, folder: &Path, home: &Path) -> String {
    let under = if folder.is_absolute() {
        String::new()
    } else {
        format!(" under {}", home.display())
    };
    format!(
        "{machine} has no folder {}{under}, which the run names",
        folder.display()
    )
}

/// Whether `said`, the answer to a start naming `folder` asked of
/// `machine`, is that machine's [`no_folder`], alone or as the last words
/// of a refusal wrapping it, as a relay taken as an agent's says it.
#[must_use]
pub fn lacks_folder(said: &str, machine: &str, folder: &Path) -> bool {
    let lacking = no_folder(machine, folder);
    said == lacking || said.ends_with(&format!(": {lacking}"))
}

/// Whether `folder` is `home` itself, however it's named.
fn is_home(folder: &Path, home: &Path) -> bool {
    folder == home
        || folder
            .canonicalize()
            .is_ok_and(|folder| home.canonicalize().is_ok_and(|home| folder == home))
}

/// The words that run a session on a Mac at Utility quality of service, so
/// it yields the processor to what the person is doing, as the sessions
/// mac-pi starts do. Linux has no such words: the node's service sits
/// below the person's programs already.
const YIELDING_ON_A_MAC: [&str; 3] = ["/usr/sbin/taskpolicy", "-c", "utility"];

/// What the login shell runs once the person's profile has: it says the
/// realm the program is held in, after it, since a profile says the
/// machine's own realm and would put a session started in another into
/// the wrong one; puts the kit's tools, if it is given one, first on the
/// path, after it too, since a profile (or a Mac's `path_helper`) sets
/// the path afresh and a non-interactive one may never read the file that
/// adds the person's own; names again the agent a holder said in
/// `MYCELIUM_AGENT`, after it as well, since a profile names the
/// person's own agent, and takes away every other (none where it says
/// none, and nothing changed where nothing said one); then runs the
/// program.
const IN_ITS_REALM: &str = r#"export MYCELIUM_REALM="$1"; if [ -n "$2" ]; then PATH="$2/bin${PATH:+:$PATH}"; export PATH; fi; if [ "${MYCELIUM_AGENT+said}" = said ]; then if [ -n "$MYCELIUM_AGENT" ]; then SSH_AUTH_SOCK="$MYCELIUM_AGENT"; export SSH_AUTH_SOCK; else unset SSH_AUTH_SOCK; fi; unset SSH_TPM_AUTH_SOCK MYCELIUM_AGENT; fi; shift 2; exec "$@""#;

/// The shell's script that takes off its path, before [`IN_ITS_REALM`],
/// every folder its user could plant a program in, as this machine's own
/// mycelium judges it ([`super::kept_path`]): its first word names that
/// program, by where it is, so the path it judges never finds it, and its
/// second the home the run is in. A service's path may name the home's
/// own tools (`~/.local/bin`, a profile's `bin`), which whoever wrote the
/// home could make shadow a command, and the agents that wrote it run as
/// that same user, who can write folders outside it too (`/tmp`,
/// `/run/user/UID`, one it made anywhere). So a folder goes that is in
/// the home, by name or by where it leads, or named relatively, which the
/// run's folder in that home would hold, or that the user owns or could
/// write, or that lies under one it owns, or could write without the
/// sticky bit, up to `/`: the owner of a folder above could rename the
/// one below away and put its own in its place, though a sticky one, as
/// `/tmp` is, lets it rename only its own entries. Whether the user could
/// write a folder is read from the folder's owner, group and mode, and
/// from access(2) besides, never from access(2) alone, which a fence
/// binding the folder read-only answers no though the same user writes
/// it outside the fence: a fence can only ever take more off the path,
/// never less. Each folder it keeps it names by where it leads, so no
/// link along the way can be pointed elsewhere before the command is
/// looked up, and one it can't enter, which may not be there yet, goes
/// too. A path left with nothing is `/usr/bin:/bin`, never empty, which a
/// shell reads as the run's folder; that and the kit's bin, put first
/// after, are trusted as given. Only folders are judged, never the
/// entries in one, nor where a link among them leads, so a link in a kept
/// folder that points into the home still finds what is there. The home
/// is the one its second word names, the node's own, and the `HOME` it is
/// given as well, so a launcher that takes `HOME` away or points it
/// elsewhere leaves none of either on the path. With no home, or `/` for
/// one, only the relative, the missing and the ones its user could write
/// or replace go. The judge answers two lines, the folders kept and those
/// dropped, each joined by colons, which the script reads with no eval;
/// where it can't run, fails, or answers anything else, the run doesn't
/// start, ending 126 and saying so, rather than running on a path no one
/// judged. It shifts both words off.
const OUT_OF_ITS_HOME: &str = r#"nl=$(printf '\n.'); nl=${nl%.}; judged=$("$1" kept-path -- "$2" "${HOME-}" "${PATH-}" && printf .) && kept=${judged%%"$nl"*} && dropped=${judged#*"$nl"} && dropped=${dropped%"$nl".} && [ "$judged" = "$kept$nl$dropped$nl." ] && case $dropped in *"$nl"*) false;; esac || { printf 'mycelium: this run'\''s path went unjudged, as %s didn'\''t judge it, so it doesn'\''t run\n' "$1" >&2; exit 126; }; shift 2; PATH=${kept:-/usr/bin:/bin}; export PATH; "#;

/// How [`IN_ITS_REALM`] ends: by running the program it was given.
const RUNS: &str = r#"exec "$@""#;

/// How a plain run ends, in place of [`RUNS`]: by running the program it
/// was given, as [`RUNS`] does where [`OUT_OF_ITS_HOME`] dropped nothing.
/// Where it dropped a folder, the shell waits on the program instead, and
/// where that ends with 127, as a shell does for a command it doesn't
/// find, it says the path the program ran with and the folders dropped
/// from it, since what the program ran may have been a tool only those
/// held. It ends as the program did. The program still stops with the
/// shell, since a run is stopped by its process group.
const PLAIN_RUNS: &str = r#"if [ -z "$dropped" ]; then exec "$@"; fi; "$@"; ended=$?; if [ "$ended" -eq 127 ]; then printf 'mycelium: %s ended 127, as a program not found does, on this run'\''s path, %s, which holds no folder its user could write; it dropped %s\n' "$1" "$PATH" "$dropped" >&2; fi; exit "$ended""#;

/// The shell's script that, before a plain run's program runs, says
/// where a program named bare wasn't found, rather than the shell's bare
/// `not found`: on a path holding no folder of its home
/// ([`OUT_OF_ITS_HOME`]), so a tool there alone isn't one it finds. It
/// says only that, since a name mistyped or missing everywhere isn't
/// found either, and ends as the shell would, with 127, naming the
/// folders [`OUT_OF_ITS_HOME`] dropped, as they were on the path it was
/// given, where it dropped any. A name with a slash is looked for by no
/// path, so the shell says its own.
const FOUND_OR_SAID: &str = r#"case $1 in */*) ;; *) command -v "$1" >/dev/null 2>&1 || { printf 'mycelium: %s is not found on this run'\''s path, %s, which holds no folder its user could write%s\n' "$1" "$PATH" "${dropped:+; it dropped $dropped}" >&2; exit 127; };; esac; "#;

/// The words that run a program held in `realm` through the person's
/// login shell, as a terminal would run it, so it has their environment
/// rather than a service's: a pi started without it has no model token
/// and ends at once, and a bare `pi` isn't found on a service's path.
/// With a `kit`, the kit's tools come first on its path. On a Mac it runs
/// yielding to the person's own programs.
#[must_use]
pub fn login_shell(realm: &str, kit: Option<&Path>) -> Vec<String> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| {
        if cfg!(target_os = "macos") {
            "/bin/zsh".to_owned()
        } else {
            "/bin/sh".to_owned()
        }
    });
    let mut through: Vec<String> = if cfg!(target_os = "macos") {
        YIELDING_ON_A_MAC.map(str::to_owned).to_vec()
    } else {
        Vec::new()
    };
    through.extend(in_its_realm(
        shell,
        "-lic",
        IN_ITS_REALM.to_owned(),
        realm,
        kit,
    ));
    through
}

/// The words that run a program in `realm` through `shell` with `flags`
/// and `script`, which ends as [`IN_ITS_REALM`] does, with the `kit`'s
/// tools first on its path.
fn in_its_realm(
    shell: String,
    flags: &str,
    script: String,
    realm: &str,
    kit: Option<&Path>,
) -> [String; 6] {
    [
        shell,
        flags.to_owned(),
        script,
        "mycelium".to_owned(),
        realm.to_owned(),
        // Always a word, empty for none, so the program's own start where
        // the script shifts to.
        kit.map(|kit| kit.display().to_string()).unwrap_or_default(),
    ]
}

/// The words that run a command in `realm` as [`login_run`] does, but
/// through `/bin/sh`, which run so reads no profile, for a run whose
/// home another may have written: the person's run sent to a room an
/// agent's make booked, whose profile that agent could make shadow the
/// command or fake its end. It has the environment its launcher gives
/// it, but with no folder of `home`, the home it runs in, nor of the
/// `HOME` it is given, nor one its user could write or replace, on its
/// path, and the kit's tools first. This program judges that path, named
/// by where it is ([`super::kept_path::judge`]), reading whether the user
/// could write a folder from its owner, group and mode as well as from
/// access(2), so a fence binding a folder read-only can't keep it there
/// ([`OUT_OF_ITS_HOME`], which judges folders, not their entries); where
/// this program can't say where it is, the run refuses to start. A
/// command found only in the home isn't found, rather than found as the
/// home's writer left it, and the run says where it looked
/// ([`FOUND_OR_SAID`]). The node starts it with no variable that loads
/// code ([`crate::run::Shell::unsets`]). `HOME` still names the home,
/// though, so a program that reads its own files from there, as an
/// interpreter may, reads what that writer left.
#[must_use]
pub fn plain_run(realm: &str, kit: Option<&Path>, home: &Path) -> Vec<String> {
    // No program named is one the script can't run, so it refuses.
    let judge = super::kept_path::judge().unwrap_or_default();
    plain_run_judged_by(realm, kit, home, &judge)
}

/// The words of [`plain_run`], its path judged by the program `judge`.
fn plain_run_judged_by(realm: &str, kit: Option<&Path>, home: &Path, judge: &Path) -> Vec<String> {
    let realmed = IN_ITS_REALM
        .strip_suffix(RUNS)
        .expect("the realm's script ends by running the program");
    let script = format!("{OUT_OF_ITS_HOME}{realmed}{FOUND_OR_SAID}{PLAIN_RUNS}");
    let mut words = in_its_realm("/bin/sh".to_owned(), "-c", script, realm, kit).to_vec();
    // After the shell's own name, as the script's first two words.
    words.splice(4..4, [judge, home].map(|named| named.display().to_string()));
    words
}

/// The words that run a command in `realm` through the person's login
/// shell, as [`login_shell`] does, but not as a terminal would: nothing
/// is held, so the shell runs without a terminal, and an interactive one
/// would complain of having none. Someone waits on its output, so on a
/// Mac it doesn't yield as a held session does.
#[must_use]
pub fn login_run(realm: &str, kit: Option<&Path>) -> Vec<String> {
    let mut words = login_shell(realm, kit);
    // By where they stand, not what they say, so a realm or a kit that
    // happens to read as one of them is kept.
    if cfg!(target_os = "macos") {
        words.drain(..YIELDING_ON_A_MAC.len());
    }
    if let Some(flags) = words.iter_mut().find(|word| *word == "-lic") {
        "-lc".clone_into(flags);
    }
    words
}

/// The words that join the session held as `id` in `realm` on this
/// machine, from a terminal here.
#[must_use]
pub fn attach_here(realm: &str, id: &str) -> Vec<String> {
    ["mycelium", "--realm", realm, "attach", id]
        .map(str::to_owned)
        .to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    // PUR3W9 3f740a7c, 6 December: four starts on a room were each
    // answered as started, each hold was gone inside a minute, and no
    // line on any log said how. A holder that kept no outcome was said
    // to have ended "before its program started" whatever its program
    // had done by then, with the signal that killed it left out, so a
    // holder killed read the same as a command that never began.
    #[test]
    fn a_holder_gone_keeping_no_outcome_says_its_signal_and_no_more_than_is_known() {
        use std::os::unix::process::ExitStatusExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let killed = std::process::ExitStatus::from_raw(9);
        let how = failed_early(dir.path(), "a1", Some(killed)).expect("a holder killed failed");
        assert!(
            how.contains("killed by signal 9"),
            "the signal that ended its holder is said whole: {how}"
        );
        assert!(
            !how.contains("before its program started"),
            "no outcome kept says nothing of whether its program began: {how}"
        );
        // One that left with a code says the code, and one that ended
        // well failed at nothing, as before.
        let left = std::process::ExitStatus::from_raw(64 << 8);
        let how = failed_early(dir.path(), "a1", Some(left)).expect("a holder that failed");
        assert!(how.contains("its holder exited 64"), "{how}");
        let well = std::process::ExitStatus::from_raw(0);
        assert_eq!(failed_early(dir.path(), "a1", Some(well)), None);
        // What is said of it: at once inside the three seconds, as it
        // was, and with the seconds it ran up to the minute.
        let at_once = ended_early("a1", "exited 64", ENDS_AT_ONCE / 2);
        assert_eq!(at_once, "hold a1 exited 64 at once, as it was started");
        let later = ended_early("a1", "exited 64", Duration::from_secs(41));
        assert_eq!(later, "hold a1 exited 64, 41s after it was started");
        assert!(ENDS_AT_ONCE < ENDS_EARLY, "the minute holds the at-once");
        // The whole line, as the thread waiting on a holder says it: up
        // to the minute and not past it, of a kept outcome that failed
        // and of none kept, and never of one ended as asked.
        let (soon, late) = (Duration::from_secs(41), ENDS_EARLY);
        assert_eq!(
            says_early(dir.path(), "a1", Some(left), soon).as_deref(),
            Some("hold a1 kept no outcome, as its holder exited 64, 41s after it was started")
        );
        assert_eq!(says_early(dir.path(), "a1", Some(left), late), None);
        assert_eq!(says_early(dir.path(), "a1", Some(well), soon), None);
        let at = "2026-12-06T12:00:00Z".to_owned();
        let mut ended = crate::hold::outcome::Outcome {
            id: "a1".to_owned(),
            command: vec!["pi".to_owned()],
            since: at.clone(),
            at,
            code: Some(7),
            signal: None,
            tail: Vec::new(),
            asked: false,
            typed: false,
            pid: None,
            counted: None,
        };
        crate::hold::outcome::write(dir.path(), &ended).expect("its outcome is kept");
        let once = says_early(dir.path(), "a1", Some(well), ENDS_AT_ONCE / 2);
        assert_eq!(
            once.as_deref(),
            Some("hold a1 exited 7 at once, as it was started")
        );
        let said = says_early(dir.path(), "a1", Some(well), soon);
        assert_eq!(
            said.as_deref(),
            Some("hold a1 exited 7, 41s after it was started")
        );
        assert_eq!(says_early(dir.path(), "a1", Some(well), late), None);
        ended.asked = true;
        crate::hold::outcome::write(dir.path(), &ended).expect("kept as asked");
        assert_eq!(says_early(dir.path(), "a1", Some(left), soon), None);
        // One kept that won't read says so, rather than that none was.
        fs::write(crate::hold::outcome::path(dir.path(), "a1"), "{").expect("torn");
        let torn = says_early(dir.path(), "a1", Some(left), soon).expect("it failed");
        assert!(
            torn.starts_with("hold a1 kept an outcome that won't read, as its"),
            "{torn}"
        );
    }

    #[test]
    fn a_start_beside_its_starter_reads_its_holder_once_it_holds() {
        let dir = tempfile::tempdir().expect("a folder");
        let program = dir.path().join("holder");
        crate::stand_in::program(&program, "#!/bin/sh\necho $$ > \"$0.pid\"\necho held\n");
        let starter = Starter {
            program: program.clone(),
            scope: Scope::None,
            kit: None,
            worker_socket: None,
        };
        let command = ["true".to_owned()];
        let told = (&[][..], &command[..]);
        let (id, holder) = starter
            .start_telling(
                "a-realm",
                dir.path(),
                told,
                false,
                How::default(),
                |holder| (holder, "read"),
            )
            .expect("its holder says it holds");
        let said = fs::read_to_string(dir.path().join("holder.pid")).expect("the holder's id");
        let said: Option<u32> = said.trim().parse().ok();
        assert!(said.is_some(), "the holder wrote its id");
        assert_eq!(
            holder,
            said.map(|holder| (holder, "read")),
            "what was read of the process this one started as hold {id}'s holder, from no \
             file of the hold"
        );
        crate::stand_in::program(&program, "#!/bin/sh\necho 'no room'\n");
        let unread = |_: u32| -> u32 { panic!("a holder that holds nothing is read of nothing") };
        let refused =
            starter.start_telling("a-realm", dir.path(), told, false, How::default(), unread);
        assert!(refused.is_err(), "and it holds nothing: {refused:?}");
    }

    #[test]
    fn a_nodes_holder_says_how_its_runs_end_on_the_nodes_log() {
        assert!(
            says_on_its_log(Scope::None, true),
            "a Mac's node logs to a file, where its holders' ends must land"
        );
        assert!(
            says_on_its_log(Scope::Apart, false),
            "a holder in a unit of its own says why its scope failed, whoever started it"
        );
        assert!(
            !says_on_its_log(Scope::None, false),
            "one `mycelium hold` started holds nothing of its caller's open"
        );
        assert!(
            !says_on_its_log(Scope::Beside, false),
            "nor does one a terminal started"
        );
    }

    #[test]
    fn a_terminals_hold_has_a_scope_of_its_own_where_a_service_manager_answers() {
        let runtime = tempfile::tempdir().expect("a temporary folder");
        assert_eq!(
            Scope::of_a_terminal(Some(runtime.path())),
            Scope::None,
            "with no user service manager, a holder starts beside its terminal"
        );
        assert_eq!(
            Scope::of_a_terminal(None),
            Scope::None,
            "nor with no runtime folder"
        );
        fs::create_dir(runtime.path().join("systemd")).expect("the manager's folder");
        fs::write(runtime.path().join("systemd/private"), "").expect("its socket");
        let managed = if cfg!(target_os = "linux") {
            Scope::Beside
        } else {
            Scope::None
        };
        assert_eq!(
            Scope::of_a_terminal(Some(runtime.path())),
            managed,
            "a shutdown's stop reaches a holder only in a scope of its own"
        );
    }

    #[test]
    fn a_holder_goes_among_the_agents_whatever_slice_started_it() {
        let words = |scope: Scope| -> Vec<String> {
            let command = scope.command(Path::new("/bin/mycelium"), "f00d");
            std::iter::once(command.get_program())
                .chain(command.get_args())
                .map(|word| word.to_string_lossy().into_owned())
                .collect()
        };
        let scoped = |slice: &str| {
            [
                "systemd-run",
                "--user",
                "--scope",
                "--collect",
                "--quiet",
                "--expand-environment=no",
                "--property=OOMPolicy=continue",
                slice,
            ]
            .into_iter()
            .chain(["--unit=mycelium-pi-f00d", "--", "/bin/mycelium"])
            .map(str::to_owned)
            .collect::<Vec<_>>()
        };
        assert_eq!(
            words(Scope::None),
            ["/bin/mycelium"],
            "unscoped, it runs as itself"
        );
        assert_eq!(
            words(Scope::Apart),
            scoped("--slice=agents.slice"),
            "a node's go apart, among the agents"
        );
        assert_eq!(
            words(Scope::Beside),
            scoped("--slice=agents.slice"),
            "a terminal's goes among the agents too, never the person's programs' slice"
        );
    }

    // 6 December 2026, 13:37Z, on a room: the kernel killed one
    // evaluator of 11.8 GB inside a session's scope and the whole
    // session ended with it, as three had on that room before. A scope
    // laid with no policy takes the service manager's, which stops the
    // unit, its holder and program with it, when the kernel kills any
    // process in it for memory. Said to continue, the scope outlives
    // the kill: the tool that ran out ends by its signal, and the
    // session goes on. This reads the words alone, since the gate's
    // sandbox has no service manager to hand them to: what one does
    // with them was checked by hand on a room, as the pull that
    // brought this says.
    #[test]
    fn a_scoped_holders_scope_is_told_to_go_on_past_a_memory_kill() {
        for scope in [Scope::Apart, Scope::Beside] {
            let command = scope.command(Path::new("/bin/mycelium"), "f00d");
            let words: Vec<_> = command
                .get_args()
                .map(|word| word.to_string_lossy())
                .collect();
            let program = words.iter().position(|word| word == "--");
            let policy = words
                .iter()
                .position(|word| word == "--property=OOMPolicy=continue");
            assert!(
                policy.is_some() && policy < program,
                "{scope:?}: its scope is stopped whole when one process in it is killed \
                 for memory unless it says to continue: {words:?}"
            );
        }
    }

    #[test]
    fn a_scoped_holders_words_reach_its_shell_unexpanded() {
        for scope in [Scope::Apart, Scope::Beside] {
            let command = scope.command(Path::new("/bin/mycelium"), "f00d");
            let words: Vec<_> = command
                .get_args()
                .map(|word| word.to_string_lossy())
                .collect();
            let program = words.iter().position(|word| word == "--");
            let kept = words
                .iter()
                .position(|word| word == "--expand-environment=no");
            assert!(
                kept.is_some() && kept < program,
                "systemd-run expands ${{...}} in what it runs unless told not to, which \
                 emptied a carried session's folder (\"${{4#~/}}\"): {words:?}"
            );
        }
    }

    #[test]
    fn a_program_runs_through_the_login_shell_with_its_words_kept_apart() {
        let mut words = login_shell("harbour", None);
        words.extend(["pi".to_owned(), "say \"hi\" $HOME".to_owned()]);
        let yielding = if cfg!(target_os = "macos") {
            YIELDING_ON_A_MAC.len()
        } else {
            0
        };
        assert_eq!(
            words[..yielding],
            YIELDING_ON_A_MAC[..yielding],
            "a Mac's session yields to the person's programs"
        );
        assert_eq!(
            words[yielding + 1..],
            [
                "-lic",
                IN_ITS_REALM,
                "mycelium",
                "harbour",
                "",
                "pi",
                "say \"hi\" $HOME"
            ],
            "the shell execs the words as given, never reading them as its own"
        );
    }

    /// The program `name` on this test's own path, by where it is, since a
    /// `PATH` a test gives its child is where a bare name would be looked
    /// for; none where the path holds no such program.
    fn on_the_path(name: &str) -> Option<PathBuf> {
        std::env::split_paths(&std::env::var_os("PATH")?)
            .map(|folder| folder.join(name))
            .find(|program| program.is_file())
    }

    /// The `sh` on this test's own path ([`on_the_path`]).
    fn the_shell() -> PathBuf {
        on_the_path("sh").expect("sh is on the PATH")
    }

    /// Two folders a plain run keeps, by where they lead: the one holding
    /// [`the_shell`] and the one above it, which only the system can write
    /// (a store's, in a build's sandbox). Read from this test's own
    /// environment, since where they are differs by build.
    fn the_systems_folders() -> (PathBuf, PathBuf) {
        let shell = the_shell();
        let folder = shell.parent().expect("the shell's folder");
        let system = fs::canonicalize(folder).expect("the shell's folder's place");
        let above = system
            .parent()
            .expect("a folder above the shell's")
            .to_path_buf();
        (system, above)
    }

    /// What `program`, given to `sh -c`, prints when run through `words`
    /// by `sh` standing for the person's shell, with `profile`'s
    /// variables standing for what a profile sets before the script runs.
    /// Both shells are named by where they are, so a `PATH` the profile
    /// gives, which may hold no `sh`, finds neither.
    fn run_through(words: &[String], program: &str, profile: &[(&str, &str)]) -> String {
        let said = stand_in(words, program, profile)
            .output()
            .expect("the stand-in shell runs");
        String::from_utf8_lossy(&said.stdout).into_owned()
    }

    /// The stand-in shell that [`run_through`] runs, not yet started.
    fn stand_in(words: &[String], program: &str, profile: &[(&str, &str)]) -> Command {
        let sh = the_shell();
        // A login shell's flags first, since a Mac's yielding words hold
        // a `-c` of their own before them.
        let script = words
            .iter()
            .position(|word| word == "-lic" || word == "-lc")
            .or_else(|| words.iter().position(|word| word == "-c"))
            .expect("the words run a shell");
        let mut command = Command::new(&sh);
        command
            .arg("-c")
            .args(&words[script + 1..])
            .arg(&sh)
            .args(["-c", program])
            // Whatever this test runs in, only the profile says an agent.
            .env_remove("MYCELIUM_AGENT")
            .envs(profile.iter().copied());
        command
    }

    /// What [`run_through`] prints with `folder` standing at `onto`, in a
    /// user namespace in which this test's user is itself and a file
    /// another owns reads as no one's, so a folder it doesn't own lies
    /// under one it does, as only root could lay it out otherwise. None
    /// where this machine has no `unshare` or `mount` on the path, or
    /// makes no user namespace.
    #[cfg(target_os = "linux")]
    fn run_with_a_folder_standing(
        (folder, onto): (&Path, &Path),
        words: &[String],
        program: &str,
        profile: &[(&str, &str)],
    ) -> Option<String> {
        let (unshare, mount) = (on_the_path("unshare")?, on_the_path("mount")?);
        let outer = ["--user", "--map-root-user", "--mount"];
        let made = Command::new(&unshare).args(outer).arg("true").status();
        if !made.is_ok_and(|status| status.success()) {
            return None;
        }
        // Root in an outer namespace, which alone may bind a folder, then
        // this test's own user again in an inner one, so the run reads
        // owners as it would outside. Each program by where it is, since
        // the profile's path may hold none of them.
        let standing = concat!(
            r#"mount=$1 unshare=$2; "$mount" --bind "$3" "$4" || exit 125; "#,
            r#"user=$5 group=$6; shift 6; "#,
            r#"exec "$unshare" --user --map-user="$user" --map-group="$group" "$@""#,
        );
        let run = stand_in(words, program, profile);
        let mut namespaced = Command::new(&unshare);
        namespaced
            .args(outer)
            .arg(the_shell())
            .args(["-c", standing, "sh"])
            .args([&mount, &unshare])
            .args([folder, onto])
            .arg(rustix::process::getuid().as_raw().to_string())
            .arg(rustix::process::getgid().as_raw().to_string())
            .arg(run.get_program())
            .args(run.get_args());
        for (name, value) in run.get_envs() {
            if let Some(value) = value {
                namespaced.env(name, value);
            } else {
                namespaced.env_remove(name);
            }
        }
        let said = namespaced.output().expect("the namespaced run starts");
        assert!(
            said.status.success(),
            "the folder stood and the run ended well: {}",
            String::from_utf8_lossy(&said.stderr)
        );
        Some(String::from_utf8_lossy(&said.stdout).into_owned())
    }

    #[test]
    fn a_program_is_in_the_realm_it_is_held_in_whatever_the_profile_says() {
        let said = run_through(
            &login_shell("harbour", None),
            r#"printf %s "$MYCELIUM_REALM""#,
            &[("MYCELIUM_REALM", "lighthouse")],
        );
        assert_eq!(said, "harbour", "the program is in the realm it is held in");
    }

    #[test]
    fn a_program_finds_the_kits_tools_first_whatever_the_profile_says() {
        let kit = tempfile::tempdir().expect("a temporary kit");
        let bin = kit.path().join("bin");
        fs::create_dir(&bin).expect("the kit's bin");
        let profile = [("PATH", "/usr/bin:/bin")];
        for words in [
            login_shell("harbour", Some(kit.path())),
            login_run("harbour", Some(kit.path())),
        ] {
            assert_eq!(
                run_through(&words, r#"printf %s "$PATH""#, &profile),
                format!("{}:/usr/bin:/bin", bin.display()),
                "the kit's tools come before the profile's, which set the path afresh"
            );
        }
    }

    #[test]
    fn a_kit_on_an_empty_path_never_puts_the_runs_folder_on_it() {
        let kit = tempfile::tempdir().expect("a temporary kit");
        let bin = kit.path().join("bin");
        fs::create_dir(&bin).expect("the kit's bin");
        let sh = the_shell();
        // The kit holds the shell the run starts, since nothing else is on
        // an empty path.
        std::os::unix::fs::symlink(&sh, bin.join("sh")).expect("the kit's shell");
        let words = login_run("harbour", Some(kit.path()));
        let script = words
            .iter()
            .position(|word| word == "-lc")
            .expect("the words run a login shell");
        let said = Command::new(&sh)
            .arg("-c")
            .args(&words[script + 1..])
            .args(["sh", "-c", r#"printf %s "$PATH""#])
            .env("PATH", "")
            .output()
            .expect("the stand-in shell runs");
        assert!(
            said.status.success(),
            "the run started through the kit's shell: {}",
            String::from_utf8_lossy(&said.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&said.stdout),
            bin.display().to_string(),
            "an empty entry would search the folder the run starts in"
        );
    }

    #[test]
    fn a_run_keeps_a_realm_and_a_kit_that_read_as_a_macs_yielding_words() {
        let words = login_run("utility", Some(Path::new("/usr/sbin/taskpolicy")));
        assert_eq!(
            words[1..],
            [
                "-lc",
                IN_ITS_REALM,
                "mycelium",
                "utility",
                "/usr/sbin/taskpolicy"
            ],
            "only the words a held session yields with are left out of a run"
        );
    }

    #[test]
    fn a_held_program_signs_with_the_agent_its_holder_said_whatever_the_profile_names() {
        let program = r#"printf '%s|%s|%s' "${SSH_AUTH_SOCK-none}" "${SSH_TPM_AUTH_SOCK-none}" "${MYCELIUM_AGENT-gone}""#;
        // As a profile names the person's own agent before the script.
        let person = [
            ("SSH_AUTH_SOCK", "/run/user/4242/every-key.sock"),
            ("SSH_TPM_AUTH_SOCK", "/run/user/4242/every-key.sock"),
        ];
        let with = |agent: &'static str| {
            let mut profile = person.to_vec();
            profile.push(("MYCELIUM_AGENT", agent));
            profile
        };
        for words in [login_shell("harbour", None), login_run("harbour", None)] {
            assert_eq!(
                run_through(&words, program, &with("/run/user/4242/pi-agent.sock")),
                "/run/user/4242/pi-agent.sock|none|gone",
                "the proxy the holder said, no other agent, and the word itself gone"
            );
            assert_eq!(
                run_through(&words, program, &with("")),
                "none|none|gone",
                "no agent at all where the holder said none"
            );
            assert_eq!(
                run_through(&words, program, &person),
                "/run/user/4242/every-key.sock|/run/user/4242/every-key.sock|gone",
                "what said no agent, as a Mac's hold, is left as the profile has it"
            );
        }
    }

    // Followup 487: the person's run sent to a room an agent wrote the
    // home of runs through a shell reading no profile there, yet in its
    // realm with the kit's tools first, as a login run is.
    #[test]
    fn a_plain_run_reads_no_profile_and_keeps_its_realm_and_kit() {
        let words = plain_run(
            "harbour",
            Some(Path::new("/nix/store/kit")),
            Path::new("/home/kestrel"),
        );
        assert_eq!(
            words[..2],
            ["/bin/sh".to_owned(), "-c".to_owned()],
            "a plain shell, never a login one, whatever this login's shell is"
        );
        assert!(
            !words.iter().any(|word| word == "-lc" || word == "-lic"),
            "{words:?}"
        );
        assert_eq!(
            run_through(
                &words,
                r#"printf '%s|%s' "$MYCELIUM_REALM" "${PATH%%:*}""#,
                &[("MYCELIUM_REALM", "lighthouse")]
            ),
            "harbour|/nix/store/kit/bin",
            "in the realm it runs in, with the kit's tools first"
        );
    }

    #[test]
    fn a_plain_run_finds_nothing_in_its_home() {
        let made = tempfile::tempdir().expect("a temporary folder");
        // Where it leads, as a Mac's temporary folder is behind a link.
        let at = fs::canonicalize(made.path()).expect("the folder's place");
        let real = at.join("real");
        let tools = real.join(".local/bin");
        fs::create_dir_all(&tools).expect("the home's tools");
        // The home by a link to it, as a service may be told it, and a
        // folder outside that leads into it.
        let home = at.join("home");
        std::os::unix::fs::symlink(&real, &home).expect("a home by a link");
        let leads = at.join("leads");
        std::os::unix::fs::symlink(&tools, &leads).expect("a folder leading in");
        // The folders kept are the system's, since one made here is this
        // test's own user's, and goes for that
        // (`a_plain_run_keeps_no_folder_its_user_could_write`). Outside
        // the home: a folder by a link, kept by where it leads, and one
        // whose way runs through a link in the home, which the home's
        // writer could point elsewhere, kept only where it leads now.
        let (system, above) = the_systems_folders();
        let named = at.join("named");
        std::os::unix::fs::symlink(&above, &named).expect("a folder by a link");
        std::os::unix::fs::symlink(&above, real.join(".nix-profile")).expect("a profile");
        let through = at.join("through");
        std::os::unix::fs::symlink(home.join(".nix-profile"), &through).expect("a way in");
        let through = through.join(system.file_name().expect("the system's folder's name"));
        let shown = |folder: &PathBuf| folder.display().to_string();
        let [system, above] = [&system, &above].map(shown);
        let [home, real, leads] = [&home, &real, &leads].map(shown);
        let path = [
            format!("{home}/.local/bin"),
            system.clone(),
            format!("{real}/.nix-profile/bin"),
            "bin".to_owned(),
            String::new(),
            leads,
            home.clone(),
            shown(&named),
            shown(&through),
            // Not there yet, so it may yet be made a way in.
            shown(&at.join("missing")),
            above.clone(),
        ]
        .join(":");
        let print = r#"printf %s "$PATH""#;
        let kept = format!("/nix/store/kit/bin:{system}:{above}:{system}:{above}");
        let plain = plain_run(
            "harbour",
            Some(Path::new("/nix/store/kit")),
            Path::new(&format!("{home}/")),
        );
        assert_eq!(
            run_through(
                &plain,
                print,
                &[("HOME", &format!("{home}/")), ("PATH", &path)]
            ),
            kept,
            "the home's folders go, by name or by where they lead, and relative and missing \
             ones, and each kept is named by where it leads"
        );
        // A launcher may point HOME elsewhere; the home the run is in
        // still goes, by name or by where it leads.
        let elsewhere = at.join("elsewhere").display().to_string();
        for given in [&home, &real] {
            let plain = plain_run(
                "harbour",
                Some(Path::new("/nix/store/kit")),
                Path::new(given),
            );
            assert_eq!(
                run_through(&plain, print, &[("HOME", &elsewhere), ("PATH", &path)]),
                kept,
                "the home it runs in, {given}, goes whatever HOME says"
            );
        }
        // And the HOME it is given goes too, though the node's is another.
        let plain = plain_run(
            "harbour",
            Some(Path::new("/nix/store/kit")),
            Path::new(&elsewhere),
        );
        assert_eq!(
            run_through(&plain, print, &[("HOME", &home), ("PATH", &path)]),
            kept,
            "the home HOME names goes as well"
        );
        assert_eq!(
            run_through(
                &login_run("harbour", None),
                print,
                &[("HOME", &home), ("PATH", &path)]
            ),
            path,
            "the person's own run keeps its path"
        );
    }

    #[test]
    fn a_plain_run_left_with_no_folder_has_the_systems_alone() {
        let made = tempfile::tempdir().expect("a temporary folder");
        let at = fs::canonicalize(made.path()).expect("the folder's place");
        let home = at.join("home");
        fs::create_dir_all(home.join(".local/bin")).expect("the home's tools");
        // The folders kept are the system's, since one made here is this
        // test's own user's, and goes for that.
        let (first, last) = the_systems_folders();
        let shown = |folder: &Path| folder.display().to_string();
        let (home, first, last) = (shown(&home), shown(&first), shown(&last));
        let print = r#"printf %s "$PATH""#;
        let plain = plain_run("harbour", None, Path::new("/"));
        assert_eq!(
            run_through(
                &plain,
                print,
                &[
                    ("HOME", "/"),
                    ("PATH", &format!("{first}:.:{first}/missing:{last}"))
                ]
            ),
            format!("{first}:{last}"),
            "a home of / takes off only the relative and the missing"
        );
        // A folder named with a pattern is that name alone, never the
        // folders it would match, such as the kept one it begins with, so
        // it is missing, and goes.
        let pattern = format!("{first}*");
        assert_eq!(
            run_through(
                &plain,
                print,
                &[("HOME", "/"), ("PATH", &format!("{pattern}:{last}"))]
            ),
            last,
            "a folder named {pattern} matches nothing"
        );
        // A path left with nothing, and no kit, is never empty, which a
        // shell would read as the run's folder, in the home.
        let plain = plain_run("harbour", None, Path::new(&home));
        for given in [
            format!("{home}/.local/bin"),
            String::new(),
            ":bin:".to_owned(),
        ] {
            assert_eq!(
                run_through(&plain, print, &[("HOME", &home), ("PATH", &given)]),
                "/usr/bin:/bin",
                "a path of {given:?} left with nothing is the system's alone"
            );
        }
    }

    // Followup 541: the agents that wrote the home run as the run's own
    // user, who can write folders outside the home as well, so a folder
    // there is the same shadowing by another door.
    #[test]
    fn a_plain_run_keeps_no_folder_its_user_could_write() {
        let made = tempfile::tempdir().expect("a temporary folder");
        let at = fs::canonicalize(made.path()).expect("the folder's place");
        let home = at.join("home");
        let (owned, under) = (at.join("owned"), at.join("held/sealed"));
        for folder in [&home, &owned, &under] {
            fs::create_dir_all(folder).expect("a folder outside the home");
        }
        // Made read-only, it is still its owner's, under a folder that
        // owner could rename it out of and put another in its place.
        fs::set_permissions(&under, std::os::unix::fs::PermissionsExt::from_mode(0o555))
            .expect("a folder made read-only");
        let (system, above) = the_systems_folders();
        let shown = |folder: &Path| folder.display().to_string();
        // The temporary folder this test is given, which its user can
        // write, whether it owns it or it is shared, as `/tmp` is.
        let temporary = shown(&std::env::temp_dir());
        let path = [
            shown(&owned),
            shown(&system),
            temporary,
            shown(&under),
            shown(&above),
        ]
        .join(":");
        let plain = plain_run("harbour", None, &home);
        assert_eq!(
            run_through(
                &plain,
                r#"printf %s "$PATH""#,
                &[("HOME", &shown(&home)), ("PATH", &path)]
            ),
            format!("{}:{}", shown(&system), shown(&above)),
            "a folder outside the home its user owns or could replace goes, as the home's do"
        );
    }

    // Followup 567: a folder its user neither owns nor could write goes too
    // where it lies under one the user owns, who could rename it away.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_plain_run_keeps_no_folder_under_one_its_user_owns_whoever_owns_it() {
        let made = tempfile::tempdir().expect("a temporary folder");
        let at = fs::canonicalize(made.path()).expect("the folder's place");
        let (home, sealed) = (at.join("home"), at.join("held/sealed"));
        for folder in [&home, &sealed] {
            fs::create_dir_all(folder).expect("a folder outside the home");
        }
        // The system's folder stands at `sealed`, so the folder there is
        // one only the system could write, under `held`, this test's
        // user's own; one made there would go for being its user's
        // (`a_plain_run_keeps_no_folder_its_user_could_write`).
        let (system, above) = the_systems_folders();
        let standing = (system.as_path(), sealed.as_path());
        let shown = |folder: &Path| folder.display().to_string();
        let path = format!("{}:{}", shown(&sealed), shown(&above));
        let profile = [("HOME", shown(&home)), ("PATH", path)];
        let profile = profile
            .each_ref()
            .map(|(name, value)| (*name, value.as_str()));
        let plain = plain_run("harbour", None, &home);
        let sealed = shown(&sealed);
        let neither = format!(r#"[ -O "{sealed}" ] || [ -w "{sealed}" ] || printf neither"#);
        let Some(owned) = run_with_a_folder_standing(standing, &plain, &neither, &profile) else {
            eprintln!(
                "skipped: this machine makes no user namespace, in which alone a test \
                 without root can lay a folder another owns under one its user owns"
            );
            return;
        };
        assert_eq!(
            owned, "neither",
            "the folder at {sealed} is one its user neither owns nor could write"
        );
        assert_eq!(
            run_with_a_folder_standing(standing, &plain, r#"printf %s "$PATH""#, &profile),
            Some(shown(&above)),
            "the folder at {sealed} goes, since its user owns the one above it"
        );
    }

    // Followup 567: a folder outside the home that leads into it goes for
    // where it leads alone, though only the system could write it.
    #[test]
    fn a_plain_run_keeps_no_folder_that_leads_into_its_home_whoever_could_write_it() {
        let made = tempfile::tempdir().expect("a temporary folder");
        let at = fs::canonicalize(made.path()).expect("the folder's place");
        // The home is the system's folder, which this test's user neither
        // owns nor could write, nor any above it, so where a folder leads
        // is all that can take it off; a folder made here would go for
        // being its user's (`a_plain_run_keeps_no_folder_its_user_could_write`).
        let (system, above) = the_systems_folders();
        let leads = at.join("leads");
        std::os::unix::fs::symlink(&system, &leads).expect("a folder leading into the home");
        let shown = |folder: &Path| folder.display().to_string();
        let path = format!("{}:{}", shown(&leads), shown(&above));
        let elsewhere = at.join("elsewhere");
        for (home, kept) in [
            (&system, shown(&above)),
            // Another home keeps it, by where it leads, so it is the home
            // that took it off above.
            (&elsewhere, format!("{}:{}", shown(&system), shown(&above))),
        ] {
            let plain = plain_run("harbour", None, home);
            assert_eq!(
                run_through(
                    &plain,
                    r#"printf %s "$PATH""#,
                    &[("HOME", &shown(home)), ("PATH", &path)]
                ),
                kept,
                "a folder leading into the home {} goes, whoever could write it",
                home.display()
            );
        }
    }

    // Its case of the home moved here from
    // `a_plain_run_finds_nothing_in_its_home`, since a folder that test
    // makes is its own user's, and goes whatever its name.
    #[test]
    fn a_plain_run_keeps_a_folder_whose_name_only_begins_with_its_homes() {
        let (system, _) = the_systems_folders();
        let kept = system.display().to_string();
        // As `/home/kestrelx/bin` is beside `/home/kestrel`, not in it.
        let home = &kept[..kept.len() - 1];
        let plain = plain_run("harbour", None, Path::new(home));
        assert_eq!(
            run_through(
                &plain,
                r#"printf %s "$PATH""#,
                &[("HOME", home), ("PATH", &kept)]
            ),
            kept,
            "{kept} is beside the home {home}, not in it"
        );
    }

    /// A plain run's program found only in its home isn't found, and the
    /// run says where it looked and what it dropped, rather than the
    /// shell's bare `not found`; one its kit holds, named bare, runs as
    /// before, and one that ends as a program not found does is told of
    /// what was dropped too (followup 536).
    #[test]
    fn a_plain_run_says_why_a_program_only_its_home_holds_isnt_found() {
        let made = tempfile::tempdir().expect("a temporary folder");
        let home = fs::canonicalize(made.path()).expect("the folder's place");
        let tool_ending = |folder: &Path, ended: u8| {
            fs::create_dir_all(folder).expect("a folder of tools");
            let tool = folder.join("tide-gauge");
            let script = format!("#!{}\nexit {ended}\n", the_shell().display());
            // Written by a child, so no test thread that forks hands on
            // a descriptor open for writing it and has the run of it
            // refused as a text file busy.
            crate::stand_in::program(&tool, &script);
        };
        let tool = |folder: &Path| tool_ending(folder, 0);
        let tools = home.join(".local/bin");
        tool(&tools);
        let run = |kit: Option<&Path>, program: &str| {
            let words = plain_run("harbour", kit, &home);
            Command::new(the_shell())
                .arg("-c")
                .args(&words[2..])
                .arg(program)
                .env_remove("MYCELIUM_AGENT")
                .env("HOME", &home)
                .env("PATH", &tools)
                .output()
                .expect("the stand-in shell runs")
        };
        let said = run(None, "tide-gauge");
        assert_eq!(
            said.status.code(),
            Some(127),
            "not found, as the shell says it"
        );
        assert_eq!(
            String::from_utf8_lossy(&said.stderr),
            format!(
                "mycelium: tide-gauge is not found on this run's path, /usr/bin:/bin, \
                 which holds no folder its user could write; it dropped {}\n",
                tools.display()
            ),
            "it says where it looked, and what it took off the path it was given"
        );
        // A kit outside the home, holding the tool, goes first on the path,
        // so the tool named bare is found there and runs.
        let kit = tempfile::tempdir().expect("a kit");
        tool(&kit.path().join("bin"));
        let said = run(Some(kit.path()), "tide-gauge");
        assert!(
            said.status.success() && said.stderr.is_empty(),
            "a tool the kit holds runs: {}",
            String::from_utf8_lossy(&said.stderr)
        );
        // A tool found that ends with 127, as one running a program it
        // doesn't find does, may have looked for one only the home held.
        let missing = tempfile::tempdir().expect("a kit");
        tool_ending(&missing.path().join("bin"), 127);
        let said = run(Some(missing.path()), "tide-gauge");
        let path = format!("{}/bin:/usr/bin:/bin", missing.path().display());
        assert_eq!(
            (
                said.status.code(),
                String::from_utf8_lossy(&said.stderr).into_owned()
            ),
            (
                Some(127),
                format!(
                    "mycelium: tide-gauge ended 127, as a program not found does, on this \
                     run's path, {path}, which holds no folder its user could write; \
                     it dropped {}\n",
                    tools.display()
                )
            ),
            "it ends as the tool did, saying what was taken off the path"
        );
        let ending = tempfile::tempdir().expect("a kit");
        tool_ending(&ending.path().join("bin"), 3);
        let said = run(Some(ending.path()), "tide-gauge");
        assert!(
            said.status.code() == Some(3) && said.stderr.is_empty(),
            "any other end is the tool's own, said as it ended: {}",
            String::from_utf8_lossy(&said.stderr)
        );
        // A name with a slash is looked for by no path, so the run says
        // nothing of one, and the shell says its own, under the script's
        // name, `mycelium`, as its $0.
        let said = run(None, "./tide-gauge");
        assert!(
            !said.status.success()
                && !String::from_utf8_lossy(&said.stderr).contains("not found on this run's path"),
            "a missing ./tide-gauge is the shell's to say: {}",
            String::from_utf8_lossy(&said.stderr)
        );
    }

    // Followup 566: this machine's own mycelium judges the path, so where
    // it can't run, or answers what isn't two lines, the run refuses to
    // start rather than run on a path nobody judged.
    #[test]
    fn a_plain_run_whose_path_goes_unjudged_refuses_to_start() {
        let made = tempfile::tempdir().expect("a temporary home");
        let home = fs::canonicalize(made.path()).expect("the home's place");
        let answering = |name: &str, answer: &str| {
            let judge = home.join(name);
            let script = format!("#!{}\nprintf '{answer}'\n", the_shell().display());
            // Written by a child, as the tool above is: a judge refused
            // as busy reads as one that didn't judge, and would pass
            // here without its answer having been read.
            crate::stand_in::program(&judge, &script);
            judge
        };
        for judge in [
            home.join("missing/mycelium"),
            PathBuf::new(),
            answering("one-line", r"/usr/bin\n"),
            answering("three-lines", r"/usr/bin\n\n/bin\n"),
        ] {
            let words = plain_run_judged_by("harbour", None, &home, &judge);
            let said = Command::new(the_shell())
                .arg("-c")
                .args(&words[2..])
                .arg(the_shell())
                .args(["-c", "printf ran"])
                .env_remove("MYCELIUM_AGENT")
                .env("HOME", &home)
                .env("PATH", "/usr/bin:/bin")
                .output()
                .expect("the stand-in shell runs");
            let refused = format!(
                "mycelium: this run's path went unjudged, as {} didn't judge it, so it \
                 doesn't run\n",
                judge.display()
            );
            assert_eq!(
                (said.status.code(), said.stdout.is_empty()),
                (Some(126), true),
                "judged by {judge:?}, the program never runs: {}",
                String::from_utf8_lossy(&said.stderr)
            );
            assert!(
                String::from_utf8_lossy(&said.stderr).ends_with(&refused),
                "it says why: {}",
                String::from_utf8_lossy(&said.stderr)
            );
        }
    }

    #[test]
    fn a_program_given_no_kit_keeps_the_path_the_profile_set() {
        let profile = [("PATH", "/usr/bin:/bin")];
        for words in [login_shell("harbour", None), login_run("harbour", None)] {
            assert_eq!(
                run_through(&words, r#"printf %s "$PATH""#, &profile),
                "/usr/bin:/bin",
                "a machine with no kit runs as it did"
            );
        }
    }

    #[test]
    fn a_node_hold_names_its_kit_to_the_holder_and_a_terminals_does_not() {
        let mut starter = Starter {
            program: PathBuf::from("/bin/mycelium"),
            scope: Scope::None,
            kit: Some(Kit::Carried(PathBuf::from("/nix/store/kit"))),
            worker_socket: None,
        };
        // The words the holder is started with, as `start` gives them.
        let words = |login: bool| {
            let mut holder = starter.scope.command(&starter.program, "f00d");
            starter.name(&mut holder, "harbour", "f00d", Path::new("/home"), login);
            holder
                .get_args()
                .map(|word| word.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        };
        let kit = ["--kit".to_owned(), "/nix/store/kit".to_owned()];
        assert!(
            words(true).windows(2).any(|pair| pair == kit),
            "a node's hold runs through the login shell, with its kit: {:?}",
            words(true)
        );
        assert!(
            !words(false).contains(&kit[0]),
            "a terminal's has the person's own path already: {:?}",
            words(false)
        );
        starter.kit = Some(Kit::Refused {
            given: PathBuf::from("/home/kit"),
            why: "its bin may be written by others than its owner".to_owned(),
        });
        let words = {
            let mut holder = starter.scope.command(&starter.program, "f00d");
            starter.name(&mut holder, "harbour", "f00d", Path::new("/home"), true);
            holder
                .get_args()
                .map(|word| word.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        };
        assert!(
            !words.contains(&kit[0]),
            "a refused kit is named to no holder: {words:?}"
        );
    }

    // Followup 507(c): a plain run is for a home another may have written,
    // so no shell start file there may run before its command: not the
    // home's .profile, nor a file ENV or BASH_ENV names.
    #[test]
    fn a_plain_run_reads_no_start_file_in_its_home() {
        let made = tempfile::tempdir().expect("a temporary home");
        // Where it leads, as a Mac's temporary folder is behind a link.
        let home = fs::canonicalize(made.path()).expect("the home's place");
        let marker = |file: &str| home.join(format!("{file}.read"));
        // Each start file, if read, leaves a marker of its own in the home.
        let start_files = [
            (".profile", "the home's .profile"),
            ("env.sh", "the file ENV names"),
            ("bash_env.sh", "the file BASH_ENV names"),
        ];
        for (file, _) in start_files {
            let leave = format!(": > '{}'\n", marker(file).display());
            fs::write(home.join(file), leave).expect("a start file");
        }
        let run = |words: &[String]| {
            Command::new(&words[0])
                .args(&words[1..])
                .arg("true")
                .env("HOME", &home)
                .env("ENV", home.join("env.sh"))
                .env("BASH_ENV", home.join("bash_env.sh"))
                .output()
                .expect("the plain run starts")
        };
        let plain = plain_run("harbour", None, &home);
        let ran = run(&plain);
        assert!(
            ran.status.success(),
            "the plain run of true ends well: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
        for (file, named) in start_files {
            assert!(!marker(file).exists(), "a plain run read {named}");
        }
        // The same run, its shell's flags turned to the held session's
        // (`login_shell`'s, `-lic`), reads the home's .profile
        // and the file ENV names, so the markers missing above are the
        // plain run's doing, not a shell's that reads nothing whatever it
        // is told.
        let mut as_a_login = plain;
        let flags = as_a_login
            .iter()
            .position(|word| word == "-c")
            .expect("the plain run's flags");
        "-lic".clone_into(&mut as_a_login[flags]);
        let ran = run(&as_a_login);
        for &(file, named) in &start_files[..2] {
            assert!(
                marker(file).exists(),
                "a login shell's run reads {named}: {}",
                String::from_utf8_lossy(&ran.stderr)
            );
        }
        // No shell named sh reads the file BASH_ENV names, whatever its
        // flags, so no run can show that file passed over: its case guards
        // only a plain run's shell turned to bash by name, and its marker
        // is shown to be left when read, as no run of sh would read it.
        for &(file, named) in &start_files[2..] {
            let read = Command::new(the_shell())
                .args(["-c", r#". "$1""#, "sh"])
                .arg(home.join(file))
                .status()
                .expect("a shell reads the start file");
            assert!(
                read.success() && marker(file).exists(),
                "{named} leaves its marker when read"
            );
        }
    }

    #[test]
    fn a_holder_is_told_the_worker_socket_only_where_its_node_serves_one() {
        let told = |worker_socket: Option<&str>| {
            let starter = Starter {
                program: PathBuf::from("/bin/mycelium"),
                scope: Scope::None,
                kit: None,
                worker_socket: worker_socket.map(PathBuf::from),
            };
            let mut holder = starter.scope.command(&starter.program, "f00d");
            starter.tell_worker_socket(&mut holder);
            holder
                .get_envs()
                .find(|(name, _)| *name == WORKER_SOCKET_SAID)
                .map(|(_, value)| value.map(|value| value.to_string_lossy().into_owned()))
        };
        assert_eq!(
            told(Some("/run/mycelium/work-worker.sock")),
            Some(Some("/run/mycelium/work-worker.sock".to_owned())),
            "a node serving a worker socket tells each holder it"
        );
        assert_eq!(
            told(None),
            Some(None),
            "one serving none takes away whatever its own environment named"
        );
    }

    #[test]
    fn a_start_begins_in_the_folder_it_names_under_home_or_else_at_home() {
        let home = tempfile::tempdir().expect("a temporary home");
        let home = home.path();
        let src = home.join("src").join("core.nix");
        fs::create_dir_all(&src).expect("a checkout is made");
        let cases = [
            (Some(Path::new("src/core.nix")), src.clone()),
            (Some(src.as_path()), src.clone()),
            (Some(Path::new("src/elsewhere")), home.to_owned()),
            (Some(Path::new("/no/such/folder")), home.to_owned()),
            (None, home.to_owned()),
        ];
        for (asked, begins) in cases {
            assert_eq!(begins_in(asked, home), begins, "asked for {asked:?}");
        }
    }

    #[test]
    fn a_strict_start_refuses_a_folder_the_machine_hasnt_naming_both() {
        let home = tempfile::tempdir().expect("a temporary home");
        let home = home.path();
        let src = home.join("src").join("core.nix");
        fs::create_dir_all(&src).expect("a checkout is made");
        let begun = |folder: Option<&Path>, strict| {
            let needs = if strict {
                Needs::ItsFolder
            } else {
                Needs::Nothing
            };
            begins_strictly(folder, needs, home, "tern")
        };
        assert_eq!(
            begun(Some(Path::new("src/core.nix")), true),
            Ok(src.clone())
        );
        assert_eq!(
            begun(None, true),
            Ok(home.to_owned()),
            "none named, it begins at home"
        );
        assert_eq!(
            begun(Some(Path::new("src/elsewhere")), false),
            Ok(home.to_owned()),
            "one not strict begins at home"
        );
        assert_eq!(
            begun(Some(Path::new("src/core.nix")), false),
            Ok(src.clone()),
            "one not strict begins in a folder that's there"
        );
        fs::write(home.join("notes"), "").expect("a file is made");
        assert_eq!(
            begun(Some(Path::new("notes")), true),
            Err("tern has no folder notes, which the start names".to_owned()),
            "a file is no folder"
        );
        assert_eq!(
            begun(Some(&src), true),
            Ok(src.clone()),
            "a full path is that path"
        );
        assert_eq!(
            begun(Some(Path::new("src/elsewhere")), true),
            Err("tern has no folder src/elsewhere, which the start names".to_owned()),
            "the refusal names the machine and the folder"
        );
        let gone = home.join("gone");
        assert_eq!(
            begun(Some(&gone), true),
            Err(format!(
                "tern has no folder {}, which the start names",
                gone.display()
            )),
            "a full path it hasn't, too"
        );
    }

    #[test]
    fn a_start_that_cant_write_home_is_refused_beginning_there() {
        let home = tempfile::tempdir().expect("a temporary home");
        let home = home.path();
        let src = home.join("src").join("core.nix");
        fs::create_dir_all(&src).expect("a checkout is made");
        let begun =
            |folder: Option<&Path>| begins_strictly(folder, Needs::AwayFromHome, home, "tern");
        let at_home = Err(
            "tern would begin this start at home, which its strict fence won't let \
                           it write, so the start must name the folder of the work it's for"
                .to_owned(),
        );
        assert_eq!(begun(Some(Path::new("src/core.nix"))), Ok(src));
        assert_eq!(begun(None), at_home, "none named would begin at home");
        assert_eq!(begun(Some(home)), at_home, "so would home named");
        assert_eq!(begun(Some(Path::new("."))), at_home, "however it's named");
        assert_eq!(
            begun(Some(Path::new("src/elsewhere"))),
            Err("tern has no folder src/elsewhere, which the start names".to_owned()),
            "and one it hasn't is refused naming it"
        );
    }

    #[test]
    fn a_machine_refusing_a_start_for_its_folder_alone_is_told_however_wrapped() {
        let home = tempfile::tempdir().expect("a home");
        let folder = Path::new("src/rows");
        let refused = begins_strictly(Some(folder), Needs::ItsFolder, home.path(), "tern")
            .expect_err("tern hasn't it");
        assert!(lacks_folder(&refused, "tern", folder));
        let relayed =
            format!("tern takes a relayed start as an agent's, and refused it: {refused}");
        assert!(lacks_folder(&relayed, "tern", folder), "wrapped: {relayed}");
        assert!(
            !lacks_folder(&refused, "ern", folder),
            "another machine's refusal is no answer about this one"
        );
        assert!(
            !lacks_folder(&refused, "tern", Path::new("src/other")),
            "nor another folder's"
        );
        let silent = "tern didn't answer within 90s";
        assert!(!lacks_folder(silent, "tern", folder), "nor no answer");
    }
}
