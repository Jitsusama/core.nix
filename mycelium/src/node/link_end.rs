//! Whether the process asking a relayed start of this node may speak as
//! a link's end, so a session here can't claim a link proved what it
//! didn't, and whether the one asking to carry this node's asks of a
//! machine is the end of its link with that machine.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::Shared;
use super::asker::{self, Processes};
use crate::store::{self, Store};

/// Why [`asker::unclaimed_because`] tells an asker an agent's only for
/// want of a person here: nothing of a session or a fence marks it.
const UNMARKED: &str = "nothing marks it an agent's";

/// What [`not_the_persons_because`] says of an asker nothing marks
/// an agent's as it is listed now: only a listing that told nothing
/// as it was judged can have made it one, where no hold was counted.
pub(super) const TOLD_NOTHING: &str = "its listing told nothing of it as it asked, though nothing \
                                      marks it an agent's now: ask again";

/// Whether process `asker`, which started at `started` as it connected,
/// may speak as the link's end that relays a start here: one the kernel
/// names, its forebears all read, that no pi, pi host or agent's unit
/// runs, that none of `claims`, the sessions whose claims mark it as
/// theirs, holds, and that no fence marks by privileges it can't gain
/// or mounts of its own. Neither mark is shed once set, so a session pi
/// fenced as this node's own account, which can open its socket, can't
/// say a link's key proved its relay, even forked away from the pi that
/// started it. Nor may one its account's service manager started
/// outside this node's own unit ([`shed_by_its_manager`]), which a
/// session can ask for to come out with neither mark. On a machine no
/// person works on, which tells every asker an agent's, the kernel
/// beneath is read alike.
///
/// It errs towards no: it asks the kernel's own folder alone, so a
/// machine whose processes are told some other way, as a Mac's are,
/// keeps no proof; it takes a barred asker as fenced even where the
/// node is barred too, though the judging of the person allows that;
/// and it reads the asker's start again after judging it, so an id
/// taken again by another process since it connected, which might be
/// unmarked, is never judged in its place.
#[must_use]
pub(super) fn speaks_for_a_link(
    asker: Option<i32>,
    started: Option<u64>,
    claims: &[String],
    processes: &Processes,
) -> bool {
    no_links_end_because(asker, started, claims, processes).is_none()
}

/// Why process `asker`, which started at `started` as it connected,
/// may not speak as a link's end ([`speaks_for_a_link`]), in words a
/// log line can say, or nothing where it may: the first that holds of
/// what the kernel doesn't name, a session's claim, a mark of a fence
/// or an agent's unit, privileges it can't gain, a start by its
/// account's service manager and an id taken again. A line that said
/// only that the asker was no link's end left an agents' machine's own
/// link, which looked from outside as one that speaks, with no cause to
/// mend.
#[must_use]
pub(super) fn no_links_end_because(
    asker: Option<i32>,
    started: Option<u64>,
    claims: &[String],
    processes: &Processes,
) -> Option<String> {
    let Processes::Folder(procs) = processes.kernel() else {
        return Some("this machine's processes aren't told by the kernel's own folder".to_owned());
    };
    let Some(pid) = asker else {
        return Some(asker::UNNAMED.to_owned());
    };
    let Some(ticks) = started else {
        return Some("when it started couldn't be read as it connected".to_owned());
    };
    // Quoted, since a presence may say anything as its session.
    if let Some(session) = claims.first() {
        return Some(format!("the claim of session {session:?} marks it"));
    }
    let unclaimed = asker::unclaimed_because(asker, processes.kernel());
    // Read once the judging above found no mark, so it is unread
    // here only where the node is barred itself or it went since.
    let barred = (unclaimed == UNMARKED).then(|| asker::barred(procs, &pid.to_string()));
    let cause = if unclaimed != UNMARKED {
        unclaimed
    } else if barred == Some(Some(true)) {
        "it is barred from gaining privileges, as this node is too"
    } else if barred == Some(None) {
        asker::BAR_UNREAD
    } else if let Some(shed) = shed_by_its_manager(procs, pid) {
        shed
    } else if asker::started(procs, pid) != Some(ticks) {
        "its process id was taken again since it connected, or when it started can't be \
         read now"
    } else {
        return None;
    };
    Some(cause.to_owned())
}

