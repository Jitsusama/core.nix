//! One update, from an ask to its ending: refuse on a low battery or while
//! the machine is busy with something an update mustn't cut, fetch
//! main, check it descends from what the machine last switched to and is
//! signed by a key that counts, or is what its host names, fetch and check
//! each input that follows its own main, build it, switch, check the
//! machine is whole, and go back to the system it left if anything after
//! the switch's start fails. Busy is asked again before the switch, since a
//! call may start while the build runs. A switch that would restart a
//! daemon the config holds, restart an account's unit it holds, or change a
//! path it holds such as the kernel, is refused unless an asker granted it. A
//! switch the follower asked for waits, once built, while someone is at the
//! machine. With a boot check, a system whose kernel, initrd or kernel
//! parameters changed becomes what the machine boots only once it passes.
//! Each step is told as it starts. Long because these steps are one ordered
//! sequence over shared state, and each going back must see the switch it
//! undoes, so splitting them would scatter one update across files.

use crate::boot_default;
use crate::busy;
use crate::config::{Config, Kind};
use crate::elsewhere;
use crate::follows;
use crate::git::{self, Repo};
use crate::held;
use crate::hosted;
use crate::line::Line;
use crate::power::{self, Power};
use crate::run::{self, Failure};
use crate::system;
use std::fs;
use std::time::Duration;

/// How a refusal for a held daemon's restart or a held path's change
/// begins, so an asker that follows main can tell it from being busy and
/// stop until a person acts.
pub const NEEDS_HOLD: &str = "switching would change";

/// Where a refusal's words turn from what is so to what whoever asked
/// does next, so what the follower tells on a desktop stops there
/// (`crate::tell`): a notice has nowhere to do it, and the log keeps the
/// refusal whole. A wait for a hold's first, any other's second, which
/// every refusal of a system built elsewhere that says how to ask holds;
/// the cases under tests/ give each to a notice as the daemon said it.
pub const THEN_DOES: [&str; 2] = [", which waits for a hold", "; ask "];

/// How a refusal of a system built elsewhere for the system or the ask
/// itself opens (its key, its machine, its commits, what the ask names),
/// rather than for being busy, a pause, a hold, a held change or a system
/// no newer than what runs: no call or pause ending lifts it, so the
/// follower tells it once the machine has taken none for an hour
/// (`crate::tell::NOT_TAKEN_TOLD_AFTER`).
pub const NOT_TAKEN: &str = "the system built elsewhere isn't taken: ";

/// Why the machine boots what it booted before while a boot check runs,
/// kept first so a daemon cut off before the check ends still says it.
const UNCHECKED: &str = "the boot check didn't end, so the machine boots what it booted before";

/// Runs one update, telling `tell` each step as it starts, and gives its
/// ending. `following` says whether only the follower asked for it, which
/// may turn false as it runs, once a person asks too.
///
/// A grant made before it starts is its own, and no grant outlives it,
/// however it ends: one left by an ask refused as busy, or by a build that
/// held nothing, would otherwise let a later switch restart a held daemon
/// after the work it was held for went on.
pub fn update(config: &Config, following: &dyn Fn() -> bool, tell: &mut dyn FnMut(&Line)) -> Line {
    update_at(config, following, &follows::Followed::new(), tell)
}

/// Runs one update as `update` does, with each followed input `at` names
/// at that commit rather than its main's head (src/follows.rs says what
/// such a commit must be).
pub fn update_at(
    config: &Config,
    following: &dyn Fn() -> bool,
    at: &follows::Followed,
    tell: &mut dyn FnMut(&Line),
) -> Line {
    let granted = take_grant(config);
    if granted {
        run::granted();
    }
    let ending = if at.contains_key(SYSTEM) {
        switch_built(config, granted, following, at, tell)
    } else {
        run(config, granted, following, at, tell)
    };
    take_grant(config);
    if matches!(ending, Line::Done { .. } | Line::Unchanged { .. }) {
        let _ = fs::remove_file(config.behind_file());
    }
    still_boots(config, ending)
}

/// An ask at `head` that switched nothing, which `still_boots` says the
/// boot default of.
fn unchanged(head: String, followed: follows::Followed) -> Line {
    Line::Unchanged {
        commit: head,
        followed,
        boots: None,
    }
}

/// `ending`, when it switched nothing, with why the machine boots the
/// system it booted before, while the system that why was kept beside runs
/// unbooted, or that a boot since left it on another. Without it the
/// machine read as booting what it ran from the next ask on, though
/// nothing had moved its boot default. Main's system booted, or one of its
/// specialisations, is the why over, however its boot default moved; and
/// one switched to by hand, with no boot since, is a system the why
/// doesn't speak of.
fn still_boots(config: &Config, ending: Line) -> Line {
    let Line::Unchanged {
        commit,
        followed,
        boots: None,
    } = ending
    else {
        return ending;
    };
    let kept = fs::read_to_string(config.boots_file()).unwrap_or_default();
    let booted = fs::canonicalize(&config.booted).ok();
    let boots = kept
        .split_once('\n')
        .filter(|(_, why)| !why.is_empty())
        .and_then(|(system, why)| {
            let system = std::path::Path::new(system);
            if system::runs(config, system) {
                let checked = booted
                    .as_deref()
                    .is_some_and(|booted| system::is_or_specialises(booted, system));
                (!checked).then(|| why.to_owned())
            } else {
                (booted.is_some() && booted == system::current(config) && booted_since(config))
                    .then(|| format!("a boot left it on another system than main's, since {why}"))
            }
        });
    Line::Unchanged {
        commit,
        followed,
        boots,
    }
}

/// Whether the machine booted since its why was kept: the link to what it
/// booted, made at each boot, is newer than the why. A rollback by hand to
/// what it booted is no boot.
fn booted_since(config: &Config) -> bool {
    let made = |path: &std::path::Path| fs::symlink_metadata(path).and_then(|m| m.modified());
    match (made(&config.booted), made(&config.boots_file())) {
        (Ok(booted), Ok(kept)) => booted > kept,
        _ => false,
    }
}

