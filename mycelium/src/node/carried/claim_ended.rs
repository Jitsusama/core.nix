//! The end of a claim: what the node of the machine a session left
//! does of the copy it holds, once a carry of a parked session went
//! through and the machine it went to lists the session.
//!
//! A parked session is carried with no program started: its node
//! claims the parked hold it lies in, packs it there, and the
//! machine it goes to starts it parked. The copy here is then a
//! parked hold under a claim, the presence this node kept for it,
//! and whatever was said to the session meanwhile, which lies unread
//! in its inbox here. [`Shared::claim_ended`] ends each, in an order
//! that leaves nothing said to the session behind and starts no
//! program of it here:
//!
//! 1. the presence this node kept for the parked hold is let go, so
//!    the list has the session where it went alone, and no link's
//!    end writes another steer for it here;
//! 2. each steer unread in its inbox here is sent on ([`swept`]);
//! 3. the hold is given the program that settles the carry as what
//!    it starts next, with a wake beside it, and only then
//! 4. the claim is lifted, so the holder's one start is that
//!    program, whatever came to wake the hold under the claim, and
//!    never the program it held: it takes away the marker of the
//!    session's park and exits, which ends the hold;
//! 5. once the hold has ended, the inbox is swept again, for what
//!    reached it while that program ran.
//!
//! Its command names the session it settles by no word a hold reads a
//! session by ([`crate::node::ended::sessions_held`]), so a holder
//! that can't start it falls back to no command of that session, and
//! the node reads its end as no session lost. Where the claim's mark
//! says when the claim was made, the command says it after
//! `--claimed-at`, so the program takes away only a park made at or
//! before it and reads which park that is from no file a session's
//! account writes. A mark that says nothing of it, or what reads as
//! no time, has the command say none, which the log says: no time is
//! guessed from the file or the clock. The node reads how the
//! hold went from what its holder keeps, as the folder of holds
//! changes, and by no clock: where the holder kept that it couldn't
//! start it, where the record says a program ran in it under the
//! claim, or where its holder doesn't run, the node ends the hold
//! itself and says so. One that exits 1 or 64 has left the park's
//! marker, which the log says.
//!
//! It acts only where the mark of this very carry's claim stands on
//! the hold: a carry that failed has had its mark lifted and moved
//! nothing, so nothing is let go, sent or named for it.

use std::collections::HashSet;
use std::path::Path;

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher as _};
use tokio::sync::mpsc;

use super::super::Shared;
use super::super::worker::left_claimed::LetGo;
use crate::carry::kept::Kept;
use crate::hold::holder::claimed;
use crate::hold::outcome::unstarted::{self, Failed, Named, Unstarted};
use crate::hold::outcome::{self, Outcome};
use crate::store::Store;

pub(in crate::node) mod swept;

/// What a carry's kept line says of the session it took from a
/// parked hold here.
#[derive(Debug, Clone)]
struct Left {
    /// The session, by its id.
    session: String,
    /// The address its inbox is named by, in capitals.
    address: String,
    /// The hypha it works on.
    quest: String,
    /// The machine it went to.
    to: String,
    /// The hold it lay parked in here.
    held: String,
    /// When this node made the claim on that hold, as the claim's
    /// mark says it and only where that reads as a time; else what
    /// the log says of the mark ([`claimed_at`]).
    claimed_at: Result<String, &'static str>,
}

/// Whether `said` reads as when a claim was made, which the program
/// that settles a carry is given as a word of its own: an RFC 3339
/// time in printed ASCII, opening with no `-`, which that program
/// would read a flag by.
fn is_a_time(said: &str) -> bool {
    let printed = said.bytes().all(|byte| byte.is_ascii_graphic());
    printed && !said.starts_with('-') && said.parse::<jiff::Timestamp>().is_ok()
}

/// When a claim was made, as its mark says `at`; else what the log
/// says of a mark that names the program no time.
fn claimed_at(at: Option<String>) -> Result<String, &'static str> {
    match at {
        Some(at) if is_a_time(&at) => Ok(at),
        Some(_) => Err(
            "says, for when it was laid, what reads as no time, so the program \
                        that settles its carry is given none",
        ),
        None => Err(
            "says nothing of when it was laid, so the program that settles its \
                     carry is given no time",
        ),
    }
}

