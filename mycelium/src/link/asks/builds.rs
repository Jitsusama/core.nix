//! A build one machine asks another to take, and an update asked of
//! it: how a take is framed and when it is answered here instead,
//! why an end is passed no build, how an end weighed as a worker is
//! refused a take, and the handing of a take or an update to this
//! machine's node.

use crate::link::starts::Asked;
use crate::link::{End, Frame, Refused, beside, starts};
use crate::store::Store;

impl<S: Store> End<S> {
    /// The take of `take` this end asks the other as `ask`, its node
    /// having been asked it by a client of its own, or having `passed`
    /// on a build its own health proved.
    pub(in crate::link) fn take_of(
        &self,
        ask: u64,
        take: crate::take::Take,
        passed: bool,
    ) -> Frame {
        Frame::Take {
            ask,
            from: self.here.clone(),
            kind: take.kind,
            path: take.path,
            passed,
            onward: take.onward,
        }
    }

    /// Why `asked` is answered at this end and never framed, where it
    /// is a take that says the bare word, and nothing otherwise. This
    /// build's node refuses the bare word and hands a link none. A
    /// node from before a take named its machines hands it on as it always
    /// did, and an end from before reads it as every machine, so the end
    /// that would write it answers it instead, and its log says so. The
    /// words are this end's own, and name nothing the asker chose.
    pub(in crate::link) fn frames_no_bare_word(&self, asked: &Asked) -> Option<String> {
        let (Asked::Take(take) | Asked::Passed(take)) = asked else {
            return None;
        };
        if take.onward != crate::take::Onward::Bare {
            return None;
        }
        said!(
            "take: this link's end was handed a take for {} that says the bare word, as a \
             node from before a take named its rooms hands one on; it is answered here and \
             nothing crosses",
            self.other
        );
        Some(format!(
            "{}; so {} is asked nothing",
            crate::take::word::UNNAMED,
            self.other
        ))
    }

    /// Why the other end is passed no build, where it isn't: a build
    /// passed on names its store path and holds the passing's turn
    /// for as long as its hearer may take to restart, so it leaves
    /// for no end whose name is only its hello's word
    /// ([`Self::proved`]), as a machine hears one only of an end something
    /// proved ([`Self::hears_a_proven_sibling`]). Which machines stand
    /// beside this one is its node's to say, by what each declares. A take
    /// a client asked is held by none of this: the machine that made an
    /// agents' machine may dial it by a program, which proves no name, and
    /// the one dialled judges that take itself.
    pub(in crate::link) fn passed_no_build_because(&self) -> Option<String> {
        (!self.proved()).then(|| {
            format!(
                "{here} passes no build on to {other}: nothing proved it is {other}, neither \
                 the key this link came in by nor this node's dial of a line of its SSH file",
                here = self.here,
                other = self.other
            )
        })
    }

