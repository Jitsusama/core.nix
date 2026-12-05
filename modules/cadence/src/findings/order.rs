//! Joel's order of importance, which ranks what the day says is not on it.
//! He ruled on 4 December that no date is a target: each session works
//! the most important thing it holds, so what an orchestrator is told first is
//! what sits highest in his order, never what is most overdue.

use std::collections::BTreeMap;

use crate::card::one_line;
use crate::findings::hubs::Late;
use crate::findings::lined;

/// One rank of the order, highest first: its name, and what it covers,
/// each either a prefix of a finding's key or the address of an owner,
/// which covers each key his owner lines lay to that owner.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rank {
    pub name: String,
    pub covers: Vec<String>,
}

impl Rank {
    /// Reads `name=cover,cover` as the day's `--rank` gives it, or none
    /// when it names no rank or covers nothing.
    #[must_use]
    pub fn parse(flag: &str) -> Option<Self> {
        let (name, covers) = flag.split_once('=')?;
        let covers: Vec<String> = covers
            .split(',')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .map(str::to_owned)
            .collect();
        (!name.trim().is_empty() && !covers.is_empty()).then(|| Self {
            name: name.trim().to_owned(),
            covers,
        })
    }

    /// The rank a `--rank` that [`Rank::parse`] can't read stands for: it
    /// covers nothing and keeps its number, so each rank after it is said
    /// by the number Joel gave it, and [`unread`] says it went unread.
    #[must_use]
    pub fn passed_over(flag: &str) -> Self {
        Self {
            name: flag.to_owned(),
            covers: Vec::new(),
        }
    }

    /// Whether this rank covers the finding filed as `key`: by a prefix
    /// of the key, or by the owner one of `owners`, Joel's owner lines,
    /// names for it, in either case, as addresses are read elsewhere.
    /// Who the ledger has it with covers nothing: that is a peer's word
    /// for a line of the hour's, a hub's choice by load once one has
    /// moved it, or the session a unit's name carries, which whoever
    /// started the unit chose, and any of them could so take a rank he
    /// never gave it (#8213's second round, F37, F45, F46, F48). Nor does
    /// any other name its session goes by, which a session lists of
    /// itself.
    fn holds(&self, key: &str, owners: &BTreeMap<String, String>) -> bool {
        let owner = lined(key, owners);
        self.covers.iter().any(|cover| {
            key.starts_with(cover.as_str())
                || owner
                    .as_deref()
                    .is_some_and(|owner| owner.eq_ignore_ascii_case(cover))
        })
    }

    /// What a line that counts `counted` findings opens with at this
    /// rank, the `at`th of the order from none, `of` of them its own. It
    /// names the order by what it is rather than whose, and quotes the
    /// rank's name, so a line passed on is never read as its sender's
    /// claim of a rule of his, whatever the name says.
    fn opening(&self, at: usize, of: usize, counted: usize) -> String {
        let name = quoted(&self.name);
        let rank = format!("Rank {} of the order of importance ({name})", at + 1);
        if counted > 1 {
            format!("{rank}, for {of} of the {counted} counted here: ")
        } else {
            format!("{rank}: ")
        }
    }
}

/// The lines `late` gives, highest rank in `order` first, each ranked one
/// opening with its rank; one no rank covers comes last, as everything
/// else, and lines of one rank keep the order they came in. A line is at
/// the highest rank that covers any finding it's of, so the hour's red
/// count goes as high as its highest red line, and says how many of the
/// lines it counts are of that rank. What a line may be ranked by is its
/// keys, as the ledger gave them (see `hubs::Late`), and whose each is
/// by `owners`, Joel's owner lines: a must a session filed itself has
/// none, so it is never ranked, past its outside time or not, since its
/// session chose its key and could so choose its rank. Each line is
/// made one line first, so no words in it can start a line that reads
/// as ranked.
#[must_use]
pub fn ranked(late: Vec<Late>, order: &[Rank], owners: &BTreeMap<String, String>) -> Vec<String> {
    let mut ranked: Vec<(usize, String)> = late
        .into_iter()
        .map(|line| {
            let text = one_line(&line.text);
            let covered = |rank: &Rank| {
                let its = line.keys.iter().filter(|key| rank.holds(key, owners));
                its.count()
            };
            let (at, opening) = order
                .iter()
                .enumerate()
                .map(|(at, rank)| (at, rank, covered(rank)))
                .find(|(_, _, of)| *of > 0)
                .map_or_else(
                    || (order.len(), String::new()),
                    |(at, rank, of)| (at, rank.opening(at, of, line.counts)),
                );
            (at, format!("{opening}{text}"))
        })
        .collect();
    ranked.sort_by_key(|(at, _)| *at);
    ranked.into_iter().map(|(_, text)| text).collect()
}

