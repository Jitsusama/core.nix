//! Steers: what the person says to a session from outside its window, as
//! the launcher's Talk, Pause, Resume and Stop do, carried to the machine
//! the session runs on and put in its steer inbox there, in the harness's
//! own shape (agentic-harness.pi's `lib/mesh/steer.ts`).
//!
//! Each address has a folder in the inboxes, `<inboxes>/<ADDRESS>/`. A
//! steer goes in under a temporary name, then is renamed to end in
//! `.json`, its name starting with the time so the session takes them in
//! the order they were said. A steer with an `id` opens a talk, whose
//! events the session appends one whole line at a time to
//! `<inboxes>/<ADDRESS>/replies/<id>.jsonl`, and which the launcher reads
//! on its own machine: those lines are carried back, whole lines only, in
//! their order, each end knowing how far it has by the file's length.

mod answering;

use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

use crate::carry::ordered;
use crate::hold;
use crate::record::{Session, State};

/// The fields of a steer the harness reads, which are all that is written:
/// `now` sends words into the turn under way, rather than after it, and
/// `by` and `why` say who ordered an orchestrator's carry and for what,
/// `by` alone the program that wrote a steer from the machine
/// ([`MACHINE`]), and `takes` what the machine an ordered carry goes to
/// says the program laying its work down there takes, as the node that
/// tells it read it.
const FIELDS: [&str; 14] = [
    "text", "act", "to", "at", "from", "id", "want", "look", "value", "other", "now", "by", "why",
    TAKES,
];

/// The field of an ordered carry saying what the machine it goes to
/// takes: the line that machine declares
/// ([`crate::declared::Declared::carry_takes`]), or [`TAKES_UNSAID`].
pub const TAKES: &str = "takes";

/// What an ordered carry's [`TAKES`] says where the machine it goes to
/// declares no such line, or isn't known.
pub const TAKES_UNSAID: &str = "unsaid";

/// What the person may do besides talk, as the harness's `STEER_ACTS`
/// says: close ends a session for good, where stop only interrupts it,
/// and carry ends it here once its work is carried for the machine `to`
/// names; fill puts its words in the session's prompt for the person to
/// send, and move takes it into a host or back out of one, as `to` says;
/// answer answers an open ask, by the `want` it raised, with a choice's
/// `value` or the person's words as `other`, or a look on the person's
/// list, by its `look` id, with a choice's `value` only; park puts a
/// session to sleep until something wakes it, saying when it was asked
/// as `at` and nothing else. An ordered carry is an orchestrator's, never
/// the person's (`carry::ordered`).
const ACTS: [&str; 10] = [
    "pause",
    "resume",
    "fill",
    "stop",
    "close",
    "carry",
    "move",
    "answer",
    PARK,
    ordered::ACT,
];

/// Every act a node takes in a steer: those it delivers, the wake it
/// keeps to itself, and the carry a session asks of itself, so what says
/// them, such as `mycelium steer`'s help, can be held to them.
pub fn acts() -> impl Iterator<Item = &'static str> {
    ACTS.into_iter().chain([WAKE, ordered::ITSELF])
}

/// The act that parks a session, as the harness's parking steer reads it:
/// `{"act": "park", "at": <when>, "from": <who>}`, and nothing more.
const PARK: &str = "park";

/// The `from` of a steer a program of the machine's wrote, as the
/// harness reads it: in these letters and no others. Only such a steer
/// says `by` outside an ordered carry, naming that program
/// ([`is_program`]).
const MACHINE: &str = "machine";

/// The fields only an answer carries.
const ANSWERING: [&str; 4] = ["want", "look", "value", "other"];

/// Where a move goes, as the harness's `MOVE_TARGETS` says: a host of
/// its realm, by kind, or plain pi.
const MOVES: [&str; 3] = ["attended", "background", "pi"];

/// The act that only wakes a parked session, as the launcher's Wake
/// does: nothing goes in its inbox, since the harness has no such act,
/// and its holder's wake file is written on the machine it is parked on.
const WAKE: &str = "wake";

/// The stages that end a talk; after one, nothing more is followed.
const ENDED: [&str; 2] = ["replied", "failed"];

/// The most bytes of a talk one read of it hands back, so that what a
/// link carries of one talk in one line has a most. Said as JSON these
/// four mebibytes are at the most six times as many, since a talk need
/// only be UTF-8 and a control byte is said in six, and the line holds
/// the talk's address, its id and where the lines start besides. It is
/// the most of each talk at a look and not of a look: a link holds as
/// much for every talk it follows that grew. A link's line must cross
/// within the three minutes a write may take, so a link slower than
/// some 23 KiB a second, or 140 KiB where every byte is escaped, ends
/// on a line of the most and tries again.
pub const READ_MOST: usize = 4 * 1024 * 1024;

/// How long a talk not yet ended is still followed after it was last
/// written, so one whose session never answered isn't followed forever.
pub const FOLLOWED_FOR: Duration = Duration::from_secs(24 * 60 * 60);

/// A steer, as it is written: one session's address, and what was said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Steer {
    /// The address of the session it is for, in capitals.
    pub address: String,
    /// What is written, only the fields the harness reads.
    pub body: Map<String, Value>,
    /// Whether the node it was first asked of saw who asked, and found
    /// them the person's own, as a steer claiming the person must have
    /// been to cross a link.
    pub checked: bool,
}

impl Steer {
    /// A steer for `address` saying `said`, or why it isn't one: an
    /// address is letters and digits, and a steer has words, an act, or
    /// both, and an id fit to name a file.
    pub fn new(address: &str, said: &Value) -> Result<Self, String> {
        let address = address.to_ascii_uppercase();
        if address.is_empty() || !address.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return Err(format!("{address:?} is not an address"));
        }
        let Some(said) = said.as_object() else {
            return Err("a steer is an object of text, act, at, from and id".to_owned());
        };
        let mut body: Map<String, Value> = FIELDS
            .iter()
            .filter_map(|field| Some(((*field).to_owned(), said.get(*field)?.clone())))
            .collect();
        // The node lays it on an ordered carry over whatever its asker
        // said, so there a word of another shape is passed over, as one
        // of no field is, and refuses nothing.
        let an_order = body.get("act").and_then(Value::as_str) == Some(ordered::ACT);
        if an_order && body.get(TAKES).is_some_and(|takes| !takes.is_string()) {
            body.remove(TAKES);
        }
        let text = body.get("text").and_then(Value::as_str).unwrap_or("");
        let act = body.get("act").and_then(Value::as_str);
        if act.is_some_and(|act| act != WAKE && !ACTS.contains(&act)) {
            return Err(format!("an act is one of {}, or {WAKE}", ACTS.join(", ")));
        }
        if act == Some(WAKE) && (!text.trim().is_empty() || body.contains_key("id")) {
            return Err("a wake says nothing; it only wakes a parked session".to_owned());
        }
        if text.trim().is_empty() && act.is_none() {
            return Err("a steer says something or does something".to_owned());
        }
        if act == Some("fill") && text.trim().is_empty() {
            return Err("a fill has words to put in the prompt".to_owned());
        }
        if act == Some(PARK) {
            let at = body.get("at").and_then(Value::as_str).unwrap_or("");
            if at.trim().is_empty() {
                return Err("a park says when it was asked, as `at`".to_owned());
            }
            if let Some(other) = body
                .keys()
                .find(|field| !["act", "at", "from"].contains(&field.as_str()))
            {
                return Err(format!("a park carries only act, at and from, not {other}"));
            }
        }
        // Only words go into a turn under way, so only a talk says now,
        // and only as true, since words wait for the turn without it.
        if let Some(now) = body.get("now")
            && (now != &Value::Bool(true) || act.is_some())
        {
            return Err("only words are said now, as `\"now\": true`".to_owned());
        }
        if act == Some("answer") {
            answers(&body)?;
        } else if ANSWERING.iter().any(|field| body.contains_key(*field)) {
            return Err("only an answer names an ask, a look or a choice".to_owned());
        }
        names_its_writer(&body, act)?;
        if body.contains_key(TAKES) && act != Some(ordered::ACT) {
            return Err(
                "only an ordered carry says what its machine takes, as one line of `takes`"
                    .to_owned(),
            );
        }
        // A carry names where to, as a machine names itself, a move one of
        // the places a session moves to, and nothing else names a place.
        let to = body.get("to").map(|to| to.as_str());
        match (act, to) {
            (Some("carry" | ordered::ACT), to) if !to.flatten().is_some_and(is_machine) => {
                return Err("a carry names the machine it goes to".to_owned());
            }
            (Some("move"), to) if !to.flatten().is_some_and(|to| MOVES.contains(&to)) => {
                return Err(format!("a move goes to one of {}", MOVES.join(", ")));
            }
            (Some("carry" | "move" | ordered::ACT), _) | (_, None) => {}
            (_, Some(_)) => {
                return Err("only a carry or a move names where it goes".to_owned());
            }
        }
        if let Some(id) = body.get("id")
            && !id.as_str().is_some_and(is_talk)
        {
            return Err(format!("{id} can't name a talk"));
        }
        Ok(Self {
            address,
            body,
            checked: false,
        })
    }

    /// Whether it only wakes a parked session, so nothing is delivered.
    #[must_use]
    pub fn only_wakes(&self) -> bool {
        self.body.get("act").and_then(Value::as_str) == Some(WAKE)
    }

    /// Whether it may go with a talk, which its session marks as taken up
    /// and answered: words, or an act a node delivers ([`ACTS`]) other
    /// than a park, which carries only its act, time and asker. A wake,
    /// which says nothing, is none of them.
    #[must_use]
    pub fn may_talk(&self) -> bool {
        match self.body.get("act").and_then(Value::as_str) {
            None => self
                .body
                .get("text")
                .and_then(Value::as_str)
                .is_some_and(|text| !text.trim().is_empty()),
            Some(act) => ACTS.contains(&act) && act != PARK,
        }
    }

    /// The talk it opens, if it opens one.
    #[must_use]
    pub fn talk(&self) -> Option<&str> {
        self.body.get("id").and_then(Value::as_str)
    }

    /// Writes it into `inboxes`, making its address's folder if it isn't
    /// there yet, and answers the name it was given.
    pub fn deliver(&self, inboxes: &Path) -> io::Result<String> {
        let folder = inboxes.join(&self.address);
        fs::create_dir_all(&folder)?;
        let name = format!("{}.json", named_now());
        let writing = folder.join(format!("{name}.tmp"));
        fs::write(&writing, Value::Object(self.body.clone()).to_string())?;
        fs::rename(&writing, folder.join(&name))?;
        Ok(name)
    }
}

