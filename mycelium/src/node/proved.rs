//! The proof that a start's session lives: a sprout answers words to
//! join only a session present, and says why none is, with the last
//! line its program drew where its asker may be told one. A start
//! another machine's node began is proved the same way, and where its
//! hold ended there first, by what this node's book of starts keeps
//! of that end.

use std::time::Duration;

use super::starts::Ended;
use super::{Shared, shown_by};
use crate::hold;
use crate::hold::holder::LAST_WORDS;
use crate::hold::outcome::{LINE_MOST, Outcome};
use crate::record::Session;
use crate::store::Store;
use crate::wire::{Event, Response, Started};

/// How often a kept end that may not yet hold its program's last words
/// is read again ([`Shared::kept_whole`]), and how often the proof of
/// a start looks for the end of its hold ([`Shared::proved`]).
const LOOKED_EACH: Duration = Duration::from_millis(250);

/// How long such a kept end is read again for, four of its holder's
/// waits, before its tail is given up as never whole.
const LOOKED_FOR: Duration = Duration::from_secs(2);

/// Why no session of a start was present, and what its asker is told
/// beside it.
#[derive(Debug, Clone)]
pub(super) struct Unproved {
    /// Why none was, as the node's log says it and the answer opens.
    pub(super) why: String,
    /// Whether its program ended on the machine it started on and how
    /// is read, so asking it again of that machine would end the same.
    pub(super) early: bool,
    /// The last line its program drew, where its asker may be told it
    /// ([`Shared::last_line`]).
    pub(super) line: Option<String>,
}

impl Unproved {
    /// One that says `why` and nothing of an early end.
    fn late(why: String) -> Self {
        Self {
            why,
            early: false,
            line: None,
        }
    }
}

/// How a hold on another machine ended as the book of starts keeps
/// it, in words that follow "it" as [`Outcome::how`]'s do: the code
/// its program left with, the signal that ended it, or neither where
/// the book keeps neither.
fn how(ended: Ended) -> String {
    match (ended.exit, ended.signal) {
        (Some(code), _) => format!("exited {code}"),
        (None, Some(signal)) => format!("was killed by signal {signal}"),
        (None, None) => "ended".to_owned(),
    }
}

/// The address of the session that `is`, where `event` says it is
/// present.
fn present_as(event: &Event, is: &(dyn Fn(&Session) -> bool + Sync)) -> Option<String> {
    match event {
        Event::SessionsChanged { sessions } => sessions
            .iter()
            .find(|one| is(one))
            .map(|one| one.address.clone()),
        Event::SessionChanged { session } if is(session) => Some(session.address.clone()),
        _ => None,
    }
}

impl<S: Store> Shared<S> {
    /// The address the session `id` is present as here once it is, within
    /// `patience`; none where it isn't by then. A watch's first event is
    /// every session as it stands, so a presence that came before it is
    /// seen; one that fell too far behind is dropped, so it is watched
    /// again, from the sessions as they stand then.
    pub(super) async fn present_within(
        &self,
        is: &(dyn Fn(&Session) -> bool + Sync),
        patience: Duration,
    ) -> Option<String> {
        let until = tokio::time::Instant::now() + patience;
        loop {
            let (watching, mut events) = self.watch(None, 0);
            let present = loop {
                match tokio::time::timeout_at(until, events.recv()).await {
                    Ok(Some(event)) => {
                        if let Some(address) = present_as(&event, is) {
                            break Some(Some(address));
                        }
                    }
                    Ok(None) => break None,
                    Err(_) => break Some(None),
                }
            };
            self.unwatch(watching);
            if let Some(present) = present {
                return present;
            }
        }
    }

