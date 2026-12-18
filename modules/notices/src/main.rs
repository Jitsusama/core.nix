//! The notices daemon: the session bus's notifications server, holding
//! every notice and its history, and serving each to the shell over the
//! socket systemd holds for it as one record and its rows, each watch
//! told only those that changed.
//!
//! Its unit alone starts it, in the terminal kit's shape, as
//! `notices --help` says (`help()`): `--state` keeps the history, the
//! pictures sent as pixels and what each chat program's daemon last said
//! Joel set in it, `--levels` is each sender's level as home.nix
//! writes it, `--senders` is senders.json, `--quiet` is Quiet.qml's file,
//! `--vocabulary` the launcher's words.json, `--marks` each program's
//! mark as home.nix writes them, `--addressed` each chat program whose
//! notices are judged by who Joel is in it, with the daemon to ask that
//! of, and `--shells` Quickshell's `by-shell`
//! state folder, whose history is taken the first time it starts.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};

use daemon_serve::asks::Domain;
use daemon_serve::serve::{self, Own, Shared};
use notices::addressed::{Asked, Set};
use notices::bus::{self, Server, now_ms};
use notices::daemon::{Marked, Ruled, State};
use notices::front;
use notices::held::Holding;
use notices::judged::Judge;
use notices::keeper::Keeper;
use notices::posted;
use notices::row::{self, Rows};
use notices::sender::{Marks, Senders, Signs};
use notices::store;
use notices::words::Words;
use ready_rows::kept::Kept;
use serde_json::{Value, json};
use terminal_kit::{Exit, Failure, Help, flags};
use windows::entries::{self, Entries};

/// The daemon as the shell knows it: a record for each recent notice
/// (notice.rs's recent), the one in front (front.rs), the rows of every
/// one, and beside the mixed place's page and History's the count each
/// has rows for, sent only to a watch that names it, as the launcher's
/// does.
const DOMAIN: Domain = Domain {
    name: "notices",
    kinds: &["front", "notice", "row", "summary"],
    sole: &[],
    named_only: &["summary"],
};

/// The flags its unit hands it, each with a value, those it can't start
/// without first.
const FLAGS: [&str; 9] = [
    "--socket",
    "--state",
    "--levels",
    "--senders",
    "--quiet",
    "--vocabulary",
    "--marks",
    "--addressed",
    "--shells",
];

/// How many of `FLAGS` it can't start without.
const NEEDED: usize = 7;

/// A minute, in the milliseconds notices are dated by.
const MINUTE: i64 = 60_000;

/// Where it serves, keeps and reads.
struct Args {
    socket: PathBuf,
    state: PathBuf,
    levels: PathBuf,
    senders: PathBuf,
    quiet: PathBuf,
    vocabulary: PathBuf,
    marks: PathBuf,
    addressed: Option<PathBuf>,
    shells: Option<PathBuf>,
}

/// What `notices --help` says: how its unit runs it, and how it ends.
fn help() -> Help {
    Help::new("notices", "holds the desktop's notices for the shell")
        .example(
            "notices --socket SOCKET --state FOLDER ...",
            "as its unit runs it, with every flag below",
        )
        .option(
            "--socket SOCKET",
            "where the shell asks, unless systemd hands one",
        )
        .option(
            "--state FOLDER",
            "where the history, its pictures and who he is are kept",
        )
        .option(
            "--levels FILE",
            "each sender's level, as home.nix writes it",
        )
        .option("--senders FILE", "the desktop's own senders, senders.json")
        .option(
            "--quiet FILE",
            "Quiet.qml's file, saying whether it's quiet",
        )
        .option(
            "--vocabulary FILE",
            "the launcher's words, which rows are said in",
        )
        .option(
            "--marks FILE",
            "each program's mark, as home.nix writes them",
        )
        .option(
            "--addressed FILE",
            "the chat programs judged by who Joel is in them",
        )
        .option(
            "--shells FOLDER",
            "the shell's history, taken the first time",
        )
        .exit(Exit::Failed, "its history, the bus or its socket failed it")
        .exit(Exit::Config, "its levels or senders couldn't be read")
}