impl Left {
    /// What `carry` says it left in `holds`, the folder of holds,
    /// with what the mark of its claim there says of when it was
    /// made.
    ///
    /// # Errors
    ///
    /// Why it ends no claim: its line names no session, address,
    /// hypha, machine or hold a claim's end can act on, or the mark
    /// of its own claim doesn't stand on that hold.
    fn read(carry: &Kept, holds: &Path) -> Result<Self, String> {
        let said = |name: &str| {
            let said = carry.said(name);
            // A value that opens as a flag would be read as one by
            // the program the hold is given.
            (!said.is_empty() && !said.starts_with('-'))
                .then(|| said.to_owned())
                .ok_or_else(|| format!("its kept line names no {name} a claim's end goes by"))
        };
        let mut left = Self {
            session: said("session")?,
            address: said("address")?.to_ascii_uppercase(),
            quest: said("quest")?,
            to: said("to")?,
            held: said("held")?,
            claimed_at: claimed_at(None),
        };
        if !left
            .address
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric())
        {
            return Err("its kept line names no address a steer reaches".to_owned());
        }
        if !crate::hold::is_an_id(&left.held) {
            return Err("its kept line names no hold".to_owned());
        }
        if !claimed::stands(holds, &left.held) {
            return Err(format!("no claim stands on its hold {}", left.held));
        }
        match claimed::laid(holds, &left.held) {
            Some(claim) if claim.carry == carry.id => {
                left.claimed_at = claimed_at(claim.at);
                Ok(left)
            }
            Some(_) => Err(format!(
                "the claim on its hold {} is another carry's",
                left.held
            )),
            None => Err(format!("the claim on its hold {} can't be read", left.held)),
        }
    }

    /// The command its hold starts next: the program that settles
    /// the carry in the hold the session left, naming the session
    /// whose park's marker it takes away and, where the claim's mark
    /// says it, when the claim was made, so the program takes away
    /// only a park made at or before that.
    fn settled_by(&self) -> Vec<String> {
        let claimed = self.claimed_at.as_deref().ok();
        let at = claimed.into_iter().flat_map(|at| ["--claimed-at", at]);
        let settles = [
            crate::carry::PI_CARRY,
            "settle",
            &self.quest,
            "--retire",
            &self.session,
        ];
        (settles.into_iter().chain(at)).map(str::to_owned).collect()
    }
}

/// What tells that something of one hold changed, and what its
/// holder had kept that it couldn't start before the hold was named
/// its word.
struct Watch {
    /// The watch of the folder of holds, which lasts as this does.
    _watcher: RecommendedWatcher,
    /// Told at each change to a file of that hold.
    changed: mpsc::UnboundedReceiver<()>,
    /// What its holder couldn't start before, which is no word of
    /// this end's.
    before: Option<Unstarted>,
}

impl Watch {
    /// Watches the files of the hold `id` in `dir`, the folder of
    /// holds.
    fn of(dir: &Path, id: &str) -> notify::Result<Self> {
        let (tell, changed) = mpsc::unbounded_channel();
        let its = [format!("{id}."), format!(".{id}.")];
        let of_it = move |event: &Event| {
            let mut names = (event.paths.iter()).filter_map(|path| path.file_name()?.to_str());
            event.need_rescan() || names.any(|name| its.iter().any(|it| name.starts_with(it)))
        };
        let mut watcher = crate::watching::watcher(move |event: notify::Result<Event>| {
            // Events missed may have been its own.
            let changed = match &event {
                Ok(event) => of_it(event),
                Err(_) => true,
            };
            if changed {
                // Nothing hears once the hold's end was read.
                let _ = tell.send(());
            }
        })?;
        watcher.watch(dir, RecursiveMode::NonRecursive)?;
        Ok(Self {
            _watcher: watcher,
            changed,
            before: unstarted::read(dir, id),
        })
    }
}

