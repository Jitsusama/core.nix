//! What a worker's session may do with the hold it runs in, which the
//! node finds by the kernel's word for the asking process and never by
//! anything the session says: name it, so its presence says which hold
//! it is, end it, name the program it starts with next, take that
//! naming back, mark it parked, and read who started it and the
//! record its holder keeps of it.

use std::path::Path;

use rustix::fs::{Mode, OFlags};
use tokio::net::unix::OwnedWriteHalf;

use super::super::ended::sessions_held;
use super::super::{Shared, write};
use super::{Asked, Processes, Reply, Said, reads};
use crate::declared::Kind;
use crate::hold::Held;
use crate::hold::outcome::asked_by;
use crate::store::Store;

mod arriving;
pub(super) mod marks;
pub(super) mod settle;
mod started;
mod steers;
mod timed;
pub(super) use started::{Started, started, tell_started};

/// The most a command named for a hold may be, in bytes, as a sprout's
/// words.
const COMMAND_MOST: usize = 8192;

/// The most words a command named for a hold may be: its bytes bound
/// no number of empty ones.
const WORDS_MOST: usize = 64;

/// What a naming at once writes as its hold's wake ([`mark`]): a mark
/// of its own, which neither a steer nor a naming from outside
/// ([`crate::hold::name_next`]) writes, so taking the naming back
/// ([`take_back`]) leaves a wake another wrote. A holder reads only
/// that a wake stands, never what it holds.
const OWN: &[u8] = b"{\"named\":\"own\"}\n";

/// The program a session names for the hold it runs in to start with
/// next, as a program allowed into its held folder writes the file
/// `MYCELIUM_AGAIN` names: a worker's session can't, the folder being
/// its node's alone, so a bare pi woken on a worker came back bare and none
/// could start again in place. It is a connection's first and only ask, and
/// a field it doesn't know is refused, so a word meant as `at_once` and
/// written wrongly never reads as a plain naming.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Naming {
    /// The program and its arguments.
    command: Vec<String>,
    /// Whether the hold starts it at once when its program next exits
    /// as parked, as one that wrote its own wake does, rather than
    /// parking until it is woken.
    #[serde(default)]
    at_once: bool,
}

impl Naming {
    /// Names this command as what the hold kept in `held` that the
    /// process `client`, its number and when it started as read when it
    /// connected, runs in starts with next, answering which hold, or
    /// why not. It is written where the holder reads the program's own
    /// word, whole, so one named from outside still wins over it, and
    /// it runs through the hold's launcher as any command of that hold
    /// does. That launcher bounds it only where the node keeps its
    /// starts `apart`, each run as an account of its own, as a worker's
    /// are: where they run as the node's own, a hold of pi runs within
    /// no more than the word that has pi fence itself, so a command
    /// named here would start as the account does, and a program there
    /// writes the file itself. So it is refused there. And a launcher
    /// bounds it only for a hold this node started within one and has
    /// not said stricter since, which `said` tells of the hold found,
    /// handed the record its holder keeps as it was read to find it:
    /// one the node said the agent fence of, and nothing else. A hold
    /// it said no fence of may be one a terminal started with no
    /// launcher at all, whose named command would start as the
    /// holder's account; and one it says is strict may have been
    /// started looser, its session saying strict since, so a command
    /// named for it would start within the looser launcher. And that
    /// launcher was chosen for pi, so a command that isn't pi
    /// reopening a session and nothing more is refused
    /// ([`reopens_a_session`]): any process below the hold's program
    /// may ask, as any may end it, and the node can't hold the asker
    /// to the hold's own pi; the session and the model it names are
    /// its asker's choice. A naming that fails leaves none half made
    /// ([`Self::written`]). The process
    /// judged is the one that connected only where
    /// it started when that one did, read again once its hold is found,
    /// so one that took a dead asker's number names no other hold's
    /// program; a machine that can't say when a process started names
    /// none.
    pub(super) fn name(
        &self,
        held: &Path,
        (pid, started): (i32, Option<u64>),
        processes: &Processes,
        apart: bool,
        said: &dyn Fn(&Held) -> Result<Option<Kind>, String>,
    ) -> Reply {
        if !apart {
            return Err(
                "this node's sessions run as its own account, where what a hold starts within \
                 fences no command named for it: its program names the next in the file \
                 MYCELIUM_AGAIN names"
                    .to_owned(),
            );
        }
        if self.command.first().is_none_or(String::is_empty) {
            return Err("a command names a program".to_owned());
        }
        let bytes: usize = self.command.iter().map(String::len).sum();
        if self.command.len() > WORDS_MOST || bytes > COMMAND_MOST {
            return Err(format!(
                "a command named may be {WORDS_MOST} words and {COMMAND_MOST} bytes at most"
            ));
        }
        if self.command.iter().any(|word| word.contains('\0')) {
            return Err(
                "a command's words hold no NUL, which no program is started with".to_owned(),
            );
        }
        let record = told_hold(held, (pid, started), processes)?;
        let id = record.id.clone();
        match said(&record)? {
            Some(Kind::Fence) => {}
            Some(Kind::Strict) => {
                return Err(format!(
                    "this node says {id} runs strictly fenced, and a command named for it \
                     would start within what the hold was first started in, which may be \
                     looser, so it is named none"
                ));
            }
            Some(Kind::None) | None => {
                return Err(format!(
                    "this node said no fence it started {id} in, so nothing is known to \
                     bound a command named for it"
                ));
            }
        }
        if !reopens_a_session(&self.command) {
            return Err(NOT_PI.to_owned());
        }
        if let Err(error) = self.written(held, &id) {
            said!("{id}, held here, couldn't be named its next program: {error}");
            return Err(format!("{id}'s next program couldn't be named: {error}"));
        }
        said!("{id}, held here, starts next with a program the worker's session in it named");
        Ok(Said::Named { held: id })
    }

