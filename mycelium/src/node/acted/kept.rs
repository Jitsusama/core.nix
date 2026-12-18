//! An act asked kept ([`acts::kept`]), as this node takes it: written
//! down before it is answered, answered at once with a name, and
//! asked of its machine until the act's program has run to an end
//! there.
//!
//! An act is asked once and never queued, so one whose machine is
//! out of reach, runs the act for another or is of an older build
//! was lost with whoever asked it; and a session on a worker machine
//! keeps nothing past itself. So the node asked keeps the ask. Who
//! asks is proved as for any act, while the session that asks is
//! there to prove, and kept with it: each asking after is the node's
//! own, vouching for that session by what it kept, on the road the
//! act would go if its session asked it then. So nothing new crosses
//! a link, and the machine asked may be of any build that runs acts.
//!
//! One keeper asks each kept act ([`acts::Going::keeps`]). An ask
//! for which nothing began, or whose end was never heard, is asked
//! again and never given up: at once as a link comes that this node
//! held none of, at the second a refusal names, and else after a
//! wait that doubles ([`acts::kept::paced`]). Asking kept is its
//! asker's word that the act writes nothing twice. Only a code its
//! program ended with is an end, whatever the code.
//!
//! How one stands and what it wrote are read by its name as a laid
//! run's are ([`super::super::laid_run`]), and only a session of
//! the hypha it was kept for, and the person, take one back.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::mpsc;

use super::super::{Shared, Vouched, refused, run_asked, worker};
use crate::acts::kept::{self, Ended, Kept};
use crate::declared::Kind;
use crate::placement::Need;
use crate::record::Session;
use crate::run::laid::{self, How};
use crate::store::Store;
use crate::wire::{Act, By, OfLaid, Ran, Run};
use crate::{acts, run};

/// Who asks an act kept at this node's worker socket, as the node
/// proved them there: the hold they ask in, their session, the
/// address it goes by and the hypha it works on.
pub(in crate::node) struct Below {
    /// The hold the asking process runs in.
    pub hold: String,
    /// The one session the node lists in that hold.
    pub session: String,
    /// The address that session goes by.
    pub address: String,
    /// The hypha its presence says it works on.
    pub hypha: String,
}

