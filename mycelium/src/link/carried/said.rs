//! What a link said it carries as it connected, and which of its
//! node's asks one that said so can read.

use super::Carried;
use crate::link::starts::heard::Said;
pub use crate::wire::Newer;
use crate::wire::Request;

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
        let Request::Carry(said) = request else {
            return None;
        };
        Some((&said.machine, Self(said.carries().to_vec())))
    }

    /// The words the link said that are no kind of ask, as a node
    /// keeps them with the link: whether its end was started with
    /// the word that its machine keeps copies of the quests shared
    /// with it, and whether that machine said in its hello that it
    /// lands a session parked.
    pub(super) fn heard(&self) -> Said {
        let says = |kind| self.0.contains(&kind);
        Said::of(says(Newer::Copies), says(Newer::LandsParked))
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
        // A link from before the word reads the line passing over
        // which cell asks, and would send the carry on as a
        // program's.
        if let Carried::Carry {
            asked: Some(by), ..
        } = &carried.0
            && by.starter.is_some()
            && !self.0.contains(&Newer::CarriesStarts)
        {
            return Err(crate::link::asks::older::link_from_before_a_starters_carry(
                machine,
            ));
        }
        if matches!(carried.0, Carried::LayAhead(_)) && !self.0.contains(&Newer::LaysAhead) {
            return Err(crate::link::asks::lay_ahead::link_from_before(machine));
        }
        // A link from before the ask is handed none, so the machine
        // it reaches is asked nothing and takes nothing.
        if matches!(carried.0, Carried::SettleLanded(_)) && !self.0.contains(&Newer::SettlesLanded)
        {
            return Err(crate::link::settle::landed::link_from_before(machine));
        }
        if matches!(carried.0, Carried::Moves { .. }) && !self.0.contains(&Newer::Moves) {
            return Err(crate::moves::asked::link_from_before(machine));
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
            Carried::JoinBack(_) => (
                Newer::JoinsBack,
                crate::wire::join_back::AN_OLDER_LINK_CARRIES_NO,
            ),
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
            | Carried::LayAhead(_)
            | Carried::SettleLanded(_)
            | Carried::Moves { .. }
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
    use super::{Carries, Newer, Said};
    use crate::wire::Request;

    /// The word a link says each kind under, in the order it writes
    /// them after its machine.
    const WORDS: &[(&str, Newer)] = &[
        ("beside", Newer::Beside),
        ("braked", Newer::Braked),
        ("carries_starts", Newer::CarriesStarts),
        ("chemosense", Newer::Chemosense),
        ("copies", Newer::Copies),
        ("entries", Newer::Entries),
        ("entries_as", Newer::EntriesAs),
        ("feeds", Newer::Feeds),
        ("held", Newer::Held),
        ("hyphae", Newer::Hypha),
        ("joins_back", Newer::JoinsBack),
        ("lands_parked", Newer::LandsParked),
        ("lays_ahead", Newer::LaysAhead),
        ("machine_moved", Newer::MachineMoved),
        ("moves", Newer::Moves),
        ("regrows", Newer::Regrows),
        ("reopens", Newer::Reopening),
        ("runs", Newer::Run),
        ("senses", Newer::Senses),
        ("sessions", Newer::Sessions),
        ("settles", Newer::Settles),
        ("settles_landed", Newer::SettlesLanded),
        ("stands", Newer::Stands),
        ("starts_named", Newer::StartsNamed),
        ("starts_of", Newer::StartsOf),
        ("stays", Newer::Stays),
        ("stood", Newer::Stood),
        ("stops", Newer::Stops),
        ("takes", Newer::Take),
        ("unbegun", Newer::Unbegun),
        ("uses", Newer::Uses),
        ("weighs", Newer::Weighs),
    ];

    /// The line of a link that reaches osprey and carries nothing, as
    /// this build writes it: each word said, and said `false`.
    const NONE: &str = concat!(
        r#"{"Carry":{"machine":"osprey""#,
        r#","beside":false"#,
        r#","braked":false"#,
        r#","carries_starts":false"#,
        r#","chemosense":false"#,
        r#","copies":false"#,
        r#","entries":false"#,
        r#","entries_as":false"#,
        r#","feeds":false"#,
        r#","held":false"#,
        r#","hyphae":false"#,
        r#","joins_back":false"#,
        r#","lands_parked":false"#,
        r#","lays_ahead":false"#,
        r#","machine_moved":false"#,
        r#","moves":false"#,
        r#","regrows":false"#,
        r#","reopens":false"#,
        r#","runs":false"#,
        r#","senses":false"#,
        r#","sessions":false"#,
        r#","settles":false"#,
        r#","settles_landed":false"#,
        r#","stands":false"#,
        r#","starts_named":false"#,
        r#","starts_of":false"#,
        r#","stays":false"#,
        r#","stood":false"#,
        r#","stops":false"#,
        r#","takes":false"#,
        r#","unbegun":false"#,
        r#","uses":false"#,
        r#","weighs":false"#,
        "}}",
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
        let written = |copies, parked| {
            let said = Said::of(copies, parked);
            serde_json::to_string(&carries("osprey", said)).expect("the ask is written as JSON")
        };
        let heard = |one: &str| (one == "copies", one == "lands_parked");

        assert_eq!(
            written(false, false),
            line(|word| heard(word) == (false, false)),
            "a link started without the word that its machine keeps copies, whose machine \
             never said it lands a session parked"
        );
        assert_eq!(
            written(true, false),
            line(|word| word != "lands_parked"),
            "one started with that word says it alone of the two"
        );
        assert_eq!(
            written(false, true),
            line(|word| word != "copies"),
            "one whose machine said it lands a session parked says that alone"
        );
        assert_eq!(
            written(true, true),
            line(|_| true),
            "and one that holds both says each"
        );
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
        for &(word, kind) in WORDS {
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

    // A node reads the line by its words and by no order, so the
    // order a link writes them in is the one that keeps two changes
    // apart: alphabetical. A word added out of its place fails here.
    #[test]
    fn a_link_of_this_build_writes_its_words_in_alphabetical_order() {
        let written =
            serde_json::to_string(&carries("osprey", true)).expect("the ask is written as JSON");
        let words: Vec<&str> = (written.split('"').skip(1).step_by(2))
            .filter(|word| !["Carry", "machine", "osprey"].contains(word))
            .collect();
        let mut ordered = words.clone();
        ordered.sort_unstable();
        assert_eq!(
            words, ordered,
            "wanted each word after the machine written at its alphabetical place"
        );
    }
}
