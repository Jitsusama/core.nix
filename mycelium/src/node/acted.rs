//! A named act asked of this node ([`crate::acts`]): judged, sent and
//! kept as a run is, and run as no run is. Between nodes an act is a
//! run that names no command and says its act
//! ([`crate::wire::Run::act`]), so it goes by the run's own road: who
//! asks is judged as a run's asker is, another machine's is carried
//! over the link that reaches it as a run is, and it answers and is
//! kept in the record of runs as one. It forks from a run in two
//! places alone. It is never placed: it runs on the machine it names
//! or nowhere, counts for no cores and has no machine made for it.
//! And on the machine that runs it nothing of the asker's is read:
//! no folder, quest, need or fence of theirs, no launcher and no
//! shell, only the words this machine declares for the name
//! ([`crate::acts::asked`]), run as the node's own account
//! ([`crate::run::declared`]). An act whose row says so takes one
//! word of its asker's and is fed its asker's input, each held to
//! what that row names ([`crate::acts::takes`],
//! [`crate::acts::input`]): the input comes by the lines after its
//! ask, as a fed run's does ([`super::run_asked`]).
//!
//! The declaration is the grant: whoever a run is taken from may ask
//! a declared act, since no word of theirs reaches what runs. One act
//! of a name runs here at a time, and no sooner after the last than
//! this machine declares for it ([`crate::acts::Going`]).
//!
//! One road more is a worker's this node dialled. Its session has
//! one link, to this machine, so an act it asks of the one other
//! machine it names is handed on over this node's link to that
//! machine, which runs it as it declares or refuses it in its own
//! words. It counts among the runs this machine takes for that
//! worker ([`super::run_dialled`]), and the record here keeps it
//! from the worker, on the machine named. This is the counted road
//! through the machine that made a worker, taken where the worker
//! can name the machine no other way, and no more: an act from any
//! other machine runs here or nowhere.
//!
//! Where no person works a node takes every asker for an agent, a
//! link's end too, so an act from another machine than its maker's
//! runs only where this machine's end of the link let it and marked
//! it so ([`Run::proven`]), as a run a machine beside asks is marked.
//! The mark is believed, and the act weighed, as that run is
//! ([`super::run_beside`]), but for the hypha, which an act names
//! none of: a hypha ties what a run brings to a place the two
//! machines share, and an act brings of its asker's only the one
//! word its row says it takes, judged by this machine as for any
//! asker. It runs only where its row says a machine beside may ask
//! it ([`crate::acts::beside`]). It is counted among that machine's
//! runs and held to their bounds, and the log says so as it begins.
//! Where a person works nothing of this is read.
//!
//! An act whose row says it hands a file has that file sent to the
//! machine that asked, by the bulk road ([`handed`]). An act whose
//! row holds it to the person's line runs only for a session this
//! node saw them write to ([`typed_within`]), and no oftener for
//! one such line than its row says ([`most_a_line`]).

mod handed;
mod most_a_line;
mod typed_within;

use tokio::sync::mpsc;

use super::{GoingBeside, Shared, refused, run_asked, run_beside};
use crate::declared::Kind;
use crate::placement::Need;
use crate::record::Session;
use crate::run::fed::Pieces;
use crate::store::Store;
use crate::wire::{Act, By, Ran, Request, Run};
use crate::{acts, run};

/// What every node refuses a run that names no command with, before
/// anything runs: what a node from before named acts answers one,
/// having read past the word that says the run is an act.
pub(super) const NAMES_NO_COMMAND: &str = run::fed::NAMES_NO_COMMAND;

/// What an asker reads in place of `machine`'s refusal of a run with
/// no command, where what it asked was an act: that machine's node,
/// or a link's end on the way to it, is from before the word. No ask
/// mends that, so it says what would, whose that is to bring about,
/// and who is told.
fn older(machine: &str) -> String {
    format!(
        "{machine}'s node is from before named acts, so nothing ran there. What mends it \
         is a build of mycelium there that has them, which is for whoever keeps \
         {machine} to bring about. No ask runs an act there until then: {}",
        acts::TELLS
    )
}

