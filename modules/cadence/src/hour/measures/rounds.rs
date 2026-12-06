//! How many council rounds each change merged in the last day took, read
//! from the harness's own record of every round run on each change rather
//! than from the count a landing note types, which is free text and which
//! no note before 15:20 on 19 November carried. WCJQSG ruled then that past
//! round 5 a round raises only what would mislead Joel or break something,
//! and J7XHQN asked for the measure. At 18:48 WCJQSG set its target, a
//! median of at most 3, and asked that each merge past 5 be named with
//! what its rounds after the fifth caught, and filed as drag to the merge's
//! owner when they caught nothing. What a round caught is read from the
//! harness's record of the fixes for its findings, committed or queued, a
//! judge's finding counting for the council it consolidated. A queued fix
//! counts when what the change does changed after its round read it, as
//! many owners decide a finding is real and fix it without recording the
//! commit, which left real catches on #1860's and #5614's rounds past
//! five read as nothing. A queued fix on a change that didn't can't have
//! been made before the merge: it is a follow-up, which
//! WCJQSG's ruling makes of what a late round needn't raise, so it catches
//! nothing and is named apart.
//!
//! A round counts once it was collected and one of its reviewers answered,
//! so a round a reload killed before anyone answered, which stays open,
//! isn't a round, nor one whose every reviewer was stopped before filing a
//! finding. Rounds run on another machine count from its mirror, but their
//! fixes are kept there, so a late one's catch can't be read here and its
//! merge isn't filed; nor is any merge while a mirror can't be read.
//!
//! Long because its main test needs six merges' records, one for each way
//! a late round's fix can be read, and splitting it would hide how they
//! differ.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{Class, Measure, count, median, seconds, short};

/// The measure's key, from one hour to the next.
pub const KEY: &str = "rounds-per-merge";

/// The round past which WCJQSG's ruling narrows what a round may raise.
pub const PAST: usize = 5;

/// The median rounds per merge WCJQSG set as the target.
pub const TARGET: f64 = 3.0;

/// The key of a merge's own line when its rounds past five caught
/// nothing, before the change it names.
pub const FRUITLESS: &str = "rounds-past-five-fixed-nothing:";

/// The fewest of the day's merges, one in this many, that must have a
/// review record for their median to be judged: on 6 December two of
/// 213 had one, once councils ran on machines whose records never came
/// here, and the median of those two asked the orchestrator about rounds
/// no change had taken (WCJQSG).
const ONE_IN: usize = 10;

/// What the median says when too few merges have a record to judge by.
const TOO_FEW: &str = ", too few with a record to judge the day by";

/// What the median says when this machine's record of rounds, or of
/// fixes, couldn't be read, so it can't tell which merges' rounds past
/// five caught nothing. A record with no round in the day is read, quiet.
const NO_RUNS: &str = "this machine's review records unread";
const NO_FIXES: &str = "no fixes record read";
/// What it says when a mirror of another machine's rounds couldn't be read,
/// so which rounds came after a merge's fifth can't be told.
const NO_MIRROR: &str = "another machine's rounds unread";

/// Whether `median`, the rounds measure, read the records that say which
/// merges' rounds past five caught nothing.
#[must_use]
pub fn read_whole(median: &Measure) -> bool {
    median.key == KEY
        && ![NO_RUNS, NO_FIXES, NO_MIRROR]
            .iter()
            .any(|no| median.says.contains(no))
}

/// Whether `median`, the rounds measure, is unjudged for want of
/// records: under one in `ONE_IN` of the day's merges had one. An ask
/// filed while it was judged asks of a figure nothing can show back
/// within its target while that holds, so the hour closes it (see
/// `owing`'s `unheld`). A record that couldn't be read is another
/// matter, an hour that couldn't look: it reads as too few as well,
/// since nothing it holds was counted, and holds its ask.
#[must_use]
pub fn too_few(median: &Measure) -> bool {
    read_whole(median) && median.target.is_none() && median.says.ends_with(TOO_FEW)
}

/// What the median says it read: how many merges had a review record,
/// then which records it couldn't read, each `true` when it could. And
/// whether so few of the day's merges had a record, `recorded` beside
/// `unrecorded`, that their median isn't judged (see `ONE_IN`), which
/// it says last.
fn read_said(
    recorded: usize,
    unrecorded: usize,
    runs: bool,
    fixes: bool,
    mirrors: bool,
) -> (String, bool) {
    let mut read = format!(" with a review record, {unrecorded} with none");
    for (whole, no) in [(runs, NO_RUNS), (fixes, NO_FIXES), (mirrors, NO_MIRROR)] {
        if !whole {
            read = format!("{read}, {no}");
        }
    }
    let few = recorded * ONE_IN < recorded + unrecorded;
    if few {
        read.push_str(TOO_FEW);
    }
    (read, few)
}

/// The rounds one machine's records hold, each the text of one file, and
/// why any of its records couldn't be read.
#[derive(Debug, Default)]
pub struct Records {
    pub runs: Vec<String>,
    pub trouble: Vec<String>,
}

/// How long before its merge a round still counts toward it. A branch's
/// name can be cut again for a later change, so a round older than this
/// is taken as another change's.
pub const BEFORE: i64 = 3 * super::DAY;

/// One repository's main: its key as the review record names it, such as
/// `github:Jitsusama/core.nix`, `git log --first-parent --format='%H
/// %ct %s'` of it, and whether the change a merge commit merged gained
/// commits of its own after a round read the head it names, `None` where
/// git can't say.
pub struct Main<'a> {
    pub repo: &'a str,
    pub log: &'a str,
    pub moved: &'a dyn Fn(&str, &str) -> Option<bool>,
}

/// A change merged to a main: its repository, number and branch, when,
/// and its merge commit, with how to read whether it moved after a round.
struct Merged<'a> {
    repo: &'a str,
    number: &'a str,
    branch: &'a str,
    at: i64,
    merge: &'a str,
    moved: &'a dyn Fn(&str, &str) -> Option<bool>,
}