/// What a refused word of how lines fare says, beside its cause, of
/// a process the kernel's own folder shows no longer
/// ([`Shared::says_for_none_because`]).
const LEFT: &str = ", and the kernel's folder shows no such process now, as where one says its \
                    word and leaves";

/// The longest name of a machine that a refused `Carry` is told, and
/// the log says: as long as a mesh name gets.
const NAMED_MOST: usize = 64;

/// How often a node says in its log that it refused a `Carry`.
const REFUSAL_SAID_EVERY: Duration = Duration::from_secs(60 * 60);

/// When each node in this process last said in its log that it
/// refused a `Carry`, by its socket. Whoever asks chooses the machine
/// it names and asks as often as it likes, so the log says one
/// refusal in [`REFUSAL_SAID_EVERY`], however many there are, and
/// each asker is still answered why.
static REFUSAL_SAID: Mutex<BTreeMap<PathBuf, Instant>> = Mutex::new(BTreeMap::new());

impl<S: Store> Shared<S> {
    /// Whether the process asking may carry what this node asks of
    /// `machine`, as the end of a link that machine dialled does over
    /// a `Carry` connection ([`crate::link::carried`]). Whoever
    /// carries them is handed every ask the node makes of that
    /// machine, answers each as that machine, and takes the place of
    /// the link that reached it before. So only a process the
    /// kernel's own word of it proves the end of this node's link
    /// with `machine` does, never a word it says
    /// ([`Self::ends_no_link_because`]). It is judged once, when it
    /// asks to carry.
    ///
    /// # Errors
    ///
    /// Why it may not, which the log says too, once in
    /// [`REFUSAL_SAID_EVERY`] however many are refused.
    pub(super) async fn carries_for(&self, machine: &str) -> Result<(), String> {
        let why = if matches!(self.processes.kernel(), Processes::Folder(_)) {
            let (shared, with) = (self.clone(), machine.to_owned());
            // Apart from the node's one thread: it is files, as many
            // as the asker opened.
            (tokio::task::spawn_blocking(move || shared.ends_no_link_because(&with)).await)
                .unwrap_or_else(|error| Some(format!("it couldn't be judged: {error}")))
        } else {
            self.relays_no_link_because().await
        };
        let Some(why) = why else {
            return Ok(());
        };
        let named = match store::folders::safe(machine) {
            Ok(named) if named.len() <= NAMED_MOST => named,
            _ => "a machine by no mesh name",
        };
        let refusal = format!(
            "the process that asked to carry this node's asks of {named} isn't proved the \
             end of its link with it: {why}, so it carries none"
        );
        let now = Instant::now();
        let lately = |said: &Instant| now.saturating_duration_since(*said) < REFUSAL_SAID_EVERY;
        let mut said = REFUSAL_SAID
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !said.get(&self.node).is_some_and(lately) {
            said.insert(self.node.clone(), now);
            said!("mycelium: {refusal}; said once an hour, however many are refused");
        }
        Err(refusal)
    }

    /// Whether the process asking relays as the end of this node's
    /// link with `from`, so that a start it relays counts beside that
    /// machine's relays alone ([`crate::node::starts::Kept::relay`]):
    /// it may speak as a link's end, no session's claim in `claims`
    /// marking it, and holds this node's claim on `from`
    /// ([`Self::ends_link_with`]), on a machine whose sessions run as
    /// an account of their own. Where they run as the node's, a
    /// process of that account nothing marks could take a claim no
    /// link holds and so name any machine. Until 8 December 2026 an
    /// asker that spoke as a link's end named the machine itself, and
    /// each name it said bought a cell's number of its own.
    pub(super) async fn relays_as_end_of(&self, from: &str, claims: &[String]) -> bool {
        if !self.starts_apart {
            return false;
        }
        let (shared, with, claims) = (self.clone(), from.to_owned(), claims.to_vec());
        // Apart from the node's one thread: it is files, as many as
        // the asker opened.
        tokio::task::spawn_blocking(move || shared.ends_link_with(&with, &claims))
            .await
            .is_ok_and(|ends| ends.is_some())
    }