/// Where it serves, keeps and reads, from what its unit hands it.
///
/// # Errors
///
/// Asked wrongly, 64, for a flag it doesn't know, a flag with no value, a
/// word that isn't a flag's, or short of one it can't start without.
fn asked(args: &[String]) -> Result<Args, Failure> {
    let wrongly = |what: String| Failure::new(Exit::Usage, what).try_this("notices --help");
    let mut given: HashMap<&str, PathBuf> = HashMap::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let flag = match FLAGS.iter().find(|flag| **flag == arg) {
            Some(flag) => *flag,
            None if arg.starts_with('-') => return Err(flags::unknown("option", arg, &FLAGS)),
            None => return Err(wrongly(format!("notices takes no word like {arg}"))),
        };
        let value = args
            .next()
            .ok_or_else(|| wrongly(format!("{flag} needs a value")))?;
        given.insert(flag, PathBuf::from(value));
    }
    let missing: Vec<&str> = FLAGS[..NEEDED]
        .iter()
        .copied()
        .filter(|flag| !given.contains_key(flag))
        .collect();
    if !missing.is_empty() {
        return Err(wrongly(format!("notices needs {}", flags::and(&missing))));
    }
    // Each needed flag is there, since none is missing.
    let mut take = |flag: &str| given.remove(flag);
    Ok(Args {
        socket: take("--socket").unwrap_or_default(),
        state: take("--state").unwrap_or_default(),
        levels: take("--levels").unwrap_or_default(),
        senders: take("--senders").unwrap_or_default(),
        quiet: take("--quiet").unwrap_or_default(),
        vocabulary: take("--vocabulary").unwrap_or_default(),
        marks: take("--marks").unwrap_or_default(),
        addressed: take("--addressed"),
        shells: take("--shells"),
    })
}

fn read(file: &Path) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|why| format!("{}: {why}", file.display()))
}

/// Each sender's level and the senders' own words, or why they can't be
/// read.
fn judge(args: &Args) -> Result<Judge, String> {
    let levels = read(&args.levels)?;
    let judge = Judge::read(&levels, &read(&args.senders)?).map_err(|why| why.to_string())?;
    // Said, since a mistyped word there otherwise reads in the journal as
    // a machine that set none.
    if judge.most.is_none() && levels.contains("\"*\"") {
        eprintln!("notices: the level under `*` is none it knows, so it holds no notice back");
    }
    let Some(file) = &args.addressed else {
        return Ok(judge);
    };
    let mut judge = judge
        .addressing(&read(file)?)
        .map_err(|why| format!("{}: {why}", file.display()))?;
    // What each program's daemon last said stands from the start, so a
    // start, or one while the daemon can't say, isn't one that knows
    // nothing of him. One that can't be read is said, since each notice
    // of a known shape then knocks until the daemon says again.
    let kept = args.state.join(SAID);
    match store::said(&kept) {
        Ok(said) => {
            for (sender, set) in said {
                if let Some(addressed) = judge.addressed.get_mut(&sender) {
                    addressed.set = set;
                }
            }
        }
        Err(why) => eprintln!(
            "notices: {} can't be read, so nothing a chat program's daemon said of Joel \
             before is held to: {why}",
            kept.display()
        ),
    }
    Ok(judge)
}

/// The file in the state folder that keeps what each chat program's
/// daemon last said Joel set in it (store.rs).
const SAID: &str = "said.json";