/// The changes `main` merged in the day before `now`, each from its merge
/// commit's subject, "Merge pull request #N from Owner/branch". A revert,
/// GitHub's `revert-N-...` or the net's `merge-net/revert-...`, undoes a
/// change rather than making one, so no round is owed it.
fn merged<'a>(main: &Main<'a>, now: i64) -> Vec<Merged<'a>> {
    main.log
        .lines()
        .filter_map(|line| {
            let mut words = line.splitn(3, ' ');
            let (merge, at, subject) = (words.next()?, words.next()?, words.next()?);
            let at = at.parse::<i64>().ok()?;
            let (number, from) = subject
                .strip_prefix("Merge pull request #")?
                .split_once(" from ")?;
            let (_, branch) = from.split_once('/')?;
            Some(Merged {
                repo: main.repo,
                number,
                branch,
                at,
                merge,
                moved: main.moved,
            })
        })
        .filter(|m| m.at > now - super::DAY && m.at <= now)
        .filter(|m| !m.branch.starts_with("revert-") && !m.branch.contains("/revert-"))
        .collect()
}

/// What one record of the harness's review runs is about, and its
/// councils, each by its id and when it started.
struct Reviewed {
    repo: String,
    /// A hosted change's number, or a local range's head, a branch or a
    /// commit.
    named: String,
    hosted: bool,
    /// The last part of the checkout the range was read in, which names
    /// the branch when the tree was cut for it.
    tree: String,
    councils: Vec<(String, i64)>,
    /// Each judge's or critique's id with the round it read, its basis.
    bases: Vec<(String, String)>,
    /// Each round's id with the head it read, its witness.
    witnesses: Vec<(String, String)>,
}

impl Reviewed {
    fn read(text: &str) -> Option<Self> {
        let record: Value = serde_json::from_str(text).ok()?;
        let change = &record["change"];
        let id = change["id"].as_str()?;
        let hosted = change["provider"].as_str() == Some("github");
        let named = if hosted {
            id
        } else {
            id.rsplit_once("..").map_or(id, |(_, head)| head)
        };
        let tree = change["repo"]["localPath"]
            .as_str()
            .and_then(|path| path.rsplit('/').next())
            .unwrap_or_default();
        let councils = record["runs"]
            .as_array()?
            .iter()
            .filter_map(|run| {
                let id = run["id"].as_str()?;
                // A judge or a critique reads a council's findings; only a
                // council or a stack's round is a round of review.
                if !answered(run) {
                    return None;
                }
                Some((id.to_owned(), seconds(&run["startedAt"])?))
            })
            .collect();
        let field = |name: &str| -> Option<Vec<(String, String)>> {
            Some(
                record["runs"]
                    .as_array()?
                    .iter()
                    .filter_map(|run| {
                        Some((
                            run["id"].as_str()?.to_owned(),
                            run[name].as_str()?.to_owned(),
                        ))
                    })
                    .collect(),
            )
        };
        let bases = field("basis")?;
        let witnesses = field("witness")?;
        Some(Self {
            repo: change["repo"]["key"].as_str()?.to_owned(),
            named: named.to_owned(),
            hosted,
            tree: tree.to_owned(),
            councils,
            bases,
            witnesses,
        })
    }

    /// Whether this record is about `merged`: its number when hosted, else
    /// its branch, or the tree the work tool cuts for that branch, whose
    /// name is the repository's key and the branch with each separator a
    /// hyphen. A range read at a commit in a checkout that names no branch
    /// can't be told apart, so it counts for none.
    fn about(&self, merged: &Merged) -> bool {
        if self.repo != merged.repo {
            return false;
        }
        if self.hosted {
            return self.named == merged.number;
        }
        let tree = format!(
            "worktree-{}-{}",
            merged.repo.replace([':', '/'], "-"),
            merged.branch.replace('/', "-")
        );
        self.named == merged.branch || self.tree == tree
    }
}

/// Whether `run` is a council or stack round, collected, neither open nor
/// closed nor unpinned, and one of whose reviewers answered, as merge-net's
/// `speaks` reads a round, so the two count the same rounds: didn't fail,
/// and either finished, leaving its answer's file, or filed a finding
/// before it was stopped. A round whose reviewers were all cancelled, or
/// stopped at their wall having filed nothing, said nothing. An answer is
/// a sign it left, never the lack of a sign it didn't, so an outcome naming
/// neither its answer nor a finding, or a failure or stop of any value,
/// `null` among them, answers nothing.
fn answered(run: &Value) -> bool {
    let flag = |name: &str| run[name].as_bool().unwrap_or(false);
    let filed = |o: &Value| {
        o["findingIds"]
            .as_array()
            .is_some_and(|ids| !ids.is_empty())
    };
    let answer = |o: &Value| {
        let finished = o.get("stopped").is_none() && o["answerPath"].is_string();
        o.get("failure").is_none() && (finished || filed(o))
    };
    matches!(run["round"].as_str(), Some("council" | "stack"))
        && !flag("open")
        && !flag("closed")
        && run.get("unpinned").is_none()
        && run["startedAt"].is_string()
        && run["outcomes"]
            .as_array()
            .is_some_and(|outcomes| outcomes.iter().any(answer))
}

/// The councils `there`, another machine's records, holds that `here`
/// doesn't: rounds run elsewhere, whose fixes are kept elsewhere too.
fn away<'a>(here: &[Reviewed], there: &'a [Reviewed]) -> BTreeSet<&'a str> {
    let held: BTreeSet<&str> = here
        .iter()
        .flat_map(|r| &r.councils)
        .map(|(id, _)| id.as_str())
        .collect();
    there
        .iter()
        .flat_map(|r| &r.councils)
        .map(|(id, _)| id.as_str())
        .filter(|id| !held.contains(id))
        .collect()
}

/// A finding whose fix was committed, or is still queued.
struct Fix {
    subject: String,
    queued: bool,
    /// The commit a committed fix names, where it names one.
    commit: Option<String>,
}

/// What each council's findings led to, by the council's id: each finding
/// whose fix was committed or is still queued, from `fixes`, each the text
/// of one file of the harness's review fixes. A fix answered or skipped
/// instead, its owner finding nothing to change, caught nothing. A finding
/// a judge consolidated names the judge's run, so it is taken back through
/// `bases`, each run's basis, to the council it came from.
fn caught(fixes: &[String], bases: &BTreeMap<&str, &str>) -> BTreeMap<String, Vec<Fix>> {
    let mut caught: BTreeMap<String, Vec<Fix>> = BTreeMap::new();
    for text in fixes {
        let Ok(record) = serde_json::from_str::<Value>(text) else {
            continue;
        };
        for fix in record["fixes"].as_array().into_iter().flatten() {
            let finding = &fix["subject"]["finding"];
            let (Some(run), Some(subject)) = (
                finding["origin"]["runId"].as_str(),
                finding["subject"].as_str(),
            ) else {
                continue;
            };
            // A critique reads a judge, which reads a council; a few steps
            // reach it, and a loop in the record ends there.
            let mut run = run;
            for _ in 0..3 {
                match bases.get(run) {
                    Some(earlier) => run = earlier,
                    None => break,
                }
            }
            // Only a fix with no outcome yet is queued. One whose outcome
            // can't be read caught nothing, so a change in the record's
            // shape files drag rather than hiding it.
            let queued = fix.get("outcome").is_none_or(Value::is_null);
            if queued || fix["outcome"]["kind"].as_str() == Some("committed") {
                caught.entry(run.to_owned()).or_default().push(Fix {
                    subject: subject.to_owned(),
                    queued,
                    commit: fix["outcome"]["commit"].as_str().map(str::to_owned),
                });
            }
        }
    }
    caught
}