/// Keeps `why` the machine boots what it booted before, beside `system`, the
/// one it runs instead, for the asks after this one that switch nothing.
/// One that can't be kept leaves those asks to say none, as every ask did
/// before a why was kept, so it is said on standard error and no further;
/// the one kept before it goes, so a check said unended isn't said so
/// once it has ended.
fn keep_boots(config: &Config, system: &std::path::Path, why: &str) {
    let file = config.boots_file();
    let new = file.with_extension("new");
    if let Err(e) = fs::write(&new, format!("{}\n{why}", system.display()))
        .and_then(|()| fs::rename(&new, &file))
    {
        eprintln!("{}: {e}", file.display());
        // A file that was never there is nothing left standing.
        let _ = fs::remove_file(&file);
    }
}

/// Whether `system` is the one the kept why speaks of, whose boot check
/// failed or never ended, so going back to it leaves the boot default be.
fn unchecked(config: &Config, system: &std::path::Path) -> bool {
    let kept = fs::read_to_string(config.boots_file()).unwrap_or_default();
    kept.split_once('\n').is_some_and(|(kept, _)| {
        fs::canonicalize(kept).is_ok_and(|kept| fs::canonicalize(system).is_ok_and(|s| s == kept))
    })
}

/// Ends the why kept by `keep_boots`, once the boot default has moved: a
/// boot check that passed, or a switch that needed none. A going back
/// leaves it, since it goes back to a system left unbooted without making
/// it the boot default (`system::go_back`).
fn booted_as_run(config: &Config) {
    // Nothing kept is nothing to end.
    let _ = fs::remove_file(config.boots_file());
}

/// Marks the machine behind main from the first build of a main it
/// doesn't run, keeping the mark from an earlier one that didn't get it on.
fn mark_behind(config: &Config) {
    let behind = config.behind_file();
    if !behind.exists() {
        let _ = fs::write(behind, "");
    }
}

/// Takes away the grant for held changes, saying whether there was one.
fn take_grant(config: &Config) -> bool {
    config
        .holds
        .as_ref()
        .is_some_and(|holds| fs::remove_file(&holds.given).is_ok())
}

fn run(
    config: &Config,
    granted: bool,
    following: &dyn Fn() -> bool,
    at: &follows::Followed,
    tell: &mut dyn FnMut(&Line),
) -> Line {
    let last = last(config);
    let (own, at) = own_commit(at);
    let at = &at;
    // Every judgement of the holds this update makes shares what it fetched.
    let mut copies = held::Copies::default();
    if let Some(why) = paused(config, following)
        .or_else(|| too_low(config))
        .or_else(|| busy::now(config))
    {
        return Line::Refused { commit: last, why };
    }
    // The ask that brings the grant a built switch waited for switches to
    // that one, rather than fetch main again and build what merged since:
    // on 8 November the morning switch started over three times for newer
    // heads while Joel waited.
    // One built with its inputs, or main itself, elsewhere than an ask
    // names isn't what that ask was for, and is let go once the ask
    // builds or ends at what runs. A plain ask names none, so it takes whatever
    // waits, even one built for an ask at a named commit: switching what
    // was built beats building newer, as for any waiting switch.
    if granted
        && let Some(waiting) = waited(config)
        && own.as_ref().is_none_or(|own| *own == waiting.commit)
        && at
            .iter()
            .all(|(name, commit)| waiting.followed.get(name) == Some(commit))
        && held::stops(config, &waiting.commit, &waiting.followed, &mut copies).is_none()
    {
        return switch_waiting(config, waiting, last, own, tell);
    }
    // Switching what waited for a grant builds nothing, so a check that
    // refuses the ask alone is asked only past it: the memory it reads may
    // be the waiting build's own. It's asked before the fetch, so a refused
    // ask costs a loaded machine nothing; the follower doesn't ask again
    // soon for heads the machine runs (`follow`).
    if let Some(why) = busy::at_the_ask(config, following) {
        return Line::Refused { commit: last, why };
    }
    tell(&Line::Fetching);
    let main = Repo::main(config);
    let pinned = pinned_head(config, &main, own.as_deref(), last.as_deref(), &mut copies);
    let (head, pinned) = match pinned {
        Ok(Ok(found)) => found,
        Ok(Err(why)) => return Line::Refused { commit: last, why },
        Err(failure) => return failed(last, failure),
    };
    // An unsigned main's lock is whoever pushed it, so a main that moved
    // is judged before its lock sends anything to be fetched or judged.
    let moved = last.as_deref() != Some(head.as_str());
    if moved && let Some(refused) = untrusted(config, &main, last.as_deref(), &head) {
        return refused;
    }
    let last_followed = follows::last(config);
    let followed = match follows::heads(config, &head, &last_followed, &waited_asks(config), at) {
        Ok(Ok(followed)) => followed,
        Ok(Err(why)) => return Line::Refused { commit: last, why },
        Err(failure) => return failed(last, failure),
    };
    if last.as_deref() == Some(head.as_str()) && followed == last_followed {
        call_off(config, own.as_deref(), at);
        return unchanged(head, followed);
    }
    if !moved && let Some(refused) = untrusted(config, &main, last.as_deref(), &head) {
        return refused;
    }
    if let Some(why) = held::stops(config, &head, &followed, &mut copies) {
        return refused_unless_stopped(last, why);
    }

    tell(&Line::Building {
        commit: head.clone(),
    });
    mark_behind(config);
    let flake = match &config.hosted {
        Some(hosted) => hosted::prepare(config, hosted, &head),
        None => Ok(git::flake(config, &head)),
    };
    let overrides = follows::overrides(config, &followed);
    let flake = match flake {
        Ok(flake) => flake,
        Err(failure) => return failed(last, failure),
    };
    let built = match system::build(config, &flake, &overrides) {
        Ok(built) => built,
        Err(failure) => return failed(last, failure),
    };
    // What was built stays in the store, so the next ask switches at once.
    if let Some(why) = busy::now(config) {
        return Line::Refused { commit: last, why };
    }
    if let Some(why) = held(config, &built, granted) {
        keep_waiting(config, &head, &followed, &built, pinned.as_deref());
        return Line::Refused { commit: last, why };
    }
    // Heads that moved without moving the system, such as a merge of
    // another machine's files, switch nothing, and so restart nothing a
    // switch would.
    if runs_wholly(config, &built) {
        if let Err(e) = ran_wholly(config, &head, &followed) {
            return failed(Some(head), e);
        }
        return unchanged(head, followed);
    }
    // A pause or hold asked while it built or waited, up to an hour, is
    // seen here, before anything switches.
    if let Some(why) = busy::quiet(config, following, &built, Duration::ZERO)
        .or_else(|| busy::now(config))
        .or_else(|| paused(config, following))
        .or_else(|| held::stops(config, &head, &followed, &mut copies))
    {
        return refused_unless_stopped(last, why);
    }

    tell(&Line::Switching {
        commit: head.clone(),
    });
    // A stop is taken only before this line is told, so one that came
    // while the build ended is seen here, before anything switches.
    if run::stopping() {
        return failed(last, Failure::new("the update was stopped"));
    }
    let built = system::Built {
        system: &built,
        flake: &flake,
        overrides: &overrides,
    };
    switch(config, &built, last, head, followed, pinned)
}