/// What a notice's rows are said and signed in: the desktop's own
/// senders, each program's mark and the launcher's words. One that can't
/// be read is said and none is used, so the rows say less, rather than
/// the daemon stopping, which would leave nothing to take a notice.
fn signing(args: &Args) -> (Senders, Marks, Words) {
    fn or_none<T: Default>(file: &Path, made: impl FnOnce(&str) -> serde_json::Result<T>) -> T {
        let made = read(file).and_then(|text| made(&text).map_err(|why| why.to_string()));
        made.unwrap_or_else(|why| {
            eprintln!(
                "notices: {} can't be read, so none is used: {why}",
                file.display()
            );
            T::default()
        })
    }
    (
        or_none(&args.senders, |text| serde_json::from_str(text)),
        or_none(&args.marks, Marks::read),
        or_none(&args.vocabulary, Words::from_vocabulary),
    )
}

/// The rows as served: one place's kept, so each row keeps its order.
#[derive(Default)]
struct Served {
    /// The machine it runs on, by its host name, which each notice's cell
    /// is stamped with when its sender named none (notice.rs's Cell).
    host: String,
    rows: Rows,
    places: [Kept; 3],
    /// The notices Desktop showed when its rows were last made, kept there
    /// once read for as long as it's watched.
    looked: BTreeSet<u32>,
}

impl Served {
    /// Every record, its notices' and their rows, as they stand: each
    /// notice's with its card's sender and words beside it, of those
    /// still recent now (notice.rs's recent), while the rows are of every
    /// one. One passing a day done with goes at the next change, as one
    /// comes or is read, rather than on a clock of its own.
    fn records(&mut self, holding: &Holding, signs: &Signs, desktop_watched: bool) -> Vec<Value> {
        let now = now_ms();
        let looked = if desktop_watched {
            std::mem::take(&mut self.looked)
        } else {
            BTreeSet::new()
        };
        let made = self.rows.make(holding.notices().iter(), signs, &looked);
        self.looked = row::shown(&made[1]);
        for (kept, (rows, beside)) in self.places.iter_mut().zip(row::served(made)) {
            kept.take(rows, beside);
        }
        let mut records: Vec<Value> = holding
            .notices()
            .iter()
            .filter(|notice| notice.recent(now))
            .map(|notice| {
                let mut record = notice.record(&self.host);
                if let Some(card) = self.rows.card(notice.id).and_then(Value::as_object) {
                    for (field, value) in card {
                        record[field] = value.clone();
                    }
                }
                record
            })
            .collect();
        records.push(front::record(holding.notices()));
        records.extend(self.places.iter().flat_map(Kept::all).cloned());
        records
    }

    /// The paged places' rows their watches aren't served, by key, for a
    /// search or a `rows` ask to answer with: those read past each page,
    /// the mixed place's and History's.
    fn unserved(&self) -> BTreeMap<String, Value> {
        let mixed = self.rows.mixed().map(|row| (row, &self.places[0]));
        let history = self.rows.history().map(|row| (row, &self.places[2]));
        mixed
            .chain(history)
            .filter_map(|(row, kept)| {
                let key = row["key"].as_str()?;
                kept.get(key)
                    .is_none()
                    .then(|| (key.to_owned(), row.clone()))
            })
            .collect()
    }
}

/// The history kept, or the shell's taken where none is yet; or why what
/// was kept can't be opened, so nothing writes over it. One that doesn't
/// read was set aside, and none is kept, rather than the shell's taken
/// again, which it was the first time; its ids begin where the store
/// says, past those the history set aside gave.
fn holding(args: &Args, file: &Path) -> Result<Holding, String> {
    match store::read(file, now_ms())? {
        store::Kept::Saved(saved) => return Ok(Holding::new(saved.notices, saved.next)),
        store::Kept::SetAside(aside, why, next) => {
            eprintln!(
                "notices: {} didn't read ({why}), so it's set aside as {} and none is kept, \
                 the next notice numbered {next}",
                file.display(),
                aside.display()
            );
            return Ok(Holding::new(Vec::new(), next));
        }
        store::Kept::None => {}
    }
    let Some(shells) = args.shells.as_deref().and_then(store::shells) else {
        return Ok(Holding::default());
    };
    let mut fresh = Holding::default();
    let taken = std::fs::read_to_string(&shells)
        .map_err(|why| why.to_string())
        .and_then(|text| store::taken(&text, &mut fresh));
    match taken {
        Ok(notices) => {
            eprintln!("notices: took {} from {}", notices.len(), shells.display());
            Ok(Holding::new(notices, fresh.next()))
        }
        // The shell's history is the shell's to keep, so one that doesn't
        // read is left where it is and this starts with none.
        Err(why) => {
            eprintln!("notices: can't take {}: {why}", shells.display());
            Ok(Holding::default())
        }
    }
}

