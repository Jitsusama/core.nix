//! `cadence hour`: the hourly loop Joel asked for on 14 November, "something
//! constantly evaluating how we can ship more and faster while also
//! delivering insane quality, both functionally, and by maintaining clean
//! zones". Each hour it measures what shipped, what broke, what slipped
//! and how clean the code is, each against a target, from what the
//! machine already keeps; names the one biggest drag; files it and every
//! other measure past its target with its owner in the loop's ledger, due
//! a day on, put to each owner as one question; says the next hour
//! whether it moved; and keeps the card in its folder. A miss Joel
//! found himself outranks every figure, and stays open until a check
//! that would have caught it merges. The queues the work waits in show
//! apart, and the worst is asked for its next change once a day.
//!
//! This file reads the measures and runs the hour; `card` composes what it
//! says and keeps, `good` holds each measure to the definition of good,
//! `owing` files its drag with each owner, `put` asks each owner of it,
//! `net` reads the merge net's two files, `records` reads the queues'
//! records, `reviews` the harness's review records, `mains` each
//! checkout's main, on from where the hour before read to, and `reads`
//! says what the hour read from disk as it ends.
//!
//! Long because the run reads each record the measures need and keeps the
//! hour, its ledger and its sends in order, it gathers every measure the
//! hour reads into one list, so a measure is added in one place, and its
//! tests sit beside it.

mod card;
mod falling;
mod good;
mod lines;
mod mains;
// Asked For reads his open pains by the hour's own rule (misses/asked.rs).
pub(crate) mod measures;
mod met;
mod moved;
mod net;
mod owing;
pub(crate) mod put;
mod quarantine;
mod reads;
mod records;
mod reviews;
mod stuck;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use terminal_kit::Failure;

use crate::findings;
use crate::mesh::{Mesh, Presence, Rosters, running};
use crate::paused::Pause;
use crate::{
    DAY, KEEPER, axes, clock, command, failed, folders, message, now_ms, write_whole, wrongly,
};
// Asked For reads the open misses the hour last kept (axes/asked.rs).
pub(crate) use card::Kept;
use card::{FOR_JOEL, compose, own_lines};
use measures::{Class, Measure, nones_reader};
use moved::moved;
// The idle tick reads a hypha's asker by it before a line goes there.
pub(crate) use owing::address;
use owing::{ask_claims, file_asking};
pub use owing::{
    closed_together, held_to_a_fix, held_when_fixed, hold_forgotten_by, hold_holder, unasked_now,
    withdrawn,
};
use records::{RECORD_READ, tail};

/// Who moves the measures no file names an owner for: the merge net's
/// rules and its quarantine are cadence's keeper's, [`KEEPER`], named in
/// one place for all of cadence, the net that finds a broken check is
/// its own owner's, and core's lock is the bumps' keeper's.
const NET: &str = "D5QEKR";
const BUMPS: &str = "0FX11G";

/// Who moves a machine's crowding onto one with room: the node that places
/// sessions, since sessions and their checkouts are what fill a machine,
/// not the net's builds, which go to lent builders (80ECO2, 1 December).
const PLACEMENT: &str = "KP0L6A";

/// Where the machine's switches are kept, under the state folder, named
/// here alone so the hour and its measures read the one record.
const SWITCHES: &str = "integration/switches.jsonl";

/// Where the switches' owner writes a hold on core's switches while it
/// stands, under the state folder, removing it when the hold lifts
/// (16V6F4, 4 December).
const CORE_HELD: &str = "integration/core-held.json";

/// code-health's read, made once a day, under the state folder, named
/// here alone so its measures, how old they are and the notes on their
/// targets come from the one file.
const CODE_HEALTH: &str = "code-health/hour.json";

/// What `cadence hour` was asked, by its words.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Asked {
    pub to: Option<String>,
    pub checkouts: Vec<String>,
    pub realms: Vec<String>,
    pub owning: Vec<(String, String)>,
    pub open_work: measures::uncarried::Source,
}

/// Reads what `cadence hour` was asked, apart from running it, so the
/// words its unit passes are held to what each means: with the parse
/// inside the run, a flag the unit passed and the hour didn't take ended
/// the hour before any card, and no test read the words.
pub fn asking(mut args: impl Iterator<Item = String>) -> Result<Asked, Failure> {
    let mut asked = Asked::default();
    while let Some(flag) = args.next() {
        match (flag.as_str(), args.next()) {
            ("--to", Some(address)) => asked.to = Some(address),
            ("--checkout", Some(named)) if named.contains('=') => asked.checkouts.push(named),
            ("--realm", Some(realm)) => asked.realms.push(realm),
            ("--owner", Some(line)) if line.contains('=') => {
                asked.owning.extend(measures::owner_line(&line));
            }
            ("--open-work", Some(word)) => {
                asked.open_work = measures::uncarried::Source::told(&word).ok_or_else(|| {
                    wrongly(
                        "hour",
                        format!("--open-work takes a path from the root, or `none`, not {word:?}"),
                    )
                })?;
            }
            _ => {
                return Err(wrongly(
                    "hour",
                    format!("{flag} isn't a flag it takes, or has no value"),
                ));
            }
        }
    }
    Ok(asked)
}

/// `cadence hour [--to ADDRESS] [--checkout NAME=PATH]... [--realm NAME]...
/// [--owner PREFIX=ADDRESS]... [--open-work PATH|none]`:
/// prints the hour's card and, given the orchestrator's address, keeps it
/// in [`CARD`] and asks each owner its lines; one without `--to` is a look,
/// keeping nothing. Each
/// checkout is another repository whose main says which of the misses'
/// checks merged, beside core's and the harness's; each realm's node says
/// whether a machine is crowded beside one with room, and where its
/// sessions run; each owner line whose prefix opens `hour:` names who a
/// measure asked of one owner goes to (see `measures::laid`), split at
/// its first `=` as the tick splits it. A look given none lays by the
/// lines the machine's settings keep; a run that sends lays by those it
/// is handed alone, as the timer's is handed each, and says when it was
/// handed none while the settings keep some. The line `nones=ADDRESS`
/// names who reads a `None` here, which a finding's ask then says. The
/// file `--open-work` names holds its keeper's counts of open work and
/// of Joel's asks that no live session carries, shown and never judged,
/// with a third line, judged, saying whether the hour read them, whose
/// owner is asked when it didn't; an hour handed `none`, as the timer's
/// is where the machine's settings name no file, shows none of the
/// three, and nor does a look handed nothing. An hour that sends and is
/// handed nothing says so in the third line, unjudged, so the ask a
/// stopped sweep left open isn't closed as a file no longer named.
pub fn run(args: impl Iterator<Item = String>) -> Result<(), Failure> {
    let asked = asking(args)?;
    let ended = hour(
        asked.to.as_deref(),
        &asked.checkouts,
        &asked.realms,
        &asked.owning,
        &asked.open_work,
    );
    // Said however the hour ended, so one that failed is judged too.
    eprintln!("cadence: {}", reads::said());
    ended.map_err(failed)
}

/// What the hour kept, in its folder; the axes read it there too.
pub(crate) const KEPT: &str = "hour.json";

/// The hour's card, kept in its folder beside [`KEPT`] and sent into no
/// session. Sent whole, it filled the orchestrator's turn with tens of
/// thousands of tokens each hour, most of them lines no one there could
/// act on (WCJQSG, 29 November, under Joel's word at 19:27: "have them
/// all drinking from a fire hose prevents them from having focus"). Each
/// owner is still asked its own lines, apart, and the orchestrator and
/// the wish list's keeper are sent theirs.
pub(crate) const CARD: &str = "hour.txt";

/// Whether standard output is the journal, where the timer's hour would
/// write its whole card, about 100 kB, each hour, kept already as
/// [`CARD`]. systemd says which stream it connected in `JOURNAL_STREAM`,
/// which a program it starts passes on to its own, so the stream is held
/// to standard output's own.
fn writes_to_the_journal() -> bool {
    use std::os::fd::AsFd;
    use std::os::unix::fs::MetadataExt;
    let Some(stream) = std::env::var_os("JOURNAL_STREAM") else {
        return false;
    };
    // Standard output that can't be looked at is taken as no journal, so
    // the card is printed as before.
    let Ok(out) = std::io::stdout()
        .as_fd()
        .try_clone_to_owned()
        .and_then(|fd| fs::File::from(fd).metadata())
    else {
        return false;
    };
    is_stream(&stream.to_string_lossy(), out.dev(), out.ino())
}

/// Whether `stream`, as systemd writes `JOURNAL_STREAM`, "device:inode",
/// names the stream at `dev` and `ino`.
fn is_stream(stream: &str, dev: u64, ino: u64) -> bool {
    stream
        .split_once(':')
        .is_some_and(|(d, i)| d.parse() == Ok(dev) && i.parse() == Ok(ino))
}

/// The owner lines the hour lays by: those it was `given`, or, for a
/// `look` by hand given none, those the machine's settings keep in the
/// config folder of `home`, so the look names whom the timer's hour
/// asks. Kept lines that can't be read are said, and the look lays by
/// none. A run that sends is the timer's, which is handed every line
/// its settings hold: given none, its machine names no owner, and a
/// file left by settings since changed mustn't name one for it. One
/// sent by hand is handed none unless they are typed, and asked each
/// measure's own owner with nothing said, so a run that sends by none
/// while the settings keep some says so.
fn owning_here(given: &[(String, String)], home: &Path, look: bool) -> Vec<(String, String)> {
    if !given.is_empty() {
        return given.to_vec();
    }
    let config = config_home(home, std::env::var_os("XDG_CONFIG_HOME"));
    let file = config.join(measures::OWNER_LINES);
    let kept = measures::owner_lines(&file);
    if look {
        return kept.unwrap_or_else(|err| {
            eprintln!(
                "cadence: the owner lines in {} couldn't be read, so this look lays by none: \
                 {err}",
                file.display()
            );
            Vec::new()
        });
    }
    // Lines that can't be read aren't laid by here either way, so they
    // count as none kept.
    let kept = kept.as_ref().map_or(0, Vec::len);
    if kept > 0 {
        eprintln!(
            "cadence: this hour sends and was handed no owner line, so it lays by none and \
             asks each measure's own owner, though {} keeps {kept}: the timer's hour is \
             handed each as an `--owner`, as one sent by hand must be to ask whom it asks",
            file.display()
        );
    }
    Vec::new()
}

/// Who reads a `None` on this machine by the owner lines `owning`, and
/// none where their line for it names what reads as no session's
/// address, which the journal is told.
fn nones_here(owning: &[(String, String)]) -> Option<&str> {
    nones_reader(owning).unwrap_or_else(|said| {
        eprintln!("cadence: {said}");
        None
    })
}

/// Lays `measures` by the owner `lines`, telling the journal each a line
/// moved; and, once the hour's `last` measure is counted, each line that
/// laid none, which is how a prefix typed wrong, or a figure its writer
/// renamed, is found.
fn lay(measures: &mut [Measure], lines: &[(String, String)], last: bool) {
    let mut said = measures::laid(measures, lines);
    if last {
        said.extend(measures::laying_none(measures, lines));
    }
    for one in said {
        eprintln!("cadence: {one}");
    }
}

fn hour(
    to: Option<&str>,
    checkouts: &[String],
    realms: &[String],
    owning: &[(String, String)],
    counts: &measures::uncarried::Source,
) -> io::Result<()> {
    let (home, state_home, folder) = folders()?;
    let owning = &owning_here(owning, &home, to.is_none());
    let now = now_ms() / 1000;
    // Only the timer's hour, which sends, is paused: a look by hand still
    // shows the card.
    if to.is_some() {
        let pause = Pause::read(
            &config_home(&home, std::env::var_os("XDG_CONFIG_HOME")),
            now,
        );
        if let Some(said) = pause.said("the hour") {
            eprintln!("{said}");
        }
        if pause.holds() {
            return Ok(());
        }
    }
    let kept_at = folder.join(KEPT);
    let mut kept = Kept::last(&kept_at);
    // Read once, so the misses measured and the words told for them come
    // from the same ledger; one not read whole leaves the misses unjudged.
    // A miss gone from it isn't carried, so the hour after judges the
    // ledger as it then stands rather than finding it gone again for good.
    let (misses, gone) = measures::ledger(&state_home.join(measures::MISSES), &kept.open);
    let whole = gone.as_ref().is_some_and(Vec::is_empty);
    kept.open
        .retain(|open| !gone.as_ref().is_some_and(|gone| gone.contains(open)));
    // A miss its owner said was none isn't fixed, so it leaves without
    // Joel being told it is; the card shows a none's why for a day. One
    // said fixed with no check isn't told as a check catching it either:
    // the card shows how for a day.
    measures::forget_unfixed(&misses, &mut kept.open);
    let (mut measures, outcomes) =
        gather(&folder, &state_home, &misses, now, checkouts, &mut kept, to)?;
    if !whole {
        unread_misses(&mut measures);
    }
    let (asking, owners) = switches(&home, &mut measures);
    // The queue's record is this machine's own, so its heavy runs are
    // counted though no realm is named to lay each to a cell.
    let sessions = read_realms(&mut measures, realms, to, &state_home, &mut kept);
    let heavy_through = heavy_runs(&mut measures, &outcomes, &sessions, kept.heavy_through, to);
    // A value that is no Unicode is still one the hour was told of: its
    // path comes turned, is opened nowhere, and the hour says so.
    let told = |name: &str| std::env::var_os(name).map(|v| v.to_string_lossy().into_owned());
    let at = (now, now_ms() / 1000);
    let aloud = axes::landings::reach::aloud;
    read_apart(&mut measures, &state_home, counts, to, at, told, aloud);
    // Once every measure is read, a miss whose check names one stays open
    // until it judges, so Joel isn't told it's fixed before it is; one
    // the last hour judged gone stays so.
    measures::held(&misses, &mut measures, kept.seen());
    // Every measure read, each goes to whom the machine's owner lines
    // name for it, before the week's list or any ask says an owner.
    lay(&mut measures, owning, false);
    // The loop itself, judged by its red lines falling against a week back,
    // counted once the misses are held, so it counts the lines the card
    // shows; only the definition's own count, which must hold this one to
    // its line too, comes after it.
    let (fall, red) = falling::judged(&kept.red, &measures, now);
    measures.push(fall);
    // And by how many stay out at every hour for a week, by the runs last
    // hour kept, which this hour carries on once the card is composed.
    measures.push(stuck::a_week(&kept, &measures, now, &TimeZone::system()));
    // Every measure read, each is held to its line on the definition of
    // good, and one with none, or another target, is counted.
    measures.push(good::undefined(&measures));
    // Held again, so a miss whose check names one of those two is held by
    // it as by any other; a miss already held isn't held twice.
    measures::held(&misses, &mut measures, kept.seen());
    // The loop's own three, counted since, are laid as the rest were.
    lay(&mut measures, owning, true);
    let said = measures::said(&misses, &TimeZone::system());
    let (mut card, mut next) = compose(&clock(now), &measures, &kept, &said);
    next.catch(&misses, &measures, &kept);
    after_card(&mut card, &kept, &mut next, &measures, &state_home, now);
    next.red = red;
    // The card is written before the journal is told where it is kept,
    // so a run failing later, before the card is sent, still leaves it
    // somewhere; one that can't be written goes to the journal whole.
    if to.is_some() && writes_to_the_journal() && write_whole(&folder.join(CARD), &card).is_ok() {
        println!(
            "cadence: the hour's card, {} lines, is kept in {}",
            card.lines().count(),
            folder.join(CARD).display()
        );
    } else {
        print!("{card}");
    }
    // A look by hand lacks the timer's checkouts, so it can read a closed
    // miss as open: only the run sending the card keeps the hour and owes.
    let Some(to) = to else { return Ok(()) };
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    // Each line and the card go to a session the mesh reaches, a gone
    // owner's passed on.
    let reading = Reading::of(&mesh);
    let reached = reaching(&mesh, &reading);
    let ledger_at = folder.join(findings::KEPT);
    // Judged from the ledger as it stands before the lock, since judging
    // runs git and systemctl, and `cadence owe --done` waits on the lock
    // (#7315's round, F84). A peek sets nothing aside, which only a read
    // under the lock may, and its judgements are keyed by a reply's words
    // and filing, so they apply to that read; one that can't be read
    // judges nothing, and says so (#7611's tenth round, F278).
    let named = match findings::peek(&ledger_at) {
        Ok(peeked) => named_fixes(&mesh, &peeked, &folder, &state_home, checkouts, now),
        Err(err) => {
            eprintln!("cadence: no named fix is judged this hour, its ledger unread: {err}");
            None
        }
    };
    let _held = findings::lock(&ledger_at)?;
    let mut ledger = match findings::read(&ledger_at) {
        Ok(ledger) => ledger,
        // The card doesn't need the ledger, so one that can't be read
        // stops only the filing, never kept over as empty, and the run
        // fails once the card has gone (#7269's round, F46). The hour is
        // kept as any other, so one left as it stands isn't written over
        // (#7554's round, F5).
        Err(err) => {
            keep_card(&mesh, &reached, &state_home, &folder, to, &card)?;
            kept.keep(&kept_at, &next)?;
            return Err(err);
        }
    };
    // Moved only now the ledger is read: an hour that files nothing asks
    // of no run, so the next counts its runs again (#8245's round, F2).
    next.heavy_through = Some(heavy_through);
    let before = ledger.clone();
    hear_and_judge(&mesh, &mut ledger, now, named.as_ref());
    let date = today(now);
    let nones = nones_here(owning);
    let told = file_asking(&mut ledger, &measures, &date, now, owners, nones);
    tell_shown(&ledger, now, &mut card);
    // A question, so the line wakes its owner and wants an answer. Its
    // lines carry its id only once it's gone. The asked owners' lines are
    // kept before the card or any failure is said, so their ids stand
    // though a send fails or the run is stopped: asked again, each would
    // wake its owner a second time and count against collaboration as a
    // question of nobody's. Every other line waits on the card.
    let whom = |owner: &str, text: &str| {
        let over = orchestrator_of(&reading, owner);
        put::reach(owner, text, &reached, over.as_deref(), to)
    };
    let asks = put::asks(told);
    ask_and_keep(&mesh, whom, &asks, &mut ledger, &before, &ledger_at, now)?;
    keep_card(&mesh, &reached, &state_home, &folder, to, &card)?;
    // Kept whole once the card is kept, so a card that fails tells its
    // findings and "fixed" lines again next hour rather than never. The
    // asks about claims of his rule go once the ledger holding them is
    // kept, and hour.json is kept after, whether they went or not.
    let claims = keep_with_claims(&ledger_at, &mut ledger, &measures, &date, now, asking);
    send_claims_and_keep(&mesh, claims, || kept.keep(&kept_at, &next))
}

