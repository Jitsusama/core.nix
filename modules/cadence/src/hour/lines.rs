//! How each measure reads on the hour's card: its mark, figure and target,
//! and, for one past its target, the first few things behind the figure,
//! or every cell or quest behind a cell measure, so whoever steers the
//! work reads which merges, checks, dates or quests the count is made of
//! without opening the files it came from.

use std::collections::BTreeSet;

use super::measures::{
    BY_CLASS, Class, HELD_BY_A_HOLD, Measure, PAINS_OPEN, SAID_AGAIN, SAID_FIXED, SAID_NONE, heavy,
    idle_asked, queues, rounds, ruled, spent, to_see, uncarried, wear, wifi,
};
use super::owing::RULED_HOURLY;

/// How many of the things behind a figure the card names before it
/// counts the rest.
pub(super) const NAMED: usize = 3;

/// A figure as the card prints it: whole when it is, else to a tenth.
pub fn figure(x: f64) -> String {
    if (x - x.round()).abs() < 0.05 {
        format!("{x:.0}")
    } else {
        format!("{x:.1}")
    }
}

/// One measure's line: its mark, what it says, its figure and target. An
/// unjudged queue has no figure, quiet or unread, nor does the drive's
/// wear unjudged, which is only ever unread, nor a switch hold's line
/// unjudged, which says what the hour couldn't read or judge, so each
/// reads its words alone, which say why. So does a count of the open
/// work nobody carries gone unread: never judged, a read one ends in
/// "unjudged" too, and a figure of nought beside it read as none dropped.
/// So, for the same cause, does the count of landings that didn't say.
/// So do the idle sessions asked: their line says how many, and how
/// each ended, which one figure after it would only say again.
fn line(m: &Measure) -> String {
    match m.target {
        None if m.key.starts_with(queues::QUEUE)
            || wear::unread_alone(&m.key)
            || uncarried::unread_alone(m)
            || to_see::unread_alone(m)
            || m.key == idle_asked::KEY
            || m.key == HELD_BY_A_HOLD =>
        {
            format!("· {}", m.says)
        }
        None => format!("· {}: {}, unjudged", m.says, figure(m.now)),
        Some(target) => {
            let mark = if m.past().is_some() { "✕" } else { "✓" };
            format!(
                "{mark} {}: {}, at most {}",
                m.says,
                figure(m.now),
                figure(target)
            )
        }
    }
}

