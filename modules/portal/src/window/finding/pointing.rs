//! What a look points at, opened where Joel is: Return on a look in
//! the finder's list hands a page on the web to the desktop's opener
//! (opener.rs), on a thread of its own, and the list stays for the
//! next; a file on this machine that is words or a picture is
//! handed over the same (looks/here.rs), and a file on another
//! machine is copied out of its quest's folder here and the copy
//! handed over (looks/whole.rs). Where the portal runs on
//! no desktop, as through ssh, or the look points at something
//! nothing here opens, the line says what it points at instead: an
//! address whole, which his terminal opens under the mouse and `y`
//! copies. A look at something on its session's own machine that
//! nothing here is handed (its screen, a diff, a file no copy is
//! named for) leads to that session's cell, as his launcher's Open
//! does: Return shows it, where what it points at is read.
//!
//! A look that asks only to be seen is answered so once its page
//! has opened, as his launcher answers one it opens
//! (looks/answer.rs): its session stops needing him and the look
//! leaves the list, whether a want stands behind it or only its
//! session's presence says it. One that led to its session's cell
//! is answered so as Return shows that cell, where it is read. One
//! nothing here opened or showed is answered nothing.
//!
//! A key of his that goes to a cell comes to it with no list open:
//! the key to the next that needs him, `:e` and `:b` of one he
//! names, `:bn` and `:bp`, the key back to the one before and
//! Return on a cell's row. Where that cell points him at a look
//! that asks only to be seen and is read in that cell, its session
//! is told so as the cell is shown, since he came to it, whichever
//! key it was. A look is told so once. A cell shown where a
//! session ended, or as the window starts, is none he went to, and
//! is told nothing.
//! A look at something that opens elsewhere, a page or a file, is
//! not seen by his coming to its cell, and nothing is opened: a
//! key that goes to a cell throws no page or file up over his
//! terminal. The line says the look and that `g x` opens what it
//! points at, his editor's pair for what is under its cursor,
//! which opens it as Return on its row would and has its session
//! told he saw it once it has opened, and no more than once. Where
//! nothing here opens it the pair says where it is and tells
//! nobody, and the line says what clears it. A look that asks more
//! than to be seen is his to answer and is told nothing on any
//! road; the line says it the same, with what answers it, and the
//! pair opens it and leaves it waiting on him.
//!
//! Return on a look that offers choices goes a level in instead
//! (levels.rs): its first row opens it as above and each row under
//! that is a choice, which Return tells its session as his
//! launcher's buttons do. Leaving the level tells nobody a thing.
//!
//! `dd` on a look, or `d` over looks selected, is his launcher's
//! Clear: each one's session is told he saw it with nothing opened
//! and nothing asked first, since it closes nothing, and the row
//! leaves as the node lists the looks again. One that wants a
//! choice or words of his, or whose session the node holds no cell
//! for, stays listed and the line says why.

use std::io::Write;
use std::sync::mpsc::Sender;

use serde_json::Value;
use terminal_kit::layout::cut;

use super::super::{Told, Window};
use super::asking::Answers;
use super::picks::Picks;
use super::taken::{self, Followed};
use super::turned::Turned;
use super::untaken::Untaken;
use crate::cells::{self, Cell};
use crate::finder::Found;
use crate::looks::answer::{self, Lowered, Pointed, Tell, Unsent};
use crate::looks::whole::Whole;
use crate::looks::whole::told::{self, Once, Pressed, Steer, Steered};
use crate::looks::{self, Kind, Look};
use crate::node::{Node, line, moved};
use crate::opener::Open;
use crate::reach::Asked;

/// The most squares of a choice's label a note says, so the name of
/// the cell told and how it went keep the rest of a narrow line.
pub(super) const PICKED: usize = 32;

/// The most looks kept as told he saw them, and the most kept
/// for `g x`: more than the node lists of looks its sessions have
/// yet to hear were seen, and than the cells he goes between.
const TOLD: usize = 32;