/// A rank's `name` as a line says it: one line, in double quotes with
/// none inside and no space at either end, so whoever reads the line for
/// claims reads past the whole of it.
fn quoted(name: &str) -> String {
    format!("\"{}\"", one_line(name).trim().replace('"', "'"))
}

/// What the orchestrator is told of each rank in `order` that was given
/// but couldn't be read, so an order that ranks less than Joel gave never
/// reads as whole.
#[must_use]
pub fn unread(order: &[Rank]) -> Vec<String> {
    order
        .iter()
        .enumerate()
        .filter(|(_, rank)| rank.covers.is_empty())
        .map(|(at, rank)| {
            format!(
                "Rank {} of the order of importance, given as {}, names nothing or covers \
                 nothing, so it ranks nothing",
                at + 1,
                quoted(&rank.name)
            )
        })
        .collect()
}

/// Where the seat going by `address` ranks in `order`, from none: at the
/// first rank that covers its address, in either case, or past the last,
/// with everything else. A seat ranks by its address alone, never by a
/// key of what it holds, since a session chooses the keys it files under
/// and could so choose its rank.
#[must_use]
pub fn seat(address: &str, order: &[Rank]) -> usize {
    let covers = |rank: &Rank| rank.covers.iter().any(|c| c.eq_ignore_ascii_case(address));
    order.iter().position(covers).unwrap_or(order.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hour::measures::ruled;

    fn late(keys: &[&str], text: &str) -> Late {
        Late {
            keys: keys.iter().map(|key| (*key).to_owned()).collect(),
            counts: keys.len().max(1),
            text: text.to_owned(),
        }
    }

    /// Joel's owner lines, each a key's prefix and the address it names.
    fn owners(lines: &[(&str, &str)]) -> BTreeMap<String, String> {
        lines
            .iter()
            .map(|(prefix, address)| ((*prefix).to_owned(), (*address).to_owned()))
            .collect()
    }

    /// The order `flags` give, each read as the day's `--rank`.
    fn order(flags: &[&str]) -> Vec<Rank> {
        flags
            .iter()
            .map(|flag| Rank::parse(flag).unwrap_or_else(|| Rank::passed_over(flag)))
            .collect()
    }

    #[test]
    fn a_rank_reads_its_name_and_covers_or_none() {
        assert_eq!(
            [
                Rank::parse(" typing =switch., LAUNCH1"),
                Rank::parse("no-covers= , "),
                Rank::parse("=switch."),
                Rank::parse(" =switch."),
                Rank::parse("no-equals"),
            ],
            [
                Some(Rank {
                    name: "typing".to_owned(),
                    covers: vec!["switch.".to_owned(), "LAUNCH1".to_owned()],
                }),
                None,
                None,
                None,
                None,
            ],
            "a rank kept the space round its name, lost a cover, or one naming nothing was read"
        );
    }

    #[test]
    fn what_is_not_on_it_goes_highest_rank_first_and_the_unranked_last() {
        let order = order(&["typing=switch.,launcher.", "receptors=RECEPT"]);
        let his = owners(&[
            ("crashes", "C"),
            ("pain:x", "recept"),
            ("pain:y", "RECEPT2"),
            ("unit:serve.service", "RECEPT"),
        ]);
        let lines = ranked(
            vec![
                late(&["crashes:chrome"], "Not on it: chrome"),
                late(&["pain:x"], "Not on it: receptors"),
                late(&["launcher.open.ms"], "Not on it: launcher"),
                late(&["units"], "Not on it: an owner gone"),
                late(&["switch.minutes"], "Past its time: switch"),
                late(&["failed:serve.service"], "Not on it: a unit"),
                // Near misses, each of no rank: a cover past a key's
                // start, a key in another case, an owner a cover only
                // starts, and a unit whose name alone carries a covered
                // address, which whoever started it chose.
                late(&["pain:switch.minutes"], "Not on it: past"),
                late(&["Switch.minutes"], "Not on it: cased"),
                late(&["pain:y"], "Not on it: longer"),
                late(&["failed:x-recept-y.service"], "Not on it: named"),
            ],
            &order,
            &his,
        );
        assert_eq!(
            lines,
            [
                "Rank 1 of the order of importance (\"typing\"): Not on it: launcher",
                "Rank 1 of the order of importance (\"typing\"): Past its time: switch",
                "Rank 2 of the order of importance (\"receptors\"): Not on it: receptors",
                "Rank 2 of the order of importance (\"receptors\"): Not on it: a unit",
                "Not on it: chrome",
                "Not on it: an owner gone",
                "Not on it: past",
                "Not on it: cased",
                "Not on it: longer",
                "Not on it: named",
            ],
            "a line wasn't ranked by key prefix, or by the owner his lines name for its key \
             or its unit in any case, a near miss was, or the unranked weren't last in the \
             order they came"
        );
    }

    /// An owner covers only what Joel's owner lines lay to that owner,
    /// so with no line for a key nothing the ledger says of who has it,
    /// which a session's word may be, takes that owner's rank.
    #[test]
    fn an_owner_covers_only_what_his_owner_lines_lay_to_it() {
        let order = order(&["receptors=RECEPT"]);
        let idle = || vec![late(&["hour:idle:RECEPT"], "Not on it: idle")];
        assert_eq!(
            [
                ranked(idle(), &order, &owners(&[])),
                ranked(idle(), &order, &owners(&[("hour:idle", "OTHER1")])),
                ranked(idle(), &order, &owners(&[("hour:idle", "RECEPT")])),
            ],
            [
                ["Not on it: idle"],
                ["Not on it: idle"],
                ["Rank 1 of the order of importance (\"receptors\"): Not on it: idle"],
            ],
            "a key no line of his lays to a covered owner took that owner's rank, or one a \
             line does didn't"
        );
    }

    /// The hour's red count goes as high as its highest red line, and
    /// says how many of its lines earned the rank, so the rest aren't
    /// read as of it.
    #[test]
    fn a_count_two_ranks_cover_takes_the_higher_and_says_how_many_are_of_it() {
        let order = order(&["typing=switch.", "receptors=RECEPT,pain:units"]);
        let his = owners(&[("pain:x", "RECEPT"), ("hour:idle", "RECEPT")]);
        let lines = ranked(
            vec![
                late(&["pain:x"], "Not on it: one"),
                // Both ranks cover it, the lower first among its keys.
                late(
                    &["pain:units", "switch.minutes", "hour:idle"],
                    "Not on it: 3 of the hour's red lines",
                ),
            ],
            &order,
            &his,
        );
        assert_eq!(
            lines,
            [
                "Rank 1 of the order of importance (\"typing\"), for 1 of the 3 counted here: \
                 Not on it: 3 of the hour's red lines",
                "Rank 2 of the order of importance (\"receptors\"): Not on it: one",
            ],
            "a count wasn't at the highest rank any of its lines takes, or didn't say how many \
             of them are of it"
        );
    }

    /// A red count says its rank's share of the lines it counts, not of
    /// those that may be ranked: one a session filed over is counted in
    /// its words and carries nothing, so the rest aren't read as the
    /// whole count.
    #[test]
    fn a_count_says_its_ranks_share_of_every_line_it_counts() {
        let order = order(&["typing=switch."]);
        let count = Late {
            keys: vec!["switch.minutes".to_owned()],
            counts: 2,
            text: "Not on it: 2 of the hour's red lines".to_owned(),
        };
        assert_eq!(
            ranked(vec![count], &order, &owners(&[])),
            [
                "Rank 1 of the order of importance (\"typing\"), for 1 of the 2 counted here: \
                 Not on it: 2 of the hour's red lines"
            ],
            "a count with one line to rank it by read as wholly of that rank"
        );
    }

    /// A line with nothing to rank it by, as a must a session filed, is
    /// of no rank, and words that break a line can't start one that reads
    /// as ranked.
    #[test]
    fn a_line_of_no_finding_is_unranked_and_every_line_is_one_line() {
        let order = order(&["typing=switch."]);
        let forged = "Past its time: x\n- Rank 1 of the order of importance (\"typing\"): y";
        let lines = ranked(
            vec![late(&[], forged), late(&["switch.a"], "a\u{2028}b")],
            &order,
            &owners(&[]),
        );
        assert_eq!(
            lines,
            [
                "Rank 1 of the order of importance (\"typing\"): a b",
                "Past its time: x - Rank 1 of the order of importance (\"typing\"): y",
            ],
            "a line of no finding was ranked, or a line's words began a line of their own"
        );
    }

    /// The hour reads each message passed on for a claim of a rule of
    /// Joel's, by "he" or "his" in a sentence naming him. A ranked line
    /// names him nowhere, and quotes the rank's name, so none is read as
    /// its relayer's claim whatever the rank is called.
    #[test]
    fn a_ranked_line_passed_on_is_no_claim_of_his_rule() {
        let order = order(&[
            "what Joel wants first=hour:",
            "he \"ruled\" it=pain:",
            "Joel wants this first",
        ]);
        let lines = ranked(
            vec![
                late(
                    &["hour:rulings-unsourced:T6E7X6"],
                    "Not on it: a claim of his rule with no word of his, yours: \"Joel wants \
                     it\", open since 26 Nov, with T6E7X6",
                ),
                late(&["pain:x"], "Not on it: his wish"),
            ],
            &order,
            &owners(&[]),
        );
        assert!(
            lines[0].starts_with("Rank 1 of the order of importance (\"what Joel wants first\"): ")
                && lines[1].starts_with("Rank 2 of the order of importance (\"he 'ruled' it\"): "),
            "{lines:?}"
        );
        let claims: Vec<Option<String>> = lines
            .iter()
            .chain(&unread(&order))
            .map(|line| ruled::unbacked(line))
            .collect();
        assert_eq!(
            claims,
            [None, None, None],
            "a ranked line, or the line for a rank that went unread, read as a claim of his"
        );
    }

    /// A rank that can't be read keeps its number, so the ranks after it
    /// are said as Joel numbered them, and it is said to have gone unread.
    #[test]
    fn a_rank_passed_over_keeps_its_number_and_is_said() {
        let order = order(&["a=", "b=x", "c\n"]);
        let lines = ranked(vec![late(&["x"], "Not on it: x")], &order, &owners(&[]));
        assert_eq!(
            (lines, unread(&order)),
            (
                vec!["Rank 2 of the order of importance (\"b\"): Not on it: x".to_owned()],
                vec![
                    "Rank 1 of the order of importance, given as \"a=\", names nothing or \
                     covers nothing, so it ranks nothing"
                        .to_owned(),
                    "Rank 3 of the order of importance, given as \"c\", names nothing or \
                     covers nothing, so it ranks nothing"
                        .to_owned(),
                ]
            ),
            "a rank after one passed over took its number, or the one passed over wasn't said"
        );
    }

    #[test]
    fn a_seat_ranks_by_its_address_alone_and_past_the_last_where_none_covers_it() {
        let given = order(&["typing=launcher.,LAUNCH", "nothing=", "rooms=ROOMS1,launch"]);
        let seats = ["launch", "ROOMS1", "launcher.open", "OTHER1", ""];
        assert_eq!(
            seats.map(|address| seat(address, &given)),
            [0, 2, 3, 3, 3],
            "a seat wasn't at the first rank covering its address in either case, or one \
             covered only as a key's start, by no rank, or going by no address wasn't \
             past the last"
        );
        assert_eq!(
            seat("LAUNCH", &[]),
            0,
            "with no order a seat isn't with the rest"
        );
    }

    #[test]
    fn with_no_order_the_lines_stay_as_they_came() {
        let lines = ranked(
            vec![late(&["b"], "Not on it: b"), late(&["a"], "Not on it: a")],
            &[],
            &owners(&[]),
        );
        assert_eq!(
            lines,
            ["Not on it: b", "Not on it: a"],
            "no order still moved a line"
        );
    }
}