/// What one merge's rounds past five led to: what they caught, how many
/// fixes they queued as follow-ups, and how many queued fixes couldn't be
/// told either way.
struct Late {
    rounds: usize,
    change: String,
    caught: Vec<String>,
    follow_ups: usize,
    /// Queued fixes whose rounds' heads couldn't be read, so they are
    /// neither caught nor follow-ups.
    unread: usize,
    /// Rounds past five run on another machine.
    away: usize,
    /// Those of them with no fix here, whose fixes are kept there, so
    /// what they caught can't be read here.
    away_unread: usize,
}

impl Late {
    /// Splits what `councils` past the fifth raised on `merged`, from
    /// `fixes` by council, each round's head read from `witnesses`. A
    /// committed fix was caught. A queued one was caught only when what the
    /// change does changed after its round read it, so its fix could be in
    /// what merged; a rebase, or a merge from main, alone doesn't count.
    /// One on a change that didn't is a follow-up, so the drag of a late
    /// round that queued only those shows. One whose round read no head,
    /// or whose commits git can't read, is unread, as unread fixes are, so
    /// it files nothing. A later round's commit changes the change as a fix
    /// made for this round's finding would, so the two aren't told apart,
    /// as WCJQSG was told on 20 November. A fix the round committed itself
    /// changes it too, so a queued one is caught only if the change moved
    /// after each of the round's own commits as well, and is a follow-up if
    /// it didn't after one; a commit not named leaves it unread. Git is asked
    /// once a round and commit, and only for a round with a queued fix. A
    /// round that ran on another machine, as `away` holds, is counted
    /// away, and unread there too when it has no fix here, since its fixes
    /// are kept there.
    fn split(
        merged: &Merged,
        councils: &BTreeSet<(i64, &str)>,
        fixes: &BTreeMap<String, Vec<Fix>>,
        witnesses: &BTreeMap<&str, &str>,
        away: &BTreeSet<&str>,
    ) -> (Vec<String>, usize, usize, usize, usize) {
        let (mut caught, mut follow_ups, mut unread) = (Vec::new(), 0, 0);
        let (mut elsewhere, mut elsewhere_unread) = (0, 0);
        for (_, id) in councils.iter().skip(PAST) {
            let ran_away = away.contains(id);
            elsewhere += usize::from(ran_away);
            let Some(each) = fixes.get(*id) else {
                elsewhere_unread += usize::from(ran_away);
                continue;
            };
            let moved = each
                .iter()
                .any(|fix| fix.queued)
                .then(|| {
                    let reads = std::iter::once(witnesses.get(id).copied()).chain(
                        each.iter()
                            .filter(|fix| !fix.queued)
                            .map(|fix| fix.commit.as_deref()),
                    );
                    let said: Vec<Option<bool>> = reads
                        .map(|read| read.and_then(|read| (merged.moved)(merged.merge, read)))
                        .collect();
                    if said.contains(&Some(false)) {
                        Some(false)
                    } else {
                        said.iter().all(|s| *s == Some(true)).then_some(true)
                    }
                })
                .flatten();
            for fix in each {
                match (fix.queued, moved) {
                    (false, _) | (true, Some(true)) => caught.push(fix.subject.clone()),
                    (true, Some(false)) => follow_ups += 1,
                    (true, None) => unread += 1,
                }
            }
        }
        (caught, follow_ups, unread, elsewhere, elsewhere_unread)
    }

    /// The merge's line under the median.
    fn line(&self, fixes_read: bool) -> String {
        let Self {
            rounds: n,
            change,
            caught,
            follow_ups,
            unread,
            away,
            away_unread,
        } = self;
        let queued = match follow_ups {
            0 => String::new(),
            1 => ", 1 queued as a follow-up".to_owned(),
            many => format!(", {many} queued as follow-ups"),
        } + &match unread {
            0 => String::new(),
            1 => ", 1 queued fix unread".to_owned(),
            many => format!(", {many} queued fixes unread"),
        } + &match away {
            0 => String::new(),
            1 => ", 1 round past five run on another machine".to_owned(),
            many => format!(", {many} rounds past five run on another machine"),
        } + &match (*away, *away_unread) {
            (_, 0) => String::new(),
            (1, _) => ", what it caught unread".to_owned(),
            (all, some) if all == some => ", what they caught unread".to_owned(),
            (_, some) => format!(", what {some} of them caught unread"),
        };
        // What a round elsewhere caught is kept there, so nothing caught is
        // known only of the rounds run here, and of none when all ran there.
        let here = if *away_unread > 0 { " here" } else { "" };
        let all_away = *away_unread > 0 && *away_unread == n.saturating_sub(PAST);
        match caught.as_slice() {
            _ if !fixes_read => format!("{change}: {n} rounds, what they caught unread"),
            [] if all_away => {
                format!("{change}: {n} rounds, those past five run on another machine, unread")
            }
            [] => format!("{change}: {n} rounds, those past five caught nothing{here}{queued}"),
            [one] => format!(
                "{change}: {n} rounds, past five caught {}{queued}",
                short(one)
            ),
            [first, rest @ ..] => format!(
                "{change}: {n} rounds, past five caught {} and {} more{queued}",
                short(first),
                rest.len()
            ),
        }
    }
}