    /// Writes this naming for the hold `id` kept in `held`: its again
    /// file, whole, and then its wake where it starts at once. One
    /// that fails leaves none half made. Before its again file is in
    /// place it has changed nothing a holder reads, so an earlier
    /// naming stands as it was answered. After, the earlier one is
    /// written over already, so where its wake can't be written the
    /// whole naming is taken back ([`take_back`]): its asker, told it
    /// wasn't named, goes on as one that named nothing, and the log
    /// says that it was taken back, or that it couldn't be. Each file
    /// is staged under a name the hold has one of, which no two
    /// namings write at once: a naming runs whole, never yielding, on
    /// the node's one thread.
    fn written(&self, held: &Path, id: &str) -> std::io::Result<()> {
        let body = serde_json::to_vec(&self.command).map_err(std::io::Error::other)?;
        let writing = held.join(format!(".{id}.again"));
        let placed = std::fs::write(&writing, body)
            .and_then(|()| std::fs::rename(&writing, crate::hold::again(held, id)));
        if let Err(error) = placed {
            let _ = std::fs::remove_file(&writing);
            return Err(error);
        }
        if !self.at_once {
            return Ok(());
        }
        mark(held, id, &crate::hold::wake(held, id)).inspect_err(|_| match take_back(held, id) {
            Ok(_) => {
                said!("{id}'s naming, its wake unwritten, was taken back whole, any before it too");
            }
            Err(error) => said!(
                "{id}'s naming, its wake unwritten, couldn't be taken back, so what it \
                 named may stand: {error}"
            ),
        })
    }
}

/// Why a command that isn't pi reopening a session is named for none.
const NOT_PI: &str = "a command named for a hold is pi, --session and a session's bare id or \
                      its record's whole path, then at most the model it runs (--model, \
                      --models, --provider, --thinking, each with one word) and, last, \
                      --harness-tree and a harness folder's whole path: what the hold \
                      starts within was chosen for that program and no other";

/// What the name of a session's record ends in, as pi writes one:
/// `<when>_<id>.jsonl`.
const RECORD: &str = ".jsonl";

/// The flags a session named again may be given after its id, each
/// with one word: they choose its model, and nothing pi loads, reads
/// or opens. The model is its asker's choice, as the session is.
const MODEL_FLAGS: [&str; 4] = ["--model", "--models", "--provider", "--thinking"];

/// The one of [`MODEL_FLAGS`] whose word lists models, by name or by
/// pattern, so it alone holds `,`, between them, and `*`.
const LISTS_MODELS: &str = "--models";