/// What the line says after what `g x` does with a look that asks
/// only to be seen and that nothing here opens: his coming tells
/// its session nothing, so what clears it is said.
const CLEARS: &str = " · dd in :Looks clears it";

/// What the line says of a look opened by the words it carried,
/// with why no copy of its file was made on the line under it.
/// Those words are the file as its look was raised, and one
/// written again since reads otherwise now: his launcher opens
/// them and says nothing, so he couldn't tell which he read.
const CARRIED: &str = "opened from the words its look carried, not from its file";

/// What a window keeps of the looks he came to cells for. It is
/// the window's and no finder's, whose own is forgotten as it is
/// put away.
#[derive(Debug, Default)]
pub(in crate::window) struct Beheld {
    /// The address of the cell a key of his came to, until the node
    /// says what its sessions point him at.
    pub(super) came: Option<String>,
    /// The address of the cell he asked the answers of
    /// (asking.rs), until the node says what its session asks.
    pub(super) asks: Option<String>,
    /// What the row under the line is to name, or named, of the
    /// answers to what a cell asks (picks.rs).
    pub(super) picks: Picks,
    /// The look he last came to each cell for, its session told he
    /// saw it, kept for `g x` in that cell to open what it points
    /// at, whatever other cells he has been to since.
    kept: Vec<Look>,
    /// What the sessions of the last looks he saw were told, so a
    /// look the node still lists as he comes again is told once.
    told: Vec<answer::Answer>,
    /// What he picked an answer of whose session was told, which
    /// keeps a question he answered from being his again
    /// (asking.rs).
    pub(super) answers: Answers,
    /// Where the line that tells a session his press opened nothing
    /// of its look's file is sent, on a thread that waits on the
    /// node in the window's place.
    pub(in crate::window) steers: Option<Sender<Steer>>,
    /// Where a line of his for a session is sent (`:Say`), on a
    /// thread that waits on the node in the window's place.
    pub(in crate::window) says: Option<Sender<line::Say>>,
    /// Where a session to be given pi's screen is sent (`:Pi`),
    /// on a thread that waits on the node in the window's place.
    pub(in crate::window) moves: Option<Sender<moved::Move>>,
    /// Each page handed to the opener that hasn't ended, by its
    /// address and in the order handed, with what is kept of a
    /// look whose whole file is copied here.
    pressed: Vec<(String, Option<Pressed>)>,
    /// Which sessions were told so, of which ending of which file.
    unopened: Once,
    /// What the line owes him of a look opened by the words it
    /// carried, and the cell being told he saw it: how telling it
    /// went is said next, over anything said now, so the two are
    /// said together then.
    aside: Option<(String, [String; 2])>,
    /// The answers the node handed on, until each one's session
    /// says what it made of it.
    pub(super) followed: Followed,
    /// The to-dos whose Done their sessions turned back.
    pub(super) turned: Turned,
    /// The to-dos he said are done that nothing has become of.
    pub(super) untaken: Untaken,
}

impl Beheld {
    /// None kept yet, and a thread that hands a session its line
    /// through `node` and has the window told how that went.
    pub(in crate::window) fn telling(tell: &Sender<Told>, node: &Node) -> Self {
        let heard = super::super::pointed(tell, Pointed::Unopened);
        let typed = super::super::pointed(tell, Pointed::Typed);
        let moved = super::super::pointed(tell, Pointed::Moved);
        Self {
            steers: Some(told::steering(node.clone(), heard)),
            says: Some(line::saying(node.clone(), typed)),
            moves: Some(moved::moving(node.clone(), moved)),
            ..Self::default()
        }
    }
}