/// The desktop entries, read again as they change, which may sign any
/// notice anew; and whether they have since the rows were last made.
fn followed(changed: mpsc::Sender<()>) -> (Arc<Mutex<Entries>>, Arc<AtomicBool>) {
    let folders = programs::xdg::folders_here();
    let (read_entries, looked) = Entries::read(&folders);
    let entries = Arc::new(Mutex::new(read_entries));
    let resigned = Arc::new(AtomicBool::new(false));
    let (reading, rereading, told) = (folders.clone(), Arc::clone(&entries), Arc::clone(&resigned));
    let following = entries::follow(&folders, looked, move || {
        let (read_entries, _) = Entries::read(&reading);
        *rereading.lock().unwrap_or_else(PoisonError::into_inner) = read_entries;
        told.store(true, Ordering::Release);
        let _ = changed.send(());
    });
    if let Err(why) = following {
        eprintln!("notices: inotify isn't there, so entries changing aren't heard: {why}");
    }
    (entries, resigned)
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        serve_notices(&asked(&context.args)?)
    })
}

/// The machine's host name, as the kernel holds it as the daemon starts,
/// or "" where it can't be read, which stamps no machine. Said once in
/// the journal when it stamps none, so links with no machine have a why.
fn this_host() -> String {
    let host = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|name| name.trim().to_owned())
        .unwrap_or_default();
    if host.is_empty() {
        eprintln!("notices: no host name to stamp a notice's cell with");
    }
    host
}