/// The flag a session named again may be given last, once, with a harness folder's whole
/// path, which a cloud machine's launcher takes from pi's words to load that harness, so a
/// session reloaded onto a tree of its harness starts again on it (60I7EB 6856e251; KP0L6A
/// 5797b36e). The node reads nothing there; a launcher that doesn't take it hands it to pi.
const HARNESS_TREE: &str = "--harness-tree";

/// Whether `command` is pi, named bare, reopening one session and doing
/// nothing more: `pi --session` and the session's bare id, of letters,
/// digits, `-` and `_`, or its record's whole path, which opens with
/// `/`, ends as a record does ([`RECORD`]) after a name, and is of
/// letters, digits and `-_./` with neither `..` nor `//`; then any
/// number of pairs of a flag that
/// chooses its model ([`MODEL_FLAGS`]) and one word, a provider's or
/// a model's name and never a path or an address: of letters, digits
/// and `._-/:`, opening with none of `-`, `/` and `.`, and holding
/// neither `..` nor `//`. Where it lists models ([`LISTS_MODELS`])
/// it is such names parted by `,`, each judged so by itself, and
/// each may hold `*`; and last, once, [`HARNESS_TREE`] and a whole path, judged as a
/// record's is but for how it ends. An
/// extension (`-e`), approving its own asks (`-a`), a prompt, a
/// shell or `env` before it, or pi by a path each loads or runs what
/// its asker chose within what the hold's launcher was chosen to
/// bound pi alone in. A record's path has pi open a file its asker
/// chose, as pi and within that launcher still, and the account pi
/// runs as may lay any record where pi finds one by its id, so the
/// path opens nothing the id couldn't; nothing is read at it here,
/// neither that it is a record nor whose. It is taken because pi,
/// given the id of a session whose record lies under another folder
/// than the one it begins in, asks at its terminal whether to fork
/// it there, and a hold nobody is at answers nothing; given the path
/// it asks nothing. It is judged whole and never against the hold's
/// record, whose command a sprout or a harness's spawn opens with
/// `sh` or `env`.
fn reopens_a_session(command: &[String]) -> bool {
    let [program, flag, session, model @ ..] = command else {
        return false;
    };
    let of = |word: &str, also: &[u8]| {
        !word.is_empty()
            && word
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || also.contains(&byte))
    };
    let name = |word: &str, also: &[u8]| {
        of(word, also)
            && !word.starts_with(['-', '/', '.'])
            && !word.contains("..")
            && !word.contains("//")
    };
    let named = |flag: &str, word: &str| {
        if flag == LISTS_MODELS {
            word.split(',').all(|one| name(one, b"._-/:*"))
        } else {
            name(word, b"._-/:")
        }
    };
    let bare = |word: &str| of(word, b"-_") && !word.starts_with('-');
    let whole = |word: &str| {
        word.starts_with('/') && of(word, b"-_./") && !word.contains("..") && !word.contains("//")
    };
    let recorded = |word: &str| {
        let named = word.strip_suffix(RECORD);
        whole(word) && named.is_some_and(|path| !path.ends_with('/'))
    };
    let (pairs, odd) = model.as_chunks::<2>();
    let (pairs, tree) = match pairs {
        [rest @ .., [flag, word]] if flag == HARNESS_TREE => (rest, Some(word)),
        _ => (pairs, None),
    };
    program == "pi"
        && flag == "--session"
        && (bare(session) || recorded(session))
        && odd.is_empty()
        && tree.is_none_or(|word| whole(word))
        && pairs
            .iter()
            .all(|[flag, word]| MODEL_FLAGS.contains(&flag.as_str()) && named(flag, word))
}

/// Whether `command` starts again the own session of the hold whose
/// record is `held` ([`is_its_own`]), and nothing more: pi reopening
/// that session
/// ([`reopens_a_session`]) with each flag of its model
/// ([`MODEL_FLAGS`]) said at most once, which is word for word what
/// a machine's session names as its harness starts it again, or that with
/// its record's path where the id stood ([`session_of`]). Such a naming
/// begins no other program, so it leaves its hold unmarked
/// ([`named`]): until 9 December 2026 a seat's own restart marked
/// its hold for good, and every seat so started again was told of no
/// asker from then on (the owner's ruling of that day, on the desk's
/// read). What runs is not the node's to hold here: the holder
/// starts the bare `pi` in its own environment, as it started the
/// hold's first program, whatever its asker's.
fn resumes_its_own<S: Store>(shared: &Shared<S>, held: &Held, command: &[String]) -> bool {
    let [_, _, session, model @ ..] = command else {
        return false;
    };
    let said = |flag: &str| model.iter().step_by(2).filter(|one| *one == flag).count();
    reopens_a_session(command)
        && MODEL_FLAGS.iter().all(|flag| said(flag) <= 1)
        && is_its_own(shared, held, session)
}