impl<Out: Write> Window<Out> {
    /// The cell of the session that points at a look on its own
    /// machine, where nothing of the look is handed to an opener
    /// here and the node holds that cell: the one Return on such a
    /// look shows. A session's own question leads to its cell too,
    /// and so does what it waits on him to do: its cell is all
    /// either points at.
    pub(in crate::window) fn led_by(&self, look: &Look) -> Option<Cell> {
        let copied = self.opener.is_some() && look.whole.is_some();
        let leads = match look.kind {
            Kind::There => !copied,
            Kind::Asked | Kind::ToDo => true,
            _ => false,
        };
        let address = look.address.as_deref().filter(|_| leads)?;
        cells::at(&self.held, address)
    }

    /// Tells the session of a look Return led to its cell for that
    /// he saw it, where being seen is all it asks, as his launcher's
    /// Return on such a row does: what it points at is read in that
    /// cell, which the window shows now. Told nothing, it stayed
    /// listed and wanting him however often he went to it (Joel, 11
    /// December 2026: "i visit this, 20 times, and it doesn't go
    /// away"). How telling it went is said as for one opened.
    pub(super) fn seen_there(&mut self, look: &Look) {
        let by = look.by.clone();
        let Some(answer) = look.answer.clone() else {
            return;
        };
        let told = answer.clone();
        // A thread that has gone tells nobody: the look stays.
        if self.lowers.send(Tell { answer, by }).is_ok() {
            self.told_once(told);
        }
    }

    /// Keeps that a look's session is told he saw it, by what it
    /// is told: the node lists the look until its session has
    /// heard, and neither coming to its cell again before then nor
    /// the pair that opens it tells it more.
    fn told_once(&mut self, told: answer::Answer) {
        let all = &mut self.beheld.told;
        all.push(told);
        all.drain(..all.len().saturating_sub(TOLD));
    }

    /// Forgets that a look's session is told he saw it: what the
    /// pair handed over opened nothing, or nothing was there to
    /// tell it, so the pair pressed again tells it yet.
    fn tells_yet(&mut self, told: &answer::Answer) {
        self.beheld.told.retain(|kept| kept != told);
    }

    /// Asks the node what its sessions point him at, as a key of
    /// his comes to a cell: that cell may point him at a look,
    /// which no list is open to read.
    pub(super) fn comes_for_its_look(&mut self) {
        // A thread that has gone opens nothing: its ask stays said.
        // What the row asked for its answers says this too, once.
        let asked = self.beheld.picks.waits_on(&self.cell.address);
        if asked || self.gathers.send(Asked::Lines).is_ok() {
            self.beheld.came = Some(self.cell.address.clone());
        }
    }

    /// Tells the session of the look the cell shown points him at,
    /// among what the node's `sessions` say, that he saw it, where
    /// being seen is all it asks, it is read in this cell and it
    /// wasn't told so already: a key of his came to its cell, and
    /// a cell that only says its look needed him still however
    /// often he came (Joel, 11 December 2026: "i visit this, 20
    /// times, and it doesn't go away"). One that opens elsewhere is
    /// told nothing by his coming: told so, a page he had not seen
    /// left his launcher unopened (15 December 2026). Nothing is
    /// opened by a key that only goes on. It is kept whole for
    /// `g x`, which tells its session once it has opened, and the
    /// line says so, and what clears it where nothing here opens
    /// it. One that asks more of him is his to answer and is told
    /// nothing: it is kept for the pair and said the same, with
    /// what answers it where its choices are answered from here,
    /// so the pair that opens one look opens the other (he pressed
    /// it over a picture with three choices, 12 December 2026, and
    /// nothing opened). Where the cell waits on him for more looks
    /// than one, it is the newest, whatever that asks.
    pub(super) fn sees_what_it_came_for(&mut self, sessions: &[Value]) {
        let all = cells::sessions(&self.held);
        let by = |id: &str| {
            let cell = all.iter().find(|cell| cell.session == id)?;
            Some((cell.address.clone(), cell.name.clone()))
        };
        let here = Some(self.cell.address.as_str());
        let looks = looks::among(sessions, cells::now(), by);
        let untold = |answer: &answer::Answer| !self.beheld.told.contains(answer);
        let its = |look: &&Look| look.address.as_deref() == here;
        // The newest of this cell's that waits on him, whatever it
        // asks: one told he saw it waits on him no more.
        let waits = |look: &&Look| its(look) && look.answer.as_ref().is_none_or(untold);
        let Some(look) = looks.iter().find(waits) else {
            return;
        };
        // One read here is seen as he comes; one that asks more
        // than to be seen is told nothing.
        if self.led_by(look).is_some() {
            self.seen_there(look);
            return;
        }
        // One that opens elsewhere is seen once it has opened: it
        // is kept whole, for the pair that opens it to tell.
        let kept = look.clone();
        let mut opens = self.opens_by(&kept);
        if answer::offered(&kept) {
            opens.push_str(" · :Looks answers it");
        } else if kept.answer.is_some() && self.handed(&kept).is_none() {
            opens.push_str(CLEARS);
        }
        self.modes.note = Some(vec![format!("Look: {}", kept.title), opens]);
        // One look is kept for a cell, the last he came to it for.
        let all = &mut self.beheld.kept;
        all.retain(|look| look.address != kept.address);
        all.push(kept);
        all.drain(..all.len().saturating_sub(TOLD));
    }