/// Who asks a kept act, as it is kept: who the node judged, the
/// session, its address and its hypha where one was proved, and the
/// hold it asked in where it asked at the worker socket.
type Asker = (
    By,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

impl From<Below> for Asker {
    /// A worker's session, whose hold its node says it started
    /// looser than strict: an agent's, fenced.
    fn from(below: Below) -> Self {
        (
            By::Agent(Kind::Fence),
            Some(below.session),
            Some(below.address),
            Some(below.hypha),
            Some(below.hold),
        )
    }
}

/// How one asking of a kept act went.
enum Went {
    /// Its program ran to an end, with this code, having written
    /// this many bytes, of which this many, the first, are kept no
    /// longer.
    Ended(i32, (u64, u64)),
    /// Nothing began, or its end was never heard, and why, in the
    /// words of the node that said so.
    Unended(String),
}

/// The most bytes kept of the refusal an act waits on: a refusal
/// is another node's words, which nothing here bounds.
const WHY_MOST: usize = 1024;

/// `words`, cut to `most` bytes at the most where it is longer,
/// at the end of a whole character.
fn cut_to(mut words: String, most: usize) -> String {
    let mut cut = words.len().min(most);
    while !words.is_char_boundary(cut) {
        cut -= 1;
    }
    words.truncate(cut);
    words
}

/// What an asking is said as where the act's machine said nothing
/// of how it ended.
const UNSAID: &str = "the act ended without saying how";

/// Answers a connection whose first ask is the act `act`, asked
/// kept, at the node's own socket: where it is kept and then its
/// one line, as a run that ends 0, or why it isn't kept. Its input,
/// where it is fed, comes by the lines after its ask, as any fed
/// act's.
pub(in crate::node) async fn hand_on<S: Store>(
    shared: &Shared<S>,
    act: Act,
    lines: Lines<BufReader<OwnedReadHalf>>,
    writing: OwnedWriteHalf,
) {
    let asked = act.run();
    let mut stops = shared.hears_stop(&asked);
    if asked.fed.is_some() {
        let keeps = |asked: Run, input| async move { shared.keeps_act(asked, Some(input), None).await };
        return run_asked::fed_by(asked, lines.into_inner(), writing, stops, keeps).await;
    }
    let keeping = Box::pin(shared.keeps_act(asked, None, None));
    let kept = stops.unless_stopped(keeping).await;
    run_asked::told(kept, lines, writing, stops).await;
}

/// The one machine the act `asked` is names, since an act is never
/// placed.
fn names_one(asked: &Run) -> Option<&str> {
    let mut named = asked.work.needs.iter().filter_map(|need| match need {
        Need::Machine(name) => Some(name.as_str()),
        _ => None,
    });
    match (named.next(), named.next()) {
        (Some(one), None) => Some(one),
        _ => None,
    }
}

impl<S: Store> Shared<S> {
    /// Keeps the act `asked` is ([`Run::act`]), fed `input` where it
    /// is fed, for who asks it: `below`, where a session asks at
    /// this node's worker socket, which proved them there, and else
    /// the client of its own socket, proved as any act's asker is.
    /// It answers this machine, which keeps it, and then, once the
    /// input has come whole and it is written down, its one line
    /// ([`kept::KeptAs`]) as a run that ends 0. Nothing is asked of
    /// any machine before that line: its keeper asks from then on.
    ///
    /// # Errors
    ///
    /// Before anything is kept, in the words an act asked once is
    /// refused with: where its name is none an act goes by, it
    /// names no one machine, its word is in no shape one has, this
    /// node judges its asker strictly fenced and it hands the act a
    /// word or input, it says input follows and none came, or the
    /// judge of what leaves this machine keeps its input here. What
    /// the book refuses is said as the run's failure
    /// ([`kept::full`], [`kept::unwritten`]).
    pub(in crate::node) async fn keeps_act(
        &self,
        asked: Run,
        input: Option<run_asked::Input>,
        below: Option<Below>,
    ) -> Result<(String, mpsc::Receiver<Ran>), String> {
        let Some(act) = asked.act.as_deref().cloned() else {
            return Err("this run is no act: it says none".to_owned());
        };
        let fed = asked.fed.as_deref().map(|fed| fed.bytes);
        let unnamed = (!acts::named(&act.name)).then_some(acts::UNNAMED.to_owned());
        let on = names_one(&asked).map(str::to_owned);
        let shapeless = (act.with.as_deref())
            .is_some_and(|word| !acts::takes::worded(word))
            .then_some(acts::takes::SHAPELESS.to_owned());
        let unmatched = run::fed::Unmatched::of(fed.is_some(), input.is_some())
            .map(|unmatched| unmatched.refused(&self.machine));
        if let Some(why) = unnamed.or(shapeless).or(unmatched) {
            refused(&why);
            return Err(why);
        }
        let Some(on) = on else {
            let why = super::names_no_one_machine(&act.name);
            refused(&why);
            return Err(why);
        };
        let who = match below {
            Some(below) => below.into(),
            None => self.proved_here(&asked, (act.with.as_deref(), fed)).await?,
        };
        let (by, session, address, hypha, hold) = who;
        if fed.is_some() && on != self.machine {
            (self.run_may_leave((by, None), session.as_deref(), &on))
                .map_err(|_| acts::input::stays(&self.machine, &on))
                .inspect_err(|why| refused(why))?;
        }
        let record = Kept {
            name: String::new(),
            act: act.name,
            on,
            with: act.with,
            input: fed,
            by,
            session,
            address,
            hypha,
            hold,
            kept_at: 0,
            asks: 0,
            why: None,
            said: 0,
            cut_bytes: 0,
            ended: None,
        };
        let (ran, said) = mpsc::channel(run::BACKLOG);
        let node = self.kept_asker();
        tokio::spawn(async move {
            let whole = match input {
                // An asker that let go before its input ended keeps
                // nothing: a part of an input is none.
                Some(input) => match input.whole().await {
                    Some(whole) => Some(whole),
                    None => return,
                },
                None => None,
            };
            let book = kept::kept_in(&node.runs.journal);
            let kept = match kept::lay(&book, &node.machine, record, whole.as_deref()) {
                Ok(kept) => kept,
                Err(why) => {
                    refused(&why);
                    let _ = ran.send(Ran::Failed(why)).await;
                    return;
                }
            };
            said!(
                "{} keeps the act {} on {} as {}, asked by {}",
                node.machine,
                kept.act,
                kept.on,
                kept.name,
                super::who(kept.address.as_deref(), kept.by)
            );
            if let Some((_, letters)) = laid::named(&kept.name) {
                let _ = node.keeps_asking(letters);
            }
            let line = laid::line(&kept::kept_as(&kept)).unwrap_or_default();
            let _ = ran.send(Ran::Out(STANDARD.encode(line))).await;
            let _ = ran.send(Ran::Exited(laid::ENDED_WELL)).await;
        });
        Ok((self.machine.clone(), said))
    }

    /// Who asks the act `asked` kept at this node's own socket, as
    /// this node proves them: who it judges asks, and the session,
    /// its address and its hypha where it proves one, as an act
    /// asked once is told its asker ([`Shared::act`]).
    ///
    /// # Errors
    ///
    /// Where who asks can't be judged, the ask says it came from
    /// another machine, which no kept ask does, or this node judges
    /// its asker strictly fenced and the ask hands the act a word
    /// or input ([`Shared::act`]).
    async fn proved_here(
        &self,
        asked: &Run,
        (with, fed): (Option<&str>, Option<u64>),
    ) -> Result<Asker, String> {
        let (judged, mut sessions) = self.judged().await?;
        if asked.from.is_some() {
            let why = format!(
                "{} keeps an act only as the node it is asked of, and this ask says it came \
                 from another machine, so nothing is kept: {}",
                self.machine,
                acts::TELLS
            );
            refused(&why);
            return Err(why);
        }
        self.keeps_its_word(asked, judged, (with, fed))?;
        let (session, address) = self.asks_here(&mut sessions, None).await.unzip();
        let hypha = address.as_deref().and_then(|address| {
            let node = self.lock();
            let mut held = node.state.each_session();
            let asks = |one: &&Session| one.address == address && one.machine == self.machine;
            held.find(asks).and_then(|one| one.quest.clone())
        });
        Ok((judged, session, address, hypha, None))
    }

    /// This node as it asks itself what it kept: with no client of
    /// its socket, since none is there to judge.
    fn kept_asker(&self) -> Self {
        let mut node = self.clone();
        (node.client, node.client_started) = (None, None);
        node
    }

    /// Takes up each act asked kept here that has not ended and no
    /// keeper of this node asks: what a node that started again
    /// does of what the node before it kept.
    pub(in crate::node) fn keeps_on(&self) {
        let book = kept::kept_in(&self.runs.journal);
        for letters in kept::unended(&book) {
            if self.kept_asker().keeps_asking(&letters) {
                said!(
                    "{} takes up the act it keeps as {}:{letters}, which has not ended and \
                     no keeper here asked: it is asked on",
                    self.machine,
                    self.machine
                );
            }
        }
    }

    /// Has a keeper ask the act `letters` name until it ended or was
    /// taken back, and says whether it began one: none where one of
    /// this node asks it.
    fn keeps_asking(&self, letters: &str) -> bool {
        let Some(back) = self.acts.keeps(letters) else {
            return false;
        };
        let (node, letters) = (self.clone(), letters.to_owned());
        tokio::spawn(async move {
            node.keeper(&letters, &back).await;
            node.acts.kept_no_more(&letters);
        });
        true
    }

    /// Asks the act `letters` name of its machine until its program
    /// has run to an end there, it is taken back, which `back`
    /// tells, or this node stops, which leaves it for the node that
    /// starts next. Each asking is counted in its record before it
    /// is made; what its program writes at one is kept in the place
    /// of what it wrote at the one before; and the refusal it waits
    /// on is kept as it comes, once for the same words.
    async fn keeper(&self, letters: &str, back: &tokio::sync::Notify) {
        let book = kept::kept_in(&self.runs.journal);
        let mut wait = kept::PACED_FIRST;
        loop {
            let Some(mut record) = kept::record(&book, letters).filter(|one| one.ended.is_none())
            else {
                return;
            };
            let mut stops = self.hears_stop(&self.kept_run(&record));
            record.asks += 1;
            let _ = kept::keep(&book, letters, &record);
            let reached = self.asks.reached();
            let went = tokio::select! {
                biased;
                () = stops.stop() => return,
                () = back.notified() => return,
                went = self.asks_kept(&record, (&book, letters)) => went,
            };
            // Read again: it may have been taken back meanwhile.
            let Some(mut record) = kept::record(&book, letters) else {
                return;
            };
            let why = match went {
                Went::Ended(code, counts) => {
                    (record.said, record.cut_bytes) = counts;
                    record.why = None;
                    record.ended = Some(Ended {
                        at: jiff::Timestamp::now().as_second(),
                        code: Some(code),
                        how: How::ItsOwn,
                    });
                    let _ = kept::keep(&book, letters, &record);
                    kept::fed_no_more(&book, letters);
                    said!(
                        "the kept act {} ended {code} on {}, asked {} times",
                        record.name,
                        record.on,
                        record.asks
                    );
                    return;
                }
                Went::Unended(why) => why,
            };
            let why = cut_to(why, WHY_MOST);
            if record.why.as_deref() != Some(&why) {
                said!("the kept act {} waits: {}", record.name, why.escape_debug());
                record.why = Some(why.clone());
                let _ = kept::keep(&book, letters, &record);
            }
            let seed = format!("{}-{}", record.name, record.asks);
            let (drawn, next) = kept::paced(wait, &seed);
            wait = next;
            let now = jiff::Timestamp::now();
            let named = kept::again_at(&why, now)
                .and_then(|at| Duration::try_from(at.duration_since(now)).ok())
                .unwrap_or_default();
            let until = tokio::time::Instant::now() + drawn.max(named);
            // A link that comes is asked at once, with the waits
            // begun anew: what was out of reach may be in it.
            loop {
                let rest = until.saturating_duration_since(tokio::time::Instant::now());
                if rest.is_zero() {
                    break;
                }
                tokio::select! {
                    biased;
                    () = stops.stop() => return,
                    () = back.notified() => return,
                    () = tokio::time::sleep(kept::LOOKS_EVERY.min(rest)) => {}
                }
                let came = |one: &String| !reached.contains(one);
                if self.asks.reached().iter().any(came) {
                    wait = kept::PACED_FIRST;
                    break;
                }
            }
        }
    }

    /// The act `record` keeps as the run it is between nodes, saying
    /// the address this node kept of who asks.
    fn kept_run(&self, record: &Kept) -> Run {
        let act = Act {
            name: record.act.clone(),
            on: record.on.clone(),
            with: record.with.clone(),
            fed: record.input,
            kept: false,
        };
        let mut run = act.run();
        if let Some(act) = run.act.as_deref_mut() {
            act.asker.clone_from(&record.address);
        }
        run
    }

    /// Asks the machine `record` names its act once, fed the input
    /// kept for it in `book` under `letters`, and answers how that
    /// went: the code its program ended with, and how many bytes it
    /// wrote and how many of those are kept no longer, or why
    /// nothing ran to an end. What the program writes, output and
    /// error as one, is kept as it comes.
    async fn asks_kept(&self, record: &Kept, (book, letters): (&Path, &str)) -> Went {
        let input = match record.input {
            Some(_) => match kept::input(book, letters) {
                Ok(input) => Some(run_asked::Input::of(input)),
                Err(error) => {
                    return Went::Unended(format!(
                        "{} can't read the input it kept for {}: {error}",
                        self.machine, record.name
                    ));
                }
            },
            None => None,
        };
        let asking = self.asks_again(record, input).await;
        let mut said = match asking {
            Ok((_, said)) => said,
            Err(why) => return Went::Unended(why),
        };
        let mut wrote = match kept::Said::anew(book, letters) {
            Ok(wrote) => wrote,
            Err(error) => {
                return Went::Unended(format!(
                    "{} can't keep what {} writes: {error}",
                    self.machine, record.name
                ));
            }
        };
        loop {
            match said.recv().await {
                Some(Ran::Out(piece) | Ran::Err(piece)) => {
                    let piece = run::bytes(&piece).unwrap_or_default();
                    let _ = wrote.write(&piece);
                }
                Some(Ran::Exited(code)) => return Went::Ended(code, wrote.counts),
                Some(Ran::Failed(why)) => return Went::Unended(why),
                None => return Went::Unended(UNSAID.to_owned()),
            }
        }
    }

    /// Asks the act `record` keeps, fed `input`, as this node asks
    /// itself an act for a session it vouches for: by the roads a
    /// worker's session asks one by where it was asked at the worker
    /// socket ([`worker::act_asked_again`]), and else as the node's
    /// own socket takes one ([`Shared::act`]), asked by whom this
    /// node judged as it kept it. A link this node let rest is
    /// dialled first, as for any run that names its machine.
    async fn asks_again(
        &self,
        record: &Kept,
        input: Option<run_asked::Input>,
    ) -> Result<(String, mpsc::Receiver<Ran>), String> {
        let run = self.kept_run(record);
        self.dialled_for(&run.work, "a kept act names it").await;
        if let Some(hold) = &record.hold {
            let who = (hold.as_str(), record.session.clone());
            return worker::act_asked_again(self, who, run, input).await;
        }
        let mut node = self.kept_asker();
        node.vouched = Some(Arc::new(Vouched {
            by: record.by,
            charged: record.session.clone(),
            unfenced: None,
            sprouted_from: None,
        }));
        node.act(run, input).await
    }

    /// Answers `of`, an ask of what `letters` name, where that is an
    /// act asked kept here, for an asker judged `by` working on the
    /// hypha `hypha` names: its one line or what its program wrote,
    /// to `ran`, and the code that says how it stands, as an ask of
    /// a laid run is answered. Asked its end, it is taken back
    /// first, where it has not ended. Nothing where no act is kept
    /// under those letters.
    ///
    /// # Errors
    ///
    /// Where it asks its end and the act has not ended, or asks
    /// what its program wrote, and its asker is neither the person
    /// nor of the hypha it was kept for ([`kept::refuses`]).
    pub(in crate::node) fn ran_kept(
        &self,
        letters: &str,
        of: &OfLaid,
        (by, hypha): (By, Option<&str>),
        ran: &mpsc::Sender<Ran>,
    ) -> Option<Result<(), String>> {
        let book = kept::kept_in(&self.runs.journal);
        let record = kept::record(&book, letters)?;
        let takes_back = of.end && record.ended.is_none();
        let who = (by, hypha);
        if takes_back && let Some(why) = kept::refuses(&record, &self.machine, who, false) {
            return Some(Err(why));
        }
        if of.output && let Some(why) = kept::refuses(&record, &self.machine, who, true) {
            return Some(Err(why));
        }
        said!(
            "{by} asks of the kept act {}{}",
            record.name,
            if takes_back { ", to take it back" } else { "" }
        );
        let taken = takes_back.then(|| {
            // Its keeper is told once nothing is left for it to ask.
            let stands = taken_back(&book, &self.machine, letters, record);
            self.acts.taken_back(letters);
            stands
        });
        let (here, letters) = (self.machine.clone(), letters.to_owned());
        let (of, ran) = (of.clone(), ran.clone());
        tokio::spawn(async move {
            answered(&book, (&here, &letters), &of, taken.flatten(), &ran).await;
        });
        Some(Ok(()))
    }
}

/// Takes back the act `letters` name in `book`, kept on `here` as
/// `record` says: all that is kept of it is let go, and how it
/// stood as it was taken back is answered for the one that took it.
fn taken_back(book: &Path, here: &str, letters: &str, mut record: Kept) -> Option<kept::Stands> {
    record.ended = Some(Ended {
        at: jiff::Timestamp::now().as_second(),
        code: None,
        how: How::Asked,
    });
    let _ = kept::keep(book, letters, &record);
    let stands = kept::stands(book, here, letters);
    kept::let_go(book, letters);
    stands
}

/// Answers `of`, an ask of the act `letters` name, kept in `book` on
/// the machine `here`, to `ran`: `taken`, how it stood as this ask
/// took it back, where it did; else waited for where that is asked,
/// then its one line or what its program wrote, and the code that
/// says how it stands. One not ended once its wait passed ends
/// [`laid::ASK_AGAIN`].
async fn answered(
    book: &Path,
    (here, letters): (&str, &str),
    of: &OfLaid,
    taken: Option<kept::Stands>,
    ran: &mpsc::Sender<Ran>,
) {
    let says = |stands: &kept::Stands| {
        let line = laid::line(stands).unwrap_or_default();
        Ran::Out(STANDARD.encode(line))
    };
    if let Some(taken) = taken {
        let _ = ran.send(says(&taken)).await;
        let _ = ran.send(Ran::Exited(kept::code(&taken))).await;
        return;
    }
    let stands = match of.within {
        Some(wait) => {
            let wait = Duration::from_secs(wait);
            kept::stands_once_ended(book, here, letters, wait).await
        }
        None => kept::stands(book, here, letters),
    };
    let Some(stands) = stands else {
        let gone = format!(
            "what was kept under {} on {here} was let go meanwhile\n",
            of.name
        );
        let _ = ran.send(Ran::Err(STANDARD.encode(gone))).await;
        let _ = ran.send(Ran::Exited(laid::NOT_KEPT)).await;
        return;
    };
    if of.output {
        if laid::tell_said(book, letters, ran).await.is_err() {
            return;
        }
        if let Some(cut) = stands.cut_bytes {
            let cut = format!("mycelium: {cut} bytes of what it said first are kept no longer\n");
            let _ = ran.send(Ran::Err(STANDARD.encode(cut))).await;
        }
    } else {
        let _ = ran.send(says(&stands)).await;
    }
    let waited = of.within.is_some() && stands.state == "runs";
    let code = if waited {
        laid::ASK_AGAIN
    } else {
        kept::code(&stands)
    };
    let _ = ran.send(Ran::Exited(code)).await;
}
