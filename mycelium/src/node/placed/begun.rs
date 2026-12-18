//! The start itself: begun here by this machine's own starter, or
//! asked of another machine through the link reaching it.

use std::borrow::Cow;
use std::time::Duration;

use super::super::{
    AND_HERE, LAUNCHER_REFUSED, MADE_ANSWERED_WITHIN, NO_AGENT_HELD, NO_AGENT_LAUNCHER,
    NO_HOME_TO_START, NO_LAUNCHER_APART, Reopenings, STARTS_NO_SESSIONS, Shared, TREES_ALONE,
    UNFENCED_APART, at_home, before_its_wait, coming_back_here, cut, declaring_at_least, ended,
    fence_of, held_already, held_within, hung_up, kept_fence, moved_on, needs_here,
    needs_its_folder, no_repository, none_joined_lands_here, relayed_within, says_it_fell_home,
    starts_in, starts_the_agent,
};
use super::screened::held_or_run;
use crate::hold;
use crate::hold::start;
use crate::store::Store;
use crate::wire::{By, Reply, Response, Start, Started};

impl<S: Store> Shared<S> {
    /// Asks `machine`, another, to start `asked` through the link reaching
    /// it, as a bare reopening where `reopens` says, which only a node that
    /// judges one is asked. One under a name that may have landed there is
    /// asked there again, as its lead holds it. Its answer is waited on
    /// no longer than `within` ([`relayed_within`]).
    ///
    /// The start of a quest's own trees ([`crate::carry::lays`])
    /// that a carry this node carries on asks is asked of no link
    /// where the carry asked a start before it and none it asked
    /// began anywhere ([`CarryStarts::none_left`]): it is refused
    /// here and counted as begun nowhere ([`TREES_ALONE`]), so the
    /// carry still reads as one of which nothing left. Placement
    /// weighs such trees as any start first, and refuses them a
    /// machine this node counts full in its own words
    /// ([`Self::counts_arriving`]). Until 11 December 2026 trees it
    /// placed went to the link, and a room that had refused the
    /// session before it began it still began the trees, which
    /// take no session's room there: a start of the carry had then
    /// begun, and the session stayed closed here and started
    /// nowhere.
    pub(in crate::node) async fn asked_there(
        &self,
        machine: &str,
        asked: Start,
        reopens: bool,
        within: Duration,
    ) -> Reply {
        self.asker_stands(&asked, machine)?;
        if let Some(starts) = (self.carry_starts.as_ref()).filter(|starts| starts.none_left())
            && crate::carry::lays(&asked.command).is_some()
        {
            starts.left_alone();
            return Err(TREES_ALONE.to_owned());
        }
        let (there, folder) = (asked.once.clone(), asked.folder.clone());
        let answered = if reopens {
            self.asks.reopen_within(machine, asked, within).await
        } else {
            self.asks.ask_within(machine, asked, within).await
        };
        self.start_went(&answered, machine, folder.as_deref());
        answered.unwrap_or_else(|unsent| {
            if unsent.sent {
                self.keep_unanswered();
            }
            if let Some(there) = there {
                self.onces.unanswered(&there, machine, unsent.sent, reopens);
            }
            Err(unsent.why)
        })
    }

    /// Asks `asked` again of `machine`, where a start under its name went
    /// and wasn't answered, as a reopening there without its asker's
    /// fence where `reopened` says. One that went so goes back only as
    /// such a reopening: one let through without its fence, as `dropped`
    /// says, of a session on that machine, as `reopening` says, so no
    /// other start under its name rides it onto looser ground. Any other
    /// goes again in the fence its first ask was placed in
    /// ([`Self::placed_held`]) for the asker judged `by`, as
    /// [`Self::start_on`] sends it. Its answer is waited on no longer
    /// than what's left of the harness's wait on the ask begun `at`.
    pub(in crate::node) async fn asked_again(
        &self,
        (machine, by): (String, By),
        (reopened, dropped): (bool, bool),
        reopening: Option<&(String, String)>,
        asked: Start,
        at: i64,
    ) -> Reply {
        // The first ask under this name went to a link and was never
        // answered, so it may have been handed on there: whatever
        // this one is answered, a carry counts its start as gone
        // ([`CarryStarts::none_left`]).
        if let Some(starts) = &self.carry_starts {
            starts.sent();
        }
        self.keep_unanswered();
        let unfenced = self.unfenced_asking(by, asked.work.fence).await;
        let fence = starts_in(fence_of(by), held_or_run(unfenced.is_some(), by));
        let within = relayed_within(at, jiff::Timestamp::now().as_millisecond());
        let reopens = dropped && reopening.is_some_and(|(at, _)| *at == machine);
        match (reopened, reopens) {
            (false, _) => self.start_on(machine, asked, (fence, within)).await,
            (true, true) => self.asked_there(&machine, asked, true, within).await,
            (true, false) => {
                if let Some(there) = &asked.once {
                    self.onces.unanswered(there, &machine, true, true);
                }
                Err(format!(
                    "it was asked of {machine} under that name as a reopening let through \
                     without its asker's fence, which hasn't answered, so only a \
                     reopening of a session there, let through without its fence \
                     again, is asked there again under it"
                ))
            }
        }
    }