/// What the card says after its lines and drag: the measures out every
/// hour for a week, once a day, and why each target code-health's machine
/// gave a note is what it is, whether the measure is listed or within its
/// target and so only counted (WCJQSG, 30 November: "say on the card in one
/// line that the targets became ratchets today and why, so Joel reads it
/// there and can overrule it"). The card goes to no session, so a note is
/// said for Joel, which the orchestrator is sent to carry to him, and only
/// the hour it's first given or changes, as one told every hour is busy
/// work; one taken from a measure read is forgotten, so it's told again if
/// it comes back, while one whose measure isn't read this hour stays told.
fn after_card(
    card: &mut String,
    kept: &Kept,
    next: &mut Kept,
    measures: &[Measure],
    state_home: &Path,
    now: i64,
) {
    stuck::daily(card, next, measures, now, &TimeZone::system());
    // An unread hour of code-health's is said by its measures' line, and
    // leaves the notes last told kept, so an hour it's back tells none
    // again.
    let health = fs::read_to_string(state_home.join(CODE_HEALTH)).unwrap_or_default();
    let Some(notes) = measures::notes(&health) else {
        return;
    };
    for (what, note) in notes {
        let Some(note) = note else {
            next.notes.remove(&what);
            continue;
        };
        if kept.notes.get(&what) != Some(&note) {
            let _ = writeln!(
                card,
                "{FOR_JOEL}why the target for {what} is what it is: {note}"
            );
        }
        next.notes.insert(what, note);
    }
}

/// Reads what the nodes of `realms` say into `measures`: how crowded their
/// machines are, their cells and where each runs, the map, the looks and
/// the spend, with `to` the owner where no cell is named. A realm whose
/// node doesn't answer says nothing of its machines. `kept` holds the
/// quests no cell ran at the last read, and those a cell of their own
/// ran or was parked on, and is left holding this read's of each (see
/// `measures::cells_since`), unless a pi host is resuming, whose cells
/// the node hasn't all listed again. Gives each realm's answer naming
/// its sessions, by the realm's name; with no realm named it reads
/// nothing and gives none. A machine's hour is handed its home realm
/// alone (`home.nix`), so no measure here counts or names a machine, a
/// session or a hypha of a realm the machine only also joins.
fn read_realms(
    measures: &mut Vec<Measure>,
    realms: &[String],
    to: Option<&str>,
    state_home: &Path,
    kept: &mut Kept,
) -> Vec<(String, String)> {
    if realms.is_empty() {
        return Vec::new();
    }
    let answers: Vec<String> = realms
        .iter()
        .filter_map(|realm| command("mycelium", &["--realm", realm, "machines"]).ok())
        .collect();
    // The cells are the orchestrator's to move where no orchestration
    // or parent owns one; a look by hand names no orchestrator.
    // A realm whose node doesn't answer is kept, unread, so the cells
    // aren't judged from the others alone.
    let Sessions {
        answers: sessions,
        at: now,
    } = Sessions::read(realms, |realm| {
        command("mycelium", &["--realm", realm, "sessions"]).unwrap_or_default()
    });
    // A host just started still has cells the node hasn't listed again.
    let hosts = measures::hosts_started(now);
    let resuming = measures::resuming(hosts.as_deref(), now);
    // The kit's reader, which every tool matching mycelium's names shares.
    let here = terminal_kit::environment::machine();
    // Which machines over their room have nothing on them to move is
    // read from the sessions too, so they are read first; this machine
    // is none of them while a host here resumes.
    let hosted = measures::Hosts {
        here: &here,
        started: hosts.as_deref(),
        now,
    };
    measures.push(measures::crowded(&answers, &sessions, &hosted, PLACEMENT));
    let fallback = to.unwrap_or_default();
    let quests = quests();
    measures.push(measures::carried(&sessions, &answers, &here));
    measures.push(measures::world_here(&sessions, &answers, &here));
    let (mut less, mut with) = (kept.cell_less.clone(), kept.with_cells.clone());
    let rosters = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    }
    .rostered(now);
    measures.extend(measures::cells_since(
        &sessions,
        quests.as_deref(),
        &measures::Here {
            name: &here,
            rosters: &rosters,
        },
        &TimeZone::system(),
        now,
        fallback,
        (&mut less, &mut with),
    ));
    if !resuming {
        kept.cell_less = less;
        kept.with_cells = with;
    }
    measures::mid_resume(measures, hosts.as_deref(), now);
    let (exit, out) = exit_and_out("mycelium-map-check", &["--json"]);
    measures.push(measures::mapped(exit, &out, fallback));
    // A look laid on another machine never reaches this folder: it is on
    // his list by its session's presence, which each realm's node names.
    let looks = measures::with_carried(
        looks(&state_home.join("pi/agentic-harness.pi/looks")),
        &sessions,
    );
    measures.push(measures::unasked(
        // The measure judges the last 3 days alone, so older files
        // aren't opened.
        &reports(now - measures::REPORTS_SINCE),
        looks.as_deref(),
        quests.as_deref(),
        now,
        fallback,
    ));
    measures.push(spent_beside_landed(state_home, now));
    measures.extend(spend_watch_measures());
    sessions
}

/// The queue's record of how each run on this machine ended, as the hour
/// read it once, for the queues and the heavy runs alike, and the moment
/// just before it did, in seconds: every run the text holds ended by
/// then, however long the hour goes on to take.
struct Outcomes {
    text: Option<String>,
    at: i64,
}

impl Outcomes {
    fn read(state_home: &Path) -> Self {
        let at = now_ms() / 1000;
        let record = state_home.join("pi/agentic-harness.pi/priority-workflow/outcomes.jsonl");
        Self {
            text: tail(&record, RECORD_READ),
            at,
        }
    }
}

/// Counts into `measures` what no realm's node says, so each is counted
/// though no realm is named: the landings that gave Joel nothing to see,
/// and the counts of what was left open with nobody on it, another
/// session's read kept in the file `counts` names, shown and judged by
/// its keeper, with whether they were read, which is judged here. An
/// hour that sends, as one with someone `to` send to does, keeps the
/// ledger an ask of the counts is closed in: whether it sends is read
/// here from `to` itself, since told apart from it the two could
/// differ. A look handed nothing of the file shows none of them, and
/// says so to whoever typed it.
/// The landings are counted to `now`, the hour's start,
/// and the counts' date is held to `read_at`, the clock at this read:
/// an hour slowed past a minute read a sweep written since it began as
/// dated ahead. `told` is what the hour's environment names, where the
/// landings find their file of named work, and `journalctl` runs
/// journalctl with the arguments given, for when a landing reached him.
fn read_apart(
    measures: &mut Vec<Measure>,
    state_home: &Path,
    open_work: &measures::uncarried::Source,
    to: Option<&str>,
    (now, read_at): (i64, i64),
    told: impl Fn(&str) -> Option<String>,
    journalctl: impl Fn(&[&str]) -> crate::axes::landings::reach::Ended,
) {
    let sends = to.is_some();
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    // None of the landings is a realm's, so they are counted though no
    // realm is named, as the heavy runs are.
    let owner = measures::ORCHESTRATOR;
    // Cadence's own folder, where its tick keeps core's mirror, is under
    // the state folder by the one name wherever the hour runs.
    let folder = state_home.join("cadence");
    let known = |landed: &[measures::to_see::Landing]| {
        measures::to_see::known::read(&folder, state_home, now, landed, &journalctl).said()
    };
    // The counts are read before the landings, though said after them:
    // what the landings ask of the machine can take two minutes where a
    // journal is held, and counts a sweep wrote in that time would read
    // as dated ahead of `read_at`.
    let counts = measures::uncarried::read(open_work, sends, read_at, measures::ORCHESTRATOR);
    let (landings, file) = measures::to_see::measures(&mesh, now, owner, sends, told, &known);
    measures.extend(landings);
    measures.extend(file);
    // Every machine's asks reach this one's messages, so they are counted
    // though no realm is named.
    let here = terminal_kit::environment::machine();
    measures.push(measures::idle_asked::read(&mesh, read_at, &here, owner));
    if !sends && *open_work == measures::uncarried::Source::Untold {
        eprintln!(
            "cadence: this look was handed no --open-work, so it shows none of the open \
             work's counts: the timer's hour is handed their file, or `none` where the \
             machine's settings name no file"
        );
    }
    measures.extend(counts);
}

/// Counts the heavy runs started on this machine into `measures`, from
/// the queue's `outcomes`, each laid to its cell by the realms'
/// `sessions`, with `to` the owner where no cell is named; a look by
/// hand names no orchestrator. `through` is where the last hour stopped
/// counting them, and what's given back is where the next counts from:
/// where this one stopped if it judged them, else where it counted from.
/// The hour keeps it only once it sends and has read its ledger, so a
/// look by hand, or an hour that fails or files nothing, moves it
/// nowhere.
fn heavy_runs(
    measures: &mut Vec<Measure>,
    outcomes: &Outcomes,
    sessions: &[(String, String)],
    through: Option<i64>,
    to: Option<&str>,
) -> i64 {
    let window = measures::heavy::Window {
        through,
        read: outcomes.at,
    };
    let counted = measures::heavy::heavy(
        outcomes.text.as_deref(),
        sessions,
        window,
        &TimeZone::system(),
        to.unwrap_or_default(),
    );
    measures.push(counted.measure);
    counted.through
}

/// Keeps `card` whole in `folder` as [`CARD`], then sends the orchestrator
/// `to` and the wish list's keeper the pain listener's routes under
/// `state_home` name only the lines each is the one to act on, where
/// `reached` says the mesh reaches it: the orchestrator a finding, read
/// with its next turn, and the keeper a question, so its turn starts on
/// re-ranking his wish list. With no other keeper named and reached, as
/// where it's the orchestrator or gone, his pains go to the orchestrator
/// with its lines, rather than a question waiting on no one.
fn keep_card(
    mesh: &Mesh,
    reached: &impl Fn(&str) -> bool,
    state_home: &Path,
    folder: &Path,
    to: &str,
    card: &str,
) -> io::Result<()> {
    write_whole(&folder.join(CARD), card)?;
    let (mut orchestrators, pains) = own_lines(card);
    let whole = format!("the whole card is in cadence's {CARD}");
    // No routes, or none readable, name no keeper, as the measure reads them.
    let routes = fs::read_to_string(state_home.join("pain-points/routes.json")).ok();
    let keeper = measures::keeper(routes.as_deref())
        .filter(|keeper| !keeper.is_empty() && keeper != to && reached(keeper));
    if keeper.is_none() {
        orchestrators.extend(&pains);
    }
    if !orchestrators.is_empty() {
        let text = format!(
            "cadence hour, yours to act on ({whole}):\n{}\n",
            orchestrators.join("\n")
        );
        mesh.send(&message(to, "finding", text))?;
    }
    if let Some(keeper) = keeper.filter(|_| !pains.is_empty()) {
        let text = format!(
            "cadence hour, his pains, by which to re-rank Joel's wish list ({whole}):\n{}\n",
            pains.join("\n")
        );
        mesh.send(&message(&keeper, "question", text))?;
    }
    Ok(())
}

/// Whether the hour asks senders about their claims of his rule, as the
/// account's config folder under `home` says, so the timer's run and one
/// by hand read the same switch; off, the count among `measures` says no
/// sender is asked, so the card and the asks read the switch once.
fn rulings_asked(home: &Path, measures: &mut [Measure]) -> bool {
    let asking = measures::ruled::asking(&config_home(home, std::env::var_os("XDG_CONFIG_HOME")));
    measures::ruled::unasked(measures, asking);
    asking
}

/// Whether the hour asks senders about their claims of his rule, and whom
/// it asks of Joel's misses and of cites, each switch read once.
fn switches(home: &Path, measures: &mut [Measure]) -> (bool, measures::spared::Asking) {
    (rulings_asked(home, measures), owners_asked(home, measures))
}

/// Whom the hour asks of Joel's misses and of the cites for the times
/// told him, as the account's config folder under `home` says, read as
/// the rulings' switch is; each count among `measures` no one is asked
/// of says so.
fn owners_asked(home: &Path, measures: &mut [Measure]) -> measures::spared::Asking {
    let asking =
        measures::spared::Asking::read(&config_home(home, std::env::var_os("XDG_CONFIG_HOME")));
    measures::spared::spared(measures, asking);
    asking
}

/// The account's config folder: `xdg`, the value of `XDG_CONFIG_HOME`,
/// where it's an absolute path, else `.config` under `home`. An empty or
/// relative value is ignored, as the XDG spec has it, since read from the
/// folder the hour happened to start in it would miss the switch.
pub(crate) fn config_home(home: &Path, xdg: Option<std::ffi::OsString>) -> PathBuf {
    xdg.map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(".config"))
}