/// The session a word after `--session` names: where it ends as a
/// record does ([`RECORD`]), the id its file's name ends in after
/// its last `_`, or that whole name where it holds none; any other
/// word is the id itself. So a path names the hold's own session
/// only where its name is that id or ends in it after a `_`, as pi
/// writes one, and never by ending in its letters alone.
fn session_of(word: &str) -> &str {
    let Some(path) = word.strip_suffix(RECORD) else {
        return word;
    };
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('_').map_or(name, |(_, id)| id)
}

/// Whether `named`, the word a naming gave after `--session`, is
/// the own session of the hold whose record is
/// `held`: the one the command its holder keeps names
/// ([`sessions_held::named_by`]), present yet or not, each word read as the
/// session it names ([`session_of`]), so an id and its record's
/// path are one session whichever the hold began by and whichever
/// is named after. The record is the one its
/// asker's hold was found by ([`record_of`]), read once: until 10
/// December 2026 it was read again here, and a hold whose record had
/// gone between the two reads had no session of its own, an arm no
/// test held (our council 000106 of that day). That command is its
/// starter's word while the hold is
/// unmarked, and a naming that marked nothing leaves it naming the
/// same session, so no presence, seat or look is asked. The first
/// rule held a session to the node's seating, which is taken of
/// what a presence says, and a held program says a presence of any
/// id it likes: one it minted and said there was seated beside the
/// hold's own, and passed as it (our council 000105 of 9 December
/// 2026, and the seat that reads risk). Only where that command
/// names no session at all, as a sprout's, whose pi makes its own
/// id, it is the seat the node took first in that hold
/// ([`sessions_held::SessionsHeld::first_of`]). That still rests on a presence, so
/// ends of it stay open, each said in PROTOCOL.md. One costs the
/// session a hold was started for its asker: named again while it
/// is not the first that hold has, where the node first saw it long
/// after it began or took another with it or before it, it marks
/// its hold: one whose presence the node kept as it began is taken
/// then, before it can name anything. The
/// others leave a hold unmarked for a session it was not started
/// for: a clock set back makes a later seat the first; where a
/// hold's first seat was moved to another hold, the one seated next
/// is first; a host's conversation seated first that says `hosted`
/// no more is taken as a seat; and a presence a program in the hold
/// said under an id of its own making, seated alone while no seat
/// stood there, is first, at the hold's first look or any later.
fn is_its_own<S: Store>(shared: &Shared<S>, held: &Held, named: &str) -> bool {
    let session = session_of(named);
    let kept = sessions_held::named_by(&held.command);
    if kept.is_empty() {
        shared.in_holds.first_of(&held.id).as_deref() == Some(session)
    } else {
        kept.into_iter().any(|word| session_of(word) == session)
    }
}

/// Writes the node's mark ([`OWN`]) at `path`, whole, for the hold
/// `id` kept in `held`, unless a file stands there already. One that
/// stands is another's word, as a wake a steer wrote is: it does what
/// the mark would, and stays another's, which a taking back leaves
/// ([`take_back`]).
fn mark(held: &Path, id: &str, path: &Path) -> std::io::Result<()> {
    let staged = held.join(format!(".{id}.named"));
    let linked = std::fs::write(&staged, OWN).and_then(|()| std::fs::hard_link(&staged, path));
    let _ = std::fs::remove_file(&staged);
    match linked {
        Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => Err(error),
        _ => Ok(()),
    }
}

/// Takes away what a naming wrote for the hold `id` kept in `held`,
/// answering which of it went: its wake, only where it holds the
/// node's mark ([`mark`]), and then the again file. The wake goes
/// first, so a run that parks meanwhile isn't started again with a
/// program taken back.
fn take_back(held: &Path, id: &str) -> std::io::Result<Vec<&'static str>> {
    let gone = |path: &Path| match std::fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    };
    let mut taken = Vec::new();
    let wake = crate::hold::wake(held, id);
    let own = crate::hold::read_small(&wake).is_some_and(|said| said.as_bytes() == OWN);
    if own && gone(&wake)? {
        taken.push("its wake");
    }
    if gone(&crate::hold::again(held, id))? {
        taken.push("its named program");
    }
    Ok(taken)
}