/// The name an ask pins the flake's own repository by, as Nix names a
/// flake's own source, rather than an input the machine follows.
pub const OWN: &str = "self";

/// The commit an ask pins the flake's own repository to, if it pins it,
/// and the followed inputs it names besides.
fn own_commit(at: &follows::Followed) -> (Option<String>, follows::Followed) {
    let mut followed = at.clone();
    let own = followed.remove(OWN);
    (own, followed)
}

/// The name an ask gives a system already built elsewhere by, its value a
/// store path rather than a commit.
pub const SYSTEM: &str = "system";

/// The name the follower's ask beside a `SYSTEM` gives the whole seconds
/// the command that brought the system held it before it was asked for,
/// on a check the follower's switch waits on a while at most
/// (`follow::HeldAtTheAsk`), so each such check's longest wait counts
/// them as waited (`busy::quiet`). A person's ask may not name it, and
/// it counts only while the follower alone asks: a person joining ends
/// that wait already. Nor is it part of what an ask must name to join
/// another.
pub const HELD_FOR: &str = "held";

/// Switches to a system built and signed elsewhere, rather than fetching
/// main and building it here. On 4 December a switch on a workstation
/// spent eleven minutes fetching and judging main before its build found
/// the system already copied down, and the person felt the load. The
/// system must be in the store, one this machine's kind can switch to and
/// signed by a public key `trusted_builders` names, as Nix verifies; that
/// it is main's build is the key holder's word (`crate::elsewhere`).
///
/// A signature doesn't age, and a key that signs each commit's system has
/// signed every older one, so the system must also say, in its own files,
/// that it is this machine's, which commit of main it was built from and
/// which commits of the followed inputs it was built with
/// (`elsewhere::says`). Those are judged as an ask pinning them is, on
/// main, signed where main is trusted by signature and descending from
/// what the machine last ran, and newer in one at least; once it
/// switches they're what it runs, so the next update judges main from
/// there and finds it running. Everything that reads only this machine's
/// files refuses first, so a refused ask reaches no network.
///
/// Main isn't built, so a hold on a commit refuses the ask while it
/// stands; a system whose boot is checked is refused too, since its
/// check reads main's flake; and no input is taken beside `self`. The
/// pause and the busy checks apply as to a build. A system whose switch
/// holds a change is refused rather than kept waiting, since a wait would
/// be switched to by a later grant with nothing judged again; asking
/// again with the grant costs nothing, as nothing was built.
fn switch_built(
    config: &Config,
    granted: bool,
    following: &dyn Fn() -> bool,
    at: &follows::Followed,
    tell: &mut dyn FnMut(&Line),
) -> Line {
    let last = last(config);
    if let Some(why) = paused(config, following)
        .or_else(|| too_low(config))
        .or_else(|| busy::now(config))
        .or_else(|| busy::at_the_ask(config, following))
    {
        return Line::Refused { commit: last, why };
    }
    // Every refusal below but a hold's, a held change's and one of a system
    // no newer than what runs is of the system or the ask itself, and opens
    // so (`NOT_TAKEN`); `judge_built` marks its own.
    let not_taken = |why: String| Line::Refused {
        commit: last.clone(),
        why: format!("{NOT_TAKEN}{why}"),
    };
    let (Some(system), Some(own)) = (at.get(SYSTEM), at.get(OWN)) else {
        return not_taken(format!(
            "the ask names a {SYSTEM} alone{}so that it names main's own commit it was built \
             at too, as {OWN}",
            THEN_DOES[1]
        ));
    };
    let held_for = match at.get(HELD_FOR).map(|word| word.parse::<u64>()) {
        None => Duration::ZERO,
        Some(Ok(seconds)) => Duration::from_secs(seconds),
        Some(Err(_)) => {
            return not_taken(format!(
                "the ask's {HELD_FOR} isn't a count of seconds{}naming whole seconds the \
                 system was held for",
                THEN_DOES[1]
            ));
        }
    };
    if let Some(name) = at
        .keys()
        .find(|name| *name != SYSTEM && *name != OWN && *name != HELD_FOR)
    {
        return not_taken(format!(
            "what a system built elsewhere was built with isn't judged, so nothing else is \
             taken from its ask{}so that it names no other input, as {name}",
            THEN_DOES[1]
        ));
    }
    let system = std::path::Path::new(system);
    let Some(floor) = last.clone() else {
        return not_taken(format!(
            "this machine hasn't switched to main here yet, so a {SYSTEM} built elsewhere \
             has no commit to be judged from; ask without one"
        ));
    };
    if let Err(failure) = elsewhere::built_by_a_trusted_builder(config, system) {
        return not_taken(failure.why);
    }
    if let Some(why) = a_hold_stands(config) {
        return Line::Refused { commit: last, why };
    }
    if system::waits_on_its_boot_check(config, system) {
        return not_taken(format!(
            "{} changes what boots, whose check reads main's flake, so it's built here{}\
             without a {SYSTEM}",
            system.display(),
            THEN_DOES[1]
        ));
    }
    if let Some(why) = held(config, system, granted) {
        let why = format!(
            "{why}{}again with the grant, naming the {SYSTEM} again",
            THEN_DOES[1]
        );
        return Line::Refused { commit: last, why };
    }
    let said = match judge_built(config, system, own, &floor, tell) {
        Ok(said) => said,
        Err(ending) => return ending,
    };
    // Rooted only once nothing refuses it, so a refused ask leaves the
    // link on a build that waits for a grant, its one root.
    if let Err(failure) = elsewhere::keep(config, system, &config.building_link()) {
        return failed(last, failure);
    }
    // main's commit it says it was built from is the floor from here, and
    // its inputs' what the machine follows: the next update judges main
    // from there, as after a switch built here, and finds it running.
    let (floor, followed) = (said.commit, said.followed);
    tell(&Line::Building {
        commit: floor.clone(),
    });
    // A hold asked while it waited for quiet, up to an hour, is seen here.
    if let Some(why) = busy::quiet(config, following, system, held_for)
        .or_else(|| busy::now(config))
        .or_else(|| paused(config, following))
        .or_else(|| a_hold_stands(config))
    {
        return Line::Refused { commit: last, why };
    }
    tell(&Line::Switching {
        commit: floor.clone(),
    });
    if run::stopping() {
        return failed(last, Failure::new("the update was stopped"));
    }
    let overrides = follows::overrides(config, &followed);
    let built = system::Built {
        system,
        flake: "",
        overrides: &overrides,
    };
    switch(config, &built, last, floor, followed, None)
}

