//! A session's row, made ready for the launcher as Agents.qml's madeAnew
//! made it: its name, what it says at its right and in its note, its
//! glyph's and hue's roles, how deep it sits, what Return does and its
//! acts by id, and itself as it reads ranked flat. The launcher draws it
//! and maps each act's id to what it does; it works nothing out.
//!
//! Long because its cases are near two fifths of it: each part of a row
//! (its words, mark, folding and acts) is built by the same helpers from
//! a session's record, so the cases stay beside what they check.

use std::collections::HashSet;

use serde::Serialize;
use serde_json::{Value, json};

use crate::address;
use crate::figures::{self, Item};
use crate::joels::JoelCan;
use crate::said::{Said, fill};
use crate::session::{self, Session};
use crate::standing::{self, Stands};
use crate::tree::{self, Laid, Member};
use crate::wants::relayed;

/// The vocabulary's words a row says: the agents' own, those for a
/// session elsewhere (`agents:machine`) and those for what it wants
/// (`agents:wants`); the names a drawer gives its facts, each
/// `agents:<id>`'s by its id; and Sessions to Reopen's, with Reopen's
/// for a folder gone (`agents:to-reopen`, `verb:agents:to-reopen:one`).
#[derive(Debug, Default)]
pub struct Words {
    pub agents: Said,
    pub machine: Said,
    pub wants: Said,
    pub names: Said,
    pub to_reopen: Said,
    pub reopen_one: Said,
    pub landed: Said,
    /// Carried's, for each carry's row (carries.rs).
    pub carried: Said,
    /// Recent's, for what its place says of what it holds.
    pub recent: Said,
    /// Starts Stopped's, for its row and drawer (`starts_stopped.rs`).
    pub starts: Said,
    /// What Starts Stopped's drawer tells.
    pub starts_tell: Said,
    /// A session's acts' names and marks, by their ids (`talk` is Talk).
    pub acts: Said,
    pub act_glyphs: Said,
    /// How a talk went, by its stage, and its parts' names (talks.rs).
    pub talk_stages: Said,
    pub talk_parts: Said,
    /// What the mycelium's places say of cells, of what a cell spends
    /// and of what it holds (`agents:cells`, `agents:spend` and
    /// `agents:footprint`), and the marks their parts wear, by their
    /// ids (`spend` is cost).
    pub cells: Said,
    pub spend: Said,
    pub footprint: Said,
    pub part_glyphs: Said,
    /// The words of the places of Networks, Machines, Health and
    /// Footprint, each read by its thing's id (spoken.rs).
    pub places: crate::spoken::Spoken,
}

impl Words {
    /// The words from the launcher's vocabulary's text.
    pub fn from_vocabulary(text: &str) -> serde_json::Result<Self> {
        Ok(Self {
            agents: Said::of_thing(text, "agents")?,
            machine: Said::of_thing(text, "agents:machine")?,
            wants: Said::of_thing(text, "agents:wants")?,
            names: Said::names_under(text, "agents")?,
            to_reopen: Said::of_thing(text, "agents:to-reopen")?,
            reopen_one: Said::of_thing(text, "verb:agents:to-reopen:one")?,
            landed: Said::of_thing(text, "agents:landed")?,
            carried: Said::of_thing(text, "agents:carried")?,
            recent: Said::of_thing(text, "agents:recent")?,
            starts: Said::of_thing(text, "agents:starts-stopped")?,
            starts_tell: Said::tells_of(text, "agents:starts-stopped")?,
            acts: Said::names_under(text, "verb:agent")?,
            act_glyphs: Said::glyphs_under(text, "verb:agent")?,
            talk_stages: Said::of_thing(text, "orchestrators:talk")?,
            talk_parts: Said::names_under(text, "orchestrators:talk")?,
            cells: Said::of_thing(text, "agents:cells")?,
            spend: Said::of_thing(text, "agents:spend")?,
            footprint: Said::of_thing(text, "agents:footprint")?,
            part_glyphs: Said::glyphs_under(text, "agents")?,
            places: crate::spoken::Spoken::from_vocabulary(text)?,
        })
    }
}

/// What a row is made from beyond the session's own record, each as its
/// daemon tells of it.
pub struct Known<'a> {
    /// Who has something Joel can do now.
    pub joel_can: &'a JoelCan,
    /// The machine's queue of heavy work.
    pub jobs: &'a [Value],
    /// What a session spent today, by pi's id for it (spend-watch).
    pub spent: &'a dyn Fn(&str) -> Option<String>,
    /// What a quest and those under it spent today in all, by its id.
    pub family: &'a dyn Fn(&str) -> Option<String>,
    /// What the harness lists an orchestrator as, its short name and its
    /// quest's title, by its address.
    pub listed: &'a dyn Fn(&str) -> Option<(String, String)>,
    /// Whether a session has a window to go to.
    pub windowed: &'a dyn Fn(Session) -> bool,
    /// Whether the screen is shared, so no amount is said.
    pub sharing: bool,
    /// How many to-dos a quest waits on Joel for, which its session's
    /// Close says stay.
    pub needs: &'a dyn Fn(&str) -> usize,
    /// The theme's mark for the shape a session's team is drawn by, by
    /// pi's id for the session leading it (shape.rs).
    pub shape: &'a dyn Fn(&str) -> Option<&'static str>,
    /// Whether Joel put off what a session wants of him, for the hour
    /// Put It Off holds it (wants.rs's `PutOff`).
    pub put_off: &'a dyn Fn(Session) -> bool,
    /// The realm's map, by its address, where the daemon was told of one
    /// (`--map`): each session's place on it hangs from there. None where
    /// the machine serves no map, so no row offers a link that leads
    /// nowhere.
    pub map: Option<&'a str>,
    /// This machine, as the node names it, which a quest on another is
    /// carried home to: the machine of a session here, so none while no
    /// session runs here, and no row then offers a carry the node
    /// couldn't place.
    pub home: Option<&'a str>,
    /// What a machine is said as, by its whole name: the name its node
    /// says a person can say, where that names it alone (called.rs).
    pub called: &'a dyn Fn(&str) -> String,
}

/// Where a row is placed: how deep, and whether it orchestrates others.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub depth: usize,
    pub orchestrates: bool,
}

/// A session's row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub key: String,
    pub name: String,
    /// The words typing finds it by beyond its name: its address, folder
    /// and quest, and what the harness lists an orchestrator as.
    pub also: String,
    pub glyph: &'static str,
    /// The mark it wears while it doesn't wait on Joel, its team's shape
    /// or the agent's, which For You's rows keep: every session there
    /// waits on him, and the person with a clock is a to-do's there
    /// (ForYou.js).
    pub mark: &'static str,
    /// The hue it wears while it doesn't wait on Joel, the warning's as its
    /// limit nears, which For You keeps with its mark.
    pub mark_hue: &'static str,
    pub hue: &'static str,
    pub side: String,
    pub side_items: Vec<Item>,
    pub note: String,
    /// What the machine it is on is called (called.rs), where that is
    /// said in place of its whole name: the shell words its own lines
    /// of a session elsewhere from it, and matches by the whole name.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub called: String,
    /// What it asks Joel, on one line: its line, or where that is held
    /// back, draws nothing or is none, its whole ask cut as a line is
    /// (`asked_and_noted`), which its drawer says as prose where its
    /// line is only missing. "" where it asks him nothing or nothing
    /// of the ask is served. For You's row of the ask names itself by
    /// this, so the shell draws no presence's line it would have to
    /// weigh itself.
    pub asked: String,
    pub depth: usize,
    /// Whether it orchestrates others, so its drawer says what its whole
    /// orchestration spent.
    pub orchestrates: bool,
    /// Out of reach, so it does nothing.
    pub gone: bool,
    /// Whether it waits on Joel: it needs him, or it parked with its want
    /// his still open, which For You lists as waiting too, so its row and
    /// those over it wear his mark either way.
    pub waits_on_joel: bool,
    /// How it would stand wanting nothing, when it wants Joel but he put it
    /// off for the hour: it wears his mark, quietly, yet waits on him for
    /// nothing (`worn`), so it counts as it would stand without the want
    /// (`counts_as`). None when nothing it wants is put off.
    #[serde(skip)]
    pub unwanted: Option<Stands>,
    pub state: &'static str,
    /// How it stands in words, among its side's items too: For You's
    /// heading over the cell says it alone, without its figures.
    pub doing: String,
    pub returns: &'static str,
    pub acts: Vec<&'static str>,
    /// What Close's ask says stays, where it has a Close, so the launcher
    /// asks it as served rather than working it out from the session's
    /// folder; "" where it has none.
    pub leaves: String,
    /// Joel's talk to it on its way to an answer, its id and stage, so
    /// the launcher ties what it says of the talk to the row; none
    /// where no talk waits.
    pub talk: Option<serde_json::Value>,
    /// Its place on the realm's map, as a link a browser opens, where the
    /// daemon was told of a map; none where it wasn't. Served only as
    /// what its Map act opens (`act`).
    #[serde(skip)]
    pub on_map: Option<String>,
    /// The carry that brings it home, its quest and this machine, where
    /// it runs on another. Served only as what its Carry Home act has
    /// the shell ask the node (`act`).
    #[serde(skip)]
    pub carries_home: Option<(String, String)>,
    /// What this machine is called, where its Carry Home names it and
    /// that is another name than its whole one: what the act's line
    /// says beside the ask, which names it whole (`act`).
    #[serde(skip)]
    pub home_called: String,
    pub ranked: Ranked,
}

/// A row as it reads ranked flat: at no depth, whom it's under leading
/// its note and what it says at its right, given way first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ranked {
    pub note: String,
    pub side: String,
    pub side_items: Vec<Item>,
    pub belongs: String,
}

