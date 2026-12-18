//! The carries a worker swears to, as a link says them: the key the
//! machine that made a worker gives it to swear by, the lines a
//! worker swears to the worker beside it, and those that worker
//! tells the machine that made it.
//!
//! A worker tells the machine that made it of a carry it made to a
//! worker beside it (`told_home.rs`), and one gone before that
//! machine's node answers again tells nothing. So its word is made
//! to outlive it (`sworn.rs` of `src/share/exchange/carried_beside`).
//! Three ends say something of it, each only to an end that says
//! `swears`:
//!
//! - the end that made a worker, over its own dial of a worker it
//!   held to its name before the worker said one
//!   ([`End::keeps_carries_told`]), says it the key it swears by, as
//!   the link opens and again where the key changed: one of its
//!   name and of the way that dial went over where a make of its
//!   node's booked the name ([`End::keeps_made`]), and one of its
//!   name alone where no make did and the place dialled is the name;
//! - a worker's end says the worker beside it, one a pinned key
//!   proved as a carry's arrival asks
//!   ([`End::hears_a_proven_sibling`]), a sworn line of each carry
//!   its node told that left it for that machine;
//! - and a worker's end tells the end kept as having made it the
//!   lines it keeps so, first as each link opens, of none too, each
//!   with how its carry landed where the record of its arrival says
//!   (`src/moves/landed.rs`), which that end keeps apart from the
//!   line.
//!
//! What a worker told of sworn lines over an earlier link is let go
//! as the next link under its name opens, as what it told of its
//! carries is, so a machine made again under a name is told for by
//! nothing the one before it said.
//!
//! A key is kept only from the machine kept as having made this one,
//! over a link a key a hand pinned proved
//! ([`End::vouches_for_its_maker`]). It is written to no log and
//! passed on to no end. What refuses a key or a line is said in the
//! log once a link, and never to the end that said it.

use std::io;

use serde_json::Value;
use tokio::io::AsyncWrite;

use crate::link::tally::Counted;
use crate::link::{Arrivals, End, Frame, send};
use crate::moves::landed;
use crate::share::exchange::Places;
use crate::share::exchange::carried_beside::sworn::{self, HeldBy, SwornBy};
use crate::store::Store;

/// What an end said over its link of a key to swear carries by and
/// of sworn carries.
#[derive(Default)]
pub(in crate::link) struct Said {
    /// The way this end's dial reached the other end over, where a
    /// make of its node's booked that end's name: what the key it
    /// says that worker is of, beside the name.
    way: Option<String>,
    /// The key it last said the worker it made.
    key: Option<SwornBy>,
    /// The sworn lines it last said, and none until it said any.
    lines: Option<Vec<Value>>,
    /// The lines it last told the end that made its machine, as it
    /// looked at the record of each one's arrival.
    landed: landed::Said,
    /// Whether its log said why a key or lines weren't kept or said.
    refused: bool,
}

impl Said {
    /// What an end has said of sworn carries as its link opens:
    /// nothing yet, over `way`, the way a make booked the other end
    /// over, and none where no make did.
    pub(in crate::link) fn over(way: Option<&str>) -> Self {
        Self {
            way: way.map(str::to_owned),
            ..Self::default()
        }
    }
}

impl<S: Store> End<S> {
    /// Lets go, as a link with a worker opens, of the sworn lines
    /// kept as told under that worker's name over an earlier link:
    /// one this machine made tells again at once of what it keeps.
    pub(in crate::link) fn open_sworn(&mut self) {
        let told = (self.places.as_ref()).filter(|_| self.worker);
        if let Some(Err(why)) = told.map(|places| places.let_sworn_told_go(&self.other)) {
            self.say_unsworn(&why);
        }
    }

    /// Says the other end what this end has to say of sworn carries
    /// where they differ from what it last said over this link: a
    /// worker this machine held to its name its key, a worker beside
    /// this one
    /// the lines this machine swears of the carries that left it for
    /// that one, and the end that made this machine the lines kept
    /// here, each with how its carry landed
    /// ([`landed::Said::with_words`]). Nothing to an end that doesn't say `swears`, nor where
    /// this machine shares nothing, which keeps none of it.
    pub(in crate::link) async fn say_sworn(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let Some(places) = self.places.clone().filter(|_| self.said.swears) else {
            return Ok(());
        };
        if self.keeps_carries_told() {
            return self.say_its_key(&places, writing).await;
        }
        let to_its_maker = self.arrivals == Arrivals::Keeps && self.made_by_other();
        let lines = if to_its_maker {
            let landed = &mut self.carrying_back.sworn.landed;
            let kept = places.sworn_kept();
            kept.map(|lines| landed.with_words(&places.scratch, lines))
        } else if self.hears_a_proven_sibling() {
            self.sworn_to_the_other(&places)
        } else {
            return Ok(());
        };
        let lines = match lines {
            Ok(lines) => lines,
            Err(error) => {
                let why = format!(
                    "the sworn carries {} tells {} of can't be read: {error}",
                    self.here, self.other
                );
                self.say_unsworn(&why);
                return Ok(());
            }
        };
        // The end that made this machine hears each link's first
        // telling, of none too, which takes the place of what an
        // earlier link told it. A worker beside hears of none only
        // once it heard of some.
        let first = to_its_maker || !lines.is_empty();
        let said = &mut self.carrying_back.sworn.lines;
        if !said.as_ref().map_or(first, |was| *was != lines) {
            return Ok(());
        }
        *said = Some(lines.clone());
        send(writing, &Frame::Sworn { carries: lines }).await
    }