    /// What the line says `g x` does with a look he came for:
    /// what it opens, a page by its address and a file by its
    /// name, as its opening is said, so he reads where a page is
    /// before he asks for it. Where nothing here opens it the pair
    /// only says where it is, and the line says that.
    fn opens_by(&self, look: &Look) -> String {
        match self.handed(look) {
            Some(open) => format!("g x opens {}", looks::called(look, open.whole.as_ref())),
            None => "g x says where it is".to_owned(),
        }
    }

    /// What of a look the desktop's opener is handed, where one
    /// serves this window and something of the look opens here.
    fn handed(&self, look: &Look) -> Option<Open> {
        // What is the same on every machine or lies on this one is
        // handed over as it is; a file on another is copied out of
        // its quest's folder here first, where its look names one,
        // or written out from the words its want carried whole.
        let as_it_is = looks::opens(look).map(|target| (target.to_owned(), None));
        let copied = || Some((look.target.clone(), Some(looks::whole::had(look)?)));
        let open = self.opener.zip(as_it_is.or_else(copied));
        open.map(|(with, (target, whole))| Open {
            with,
            target,
            whole,
        })
    }

    /// The look he came to the cell shown for, which `g x` opens.
    fn beheld_here(&self) -> Option<&Look> {
        let here = Some(self.cell.address.as_str());
        let shown = |look: &&Look| look.address.as_deref() == here;
        self.beheld.kept.iter().find(shown)
    }

    /// Opens what the look he came to this cell for points at, at
    /// his `g x`, as Return on its row would, and so has its
    /// session told he saw it once it has opened, where that is
    /// all it asks; with none, the line says so and what lists
    /// every cell's.
    pub(in crate::window) fn opens_what_it_beheld(&mut self) {
        let Some(mut look) = self.beheld_here().cloned() else {
            let none = "no look to open here".to_owned();
            self.modes.note = Some(vec![none, ":Looks lists them".to_owned()]);
            return;
        };
        // Its session is told he saw it once: told already, or to
        // be once a page the pair handed over has opened, the pair
        // tells it no more. Return on its row keeps no such word,
        // and tells at each opening.
        let told = |answer: &answer::Answer| self.beheld.told.contains(answer);
        if look.answer.as_ref().is_some_and(told) {
            look.answer = None;
        }
        let waited = self.lowering.len();
        self.points(&look);
        if let Some(answer) = look.answer.filter(|_| self.lowering.len() > waited) {
            self.told_once(answer);
        }
    }

