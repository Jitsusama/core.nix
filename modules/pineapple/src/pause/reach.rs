//! What a stop reaches through mycelium, in each realm this machine joins:
//! agents' starts here, the sessions each machine runs, and the other
//! machines, each asked to take the stop or its resume: by its own
//! node first (src/pause/beyond.rs), and by a script run there where
//! the node says the act isn't for its machine.

use std::path::Path;

use serde_json::{Value, json};

use super::system::Runs;
use super::words::{self, says};
use super::{Plan, couldnt, file_of, one_line, quoted};

/// A machine in a realm, as a stop asks it: `realm` none for mycelium's
/// own default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reached {
    /// The machine, by mycelium's name.
    pub machine: String,
    /// The realm it was found in.
    pub realm: Option<String>,
    /// Whether the stop was asked of it and may have landed there, run
    /// or kept by its node, so its resume has something to undo; false
    /// while it is yet to be asked.
    pub asked: bool,
}

impl Reached {
    /// As what a stop paused keeps it.
    pub fn kept(&self) -> Value {
        json!({ "machine": self.machine, "realm": self.realm, "asked": self.asked })
    }

    /// Its machine's name, with its realm in brackets where it has
    /// one, so the same machine in two realms reads as two. Each is
    /// said on one short line ([`one_line`]) and no more, as Joel's
    /// row says a machine, so neither can break the line it is
    /// said on or turn it around, whoever says it.
    pub fn named(&self) -> String {
        self.in_realm(one_line(&self.machine, " "), |realm| one_line(realm, " "))
    }

    /// As [`Reached::named`], its machine said as a line says a
    /// name beside words of its own (`words::machine`), and its
    /// realm too (`words::near`): each closed and kept short, in
    /// quotes where it is more than one bare word or reads as no
    /// name, marked ahead of them
    /// where it isn't shown as it is or an eye may misread it, and
    /// the machine as nameless where nothing of it is drawn, so
    /// neither a name nor a realm passes for
    /// any of the line's words, and a marked one reads as no whole
    /// name's, though two marked and shown alike are said alike. A
    /// marked name is spelled for a shell as the rule spells it
    /// (`words/names.rs`), a quote or a backslash of its own outside
    /// its quotes, on every line. A list that says it points to the daemon's
    /// notes, which hold the name as it is; the journal's line of
    /// a machine let go has no such place, its note being written
    /// without the machine first, nor has the line of one a press
    /// is unsure of where the press's record is gone.
    pub fn said(&self) -> String {
        self.in_realm(words::machine(&self.machine), words::near)
    }

    /// Its name beside its realm, which together tell it from every
    /// other: a name two realms list is one machine with a node in
    /// each or two machines, and nothing here tells which.
    pub fn place(&self) -> (&str, Option<&str>) {
        (&self.machine, self.realm.as_deref())
    }

    /// `machine`, with this one's realm in brackets where it has
    /// one, as `said` says a realm.
    fn in_realm(&self, machine: String, said: impl Fn(&str) -> String) -> String {
        match &self.realm {
            Some(realm) => format!("{machine} (in {})", said(realm)),
            None => machine,
        }
    }

    /// From what a stop paused kept, as [`Reached::kept`] writes it; one
    /// kept before it was asked reads as not asked.
    pub fn from_kept(kept: &Value) -> Option<Reached> {
        Some(Reached {
            machine: kept["machine"].as_str()?.to_owned(),
            realm: kept["realm"].as_str().map(str::to_owned),
            asked: kept["asked"].as_bool().unwrap_or(false),
        })
    }

    /// Each of `reached` once for each realm it was reached in, asked
    /// where any naming of it was: a machine a plan or a kept stop
    /// names twice is one machine, which one stop is asked of once and
    /// whose resume is owed once.
    pub fn once(reached: impl IntoIterator<Item = Reached>) -> Vec<Reached> {
        let mut each: Vec<Reached> = Vec::new();
        for one in reached {
            let same = |kept: &&mut Reached| kept.machine == one.machine && kept.realm == one.realm;
            match each.iter_mut().find(same) {
                Some(kept) => kept.asked |= one.asked,
                None => each.push(one),
            }
        }
        each
    }
}

/// The status `mycelium run` ends with when it couldn't run the command
/// at all, as SSH's does, such as on a machine out of reach, one whose
/// mycelium is too old to run commands, or one whose link isn't proven.
/// It ends so too when the node hangs up on a run under way, which
/// [`BEGUN`] tells apart.
const DIDNT_RUN: &str = "(exit status: 255)";