/// How a hold given the program that settles its carry stands, as
/// its files say.
enum Went {
    /// Its holder may yet start that program, or runs it.
    Waits,
    /// Nothing of it lies here: how its program ended, where kept.
    Gone(Option<Outcome>),
    /// Its holder kept that it couldn't start that program.
    Unstarted(Unstarted),
    /// Its record lies here and its holder doesn't run.
    Unheld,
}

impl Went {
    /// Reads how the hold `id` in `dir` stands; `before` is what its
    /// holder couldn't start before it was given that program.
    fn read(dir: &Path, id: &str, before: Option<&Unstarted>) -> Self {
        // What can't be looked for is read again at the next change.
        if !crate::hold::lies(dir, id).unwrap_or(true) {
            return Self::Gone(outcome::read(dir, id).ok().flatten());
        }
        let tried = unstarted::read(dir, id)
            .filter(|tried| Some(tried) != before && tried.named == Some(Named::Next));
        if let Some(tried) = tried {
            return Self::Unstarted(tried);
        }
        let holder = crate::hold::recorded(&dir.join(format!("{id}.json"))).map(|one| one.holder);
        if holder.is_some_and(|holder| crate::receptor::started_at(holder).is_none()) {
            return Self::Unheld;
        }
        Self::Waits
    }
}

impl<S: Store> Shared<S> {
    /// Ends what this node holds of the session `carry` took from a
    /// parked hold here under a claim, once that carry went through
    /// and the machine it went to lists the session: asked by the
    /// carry itself, off the line this node keeps of it and nothing a
    /// session's account writes. It answers once the claim is lifted,
    /// the kept presence let go and the inbox swept before it; the
    /// hold's end and the sweep after it are waited on by a task of
    /// the node's own, so no carry waits on a program a hold runs.
    ///
    /// It lets a presence go under the lock a look holds
    /// ([`crate::node::worker::Holdings::let_go_claimed`]), so it is
    /// asked on a thread that may wait, as a carry's own, and on no
    /// thread the node serves its sockets by.
    pub(in crate::node) async fn claim_ended(&self, carry: &Kept) {
        let left = match Left::read(carry, &self.held) {
            Ok(left) => left,
            Err(why) => {
                said!(
                    "the carry of {} to {} ends no claim here: {why}",
                    carry.said("address").escape_debug(),
                    carry.said("to").escape_debug()
                );
                return;
            }
        };
        if let Err(says) = left.claimed_at {
            said!(
                "the claim on the parked hold {} that {} left {says}",
                left.held,
                left.address
            );
        }
        let sweeps = self.lets_go(&left);
        let mut said = HashSet::new();
        if sweeps {
            self.sweeps(&left.address, &left.to, &mut said).await;
        }
        let watch = self.settles(&left).await;
        let shared = self.clone();
        tokio::spawn(async move {
            if let Some(watch) = watch {
                shared.hold_ended(&left, watch).await;
            }
            if sweeps {
                shared.sweeps(&left.address, &left.to, &mut said).await;
            }
        });
    }

    /// Lets go the presence this node kept of the session `left`
    /// names for its parked hold, and says so; whether its inbox may
    /// be swept, which it may not while the session is present here
    /// in any other way, since then its steers are read here.
    fn lets_go(&self, left: &Left) -> bool {
        let Left {
            session, held, to, ..
        } = left;
        let wake = crate::hold::wake(&self.held, held);
        let let_go = wake.to_str().map_or(LetGo::Nothing, |wake| {
            self.lanes.let_go_claimed(self, session, wake)
        });
        match let_go {
            LetGo::Kept => said!(
                "the presence this node kept of {session} for its parked hold {held} is let \
                 go: the session was carried parked to {to}, which lists it"
            ),
            LetGo::Nothing => said!(
                "this node kept no presence of {session} for its parked hold {held} to let \
                 go, as the session was carried parked to {to}"
            ),
            LetGo::Presents => said!(
                "{session}, carried parked to {to}, is present here in another way than \
                 kept for its parked hold {held}, so that presence stands and no steer in \
                 its inbox here is sent on"
            ),
        }
        let_go != LetGo::Presents
    }

