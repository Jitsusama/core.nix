//! A steer the other end carries, as this end hears it: what may
//! cross a link, the mark this machine's node lays of one the person
//! asked, the writing of it into its session's inbox here after
//! that, and the answer that it reached this machine.

use std::io;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::time::Instant;

use crate::carry::ordered;
use crate::link::membership::Hello;
use crate::link::steers::Following;
use crate::link::tally::Counted;
use crate::link::{End, Frame, send};
use crate::steer::{self, Crossed, Named, Steer, Written};
use crate::store::Store;
use crate::wire::marked::{Said, SteerCrossed};
use crate::wire::{Reply, Request, Response, Sprout};

/// How long an end waits for its node to mark a steer that crossed
/// before it delivers the steer unmarked. The node lays the mark in
/// its own memory once it proved the end its link's, so one slower
/// than this is stuck, and the person's words wait on it no longer:
/// the link's loop hears nothing else meanwhile.
const MARKED_WITHIN: Duration = Duration::from_secs(2);

/// How long an end asks its node for no mark once the node gave no
/// answer in [`MARKED_WITHIN`]: each steer that crosses meanwhile is
/// delivered unmarked at once, so a stuck node holds the link's
/// loop that long once in this time and no oftener.
const ASKED_AGAIN: Duration = Duration::from_secs(60);

/// The surface of a page that wrote words in the person's name: the
/// one surface whose steers reach a session only marked by it,
/// since a steer with no mark reads there as the person's own line.
const PAGE: &str = "page";

/// Why `steer` stays on this machine, where it does: one a page
/// asked goes only to an end that `said` it reads a steer's surface
/// ([`Hello::steers_surface`]), since the end of `other` would
/// otherwise deliver it unmarked. It stays whether or not its node
/// checked who asked, so nothing turns on what such an end makes
/// of an unchecked one. Every other steer crosses.
pub(in crate::link) fn stays_because(steer: &Steer, said: &Hello, other: &str) -> Option<String> {
    let page = steer.asked_as().0.as_deref() == Some(PAGE);
    (page && !said.steers_surface).then(|| {
        format!(
            "this machine's link with {other} is from before a steer could say its surface, \
             so a page's words stay here: say them from the launcher"
        )
    })
}

/// The person's bare words `said`, which a page asked on `other`,
/// as that machine's page's: `page@other`, beside `node@other` of a
/// node's own carry. An end writes them so where its node laid no
/// mark of them as the person's, since `other` didn't make this
/// machine: a session reads them as asked by that page and not by
/// the person, so it answers them and nothing is done in the
/// person's name on them. `other` is the name this end holds for
/// the machine it is linked with, never one the words carry. A
/// machine beside could say any such writer itself, so this lets
/// it say nothing it couldn't. Nothing where `said` does an act,
/// says the person typed it, or names another writer.
fn as_its_pages(said: &Value, other: &str) -> Option<Value> {
    let words = said.as_object()?;
    let bare = !words.contains_key("act") && !words.contains_key("typed");
    (bare && steer::claims_the_person(said)).then(|| {
        let mut words = words.clone();
        words.insert("from".to_owned(), format!("page@{other}").into());
        Value::Object(words)
    })
}

/// What an end holds of its node laying no mark of a steer.
#[derive(Debug, Default)]
pub(in crate::link) struct Unmarked {
    /// Whether the log was told, which it is once while the link
    /// stands.
    said: bool,
    /// When the node last gave no answer in [`MARKED_WITHIN`].
    silent: Option<Instant>,
}

/// What the other end says to `address` as the steer this end may
/// write, named and summed with nothing written yet. What claims to
/// be from the person goes only where the end it came `from` checked
/// who asked, as a node that can't tell, or an older one, never says
/// it did; and a line said typed, only from this machine's maker
/// ([`Steer::crossed`]).
fn taken(address: &str, said: &Value, from: Crossed) -> Result<(Steer, Named), String> {
    let steer = Steer::crossed(address, said, from)?;
    // Only the node where both sessions run proves who ordered a carry,
    // so none arrives from another machine.
    if said.get("act").and_then(Value::as_str) == Some(ordered::ACT) {
        return Err(
            "a carry is ordered only on the machine its session runs on, where \
                        its orchestrator is proved"
                .to_owned(),
        );
    }
    if steer::claims_the_person(said) && !from.checked {
        return Err(
            "the machine it was asked on didn't say it saw who asked, so it \
                        can't come from the person: that machine's mycelium may be too old \
                        to say, or it couldn't tell"
                .to_owned(),
        );
    }
    let named = steer.named();
    Ok((steer, named))
}