/// The first few things behind a measure past its target, on a line of
/// their own under it, the rest counted. Joel's misses are listed in full
/// further down, and a clean zone's files go to their owners, so neither
/// is named here. A cell measure's lines are each a cell or quest its
/// owner must take up or park, so each is named on its own line, grouped
/// by owner, for the orchestrator to send on without reading the mesh.
/// The spend measure's lines each end with a quest instead, in its own
/// order, and are named though it is never judged, since they are what
/// it is for; so are the misses said none, each with its owner's reason,
/// and those said fixed with no check, each with how, since the card shows
/// them for that to be read. The merges past five rounds are named
/// whatever the median reads, each with what its rounds past five caught,
/// as WCJQSG asked, and so are the access points the Wi-Fi held its video
/// class on, never judged, since which radio held it is what that measure
/// is shown for; and the heavy runs started here, since a run left out
/// as sent elsewhere, or one an hour couldn't judge, is shown for that
/// to be read. So is each class of the sessions' count, never judged,
/// since the classes are what that count is shown for. So is each
/// machine's row of the idle sessions asked, never judged, since a
/// machine is packed by how many of its own parked. So are the
/// sessions whose landings didn't say what they gave him, the most
/// first, never judged: his rule on landings passes those over, so here
/// is where a session none of whose landings say is seen. Its measure
/// sums the rest in a line of its own, so every line it holds is shown.
/// So is every session with work named for it, each on a line of its
/// own with the work's name and its run, never judged: it is left out
/// of his rule's count, so here is where it is seen, and a line each
/// since a run's own line holds commas.
/// So is what is
/// behind his open pains once their count
/// is judged, each on a line of its own and none counted away, since
/// each is a thing of its own kind: the cells that left a pain
/// unanswered are named there, and a pain said in the void isn't in the
/// count, so a row within its target can hold one. So is what is behind
/// the pains he had to say again, for the same reason: a day with none
/// is within its target, and the week's count, its cells and the latest
/// in his words are only ever seen there.
/// The claims of his rule are one a message, not one a cell, so only some
/// senders are named, as [`ruled_named`] picks them, and the rest counted.
/// A day's writes to the drive name every line they hold, each being of
/// its own kind: counting the last away would hide the slices that wrote
/// most behind who dirtied its pages.
fn behind(m: &Measure) -> Vec<String> {
    let each = [spent::KEY, SAID_NONE, SAID_FIXED, to_see::named::KEY];
    if each.contains(&m.key.as_str()) {
        return m.behind.iter().map(|line| format!("  {line}")).collect();
    }
    let pains = [PAINS_OPEN, SAID_AGAIN].contains(&m.key.as_str()) && m.target.is_some();
    if m.key == to_see::UNSAID && !m.behind.is_empty() {
        return vec![format!("  {}", m.behind.join("; "))];
    }
    let named_within = pains
        || [
            rounds::KEY,
            wifi::KEY,
            heavy::KEY,
            BY_CLASS,
            idle_asked::KEY,
        ]
        .contains(&m.key.as_str());
    if matches!(m.class, Class::Miss | Class::Clean)
        || (m.past().is_none() && !named_within)
        || m.behind.is_empty()
    {
        return Vec::new();
    }
    if m.key == ruled::KEY {
        return ruled_named(&m.behind);
    }
    if m.class == Class::Cells {
        let mut lines: Vec<&String> = m.behind.iter().collect();
        // Sorting is stable, so each owner's keep the order they were read in.
        lines.sort_by_key(|line| line.rsplit_once(" · ").map_or("", |(_, owner)| owner));
        return lines.into_iter().map(|line| format!("  {line}")).collect();
    }
    if pains {
        return m.behind.iter().map(|line| format!("  {line}")).collect();
    }
    let most = if m.key == wear::WRITTEN {
        wear::SAID
    } else {
        NAMED
    };
    let mut named: Vec<String> = m.behind.iter().take(most).cloned().collect();
    let rest = m.behind.len().saturating_sub(most);
    if rest > 0 {
        named.push(format!("and {rest} more"));
    }
    vec![format!("  {}", named.join("; "))]
}

/// The claims of his rule the card names: each sender's oldest, as
/// [`ruled::asked_of_each`] gives them, oldest first, for at most
/// [`RULED_HOURLY`] senders, the most an hour asks, and the rest counted
/// in one line. A day's backlog held a few dozen senders on 26 November,
/// and a line for each made the card too long to read. The card is
/// composed before the hour reads its ledger, so it can name senders
/// already asked within the day, whom the hour passes over for the next;
/// the count says nothing of when the rest are asked.
fn ruled_named(behind: &[String]) -> Vec<String> {
    let mut named: Vec<&str> = Vec::new();
    let mut lines = Vec::new();
    for line in ruled::asked_of_each(behind) {
        let from = sender(line);
        if !named.contains(&from) {
            if named.len() == RULED_HOURLY {
                continue;
            }
            named.push(from);
        }
        lines.push(format!("  {line}"));
    }
    let others: BTreeSet<&str> = behind
        .iter()
        .map(String::as_str)
        .map(sender)
        .filter(|from| !named.contains(from))
        .collect();
    let rest = behind.len() - lines.len();
    lines.extend(match others.len() {
        0 if rest > 0 => Some(format!("  and {rest} more from the same senders")),
        0 => None,
        1 => Some("  and 1 more sender".to_owned()),
        n => Some(format!("  and {n} more senders")),
    });
    lines
}

/// The sender a claim's line names, last, after its ` · `.
fn sender(line: &str) -> &str {
    line.rsplit_once(" · ").map_or("", |(_, owner)| owner)
}