    /// How a take of a build of `kind`, numbered `ask`, is refused an
    /// end weighed as a worker is, or nothing where it isn't refused
    /// here: a proven sibling machine's build of mycelium, which is judged
    /// as it's handed to this machine's node ([`Self::take_build`]), which
    /// takes it by its own key and floor. A sibling machine nothing proved
    /// is told which proof it lacked, since its link may be let in by a
    /// key, or dialled from here, another time; one something proved asked
    /// a harness, which no machine passes on ([`crate::take::passed`]); and
    /// any other is refused as all else it asks is ([`Self::refused`]).
    /// What a sibling machine is refused is said in this end's log too,
    /// with the path that `take`, the frame that asked it, names.
    pub(in crate::link) fn build_refused(
        &self,
        ask: u64,
        kind: crate::take::Kind,
        take: &Frame,
    ) -> Option<Refused> {
        use crate::take::told::handed;
        if kind == crate::take::Kind::Mycelium && self.hears_a_proven_sibling() {
            return None;
        }
        if self.worker || !self.homed.siblings() {
            return Some(self.refused(ask, "takes no build for"));
        }
        let (here, machine) = (&self.here, &self.other);
        let (said, why) = if self.proved() {
            (
                "a room passes on no harness",
                format!(
                    "{here} takes no harness for {machine}, a room beside it: a room passes on \
                     only a build of mycelium it proved"
                ),
            )
        } else {
            (
                "nothing proved which machine asked",
                self.unproved(format!(
                    "{here} takes no build for {machine}: nothing proved it is {machine}, neither \
                     the key this link came in by nor this node's dial of a line of its SSH \
                     file"
                )),
            )
        };
        // Said here as a take handed on is, in words of this build's
        // own, so the log this end's lines reach holds each build a
        // room beside it asked it to take and was refused: the room's
        // own where its node dialled the link, and the asking room's
        // where that room dialled, whose dial says this end's lines
        // on (our council 000130, F3).
        if let Frame::Take { path, onward, .. } = take {
            let path = path.clone();
            let take = crate::take::Take {
                kind,
                path,
                onward: onward.clone(),
                named: false,
            };
            said!("{}", handed((machine, here), &take, Some(said)));
        }
        Some(Refused::Answered(Box::new(Frame::Started {
            ask,
            reply: Err(why),
        })))
    }

    /// Has this machine renew what it runs as the other end asks in
    /// `frame`: rebuild itself ([`Self::update`]) or take a build
    /// ([`Self::take_build`]). Any other frame asks neither.
    pub(in crate::link) fn renew(&self, frame: Frame) {
        match frame {
            Frame::Update { ask } => self.update(ask),
            Frame::Take {
                ask,
                from,
                kind,
                path,
                passed,
                onward,
            } => {
                let take = crate::take::Take {
                    kind,
                    path,
                    onward,
                    named: false,
                };
                self.take_build(ask, &from, take, passed);
            }
            _ => {}
        }
    }