    /// Why the process asking isn't proved the end of this node's
    /// link with `machine` ([`Self::carries_for`]), where the
    /// kernel's own folder tells this machine's processes, or nothing
    /// where it is: one that may speak as a link's end and holds
    /// this node's claim on `machine` ([`Self::ends_link_with`]).
    /// One link holds a claim at a time, so while a link of the
    /// node's own, or another end, holds a machine's, no other
    /// process is taken to carry that machine's asks. No session's
    /// claim is counted against the asker, as one is for a relay's
    /// proof: a session writes its own and may name any process, a
    /// forebear of every link's end among them, and counted here it
    /// would cost the machine its links and not the asker a looser
    /// fence. So the kernel's marks and the claim held judge it
    /// alone. It errs towards no as those marks do: an end barred
    /// from gaining privileges carries nothing even where its node is
    /// barred too, nor one that sees other mounts than the node
    /// does, nor one the account's service manager started outside
    /// the node's own unit, nor one whose control group can't be
    /// read, and the cause said names which.
    fn ends_no_link_because(&self, machine: &str) -> Option<String> {
        if self.ends_link_with(machine, &[]).is_some() {
            return None;
        }
        Some(self.unproved_because(&[]))
    }

    /// Why the process asking, which [`Self::ends_link_with`] found
    /// no end of this node's link with a machine, `claims` counted
    /// against it, isn't proved one: the first cause it may not
    /// speak as a link's end at all ([`no_links_end_because`]), or
    /// else that it holds no claim on that machine.
    fn unproved_because(&self, claims: &[String]) -> String {
        let (client, began) = (self.client, self.client_started);
        let unheld = if self.keeps.is_err() {
            "this node couldn't say where it keeps its state, so no claim on that machine \
             can be read of the process"
        } else {
            "it holds no claim on that machine under this node's state folder, as the end \
             of its link does while it runs"
        };
        no_links_end_because(client, began, claims, &self.processes)
            .unwrap_or_else(|| unheld.to_owned())
    }

    /// Why the process asking, which [`Self::ends_link_with`] found
    /// no end of this node's link with a machine, `claims` counted
    /// against it, may not say how lines fare there
    /// ([`Self::says_as_end_of`]), in words that follow «the process
    /// that said how lines fare with a machine»: its cause
    /// ([`Self::unproved_because`]), as a refused `Carry` says its
    /// own, where one line that said every cause at once said none.
    /// Of one the kernel's folder shows no longer it says that too,
    /// beside the cause and never in its place: an end that says a
    /// word and leaves is gone by the time a node that answers late
    /// judges it, one just begun among them, and so is a session's
    /// own process that does the same. Where its start was read as
    /// it connected, its claim is the cause said for as long as
    /// its presence stands here, living or parked; where it
    /// wasn't, the unread start is, which comes ahead of any
    /// claim. Once the presence neither lives nor says it is
    /// parked no claim is found for it, nor is one for a process
    /// below a claimed one that left, the way up being read from
    /// its own folder: each is refused as a link's end that left
    /// is. It is what the folder shows this node as the refusal
    /// is worded, after the judging, so it says nothing of when
    /// the process went.
    pub(super) fn says_for_none_because(&self, claims: &[String]) -> String {
        let why = self.unproved_because(claims);
        let left = match (self.client, self.processes.kernel()) {
            (Some(pid), Processes::Folder(procs)) => matches!(asker::start(procs, pid), Ok(None)),
            _ => false,
        };
        let left = if left { LEFT } else { "" };
        format!("isn't proved the end of its link with it: {why}{left}")
    }