    /// `started`, once a session of it is present within `patience`, as
    /// the presences of the machine it started on say, so a sprout gives
    /// words to join only a session that lives; otherwise why none is.
    /// One whose program ends first says so at once where it started
    /// here, and as this node's book of starts comes to keep its end
    /// where it started on another machine ([`Self::ended_there`]).
    /// It answers the address that session was present as, off the
    /// watch that proved it, whatever address the start came with:
    /// what opens the cell is said only once it can be opened, and
    /// only where it is one session's alone ([`Self::its_own`]).
    pub(super) async fn proved(
        &self,
        mut started: Started,
        patience: Duration,
    ) -> Result<Response, Unproved> {
        let ended = hold::outcome::path(&self.held, &started.held);
        let here = started.machine == self.machine;
        // The holder writes how its program ended as it lets it go, so
        // the file appearing is the end of a hold here. A hold on
        // another machine ends where this node can't look, and the end
        // of its link with that machine tells its book of starts how.
        // Either is looked for a few times a second, as nothing else
        // here says it.
        let ended_first = async {
            loop {
                let gone = if here {
                    tokio::fs::try_exists(&ended).await.unwrap_or(false)
                } else {
                    self.ended_there(&started).is_some()
                };
                if gone {
                    return;
                }
                tokio::time::sleep(LOOKED_EACH).await;
            }
        };
        // A session present is looked at first, so one present as its
        // program ends is told the same way each time.
        let present = {
            let of_it = shown_by(&started);
            tokio::select! {
                biased;
                present = self.present_within(&of_it, patience) => present.ok_or(false),
                () = ended_first => Err(true),
            }
        };
        match present {
            Ok(address) => {
                started.address = self.its_own(&started, address);
                Ok(Response::Started(Box::new(self.entered(started))))
            }
            Err(ended_first) => Err(self.never_present(&started, patience, ended_first).await),
        }
    }

    /// `address`, the one the watch showed a session of `started` as,
    /// where the sessions listed show one alone in its hold, busy or
    /// idle; none where they show more. A session's hold is laid from
    /// its own presence's words, so a second presence can say it runs
    /// in a hold another's start began, and which is the start's own
    /// can't be told from what each says of itself. The person is told
    /// to open what is answered here, so it is answered only where one
    /// alone says it. One that says so alone, before the start's own is
    /// present, is answered still: nothing here tells it from the
    /// start's own.
    pub(super) fn its_own(&self, started: &Started, address: String) -> Option<String> {
        let sessions = self.lock().state.sessions();
        let shown = sessions.iter().filter(|one| shown_by(started)(one)).count();
        if shown > 1 {
            said!(
                "{} on {} shows {shown} sessions, busy or idle, so the sprout that began it \
                 is answered no address: which is its own can't be told from what each says \
                 of itself",
                started.held,
                started.machine
            );
            return None;
        }
        Some(address)
    }

    /// How the hold of `started` ended on the machine it started on,
    /// another than this, as this node's book of starts keeps it once
    /// the end of its link with that machine told it
    /// ([`super::starts::Starts::ended_from`]); none while the book
    /// keeps none. A book keeps an end only of a start no session
    /// named, so one that reads here had no session to join.
    pub(super) fn ended_there(&self, started: &Started) -> Option<Ended> {
        let kept = self.starts.started(&started.held, &started.machine)?;
        kept.ended
    }

    /// What came of the start `started`, waited on for `patience`,
    /// where the hold it began ended before a session of it was
    /// present and how reads: how its program ended, where it ended
    /// here, with the last line it drew where its asker may be told
    /// one ([`Self::last_line`]); how and how long after it was held
    /// its hold ended, where it started on another machine and the
    /// book of starts keeps that ([`Self::ended_there`]), with no
    /// line, which no link carries, and no words that join or end a
    /// hold that is gone. None where no such end reads. It ends
    /// nothing, so a lane a worker's session sprouted is told by it
    /// too, in the words a person's sprout is.
    pub(super) async fn ended_early(
        &self,
        started: &Started,
        patience: Duration,
    ) -> Option<Unproved> {
        let shown = format!("it started on {} as {}", started.machine, started.held);
        if started.machine == self.machine {
            let (ended, whole) = self.kept_whole(&started.held).await?;
            return Some(Unproved {
                why: format!(
                    "{shown}, which {} at {} before a session of it was present",
                    ended.how(),
                    ended.at
                ),
                early: true,
                line: whole
                    .then(|| self.last_line(started, patience, &ended))
                    .flatten(),
            });
        }
        let ended = self.ended_there(started)?;
        Some(Unproved {
            why: format!(
                "{shown}, which {} there {} ms after it was held, before a session of it was \
                 present",
                how(ended),
                ended.after_ms
            ),
            early: true,
            line: None,
        })
    }

