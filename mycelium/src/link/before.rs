//! What an end says beside a session's presence of its holds, which
//! only its machine's node knows: the holds it stood in before the
//! one it is held by now, and how bringing it back after a boot
//! stands.
//!
//! A window keeps the id of the hold it joined. On 10 December 2026
//! the person's buffers of sessions on another machine could not be
//! opened after that machine booted: each named a hold the boot had
//! ended, and only that machine's own row of the session said which
//! hold stood in its place. So the two cross beside the presence, as
//! fields of its frame and never of its body, since they are a
//! node's word and no session's. The hearing end lays them in the
//! body it keeps under the link's own names
//! ([`mesh::HELD_BEFORE_AS`], [`mesh::RETURNING_AS`]), in place of
//! anything the presence says of itself, as it lays the held id.
//!
//! What is heard is held to what a node says of its own machine.
//! The holds before are kept only of a session the frame says is
//! held by an id a hold could have, each such an id, the hold it
//! is held by never among them, none twice, and at most
//! [`BEFORE_MOST`], the first said being the newest. A return is
//! kept without the sentence its node's log has, which stays on its
//! machine, and only where the hold a boot ended it in is an id a
//! hold could have; the hold that resumes it is left out where it
//! is none, and its reason is kept as one line of the length a
//! row reads ([`one_line`]) without the blanks at its ends, those
//! at its head gone before it is cut, or as none where nothing but
//! blanks is left of it. Anything else is
//! read as none said: it costs the word and never the presence.
//!
//! With them crosses a third word of the node's, of another kind:
//! the holds on other machines that its book of starts names the
//! session's cell as starting ([`StartedOn`]). It goes only when it
//! moves ([`crate::wire::StartedOnSaid`]), so the one last said
//! stands until another is, and the
//! hearing end lays it under a name of the link's own too
//! ([`mesh::STARTED_ON_AS`]). It is kept only of a session the
//! sayer says as its own, each hold on another machine than the
//! sayer and by an id a hold could have, none twice, and at most
//! [`StartedOn::MOST`].
//!
//! A fourth word of the node's goes in the body itself, as what a
//! holder counts joined does: that its session is a rehearsal
//! ([`mesh::REHEARSAL_AS`]). The sending end lays it from what its
//! node answers of a held session and from nothing the session
//! says ([`its_nodes_words`]). The hearing end keeps it only as
//! `true`, only of a session the frame says a hold keeps by an id
//! a hold could have, and only from an end whose hello says its
//! node keeps the word ([`Before::keeping`]): an end from before
//! it lays none, so one it sent is its session's own. A stub says
//! the word another way, beside the hold that joins its session
//! ([`crate::link::stubs::whole_alone::a_rehearsal`]), and of a
//! stub it is kept only as said so, from such an end. The word
//! hides what
//! its session asks of the person, so it is kept from nothing that
//! could say it falsely, and where it is lost the asks show.
//!
//! What it grants: nothing. A machine names only holds of its own,
//! and a join of the hold a row names meets that machine's judge as
//! any join does, so a worker's word of them is kept as any end's
//! is, where its word of a starter is not. A return heard is drawn
//! and never weighed: no judge, look or placement here reads it.
//! The holds a cell started elsewhere are read by one judge alone,
//! the end that hears a worker name that cell a hold's starter
//! (`presence::heard::kept`), and end, open or count nothing.

use serde::Deserialize;
use serde_json::{Map, Value};

use super::paced;
use crate::declared;
use crate::hold;
use crate::mesh;
use crate::record::Returning;
use crate::wire::{StartedOn, StartedOnSaid};

/// The most holds kept of those a far end says a session stood in
/// before, which is the most a node says of its own
/// (`held_before::BEFORE_MOST` in [`crate::node`]).
pub(super) const BEFORE_MOST: usize = 8;

/// The longest reason kept of a return, in bytes: a line a person
/// reads cold, which is the most a node says of its own
/// (`returning::WHY_MOST` in [`crate::node`]) and the most a row
/// reads of one kept ([`crate::mesh`]).
pub(super) const WHY_MOST: usize = 160;

/// The names a link keeps a node's words under in a presence's
/// body. What a session says of itself under one never goes over a
/// link, so no hearer, however old, keeps it as the link's word.
pub(super) const A_NODES_ALONE: [&str; 6] = [
    mesh::HELD_AS,
    mesh::STARTED_BY_AS,
    mesh::JOINED_AS,
    mesh::HELD_BEFORE_AS,
    mesh::RETURNING_AS,
    mesh::REHEARSAL_AS,
];