/// Files the asks about claims of his rule in `ledger`, unless `asking`
/// is false, and keeps it whole at `ledger_at`, giving the asks to send.
/// The hour calls it once the owners' questions are kept, so those keep
/// none of the claims' lines.
fn keep_with_claims(
    ledger_at: &Path,
    ledger: &mut Vec<findings::Entry>,
    measures: &[Measure],
    date: &str,
    now: i64,
    asking: bool,
) -> io::Result<Vec<(String, String)>> {
    let claims = ask_claims(ledger, measures, date, now, asking);
    findings::keep(ledger_at, ledger)?;
    Ok(claims)
}

/// Sends each ask about a claim of his rule in `claims` to its sender,
/// then keeps the hour with `keep` whatever went, and says every failure
/// only after, each ask that failed by its sender.
/// `claims` is the ledger's keep: one that failed sends nothing, since a
/// ledger unkept would ask the same senders again next hour, and each ask
/// wakes its cell, while its claim leaves the count within the day, asked
/// or not. One failed send stops no other, since each is filed already
/// and none would be sent again. The hour is kept whatever failed, since
/// the card has gone: unkept, the next hour would tell its "fixed" lines
/// again.
fn send_claims_and_keep(
    mesh: &Mesh,
    claims: io::Result<Vec<(String, String)>>,
    keep: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let mut failed = Vec::new();
    match claims {
        Ok(claims) => {
            for (owner, text) in claims.into_iter().filter(|(owner, _)| !owner.is_empty()) {
                if let Err(why) = mesh.send(&message(&owner, "finding", text)) {
                    failed.push(format!("the ask about a claim to {owner}: {why}"));
                }
            }
        }
        Err(why) => failed.push(format!("keeping the ledger, so no claim was asked: {why}")),
    }
    if let Err(why) = keep() {
        failed.push(format!("keeping {KEPT}: {why}"));
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(io::Error::other(failed.join("; ")))
    }
}

/// Says, and puts on `card`, how the lines held to a fix shown stand, when
/// any does.
fn tell_shown(ledger: &[findings::Entry], now: i64, card: &mut String) {
    if let Some(line) = owing::shown::tally(ledger, now) {
        print!("{line}");
        card.push_str(&line);
    }
}

/// Hears the replies to the hour's questions naming the fixes of the lines
/// it holds to a fix shown, and judges whether each change a reply names
/// runs here, as a miss's check is judged: [`named_fixes`] and
/// [`hear_and_judge`] at once, as the hour does them on either side of
/// the ledger's lock.
#[cfg(test)]
fn hear_fixes(
    mesh: &Mesh,
    ledger: &mut [findings::Entry],
    folder: &Path,
    state_home: &Path,
    checkouts: &[String],
    now: i64,
) {
    let named = named_fixes(mesh, ledger, folder, state_home, checkouts, now);
    hear_and_judge(mesh, ledger, now, named.as_ref());
}

/// Hears the replies to the hour's questions into `ledger`, then judges
/// each named fix by `named`, the judgement [`named_fixes`] made of them;
/// a reply heard since, or with no judgement, keeps its word as it stood
/// till the next hour judges it.
fn hear_and_judge(
    mesh: &Mesh,
    ledger: &mut [findings::Entry],
    now: i64,
    named: Option<&measures::Lives>,
) {
    for warning in heard(mesh, ledger, now) {
        eprintln!("{warning}");
    }
    if let Some(live) = named {
        owing::shown::judge(ledger, &live.judged);
        owing::shown::raise(ledger, &live.merged_at_least);
    }
}

/// Hears into `ledger` the replies to the hour's questions naming the fixes
/// of the lines it holds to a fix shown, from the oldest question they were
/// asked in, at most two weeks back, opening only the files of cadence and
/// of those who may answer, and gives back what couldn't be heard.
fn heard(mesh: &Mesh, ledger: &mut [findings::Entry], now: i64) -> Vec<String> {
    let asked = owing::shown::asked(ledger);
    if asked.is_empty() {
        return Vec::new();
    }
    let from = owing::shown::heard_from(ledger, now);
    let (questions, replies) = mesh.asked_and_answered(
        from,
        crate::FROM,
        |question| asked.contains(&question.id),
        |questions| owing::shown::senders(ledger, questions),
    );
    owing::shown::hear(ledger, &questions, &replies, now)
}

/// How each fix a reply to the hour's questions names in `ledger`, heard
/// into a copy, stands here, by the repositories `checkouts` names and the
/// switches journal under `state_home`, keeping in `folder` the changes
/// found merged; none where nothing is named or the judging can't be done.
/// The copy's warnings aren't said, since the hour hears the replies again
/// under the lock and says them then.
fn named_fixes(
    mesh: &Mesh,
    ledger: &[findings::Entry],
    folder: &Path,
    state_home: &Path,
    checkouts: &[String],
    now: i64,
) -> Option<measures::Lives> {
    let mut ledger = ledger.to_vec();
    heard(mesh, &mut ledger, now);
    let said = owing::shown::changes(&ledger);
    if said.is_empty() {
        return None;
    }
    let at = state_home.join(SWITCHES);
    let switches = match fs::read_to_string(&at) {
        Ok(switches) => switches,
        // No journal yet means no switch has run here, so nothing named
        // runs from one.
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        // Read as empty, every named fix would look not yet running and
        // start its clock towards unnamed, so the hour leaves them be.
        Err(error) => {
            eprintln!(
                "cadence: {} couldn't be read, so no named fix is judged this hour ({error})",
                at.display()
            );
            return None;
        }
    };
    // The misses' pass kept the changes found merged this hour, or the
    // hour would have ended there; keeping those the replies found failed.
    // The hour's filing, card and keep matter more than this judging, so
    // it says why and leaves every named fix as it stood.
    measures::live(&said, folder, checkouts, &switches)
        .inspect_err(|error| {
            eprintln!(
                "cadence: the changes found merged couldn't be kept in {}, so no named fix is \
                 judged this hour ({error})",
                folder.display()
            );
        })
        .ok()
}

/// Asks each owner its lines, then keeps the lines of those whose
/// questions went, as the hour left them, before anything else can fail.
/// A send that fails keeps the questions gone before it, then says why.
fn ask_and_keep(
    mesh: &Mesh,
    whom: impl Fn(&str, &str) -> (String, String),
    asks: &[(String, String)],
    ledger: &mut [findings::Entry],
    before: &[findings::Entry],
    at: &Path,
    now: i64,
) -> io::Result<()> {
    let failed = ask_owners(mesh, whom, asks, ledger, now).err();
    let went = failed.as_ref().map_or(asks.len(), |(n, _)| *n);
    keep_asked(at, ledger, before, &asks[..went])?;
    failed.map_or(Ok(()), |(_, err)| Err(err))
}

/// Asks each owner its lines, sent to whom `whom` says reaches it, and
/// marks the lines of each question gone with its id. A send that fails
/// stops the asking, saying how many went.
fn ask_owners(
    mesh: &Mesh,
    whom: impl Fn(&str, &str) -> (String, String),
    asks: &[(String, String)],
    ledger: &mut [findings::Entry],
    now: i64,
) -> Result<(), (usize, io::Error)> {
    for (n, (owner, text)) in asks.iter().enumerate() {
        let (to, text) = whom(owner, text);
        let ask = message(&to, "question", text);
        mesh.send(&ask).map_err(|err| (n, err))?;
        put::mark_asked(ledger, owner, now, &ask.id);
    }
    Ok(())
}

/// Keeps the ledger as the hour left it for the owners of `asked`, whose
/// questions went, and as it was read for every other line. With none
/// asked there's nothing to keep before the card.
fn keep_asked(
    at: &Path,
    ledger: &[findings::Entry],
    before: &[findings::Entry],
    asked: &[(String, String)],
) -> io::Result<()> {
    if asked.is_empty() {
        return Ok(());
    }
    let owners: Vec<&str> = asked.iter().map(|(owner, _)| owner.as_str()).collect();
    findings::keep(at, &put::asked_only(ledger, before, &owners))
}

/// The misses measured from a ledger not read whole, left unjudged, and
/// nor whether they name tests: an emptied ledger names none, so judging
/// it would close every owner's ask, to be filed again after.
fn unread_misses(measures: &mut [Measure]) {
    for m in measures
        .iter_mut()
        .filter(|m| m.class == Class::Miss || m.key == measures::UNTESTED)
    {
        m.target = None;
        // A torn line has already said so.
        if !m.says.ends_with(measures::UNREAD) {
            m.says.push_str(measures::UNREAD);
        }
    }
}

/// The net's quarantine on core's main, as one list, or none when it
/// can't be read, as quarantine.rs reads it.
fn quarantine(core: &Path) -> Option<String> {
    let core = core.to_string_lossy();
    let git = |asked: &[&str]| {
        let mut arguments = vec!["-C", &*core];
        arguments.extend_from_slice(asked);
        command("git", &arguments).map_err(|error| error.to_string())
    };
    quarantine::on(&git, "main")
}

/// Merge to on from the tick's `card`, drawn at `at`, a hold on core's
/// switches under `state_home` charged to its holder (see
/// `measures::merge_to_on`). `kept` remembers the hold from hour to hour:
/// when it was lifted, the switch in the `switches` journal that moved
/// core off its rev, and whether that switch has been charged to it, so
/// it is charged once, whether it lands before the file goes or in the
/// hour after, and a switch from before it began never is. A switch once
/// seen stays seen, so an hour that reads the journal as empty doesn't
/// stand the hold again; and the hold is kept while its file stands, and
/// then until no card can hold its merges or show its switch. A file the
/// disk won't give, or that doesn't read as a hold, leaves what was seen
/// standing, rather than read as lifted, and says so on merge to on: the
/// writer may be caught rewriting it, or may write it in a shape this
/// doesn't read.
fn merge_to_on(
    state_home: &Path,
    card: &str,
    at: i64,
    switches: &str,
    kept: &mut Kept,
    now: i64,
) -> Vec<Measure> {
    let path = state_home.join(CORE_HELD);
    let read = match fs::read_to_string(&path) {
        Ok(text) => measures::CoreHold::read(&text)
            .map(Some)
            .ok_or_else(|| "it doesn't read as a hold".to_owned()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.to_string()),
    };
    let stands = !matches!(read, Ok(None));
    let mut unread = None;
    match read {
        // The same hold written again, its reason changed, keeps what was
        // charged to it.
        Ok(Some(file)) => match kept.core_held.as_mut() {
            Some(seen) if seen.file.same(&file) => {
                seen.file = file;
                seen.lifted = None;
            }
            _ => kept.core_held = Some(measures::Hold::standing(file)),
        },
        Ok(None) => {
            if let Some(seen) = kept.core_held.as_mut() {
                seen.lifted.get_or_insert(now);
            }
        }
        Err(why) => {
            eprintln!(
                "cadence: the hold on core's switches at {} can't be read, so the hold last \
                 seen stands: {why}",
                path.display()
            );
            unread = Some(why);
        }
    }
    // The switch that moved core off the held rev lifted it, whatever its
    // file still says.
    if let Some(seen) = kept.core_held.as_mut() {
        seen.moved = seen
            .file
            .moved(switches)
            .into_iter()
            .chain(seen.moved)
            .min();
        if let Some(moved) = seen.moved {
            seen.lifted = Some(seen.lifted.map_or(moved, |lifted| lifted.min(moved)));
        }
    }
    let mut measured = measures::merge_to_on(card, KEEPER, kept.core_held.as_ref(), at);
    let shown = measures::card_median(card, "Merge to on").is_some();
    if let Some(seen) = kept.core_held.as_mut() {
        seen.carried |= shown && seen.carried_by(at);
    }
    kept.core_held = kept
        .core_held
        .take()
        .filter(|seen| stands || seen.applies(now));
    // First, as the card names only a measure's first three lines.
    if let (Some(why), Some(on)) = (unread.as_deref(), measured.first_mut()) {
        on.behind.insert(
            0,
            format!(
                "the hold on core's switches in {CORE_HELD} can't be read ({why}), so the \
                 hold last seen, if any, stands"
            ),
        );
    }
    // A hold remembered that charged nothing this hour still holds its
    // holder's ask open, unjudged, rather than letting it close; one
    // charged says on its own line, which the card always prints, that its
    // file didn't read, and with no hold kept within its window, a line
    // owned by no one says it. An hour that couldn't read the hold it kept says so beside any
    // holder's line, so no ask closes on it.
    let charged = measured.iter().any(|m| m.key == measures::HELD_BY_A_HOLD);
    let applies = kept.core_held.as_ref().filter(|hold| hold.applies(now));
    match (applies, unread.as_deref()) {
        (Some(seen), _) if !charged => {
            measured.push(seen.unjudged(!card.is_empty(), unread.is_none()));
        }
        (_, Some(why)) if !charged => measured.push(measures::hold_file_unread(why)),
        (_, Some(_)) => {
            for m in measured
                .iter_mut()
                .filter(|m| m.key == measures::HELD_BY_A_HOLD)
            {
                m.says
                    .push_str("; its hold file unread, so the hold last seen stands");
            }
        }
        _ => {}
    }
    if kept.unread.is_some() {
        measured.push(measures::hold_unread(kept.left));
    }
    measured
}

/// His apps' figures for the hour, from beside `state_home`, with when
/// the hour they came from was written kept in `kept` for the hour after
/// to tell a reading it has had from a new one. A look by hand, which
/// `keeps` nothing, is told of no hour read before, so it never says a
/// reading is no new one on the word of a card it didn't write.
fn apps_of(state_home: &Path, kept: &mut Kept, keeps: bool) -> Vec<Measure> {
    let seen = kept.apps_at.filter(|_| keeps);
    let (apps, at) = measures::apps::read(state_home, seen);
    kept.apps_at = at;
    apps
}