    /// Why no session of the start `started` was present within
    /// `patience`, and what came of it: how its hold ended, where it
    /// ended first and that reads ([`Self::ended_early`]); otherwise
    /// ended as a fork's is. One whose program ended first, as
    /// `ended_first` says, is left to let go.
    async fn never_present(
        &self,
        started: &Started,
        patience: Duration,
        ended_first: bool,
    ) -> Unproved {
        if let Some(early) = self.ended_early(started, patience).await {
            return early;
        }
        let shown = format!("it started on {} as {}", started.machine, started.held);
        if started.machine == self.machine && ended_first {
            return Unproved::late(format!(
                "{shown}, whose program ended before a session of it was present, though how \
                 it ended can't be read"
            ));
        }
        let ended = self.ended_fork(started).await;
        let how = if started.machine == self.machine {
            String::new()
        } else {
            format!(
                "; `mycelium attach {} --on {}` joins it while it runs, or says how it ended",
                started.held, started.machine
            )
        };
        Unproved::late(format!(
            "{shown}, but no session of it was present within {} seconds, so {ended}{how}",
            patience.as_secs()
        ))
    }

    /// How the hold `held` ended as its holder keeps it, if it reads,
    /// and whether its tail is the program's last. A holder keeps its
    /// end twice, the second time once it has read its program's last
    /// output, within [`LAST_WORDS`]: its first file says `unread`, and
    /// one from a holder before that key says nothing either time. So
    /// a file that says `unread`, or was written less than that wait
    /// ago, is read again every [`LOOKED_EACH`], [`LOOKED_FOR`] at the
    /// most; one a killed holder left unread for good, or one that
    /// won't read again, is then never taken as whole.
    async fn kept_whole(&self, held: &str) -> Option<(Outcome, bool)> {
        let mut look = tokio::time::interval(LOOKED_EACH);
        let mut kept = None;
        for _ in 0..=LOOKED_FOR.as_millis() / LOOKED_EACH.as_millis() {
            look.tick().await;
            let (folder, held) = (self.held.clone(), held.to_owned());
            let read = move || hold::outcome::written(&folder, &held);
            let Ok(Ok(Some(written))) = tokio::task::spawn_blocking(read).await else {
                return kept.map(|ended| (ended, false));
            };
            if written.whole(LAST_WORDS) {
                return Some((written.outcome, true));
            }
            kept = Some(written.outcome);
        }
        kept.map(|ended| (ended, false))
    }

    /// The last line `ended` says the program of `started` drew, where
    /// the asker of that start may be told it: none of a hold a key was
    /// typed in, which what it drew may echo; none of a program ended
    /// as asked, which said nothing of why; none where the file says no
    /// instant its hold began, or one before this node counted the
    /// start, since such a file is of another program under that id;
    /// and none once `patience` is spent since the hold began, so a
    /// line is told only of a start still waited on. The line is cut
    /// at [`LINE_MOST`] characters, as a holder cuts each it keeps.
    fn last_line(&self, started: &Started, patience: Duration, ended: &Outcome) -> Option<String> {
        if ended.asked || ended.typed {
            return None;
        }
        let began = ended.since.parse::<jiff::Timestamp>().ok()?;
        let counted = self.starts.started(&started.held, &self.machine)?.at;
        let waited = jiff::Timestamp::now().as_millisecond() - began.as_millisecond();
        let waits = i64::try_from(patience.as_millis()).unwrap_or(i64::MAX);
        if began.as_millisecond() < counted || waited >= waits {
            return None;
        }
        // A holder cuts each line it keeps at this bound; a file
        // another hand wrote under the id is held to it here.
        let last = ended.tail.last()?;
        Some(last.chars().take(LINE_MOST).collect())
    }
}