/// What the system built elsewhere at `system` says it was built from,
/// once it's judged newer than what runs, as `switch_built` says; or the
/// line the ask ends with: refused, failed, or unchanged where it's what
/// runs already. Its own files are read first, and main and the followed
/// inputs only after, since that read reaches the network. Every refusal
/// opens with `NOT_TAKEN` but one of a system no newer than what runs,
/// which lifts by itself once main moves, so it tells nobody the machine
/// has fallen behind.
fn judge_built(
    config: &Config,
    system: &std::path::Path,
    own: &str,
    floor: &str,
    tell: &mut dyn FnMut(&Line),
) -> Result<elsewhere::Says, Line> {
    let last = || Some(floor.to_owned());
    let refused = |why: String| Line::Refused {
        commit: last(),
        why: format!("{NOT_TAKEN}{why}"),
    };
    let said = elsewhere::says(config, system, own).map_err(refused)?;
    let ran = follows::last(config);
    let shown = system.display();
    // What runs, asked again, is unchanged; anything else at the same
    // commits is no newer than what runs. Only the commits say so, not the
    // profile, which a switch cut off midway has moved already.
    if said.commit == floor && said.followed == ran {
        if runs_wholly(config, system) {
            return Err(unchanged(said.commit, said.followed));
        }
        return Err(Line::Refused {
            commit: last(),
            why: format!(
                "{shown} was built from {} and its inputs at what this machine runs, so it \
                 isn't newer; ask without a {SYSTEM}",
                git::short(&said.commit)
            ),
        });
    }
    tell(&Line::Fetching);
    // On main as an ask pinned to it must be, or a system built from a
    // branch would move the floor off main and every update from main
    // after it would be refused.
    let main = Repo::main(config);
    match main_head(config, &main, Some(&said.commit), Some(floor)) {
        Ok(Ok(_)) => {}
        Ok(Err(why)) => return Err(refused(format!("{shown}: {why}; ask without a {SYSTEM}"))),
        Err(failure) => return Err(failed(last(), failure)),
    }
    // Descending from what runs, and signed where main is trusted by its
    // signature, as a head is before it's built.
    match untrusted(config, &main, Some(floor), &said.commit) {
        // One from a commit older than what runs, with every input at what
        // runs, is no newer, as a system built at a hosted main's folder
        // head is once a person's update took main's head past it: main's
        // next change to the folder lifts that, so the follower isn't told
        // it took nothing. Only the descent refusal is so, never one at
        // what runs, which is its signature's.
        Some(Line::Refused { .. })
            if said.commit != floor
                && said.followed == ran
                && no_newer(config, &main, floor, &said.commit) =>
        {
            return Err(Line::Refused {
                commit: last(),
                why: format!(
                    "{shown} was built from {}, which what this machine runs descends from, \
                     so it isn't newer; ask without a {SYSTEM}",
                    git::short(&said.commit)
                ),
            });
        }
        Some(Line::Refused { why, .. }) => return Err(refused(why)),
        Some(ending) => return Err(ending),
        None => {}
    }
    // Each followed input as an ask naming it is judged: on its main,
    // signed, descending from its pin and from what the machine followed.
    match follows::heads(
        config,
        &said.commit,
        &ran,
        &follows::Followed::new(),
        &said.followed,
    ) {
        Ok(Ok(heads)) if heads == said.followed => {}
        Ok(Ok(heads)) => {
            let unsaid = heads.keys().find(|name| !said.followed.contains_key(*name));
            return Err(refused(format!(
                "{shown}'s {} says nothing of {}, which this machine follows; ask without a \
                 {SYSTEM}",
                elsewhere::BUILT_WITH,
                unsaid.map_or("an input", String::as_str)
            )));
        }
        Ok(Err(why)) => return Err(refused(why)),
        Err(failure) => return Err(failed(last(), failure)),
    }
    eprintln!(
        "{shown} is signed by a key this machine trusts, built for it from {}",
        said.commit
    );
    // Running wholly already, as a switch cut off after it ended leaves it:
    // what it says is remembered as what runs, switching nothing.
    if runs_wholly(config, system) {
        if let Err(failure) = ran_wholly(config, &said.commit, &said.followed) {
            return Err(failed(last(), failure));
        }
        return Err(unchanged(said.commit, said.followed));
    }
    Ok(said)
}