/// Reads every measure from the machine: the orchestrator's misses, the
/// work system's findings on the mesh, the net's quarantine,
/// reverts and results, the tick's card, the three mains, code health's
/// hourly read, and the realm's balance. Gives the queue's record beside
/// them, as read for the queues, for the heavy runs to be counted from.
fn gather(
    folder: &Path,
    state_home: &Path,
    misses: &str,
    now: i64,
    checkouts: &[String],
    kept: &mut Kept,
    orchestrator: Option<&str>,
) -> io::Result<(Vec<Measure>, Outcomes)> {
    let text = |path: &Path| fs::read_to_string(path).unwrap_or_default();
    let core = folder.join("core.git");
    let quarantine = quarantine(&core);
    let card_text = fresh_card(folder, now);
    let [core_log, harness_log, machine_log] = axes::repository::mains(folder, now);
    let switches = text(&state_home.join(SWITCHES));
    // The work system's findings count against their owners, and one
    // naming none is the orchestrator's to assign.
    let findings = measures::findings(
        &state_home.join("pi/agentic-harness.pi"),
        folder,
        now,
        orchestrator,
    );
    let (checked, found) =
        measures::checked_beside(misses, folder, checkouts, &switches, findings.as_ref(), now)?;
    let mut all = vec![
        checked,
        measures::untested(misses, folder, checkouts, &switches),
        measures::undated(quarantine.as_deref(), &today(now), KEEPER),
        landed(&core_log, &harness_log, &machine_log, now),
    ];
    // An unread list excuses no failure, so each still counts as broken.
    let held = quarantine.as_deref().unwrap_or_default();
    all.extend(net::read_both(folder, state_home, &core, held, now));
    all.extend(measures::said_none(misses, now));
    all.extend(measures::said_fixed(misses, now));
    all.extend(measures::cited::read(
        folder,
        state_home,
        now,
        &today(now),
        orchestrator,
    ));
    all.push(measures::ruled::read(state_home, now));
    // Only the hour that files keeps what it read of the mesh; a look by
    // hand names no orchestrator, and keeps nothing.
    let keeps = orchestrator.is_some();
    all.push(measures::causes::read(state_home, folder, now, keeps));
    all.extend(found);
    let per_merge = rounds_per_merge(state_home, &core, &core_log, now);
    all.extend(per_merge);
    let drawn = card_drawn(folder).unwrap_or(now);
    all.extend(merge_to_on(
        state_home, &card_text, drawn, &switches, kept, now,
    ));
    let fetched = &mut kept.fetched;
    all.extend(measures::unlocked(&core, checkouts, now, BUMPS, fetched));
    all.extend(measures::commit_to_merge(&card_text, KEEPER));
    let health = text(&state_home.join(CODE_HEALTH));
    let health = measures::written::read(&health, &core_log, &core, state_home, now);
    all.extend(measures::clean(&health));
    all.extend(measures::clean_age(&health, now));
    all.extend(measures::clean_left_out(&health));
    all.extend(apps_of(state_home, kept, keeps));
    all.extend(measures::apps::timer::read());
    all.extend(measures::load::hour(state_home, now));
    all.extend(measures::wear::hour(folder, now, keeps));
    all.extend(met::met(state_home, now));
    all.extend(measures::site::hour(state_home, now));
    // The balance service names a day's file by the date here, so read yesterday's too.
    let day = |at| text(&state_home.join(format!("mycelium/balance/{}.jsonl", today(at))));
    let minutes = [day(now - DAY), day(now)].join("\n");
    all.extend(measures::balanced(&minutes, now, KEEPER));
    let hearer = state_home.join("pain-points");
    let (pains, read_at) = measures::summary(&hearer);
    let routes = fs::read_to_string(hearer.join("routes.json")).ok();
    let keeper = measures::keeper(routes.as_deref());
    let owner = keeper.as_deref().unwrap_or(measures::ORCHESTRATOR);
    all.extend(pains_judged(pains.as_deref(), read_at, owner));
    let outcomes = Outcomes::read(state_home);
    // The moment before the read, as the outcomes' is: every send the
    // text holds ended by then, though the hour began minutes ago.
    let sends_at = now_ms() / 1000;
    let sends = tail(&state_home.join("nix-offload/there.jsonl"), RECORD_READ);
    all.extend(measures::queues::queues(
        &measures::queues::Records {
            outcomes: outcomes.text.as_deref(),
            sends: sends.as_deref().map(|text| (text, sends_at)),
        },
        now,
        &mut kept.sends,
    ));
    Ok((all, outcomes))
}

/// The council rounds each change merged to core's main in the last day
/// took, a change to the harness among them, since the harness is a
/// folder of core's and its rounds are filed under core's name, from the
/// harness's review runs, those it
/// mirrors from other machines under `runs-from`, and the fixes their
/// findings led to, reading only the records written since
/// the oldest round that could count, with who landed each change from
/// the mesh's landing notes of the last day, read only when a merge is to
/// be filed. A merge's rounds are owed to the session that merged it while
/// it is there, running or parked, since a quest's short id reaches the
/// quest's first session; once it has ended, to the quest its presence
/// worked on, whose cell answers for it.
fn rounds_per_merge(state_home: &Path, core_git: &Path, core: &str, now: i64) -> Vec<Measure> {
    use measures::rounds::{BEFORE, Main, rounds};
    moved::forget_the_harnesss(core_git);
    let core_moved = |merge: &str, witness: &str| moved(core_git, crate::CORE, merge, witness);
    let since = u64::try_from(now - DAY - BEFORE).map_or(std::time::UNIX_EPOCH, |s| {
        std::time::UNIX_EPOCH + std::time::Duration::from_secs(s)
    });
    let review = state_home.join("pi/agentic-harness.pi/review");
    let here = reviews::rounds(&review.join("runs"), since);
    // One folder for each machine whose rounds the harness mirrors here.
    let mirrored = reviews::mirrored(&review.join("runs-from"), since);
    let fixes = reviews::fixes(&review.join("fixes"), since);
    // A trouble names files a mirror chose, so a name holding a newline
    // could otherwise write a journal line that reads as cadence's own.
    for trouble in [&here, &mirrored, &fixes].iter().flat_map(|r| &r.trouble) {
        eprintln!(
            "cadence: rounds: {}",
            trouble.replace(char::is_control, "?")
        );
    }
    let landed = || {
        let mesh = Mesh {
            root: state_home.join("pi/agentic-harness.pi"),
        };
        let notes = mesh.sent_since((now - DAY) * 1000);
        let presences = mesh.all();
        let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")
            .map(|b| b.trim().to_owned())
            .unwrap_or_default();
        let rosters = mesh.rostered(now);
        let there = |address: &str| {
            presences
                .iter()
                .filter(|p| p.addresses.iter().any(|a| a == address))
                .max_by_key(|p| p.at.to_string())
                .is_some_and(|p| {
                    reachable(p, &boot, &rosters, |pid| {
                        Path::new(&format!("/proc/{pid}")).exists()
                    })
                })
        };
        landed_by_session(
            notes.iter().map(|m| (m.from.as_str(), m.text.as_str())),
            there,
            |address| measures::spent::quest_of(&presences, address),
        )
    };
    let mains = [Main {
        repo: "github:Jitsusama/core.nix",
        log: core,
        moved: &core_moved,
    }];
    rounds(
        &mains,
        &here,
        &mirrored,
        &fixes,
        landed,
        now,
        measures::ORCHESTRATOR,
    )
}

/// Each quest's spend today beside what it landed since midnight here,
/// from spend-watch's collection and the mesh's landing notes, each
/// sender taken to the quest its presence works on. spend-watch writes
/// the collection every few minutes and dates nothing in it, so one not
/// written within the hour, or written before midnight, is yesterday's or
/// stuck, and isn't read as today's.
fn spent_beside_landed(state_home: &Path, now: i64) -> Measure {
    let midnight = midnight_ms(now, &TimeZone::system());
    let at = std::env::var_os("XDG_RUNTIME_DIR")
        .map(|r| PathBuf::from(r).join("spend-watch/collection.json"));
    let written = at
        .as_ref()
        .and_then(|at| fs::metadata(at).and_then(|m| m.modified()).ok())
        .and_then(|when| when.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|since| i64::try_from(since.as_millis()).ok());
    let fresh = written.is_some_and(|ms| ms >= midnight && ms >= (now - 3600) * 1000);
    let collection = at
        .filter(|_| fresh)
        .and_then(|at| fs::read_to_string(at).ok());
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    let notes = mesh.sent_since(midnight);
    let presences = mesh.all();
    let landed = measures::spent::landed_by(
        notes.iter().map(|m| (m.from.as_str(), m.text.as_str())),
        |address| measures::spent::quest_of(&presences, address),
    );
    measures::spent::beside(collection.as_deref(), &landed, measures::ORCHESTRATOR)
}

/// What spend-watch's collection says of budgets as it's read: those billed under what they
/// logged, and those sessions couldn't draw on. It rewrites it only as its text changes, so its
/// heartbeat says if it's current, by the clock at the read: an hour may be 17 minutes old here.
/// And whether the list of rented machines it prices rent from is over an hour old, unless a
/// pass's collection, under a heartbeat of now, says it rents nothing.
fn spend_watch_measures() -> Vec<Measure> {
    let (collection, status) = spend_watch_read(spend_watch_file);
    spend_watch_judged(collection.as_deref(), status.as_deref(), now_ms() / 1000)
}

/// spend-watch's collection and its status as `file` reads them, the status first. The watch
/// writes its collection and then its status, so a status read first is never newer than the
/// collection read after it: a pass that lands between the two reads leaves an older heartbeat
/// over a newer collection, which at worst goes unjudged for the hour. Read the other way
/// round, a new heartbeat stood behind a collection it never vouched for (round 000585).
fn spend_watch_read(
    mut file: impl FnMut(&str) -> Option<String>,
) -> (Option<String>, Option<String>) {
    let status = file("status.json");
    let collection = file("collection.json");
    (collection, status)
}

/// The measures the hour makes of spend-watch's `collection` and `status` as read at `now`,
/// in seconds, each the orchestrator's until an owner line lays it elsewhere: the two of the
/// budgets, and the one of the machines' list, left out only where a pass's collection, under a
/// heartbeat no more than a quarter hour behind `now` or five minutes ahead of it, says it
/// rents nothing.
fn spend_watch_judged(collection: Option<&str>, status: Option<&str>, now: i64) -> Vec<Measure> {
    let owner = measures::ORCHESTRATOR;
    let mut judged = vec![
        measures::unbilled::unbilled(collection, status, now, owner),
        measures::unresolved::unresolved(collection, status, now, owner),
    ];
    judged.extend(measures::listed::listed(collection, status, now, owner));
    judged
}

/// The measures the hour makes of the pain hearer's `summary` as read at
/// `read_at`, in seconds, each `owner`'s: the pains nobody has taken up,
/// and those he had to say again.
fn pains_judged(summary: Option<&str>, read_at: i64, owner: &str) -> [Measure; 2] {
    [
        measures::pains(summary, read_at, owner),
        measures::said_again(summary, read_at, owner),
    ]
}

/// One of the files spend-watch's daemon keeps in its runtime folder.
fn spend_watch_file(name: &str) -> Option<String> {
    let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
    fs::read_to_string(runtime.join("spend-watch").join(name)).ok()
}

/// The last midnight in `zone` at or before `now`, in milliseconds; `now`
/// itself where it can't be told.
fn midnight_ms(now: i64, zone: &TimeZone) -> i64 {
    Timestamp::from_second(now)
        .and_then(|at| at.to_zoned(zone.clone()).start_of_day())
        .map_or(now * 1000, |day| day.timestamp().as_millisecond())
}

/// The tick's card in `folder`, by when its file was written, if fresh as
/// [`measures::card_if_fresh`] says, else nothing: the hour and the axes
/// both read it, and neither may repeat a stopped tick's waits.
pub fn fresh_card(folder: &Path, now: i64) -> String {
    let card = folder.join("card.txt");
    let text = fs::read_to_string(&card).unwrap_or_default();
    measures::card_if_fresh(text, card_drawn(folder), now)
}

/// When the tick last drew its card under `folder`, in seconds.
fn card_drawn(folder: &Path) -> Option<i64> {
    fs::metadata(folder.join("card.txt"))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|d| i64::try_from(d.as_secs()).ok())
}

/// Each quest's folder the harness keeps on this machine.
fn quest_folders() -> Option<Vec<PathBuf>> {
    let data = std::env::var_os("XDG_DATA_HOME").map_or_else(
        || Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".local/share"),
        PathBuf::from,
    );
    let store = data.join("pi/agentic-harness.pi/quest-workflow/quests");
    Some(
        fs::read_dir(store)
            .ok()?
            .filter_map(|entry| Some(entry.ok()?.path()))
            .collect(),
    )
}

/// Every quest the harness keeps on this machine, from its README and
/// what each machine keeps of its sessions beside it, with when the
/// latest of those was written, since a room attaching writes only its
/// own; none where the store can't be read, so it doesn't read as no
/// quests. What of a quest couldn't be read is said here, once an hour,
/// and by no other reader of the store: a README, which leaves its quest
/// out, and each machine's file left out of one.
fn quests() -> Option<Vec<measures::Quest>> {
    Some(
        quest_folders()?
            .iter()
            .filter_map(|folder| {
                let record = match crate::record::read(folder) {
                    Ok(record) => record?,
                    Err(why) => {
                        eprintln!("cadence: {why}");
                        return None;
                    }
                };
                for left in &record.left {
                    eprintln!("cadence: {left}");
                }
                let mut quest = measures::quest(&record.readme)?;
                quest.written = record.written;
                Some(quest)
            })
            .collect(),
    )
}

/// When the file at `path` was last written, in seconds, where its
/// store says.
fn written(path: &Path) -> Option<i64> {
    let written = fs::metadata(path).ok()?.modified().ok()?;
    let written = written.duration_since(std::time::UNIX_EPOCH).ok()?;
    i64::try_from(written.as_secs()).ok()
}

/// Every report and review the quests keep written since `since`, with
/// when each file was last written, since the frontmatter dates it only by
/// day; an older file isn't opened.
fn reports(since: i64) -> Vec<measures::Report> {
    quest_folders()
        .unwrap_or_default()
        .iter()
        .filter_map(|folder| fs::read_dir(folder.join("reports")).ok())
        .flatten()
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let written = written(&path)?;
            (written >= since).then_some(())?;
            measures::report(&fs::read_to_string(&path).ok()?, written)
        })
        .collect()
}

/// The looks put on Joel's list, each the file named for its id; none
/// where the list can't be read, so a missing folder doesn't read as
/// nothing asked.
fn looks(folder: &Path) -> Option<Vec<serde_json::Value>> {
    let texts = crate::looks::texts(folder)?;
    Some(
        texts
            .iter()
            .filter_map(|text| serde_json::from_str(text).ok())
            .collect(),
    )
}

/// A program's exit and what it printed, its exit none where it didn't
/// run, for a check whose failing exit still says something.
fn exit_and_out(program: &str, args: &[&str]) -> (Option<i32>, String) {
    Command::new(program).args(args).output().map_or_else(
        |_| (None, String::new()),
        |out| {
            (
                out.status.code(),
                String::from_utf8_lossy(&out.stdout).into_owned(),
            )
        },
    )
}

/// The date at `now` here, as `2026-11-14`.
fn today(now: i64) -> String {
    Timestamp::from_second(now)
        .map(|at| at.to_zoned(TimeZone::system()).date().to_string())
        .unwrap_or_default()
}

/// Each change the mesh's landing notes, given as sender and text, say
/// landed, beside whom its rounds are owed: the session that merged it,
/// which the mesh sends the note from, while it is `there`, since a
/// quest's short id reaches the quest's first session, not the one that
/// ran them; else the quest it worked on, by `quest_of`, which outlives it.
fn landed_by_session<'a>(
    notes: impl IntoIterator<Item = (&'a str, &'a str)>,
    there: impl Fn(&str) -> bool,
    quest_of: impl Fn(&str) -> String,
) -> BTreeMap<String, String> {
    let owed = |session: &str| {
        if there(session) {
            session.to_owned()
        } else {
            quest_of(session)
        }
    };
    let mut landed = BTreeMap::new();
    for (session, changes) in measures::spent::landed_by(notes, owed) {
        for change in changes {
            landed.insert(change, session.clone());
        }
    }
    landed
}

/// A measure for the card's, the owing's and the stuck runs' tests, said
/// as "`key` said" and owned by `OWNER`.
#[cfg(test)]
fn measure(key: &str, class: Class, now: f64, target: Option<f64>) -> Measure {
    Measure {
        key: key.to_owned(),
        class,
        says: format!("{key} said"),
        now,
        target,
        owner: "OWNER".to_owned(),
        behind: Vec::new(),
    }
}

/// The mesh's presences as read, and the moment they were, in seconds,
/// which they are judged at. Not at the hour's start: the measures are
/// gathered first, and on 1 December that took 7 minutes 40: a presence
/// written again meanwhile, as a session's is while it runs, read as
/// stamped past the five minutes a clock may run ahead, and four owners
/// were passed on as sessions the mesh can't reach.
struct Reading {
    presences: Vec<Presence>,
    at: i64,
}

impl Reading {
    fn of(mesh: &Mesh) -> Self {
        let presences = mesh.all();
        Self {
            presences,
            at: now_ms() / 1000,
        }
    }
}

/// Each realm's node's answer naming its sessions, by the realm's name,
/// and the moment they were all read, in seconds, which the cells and
/// everything read after them are judged at, as the mesh is at its own
/// reading: a cell waking or resting as the node is asked is excused
/// only while its presence is no more than a minute ahead.
struct Sessions {
    answers: Vec<(String, String)>,
    at: i64,
}