/// What refuses the act `name` whose run names no machine, or
/// several: an act is never placed, so it ends with the ask that
/// names one. The name passed for one ([`acts::named`]) before this
/// is said, so it holds nothing of its asker's making.
fn names_no_one_machine(name: &str) -> String {
    format!(
        "an act names the one machine it runs on, and this ask for {name} names none or \
         several: ask it as `mycelium act NAME --on MACHINE`"
    )
}

/// Who asks an act, as a refusal and the record say it: the cell's
/// address the asking node proved, else the person where that node
/// judged the person asks, else an agent no session was proved for.
fn who(asker: Option<&str>, by: By) -> String {
    match (asker, by) {
        (Some(address), _) => address.to_owned(),
        (None, By::Person) => "the person".to_owned(),
        (None, By::Agent(_)) => "an agent no session was proved for".to_owned(),
    }
}

/// Who asks an act and what comes with the ask, as this node judged
/// and counted them before the act runs here or is sent on.
struct Asking {
    /// The address of the session that asks, where one was proved,
    /// and who this node judged asks.
    who: (Option<String>, By),
    /// The session this node itself proved asks, where it was asked
    /// here: what the judge of what leaves this machine is asked of.
    session: Option<String>,
    /// How many bytes its ask said follow, and its input as it
    /// comes, each where it is fed.
    fed: (Option<u64>, Option<Pieces>),
    /// Its count among the runs of a worker this node dialled,
    /// where one asked it, held until the act ends.
    lent: Option<GoingBeside>,
    /// Its count among the runs of a machine beside this one, where
    /// its link's end let that machine ask it, held until it ends.
    beside: Option<GoingBeside>,
}

/// What `said`, an act asked of `machine` over a link, says, as its
/// asker hears it: all of it as it comes, but for the one refusal a
/// node from before named acts makes of it ([`NAMES_NO_COMMAND`]),
/// said as what it is, `older` ([`older`]). Dropping what this
/// answers lets the act go there. It holds `handed`, the act's count
/// as a run handed on to that machine, and with it its count among
/// the runs of a worker this node dialled where one asked it, until
/// the act says how it ended, says no more, or its asker lets go. A
/// run at a commit is heard so too, which a node from before its
/// word refuses alike ([`super::run_at_commit::heard_from`]). And
/// what a node from before an act's input refuses a fed act with is
/// said as that ([`acts::input::older`]).
pub(super) fn heard_from<H: Send + 'static>(
    mut said: mpsc::Receiver<Ran>,
    machine: &str,
    older: String,
    handed: H,
) -> mpsc::Receiver<Ran> {
    let (ran, heard) = mpsc::channel(run::BACKLOG);
    let unread = format!("{machine} refused the run: {NAMES_NO_COMMAND}");
    let unfed = (acts::input::unfed_by(machine), acts::input::older(machine));
    tokio::spawn(async move {
        let _handed = handed;
        loop {
            let next = tokio::select! {
                next = said.recv() => next,
                () = ran.closed() => return,
            };
            let next = match next {
                Some(Ran::Failed(why)) if why == unread => Ran::Failed(older.clone()),
                Some(Ran::Failed(why)) if why == unfed.0 => Ran::Failed(unfed.1.clone()),
                Some(next) => next,
                None => return,
            };
            let ends = next.ends();
            if ran.send(next).await.is_err() || ends {
                return;
            }
        }
    });
    heard
}

/// What the act `name` says, from `said`, as it begins: where it is
/// counted `beside`, among the runs of a machine beside this one, it
/// is one taken, the log names it and that machine once, and what it
/// says is handed on only within what such a machine's run may say
/// and how long it may go ([`run_beside::bounded`]). Any other says
/// what it says.
fn as_a_machine_besides(
    name: &str,
    beside: Option<&GoingBeside>,
    said: mpsc::Receiver<Ran>,
) -> mpsc::Receiver<Ran> {
    let Some(beside) = beside else {
        return said;
    };
    beside.began();
    said!(
        "the act {name} runs for {}, a machine beside this one, counted among its runs and \
         held to their bounds",
        beside.from
    );
    run_beside::bounded(said)
}

/// `request` as the node takes it: an act as the run it is between
/// nodes ([`crate::wire::Act::run`]), so one road serves both, and
/// every other ask as it was.
pub(super) fn as_its_run(request: Request) -> Request {
    match request {
        Request::Act(act) => Request::Run(act.run()),
        other => other,
    }
}