    /// Why the process asking carries nothing where the kernel's own
    /// folder doesn't tell this machine's processes, as on a Mac
    /// ([`Self::carries_for`]), or nothing where it does. No claim
    /// can be read of a process there. Where a person works it is
    /// one that may relay as a link's end ([`asker::relays`]): the
    /// node's own, or one judged the person's, as an end an ssh
    /// login runs is. That says less than a claim does: it isn't
    /// held to the machine it names, and a process that left the
    /// session that started it is judged the person's too, since
    /// the names of its forebears are all that tell a session's
    /// process from the person's there. No session's claim is
    /// counted here either. Where no person works
    /// every asker is judged an agent's, a link's end among them, so
    /// any carries, as before a `Carry` was judged. The refusal ends
    /// with the step that judged it no person's
    /// ([`not_the_persons_because`]): until 9 December 2026 it said
    /// none, and a Mac's end refused once as its node started left
    /// nothing to tell a slow listing from a pi above it.
    async fn relays_no_link_because(&self) -> Option<String> {
        if self.processes.is_unattended() {
            return None;
        }
        let (client, processes) = (self.client, self.processes.clone());
        // Apart from the node's one thread: it lists every process.
        let judging = move || {
            let by = asker::judge(client, &processes, &[]);
            (!asker::relays(client, by)).then(|| not_the_persons_because(client, &processes, &[]))
        };
        match tokio::task::spawn_blocking(judging).await {
            Ok(None) => None,
            Ok(Some(step)) => Some(format!(
                "the kernel's own folder tells no process here, and it isn't judged the \
                 person's, as the end of a link an ssh login runs is: {step}"
            )),
            Err(error) => Some(format!("it couldn't be judged: {error}")),
        }
    }
}

/// Why process `asker` wasn't judged the person's on a machine whose
/// processes a listing tells, as a Mac's, in words a refusal can end
/// with: the nearest of `above`, the sessions claiming it, or the
/// step [`asker::unclaimed_because`] names. That reads the listing
/// again, so one that told nothing in time as the asker was judged
/// may tell it unmarked now, which is said as it is
/// ([`TOLD_NOTHING`]). A session's name is quoted, since a presence
/// may say anything as its session, and where no person works here
/// that is the step, whatever a listing tells.
pub(super) fn not_the_persons_because(
    asker: Option<i32>,
    processes: &Processes,
    above: &[String],
) -> String {
    if let Some(session) = above.first() {
        return format!("session {session:?} claims it");
    }
    if processes.is_unattended() {
        return "no person works here, so every asker is an agent's".to_owned();
    }
    match asker::unclaimed_because(asker, processes) {
        UNMARKED => TOLD_NOTHING.to_owned(),
        step => step.to_owned(),
    }
}