/// What a connection that asks `asked` of its own hold is answered.
/// Asked `AgainOwn`, the hold `client` runs in
/// named its next program, or why it isn't ([`Naming::name`]), by what
/// this node said of the fence it started that hold in
/// ([`reads::nodes_word`]); asked `UnnameOwn`, that naming was taken
/// back ([`unnamed`]); asked `ParkOwn`, that hold marked parked
/// ([`park`]); asked `StoodOwn`, that hold marked as begun with no
/// tree ([`stood`]); asked `HeldOwn`, that hold's record ([`held`]);
/// asked of a mark, what a connection that holds no presence is
/// answered of one ([`marks::alone`]). It
/// takes the ask whole, since the connection's one reader has no line
/// to spare for an arm each.
pub(super) fn named<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: &Asked,
) -> Reply {
    match asked {
        Asked::AgainOwn(naming) => {
            // What a hold starts next may be its program's own word
            // from here on, so it places no session: marked as the hold and
            // its fence are found, before anything of the naming is
            // written. But for the hold's own session named again and
            // nothing more, which begins no other program
            // ([`resumes_its_own`]).
            let said = |held: &Held| {
                let fence = reads::nodes_word(shared, &held.id);
                let its_own = || resumes_its_own(shared, held, &naming.command);
                if matches!(fence, Ok(Some(Kind::Fence))) && !its_own() {
                    shared.named_own(&held.id);
                }
                fence
            };
            let apart = shared.starts_apart;
            naming.name(&shared.held, client, &shared.processes, apart, &said)
        }
        Asked::UnnameOwn {} => unnamed(shared, client),
        Asked::ParkOwn { wakes_at } => park(shared, client, wakes_at),
        Asked::StoodOwn {} => stood(shared, client),
        Asked::HeldOwn {} => held(shared, client),
        Asked::Typed(_) | Asked::WasTyped(_) | Asked::WasSteered(_) | Asked::WasStarted(_) => {
            marks::alone(shared, asked)
        }
        _ => Err("a hold's next program is named or taken back, and nothing else".to_owned()),
    }
}

/// What an ask is refused with where its process isn't known to be
/// the one that connected.
pub(super) const TAKEN: &str =
    "the process that asked can't be told from one that took its number since";

/// That the process `pid` is still the one that connected, which
/// `started` when it did, read again now: a process's number is
/// taken again once it ends, so one that took a dead asker's number
/// is judged for no other's hold. Where the node reads when a
/// process began, one that started at another time is refused, and
/// so is one it read no start of as it took the connection up:
/// it had gone by then, or the node's own read failed, which its
/// log says as the connection is taken up. One that took the
/// number before then is read as the asker. Where the node reads
/// no start, as on a Mac, the number is all there is and is taken
/// at its word.
pub(in crate::node) fn still_the_asker(
    (pid, started): (i32, Option<u64>),
    processes: &Processes,
) -> Result<(), String> {
    let same = started.is_some() && super::super::started_at(Some(pid), processes) == started;
    if reads_starts(processes) && !same {
        return Err(TAKEN.to_owned());
    }
    Ok(())
}

/// Whether the node reads when a process began: of a kernel's folder
/// of processes, and of no listing, as on a Mac.
pub(in crate::node) fn reads_starts(processes: &Processes) -> bool {
    matches!(processes.kernel(), Processes::Folder(_))
}

/// The id of the one hold kept in `held` that the process `client`,
/// its number and its start as read as its connection was taken up,
/// runs in ([`hold_of`]), only while it is still that process
/// ([`still_the_asker`]), read once its hold is found. The one lookup
/// of an ask that acts on its asker's hold: an end of it, a naming
/// for it and the taking back of one, and of the read of this
/// machine's cells, which hands that hold its own record whole.
pub(super) fn asker_hold(
    held: &Path,
    client: (i32, Option<u64>),
    processes: &Processes,
) -> Result<String, String> {
    asker_record(held, client, processes).map(|one| one.id)
}

