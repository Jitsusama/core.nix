//! What a link said it carries as it connected, and which of its
//! node's asks one that said so can read.

use super::Carried;
use crate::wire::Request;

/// A kind of ask added after the first links ran, which a link says it
/// carries as it connects, since one older than it can't read one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Newer {
    /// A reopening.
    Reopening,
    /// A quest's ask.
    Hypha,
    /// An ask of what a machine senses.
    Senses,
    /// A run.
    Run,
    /// A take of a build.
    Take,
    /// An ask of how a machine's take went.
    Stood,
    /// A mark to lay or lift that keeps a machine on its build.
    Stays,
    /// That an ask of how a machine's take went is sent on only to
    /// an end something held to its name before it said one.
    Held,
    /// A take of mycelium that names the link's machine among the
    /// machines it goes onward to, which the link's end holds to a machine
    /// beside this one ([`crate::link::beside`]).
    Beside,
    /// That such a take is asked only of an end that says it holds
    /// one under its machine's mark.
    Braked,
    /// No kind of ask: that the link's end was started with the
    /// word that its machine keeps copies of the quests shared with
    /// it, which it says as it says the rest
    /// ([`Carries::keeps_copies`]).
    Copies,
    /// An ask whether an arrival began no session.
    Unbegun,
    /// An arrival to weigh before its carry tells a session
    /// anything.
    Weighs,
    /// An ask how sessions stand on the machine it reaches.
    Stands,
    /// An ask what sessions use on the machine it reaches.
    Uses,
    /// An ask that a stop's record be kept or dropped.
    Stops,
    /// An ask that a machine's starts be stopped, resumed or listed.
    StartsOf,
    /// Such an ask that names the machine whose starts they are.
    StartsNamed,
    /// An ask for a session's entries.
    Entries,
    /// A run's input, a piece a line.
    Feeds,
    /// Which session asks a session's entries, a word of that ask.
    EntriesAs,
    /// A chemosense asked of the machine the link reaches.
    Chemosense,
    /// An ask to regrow a session of the machine the link reaches.
    Regrows,
    /// No kind of ask: that the link reads the line its node writes
    /// it as what its machine says of itself moves
    /// ([`super::moved`]).
    MachineMoved,
    /// An ask of the own sessions of the machine the link reaches.
    Sessions,
    /// An ask that the machine the link reaches let go the trees a
    /// carry left there.
    Settles,
}

/// What a link from before [`Newer::EntriesAs`] is said not to
/// carry, what renews it, and the way its asker has meanwhile.
const ENTRIES_AS_A_SESSION: &str = "entries asked as a session; it carries them once this \
     machine's way in starts a newer build and that machine dials again; until then ask the \
     hypha of the session they are of";

/// What a link said it carries as it connected. A link runs apart from
/// its node and may be older than it, so one that doesn't say it
/// carries a kind of ask couldn't read the line that hands it one, and
/// would end its connection on it, with every ask and lend it carries.
#[derive(Debug, Clone)]
pub struct Carries(pub(super) Vec<Newer>);

impl Carries {
    /// What a link carries that said of each kind in `said` whether it
    /// carries it.
    #[must_use]
    pub fn of(said: impl IntoIterator<Item = (Newer, bool)>) -> Self {
        let carried = said
            .into_iter()
            .filter_map(|(kind, carries)| carries.then_some(kind));
        Self(carried.collect())
    }

    /// The machine a link's end names as it asks to carry its node's
    /// asks of it (`Carry`), and what it said it carries; none of
    /// any other request.
    #[must_use]
    pub fn asked(request: &Request) -> Option<(&str, Self)> {
        let Request::Carry {
            machine,
            reopens,
            hyphae,
            senses,
            runs,
            takes,
            stood,
            stays,
            held,
            beside,
            braked,
            copies,
            unbegun,
            weighs,
            stands,
            uses,
            stops,
            starts_of,
            starts_named,
            entries,
            feeds,
            entries_as,
            chemosense,
            regrows,
            machine_moved,
            sessions,
            settles,
        } = request
        else {
            return None;
        };
        let said = Self::of([
            (Newer::Reopening, *reopens),
            (Newer::Hypha, *hyphae),
            (Newer::Senses, *senses),
            (Newer::Run, *runs),
            (Newer::Take, *takes),
            (Newer::Stood, *stood),
            (Newer::Stays, *stays),
            (Newer::Held, *held),
            (Newer::Beside, *beside),
            (Newer::Braked, *braked),
            (Newer::Copies, *copies),
            (Newer::Unbegun, *unbegun),
            (Newer::Weighs, *weighs),
            (Newer::Stands, *stands),
            (Newer::Uses, *uses),
            (Newer::Stops, *stops),
            (Newer::StartsOf, *starts_of),
            (Newer::StartsNamed, *starts_named),
            (Newer::Entries, *entries),
            (Newer::Feeds, *feeds),
            (Newer::EntriesAs, *entries_as),
            (Newer::Chemosense, *chemosense),
            (Newer::Regrows, *regrows),
            (Newer::MachineMoved, *machine_moved),
            (Newer::Sessions, *sessions),
            (Newer::Settles, *settles),
        ]);
        Some((machine, said))
    }