/// Takes the bus and serves the shell for as long as it runs.
///
/// # Errors
///
/// Its configuration, 78, where its levels or senders can't be read;
/// failed, 1, where its history, the bus or its socket fails it.
fn serve_notices(args: &Args) -> Result<(), Failure> {
    let kept = args.state.join("notices.json");
    let judge = judge(args).map_err(|why| {
        Failure::new(Exit::Config, "notices couldn't read its levels or senders").because(why)
    })?;
    let holding = holding(args, &kept).map_err(|why| {
        Failure::new(Exit::Failed, "notices couldn't read its history").because(why)
    })?;
    let most = judge.most.clone().filter(|most| most != "urgent");
    // Written at once, so the shell's history, where it was taken, is
    // read only the once, and so the id a history set aside begins the
    // next at is kept: a start with no history counts from one.
    if let Err(why) = store::write(&kept, &holding) {
        eprintln!("notices: can't write {}: {why}", kept.display());
    }
    let (senders, marks, words) = signing(args);
    // Those still open when it last stopped stay open: their senders may
    // still hear what's done with them.
    let state = Arc::new(Mutex::new(State::new(
        holding,
        judge,
        args.quiet.clone(),
        args.state.join("pictures"),
    )));
    let (changed, heard) = mpsc::channel();
    let own: Own = {
        let (state, changed) = (Arc::clone(&state), changed.clone());
        Box::new(move |said| {
            let mut held = state.lock().unwrap_or_else(PoisonError::into_inner);
            let (answer, moved) = held.ask(said, now_ms());
            // A word of a knock that marked nothing is owed the journal
            // too, which the loop below says.
            if moved || !held.owed.is_empty() || !held.marked.is_empty() {
                let _ = changed.send(());
            }
            Some(answer)
        })
    };
    let shared = Shared::new(DOMAIN, own);
    {
        let changed = changed.clone();
        shared.on_watches(Box::new(move || {
            let _ = changed.send(());
        }));
    }
    let (entries, resigned) = followed(changed.clone());
    let mut served = Served {
        host: this_host(),
        ..Served::default()
    };
    // What's served of what `held` holds, handing it the rows a search
    // answers with.
    let mut records = |held: &mut State| {
        if resigned.swap(false, Ordering::Acquire) {
            served.rows.forget();
        }
        let entries = entries.lock().unwrap_or_else(PoisonError::into_inner);
        let signs = Signs {
            senders: &senders,
            marks: &marks,
            entries: &entries,
            words: &words,
        };
        let told = served.records(&held.holding, &signs, shared.watches("row", row::DESKTOP));
        held.unserved(served.unserved());
        told
    };
    // The first records, the history kept, are made before the socket is
    // listened on, or under systemd before what it handed over is accepted
    // on: an ask answered before this making, a watch or a get, was told
    // no records at all, the history as if it were empty, for as long as
    // taking the bus name took (bus.rs's
    // one_done_with_a_day_ago_is_historys_row_but_no_record_the_shell_watches,
    // failing on a builder, 2026-11-21). A notice sent on the bus is kept
    // in `state` and told by the loop below, whenever it comes.
    let first = records(&mut state.lock().unwrap_or_else(PoisonError::into_inner));
    shared.change(first, json!({}));
    let listener = serve::listen(&args.socket).map_err(|why| {
        let socket = args.socket.display();
        Failure::new(Exit::Failed, format!("notices couldn't listen on {socket}"))
            .because(why.to_string())
    })?;
    serve::accept(Arc::clone(&shared), listener);
    let asker = changed.clone();
    let connection = bus::serve(Server {
        state: Arc::clone(&state),
        changed,
    })
    .map_err(|why| Failure::new(Exit::Failed, "notices couldn't take the bus").because(why))?;
    // Said once, so whoever asks where the cards went finds why in the
    // journal: a machine set so reads as healthy while none ever comes.
    // Only with the bus taken, since a daemon another holds the name from
    // starts again each second and would say it each time.
    if let Some(most) = most {
        eprintln!("notices: every notice reaches {most} at the most, as the machine's levels say");
    }
    keep_set(&state, &args.state.join(SAID));
    // Everything changed meanwhile is taken at once, so a burst is told
    // and written once. One that holds an arrival is written before it's
    // told, so a notice the shell has been told of is already kept and
    // none that's arrived is lost to a stop; any other is told first, so
    // the row Joel pressed never waits on the disk (keeper.rs, which
    // says what a stop between the two loses).
    let keeper = Keeper::over(kept);
    while let Ok(()) = heard.recv() {
        let _ = heard.try_iter().count();
        let take = |held: &mut State| {
            let owed = std::mem::take(&mut held.owed);
            let asking = std::mem::take(&mut held.asking);
            let journal = (held.silent(), held.unforeseen(), held.marks());
            (records(held), owed, asking, journal)
        };
        keeper.turn(&state, take, |(told, owed, asking, journal)| {
            journalled(&journal.0, &journal.1, &journal.2);
            shared.change(told, json!({}));
            for (id, asked, at) in asking {
                ask(Arc::clone(&state), asker.clone(), id, asked, at);
            }
            for signal in &owed {
                if let Err(why) = bus::send(&connection, signal) {
                    eprintln!("notices: can't send {signal:?}: {why}");
                }
            }
        });
    }
    Ok(())
}

/// Says in the journal what the loop took of the notices judged since it
/// last did: those that made no sound, those of a shape not known, and
/// what the shell's word of each knock marked.
fn journalled(silent: &(Vec<u32>, Vec<(u32, Ruled)>), unknown: &[u32], marks: &[(u32, Marked)]) {
    counted(&silent.0, &silent.1);
    found(unknown);
    marked(marks);
}