/// [`asker_hold`]'s hold by the record its holder keeps of it
/// ([`record_of`]), read once for what finds it and what is judged
/// of it after.
pub(in crate::node) fn asker_record(
    held: &Path,
    client: (i32, Option<u64>),
    processes: &Processes,
) -> Result<Held, String> {
    let record = record_of(held, client.0, processes)?;
    still_the_asker(client, processes).map(|()| record)
}

/// [`asker_record`], and none where the node reads no start of a
/// process: what a naming writes starts a program, so it trusts no
/// number alone.
fn told_hold(
    held: &Path,
    client: (i32, Option<u64>),
    processes: &Processes,
) -> Result<Held, String> {
    let record = asker_record(held, client, processes)?;
    client.1.map(|_| record).ok_or_else(|| TAKEN.to_owned())
}

/// What a connection whose first ask takes back its own hold's naming
/// is answered ([`named`]): the again file the hold `client` runs in
/// was named ([`Naming::name`]), and the wake a naming at once wrote
/// beside it, are taken away, so the program's next exit ends or
/// parks as it would have had it named nothing ([`take_back`]). A session
/// whose quit failed after it named itself asks it, since the run it
/// named for goes on. A wake another wrote, a program's own word that
/// it parks and a command named from outside are left, each being
/// another's word. Taking back loosens
/// nothing, so it is asked of a hold this node says is strict too,
/// which may have been named while it was looser. One the node said
/// no fence of is named none this way, and may be one whose program
/// writes its own again file, so none is taken back for it; nor where
/// this node's sessions run as its own account. Its log says what
/// went.
fn unnamed<S: Store>(shared: &Shared<S>, client: (i32, Option<u64>)) -> Reply {
    if !shared.starts_apart {
        return Err(
            "this node's sessions run as its own account, where it names no hold's next \
             program, so it takes none back: its program takes away the file \
             MYCELIUM_AGAIN names"
                .to_owned(),
        );
    }
    let held = &shared.held;
    let id = told_hold(held, client, &shared.processes)?.id;
    if matches!(reads::nodes_word(shared, &id)?, None | Some(Kind::None)) {
        return Err(format!(
            "this node said no fence it started {id} in, so it named it none to take back"
        ));
    }
    let taken = take_back(held, &id).map_err(|error| {
        said!("{id}, held here, couldn't have what was named for it taken back: {error}");
        format!("{id}'s named program couldn't be taken back: {error}")
    })?;
    let taken = match taken.as_slice() {
        [] => "nothing, none standing".to_owned(),
        taken => taken.join(", "),
    };
    said!("{id}, held here, had what the worker's session in it named taken back: {taken}");
    Ok(Said::Unnamed { held: id })
}

/// What a connection that asks its own hold marked parked is
/// answered, as its first ask or after a presence: the mark a program
/// writes just before it quits to park ([`crate::hold::parked`]) is
/// written by the node for the one hold it keeps that the process
/// `client` runs in, while it is still the one that connected
/// ([`asker_hold`]), so its holder keeps the run parked however it
/// ends. A worker's session can't write it: the folder of holds is its
/// node's alone, and one a session's account could write would let any
/// session of that account mark any hold. A program its holder may write
/// for is still told the path, and writes it as before. The holder reads
/// only that the mark stands and takes it away once that run has ended, so
/// it is written empty, over nothing: one that stands already is left, a
/// link there isn't followed, and nothing waits on a pipe in its place. No
/// ask takes the mark back: a session whose quit then fails stays marked
/// until its run next ends. Its log says which hold was marked. The steers
/// that wake the session presenting in that hold are told its holder then
/// too, before the program quits ([`steers::tell`]). The time the ask names
/// is kept first ([`timed::keep`]) and taken away where the mark can't be
/// written.
pub(super) fn park<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    wakes_at: &serde_json::Value,
) -> Reply {
    let held = &shared.held;
    let id = asker_hold(held, client, &shared.processes)?;
    timed::keep(held, &id, wakes_at);
    let marking = OFlags::WRONLY
        | OFlags::CREATE
        | OFlags::NOFOLLOW
        | OFlags::NONBLOCK
        | OFlags::NOCTTY
        | OFlags::CLOEXEC;
    let mark = crate::hold::parked(held, &id);
    if let Err(error) = rustix::fs::open(&mark, marking, Mode::RUSR | Mode::WUSR) {
        timed::forget(held, &id);
        said!("{id}, held here, couldn't be marked parked: {error}");
        return Err(format!("{id} couldn't be marked parked: {error}"));
    }
    said!("{id}, held here, was marked parked by the worker's session in it");
    steers::tell(shared, &id);
    Ok(Said::Parked)
}

