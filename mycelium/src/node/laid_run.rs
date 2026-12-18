//! A run that is laid ([`crate::run::laid`]) as a node takes it: the
//! laying of one on this machine once it is judged and placed as any
//! run is, and an ask of one laid before, answered of this machine's
//! own or passed to the machine its name says.
//!
//! A laying is answered as a run that says one line and ends 0, only
//! once its holder holds it, so every refusal a node makes comes
//! before anything is laid; a machine that holds as many as it keeps,
//! all running, answers it as a run ended 75, which its asker reads
//! as a machine's queue turning a run away. An ask of one is answered
//! as a run too: its one line or what the run said as its output, and
//! the code that says how it stands as its end.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use tokio::sync::mpsc;

use super::{GoingBeside, Shared, run_asked, run_at_commit, run_beside};
use crate::acts::TELLS;
use crate::hold::start::Starter;
use crate::run::fed::Pieces;
use crate::run::laid::{self, Kept, Laying, Unlaid};
use crate::run::{self, Folder};
use crate::store::Store;
use crate::wire::{By, Laid, OfLaid, Ran, Run};

/// How long a machine asked of a run laid on it has to answer, past
/// any wait the ask names.
const ANSWERS_WITHIN: Duration = Duration::from_secs(30);

/// How many seconds an ask that ends a laid run waits for its end
/// where it names no wait: three graces, the first for the run and
/// the second for what it left going.
const ENDS_WITHIN: u64 = 30;

/// The most bytes of the word a run is laid under.
const WORD_MOST: usize = 64;

/// The words a run begins with on this machine, the folder it begins
/// in, and the session and the temporary folder it is told.
type Begun = (Vec<String>, Folder, (Option<String>, Option<PathBuf>));

/// Who asks a run, the node's variables it starts without, and
/// whether it is a worker machine beside's, counted and bounded.
type Asked = (By, &'static [&'static str], bool);

/// Where what a run says goes, its place among a worker machine
/// beside's runs, and the scratch made for it alone where one was.
type Held = (
    mpsc::Sender<Ran>,
    Option<GoingBeside>,
    Option<run_at_commit::Laid>,
);

/// The command `asked` lays, where it is laid, made the run's own so
/// it is judged and placed as any run's; nothing where it isn't laid.
/// Whose code it runs is said one way first ([`Run::says_alike`]).
///
/// # Errors
///
/// Before anything is placed: where it is an act, runs at a commit,
/// is fed or asks of a run laid before too, names a command of its
/// own beside the one it lays or none to lay, says a life of no seconds or past
/// [`laid::LIFE_MOST`], or a word that is none.
pub(super) fn named(asked: &mut Run) -> Result<(), String> {
    asked.says_alike();
    let Some(laid) = asked.laid.as_deref() else {
        return Ok(());
    };
    let more = asked.act.is_some() || asked.commit.is_some() || asked.fed.is_some();
    if more || asked.ran.is_some() {
        return Err(format!(
            "a run that is laid is no act, runs at no commit, is fed no input and asks of no \
             run laid before, and this says one of those too, so nothing was laid: {TELLS}"
        ));
    }
    if !asked.command.is_empty() {
        return Err(format!(
            "a run that is laid names one command, inside its laying, and this names another \
             of its own too, so nothing was laid: {TELLS}"
        ));
    }
    if laid.command.is_empty() {
        return Err(super::acted::NAMES_NO_COMMAND.to_owned());
    }
    if let Some(life) = laid
        .life
        .filter(|life| !(1..=laid::LIFE_MOST).contains(life))
    {
        return Err(format!(
            "a laid run may run {} seconds at most and 1 at least, and this says {life}, so \
             nothing was laid: say a life within them, or none for {}",
            laid::LIFE_MOST,
            laid::LIFE_UNSAID
        ));
    }
    let worded = |word: &String| {
        let letter = |one: u8| one.is_ascii_alphanumeric() || one == b'-' || one == b'_';
        (1..=WORD_MOST).contains(&word.len()) && word.bytes().all(letter)
    };
    if laid.word.as_ref().is_some_and(|word| !worded(word)) {
        return Err(format!(
            "the word a run is laid under is 1 to {WORD_MOST} letters, digits, dashes and \
             underscores, and this one is not, so nothing was laid"
        ));
    }
    asked.command.clone_from(&laid.command);
    Ok(())
}

/// What `said` is as a piece of a run's output.
fn piece(said: &[u8]) -> String {
    STANDARD.encode(said)
}

/// Says `words` and a line's end as the error of a run that then ends
/// with `code`.
async fn ends_saying(ran: &mpsc::Sender<Ran>, words: &str, code: i32) {
    let _ = ran
        .send(Ran::Err(piece(format!("{words}\n").as_bytes())))
        .await;
    let _ = ran.send(Ran::Exited(code)).await;
}