    /// Refuses `asked`, a client's own start about to begin on
    /// `machine`, by a holder here or by the link reaching it, where
    /// its asker has hung up ([`hung_up::hung_up`]), and says so in the
    /// log. What the refusal gives: nothing would read the answer, and
    /// what ended the asker begins the session by a road of its own,
    /// as the shell does once its ask has waited half a minute, so a
    /// start begun here all the same was a second program on one
    /// session's log (a lead's row of 10 December 2026). One asked
    /// under a name is begun as it was: its asker asks again under
    /// that name and is answered the one that landed ([`once`]). So
    /// is every start no client's connection is kept for, the node's
    /// own, a relay's and a sprout's among them, and every start off
    /// Linux, where the hang-up isn't told.
    pub(in crate::node) fn asker_stands(&self, asked: &Start, machine: &str) -> Result<(), String> {
        if asked.once.is_some() || !hung_up::hung_up() {
            return Ok(());
        }
        // Quoted, since the asker chose it.
        let program = asked.command.first().map_or("", String::as_str);
        said!(
            "a start of {} placed on {machine} begins nothing: its asker hung up before \
             anything began it",
            program.escape_debug()
        );
        Err(format!("{}{}", self.machine, hung_up::BEGAN_NOTHING))
    }

    /// Whether `why` refused a start for its asker's hang-up
    /// ([`Self::asker_stands`]), alone or after one elsewhere that
    /// began nothing: it began nothing wherever it was placed.
    pub(in crate::node) fn asker_hung_up(&self, why: &str) -> bool {
        hung_up::refused(before_its_wait(why), &self.machine, AND_HERE)
    }

    /// Starts `asked` on `machine`: this one by its own starter, another
    /// through the link reaching it. An agent's, placed in `fence`, is
    /// sent declaring at least that fence, so a Mac taking it starts it
    /// within that fence's launcher, as it starts its own here
    /// ([`held_within`]): a declaration only ever raises, so none of it
    /// fences less. Here it starts in `fence` alone, so the person's and
    /// an agent's shown unfenced start as they always have, and an
    /// agent's in a fence starts in it however pi fences here. Another's
    /// answer is waited on no longer than `within`.
    pub(in crate::node) async fn start_on(
        &self,
        machine: String,
        mut asked: Start,
        (fence, within): (Option<crate::declared::Kind>, Duration),
    ) -> Reply {
        if machine != self.machine {
            // A machine made has none of what its starts run with until
            // the first readies it, and on 25 November one standing for
            // ten minutes still took 80 seconds to start a pi.
            let within = if self.was_made(&machine) {
                within.max(MADE_ANSWERED_WITHIN)
            } else {
                within
            };
            asked.work.fence = declaring_at_least(asked.work.fence, fence);
            return self.asked_there(&machine, asked, false, within).await;
        }
        // The word that none ever joined is for the machine a carry
        // takes its session to, so one that lands here says none.
        if asked.none_joined.said() {
            said!("{}", none_joined_lands_here(&asked));
        }
        asked.none_joined = false.into();
        // Held only while it starts here, never as it waited for room or
        // a machine, so a start relayed here meanwhile starts no second
        // pi on it (followup 423). Let go once its start answers, as
        // `relayed` lets go, so one stopped part way holds on.
        let holding = self.hold_while_starting(&asked.command)?;
        // Judged inside that hold, as a relayed start is, so nothing
        // begins between the read of the holders and this start's
        // own: refused, the guard gives its holds back.
        self.begun_here_already(&asked.command)?;
        let held = holding.kept();
        // Only an agent's is placed in a fence on this path: the
        // person's own is placed in none.
        let agents = fence.is_some_and(|kind| kind > crate::declared::Kind::None);
        let started = self.start_here(machine, asked, fence, agents).await;
        self.let_reopenings_go(&held);
        started
    }