/// How many steers wait unread in `address`'s inbox in `inboxes`, by the
/// name [`Steer::deliver`] gives it whatever case `address` is spelled
/// in: each JSON file there, but one still being written under a dotted
/// name or as `.tmp`. A missing inbox holds none.
///
/// # Errors
///
/// When the inbox, or an entry in it, can't be read, since then what
/// waits there can't be told; or when `address` isn't one a steer is
/// delivered to, as [`Steer::new`] holds it, so it names no inbox.
pub fn unread(inboxes: &Path, address: &str) -> io::Result<usize> {
    if address.is_empty() || !address.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{address:?} isn't an address a steer reaches"),
        ));
    }
    let entries = match fs::read_dir(inboxes.join(address.to_ascii_uppercase())) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error),
    };
    let mut paths = Vec::new();
    for entry in entries {
        paths.push(entry?.path());
    }
    Ok(paths
        .into_iter()
        .filter(|path| {
            path.is_file()
                && path.extension().is_some_and(|ext| ext == "json")
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| !name.starts_with('.'))
        })
        .count())
}

/// Why an answer isn't one, if it isn't: it names the want or the look it
/// answers, never both, and gives a choice's value or, to a want only, the
/// person's words, as the harness's `steerFrom` reads it.
/// Whether `said` claims to be from the person, as the harness reads a
/// steer's `from`: naming nobody, Joel, or the person, in any case.
#[must_use]
pub fn claims_the_person(said: &Value) -> bool {
    let from = said.get("from").and_then(Value::as_str).unwrap_or("");
    from.is_empty() || from.eq_ignore_ascii_case("joel") || from.eq_ignore_ascii_case("person")
}

fn answers(body: &Map<String, Value>) -> Result<(), String> {
    let named = |field: &str| {
        body.get(field)
            .and_then(Value::as_str)
            .is_some_and(|it| !it.trim().is_empty())
    };
    match (named("want"), named("look")) {
        (false, false) => return Err("an answer names the want or the look it answers".to_owned()),
        (true, true) => return Err("an answer answers a want or a look, not both".to_owned()),
        _ => {}
    }
    match (named("value"), named("other")) {
        (false, false) => Err("an answer gives a choice's value or the person's words".to_owned()),
        (true, true) => Err("an answer gives a choice or words, not both".to_owned()),
        (false, true) if named("look") => Err("a look takes a choice, never words".to_owned()),
        _ => Ok(()),
    }
}

/// The file whose appearing wakes `session`, where it is parked this
/// `boot`: a steer left in a parked session's inbox is read only as it
/// wakes, and nothing else may wake it soon. Its holder's own wake file
/// where this node knows its holder in `held`, else the one its presence
/// names, taken only as a holder's wake file beside `held` whose holder
/// still runs, since a presence's path is written into and a wake no
/// holder reads would be found long after. A park of an earlier boot has no
/// holder left to wake it; where the machine names no boot, any park is
/// taken as this one's.
#[must_use]
pub fn wake_for(session: &Session, boot: Option<&str>, held: &Path) -> Option<PathBuf> {
    wake_among(session, boot, held, |folder, id| {
        its_holder_among(id, &hold::held(folder))
    })
}

/// The wake file [`wake_for`] finds for `session`, its holders' records
/// read through `holder`, which answers [`its_holder_among`] for a
/// holders' folder and an id, so a judgement of many sessions reads each
/// folder once, from one look.
#[must_use]
pub fn wake_among(
    session: &Session,
    boot: Option<&str>,
    held: &Path,
    holder: impl FnOnce(&Path, &str) -> Option<bool>,
) -> Option<PathBuf> {
    let presence = &session.presence;
    let parked = session.state == State::Ended
        && presence.get("state").and_then(Value::as_str) == Some("parked");
    let began = presence.pointer("/owner/bootId").and_then(Value::as_str);
    let this_boot = match (boot, began) {
        (Some(boot), Some(began)) => boot == began,
        _ => true,
    };
    if !parked || !this_boot {
        return None;
    }
    if let Some(id) = &session.held {
        return Some(hold::wake(held, id));
    }
    let named = PathBuf::from(presence.get("wake")?.as_str()?);
    let (folder, id) = holder_of(&named, held)?;
    holder(folder, id).is_some().then_some(named)
}

/// Where `wake` is a holder's wake file beside `held` whose holder still
/// runs, whether its own record says its program is parked, so that a
/// file written there starts the program again at once, both read from
/// one look at its holders' records; none where it isn't.
#[must_use]
pub fn its_holder(wake: &Path, held: &Path) -> Option<bool> {
    let (folder, id) = holder_of(wake, held)?;
    its_holder_among(id, &hold::held(folder))
}

/// Where `wake` is a holder's wake file beside `held`, the holders'
/// folder it sits in and the id of the holder that reads it; none where
/// it is no holder's.
#[must_use]
pub fn holder_of<'a>(wake: &'a Path, held: &Path) -> Option<(&'a Path, &'a str)> {
    let folder = wake.parent()?;
    let a_holders = wake.extension().is_some_and(|it| it == "wake")
        && folder.extension().is_some_and(|it| it == "held")
        && folder.parent() == held.parent();
    if !a_holders {
        return None;
    }
    Some((folder, wake.file_stem()?.to_str()?))
}

/// Among `holders`, read once from their folder, whether the one named
/// `id` still runs, and if so whether its own record says its program is
/// parked; none where no record names it.
#[must_use]
pub fn its_holder_among(id: &str, holders: &[hold::Held]) -> Option<bool> {
    let mut its = holders.iter().filter(|one| one.id == id).peekable();
    its.peek()?;
    Some(its.any(|one| one.parked))
}

/// Wakes the session whose wake file is `file`, for the steer left for
/// `address`: its holder reads the file once it appears and removes it.
///
/// # Errors
///
/// When the file can't be written.
pub fn wake(file: &Path, address: &str) -> io::Result<()> {
    let said = serde_json::json!({ "steered": address, "at": named_now() });
    fs::write(file, format!("{said}\n"))
}