impl Following {
    /// Writes `steer` into its inbox here as it was `named` and names
    /// the file in at once, so its session reads it, following the
    /// talk it opens from the start.
    pub(in crate::link) fn delivered(&mut self, steer: &Steer, named: Named) -> Result<(), String> {
        named
            .written(&self.inboxes)
            .and_then(Written::named_in)
            .map_err(|error| format!("its inbox refused it: {error}"))?;
        if let Some(talk) = steer.talk() {
            self.carry_from((steer.address.clone(), talk.to_owned()), 0);
        }
        Ok(())
    }

    /// Delivers what the other end says to `address`, as an end does
    /// that asks no mark of it first.
    #[cfg(test)]
    pub(in crate::link) fn deliver(
        &mut self,
        address: &str,
        said: &Value,
        from: Crossed,
    ) -> Result<(), String> {
        let (steer, named) = taken(address, said, from)?;
        self.delivered(&steer, named)
    }
}

/// Asks the node on `node` to mark the steer `crossed` names, and
/// says why where it laid none: its own words where it refused, or
/// that it wasn't reached.
async fn marked_by(node: &Path, crossed: SteerCrossed) -> Result<(), String> {
    let unreached = |error: io::Error| format!("it wasn't reached: {error}");
    let stream = UnixStream::connect(node).await.map_err(unreached)?;
    let (reading, mut writing) = stream.into_split();
    let ask = Request::SteerCrossed(Said(Ok(crossed)));
    let mut ask = serde_json::to_vec(&ask).map_err(|error| unreached(error.into()))?;
    ask.push(b'\n');
    writing.write_all(&ask).await.map_err(unreached)?;
    let mut lines = BufReader::new(reading).lines();
    let line = lines.next_line().await.map_err(unreached)?;
    match line.as_deref().map(serde_json::from_str::<Reply>) {
        Some(Ok(Ok(Response::SteerCrossed))) => Ok(()),
        Some(Ok(Err(why))) => Err(format!("it refused: {why}")),
        _ => Err("it answered something else".to_owned()),
    }
}

impl<S: Store> End<S> {
    /// Hears a steer the other end carries, and answers as a start is
    /// answered whether it was delivered here.
    pub(in crate::link) async fn hear_steer(
        &mut self,
        frame: Frame,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let Frame::Steer {
            ask,
            address,
            steer,
            checked,
            surface,
        } = frame
        else {
            return Ok(());
        };
        let reply = self.steered(&address, &steer, checked, surface).await;
        send(writing, &Frame::Started { ask, reply }).await
    }

    /// Delivers a steer the other end carries to the session it names here,
    /// saying it reached this machine, where this end carries steers. A
    /// line it says the person typed is written so only where that end
    /// made this machine, by the proof its here-mark is kept by.
    ///
    /// By the same proof, a steer that end's node `checked` is marked
    /// by this machine's node before any of it is written, as one
    /// asked here is before it is named in ([`Self::marked`]): a link
    /// that ends while its node is asked leaves nothing in the inbox,
    /// and a mark of a steer its inbox then refuses stands for no
    /// file until the node's bounds drop it. The mark bears the `surface`
    /// that end said where the steer is the person's own words and the
    /// word is one a surface is named by, and the answer names it once
    /// the mark is laid. Said any other way, or of any other steer,
    /// the word is dropped, and never refused: it raises nothing, since
    /// whose words a steer is stays what `checked` and its mark say.
    /// One surface is held closer: a steer a page asked ([`PAGE`]) of
    /// which no mark was laid is refused and nothing of it written,
    /// since unmarked its session would read a page's words as the
    /// person's own line. So the person's bare words that a page
    /// asked on a proved machine that didn't make this one, its node
    /// having `checked` who asked, are written as that machine's
    /// page's ([`as_its_pages`]) and no mark is asked of them: a
    /// page's words between two machines then need no third.
    async fn steered(
        &mut self,
        address: &str,
        said: &Value,
        checked: bool,
        surface: Option<String>,
    ) -> Result<Response, String> {
        let here = self.here.clone();
        let makers = self.homed.made && self.proven;
        if self.following.is_none() {
            return Err(format!("{here} carries no steers over this link"));
        }
        let beside = checked && !makers && self.proved() && surface.as_deref() == Some(PAGE);
        let its_pages = (beside.then_some(said)).and_then(|said| as_its_pages(said, &self.other));
        let said = its_pages.as_ref().unwrap_or(said);
        let (steer, named) = taken(address, said, Crossed { checked, makers })?;
        let persons = steer::claims_the_person(said);
        let surface = surface.filter(|word| persons && Sprout::is_a_surface(word));
        let marked = checked && makers && self.marked(&steer, &named, surface.clone()).await;
        if !marked && surface.as_deref() == Some(PAGE) {
            return Err(format!(
                "{here} laid no mark of a steer a page asked on {}, so a page's words aren't \
                 delivered: say them from the launcher",
                self.other
            ));
        }
        if let Some(following) = self.following.as_mut() {
            following.delivered(&steer, named)?;
        }
        Ok(Response::Steered {
            machine: here,
            by: None,
            carries_on: false,
            carries_with: false,
            surface: surface.filter(|_| marked),
        })
    }