    /// Holds each session `command` names, as
    /// [`hold::turn::sessions_named`] finds them, each word it names
    /// them by, and each longer id a word begins ([`Self::hold_begun`]),
    /// as a start relayed here holds them ([`Self::relayed`]), or refuses
    /// where another start holds one already.
    pub(in crate::node) fn hold_while_starting(
        &self,
        command: &[String],
    ) -> Result<Reopenings<'_, S>, String> {
        let sessions = hold::turn::sessions_named(command);
        let words = hold::turn::words_named(command);
        let mut held = Reopenings {
            node: self,
            holds: self.hold_reopenings(&sessions, None, &words)?,
        };
        if !words.is_empty() {
            // Where the carries can't be read, the ids a word begins are
            // found among the sessions and the turns alone.
            let away = self.carried_away().unwrap_or_default();
            held.holds.extend(self.hold_begun(&words, &sessions, away)?);
        }
        Ok(held)
    }

    /// Refuses a start landing here of a session a holder here
    /// resumes already by its command, or one coming back here,
    /// carried or waiting for its turn, in the words a start relayed
    /// here is refused in ([`Self::unclaimed_as_named`]). Each session
    /// `command` names is judged ([`hold::turn::sessions_named`]) by
    /// the holders' records as they stand now, inside the hold its
    /// start took ([`Self::hold_while_starting`]), but for a holder
    /// that moved on from it ([`moved_on`]), told from the sessions
    /// as they were last judged. Only those two of
    /// what a relayed start is held to: one still live or parked here
    /// is refused nothing on this path, since a hand's reopening of a
    /// session whose record went stale, or whose wake was refused,
    /// begins it here (a lead's ruling of 10 December 2026). Where
    /// the carries can't be read, the turns waiting alone say what is
    /// coming back, as that hold reads them. The node's own start
    /// that brings a session back ([`BroughtBack`]) is not held to
    /// that session's coming back: its carry from here is what it
    /// answers, and what asked it has read that carry itself.
    ///
    /// What it gives: a session a window resumes already, whose pi
    /// has yet to say a presence, is never begun a second time by a
    /// start asked of its own machine, the node's own after a boot
    /// among them.
    fn begun_here_already(&self, command: &[String]) -> Result<(), String> {
        let sessions = hold::turn::sessions_named(command);
        if sessions.is_empty() {
            return Ok(());
        }
        let held = hold::held(&self.held);
        let away = self.carried_away().unwrap_or_default();
        let (known, coming_back) = {
            let inner = self.lock();
            let coming_back = ended::coming_back(away, inner.turns.waiting());
            (inner.state.sessions(), coming_back)
        };
        let brought = (self.brings_back.as_deref()).filter(|back| back.command == command);
        for session in &sessions {
            let resumes = |held: &hold::Held| {
                hold::turn::resumes(&held.command, session)
                    && !moved_on(held, session, &known, &self.machine)
            };
            if held.iter().any(resumes) {
                return Err(held_already(session, &self.machine));
            }
            let own = brought.is_some_and(|back| back.session == *session);
            if coming_back.contains(session) && !own {
                return Err(coming_back_here(session, &self.machine));
            }
        }
        Ok(())
    }

    /// The fence a start placed in `fence` starts in here, and whether
    /// this machine raised it: where sessions run apart, one in no fence
    /// runs in the agent fence, whose launcher runs it as their account,
    /// so it ends in a live session rather than run as this node's own
    /// (WCJQSG 926bfe75). Every start, placed or named, arrives here
    /// naming this machine (link/starts.rs), so none is told apart.
    fn raised_apart(
        &self,
        fence: Option<crate::declared::Kind>,
    ) -> (Option<crate::declared::Kind>, bool) {
        use crate::declared::Kind;
        let unfenced = fence.is_none_or(|kind| kind == Kind::None);
        if self.starts_apart && unfenced {
            (Some(Kind::Fence), true)
        } else {
            (fence, false)
        }
    }

    /// Starts `asked` on this machine, by its own starter, in `fence`
    /// alone, so the person's and an agent's shown unfenced start as they
    /// always have, and an agent's in a fence starts in it however pi
    /// fences here. `agents` says an agent asked it: one carrying a
    /// zone that begins at home for want of its folder runs nothing
    /// where no tree is cut for it, as a strict one does
    /// ([`cut::within_as_declared`]), where the person's own, and a
    /// relay taken as theirs, begins where it would have.
    pub(in crate::node) async fn start_here(
        &self,
        machine: String,
        asked: Start,
        fence: Option<crate::declared::Kind>,
        agents: bool,
    ) -> Reply {
        // Its launcher first, so a fence whose launcher is refused starts
        // nothing, whatever else this node lacks. The holder runs each
        // start within it, the first and every one after a park.
        // A node that can't read what it declares runs `pi` within the
        // launcher, so a fence is never loosened for a word it lacks.
        let (fence, raised) = self.raised_apart(fence);
        // Before anything reads its zone, so none is cut for the word
        // that asks for no repository.
        let asked = no_repository::asked_as(asked);
        let declared = crate::declared::kept(&self.declared);
        let agent = at_home::agent_by(declared.as_ref(), &self.realm);
        // A fence that holds no session of the agent's, as this machine
        // declares, starts none: its launcher would refuse it only in
        // the held window, which a start from another machine never
        // reads, so it was answered as started (PUR3W9 40338bb0). The
        // launcher still holds the fence, not this: a declaration that
        // can't be read refuses nothing here and starts as it did.
        if let Some(kind) = fence
            && declared
                .as_ref()
                .is_some_and(|declared| declared.holds_no_agent(kind))
            && starts_the_agent(&asked.command, &agent)
        {
            // One raised from no fence says so, since its caller asked
            // for none.
            return Err(if raised {
                format!("{machine}{LAUNCHER_REFUSED}unfenced: {UNFENCED_APART}{NO_AGENT_HELD}")
            } else {
                format!("{machine}{LAUNCHER_REFUSED}{kind}: {NO_AGENT_HELD}")
            });
        }
        // A Mac whose pi lays its own fence round each command it runs,
        // as its configuration says, leaves pi to fence itself as Linux
        // does, since pi can't reach its own state within the launcher.
        // Where sessions run as an account of their own, only the
        // launcher a machine declares drops a start to it: a pi fencing
        // itself runs as this node's account, which can open its socket.
        // So an agent fence there, the one an agents' machine loosens a
        // relayed start to, starts within that launcher, never by pi alone
        // (D53A5A27). A machine declaring none for it, where sessions run
        // apart, refuses it below rather than start it as its own account.
        // A start held strict, as a lane sprouted there is, goes within its
        // launcher just so. On a Mac pi lifts the agent fence it is told,
        // so placement sends such a Mac no start in that fence that pi
        // would begin alone here ([`super::screened`]).
        let pi_fences_itself = declared
            .as_ref()
            .is_some_and(|declared| declared.pi_fences_itself);
        let dropped = self.starts_apart
            && fence.is_some_and(|kind| kind > crate::declared::Kind::None && self.launches(kind));
        let fences = (self.fences_held && !pi_fences_itself) || dropped;
        // Where sessions run apart and no launcher takes this fence, it
        // would start as this node's own account under pi's fence alone,
        // which may open the node's socket: refused in one line before
        // anything begins (ISXEG8 3b1e6f7f).
        if let Some(kind) =
            fence.filter(|kind| self.starts_apart && !fences && *kind > crate::declared::Kind::None)
        {
            // One raised from no fence says so, since its caller asked
            // for none.
            return Err(if raised {
                format!("{machine}{LAUNCHER_REFUSED}unfenced: {UNFENCED_APART}{NO_AGENT_LAUNCHER}")
            } else {
                format!("{machine}{LAUNCHER_REFUSED}{kind}: {NO_LAUNCHER_APART}")
            });
        }
        // Whether it runs within the launcher this machine declares, which
        // may run it as another account than the node's, and where that
        // is declared, which its holder is told.
        let (mut launched, mut follows) = (false, None);
        let judged = judged_by(&asked.command, pi_fences_itself);
        let within = held_within(fences, fence, (&judged, &agent), |kind| {
            launched = true;
            let (words, read) = self.declared_now(kind, (&machine, raised))?;
            follows = Some(read);
            Ok(words)
        })?;
        // Where sessions run apart, only a launcher runs a start as their
        // account, so one none took would run as this node's own, which
        // holds its link key and every lane here: refused before anything
        // begins (HBZALA 271acb5d), though the raise above leaves none.
        if self.starts_apart && !launched {
            return Err(format!(
                "{machine}{LAUNCHER_REFUSED}{}: {NO_LAUNCHER_APART}",
                fence.unwrap_or(crate::declared::Kind::None)
            ));
        }
        let Some(starter) = self.starter.clone() else {
            return Err(format!("{machine}{STARTS_NO_SESSIONS}"));
        };
        // Where its launcher runs it as another account, a worker's, the
        // folder it names is found under that account's home, since the
        // node's own is closed to it and holds none of its checkouts.
        let theirs = self.launches_home.clone().filter(|_| launched);
        // One begun under that home in a fence this machine didn't
        // raise it to, as a cell's always is, is held to the folder it
        // names ([`needs_here`]).
        let held = theirs.is_some() && !raised;
        let Some(home) = theirs.or_else(std::env::home_dir) else {
            return Err(format!("{machine}{NO_HOME_TO_START}"));
        };
        let cuts = cut::cuts_a_tree(declared.as_ref(), asked.zone.as_deref(), launched);
        // A session this node begins again in the tree it ran in
        // begins in that tree or nowhere.
        let named = self.tree_named(&asked.command, cuts, &machine)?;
        let needs = needs_its_folder(asked.strict, fences, fence, (&judged, &agent));
        let needs = needs_here(needs, (cuts, held), &asked.command);
        // A sprout asked for no repository names a folder of its own,
        // which this node makes before anything stands in it; where a
        // launcher runs it as another account, whose home this node
        // can't write, it names none and begins in that home
        // ([`no_repository`]).
        let theirs = (home.as_path(), self.launches_as.filter(|_| launched));
        let begins = no_repository::named(asked.folder.as_deref(), asked.strict, theirs, &machine)?;
        // One whose own folder its launcher makes begins there, so a
        // fence that won't let it write home is met though the folder
        // can't be named yet.
        let own = cut::within_own(declared.as_ref(), &asked, theirs.1, Vec::new()).1;
        let folder = no_repository::begins_where(begins, needs, (own, cuts), (&home, &machine))?;
        self.holdable(&machine, &folder, launched)?;
        if !cuts {
            says_it_fell_home(&machine, asked.folder.as_deref(), (&folder, &home), agents);
        }
        // One carrying a zone begins in a tree cut for it, where this
        // machine declares how, within the same launcher, each run of it
        // (WCJQSG 3f5ed791). A strict one at home for want of a folder,
        // naming none or one that isn't here, has nowhere else to begin,
        // nor has an agent's: at home it would work in no tree and
        // hold a seat's time (KP0L6A ac362be4).
        let nowhere = (asked.strict || agents) && folder == home;
        // One asked for no repository that a launcher runs as another
        // account has its own folder made there, within that launcher,
        // where this machine declares how ([`cut::within_own`]), and
        // is answered that folder, which its holder can't stand in
        // before it is made; one whose tree is cut begins in the tree,
        // and has none made.
        let launching = (within, launched, theirs.1);
        let (within, tree, own) =
            cut::within_as_declared(declared.as_ref(), (&asked, nowhere), launching, named);
        // Its holder reads the launcher anew as each start begins, and
        // that launcher takes the words that cut a tree, or make a
        // folder of its own, only where they name the program it
        // declares itself: so the holder is told which word that is,
        // to read it with the launcher ([`hold::launcher`]).
        let made = (tree.as_ref(), own.is_some());
        let follows = follows.map(|read| cut::of::told(read, declared.as_ref(), &within, made));
        // Kept as it started, for what a Mac tells of its session's
        // fence: never looser than the start named for itself.
        let kept_in = kept_fence(fence, asked.work.fence, &asked.command);
        // Last of all, so an asker that hung up while this start
        // waited for room or for its turn has no holder begun.
        self.asker_stands(&asked, &machine)?;
        let how = self.held_how(&asked, &machine);
        let within = hold::launcher::Launched { within, follows };
        let command = super::super::worker::laid_before(self, asked.command);
        let told = (within, self.tells_its_realm(command));
        let (held, holder) = (self.holds(starter, folder.clone(), told, how, tree)).await?;
        // Said beside the hold, so what it reads on the worker socket is
        // judged by the fence this node started it in, never by what its
        // session says of itself ([`worker`]).
        let started_in = fence.unwrap_or(crate::declared::Kind::None);
        self.remembers_holder(&held, holder, kept_in).await;
        if let Err(error) = hold::say_fenced(&self.held, &held, started_in) {
            said!(
                "the fence {held} started in couldn't be said beside it, so it reads the realm \
                 as a strict hold does: {error}"
            );
        }
        let attach = start::attach_here(&self.realm, &held);
        Ok(Response::Started(Box::new(Started {
            // As it stands beside the hold, so the answer says the
            // fence this node judges the hold by, and none where it
            // couldn't be said there.
            fence: hold::fenced_in(&self.held, &held),
            folder: own.map_or(folder, |own| home.join(own)),
            // Said only of a launcher that runs it as another account,
            // under whose home its folder was found: where it then
            // begins, this node can't read.
            launched: launched && self.launches_home.is_some(),
            tree: self.tree_said(&held),
            ..Started::held_on(machine, held, attach)
        })))
    }

    /// How the holder is to hold `asked` on `machine`: whether it
    /// enters its folder exactly as it was judged, as it does a
    /// sprout's, which was judged within its asker's tree, which the
    /// asker writes; whether a carry brings its session in saying none
    /// joined it; and the id of its hold, which the book of starts
    /// makes, keeping a word of a carried session's arrival before any
    /// holder is asked under that id ([`super::super::starts::Starts::mints`]).
    fn held_how(&self, asked: &Start, machine: &str) -> (bool, bool, String) {
        let vouched = self.vouched.as_ref();
        let exactly = vouched.is_some_and(|vouched| vouched.sprouted_from.is_some());
        let held = self.starts.mints(asked, machine);
        (exactly, asked.none_joined.said(), held)
    }

    /// The launcher this machine declares for the fence `kind` now, and
    /// where it is declared, which the holder of a hold begun within it
    /// is told, so each start of its program runs within the one
    /// declared by then ([`hold::launcher`]).
    ///
    /// # Errors
    ///
    /// Why `machine`, this one, starts nothing within it, said as a
    /// start `raised` from no fence is where it was.
    fn declared_now(
        &self,
        kind: crate::declared::Kind,
        (machine, raised): (&str, bool),
    ) -> Result<(Vec<String>, hold::launcher::Follows), String> {
        hold::launcher::Follows::read(&self.declared, kind, &self.runs.declarers).map_err(|why| {
            if raised {
                format!("{machine}{LAUNCHER_REFUSED}unfenced: {UNFENCED_APART}{why}")
            } else {
                format!("{machine}{LAUNCHER_REFUSED}{kind}: {why}")
            }
        })
    }
}

/// The command a start of `command` is judged by, for whether pi
/// fences itself in it ([`held_within`]) and what it then needs of
/// its folder ([`needs_its_folder`]): pi named bare for a sprout's
/// own command, word for word ([`crate::sprout::is_a_sprouts`]), on a
/// machine that declares pi fences itself, and `command` as it stands
/// otherwise. A sprout's command is this node's own words round a new
/// pi: its guard, the first words it is told, its seed, and at most
/// the words and the model a sprout sets, none of which loads code
/// into pi or points it at a session. Within the launcher of such a
/// machine its login shell reads no profile of the home, so it found
/// no pi and began nothing, and a pi begun there couldn't reach its
/// own state. Every other machine judges a sprout's command as it
/// stands, so it begins within its launcher there.
pub(super) fn judged_by(command: &[String], pi_fences_itself: bool) -> Cow<'_, [String]> {
    if pi_fences_itself && crate::sprout::is_a_sprouts(command) {
        Cow::Owned(vec!["pi".to_owned()])
    } else {
        Cow::Borrowed(command)
    }
}