/// Whether a system from `commit` is no newer than what runs at `floor`:
/// `floor` descends from it, and main's head still holds `floor`, so main
/// wasn't taken back past what runs nor went another way. Where either
/// can't be read it isn't, so the refusal stands as the system's own, and
/// the log says which read failed.
fn no_newer(config: &Config, main: &Repo<'_>, floor: &str, commit: &str) -> bool {
    let descends = match &config.hosted {
        Some(_) => hosted::descends(config, commit, floor),
        None => git::descends(main, commit, floor),
    };
    let unread = |what: &str, failure: Failure| {
        eprintln!(
            "whether {what} couldn't be read, so the refusal stands as the system's own: {}",
            failure.why
        );
        false
    };
    match descends {
        Ok(true) => {}
        Ok(false) => return false,
        Err(failure) => {
            let what = format!("{} descends from {}", git::short(floor), git::short(commit));
            return unread(&what, failure);
        }
    }
    match main_head(config, main, Some(floor), Some(floor)) {
        Ok(Ok(_)) => true,
        Ok(Err(_)) => false,
        Err(failure) => unread(&format!("main holds {}", git::short(floor)), failure),
    }
}

/// Why a system built elsewhere is refused for a hold, if one stands: any
/// hold on a commit, since main isn't built to judge what it would hold,
/// or a holds file that didn't read, which was written to hold something.
fn a_hold_stands(config: &Config) -> Option<String> {
    let held = held::read(config);
    if held.paused == Some(held::UNPARSED) {
        return Some(format!(
            "the holds file doesn't read, so the holds it keeps can't be judged; ask without \
             a {SYSTEM}"
        ));
    }
    held.commits.first().map(|hold| {
        format!(
            "a hold on {} stands, and a {SYSTEM} built elsewhere is refused while any does, \
             since nothing here builds main to judge what it holds; ask without one",
            git::short(&hold.commit)
        )
    })
}

/// The commit of main to build: main's head, or `own`, the commit an ask
/// pinned main to, once main at its head is shown to hold it. A pin lets
/// a switch build the very commit a build made ahead of it was made at,
/// already in the store, rather than a head that moved since: on 30
/// November World's main moved the flake's folder under three such builds
/// before they could switch. A pin off main is refused, building nothing.
fn main_head(
    config: &Config,
    main: &Repo<'_>,
    own: Option<&str>,
    last: Option<&str>,
) -> Result<Result<String, String>, Failure> {
    match (&config.hosted, own) {
        (Some(hosted), None) => hosted::head(config, hosted, last).map(Ok),
        (Some(hosted), Some(own)) => hosted::head_at(config, hosted, own, last),
        (None, own) => {
            git::keyring(main)?;
            let head = git::fetch(main)?;
            let Some(own) = own else {
                return Ok(Ok(head));
            };
            if git::descends(main, own, &head)? {
                Ok(Ok(own.to_owned()))
            } else {
                Ok(Err(off_main(own, &head)))
            }
        }
    }
}

/// `main_head` for `own`, or, with no pin asked, for the commit a switch
/// left unended was pinned to, with the pin it gives, if any. A switch cut
/// off, as a Mac's activation cuts its daemon, would otherwise be undone by
/// a head that moved since, restarting what it restarted twice, as
/// `waited_asks` keeps an input's ask. A left pin main no longer holds, one
/// that can't be judged now, one no longer trusted, or one a hold keeps off,
/// is let go, and main's head taken, as a plain update would without it: a
/// pin kept then would stop every plain update after it. The marker stays
/// until a switch ends, so the pin is judged again by the next update.
fn pinned_head(
    config: &Config,
    main: &Repo<'_>,
    own: Option<&str>,
    last: Option<&str>,
    copies: &mut held::Copies,
) -> Result<Result<(String, Option<String>), String>, Failure> {
    if own.is_none()
        && let Some(unended) = begun(config)
        && let Some(left) = unended.pinned
    {
        // What a failed judgement's program said is kept beside its why, so
        // the line says why the pin was given up.
        let unjudged = |why: &str, lines: &[String]| {
            let said = lines.join("; ");
            let said = if said.is_empty() {
                String::new()
            } else {
                format!(" ({said})")
            };
            format!("{} can't be judged now: {why}{said}", git::short(&left))
        };
        let why = match main_head(config, main, Some(&left), last) {
            Ok(Ok(head)) => match untrusted(config, main, last, &head) {
                Some(Line::Refused { why, .. }) => why,
                Some(Line::Failed { why, lines, .. }) => unjudged(&why, &lines),
                // Any other ending untrusted gains lets the pin go too.
                Some(_) => unjudged("untrusted ended otherwise", &[]),
                None => match held::stops(config, &head, &unended.followed, copies) {
                    None => return Ok(Ok((head, Some(left)))),
                    Some(why) => why,
                },
            },
            Ok(Err(why)) => why,
            Err(failure) => unjudged(&failure.why, &failure.lines),
        };
        eprintln!(
            "update-to-main: {why}, so main's head is taken, not the pin {} a switch left \
             unended was for",
            git::short(&left)
        );
    }
    Ok(main_head(config, main, own, last)?.map(|head| (head, own.map(str::to_owned))))
}

/// Why an ask pinning main to `own` is refused, main being at `head`.
pub fn off_main(own: &str, head: &str) -> String {
    format!(
        "{OWN} at {} isn't on main, which is at {}, so nothing is built at it",
        git::short(own),
        git::short(head)
    )
}

/// Why an update the follower alone asked for mustn't run, if updates
/// are paused. A person's ask runs through a pause, so a switch granted by
/// hand needn't resume and pause again around its ask, which would let the
/// follower in if the asker died between them.
fn paused(config: &Config, following: &dyn Fn() -> bool) -> Option<String> {
    held::paused(config).filter(|_| following())
}

/// Each asked input a build waiting for a hold was built at, and each one a
/// switch left unended was for, since what that switch followed was never
/// remembered. An ask at an
/// input that moves only when asked is one whose move most often waits for
/// a hold, and its commit is remembered only once it switches: without
/// this, the next update builds that input at its pin, and its switch, or
/// a newer wait, spends the ask. It's kept, never a floor, since it never
/// ran, so a later ask may still step behind it. One a hold keeps off is
/// let go, so the hold stops that ask rather than every update of main's.
/// A switch cut off, as a Mac's activation cuts its daemon, would otherwise
/// be undone by the next update, restarting what it restarted twice.
fn waited_asks(config: &Config) -> follows::Followed {
    let waiting = waited(config)
        .map(|waiting| waiting.followed)
        .unwrap_or_default();
    let left = begun(config)
        .map(|begun| begun.followed)
        .unwrap_or_default();
    let mut asks = follows::Followed::new();
    for (name, commit) in waiting.into_iter().chain(left) {
        if !asks.contains_key(&name)
            && config.follows.get(&name).is_some_and(|f| f.asked)
            && !held::keeps_off(config, &name, &commit)
        {
            asks.insert(name, commit);
        }
    }
    asks
}