impl<S: Store> Shared<S> {
    /// Begins `run` on this machine, asked as `how` says and fed
    /// `input` where it is fed, what it says going to `ran`: as a run
    /// its asker waits on, or, where it is `laid`, as one held for
    /// itself, whose record keeps who asked it as `started`, its line
    /// in the record of runs, says, and which is answered its one
    /// line once its holder holds it. A worker machine beside's keeps
    /// its place among that machine's runs, `beside`, until it ends,
    /// and is given no longer a life than such a run goes for. The
    /// scratch made for the run alone, `own`, is answered back for
    /// a run its asker waits on, to be held until that run ends. A
    /// laid run's is kept beside its record for as long as its
    /// holder lives ([`laid::scratch`]), and is held here until this
    /// node sees the run ended, past the one line its laying is
    /// answered; where this ask laid nothing in it, it goes at
    /// once.
    pub(super) fn begins(
        &self,
        laid: Option<Box<Laid>>,
        (words, folder, told): Begun,
        (by, unset, bounds): Asked,
        input: Option<Pieces>,
        (ran, beside, own): Held,
        started: &mut serde_json::Value,
    ) -> Option<run_at_commit::Laid> {
        let Some(laid) = laid else {
            tokio::spawn(async move {
                run::fed::here(words, folder, told, by, (unset, bounds), input, ran).await;
                drop(beside);
            });
            return own;
        };
        let life = laid.life.unwrap_or(laid::LIFE_UNSAID);
        let life = if bounds { run_beside::life(life) } else { life };
        started["laid"] = serde_json::json!(life);
        let said = |key: &str| started[key].as_str().map(str::to_owned);
        let record = Kept {
            name: String::new(),
            by,
            quest: said("quest").or_else(|| said("names")),
            from: said("from").unwrap_or_default(),
            sessions: serde_json::from_value(started["sessions"].clone()).unwrap_or_default(),
            word: laid.word,
            command: run::kept_command(&laid.command),
            life,
            holder: 0,
            began_at: 0,
            cut_bytes: 0,
            ended: None,
        };
        let kept = laid::kept_in(&self.runs.journal);
        let (holders, realm, machine) = (
            self.starter.clone(),
            self.realm.clone(),
            self.machine.clone(),
        );
        let scratch = own.as_ref().and_then(run_at_commit::Laid::strangers_own);
        let scratch = scratch.map(std::path::Path::to_path_buf);
        tokio::spawn(async move {
            let laid = lays(holders, (&realm, &machine, &kept), (record, scratch));
            let laid = laid.lay(words, folder, told, by, unset, &ran).await;
            // Nothing this ask laid begins in its scratch where it
            // laid none, or was answered one laid before.
            let (name, own) = match laid {
                Some((name, true)) => (name, own),
                other => {
                    run_at_commit::released(own).await;
                    let Some((name, _)) = other else {
                        return;
                    };
                    (name, None)
                }
            };
            drop(ran);
            // Its place is kept until it ends, which its life bounds.
            let Some((_, letters)) = laid::named(&name) else {
                return;
            };
            let within = Duration::from_secs(life) + run::GRACE * 3;
            laid::stands_once_ended(&kept, &machine, letters, within).await;
            run_at_commit::released(own).await;
            drop(beside);
        });
        None
    }