/// What the script says on its error output before anything else, so a
/// run that failed after it began, as one whose link dropped, isn't taken
/// for one that never ran.
pub(super) const BEGUN: &str = "pineapple: begun there";

/// What the script ends with when the mycelium it asks there fails, so a
/// 255 of that mycelium's own can't read as the script never running.
const OWN_FAILURE: u8 = 70;

/// How much of an answer mycelium gave in place of the one asked for is
/// told, a refusal's own words among them: its start alone. A whole
/// answer lists agents' newest starts, each with the folder of Joel's it
/// began in, and a tail that changes each look would spend a realm's
/// lines on one cause; a refusal says its cause first, as mycelium's
/// node words each of the two it gives, so its start keeps it. The
/// script cuts as many bytes, or characters where its shell counts
/// those, where this cuts characters; each tells the answer on one line
/// and marks a cut, so a start isn't read as the whole.
const ANSWER_TOLD: usize = 80;

/// How mycelium answered an act on agents' starts. Its client prints the
/// node's answer and ends 0 whether the node did it or not, so only an
/// answer saying how the starts now stand says it was done.
enum Starts {
    /// The starts stand as asked.
    Stand,
    /// The node said, and why, that nothing was done: a refusal, or a
    /// resume that left the starts refused.
    Refused(String),
    /// It can't be told whether it was done, and why: the run failed or
    /// was cut off, its answer said nothing of the starts, or it took a
    /// stop and said agents may still start.
    Untold(String),
}

impl Starts {
    /// Why the starts don't stand as asked, or nothing where they do.
    fn why(self) -> String {
        match self {
            Self::Stand => String::new(),
            Self::Refused(why) | Self::Untold(why) => why,
        }
    }
}

/// What `mycelium` is asked to run `script` on `machine`, in `realm` or
/// its own, for a stop given there and for `pineapple stop` alike.
///
/// It names no folder, so the run asks for the one pineapple runs in
/// here, Joel's home, where a fenced run there may write the stops
/// folder beneath it. A cloud room keeps that folder from its own
/// account, so its shell never starts; neither the root nor the shared
/// scratch folder serves instead, since a fenced run may write only
/// the folder it starts in.
pub(super) fn run_there(machine: &str, realm: Option<&str>, script: String) -> Vec<String> {
    let mut args = asked(&["run"], realm);
    args.extend([
        "--need".to_owned(),
        format!("machine={machine}"),
        "--".to_owned(),
        "sh".to_owned(),
        "-c".to_owned(),
        script,
    ]);
    args
}

/// Whether `why` a run failed is mycelium saying the command never ran.
/// The script's word may share its line with the status, when nothing
/// was said after it.
pub(super) fn didnt_run(why: &str) -> bool {
    why.trim_end().ends_with(DIDNT_RUN)
        && !why.lines().any(|line| line.trim_start().starts_with(BEGUN))
}

