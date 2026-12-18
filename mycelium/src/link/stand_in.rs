//! A stand-in, for tests, for the far end of a link: what another
//! module's test asks through [`Asks`] is answered here as the test
//! says, with no link dialled and no other machine.

use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::{mpsc, oneshot};

use crate::lend::{Lend, Lent};
use crate::link::starts::{Ask, Asked, Asks, There};
use crate::wire::{Reply, Response};

impl Asks {
    /// Stands in for a link reaching `machine` that reads as there
    /// and takes no ask, as one does that dropped between the look
    /// that found its machine and the ask of it: each ask of it never
    /// leaves this node. It reads as there for as long as the test
    /// runs.
    pub(crate) fn taking_no_ask_as(&self, machine: &str) {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (asked, reaching) = self.reach(machine, there);
        drop(asked);
        // What reaches the machine stays, with nothing to take an ask.
        std::mem::forget(reaching);
    }

    /// Stands in for a link reaching `machine` that takes each ask
    /// and drops before it answers, as the link to a machine
    /// restarting on a build it took does.
    pub(crate) fn dropping_unanswered_as(&self, machine: &str) {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        tokio::spawn(async move {
            while let Some(Ask { answer, .. }) = asked.recv().await {
                drop(answer);
            }
            drop(reaching);
        });
    }
}

/// The asks a stand-in holds unanswered: where each one's answer
/// goes, as it was taken.
pub(crate) type Unanswered = mpsc::UnboundedReceiver<oneshot::Sender<Reply>>;

impl Asks {
    /// Stands in for a link reaching `machine` that takes each ask
    /// and answers none, as the link to a machine slow to answer
    /// does: what this answers yields where each ask's answer goes
    /// as the ask is taken, and the ask stands for as long as that
    /// is held.
    pub(crate) fn holding_unanswered_as(&self, machine: &str) -> Unanswered {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        let (taken, held) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            while let Some(Ask { answer, .. }) = asked.recv().await {
                if taken.send(answer).is_err() {
                    break;
                }
            }
            drop(reaching);
        });
        held
    }
}

/// A take a stand-in was asked: whether its asker said its node
/// proved the build and passes it on, the build, and where its answer
/// goes.
pub(crate) type TakeAsked = (bool, crate::take::Take, oneshot::Sender<Reply>);

impl Asks {
    /// Stands in for a link reaching `machine` that is handed each
    /// take asked of it: what this answers yields each take, answered
    /// or not as the test says. The link stands until what this
    /// answers is dropped and one more ask comes.
    pub(crate) fn takes_asked_of(&self, machine: &str) -> mpsc::UnboundedReceiver<TakeAsked> {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        let (hand, handed) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            while let Some(Ask { asked, answer, .. }) = asked.recv().await {
                let (passed, take) = match asked {
                    Asked::Passed(take) => (true, take),
                    Asked::Take(take) => (false, take),
                    _ => {
                        let _ = answer.send(Err("only a take is asked here".to_owned()));
                        continue;
                    }
                };
                if hand.send((passed, take, answer)).is_err() {
                    break;
                }
            }
            drop(reaching);
        });
        handed
    }
}