    /// Whether the link said its end was started with the word that
    /// its machine keeps copies of the quests shared with it.
    pub(super) fn keeps_copies(&self) -> bool {
        self.0.contains(&Newer::Copies)
    }

    /// Whether the link said it reads the line that says its
    /// machine moved.
    pub(super) fn reads_moves(&self) -> bool {
        self.0.contains(&Newer::MachineMoved)
    }

    /// `carried` where the link can read it, or what its asker is told
    /// in place of handing the link reaching `machine` a line it can't.
    pub(super) fn reads<T>(
        &self,
        carried: (Carried, T),
        machine: &str,
    ) -> Result<(Carried, T), String> {
        // A link from before the word reads the line passing over
        // which session asks, and the ask would be answered as the
        // person's own.
        if let Carried::Entries(wanted) = &carried.0
            && wanted.asker.is_some()
            && !self.0.contains(&Newer::EntriesAs)
        {
            return Err(format!(
                "{machine}'s link is too old to carry {ENTRIES_AS_A_SESSION}"
            ));
        }
        if matches!(carried.0, Carried::Regrow { .. }) && !self.0.contains(&Newer::Regrows) {
            return Err(format!(
                "this machine's link with {machine} is from before a link could carry a \
                 regrow: ask it there"
            ));
        }
        // Told in words of this ask's own, which say what its asker
        // does.
        if matches!(carried.0, Carried::Settle { .. }) && !self.0.contains(&Newer::Settles) {
            return Err(crate::link::settle::link_from_before(machine));
        }
        let (kind, unread) = match &carried.0 {
            // A node that declares itself a worker lets by a take
            // that names a machine beside it, and says so, for the
            // end of its link to hold to a machine beside it: an end from
            // before that hold would send it on whatever the machine is.
            Carried::Take { take, .. } if take.named => {
                (Newer::Beside, "a build asked of it by name")
            }
            Carried::Reopen(_) => (Newer::Reopening, "a reopening"),
            Carried::Hypha(_) => (Newer::Hypha, "a quest's ask"),
            Carried::Senses { .. } => (Newer::Senses, "what a room senses"),
            Carried::Chemosense(_) => (Newer::Chemosense, "a chemosense"),
            Carried::Run(_) => (Newer::Run, "a run"),
            Carried::Entries(_) => (Newer::Entries, "a session's entries"),
            Carried::Take { .. } => (Newer::Take, "a take"),
            Carried::Stood => (Newer::Stood, "how a take went"),
            Carried::Stays { .. } => (Newer::Stays, "a brake's word"),
            Carried::Unbegun { .. } => (Newer::Unbegun, "an ask whether an arrival began"),
            Carried::Regrow { .. } => (Newer::Regrows, "a regrow"),
            Carried::Weigh { .. } => (Newer::Weighs, "an arrival to weigh"),
            Carried::Stands { .. } => {
                (Newer::Stands, crate::link::stands::AN_OLDER_LINK_CARRIES_NO)
            }
            Carried::Uses { .. } => (Newer::Uses, crate::wire::uses::AN_OLDER_LINK_CARRIES_NO),
            Carried::Sessions => (
                Newer::Sessions,
                crate::link::stands::sessions_here::AN_OLDER_LINK_CARRIES_NO,
            ),
            Carried::Stops(_) => (Newer::Stops, crate::stop_kept::AN_OLDER_LINK_CARRIES_NO),
            // A link from before a machine was named reads no such
            // line, so it is handed the ask that names none alone.
            Carried::StartsOf(of) if of.machine.is_some() => (
                Newer::StartsNamed,
                crate::starts_of::AN_OLDER_LINK_CARRIES_NO,
            ),
            Carried::StartsOf(_) => (Newer::StartsOf, crate::starts_of::AN_OLDER_LINK_CARRIES_NO),
            // Each named, so a kind added later says here whether a
            // link older than it is handed one.
            Carried::Start(_)
            | Carried::Settle { .. }
            | Carried::Steer { .. }
            | Carried::Update
            | Carried::Carry { .. }
            | Carried::End { .. }
            | Carried::Lend(_) => return Ok(carried),
        };
        if !self.0.contains(&kind) {
            return Err(format!(
                "{machine}'s link here is too old to carry {unread}"
            ));
        }
        // A link reads this ask from the day it carried one, and sent
        // it on to any end until it held it to one something held to
        // its name. It runs apart from its node, so one from before
        // that hold stays up as its node takes a newer build, and is
        // asked nothing (council 000164, F23).
        if matches!(carried.0, Carried::Stood) && !self.0.contains(&Newer::Held) {
            return Err(format!(
                "{machine}'s link here is too old to be asked how a take went"
            ));
        }
        // And a link held a take by name to a room beside before its
        // end asked one only of an end that says it holds it, so one
        // from before that is handed none (council 000186, F1). The
        // node holds one it says is by name to that where it is
        // passed on too, which it says of no build today; the link's
        // end would ask that one as any build passed on (council
        // 000191, F4).
        let by_name = matches!(&carried.0, Carried::Take { take, .. } if take.named);
        if by_name && !self.0.contains(&Newer::Braked) {
            return Err(crate::link::too_old::handed_none_by_name(machine));
        }
        Ok(carried)
    }
}