impl<S: Store> Shared<S> {
    /// Runs the act `asked` is ([`Run::act`]) on the machine it names,
    /// answering where, and what it says as it goes, or why it doesn't
    /// run: this machine runs the words it declares for the name,
    /// another is asked through the link reaching it, as for a run.
    /// One asked from another machine runs here, where its link's end
    /// pinned it, but for one a worker this node dialled asks of one
    /// other machine, which is handed on to it
    /// ([`Self::act_runs_on`]). It is kept in the record of runs on
    /// each machine, by its name, with who asked it and from where,
    /// and one handed on says which worker it is handed on for
    /// ([`super::run_dialled::where_asked`]). One that says it is
    /// fed ([`Run::fed`]) is fed `input` on the machine that runs
    /// it, and kept with its count as a fed run is
    /// ([`run_asked::noted`]). One a machine beside asked, where no
    /// person works, runs on its link's end's mark
    /// ([`Self::act_taken_from`]).
    pub(super) async fn act(
        &self,
        mut asked: Run,
        input: Option<run_asked::Input>,
    ) -> Result<(String, mpsc::Receiver<Ran>), String> {
        let Some(act) = asked.act.as_deref().cloned() else {
            return Err("this run is no act: it says none".to_owned());
        };
        let (name, cell, with) = (act.name, act.asker, act.with);
        let fed = asked.fed.as_deref().map(|fed| fed.bytes);
        // An act runs its machine's own words, so it is no stranger's
        // code: which was meant isn't this node's to choose.
        if asked.stranger.is_strangers() {
            let named = run::stranger::named(&asked.work.needs).unwrap_or(&self.machine);
            let why = run::stranger::no_act(named);
            refused(&why);
            return Err(why);
        }
        if !asked.command.is_empty() {
            refused(acts::NAMES_A_COMMAND);
            return Err(acts::NAMES_A_COMMAND.to_owned());
        }
        if !acts::named(&name) {
            refused(acts::UNNAMED);
            return Err(acts::UNNAMED.to_owned());
        }
        let (judged, mut sessions) = self.judged().await?;
        let (judged, kept) = self.run_taken(&mut asked, judged, &sessions);
        let beside = self.act_taken_from(&asked, (judged, kept), &sessions)?;
        self.keeps_its_word(&asked, judged, (with.as_deref(), fed))?;
        // A worker's this node dialled is counted as its run is, and
        // a strictly fenced agent's whatever it said.
        let lent =
            (self.takes_its_workers_act(&mut asked, judged)).inspect_err(|why| refused(why))?;
        // Who asks is this node's word where it was asked here, and
        // the asking node's where a link carried it: never the asker's.
        // Here it is the session the kernel and pi's records prove of
        // the asking process, as a run is told its session, and never
        // the one that process claims: below a host of several
        // sessions a command names any of them its own. A carried one
        // is kept only in an address's shape, so another machine puts
        // no sentence of its own in this one's record or refusals.
        let by = judged.max(asked.by.unwrap_or(By::Person));
        let (session, cell) = match &asked.from {
            Some(_) => (None, cell.filter(|said| acts::asker_said(said))),
            None => self.asks_here(&mut sessions).await.unzip(),
        };
        let dialled = lent.is_some();
        let on = (self.act_runs_on(&asked, &name, dialled)).inspect_err(|why| refused(why))?;
        let from = asked.from.clone().unwrap_or_else(|| self.machine.clone());
        let began = jiff::Timestamp::now().as_nanosecond();
        let id = format!("{}.{began}", self.machine);
        let mut started = serde_json::json!({
            "run": id,
            "at": jiff::Timestamp::now().to_string(),
            "by": by,
            "sessions": sessions,
            "from": from,
            "on": on,
            "act": name,
            "asker": who(cell.as_deref(), by),
        });
        // Where the machine it came from says it was asked is kept
        // beside that machine, and a worker's handed on names it.
        super::run_dialled::where_asked(&mut asked, dialled, &mut started);
        let (pieces, taken) = run_asked::noted(input, &mut started);
        let asking = Asking {
            who: (cell, by),
            session,
            fed: (fed, pieces),
            lent,
            beside,
        };
        let said = if on == self.machine {
            self.act_here((&name, with), asked.from.as_deref(), asking, &mut started)?
        } else {
            // What crosses the link is made of the name, its word,
            // the bytes it is fed and the machine alone, so nothing a
            // run said beside its act, as a quest, steers the link
            // either, but for the worker it is handed on for, which
            // this node says.
            let act = Act {
                name,
                on: on.clone(),
                with,
                fed,
            };
            let from = (asked.from.as_deref(), asked.asked_on.take());
            self.act_afar(act, from, asking).await?
        };
        if dialled {
            // Taken, as a worker's run is once its place was counted
            // and it begins.
            self.lock().beside.began();
        }
        run::journal(&self.runs.journal, &started);
        let let_go = self.stopped.let_go();
        let said = run::journaled(self.runs.journal.clone(), (id, taken), said, let_go);
        Ok((on, said))
    }