impl Asks {
    /// Stands in for a link reaching `machine` that is handed each
    /// quest asked of it: what this answers yields the quest's id and
    /// where its answer goes, answered or not as the test says. The
    /// link stands until what this answers is dropped and one more
    /// ask comes.
    pub(crate) fn quests_asked_of(
        &self,
        machine: &str,
    ) -> mpsc::UnboundedReceiver<(String, oneshot::Sender<Reply>)> {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        let (hand, handed) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            while let Some(Ask { asked, answer, .. }) = asked.recv().await {
                let Asked::Hypha { quest, .. } = asked else {
                    let _ = answer.send(Err("only a hypha is asked here".to_owned()));
                    continue;
                };
                if hand.send((quest, answer)).is_err() {
                    break;
                }
            }
            drop(reaching);
        });
        handed
    }

    /// Stands in for a link reaching `machine`, whose far end answers
    /// each lend asked of it with the next of `answers`, the pieces of
    /// one lend's answer each, as a link's end does: that it is under
    /// way first, then the pieces. The link goes once the last is said,
    /// between two asks, as the link to a lender stopping its node
    /// does; with one lend asked of it at a time, it never goes with a
    /// lend asked and unanswered. What this answers holds each lend it
    /// was asked, in order.
    pub(crate) fn lending_as(
        &self,
        machine: &str,
        answers: Vec<Vec<Lent>>,
    ) -> Arc<Mutex<Vec<Lend>>> {
        self.lending_late_as(machine, std::time::Duration::ZERO, answers)
    }

    /// As [`Self::lending_as`], its far end saying nothing of a lend
    /// it took until `late` has passed since it took it, as an agents'
    /// machine does that waits on a model's first word.
    pub(crate) fn lending_late_as(
        &self,
        machine: &str,
        late: std::time::Duration,
        answers: Vec<Vec<Lent>>,
    ) -> Arc<Mutex<Vec<Lend>>> {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        let lends = Arc::new(Mutex::new(Vec::new()));
        let (kept, machine) = (lends.clone(), machine.to_owned());
        tokio::spawn(async move {
            for pieces in answers {
                let pieces_to = loop {
                    let Some(Ask { asked, answer, .. }) = asked.recv().await else {
                        return;
                    };
                    let Asked::Lend(lend, pieces_to) = asked else {
                        let _ = answer.send(Err("only a lend is answered here".to_owned()));
                        continue;
                    };
                    // Kept before it is answered, so the asker never
                    // reads an answer to a lend not kept yet.
                    kept.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(lend);
                    let running = Response::Running {
                        machine: machine.clone(),
                    };
                    let _ = answer.send(Ok(running));
                    break pieces_to;
                };
                if !late.is_zero() {
                    tokio::time::sleep(late).await;
                }
                for piece in pieces {
                    let _ = pieces_to.send(piece).await;
                }
            }
            drop(reaching);
        });
        lends
    }

    /// Stands in for a link to `machine` that is going: it reads as
    /// there for `stands` more, though nothing takes what is asked of
    /// it, as a link does between its end and its being let go.
    pub(crate) fn going_as(&self, machine: &str, stands: std::time::Duration) {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (asked, reaching) = self.reach(machine, there);
        drop(asked);
        tokio::spawn(async move {
            tokio::time::sleep(stands).await;
            drop(reaching);
        });
    }
}

impl Asks {
    /// Stands in for a link reaching `machine`, whose far end answers
    /// each start asked of it as begun there, held as `held`, and
    /// refuses anything else. What this answers holds each start it
    /// was asked, in order. The link stands for as long as these asks
    /// do.
    pub(crate) fn starting_as(
        &self,
        machine: &str,
        held: &str,
    ) -> Arc<Mutex<Vec<crate::wire::Start>>> {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        let starts = Arc::new(Mutex::new(Vec::new()));
        let (kept, machine, held) = (starts.clone(), machine.to_owned(), held.to_owned());
        tokio::spawn(async move {
            while let Some(Ask { asked, answer, .. }) = asked.recv().await {
                let Asked::Start(start) = asked else {
                    let _ = answer.send(Err("only a start is answered here".to_owned()));
                    continue;
                };
                // Kept before it is answered, so the asker never reads
                // an answer to a start not kept yet.
                kept.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(start);
                let started = crate::wire::Started {
                    folder: std::path::PathBuf::from("/basin/trees/cut"),
                    ..crate::wire::Started::held_on(machine.clone(), held.clone(), Vec::new())
                };
                let _ = answer.send(Ok(Response::Started(Box::new(started))));
            }
            drop(reaching);
        });
        starts
    }
}

impl Asks {
    /// Stands in for a link reaching `machine`, whose far end refuses
    /// each start asked of it in the words `why`, as an end does that
    /// hands its node nothing, and anything else too. What this
    /// answers holds each start it was asked, in order. The link
    /// stands for as long as these asks do.
    pub(crate) fn refusing_starts_as(
        &self,
        machine: &str,
        why: &str,
    ) -> Arc<Mutex<Vec<crate::wire::Start>>> {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        let starts = Arc::new(Mutex::new(Vec::new()));
        let (kept, why) = (starts.clone(), why.to_owned());
        tokio::spawn(async move {
            while let Some(Ask { asked, answer, .. }) = asked.recv().await {
                if let Asked::Start(start) = asked {
                    // Kept before it is answered, as a start begun is.
                    kept.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(start);
                }
                let _ = answer.send(Err(why.clone()));
            }
            drop(reaching);
        });
        starts
    }
}

impl Asks {
    /// Stands in for a link reaching `machine`, whose far end answers
    /// each steer asked of it as delivered there, and refuses
    /// anything else. What this answers holds each steer it was
    /// handed, in order, as this machine's node handed it. The link
    /// stands for as long as these asks do.
    pub(crate) fn steering_as(&self, machine: &str) -> Arc<Mutex<Vec<crate::steer::Steer>>> {
        self.steering_for(machine, machine)
    }