    /// Answers `asked`, an ask of a run laid before ([`Run::ran`]), as
    /// a run: the machine its name says, and then its one line or
    /// what it said, and the code that says how it stands. One laid
    /// on another machine is passed to that machine through the link
    /// reaching it, and ends [`laid::ASK_AGAIN`], saying why, where
    /// no link takes it or that machine says nothing in time. Who
    /// asks is judged as a run's asker is, and the hypha as a run's
    /// is told. Any session of the realm is answered how it stands
    /// and what it said; only its end is kept to who laid it.
    ///
    /// # Errors
    ///
    /// Where it names a command, an act, a commit, an input or a
    /// laying too;
    /// where its name is no laid run's or its wait past
    /// [`laid::WAIT_MOST`]; where who asks can't be told, or is an
    /// agent saying it asks from another machine; and, of a run that
    /// still runs here, where it asks its end and its asker is
    /// neither the person nor of the hypha it was laid for
    /// ([`laid::refuses`]).
    pub(super) async fn ran(
        &self,
        mut asked: Run,
    ) -> Result<(String, mpsc::Receiver<Ran>), String> {
        let Some(of) = asked.ran.as_deref().cloned() else {
            return Err("this run asks of no run laid before: it names none".to_owned());
        };
        let more = asked.act.is_some() || asked.commit.is_some() || asked.fed.is_some();
        if more || asked.laid.is_some() || !asked.command.is_empty() {
            return Err(format!(
                "an ask of a run laid before names that run and nothing to run, and this \
                 names a command, an act, a commit, an input or a laying too, so nothing \
                 was asked: {TELLS}"
            ));
        }
        let Some((machine, letters)) = laid::named(&of.name) else {
            return Err(format!(
                "{:?} is no laid run's name, which is its machine, a colon and sixteen small \
                 letters, as `mycelium run --lay` answered it",
                of.name
            ));
        };
        if let Some(within) = of.within.filter(|within| *within > laid::WAIT_MOST) {
            return Err(format!(
                "an ask waits {} seconds at most for a laid run to end, and this says \
                 {within}: say a wait within that, and ask again where it passes",
                laid::WAIT_MOST
            ));
        }
        let (judged, sessions) = self.judged().await?;
        let (judged, kept) = self.run_taken(&mut asked, judged, &sessions);
        // As for a run: only this node's link to another machine says
        // an ask came from there, and it asks as no agent.
        if asked.from.is_some() && matches!(judged, By::Agent(_)) {
            return Err(self.runs_nothing_from_elsewhere(judged, kept));
        }
        let by = judged.max(asked.by.unwrap_or(By::Person));
        let mut told = serde_json::json!({});
        let _ = self.session_told(&mut asked, by, true, &mut told).await;
        let quest = told["quest"].as_str().or_else(|| told["names"].as_str());
        let (ran, said) = mpsc::channel(run::BACKLOG);
        if machine != self.machine {
            asked.by = Some(by);
            let far = run_asked::afar(&self.asks, (machine, &self.machine), asked, None).await;
            let wait = Duration::from_secs(of.within.unwrap_or(0)) + ANSWERS_WITHIN;
            tokio::spawn(passed_on(far, machine.to_owned(), wait, ran));
            return Ok((machine.to_owned(), said));
        }
        let kept = laid::kept_in(&self.runs.journal);
        let Some(record) = laid::record(&kept, letters) else {
            // An act asked kept is named as a laid run is, so what is
            // kept of one is read by the same ask.
            if let Some(answered) = self.ran_kept(letters, &of, (by, quest), &ran) {
                return answered.map(|()| (machine.to_owned(), said));
            }
            let unkept = format!(
                "nothing is kept under {} on {machine}: no run was laid there by that name, \
                 or it ended more than {} days ago, or its record was let go for a newer \
                 one's once {machine} kept {}",
                of.name,
                laid::KEPT_FOR.as_secs() / (24 * 60 * 60),
                laid::KEPT_MOST
            );
            tokio::spawn(async move { ends_saying(&ran, &unkept, laid::NOT_KEPT).await });
            return Ok((machine.to_owned(), said));
        };
        // What a machine of a realm holds, every session of that
        // realm may read: only an end is kept to who laid it.
        let runs = laid::stands(&kept, machine, letters).is_some_and(|it| it.state == "runs");
        if of.end
            && runs
            && let Some(why) = laid::refuses(&record, by, quest)
        {
            return Err(why);
        }
        let from = asked.from.as_deref().unwrap_or(&self.machine);
        said!(
            "{by} asks of the laid run {}{}, from {}",
            of.name,
            if of.end { ", to end it" } else { "" },
            from.escape_debug()
        );
        let (machine, letters) = (machine.to_owned(), letters.to_owned());
        let here = machine.clone();
        tokio::spawn(async move { answered(&kept, (&here, &letters), &of, &ran).await });
        Ok((machine, said))
    }
}

/// What lays a run on this machine: how its holder is started, the
/// realm, the machine and where its runs are kept, its record, and
/// the scratch made for it alone, where one was.
struct Lays<'a> {
    starter: Option<Arc<Starter>>,
    places: (&'a str, &'a str, &'a std::path::Path),
    record: Kept,
    scratch: Option<PathBuf>,
}

/// A run to lay as `record` says, its holder told `scratch`, by
/// `starter`, in the realm, on the machine and kept in the folder
/// `places` names.
fn lays<'a>(
    starter: Option<Arc<Starter>>,
    places: (&'a str, &'a str, &'a std::path::Path),
    (record, scratch): (Kept, Option<PathBuf>),
) -> Lays<'a> {
    Lays {
        starter,
        places,
        record,
        scratch,
    }
}