/// Why what `body` says of who wrote it and why isn't a steer's, if it
/// isn't, for one whose act is `act`. An ordered carry says why, and
/// who ordered it as its node lays it. No other steer says why, and one
/// says `by` only where its `from` is [`MACHINE`] and `by` can name a
/// program ([`is_program`]), as the harness keeps it of such a steer
/// and of no other.
fn names_its_writer(body: &Map<String, Value>, act: Option<&str>) -> Result<(), String> {
    if act == Some(ordered::ACT) {
        let why = body.get("why").and_then(Value::as_str).unwrap_or("");
        if why.trim().is_empty() {
            return Err("an ordered carry says why, as `why`".to_owned());
        }
        return Ok(());
    }
    let from_the_machine = body.get("from").and_then(Value::as_str) == Some(MACHINE);
    if body.contains_key("why") || (body.contains_key("by") && !from_the_machine) {
        return Err("only an ordered carry says who ordered it and why".to_owned());
    }
    if let Some(by) = body.get("by")
        && !by.as_str().is_some_and(is_program)
    {
        return Err(
            "a steer from the machine names the program that wrote it, as `by`: a \
             lower-case letter, then at most 39 lower-case letters, digits or dashes"
                .to_owned(),
        );
    }
    Ok(())
}

/// Whether `name` can be a program's, as the harness holds the `by` of
/// a steer from the machine: a lower-case letter, then at most 39
/// lower-case letters, digits or dashes.
fn is_program(name: &str) -> bool {
    let mut bytes = name.bytes();
    name.len() <= 40
        && bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Whether `name` can be a machine's, as a hostname is: letters, digits,
/// dots and dashes, never starting with a dash.
fn is_machine(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-')
}

/// Whether `id` can name a talk's file, as the harness's `isTalkId` holds.
fn is_talk(id: &str) -> bool {
    let mut bytes = id.bytes();
    let fits = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-';
    id.len() <= 64 && bytes.next().is_some_and(fits) && bytes.all(|byte| fits(byte) || byte == b'.')
}

/// A name that sorts after every one made before it here: the time in
/// milliseconds, then what tells apart two made in the same one.
fn named_now() -> String {
    static MADE: AtomicU64 = AtomicU64::new(0);
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let made = MADE.fetch_add(1, Ordering::Relaxed);
    format!("{}-{:x}{made:04x}", since.as_millis(), std::process::id())
}

/// The file a talk's events go in, if `address` and `talk` can name one:
/// what another machine says of a talk becomes a path here, so neither may
/// reach outside the inboxes.
#[must_use]
pub fn replies(inboxes: &Path, address: &str, talk: &str) -> Option<PathBuf> {
    let addressed = !address.is_empty()
        && address
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit());
    (addressed && is_talk(talk)).then(|| {
        inboxes
            .join(address)
            .join("replies")
            .join(format!("{talk}.jsonl"))
    })
}

/// Makes a talk's file if it isn't there, empty, so whoever watches it
/// finds it from the start.
pub fn open_talk(inboxes: &Path, address: &str, talk: &str) -> io::Result<()> {
    let path = replies(inboxes, address, talk).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{address} {talk} can't name a talk"),
        )
    })?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    OpenOptions::new().create(true).append(true).open(path)?;
    Ok(())
}

/// What a talk's file holds from byte `from` on, to the end of its last
/// whole line, and where the next read would start: [`READ_MOST`] bytes
/// at the most, the rest left for the next read, as a line still being
/// written is. A line longer than that most is handed back in parts, each
/// ending with a character, since one left until it is whole would keep
/// back all that follows it. So what is handed back begins within a line
/// where the read before ended within one, and ends without a newline
/// where it is such a part. A file not there yet holds none.
///
/// # Errors
///
/// When the file can't be read, or what would be handed back isn't
/// UTF-8.
pub fn lines_from(path: &Path, from: u64) -> io::Result<(String, u64)> {
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok((String::new(), from)),
        Err(error) => return Err(error),
    };
    file.seek(SeekFrom::Start(from))?;
    let mut read = Vec::new();
    file.take(u64::try_from(READ_MOST).map_err(io::Error::other)?)
        .read_to_end(&mut read)?;
    let kept = match read.iter().rposition(|byte| *byte == b'\n') {
        Some(last) => last + 1,
        None if read.len() < READ_MOST => 0,
        None => match std::str::from_utf8(&read) {
            // Only its last character is cut short, by where the read ended.
            Err(cut) if cut.error_len().is_none() => cut.valid_up_to(),
            _ => read.len(),
        },
    };
    read.truncate(kept);
    let read = String::from_utf8(read)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "the talk isn't UTF-8"))?;
    let next = from + u64::try_from(kept).map_err(io::Error::other)?;
    Ok((read, next))
}

/// Appends `lines`, which the other machine's file holds from byte `from`
/// on, to the talk's file here, but only what this one lacks: lines it
/// already has are not written twice, and lines that would leave a gap are
/// not written at all, to come again from where this file ends.
pub fn append(path: &Path, from: u64, lines: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    let has = file.metadata()?.len();
    let given = u64::try_from(lines.len()).map_err(io::Error::other)?;
    if has < from || has >= from + given {
        return Ok(());
    }
    let skip = usize::try_from(has - from).map_err(io::Error::other)?;
    if !lines.is_char_boundary(skip) {
        return Ok(());
    }
    file.write_all(&lines.as_bytes()[skip..])
}

/// Whether `lines` hold a stage that ends the talk: a line that is one
/// event and nothing more, the last stage it names an end. An event is
/// read as [`Ending`] reads one, here and wherever a talk's end is
/// looked for, so one line has one answer.
#[must_use]
pub fn ends(lines: &str) -> bool {
    lines
        .lines()
        .any(|line| serde_json::from_str(line).is_ok_and(|Ending(ends)| ends))
}

/// Whether `lines`, read from byte `from` of the talk's file at `path`,
/// hold a stage that ends the talk. Their first may be the end of a line
/// that began before `from`, as one longer than a read hands back is; it
/// is judged as a line read whole is, read again from where it began.
///
/// # Errors
///
/// When the line that began before `from` can't be read again.
pub fn ended_by(path: &Path, from: u64, lines: &str) -> io::Result<bool> {
    if ends(lines) {
        return Ok(true);
    }
    let Some(first) = lines.find('\n') else {
        return Ok(false);
    };
    let ended = from + u64::try_from(first).map_err(io::Error::other)?;
    let mut file = fs::File::open(path)?;
    let Some(began) = began_before(&mut file, from)? else {
        return Ok(false);
    };
    file.seek(SeekFrom::Start(began))?;
    // Read as it goes by and no further than the line's end, so a long
    // line is never held whole, nor one event read out of two lines.
    let line = io::BufReader::new(file.take(ended.saturating_sub(began)));
    let mut events = serde_json::Deserializer::from_reader(line).into_iter::<Ending>();
    let ends = matches!(events.next(), Some(Ok(Ending(true))));
    // One event and nothing after it, as [`ends`] takes a line.
    Ok(ends && events.next().is_none())
}

/// Where the line that byte `from` of `file` falls in began, if before
/// `from`; none where a line begins at `from`.
fn began_before(file: &mut fs::File, from: u64) -> io::Result<Option<u64>> {
    /// How much is read at once, looking back for where the line began.
    const BLOCK: u64 = 64 * 1024;
    let mut block = Vec::new();
    let mut end = from;
    // One byte first: all but a line handed back in parts begins where
    // the read before it ended.
    let mut size = 1;
    while end > 0 {
        let start = end.saturating_sub(size);
        file.seek(SeekFrom::Start(start))?;
        block.resize(usize::try_from(end - start).map_err(io::Error::other)?, 0);
        file.read_exact(&mut block)?;
        if let Some(last) = block.iter().rposition(|byte| *byte == b'\n') {
            let began = start + u64::try_from(last + 1).map_err(io::Error::other)?;
            return Ok((began != from).then_some(began));
        }
        end = start;
        size = BLOCK;
    }
    Ok((from != 0).then_some(0))
}

/// Whether a line of the talk's file at `path` names a stage that ends
/// the talk, as [`ends`] takes a line: an event alone on it, the last
/// stage it names an end. Each line is read as it goes by, as
/// [`Ending`] reads an event, so the file is never held whole, nor a
/// line of it but for a key or a stage as long as one. A line that is
/// no event ends nothing and hides no line after it. A file that can't
/// be read holds no end, so its talk stays asked for.
fn ended_in(path: &Path) -> bool {
    ended_within(path, u64::MAX).unwrap_or(false)
}

