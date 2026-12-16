//! Which cache the reviver counts as idle by the lists the kernel ranks
//! pages by (`src/lists.rs`): the inactive alone under the generations,
//! the active with it under the older lists, for the jobs slice's own
//! count, each group's and each group's inside it, with the figures the
//! jobs slice read on 15 December 2026, in MiB: 3,247 inactive, 3,503
//! active, 327 mapped.

use super::cache::{MIB, telling};
use super::wide::{bare, cache, floors, group, loose, made, meets};
use super::*;
use crate::revive::asks::idle;

/// A `memory.stat` that counts `inactive` units of inactive cache,
/// `active` of active and `mapped` mapped, each unit `unit` bytes,
/// none of it dirty or being written back.
fn ranked(inactive: u64, active: u64, mapped: u64, unit: u64) -> String {
    format!(
        "anon 1\nfile {}\nfile_mapped {}\nfile_dirty 0\nfile_writeback 0\n\
         inactive_file {}\nactive_file {}\n",
        (inactive + active) * unit,
        mapped * unit,
        inactive * unit,
        active * unit
    )
}

#[test]
fn under_the_older_lists_idle_cache_is_the_active_with_the_inactive_less_the_mapped() {
    let jobs = ranked(3247, 3503, 327, MIB);
    assert_eq!(
        idle(&jobs, Lists::Generations),
        Ok(2920 * MIB),
        "under the generations the inactive alone is counted, less the mapped"
    );
    assert_eq!(
        idle(&jobs, Lists::Older),
        Ok(6423 * MIB),
        "under the older lists the active cache wasn't counted with the inactive"
    );
    let written = jobs
        .replace("file_dirty 0", "file_dirty 23")
        .replace("file_writeback 0", "file_writeback 400");
    assert_eq!(
        idle(&written, Lists::Older),
        Ok(6423 * MIB - 423),
        "the dirty and the being written back come off the two lists' count too"
    );
    let unnamed = jobs.replace("\nactive_file", "\nother");
    assert_eq!(
        idle(&unnamed, Lists::Older),
        Err("its memory.stat names no active_file".to_owned()),
        "a memory.stat with no active_file was counted under the older lists as if it had one"
    );
    assert_eq!(
        idle(&unnamed, Lists::Generations),
        Ok(2920 * MIB),
        "a memory.stat with no active_file wasn't counted under the generations, which \
         count none of it"
    );
}

#[test]
fn the_jobs_slices_own_count_is_by_the_lists_the_reviver_is_told() {
    // In KiB for MiB, so that either count is under what one ask is for
    // and the ask's own words say which count sized it.
    const KIB: u64 = 1 << 10;
    for (name, lists, idle) in [
        ("untold", None, 2920 * KIB),
        ("generations", Some(Lists::Generations), 2920 * KIB),
        ("older", Some(Lists::Older), 6423 * KIB),
    ] {
        let (own, reviver, told) = telling(&format!("lists-{name}"), Vec::new());
        fs::write(own.0.join("memory.stat"), ranked(3247, 3503, 327, KIB)).unwrap();
        let mut reviver = match lists {
            Some(lists) => reviver.counting(lists),
            None => reviver,
        };
        assert!(
            reviver.step(&laptop(23_044, 1), Instant::now()),
            "asked at once"
        );
        assert_eq!(
            told.lock().unwrap().first(),
            Some(&format!("{idle} swappiness=0")),
            "a reviver told {lists:?} asked the jobs slice for other than the idle cache \
             that count gives"
        );
    }
}

#[test]
fn a_groups_idle_cache_is_counted_by_the_lists_the_reviver_is_told_whichever_is_told_first() {
    type Make = fn(Reviver) -> Reviver;
    let cases: [(&str, Make, u64); 4] = [
        ("untold", |reviver| reviver.wide(), 2920),
        (
            "generations",
            |reviver| reviver.wide().counting(Lists::Generations),
            2920,
        ),
        (
            "older-after",
            |reviver| reviver.wide().counting(Lists::Older),
            6423,
        ),
        (
            "older-before",
            |reviver| reviver.counting(Lists::Older).wide(),
            6423,
        ),
    ];
    // As a group beside the jobs slice, in KiB for MiB, so that either
    // count is under what one ask is for.
    const KIB: u64 = 1 << 10;
    for (name, make, idle) in cases {
        let own = bare(&format!("lists-{name}"));
        let agents = own.0.join("agents.slice");
        loose(&agents, 0);
        floors(&agents, 8 * WHOLE, "0", "0");
        fs::write(agents.join("memory.stat"), ranked(3247, 3503, 327, KIB)).unwrap();
        let jobs = own.0.join("jobs.slice");
        loose(&jobs, 0);
        fs::write(jobs.join("memory.stat"), ranked(0, 0, 0, KIB)).unwrap();
        let (mut reviver, heard) = made(&own.0, meets(), make);
        assert!(
            reviver.step(&laptop(23_044, 1), Instant::now()),
            "asked at once"
        );
        assert_eq!(
            heard.lock().unwrap().first(),
            Some(&cache("agents.slice", idle * KIB)),
            "a reviver made as {name} asked a group for other than the idle cache its \
             count gives: {:?}",
            reviver.said
        );
    }
}

#[test]
fn a_floor_inside_a_group_keeps_what_the_older_lists_count_there_not_the_inactive_alone() {
    let own = bare("lists-inside");
    let agents = own.0.join("agents.slice");
    loose(&agents, 0);
    floors(&agents, 8 * WHOLE, "0", "0");
    // 300 MiB on the two lists, 100 MiB of it in the scope inside, all
    // of that on the active list and under the scope's own floor.
    fs::write(agents.join("memory.stat"), ranked(100, 200, 0, MIB)).unwrap();
    let scope = agents.join("kept.scope");
    group(&scope, 0, 100 * MIB, 100 * MIB);
    fs::write(scope.join("memory.stat"), ranked(0, 100, 0, MIB)).unwrap();
    let jobs = own.0.join("jobs.slice");
    loose(&jobs, 0);
    fs::write(jobs.join("memory.stat"), ranked(0, 0, 0, MIB)).unwrap();
    let (mut reviver, heard) = made(&own.0, meets(), |reviver| {
        reviver.wide().counting(Lists::Older)
    });
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        heard.lock().unwrap().first(),
        Some(&cache("agents.slice", 200 * MIB)),
        "the scope's 100 MiB of active cache under its floor wasn't left out of what its \
         group is asked for, as it would be were the scope counted by its inactive alone: {:?}",
        reviver.said
    );
}