    /// Runs the act `name`, which this machine declares, for the
    /// `asking` its node judged, handing it the word it was asked
    /// `with` and feeding it its input where it is fed, and answers
    /// what it says as it goes. Its row judges the word and the
    /// bytes its ask says follow, each before anything runs, and
    /// the words it runs are kept in `started`, with when this node
    /// saw the line of the person's that let it, where one did.
    ///
    /// # Errors
    ///
    /// Where this machine declares no such act, its row lets no
    /// machine beside ask it and one did, its row lets it run
    /// for another hypha or for a session the person wrote to and
    /// this is none, refuses the word or the input, its line let as
    /// many run as its row says, or one of that name runs now or
    /// ended too lately, each in its own words; where it says it is
    /// fed and came with no input; and where its row says it hands a
    /// file that could reach nobody `from` the machine a link's end
    /// said.
    fn act_here(
        &self,
        (name, with): (&str, Option<String>),
        from: Option<&str>,
        asking: Asking,
        started: &mut serde_json::Value,
    ) -> Result<mpsc::Receiver<Ran>, String> {
        let ((cell, by), (fed, pieces)) = (asking.who, asking.fed);
        let declarers = &self.runs.declarers;
        let declared = acts::asked(&self.declared, name, declarers, &self.machine)
            .inspect_err(|why| refused(why))?;
        // Counted as a machine beside's, so its row says whether
        // such a machine may ask it at all.
        if let Some(beside) = asking.beside.as_ref() {
            acts::beside::lets(&self.machine, name, declared.beside, &beside.from)
                .inspect_err(|why| refused(why))?;
        }
        (self.lets_its_hypha(&declared, name, (cell.as_deref(), by), started))
            .inspect_err(|why| refused(why))?;
        let dialled = asking.lent.is_some();
        // Where a line of the person's let it, the record keeps when
        // this node saw that line.
        self.lets_its_line(&declared, name, (cell.as_deref(), by), (started, dialled))?;
        // Judged before anything runs, by the machine whose row
        // names what its word may be, and handed on as the last.
        let takes = declared.takes.as_ref();
        (acts::takes::held(&self.machine, name, takes, with.as_deref()))
            .and_then(|()| acts::input::held(&self.machine, name, takes, fed))
            .inspect_err(|why| refused(why))?;
        if let Some(unmatched) = run::fed::Unmatched::of(fed.is_some(), pieces.is_some()) {
            return Err(unmatched.refused(&self.machine));
        }
        let (mut words, apart) = (declared.runs, declared.apart_s);
        words.extend(with);
        // Where its file goes is settled before it is held as
        // running, so one that could reach nobody holds nothing.
        let handing = (declared.hands)
            .then(|| self.hands(name, (from, cell.as_deref()), started))
            .transpose()
            .inspect_err(|why| refused(why))?;
        // Held as running only where its line lets one run more,
        // and counted against that line as it begins.
        let most = (declared.most_a_line, declared.typed_within_s);
        let line = most_a_line::Counted::of(most, name, cell.as_deref(), started);
        let held = self.begins_one(line.as_ref(), name, &who(cell.as_deref(), by), apart)?;
        started["command"] = serde_json::json!(run::kept_command(&words));
        let (ran, said) = mpsc::channel(run::BACKLOG);
        let counted = (asking.lent, asking.beside);
        let said = as_a_machine_besides(name, counted.1.as_ref(), said);
        tokio::spawn(async move {
            match handing {
                Some(handing) => handing.ran(words, pieces, ran).await,
                None => run::fed::declared(words, None, pieces, ran).await,
            }
            drop((held, counted));
        });
        Ok(said)
    }