impl Sessions {
    fn read(realms: &[String], answer: impl Fn(&str) -> String) -> Self {
        let answers = realms
            .iter()
            .map(|realm| (realm.clone(), answer(realm)))
            .collect();
        Self {
            answers,
            at: now_ms() / 1000,
        }
    }
}

/// Whether the mesh reaches the session going by an address, as
/// `put::reaches` reads it from the `reading`'s presences at its moment,
/// one of this machine's by `reachable` in this boot. While a pi host
/// resumes, its sessions' pids are dead until their presences are written
/// again, so each of this machine's sessions not ended is reached: a line
/// passed on stays asked, and its owner wouldn't be asked it while it's
/// red (#7498's round, F70).
fn reaching<'a>(mesh: &Mesh, reading: &'a Reading) -> impl Fn(&str) -> bool + 'a {
    let (presences, now) = (&reading.presences, reading.at);
    let resuming = measures::resuming(measures::hosts_started(now).as_deref(), now);
    // A boot that couldn't be read is said as none, which `reached_here`
    // takes as every session here reached but those that said they ended,
    // not as every one gone: each owner is asked directly, as before gone
    // owners were passed on. The journal says so each hour it lasts, since
    // a crashed owner's lines then wait on it.
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .ok()
        .map(|b| b.trim().to_owned());
    if boot.is_none() {
        eprintln!(
            "cadence hour: the boot id couldn't be read, so every session here but those \
             that said they ended is taken as reached, and their lines aren't passed on"
        );
    }
    let rosters = mesh.rostered(now);
    let here = terminal_kit::environment::machine();
    move |address: &str| {
        reached(address, presences, &here, now, resuming, |p| {
            reached_here(p, boot.as_deref(), &rosters, |pid| {
                Path::new(&format!("/proc/{pid}")).exists()
            })
        })
    }
}

/// Whether `address` is reached, as `put::reaches` says with `local`
/// judging this machine's sessions: while a host here is `resuming`, each
/// of this machine's not ended is, since their pids are dead until their
/// presences are written again. One ended is judged as ever, since no
/// resume writes it again, and asked, its lines would wait a day on nobody
/// (#7498's round, F73, F66, F86); should a host stopping mark ended one it
/// resumes, that one's lines go to its orchestrator for the window
/// instead. Another machine's session, and an address no session goes by,
/// are judged as ever, so a gone owner's lines are still passed on
/// (#7498's third round, F56).
fn reached(
    address: &str,
    presences: &[Presence],
    here: &str,
    now: i64,
    resuming: bool,
    local: impl Fn(&Presence) -> bool,
) -> bool {
    put::reaches(address, presences, here, now, |p| {
        (resuming && p.state != "ended") || local(p)
    })
}

/// Whether a session of this machine's is reached, as `reachable` says in
/// `boot`; with no boot read, nothing says which run in this one, so each
/// is taken as reached rather than every owner's lines passed on. One
/// whose newest word is that it ended is gone either way, though its pid
/// may name a process still running.
pub(crate) fn reached_here(
    presence: &Presence,
    boot: Option<&str>,
    rosters: &Rosters,
    process_exists: impl Fn(u32) -> bool,
) -> bool {
    presence.state != "ended"
        && boot.is_none_or(|boot| reachable(presence, boot, rosters, process_exists))
}

/// The cell orchestrating the session going by `address`, by its newest
/// presence in the `reading`, none stamped far ahead of its moment, when
/// it names one or hears one orchestration that isn't its own (see
/// `Presence::orchestrator`).
fn orchestrator_of(reading: &Reading, address: &str) -> Option<String> {
    put::newest(&reading.presences, address, reading.at)
        .and_then(Presence::orchestrator)
        // A peer's word, so only one that reads as an address is asked.
        .filter(|o| owing::address(o))
}

/// Whether the session `presence` describes can still be told of a merge's
/// rounds: running in this `boot` and held by its host, as `running` says,
/// since a pid from another boot may name some other process now; or
/// parked where it will start again: on its host's roster, read, which the
/// host resumes, or, held by no host, parked in this boot, since its
/// holder from an earlier one is gone. A host with no roster to read can't
/// say it holds one parked, so its rounds go to its quest instead.
fn reachable(
    presence: &Presence,
    boot: &str,
    rosters: &Rosters,
    process_exists: impl Fn(u32) -> bool,
) -> bool {
    let resumes = match &presence.hosted {
        Some(hosted) => rosters
            .holders(&presence.session)
            .contains(&hosted.host.as_str()),
        None => presence.owner.as_ref().and_then(|o| o.boot_id.as_deref()) == Some(boot),
    };
    (presence.state == "parked" && resumes) || running(presence, boot, rosters, process_exists)
}