/// Whether a line within the first `bytes` of the talk's file at
/// `path` names a stage that ends the talk, read as [`ended_in`]
/// reads a whole file, or why they couldn't be read. A line those
/// bytes end within is judged by what of it they hold: an event
/// whole where they end counts as one alone on its line, and what
/// else is no event yet, the line being judged again as it is
/// carried ([`ended_by`]).
///
/// # Errors
///
/// The file can't be opened, or a read of it fails.
pub fn ended_within(path: &Path, bytes: u64) -> io::Result<bool> {
    let mut file = io::BufReader::new(fs::File::open(path)?.take(bytes));
    while !file.fill_buf()?.is_empty() {
        let mut line = Line {
            of: &mut file,
            over: false,
        };
        // Read a byte at a time out of what `file` holds, so nothing
        // is held a second time.
        let mut events = serde_json::Deserializer::from_reader(&mut line).into_iter::<Ending>();
        let ends = matches!(events.next(), Some(Ok(Ending(true)))) && events.next().is_none();
        // What of the line the event left unread is passed over.
        if !line.over {
            io::copy(&mut line, &mut io::sink())?;
        }
        if ends {
            return Ok(true);
        }
    }
    Ok(false)
}

/// One line of what `of` reads, its ending apart: a read past the
/// line's ending, or past the end of what is read, finds nothing more.
struct Line<'a, R> {
    /// What the line is read from, left after the line's ending.
    of: &'a mut R,
    /// Whether the line has been read to its ending.
    over: bool,
}

impl<R: BufRead> Read for Line<'_, R> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        if self.over {
            return Ok(0);
        }
        let held = self.of.fill_buf()?;
        let most = held.len().min(into.len());
        let ending = held[..most].iter().position(|byte| *byte == b'\n');
        let read = ending.unwrap_or(most);
        into[..read].copy_from_slice(&held[..read]);
        self.over = ending.is_some() || held.is_empty();
        self.of.consume(read + usize::from(ending.is_some()));
        Ok(read)
    }
}

/// Whether one of a talk's events names a stage that ends the talk, read
/// as it goes by: its other fields are passed over unkept, and of its
/// keys and its stage only the one being read is held. What is passed
/// over is read for its shape alone, so a number no value keeps, half
/// a pair of escapes and nesting of any depth are passed like any
/// other.
struct Ending(bool);

impl<'de> serde::Deserialize<'de> for Ending {
    fn deserialize<D: serde::Deserializer<'de>>(event: D) -> Result<Self, D::Error> {
        struct Fields;

        impl<'de> serde::de::Visitor<'de> for Fields {
            type Value = Ending;

            fn expecting(&self, said: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                said.write_str("an event of a talk")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut fields: A,
            ) -> Result<Ending, A::Error> {
                // The last stage an event names is its stage, as it is
                // of one read whole.
                let mut ends = false;
                while let Some(Word(stage)) = fields.next_key_seed(Among(&["stage"]))? {
                    if stage {
                        ends = fields.next_value_seed(Among(&ENDED))?.0;
                    } else {
                        fields.next_value::<serde::de::IgnoredAny>()?;
                    }
                }
                Ok(Ending(ends))
            }
        }

        event.deserialize_map(Fields)
    }
}

/// Whether a value read was one of the words asked after.
struct Word(bool);

/// Reads a value as whether it is one of these words, keeping none of
/// it: a value that is no word is passed over and is none of them.
struct Among(&'static [&'static str]);

impl<'de> serde::de::DeserializeSeed<'de> for Among {
    type Value = Word;

    fn deserialize<D: serde::Deserializer<'de>>(self, value: D) -> Result<Word, D::Error> {
        value.deserialize_any(self)
    }
}

impl<'de> serde::de::Visitor<'de> for Among {
    type Value = Word;

    fn expecting(&self, said: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        said.write_str("any value")
    }

    fn visit_str<E: serde::de::Error>(self, word: &str) -> Result<Word, E> {
        Ok(Word(self.0.contains(&word)))
    }

    fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<Word, E> {
        Ok(Word(false))
    }

    fn visit_i64<E: serde::de::Error>(self, _: i64) -> Result<Word, E> {
        Ok(Word(false))
    }

    fn visit_u64<E: serde::de::Error>(self, _: u64) -> Result<Word, E> {
        Ok(Word(false))
    }

    fn visit_f64<E: serde::de::Error>(self, _: f64) -> Result<Word, E> {
        Ok(Word(false))
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Word, E> {
        Ok(Word(false))
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut items: A) -> Result<Word, A::Error> {
        while items.next_element::<serde::de::IgnoredAny>()?.is_some() {}
        Ok(Word(false))
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut fields: A) -> Result<Word, A::Error> {
        while fields
            .next_entry::<serde::de::IgnoredAny, serde::de::IgnoredAny>()?
            .is_some()
        {}
        Ok(Word(false))
    }
}

/// A talk being followed, and how much of it this end has.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Talk {
    /// The address whose inbox it is in.
    pub address: String,
    /// Its id.
    pub id: String,
    /// How many bytes of its file this end has.
    pub has: u64,
}