/// Remembers main at `head` and its inputs at `followed` as what runs,
/// when it builds what the machine already runs. A build that waited for
/// a hold is let go then: what ran since is a later ask's, so the next
/// update mustn't build the wait again.
fn ran_wholly(config: &Config, head: &str, followed: &follows::Followed) -> Result<(), Failure> {
    remember(config, head)?;
    follows::remember(config, followed)?;
    let _ = fs::remove_file(waiting_file(config));
    Ok(())
}

/// Lets go of a build that waited for a hold when an ask that ends at what
/// already runs pins main to `own` or names in `at` an input, either of
/// which that build has at another commit: the
/// ask calls the wait off, as one that builds does in `ran_wholly`, though
/// it builds nothing. Kept, the wait is built again by the next update, and
/// by every merge of main's after it. The whole wait goes, not the asked
/// entries alone, since its system was built with the commit called off and
/// a grant would still switch to it.
fn call_off(config: &Config, own: Option<&str>, at: &follows::Followed) {
    let Some(waiting) = waited(config) else {
        return;
    };
    if own.is_some_and(|own| own != waiting.commit)
        || at
            .iter()
            .any(|(name, commit)| waiting.followed.get(name) != Some(commit))
    {
        let _ = fs::remove_file(waiting_file(config));
    }
}

/// A built system whose switch waits for a hold to be given.
#[derive(serde::Serialize, serde::Deserialize)]
struct Waiting {
    commit: String,
    followed: follows::Followed,
    system: std::path::PathBuf,
    /// The commit an ask pinned main to, when it was built at one, so its
    /// switch, once granted, is marked begun at that pin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pinned: Option<String>,
}

/// The commit of the build waiting for a hold, read as written: its
/// system may be gone, but the read of it is still let go of only once
/// the wait is.
pub fn waiting_commit(config: &Config) -> Option<String> {
    // No file, or none written whole, is no build waiting, so no read is kept for one.
    let text = fs::read_to_string(waiting_file(config)).ok()?;
    let waiting: Waiting = serde_json::from_str(&text).ok()?;
    Some(waiting.commit)
}

fn waiting_file(config: &Config) -> std::path::PathBuf {
    config.state.join("waiting.json")
}

/// Keeps the system built at `head` whose switch waits for a hold, for the
/// ask with the grant. Not keeping it costs only a fetch and a build.
fn keep_waiting(
    config: &Config,
    head: &str,
    followed: &follows::Followed,
    built: &std::path::Path,
    pinned: Option<&str>,
) {
    let waiting = Waiting {
        commit: head.to_owned(),
        followed: followed.clone(),
        system: built.to_path_buf(),
        pinned: pinned.map(str::to_owned),
    };
    if let Ok(text) = serde_json::to_string(&waiting) {
        let _ = fs::write(waiting_file(config), text);
    }
}

/// Switches to the system that waited for the hold now granted, pinned at
/// `own` when the grant's ask pinned main to its commit, or at the pin it
/// was built at.
fn switch_waiting(
    config: &Config,
    waiting: Waiting,
    last: Option<String>,
    own: Option<String>,
    tell: &mut dyn FnMut(&Line),
) -> Line {
    let pinned = own.or_else(|| waiting.pinned.clone());
    let _ = fs::remove_file(waiting_file(config));
    tell(&Line::Building {
        commit: waiting.commit.clone(),
    });
    if let Some(why) = busy::now(config) {
        return Line::Refused { commit: last, why };
    }
    // Only a boot check reads the flake, so it's worked out only for a
    // system that waits on one, before the switch is told.
    let flake = if system::waits_on_its_boot_check(config, &waiting.system) {
        match waiting_flake(config, &waiting.commit) {
            Ok(flake) => flake,
            Err(failure) => return failed(last, failure),
        }
    } else {
        String::new()
    };
    tell(&Line::Switching {
        commit: waiting.commit.clone(),
    });
    if run::stopping() {
        return failed(last, Failure::new("the update was stopped"));
    }
    let overrides = follows::overrides(config, &waiting.followed);
    let built = system::Built {
        system: &waiting.system,
        flake: &flake,
        overrides: &overrides,
    };
    switch(
        config,
        &built,
        last,
        waiting.commit,
        waiting.followed,
        pinned,
    )
}

/// The flake a system that waited was built from, for its boot check: root's
/// copy at its commit, or on a hosted machine its folder unpacked again, since
/// every unpack wipes the one before and a later ask may have unpacked
/// another. One whose folder can't be had again fails the grant, saying why,
/// rather than have the check judge a system it can't rebuild.
fn waiting_flake(config: &Config, commit: &str) -> Result<String, Failure> {
    match &config.hosted {
        None => Ok(git::flake(config, commit)),
        Some(hosted) => hosted::prepare(config, hosted, commit).map_err(|failure| Failure {
            why: format!(
                "unpacking main at {commit} again for its boot check: {}",
                failure.why
            ),
            ..failure
        }),
    }
}

/// Why main at `head` mustn't be built, if it mustn't: it doesn't descend
/// from `last`, which the machine last switched to, or it isn't signed.
fn untrusted(config: &Config, main: &Repo<'_>, last: Option<&str>, head: &str) -> Option<Line> {
    if let Some(last) = last {
        let descends = match &config.hosted {
            Some(_) => hosted::descends(config, last, head),
            None => git::descends(main, last, head),
        };
        match descends {
            Ok(true) => {}
            Ok(false) => {
                return Some(Line::Refused {
                    commit: Some(last.to_owned()),
                    why: format!(
                        "main at {} doesn't descend from {}, which this machine last switched to",
                        git::short(head),
                        git::short(last)
                    ),
                });
            }
            Err(failure) => return Some(failed(Some(last.to_owned()), failure)),
        }
    }
    // A hosted main is the host's word, asked over TLS; any other is only
    // as good as its signature.
    if config.hosted.is_none() {
        match git::signed(main, head) {
            Ok(Ok(())) => {}
            Ok(Err(why)) => {
                return Some(Line::Refused {
                    commit: last.map(str::to_owned),
                    why,
                });
            }
            Err(failure) => return Some(failed(last.map(str::to_owned), failure)),
        }
    }
    None
}