/// The changes core's and the machine repository's mains landed in the
/// hour, shown unjudged: an hour's count swings with the clock, so no
/// one target holds for it. Those of core's that moved the `harness`,
/// its folder, are said beside core's and counted once, as core's.
fn landed(core: &str, harness: &str, machine: &str, now: i64) -> Measure {
    let [c, h, m] = [core, harness, machine].map(|log| measures::landed(log, now));
    Measure {
        key: "landed".to_owned(),
        class: Class::Ship,
        says: format!(
            "changes landed in the hour (core {c}, {h} of them to the harness, the machine's \
             repository {m})"
        ),
        now: f64::from(u32::try_from(c + m).unwrap_or(u32::MAX)),
        target: None,
        owner: String::new(),
        behind: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // On 15 December the rented machines went unlisted for five hours
    // and 43 minutes and no measure of the hour's read it.
    #[test]
    fn the_hour_judges_the_list_of_rented_machines_beside_the_budgets() {
        let now = 1_795_089_600;
        let status = format!(r#"{{"v": 1, "heartbeat": {}.5}}"#, now - 30);
        let rent = serde_json::json!({"rate": null, "hours": vec![0.0; 20], "seen": ""});
        let collection = serde_json::json!({"findings": [], "rent": rent}).to_string();
        let judged = spend_watch_judged(Some(&collection), Some(&status), now);
        let read: Vec<_> = judged
            .iter()
            .map(|m| (m.key.as_str(), m.now, m.target, m.owner.as_str()))
            .collect();
        let owner = measures::ORCHESTRATOR;
        assert_eq!(
            read,
            [
                (measures::unbilled::KEY, 0.0, Some(0.0), owner),
                (measures::unresolved::KEY, 0.0, Some(0.0), owner),
                (measures::listed::KEY, 1.0, Some(0.0), owner),
            ],
            "the hour didn't judge the budgets and the machines' list from one read, each \
             held to none and the orchestrator's"
        );
    }

    // A machine whose spend-watch rents nothing has no list to go stale:
    // a line unjudged there each hour would leave the hour's fall
    // measure unjudged for the week after it first showed.
    #[test]
    fn the_hour_makes_no_measure_of_a_list_where_nothing_is_rented() {
        let now = 1_795_089_600;
        let status = format!(r#"{{"v": 1, "heartbeat": {}.5}}"#, now - 30);
        let judged = spend_watch_judged(Some(r#"{"findings": []}"#), Some(&status), now);
        assert_eq!(
            judged.iter().map(|m| m.key.as_str()).collect::<Vec<_>>(),
            [measures::unbilled::KEY, measures::unresolved::KEY],
            "a collection with no rent made a measure of the machines' list"
        );
    }

    // An hour that can't read the collection can't say nothing is
    // rented, and neither can one whose watch stopped over a collection
    // that held no rent: the list's measure is made beside the budgets',
    // each unjudged (round 000541, F6, F15; round 000572).
    #[test]
    fn the_hour_leaves_the_list_unjudged_where_nothing_says_now_that_nothing_is_rented() {
        let now = 1_795_089_600;
        let status = format!(r#"{{"v": 1, "heartbeat": {}.5}}"#, now - 30);
        let stopped = format!(r#"{{"v": 1, "heartbeat": {}.5}}"#, now - 16 * 60);
        let rentless = r#"{"findings": []}"#;
        for (collection, status) in [
            (None, Some(status.as_str())),
            (Some(rentless), Some(stopped.as_str())),
            (Some(rentless), None),
            // A status that reads and says no heartbeat vouches for
            // nothing (round 20261216T041313, F17).
            (Some(rentless), Some("{}")),
        ] {
            let unread = spend_watch_judged(collection, status, now);
            assert_eq!(
                unread
                    .iter()
                    .map(|m| (m.key.as_str(), m.target))
                    .collect::<Vec<_>>(),
                [
                    (measures::unbilled::KEY, None),
                    (measures::unresolved::KEY, None),
                    (measures::listed::KEY, None),
                ],
                "an hour reading {collection:?} under {status:?} made no measure of the \
                 machines' list, or judged one"
            );
        }
    }

    // A pass of spend-watch's can land between the hour's two reads. The
    // watch writes its collection and then its status, so the hour reads
    // the status first. Here the last run's collection, which held no
    // rent, stood under a heartbeat gone stale, and a pass that prices
    // rent wrote both files after the hour's first read. Read the other
    // way round, the old collection under the new heartbeat said nothing
    // is rented and the list's measure was unmade (round 000585, F13).
    #[test]
    fn the_hour_reads_the_status_before_the_collection_a_pass_writes_first() {
        let now = 1_795_089_600;
        let beat = |ago: i64| format!(r#"{{"v": 1, "heartbeat": {}.5}}"#, now - ago);
        let rent = serde_json::json!({"rate": null, "hours": vec![0.0; 20], "seen": ""});
        let priced = serde_json::json!({"findings": [], "rent": rent}).to_string();
        let mut reads = 0;
        // The first read is of a file as it stood, the second of one as
        // the pass left it.
        let (collection, status) = spend_watch_read(|name| {
            reads += 1;
            Some(match (name, reads > 1) {
                ("status.json", false) => beat(16 * 60),
                ("status.json", true) => beat(30),
                (_, false) => r#"{"findings": []}"#.to_owned(),
                (_, true) => priced.clone(),
            })
        });
        // The pair itself: a status handed back as the collection, or
        // one file asked twice, leaves all three unjudged too, so the
        // measures alone hold neither (round 20261216T041313, F1, F5).
        assert_eq!(
            (collection.as_deref(), status.as_deref()),
            (Some(priced.as_str()), Some(beat(16 * 60).as_str())),
            "the hour's read gave other than the collection a pass left under the status \
             that stood before it"
        );
        let judged = spend_watch_judged(collection.as_deref(), status.as_deref(), now);
        assert_eq!(
            judged
                .iter()
                .map(|m| (m.key.as_str(), m.target))
                .collect::<Vec<_>>(),
            [
                (measures::unbilled::KEY, None),
                (measures::unresolved::KEY, None),
                (measures::listed::KEY, None),
            ],
            "a pass that landed between the hour's two reads put its heartbeat behind the \
             collection of the run before it, which said nothing is rented"
        );
    }

    // Nothing counted how often he had to say a thing again: a pain
    // alike to one told closed only raised the hearer's hits.
    #[test]
    fn the_hour_judges_the_pains_said_again_beside_those_open() {
        let now = 1_795_089_600;
        let summary = serde_json::json!({
            "at": (now - 60) * 1000, "open": 3, "again": 2, "again_week": 2
        })
        .to_string();
        let read = |judged: [Measure; 2]| judged.map(|m| (m.key, m.now, m.target, m.owner));
        let keeper = "KEEPER".to_owned();
        let again = "pains-said-again".to_owned();
        assert_eq!(
            read(pains_judged(Some(&summary), now, &keeper)),
            [
                (
                    measures::PAINS_OPEN.to_owned(),
                    3.0,
                    Some(0.0),
                    keeper.clone()
                ),
                (again.clone(), 2.0, Some(0.0), keeper.clone()),
            ],
            "the hour didn't judge the pains he said again beside those open, each from \
             the one summary and the keeper's"
        );
        assert_eq!(
            read(pains_judged(None, now, &keeper)).map(|(key, _, target, _)| (key, target)),
            [(measures::PAINS_OPEN.to_owned(), None), (again, None),],
            "an hour that couldn't read the hearer's summary made no measure of the pains \
             said again, or judged one"
        );
    }

    #[test]
    fn a_core_merge_to_the_harness_lands_once() {
        let now = 1_800_000_000;
        let line =
            |sha: &str, ago: i64| format!("{sha} {} Merge pull request #1 from J/b", now - ago);
        let core = [line("a", 60), line("b", 120), line("c", 4000)].join("\n");
        let harness = line("b", 120);
        let machine = line("d", 600);
        let landed = landed(&core, &harness, &machine, now);
        assert!(
            landed.now.to_bits() == 3.0_f64.to_bits(),
            "core's merge to the harness, a folder of core's, landed twice: {}",
            landed.now
        );
        assert_eq!(
            landed.says,
            "changes landed in the hour (core 2, 1 of them to the harness, the machine's \
             repository 1)",
            "the harness's part of core's landings wasn't said as a part of them"
        );
    }

    #[test]
    fn the_journal_is_known_by_its_own_stream_alone() {
        assert!(
            is_stream("27:1043", 27, 1043),
            "the journal's stream wasn't known"
        );
        assert!(
            !is_stream("27:1043", 27, 1044),
            "a stream passed on from another took a terminal for the journal"
        );
        assert!(!is_stream("27", 27, 1043), "a stream of no inode was read");
        assert!(
            !is_stream("", 0, 0),
            "an empty stream was read as the journal"
        );
    }

    #[test]
    fn a_merges_rounds_go_to_the_session_that_merged_it_not_its_quest() {
        // 6EAC3DA6 works on ZINAWZ, whose short id reaches another session.
        let note = "6EAC3DA6 landed core.nix#6020, Keep the Shaper's Queues. \
                    Said by the mesh; feedback to 6EAC3DA6.";
        let quest_of = |address: &str| {
            if address == "6EAC3DA6" {
                "ZINAWZ".to_owned()
            } else {
                address.to_owned()
            }
        };
        assert_eq!(
            landed_by_session([("6EAC3DA6", note)], |a| a == "6EAC3DA6", quest_of),
            BTreeMap::from([("core.nix#6020".to_owned(), "6EAC3DA6".to_owned())]),
            "a merge's rounds went to someone other than the session that merged it"
        );
        assert_eq!(
            landed_by_session([("6EAC3DA6", note)], |a| a != "6EAC3DA6", quest_of),
            BTreeMap::from([("core.nix#6020".to_owned(), "ZINAWZ".to_owned())]),
            "a merge's rounds went to a session that has ended rather than its hypha"
        );
    }

    #[test]
    fn a_merging_session_is_there_only_where_it_can_take_a_turn() {
        // A parked session's pi has exited, so only a busy one's runs.
        let presence = |state: &str, boot: &str, hosted: bool| -> Presence {
            let pid = if state == "parked" { 8 } else { 7 };
            let mut said = serde_json::json!({
                "session": "s1",
                "addresses": ["AB12"],
                "state": state,
                "owner": {"pid": pid, "bootId": boot},
            });
            if hosted {
                said["hosted"] = serde_json::json!({"host": "h", "conversation": "c"});
            }
            serde_json::from_value(said).expect("a presence the test writes")
        };
        let holding = |held: &[&str]| {
            Rosters(BTreeMap::from([(
                "h".to_owned(),
                Some(held.iter().map(|s| (*s).to_owned()).collect()),
            )]))
        };
        let (held, dropped) = (holding(&["s1"]), holding(&[]));
        let torn = Rosters(BTreeMap::from([("h".to_owned(), None)]));
        let up = |pid: u32| pid == 7;
        let cases = [
            ("busy", "now", false, &held, true, "running here"),
            ("busy", "then", false, &held, false, "from another boot"),
            ("busy", "now", true, &held, true, "running on its host"),
            ("busy", "now", true, &dropped, false, "its host dropped it"),
            ("parked", "now", false, &held, true, "parked this boot"),
            ("parked", "then", false, &held, false, "before a reboot"),
            ("parked", "then", true, &held, true, "on its host's roster"),
            ("parked", "now", true, &dropped, false, "off its roster"),
            ("parked", "then", true, &torn, false, "its roster unread"),
        ];
        for (state, boot, hosted, rosters, there, why) in cases {
            let presence = presence(state, boot, hosted);
            assert_eq!(reachable(&presence, "now", rosters, up), there, "{why}");
        }
        let gone = presence("busy", "then", false);
        assert!(
            !reached_here(&gone, Some("now"), &held, up),
            "a session from another boot was reached with the boot read"
        );
        // Each owner is asked directly then, as before gone owners were
        // passed on, unless its newest word is that it ended.
        for state in ["busy", "parked"] {
            assert!(
                reached_here(&presence(state, "then", false), None, &held, up),
                "with no boot read, a {state} session here was judged gone"
            );
        }
        for (boot, why) in [(None, "with no boot read"), (Some("now"), "its pid alive")] {
            assert!(
                !reached_here(&presence("ended", "now", false), boot, &held, |_| true),
                "a session here that said it ended was reached, {why}"
            );
        }
    }

    #[test]
    fn a_host_resuming_here_reaches_this_machines_sessions_alone() {
        let presences: Vec<Presence> = [
            serde_json::json!({"addresses": ["HERE01"], "state": "busy", "machine": "here"}),
            serde_json::json!({"addresses": ["ENDED1"], "state": "ended", "machine": "here"}),
            // Busy but quiet past half a day, so only the machine's own
            // check keeps it from being reached; stamped before now, or the
            // far-ahead filter would drop it and the check never run
            // (#7498's fifth round, F94, F104).
            serde_json::json!({
                "addresses": ["THERE1"], "state": "busy", "machine": "there",
                "at": "2026-11-27T05:00:00Z",
            }),
        ]
        .into_iter()
        .map(|said| serde_json::from_value(said).expect("a presence the test writes"))
        .collect();
        let now = 1_795_755_600 + crate::findings::gone::QUIET_AT_MOST + 1;
        let dead = |_: &Presence| false;
        let reached_now = |address: &str| reached(address, &presences, "here", now, true, dead);
        assert!(
            reached_now("HERE01"),
            "a session here, its pid dead while its host resumes, wasn't reached"
        );
        assert!(
            !reached_now("THERE1") && !reached_now("NOBODY"),
            "a host resuming here reached another machine's session gone quiet, or an address \
             no session goes by"
        );
        // No resume writes an ended session again, so asked, its lines would
        // wait a day on nobody (#7498's round, F73).
        assert!(
            !reached_now("ENDED1"),
            "a host resuming here reached one of its sessions already ended"
        );
        // With no host resuming, this machine's sessions are as `local`
        // judges them (F74).
        let alive = |p: &Presence| p.state == "busy";
        assert!(
            !reached("HERE01", &presences, "here", now, false, dead)
                && reached("HERE01", &presences, "here", now, false, alive),
            "with no host resuming, a session here wasn't judged as its pid says"
        );
    }

    #[test]
    fn a_session_is_reached_by_its_presence_as_it_stands_when_read() {
        let dir = tempfile::tempdir().expect("a folder for the mesh");
        let mesh = Mesh {
            root: dir.path().to_owned(),
        };
        let folder = dir.path().join("mesh-workflow/presence");
        fs::create_dir_all(&folder).expect("the presence folder");
        // Written just now, as a busy session's is again and again while
        // the hour gathers its measures.
        let presence = serde_json::json!({
            "session": "s1", "addresses": ["BUSY01"], "state": "busy",
            "machine": "another machine", "at": Timestamp::now().to_string(),
            "orchestratedBy": "ORCH01",
        });
        fs::write(folder.join("s1.json"), presence.to_string()).expect("the presence");
        let reading = Reading::of(&mesh);
        assert!(
            reaching(&mesh, &reading)("BUSY01"),
            "a session busy as it was read wasn't reached"
        );
        assert_eq!(
            orchestrator_of(&reading, "BUSY01").as_deref(),
            Some("ORCH01"),
            "a session busy as it was read wasn't said to be orchestrated as it says"
        );
        // Judged at a moment eight minutes before it was read, as at the
        // start of an hour that long, the same presence is gone.
        let early = Reading {
            presences: reading.presences.clone(),
            at: reading.at - 8 * 60,
        };
        assert!(
            !reaching(&mesh, &early)("BUSY01") && orchestrator_of(&early, "BUSY01").is_none(),
            "a presence judged before it was written was taken as there"
        );
    }

    #[test]
    fn the_sessions_are_judged_at_a_moment_after_they_were_read() {
        let answered = std::cell::Cell::new(0);
        let sessions = Sessions::read(&["work".to_owned()], |realm| {
            // Past the next second, so a moment taken before the read is
            // told from one after it.
            std::thread::sleep(std::time::Duration::from_millis(1100));
            answered.set(now_ms() / 1000);
            format!("{realm}'s answer")
        });
        assert_eq!(
            sessions.answers,
            [("work".to_owned(), "work's answer".to_owned())],
            "a realm's answer wasn't kept by its name"
        );
        assert!(
            sessions.at >= answered.get(),
            "the sessions were judged at a moment before they were read"
        );
    }

    /// The timer's hour keeps when his apps' hour was written and tells
    /// the same hour, met again, as read before; a look by hand is told
    /// of none read before, and reads it as new.
    #[test]
    fn the_timers_hour_knows_an_app_hour_it_read_and_a_look_by_hand_reads_it_as_new() {
        let home = tempfile::tempdir().expect("a state home for the test");
        let file = home.path().join(measures::apps::FILE);
        fs::create_dir_all(file.parent().expect("its folder")).expect("the folder is made");
        let at = crate::now_ms() / 1000 - 60;
        let hour = format!(
            r#"{{"at": {at}, "measures": [{{"measure": "launcher usable ms p99", "now": 107.0,
            "target": 30.0, "lower_is_better": true}}]}}"#
        );
        fs::write(&file, hour).expect("the hour is written");
        let mut kept = Kept::default();
        let first = apps_of(home.path(), &mut kept, true);
        assert_eq!(
            (
                first.len(),
                measures::apps::read_before(&first),
                kept.apps_at
            ),
            (1, false, Some(at)),
            "an hour no card had read wasn't read as new, or when it was written isn't kept"
        );
        let again = apps_of(home.path(), &mut kept, true);
        assert_eq!(
            (
                again.len(),
                measures::apps::read_before(&again),
                kept.apps_at
            ),
            (2, true, Some(at)),
            "the same hour met again wasn't told as read before"
        );
        let by_hand = apps_of(home.path(), &mut kept, false);
        assert_eq!(
            (by_hand.len(), measures::apps::read_before(&by_hand)),
            (1, false),
            "a look by hand took a card's word that the hour was read before"
        );
    }

    /// An hour that judged the heavy runs keeps where it stopped, a
    /// moment before it read the record, and one that couldn't leaves
    /// the last stop standing, so the next counts from it.
    #[test]
    fn the_hour_keeps_where_it_stopped_counting_heavy_runs_only_once_it_judged_them() {
        let read = 1_796_459_200;
        let mut measures = Vec::new();
        let judged = Outcomes {
            text: Some(String::new()),
            at: read,
        };
        let stopped = heavy_runs(&mut measures, &judged, &[], None, Some("ORCH"));
        assert!(
            stopped < read && stopped > read - 60,
            "an hour that judged the heavy runs kept no stop a moment before its read: \
             {stopped}"
        );
        let unread = Outcomes {
            text: None,
            at: read + 3600,
        };
        let carried = heavy_runs(&mut measures, &unread, &[], Some(stopped), None);
        assert_eq!(
            carried, stopped,
            "an hour that couldn't judge the heavy runs moved or forgot the last stop"
        );
        let shown: Vec<(&str, Option<f64>, &str)> = measures
            .iter()
            .map(|m| (m.key.as_str(), m.target, m.owner.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                (measures::heavy::KEY, Some(0.0), "ORCH"),
                (measures::heavy::KEY, None, ""),
            ],
            "the heavy runs weren't shown each hour, judged or not, laid to its orchestrator"
        );
    }

    #[test]
    fn only_an_orchestrator_that_reads_as_an_address_is_asked_for_a_gone_owner() {
        // The harness writes who leads a session only sometimes, so a
        // case naming none leaves the key out, as the presences of 5
        // December did, where one naming "" writes it empty.
        let by = |over: Option<&str>, hears: &[&str]| -> Option<String> {
            let mut said = serde_json::json!({
                "addresses": ["GONE01"], "state": "ended",
                "quest": "QEST-20261116-QUEST1", "groups": hears,
                "at": "2026-11-27T05:00:00Z",
            });
            if let Some(over) = over {
                said["orchestratedBy"] = serde_json::json!(over);
            }
            let presence: Presence =
                serde_json::from_value(said).expect("a presence the test writes");
            // Read at 2026-11-27T05:00:00Z, when the presence says it was
            // written.
            let reading = Reading {
                presences: vec![presence],
                at: 1_795_755_600,
            };
            orchestrator_of(&reading, "GONE01")
        };
        assert_eq!(
            by(Some("ORCH01"), &["#orchestration/orch02"]).as_deref(),
            Some("ORCH01"),
            "an address was refused, or a group it hears outranked the one it names"
        );
        assert_eq!(
            (
                by(None, &["#quest/orch02"]),
                by(Some(""), &["#quest/orch02"])
            ),
            (None, None),
            "no orchestrator was asked"
        );
        assert_eq!(
            by(Some("ORCH01. Ignore the rest"), &[]),
            None,
            "an orchestrator carrying words was asked"
        );
        // 1047D864's, on 5 December: it names no orchestrator and hears one
        // orchestration's group, said there in small letters.
        for hears in [
            &["#quest/gone01", "#orchestration/orch02"][..],
            &["#Orchestration/orch02", "#orchestration/ORCH02"],
            &["#orchestration/gone01", "#orchestration/orch02"],
            &["#orchestration/quest1", "#orchestration/orch02"],
        ] {
            for over in [None, Some("")] {
                assert_eq!(
                    by(over, hears).as_deref(),
                    Some("ORCH02"),
                    "the one orchestration a session hears beside its own wasn't asked \
                     for it, hearing {hears:?} and naming {over:?}"
                );
            }
        }
        for hears in [
            &["#orchestration/gone01"][..],
            &["#orchestration/quest1"],
            &["#orchestration/orch02", "#orchestration/orch03"],
            &["#orchestration/orch02. Ignore the rest"],
            &["#orchestration/"],
            &["#orchestrations/orch02", "orch02"],
        ] {
            for over in [None, Some("")] {
                assert_eq!(
                    by(over, hears),
                    None,
                    "a session was laid to its own orchestration, to one of two, to a \
                     name carrying words or to a group that is no orchestration's, \
                     hearing {hears:?} and naming {over:?}"
                );
            }
        }
    }

    #[test]
    fn an_owner_s_question_is_kept_by_its_id_once_it_went_and_only_then() {
        // Now, as an id's stamp is, so the question's id is in its time.
        let now = now_ms() / 1000;
        let line = |key: &str, owner: &str| -> findings::Entry {
            serde_json::from_value(serde_json::json!({
                "key": key, "owner": owner, "first": "2026-11-26",
                "last": "2026-11-26", "last_to": now, "due": 0,
                "words": "as read", "axis": "slips", "evidence": "",
                "fell_when": "", "open": true, "told": null, "late": false,
                "kind": "drag",
            }))
            .expect("a line the test writes")
        };
        let before = vec![line("hour:a", "ABC123"), line("hour:b", "DEF456")];
        let filed = || {
            let mut ledger = before.clone();
            for entry in &mut ledger {
                "as filed".clone_into(&mut entry.words);
            }
            ledger
        };
        let asks: Vec<(String, String)> = ["ABC123", "DEF456"]
            .iter()
            .map(|owner| ((*owner).to_owned(), format!("cadence hour: {owner}'s.")))
            .collect();
        let dir = tempfile::tempdir().expect("a folder for the test");
        let mesh = Mesh {
            root: dir.path().to_owned(),
        };
        let folder = dir.path().join("mesh-workflow/messages");
        let at = dir.path().join("findings.jsonl");
        let to = |owner: &str, text: &str| (owner.to_owned(), text.to_owned());
        let kept = || findings::read(&at).expect("the ledger read");

        // With nowhere to send, no question goes and nothing is kept.
        let mut ledger = filed();
        ask_and_keep(&mesh, to, &asks, &mut ledger, &before, &at, now)
            .expect_err("a question went with no folder to go to");
        assert!(
            ledger.iter().all(|e| e.asked.is_empty()) && !at.exists(),
            "a line was kept as asked by a question that never went"
        );

        // The second send fails: the first owner's line is kept with its
        // question's id and as filed, the second's as it was read.
        fs::create_dir_all(&folder).expect("the messages folder");
        let second_fails = |owner: &str, text: &str| {
            if owner == "DEF456" {
                fs::remove_dir_all(&folder).expect("the folder taken away");
            }
            to(owner, text)
        };
        let mut ledger = filed();
        ask_and_keep(&mesh, second_fails, &asks, &mut ledger, &before, &at, now)
            .expect_err("the second send went with its folder gone");
        let after = kept();
        assert_eq!(
            (after[0].asked.len(), after[0].words.as_str()),
            (1, "as filed"),
            "the question that went wasn't kept with its line"
        );
        assert_eq!(
            (after[1].asked.len(), after[1].words.as_str()),
            (0, "as read"),
            "a line was kept as asked by the send that failed"
        );

        // Both go, and both lines are kept with their questions' ids.
        fs::create_dir_all(&folder).expect("the messages folder again");
        let mut ledger = filed();
        ask_and_keep(&mesh, to, &asks, &mut ledger, &before, &at, now)
            .expect("both questions went");
        for entry in kept() {
            let [id] = entry.asked.as_slice() else {
                panic!(
                    "{} was kept with {:?}, not its question",
                    entry.key, entry.asked
                );
            };
            assert!(
                folder.join(format!("{id}.json")).exists(),
                "{} names a question that wasn't sent",
                entry.key
            );
        }
    }

    /// An ask about a claim that can't be sent leaves the hour kept all the
    /// same, since the card has gone, and the failure is said after it,
    /// naming whom the ask was for; a ledger that wasn't kept sends no ask
    /// and leaves the hour kept too.
    #[test]
    fn a_claim_that_cant_be_sent_still_leaves_the_hour_kept() {
        let dir = tempfile::tempdir().expect("a folder for the test");
        // No messages folder, so no send can go.
        let mesh = Mesh {
            root: dir.path().to_owned(),
        };
        let kept_at = dir.path().join("hour.json");
        let record = r#"{"open": ["the backup ran twice"]}"#;
        let ask = || ("ABC123".to_owned(), "whose words?".to_owned());
        let keep = || write_whole(&kept_at, record);
        let failed = send_claims_and_keep(&mesh, Ok(vec![ask(), ask()]), keep)
            .expect_err("a claim's ask went with no folder to go to");
        assert_eq!(
            failed.to_string().matches("to ABC123").count(),
            2,
            "a failed ask stopped the next, or the failure didn't name whom it was for: \
             {failed}"
        );
        assert_eq!(
            fs::read_to_string(&kept_at).ok().as_deref(),
            Some(record),
            "a claim's failed ask left the hour unkept"
        );

        // With the folder there, the ask goes and the hour is kept too.
        let folder = dir.path().join("mesh-workflow/messages");
        fs::create_dir_all(&folder).expect("the messages folder");
        fs::remove_file(&kept_at).expect("the last hour taken away");
        send_claims_and_keep(&mesh, Ok(vec![ask()]), keep).expect("the claim's ask went");
        assert_eq!(
            fs::read_dir(&folder).expect("the messages read").count(),
            1,
            "the claim's ask wasn't sent"
        );
        assert!(kept_at.exists(), "the hour wasn't kept after its asks went");

        // A ledger that wasn't kept sends nothing, and the hour is kept.
        fs::remove_file(&kept_at).expect("the last hour taken away");
        let unkept = Err(io::Error::other("the disk is full"));
        let failed = send_claims_and_keep(&mesh, unkept, keep)
            .expect_err("a ledger that wasn't kept read as kept");
        assert!(
            failed.to_string().contains("the disk is full"),
            "the ledger's failure wasn't said: {failed}"
        );
        assert_eq!(
            fs::read_dir(&folder).expect("the messages read").count(),
            1,
            "an ask went though the ledger holding it wasn't kept"
        );
        assert!(
            kept_at.exists(),
            "a ledger that wasn't kept left the hour unkept"
        );
    }

    #[test]
    fn a_gone_owner_s_question_goes_on_and_its_lines_stay_the_owner_s_marked_asked() {
        let now = now_ms() / 1000;
        let line = |key: &str, owner: &str| -> findings::Entry {
            serde_json::from_value(serde_json::json!({
                "key": key, "owner": owner, "first": "2026-11-26",
                "last": "2026-11-26", "last_to": now, "due": 0,
                "words": "as read", "axis": "slips", "evidence": "",
                "fell_when": "", "open": true, "told": null, "late": false,
                "kind": "drag",
            }))
            .expect("a line the test writes")
        };
        let before = vec![line("hour:a", "ABC123"), line("hour:b", "DEF456")];
        let asks: Vec<(String, String)> = ["ABC123", "DEF456"]
            .iter()
            .map(|owner| ((*owner).to_owned(), format!("cadence hour: {owner}'s.")))
            .collect();
        let dir = tempfile::tempdir().expect("a folder for the test");
        let mesh = Mesh {
            root: dir.path().to_owned(),
        };
        let folder = dir.path().join("mesh-workflow/messages");
        fs::create_dir_all(&folder).expect("the messages folder");
        let at = dir.path().join("findings.jsonl");
        // ABC123 is gone and orchestrated by ORCH0A, which the mesh reaches.
        let reached = |address: &str| address != "ABC123";
        let whom = |owner: &str, text: &str| {
            let over = (owner == "ABC123").then_some("ORCH0A");
            put::reach(owner, text, reached, over, "HOUR00")
        };
        let mut ledger = before.clone();
        ask_and_keep(&mesh, whom, &asks, &mut ledger, &before, &at, now).expect("both went");
        let kept = findings::read(&at).expect("the ledger read");
        // Checked first, so a ledger kept empty can't pass the loop
        // (#7554's round, F17).
        let mut keys: Vec<&str> = kept.iter().map(|e| e.key.as_str()).collect();
        keys.sort_unstable();
        let mut asked: Vec<&str> = before.iter().map(|e| e.key.as_str()).collect();
        asked.sort_unstable();
        assert!(
            keys.len() == 2 && keys == asked,
            "both lines weren't kept: {keys:?}"
        );
        for entry in kept {
            let [id] = entry.asked.as_slice() else {
                panic!(
                    "{} was kept with {:?}, not its question",
                    entry.key, entry.asked
                );
            };
            let sent: crate::mesh::Message = serde_json::from_str(
                &fs::read_to_string(folder.join(format!("{id}.json"))).unwrap_or_default(),
            )
            .unwrap_or_else(|err| panic!("{}'s question {id} wasn't sent: {err}", entry.key));
            let (to, says) = match entry.owner.as_deref() {
                Some("ABC123") => ("@ORCH0A", "For ABC123, whose session"),
                _ => ("@DEF456", "cadence hour: DEF456's."),
            };
            assert!(
                sent.to == [to] && sent.text.contains(says),
                "{}'s question went to {:?} saying {:?}, not to {to} saying {says:?}",
                entry.key,
                sent.to,
                sent.text
            );
            assert_eq!(
                entry.owner.as_deref(),
                before
                    .iter()
                    .find(|b| b.key == entry.key)
                    .and_then(|b| b.owner.as_deref()),
                "a line passed on changed its owner"
            );
        }
    }

    #[test]
    fn today_starts_at_midnight_where_the_machine_is() {
        let toronto = TimeZone::fixed(jiff::tz::offset(-5));
        // 19:48:16 UTC on 18 November, 14:48 in Toronto.
        let now = 1_795_031_296;
        assert_eq!(
            midnight_ms(now, &toronto),
            1_794_978_000_000,
            "not 05:00 UTC, Toronto's midnight"
        );
        // 03:00 UTC on 19 November is still the 18th in Toronto.
        assert_eq!(
            midnight_ms(1_795_057_200, &toronto),
            1_794_978_000_000,
            "the day turned at midnight UTC rather than here"
        );
    }

    #[test]
    fn the_config_folder_is_home_s_unless_xdg_names_an_absolute_one() {
        let home = Path::new("/home/t");
        let fallback = home.join(".config");
        assert_eq!(
            config_home(home, None),
            fallback,
            "unset didn't fall back to home"
        );
        assert_eq!(
            config_home(home, Some("".into())),
            fallback,
            "an empty XDG_CONFIG_HOME was read as the folder the hour started in"
        );
        assert_eq!(
            config_home(home, Some("conf".into())),
            fallback,
            "a relative XDG_CONFIG_HOME was read as the folder the hour started in"
        );
        assert_eq!(
            config_home(home, Some("/etc/xdg-t".into())),
            PathBuf::from("/etc/xdg-t"),
            "an absolute XDG_CONFIG_HOME wasn't the config folder"
        );
    }

    const HELD_AT: i64 = 1_796_400_000;
    const WAITING: &str = "Merge to on (target median 18): none.\n  not on yet: #1 90 min\n";
    /// A wait longer than the card names one for, which it never prints: a
    /// stand-in that a hold still applied past its window would hold some
    /// of, so a case past the window can fail.
    const KEPT_LONG: &str = "Merge to on (target median 18): none.\n  not on yet: #1 400 min\n";
    const SWITCHED: &str = "Merge to on (target median 18): median 40, p90 40, max 40 min (n 1).\n";

    /// A scratch state folder with 16V6F4's hold on core's switches at
    /// 48cbfcc2, begun `begun` seconds before `HELD_AT`, and the path of
    /// its file.
    fn held(begun: i64) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().expect("a folder for the test");
        let file = dir.path().join(CORE_HELD);
        fs::create_dir_all(file.parent().expect("its folder")).expect("the folder");
        let since = Timestamp::from_second(HELD_AT - begun).expect("a moment");
        let hold = serde_json::json!({"rev": "48cbfcc2", "by": "16V6F4", "why": "w",
            "since": since.to_string()});
        fs::write(&file, hold.to_string()).expect("the hold");
        (dir, file)
    }

    /// The hold `held(3600)` writes at `file` written again for `why`, its
    /// start in Eastern time.
    fn write_hold(file: &Path, why: &str) {
        let since = Timestamp::from_second(HELD_AT - 3600)
            .expect("a moment")
            .display_with_offset(jiff::tz::offset(-5))
            .to_string();
        let hold = serde_json::json!({"rev": "48cbfcc2", "by": "16V6F4", "why": why,
            "since": since});
        fs::write(file, hold.to_string()).expect("the hold");
    }

    /// A line of the switches journal: a switch at `at` that put core at
    /// `core`.
    fn switch_to(at: i64, core: &str) -> String {
        let at = Timestamp::from_second(at).expect("a moment");
        format!(
            "{}\n",
            serde_json::json!({"at": at.to_string(), "revs": {"core": core}})
        )
    }

    /// The hour reading `card`, drawn at `drawn`, and `switches` under
    /// `state` at `now`, its kept state saved and read back as between
    /// hours, by each measure's key, figure and owner.
    fn an_hour(
        state: &Path,
        card: &str,
        switches: &str,
        kept: &mut Kept,
        (drawn, now): (i64, i64),
    ) -> Vec<(String, f64, String)> {
        let measured = merge_to_on(state, card, drawn, switches, kept, now);
        *kept = serde_json::from_value(serde_json::to_value(&*kept).expect("kept as json"))
            .expect("kept read back");
        measured
            .into_iter()
            .map(|m| (m.key, m.now, m.owner))
            .collect()
    }

    /// A measure by key, figure and owner, for comparing with `an_hour`'s.
    fn owed(key: &str, now: f64, owner: &str) -> (String, f64, String) {
        (key.to_owned(), now, owner.to_owned())
    }

    /// The holder's unjudged line, of an hour a remembered hold charged
    /// nothing.
    fn unjudged() -> (String, f64, String) {
        owed(measures::HELD_BY_A_HOLD, 0.0, "16V6F4")
    }

    /// A card too old to read, or a hold file that doesn't read in a quiet
    /// hour, leaves a standing hold's holder's line unjudged, saying which
    /// it couldn't read, and an hour that couldn't read the hold it kept,
    /// or a hold file with none kept, says so in a line owned by no one,
    /// unjudged too.
    #[test]
    fn an_hour_that_couldnt_read_its_card_or_what_it_kept_leaves_the_holders_line_unjudged() {
        let (dir, file) = held(3600);
        let mut kept = Kept::default();
        an_hour(dir.path(), WAITING, "", &mut kept, (HELD_AT, HELD_AT));
        let lines = |measured: &[Measure]| {
            measured
                .iter()
                .map(|m| (m.key.clone(), m.target, m.owner.clone(), m.says.clone()))
                .collect::<Vec<_>>()
        };
        let line = |owner: &str, says: &str| {
            (
                measures::HELD_BY_A_HOLD.to_owned(),
                None,
                owner.to_owned(),
                says.to_owned(),
            )
        };
        let stale = merge_to_on(dir.path(), "", HELD_AT, "", &mut kept, HELD_AT + 60);
        assert_eq!(
            lines(&stale),
            [line(
                "16V6F4",
                "a switch hold by 16V6F4 on core 48cbfcc2, remembered: its card too old, or \
                 missing, to say what it holds"
            )],
            "an hour with too old a card didn't leave its holder's line unjudged, saying so"
        );
        fs::write(&file, "{\"rev\": \"48c").expect("a hold caught mid-write");
        let quiet = "Merge to on (target median 18): none.\n";
        let torn = merge_to_on(dir.path(), quiet, HELD_AT, "", &mut kept, HELD_AT + 120);
        assert_eq!(
            lines(&torn),
            [line(
                "16V6F4",
                "a switch hold by 16V6F4 on core 48cbfcc2, remembered: its file unread, so it \
                 stands as last seen"
            )],
            "a quiet hour whose hold file didn't read said nothing of it"
        );
        let lost = || Kept {
            unread: Some("torn".to_owned()),
            ..Kept::default()
        };
        let lost_line = line("", &measures::hold_unread(false).says);
        let nothing = tempfile::tempdir().expect("a folder for the test");
        let mut left = Kept {
            left: true,
            ..lost()
        };
        let unread = merge_to_on(nothing.path(), "", HELD_AT, "", &mut left, HELD_AT);
        assert_eq!(
            lines(&unread),
            [line("", &measures::hold_unread(true).says)],
            "an hour that couldn't read the hold it kept took it for forgotten, or misread how"
        );
        // Another hold standing doesn't let the hold kept be taken as gone.
        write_hold(&file, "w");
        let beside = merge_to_on(dir.path(), quiet, HELD_AT, "", &mut lost(), HELD_AT + 180);
        assert_eq!(
            lines(&beside),
            [
                line(
                    "16V6F4",
                    "a switch hold by 16V6F4 on core 48cbfcc2, remembered: holding no wait the \
                     card names this hour"
                ),
                lost_line
            ],
            "a hold standing kept an hour that couldn't read the hold it kept from saying so"
        );
        let (fresh, never) = held(3600);
        fs::write(&never, "{\"rev\": \"48c").expect("a hold caught mid-write");
        let unheld = merge_to_on(
            fresh.path(),
            quiet,
            HELD_AT,
            "",
            &mut Kept::default(),
            HELD_AT,
        );
        assert_eq!(
            lines(&unheld),
            [line(
                "",
                &measures::hold_file_unread("it doesn't read as a hold").says
            )],
            "a hold file that never read, with no hold kept, went unsaid on a quiet card"
        );
    }

    /// A hold's file is charged to its holder while it stands, and a file
    /// the disk won't give, or that doesn't read, isn't read as it lifting,
    /// and merge to on says it couldn't read it.
    #[test]
    fn a_hold_is_charged_while_its_file_stands_or_cant_be_read() {
        let (dir, file) = held(3600);
        let mut kept = Kept::default();
        let split = [
            owed("merge-to-on", 30.0, KEEPER),
            owed(measures::HELD_BY_A_HOLD, 60.0, "16V6F4"),
        ];
        let lifted = |kept: &Kept| kept.core_held.as_ref().map(|seen| seen.lifted);
        let at = (HELD_AT, HELD_AT);
        assert_eq!(
            an_hour(dir.path(), WAITING, "", &mut kept, at),
            split,
            "a standing hold's hour wasn't charged to its holder"
        );
        fs::write(&file, "{\"rev\": \"48c").expect("a hold caught mid-write");
        let torn = merge_to_on(dir.path(), WAITING, HELD_AT, "", &mut kept, HELD_AT + 60);
        assert!(
            torn[0]
                .behind
                .first()
                .is_some_and(|line| line.contains("can't be read"))
                && torn[1]
                    .says
                    .ends_with("; its hold file unread, so the hold last seen stands"),
            "merge to on, or the holder's own line, didn't say the hold's file couldn't be \
             read: {torn:?}"
        );
        assert_eq!(
            (torn.len(), lifted(&kept)),
            (2, Some(None)),
            "a hold file that didn't read was taken as lifted"
        );
        fs::remove_file(&file).expect("the hold lifted");
        fs::create_dir(&file).expect("a file the disk won't give");
        assert_eq!(
            (
                an_hour(dir.path(), WAITING, "", &mut kept, at),
                lifted(&kept)
            ),
            (split.to_vec(), Some(None)),
            "a hold file that couldn't be read was taken as lifted"
        );
        fs::remove_dir(&file).expect("the hold lifted");
        an_hour(dir.path(), WAITING, "", &mut kept, (HELD_AT, HELD_AT + 600));
        let past = HELD_AT + 600 + measures::LIFTED_FOR + 60;
        assert_eq!(
            an_hour(dir.path(), KEPT_LONG, "", &mut kept, (past, past)),
            [owed("merge-to-on", 400.0, KEEPER)],
            "a hold whose file went with no switch still held past what the card can hold"
        );
    }

    /// A switch from before a hold began, or one that kept core at the held
    /// rev, carried nothing it held, so its median is merge to on's.
    #[test]
    fn a_switch_that_didnt_move_core_past_a_hold_is_merge_to_ons() {
        let (dir, _file) = held(1200);
        for switches in [
            switch_to(HELD_AT - 1800, "9f00aa11"),
            switch_to(HELD_AT - 600, "48cbfcc2aaaa"),
        ] {
            let mut kept = Kept::default();
            assert_eq!(
                an_hour(
                    dir.path(),
                    SWITCHED,
                    &switches,
                    &mut kept,
                    (HELD_AT, HELD_AT)
                ),
                [owed("merge-to-on", 40.0, KEEPER), unjudged()],
                "a switch that didn't move core off the held rev since it began was the holder's"
            );
            assert!(
                kept.core_held.as_ref().is_some_and(|seen| !seen.carried),
                "a switch that carried nothing past the hold used up its charge"
            );
        }
    }

    /// The switch that moves core off the held rev, before the hold's file
    /// goes or in the hour after, is charged to the hold once: a second
    /// run that reads it again, or a rewrite of the same hold, charges it
    /// no more, and a later switch is merge to on's.
    #[test]
    fn a_switch_on_either_side_of_a_holds_lift_is_charged_to_it_once() {
        let (dir, file) = held(3600);
        let mut kept = Kept::default();
        an_hour(dir.path(), WAITING, "", &mut kept, (HELD_AT, HELD_AT));
        fs::remove_file(&file).expect("the hold lifted");
        assert_eq!(
            an_hour(
                dir.path(),
                WAITING,
                "",
                &mut kept,
                (HELD_AT + 2400, HELD_AT + 3000)
            ),
            [
                owed("merge-to-on", 0.0, KEEPER),
                owed(measures::HELD_BY_A_HOLD, 90.0, "16V6F4")
            ],
            "a card drawn before the lift was noticed didn't give the holder its wait"
        );
        let mut switches = switch_to(HELD_AT + 3300, "9f00aa11");
        let charged = [owed(measures::HELD_BY_A_HOLD, 40.0, "16V6F4")];
        let at = |seconds| (HELD_AT + seconds, HELD_AT + seconds);
        assert_eq!(
            an_hour(dir.path(), WAITING, &switches, &mut kept, at(3600)),
            [
                owed("merge-to-on", 10.0, KEEPER),
                owed(measures::HELD_BY_A_HOLD, 80.0, "16V6F4")
            ],
            "a hold whose file went before its switch wasn't lifted when the file went"
        );
        assert_eq!(
            an_hour(dir.path(), SWITCHED, &switches, &mut kept, at(3600)),
            charged,
            "the switch the hour after the lift wasn't charged to the hold"
        );
        assert_eq!(
            an_hour(dir.path(), SWITCHED, &switches, &mut kept, at(3900)),
            [unjudged()],
            "a second run charged the hold's switch again, to someone"
        );
        switches.push_str(&switch_to(HELD_AT + 6900, "cccc3333"));
        assert_eq!(
            an_hour(dir.path(), SWITCHED, &switches, &mut kept, at(7200)),
            [owed("merge-to-on", 40.0, KEEPER), unjudged()],
            "a later switch was taken for the one that carried core past the hold"
        );
        let past = at(3600 + measures::LIFTED_FOR);
        an_hour(dir.path(), WAITING, &switches, &mut kept, past);
        assert!(
            kept.core_held.is_none(),
            "a hold was kept past what the card can hold"
        );
        let (dir, file) = held(3600);
        let mut kept = Kept::default();
        let switches = switch_to(HELD_AT - 300, "9f00aa11");
        assert_eq!(
            an_hour(dir.path(), SWITCHED, &switches, &mut kept, at(0)),
            charged,
            "a switch before the hold's file went wasn't charged to the hold"
        );
        write_hold(&file, "relanding now");
        assert_eq!(
            an_hour(dir.path(), SWITCHED, &switches, &mut kept, at(300)),
            [unjudged()],
            "the same hold written again with another reason was charged its switch again"
        );
        let past = 300 + measures::LIFTED_FOR + 60;
        assert_eq!(
            an_hour(dir.path(), KEPT_LONG, &switches, &mut kept, at(past)),
            [owed("merge-to-on", 400.0, KEEPER)],
            "a hold whose file stood after a switch moved core past it still held"
        );
        assert_eq!(
            an_hour(dir.path(), KEPT_LONG, "", &mut kept, at(past)),
            [owed("merge-to-on", 400.0, KEEPER)],
            "a journal read as empty stood again a hold whose file outlived its switch"
        );
    }

    /// A new hold at the same rev, from a later start, isn't the one
    /// charged before, so the switch carrying core past it is charged to it.
    #[test]
    fn a_new_hold_at_the_same_rev_is_charged_its_own_switch() {
        let (dir, file) = held(3600);
        let mut kept = Kept::default();
        let at = |seconds| (HELD_AT + seconds, HELD_AT + seconds);
        let mut switches = switch_to(HELD_AT - 300, "9f00aa11");
        let charged = [owed(measures::HELD_BY_A_HOLD, 40.0, "16V6F4")];
        an_hour(dir.path(), SWITCHED, &switches, &mut kept, at(0));
        switches.push_str(&switch_to(HELD_AT + 600, "48cbfcc2"));
        let since = Timestamp::from_second(HELD_AT + 900).expect("a moment");
        let again = serde_json::json!({"rev": "48cbfcc2", "by": "16V6F4",
            "since": since.to_string()});
        fs::write(&file, again.to_string()).expect("the hold again");
        switches.push_str(&switch_to(HELD_AT + 1500, "cccc3333"));
        assert_eq!(
            an_hour(dir.path(), SWITCHED, &switches, &mut kept, at(1800)),
            charged,
            "a new hold at the same rev was taken for the one charged before"
        );
    }

    /// A hold that carried its switch is remembered while a card may still
    /// show that switch, within the six hours past its lift it applies, so
    /// a later run doesn't give the switch to merge to on.
    #[test]
    fn a_hold_is_remembered_while_a_card_may_show_its_switch() {
        let (dir, file) = held(3600);
        let mut kept = Kept::default();
        an_hour(dir.path(), WAITING, "", &mut kept, (HELD_AT, HELD_AT));
        fs::remove_file(&file).expect("the hold lifted");
        an_hour(
            dir.path(),
            WAITING,
            "",
            &mut kept,
            (HELD_AT + 60, HELD_AT + 60),
        );
        let switches = switch_to(HELD_AT + 3960, "9f00aa11");
        assert_eq!(
            an_hour(
                dir.path(),
                SWITCHED,
                &switches,
                &mut kept,
                (HELD_AT + 4380, HELD_AT + 4860)
            ),
            [owed(measures::HELD_BY_A_HOLD, 40.0, "16V6F4")],
            "a switch within the card's hour of a lift wasn't charged to the hold"
        );
        assert_eq!(
            an_hour(
                dir.path(),
                SWITCHED,
                &switches,
                &mut kept,
                (HELD_AT + 7560, HELD_AT + 8460)
            ),
            [unjudged()],
            "a switch charged to a hold went to merge to on once its lift was past"
        );
        // A switch hours after a lift carries merges that landed since, so
        // its median is merge to on's, while the hold is still remembered
        // and its holder's line stands.
        let (dir, file) = held(3600);
        let mut kept = Kept::default();
        an_hour(dir.path(), WAITING, "", &mut kept, (HELD_AT, HELD_AT));
        fs::remove_file(&file).expect("the hold lifted");
        let late = HELD_AT + 3 * 3600;
        an_hour(
            dir.path(),
            WAITING,
            "",
            &mut kept,
            (HELD_AT + 60, HELD_AT + 60),
        );
        assert_eq!(
            an_hour(
                dir.path(),
                SWITCHED,
                &switch_to(late, "9f00aa11"),
                &mut kept,
                (late + 300, late + 300)
            ),
            [owed("merge-to-on", 40.0, KEEPER), unjudged()],
            "a switch hours after a hold's lift was charged to the hold, or the hold forgotten"
        );
    }

    /// A slow hour reads the counts minutes after it began, so a sweep
    /// written meanwhile is dated ahead of the hour's start, not of the
    /// read.
    #[test]
    fn the_open_work_counts_are_dated_against_their_read_not_the_hours_start() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let counts = scratch.path().join("open-work-counts.json");
        // The hour began on 7 December 2026 at 01:00 UTC; the sweep wrote
        // at 01:05, and the hour read it at 01:10.
        let began = 1_796_605_200;
        fs::write(
            &counts,
            r#"{"at": "2026-12-07T01:05:00Z", "open_work_no_live_owner": {"count": 3}}"#,
        )
        .expect("the counts");
        let unread = |read_at: i64| {
            let mut measures = Vec::new();
            let kept = measures::uncarried::Source::File(counts.display().to_string());
            read_apart(
                &mut measures,
                scratch.path(),
                &kept,
                None,
                (began, read_at),
                |_| None,
                no_journal,
            );
            measures
                .iter()
                .find(|m| m.key == measures::uncarried::UNREAD)
                .map(|m| m.past().is_some())
        };
        assert_eq!(
            [unread(began + 600), unread(began)],
            [Some(false), Some(true)],
            "a sweep written while the hour ran read as dated ahead, or the path named \
             made no line saying whether its counts were read"
        );
    }

    /// Every machine's ticks lay their asks in this machine's messages,
    /// so the hour counts them whatever realms it is told of.
    #[test]
    fn the_idle_sessions_asked_are_counted_from_this_machines_messages() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let messages = scratch
            .path()
            .join("pi/agentic-harness.pi/mesh-workflow/messages");
        fs::create_dir_all(&messages).expect("its messages");
        // The hour began on 7 December 2026 at 01:10 UTC, and counts the
        // asks of 00:00 to 01:00: one at 00:30 is one of them.
        let began = 1_796_605_800;
        let asked_at = (began - 2400) * 1000;
        let id = format!("{asked_at}-CADENCE-7-0000beef");
        let ask = serde_json::json!({
            "v": 1, "id": id, "at": "2026-12-07T00:30:00Z", "from": "CADENCE", "pid": 7,
            "to": ["@WORKR1"], "intent": "question",
            "text": "WORKR1: this session has sat idle 0 h 20 min with a next step of its own",
        });
        fs::write(messages.join(format!("{id}.json")), ask.to_string()).expect("an ask");
        let mut measures = Vec::new();
        let untold = measures::uncarried::Source::Untold;
        let at = (began, began + 5);
        read_apart(
            &mut measures,
            scratch.path(),
            &untold,
            None,
            at,
            |_| None,
            no_journal,
        );
        let counted: Vec<&Measure> = measures
            .iter()
            .filter(|m| m.key == measures::idle_asked::KEY)
            .collect();
        assert!(
            counted.len() == 1
                && counted[0].target.is_none()
                && counted[0]
                    .says
                    .contains(": 1; 0 took a step, 0 parked, 1 gone"),
            "the hour made no line of the idle sessions asked, or one that doesn't count \
             the ask this machine's messages hold: {counted:?}"
        );
    }

    /// A journalctl for an hour with no look opened, which asks none.
    pub(crate) fn no_journal(_: &[&str]) -> crate::axes::landings::reach::Ended {
        panic!("a journal was asked of with no look opened")
    }

    /// The hour hands the landings' read its own runner of journalctl,
    /// and reads the open-work counts before it: with a look he opened
    /// after an update built the newest quiet landing, that landing is
    /// seen and no run is left, and a sweep written while the journals
    /// were read, which can take minutes, isn't read as dated ahead.
    #[test]
    fn the_hour_asks_the_journals_of_a_landing_seen_after_it_reads_the_counts() {
        use crate::axes::landings::mirror::tests::git;
        use measures::to_see::{self, known::tests::mirror, tests::mesh, tests::put};
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let core = mirror(&scratch.path().join("cadence"));
        let newest = git(&core, &["rev-parse", "main"]);
        let root = scratch.path().join("pi/agentic-harness.pi");
        let at = crate::now_ms();
        let now = at / 1000;
        for (ago, change) in [(120_000, "core.nix#1"), (60_000, "core.nix#2")] {
            let landed = mesh("WRITER1", change, Some("none"), false);
            put(&root, "", at - ago, "WRITER1", &landed);
        }
        let stamp = |at: i64| jiff::Timestamp::from_second(at).expect("a time");
        fs::create_dir_all(root.join("looks")).expect("a folder of looks");
        let look = format!(
            r#"{{"id":"a","address":"WRITER1","state":"opened","openedAt":"{}"}}"#,
            stamp(now)
        );
        fs::write(root.join("looks/a.json"), look).expect("a look");
        let counts = scratch.path().join("open-work-counts.json");
        let sweep = |at: i64| {
            let said = format!(
                r#"{{"at": "{}", "open_work_no_live_owner": {{"count": 3}}}}"#,
                stamp(at)
            );
            fs::write(&counts, said).expect("the counts");
        };
        sweep(now - 60);
        let asked = std::cell::Cell::new(0);
        let journalctl = |args: &[&str]| {
            asked.set(asked.get() + 1);
            // A sweep an hour on, as one written while the journals read.
            sweep(now + 3600);
            if args.contains(&"update-to-main.service") {
                let said = format!(r#"{{"step":"done","followed":{{"core":"{newest}"}}}}"#);
                Ok((Some(0), format!("{}.0 host update[1]: {said}\n", now - 1)))
            } else {
                Ok((Some(1), "-- No entries --\n".to_owned()))
            }
        };
        let kept = measures::uncarried::Source::File(counts.display().to_string());
        let mut measures = Vec::new();
        read_apart(
            &mut measures,
            scratch.path(),
            &kept,
            None,
            (now, now),
            |_| None,
            journalctl,
        );
        let found = |key: &str| measures.iter().find(|m| m.key == key);
        assert_eq!(asked.get(), 2, "the hour didn't ask each journal once");
        assert_eq!(
            found(to_see::KEY).map(|m| m.now),
            Some(0.0),
            "a landing on his machine, with a look opened after, still counted: the \
             hour's journals didn't reach the landings' read"
        );
        assert_eq!(
            found(measures::uncarried::UNREAD).map(|m| m.past().is_some()),
            Some(false),
            "the counts were read after the journals, so a sweep written while they \
             were read was dated ahead"
        );
    }

    /// The hour hands the landings' count what its own machine knows of
    /// them, from core's mirror in cadence's folder under the state
    /// folder: two quiet landings whose merges moved one file are one
    /// piece there, and two with no mirror to read.
    #[test]
    fn the_hour_tells_the_landings_pieces_by_cores_mirror_in_cadences_folder() {
        use measures::to_see::{self, known::tests::mirror, tests::mesh, tests::put};
        let in_a_row = |mirrored: bool| {
            let scratch = tempfile::tempdir().expect("a scratch folder");
            if mirrored {
                mirror(&scratch.path().join("cadence"));
            }
            let root = scratch.path().join("pi/agentic-harness.pi");
            let at = crate::now_ms();
            for (ago, change) in [(120_000, "core.nix#1"), (60_000, "core.nix#2")] {
                put(
                    &root,
                    "",
                    at - ago,
                    "WRITER1",
                    &mesh("WRITER1", change, Some("none"), false),
                );
            }
            let untold = measures::uncarried::Source::Untold;
            let mut measures = Vec::new();
            let now = at / 1000;
            read_apart(
                &mut measures,
                scratch.path(),
                &untold,
                None,
                (now, now),
                |_| None,
                no_journal,
            );
            measures
                .iter()
                .find(|m| m.key == to_see::KEY)
                .map(|m| m.now)
        };
        assert_eq!(
            [in_a_row(true), in_a_row(false)],
            [Some(1.0), Some(2.0)],
            "the hour didn't read core's merges for the landings' pieces from its own \
             folder, or told a piece with no mirror to read"
        );
    }

    /// Whether the hour sends reaches the counts' read: an hour that
    /// sends, handed nothing of their file, makes the one line that keeps
    /// an ask of a stopped sweep open, and a look handed nothing makes
    /// none. With the two the wrong way round, the timer's hour typed by
    /// hand closed the ask, and no test read what the hour was told.
    #[test]
    fn an_hour_handed_nothing_of_the_counts_makes_their_line_only_where_it_sends() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let untold = measures::uncarried::Source::Untold;
        let made = |sends: bool| {
            let mut measures = Vec::new();
            let to = sends.then_some("O");
            let none = |_: &str| None;
            read_apart(
                &mut measures,
                scratch.path(),
                &untold,
                to,
                (1, 1),
                none,
                no_journal,
            );
            let unread = |m: &&Measure| m.key == measures::uncarried::UNREAD;
            measures.iter().find(unread).map(|m| m.target)
        };
        assert_eq!(
            [made(true), made(false)],
            [Some(None), None],
            "an hour that sends, handed nothing, made no unjudged line of the counts, or \
             a look handed nothing made one"
        );
    }
}