    /// Stands in as [`Self::steering_as`] does for a link reaching
    /// `machine`, whose far end answers each steer as delivered on
    /// the machine `on`: as a node does that passed a pick on to
    /// the machine its session lives on.
    pub(crate) fn steering_for(
        &self,
        machine: &str,
        on: &str,
    ) -> Arc<Mutex<Vec<crate::steer::Steer>>> {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        let steers = Arc::new(Mutex::new(Vec::new()));
        let (kept, machine) = (steers.clone(), on.to_owned());
        tokio::spawn(async move {
            while let Some(Ask { asked, answer, .. }) = asked.recv().await {
                let Asked::Steer(steer) = asked else {
                    let _ = answer.send(Err("only a steer is answered here".to_owned()));
                    continue;
                };
                // Kept before it is answered, so the asker never reads
                // an answer to a steer not kept yet.
                kept.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(steer);
                let _ = answer.send(Ok(Response::Steered {
                    machine: machine.clone(),
                    by: None,
                    carries_on: false,
                    carries_with: false,
                    surface: None,
                }));
            }
            drop(reaching);
        });
        steers
    }
}

/// The runs a stand-in was asked, in order, each with where what it
/// says goes.
pub(crate) type Runs = Arc<Mutex<Vec<(crate::wire::Run, mpsc::Sender<crate::wire::Ran>)>>>;

impl Asks {
    /// Stands in for a link reaching `machine`, whose far end answers
    /// each run asked of it as running there and says `pieces` of it,
    /// and refuses anything else. What this answers holds each run it
    /// was asked, in order, with where the rest of what it says goes:
    /// a run whose pieces end none goes on until its test ends it or
    /// its asker lets go. The link stands for as long as these asks
    /// do.
    pub(crate) fn running_as(&self, machine: &str, pieces: Vec<crate::wire::Ran>) -> Runs {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        let runs = Runs::default();
        let (kept, machine) = (runs.clone(), machine.to_owned());
        tokio::spawn(async move {
            while let Some(Ask { asked, answer, .. }) = asked.recv().await {
                let Asked::Run(run, says, _) = asked else {
                    let _ = answer.send(Err("only a run is answered here".to_owned()));
                    continue;
                };
                // Kept before it is answered, so the asker never reads
                // an answer to a run not kept yet.
                kept.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push((run, says.clone()));
                let running = Response::Running {
                    machine: machine.clone(),
                };
                let _ = answer.send(Ok(running));
                for piece in pieces.clone() {
                    let _ = says.send(piece).await;
                }
            }
            drop(reaching);
        });
        runs
    }
}

/// The ends a stand-in was asked, in order: the hold each named and
/// whom it was asked for.
pub(crate) type Ends = Arc<Mutex<Vec<(String, crate::hold::end::Asker)>>>;

impl Asks {
    /// Stands in for a link reaching `machine`, whose far end answers
    /// each start asked of it as begun there, held as `held`, and each
    /// end as ended within its grace, or refused with `refusing` where
    /// it gives a why, and refuses anything else. What this answers
    /// holds each end it was asked. The link stands for as long as
    /// these asks do.
    pub(crate) fn ending_as(&self, machine: &str, held: &str, refusing: Option<&str>) -> Ends {
        self.ending(machine, held, refusing.map(|why| Err(why.to_owned())), None)
    }

    /// As [`Self::ending_as`], its far end answering each end with
    /// `answer`, whatever kind of answer that is: what a far end
    /// answers an end with is its own choosing.
    pub(crate) fn answering_each_end_as(&self, machine: &str, held: &str, answer: Reply) -> Ends {
        self.ending(machine, held, Some(answer), None)
    }

    /// As [`Self::ending_as`] refusing nothing, its far end answering
    /// each end as an end of the hold `says` names, on the machine it
    /// names, whatever hold it was asked to end: what a far end
    /// answers is its own word.
    pub(crate) fn ending_another_as(&self, machine: &str, held: &str, says: (&str, &str)) -> Ends {
        self.ending(machine, held, None, Some(says))
    }

    /// What [`Self::ending_as`] and [`Self::ending_another_as`] stand
    /// in for.
    fn ending(
        &self,
        machine: &str,
        held: &str,
        instead: Option<Reply>,
        says: Option<(&str, &str)>,
    ) -> Ends {
        let says = says.map(|(machine, held)| (machine.to_owned(), held.to_owned()));
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        let ends = Ends::default();
        let (kept, machine, begun) = (ends.clone(), machine.to_owned(), held.to_owned());
        tokio::spawn(async move {
            while let Some(Ask { asked, answer, .. }) = asked.recv().await {
                let reply = match asked {
                    Asked::Start(_) => Ok(Response::Started(Box::new(crate::wire::Started {
                        folder: std::path::PathBuf::from("/basin/trees/cut"),
                        ..crate::wire::Started::held_on(machine.clone(), begun.clone(), Vec::new())
                    }))),
                    Asked::End { held, by } => {
                        // Kept before it is answered, so the asker never
                        // reads an answer to an end not kept yet.
                        kept.lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .push((held.clone(), by));
                        let (machine, held) = says.clone().unwrap_or((machine.clone(), held));
                        instead.clone().unwrap_or(Ok(Response::Ended {
                            machine,
                            held,
                            ending: crate::hold::end::Ending::Gently,
                        }))
                    }
                    _ => Err("only a start or an end is answered here".to_owned()),
                };
                let _ = answer.send(reply);
            }
            drop(reaching);
        });
        ends
    }
}

