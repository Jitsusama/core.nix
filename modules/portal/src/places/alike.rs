//! The zones a zone he misnamed most likely meant. A zone goes to the
//! node by its whole name, and one reached for by a path it doesn't
//! have (`//atoll/reef` for `//strait/reef`) names nothing: no place
//! is it, begins with it or holds it, so the list under the prompt
//! was empty, and the node refused it a while later in words that
//! knew the one zone ending as his did and didn't say it. He typed
//! such a name at the prompt twice on 11 December 2026.
//!
//! So where nothing matches a zone as he typed it, the zones that
//! end as his ends are listed in its place: one with his last two
//! steps first, then one with his last step, then one whose last
//! step begins with his, which is what lists them while he is still
//! typing it. Five at most: more is a list to read through and no
//! answer.
//!
//! Where none ends or begins as his does, one whose whole last step
//! his own holds is listed, the one under his step before it first:
//! `//strait/scm/modtidepool` listed nothing though
//! `//strait/scm/tidepool` stood beside it, as a name of that shape
//! did when he typed it on 14 December 2026. A step
//! of three letters or fewer is held by too much to be meant, and
//! one held is a guess beside one that ends as his does, so it is
//! listed with none of those.
//!
//! Only a zone is read so. A folder's path that matches no place may
//! be a folder all the same, and the places named like it are
//! nothing he asked for.
//!
//! A list is a help while he types and none once he has pressed
//! Return: the zone went as he typed it and the node refused it,
//! most of a minute on. So where one zone alone shares the most of
//! his last steps, and those are two or more, the work starts in
//! that zone and the line says which (`meant`). The node's own
//! command draws the same line, and one from before it did is asked
//! by the zone's own name, which every node takes.

/// How a zone's name begins.
const ZONE: &str = "//";

/// The most zones listed for one that names none.
const MOST: usize = 5;

/// The fewest letters of a zone's last step for the zone to be
/// listed where his last step only holds it.
const HELD_FROM: usize = 4;

/// The likeness of a zone listed because his last step holds its
/// own, under the step before his: one under another is one more.
const HELD: u8 = 3;

/// The fewest last steps one zone alone shares with a zone that
/// names none for work to start in it unasked. One step is a guess,
/// and a start in the wrong place costs more than a refusal that
/// names the right one.
const TAKEN_FROM: usize = 2;

/// A zone's last step and the step before it, empty where it has
/// none, and nothing for a name that is no zone's.
fn ends(name: &str) -> Option<(&str, &str)> {
    let path = name.strip_prefix(ZONE)?;
    let (before, last) = path.rsplit_once('/').unwrap_or(("", path));
    let before = before.rsplit('/').next().unwrap_or_default();
    Some((before, last))
}

/// The zones among `names` that end as the zone `typed` ends,
/// whatever their case, the likeliest first and in their own order
/// within each likeness; and where none ends or begins so, those
/// whose whole last step his holds. None where `typed` is no zone,
/// ends at a `/` or shares its last step with none.
pub(super) fn alike<'a>(names: impl Iterator<Item = &'a str>, typed: &str) -> Vec<&'a str> {
    let typed = typed.to_ascii_lowercase();
    let Some((before, last)) = ends(&typed).filter(|(_, last)| !last.is_empty()) else {
        return Vec::new();
    };
    let mut found: Vec<(u8, &str)> = Vec::new();
    for name in names {
        let lower = name.to_ascii_lowercase();
        let Some((theirs_before, theirs)) = ends(&lower) else {
            continue;
        };
        let likeness = match (theirs == last, theirs.starts_with(last)) {
            (true, _) if !before.is_empty() && theirs_before == before => 0,
            (true, _) => 1,
            (false, true) => 2,
            (false, false) if theirs.len() >= HELD_FROM && last.contains(theirs) => {
                HELD + u8::from(theirs_before != before)
            }
            (false, false) => continue,
        };
        found.push((likeness, name));
    }
    found.sort_by_key(|(likeness, _)| *likeness);
    if found.first().is_some_and(|(likeness, _)| *likeness < HELD) {
        found.retain(|(likeness, _)| *likeness < HELD);
    }
    found.truncate(MOST);
    found.into_iter().map(|(_, name)| name).collect()
}

/// The zone among `names` that the zone `typed`, which names none,
/// is taken for: the one alone that shares the most of its last
/// steps, whatever their case, where those are `TAKEN_FROM` or
/// more. None where two share as many or `typed` is no zone, and
/// none for one that ends at a `/`, which shares no step.
pub(super) fn meant<'a>(names: impl Iterator<Item = &'a str>, typed: &str) -> Option<&'a str> {
    let path = typed.strip_prefix(ZONE)?;
    let shared = |theirs: &str| {
        let steps = theirs.rsplit('/').zip(path.rsplit('/'));
        let same = |(theirs, his): &(&str, &str)| theirs.eq_ignore_ascii_case(his);
        steps.take_while(same).count()
    };
    let (mut most, mut alone) = (0, None);
    for name in names {
        let Some(theirs) = name.strip_prefix(ZONE) else {
            continue;
        };
        let steps = shared(theirs);
        if steps == most {
            alone = None;
        } else if steps > most {
            (most, alone) = (steps, Some(name));
        }
    }
    alone.filter(|_| most >= TAKEN_FROM)
}