/// `why` a run failed, without the script's word that it began, or any
/// line that says nothing, a blank one or one of sequences alone. What
/// a machine couldn't be given is told each line in turn
/// (src/pause/carry/look.rs), where such a line stood as what remains
/// of its sequence, ahead of the cause where the runner set it there
/// (src/pause/system.rs); what tells the first line alone passes such
/// lines over itself (`couldnt`).
pub(super) fn without_begun(why: &str) -> String {
    why.lines()
        .map(|line| {
            line.trim_start()
                .strip_prefix(BEGUN)
                .map_or(line, str::trim_start)
        })
        .filter(|line| says(line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The realms the plan names, or mycelium's own default when it names
/// none.
pub fn realms(plan: &Plan) -> Vec<Option<String>> {
    if plan.realms.is_empty() {
        return vec![None];
    }
    plan.realms.iter().cloned().map(Some).collect()
}

/// mycelium's words for `act` in `realm`.
pub(super) fn asked(act: &[&str], realm: Option<&str>) -> Vec<String> {
    let mut args: Vec<String> = act.iter().map(|word| (*word).to_owned()).collect();
    if let Some(realm) = realm {
        args.extend(["--realm".to_owned(), realm.to_owned()]);
    }
    args
}

/// How mycelium listed a realm's starts: refused or open, or why its
/// list didn't say.
pub(super) type Listed = Result<bool, String>;

/// The realms whose agents' starts here a stop refuses, mycelium's own
/// as the empty name, each with how mycelium listed them: every one not
/// already refused, as Joel may have refused them himself. A realm whose
/// starts mycelium can't say is among them, with why, since refusing is
/// harmless twice at a stop; while one stands, such a realm isn't asked
/// ([`unlisted`]). The realms are listed together, so a node that
/// doesn't answer holds up no other's list.
pub(super) fn open_starts(plan: &Plan, runs: &mut dyn Runs) -> Vec<(String, Listed)> {
    let Some(mycelium) = &plan.mycelium else {
        return Vec::new();
    };
    let realms = realms(plan);
    let lists = realms
        .iter()
        .map(|realm| asked(&["starts", "list"], realm.as_deref()));
    let answers = together(runs, mycelium, lists);
    realms
        .into_iter()
        .zip(answers)
        .map(|(realm, answer)| {
            let listed = answer.and_then(|text| stands(&text).map_err(Starts::why));
            (realm.unwrap_or_default(), listed)
        })
        .filter(|(_, listed)| *listed != Ok(true))
        .collect()
}

/// Asks `mycelium` each of `asks` together, answering each in the order
/// given, so a node that doesn't answer holds up no other realm's ask.
fn together(
    runs: &mut dyn Runs,
    mycelium: &Path,
    asks: impl Iterator<Item = Vec<String>>,
) -> Vec<Result<String, String>> {
    let asks: Vec<Vec<String>> = asks.collect();
    let each: Vec<(&Path, &[String])> = asks
        .iter()
        .map(|args| (mycelium, args.as_slice()))
        .collect();
    runs.run_all(&each)
}

/// What Joel is told of `realm`, named as [`open_starts`] names it, when
/// its starts aren't asked refused again while a stop stands because
/// mycelium's list didn't say how they stand, for `why`: asked all the
/// same, a hold Joel placed before the stop would become the stop's to
/// let go.
pub(super) fn unlisted(realm: &str, why: &str) -> String {
    let realm = Some(realm).filter(|realm| !realm.is_empty());
    format!(
        "{}; unlisted they aren't asked refused, so where they stand open agents may start \
         through the stop, and they are listed again each minute",
        couldnt(&in_realm("list agents' starts", realm), why)
    )
}

/// Refuses agents' starts in each of `open`, as [`open_starts`] named
/// them, answering with each realm kept whether mycelium said its starts
/// stand refused; where it didn't, the realm is one kept because the
/// hold may have landed, and `failed` says why of each realm by name.
/// A realm is kept to be let go when refusing failed in a way that may
/// have landed, since letting go what was never refused does no harm.
///
/// A hold the node said it refused isn't taken as not made on its word
/// alone, since a refusal may follow a hold that landed. So where the
/// list said the starts stood open, it is asked once more: refused now
/// is this stop's hold, kept to be let go, open is a hold that never
/// landed, forgotten, since a resume the node goes on refusing would
/// never end, and a list that no longer says is kept, since only a hold
/// forgotten can outlast its resume untold. Where the first list
/// couldn't say, nothing tells a hold of this stop's from one of Joel's
/// own, and the node refuses a list as it does a hold wherever no
/// person's login asks, so there the realm is forgotten unasked, as
/// open, and Joel is told the resume leaves its starts as they are. The
/// node refused a hold only before writing one when this was written,
/// so a hold stranded there takes a node that refuses after.
///
/// Nothing ties a hold the second list shows to this stop: one Joel or
/// another stop placed between the two lists reads the same, is kept,
/// and is let go by this stop's resume. Starts that stand refused are a
/// stop that took, so that isn't told as a failure, here or there.
///
/// Every realm's hold is asked together, and then every second list, so
/// a node that doesn't answer costs a stop or a look two asks' wait
/// after the list before them, and not two for each realm.
pub(super) fn refuse_starts(
    plan: &Plan,
    runs: &mut dyn Runs,
    open: &[(String, Listed)],
    failed: &mut Vec<(String, String)>,
) -> Vec<(String, bool)> {
    let Some(mycelium) = &plan.mycelium else {
        return Vec::new();
    };
    let holds = open
        .iter()
        .map(|(realm, _)| asked(&["starts", "stop"], asked_in(realm)));
    let took: Vec<Starts> = together(runs, mycelium, holds)
        .into_iter()
        .map(|answer| answer.map_or_else(Starts::Untold, |text| answered(&text, true)))
        .collect();
    let again = open
        .iter()
        .zip(&took)
        .filter(|((_, before), took)| before.is_ok() && matches!(took, Starts::Refused(_)))
        .map(|((realm, _), _)| asked(&["starts", "list"], asked_in(realm)));
    let mut after = together(runs, mycelium, again)
        .into_iter()
        .map(|answer| answer.ok().and_then(|text| stands(&text).ok()));
    let mut stopped = Vec::new();
    for ((realm, before), took) in open.iter().zip(took) {
        let what = in_realm("refuse agents' starts", asked_in(realm));
        let (stands, why) = match took {
            Starts::Stand => (true, None),
            Starts::Untold(why) => (false, Some(couldnt(&what, &why))),
            Starts::Refused(why) if before.is_err() => {
                let told = couldnt(&what, &why);
                failed.push((
                    realm.clone(),
                    format!(
                        "{told}, and mycelium didn't say how they stood before, so the resume \
                         leaves them as they are"
                    ),
                ));
                continue;
            }
            Starts::Refused(why) => match after.next().flatten() {
                Some(false) => {
                    failed.push((realm.clone(), couldnt(&what, &why)));
                    continue;
                }
                // The starts stand refused, so the stop took.
                Some(true) => (true, None),
                None => (
                    false,
                    Some(format!(
                        "{}, and mycelium no longer says how they stand, so they are let go \
                         at the resume",
                        couldnt(&what, &why)
                    )),
                ),
            },
        };
        failed.extend(why.map(|why| (realm.clone(), why)));
        stopped.push((realm.clone(), stands));
    }
    stopped
}

/// The realm named `realm` as mycelium is asked of it: none for its own,
/// the empty name.
fn asked_in(realm: &str) -> Option<&str> {
    Some(realm).filter(|realm| !realm.is_empty())
}

/// `what` is done, in `realm` where one is named, so a machine joining
/// several says which realm's agents a failure leaves free. The name
/// is said on one line ([`one_line`]): a pause's record names it, and
/// so can't write a journal line of its own.
fn in_realm(what: &str, realm: Option<&str>) -> String {
    let named = |realm| format!("{what} in {}", one_line(realm, " "));
    realm.map_or_else(|| what.to_owned(), named)
}

/// Lets agents start again in each of `realms`, as [`refuse_starts`] named
/// them, and answers those it couldn't, each with why in `failed`: a
/// realm left with nothing said of it would read as let go.
pub fn resume_starts(
    plan: &Plan,
    runs: &mut dyn Runs,
    realms: &[String],
    failed: &mut Vec<String>,
) -> Vec<String> {
    let Some(mycelium) = &plan.mycelium else {
        // Refused through a mycelium the plan named at the stop and
        // names no longer: nothing here can let them go.
        let unnamed = |realm: &String| in_realm(super::undoing::NO_MYCELIUM, asked_in(realm));
        failed.extend(realms.iter().map(unnamed));
        return realms.to_vec();
    };
    realms
        .iter()
        .filter(|realm| {
            let realm = Some(realm.as_str()).filter(|realm| !realm.is_empty());
            let args = asked(&["starts", "resume"], realm);
            match asks(runs, mycelium, &args, false) {
                Starts::Stand => false,
                Starts::Refused(why) | Starts::Untold(why) => {
                    let what = in_realm("let agents start", realm);
                    failed.push(couldnt(&what, &why));
                    true
                }
            }
        })
        .cloned()
        .collect()
}

/// Each session mycelium lists in each realm that answers, with the
/// realm that listed it, and why each realm that didn't couldn't: one
/// realm's node being down hides only that realm's machines. Nothing
/// in mycelium holds a session's id to one realm, so a session two
/// realms list is kept for each: its machine is reached in both, and
/// stays listed in the one when the other's node doesn't answer. A
/// realm lists what its node knows of, which may be a machine no link
/// of its reaches now: how each ask ends says that, never the list.
fn listed(plan: &Plan, runs: &mut dyn Runs) -> (Vec<(Value, Option<String>)>, Vec<String>) {
    let Some(mycelium) = &plan.mycelium else {
        return (Vec::new(), Vec::new());
    };
    let mut found: Vec<(Value, Option<String>)> = Vec::new();
    let mut failed = Vec::new();
    for realm in realms(plan) {
        let answer = runs
            .run(mycelium, &asked(&["sessions"], realm.as_deref()))
            .and_then(|text| sessions_in(&text));
        let sessions = match answer {
            Ok(sessions) => sessions,
            Err(why) => {
                let what = realm.as_deref().map_or_else(
                    || "list the sessions".to_owned(),
                    |realm| format!("list the sessions in {realm}"),
                );
                failed.push(couldnt(&what, &why));
                continue;
            }
        };
        // A session that ended is listed for a while, and runs nothing.
        let running = sessions.into_iter().filter(|one| one["state"] != "ended");
        found.extend(running.map(|one| (one, realm.clone())));
    }
    (found, failed)
}

/// Why mycelium refused what it was asked, where its answer says so: the
/// start of any `Err` it holds, in words or not. Its client prints the
/// node's refusal as `{"Err": why}` and still ends 0, so a command that
/// ended well may have done nothing.
fn refused(answer: &Value) -> Option<String> {
    let why = answer.get("Err")?;
    Some(
        why.as_str()
            .map_or_else(|| start_of(&why.to_string()), start_of),
    )
}

/// The start of `text` on one line, as much of an answer as is told,
/// marked where it was cut.
pub(super) fn start_of(text: &str) -> String {
    let line = one_line(text.trim(), " ");
    if line.chars().count() <= ANSWER_TOLD {
        return line;
    }
    let start: String = line.chars().take(ANSWER_TOLD).collect();
    format!("{start} ...")
}

/// Runs `mycelium` with `args`, an act on agents' starts, and how it went:
/// done only where its answer says the starts now stand `stopped` or
/// not, as the node answers each act with how they stand. Anything else
/// is a failure, since a hold on starts read as done when it wasn't
/// leaves agents starting through a stop untold, and a resume so read is
/// never tried again. A stop answered with the starts still open isn't a
/// refusal: the node took it, so the hold may land yet, and is kept to be
/// let go, which costs one resume that ends at once.
fn asks(runs: &mut dyn Runs, mycelium: &Path, args: &[String], stopped: bool) -> Starts {
    runs.run(mycelium, args)
        .map_or_else(Starts::Untold, |text| answered(&text, stopped))
}

/// How mycelium's answer `text` to an act on agents' starts went, as
/// [`asks`] reads it, the starts meant to stand `stopped` or not.
fn answered(text: &str, stopped: bool) -> Starts {
    match stands(text) {
        Err(unsaid) => unsaid,
        Ok(stand) if stand == stopped => Starts::Stand,
        Ok(true) => Starts::Refused("mycelium says they are still refused".to_owned()),
        Ok(false) => Starts::Untold("mycelium says agents may still start".to_owned()),
    }
}

/// Whether mycelium's answer `text`, to a list of agents' starts or an
/// act on them, says they stand refused, or how it says nothing of that:
/// a refusal, or an answer nothing can be told from.
fn stands(text: &str) -> Result<bool, Starts> {
    if text.trim().is_empty() {
        return Err(Starts::Untold("mycelium answered nothing".to_owned()));
    }
    let Ok(answer) = serde_json::from_str::<Value>(text) else {
        return Err(Starts::Untold(format!(
            "mycelium's answer couldn't be read: {}",
            start_of(text)
        )));
    };
    if let Some(why) = refused(&answer) {
        return Err(Starts::Refused(why));
    }
    let stand = answer.pointer("/Ok/Starts/stopped");
    stand.and_then(Value::as_bool).ok_or_else(|| {
        Starts::Untold(format!(
            "mycelium answered without how they stand: {}",
            start_of(text)
        ))
    })
}

/// The sessions in mycelium's answer, or why it holds none: a refusal, as
/// [`refused`] reads one, or an answer with no list is a realm that
/// couldn't be listed, never one running nothing, so the machines found
/// only through it are said to run on.
fn sessions_in(text: &str) -> Result<Vec<Value>, String> {
    let mut answer: Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
    if let Some(why) = refused(&answer) {
        return Err(why);
    }
    match answer.pointer_mut("/Ok/Sessions").map(Value::take) {
        Some(Value::Array(sessions)) => Ok(sessions),
        _ => Err(format!(
            "mycelium answered without a list of sessions: {}",
            start_of(text)
        )),
    }
}

/// The other machines a stop reaches: those the plan names, and each one
/// mycelium lists a session running on, in each realm that lists one
/// there, since a machine running a session runs agents; so no
/// machine's name need be written down for it to stop.
pub fn others(
    plan: &Plan,
    host: &str,
    runs: &mut dyn Runs,
    failed: &mut Vec<String>,
) -> Vec<Reached> {
    let mut machines = Reached::once(plan.machines.iter().map(|machine| Reached {
        machine: machine.clone(),
        realm: realms(plan).into_iter().next().flatten(),
        asked: false,
    }));
    let (sessions, unlisted) = listed(plan, runs);
    for why in unlisted {
        failed.push(format!(
            "{why}, so the machines running only those may run on"
        ));
    }
    for (one, realm) in sessions {
        let Some(machine) = one["machine"].as_str() else {
            continue;
        };
        let reached = Reached {
            machine: machine.to_owned(),
            realm,
            asked: false,
        };
        if machine != host && !machines.contains(&reached) {
            machines.push(reached);
        }
    }
    machines
}

/// How many sessions mycelium lists running on `machines`, in every
/// realm, or none when it can't say.
pub fn sessions(plan: &Plan, machines: &[&str], runs: &mut dyn Runs) -> Option<usize> {
    session_ids(plan, machines, runs).map(|ids| ids.len())
}

/// Each session mycelium lists running on `machines`, in every realm, by
/// the id the harness writes as it parks one, or none when it can't
/// say for every realm. An id is one session wherever it is listed,
/// so it is taken once though two realms list it, on one machine or
/// on two, as their nodes may one that is moving between them.
pub fn session_ids(plan: &Plan, machines: &[&str], runs: &mut dyn Runs) -> Option<Vec<String>> {
    plan.mycelium.as_ref()?;
    let (sessions, failed) = listed(plan, runs);
    if !failed.is_empty() {
        return None;
    }
    let mut ids: Vec<String> = Vec::new();
    let on_these = sessions
        .iter()
        .filter(|(one, _)| machines.contains(&one["machine"].as_str().unwrap_or_default()));
    for id in on_these.filter_map(|(one, _)| one["id"].as_str()) {
        if !ids.iter().any(|seen| seen == id) {
            ids.push(id.to_owned());
        }
    }
    Some(ids)
}

/// What a machine runs for a stop or its resume, after the assignments
/// [`script`] writes for each run. It is a file of its own so that it is
/// linted and read as the shell it is.
const SCRIPT: &str = include_str!("stop.sh");

/// How many seconds from its stop's sending a resume takes that stop
/// to be running still on a machine, and waits its turn there: as
/// long as a resume that failed waits to be sent again, so one that
/// waited goes ahead when it is.
pub const TURN: u64 = super::RETRY_MS / 1000;

/// The script a machine runs for `act`, stop or resume, of the stop
/// `said` in `realm`, sent at `sent` by this machine's clock, in
/// seconds: what `stop.sh` reads of this run, each as one word for
/// sh, and then the script, which says what it does with each.
#[must_use]
pub fn script(said: &Value, act: &str, realm: Option<&str>, sent: u64) -> String {
    let id = said.get("id").and_then(Value::as_str).unwrap_or_default();
    let mark = realm.map_or_else(String::new, |realm| format!("-{}", file_of(realm)));
    let named = [
        ("act", act.to_owned()),
        ("begun", BEGUN.to_owned()),
        ("file", file_of(id)),
        ("mark", mark),
        ("own", OWN_FAILURE.to_string()),
        ("realm", realm.unwrap_or_default().to_owned()),
        ("record", said.to_string()),
        ("sent", sent.to_string()),
        ("told", ANSWER_TOLD.to_string()),
        ("within", TURN.to_string()),
    ];
    let named: Vec<String> = named
        .iter()
        .map(|(name, value)| format!("{name}={}", quoted(value)))
        .collect();
    format!("{}\n{SCRIPT}", named.join("\n"))
}

/// The moment now, in milliseconds: as this machine's clock reads,
/// and no sooner than `since`, which stands for it where the runner
/// reads no clock. A run asked now is stamped as sent then, and a
/// resume's next try is counted from it once its asks are done.
pub(super) fn now_from(runs: &dyn Runs, since: u64) -> u64 {
    runs.now_ms().unwrap_or(since).max(since)
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::Duration;

    use super::{BEGUN, Reached, didnt_run, without_begun};
    use crate::pause::{Runs, SAID_MOST, System};

    #[test]
    fn a_machine_reached_is_named_on_one_short_line_with_its_realm() {
        let named = |machine: &str, realm: Option<&str>| {
            let reached = Reached {
                machine: machine.to_owned(),
                realm: realm.map(str::to_owned),
                asked: true,
            };
            reached.named()
        };
        assert_eq!(
            (named("mac", None), named("mac", Some("work"))),
            ("mac".to_owned(), "mac (in work)".to_owned()),
            "a machine is named as it is, its realm in brackets where it has one"
        );
        assert_eq!(
            named(
                "\rmac\n<3>for\u{202e}ged\u{2069}",
                Some("\nwork\u{1b}[2K\r")
            ),
            "mac <3>for ged (in work [2K)",
            "what would break the line or turn it around, in the name and in the realm, \
             is told as a blank within it and as nothing at its start or its end"
        );
        let fill = |most: usize| "\u{e9}".repeat(most);
        let long = |ends: (&str, &str)| format!("{}{}{}", ends.0, fill(3 * SAID_MOST), ends.1);
        let short = |ends: (&str, &str)| {
            format!(
                "{}{} ... {}{}",
                ends.0,
                fill(SAID_MOST - 101),
                fill(99),
                ends.1
            )
        };
        assert_eq!(
            named(&long(("a", "b")), Some(&long(("c", "d")))),
            format!("{} (in {})", short(("a", "b")), short(("c", "d"))),
            "and each, three times a short line's length and more, is cut to its own \
             start and its own last hundred characters, the brackets kept"
        );
    }

    /// How a program ending as `line` says ends, run as the stop runs
    /// mycelium, fails.
    fn failed(line: &str) -> String {
        let mut system = System {
            limit: Duration::from_secs(10),
        };
        system
            .run(Path::new("sh"), &["-c".to_owned(), line.to_owned()])
            .expect_err("the program fails")
    }

    #[test]
    fn only_a_run_mycelium_never_began_reads_as_never_run() {
        let never = failed("echo 'mycelium: too old to run commands' >&2; exit 255");
        assert!(didnt_run(&never), "a 255 before the script began: {never}");
        let dropped = failed(&format!(
            "echo '{BEGUN}' >&2; echo 'mycelium: the node hung up' >&2; exit 255"
        ));
        assert!(
            !didnt_run(&dropped),
            "a 255 after the script began may have stopped it: {dropped}"
        );
        assert_eq!(
            without_begun(&dropped),
            "mycelium: the node hung up (exit status: 255)",
            "Joel is told why, not that it began"
        );
        let quiet = failed(&format!("echo '{BEGUN}' >&2; exit 255"));
        assert!(
            !didnt_run(&quiet),
            "a 255 after the script began reads so with nothing said after it: {quiet}"
        );
        assert_eq!(
            without_begun(&quiet),
            "(exit status: 255)",
            "and its status is kept"
        );
        let blank = failed(&format!(
            "echo '{BEGUN}' >&2; printf ' \\n\\t\\nmycelium: its node is gone\\n' >&2; exit 3"
        ));
        assert_eq!(
            without_begun(&blank),
            "mycelium: its node is gone (exit status: 3)",
            "a line of blanks before the cause is passed over, so the first line Joel \
             is told is the cause"
        );
        let drawn = failed(&format!(
            "echo '{BEGUN}' >&2; printf 'mycelium: the node hung up\\n\\033[0m\\n\
             \\033]0;a title\\007\\n' >&2; exit 255"
        ));
        assert_eq!(
            (without_begun(&drawn).as_str(), didnt_run(&drawn)),
            ("mycelium: the node hung up (exit status: 255)", false),
            "a colour's end and a title after the cause, which the runner sets ahead \
             of it, are passed over too, so the cause leads what Joel is told: {drawn:?}"
        );
        let between = failed(&format!(
            "echo '{BEGUN}' >&2; printf 'first\\n\\033[0m\\nlast\\n' >&2; exit 3"
        ));
        assert_eq!(
            without_begun(&between),
            "first\nlast (exit status: 3)",
            "one between two lines that say something, which the runner leaves where it \
             is, is passed over as well, and each line kept stays a line: {between:?}"
        );
        let refused = failed("echo 'refused' >&2; exit 1");
        assert!(
            !didnt_run(&refused),
            "any other end may have run: {refused}"
        );
    }
}
