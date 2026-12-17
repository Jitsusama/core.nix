//! What the user daemon tells its person, from how its status moved over a
//! step: one notice, replaced in place as things change, and withdrawn
//! once no disk is nearly full. A notice says what happened, why it
//! matters, and what to do or that nothing is needed. A filling
//! disk is the launcher's to show and never a notice: the guard passes
//! over it every half hour or so, mostly taking nothing, and a notice each
//! time taught Joel to ignore them. Routine upkeep and a disk easing say
//! nothing either. What stands to be told, once a disk is filling, is kept in
//! the status file as well, for whoever looks after the machine to read
//! without its person being shown it.

use crate::band::Band;
use crate::daemon::{FilesystemStatus, LastPass, Status};
use crate::giving_way::Way;
use crate::units::{shown, whole};
use crate::words::{lower, named};
use crate::writers::Frozen;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Urgency {
    Normal,
    Critical,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Notice {
    pub summary: String,
    pub body: String,
    pub urgency: Urgency,
    /// What it is about, a pass's figures left out: its summary, and
    /// what a pass left short asks of its person. A notice the person
    /// put away is shown again only once this or its urgency changes.
    /// It is the desktop's to go by and no part of the status file.
    #[serde(skip)]
    pub matter: String,
}

impl Notice {
    /// This notice as one about what it `asks` beside its summary.
    fn asking(mut self, asks: &str) -> Notice {
        self.matter = format!("{}: {asks}", self.matter);
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// Shows this, in place of whatever was shown.
    Show(Notice),
    /// Takes away whatever was shown.
    Withdraw,
}

/// What to tell, given the status before a step and after it: a writer
/// frozen, else a finished pass on a disk its notice words as nearly
/// full or worse, else a pass on a filling one that failed where the
/// last didn't, else the worse band a nearly full disk entered, else
/// the notice withdrawn once no disk is nearly full, or a writer still
/// frozen or a failing that stands told in its place, or once a pass on
/// the disk that failed frees some or finds it no longer filling.
pub fn change(before: &Status, after: &Status) -> Option<Change> {
    // A writer frozen stops somebody's work, so it's told before anything.
    if let Some(frozen) = after
        .frozen
        .iter()
        .find(|frozen| !before.frozen.iter().any(|was| was.unit == frozen.unit))
    {
        return Some(Change::Show(froze(frozen, after)));
    }
    // By the band its notice is worded in, not the one the pass was
    // aimed in: a forecast aims a reach at nearly full on a disk still
    // filling, and a notice of it said «still filling» of a disk that
    // is the launcher's to show.
    if let Some(last) = &after.last
        && after.last != before.last
        && told_in(last, after) >= Band::NearlyFull
    {
        return Some(Change::Show(passed(last, after)));
    }
    // Failing is told once a filling disk starts it, not each pass after:
    // it's the guard that's broken, and a notice a pass taught Joel to
    // ignore the rest.
    if let Some(last) = &after.last
        && after.last != before.last
        && last.failing.is_some()
        && before.last.as_ref().is_none_or(|was| was.failing.is_none())
    {
        return Some(Change::Show(passed(last, after)));
    }
    // A notice says how the guard stands now: on 16 November Joel read that
    // clearing was failing eight minutes after two passes had freed 33 GiB.
    // So the first pass on that disk that frees some, or finds it no longer
    // filling, takes it away, whatever passed between; a pass elsewhere, or
    // one that freed nothing, says nothing of it. A frozen writer's notice,
    // or a nearly full disk's, goes back in its place.
    if before.failed.is_some() && after.failed.is_none() {
        let fullest = after
            .filesystems
            .iter()
            .filter(|filesystem| filesystem.band >= Band::NearlyFull)
            .max_by_key(|filesystem| filesystem.band);
        return Some(match (after.frozen.first(), fullest) {
            (Some(frozen), _) => Change::Show(froze(frozen, after)),
            (None, Some(filesystem)) => Change::Show(full(filesystem)),
            (None, None) => Change::Withdraw,
        });
    }
    let was = |filesystem: &FilesystemStatus| {
        before
            .filesystems
            .iter()
            .find(|earlier| earlier.path == filesystem.path)
            .map_or(Band::Healthy, |earlier| earlier.band)
    };
    let entered = after
        .filesystems
        .iter()
        .filter(|filesystem| {
            filesystem.band >= Band::NearlyFull && filesystem.band > was(filesystem)
        })
        .max_by_key(|filesystem| filesystem.band);
    if let Some(filesystem) = entered {
        return Some(Change::Show(full(filesystem)));
    }
    // A pass's own measure can find nearly full a disk no step did, and
    // its notice goes once a step measures the disk again as less,
    // whether or not the status held the disk as the pass ended: a
    // step that can't measure a disk no step has measured since takes
    // back nothing of it, and one that finds it gone takes it all. A pass
    // that failed is none of these, since what it told stands until a
    // pass on its disk ends the failing, above.
    let pressed = |status: &Status| {
        let passed = status.last.as_ref();
        passed
            .is_some_and(|last| last.failing.is_none() && told_in(last, status) >= Band::NearlyFull)
            || status
                .filesystems
                .iter()
                .any(|filesystem| filesystem.band >= Band::NearlyFull)
    };
    // What was told stands while a disk presses, and a failing told
    // once none does stands while its disk is held below healthy.
    let told = pressed(before) || failing(before).is_some();
    if pressed(after) || !told || !pressed(before) && failing(after).is_some() {
        return None;
    }
    // A writer still frozen, or else a failing that stands, is what
    // there is to tell once no disk presses: a notice of a disk nearly
    // full may have stood in its place, and a failing taken back here
    // was never told again.
    Some(match (after.frozen.first(), failing(after)) {
        (Some(frozen), _) => Change::Show(froze(frozen, after)),
        (None, Some(failed)) => Change::Show(passed(failed, after)),
        (None, None) => Change::Withdraw,
    })
}

/// The failing that stands on a disk `status` holds below healthy.
/// Only a pass on its own disk ends a failing, so one on a disk gone
/// or healthy again stands with nothing left to end it, and says
/// nothing true of now.
fn failing(status: &Status) -> Option<&LastPass> {
    let failed = status.failed.as_ref()?;
    here(failed, status)
        .filter(|here| here.band != Band::Healthy)
        .map(|_| failed)
}

/// What stands to be told now, whoever is told it: a writer frozen, else
/// a pass that ended short on a disk still below healthy, in that band or
/// a milder one since, else the worst nearly full disk, else a failing
/// that stands on a disk still below healthy. Unlike
/// `change`, it speaks once a disk is filling, since a pass on a filling disk that
/// found nothing left is worth knowing to whoever can clear what the
/// guard may not.
pub fn standing(status: &Status) -> Option<Notice> {
    if let Some(frozen) = status.frozen.first() {
        return Some(froze(frozen, status));
    }
    let band = |path: &std::path::Path| {
        status
            .filesystems
            .iter()
            .find(|filesystem| filesystem.path == path)
            .map_or(Band::Healthy, |filesystem| filesystem.band)
    };
    // A pass at work on the same disk may clear what the one before
    // couldn't, so the one before isn't told while it runs.
    if let Some(last) = &status.last
        && status
            .passing
            .as_ref()
            .is_none_or(|passing| passing.path != last.path)
        && last.end != "reached"
        && band(&last.path) != Band::Healthy
        && last.band >= band(&last.path)
    {
        return Some(passed(last, status));
    }
    let fullest = status
        .filesystems
        .iter()
        .filter(|filesystem| filesystem.band >= Band::NearlyFull)
        .max_by_key(|filesystem| filesystem.band);
    let failing = || failing(status).map(|failed| passed(failed, status));
    fullest.map(full).or_else(failing)
}

/// What the desktop is told at a step: the `newer` change, else the
/// one it `missed` before. A newer change takes a missed one's place,
/// since told after it the older stood on the desktop; but by the
/// status `after` the step a writer still frozen is told first. A
/// freeze is told only at the step that makes it, so one the desktop
/// missed was dropped for good by any change after it, and it is the
/// one notice that says how to let a writer go on.
#[must_use]
pub fn to_tell(newer: Option<Change>, missed: Option<Change>, after: &Status) -> Option<Change> {
    match (newer, missed, after.frozen.first()) {
        (Some(_), Some(_), Some(frozen)) => Some(Change::Show(froze(frozen, after))),
        (newer, missed, _) => newer.or(missed),
    }
}

/// The notice of a writer frozen, with how to let it go on.
fn froze(frozen: &Frozen, status: &Status) -> Notice {
    let disk = disk(&frozen.path);
    let free = status
        .filesystems
        .iter()
        .find(|filesystem| filesystem.path == frozen.path)
        .map_or_else(|| "little".to_owned(), |filesystem| shown(filesystem.free));
    let writer = named_by_itself(&frozen.name);
    said(
        &format!("Froze {writer}, which was filling {}", lower(&disk)),
        &format!(
            "{disk} had {free} free and nothing else was safe to clear. {writer} carries on \
             by itself once there's room, or now if you run disk-guard thaw."
        ),
        Urgency::Critical,
    )
}

/// A notice of `summary` and `body` as plain text on one line each,
/// whatever they hold that another process chose: a writer's name, a
/// tool's last words.
fn said(summary: &str, body: &str, urgency: Urgency) -> Notice {
    let summary = plain(summary);
    Notice {
        matter: summary.clone(),
        summary,
        body: plain(body),
        urgency,
    }
}

/// `text` as a notification server draws nothing of but its words. One
/// may read markup in what it's sent, so each `<` and `>` is said as
/// the single quotation mark that looks like it, which no server reads
/// as a tag and which keeps the guard's own `<41 bytes left out>`
/// readable, and an `&` that could begin an entity as `?`: one in an
/// address's query begins none and stays, so the address still names
/// what it did. What the terminal kit keeps from a terminal is said as
/// a space, as on a line of a command's: a control, a line or paragraph
/// separator and a mark that turns a run of text about among them,
/// with which a name wrote a line of its own or reversed the guard's.
fn plain(text: &str) -> String {
    let seen = terminal_kit::layout::blanked(text);
    let mut said = String::with_capacity(seen.len());
    for (at, c) in seen.char_indices() {
        said.push(match c {
            '<' => '\u{2039}',
            '>' => '\u{203a}',
            '&' if begins_entity(&seen[at + 1..]) => '?',
            _ => c,
        });
    }
    said
}

/// Whether an `&` followed by `rest` could begin an entity a server
/// decodes into another character: a name of letters and digits, or
/// `#` and a number, closed by `;`.
fn begins_entity(rest: &str) -> bool {
    let name = rest.strip_prefix('#').unwrap_or(rest);
    let ends = name.find(|c: char| !c.is_ascii_alphanumeric());
    ends.is_some_and(|ends| ends > 0 && name[ends..].starts_with(';'))
}

/// A name another process chose, or words that hold one, with no bare
/// address in it: the desktop's own server makes a link of an address
/// begun `http://` or `https://`, and a process names itself. An
/// entity that would spell one's colon goes as any does. Another
/// server may link more, a bare host among it, which this doesn't
/// stop. A tool's last words keep their address, which says where its
/// failure was, and is the word of a command the guard's own settings
/// name.
fn with_no_address(name: &str) -> String {
    name.replace("://", "?//")
}

/// A writer's `name` as a notice says it: between quotation marks,
/// since a name is fifteen bytes of any words, and said bare «x. All
/// is well» read on as the guard's own. A run of marks in it that
/// would close the quotation to the eye is said as one apostrophe:
/// those `closes_a_quotation` lists, the apostrophe and its like
/// among them, since two of those side by side draw as the mark, and
/// they draw side by side with only what takes no room between them,
/// or a space narrower than a letter. An accent that sits upon a space
/// is drawn as a mark by itself, as Unicode spells the acute and the
/// double acute, and one upon a mark is drawn with it, so each is of
/// the run. A letter Unicode spells as an apostrophe and an n is said
/// as those two.
/// A font may draw some other character alike, which this doesn't
/// stop. Nothing is escaped, as a journal's line escapes it, since a
/// person reads this and a name's own apostrophe or backslash told
/// with a backslash before it reads as a fault of the guard's. What
/// a name holds that isn't to be drawn is said as a space before its
/// marks are read, as `plain` says it after: an accent after a control
/// is then one upon a space, which is how it is drawn.
fn named_by_itself(name: &str) -> String {
    let drawn = terminal_kit::layout::blanked(name);
    let mut within = String::with_capacity(drawn.len());
    // Whether a mark is the last thing in it that takes room, and
    // whether a space is, as at its start: an accent that opens a name
    // has the quotation mark to sit upon.
    let (mut marked, mut spaced) = (false, true);
    for c in drawn.chars() {
        let mark = closes_a_quotation(c) || (marked || spaced) && sits_upon(c);
        let (mark, letter) = match c {
            '\u{149}' => (true, Some('n')),
            c => (mark, (!mark).then_some(c)),
        };
        if mark && !marked {
            within.push('\'');
        }
        marked = (marked || mark) && letter.is_none_or(parts_no_marks);
        let blank = |c: char| c.is_whitespace() || draws_blank(c);
        spaced = letter.is_some_and(|c| blank(c) || spaced && takes_no_room(c));
        within.extend(letter);
    }
    with_no_address(&format!("\"{within}\""))
}

/// Whether `c` is drawn as a blank though Unicode calls it no space
/// and the kit keeps it: the blank braille cell and the Hangul fillers
/// that open a syllable. An accent after one is drawn upon a blank, as
/// a mark by itself.
fn draws_blank(c: char) -> bool {
    matches!(c, '\u{115f}'..='\u{1160}' | '\u{2800}')
}

/// Whether two marks either side of `c` still draw as one: it takes no
/// room, or is a space narrower than a letter, the six-per-em, the
/// punctuation, the thin, the hair and the narrow no-break.
fn parts_no_marks(c: char) -> bool {
    takes_no_room(c) || matches!(c, '\u{2006}' | '\u{2008}'..='\u{200a}' | '\u{202f}')
}

/// Whether `c` is an accent drawn upon the character before it: one of
/// Unicode's combining diacritical marks, less the joiner among them
/// that draws nothing, of the Cyrillic or the Hebrew accents, or of
/// the kana's voiced sound marks. Upon a space a Cyrillic breathing
/// draws as the Greek ones `closes_a_quotation` lists, the Hebrew
/// geresh and gershayim as the punctuation of their names, and the
/// voiced sound mark as two strokes. Which accent it is isn't read:
/// any of them upon a space is a mark.
fn sits_upon(c: char) -> bool {
    let accents = matches!(
        c,
        '\u{300}'..='\u{36f}'
            | '\u{483}'..='\u{487}'
            | '\u{591}'..='\u{5af}'
            | '\u{1ab0}'..='\u{1aff}'
            | '\u{1dc0}'..='\u{1dff}'
            | '\u{20d0}'..='\u{20ff}'
            | '\u{3099}'..='\u{309a}'
            | '\u{fe20}'..='\u{fe2f}'
    );
    accents && c != '\u{34f}'
}

/// Whether `c` is drawn in no room of its own, so the characters either
/// side of it draw side by side: a joiner, a variation selector, a
/// mark that sits on the letter before it, and the soft hyphen, which
/// is drawn only where a line breaks at it. The kit's layout gives
/// each of them no width.
fn takes_no_room(c: char) -> bool {
    terminal_kit::layout::width(c.encode_utf8(&mut [0; 4])) == 0
}

/// Whether `c` reads as the mark that ends a quotation begun `"`, or
/// as half of it: that mark, the apostrophe, the grave and the acute,
/// the diaeresis, the modifier primes, apostrophes and accents, the
/// double acute accents, the Greek numeral sign and tonos, the
/// Armenian apostrophe, geresh and gershayim, the Greek breathings
/// and accents that stand alone, by themselves and in pairs, the
/// quotation marks single and double, the primes, the quotation
/// ornaments light and heavy, the ditto marks, the voiced sound mark
/// that stands alone, the saltillo and the full-width forms. The
/// half-width voiced sound mark is none: it is how half-width kana
/// spell a voiced syllable, and a name written in them is said as
/// written.
/// Those Unicode says are the same as one of these, or as one with a
/// mark upon it, are among them: a server that makes its text of one
/// form turns each into the mark after the guard let it by.
/// The bar's disk piece says a frozen writer's name by a copy of this
/// list, of `sits_upon`'s and of `parts_no_marks`'s, which its check
/// reads out of this file: each stays worded as it is, a list the
/// check can read whole, or that check fails and says what it couldn't.
fn closes_a_quotation(c: char) -> bool {
    matches!(
        c,
        '"' | '\''
            | '`'
            | '\u{a8}'
            | '\u{b4}'
            | '\u{2b9}'..='\u{2bd}'
            | '\u{2c8}'
            | '\u{2ca}'..='\u{2cb}'
            | '\u{2dd}'
            | '\u{2ee}'
            | '\u{2f6}'
            | '\u{374}'
            | '\u{384}'..='\u{385}'
            | '\u{55a}'
            | '\u{5f3}'..='\u{5f4}'
            | '\u{1fbd}'
            | '\u{1fbf}'
            | '\u{1fc1}'
            | '\u{1fcd}'..='\u{1fcf}'
            | '\u{1fdd}'..='\u{1fdf}'
            | '\u{1fed}'..='\u{1fef}'
            | '\u{1ffd}'..='\u{1ffe}'
            | '\u{2018}'..='\u{201f}'
            | '\u{2032}'..='\u{2037}'
            | '\u{2057}'
            | '\u{275b}'..='\u{275e}'
            | '\u{1f676}'..='\u{1f678}'
            | '\u{2e42}'
            | '\u{3003}'
            | '\u{301d}'..='\u{301f}'
            | '\u{309b}'
            | '\u{a78c}'
            | '\u{ff02}'
            | '\u{ff07}'
            | '\u{ff40}'
    )
}

/// The notice of a disk nearly or critically full, before its pass ends.
fn full(filesystem: &FilesystemStatus) -> Notice {
    let disk = disk(&filesystem.path);
    let free = shown(filesystem.free);
    if filesystem.band == Band::CriticallyFull {
        said(
            &format!("{disk} is critically full"),
            &format!(
                "{free} free, and saves may fail. The guard is clearing what it can, and \
                 freezes whatever is filling the disk if that isn't enough."
            ),
            Urgency::Critical,
        )
    } else {
        said(
            &format!("{disk} is nearly full"),
            &format!(
                "{free} free. The guard is clearing everything it safely can; nothing is \
                 needed from you yet."
            ),
            Urgency::Normal,
        )
    }
}

/// The notice of `last`, a pass below healthy that finished: what it
/// cleared, and what's left to do, if anything.
fn passed(last: &LastPass, after: &Status) -> Notice {
    let disk = disk(&last.path);
    let free = here(last, after).map_or_else(|| "little".to_owned(), |here| shown(here.free));
    let band = told_in(last, after);
    let urgency = if band == Band::CriticallyFull {
        Urgency::Critical
    } else {
        Urgency::Normal
    };
    if let Some(failing) = &last.failing {
        let cleared = match (unmeasured(last), last.freed) {
            (Some(took), _) => took,
            (None, 0) => "Nothing cleared".to_owned(),
            (None, freed) => format!("Cleared only {}", shown(freed)),
        };
        let timing = if failing.timed_out {
            ", one running out of time"
        } else {
            ""
        };
        return said(
            &format!("Clearing {} is failing", lower(&disk)),
            &format!(
                "{cleared}, with {free} free: {} of the {} things the guard tried failed{timing}. \
                 The last said: {}. disk-guard journal says more.",
                failing.failed, failing.tried, failing.last
            ),
            urgency,
        );
    }
    if last.end == "reached" {
        return said(
            &format!("Made room on {}", lower(&disk)),
            &format!(
                "Cleared {} of builds and caches; {free} free now. Nothing is needed from you.",
                shown(last.freed)
            ),
            urgency,
        );
    }
    let cleared = match (unmeasured(last), last.freed) {
        (Some(took), _) => format!("{took}, and only {free} is free"),
        (None, 0) => format!("Nothing cleared, and only {free} is free"),
        (None, freed) => format!("Cleared {}, but only {free} is free", shown(freed)),
    };
    let what = match last.end.as_str() {
        "exhausted" => format!(
            "{cleared} and nothing else is safe to clear. Delete something you don't need; \
             disk-guard plan lists what's left."
        ),
        "stalled" => format!(
            "{cleared}. Deleting stopped freeing space, so the guard waits a little before \
             trying again; nothing is needed from you yet."
        ),
        "waiting" => format!(
            "{cleared}. Nix's store holds more to delete, which the guard takes once Nix's \
             database is free and its last delete has rested; nothing is needed from you yet."
        ),
        // A critically full disk can't wait on a listing for its owner's
        // help, which it was asked for after each such pass before.
        crate::pass::RELISTING if band == Band::CriticallyFull => format!(
            "{cleared}. Nix's garbage is to be listed again, which may name more for the \
             guard to take. Delete something you don't need meanwhile; disk-guard plan \
             lists what's left."
        ),
        crate::pass::RELISTING => format!(
            "{cleared}. Nix's garbage is to be listed again, which may name more for the \
             guard to take; nothing is needed from you yet."
        ),
        "unfinished" => format!(
            "{cleared}. The guard ran as long as one pass may and takes up the rest at its \
             next look; nothing is needed from you yet."
        ),
        "stopped" if last.gave_way.is_some() => gave_way(&cleared, last.gave_way.as_ref(), band),
        // An error's own words, which may hold a path another process named.
        failed => format!(
            "{cleared}. The guard {}. disk-guard journal says more.",
            with_no_address(failed)
        ),
    };
    // Left short, whoever is filling it is worth knowing.
    let body = match &after.writer {
        Some(writer) => format!(
            "{what} {} (pid {}) is writing most, at {} a second.",
            named_by_itself(&writer.name),
            writer.pid,
            shown(whole(writer.rate))
        ),
        None => what,
    };
    let still = match band {
        Band::CriticallyFull => "still critically full",
        Band::NearlyFull => "still nearly full",
        _ if last.end == "exhausted" => "filling, with nothing left to clear",
        _ => "still filling",
    };
    said(&format!("{disk} is {still}"), &body, urgency).asking(asked(last, band))
}

/// What `last`, a pass left short on a disk told in `band`, asks of
/// its person, as `passed` words it: to delete something, to read the
/// journal, or nothing yet. A notice is about that beside its summary,
/// so one put away comes back as the guard starts asking, and not for
/// a pass's figures.
fn asked(last: &LastPass, band: Band) -> &'static str {
    let end = last.end.as_str();
    // The two whose words turn to asking once the disk is critically
    // full.
    let turns = end == crate::pass::RELISTING || (end == "stopped" && last.gave_way.is_some());
    if end == "exhausted" || (turns && band == Band::CriticallyFull) {
        "delete"
    } else if turns || matches!(end, "stalled" | "waiting" | "unfinished") {
        "nothing"
    } else {
        "journal"
    }
}

/// The account `status` gives of the disk `last` ran on, if it gives
/// one.
fn here<'a>(last: &LastPass, status: &'a Status) -> Option<&'a FilesystemStatus> {
    status
        .filesystems
        .iter()
        .find(|filesystem| filesystem.path == last.path)
}