/// The carries a stand-in was asked, in order, each as its ask says
/// it: the hypha, the machine it goes to, whether it was said as the
/// person's, and who asks.
pub(crate) type Carries = Arc<Mutex<Vec<serde_json::Value>>>;

impl Asks {
    /// Stands in for a link reaching `machine`, whose far end answers
    /// each start asked of it as begun there, held as `held`, and each
    /// carry as handed to its node, or refused with `refusing` where
    /// it gives a why, and refuses anything else. What this answers
    /// holds each carry it was asked. The link stands for as long as
    /// these asks do.
    pub(crate) fn carrying_as(&self, machine: &str, held: &str, refusing: Option<&str>) -> Carries {
        self.carrying(machine, held, refusing.map(|why| Err(why.to_owned())))
    }

    /// As [`Self::carrying_as`], its far end answering each carry
    /// with `answer`, whatever kind of answer that is: what a far end
    /// answers a carry with is its own choosing.
    pub(crate) fn answering_each_carry_as(
        &self,
        machine: &str,
        held: &str,
        answer: Reply,
    ) -> Carries {
        self.carrying(machine, held, Some(answer))
    }

    /// What [`Self::carrying_as`] and [`Self::answering_each_carry_as`]
    /// stand in for.
    fn carrying(&self, machine: &str, held: &str, instead: Option<Reply>) -> Carries {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        let carries = Carries::default();
        let (kept, machine, begun) = (carries.clone(), machine.to_owned(), held.to_owned());
        tokio::spawn(async move {
            while let Some(Ask { asked, answer, .. }) = asked.recv().await {
                let reply = match asked {
                    Asked::Start(_) => Ok(Response::Started(Box::new(crate::wire::Started {
                        folder: std::path::PathBuf::from("/basin/trees/cut"),
                        ..crate::wire::Started::held_on(machine.clone(), begun.clone(), Vec::new())
                    }))),
                    Asked::Carry {
                        quest,
                        to,
                        checked,
                        asked,
                        ..
                    } => {
                        // Kept before it is answered, so the asker never
                        // reads an answer to a carry not kept yet.
                        let said = serde_json::json!({
                            "quest": quest, "to": to, "checked": checked, "asked": asked,
                        });
                        kept.lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .push(said);
                        instead.clone().unwrap_or_else(|| {
                            Ok(Response::Carried(serde_json::json!({
                                "step": "handed", "state": "done", "machine": to,
                                "sessions": [], "handed": [],
                            })))
                        })
                    }
                    _ => Err("only a start or a carry is answered here".to_owned()),
                };
                let _ = answer.send(reply);
            }
            drop(reaching);
        });
        carries
    }
}

/// An ask for a session's entries a stand-in was asked: the session
/// that asks, where one does, and whether its node judged it looser
/// than strictly fenced, the entries asked, where what the far
/// reader says goes, and where the link's answer goes.
pub(crate) type EntriesAsked = (
    Option<super::entries::Asker>,
    crate::wire::Entries,
    mpsc::Sender<crate::wire::Entered>,
    oneshot::Sender<Reply>,
);

impl Asks {
    /// Stands in for a link reaching `machine` that is handed each
    /// ask for a session's entries made of it: what this answers
    /// yields each, answered or not as the test says, so a test
    /// reads which session its node said asks. The link stands
    /// until what this answers is dropped and one more ask comes.
    pub(crate) fn entries_asked_of(&self, machine: &str) -> mpsc::UnboundedReceiver<EntriesAsked> {
        let (hand, handed) = mpsc::unbounded_channel();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        tokio::spawn(async move {
            while let Some(ask) = asked.recv().await {
                let Asked::Entries(wanted, said) = ask.asked else {
                    let refused = "only a session's entries are asked here".to_owned();
                    let _ = ask.answer.send(Err(refused));
                    continue;
                };
                let looser = wanted.looser;
                let by = (wanted.asker).map(|session| super::entries::Asker { session, looser });
                if (hand.send((by, wanted.entries, said, ask.answer))).is_err() {
                    break;
                }
            }
            drop(reaching);
        });
        handed
    }
}