    /// Tells the session of each look on rows of the finder's list,
    /// from the first of them to the last, that he saw it, and says
    /// so: a key of his own took those rows, as his launcher's Clear
    /// takes one. A look that asks more than to be seen is told
    /// nothing and the line says what holds it. Whether any of the
    /// rows was a look.
    pub(super) fn clears(&mut self, (first, last): (usize, usize)) -> bool {
        let rows = self.finding.found.get(first..=last).unwrap_or_default();
        let look = |row: &Found| match row {
            Found::Look(look) => Some(look.clone()),
            _ => None,
        };
        let looks: Vec<Look> = rows.iter().filter_map(look).collect();
        let Some(only) = looks.first().filter(|_| looks.len() == 1) else {
            return self.clears_several(&looks);
        };
        let by = &only.by;
        let tell = only.answer.clone().map(|answer| Tell {
            answer,
            by: by.clone(),
        });
        // A thread that has gone tells nobody: the look stays.
        let said = match tell.map(|tell| self.lowers.send(tell)) {
            Some(Ok(())) => format!("telling {by} you saw it"),
            Some(Err(_)) => format!("couldn't tell {by} you saw it"),
            None if answer::offered(only) => {
                "it wants an answer of yours: Return lists them".to_owned()
            }
            None if only.asks => "it wants an answer of yours, given in its cell".to_owned(),
            None => format!("nothing here can tell {by} you saw it"),
        };
        self.modes.note = Some(vec![said]);
        true
    }

    /// Tells each session of several looks he saw its look, and
    /// says how many were told and how many stay listed, asking
    /// more than to be seen. Whether there was a look at all.
    fn clears_several(&mut self, looks: &[Look]) -> bool {
        if looks.is_empty() {
            return false;
        }
        let tell = |look: &Look| {
            let by = look.by.clone();
            Some(Tell {
                answer: look.answer.clone()?,
                by,
            })
        };
        let tells = looks.iter().filter_map(tell);
        let told = tells.filter(|tell| self.lowers.send(tell.clone()).is_ok());
        let told = told.count();
        let all = looks.len();
        let telling = format!("telling {told} of {all} looks' sessions you saw them");
        self.modes.note = Some(match all - told {
            _ if told == 0 => vec!["no look among these rows asks only to be seen".to_owned()],
            0 => vec![telling],
            stay => vec![telling, format!("{stay} left listed")],
        });
        true
    }

    /// Tells the session of the look he went in to which of its
    /// choices he picked, the `nth`, and says so, back in the list
    /// of looks. It's told only while the look the node lists now
    /// is the one he read (looks/answer.rs): of one that has gone
    /// or is another nothing is sent, and the line says which. A
    /// session's own question is answered the same (asking.rs)
    /// and is his no more once it is told; its list, where it
    /// was floated over its cell from no other list, is put away,
    /// and he stands in the cell he told.
    pub(super) fn answers_with(&mut self, drawn: &Look, nth: usize) {
        let stands = self.stands_now(drawn);
        let said = self.tells_its_pick(drawn, stands.as_ref(), nth);
        if self.finding.outer.is_empty() {
            self.forgets();
            self.modes.stand(&[]);
        } else {
            self.out();
        }
        self.modes.note = Some(vec![said]);
    }