#[cfg(test)]
mod tests {
    //! The line a link says what it carries in, as this build writes
    //! it and as a node reads it. Each kind is said under a word of
    //! its own, in one order; a word left out or said `false` is a
    //! kind not carried; a word no build knows is read past; and a
    //! line that names no machine, says a word twice or says one as
    //! no yes or no is refused whole.

    use super::super::says::carries;
    use super::{Carries, Newer};
    use crate::wire::Request;

    /// The word a link says each kind under, in the order it writes
    /// them after its machine.
    const WORDS: [(&str, Newer); 26] = [
        ("reopens", Newer::Reopening),
        ("hyphae", Newer::Hypha),
        ("senses", Newer::Senses),
        ("runs", Newer::Run),
        ("takes", Newer::Take),
        ("stood", Newer::Stood),
        ("stays", Newer::Stays),
        ("held", Newer::Held),
        ("beside", Newer::Beside),
        ("braked", Newer::Braked),
        ("copies", Newer::Copies),
        ("unbegun", Newer::Unbegun),
        ("weighs", Newer::Weighs),
        ("stands", Newer::Stands),
        ("uses", Newer::Uses),
        ("stops", Newer::Stops),
        ("starts_of", Newer::StartsOf),
        ("starts_named", Newer::StartsNamed),
        ("entries", Newer::Entries),
        ("feeds", Newer::Feeds),
        ("entries_as", Newer::EntriesAs),
        ("chemosense", Newer::Chemosense),
        ("regrows", Newer::Regrows),
        ("machine_moved", Newer::MachineMoved),
        ("sessions", Newer::Sessions),
        ("settles", Newer::Settles),
    ];

    /// The line of a link that reaches osprey and carries nothing, as
    /// this build writes it: each word said, and said `false`.
    const NONE: &str = concat!(
        r#"{"Carry":{"machine":"osprey","reopens":false,"hyphae":false,"#,
        r#""senses":false,"runs":false,"takes":false,"stood":false,"#,
        r#""stays":false,"held":false,"beside":false,"braked":false,"#,
        r#""copies":false,"unbegun":false,"weighs":false,"stands":false,"#,
        r#""uses":false,"stops":false,"starts_of":false,"#,
        r#""starts_named":false,"entries":false,"feeds":false,"#,
        r#""entries_as":false,"chemosense":false,"regrows":false,"#,
        r#""machine_moved":false,"sessions":false,"settles":false}}"#,
    );