/// What a connection that asks its own hold marked as begun with no
/// tree is answered, as its first ask or after a presence: the mark
/// ([`crate::hold::stood::stood`]) is written by the node for the one
/// hold it keeps that the process `client` runs in, found as
/// [`park`] finds it, so that hold's holder tells each start after
/// that it cuts no tree and runs where it stands. The words that cut
/// a start's tree ask it, once, where a cut failed and the command
/// begins where it stood (`super::super::cut`): on a worker they run as an
/// account that may not write the folder of holds. Any process in the hold
/// may ask, and marks no hold but its own. Nothing takes the mark back
/// while the hold lasts: it goes with the hold's other files. Its log says
/// which hold was marked.
pub(super) fn stood<S: Store>(shared: &Shared<S>, client: (i32, Option<u64>)) -> Reply {
    let held = &shared.held;
    let id = asker_hold(held, client, &shared.processes)?;
    if let Err(error) = crate::hold::stood::mark(&crate::hold::stood::stood(held, &id)) {
        said!("{id}, held here, couldn't be marked as begun with no tree: {error}");
        return Err(format!(
            "{id} couldn't be marked as begun with no tree: {error}"
        ));
    }
    said!("{id}, held here, was marked as begun with no tree by a process in it");
    Ok(Said::Stood)
}

/// What a connection that asks for its own hold's record is answered:
/// the record its holder keeps of the hold the process `client` runs
/// in on this machine, as `mycelium holds` lists one to an account
/// that may read the folder of holds, while it is still the process
/// that connected ([`asker_hold`]). A room's session may not read
/// that folder, its node's alone, so `mycelium holds` listed it
/// nothing, its own hold included (KP0L6A 5b10b930, 8 December 2026).
/// It is that one record and no other hold's, whatever the ask goes
/// on to say and whatever fence the hold runs in: what it names is
/// its asker's own start, and which hold each session of the room
/// runs in the sessions say already. It writes nothing, and the log
/// says nothing of a read. Beside the record it says the session
/// this node holds as that hold's own ([`ItsHold`]).
pub(super) fn held<S: Store>(shared: &Shared<S>, client: (i32, Option<u64>)) -> Reply {
    let id = asker_hold(&shared.held, client, &shared.processes)?;
    let kept = crate::hold::held(&shared.held);
    let record = kept.into_iter().find(|one| one.id == id);
    let record = record.ok_or_else(|| format!("{id} is held here no longer"))?;
    let own_session = shared.in_holds.first_of(&id);
    Ok(Said::HeldOwn(ItsHold {
        record,
        own_session,
    }))
}

/// What [`held`] answers: a hold's record, as its holder keeps it,
/// and beside its keys the session the node holds as that hold's
/// own. The holder knows of no session, and whether a session that
/// names itself is told who started its hold or marks the hold for
/// good turns on which one the node holds, so a session reads here
/// which it is before it names itself.
#[derive(Debug, serde::Serialize)]
pub(super) struct ItsHold {
    /// The record, each of its keys as the holder wrote it.
    #[serde(flatten)]
    record: Held,
    /// The session held as the hold's own
    /// ([`sessions_held::SessionsHeld::first_of`]), left out while
    /// the node holds none as that.
    #[serde(skip_serializing_if = "Option::is_none")]
    own_session: Option<String>,
}

/// Answers `writing`, a connection whose first and only ask is one
/// [`named`] answers, what it says of `client`.
pub(super) async fn tell_named<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: &Asked,
    mut writing: OwnedWriteHalf,
) {
    // A client that hung up already hears nothing either way.
    let _ = write(&mut writing, &named(shared, client, asked)).await;
}