#[cfg(test)]
mod tests {
    use super::{alike, meant};

    const ZONES: [&str; 9] = [
        "~/src/kelp",
        "//strait/reef",
        "//atoll/core/kelp",
        "//atoll/tide/kelp",
        "//strait/core/kelp",
        "//strait/kelpie",
        "//atoll/Kelp",
        "//shore/kelp",
        "//deep/kelp",
    ];

    fn like(typed: &str) -> Vec<&'static str> {
        alike(ZONES.into_iter(), typed)
    }

    #[test]
    fn a_zone_misnamed_lists_the_zones_that_end_as_it_ends_the_likeliest_first() {
        // The one zone with his last step, whatever led him to it.
        assert_eq!(like("//atoll/reef"), ["//strait/reef"]);
        assert_eq!(like("//REEF"), ["//strait/reef"]);
        // His last two steps before his last alone, each in the
        // list's own order, and no checkout among them.
        let ended = [
            "//atoll/core/kelp",
            "//strait/core/kelp",
            "//atoll/tide/kelp",
            "//atoll/Kelp",
            "//shore/kelp",
        ];
        assert_eq!(like("//shoal/core/kelp"), ended);
        // While he is still typing the step, those that begin with
        // it, after any that are it.
        assert_eq!(like("//shoal/ree"), ["//strait/reef"]);
        let begun = like("//x/kelp");
        assert_eq!(begun.len(), 5, "more than five listed: {begun:?}");
        assert!(
            !begun.contains(&"//strait/kelpie"),
            "one begun before one whole"
        );
        assert_eq!(like("//x/kelpi"), ["//strait/kelpie"]);
    }

    #[test]
    fn a_zone_misnamed_is_taken_for_the_one_zone_that_shares_two_last_steps_or_more() {
        let zones = [
            "~/src/core/kelp",
            "//strait/reef",
            "//atoll/core/kelp",
            "//strait/shoal/core/kelp",
            "//atoll/tide/pool",
            "//deep/tide/pool",
        ];
        let taken = |typed: &str| meant(zones.into_iter(), typed);
        // One zone alone ends in his last two steps, whatever case
        // he typed them in.
        assert_eq!(taken("//shore/strait/reef"), Some(zones[1]));
        assert_eq!(taken("//Shore/Strait/Reef"), Some(zones[1]));
        // One that shares three of his steps before one with two,
        // and no checkout is counted among them.
        assert_eq!(taken("//x/shoal/core/kelp"), Some(zones[3]));
        assert_eq!(taken("//src/core/kelp"), None);
        // Two that share as many are his to choose between.
        assert_eq!(taken("//x/core/kelp"), None);
        assert_eq!(taken("//shore/tide/pool"), None);
        // His last step alone is a guess, and a `/` ends none.
        assert_eq!(taken("//atoll/reef"), None);
        assert_eq!(taken("//reef"), None);
        assert_eq!(taken("//x/shoal/core/kelp/"), None);
        // What is no zone is never taken for one.
        assert_eq!(taken("~/src/shoal/core/kelp"), None);
        assert_eq!(taken("/x/shoal/core/kelp"), None);
        assert_eq!(taken(""), None);
    }

    #[test]
    fn a_zone_whose_last_step_holds_a_zone_s_whole_lists_it_where_none_ends_as_it_does() {
        let zones = [
            "//strait/scm/tidepool",
            "//atoll/tools/tidepool",
            "//strait/scm/tidepool-machines/desk",
            "//strait/scm/git",
            "//strait/reef",
        ];
        let like = |typed: &str| alike(zones.into_iter(), typed);
        // A step with letters before a zone's own, or after it: the
        // one under his own step before first.
        let held = ["//strait/scm/tidepool", "//atoll/tools/tidepool"];
        assert_eq!(like("//strait/scm/modtidepool"), held, "letters before");
        let other = ["//atoll/tools/tidepool", "//strait/scm/tidepool"];
        assert_eq!(like("//atoll/tools/TidePools"), other, "letters after");
        // One that holds no zone's step whole lists none, and where
        // one begins as his does, none held is listed with it.
        assert_eq!(like("//x/idepool"), [""; 0], "one that holds none whole");
        let begun = alike(ZONES.into_iter(), "//x/kelpi");
        assert_eq!(begun, ["//strait/kelpie"], "one begun, and kelp held");
        // A step of four letters is held, and one of three is held
        // by too much to mean it.
        assert_eq!(like("//x/coldreef"), ["//strait/reef"], "reef, held");
        assert_eq!(like("//strait/scm/legit"), [""; 0], "git, held in legit");
    }

    #[test]
    fn nothing_is_listed_for_what_is_no_zone_or_ends_as_none_does() {
        // A folder's path and a checkout's name are no zone.
        assert_eq!(like("/home/joel/kelp"), [""; 0]);
        assert_eq!(like("~/src/reef"), [""; 0]);
        assert_eq!(like("kelp"), [""; 0]);
        // A step not yet begun, and one no zone ends with or holds
        // only inside it.
        assert_eq!(like("//atoll/"), [""; 0]);
        assert_eq!(like("//"), [""; 0]);
        assert_eq!(like("//atoll/pool"), [""; 0]);
        assert_eq!(like("//atoll/elp"), [""; 0]);
    }
}