/// An orchestration's members that only wait, folded into one row named
/// by how many stand each way, "22 listening, 3 paused", holding theirs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Fold {
    pub key: String,
    pub name: String,
    pub glyph: &'static str,
    pub hue: &'static str,
    pub depth: usize,
    pub held: Vec<Shown>,
}

/// One entry of Agents' list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Shown {
    Session(Box<Row>),
    Fold(Fold),
}

impl Shown {
    pub fn key(&self) -> &str {
        match self {
            Self::Session(row) => &row.key,
            Self::Fold(fold) => &fold.key,
        }
    }
}

const BETWEEN: &str = " \u{b7} ";

fn joined(parts: &[&str]) -> String {
    parts
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(BETWEEN)
}

/// What it works on, less the lead its row's name already says: the
/// record's `worksOn` leads with its quest's title (SessionDrawer.about).
pub fn about(works: &str, titles: &[&str]) -> String {
    titles
        .iter()
        .filter(|title| !title.is_empty())
        .find_map(|title| works.strip_prefix(&format!("{title}: ")))
        .unwrap_or(works)
        .to_owned()
}

/// What a session `asks` him, "" where nothing, and what its row notes
/// of it: that, else what it is for (`mission::purpose`), else what it
/// works on (`about`), which is its quest's and so the same on every
/// session of one.
///
/// What it asks is as its drawer says it (`drawer::wanted`): its line
/// on one line, its whole ask so where only the line is held back, or
/// that it asks something that can't be shown where nothing of the
/// ask is served. Read as the presence
/// writes it, the note drew the very letters the record beside it
/// held back; then, with a held line read as none, a row needing his
/// yes said what its session works on where the ask stands (councils,
/// 2026-12-11). Only a session that asks him is read, where each
/// row's line was weighed at every making and most thrown away.
///
/// What it works on is put on one line as the kit holds words from
/// outside to one. It is a session's words as its want's line is
/// and stands in the same place, after which machine and under whom,
/// and it went out as written: a break or a mark that turns text
/// round in it bent the row as the line once did, on every row that
/// asks nothing (two readers of a later council, 2026-12-11). It is
/// not cut as the line is: the shell cuts a row's note to its width,
/// and a case on niri holds that the note says it whole.
///
/// The ask is served apart too (`Row::asked`): For You's row of a
/// session that asks him named itself by the presence's own line, read
/// in the shell as it is written, so a payload held back on every row
/// of this daemon's was drawn there all the same (Y2YBTS, 2026-12-11).
/// A held line with no ask served beside it is served as no ask, not
/// as the words that it can't be shown: the shell names the row by
/// its session then, and what it types to the session as his never
/// quotes this daemon's own words as what was asked (a council, the
/// same day). Whether what is noted is those words is told with it
/// (`launchers`), which is not whether the line is held: a held line
/// beside an ask in words is noted and served as that ask.
///
/// A want whose line draws nothing, or that says none, is noted and
/// served as its whole ask on one line where that is words: the row
/// has nothing under it to say the ask, as a drawer has its prose
/// (`drawer::Under`), and it noted the work in the ask's place (two
/// readers of a later council). One past a line's letters is cut
/// there with the cut's mark, in the note and in what is served as
/// asked alike.
fn asked_and_noted(session: Session, asks: bool, title: &str, words: &Words) -> (String, String) {
    let presence = session.presence();
    let wants = presence
        .and_then(|presence| presence.get("wants"))
        .filter(|_| asks);
    let (noted, launchers) = wants.map_or_else(
        || (String::new(), false),
        |wants| crate::drawer::wanted(wants, words, crate::drawer::Under::Nothing),
    );
    if !noted.is_empty() {
        let asked = if launchers {
            String::new()
        } else {
            noted.clone()
        };
        return (asked, noted);
    }
    let asked = String::new();
    let purpose = crate::mission::purpose(session);
    if !purpose.is_empty() {
        return (asked, purpose);
    }
    let quest = text(presence, "/questInfo/id").unwrap_or("");
    let working = about(
        crate::kept_titles::works(text(presence, "/worksOn").unwrap_or(""), quest),
        &[title, text(presence, "/questInfo/title").unwrap_or("")],
    );
    (asked, terminal_kit::layout::spaced(&working))
}

/// What a session does, as its row says it: what it wants of Joel, its
/// place in line, or the word for how it stands.
fn doing(stands: Stands, session: Session, known: &Known, words: &Words) -> String {
    match stands {
        Stands::Off => String::new(),
        Stands::Needs => {
            let kind = session
                .presence()
                .and_then(|presence| presence.pointer("/wants/kind"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let said = words.wants.word(kind);
            (if said.is_empty() {
                words.wants.word("question")
            } else {
                said
            })
            .to_owned()
        }
        // One whose waiting job says no place says nothing here: it is
        // counted in line all the same, and may be held for memory.
        Stands::InLine => {
            session::place_in_line(known.jobs, session.id()).map_or_else(String::new, |place| {
                words
                    .agents
                    .fill("inLine", &[("place", &session::ordinal(place))])
            })
        }
        _ => words.agents.word(stands.id()).to_owned(),
    }
}

/// What a presence says at `field`, a JSON pointer, as words.
fn text<'a>(presence: Option<&'a Value>, field: &str) -> Option<&'a str> {
    presence?.pointer(field)?.as_str()
}

/// What else a row is found by: an orchestration's short id and title as
/// its quest lists them, then the words a session standing at the top goes
/// by, each after a space.
fn known_as(listed: Option<(String, String)>, keywords: &[&str]) -> String {
    let mut known = listed.map_or_else(String::new, |(short, title)| format!(" {short} {title}"));
    for keyword in keywords {
        known.push(' ');
        known.push_str(keyword);
    }
    known
}

/// What a session's row notes: the machine it's on where it isn't here,
/// then its `note`, which one out of reach doesn't say but while it still
/// `asks`, its want riding out its machine's redial (`Session::rides`).
/// One this machine only hears of (wants/relayed.rs) says that it is
/// acted on there, since its row offers no act that steers it
/// (`standing::acts_afar`): a row short of Talk, Pause and Stop with
/// nothing saying why reads as a broken one (DM2UB0, 2026-12-18). A
/// vocabulary from before that word says the machine as any does. The
/// machine is said as `called` says it, a cloud machine by its short
/// name.
fn noted(
    session: Session,
    note: &str,
    asks: bool,
    (words, called): (&Words, &dyn Fn(&str) -> String),
) -> String {
    let afar = relayed::on(session.presence()).is_some();
    let there = Some(words.machine.word("afar")).filter(|said| afar && !said.is_empty());
    // One here says no machine, so what the machines are called is
    // read only for a row of one elsewhere (inputs.rs).
    let place_said = if session.here() {
        String::new()
    } else {
        let machine = called(session.machine());
        let machine = [("machine", machine.as_str())];
        if session.reachable() {
            fill(there.unwrap_or_else(|| words.machine.word("on")), &machine)
        } else {
            fill(words.machine.word("away"), &machine)
        }
    };
    if session.reachable() || asks {
        joined(&[place_said.as_str(), note])
    } else {
        place_said
    }
}

/// What a session spent today as its row says it: its own, or all its
/// quest's and those under it where it orchestrates, and nothing while
/// the screen is shared.
fn spent_said(session: Session, place: Place, known: &Known, words: &Words) -> String {
    let quest = session.quest();
    let spent = if known.sharing {
        None
    } else {
        (known.spent)(session.id())
    };
    let family = if place.orchestrates && !quest.is_empty() && !known.sharing {
        (known.family)(quest)
    } else {
        None
    };
    family.map_or_else(
        || spent.unwrap_or_default(),
        |all| words.agents.fill("allOf", &[("spent", &all)]),
    )
}

/// A session's row, `place`d in the tree.
pub fn row(session: Session, place: Place, known: &Known, words: &Words) -> Row {
    let presence = session.presence();
    let address = session.address();
    let (title, folder) = session.named();
    let quest = session.quest();
    let asks = session.asks(known.joel_can);
    let stands = session.stands(known.joel_can, known.jobs);
    let (asked, note) = asked_and_noted(session, asks, &title, words);
    let noted = noted(session, &note, asks, (words, known.called));
    // Only a session elsewhere has a line of the shell's name its
    // machine, so one here reads what no machine is called.
    let called = (!session.here()).then(|| (known.called)(session.machine()));
    let called = called.filter(|called| called != session.machine());
    let orchestrator = session.under();
    let under = if orchestrator.is_empty() || orchestrator == address {
        String::new()
    } else {
        words.agents.fill("under", &[("address", orchestrator)])
    };
    let figure = spent_said(session, place, known, words);
    let listed = place
        .orchestrates
        .then(|| (known.listed)(address))
        .flatten();
    let at_top = session.at_top();
    let known_as = known_as(listed, at_top.as_ref().map_or(&[], |(_, words)| words));
    let full = if stands == Stands::Off {
        String::new()
    } else {
        figures::full(
            presence.and_then(|presence| presence.get("usage")),
            &words.agents,
        )
    };
    let doing_said = doing(stands, session, known, words);
    let items = figures::side(&doing_said, &figure, &full);
    let windowed = (known.windowed)(session);
    // An orchestrator's row wears the shape its network is drawn by in
    // place of the agent's mark, so the row and the map agree, until it
    // waits on Joel (standing::glyph).
    let shape = place
        .orchestrates
        .then(|| (known.shape)(session.id()))
        .flatten();
    let (wears, unwanted, hue) = worn(session, known, !full.is_empty());
    let waits_on_joel = wears == Stands::Needs && unwanted.is_none();
    let glyph = standing::glyph(wears, shape);
    let ranked_items: Vec<Item> = std::iter::once(Item {
        said: under.clone(),
        keep: 1,
    })
    .chain(items.iter().cloned())
    .filter(|item| !item.said.is_empty())
    .collect();
    let placed = on_map(known.map, address);
    // One this machine only hears of offers what goes from here and
    // nothing that steers it, a carry of its quest among those.
    let afar = relayed::on(presence).is_some();
    let carries_home = carries_home(session, known.home).filter(|_| !afar);
    let acts = if afar {
        standing::acts_afar(windowed, placed.is_some())
    } else {
        standing::acts(stands, windowed, session.here(), placed.is_some())
    };
    Row {
        key: format!("agent:{address}"),
        name: title,
        also: format!("{address} {folder} {quest}{known_as}"),
        glyph,
        mark: shape.unwrap_or("agent"),
        mark_hue: standing::unwaited_hue(stands, !full.is_empty()),
        hue,
        side: said_of(&items),
        side_items: items,
        note: noted.clone(),
        called: called.unwrap_or_default(),
        asked,
        depth: place.depth,
        orchestrates: place.orchestrates,
        gone: !session.reachable(),
        waits_on_joel,
        unwanted,
        state: stands.id(),
        doing: doing_said,
        // One standing at the top is gone to to be told something, the
        // void above all, so Return talks to it however it stands.
        returns: if afar {
            standing::returns_afar(&acts)
        } else if at_top.is_some() {
            "talk"
        } else {
            standing::returns(stands, windowed)
        },
        acts: if carries_home.is_some() {
            standing::with_carry(acts)
        } else {
            acts
        },
        leaves: leaves(session, known, words),
        talk: None,
        on_map: placed,
        home_called: home_called(carries_home.as_ref(), known),
        carries_home,
        ranked: Ranked {
            note: joined(&[&under, &noted]),
            side: said_of(&ranked_items),
            side_items: ranked_items,
            belongs: under,
        },
    }
}