    /// Tells the session that asks `drawn` he picked its `nth`
    /// choice, where `stands` is that look as it stands now, and
    /// gives what the line says of it: that it is being told, or
    /// why nothing was sent.
    pub(super) fn tells_its_pick(
        &mut self,
        drawn: &Look,
        stands: Option<&Look>,
        nth: usize,
    ) -> String {
        let label = drawn.offers.choices.get(nth);
        let label = cut(label.map_or("", |choice| &choice.label), PICKED);
        let by = &drawn.by;
        let tell = answer::picked(drawn, stands, nth).map(|answer| Tell {
            answer,
            by: by.clone(),
        });
        // A thread that has gone tells nobody: the look stays.
        match tell.map(|tell| self.lowers.send(tell)) {
            Ok(Ok(())) => {
                let now = (self.clock)();
                self.beheld.answers.keeps(drawn, now);
                self.beheld.untaken.said(drawn, now);
                format!("telling {by} you picked \"{label}\"")
            }
            Ok(Err(_)) => format!("couldn't tell {by} you picked \"{label}\""),
            Err(Unsent::Gone) if drawn.kind == Kind::Asked => {
                "that question is gone: nothing was sent".to_owned()
            }
            Err(Unsent::Gone) if drawn.kind == Kind::ToDo => {
                "that to-do is gone: nothing was sent".to_owned()
            }
            Err(Unsent::Gone) => "that look is gone: nothing was sent".to_owned(),
            Err(Unsent::Another) => format!("{by} asks something else now: nothing was sent"),
            Err(Unsent::Unnamed) => format!("nothing here can tell {by} you picked \"{label}\""),
            Err(Unsent::Long) => format!("\"{label}\" is too long to send from here"),
        }
    }

    /// Has the page or the file here a look points at opened, and
    /// says so; or says what it points at where nothing here opens
    /// it.
    pub(super) fn points(&mut self, look: &Look) {
        let Some(open) = self.handed(look) else {
            self.modes.note = Some(vec![looks::said(look)]);
            return;
        };
        let said = format!("opening {}", looks::called(look, open.whole.as_ref()));
        // A thread that has gone opens nothing: the address is said.
        let target = open.target.clone();
        let pressed = match &open.whole {
            Some(Whole::Copy(kept) | Whole::Either(kept, _)) => Some(Pressed::of(look, kept)),
            _ => None,
        };
        let sent = self.browses.send(open).is_ok();
        let said = if sent { said } else { looks::said(look) };
        self.modes.note = Some(vec![said]);
        // What tells its session he saw it waits on the opener: each
        // page handed over waits its own turn, answer or none, since
        // the opener ends them in the order they were handed.
        if sent {
            let by = look.by.clone();
            let tell = look.answer.clone().map(|answer| Tell { answer, by });
            self.beheld.pressed.push((target.clone(), pressed));
            self.lowering.push((target, tell));
        }
    }

    /// Has the session of a look he pressed told that the press
    /// opened nothing of its file, the copier having ended with
    /// `code`, once for each such ending of each file, and gives
    /// what the line says of it.
    fn tells_unopened(&mut self, pressed: Pressed, code: i32) -> String {
        let Some(steer) = pressed.steer(code) else {
            return "its session isn't held here to be told".to_owned();
        };
        let by = steer.by.clone();
        if !self.beheld.unopened.first(&steer.of) {
            return format!("{by} was told so before");
        }
        let of = steer.of.clone();
        // A thread that has gone tells nobody: his next press does.
        let steers = self.beheld.steers.as_ref();
        if steers.is_some_and(|steers| steers.send(steer).is_ok()) {
            return format!("{by} is being told so");
        }
        self.beheld.unopened.back(&of);
        format!("nothing here can tell {by} so")
    }

