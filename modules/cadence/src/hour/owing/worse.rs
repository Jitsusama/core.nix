//! An open ask told again once its figure grows. The hour asks an owner
//! of a line once and nothing more while the ask stays open, so an hour
//! worse than any its owner heard of reached nobody: on 6 December nine
//! minutes Joel was slowed in sent no line, as the ask of an earlier hour
//! was still open (K205V7's read). For the measures named here the owner
//! is told again each time an hour reads past the most it was told, in
//! the same ask, which keeps the time it was given.

use super::super::lines::figure;
use super::super::measures::load;
use super::{Entry, Filed, Measure, shown};

/// The measures whose open ask is told again as it grows: Joel slowed,
/// which counts one hour's minutes, so a figure past the most told is an
/// hour worse than any before. A measure that counts an age grows with
/// every hour it stays open, and would tell each one.
const GROWS: [&str; 1] = [load::SLOWED];

/// What an ask newly filed from `m` keeps as the most its owner was told:
/// this hour's figure where its ask is told again as it grows, and none
/// for any other, whose ledger line stays as it was.
pub(super) fn kept(m: &Measure) -> Option<f64> {
    GROWS.contains(&m.key.as_str()).then_some(m.now)
}

/// What the owner of `one`'s open ask is told at `now`, in the hour run on
/// `date`, where `m` reads past the most they were told of it: this hour's
/// figure against that one, with what the measure names, quoted and
/// counted as its first ask says it, and how the ask closes, since it is
/// the same ask. The ask takes the new figure and
/// words and is marked told this hour, so the question's id is kept with
/// it and a reply naming its fix is heard; its time stays as it was given,
/// so an owner not on it still goes late. An ask kept before the hour held
/// a figure is told its first hour past target, which holds one from then.
/// None where the ask isn't open, the measure isn't one told as it grows,
/// or this hour is no worse than one told. An ask its owner typed under the
/// key is theirs, and is told nothing by the hour.
pub(super) fn told(
    ledger: &mut [Entry],
    m: &Measure,
    one: &Filed,
    date: &str,
    now: i64,
) -> Option<(String, String)> {
    let figured = kept(m)?;
    let ask = ledger
        .iter_mut()
        .rev()
        .find(|e| e.open && e.key == one.key && super::is_asked(e))?;
    let owner = ask.owner.clone()?;
    if ask.most_told.is_some_and(|most| figured <= most) {
        return None;
    }
    let before = ask.most_told.map_or_else(
        || "no hour's figure was kept for it before".to_owned(),
        |most| format!("the most you were told of it before was {}", figure(most)),
    );
    let names = super::behind(m).map_or_else(String::new, |named| format!(" This hour: {named}."));
    ask.most_told = Some(figured);
    ask.words.clone_from(&one.says);
    date.clone_into(&mut ask.last);
    ask.last_to = now;
    let text = format!(
        "cadence hour: an ask of yours still open read worse this hour than any hour you were \
         told of: {}, and {before}.{names} It is the same ask, not a new one. {}",
        one.says,
        shown::closes_by(&one.key)
    );
    Some((owner, text))
}

#[cfg(test)]
mod tests {
    use super::super::super::measure;
    use super::super::super::put::mark_asked;
    use super::super::{Class, DAY, file};
    use super::*;

    const NOW: i64 = 1_800_000_000;
    const HOUR: i64 = 3600;

    /// Joel slowed in `minutes` of an hour, each wait named.
    fn slowed(minutes: f64) -> Measure {
        let mut m = measure(load::SLOWED, Class::Apps, minutes, Some(0.0));
        m.behind = ["his apps over 2%: some `min`", "two", "three", "four"]
            .map(str::to_owned)
            .to_vec();
        m
    }

    /// What the hour `hours` after the first tells of `m`, by owner.
    fn hour(ledger: &mut Vec<Entry>, m: Measure, hours: i64) -> Vec<(String, String)> {
        file(ledger, &[m], "2026-12-06", NOW + hours * HOUR)
    }