impl Row {
    /// How it counts and ranks: as it would stand wanting nothing where
    /// Joel put its want off, so it lights nothing for its hour, else as
    /// it stands.
    #[must_use]
    pub fn counts_as(&self) -> &'static str {
        self.unwanted.map_or(self.state, Stands::id)
    }

    /// The act `id` as the launcher's rows hold it: its verb's key and the
    /// ask that does it, which the shell sends back as it is. Close says
    /// too what its ask names and what stays, so the launcher asks it as
    /// served ("Close 8IDU4E? Its worktree and 1 to-do stay."), and
    /// whether it costs enough to ask at all, by the session's turn.
    /// The launcher's own `costly` on Close is a stopgap this serves in
    /// place of (modules/keys/language.toml). Map asks the daemon nothing:
    /// it's served as a link to open, whole (ready-rows.md's open act), so
    /// the shell builds no link of its own, opens only what was served, and
    /// a served row does it as any row's open act is done. Carry Home's
    /// ask is the node's, never this daemon's: the node carries a quest
    /// only for the person's own login and tells that by who asks, so the
    /// shell sends it the ask as served (carries.rs's `back`), and this
    /// daemon, asked it, steers nothing (acts.rs's `steer_of`). Its
    /// session's address rides beside the ask, which the shell never
    /// sends: it names the row that reads as carrying, the session's own
    /// wherever the act was pressed. So does `called`, what this machine
    /// is called where that is another name, for the act's line alone:
    /// the ask sent names the machine whole.
    pub fn act(&self, id: &str) -> Value {
        if let Some(open) = self.on_map.as_ref().filter(|_| id == "map") {
            return json!({"key": "verb:agent:map", "open": open});
        }
        let address = self.key.trim_start_matches("agent:");
        if let Some((quest, home)) = self.carries_home.as_ref().filter(|_| id == "carry") {
            let mut ask = json!({"ask": "carry", "quest": quest, "to": home, "address": address});
            if !self.home_called.is_empty() {
                ask["called"] = json!(self.home_called);
            }
            return json!({"key": "verb:agent:carry", "ask": ask});
        }
        let mut act = json!({"key": format!("verb:agent:{id}"),
            "ask": {"ask": id, "address": address}});
        if id == "close" && !self.leaves.is_empty() {
            act["askedAs"] = json!(address);
            act["leaves"] = json!(self.leaves);
            act["costly"] = json!(standing::closing_costs(self.state));
        }
        act
    }

    /// Says first at its right that it answered a talk Joel hasn't read,
    /// or how one of his stands on its way, given way last, flat or under
    /// its orchestrator alike (Joel, 2026-11-11: "how do i know when a
    /// sessions answers a talk?").
    pub fn says_first(&mut self, said: &str) {
        let item = Item {
            said: said.to_owned(),
            keep: 6,
        };
        self.side_items.insert(0, item.clone());
        self.side = said_of(&self.side_items);
        self.ranked.side_items.insert(0, item);
        self.ranked.side = said_of(&self.ranked.side_items);
    }

    /// Says first how Joel's talk to it stands on its way (`said`), and
    /// holds which talk it is and its stage.
    pub fn waits(&mut self, said: &str, talk: &str, stage: &str) {
        self.says_first(said);
        self.talk = Some(serde_json::json!({"id": talk, "stage": stage}));
    }
}

/// The quest a session's Carry Home carries and the machine it goes to,
/// `home`, this machine as the node names it: for one the node says runs
/// elsewhere, on a machine in reach, of a quest. None for any other, and
/// for a quest or a machine whose name isn't shaped as one, which the
/// shell would send nowhere (CarryBack.js's asked): a session elsewhere
/// says its own quest, so its row never offers, nor says in its note,
/// what isn't a quest's id.
fn carries_home(session: Session, home: Option<&str>) -> Option<(String, String)> {
    let (quest, home) = (session.quest(), home?);
    (!session.here() && session.reachable() && quest_shaped(quest) && machine_shaped(home))
        .then(|| (quest.to_owned(), home.to_owned()))
}

/// What this machine is called, where a carry home names it and its
/// node calls it by another name than its whole one; else nothing.
fn home_called(carries: Option<&(String, String)>, known: &Known) -> String {
    carries
        .map(|(_, home)| ((known.called)(home), home))
        .filter(|(called, home)| called != *home)
        .map_or_else(String::new, |(called, _)| called)
}

/// Whether `id` is shaped as a quest's id, whole or bare, as the shell
/// holds one to (modules/quickshell/QuestId.js's shaped): six capitals
/// or digits, after `QEST-` or `HYPH-`, eight digits and a hyphen, or after
/// nothing.
fn quest_shaped(id: &str) -> bool {
    let long = id
        .strip_prefix("QEST-")
        .or_else(|| id.strip_prefix("HYPH-"));
    let short = long.map_or(Some(id), |dated| {
        let (date, short) = dated.split_at_checked(9)?;
        let dated = date.ends_with('-') && date.bytes().take(8).all(|one| one.is_ascii_digit());
        dated.then_some(short)
    });
    short.is_some_and(|short| {
        short.len() == 6
            && short
                .bytes()
                .all(|one| one.is_ascii_uppercase() || one.is_ascii_digit())
    })
}

/// Whether `name` is shaped as a machine's, as the shell holds one to
/// (CarryBack.js's MACHINE): a letter or digit, then those, dots, hyphens
/// and underscores.
fn machine_shaped(name: &str) -> bool {
    name.bytes()
        .enumerate()
        .all(|(at, one)| one.is_ascii_alphanumeric() || (at > 0 && b"._-".contains(&one)))
        && !name.is_empty()
}

/// A cell's place on the realm's map, as the map reads one from its
/// address (modules/mycelium/site/address.ts's landing): the cell's address
/// after `#cell=`, as it stands: a session's address is letters and
/// digits (address.rs), none of which a link reads as its own. None
/// where the daemon was told of no map, or for a name that's no address,
/// whoever hands it one, which is no cell the map could find.
fn on_map(map: Option<&str>, address: &str) -> Option<String> {
    let map = map.filter(|_| address::shaped(address))?;
    Some(format!("{map}#cell={address}"))
}

/// How a session stands to Joel, how it would stand wanting nothing when
/// he put off what it wants of him, and the hue its row wears. A want put
/// off still waits, so its row keeps his mark, but in the hue it would
/// wear wanting nothing, muted for one parked, as its mark is, lighting
/// nothing above it until the hour is up.
fn worn(session: Session, known: &Known, warns: bool) -> (Stands, Option<Stands>, &'static str) {
    let wears = session.stands_to_joel(known.joel_can, known.jobs);
    let unwanted = unwanted(session, known.put_off, known.jobs, wears);
    (
        wears,
        unwanted,
        standing::hue(unwanted.unwrap_or(wears), warns),
    )
}

/// How a session wearing `wears` would stand wanting nothing, when it
/// wants Joel and he put that off, as `put_off` says, the machine's
/// queue holding `jobs`; else nothing.
fn unwanted(
    session: Session,
    put_off: &dyn Fn(Session) -> bool,
    jobs: &[Value],
    wears: Stands,
) -> Option<Stands> {
    (wears == Stands::Needs && put_off(session)).then(|| session.stands_wanting_nothing(jobs))
}

/// What the rows are laid by, the part of [`Known`] that says how each
/// session stands and which the harness lists as an orchestrator.
pub struct Laying<'a> {
    pub joel_can: &'a JoelCan,
    pub jobs: &'a [Value],
    pub put_off: &'a dyn Fn(Session) -> bool,
    pub listed: &'a dyn Fn(&str) -> bool,
}

/// Each session as the tree reads it, standing as its row would.
fn members<'a>(sessions: &[Session<'a>], by: &Laying) -> Vec<Member<'a>> {
    let stands = |session: Session| {
        let wears = session.stands_to_joel(by.joel_can, by.jobs);
        unwanted(session, by.put_off, by.jobs, wears).unwrap_or(wears)
    };
    sessions
        .iter()
        .map(|session| Member {
            address: session.address(),
            under: session.under(),
            stands: stands(*session),
            at_top: session.at_top().is_some(),
        })
        .collect()
}