/// Lays in `fields`, a presence's body as it goes over a link, the
/// words of `said` that this machine's node says and that go in the
/// body: what its holder counts of the terminals joined to it, where
/// there is a count, and that it is a rehearsal, where its node
/// answered so. Each goes under the link's own name, so a patch says
/// a change to it as any field's, and an end from before either keeps
/// it as a field it reads nothing of.
pub(super) fn its_nodes_words(fields: &mut Map<String, Value>, said: &paced::Said) {
    if let Some(joined) = &said.joined {
        fields.insert(mesh::JOINED_AS.to_owned(), joined.clone());
    }
    if said.returned.as_ref().is_some_and(|node| node.rehearsal) {
        fields.insert(mesh::REHEARSAL_AS.to_owned(), Value::Bool(true));
    }
}

/// What a frame says of a session's holds beside its presence.
#[derive(Debug)]
pub(super) struct Before {
    /// The holds it stood in before, newest first.
    pub(super) stood_in: Vec<String>,
    /// How bringing it back stands.
    pub(super) returning: Option<Box<Returning>>,
    /// The holds on other machines its cell started, where the far
    /// end has said any that stand.
    pub(super) started_on: Vec<StartedOn>,
    /// Whether the end that said it says in its hello that its node
    /// keeps a rehearsal's word, so the word in a presence it sent
    /// is that node's ([`Self::keeping`]).
    rehearsals: bool,
}

impl Before {
    /// What a frame said beside a presence: the holds its session
    /// stood in before, how its return stands, and the holds its
    /// cell started on other machines that stand as last said.
    pub(super) fn heard(
        held_before: Vec<String>,
        returning: Option<Box<Returning>>,
        started_on: StartedOnSaid,
    ) -> Self {
        Self {
            stood_in: held_before,
            returning,
            started_on: started_on.0.unwrap_or_default(),
            rehearsals: false,
        }
    }

    /// This, as heard of an end whose hello says its node keeps a
    /// rehearsal's word where `rehearsals`: only such an end lays
    /// that word in a presence from its node's answer.
    pub(super) const fn keeping(mut self, rehearsals: bool) -> Self {
        self.rehearsals = rehearsals;
        self
    }

    /// Lays in `fields`, a presence's body, what this holds of a
    /// session the frame says is held as `held`, under the link's
    /// own names and in place of anything the body says under them,
    /// each held to what a node says (see the module). The body's
    /// word that its session is a rehearsal is kept or taken off
    /// here too.
    pub(super) fn laid(self, fields: &mut Map<String, Value>, held: Option<&str>) {
        fields.remove(mesh::HELD_BEFORE_AS);
        fields.remove(mesh::RETURNING_AS);
        let rehearsal = fields.remove(mesh::REHEARSAL_AS) == Some(Value::Bool(true));
        let stub = fields.contains_key(crate::link::stubs::RELAYED_FROM);
        let held = held.filter(|held| hold::is_an_id(held));
        let rehearsal = if stub {
            crate::link::stubs::whole_alone::a_rehearsal(fields)
        } else {
            rehearsal && held.is_some()
        };
        if rehearsal && self.rehearsals {
            fields.insert(mesh::REHEARSAL_AS.to_owned(), Value::Bool(true));
        }
        let mut before: Vec<String> = Vec::new();
        for id in self.stood_in {
            let stands = held.is_some_and(|held| held != id);
            if stands && hold::is_an_id(&id) && !before.contains(&id) && before.len() < BEFORE_MOST
            {
                before.push(id);
            }
        }
        if !before.is_empty() {
            let before = before.into_iter().map(Value::String).collect();
            fields.insert(mesh::HELD_BEFORE_AS.to_owned(), Value::Array(before));
        }
        let returning = self.returning.and_then(|returning| kept(*returning));
        let returning = returning.map(serde_json::to_value);
        if let Some(Ok(returning)) = returning {
            fields.insert(mesh::RETURNING_AS.to_owned(), returning);
        }
        fields.remove(mesh::STARTED_ON_AS);
        if let Ok(started_on) = serde_json::to_value(self.started_on)
            && started_on.as_array().is_some_and(|holds| !holds.is_empty())
        {
            fields.insert(mesh::STARTED_ON_AS.to_owned(), started_on);
        }
    }