/// Every talk in `inboxes` not yet ended and written within
/// [`FOLLOWED_FOR`], with how much of it is here, for a link to ask the
/// other end to carry on with. A link asks this as it opens, so a talk
/// written longer ago isn't read at all, and one read is read as it
/// goes by ([`ended_in`]), whatever the size of its file.
#[must_use]
pub fn open_talks(inboxes: &Path) -> Vec<Talk> {
    let mut talks = Vec::new();
    let Ok(addresses) = fs::read_dir(inboxes) else {
        return talks;
    };
    for address in addresses.flatten() {
        let Ok(files) = fs::read_dir(address.path().join("replies")) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path();
            let (Some(address), Some(id)) = (
                address.file_name().to_str().map(str::to_owned),
                path.file_stem()
                    .and_then(|stem| stem.to_str())
                    .map(str::to_owned),
            ) else {
                continue;
            };
            if path
                .extension()
                .is_none_or(|extension| extension != "jsonl")
                || !is_talk(&id)
            {
                continue;
            }
            let Ok(meta) = file.metadata() else { continue };
            let fresh = meta
                .modified()
                .ok()
                .and_then(|at| at.elapsed().ok())
                .is_some_and(|age| age < FOLLOWED_FOR);
            // Only a talk still followed is read, and that by the line.
            if fresh && !ended_in(&path) {
                talks.push(Talk {
                    address,
                    id,
                    has: meta.len(),
                });
            }
        }
    }
    talks
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_steer_claims_the_person_as_the_harness_reads_it() {
        for said in [
            json!({"act": "pause"}),
            json!({"act": "pause", "from": ""}),
            json!({"text": "hi", "from": "Joel"}),
            json!({"text": "hi", "from": "person"}),
            json!({"text": "hi", "from": 7}),
        ] {
            assert!(claims_the_person(&said), "{said} speaks as the person");
        }
        for said in [
            json!({"text": "leaving at six", "from": "machine"}),
            json!({"text": "hi", "from": "P9R1KI"}),
        ] {
            assert!(!claims_the_person(&said), "{said} doesn't");
        }
    }

    fn inboxes() -> tempfile::TempDir {
        tempfile::tempdir().expect("a folder")
    }

    #[test]
    fn a_steer_is_written_whole_under_a_name_in_the_order_said() {
        let inboxes = inboxes();
        let first = Steer::new(
            "ab12cd",
            &json!({"text": "hello", "from": "joel", "extra": 1}),
        )
        .expect("a steer");
        let second = Steer::new("AB12CD", &json!({"act": "pause"})).expect("a steer");
        let now = Steer::new("AB12CD", &json!({"text": "stop that", "now": true}))
            .expect("words said now");
        assert_eq!(
            now.body.get("now"),
            Some(&json!(true)),
            "words said now keep it, for the harness to send into the turn"
        );
        let one = first.deliver(inboxes.path()).expect("delivered");
        let two = second.deliver(inboxes.path()).expect("delivered");
        assert!(one < two, "a later steer sorts after: {one} {two}");
        let folder = inboxes.path().join("AB12CD");
        let written: Value =
            serde_json::from_str(&fs::read_to_string(folder.join(&one)).expect("read"))
                .expect("JSON");
        assert_eq!(
            written,
            json!({"text": "hello", "from": "joel"}),
            "only the harness's fields are written"
        );
        let names: Vec<String> = fs::read_dir(&folder)
            .expect("listed")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            names
                .iter()
                .all(|name| Path::new(name).extension().is_some_and(|it| it == "json")),
            "no temporary name is left: {names:?}"
        );
    }

    #[test]
    fn only_steers_delivered_and_not_yet_read_count_as_unread() {
        let inboxes = tempfile::tempdir().expect("a temporary folder");
        let unread = |address: &str| unread(inboxes.path(), address).expect("read");
        assert_eq!(unread("AB12CD"), 0, "no inbox holds none");
        let steer = Steer::new("AB12CD", &json!({"act": "pause"})).expect("a steer");
        let read = steer.deliver(inboxes.path()).expect("delivered");
        steer.deliver(inboxes.path()).expect("delivered");
        let folder = inboxes.path().join("AB12CD");
        fs::write(folder.join(".writing.json"), "{}").expect("written");
        fs::write(folder.join("later.json.tmp"), "{}").expect("written");
        fs::create_dir(folder.join("talks.json")).expect("made");
        assert_eq!(unread("AB12CD"), 2, "two steers wait");
        assert_eq!(
            unread("ab12cd"),
            2,
            "its inbox is found however it's spelled"
        );
        fs::remove_file(folder.join(read)).expect("read and removed");
        assert_eq!(unread("AB12CD"), 1, "one is left once one is read");
        assert_eq!(unread("EF34GH"), 0, "another's inbox is its own");
    }

    #[test]
    fn an_inbox_that_cant_be_read_is_never_counted_empty() {
        let inboxes = tempfile::tempdir().expect("a temporary folder");
        fs::write(inboxes.path().join("AB12CD"), "not a folder").expect("written");
        assert!(
            unread(inboxes.path(), "AB12CD").is_err(),
            "a file where the inbox should be can't be read as one"
        );
    }

    #[test]
    fn what_isnt_a_steer_is_refused() {
        for (address, said) in [
            ("../X", json!({"text": "hi"})),
            ("", json!({"text": "hi"})),
            ("AB12", json!("hi")),
            ("AB12", json!({"text": " "})),
            ("AB12", json!({"act": "explode"})),
            ("AB12", json!({"text": "hi", "id": "../talk"})),
            ("AB12", json!({"act": "carry"})),
            ("AB12", json!({"act": "carry", "to": "../tern"})),
            ("AB12", json!({"act": "carry", "to": "-o"})),
            ("AB12", json!({"act": "close", "to": "tern"})),
            ("AB12", json!({"act": "wake", "text": "hi"})),
            ("AB12", json!({"act": "wake", "id": "talk-1"})),
            ("AB12", json!({"act": "fill"})),
            ("AB12", json!({"act": "fill", "text": " "})),
            ("AB12", json!({"text": "hi", "now": "yes"})),
            ("AB12", json!({"text": "hi", "now": false})),
            ("AB12", json!({"act": "pause", "now": true})),
            ("AB12", json!({"act": "move"})),
            ("AB12", json!({"act": "move", "to": "tern"})),
            ("AB12", json!({"act": "answer", "value": "yes"})),
            ("AB12", json!({"act": "answer", "want": "question@t"})),
            (
                "AB12",
                json!({"act": "answer", "want": " ", "value": "yes"}),
            ),
            (
                "AB12",
                json!({"act": "answer", "want": "question@t", "look": "l1", "value": "yes"}),
            ),
            (
                "AB12",
                json!({"act": "answer", "want": "question@t", "value": "yes", "other": "no"}),
            ),
            (
                "AB12",
                json!({"act": "answer", "look": "l1", "other": "my words"}),
            ),
            ("AB12", json!({"act": "pause", "value": "yes"})),
            ("AB12", json!({"text": "hi", "look": "l1"})),
        ] {
            assert!(
                Steer::new(address, &said).is_err(),
                "{address:?} {said} is refused"
            );
        }
        for act in ["pause", "resume", "stop", "close"] {
            assert!(
                Steer::new("AB12", &json!({"act": act})).is_ok(),
                "{act} is an act the harness reads"
            );
        }
        let waking = Steer::new("AB12", &json!({"act": "wake"})).expect("a wake alone");
        assert!(
            waking.only_wakes()
                && !Steer::new("AB12", &json!({"act": "pause"})).is_ok_and(|it| it.only_wakes()),
            "a wake only wakes, and only a wake"
        );
        let carrying = Steer::new("AB12", &json!({"act": "carry", "to": "tern"}))
            .expect("a carry naming its machine");
        assert_eq!(
            carrying.body.get("to"),
            Some(&json!("tern")),
            "a carry's machine is written for the harness"
        );
        // For You's deal fills a session's prompt with words for Joel to
        // send, and a session moves into a host or back out of one.
        let filling = Steer::new("AB12", &json!({"act": "fill", "text": "ready to deal"}))
            .expect("a fill with its words");
        assert_eq!(
            filling.body.get("text"),
            Some(&json!("ready to deal")),
            "a fill's words are written for the harness"
        );
        for to in ["attended", "background", "pi"] {
            let moving = Steer::new("AB12", &json!({"act": "move", "to": to}))
                .expect("a move naming where it goes");
            assert_eq!(
                moving.body.get("to"),
                Some(&json!(to)),
                "a move's {to} is written for the harness"
            );
        }
        // Needs You answers an open ask with a choice or his own words, and
        // the look list answers a look with a choice, each where it waits.
        for said in [
            json!({"act": "answer", "want": "question@2026-11-12T07:00:00.000Z", "value": "keep", "from": "joel", "at": "t"}),
            json!({"act": "answer", "want": "question@2026-11-12T07:00:00.000Z", "other": "roll it back"}),
            json!({"act": "answer", "look": "look-1", "value": "Keep it"}),
        ] {
            let answering = Steer::new("AB12", &said).expect("an answer");
            assert_eq!(
                Value::Object(answering.body.clone()),
                said,
                "every field an answer carries is written for the harness"
            );
        }
        let talking = Steer::new("AB12", &json!({"text": "hi", "id": "talk-1"})).expect("a steer");
        assert_eq!(talking.talk(), Some("talk-1"), "its talk");
    }

    #[test]
    fn a_park_says_when_it_was_asked_and_nothing_else() {
        for said in [
            json!({"act": "park"}),
            json!({"act": "park", "at": " "}),
            json!({"act": "park", "at": 7}),
            json!({"act": "park", "at": "t", "text": "sleep"}),
            json!({"act": "park", "at": "t", "id": "talk-1"}),
            json!({"act": "park", "at": "t", "now": true}),
        ] {
            assert!(Steer::new("AB12", &said).is_err(), "{said} is refused");
        }
        let parking = json!({"act": "park", "at": "2026-11-24T22:00:00.000Z", "from": "joel"});
        let parked = Steer::new("AB12", &parking).expect("a park saying when");
        assert_eq!(
            Value::Object(parked.body.clone()),
            parking,
            "a park goes to the harness as it was said"
        );
        assert!(
            !parked.only_wakes() && claims_the_person(&parking),
            "a park is delivered, and as the person's"
        );
    }

    #[test]
    fn an_ordered_carry_is_an_act_of_its_own_saying_where_and_why() {
        for said in [
            json!({"act": "ordered-carry", "why": "its camera"}),
            json!({"act": "ordered-carry", "to": "tern"}),
            json!({"act": "ordered-carry", "to": "tern", "why": " "}),
            json!({"act": "ordered-carry", "to": "../tern", "why": "its camera"}),
            json!({"act": "carry", "to": "tern", "why": "its camera"}),
            json!({"act": "carry", "to": "tern", "by": "WCJQSG"}),
            json!({"act": "pause", "by": "WCJQSG"}),
        ] {
            assert!(Steer::new("AB12", &said).is_err(), "{said} is refused");
        }
        // Nothing trusting the person's carry trusts an orchestrator's,
        // which says who ordered it and why.
        let ordered = json!({"act": "ordered-carry", "to": "tern", "why": "its camera",
                             "by": "WCJQSG", "from": "WCJQSG"});
        let ordering = Steer::new("AB12", &ordered).expect("an ordered carry");
        assert_eq!(
            Value::Object(ordering.body.clone()),
            ordered,
            "every field an ordered carry carries is written for the harness"
        );
    }

    // 11 December 2026: `by` was refused in every steer but an ordered
    // carry, so a steer from the machine could not carry the `by` the
    // harness keeps of one, and a program of the machine's could not
    // name itself in what it said.
    #[test]
    fn a_steer_from_the_machine_may_name_the_program_that_wrote_it() {
        for said in [
            json!({"text": "carry on", "from": "machine", "by": "launcher"}),
            json!({"act": "pause", "from": "machine", "by": "nix-offload-2"}),
            json!({"text": "carry on", "from": "machine", "by": "a".repeat(40)}),
            // A carry that claims no person, so no line is kept of it.
            json!({"act": "carry", "to": "tern", "from": "machine", "by": "launcher"}),
            // A wake is taken with it and writes nothing, as any wake.
            json!({"act": "wake", "from": "machine", "by": "launcher"}),
        ] {
            let steer = Steer::new("AB12", &said).expect("a machine's steer names its program");
            assert_eq!(
                Value::Object(steer.body.clone()),
                said,
                "the program it names is held with the rest"
            );
            assert!(!claims_the_person(&said), "{said} claims no person");
        }
        let refused = |said: Value| Steer::new("AB12", &said).err();
        // As before this word: a `by` beside any other `from`, and a
        // `why`, whatever the `by` beside it.
        let before = "only an ordered carry says who ordered it and why";
        for said in [
            json!({"text": "carry on", "by": "launcher"}),
            json!({"text": "carry on", "from": "joel", "by": "launcher"}),
            json!({"text": "carry on", "from": "person", "by": "launcher"}),
            json!({"text": "carry on", "from": "QUAY", "by": "launcher"}),
            json!({"text": "carry on", "from": "Machine", "by": "launcher"}),
            json!({"text": "carry on", "from": "machine", "by": "launcher", "why": "a reopen"}),
            json!({"text": "carry on", "from": "machine", "by": 7, "why": "a reopen"}),
        ] {
            assert_eq!(refused(said.clone()).as_deref(), Some(before), "{said}");
        }
        // A `by` beside `machine` that can be no program's name.
        let shape = "a steer from the machine names the program that wrote it, as `by`: a \
                     lower-case letter, then at most 39 lower-case letters, digits or dashes";
        for said in [
            json!({"text": "carry on", "from": "machine", "by": "Launcher"}),
            json!({"text": "carry on", "from": "machine", "by": "launchEr"}),
            json!({"text": "carry on", "from": "machine", "by": "the launcher"}),
            json!({"text": "carry on", "from": "machine", "by": "launch_er"}),
            json!({"text": "carry on", "from": "machine", "by": "launch.er"}),
            json!({"text": "carry on", "from": "machine", "by": "7up"}),
            json!({"text": "carry on", "from": "machine", "by": "-up"}),
            json!({"text": "carry on", "from": "machine", "by": ""}),
            json!({"text": "carry on", "from": "machine", "by": 7}),
            json!({"text": "carry on", "from": "machine", "by": "a".repeat(41)}),
        ] {
            assert_eq!(refused(said.clone()).as_deref(), Some(shape), "{said}");
        }
        // A park is refused whole, in its own words, as before.
        let parking = json!({"act": "park", "at": "2026-12-11T06:00:00Z", "from": "machine",
                             "by": "launcher"});
        assert_eq!(
            refused(parking).as_deref(),
            Some("a park carries only act, at and from, not by")
        );
        // An ordered carry's `by` is who ordered it, of any shape, as
        // before: the node lays it and `from` itself as it judges.
        let ordered = json!({"act": "ordered-carry", "to": "tern", "why": "its camera",
                             "from": "machine", "by": "Not A Program"});
        assert_eq!(refused(ordered), None);
    }

    #[test]
    fn only_an_ordered_carry_says_what_its_machine_takes_and_as_one_line() {
        let line = r#"{"takes":1,"roomTrees":true}"#;
        let ordered = json!({"act": "ordered-carry", "to": "tern", "why": "its camera",
                             "by": "QUAY", "from": "QUAY", "takes": line});
        let ordering = Steer::new("AB12", &ordered).expect("an ordered carry");
        assert_eq!(
            ordering.body.get("takes"),
            Some(&json!(line)),
            "what its machine takes is written for the harness"
        );
        for said in [
            json!({"act": "carry", "to": "tern", "takes": line}),
            json!({"act": "pause", "takes": line}),
            json!({"text": "a word", "takes": line}),
            json!({"act": "carry", "to": "tern", "takes": 1}),
        ] {
            assert!(Steer::new("AB12", &said).is_err(), "{said} is refused");
        }
        for odd in [json!(1), json!(null), json!({"takes": 1})] {
            let said = json!({"act": "ordered-carry", "to": "tern", "why": "its camera",
                              "takes": odd});
            let ordering = Steer::new("AB12", &said).expect("an ordered carry all the same");
            assert_eq!(
                ordering.body.get("takes"),
                None,
                "{odd} is no line, so it is passed over and the node's word stands alone"
            );
        }
    }

    #[test]
    fn only_whole_lines_are_read_and_none_is_appended_twice() {
        let inboxes = inboxes();
        let far = replies(inboxes.path(), "AB12", "talk-1").expect("a talk's file");
        assert_eq!(
            replies(inboxes.path(), "..", "talk-1"),
            None,
            "no address reaches outside the inboxes"
        );
        assert_eq!(
            replies(inboxes.path(), "AB12", "../x"),
            None,
            "nor does a talk"
        );
        let near = inboxes.path().join("near.jsonl");
        fs::create_dir_all(far.parent().expect("a folder")).expect("made");
        fs::write(&far, "{\"stage\":\"delivered\"}\n{\"stage\":\"rep").expect("written");
        let (lines, next) = lines_from(&far, 0).expect("read");
        assert_eq!(lines, "{\"stage\":\"delivered\"}\n", "the half line waits");
        append(&near, 0, &lines).expect("appended");
        append(&near, 0, &lines).expect("appended again");
        assert_eq!(
            fs::read_to_string(&near).expect("read"),
            lines,
            "lines already here aren't written twice"
        );
        assert!(!ends(&lines), "a talk delivered hasn't ended");

        let mut file = OpenOptions::new().append(true).open(&far).expect("opened");
        file.write_all(b"lying\"}\n{\"stage\":\"replied\"}\n")
            .expect("written");
        let (more, _) = lines_from(&far, next).expect("read");
        append(&near, next + 1, &more).expect("a gap is left alone");
        assert_eq!(fs::read_to_string(&near).expect("read"), lines, "no gap");
        append(&near, next, &more).expect("appended");
        assert_eq!(
            fs::read_to_string(&near).expect("read"),
            fs::read_to_string(&far).expect("read"),
            "the lines follow in order"
        );
        assert!(ends(&more), "a reply ends the talk");
    }

    /// The most bytes of a talk one read of it hands back.
    const MOST: usize = READ_MOST;

    // Our council on the most a line of a link may be, second round
    // (F68): a talk was read from where the other end's copy ends to
    // its own end, however much it had grown, and said in one line of
    // a link, which nothing bounded.
    #[test]
    fn a_read_of_a_talk_hands_back_no_more_than_a_look_carries() {
        let inboxes = inboxes();
        let far = inboxes.path().join("far.jsonl");
        let near = inboxes.path().join("near.jsonl");
        // Six thousand lines of a kibibyte and a little: under six
        // mebibytes.
        let line = format!(
            "{{\"stage\":\"delivered\",\"text\":\"{}\"}}\n",
            "a".repeat(1000)
        );
        let written = line.repeat(6000);
        fs::write(&far, &written).expect("written");
        let mut from = 0;
        let mut reads = 0;
        loop {
            let (lines, next) = lines_from(&far, from).expect("read");
            if lines.is_empty() {
                break;
            }
            assert!(
                lines.len() <= MOST,
                "one read hands back {} bytes, past the most a look carries",
                lines.len()
            );
            assert!(lines.ends_with('\n'), "and whole lines");
            append(&near, from, &lines).expect("appended");
            from = next;
            reads += 1;
        }
        assert_eq!(reads, 2, "the rest comes at the next read");
        // Matched rather than compared, which would print the talk.
        assert!(
            fs::read(&near).expect("read") == written.as_bytes(),
            "all of it crosses, in order"
        );
    }

    // The same finding: a line longer than a look carries can't wait
    // for its end, or nothing after it would ever cross.
    #[test]
    fn a_line_longer_than_a_look_carries_crosses_in_parts_that_end_with_a_character() {
        let inboxes = inboxes();
        let far = inboxes.path().join("far.jsonl");
        let near = inboxes.path().join("near.jsonl");
        // Ten mebibytes of characters two bytes each, begun at an odd
        // byte, so a part cut at the most's own byte would cut one.
        let written = format!(
            "{{\"stage\":\"replied\",\"text\":\"{}\"}}\n{{\"stage\":\"failed\"}}\n",
            "\u{e9}".repeat(5 * 1024 * 1024)
        );
        fs::write(&far, &written).expect("written");
        let mut from = 0;
        let mut reads = 0;
        loop {
            let (lines, next) = lines_from(&far, from).expect("read");
            if lines.is_empty() {
                break;
            }
            assert!(
                lines.len() <= MOST,
                "one read hands back {} bytes, past the most a look carries",
                lines.len()
            );
            append(&near, from, &lines).expect("appended");
            from = next;
            reads += 1;
        }
        assert_eq!(reads, 3, "the line crosses in parts, and what follows it");
        assert!(
            fs::read(&near).expect("read") == written.as_bytes(),
            "all of it crosses, in order, no character cut"
        );

        // What stays as it was rides here, since alone it would pass
        // without the most: a talk that isn't UTF-8 is read as none,
        // wherever in a read that falls. Among whole lines, at the start
        // of a line longer than a look carries, and where the first
        // part of such a line would end.
        let mut at_its_start = vec![0xff];
        at_its_start.resize(MOST + 1, b'a');
        let mut at_its_cut = vec![b'a'; MOST - 1];
        at_its_cut.extend_from_slice(b"\xffaaaa");
        for written in [b"{}\n\xff\n{}\n".to_vec(), at_its_start, at_its_cut] {
            fs::write(&far, written).expect("written");
            assert!(
                matches!(lines_from(&far, 0), Err(error) if error.kind() == io::ErrorKind::InvalidData),
                "a talk that isn't UTF-8 is read as none"
            );
        }
    }

    // The council on #721 (fix-afters D and E): what may go with a
    // talk was a second list beside the acts, and only an answer was
    // driven.
    #[test]
    fn only_an_act_a_node_delivers_other_than_a_park_goes_with_a_talk() {
        let acting = |act: &str| Steer {
            address: "AB12".to_owned(),
            body: json!({ "act": act })
                .as_object()
                .cloned()
                .unwrap_or_default(),
            checked: false,
        };
        // A park carries only its act, time and asker, a wake says
        // nothing, and a carry a session asks of itself is no steer.
        let silent = [PARK, WAKE, ordered::ITSELF];
        for act in acts() {
            let talks = !silent.contains(&act);
            assert_eq!(acting(act).may_talk(), talks, "whether {act} talks");
        }
        assert!(
            !acting("dance").may_talk(),
            "an act no node delivers goes with no talk"
        );
        let worded =
            |text: &str| Steer::new("AB12", &json!({ "text": text })).is_ok_and(|it| it.may_talk());
        assert!(worded("hello"), "words go with a talk");
    }

    #[test]
    fn open_talks_are_those_not_yet_answered() {
        let inboxes = inboxes();
        open_talk(inboxes.path(), "AB12", "talk-1").expect("opened");
        open_talk(inboxes.path(), "AB12", "talk-2").expect("opened");
        fs::write(
            replies(inboxes.path(), "AB12", "talk-2").expect("a talk's file"),
            "{\"stage\":\"failed\"}\n",
        )
        .expect("written");
        assert_eq!(
            open_talks(inboxes.path()),
            vec![Talk {
                address: "AB12".to_owned(),
                id: "talk-1".to_owned(),
                has: 0,
            }],
            "only the talk not answered is open"
        );
    }

    // A link asks, as it opens, which talks this end still follows,
    // and each talk's file was read whole to say whether it had ended:
    // every talk in every inbox, those a day unwritten too, and a file
    // with one byte that is no text was taken as not ended whatever
    // stage it held.
    #[test]
    fn a_talk_is_ended_by_the_stage_a_line_of_it_names_whatever_else_it_holds() {
        let inboxes = inboxes();
        let named = |written: &[u8]| -> bool {
            open_talk(inboxes.path(), "AB12", "talk-1").expect("opened");
            let path = replies(inboxes.path(), "AB12", "talk-1").expect("a talk's file");
            fs::write(path, written).expect("written");
            !open_talks(inboxes.path()).is_empty()
        };
        assert!(
            !named(b"\xff\n{\"stage\":\"replied\"}\n"),
            "a line that is no text hides no stage a later line names"
        );
        assert!(
            !named(b"{\"stage\":\"came\"}\n\n{\"stage\":\"failed\"}"),
            "nor does a last line with no ending, nor an empty one before it"
        );
        assert!(
            !named(b"{\"text\":{\"stage\":[1,\"replied\"]},\"stage\":\"replied\"}\n"),
            "nor what an event carries beside its stage"
        );
        for open in [
            &b"{\"stage\":\"came\"}\n{\"stage\":\"repl"[..],
            b"{\"stage\":\"replied\"} and more\n",
            b"{\"stage\":\"came\"\n,\"stage\":\"replied\"}\n",
            b"[{\"stage\":\"replied\"}]\n",
            b"{\"text\":{\"stage\":\"replied\"}}\n",
            b"{\"stage\":\"replied\",\"stage\":\"came\"}\n",
            b"{\"stage\":\"replied\",\"stage\":7}\n",
            b"{\"stage\":\"replied\",\"stage\":null}\n",
            b"{\"stage\":\"replied\"}{\"stage\":\"came\"}\n",
            b"\xff\n",
            b"",
        ] {
            assert!(
                named(open),
                "a talk no line of which names an end is open: {}",
                String::from_utf8_lossy(open)
            );
        }

        // A line longer than a read of the file hands over: what an
        // event leaves of its line is no line of its own, and a line
        // that is no event is passed whole.
        let long = |first: &str, to: usize, rest: &str| -> Vec<u8> {
            format!("{first}{}{rest}", " ".repeat(to - first.len())).into_bytes()
        };
        assert!(
            named(&long(
                "{\"stage\":\"came\"}",
                20_000,
                "{\"stage\":\"replied\"}\n"
            )),
            "an end after another event on one long line ends nothing"
        );
        assert!(
            !named(&long("no event", 20_000, "\n{\"stage\":\"replied\"}\n")),
            "a long line that is no event hides no stage the next names"
        );
        // Wherever a line's ending falls in what one read of the file
        // hands over, and wherever the end begins.
        for to in 8_150..8_230 {
            assert!(
                !named(&long(
                    "{\"stage\":\"came\"}",
                    to,
                    "\n{\"stage\":\"failed\"}"
                )),
                "an end is read wherever its line begins: after {to} bytes"
            );
            assert!(
                named(&long(
                    "{\"stage\":\"came\"}",
                    to,
                    "\n{\"stage\":\"came\"}\n"
                )),
                "and none is read where none is: after {to} bytes"
            );
        }

        // A talk that can't be read is still asked for.
        let path = replies(inboxes.path(), "AB12", "talk-1").expect("a talk's file");
        fs::remove_file(&path).expect("the file goes");
        fs::create_dir(&path).expect("a folder in its place");
        assert_eq!(
            open_talks(inboxes.path()).len(),
            1,
            "a talk whose file can't be read is open"
        );
        fs::remove_dir(&path).expect("the folder goes");

        // One not written for as long as a talk is followed isn't.
        fs::write(&path, "{\"stage\":\"came\"}\n").expect("written");
        assert!(!open_talks(inboxes.path()).is_empty(), "written now, open");
        fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(SystemTime::now() - FOLLOWED_FOR))
            .expect("aged");
        assert!(
            open_talks(inboxes.path()).is_empty(),
            "a talk a day unwritten is asked for no more"
        );
    }

    // One judge says whether a line ends a talk, for the lines a link
    // carries and for the copy a link asks after as it opens. The first
    // read each line whole into a value, so a line whose stage is an
    // end but which holds a number no value keeps, half a pair of
    // escapes or more nesting than a value takes ended nothing for the
    // end carrying it, and the talk for the end asking.
    #[test]
    fn one_judge_says_whether_a_line_ends_a_talk_for_a_link_and_its_copy() {
        let inboxes = inboxes();
        let deep = format!(
            "{{\"text\":{}{},\"stage\":\"replied\"}}",
            "[".repeat(200),
            "]".repeat(200)
        );
        for line in [
            "{\"n\":1e999,\"stage\":\"replied\"}",
            "{\"text\":\"\\ud83d\",\"stage\":\"replied\"}",
            deep.as_str(),
        ] {
            open_talk(inboxes.path(), "AB12", "talk-1").expect("opened");
            let path = replies(inboxes.path(), "AB12", "talk-1").expect("a talk's file");
            fs::write(path, format!("{line}\n")).expect("written");
            assert!(
                open_talks(inboxes.path()).is_empty(),
                "the copy is ended by: {line}"
            );
            assert!(ends(line), "and so are the lines carried: {line}");
        }
        for line in [
            "{\"n\":1e,\"stage\":\"replied\"}",
            "{\"text\":\"\\uZZZZ\",\"stage\":\"replied\"}",
            "{\"text\":[[],\"stage\":\"replied\"}",
        ] {
            open_talk(inboxes.path(), "AB12", "talk-1").expect("opened");
            let path = replies(inboxes.path(), "AB12", "talk-1").expect("a talk's file");
            fs::write(path, format!("{line}\n")).expect("written");
            assert!(
                !open_talks(inboxes.path()).is_empty(),
                "the copy is left open by a line that is no event: {line}"
            );
            assert!(!ends(line), "and so are the lines carried: {line}");
        }
    }

    /// A session standing as `state` says, with what `presence` adds to
    /// its presence, held as `held` where that says.
    fn session(state: &str, presence: &Value, held: Option<&str>) -> Session {
        let mut session: Session = serde_json::from_value(json!({
            "id": "r-naps", "address": "NAPS02", "machine": "skiff", "groups": [],
            "state": state, "at": "2026-11-08T08:00:00Z", "presence": presence,
        }))
        .expect("a session");
        session.held = held.map(str::to_owned);
        session
    }

    /// A folder of holds beside `personal.held`, holding `5e551011` with a
    /// record naming this process as its holder and a socket answering.
    fn a_live_hold() -> (tempfile::TempDir, std::os::unix::net::UnixListener) {
        let dir = tempfile::tempdir().expect("a folder");
        let work = dir.path().join("work.held");
        fs::create_dir(&work).expect("made");
        let record = json!({
            "id": "5e551011", "command": ["pi"], "folder": "/",
            "holder": std::process::id(), "pid": 0, "parked": true,
            "since": "2026-11-17T18:00:00Z",
        });
        fs::write(work.join("5e551011.json"), record.to_string()).expect("written");
        let answers = std::os::unix::net::UnixListener::bind(hold::socket(&work, "5e551011"))
            .expect("its socket answers");
        (dir, answers)
    }

    #[test]
    fn a_session_parked_this_boot_is_woken_by_its_holders_file() {
        let (dir, answers) = a_live_hold();
        let held = &dir.path().join("personal.held");
        let parked = |boot: &str, wake: &str| json!({"state": "parked", "owner": {"bootId": boot}, "wake": wake});
        let beside = &dir
            .path()
            .join("work.held/5e551011.wake")
            .display()
            .to_string();
        let woken = |one: &Session| wake_for(one, Some("this-boot"), held);
        assert_eq!(
            woken(&session(
                "ended",
                &parked("this-boot", beside),
                Some("dd881110")
            )),
            Some(held.join("dd881110.wake")),
            "by the holder this node knows, first"
        );
        assert_eq!(
            woken(&session("ended", &parked("this-boot", beside), None)),
            Some(PathBuf::from(beside)),
            "else by the file its presence names, a running holder's beside this one's"
        );
        let unheld = &dir
            .path()
            .join("work.held/0dd0beef.wake")
            .display()
            .to_string();
        let record = &dir
            .path()
            .join("work.held/5e551011.json")
            .display()
            .to_string();
        for (elsewhere, what) in [
            ("/home/joel/.zshrc", "a file no holder reads"),
            (record.as_str(), "a holder's record"),
            (
                "/tmp/work.held/5e551011.wake",
                "a holder's name outside the realms' folder",
            ),
            (unheld.as_str(), "a holder's name where no holder serves it"),
        ] {
            assert_eq!(
                woken(&session("ended", &parked("this-boot", elsewhere), None)),
                None,
                "never {what}"
            );
        }
        assert_eq!(
            woken(&session(
                "ended",
                &parked("a-boot-before", beside),
                Some("dd881110")
            )),
            None,
            "nor a park of a boot before, whose holder is gone"
        );
        assert_eq!(
            woken(&session("idle", &json!({"wake": beside}), Some("dd881110"))),
            None,
            "nor one that runs"
        );
        assert_eq!(
            wake_for(
                &session("ended", &parked("a-boot-before", beside), None),
                None,
                held
            ),
            Some(PathBuf::from(beside)),
            "where the machine names no boot, any park is this one's"
        );
        drop(answers);
        fs::remove_file(hold::socket(&dir.path().join("work.held"), "5e551011")).expect("gone");
        assert_eq!(
            woken(&session("ended", &parked("this-boot", beside), None)),
            None,
            "nor once its holder has gone, so no wake is left where none reads it"
        );
    }

    #[test]
    fn a_running_holder_says_from_one_look_whether_it_is_parked() {
        let (dir, answers) = a_live_hold();
        let held = &dir.path().join("personal.held");
        let work = dir.path().join("work.held");
        let its = |file: &str| its_holder(&work.join(file), held);
        assert_eq!(
            its("5e551011.wake"),
            Some(true),
            "parked, as its record says"
        );
        assert_eq!(its("0dd0beef.wake"), None, "no holder serves it");
        assert_eq!(its("5e551011.json"), None, "a record, not a wake file");
        let running = json!({
            "id": "5e551011", "command": ["pi"], "folder": "/",
            "holder": std::process::id(), "pid": 0, "parked": false,
            "since": "2026-11-17T18:00:00Z",
        });
        fs::write(work.join("5e551011.json"), running.to_string()).expect("written");
        assert_eq!(its("5e551011.wake"), Some(false), "running its program");
        drop(answers);
    }

    #[test]
    fn a_steer_reaches_each_conversation_a_host_holds_by_its_address() {
        let held = Path::new("/run/user/1000/mycelium/personal.held");
        let hosted = |conversation: &str| {
            json!({
                "state": "parked", "owner": {"pid": 4242, "bootId": "this-boot"},
                "hosted": {"host": "lantern", "conversation": conversation},
            })
        };
        // A conversation its host parked lives while the host does, so it
        // reads idle, and the host's own waker loads it again.
        assert_eq!(
            wake_for(
                &session("idle", &hosted("c-1"), None),
                Some("this-boot"),
                held
            ),
            None,
            "no holder's file wakes a conversation within a host"
        );
        let inboxes = inboxes();
        for (address, text) in [("LANT01", "to the first"), ("LANT02", "to the second")] {
            Steer::new(address, &json!({"text": text}))
                .expect("a steer")
                .deliver(inboxes.path())
                .expect("delivered");
        }
        for (address, text) in [("LANT01", "to the first"), ("LANT02", "to the second")] {
            let said: Vec<Value> = fs::read_dir(inboxes.path().join(address))
                .expect("its inbox")
                .flatten()
                .map(|entry| {
                    serde_json::from_str(&fs::read_to_string(entry.path()).expect("read"))
                        .expect("JSON")
                })
                .collect();
            assert_eq!(
                said,
                [json!({ "text": text })],
                "{address} hears its own steer alone, though one process holds both"
            );
        }
    }

    #[test]
    fn a_wake_is_written_where_its_holder_looks() {
        let dir = inboxes();
        let file = dir.path().join("dd881110.wake");
        wake(&file, "NAPS02").expect("woken");
        let said: Value =
            serde_json::from_str(&fs::read_to_string(&file).expect("written")).expect("JSON");
        assert_eq!(said["steered"], "NAPS02", "saying for whom");
    }
}