    /// Says an opener that failed, with the address it was handed,
    /// so he still has it, and where a copier ended short of a
    /// look's whole file has its session told so; one that went
    /// well says nothing more, and has each session whose look it
    /// opened told he saw it. How telling one went is said by the
    /// cell's name, as being told until its session has taken it,
    /// and once the node has it the list is asked for again.
    pub(in crate::window) fn opened(&mut self, pointed: Pointed) {
        let words = matches!(pointed, Pointed::Said(_));
        let todo = match &pointed {
            Pointed::Done(_, todo) => Some(todo.clone()),
            _ => None,
        };
        let opened = match pointed {
            Pointed::Page(opened) => opened,
            Pointed::Typed(went) => return self.said_went(went),
            Pointed::Moved(went) => return self.move_went(went),
            Pointed::Unopened(Steered { by, of, went }) => {
                // One the node didn't take is told at his next press.
                if let Err(why) = went {
                    self.beheld.unopened.back(&of);
                    let untold = format!("couldn't tell {by} its look didn't open: {why}");
                    self.modes.note = Some(vec![untold]);
                }
                return;
            }
            Pointed::Seen(Lowered { by, went, picked })
            | Pointed::Said(Lowered { by, went, picked })
            | Pointed::Done(Lowered { by, went, picked }, _) => {
                // A look its session was told of is no longer the
                // node's to list: the list is asked for again, so
                // the row leaves with no key of his.
                if went.is_ok() {
                    self.read_lines();
                }
                // What he did is said as he did it: a choice by
                // what it read as, and words of his as he said them.
                let pick = picked.is_some();
                let verb = if words { "said" } else { "picked" };
                let did = picked.map_or_else(
                    || "saw it".to_owned(),
                    |gave| format!("{verb} \"{}\"", cut(&gave, PICKED)),
                );
                let told = went.is_ok();
                if !told {
                    // A look whose session wasn't told stays listed,
                    // and his next coming to its cell tells it; a
                    // question its session wasn't told his pick of
                    // is his to answer again, and no other is.
                    self.beheld.told.clear();
                    if pick {
                        self.beheld.answers.gives_back(&by);
                    }
                    // The line says the node didn't take it.
                    if let Some(key) = &todo {
                        self.beheld.untaken.settled(key);
                    }
                }
                // The node handed it on, which is not yet its
                // session taking it (taken.rs).
                let said = match &went {
                    Ok(_) => taken::telling(&by, &did),
                    Err(why) => format!("couldn't tell {by} you {did}: {why}"),
                };
                // A look he came for still says what opens it.
                let opens = self.beheld_here().filter(|look| told && look.by == by);
                let opens = opens.map(|look| self.opens_by(look));
                let aside = self.beheld.aside.take_if(|(of, _)| *of == by);
                let aside = aside.into_iter().flat_map(|(_, aside)| aside);
                let said = [said].into_iter().chain(aside).chain(opens);
                self.modes.note = Some(said.collect());
                // Its session may have refused it already.
                if let Ok(talk) = went {
                    self.beheld.followed.follows((talk, by), did, pick, todo);
                    self.says_what_became();
                }
                return;
            }
        };
        // The first handed over of that address is the one that ended.
        let ended = self
            .lowering
            .iter()
            .position(|(target, _)| *target == opened.target);
        let seen = ended.and_then(|at| self.lowering.remove(at).1);
        let pressed = &mut self.beheld.pressed;
        let at = pressed
            .iter()
            .position(|(target, _)| *target == opened.target);
        let pressed = at.and_then(|at| pressed.remove(at).1);
        match opened.went {
            // A thread that has gone tells nobody: the look stays.
            Ok(()) => {
                let aside = opened.uncopied.map(|why| [CARRIED.to_owned(), why]);
                let told = seen.map(|tell| {
                    let (by, answer) = (tell.by.clone(), tell.answer.clone());
                    let sent = self.lowers.send(tell).is_ok();
                    if !sent {
                        self.tells_yet(&answer);
                    }
                    (by, sent)
                });
                self.beheld.aside = None;
                match (aside, told) {
                    (Some(aside), Some((by, true))) => self.beheld.aside = Some((by, aside)),
                    (Some(aside), _) => self.modes.note = Some(aside.to_vec()),
                    (None, _) => {}
                }
            }
            Err(why) => {
                // Nothing opened, so nobody is told: the pair may.
                if let Some(tell) = seen {
                    self.tells_yet(&tell.answer);
                }
                let failed = format!("couldn't open it: {why}");
                let told = pressed.zip(opened.code);
                let told = told.map(|(pressed, code)| self.tells_unopened(pressed, code));
                let said = [failed, opened.target].into_iter().chain(told);
                self.modes.note = Some(said.collect());
            }
        }
    }
}