impl Lays<'_> {
    /// Lays `words` and tells `ran` how that went, as a run's output
    /// and end: its one line and 0; the words of a machine that holds
    /// its most and [`laid::ASK_AGAIN`]; or that it failed, and why.
    /// Answers the name it was laid under, and whether this ask laid
    /// it: one laid before under its word was laid by another.
    async fn lay(
        self,
        words: Vec<String>,
        folder: Folder,
        told: (Option<String>, Option<PathBuf>),
        by: By,
        unset: &[&str],
        ran: &mpsc::Sender<Ran>,
    ) -> Option<(String, bool)> {
        let (realm, machine, kept) = self.places;
        let Some(starter) = self.starter else {
            let why =
                format!("it wasn't laid: {machine}'s node starts no holders, so it lays no run");
            let _ = ran.send(Ran::Failed(why)).await;
            return None;
        };
        let laying = Laying {
            starter: &starter,
            realm,
            machine,
            kept,
            record: self.record,
        };
        let scratch = self.scratch.as_deref();
        match laid::lay_in(laying, scratch, words, folder, told, by, unset).await {
            Ok((laid, anew)) => {
                let line = laid::line(&laid).unwrap_or_default();
                let _ = ran.send(Ran::Out(piece(&line))).await;
                let _ = ran.send(Ran::Exited(laid::ENDED_WELL)).await;
                Some((laid.laid, anew))
            }
            Err(Unlaid::Full(why)) => {
                ends_saying(ran, &why, laid::ASK_AGAIN).await;
                None
            }
            Err(Unlaid::Failed(why)) => {
                let _ = ran
                    .send(Ran::Failed(format!("it wasn't laid: {why}")))
                    .await;
                None
            }
        }
    }
}

/// Answers `of`, an ask of the run `letters` name, kept in `kept` on
/// the machine `here`, to `ran`: ended first where that is asked,
/// waited for where that is, then its one line or what it said, and
/// the code that says how it stands. One still running once its wait
/// passed ends [`laid::ASK_AGAIN`].
async fn answered(
    kept: &std::path::Path,
    (here, letters): (&str, &str),
    of: &OfLaid,
    ran: &mpsc::Sender<Ran>,
) {
    if of.end {
        laid::end(kept, letters);
    }
    let wait = of.within.or(of.end.then_some(ENDS_WITHIN));
    let stands = match wait {
        Some(wait) => {
            let wait = Duration::from_secs(wait);
            laid::stands_once_ended(kept, here, letters, wait).await
        }
        None => laid::stands(kept, here, letters),
    };
    let Some(stands) = stands else {
        let gone = format!(
            "what was kept under {} on {here} was let go meanwhile",
            of.name
        );
        return ends_saying(ran, &gone, laid::NOT_KEPT).await;
    };
    if of.output {
        if laid::tell_said(kept, letters, ran).await.is_err() {
            return;
        }
        if let Some(cut) = stands.cut_bytes {
            let cut = format!("mycelium: {cut} bytes of what it said first are kept no longer\n");
            let _ = ran.send(Ran::Err(piece(cut.as_bytes()))).await;
        }
    } else {
        let line = laid::line(&stands).unwrap_or_default();
        let _ = ran.send(Ran::Out(piece(&line))).await;
    }
    let waited = wait.is_some() && stands.state == "runs";
    let code = if waited {
        laid::ASK_AGAIN
    } else {
        laid::code(&stands)
    };
    let _ = ran.send(Ran::Exited(code)).await;
}

/// Hands on to `ran` what `machine` answers an ask of a run laid on
/// it, `far`, until it says how that ended; where no link took the
/// ask, or `machine` says nothing within `wait`, or nothing more
/// within [`ANSWERS_WITHIN`] of what it said last, the ask ends
/// [`laid::ASK_AGAIN`], saying which.
async fn passed_on(
    far: Result<mpsc::Receiver<Ran>, String>,
    machine: String,
    wait: Duration,
    ran: mpsc::Sender<Ran>,
) {
    let mut far = match far {
        Ok(far) => far,
        Err(why) => {
            let unasked = format!("{machine} is out of reach now, so ask again: {why}");
            return ends_saying(&ran, &unasked, laid::ASK_AGAIN).await;
        }
    };
    // What it says of a run, 16 MiB at the most, comes a piece at a
    // time, so only its first word waits out the ask's own wait.
    let mut within = wait;
    loop {
        let why = match tokio::time::timeout(within, far.recv()).await {
            // A link that dropped under the ask is out of reach.
            Ok(Some(Ran::Failed(why))) => format!("{machine} didn't answer, so ask again: {why}"),
            Ok(Some(next)) => {
                let ends = next.ends();
                if ran.send(next).await.is_err() || ends {
                    return;
                }
                within = ANSWERS_WITHIN;
                continue;
            }
            Ok(None) => format!("{machine} hung up before it answered, so ask again"),
            Err(_) => format!(
                "{machine} said nothing of how it stands within {} s, so ask again",
                within.as_secs()
            ),
        };
        return ends_saying(&ran, &why, laid::ASK_AGAIN).await;
    }
}