    #[test]
    fn an_open_ask_of_joel_slowed_is_told_again_once_an_hour_is_worse_than_any_told() {
        let mut ledger = Vec::new();
        assert_eq!(hour(&mut ledger, slowed(3.0), 0).len(), 1, "never asked");
        // The question it was first asked in, three days before the worse
        // hour: an ask held to a fix shown stays open that long.
        let first = format!("{}-CADENCE-1-a", (NOW + HOUR - 3 * DAY) * 1000);
        mark_asked(&mut ledger, "OWNER", NOW, &first);
        let worse = hour(&mut ledger, slowed(9.0), 1);
        let [(owner, text)] = worse.as_slice() else {
            panic!("an hour worse than the one asked of told {worse:?}");
        };
        let against = ": 9 against at most 0, and the most you were told of it before was 3.";
        assert!(
            owner == "OWNER"
                && text.contains(against)
                && text.contains(
                    " This hour: \"his apps over 2%: some 'min'\"; \"two\"; \"three\"; and 1 \
                     more. "
                )
                && text.contains("`cadence owe --done 'hour:joel-slowed' 'FIX'`"),
            "the owner wasn't told this hour's figure against the last, what it names, \
             quoted and counted as its first ask does, or how the ask closes: {text}"
        );
        mark_asked(&mut ledger, "OWNER", NOW + HOUR, "the-second-question");
        let [ask] = ledger.as_slice() else {
            panic!("a worse hour filed a second line: {ledger:?}");
        };
        assert_eq!(
            (
                ask.open,
                ask.most_told,
                ask.due,
                ask.reopened,
                ask.words.ends_with(": 9 against at most 0"),
                ask.asked.as_slice(),
            ),
            (
                true,
                Some(9.0),
                NOW + DAY,
                0,
                true,
                [first, "the-second-question".to_owned()].as_slice(),
            ),
            "the ask closed, lost its figure, took a new day, reopened, kept its old words, \
             or didn't keep the question it was first asked in beside the one it was told \
             again in, so a reply to either is heard"
        );
        // An hour no worse than one told wakes nobody, however often.
        for (minutes, hours) in [(5.0, 2), (9.0, 3)] {
            assert!(
                hour(&mut ledger, slowed(minutes), hours).is_empty(),
                "an hour of {minutes}, no worse than the 9 told, was told"
            );
        }
        assert_eq!(
            (ledger[0].most_told, ledger[0].last_to),
            (Some(9.0), NOW + HOUR),
            "an hour no worse changed what its ask holds"
        );
        assert_eq!(
            hour(&mut ledger, slowed(12.0), 4).len(),
            1,
            "a second hour worse than any told wasn't told"
        );
    }

    #[test]
    fn an_ask_kept_before_figures_were_is_told_its_first_hour_past_target_and_holds_one() {
        let mut ledger = Vec::new();
        hour(&mut ledger, slowed(3.0), 0);
        ledger[0].most_told = None;
        let first = hour(&mut ledger, slowed(2.0), 1);
        let unkept = ": 2 against at most 0, and no hour's figure was kept for it before.";
        assert!(
            matches!(first.as_slice(), [(_, text)] if text.contains(unkept)),
            "an ask with no figure kept wasn't told of its first hour past target: {first:?}"
        );
        assert!(
            hour(&mut ledger, slowed(2.0), 2).is_empty() && ledger[0].most_told == Some(2.0),
            "the figure told wasn't kept, so the same hour's figure was told twice"
        );
    }

    #[test]
    fn an_ask_of_any_other_measure_is_asked_once_and_keeps_no_figure() {
        let launcher = |ms: f64| measure("apps:launcher open ms p99", Class::Apps, ms, Some(50.0));
        let mut ledger = Vec::new();
        assert_eq!(hour(&mut ledger, launcher(57.0), 0).len(), 1, "never asked");
        assert!(
            hour(&mut ledger, launcher(90.0), 1).is_empty()
                && ledger[0].most_told.is_none()
                && ledger[0].last_to == NOW,
            "a measure that isn't told as it grows was told again, or its ask kept a figure"
        );
    }
}