/// A class's lines on the card. Clean zones read some sixty measures, so
/// only those past their target are listed, and the rest are counted in a
/// line of their own; every other class lists each of its measures, with
/// what's behind one past its target. A merge whose rounds past five caught
/// nothing is already named under the rounds median, so its own measure,
/// kept only to be filed to its owner, isn't listed again.
pub fn shown_lines(class: Class, of_class: &[&Measure]) -> Vec<String> {
    if class != Class::Clean {
        return of_class
            .iter()
            .filter(|m| !m.key.starts_with(rounds::FRUITLESS))
            .flat_map(|m| std::iter::once(line(m)).chain(behind(m)))
            .collect();
    }
    let mut lines: Vec<String> = of_class
        .iter()
        .filter(|m| m.past().is_some())
        .map(|m| line(m))
        .collect();
    let unjudged = of_class.iter().filter(|m| m.target.is_none()).count();
    let within = of_class.len() - lines.len() - unjudged;
    let mut rest = Vec::new();
    if within > 0 {
        rest.push(if lines.is_empty() {
            format!("all {within} within target")
        } else {
            format!("{within} more within target")
        });
    }
    if unjudged > 0 {
        rest.push(format!("{unjudged} unjudged"));
    }
    if !rest.is_empty() {
        lines.push(rest.join(", "));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quiet_or_unread_queue_reads_its_words_with_no_figure() {
        let read = queues::Records {
            outcomes: Some(""),
            sends: None,
        };
        let measures = queues::queues(&read, 1_795_262_400, &mut queues::Sent::default());
        let shown = shown_lines(Class::Queues, &measures.iter().collect::<Vec<_>>());
        assert_eq!(
            shown,
            [
                "· seconds waiting for a World git turn: none through in a day",
                "· seconds waiting for a build on this machine: none through in a day",
                "· p90 seconds waiting for a VM run's builder (its record unread)",
            ],
            "a queue with no figure read as a measured 0"
        );
    }

    #[test]
    fn the_drives_wear_unread_reads_its_words_with_no_figure() {
        let [worn, written] = wear::judged(None, "", 1_796_140_800).0;
        let shown = shown_lines(Class::Functional, &[&worn, &written]);
        assert_eq!(
            shown.len(),
            2,
            "the drive's wear unread showed no line: {shown:?}"
        );
        assert!(
            shown
                .iter()
                .all(|line| line.contains("unread") && !line.contains(": 0")),
            "the drive's wear unread read as a measured 0: {shown:?}"
        );
    }

    #[test]
    fn open_work_unread_reads_its_words_with_no_figure_and_a_line_past_its_target() {
        // 7 December 2026 at 01:00 UTC, the counts dated a minute before.
        let now = 1_796_605_200;
        let counts = serde_json::json!({
            "at": "2026-12-07T00:59:00Z",
            "open_work_no_live_owner": {"count": 390},
            "asks_no_live_owner": {"count": 0, "as_of": "2026-12-06"},
        })
        .to_string();
        // Each class's lines as the card lists them: the two counts with
        // the sessions, and whether they were read with what works.
        let shown = |lines: &[Measure]| -> Vec<String> {
            [Class::Cells, Class::Functional]
                .into_iter()
                .flat_map(|class| {
                    let of_class: Vec<&Measure> =
                        lines.iter().filter(|m| m.class == class).collect();
                    shown_lines(class, &of_class)
                })
                .collect()
        };
        let read = uncarried::lines(Ok(&counts), now, "O");
        assert_eq!(
            shown(&read),
            [
                "· open work no live session carries: 390, unjudged",
                "· Joel's asks no live session carries, last checked 2026-12-06: 0, unjudged",
                "✓ open-work counts the hour couldn't read: 0, at most 0",
            ],
            "counts read, none among them, didn't show their figures"
        );
        let unread = uncarried::lines(Err("the sweep stopped".to_owned()), now, "O");
        assert_eq!(
            shown(&unread),
            [
                "· open work no live session carries (unread: the sweep stopped)",
                "· Joel's asks no live session carries (unread: the sweep stopped)",
                "✕ open-work counts the hour couldn't read (the sweep stopped): 1, at most 0",
            ],
            "counts unread read as a measured 0, or showed no line past its target"
        );
        // Stale counts, read from their file as the hour reads them, say
        // under their line where they are kept and when they were last
        // written, on one row.
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let kept = scratch.path().join("counts.json").display().to_string();
        let stale = counts.replace("2026-12-07T00:59:00Z", "2026-12-06T22:00:00Z");
        std::fs::write(&kept, stale).expect("the stale counts");
        let stale = uncarried::read(&uncarried::Source::File(kept.clone()), false, now, "O");
        assert_eq!(
            shown(&stale)[2..],
            [
                "✕ open-work counts the hour couldn't read (the open-work counts are 3 h 00 \
                 min old): 1, at most 0"
                    .to_owned(),
                format!("  read from {kept}; last written 2026-12-06T22:00:00Z"),
            ],
            "stale counts didn't say where they are kept and when they were last written"
        );
        // An hour that sends, told nothing of the file, says so in words
        // alone: a nought beside it would read as counts read.
        let untold = uncarried::read(&uncarried::Source::Untold, true, now, "O");
        assert_eq!(
            shown(&untold),
            [
                "· open-work counts the hour couldn't read (unread: this hour was handed no \
              --open-work naming their file, which the timer's always is)"
            ],
            "an hour told nothing of the counts' file showed a figure, or no line"
        );
    }

    #[test]
    fn a_switch_holds_unjudged_line_reads_its_words_with_no_figure() {
        let unread = super::super::measures::hold_unread(true);
        let shown = shown_lines(Class::Ship, &[&unread]);
        assert_eq!(
            shown,
            [format!("· {}", unread.says)],
            "a switch hold's unjudged line read as a measured 0"
        );
    }

    fn measure(class: Class, now: f64, behind: &[&str]) -> Measure {
        Measure {
            key: "reverts".to_owned(),
            class,
            says: "merges the net reverted".to_owned(),
            now,
            target: Some(0.0),
            owner: "OWNER".to_owned(),
            behind: behind.iter().map(|b| (*b).to_owned()).collect(),
        }
    }

    #[test]
    fn a_days_writes_past_the_target_name_all_four_of_their_lines() {
        let lines = [
            "2.0 TB in the 24.0 hours since",
            "of 9 pages dirtied in a 180 s count: nix in build.slice 100%",
            "1.5 TB of the kernel's 2.0 TB charged to no slice",
            "most after it: build.slice 0.3 TB",
        ];
        let mut day = measure(Class::Functional, 2.0, &lines);
        day.key = wear::WRITTEN.to_owned();
        day.target = Some(wear::WRITTEN_TARGET);
        assert_eq!(
            shown_lines(Class::Functional, &[&day])[1],
            format!("  {}", lines.join("; ")),
            "a day's writes past the target counted one of its four lines away"
        );
        day.behind.push("a fifth".to_owned());
        assert!(
            shown_lines(Class::Functional, &[&day])[1].ends_with("0.3 TB; and 1 more"),
            "a fifth line behind a day's writes wasn't counted"
        );
    }

    #[test]
    fn a_figure_past_its_target_names_what_it_is_made_of() {
        let five = measure(
            Class::Functional,
            5.0,
            &["#4426", "#4430", "#4431", "#4440", "#4452"],
        );
        assert_eq!(
            shown_lines(Class::Functional, &[&five]),
            [
                "✕ merges the net reverted: 5, at most 0",
                "  #4426; #4430; #4431; and 2 more",
            ],
            "the merges behind the count weren't named, or the rest weren't counted"
        );
        let two = measure(Class::Slip, 2.0, &["the pager · XY9H5C", "a lock · 16V6F4"]);
        assert_eq!(
            shown_lines(Class::Slip, &[&two])[1],
            "  the pager · XY9H5C; a lock · 16V6F4",
            "every one of a few wasn't named"
        );
    }

    #[test]
    fn the_access_points_holding_wifis_video_class_are_named_unjudged() {
        let mut held = measure(Class::Apps, 2.0, &["on a, 2 of 3 minutes held", "on b"]);
        held.key = wifi::KEY.to_owned();
        held.target = None;
        assert_eq!(
            shown_lines(Class::Apps, &[&held])
                .get(1)
                .map(String::as_str),
            Some("  on a, 2 of 3 minutes held; on b"),
            "the access points the video class was held on went off the card"
        );
    }

    #[test]
    fn the_sessions_whose_landings_didnt_say_are_named_unjudged() {
        let by = ["54 by GATE01", "5 by A", "4 by B", "3 by 2 others"];
        let mut unsaid = measure(Class::Ship, 66.0, &by);
        unsaid.key = to_see::UNSAID.to_owned();
        unsaid.says = "landings that didn't say".to_owned();
        unsaid.target = None;
        assert_eq!(
            shown_lines(Class::Ship, &[&unsaid]),
            [
                "· landings that didn't say: 66, unjudged",
                "  54 by GATE01; 5 by A; 4 by B; 3 by 2 others",
            ],
            "the sessions whose landings his rule passed over went off the card, or \
             the sum of the rest was counted away as one more"
        );
        // Every session on named work is said so too, each on a line of
        // its own with the work's name, however many there are.
        let runs = [
            "4 in a row by NAMED01, on the words split: a#4, a#3, a#2 and 1 more",
            "3 in a row by OTHER1, on a page: b#3, b#2, b#1",
            "1 in a row by THIRD01, on a rename: c#1",
            "none in a row by IDLE01, on a move",
            "none in a row by IDLE02, on a sweep",
        ];
        let mut named = measure(Class::Ship, 4.0, &runs);
        named.key = to_see::named::KEY.to_owned();
        named.says = "landings in a row on named work".to_owned();
        named.target = None;
        assert_eq!(
            shown_lines(Class::Ship, &[&named]),
            [
                "· landings in a row on named work: 4, unjudged",
                "  4 in a row by NAMED01, on the words split: a#4, a#3, a#2 and 1 more",
                "  3 in a row by OTHER1, on a page: b#3, b#2, b#1",
                "  1 in a row by THIRD01, on a rename: c#1",
                "  none in a row by IDLE01, on a move",
                "  none in a row by IDLE02, on a sweep",
            ],
            "a session on named work went off the card, was counted away, or was joined \
             onto another's line"
        );
        // Unread, it counts none and holds nothing behind it.
        let mut unread = crate::hour::measures::unread(unsaid, "no folder");
        unread.now = 0.0;
        unread.behind.clear();
        assert_eq!(
            shown_lines(Class::Ship, &[&unread]),
            ["· landings that didn't say (unread: no folder)"],
            "a count of landings that didn't say, unread, showed a nought as a count read"
        );
    }

    /// His rule's line in an hour that sends and read no named work is
    /// left unjudged over a count that was read, of sessions named and
    /// not alike: a figure beside it read as a session to steer. It says
    /// why in words alone, and names no run, as no line within its
    /// target does.
    #[test]
    fn his_rule_left_unjudged_for_no_named_work_shows_words_and_no_figure() {
        let run = "3 in a row by WRITER1: a#3, a#2, a#1";
        for why in [
            "this hour was handed no named work",
            "this hour's file of named work couldn't be read",
        ] {
            let mut ruled = measure(Class::Ship, 3.0, &[run]);
            ruled.key = to_see::KEY.to_owned();
            ruled.says = "landings in a row that gave him nothing".to_owned();
            let ruled = crate::hour::measures::unread(ruled, why);
            assert_eq!(
                shown_lines(Class::Ship, &[&ruled]),
                [format!(
                    "· landings in a row that gave him nothing (unread: {why})"
                )],
                "his rule, left unjudged for no named work, showed its count as one judged"
            );
        }
    }

    #[test]
    fn the_heavy_runs_left_out_or_unjudged_are_named_though_none_is_counted() {
        let excused = "AAAAAA had 1 left out as sent elsewhere";
        let mut none = measure(Class::Cells, 0.0, &[excused]);
        none.key = heavy::KEY.to_owned();
        none.target = Some(0.0);
        let unsure = "a session the hour couldn't look up, id-b, ran x for 5 min · ORCH";
        let mut unjudged = measure(Class::Cells, 1.0, &[unsure]);
        unjudged.key = heavy::KEY.to_owned();
        unjudged.target = None;
        for (m, line) in [(&none, excused), (&unjudged, unsure)] {
            assert_eq!(
                shown_lines(Class::Cells, &[m]).get(1),
                Some(&format!("  {line}")),
                "a heavy run left out, or one an hour couldn't judge, went off the card"
            );
        }
    }

    #[test]
    fn the_sessions_count_names_each_class_in_its_order_though_never_judged() {
        let classes = ["3 at work", "2 idle with a step: ORCH 2", "at work: 1 of 5"];
        let mut count = measure(Class::Cells, 5.0, &classes);
        count.key = BY_CLASS.to_owned();
        count.target = None;
        assert_eq!(
            shown_lines(Class::Cells, &[&count]),
            [
                "· merges the net reverted: 5, unjudged",
                "  3 at work",
                "  2 idle with a step: ORCH 2",
                "  at work: 1 of 5",
            ],
            "the classes of the sessions' count went off the card, or out of their order"
        );
    }

    #[test]
    fn the_idle_sessions_asked_read_their_words_alone_and_a_row_a_machine() {
        let rows = [
            "w-1: 3; 1 took a step, 1 parked, 1 unanswered",
            "w-2: 1; 1 took a step, 0 parked",
        ];
        let mut asked = measure(Class::Cells, 4.0, &rows);
        asked.key = idle_asked::KEY.to_owned();
        asked.says = "idle sessions cadence asked in the hour to 03:00: 4; 2 took a step, 1 \
                      parked, 1 unanswered"
            .to_owned();
        asked.target = None;
        assert_eq!(
            shown_lines(Class::Cells, &[&asked]),
            [
                "· idle sessions cadence asked in the hour to 03:00: 4; 2 took a step, 1 parked, \
                 1 unanswered",
                "  w-1: 3; 1 took a step, 1 parked, 1 unanswered",
                "  w-2: 1; 1 took a step, 0 parked",
            ],
            "the line of the idle sessions asked ends in a figure said twice, or a machine's \
             row went off the card"
        );
    }

    #[test]
    fn rounds_per_merge_names_its_merges_past_five_though_within_target() {
        let mut rounds = measure(Class::Ship, 2.0, &["core.nix#12: 6 rounds"]);
        rounds.key = rounds::KEY.to_owned();
        rounds.target = Some(rounds::TARGET);
        assert_eq!(
            shown_lines(Class::Ship, &[&rounds])[1],
            "  core.nix#12: 6 rounds"
        );
        let mut other = measure(Class::Ship, 2.0, &["x"]);
        other.target = None;
        assert_eq!(
            shown_lines(Class::Ship, &[&other]).len(),
            1,
            "others stay bare"
        );
        let mut fruitless = measure(Class::Ship, 6.0, &[]);
        fruitless.key = format!("{}core.nix#12", rounds::FRUITLESS);
        fruitless.target = Some(5.0);
        assert_eq!(
            shown_lines(Class::Ship, &[&rounds, &fruitless]).len(),
            2,
            "a merge named under the median was listed again on its own line"
        );
    }

    #[test]
    fn a_cell_measure_names_every_quest_behind_it_by_owner_one_a_line() {
        let ended = measure(
            Class::Cells,
            5.0,
            &[
                "AAAAAA apical, every cell ended · WM4KSZ",
                "BBBBBB vegetative, every cell ended · 1GB1PI",
                "CCCCCC apical, every cell ended · WM4KSZ",
                "DDDDDD vegetative, every cell ended · 1GB1PI",
                "EEEEEE vegetative, every cell ended · IHHRPH",
            ],
        );
        assert_eq!(
            shown_lines(Class::Cells, &[&ended])[1..],
            [
                "  BBBBBB vegetative, every cell ended · 1GB1PI",
                "  DDDDDD vegetative, every cell ended · 1GB1PI",
                "  EEEEEE vegetative, every cell ended · IHHRPH",
                "  AAAAAA apical, every cell ended · WM4KSZ",
                "  CCCCCC apical, every cell ended · WM4KSZ",
            ],
            "a cell measure cut its hyphae short, or didn't group them by owner"
        );
    }

    #[test]
    fn the_claims_of_his_rule_name_each_senders_oldest_and_count_the_rest() {
        let mut claims = measure(
            Class::Cells,
            4.0,
            &[
                "[0000000a] Joel wants it. · T6E7X6",
                "[0000000b] Joel wants more. · 5UTLKM",
                "[0000000c] Joel wants it shut. · T6E7X6",
                "[0000000d] Joel wants it open. · T6E7X6",
            ],
        );
        claims.key = ruled::KEY.to_owned();
        assert_eq!(
            shown_lines(Class::Cells, &[&claims])[1..],
            [
                "  [0000000a] Joel wants it. · T6E7X6",
                "  [0000000b] Joel wants more. · 5UTLKM",
                "  and 2 more from the same senders",
            ],
            "the card named every claim, or not each sender's oldest, oldest first"
        );
    }

    /// A day's backlog held a few dozen senders, so the card names only
    /// as many as an hour asks, by their oldest claims, and counts the
    /// rest of the senders in one line.
    #[test]
    fn the_claims_of_his_rule_name_only_so_many_senders_the_oldest_first() {
        let senders = RULED_HOURLY + 2;
        let lines: Vec<String> = (0..senders)
            .map(|n| format!("[0000000{n}] Joel wants it. · SENDER{}", senders - n))
            .chain(["[000000ff] Joel wants more. · SENDER1".to_owned()])
            .collect();
        let mut claims = measure(Class::Cells, 9.0, &[]);
        claims.key = ruled::KEY.to_owned();
        claims.behind.clone_from(&lines);
        let mut wanted: Vec<String> = lines
            .iter()
            .take(RULED_HOURLY)
            .map(|line| format!("  {line}"))
            .collect();
        wanted.push("  and 2 more senders".to_owned());
        assert_eq!(
            shown_lines(Class::Cells, &[&claims])[1..],
            wanted,
            "the card named more senders than an hour asks, not the oldest claims' first, or \
             didn't count the rest in one line"
        );
    }

    #[test]
    fn the_spend_measure_names_its_quests_unjudged_in_its_own_order() {
        let spent = Measure {
            key: spent::KEY.to_owned(),
            target: None,
            ..measure(
                Class::Cells,
                1.0,
                &[
                    "$206 today, landed nothing · ZZZZZZ",
                    "$90 today, landed a#1 · AAAAAA",
                ],
            )
        };
        assert_eq!(
            shown_lines(Class::Cells, &[&spent])[1..],
            [
                "  $206 today, landed nothing · ZZZZZZ",
                "  $90 today, landed a#1 · AAAAAA"
            ],
            "the spend measure hid its hyphae, or sorted them as if each named an owner"
        );
        let unread = Measure {
            target: None,
            ..measure(Class::Cells, 1.0, &["AAAAAA idle · WM4KSZ"])
        };
        assert_eq!(
            shown_lines(Class::Cells, &[&unread]).len(),
            1,
            "a cell measure left unjudged, its read untrusted, named what's behind it"
        );
    }

    #[test]
    fn a_miss_said_none_is_named_with_its_reason_unjudged() {
        let said = Measure {
            key: SAID_NONE.to_owned(),
            target: None,
            ..measure(Class::Cells, 1.0, &["fine · IKQ63G: he was reassuring"])
        };
        assert_eq!(
            shown_lines(Class::Cells, &[&said])[1..],
            ["  fine · IKQ63G: he was reassuring"],
            "a miss said none was shown without its owner's reason"
        );
    }

    #[test]
    fn a_miss_said_fixed_is_named_with_how_unjudged() {
        let said = Measure {
            key: SAID_FIXED.to_owned(),
            target: None,
            ..measure(
                Class::Cells,
                1.0,
                &["stuck · IKQ63G: asks go through a look"],
            )
        };
        assert_eq!(
            shown_lines(Class::Cells, &[&said])[1..],
            ["  stuck · IKQ63G: asks go through a look"],
            "a miss said fixed was shown without how its owner mended it"
        );
    }

    #[test]
    fn a_figure_in_or_a_miss_names_nothing_behind_it() {
        let within = Measure {
            target: Some(9.0),
            ..measure(Class::Ship, 5.0, &["#4534 waiting 2 min"])
        };
        assert_eq!(
            shown_lines(Class::Ship, &[&within]).len(),
            1,
            "a figure within its target listed what's behind it"
        );
        let miss = measure(Class::Miss, 1.0, &["the cat waits · XY9H5C"]);
        assert_eq!(
            shown_lines(Class::Miss, &[&miss]).len(),
            1,
            "a miss was named twice, here and in the card's own list of misses"
        );
    }
}