/// The system waiting for a hold, while it's still in the store and isn't
/// what the machine runs.
fn waited(config: &Config) -> Option<Waiting> {
    let text = fs::read_to_string(waiting_file(config)).ok()?;
    let waiting: Waiting = serde_json::from_str(&text).ok()?;
    fs::canonicalize(&waiting.system).ok()?;
    (!system::runs(config, &waiting.system)).then_some(waiting)
}

/// Switches to `built`, main's `head` with its inputs at `followed`, and
/// goes back to what the machine ran if the switch or the health checks
/// fail. `pinned` is the commit an ask pinned main to, when it did.
fn switch(
    config: &Config,
    built: &system::Built,
    last: Option<String>,
    head: String,
    followed: follows::Followed,
    pinned: Option<String>,
) -> Line {
    // Read before this switch moves the profile, which would leave it
    // naming another than the profile the boot default was kept beside.
    // One a switch left unended moved stays its own.
    let ours: Vec<std::path::PathBuf> = begun(config)
        .map(|left| std::iter::once(left.system).chain(left.previous).collect())
        .unwrap_or_default();
    let default = boot_default::kept(config, &ours);
    // After a switch its daemon left, what runs was never checked, so a
    // switch now goes back, if it must, to what ran before that one
    // began, whatever main builds since.
    let previous = match begun(config) {
        Some(Begun {
            system: left,
            previous: Some(previous),
            failed: Some(why),
            ..
        }) if fs::canonicalize(&left).ok() == fs::canonicalize(built.system).ok() => {
            // Going back from this very system didn't finish, cut off as
            // a Mac's is when going back reloads its daemon too, or
            // failed: it's made again, not the broken switch.
            let mut failure = going_back(
                config,
                built.system,
                Failure::new(why),
                Some(previous),
                default,
            );
            failure
                .why
                .push_str(", making again a going back that didn't finish");
            return failed(last, failure);
        }
        Some(left) => {
            eprintln!(
                "the switch to {} was left unended, so this one goes back, if it must, to what \
                 ran before it",
                left.system.display()
            );
            left.previous
        }
        None => {
            if begun_file(config).exists() {
                eprintln!(
                    "{} won't read, so this switch goes back, if it must, to what runs",
                    begun_file(config).display()
                );
            }
            system::went_from(config)
        }
    };
    // What runs may be what was built, unchecked, as when the profile was
    // left behind it; going back there would keep a broken system, so a
    // switch goes back to what the profile names instead.
    let other = |system: &std::path::PathBuf| {
        fs::canonicalize(system).ok() != fs::canonicalize(built.system).ok()
    };
    let previous = previous
        .filter(other)
        .or_else(|| system::profiled(config).filter(other));
    let begun = Begun {
        system: built.system.to_path_buf(),
        previous: previous.clone(),
        failed: None,
        followed: followed.clone(),
        pinned,
    };
    if let Err(failure) = begin(config, &begun) {
        return failed(last, failure);
    }
    switch_from(config, built, last, head, followed, previous, default)
}

/// Whether the machine runs `built` as a switch to it leaves it: running
/// it, the profile naming it, and no switch left unended. Short of any,
/// the switch is made again.
fn runs_wholly(config: &Config, built: &std::path::Path) -> bool {
    let system = fs::canonicalize(built).ok();
    system.is_some()
        && system::runs(config, built)
        && system::profiled(config) == system
        && !begun_file(config).exists()
}

/// A switch begun and not yet ended: what it switches to, for whoever
/// reads the file, and what ran before it. One left behind is a daemon's
/// that stopped mid-switch, as a Mac's does when activation reloads it;
/// its activation runs on and may finish the switch alone, so the next
/// update makes it again, with its health checks, rather than finding
/// the system running and done. It's ended once the switch is checked,
/// or once going back from it worked.
#[derive(serde::Serialize, serde::Deserialize)]
struct Begun {
    system: std::path::PathBuf,
    previous: Option<std::path::PathBuf>,
    /// Why the switch failed, once going back from it began, so going
    /// back cut off is finished rather than the switch made again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    failed: Option<String>,
    /// The inputs the switch builds at their followed commits, which are
    /// remembered only once it ends, so an ask a cut-off switch was for is
    /// kept by the next update. None while going back, which asks nothing.
    #[serde(default, skip_serializing_if = "follows::Followed::is_empty")]
    followed: follows::Followed,
    /// The commit an ask pinned main to, which the switch builds, so the
    /// next update makes a cut-off pinned switch again. None while going
    /// back, and for a switch of main's head.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pinned: Option<String>,
}

fn begun_file(config: &Config) -> std::path::PathBuf {
    config.state.join("switching.json")
}

/// The switch a daemon began and never ended, if one did.
fn begun(config: &Config) -> Option<Begun> {
    serde_json::from_str(&fs::read_to_string(begun_file(config)).ok()?).ok()
}

/// Marks `begun` as begun, written whole or not at all.
fn begin(config: &Config, begun: &Begun) -> Result<(), Failure> {
    let file = begun_file(config);
    let writing = file.with_extension("json.new");
    let said = |e: std::io::Error| Failure::new(format!("{}: {e}", file.display()));
    let text = serde_json::to_string(begun).map_err(|e| Failure::new(e.to_string()))?;
    fs::write(&writing, text).map_err(said)?;
    fs::rename(&writing, &file).map_err(said)
}

fn end_switch(config: &Config) {
    let _ = fs::remove_file(begun_file(config));
}