/// Says each direct message from a bot in the journal, so a day's shows
/// how many were counted with no sound, and what the rule of one knock
/// made of each whose conversation had knocked and lies unread
/// (`ruled`, with how long since that knock, in milliseconds), so a
/// day's shows how long letters lay unread while messages came in
/// silence, and how many knocks the rule's lapse let through; and each
/// saying the machine is about to stop that a turn's one knock kept
/// silent, so a week shows how many made no sound and why: by its
/// notice's id, as the journal holds no word of a sender's.
fn counted(from_bots: &[u32], ruled: &[(u32, Ruled)]) {
    for id in from_bots {
        eprintln!(
            "notices: notice {id} was a direct message from a bot, so it's counted with no sound"
        );
    }
    for (id, ruled) in ruled {
        match ruled {
            Ruled::Quiet(since) => eprintln!(
                "notices: notice {id} made no sound, since its conversation knocked {} minutes \
                 before and that lies unread",
                since / MINUTE
            ),
            Ruled::Lapsed(since) => eprintln!(
                "notices: notice {id} knocks though its conversation lies unread, since that \
                 knocked {} minutes before",
                since / MINUTE
            ),
            Ruled::Turn => eprintln!(
                "notices: notice {id} made no sound, since its sender said the machine is about \
                 to stop before and hasn't said otherwise since"
            ),
            Ruled::Wavered(since) => eprintln!(
                "notices: notice {id} made no sound, since its sender knocked that the machine \
                 is about to stop {} minutes before",
                since / MINUTE
            ),
        }
    }
}

/// Says each of a chat program's notices that came in a shape not known
/// in the journal, heard or held, so a kind its program begins to send
/// is counted there and no one reads a title to find it: by its
/// notice's id, as the journal holds no word of a sender's.
fn found(unknown: &[u32]) {
    for id in unknown {
        eprintln!(
            "notices: notice {id} is a chat program's in a shape this doesn't know, so it's \
             taken as to Joel"
        );
    }
}

/// Says in the journal what the shell's word that a knock sounded
/// marked, for each notice it named: a mark goes as its notice is read
/// and may lie on another than the one named, so the notices kept can't
/// show afterwards whether the word came (2026-12-17: a day's knocks
/// left it unproven until a mark was caught unread).
fn marked(marks: &[(u32, Marked)]) {
    for (id, made) in marks {
        let said = format!("notices: the shell said a knock sounded for notice {id}");
        match made {
            Marked::On(on) if on == id => {
                eprintln!("{said}, so its conversation is marked as having knocked");
            }
            Marked::On(on) => eprintln!(
                "{said}, so its conversation is marked as having knocked, on notice {on}, \
                 which took its place"
            ),
            Marked::Apart => eprintln!("{said}, which marks nothing: it's of no conversation"),
            Marked::Gone => eprintln!(
                "{said}, which marks nothing: none of its conversation lies open and unread"
            ),
        }
    }
}

/// Where a sender's daemon is asked, by the socket its sender names.
fn daemon(posted: &str) -> PathBuf {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_default();
    posted::socket(posted, &runtime)
}

/// Asks each chat program's daemon, on a thread of its own for as long
/// as this runs, what Joel set in the program, and judges its notices by
/// that from then on: at once, then each time what it said has stood a
/// while, and sooner after it couldn't say, when what it last said
/// stands, or while it's still learning his bots. Each reading that
/// differs from the last is kept in `kept`, so it stands through a
/// restart too. The journal says what was read, by its counts, and each
/// time a daemon stops saying or says again.
fn keep_set(state: &Arc<Mutex<State>>, kept: &Path) {
    let asked: Vec<(String, String, Set)> = {
        let state = state.lock().unwrap_or_else(PoisonError::into_inner);
        let senders = state.judge.addressed.iter();
        senders
            .filter_map(|(sender, addressed)| {
                Some((
                    sender.clone(),
                    addressed.posted.clone()?,
                    addressed.set.clone(),
                ))
            })
            .collect()
    };
    for (sender, posted, mut last) in asked {
        let (state, kept) = (Arc::clone(state), kept.to_path_buf());
        std::thread::spawn(move || {
            let socket = daemon(&posted);
            let mut reads = posted::Reads::after(last != Set::default());
            loop {
                let set = posted::set(&socket, posted::SETTING);
                if let Some(line) = reads.line(&socket, set.as_ref()) {
                    eprintln!("notices: {line}");
                }
                let news = set.clone().filter(|set| *set != last);
                let (rest, said) = {
                    let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
                    (state.set(&sender, set), said(&state))
                };
                // One that can't be written is tried again at the next
                // reading, so a full disk doesn't cost the next start.
                if let Some(set) = news {
                    match store::keep(&kept, &said) {
                        Ok(()) => last = set,
                        Err(why) => eprintln!("notices: can't write {}: {why}", kept.display()),
                    }
                }
                std::thread::sleep(reads.again(rest));
            }
        });
    }
}