    /// The line of a link that reaches osprey, each word of [`WORDS`] in
    /// its order with what `carried` says of it.
    fn line(carried: impl Fn(&str) -> bool) -> String {
        let mut words = vec![r#""machine":"osprey""#.to_owned()];
        words.extend(
            WORDS
                .iter()
                .map(|(word, _)| format!("\"{word}\":{}", carried(word))),
        );
        format!("{{\"Carry\":{{{}}}}}", words.join(","))
    }

    /// The machine `line` names and the kinds it says its link carries,
    /// as a node reads them.
    fn read(line: &str) -> (String, Vec<Newer>) {
        let asked: Request = serde_json::from_str(line).expect("a link's line reads as an ask");
        let (machine, said) = Carries::asked(&asked).expect("the ask is a link's to carry");
        (machine.to_owned(), said.0)
    }

    /// Why `line` is refused, as the reader of an ask says it.
    fn refused(line: &str) -> String {
        serde_json::from_str::<Request>(line)
            .expect_err("the line is refused")
            .to_string()
    }

    /// The kinds of [`WORDS`], in its order.
    fn kinds() -> Vec<Newer> {
        WORDS.iter().map(|(_, kind)| *kind).collect()
    }

    // An end from before a kind reads the line by its words, so the
    // words and their order are held as they are written.
    #[test]
    fn a_link_of_this_build_writes_each_kind_under_its_word_in_one_order() {
        let written = |copies| {
            serde_json::to_string(&carries("osprey", copies)).expect("the ask is written as JSON")
        };

        assert_eq!(
            written(false),
            line(|word| word != "copies"),
            "a link started without the word that its machine keeps copies"
        );
        assert_eq!(written(true), line(|_| true), "and one started with it");
    }

    #[test]
    fn a_links_line_that_names_its_machine_alone_carries_nothing() {
        let bare = r#"{"Carry":{"machine":"osprey"}}"#;

        assert_eq!(
            read(bare),
            ("osprey".to_owned(), Vec::new()),
            "the line read"
        );
        let asked: Request = serde_json::from_str(bare).expect("the line reads as an ask");
        let written = serde_json::to_string(&asked).expect("the ask is written as JSON");
        assert_eq!(written, NONE, "and written again");
        assert_eq!(
            line(|_| false),
            NONE,
            "which is the line each case here builds on"
        );
    }

    #[test]
    fn each_word_of_a_links_line_said_alone_reads_as_its_own_kind() {
        for (word, kind) in WORDS {
            let alone = format!(r#"{{"Carry":{{"machine":"osprey","{word}":true}}}}"#);

            assert_eq!(
                read(&alone),
                ("osprey".to_owned(), vec![kind]),
                "what `{word}` alone says is carried"
            );
        }
    }

    #[test]
    fn a_word_of_a_links_line_said_false_is_a_kind_it_does_not_carry() {
        assert_eq!(
            read(&line(|word| word == "runs")).1,
            vec![Newer::Run],
            "the one kind said `true` among words said `false`"
        );
    }

    #[test]
    fn the_kinds_a_links_line_says_read_in_one_order_whatever_order_its_words_come_in() {
        let mut backwards: Vec<String> = WORDS
            .iter()
            .rev()
            .map(|(word, _)| format!("\"{word}\":true"))
            .collect();
        backwards.push(r#""machine":"osprey""#.to_owned());
        let backwards = format!("{{\"Carry\":{{{}}}}}", backwards.join(","));

        assert_eq!(
            read(&line(|_| true)).1,
            kinds(),
            "each kind, as its words are written"
        );
        assert_eq!(
            read(&backwards).1,
            kinds(),
            "and as they come last word first"
        );
    }

    // A link newer than its node says words that node never heard of.
    #[test]
    fn a_word_of_a_links_line_no_build_knows_is_read_past_whatever_it_holds() {
        let later = concat!(
            r#"{"Carry":{"later":{"deep":[1,null,{"runs":true}]},"#,
            r#""machine":"osprey","runs":true,"zed":"a word"}}"#,
        );

        assert_eq!(
            read(later),
            ("osprey".to_owned(), vec![Newer::Run]),
            "the machine and the one kind it knows"
        );
    }

    #[test]
    fn a_links_line_that_names_no_machine_is_refused() {
        let why = refused(r#"{"Carry":{"runs":true}}"#);

        assert!(
            why.starts_with("missing field `machine`"),
            "the refusal names what is missing: {why}"
        );
    }

    #[test]
    fn a_links_line_that_says_a_word_twice_is_refused() {
        let kind = refused(r#"{"Carry":{"machine":"osprey","runs":true,"runs":true}}"#);
        let machine = refused(r#"{"Carry":{"machine":"osprey","machine":"tern"}}"#);

        assert!(
            kind.starts_with("duplicate field `runs`"),
            "a kind's word said twice is named: {kind}"
        );
        assert!(
            machine.starts_with("duplicate field `machine`"),
            "and so is its machine said twice: {machine}"
        );
    }

    #[test]
    fn a_links_line_that_says_a_word_as_no_yes_or_no_is_refused() {
        let kind = refused(r#"{"Carry":{"machine":"osprey","runs":"yes"}}"#);
        let nothing = refused(r#"{"Carry":{"machine":"osprey","runs":null}}"#);
        let machine = refused(r#"{"Carry":{"machine":7}}"#);

        assert!(
            kind.starts_with(r#"invalid type: string "yes", expected a boolean"#),
            "a kind said in text: {kind}"
        );
        assert!(
            nothing.starts_with("invalid type: null, expected a boolean"),
            "a kind said as nothing: {nothing}"
        );
        assert!(
            machine.starts_with("invalid type: integer `7`, expected a string"),
            "a machine that is no name: {machine}"
        );
    }
}