    /// Hands an update the other end asks of this machine to its node, away
    /// from the link's own work, since it takes minutes: only when the
    /// other end is proven to be its machine, so nobody else may ask.
    fn update(&self, ask: u64) {
        let answering = self.answering.clone();
        let refused = if self.proven {
            self.node
                .clone()
                .ok_or_else(|| format!("{} updates over no link", self.here))
        } else {
            Err(format!(
                "{} updates only when asked over a link its key proved, which this one isn't",
                self.here
            ))
        };
        let node = match refused {
            Ok(node) => node,
            Err(why) => {
                said!(
                    "{} asked {} to update, refused: {why}",
                    self.other,
                    self.here
                );
                // The link outlives this call, so its loop is there to send it.
                let _ = answering.send((ask, Err(why)));
                return;
            }
        };
        said!("{} asked {} to update", self.other, self.here);
        let here = self.here.clone();
        tokio::spawn(async move {
            let reply = starts::update(node, here).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }

    /// Hands a take the other end asks of this machine to its node, away
    /// from the link's own work, since fetching a build takes minutes. A
    /// take has a new build run here, so it is handed on only when the
    /// other end is proven to be its machine and says its own node was
    /// asked it: one it hands on for a third machine, over a second link,
    /// is refused. So is a path spelled as no store path is, before this
    /// end says anything of it: the machine that dialled this end reads
    /// its log for words that say it was turned away, so the log says
    /// why a take was refused in words of its own, never the asker's.
    ///
    /// A machine beside this one is handed on for only where it says its
    /// node `passed` the build on, having proved it, or where the take
    /// names this machine among the machines it goes onward to
    /// ([`beside`]): what its node was asked at its socket otherwise is
    /// refused, as an older build of it wouldn't. Either word adds to what
    /// proved the machine and stands in for none of it: it lets in no end
    /// that wasn't let in without it, and of the machine that made this one
    /// it is heard as unsaid, so that machine moves it as it always did:
    /// the one this end reads as such by the record of it at each take,
    /// whatever a hello says ([`Self::take_as_judged`]). This machine's
    /// node is told of either that a machine beside it asks, so its mark
    /// holds both ([`crate::take::passed::stays`]), and it is told the same
    /// of a take that says either from any other end but the machine that
    /// made it: a machine's node alone says `passed`, a take that names
    /// this machine is one its mark is laid against whoever asks it, and
    /// what this end holds the asker as may be behind either
    /// ([`beside::named_by_no_worker_machine`],
    /// [`beside::passed_by_no_worker_machine`]).
    fn take_build(&self, ask: u64, from: &str, take: crate::take::Take, passed: bool) {
        use crate::take::told::handed;
        let answering = self.answering.clone();
        let named = take.onward.names(&self.here);
        let between = (self.other.as_str(), self.here.as_str());
        // A sibling a line alone proved passes on a build of mycelium
        // alone, which this says for itself. A keyed sibling's harness
        // is held only by what weighs the end before this is reached
        // ([`Self::build_refused`]; our council 000130, F14).
        let sibling = self.hears_a_proven_sibling();
        let sibling_passes = sibling && take.kind == crate::take::Kind::Mycelium;
        let refused = if let Err(why) = crate::take::spelled(&take.path) {
            Err(("its path is spelled as no store path is", why))
        } else if !(self.proven || sibling_passes) {
            Err((
                "no key proved this link",
                format!(
                    "{} takes a build only when asked over a link its key proved, which \
                     this one isn't",
                    self.here
                ),
            ))
        } else if sibling && !(passed || named) {
            Err(beside::neither(&self.here, &self.other))
        } else if from != self.other {
            Err((
                "it was handed on for another machine",
                format!(
                    "{} takes a build only from the machine whose node was asked it, and {} \
                     handed on one asked of {from}'s",
                    self.here, self.other
                ),
            ))
        } else {
            self.node.clone().ok_or_else(|| {
                (
                    "this end has no node",
                    format!("{} takes builds over no link", self.here),
                )
            })
        };
        let node = match refused {
            Ok(node) => node,
            Err((said, why)) => {
                said!("{}", handed(between, &take, Some(said)));
                // The link outlives this call, so its loop is there to send it.
                let _ = answering.send((ask, Err(self.refused_unread(why))));
                return;
            }
        };
        said!("{}", handed(between, &take, None));
        // Told of a room beside this one, whichever of its two words
        // it said, and of any other end but the machine that made
        // this one that says either: a room's node alone says the
        // first, by what each end last said, the second is held
        // whoever says it, and this end hears a take ahead of the
        // facts said before it, so it may hold the asker as no room
        // yet (councils 000173, F17, and 000177, F3). The word only
        // has less taken, and the machine that made this one moves
        // it by a plain take whatever it says.
        let held = sibling || ((named || passed) && !self.homed.made);
        if sibling && !passed {
            said!("{}", beside::named(&self.here, &self.other));
        } else if held && !sibling && named {
            said!(
                "{}",
                beside::named_by_no_worker_machine(&self.here, &self.other)
            );
        } else if held && !sibling {
            said!(
                "{}",
                beside::passed_by_no_worker_machine(&self.here, &self.other)
            );
        }
        // Held either way, and kept apart by what this end knows
        // (council 000177, F20): a room beside it said its node
        // proved the build; nobody said so, and the take only names
        // this machine; or somebody said so that this end holds as
        // no room yet, which it can't tell from a room heard ahead
        // of its facts (council 000190, F2, F19).
        let passed = held.then(|| crate::take::Passed::heard(sibling, passed));
        let between = (self.here.clone(), self.other.clone());
        // What the node refuses of a take told as one passed on is
        // answered with that this end doesn't read the other as the
        // machine that made this one, where it said it did: it is
        // held, or held as a machine beside's, for that alone.
        let unread = self.unread.now && held;
        let (here, other) = between.clone();
        tokio::spawn(async move {
            let reply = starts::take(node, between, take, passed).await;
            let reply = if unread {
                reply.map_err(|why| beside::unread_said(&here, &other, &why))
            } else {
                reply
            };
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