/// The median council rounds per change merged to `mains` in the day
/// before `now`, from `records`, this machine's review runs, and
/// `mirrored`, other machines' kept here by the harness, then a line of
/// its own for each merge past five
/// whose rounds after the fifth caught nothing in `fixes`, owned by whoever
/// `landed` it, else `owner`; `landed` is asked only when there is one.
/// With no fixes record read, what the rounds caught can't be told, so
/// the line says so and none is filed. A fix queued as a follow-up, as
/// `Late::split` tells, is named but caught nothing; one it can't tell is
/// named unread, and its merge isn't filed. A council counts toward a merge
/// when it started in the `BEFORE` up to it, and once by its id however
/// many records hold it. A change with a record but no council counts
/// nought; one with no record at all may be one the matching can't see,
/// so it is counted apart rather than read as nought. Each record whose
/// trouble says it couldn't be read, or that names no change, here or
/// mirrored, is said on the median whatever the others hold, and while
/// one is, nothing is filed; one with no round in the day is read, and
/// quiet. While fewer than one in `ONE_IN` of the day's merges has a
/// record, the median is unjudged and says so: it is the median of the
/// few the matching saw, not of the day, and an ask filed of it while
/// it was judged is closed (`too_few`). A merge's own line is still
/// filed, since its rounds are its own.
#[must_use]
pub fn rounds(
    mains: &[Main],
    records: &Records,
    mirrored: &Records,
    fixes: &Records,
    landed: impl FnOnce() -> BTreeMap<String, String>,
    now: i64,
    owner: &str,
) -> Vec<Measure> {
    let here: Vec<Reviewed> = records
        .runs
        .iter()
        .filter_map(|r| Reviewed::read(r))
        .collect();
    let there: Vec<Reviewed> = mirrored
        .runs
        .iter()
        .filter_map(|r| Reviewed::read(r))
        .collect();
    let away = away(&here, &there);
    // This machine's own copy of a round comes last, so where a mirror
    // holds it too, its witness, basis and start are the ones kept.
    let reviewed: Vec<&Reviewed> = there.iter().chain(&here).collect();
    let bases: BTreeMap<&str, &str> = reviewed
        .iter()
        .flat_map(|r| &r.bases)
        .map(|(id, basis)| (id.as_str(), basis.as_str()))
        .collect();
    let witnesses: BTreeMap<&str, &str> = reviewed
        .iter()
        .flat_map(|r| &r.witnesses)
        .map(|(id, head)| (id.as_str(), head.as_str()))
        .collect();
    let caught = caught(&fixes.runs, &bases);
    let fixes_read = fixes.trouble.is_empty();
    let mut unrecorded = 0;
    let mut each: Vec<Late> = mains
        .iter()
        .flat_map(|main| merged(main, now))
        .filter_map(|m| {
            let about: Vec<&Reviewed> = reviewed.iter().copied().filter(|r| r.about(&m)).collect();
            if about.is_empty() {
                unrecorded += 1;
                return None;
            }
            let by_id: BTreeMap<&str, i64> = about
                .iter()
                .flat_map(|r| &r.councils)
                .map(|(id, at)| (id.as_str(), *at))
                .collect();
            let councils: BTreeSet<(i64, &str)> = by_id
                .into_iter()
                .filter(|(_, at)| *at <= m.at && *at >= m.at - BEFORE)
                .map(|(id, at)| (at, id))
                .collect();
            let (after_fifth, follow_ups, unread, away, away_unread) =
                Late::split(&m, &councils, &caught, &witnesses, &away);
            let label = m.repo.rsplit('/').next().unwrap_or(m.repo);
            Some(Late {
                rounds: councils.len(),
                change: format!("{label}#{}", m.number),
                caught: after_fifth,
                follow_ups,
                unread,
                away,
                away_unread,
            })
        })
        .collect();
    let mut figures: Vec<f64> = each.iter().map(|late| count(late.rounds)).collect();
    figures.sort_by(f64::total_cmp);
    each.sort_by(|a, b| {
        b.rounds
            .cmp(&a.rounds)
            .then_with(|| a.change.cmp(&b.change))
    });
    each.retain(|late| late.rounds > PAST);
    // A record that is JSON but names no change or repository is as unread
    // as one that isn't, since its rounds would be left out unsaid.
    let local_read = records.trouble.is_empty() && here.len() == records.runs.len();
    let mirrors_read = mirrored.trouble.is_empty() && there.len() == mirrored.runs.len();
    let (read, few) = read_said(
        figures.len(),
        unrecorded,
        local_read,
        fixes_read,
        mirrors_read,
    );
    let median = Measure {
        key: KEY.to_owned(),
        class: Class::Ship,
        says: format!(
            "median council rounds per change merged in the last day, of {}{read}",
            figures.len()
        ),
        now: median(&figures),
        target: (!few).then_some(TARGET),
        owner: owner.to_owned(),
        behind: each.iter().map(|late| late.line(fixes_read)).collect(),
    };
    // REDMUT: a thin day's merge files no line of its own
    let whole = local_read && fixes_read && mirrors_read && !few;
    each.retain(|late| {
        whole && late.caught.is_empty() && late.unread == 0 && late.away_unread == 0
    });
    std::iter::once(median)
        .chain(fruitless(each, landed, owner))
        .collect()
}