/// The key of each row [`rows`] lays for `sessions`, a fold's too, and
/// the addresses of those it lays as orchestrating others, with no row
/// made. A making that makes none of the rows (inputs.rs's light one)
/// finds by the keys a row that is to come, a fold as its first
/// member begins to wait, which a watch is told of at once; and makes
/// each session's window knowing who orchestrates.
pub fn laid<'a>(sessions: &[Session<'a>], by: &Laying) -> (Vec<String>, HashSet<&'a str>) {
    let mut found = (Vec::new(), HashSet::new());
    keyed(
        &tree::tree(&members(sessions, by), true),
        sessions,
        by,
        &mut found,
    );
    found
}

/// The key of each fold [`laid`] lays for `sessions`, and of no row
/// beside them. Whether a session works or listens brings no row but
/// a fold, so the weighing holds these against those laid before one
/// said so (sources.rs's `weighed`).
pub fn folds(sessions: &[Session], by: &Laying) -> Vec<String> {
    let (rows, _) = laid(sessions, by);
    let folds = rows
        .into_iter()
        .filter(|row| row.starts_with("agents:fold:"));
    folds.collect()
}

fn keyed<'a>(
    laid: &[Laid],
    sessions: &[Session<'a>],
    by: &Laying,
    found: &mut (Vec<String>, HashSet<&'a str>),
) {
    for one in laid {
        match one {
            Laid::Row {
                at, orchestrates, ..
            } => {
                let address = sessions[*at].address();
                found.0.push(format!("agent:{address}"));
                if *orchestrates || (by.listed)(address) {
                    found.1.insert(address);
                }
            }
            Laid::Fold { under, members, .. } => {
                found.0.push(format!("agents:fold:{under}"));
                keyed(members, sessions, by, found);
            }
        }
    }
}

/// What Close leaves of a session here: its worktree, where it works in a
/// folder under a trees folder, as the harness's and World's trees both
/// are cut, else its folder, and its quest's to-dos; "" for one
/// elsewhere, which has no Close.
fn leaves(session: Session, known: &Known, words: &Words) -> String {
    if !session.here() {
        return String::new();
    }
    let in_tree = text(session.presence(), "/cwd").is_some_and(|cwd| cwd.contains("/trees/"));
    let quest = session.quest();
    let needs = if quest.is_empty() {
        0
    } else {
        (known.needs)(quest)
    };
    standing::leaves(in_tree, needs, &words.agents)
}

fn said_of(items: &[Item]) -> String {
    items
        .iter()
        .map(|item| item.said.as_str())
        .collect::<Vec<_>>()
        .join(BETWEEN)
}

/// A fold's name: how many of its sessions stand each way.
pub fn fold_name(counts: &[(Stands, usize)], words: &Words) -> String {
    counts
        .iter()
        .map(|(stands, count)| format!("{count} {}", words.agents.word(stands.id())))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Every session's row, in Sessions' order (`session::in_order`), laid
/// under their orchestrators with the waiting folded (tree.rs). One the
/// harness lists as an orchestrator orchestrates, though none of its
/// own runs, so it says what its whole orchestration spent. A session
/// whose want Joel put off sorts and folds as it would wanting nothing,
/// as it counts, lifting nothing above it for its hour.
pub fn rows(sessions: &[Session], known: &Known, words: &Words) -> Vec<Shown> {
    let listed = |address: &str| (known.listed)(address).is_some();
    let by = Laying {
        joel_can: known.joel_can,
        jobs: known.jobs,
        put_off: known.put_off,
        listed: &listed,
    };
    shown(
        &tree::tree(&members(sessions, &by), true),
        sessions,
        known,
        words,
    )
}

fn shown(laid: &[Laid], sessions: &[Session], known: &Known, words: &Words) -> Vec<Shown> {
    laid.iter()
        .map(|one| match one {
            Laid::Row {
                at,
                depth,
                orchestrates,
                ..
            } => {
                let session = sessions[*at];
                let orchestrates = *orchestrates || (known.listed)(session.address()).is_some();
                Shown::Session(Box::new(row(
                    session,
                    Place {
                        depth: *depth,
                        orchestrates,
                    },
                    known,
                    words,
                )))
            }
            Laid::Fold {
                depth,
                under,
                members,
                counts,
            } => Shown::Fold(Fold {
                key: format!("agents:fold:{under}"),
                name: fold_name(counts, words),
                glyph: "agent",
                hue: "program",
                depth: *depth,
                held: shown(members, sessions, known, words),
            }),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn words() -> Words {
        Words::from_vocabulary(crate::said::LAUNCHERS).expect("the launcher's words read")
    }

    struct Given {
        joel_can: JoelCan,
        jobs: Vec<Value>,
        sharing: bool,
        put_off: Vec<String>,
        map: Option<&'static str>,
        home: Option<&'static str>,
    }

    fn given() -> Given {
        Given {
            joel_can: JoelCan::default(),
            jobs: Vec::new(),
            sharing: false,
            put_off: Vec::new(),
            map: None,
            home: None,
        }
    }

    fn made(record: &Value, place: Place, given: &Given) -> Row {
        let spent = |id: &str| (id == "s-1").then(|| "$4.20".to_owned());
        let family = |quest: &str| (quest == "QEST-A").then(|| "$9".to_owned());
        let listed =
            |address: &str| (address == "O").then(|| ("kelp".to_owned(), "Kelp".to_owned()));
        let windowed = |_: Session| true;
        let known = Known {
            joel_can: &given.joel_can,
            jobs: &given.jobs,
            spent: &spent,
            family: &family,
            listed: &listed,
            windowed: &windowed,
            sharing: given.sharing,
            needs: &|quest| usize::from(quest == "QEST-B"),
            shape: &|id| (id == "s-lead").then_some("shapeSquare"),
            put_off: &|one| given.put_off.contains(&one.address().to_owned()),
            map: given.map,
            home: given.home,
            called: &|name| name.strip_prefix("provider-").unwrap_or(name).to_owned(),
        };
        row(Session(record), place, &known, &words())
    }

    /// The rows of `sessions` where nothing is spent, listed, shared or
    /// waited on, each has a window when `windowed`, and Joel put off what
    /// those `put_off` picks want.
    fn rows_of(
        sessions: &[Session],
        given: &Given,
        windowed: bool,
        put_off: &dyn Fn(Session) -> bool,
    ) -> Vec<Shown> {
        let none = |_: &str| None::<String>;
        let unlisted = |_: &str| None::<(String, String)>;
        let windowed = |_: Session| windowed;
        let known = Known {
            joel_can: &given.joel_can,
            jobs: &given.jobs,
            spent: &none,
            family: &none,
            listed: &unlisted,
            windowed: &windowed,
            sharing: false,
            needs: &|_| 0,
            shape: &|_| None,
            put_off,
            map: None,
            home: None,
            called: &str::to_owned,
        };
        rows(sessions, &known, &words())
    }

    fn working() -> Value {
        json!({"presence": {"addresses": ["P"], "session": "s-1", "busy": true,
            "orchestratedBy": "O", "cwd": "/src/reef", "quest": "QEST-B",
            "questInfo": {"title": "Reef"}, "worksOn": "Reef: mends the reef"}})
    }

    #[test]
    fn a_working_session_says_what_it_does_and_spent() {
        let row = made(
            &working(),
            Place {
                depth: 1,
                orchestrates: false,
            },
            &given(),
        );
        assert_eq!(row.key, "agent:P");
        assert_eq!(row.name, "Reef");
        assert_eq!(row.also, "P reef QEST-B");
        assert_eq!(row.side, "working \u{b7} $4.20");
        assert_eq!(
            row.note, "mends the reef",
            "its quest's title isn't said twice"
        );
        assert_eq!((row.depth, row.state, row.hue), (1, "working", "program"));
        assert_eq!(row.ranked.note, "under O \u{b7} mends the reef");
        assert_eq!(row.ranked.side, "under O \u{b7} working \u{b7} $4.20");
        assert_eq!(
            row.ranked.side_items[0],
            Item {
                said: "under O".into(),
                keep: 1
            }
        );
        assert_eq!(row.ranked.belongs, "under O");
    }

    #[test]
    fn nothing_spent_is_said_while_the_screen_is_shared() {
        let sharing = Given {
            sharing: true,
            ..given()
        };
        assert_eq!(made(&working(), Place::default(), &sharing).side, "working");
    }

    #[test]
    fn an_orchestrator_says_its_whole_orchestrations_spend_and_listing() {
        let record = json!({"presence": {"addresses": ["O"], "session": "s-1",
            "quest": "QEST-A"}});
        let row = made(
            &record,
            Place {
                depth: 0,
                orchestrates: true,
            },
            &given(),
        );
        assert_eq!(row.side, "listening \u{b7} $9 in all");
        assert_eq!(row.also, "O  QEST-A kelp Kelp");
        assert_eq!(row.ranked.belongs, "", "an orchestrator is under nobody");
    }

    #[test]
    fn an_orchestrator_wears_the_shape_its_team_is_drawn_by_and_no_one_else_does() {
        let lead = json!({"presence": {"addresses": ["O"], "session": "s-lead"}});
        let orchestrating = Place {
            depth: 0,
            orchestrates: true,
        };
        let glyphs = [
            made(&lead, orchestrating, &given()).glyph,
            made(&lead, Place::default(), &given()).glyph,
            made(&working(), orchestrating, &given()).glyph,
        ];
        assert_eq!(
            glyphs,
            ["shapeSquare", "agent", "agent"],
            "its team's shape as it orchestrates; the agent's mark once it doesn't, or for one \
             leading no team"
        );
    }

    #[test]
    fn a_session_waiting_on_joel_is_told_from_one_working_by_its_mark_alone() {
        let asking = json!({"presence": {"addresses": ["P"], "session": "s-lead",
            "busy": true, "wants": {"kind": "approval", "said": "May I push?"},
            "usage": {"context": {"used": 90, "limit": 100}}}});
        let orchestrating = Place {
            depth: 0,
            orchestrates: true,
        };
        assert!(
            made(&asking, Place::default(), &given())
                .side
                .contains("90% full"),
            "its limit nears, so the warning's hue would apply"
        );
        let marks = |record: &Value, place: Place| {
            let row = made(record, place, &given());
            format!("{}:{}:{}", row.state, row.glyph, row.hue)
        };
        assert_eq!(
            [
                marks(&asking, Place::default()),
                marks(&asking, orchestrating),
                marks(&working(), Place::default()),
            ],
            [
                "needs:waitsOnJoel:alert",
                "needs:waitsOnJoel:alert",
                "working:agent:program",
            ],
            "one waiting on Joel wears his mark in the alert's hue, over a team's shape and a \
             nearing limit, so a row cut narrow still says it waits on him (Joel, 2026-11-20)"
        );
        assert_eq!(
            [
                made(&asking, Place::default(), &given()).mark,
                made(&asking, orchestrating, &given()).mark
            ],
            ["agent", "shapeSquare"],
            "the mark it wears when it doesn't wait is kept for For You"
        );
        assert_eq!(
            [
                made(&asking, Place::default(), &given()).mark_hue,
                made(&working(), Place::default(), &given()).mark_hue
            ],
            ["warning", "program"],
            "and the hue, so For You's rows aren't all alert, its nearing limit still warned"
        );
    }

    #[test]
    fn a_want_joel_put_off_keeps_his_mark_in_its_own_hue_and_waits_on_him_for_nothing() {
        let asking = json!({"presence": {"addresses": ["P"], "session": "s-1",
            "wants": {"kind": "approval", "said": "May I push?"}}});
        let put_off = Given {
            put_off: vec!["P".to_owned()],
            ..given()
        };
        let marks = |given: &Given| {
            let row = made(&asking, Place::default(), given);
            format!(
                "{}:{}:{}:{}",
                row.state, row.glyph, row.hue, row.waits_on_joel
            )
        };
        assert_eq!(
            [marks(&given()), marks(&put_off)],
            [
                "needs:waitsOnJoel:alert:true",
                "needs:waitsOnJoel:program:false"
            ],
            "put off, it still waits, so it keeps his mark, but quietly, lifting nothing above it"
        );
    }

    #[test]
    fn a_want_put_off_wears_the_hue_its_own_standing_gives_it() {
        let record = |state: &str| {
            json!({"presence": {"addresses": ["P"], "session": "s-1", "state": state,
                "wants": {"kind": "approval", "said": "May I push?"}}})
        };
        let put_off = Given {
            put_off: vec!["P".to_owned()],
            ..given()
        };
        let marks = |record: &Value| {
            let row = made(record, Place::default(), &put_off);
            format!(
                "{}:{}:{}:{}:{}",
                row.glyph,
                row.hue,
                row.mark_hue,
                row.waits_on_joel,
                row.unwanted.is_some()
            )
        };
        assert_eq!(
            marks(&record("parked")),
            "waitsOnJoel:muted:muted:false:true",
            "one parked keeps a parked one's muted hue, as its mark does, not a listening one's"
        );
        let nearing = json!({"presence": {"addresses": ["P"], "session": "s-1",
            "wants": {"kind": "approval", "said": "May I push?"},
            "usage": {"context": {"used": 90, "limit": 100}}}});
        assert_eq!(
            marks(&nearing),
            "waitsOnJoel:warning:warning:false:true",
            "one whose limit nears is still warned of it while its want waits"
        );
    }

    #[test]
    fn one_parked_with_its_want_joels_still_wears_his_mark() {
        let parked = |wants: Value| {
            json!({"presence": {"addresses": ["P"], "session": "s-1", "state": "parked",
                "wants": wants}})
        };
        let asking = parked(json!({"kind": "approval", "said": "May I push?"}));
        let marks = |record: &Value| {
            let row = made(record, Place::default(), &given());
            let acts = row.acts.join(",");
            format!(
                "{}:{}:{}:{}:{}:{acts}",
                row.state, row.glyph, row.hue, row.mark_hue, row.waits_on_joel
            )
        };
        assert_eq!(
            [marks(&asking), marks(&parked(Value::Null))],
            [
                "parked:waitsOnJoel:alert:muted:true:wake,talk",
                "parked:agent:muted:muted:false:wake,talk",
            ],
            "For You lists one parked with his want open as waiting, so Agents marks it too, its \
             acts still a parked one's; one parked wanting nothing stays muted"
        );
    }

    #[test]
    fn a_want_that_is_joels_leads_its_note() {
        let record = json!({"presence": {"addresses": ["P"],
            "wants": {"kind": "approval", "said": "May I push?"}, "worksOn": "x"}});
        let row = made(&record, Place::default(), &given());
        assert_eq!((row.state, row.side.as_str()), ("needs", "needs your yes"));
        assert_eq!(row.note, "May I push?");
    }

    /// A session whose record says a mission is noted by what it is
    /// for, its own line, where what it works on is its quest's and the
    /// same on every session of one. Its machine still leads where it
    /// is elsewhere, one out of reach says only that, and what it asks
    /// him leads all. A presence's own mission is its writing before
    /// the node judged it, so it is never noted.
    #[test]
    fn a_mission_is_noted_before_what_its_quest_is_about() {
        let mission = json!({"purpose": "Keep the reef whole", "end": {"standing": "keeper"},
            "by": "cell", "at": "2026-12-12T15:56:00.000Z", "changes": 0});
        let noted = |record: &Value| made(record, Place::default(), &given()).note;
        let mut record = working();
        record["presence"]["mission"] = mission.clone();
        assert_eq!(noted(&record), "mends the reef", "an unjudged one");
        record["mission"] = mission;
        assert_eq!(noted(&record), "Keep the reef whole");
        let mut far = record.clone();
        far["here"] = json!(false);
        far["machine"] = json!("skiff");
        assert_eq!(noted(&far), "on skiff \u{b7} Keep the reef whole");
        far["state"] = json!("unreachable");
        assert_eq!(noted(&far), "skiff, out of reach");
        far["machine"] = json!("provider-skiff");
        assert_eq!(
            noted(&far),
            "skiff, out of reach",
            "a machine is said by what its node calls it, never its whole name"
        );
        let served = |record: &Value| {
            let row = made(record, Place::default(), &given());
            serde_json::to_value(row).expect("a row")["called"].clone()
        };
        far["machine"] = json!("skiff");
        let whole = served(&far);
        far["machine"] = json!("provider-skiff");
        assert_eq!(
            (served(&far), whole),
            (json!("skiff"), Value::Null),
            "and its row says what it is called for the shell's own lines, only where \
             that isn't its whole name"
        );
        far["state"] = json!("idle");
        assert_eq!(noted(&far), "on skiff \u{b7} Keep the reef whole");
        record["presence"]["wants"] = json!({"kind": "approval", "said": "May I push?"});
        assert_eq!(noted(&record), "May I push?");
    }

    /// A row that needs him says in its note that it asks something
    /// that can't be shown where its want's line is held back, never
    /// the line's letters and never what its session works on in the
    /// ask's place. A line is noted on one line with nothing in it
    /// that turns text round; one that draws nothing is no note, and
    /// a want that isn't his leads none, held or not.
    #[test]
    fn a_held_line_is_noted_as_an_ask_that_cant_be_shown() {
        let payload = r#"{"kind":"secret-ask","item":"op://v/i/f"}"#;
        let noted = |kind: &str, said: &str| {
            let record = json!({"presence": {"addresses": ["P"],
                "wants": {"kind": kind, "said": said}, "worksOn": "x"}});
            let row = made(&record, Place::default(), &given());
            (row.state, row.note)
        };
        assert_eq!(
            [
                noted("approval", payload),
                noted("approval", "May I\npush \u{202e}main?"),
                noted("approval", "\u{200b}\n"),
                noted("secret-ask", payload),
            ],
            [
                ("needs", "what it asks can't be shown here".to_owned()),
                ("needs", "May I push main?".to_owned()),
                ("needs", "x".to_owned()),
                ("listening", "x".to_owned()),
            ],
            "how a row stands and what it notes for a held line, one of two lines with a mark \
             that turns text round, one that draws nothing, and a held line that isn't his"
        );
    }

    /// What a session works on is noted on one line, nothing in it
    /// that turns text round, where it asks nothing and where its
    /// line draws nothing with no ask beside it; and whole however
    /// long, since the shell cuts a note to the row's width.
    #[test]
    fn work_is_noted_on_one_line_and_whole() {
        let bent = "mends\n\u{202e}the  reef";
        let long = "reef ".repeat(60);
        assert_eq!(
            [
                served(&Value::Null, bent),
                served(&json!({"kind": "approval", "said": "\u{200b}\n"}), bent),
                served(&Value::Null, &long),
            ],
            [
                ("mends the reef", ""),
                ("mends the reef", ""),
                (long.trim_end(), ""),
            ]
            .map(|(note, asked)| (note.to_owned(), asked.to_owned())),
            "what a row notes and serves as asked: work said on two lines with a mark that \
             turns text round by a session that asks nothing, by one whose line draws \
             nothing, and work longer than a line is cut to"
        );
    }

    /// What the row of a session that wants `wants` and works on
    /// `works` notes, and what it serves as asked.
    fn served(wants: &Value, works: &str) -> (String, String) {
        let record = json!({"presence": {"addresses": ["P"], "wants": wants,
            "worksOn": works}});
        let row = made(&record, Place::default(), &given());
        (row.note, row.asked)
    }

    /// A held line beside a whole ask that is words is noted, and
    /// served as what is asked, as that ask on one line, cut with the
    /// cut's mark where it is past a line's letters: the row said it
    /// couldn't be shown over an ask every other reader showed.
    /// Beside a payload, the line the start of it cut to a line among
    /// them, or an ask that draws nothing, it is still noted as one
    /// that can't be shown and served as no ask.
    #[test]
    fn a_held_line_beside_words_is_noted_as_them() {
        let payload = r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh","auth"]}"#;
        let held = |asked: &str| json!({"kind": "approval", "said": payload, "asked": asked});
        let cut = format!("{}\u{2026}", &payload[..40]);
        let long = "Which tide? ".repeat(30);
        let line: String = long.chars().take(200).collect();
        let line = format!("{}\u{2026}", line.trim_end());
        let unshown = "what it asks can't be shown here";
        assert_eq!(
            [
                served(&held("Which\n\u{202e}tide?"), "x"),
                served(&held(&long), "x"),
                served(&held(payload), "x"),
                served(
                    &json!({"kind": "question", "said": cut, "asked": payload}),
                    "x"
                ),
                served(&held("\u{200b}\n"), "x"),
            ],
            [
                ("Which tide?", "Which tide?"),
                (line.as_str(), line.as_str()),
                (unshown, ""),
                (unshown, ""),
                (unshown, ""),
            ]
            .map(|(note, asked)| (note.to_owned(), asked.to_owned())),
            "what a row notes and serves as asked for a held line beside words, beside words \
             past a line, beside a payload, a payload's cut start beside the whole of it, \
             and beside an ask that draws nothing"
        );
    }

    /// A want that says no line, or one that draws nothing, beside an
    /// ask in words is noted and served as that ask, not as what its
    /// session works on: a yes read as asked about that work. Beside
    /// a payload, which no reader here draws, it is noted as one that
    /// can't be shown; with no ask drawn beside it, as the work, the
    /// ask one that is not blank as written and not its line's own
    /// text, which is no ask at all (`wants::weighed`).
    #[test]
    fn a_want_with_no_line_drawn_is_noted_as_its_whole_ask() {
        let payload = r#"{"kind":"secret-ask","item":"op://v/i/f"}"#;
        let asks = |kind: &str, said: Value, asked: &str| {
            served(
                &json!({"kind": kind, "said": said, "asked": asked}),
                "tidies the README",
            )
        };
        let unshown = "what it asks can't be shown here";
        assert_eq!(
            [
                asks("approval", Value::Null, "May I\npush main?"),
                asks("approval", json!("\u{200b}\n"), "May I push main?"),
                asks("question", Value::Null, payload),
                asks("approval", json!("\u{200b}\n"), "\u{200d}\n"),
            ],
            [
                ("May I push main?", "May I push main?"),
                ("May I push main?", "May I push main?"),
                (unshown, ""),
                ("tidies the README", ""),
            ]
            .map(|(note, asked)| (note.to_owned(), asked.to_owned())),
            "what a row notes and serves as asked for a want with no line beside words, a \
             line that draws nothing beside words, no line beside a payload, and a line \
             and an ask that both draw nothing"
        );
    }

    /// What a row serves as what its session asks him is weighed as its
    /// note is: the line on one line, and nothing where, with no ask in
    /// words beside it, the line is held back or draws nothing, or the
    /// want isn't his or it wants nothing, so For You's row of the ask
    /// names itself by no letter this daemon held back, nor by the
    /// daemon's own words in the ask's place. Read off the record the
    /// daemon serves, where the shell reads it.
    #[test]
    fn what_a_row_serves_as_asked_is_weighed_as_its_note_is() {
        let payload = r#"{"kind":"secret-ask","item":"op://v/i/f"}"#;
        let asked = |wants: Value| {
            let record = json!({"presence": {"addresses": ["P"], "wants": wants,
                "worksOn": "x"}});
            let row = made(&record, Place::default(), &given());
            let mut served = crate::served::Served::default();
            served.take(crate::served::made(&[crate::row::Shown::Session(
                Box::new(row),
            )]));
            served.get("row:agents:P").expect("its row")["row"]["held"]["asked"]
                .as_str()
                .map(str::to_owned)
        };
        assert_eq!(
            [
                asked(json!({"kind": "approval", "said": "May I\npush \u{202e}main?"})),
                asked(json!({"kind": "approval", "said": payload})),
                asked(json!({"kind": "approval", "said": "\u{200b}\n"})),
                asked(json!({"kind": "secret-ask", "said": payload})),
                asked(Value::Null),
            ],
            ["May I push main?", "", "", "", ""].map(|one| Some(one.to_owned())),
            "what is served as asked for a line of two lines, a held line, one that draws \
             nothing, a held line that isn't his, and no want at all"
        );
    }

    #[test]
    fn a_look_asking_nothing_back_leaves_its_session_needing_nobody() {
        let look = |choices: Value| {
            let record = json!({"presence": {"addresses": ["P"], "worksOn": "x",
                "wants": {"kind": "approval", "said": "Look: A review posted",
                    "since": "2026-12-08T20:27:17.701Z",
                    "ask": {"choices": choices, "look": {"kind": "pr",
                        "target": "https://example.com/a/b/pull/1",
                        "title": "A review posted"}}}}});
            let row = made(&record, Place::default(), &given());
            (row.waits_on_joel, row.side, row.note)
        };
        assert_eq!(
            [
                look(json!([{"value": "seen", "label": "Just See"}])),
                look(json!([{"value": "Post It"}, {"value": "Hold It"}])),
            ],
            [
                (false, "listening".to_owned(), "x".to_owned()),
                (
                    true,
                    "needs your yes".to_owned(),
                    "Look: A review posted".to_owned()
                ),
            ],
            "one that only shows him something stands as it would wanting nothing, its note \
             what it works on; one with choices needs his yes"
        );
    }

    #[test]
    fn a_row_waits_on_joel_by_the_kind_of_its_want_whoever_orchestrates_it() {
        let asking = |wants: Value| {
            let record = json!({"presence": {"addresses": ["B"], "orchestratedBy": "O",
                "state": "listening", "wants": wants}});
            let row = made(&record, Place::default(), &given());
            row.waits_on_joel
        };
        assert_eq!(
            [
                asking(json!({"kind": "question", "said": "Which?"})),
                asking(json!({"kind": "action", "said": "Sign in"})),
                asking(json!({"kind": "approval", "said": "May I push?"})),
                asking(json!({"said": "Look?"})),
                asking(json!({"kind": "secret-ask", "said": "a secret for gh"})),
                asking(Value::Null),
            ],
            [true, false, true, true, false, false],
            "a question is Joel's though another orchestrates its session; an action he can't do \
             now isn't; an approval is; a want naming no kind is still one of his; a secret \
             asked for is left to where it is asked; none is none"
        );
    }

    #[test]
    fn a_session_waiting_its_turn_says_its_place() {
        let queued = Given {
            jobs: vec![json!({"owner": {"session": "s-1"}, "state": "waiting", "place": 2})],
            ..given()
        };
        let row = made(&working(), Place::default(), &queued);
        assert_eq!(row.side, "2nd in line \u{b7} $4.20");
        let unplaced = Given {
            jobs: vec![json!({"owner": {"session": "s-1"}, "state": "waiting"})],
            ..given()
        };
        let row = made(&working(), Place::default(), &unplaced);
        assert_eq!(
            row.side, "$4.20",
            "a waiting job that says no place gives none to say"
        );
        let behind = Given {
            jobs: vec![
                json!({"owner": {"session": "s-1"}, "state": "waiting"}),
                json!({"owner": {"session": "s-1"}, "state": "waiting", "place": 3}),
            ],
            ..given()
        };
        let row = made(&working(), Place::default(), &behind);
        assert_eq!(
            row.side, "3rd in line \u{b7} $4.20",
            "the first of its waiting jobs that says a place says it"
        );
    }

    #[test]
    fn a_session_elsewhere_leads_with_its_machine_and_out_of_reach_says_only_that() {
        let mut record = working();
        record["here"] = json!(false);
        record["machine"] = json!("skiff");
        assert_eq!(
            made(&record, Place::default(), &given()).note,
            "on skiff \u{b7} mends the reef"
        );
        record["state"] = json!("unreachable");
        let row = made(&record, Place::default(), &given());
        assert_eq!(row.note, "skiff, out of reach");
        assert!(row.gone, "out of reach, it does nothing");
    }

    #[test]
    fn a_want_joel_cant_reach_is_said_counted_and_acted_on_as_wanting_nothing() {
        let mut record = working();
        record["presence"]["wants"] = json!({"kind": "approval", "said": "May I push?"});
        record["here"] = json!(false);
        record["machine"] = json!("skiff");
        record["attach"] = json!(["mycelium", "attach", "P"]);
        let shown = |record: &Value| {
            let row = made(record, Place::default(), &given());
            format!(
                "{}:{}:{}:{}",
                row.state,
                row.counts_as(),
                row.waits_on_joel,
                row.note.contains("May I push?")
            )
        };
        assert_eq!(shown(&record), "needs:needs:true:true", "one Joel can join");
        record["state"] = json!("unreachable");
        assert_eq!(
            shown(&record),
            "working:working:false:false",
            "out of reach it says, ranks and counts as working, its ask unsaid"
        );
        // Its machine's link being made again, it keeps its standing, rank,
        // count and ask for a minute from the node's mark, the clock given:
        // the node says no words to attach by then, so it rides as one
        // that could be joined before the mark.
        let marked: i64 = 1_796_000_000_000;
        record["presence"]["unreachableSince"] = json!(marked);
        record["attach"] = Value::Null;
        let joined = std::collections::HashSet::from(["P".to_owned()]);
        let none = std::collections::HashSet::new();
        let judged_at = |record: &Value, can: JoelCan| {
            let judged = Given {
                joel_can: can,
                ..given()
            };
            made(record, Place::default(), &judged)
        };
        let shown_as = |record: &Value, on: i64, joined: &std::collections::HashSet<String>| {
            let row = judged_at(record, JoelCan::default().at(marked + on).joining(joined));
            format!(
                "{}:{}:{}:{}:{}",
                row.state,
                row.counts_as(),
                row.waits_on_joel,
                row.gone,
                row.note
            )
        };
        assert_eq!(
            shown_as(&record, 59_000, &joined),
            "needs:needs:true:true:skiff, out of reach \u{b7} May I push?",
            "59 s after its mark it rides the redial out, and still does nothing at Return"
        );
        assert_eq!(
            shown_as(&record, 61_000, &joined),
            "working:working:false:true:skiff, out of reach",
            "61 s after it, it has left as before"
        );
        assert_eq!(
            shown_as(&record, 59_000, &none),
            "working:working:false:true:skiff, out of reach",
            "one nothing joined before the mark rides nothing"
        );
        let unjudged = judged_at(&record, JoelCan::default().joining(&joined));
        assert_eq!(
            format!("{}:{}", unjudged.state, unjudged.waits_on_joel),
            "working:false",
            "joined before the mark but judged at no instant, it rides nothing"
        );
        // Whatever else would let him act on it were it in reach rides too,
        // with nothing joined before: answers the node serves, a window of
        // it here, and words the node goes on saying.
        let rides = |record: &Value, on: i64| {
            let row = judged_at(record, JoelCan::default().at(marked + on));
            format!("{}:{}", row.state, row.waits_on_joel)
        };
        let mut answered = record.clone();
        answered["presence"]["wants"]["since"] = json!("2026-12-03T12:00:00.000Z");
        answered["presence"]["wants"]["ask"] = json!({"choices": [{"value": "yes"}]});
        let mut windowed = record.clone();
        windowed["window"] = json!({"id": 4});
        let mut worded = record.clone();
        worded["attach"] = json!(["mycelium", "attach", "P"]);
        for (way, record) in [
            ("answers the node serves", &answered),
            ("a window here", &windowed),
            ("words the node still says", &worded),
        ] {
            assert_eq!(
                (rides(record, 59_000), rides(record, 61_000)),
                ("needs:true".to_owned(), "working:false".to_owned()),
                "with {way} and nothing joined, it rides its minute and no longer"
            );
        }
    }

    #[test]
    fn a_want_heard_in_reach_until_its_node_stopped_rides_from_the_new_runs_sight() {
        // Its node restarted with its link standing, the mark 80 s old and
        // 75 s of it put away as seen gone: it rides from the new run's
        // sight where the daemon heard it in reach until the node stopped.
        let marked: i64 = 1_796_000_000_000;
        let mut record = working();
        record["presence"]["wants"] = json!({"kind": "approval", "said": "May I push?"});
        record["presence"]["unreachableSince"] = json!(marked - 80_000);
        record["presence"]["unreachableSeen"] = json!(marked - 5_000);
        record["presence"]["unreachableSeenFor"] = json!(75_000);
        for (field, said) in [("here", json!(false)), ("state", json!("unreachable"))] {
            record[field] = said;
        }
        let joined = std::collections::HashSet::from(["P".to_owned()]);
        let rode = |reached: &[(String, i64)]| {
            let reached = reached.iter().cloned().collect();
            let judged = Given {
                joel_can: JoelCan::default()
                    .at(marked)
                    .joining(&joined)
                    .reaching(&reached),
                ..given()
            };
            let row = made(&record, Place::default(), &judged);
            format!("{}:{}", row.state, row.waits_on_joel)
        };
        assert_eq!(
            (rode(&[("P".to_owned(), marked - 6_000)]), rode(&[])),
            ("needs:true".to_owned(), "working:false".to_owned()),
            "heard in reach until its node stopped it rides, and unheard it doesn't"
        );
    }

    #[test]
    fn close_says_its_tree_or_folder_and_its_quests_to_dos_stay_and_elsewhere_has_none() {
        let mut record = working();
        let leaves = |record: &Value| made(record, Place::default(), &given()).leaves;
        assert_eq!(leaves(&record), "its folder and 1 to-do stay.");
        record["presence"]["cwd"] = json!("/src/trees/reef-mend");
        record["presence"]["quest"] = json!("");
        assert_eq!(leaves(&record), "its worktree stays.");
        record["here"] = json!(false);
        assert_eq!(leaves(&record), "", "one elsewhere has no Close");
    }

    #[test]
    fn its_close_is_asked_naming_it_and_saying_what_stays_and_its_other_acts_only_ask() {
        let row = made(&working(), Place::default(), &given());
        assert_eq!(
            row.act("close"),
            json!({"key": "verb:agent:close", "ask": {"ask": "close", "address": "P"},
                "askedAs": "P", "leaves": "its folder and 1 to-do stay.", "costly": true})
        );
        let mut listening = working();
        listening["presence"]["busy"] = json!(false);
        assert_eq!(
            made(&listening, Place::default(), &given()).act("close")["costly"],
            json!(false),
            "one listening closes at once, since :reopen brings it back"
        );
        assert_eq!(
            row.act("pause"),
            json!({"key": "verb:agent:pause", "ask": {"ask": "pause", "address": "P"}})
        );
    }

    /// A session this machine only hears of, which its presence says
    /// by the machine it was relayed from, offers Go To and its place
    /// on the map and no act that steers it, whatever it does: the
    /// node passes on to it only a pick of a shown choice, so its Talk
    /// was a field whose words went nowhere and each other act a press
    /// spent on a refusal. Return goes to it, or does nothing where no
    /// window can be opened on it, and its note says it is acted on
    /// where it lives. One the node links itself keeps every act.
    #[test]
    fn a_session_only_heard_of_offers_no_act_that_steers_it_and_says_where_it_is_acted_on() {
        let mapped = Given {
            map: Some("http://sites.localhost:8484/mycelium/"),
            home: Some("osprey"),
            ..given()
        };
        let mut far = working();
        far["here"] = json!(false);
        far["machine"] = json!("kestrel");
        far["presence"]["questInfo"]["id"] = json!("QEST-20261115-HARBOR");
        let linked = made(&far, Place::default(), &mapped);
        assert_eq!(
            (linked.acts.join(" "), linked.note.as_str()),
            (
                "switch talk map pause carry stop".to_owned(),
                "on kestrel \u{b7} mends the reef"
            ),
            "a session of a machine linked from here lost an act or its note"
        );
        far["presence"]["relayedFrom"] = json!("kestrel");
        for (busy, asks) in [(true, false), (false, false), (true, true)] {
            far["presence"]["busy"] = json!(busy);
            if asks {
                far["presence"]["wants"] = json!({"kind": "question", "said": "Which tide?",
                    "since": "2026-12-18T01:00:00.000Z", "forPerson": true,
                    "ask": {"choices": [{"value": "neap"}], "raised": 1}});
            }
            let row = made(&far, Place::default(), &mapped);
            assert_eq!(
                (row.acts.join(" "), row.returns, row.carries_home.is_some()),
                ("switch map".to_owned(), "switch", false),
                "busy {busy}, asking {asks}: a session only heard of offers an act that \
                 steers it, or its Return is no Go To"
            );
            assert!(
                row.note.starts_with("on kestrel \u{b7} act on it there"),
                "its note doesn't say it is acted on where it lives: {:?}",
                row.note
            );
        }
        assert_eq!(
            (
                standing::acts_afar(false, false),
                standing::returns_afar(&[])
            ),
            (Vec::<&str>::new(), ""),
            "one with no window to open and no map told offers an act, or a Return"
        );
    }

    #[test]
    fn told_of_a_map_it_opens_its_place_there_by_its_address_and_none_untold() {
        let mapped = Given {
            map: Some("http://sites.localhost:8484/mycelium/"),
            ..given()
        };
        let mut record = working();
        let row = made(&record, Place::default(), &mapped);
        assert_eq!(row.acts.join(" "), "switch talk map pause stop close");
        assert_eq!(
            row.act("map"),
            json!({"key": "verb:agent:map",
                "open": "http://sites.localhost:8484/mycelium/#cell=P"}),
            "it asks the daemon nothing, and says its link whole"
        );
        assert_eq!(
            row.act("talk").get("open"),
            None,
            "no other act opens anything"
        );
        // Told of no map, none is offered, so there's never a dead link;
        // nor for one with no address, which is no cell the map finds:
        // a name with what a link reads as its own is none (address.rs).
        let untold = made(&record, Place::default(), &given());
        assert_eq!(untold.acts.join(" "), "switch talk pause stop close");
        assert_eq!(untold.act("map").get("open"), None);
        for none in [json!([]), json!(["reef watch/2#é"])] {
            record["presence"]["addresses"] = none;
            let unnamed = made(&record, Place::default(), &mapped);
            assert_eq!(unnamed.acts.join(" "), "switch talk pause stop close");
        }
        assert_eq!(
            on_map(mapped.map, "reef watch/2#é"),
            None,
            "nor is a link made of one handed it any other way"
        );
    }

    /// Joel, 2026-12-08, told to type `mycelium carry` at a prompt to
    /// bring a quest home from a room: "why are you telling me to type
    /// commands in windows?". The node carries a whole quest from the one
    /// machine its sessions run on, whoever started it there, so every
    /// session of a quest on another machine offers it, not only one an
    /// orchestrator carried out.
    #[test]
    fn one_on_another_machine_carries_its_quest_home_and_no_other_does() {
        let home = Given {
            home: Some("skiff"),
            ..given()
        };
        let acts =
            |record: &Value, given: &Given| made(record, Place::default(), given).acts.join(" ");
        let mut record = working();
        record["presence"]["questInfo"]["id"] = json!("QEST-20261115-HARBOR");
        assert_eq!(
            acts(&record, &home),
            "switch talk pause stop close",
            "one here has nowhere to be carried"
        );
        record["here"] = json!(false);
        record["machine"] = json!("tern");
        let away = made(&record, Place::default(), &home);
        assert_eq!(
            away.acts.join(" "),
            "switch talk pause carry stop",
            "it comes after what holds it and before what ends its turn"
        );
        assert_eq!(
            away.act("carry"),
            json!({"key": "verb:agent:carry",
                "ask": {"ask": "carry", "quest": "QEST-20261115-HARBOR", "to": "skiff",
                    "address": "P"}}),
            "its ask is the node's own, the quest and this machine, for the shell to send, \
             beside the session whose row it marks"
        );
        // Carry Home's line said this machine by its provider's name
        // where every row says it as its node calls it.
        let called = Given {
            home: Some("provider-skiff"),
            ..given()
        };
        assert_eq!(
            made(&record, Place::default(), &called).act("carry")["ask"],
            json!({"ask": "carry", "quest": "QEST-20261115-HARBOR", "to": "provider-skiff",
                "address": "P", "called": "skiff"}),
            "the ask names this machine whole, and what it is called rides beside it"
        );
        assert_eq!(
            acts(&record, &given()),
            "switch talk pause stop",
            "with no session here this machine has no name to carry it to"
        );
        let mut parked = record.clone();
        parked["presence"]["state"] = json!("parked");
        assert_eq!(
            acts(&parked, &home),
            "wake talk carry",
            "one parked there is carried as one running is"
        );
        let mut lost = record.clone();
        lost["state"] = json!("unreachable");
        assert_eq!(
            acts(&lost, &home),
            "switch talk pause stop",
            "its machine out of reach, the node has no link to carry it by"
        );
        // A session elsewhere says its own quest, and this machine's name
        // is the node's: neither reaches a row unless shaped as one.
        for unshaped in [
            "",
            "QEST-20261115-HARBOR; rm",
            "harbor",
            "QEST-2026111-HARBOR",
        ] {
            let mut odd = record.clone();
            odd["presence"]["questInfo"]["id"] = json!(unshaped);
            odd["presence"]["quest"] = json!(unshaped);
            assert_eq!(
                acts(&odd, &home),
                "switch talk pause stop",
                "a quest named {unshaped:?} is no quest's id to carry"
            );
        }
        record["presence"]["questInfo"]["id"] = json!("HARBOR");
        assert_eq!(
            made(&record, Place::default(), &home).act("carry")["ask"]["quest"],
            "HARBOR",
            "a quest minted bare is carried too"
        );
        for unshaped in ["", "-skiff", "skiff tern"] {
            let nowhere = Given {
                home: Some(unshaped),
                ..given()
            };
            assert_eq!(
                acts(&record, &nowhere),
                "switch talk pause stop",
                "a machine named {unshaped:?} is none to carry it to"
            );
        }
        record["presence"]["questInfo"] = json!({});
        record["presence"]["quest"] = json!("");
        assert_eq!(
            made(&record, Place::default(), &home).act("carry"),
            json!({"key": "verb:agent:carry", "ask": {"ask": "carry", "address": "P"}}),
            "an act it doesn't offer asks as any other, naming no carry"
        );
    }

    #[test]
    fn a_full_context_leads_and_warns() {
        let mut record = working();
        record["presence"]["usage"] = json!({"context": {"used": 842, "limit": 1000}});
        let row = made(&record, Place::default(), &given());
        assert!(row.side.starts_with("84% full"), "{}", row.side);
        assert_eq!(row.hue, "warning");
    }

    #[test]
    fn about_drops_only_a_title_that_leads() {
        assert_eq!(about("Reef: mends it", &["", "Reef"]), "mends it");
        assert_eq!(about("mends Reef: it", &["Reef"]), "mends Reef: it");
    }

    #[test]
    fn a_session_on_a_quest_kept_home_notes_nothing_of_its_id() {
        let mut record = working();
        record["presence"]["questInfo"] = json!({"id": "QEST-HOME", "title": "QEST-HOME"});
        record["presence"]["worksOn"] = json!("QEST-HOME");
        let row = made(&record, Place::default(), &given());
        assert_eq!(
            row.note, "",
            "what it works on is its quest's id alone, which says nothing under its title"
        );
    }

    #[test]
    fn waiting_members_fold_under_their_orchestrator_named_by_their_counts() {
        let records = [
            json!({"presence": {"addresses": ["O"], "busy": true}}),
            json!({"presence": {"addresses": ["A"], "orchestratedBy": "O"}}),
            json!({"presence": {"addresses": ["B"], "orchestratedBy": "O", "state": "paused"}}),
            json!({"presence": {"addresses": ["X"], "orchestratedBy": "O", "busy": true}}),
        ];
        let sessions: Vec<_> = records.iter().map(Session).collect();
        let given = given();
        let shown = rows_of(&sessions, &given, false, &|_| false);
        let keys: Vec<_> = shown.iter().map(Shown::key).collect();
        assert_eq!(keys, ["agent:O", "agent:X", "agents:fold:O"]);
        let Shown::Fold(fold) = &shown[2] else {
            panic!("the waiting fold: {shown:?}")
        };
        assert_eq!(
            (fold.name.as_str(), fold.depth),
            ("1 listening, 1 paused", 1)
        );
        let held: Vec<_> = fold.held.iter().map(Shown::key).collect();
        assert_eq!(held, ["agent:A", "agent:B"]);
        // Laid with no row made, as a light making lays them (inputs.rs).
        let by = Laying {
            joel_can: &given.joel_can,
            jobs: &given.jobs,
            put_off: &|_| false,
            listed: &|address| address == "X",
        };
        let (keys, orchestrating) = laid(&sessions, &by);
        let mut orchestrating: Vec<_> = orchestrating.into_iter().collect();
        orchestrating.sort_unstable();
        assert_eq!(
            (keys.join(" ").as_str(), orchestrating),
            (
                "agent:O agent:X agents:fold:O agent:A agent:B",
                vec!["O", "X"]
            ),
            "the same rows and fold, its members after it; and orchestrating, the one \
             with rows under it and one the harness lists though none is"
        );
    }

    #[test]
    fn one_parked_with_joels_want_open_is_never_folded_and_counts_as_needing_him() {
        let records = [
            json!({"presence": {"addresses": ["O"], "busy": true}}),
            json!({"presence": {"addresses": ["B"], "orchestratedBy": "O", "state": "paused"}}),
            json!({"presence": {"addresses": ["C"], "orchestratedBy": "O", "state": "paused"}}),
            json!({"presence": {"addresses": ["A"], "orchestratedBy": "O", "state": "parked",
                "session": "s-1", "wants": {"kind": "approval", "said": "May I push?"}}}),
        ];
        let sessions: Vec<_> = records.iter().map(Session).collect();
        let given = given();
        let shown = rows_of(&sessions, &given, false, &|_| false);
        let keys: Vec<_> = shown.iter().map(Shown::key).collect();
        assert_eq!(
            keys,
            ["agent:O", "agent:A", "agents:fold:O"],
            "parked with his want open, it sorts first and stays out of the fold"
        );
        // Every place counts it from the same answer (standing.rs).
        assert_eq!(
            sessions
                .iter()
                .map(|one| one.stands_to_joel(&given.joel_can, &given.jobs))
                .collect::<Vec<_>>(),
            [
                Stands::Working,
                Stands::Paused,
                Stands::Paused,
                Stands::Needs
            ]
        );
    }

    #[test]
    fn one_whose_want_joel_put_off_sorts_and_folds_as_it_would_wanting_nothing() {
        let records = [
            json!({"presence": {"addresses": ["O"], "busy": true}}),
            json!({"presence": {"addresses": ["B"], "orchestratedBy": "O", "state": "paused"}}),
            json!({"presence": {"addresses": ["C"], "orchestratedBy": "O", "state": "paused"}}),
            json!({"presence": {"addresses": ["A"], "orchestratedBy": "O", "state": "parked",
                "session": "s-1", "wants": {"kind": "approval", "said": "May I push?"}}}),
        ];
        let sessions: Vec<_> = records.iter().map(Session).collect();
        let shown = rows_of(&sessions, &given(), false, &|one| one.address() == "A");
        let keys: Vec<_> = shown.iter().map(Shown::key).collect();
        assert_eq!(
            keys,
            ["agent:O", "agents:fold:O"],
            "its want put off, it lifts nothing and waits in the fold, parked, for its hour"
        );
        let Some(Shown::Fold(fold)) = shown.last() else {
            panic!("a fold last");
        };
        assert_eq!(fold.name, "2 paused, 1 parked");
    }

    #[test]
    fn a_session_standing_at_the_top_is_never_folded_and_goes_by_its_own_name() {
        // Joel looked for the void and found nothing: it was one of 23 in
        // its orchestrator's fold (QCXZEB, 2026-11-12).
        let top = json!({"name": "The Void", "keywords": ["void", "say it once"]});
        let records = [
            json!({"presence": {"addresses": ["O"], "busy": true}}),
            json!({"presence": {"addresses": ["A"], "orchestratedBy": "O"}}),
            json!({"presence": {"addresses": ["B"], "orchestratedBy": "O", "state": "paused"}}),
            json!({"presence": {"addresses": ["V"], "orchestratedBy": "O", "busy": true,
                "questInfo": {"title": "Say It Once"}, "standsAtTop": top}}),
        ];
        let sessions: Vec<_> = records.iter().map(Session).collect();
        let shown = rows_of(&sessions, &given(), true, &|_| false);
        let keys: Vec<_> = shown.iter().map(Shown::key).collect();
        assert_eq!(
            keys,
            ["agent:V", "agent:O", "agents:fold:O"],
            "at the top, under nobody, before the orchestration it left"
        );
        let Shown::Session(row) = &shown[0] else {
            panic!("its own row: {shown:?}")
        };
        assert_eq!((row.name.as_str(), row.depth), ("The Void", 0));
        assert!(
            row.also.ends_with(" void say it once"),
            "found by its words too: {}",
            row.also
        );
        assert_eq!(row.ranked.belongs, "", "it belongs to no orchestration");
        assert_eq!(row.returns, "talk", "Return talks to it, at work or not");
    }
}