/// Switches to `built` as `switch` says, going back to `previous`.
fn switch_from(
    config: &Config,
    built: &system::Built,
    last: Option<String>,
    head: String,
    followed: follows::Followed,
    previous: Option<std::path::PathBuf>,
    default: Result<std::path::PathBuf, String>,
) -> Line {
    // Whatever waited for a hold is let go: what switches now is what was
    // asked for since, a newer head or the commit an ask pinned main to.
    let _ = fs::remove_file(waiting_file(config));
    let switched = system::switch(config, built.system)
        .and_then(|switched| system::healthy(config).map(|()| switched));
    match switched {
        Ok(mut switched) => {
            // A system left unbooted is said so first, so a daemon that
            // dies before its check ends, or before it begins, leaves the
            // asks after it saying so. The switch is ended before the head
            // is remembered, so a daemon that dies between the two leaves
            // the head to build again, not a checked switch marked unended.
            if switched.unbooted {
                keep_boots(config, built.system, UNCHECKED);
                // The boot default stays, beside the profile as it points now.
                if let Ok(default) = &default {
                    boot_default::keep(config, default);
                }
            } else {
                booted_as_run(config);
                boot_default::keep(config, built.system);
            }
            end_switch(config);
            if let Err(e) =
                remember(config, &head).and_then(|()| follows::remember(config, &followed))
            {
                return failed(Some(head), e);
            }
            // A failed boot check leaves the system running, since it's
            // whole, but booting what it booted before, which no restart
            // changes.
            let mut boots = None;
            if switched.unbooted {
                match system::boot_once_checked(config, built, &head) {
                    Ok(()) => {
                        booted_as_run(config);
                        boot_default::keep(config, built.system);
                    }
                    Err(failure) => {
                        switched.restart = None;
                        let why = format!(
                            "{}, so the machine boots what it booted before: {}",
                            failure.why,
                            failure.lines.join("; ")
                        );
                        keep_boots(config, built.system, &why);
                        boots = Some(why);
                    }
                }
            }
            Line::Done {
                commit: head,
                applied: switched.applied,
                restart: switched.restart,
                restarted: switched.restarted,
                boots,
                followed,
            }
        }
        Err(failure) => failed(
            last,
            going_back(config, built.system, failure, previous, default),
        ),
    }
}

/// Goes back from `system`, whose switch failed as `failure` says, to
/// `previous`, saying how that went. Going back is marked begun first,
/// so one its daemon is cut off in, as a Mac's going back can reload it
/// as surely as going forward, is finished by the next update. `default`
/// is the boot default update-to-main left before `system`'s switch.
fn going_back(
    config: &Config,
    system: &std::path::Path,
    mut failure: Failure,
    previous: Option<std::path::PathBuf>,
    default: Result<std::path::PathBuf, String>,
) -> Failure {
    let Some(previous) = previous else {
        failure.why.push_str("; there was no system to go back to");
        return failure;
    };
    let begun = Begun {
        system: system.to_path_buf(),
        previous: Some(previous.clone()),
        failed: Some(failure.why.clone()),
        followed: follows::Followed::new(),
        pinned: None,
    };
    if let Err(unmarked) = begin(config, &begun) {
        eprintln!("{}", unmarked.why);
    }
    let unchecked = unchecked(config, &previous);
    match system::go_back(config, &previous, unchecked) {
        Ok(()) => {
            failure
                .why
                .push_str("; the machine went back to what it ran");
            if unchecked {
                boot_default::boots_as_before(config, system, default, &mut failure);
            } else {
                // Going back switched, which made it the boot default.
                boot_default::keep(config, &previous);
            }
            // Ended only once the boot default is back, so a daemon cut
            // off before then leaves the switch to go back from again.
            end_switch(config);
        }
        Err(back) => {
            failure.why.push_str("; going back failed too: ");
            failure.why.push_str(&back.why);
            failure.lines.extend(back.lines);
        }
    }
    failure
}

/// The commit the machine last switched to, when it has.
pub fn last(config: &Config) -> Option<String> {
    fs::read_to_string(config.last_file())
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

fn remember(config: &Config, commit: &str) -> Result<(), Failure> {
    let file = config.last_file();
    let new = file.with_extension("new");
    fs::write(&new, format!("{commit}\n"))
        .and_then(|()| fs::rename(&new, &file))
        .map_err(|e| Failure::new(format!("{}: {e}", file.display())))
}

fn too_low(config: &Config) -> Option<String> {
    let power = match (config.kind, &config.tools.pmset) {
        (Kind::Darwin, Some(pmset)) => power::mac(pmset),
        _ => power::linux(&config.power_supplies),
    };
    match power {
        Power::Battery(charge) if charge < config.battery_floor => Some(format!(
            "it's on battery at {charge}%, below {}%",
            config.battery_floor
        )),
        _ => None,
    }
}

/// Why switching to `built` waits for a hold, when it would restart a held
/// daemon or change a held path and the update wasn't `granted` it.
fn held(config: &Config, built: &std::path::Path, granted: bool) -> Option<String> {
    let holds = config.holds.as_ref()?;
    let current = system::current(config)?;
    let units = holds
        .units
        .iter()
        .filter(|u| system::daemon_changed(config.kind, &current, built, u));
    let paths = holds
        .paths
        .iter()
        .filter(|p| system::path_changed(&current, built, p));
    let accounts = holds.account_units.iter().flat_map(|(account, units)| {
        units
            .iter()
            .filter(|u| system::account_unit_restarts(&current, built, account, u))
            .map(move |u| format!("{account}'s {u}"))
    });
    let changes: Vec<String> = units.chain(paths).cloned().chain(accounts).collect();
    if changes.is_empty() || granted {
        return None;
    }
    Some(format!(
        "{NEEDS_HOLD} {}{}: once the machine's work is held, make {} and ask again",
        changes.join(", "),
        THEN_DOES[0],
        holds.given.display()
    ))
}

fn failed(commit: Option<String>, failure: Failure) -> Line {
    Line::Failed {
        commit,
        why: failure.why,
        lines: failure.lines,
    }
}

/// A refusal for `why`, or the stop that came while it was judged: a stop
/// that ends a hold's history walk leaves the hold untold, and an update
/// stopped must say it was, not that a hold wants lifting.
fn refused_unless_stopped(commit: Option<String>, why: String) -> Line {
    if run::stopping() {
        return failed(commit, Failure::new("the update was stopped"));
    }
    Line::Refused { commit, why }
}