/// The band the disk of `last` is told in by `status`: the worse of
/// the status's band and the worst a measure of the pass's own found,
/// until a step measures the disk after the pass, and the status's
/// alone from then. The status's is by the last measure the pass
/// made, or the step's from before it where the pass made none, and a
/// disk can fill and ease under a pass that runs for hours; once a
/// step has measured since, the pass's are the older, and a disk that
/// eased under a hold was told for hours as the pass had found it.
/// The band the pass says it saw holds its aim too, and a forecast
/// aims a reach at nearly full on a disk that measures filling. Only
/// where neither measured is it that band: a disk the step couldn't
/// measure, whose pass ended before its first measure. A disk a step
/// has looked at since and holds none of, since it is watched no
/// longer, is told as healthy: the pass's measure is the older, and
/// an aim is no measure. One a later step couldn't measure is held
/// as last measured, and told by that.
fn told_in(last: &LastPass, status: &Status) -> Band {
    let here = here(last, status).map(|here| here.band);
    // A pass that is the last no longer is told by the status alone:
    // the step after it measures every disk before any pass begins,
    // and until then the status holds the disk as that pass's last
    // measure left it, or as its step measured it.
    if status.remeasured || status.last.as_ref() != Some(last) {
        return here.unwrap_or(Band::Healthy);
    }
    here.max(last.measured).unwrap_or(last.band)
}