    /// Has this machine's node mark `steer`, `named` and not yet
    /// written, as one the person asked by `surface` on the machine at
    /// the other end, and says whether it did. A node that lays none,
    /// since it refused, wasn't reached or gave no answer in
    /// [`MARKED_WITHIN`], leaves the steer to be delivered unmarked, or
    /// refused where a page asked it: its session then reads it as
    /// words nobody vouched for. The log is
    /// told why once while the link stands, of the first such steer.
    /// One that gave no answer is asked of no steer for
    /// [`ASKED_AGAIN`] after, since the link hears nothing else while
    /// it waits.
    async fn marked(&mut self, steer: &Steer, named: &Named, surface: Option<String>) -> bool {
        let silent = |at: Instant| at.elapsed() < ASKED_AGAIN;
        if self.unmarked.silent.is_some_and(silent) {
            return false;
        }
        let crossed = SteerCrossed {
            from: self.other.clone(),
            address: steer.address.clone(),
            name: named.name().to_owned(),
            sha: named.sum().to_owned(),
            typed: steer.asked_as().1,
            surface,
        };
        let laid = match &self.node {
            Some(node) => {
                let asked = tokio::time::timeout(MARKED_WITHIN, marked_by(node, crossed));
                asked.await.unwrap_or_else(|_| {
                    self.unmarked.silent = Some(Instant::now());
                    let (within, again) = (MARKED_WITHIN.as_secs(), ASKED_AGAIN.as_secs());
                    Err(format!(
                        "it gave no answer in {within} s, so it is asked of no steer for \
                         {again} s"
                    ))
                })
            }
            None => Err("this end has no socket of it".to_owned()),
        };
        let Err(why) = laid else {
            return true;
        };
        if !std::mem::replace(&mut self.unmarked.said, true) {
            said!(
                "{}'s node laid no mark of a steer {} carried to {}, so it is delivered \
                 unmarked, or refused where a page asked it: {why}. This is said once while \
                 the link stands, whatever goes unmarked after it",
                self.here,
                self.other,
                steer.address
            );
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// What lies in `address`'s inbox in `inboxes`, in no order.
    fn held(inboxes: &Path, address: &str) -> Vec<String> {
        let mut held: Vec<String> = std::fs::read_dir(inboxes.join(address))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.path().extension().is_some_and(|it| it == "json"))
            .map(|entry| {
                let read: Value =
                    serde_json::from_str(&std::fs::read_to_string(entry.path()).expect("it reads"))
                        .expect("it is JSON");
                read.to_string()
            })
            .collect();
        held.sort();
        held
    }

    #[test]
    fn a_steer_as_the_person_crosses_only_where_the_other_end_saw_who_asked() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut following = Following::new(dir.path().to_owned());
        let pause = json!({"act": "pause", "from": "joel"});

        assert_eq!(
            following.deliver("SAK9FZ", &pause, Crossed::seen(false)),
            Err(
                "the machine it was asked on didn't say it saw who asked, so it can't come \
                 from the person: that machine's mycelium may be too old to say, or it \
                 couldn't tell"
                    .to_owned()
            ),
            "a pause as Joel nobody checked is refused, saying why"
        );
        assert!(
            following
                .deliver("SAK9FZ", &json!({"text": "hello"}), Crossed::seen(false))
                .is_err(),
            "so is a steer naming nobody, which the harness reads as the person"
        );
        assert_eq!(held(dir.path(), "SAK9FZ"), Vec::<String>::new());

        let own = json!({"text": "the build is done", "from": "machine"});
        following
            .deliver("SAK9FZ", &own, Crossed::seen(false))
            .expect("what an agent says as itself needs no check");
        following
            .deliver("SAK9FZ", &pause, Crossed::seen(true))
            .expect("a pause the other end checked is delivered");
        let mut wanted = vec![pause.to_string(), own.to_string()];
        wanted.sort();
        assert_eq!(held(dir.path(), "SAK9FZ"), wanted);
    }

    #[test]
    fn an_ordered_carry_never_crosses_a_link() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut following = Following::new(dir.path().to_owned());
        let ordered = json!({"act": "ordered-carry", "to": "tern", "why": "its camera",
                             "by": "WCJQSG", "from": "WCJQSG"});
        for checked in [false, true] {
            assert_eq!(
                following.deliver("SAK9FZ", &ordered, Crossed::seen(checked)),
                Err(
                    "a carry is ordered only on the machine its session runs on, where its \
                     orchestrator is proved"
                        .to_owned()
                ),
                "the far end can't prove who ordered it, checked or not"
            );
        }
        assert_eq!(held(dir.path(), "SAK9FZ"), Vec::<String>::new());
    }
}