/// Answers `writing`, a connection whose first and only ask is an
/// end of its own hold, what [`ending`] says of `client`, and ends
/// that hold once it was told.
pub(super) async fn tell_ending<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    mut writing: OwnedWriteHalf,
) {
    let (reply, its) = ending(&shared.held, client, &shared.processes);
    if write(&mut writing, &reply).await.is_ok()
        && let Some(held) = its
    {
        end(&shared.held, held).await;
    }
}

/// What a connection that asks an end of its own hold is
/// answered, and the hold to end once it was told, if the process
/// `client` runs in one and is still the one that connected
/// ([`asker_hold`]).
pub(super) fn ending(
    held: &Path,
    client: (i32, Option<u64>),
    processes: &Processes,
) -> (Reply, Option<String>) {
    match asker_hold(held, client, processes) {
        Ok(its) => (Ok(Said::Ending), Some(its)),
        Err(why) => (Err(why), None),
    }
}

/// The id of the one hold kept in `held` whose program process `pid`
/// runs in, as `processes` tell its forebears, or why there is none: it
/// may run in none, or the holds may nest, when its nearest isn't known.
pub(super) fn hold_of(held: &Path, pid: i32, processes: &Processes) -> Result<String, String> {
    record_of(held, pid, processes).map(|one| one.id)
}

/// The record its holder keeps of that one hold ([`hold_of`]), as the
/// one read of `held` that found it gave it.
fn record_of(held: &Path, pid: i32, processes: &Processes) -> Result<Held, String> {
    let holds = crate::hold::held(held);
    // Read once and held against each hold's program: a machine
    // holds tens of sessions, and this is asked on the node's thread.
    let line = processes.lineage(pid);
    let runs = |one: &&Held| one.program().is_some_and(|program| line.contains(&program));
    let mut within = holds.iter().filter(runs);
    match (within.next(), within.next()) {
        (Some(one), None) => Ok(one.clone()),
        (None, _) => Err("this process runs in no hold here".to_owned()),
        (Some(_), Some(_)) => Err("this process runs in more than one hold here".to_owned()),
    }
}

/// The file that wakes the hold kept in `held` that process `pid` runs
/// in, if it runs in one. The node keeps a worker's presence under its
/// own process, so the program's pid a hold keeps never matches it, and
/// a fence passes the session no `MYCELIUM_WAKE` to say its hold by:
/// without this no link ever said a worker's hold, so no node's book
/// could name who started it (28 November).
pub(super) fn wake_of(held: &Path, pid: i32, processes: &Processes) -> Option<String> {
    let id = hold_of(held, pid, processes).ok()?;
    crate::hold::wake(held, &id).to_str().map(str::to_owned)
}

impl<S: Store> super::Present<'_, S> {
    /// Refuses an end of `held` unless this connection holds a presence
    /// and its process runs in that hold's program here, so a worker's
    /// session ends only the hold it runs in, never another's: what its
    /// presence says proves nothing, since the session writes it. And
    /// only while that process is the one that connected
    /// ([`still_the_asker`]).
    pub(super) fn own_hold(&self, held: &str) -> Result<(), String> {
        let holding = self
            .holdings
            .of(self.id)
            .ok_or_else(|| "no presence is held on this connection".to_owned())?;
        let holds = crate::hold::held(&self.shared.held);
        let processes = &self.shared.processes;
        super::super::runs_in(&holds, held, self.pid, processes)
            .and_then(|()| still_the_asker((self.pid, self.started), processes))
            .map_err(|why| format!("{} can't end {held}: {why}", holding.session))
    }
}

/// Ends the hold `held` in `folder` for the session running in it, as the
/// person's own end does, saying on the node's log that it ended itself
/// and keeping beside how it ends that the ask came from inside it
/// ([`asked_by::ITSELF`]).
pub(super) async fn end(folder: &Path, held: String) {
    let folder = folder.to_owned();
    let id = held.clone();
    let grace = crate::hold::end::GRACE;
    let ends = move || {
        asked_by::keep(&folder, &id, asked_by::ITSELF);
        crate::hold::end::end(&folder, &id, grace)
    };
    match tokio::task::spawn_blocking(ends).await {
        Ok(Ok(ending)) => {
            said!("ended {held}, held here, by the worker's session in it: {ending:?}");
        }
        Ok(Err(error)) => said!("{held} didn't end as its own session asked: {error}"),
        Err(error) => said!("the end of {held} stopped: {error}"),
    }
}