/// What is told of `last`, a pass that gave way, after what it
/// `cleared`, on a disk that measures `measured` now. It stopped as it
/// is meant to, and is due again. Short of nearly full that is once
/// what it gave way to is over, since a hold keeps its next pass off
/// for as long as it stands. From nearly full no hold keeps a reach
/// off, so the guard is said to take the disk up at its next pass,
/// which is true of every way, and a critically full disk isn't said
/// to need nothing meanwhile. By the disk as measured, as a step
/// judges a hold, and not the band the pass was aimed in: a forecast
/// aims a reach at nearly full on a disk still filling, which a hold
/// keeps the next one off. What it gave way to is worded to end a
/// line, so it ends a sentence here, and a writer whose thaw it was is
/// named as a notice names any, where a journal's line escapes it: a
/// name's own apostrophe read «it\'s», and a mark that closes a
/// quotation to the eye went by.
fn gave_way(cleared: &str, to: Option<&Way>, measured: Band) -> String {
    let to = to.map(|to| to.to_with(named_by_itself)).unwrap_or_default();
    let to = with_no_address(&to);
    let back = if measured < Band::NearlyFull {
        format!("The guard comes back to this disk after what its pass gave way to: {to}.")
    } else {
        format!("Its pass gave way to {to}. The guard takes this disk up again at its next pass.")
    };
    let asks = if measured == Band::CriticallyFull {
        "Delete something you don't need meanwhile; disk-guard plan lists what's left."
    } else {
        "Nothing is needed from you yet."
    };
    format!("{cleared}. {back} {asks}")
}

/// A disk as people know it, at the start of a sentence. A notice is the
/// account's, but a disk is named by where it's mounted, never under home.
fn disk(path: &std::path::Path) -> String {
    named(path, None)
}

/// What `last` took in a notice's words where it measured nothing freed
/// and took something all the same: a pass stopped or failed before its
/// measure isn't said to have cleared nothing.
fn unmeasured(last: &LastPass) -> Option<String> {
    (last.freed == 0 && last.unmeasured > 0)
        .then(|| format!("Took {} as listed, unmeasured", shown(last.unmeasured)))
}