    /// Takes the act `asked` is as one a machine beside this one
    /// asked, where no person works and this machine's end of the
    /// link marked it as let ([`Run::proven`]) and not as let on a
    /// machine's word of which one made it ([`Run::made_alike`]),
    /// which an end says of no act: the mark believed, the act
    /// weighed and counted among that machine's runs for as long as
    /// what this answers is held, all as a run so marked is
    /// ([`Shared::goes_beside`]). Nothing of any other act, and
    /// nothing where a person works: a link's end is judged the
    /// person's there, and what it hands on runs as it did.
    ///
    /// # Errors
    ///
    /// As a run so marked is refused, in its words: where the mark
    /// isn't believed of this asker, the act says what an end hands
    /// on of none, or as many already go as are run at once. And of
    /// any other, where it came from another machine and its asker
    /// was `judged` an agent's, as for a run: only this node's link
    /// to another machine says an ask came from there, and it asks
    /// as no agent.
    fn act_taken_from(
        &self,
        asked: &Run,
        (judged, kept): (By, bool),
        claims: &[String],
    ) -> Result<Option<GoingBeside>, String> {
        let marked = self.processes.is_unattended() && asked.proven && !asked.made_alike;
        let beside = if marked {
            self.goes_beside(asked, (judged, kept), claims)
        } else {
            Ok(None)
        };
        let elsewhere = asked.from.is_some() && matches!(judged, By::Agent(_));
        let taken = beside.and_then(|beside| match beside {
            None if elsewhere => Err(self.runs_nothing_from_elsewhere(judged, kept)),
            taken => Ok(taken),
        });
        taken.inspect_err(|why| refused(why))
    }

    /// Asks the machine `act` names to run it, through the link
    /// reaching it, for the `asking` this node judged: asked `from`
    /// the machine a link's end said, and where that machine says it
    /// was asked, where one did. It crosses saying who this node
    /// judged asks, and is counted as handed on before its machine
    /// answers, as a run is, so a machine it is on its way to isn't
    /// let go. Its input, where it is fed, crosses a piece at a time
    /// as a fed run's does, once the one judge of what leaves this
    /// machine lets it ([`Shared::run_may_leave`]).
    ///
    /// # Errors
    ///
    /// The judge's refusal of its input ([`acts::input::stays`]),
    /// with nothing said to any link, or why the link takes no run
    /// now.
    async fn act_afar(
        &self,
        act: Act,
        (from, asked_on): (Option<&str>, Option<Box<Box<str>>>),
        asking: Asking,
    ) -> Result<mpsc::Receiver<Ran>, String> {
        let ((cell, by), (fed, pieces)) = (asking.who, asking.fed);
        let on = act.on.clone();
        if fed.is_some() {
            (self.run_may_leave((by, from), asking.session.as_deref(), &on))
                .map_err(|_| acts::input::stays(&self.machine, &on))
                .inspect_err(|why| refused(why))?;
        }
        let mut sent = act.run();
        sent.by = Some(by);
        sent.asked_on = asked_on;
        if let Some(act) = sent.act.as_mut() {
            act.asker = cell;
        }
        let handed = (self.demand.running_on(&on), asking.lent);
        let said = run_asked::afar(&self.asks, (&on, &self.machine), sent, pieces).await?;
        Ok(heard_from(said, &on, older(&on), handed))
    }