/// A drag for each merge in `each`, whose rounds past five caught nothing,
/// owned by whoever `landed` it, else `owner`; `landed` is asked only when
/// there is one.
fn fruitless(
    each: Vec<Late>,
    landed: impl FnOnce() -> BTreeMap<String, String>,
    owner: &str,
) -> Vec<Measure> {
    let landed = if each.is_empty() {
        BTreeMap::new()
    } else {
        landed()
    };
    each.into_iter()
        .map(
            |Late {
                 rounds: n, change, ..
             }| Measure {
                key: format!("{FRUITLESS}{change}"),
                class: Class::Ship,
                says: format!("council rounds on {change}, whose rounds past five caught nothing"),
                now: count(n),
                target: Some(count(PAST)),
                owner: landed.get(&change).map_or(owner, String::as_str).to_owned(),
                behind: Vec::new(),
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::*;

    /// The moment the tests read at.
    const NOW: i64 = 1_800_000_000;

    const CORE: &str = "github:Jitsusama/core.nix";

    /// A round started `ago` seconds before `NOW`, collected with one
    /// reviewer's answer, as the record keeps it.
    fn started(id: &str, ago: i64) -> String {
        let at = jiff::Timestamp::from_second(NOW - ago).expect("a moment the tests read");
        format!(
            r#"{{"id": "{id}", "round": "council", "startedAt": "{at}",
                "outcomes": [{{"participantId": "one", "answerPath": "/answers/one.md"}}]}}"#
        )
    }

    /// One record of `runs` on a change, as the harness writes it.
    fn record(provider: &str, repo: &str, id: &str, tree: &str, runs: &[String]) -> String {
        format!(
            r#"{{"change": {{"provider": "{provider}", "id": "{id}",
                "repo": {{"key": "{repo}", "localPath": "/trees/{tree}"}}}},
              "runs": [{}]}}"#,
            runs.join(",")
        )
    }

    /// Four merges this day, one past it, and two reverts.
    fn merges() -> String {
        format!(
            "{}\n{}\n{}\n{}\n{}\n",
            format_args!(
                "aaaa {} Merge pull request #11 from Jitsusama/here/eleven",
                NOW - 60
            ),
            format_args!(
                "bbbb {} Merge pull request #12 from Jitsusama/here/twelve",
                NOW - 120
            ),
            format_args!(
                "cccc {} Merge pull request #13 from Jitsusama/here/thirteen",
                NOW - 180
            ),
            format_args!(
                "dddd {} Merge pull request #14 from Jitsusama/here/fourteen",
                NOW - 240
            ),
            // Merged more than a day ago, so not this measure's.
            format_args!(
                "eeee {} Merge pull request #10 from Jitsusama/here/ten",
                NOW - 90_000
            ),
        ) + &format!(
            "ffff {} Merge pull request #15 from Jitsusama/revert-11-here/eleven\n\
             9999 {} Merge pull request #16 from Jitsusama/merge-net/revert-aaaa\n",
            NOW - 30,
            NOW - 20
        )
    }

    #[test]
    fn each_merge_counts_the_councils_on_its_number_branch_or_tree() {
        let log = merges();
        let six: Vec<String> = (0..6)
            .map(|n| started(&format!("council-six-{n}"), 600))
            .collect();
        let records = vec![
            // By its number: two councils and a judge, which isn't a round.
            record(
                "github",
                CORE,
                "11",
                "elsewhere",
                &[
                    started("council-a", 900),
                    started("council-b", 600),
                    started("judge-a", 500).replace("council", "judge"),
                ],
            ),
            // By its branch, the same council again in another record,
            // once though this record has it start a second apart, and one
            // only this record holds.
            record(
                "local-range",
                CORE,
                "origin/main..here/eleven",
                "elsewhere",
                &[started("council-b", 601), started("council-c", 300)],
            ),
            // By its tree, at a commit: six rounds, past the ruling's five.
            record(
                "local-range",
                CORE,
                "origin/main..0123456789abcdef0123456789abcdef01234567",
                "worktree-github-Jitsusama-core.nix-here-twelve",
                &six,
            ),
            // A round after its merge, one long before, and another
            // repository's change by the same number count for none.
            record(
                "github",
                CORE,
                "13",
                "elsewhere",
                &[
                    started("council-late", 60),
                    started("council-old", BEFORE + 600),
                ],
            ),
            record(
                "github",
                "github:Jitsusama/yonder",
                "14",
                "elsewhere",
                &[started("council-yonder", 600)],
            ),
        ];
        let all = rounds(
            &[Main {
                repo: CORE,
                log: &log,
                moved: &|_, _| None,
            }],
            &kept(&records),
            &Records::default(),
            &Records {
                runs: Vec::new(),
                trouble: vec!["can't be listed".to_owned()],
            },
            || panic!("asked who landed a merge though none is filed"),
            NOW,
            "ORCH",
        );
        let m = &all[0];
        assert_eq!(m.key, KEY);
        assert_eq!(m.target, Some(3.0), "WCJQSG's target");
        // #14's only record is another repository's, so it has none; the
        // two reverts are no change of their own.
        assert_eq!(
            m.says,
            "median council rounds per change merged in the last day, of 3 with a review \
             record, 1 with none, no fixes record read"
        );
        // 0, 3 and 6.
        assert_eq!(m.now, 3.0, "rounds of #11 to #13");
        // No fixes record was read, so what #12's rounds caught is unknown
        // and nothing is filed on it.
        assert_eq!(m.behind, ["core.nix#12: 6 rounds, what they caught unread"]);
        assert_eq!(all.len(), 1, "#12 filed though its fixes went unread");
    }

    /// The harness's record of the fixes for findings, each by the council
    /// that raised it and how it ended, `None` while it is still queued. An
    /// ending of two words is its kind and the commit it names.
    fn fixes(each: &[(&str, &str, Option<&str>)]) -> String {
        let fixes: Vec<serde_json::Value> = each
            .iter()
            .map(|(run, subject, outcome)| {
                let mut fix = serde_json::json!({"subject": {"finding": {"subject": subject,
                    "origin": {"runId": run}}}});
                if let Some(ending) = outcome {
                    fix["outcome"] = match ending.split_once(' ') {
                        Some((kind, commit)) => {
                            serde_json::json!({ "kind": kind, "commit": commit })
                        }
                        None => serde_json::json!({ "kind": ending }),
                    };
                }
                fix
            })
            .collect();
        serde_json::json!({ "fixes": fixes }).to_string()
    }

    /// Whether each change changed after a round read the head it names:
    /// #23 did after its sixth and the fix it made, #24 did after its sixth
    /// but not after the fix it made, #26 merged what its seventh read, and
    /// git can't read #25. A round that only committed fixes is never asked.
    fn moved(merge: &str, witness: &str) -> Option<bool> {
        match (merge, witness) {
            ("cccc", "c-read" | "c-made") | ("dddd", "d-read") => Some(true),
            ("dddd", "d-made") | ("ffff", "f-merged") => Some(false),
            (_, "f-fixed") => panic!("asked git of a round that queued nothing"),
            _ => None,
        }
    }

    /// The head each round past five read, where its record names one;
    /// #23's seventh names none, as records from before witnesses don't.
    fn witness(id: &str) -> Option<&'static str> {
        match id {
            "council-c-1" => Some("c-read"),
            "council-d-1" => Some("d-read"),
            "council-e-1" => Some("e-read"),
            "council-f-0" => Some("f-merged"),
            "council-f-1" => Some("f-fixed"),
            _ => None,
        }
    }

    /// Seven rounds on `change`, a minute apart, the sixth and seventh past
    /// five. Their ids count down as time goes on, so a round is taken as
    /// past five by when it started, not by its id: council-x-1 and
    /// council-x-0 are the sixth and seventh.
    fn seven(change: &str) -> Vec<String> {
        (0..7)
            .map(|n| {
                let id = format!("council-{change}-{}", 6 - n);
                let run = started(&id, 3600 - 60 * n);
                match witness(&id) {
                    Some(read) => {
                        run.replace(r#""round""#, &format!(r#""witness": "{read}", "round""#))
                    }
                    None => run,
                }
            })
            .collect()
    }

    #[test]
    fn a_merge_past_five_says_what_its_later_rounds_caught_or_goes_to_its_owner() {
        let log = format!(
            "aaaa {} Merge pull request #21 from Jitsusama/here/a\n\
             bbbb {} Merge pull request #22 from Jitsusama/here/b\n\
             cccc {} Merge pull request #23 from Jitsusama/here/c\n\
             dddd {} Merge pull request #24 from Jitsusama/here/d\n\
             eeee {} Merge pull request #25 from Jitsusama/here/e\n\
             ffff {} Merge pull request #26 from Jitsusama/here/f\n",
            NOW - 60,
            NOW - 120,
            NOW - 180,
            NOW - 240,
            NOW - 300,
            NOW - 360
        );
        let records: Vec<String> = ["21", "22", "23", "24", "25", "26"]
            .iter()
            .zip(["a", "b", "c", "d", "e", "f"])
            .map(|(number, change)| {
                let mut runs = seven(change);
                // A judge that consolidated #23's seventh.
                if change == "c" {
                    runs.push(started("judge-c", 30).replace(
                        r#""round": "council""#,
                        r#""round": "judge", "basis": "council-c-0""#,
                    ));
                }
                record("github", CORE, number, "elsewhere", &runs)
            })
            .collect();
        // #21's fifth round fixed one, which isn't past five, and its sixth's
        // fix ended in a way the record doesn't name; #23's seventh caught
        // two, one through its judge, and its sixth made one and queued one,
        // made before the merge since the change moved on after both, and
        // its seventh one whose round names no head, unread; #22's sixth was
        // only answered and its seventh's fix skipped; #24's sixth made one
        // and queued one the change didn't move on from, a follow-up, and its
        // seventh one unread; #25's sixth queued two whose merge git can't
        // read, unread, so it files nothing; #26's sixth fixed one and its
        // seventh queued two follow-ups.
        let fixed = [fixes(&[
            ("council-a-2", "in the fifth", Some("committed")),
            ("judge-c", "a test that never failed", Some("committed")),
            ("council-c-0", "a second", Some("committed")),
            ("council-c-1", "queued", None),
            ("council-c-1", "made", Some("committed c-made")),
            ("council-b-1", "answered", Some("answered")),
            ("council-b-0", "skipped", Some("skipped")),
            ("council-a-1", "unnamed", Some("dropped")),
            ("council-d-1", "queued alone", None),
            ("council-d-1", "made first", Some("committed d-made")),
            ("council-d-0", "unwitnessed too", None),
            ("council-e-1", "one queued", None),
            ("council-e-1", "two queued", None),
            ("council-c-0", "unwitnessed", None),
            ("council-f-1", "fixed", Some("committed")),
            ("council-f-0", "a follow-up", None),
            ("council-f-0", "a second follow-up", None),
        ])];
        // Each ask of git may fetch, so #25's sixth, queuing two, asks once.
        let asked = std::cell::Cell::new(0);
        let counted = |merge: &str, witness: &str| {
            asked.set(asked.get() + usize::from(witness == "e-read"));
            moved(merge, witness)
        };
        let all = rounds(
            &[Main {
                repo: CORE,
                log: &log,
                moved: &counted,
            }],
            &kept(&records),
            &Records::default(),
            &kept(&fixed),
            || BTreeMap::from([("core.nix#22".to_owned(), "B8RBNW".to_owned())]),
            NOW,
            "ORCH",
        );
        assert_eq!(
            all[0].behind,
            [
                "core.nix#21: 7 rounds, those past five caught nothing",
                "core.nix#22: 7 rounds, those past five caught nothing",
                "core.nix#23: 7 rounds, past five caught queued and 3 more, 1 queued fix unread",
                "core.nix#24: 7 rounds, past five caught made first, 1 queued as a follow-up, \
                 1 queued fix unread",
                "core.nix#25: 7 rounds, those past five caught nothing, 2 queued fixes unread",
                "core.nix#26: 7 rounds, past five caught fixed, 2 queued as follow-ups",
            ],
            "a fix queued before the merge wasn't counted as caught, or a follow-up, an \
             unread fix or an outcome the record doesn't name was"
        );
        let fruitless: Vec<(&str, &str, f64)> = all[1..]
            .iter()
            .map(|m| (m.key.as_str(), m.owner.as_str(), m.now))
            .collect();
        assert_eq!(
            fruitless,
            [
                ("rounds-past-five-fixed-nothing:core.nix#21", "ORCH", 7.0),
                ("rounds-past-five-fixed-nothing:core.nix#22", "B8RBNW", 7.0),
            ],
            "a merge whose rounds past five caught nothing goes to who landed it"
        );
        assert!(
            all[1..].iter().all(|m| m.past().is_some()),
            "each is past its target of five, so it's filed"
        );
        assert_eq!(
            asked.get(),
            1,
            "git was asked for each queued fix, not once a round"
        );
    }

    #[test]
    fn records_that_cant_be_read_say_so_and_ones_with_no_round_are_quiet() {
        let log = format!(
            "aaaa {} Merge pull request #11 from Jitsusama/here\n",
            NOW - 60
        );
        let mains = [Main {
            repo: CORE,
            log: &log,
            moved: &|_, _| None,
        }];
        let unread = Records {
            runs: Vec::new(),
            trouble: vec!["can't be listed".to_owned()],
        };
        let quiet = Records::default();
        let all = rounds(&mains, &unread, &quiet, &quiet, BTreeMap::new, NOW, "ORCH");
        assert!(
            all[0].says.ends_with(
                "of 0 with a review record, 1 with none, this machine's review \
                 records unread, too few with a record to judge the day by"
            ) && !read_whole(&all[0])
                && !too_few(&all[0])
                && all[0].target.is_none(),
            "{}",
            all[0].says
        );
        let all = rounds(&mains, &quiet, &quiet, &quiet, BTreeMap::new, NOW, "ORCH");
        assert!(
            all[0].says.ends_with(
                "of 0 with a review record, 1 with none, too few with a record to judge the \
                 day by"
            ) && read_whole(&all[0])
                && too_few(&all[0]),
            "a day with no round here or in a mirror read as unread: {}",
            all[0].says
        );
    }

    /// The median of the few merges the matching saw says nothing of a
    /// day whose others have no record, so it is judged only once one in
    /// ten has one; a day nothing merged in is judged, and quiet.
    #[test]
    fn a_day_with_a_record_for_under_a_tenth_of_its_merges_is_unjudged() {
        let recorded = |n: usize| {
            record(
                "github",
                CORE,
                &n.to_string(),
                &format!("change-{n}"),
                &[
                    started(&format!("a-{n}"), 600),
                    started(&format!("b-{n}"), 500),
                    started(&format!("c-{n}"), 400),
                    started(&format!("d-{n}"), 300),
                ],
            )
        };
        let day = |merges: usize, records: &[String]| {
            let log = (0..merges).fold(String::new(), |mut log, n| {
                let at = NOW - 60;
                writeln!(
                    log,
                    "aaaa{n} {at} Merge pull request #{n} from Jitsusama/change-{n}"
                )
                .expect("a string takes a line");
                log
            });
            let mains = [Main {
                repo: CORE,
                log: &log,
                moved: &|_, _| None,
            }];
            let (records, quiet) = (kept(records), Records::default());
            rounds(&mains, &records, &quiet, &quiet, BTreeMap::new, NOW, "O")
        };
        let alone = |mut all: Vec<Measure>| {
            assert_eq!(all.len(), 1, "a merge within five rounds was filed");
            all.remove(0)
        };
        let two: Vec<String> = (0..2).map(recorded).collect();
        let (few, enough, none) = (
            alone(day(21, &two)),
            alone(day(20, &two)),
            alone(day(0, &[])),
        );
        assert_eq!(
            (few.target, few.past(), too_few(&few) && !too_few(&enough)),
            (None, None, true),
            "two of twenty-one merges with a record, at four rounds each, were judged: {}",
            few.says
        );
        assert_eq!(
            (
                enough.target,
                enough.past().is_some(),
                enough.says.contains(TOO_FEW)
            ),
            (Some(TARGET), true, false),
            "two of twenty with a record weren't judged by their four rounds: {}",
            enough.says
        );
        assert_eq!(
            (none.target, none.says.contains(TOO_FEW)),
            (Some(TARGET), false),
            "a day nothing merged in was said too few to judge: {}",
            none.says
        );
        // A merge's rounds are its own: seven on one of twenty-one, the
        // rest with no record, are filed though the median is unjudged.
        let thin = day(
            21,
            &[record("github", CORE, "0", "change-0", &seven("thin"))],
        );
        assert!(
            thin.len() == 2
                && too_few(&thin[0])
                && thin[1].key == format!("{FRUITLESS}core.nix#0")
                && thin[1].past().is_some(),
            "a merge of seven rounds that caught nothing, on a day too thin to judge, \
             wasn't filed as its own: {thin:?}"
        );
    }

    /// One reviewer's outcome as the harness writes it, with `rest`: as
    /// merge-net's own tests read them, a finished one names its answer's
    /// file, a stop is an object naming its limit, and a failure a string.
    fn outcome(rest: &str) -> String {
        format!(r#"{{"participantId": "one", "findingIds": []{rest}}}"#)
    }

    /// What a finished outcome carries.
    const FINISHED: &str = r#", "answerPath": "/answers/one.md""#;

    /// What a council's run carries.
    const COUNCIL: &str = r#", "round": "council""#;

    /// Whether a run holding `outcomes`, with `rest` beside them, counts.
    fn counted(outcomes: &[String], rest: &str) -> bool {
        let text = format!(
            r#"{{"startedAt": "2026-11-23T07:00:00Z", "outcomes": [{}]{rest}}}"#,
            outcomes.join(", ")
        );
        answered(&serde_json::from_str(&text).expect("a run the test writes"))
    }

    #[test]
    fn only_a_collected_council_or_stack_round_counts() {
        let finished = [outcome(FINISHED)];
        for (rest, counts, why) in [
            (COUNCIL, true, "a council a reviewer finished didn't count"),
            (
                r#", "round": "stack""#,
                true,
                "a stack's round didn't count",
            ),
            (r#", "round": "judge""#, false, "a judge counted as a round"),
            ("", false, "a run naming no kind of round counted"),
            (
                r#", "round": "council", "open": true"#,
                false,
                "an open round counted",
            ),
            (
                r#", "round": "council", "closed": true"#,
                false,
                "a closed round counted",
            ),
            (
                r#", "round": "council", "unpinned": "main""#,
                false,
                "a round that read no pinned commit counted",
            ),
        ] {
            assert_eq!(counted(&finished, rest), counts, "{why}");
        }
    }

    #[test]
    fn a_round_counts_once_one_reviewer_answered() {
        let cancelled =
            outcome(r#", "stopped": {"limit": "cancelled", "detail": "asked to stop"}"#);
        let cases = [
            (
                vec![outcome(FINISHED)],
                true,
                "a reviewer that finished didn't answer",
            ),
            (
                vec![outcome("")],
                false,
                "an outcome with no sign of an answer counted",
            ),
            (
                vec![outcome(r#", "answerPath": "/a.md", "failure": "the wall""#)],
                false,
                "a failure answered",
            ),
            (
                vec![outcome(r#", "answerPath": "/a.md", "failure": null"#)],
                false,
                "a failure written null answered",
            ),
            (vec![], false, "a round with no outcome counted"),
            (
                vec![cancelled.clone()],
                false,
                "a cancel filing nothing answered",
            ),
            (
                vec![outcome(r#", "stopped": {"limit": "soft-deadline"}"#)],
                false,
                "a reviewer stopped at its wall with nothing filed answered",
            ),
            (
                vec![cancelled.replace("[]", "[7]")],
                true,
                "a finding filed before a cancel didn't count",
            ),
            (
                vec![
                    cancelled,
                    outcome(r#", "answerPath": "/a.md", "stopped": null"#),
                ],
                false,
                "a stop written null, filing nothing, answered",
            ),
            (
                vec![outcome(r#", "stopped": true"#)],
                false,
                "a stop written as true, filing nothing, answered",
            ),
        ];
        for (outcomes, counts, why) in cases {
            assert_eq!(counted(&outcomes, COUNCIL), counts, "{why}: {outcomes:?}");
        }
    }

    #[test]
    fn rounds_elsewhere_count_once_and_only_those_with_no_fix_here_go_unread() {
        let log = format!(
            "aaaa {} Merge pull request #33 from Jitsusama/here/c\n\
             dddd {} Merge pull request #34 from Jitsusama/here/d\n\
             bbbb {} Merge pull request #32 from Jitsusama/here/b\n\
             eeee {} Merge pull request #35 from Jitsusama/here/e\n\
             ffff {} Merge pull request #36 from Jitsusama/here/f\n",
            NOW - 60,
            NOW - 90,
            NOW - 120,
            NOW - 150,
            NOW - 180
        );
        let runs = |change: &str, each: std::ops::Range<i64>| -> Vec<String> {
            each.map(|n| started(&format!("council-{change}-{n}"), 3600 - 60 * n))
                .collect()
        };
        let on = |number: &str, runs: &[String]| record("github", CORE, number, "elsewhere", runs);
        // #34's six rounds, and one whose reviewer was cancelled having
        // filed nothing, which isn't a round.
        let mut d = runs("d", 0..6);
        d.push(started("council-d-cancelled", 3000).replace(
            r#""answerPath": "/answers/one.md""#,
            r#""findingIds": [], "stopped": {"limit": "cancelled"}"#,
        ));
        let ours = [
            on("32", &runs("b", 0..6)),
            on("33", &runs("c", 0..5)),
            on("34", &d),
            on("35", &runs("e", 0..6)),
            on("36", &runs("f", 0..6)),
        ];
        // The Mac holds #32's sixth too, which is read here and counts
        // once, its seventh and eighth, and its ninth, whose fix is kept
        // here; #33's sixth; #35's seventh; and #36's seventh and eighth.
        let theirs = kept(&[
            on("32", &runs("b", 5..9)),
            on("33", &runs("c", 5..6)),
            on("35", &runs("e", 6..7)),
            on("36", &runs("f", 6..8)),
        ]);
        let fixed = kept(&[fixes(&[("council-b-8", "in the ninth", Some("committed"))])]);
        let ours = kept(&ours);
        let mains = [Main {
            repo: CORE,
            log: &log,
            moved: &|_, _| None,
        }];
        let landed = || BTreeMap::from([("core.nix#34".to_owned(), "LANDER".to_owned())]);
        let all = rounds(&mains, &ours, &theirs, &fixed, landed, NOW, "ORCH");
        assert!(
            (all[0].now - 7.0).abs() < f64::EPSILON,
            "the median of #32's 9, #33's 6, #34's 6, #35's 7 and #36's 8: {}",
            all[0].now
        );
        assert_eq!(
            all[0].behind,
            [
                concat!(
                    "core.nix#32: 9 rounds, past five caught in the ninth, ",
                    "3 rounds past five run on another machine, what 2 of them caught unread"
                ),
                concat!(
                    "core.nix#36: 8 rounds, those past five caught nothing here, ",
                    "2 rounds past five run on another machine, what they caught unread"
                ),
                concat!(
                    "core.nix#35: 7 rounds, those past five caught nothing here, ",
                    "1 round past five run on another machine, what it caught unread"
                ),
                "core.nix#33: 6 rounds, those past five run on another machine, unread",
                "core.nix#34: 6 rounds, those past five caught nothing",
            ],
            "a round held here too was read as away, one away with its fix here went uncounted, \
             or a cancel counted"
        );
        let owed: Vec<(&str, &str)> = all[1..]
            .iter()
            .map(|m| (m.key.as_str(), m.owner.as_str()))
            .collect();
        assert_eq!(
            owed,
            [("rounds-past-five-fixed-nothing:core.nix#34", "LANDER")],
            "a merge was filed though its late rounds ran elsewhere or caught something"
        );
        // #34 is filed with every record read, so each one unread, alone,
        // is what keeps it from being filed.
        for (said, unread) in [(NO_RUNS, 0), (NO_MIRROR, 1), (NO_FIXES, 2)] {
            let mut each = [kept(&ours.runs), kept(&theirs.runs), kept(&fixed.runs)];
            each[unread].trouble.push("can't be listed".to_owned());
            let [local, mirrored, kept_fixes] = each;
            let all = rounds(&mains, &local, &mirrored, &kept_fixes, landed, NOW, "ORCH");
            let unsaid = [NO_RUNS, NO_MIRROR, NO_FIXES]
                .iter()
                .filter(|no| **no != said)
                .all(|no| !all[0].says.contains(no));
            assert!(
                all.len() == 1 && !read_whole(&all[0]) && all[0].says.contains(said) && unsaid,
                "a merge was filed, its drag closed, or records read were said unread: {}",
                all[0].says
            );
        }
    }

    #[test]
    fn this_machines_copy_of_a_round_wins_and_a_record_naming_no_change_is_said() {
        let log = format!(
            "dddd {} Merge pull request #24 from Jitsusama/here/d\n",
            NOW - 60
        );
        let mains = [Main {
            repo: CORE,
            log: &log,
            moved: &moved,
        }];
        // Here #24's sixth read the head its change moved on from, so its
        // queued fix was made before the merge; the mirror's copy of the
        // same round names a head the change merged as it was.
        let here = record("github", CORE, "24", "elsewhere", &seven("d"));
        let there = here.replace(r#""witness": "d-read""#, r#""witness": "d-made""#);
        assert_ne!(here, there, "the mirror's copy names another head");
        let fixed = kept(&[fixes(&[("council-d-1", "queued alone", None)])]);
        let said = |local: &str, mirrored: &str| {
            let local = kept(&[local.to_owned()]);
            let mirrored = kept(&[mirrored.to_owned()]);
            let all = rounds(
                &mains,
                &local,
                &mirrored,
                &fixed,
                BTreeMap::new,
                NOW,
                "ORCH",
            );
            all[0].behind.clone()
        };
        assert_eq!(
            said(&here, &there),
            ["core.nix#24: 7 rounds, past five caught queued alone"],
            "a mirror's copy of a round held here too was read over this machine's"
        );
        assert_ne!(
            said(&there, &here),
            said(&here, &there),
            "which copy won made no difference, so the test proves nothing"
        );
        // With no fix recorded, #24's rounds past five caught nothing, so
        // a whole read files it; one beside a record naming no change
        // mustn't, as that record may hold what they caught.
        let caught_nothing = kept(&[]);
        let read = |records: &Records| {
            rounds(
                &mains,
                records,
                &kept(&[]),
                &caught_nothing,
                BTreeMap::new,
                NOW,
                "ORCH",
            )
        };
        assert_eq!(
            read(&kept(std::slice::from_ref(&here))).len(),
            2,
            "a whole read didn't file a merge whose rounds caught nothing, so the test proves \
             nothing"
        );
        let all = read(&kept(&[here, r#"{"runs": []}"#.to_owned()]));
        assert!(
            all.len() == 1 && all[0].says.contains(NO_RUNS),
            "a record naming no change was left out unsaid, or its merge filed: {}",
            all[0].says
        );
    }

    /// Records read whole, holding `runs`.
    fn kept(runs: &[String]) -> Records {
        Records {
            runs: runs.to_vec(),
            trouble: Vec::new(),
        }
    }
}