/// What each chat program's daemon last said Joel set in it, by its
/// sender, for those that said anything.
fn said(state: &State) -> BTreeMap<String, Set> {
    let senders = state.judge.addressed.iter();
    senders
        .filter(|(_, addressed)| addressed.set != Set::default())
        .map(|(sender, addressed)| (sender.clone(), addressed.set.clone()))
        .collect()
}

/// The senders' daemons that last went unheard (posted.rs's `Silences`).
static SILENCES: posted::Silences = posted::Silences::new();

/// Asks a sender's daemon, on a thread of its own, whether a channel's
/// notice was a post, and judges it again where the answer, or none in
/// time, makes it stand otherwise to Joel, telling the loop it changed.
/// A daemon that doesn't know the channel yet is asked once more, a
/// round of its naming later, where a post's answer is all that would
/// move the notice (posted.rs's `settled`). The journal says when a
/// daemon stops saying and when it says again.
fn ask(state: Arc<Mutex<State>>, changed: mpsc::Sender<()>, id: u32, asked: Asked, at: i64) {
    std::thread::spawn(move || {
        let socket = daemon(&asked.socket);
        let say = || {
            let answer = posted::post(&socket, &asked, at, posted::PATIENCE);
            if let Some(line) = SILENCES.line(&socket, answer) {
                eprintln!("notices: {line}");
            }
            answer
        };
        let told = |answer: posted::Answer| {
            let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
            state.answered(id, answer, now_ms())
        };
        let wait = || std::thread::sleep(posted::AGAIN);
        let (answer, moved) = posted::settled(say, told, wait);
        if moved {
            // A post's answer moves only one from a channel he doesn't
            // read every message of, to him, and one said to name him
            // moves any. Each is said by its id, as the journal holds no
            // word of a sender's: the history has its channel, so a
            // channel that should be one he reads every message of
            // shows by how many of the first are its. They count such
            // posts and replies, not knocks: one that came while notices
            // were held is said too, and sounded nothing.
            match answer {
                posted::Answer::Named(true) => eprintln!(
                    "notices: notice {id} was a post that names Joel in a way its words \
                     don't show, so it's to him"
                ),
                posted::Answer::Named(false) => eprintln!(
                    "notices: notice {id} was a reply in a thread that names Joel in a way \
                     its words don't show, so it's to him"
                ),
                posted::Answer::Post(true) => eprintln!(
                    "notices: notice {id} was a post in a channel Joel doesn't read every \
                     message of, so it's to him"
                ),
                _ => {}
            }
            let _ = changed.send(());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::DOMAIN;
    use daemon_serve::asks::Ask;

    #[test]
    fn the_launcher_watches_the_notices_rows_with_their_summary() {
        let ask = DOMAIN.ask(r#"{"id":1,"ask":"watch","kind":["row","summary"]}"#);
        assert!(
            matches!(&ask, Ask::Watch { kinds, .. } if kinds == &["row", "summary"]),
            "the watch ReadyRows.qml sends was answered {ask:?}"
        );
    }
}