    /// Gives the hold `left` names the program that settles its
    /// carry, with a wake beside it, and lifts the claim on it, in
    /// that order: a claim lifted over a wake and no command named
    /// would start the program the hold held. A hold that can't be
    /// given it, or that a program ran in under the claim, is ended
    /// instead.
    /// What tells of the hold's end, where it is to be waited on.
    async fn settles(&self, left: &Left) -> Option<Watch> {
        let Left {
            address, held, to, ..
        } = left;
        let watch = Watch::of(&self.held, held);
        let why = match crate::hold::name_next(&self.held, held, &left.settled_by()) {
            Ok(true) => match claimed::lift(&self.held, held) {
                Ok(_) => {
                    said!(
                        "the parked hold {held} that {address} left starts next with the \
                         program that settles its carry to {to}, and the claim on it is lifted"
                    );
                    match watch {
                        Ok(watch) => return Some(watch),
                        Err(error) => said!(
                            "the parked hold {held} that {address} left isn't watched, so \
                             nothing here reads how the program that settles its carry ends, \
                             and its inbox is swept again at once: {error}"
                        ),
                    }
                    return None;
                }
                Err(error) => format!("the claim on it couldn't be lifted: {error}"),
            },
            Ok(false) => "a program ran in it under its claim".to_owned(),
            Err(error) => {
                format!("it couldn't be given the program that settles its carry: {error}")
            }
        };
        let ended = self.ends_cold(held).await;
        said!(
            "the parked hold {held} that {address} left is ended, having started nothing \
             more: {why}{ended}"
        );
        None
    }

    /// Waits until the hold `left` names has ended, reading how it
    /// stands at each change `watch` tells of, and says how it went.
    /// It ends the hold itself where the holder couldn't start the
    /// program that settles its carry, or doesn't run.
    async fn hold_ended(&self, left: &Left, mut watch: Watch) {
        let Left { address, held, .. } = left;
        let of = format!("the parked hold {held} that {address} left");
        loop {
            match Went::read(&self.held, held, watch.before.as_ref()) {
                Went::Waits => {}
                Went::Gone(Some(Outcome {
                    code: Some(code @ (1 | 64)),
                    ..
                })) => {
                    said!(
                        "{of} has gone: the program that settles its carry exited {code}, so \
                         the marker of the session's park stands"
                    );
                    return;
                }
                Went::Gone(Some(Outcome {
                    code: Some(code), ..
                })) => {
                    said!("{of} has gone: the program that settles its carry exited {code}");
                    return;
                }
                Went::Gone(_) => {
                    said!("{of} has gone, and nothing kept says how its program ended");
                    return;
                }
                Went::Unstarted(tried) => {
                    let ended = self.ends_cold(held).await;
                    let what = match tried.failed {
                        Failed::Program => tried.program.escape_debug().to_string(),
                        Failed::Folder => "the folder it starts in".to_owned(),
                    };
                    said!(
                        "{of} couldn't start the program that settles its carry ({what}: {}), \
                         so it is ended, having started nothing{ended}",
                        tried.error.escape_debug()
                    );
                    return;
                }
                Went::Unheld => {
                    let ended = self.ends_cold(held).await;
                    said!("{of} has no holder this node finds running, so it is ended{ended}");
                    return;
                }
            }
            if watch.changed.recv().await.is_none() {
                return;
            }
        }
    }

    /// Ends the hold `held` whatever it runs, and answers what went
    /// wrong with that, as a clause for the log: nothing where it
    /// ended.
    async fn ends_cold(&self, held: &str) -> String {
        let (dir, id) = (self.held.clone(), held.to_owned());
        let ending = move || crate::hold::end::end(&dir, &id, crate::hold::end::GRACE);
        match tokio::task::spawn_blocking(ending).await {
            Ok(Ok(_)) => String::new(),
            Ok(Err(error)) => format!("; {error}"),
            Err(error) => format!("; its end didn't run: {error}"),
        }
    }
}