    /// This, keeping of the holds its cell started elsewhere only
    /// what `sayer`, the machine at the other end, may say beside
    /// `body`, the presence it goes with: none beside a stub or a
    /// presence that names another machine, since a machine's book
    /// speaks of its own sessions' cells; and beside its own, each
    /// hold on another machine than `sayer`, by an id a hold could
    /// have, once, the first [`StartedOn::MOST`] of them.
    pub(super) fn of_its_own(mut self, body: &Value, sayer: &str) -> Self {
        let said = std::mem::take(&mut self.started_on);
        let stub = body.get(crate::link::stubs::RELAYED_FROM).is_some();
        if stub || !crate::link::speaks_for(body, sayer) {
            return self;
        }
        for hold in said {
            let another = hold.machine != sayer && !hold.machine.is_empty();
            if another
                && hold::is_an_id(&hold.held)
                && !self.started_on.contains(&hold)
                && self.started_on.len() < StartedOn::MOST
            {
                self.started_on.push(hold);
            }
        }
        self
    }

    /// What the link laid in `body`, a presence it kept
    /// ([`Self::laid`]), to say again as it was.
    pub(super) fn stamped_in(body: &Value) -> Self {
        let held_before = body.get(mesh::HELD_BEFORE_AS).and_then(Value::as_array);
        let returning = body
            .get(mesh::RETURNING_AS)
            .and_then(|said| serde_json::from_value(said.clone()).ok());
        Self {
            stood_in: held_before
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            returning,
            started_on: started_on_in(body),
            rehearsals: false,
        }
    }
}

/// The holds the link laid in `body`, a presence it kept, as those
/// its session's cell started on other machines ([`Before::laid`]).
pub(super) fn started_on_in(body: &Value) -> Vec<StartedOn> {
    let said = body.get(mesh::STARTED_ON_AS).and_then(Value::as_array);
    let holds = said.into_iter().flatten();
    holds
        .filter_map(|hold| StartedOn::deserialize(hold).ok())
        .collect()
}

/// `returning` as it is kept: without its node's own sentence,
/// without who begins it, why and in what fence it ran, which are
/// its own machine's words alone and which no end is believed of,
/// and none where the hold a boot ended it in is no id a hold
/// could have. The hold that resumes it is left out where it is no such
/// id, and its reason is kept as one line without the blanks at
/// its ends ([`one_line`]), or as none where nothing but blanks is
/// left of it: a join draws a reason after a colon, and would draw
/// a colon and nothing for one that is empty or shows as nothing.
/// A letter that shows as nothing and is no blank, as a braille
/// blank is, is kept as any letter.
fn kept(returning: Returning) -> Option<Returning> {
    if !hold::is_an_id(&returning.was) {
        return None;
    }
    let why = returning.why.as_deref().map(one_line);
    Some(Returning {
        hold: returning.hold.filter(|id| hold::is_an_id(id)),
        why: why.filter(|line| !line.is_empty()),
        said: None,
        begins: None,
        cause: None,
        ran: None,
        ..returning
    })
}

/// `why`, a far node's reason, as one line: without its control
/// letters, its line and paragraph separators and its format
/// letters, without the blanks at its head, cut where a letter ends
/// to [`WHY_MOST`] bytes at the most, and then without the blanks
/// at its end. The blanks at its head go before the cut, so they
/// spend none of its length: cut first, a reason behind 160 blanks
/// was kept as none (our council 000156).
///
/// What it gives: a reason no longer than a row cuts one to, and
/// cleaned of more than a row cleans, which takes out controls
/// alone as it reads ([`crate::mesh`]). A node says its own reason
/// in one line of that length with each control escaped, and no
/// reason a node says today holds a letter this takes out, so its
/// word comes through whole but for blanks at its ends: by what a
/// node says, and by nothing here. The row's reading stands as it
/// was: a body this fn never laid is cleaned by the row's rule
/// alone.
fn one_line(why: &str) -> String {
    let mut line = String::new();
    let letters = why.chars().filter(|letter| !declared::escaped(*letter));
    for letter in letters.skip_while(|letter| letter.is_whitespace()) {
        if line.len() + letter.len_utf8() > WHY_MOST {
            break;
        }
        line.push(letter);
    }
    line.truncate(line.trim_end().len());
    line
}

/// The holds a frame says a session stood in before, read so that a
/// shape this build can't read costs the word and not the frame:
/// anything but a list is none, and anything in it but a string is
/// left out.
pub(super) fn ids_read<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Vec<String>, D::Error> {
    let Value::Array(ids) = Value::deserialize(from)? else {
        return Ok(Vec::new());
    };
    let said = |id| {
        if let Value::String(id) = id {
            Some(id)
        } else {
            None
        }
    };
    Ok(ids.into_iter().filter_map(said).collect())
}

/// How a frame says a session's return stands, read so that a shape
/// this build can't read is none said.
pub(super) fn returning_read<'de, D: serde::Deserializer<'de>>(
    from: D,
) -> Result<Option<Box<Returning>>, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(from)?).ok())
}