    /// Says the other end, a worker this machine held to its name
    /// ([`Self::keeps_carries_told`]), the key it swears its carries
    /// by, where it differs from the one last said over this link:
    /// so once a link, and again where this machine lost its secret
    /// and made another. Where a make booked the name the key is of
    /// the way this very dial went over, never of another make of
    /// the worker's name, so a machine that stands under a name a
    /// newer make took is said its own key still. Where none did,
    /// the place dialled is the name, and the key is of that name
    /// alone: this machine's book keeps no make of such a worker to
    /// judge its lines by once it is gone.
    async fn say_its_key(
        &mut self,
        places: &Places,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let way = self.carrying_back.sworn.way.clone();
        let held = match (self.keeps_made(), way.as_deref()) {
            (true, Some(way)) => HeldBy::Make(way),
            (false, _) => HeldBy::Place,
            (true, None) => {
                let why = format!(
                    "{} is said no key to swear its carries by, since {}'s dial of it names \
                     no way its make booked it over",
                    self.other, self.here
                );
                self.say_unsworn(&why);
                return Ok(());
            }
        };
        let key = match places.swears_by(&self.other, held) {
            Ok(key) => key,
            Err(error) => {
                let why = format!(
                    "{} is said no key to swear its carries by, since {}'s secret can't be \
                     read or made: {error}",
                    self.other, self.here
                );
                self.say_unsworn(&why);
                return Ok(());
            }
        };
        let said = &mut self.carrying_back.sworn.key;
        if said.as_ref() == Some(&key) {
            return Ok(());
        }
        *said = Some(key.clone());
        send(writing, &Frame::SwearBy { key }).await
    }

    /// The lines this machine swears of the carries its node told
    /// that left it for the other end's machine, each session gone
    /// and nothing refused, and no more than a machine keeps of one
    /// beside it; none where it keeps no key.
    fn sworn_to_the_other(&self, places: &Places) -> io::Result<Vec<Value>> {
        let Some(key) = places.sworn_by() else {
            return Ok(Vec::new());
        };
        let left = |carry: &&Value| {
            let said = |name: &str| carry.get(name).and_then(Value::as_str);
            let gone = carry.get("left") == Some(&Value::Bool(true));
            let between = said("from") == Some(&self.here) && said("to") == Some(&self.other);
            between && gone && carry.get("refused").is_none()
        };
        let own = self.store.told_carries_of(&self.here)?;
        let lines = own.iter().filter(left);
        let lines = lines.filter_map(|carry| sworn::swear(&key, carry));
        Ok(lines.take(sworn::KEPT_OF_ONE).collect())
    }

    /// Keeps `key`, which the other end says this machine swears its
    /// carries by, where that end is the machine kept as having made
    /// this one, over a link a key a hand pinned proved
    /// ([`Self::vouches_for_its_maker`]). Any other end's is let go,
    /// which the log says.
    pub(in crate::link) fn hear_swear_by(&mut self, key: &SwornBy) {
        let (here, other) = (&self.here, &self.other);
        let kept = if self.vouches_for_its_maker() {
            let kept = (self.places.as_ref()).map_or(Ok(()), |places| places.keep_sworn_by(key));
            kept.map_err(|error| {
                format!(
                    "the key {other} said for {here} to swear its carries by can't be kept: \
                     {error}"
                )
            })
        } else {
            Err(format!(
                "{other} said a key for {here} to swear its carries by, which {here} keeps \
                 only from the machine that made it, over a link a key a hand pinned proved"
            ))
        };
        if let Err(why) = kept {
            self.say_unsworn(&why);
        }
    }

    /// Keeps the sworn lines `carries` the other end says: those a
    /// worker this machine held to its name tells it of
    /// ([`Self::keeps_carries_told`]), under that worker's name
    /// ([`Places::keep_sworn_told`]), with how each one's carry
    /// landed where the worker said ([`landed::keep`]), and those a worker beside
    /// this one, which a pinned key proved, swore of carries to this
    /// machine ([`Places::keep_sworn`]): an end nothing proved could
    /// fill what this machine keeps of the name it says. Any other
    /// end's are let go, which the log says, as it says what refuses
    /// one that is kept.
    pub(in crate::link) fn hear_sworn(&mut self, carries: &[Value]) {
        let (here, other) = (&self.here, &self.other);
        let kept = match &self.places {
            None => Ok(()),
            Some(places) if self.keeps_carries_told() => places.keep_sworn_told(other, carries),
            Some(places) if self.hears_a_proven_sibling() => {
                places.keep_sworn(other, here, carries)
            }
            Some(_) => Err(format!(
                "{other} told of sworn carries, which {here} hears only from a worker it \
                 held to its name before its hello and from a worker beside it that a \
                 pinned key proved"
            )),
        };
        // A word of a landing is kept only of a telling that was.
        let landed = match (&kept, &self.places) {
            (Ok(()), Some(places)) if self.keeps_carries_told() => {
                landed::keep(&places.state, other, carries, jiff::Timestamp::now()).map(drop)
            }
            _ => Ok(()),
        };
        if let Err(why) = kept {
            self.say_unsworn(&why);
        }
        if let Err(error) = landed {
            self.say_unlanded(&error);
        }
    }

    /// Says in the log, where nothing was said so over this link
    /// yet, that what the other end told of how its carries landed
    /// isn't kept, and last the `error` that kept it out, which
    /// nothing bounds.
    fn say_unlanded(&mut self, error: &io::Error) {
        if !std::mem::replace(&mut self.carrying_back.sworn.refused, true) {
            said!(
                "what {} told of how its carries landed can't be kept, said once while this \
                 link stands: {error}",
                self.other
            );
        }
    }

    /// Says `why` in the log, where nothing was said so over this
    /// link yet.
    fn say_unsworn(&mut self, why: &str) {
        if !std::mem::replace(&mut self.carrying_back.sworn.refused, true) {
            said!("{why}; said once while this link stands");
        }
    }
}