/// Why process `pid` in `procs` is taken to run below the account's
/// service manager, a `user@UID.service` in its control group, but
/// outside this node's own, as `procs/self` reads it: equal to it or
/// below it; nothing where it isn't. Each of the three ways it holds
/// is mended in another place, so each has its own words. What
/// `systemd-run --user` starts runs as a child of that manager, so it
/// comes out with no mark a fence set, while the links a node run as a
/// user service dials stay within its own unit. It errs towards yes: an
/// asker whose group can't be read is taken as shed, and so is any
/// below the manager where the node's own can't be.
fn shed_by_its_manager(procs: &Path, pid: i32) -> Option<&'static str> {
    let group = |of: &str| {
        fs::read_to_string(procs.join(of).join("cgroup"))
            .ok()
            .and_then(|said| {
                said.lines()
                    .find_map(|line| line.strip_prefix("0::").map(str::to_owned))
            })
    };
    let Some(its) = group(&pid.to_string()) else {
        return Some("its control group can't be read");
    };
    let below_a_manager = its
        .split('/')
        .any(|part| part.starts_with("user@") && part.ends_with(".service"));
    if !below_a_manager {
        return None;
    }
    let Some(node) = group("self") else {
        return Some(
            "its account's service manager runs it, and this node's own control group \
             can't be read to tell it from one within its unit",
        );
    };
    let within = its
        .strip_prefix(node.as_str())
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    (!within).then_some("its account's service manager runs it outside this node's own unit")
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    /// A stand-in for `/proc` holding each of `processes`, by its id,
    /// name, parent and control group, each started at [`began`].
    fn procs(processes: &[(i32, &str, i32, &str)]) -> tempfile::TempDir {
        let procs = tempfile::tempdir().expect("a stand-in for /proc");
        for (pid, name, parent, group) in processes {
            let process = procs.path().join(pid.to_string());
            fs::create_dir(&process).expect("its folder is made");
            fs::write(
                process.join("status"),
                format!("Name:\t{name}\nState:\tS (sleeping)\nPPid:\t{parent}\n"),
            )
            .expect("its status is written");
            fs::write(process.join("cgroup"), format!("0::/{group}\n"))
                .expect("its group is written");
            starts(procs.path(), *pid, began(*pid));
        }
        procs
    }

    /// When the stand-in's process `pid` started, in clock ticks.
    fn began(pid: i32) -> u64 {
        u64::try_from(pid).expect("a pid") * 10
    }

    /// Has process `pid` in `procs` say it started at `ticks`, as the
    /// twentieth field after its name in its `stat`.
    fn starts(procs: &Path, pid: i32, ticks: u64) {
        let before = "S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0";
        let stat = format!("{pid} (mycelium) {before} {ticks} 0 0\n");
        fs::write(procs.join(pid.to_string()).join("stat"), stat).expect("its stat is written");
    }

    fn barred(procs: &Path, pid: i32) {
        let status = procs.join(pid.to_string()).join("status");
        let said = fs::read_to_string(&status).expect("its status");
        fs::write(&status, format!("{said}NoNewPrivs:\t1\n")).expect("it is barred");
    }

    #[test]
    fn only_a_link_end_no_session_or_fence_marks_speaks_for_a_link() {
        let procs = procs(&[
            (30, "sshd", 1, "system.slice/sshd.service"),
            (31, "mycelium", 30, "system.slice/sshd.service"),
            (40, "pi", 1, "system.slice/mycelium.service"),
            (41, "mycelium", 40, "system.slice/mycelium.service"),
            // Forked away from its pi, so no pi is among its forebears.
            (50, "mycelium", 1, "system.slice/mycelium.service"),
        ]);
        barred(procs.path(), 50);
        let kernel = Processes::Folder(procs.path().to_owned());
        let unattended = Processes::Folder(procs.path().to_owned()).unattended();
        let speaks = |pid: i32, processes: &Processes| {
            speaks_for_a_link(Some(pid), Some(began(pid)), &[], processes)
        };
        for processes in [&kernel, &unattended] {
            assert!(speaks(31, processes), "the link's end, under sshd");
            assert!(!speaks(41, processes), "a session below pi");
            assert!(
                !speaks(50, processes),
                "one a fence barred from gaining privileges, though pi is gone"
            );
            assert!(
                !speaks_for_a_link(None, None, &[], processes),
                "one the kernel doesn't name"
            );
            assert!(!speaks(60, processes), "one nothing can be read of");
            assert!(
                !speaks_for_a_link(Some(31), None, &[], processes),
                "one whose start wasn't read as it connected"
            );
        }
    }

    #[test]
    fn an_id_taken_again_since_it_connected_speaks_for_no_link() {
        let procs = procs(&[
            (30, "sshd", 1, "system.slice/sshd.service"),
            (31, "mycelium", 30, "system.slice/sshd.service"),
        ]);
        let kernel = Processes::Folder(procs.path().to_owned());
        // A fenced process connected as 31 and went, and a link's end
        // then took 31, unmarked, while the connection stayed open.
        let connected = began(31) - 1;
        assert!(
            !speaks_for_a_link(Some(31), Some(connected), &[], &kernel),
            "the process judged isn't the one that connected"
        );
    }

    #[test]
    fn a_barred_asker_speaks_for_no_link_though_the_node_is_barred_too() {
        let procs = procs(&[
            (30, "sshd", 1, "system.slice/sshd.service"),
            (31, "mycelium", 30, "system.slice/sshd.service"),
        ]);
        fs::create_dir(procs.path().join("self")).expect("the node's folder is made");
        fs::write(procs.path().join("self").join("status"), "NoNewPrivs:\t1\n")
            .expect("the node is barred");
        barred(procs.path(), 31);
        let kernel = Processes::Folder(procs.path().to_owned());
        assert!(
            !speaks_for_a_link(Some(31), Some(began(31)), &[], &kernel),
            "a node run barred, as a basin's exec runs it, keeps no proof from a barred asker"
        );
    }

    #[test]
    fn an_asker_a_sessions_claim_marks_speaks_for_no_link() {
        let procs = procs(&[
            (30, "sshd", 1, "system.slice/sshd.service"),
            (31, "mycelium", 30, "system.slice/sshd.service"),
        ]);
        let kernel = Processes::Folder(procs.path().to_owned());
        let unattended = Processes::Folder(procs.path().to_owned()).unattended();
        let claimed = ["s-harbour".to_owned()];
        for processes in [&kernel, &unattended] {
            assert!(
                speaks_for_a_link(Some(31), Some(began(31)), &[], processes),
                "unclaimed, the link's end"
            );
            assert!(
                !speaks_for_a_link(Some(31), Some(began(31)), &claimed, processes),
                "one a session's claim marks as that session's, though nothing else does"
            );
        }
    }

    // `systemd-run --user` starts what a session asks as a child of the
    // account's service manager, so it comes out with neither mark a
    // fence set. A node run as a user service dials its links from its
    // own unit, so an end within that unit speaks, as one under SSH's
    // session does; any other below the manager speaks for no link.
    #[test]
    fn an_end_below_the_service_manager_speaks_only_from_the_nodes_own_unit() {
        let manager = "user.slice/user-1000.slice/user@1000.service";
        let node = format!("{manager}/agents.slice/mycelium.service");
        let run = format!("{manager}/app.slice/run-u7.scope");
        let held = format!("{manager}/agents.slice/mycelium-pi-f3d9.scope");
        let beside = format!("{manager}/agents.slice/mycelium.service-tern.scope");
        let procs = procs(&[
            (30, "sshd", 1, "system.slice/sshd.service"),
            (
                31,
                "mycelium",
                30,
                "user.slice/user-1000.slice/session-4.scope",
            ),
            (40, "mycelium", 1, node.as_str()),
            (41, "mycelium", 40, node.as_str()),
            (50, "mycelium", 1, run.as_str()),
            (60, "mycelium", 1, held.as_str()),
            (70, "mycelium", 1, beside.as_str()),
        ]);
        let kernel = Processes::Folder(procs.path().to_owned());
        let speaks = |pid: i32| speaks_for_a_link(Some(pid), Some(began(pid)), &[], &kernel);
        let because = |pid: i32| {
            no_links_end_because(Some(pid), Some(began(pid)), &[], &kernel).unwrap_or_default()
        };
        assert!(
            !speaks(41),
            "an end below the manager, where the node's own unit can't be read"
        );
        // Each way the manager's bar holds is mended in another place,
        // so each says which it was (our council, F3).
        assert!(
            because(41).contains("this node's own control group can't be read"),
            "which says the node's own group is the one unread: {}",
            because(41)
        );
        assert!(speaks(31), "though one under SSH's session still speaks");
        fs::create_dir(procs.path().join("self")).expect("the node's folder is made");
        fs::write(
            procs.path().join("self").join("cgroup"),
            format!("0::/{node}\n"),
        )
        .expect("the node's unit is written");
        assert!(speaks(31), "the link's end, under SSH's session");
        assert!(speaks(41), "a link the node dialled, within its own unit");
        assert!(!speaks(50), "one `systemd-run --user` started");
        assert!(
            because(50).ends_with("runs it outside this node's own unit"),
            "which says its unit is the bar, and no group unread: {}",
            because(50)
        );
        assert!(!speaks(60), "a session the node started, in its own scope");
        assert!(
            !speaks(70),
            "one in a unit whose name only begins as the node's"
        );
    }
}