    /// Refuses the word an act is asked `with`, or the input it
    /// says it is `fed`, where it goes no further, here or over a
    /// link: the word is in no shape one has
    /// ([`acts::takes::worded`]), or this node itself `judged` who
    /// asks strictly fenced. Such an asker reads what is not the
    /// person's, and an act that takes a word reads the person's own
    /// for whoever asks, as one that is fed acts with its input as
    /// the person, so the node that judges the asker holds them
    /// apart, where the harness alone did. An ask a link carried
    /// here was judged where it was asked, and one the node asks
    /// for a worker's session by its worker socket, which lets no
    /// strictly fenced hold ask at all. What the word and the input
    /// are held to beyond that is their row's to say.
    fn keeps_its_word(
        &self,
        asked: &Run,
        judged: By,
        (with, fed): (Option<&str>, Option<u64>),
    ) -> Result<(), String> {
        let strict =
            asked.from.is_none() && self.vouched.is_none() && judged == By::Agent(Kind::Strict);
        let why = match (with, fed) {
            (Some(word), _) if !acts::takes::worded(word) => acts::takes::SHAPELESS,
            (Some(_), _) if strict => acts::takes::STRICT_HANDS_NONE,
            (None, Some(_)) if strict => acts::input::STRICT_FEEDS_NONE,
            _ => return Ok(()),
        };
        refused(why);
        Err(why.to_owned())
    }

    /// The address of the session that asks an act asked here, as
    /// this node proves it: the one the kernel and pi's records prove
    /// of the client, or, where the node itself asks, as for an act
    /// its worker socket took ([`super::worker`]), the one it vouches
    /// for, which `sessions` is then made of alone, as the record of
    /// a run it vouches for keeps it. With it, that session itself,
    /// which the judge of what leaves this machine is asked of.
    async fn asks_here(&self, sessions: &mut Vec<String>) -> Option<(String, String)> {
        let session = match &self.vouched {
            Some(vouched) => {
                *sessions = vouched.charged.iter().cloned().collect();
                vouched.charged.clone()
            }
            None => self.session_alone().await.ok(),
        }?;
        let listed = self.lock().state.sessions();
        let address = self.address_of(&listed, &session).to_owned();
        Some((session, address))
    }

    /// Lets the act `name`, which this machine `declared`, run for
    /// who asks it, the session at `cell` asking as `by`, where its
    /// row names the hyphae it runs for ([`acts::hyphae`]): a
    /// session whose hypha is one of them, read of the presence this
    /// node holds of it, by its address and by the machine its
    /// record `started` says it asked from or on, together, so a
    /// session elsewhere of the same address lets nothing. The
    /// person, who is no session, is held to no hypha, and an agent
    /// no session was proved for is of none. A row that names no
    /// hyphae lets anyone.
    ///
    /// # Errors
    ///
    /// Where that session is of another hypha, or this node holds
    /// none of it, in the words that name both ([`acts::hyphae::lets`]).
    fn lets_its_hypha(
        &self,
        declared: &acts::Act,
        name: &str,
        (cell, by): (Option<&str>, By),
        started: &serde_json::Value,
    ) -> Result<(), String> {
        let Some(named) = declared.hyphae.as_deref() else {
            return Ok(());
        };
        if cell.is_none() && by == By::Person {
            return Ok(());
        }
        let on = [&started["from"], &started["asked_on"]].map(serde_json::Value::as_str);
        let theirs = cell.and_then(|address| {
            let node = self.lock();
            let mut held = node.state.each_session();
            let asks = |one: &&Session| one.address == address && on.contains(&Some(&*one.machine));
            held.find(asks).and_then(|one| one.quest.clone())
        });
        acts::hyphae::lets(&self.machine, name, named, theirs.as_deref())
    }

    /// The machine the act `asked` is, by its `name`, runs on: this
    /// one where a link's end brought it here, which pins it, but
    /// for one a worker this node `dialled` asks that names one
    /// machine, which is the machine it runs on; else the one
    /// machine it names, since an act is never placed.
    fn act_runs_on(&self, asked: &Run, name: &str, dialled: bool) -> Result<String, String> {
        let mut named = asked.work.needs.iter().filter_map(|need| match need {
            Need::Machine(name) => Some(name),
            _ => None,
        });
        let one = match (named.next(), named.next()) {
            (Some(one), None) => Some(one.clone()),
            _ => None,
        };
        if asked.from.is_some() {
            return Ok(one
                .filter(|_| dialled)
                .unwrap_or_else(|| self.machine.clone()));
        }
        one.ok_or_else(|| names_no_one_machine(name))
    }
}
