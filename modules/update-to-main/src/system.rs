//! Building the machine's system, switching to it, telling whether the
//! machine is whole afterwards, and going back to the system it left when
//! it isn't. A switch is the system's own: NixOS's switch-to-configuration
//! and nix-darwin's activate, after the profile points at it, as
//! nixos-rebuild and darwin-rebuild do.

use crate::batches;
use crate::config::{Config, Kind, Plan};
use crate::line::Applied;
use crate::run::{self, Failure};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

/// How long between tries of the health commands.
const HEALTH_EVERY: Duration = Duration::from_secs(2);

/// How long the machine may be behind main before what its builders
/// didn't build is built here whatever the CPU pressure, still small. On 8
/// November a switch Joel waited on failed twice when the builders went
/// away, and each time the pieces left waited on pressure that sessions'
/// work kept over 30%, though they were small enough to build in minutes.
const OVERDUE: Duration = Duration::from_mins(20);

/// What a switch did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switched {
    pub applied: Applied,
    pub restart: Option<String>,
    pub restarted: Vec<String>,
    /// Whether the system runs but isn't yet what the machine boots, until
    /// its boot check passes (`boot_once_checked`).
    pub unbooted: bool,
}

/// Builds `flake`, its inputs overridden by `overrides`, keeping it from
/// being collected until the next build, and gives the system's path once
/// it's one this machine's kind can run. Building elsewhere, everything but
/// the light pieces is built on the builders first. In batches, what's left
/// to build here is then built a batch at a time: building elsewhere, the
/// light pieces, of which a whole system can need hundreds. Where they
/// build is what the commit being built says (`planned`).
pub fn build(installed: &Config, flake: &str, overrides: &[String]) -> Result<PathBuf, Failure> {
    let config = &planned(installed, flake, overrides);
    if config.elsewhere {
        build_elsewhere(config, flake, overrides, Pass::First)?;
        build_elsewhere(config, flake, overrides, Pass::Last)?;
    }
    if let Some(batches) = &config.batches {
        batches::build(config, batches, flake, overrides)?;
    }
    let mut nix = nix(config);
    nix.args(["build", "--print-out-paths", "--out-link"])
        .arg(config.building_link())
        .args(overrides);
    // What's left is built here with no builders, so a piece built from a
    // kept one can't go to the daemon's.
    if config.builds_here_alone() {
        nix.args(["--builders", ""]);
    }
    let started = Instant::now();
    let printed = run::output(nix, "building the system", [flake]);
    eprintln!("building the system: {}s", started.elapsed().as_secs());
    let printed = printed?;
    let system = PathBuf::from(printed.lines().last().unwrap_or_default());
    let needs: &[&str] = match config.kind {
        Kind::Nixos => &["bin/switch-to-configuration", "nixos-version"],
        Kind::Darwin => &["activate", "darwin-version"],
    };
    if needs.iter().all(|n| system.join(n).exists()) {
        Ok(system)
    } else {
        Err(Failure::new(format!(
            "{} isn't a system this machine can switch to",
            system.display()
        )))
    }
}

/// `installed` planning by the settings the commit in `flake` gives its
/// own update-to-main, so a commit that moves its builders is built where
/// it says: on 1 December a Mac's updates failed on a builder its settings
/// named, the commit changing that setting among them, as each was planned
/// by the system it replaced. A commit from before them, a flake whose output
/// names no machine's config, or settings that don't read leave the build
/// planned by the installed ones, said on the journal, as do builders
/// naming a file that isn't here, when it builds elsewhere (`missing`):
/// one in the store the commit hasn't built yet, or one in /run or /etc
/// the installed system doesn't write, which nix would read as no
/// builders; the names the commit keeps are kept then too. A builders file that's here is read as the installed system
/// left it. An update stopped while the settings are read
/// says so rather than that they didn't read, and stops at its next command.
fn planned(installed: &Config, flake: &str, overrides: &[String]) -> Config {
    let Some(attribute) = plan_attribute(flake) else {
        eprintln!("planning by the installed build settings, as {flake} names no machine's config");
        return installed.clone();
    };
    let mut eval = nix(installed);
    eval.args(["eval", "--json"]).args(overrides);
    let started = Instant::now();
    let read =
        run::output(eval, "reading the commit's build settings", [&attribute]).and_then(|json| {
            serde_json::from_str::<Plan>(&json)
                .map_err(|error| Failure::new(format!("the commit's build settings: {error}")))
        });
    let took = started.elapsed().as_secs();
    if let Some(file) = read.as_ref().ok().and_then(missing) {
        eprintln!(
            "planning by the installed build settings, as the commit's builders name {file}, \
             which isn't here yet, keeping the names it keeps"
        );
        // The names a commit keeps stay kept even so: a first install, or a
        // commit keeping a new name, mustn't send that piece to builders.
        return read.map_or_else(
            |_| installed.clone(),
            |plan| plan.keeping_its_names(installed),
        );
    }
    match read {
        Ok(plan) => {
            let planned = plan.over(installed);
            // What the build takes, not what the commit said: keeping names
            // with elsewhere off, it takes no builders at all.
            let builders = if !planned.elsewhere && planned.builds_here_alone() {
                "none, as it keeps names"
            } else {
                planned.builders.as_deref().unwrap_or("the daemon's")
            };
            eprintln!(
                "planning by the commit's own build settings, read in {took}s: elsewhere {}, \
                 builders {builders}",
                planned.elsewhere
            );
            planned
        }
        Err(_) if run::stopping() => {
            eprintln!("the update was stopped while reading the commit's build settings");
            installed.clone()
        }
        Err(failure) => {
            eprintln!(
                "planning by the installed build settings, as the commit's didn't read: {}",
                innermost(&failure)
            );
            installed.clone()
        }
    }
}

/// The first file that `plan`'s builders, or its kept builders where it
/// keeps a name, name and that isn't here, when the plan builds elsewhere:
/// building here alone reads neither, so a commit turning elsewhere off
/// is planned by its own settings whatever its builders name.
fn missing(plan: &Plan) -> Option<&str> {
    if !plan.elsewhere {
        return None;
    }
    // Kept builders build only kept names, so with none they're never read.
    let kept = (!plan.kept.names.is_empty()).then_some(plan.kept.builders.as_deref());
    [plan.builders.as_deref(), kept.flatten()]
        .into_iter()
        .flatten()
        .find_map(missing_file)
}

/// The first file a builders setting names, among the entries `;` or a
/// new line part, when it isn't there: an `@/...` entry's file, which nix
/// would read as no builders, or an inline entry's ssh key, its third
/// field, which nix couldn't sign in with. A build that may only go
/// elsewhere would then fail. An ssh alias only a new ssh config names
/// can't be seen from here.
fn missing_file(builders: &str) -> Option<&str> {
    builders
        .split([';', '\n'])
        .filter_map(|entry| {
            let entry = entry.trim();
            entry
                .strip_prefix('@')
                .or_else(|| entry.split_whitespace().nth(2))
        })
        .find(|file| file.starts_with('/') && !Path::new(file).exists())
}

/// The innermost of nix's `error:` lines in `failure` that says something
/// past `error:`, which says why an eval failed where the trace and code
/// shown after it don't, or its last line, or its reason, where it has
/// none. The failure keeps 20 lines from nix's first error, so a trace
/// longer than that leaves only its opening `error:`.
fn innermost(failure: &Failure) -> &str {
    failure
        .lines
        .iter()
        .rev()
        .find(|line| {
            line.trim_start()
                .strip_prefix("error:")
                .is_some_and(|why| !why.trim().is_empty())
        })
        .or(failure.lines.last())
        .unwrap_or(&failure.why)
}

/// Where in `flake` its system's own update-to-main gives `planWith`: in
/// the config whose toplevel a NixOS output names, or whose system a
/// nix-darwin one does.
fn plan_attribute(flake: &str) -> Option<String> {
    let (reference, output) = flake.rsplit_once('#')?;
    let machine = output
        .strip_suffix(".config.system.build.toplevel")
        .or_else(|| output.strip_suffix(".system"))?;
    Some(format!(
        "{reference}#{machine}.config.jitsusama.update-to-main.planWith"
    ))
}

/// Nix, with the commands and flakes it's asked for, and root's git first
/// on its path: Nix runs git to fetch a `git+file` input, as main and what
/// it follows are, and the system's own path may hold none.
pub(crate) fn nix(config: &Config) -> std::process::Command {
    let mut nix = run::command(&config.tools.nix, &config.state);
    git_first(config, &mut nix);
    nix.args(["--extra-experimental-features", "nix-command flakes"]);
    nix
}

/// Puts root's git first on `command`'s path, ahead of update-to-main's
/// own.
fn git_first(config: &Config, command: &mut std::process::Command) {
    if let Some(git) = config.tools.git.parent() {
        let rest = std::env::split_paths(run::PATH);
        let path = std::env::join_paths(std::iter::once(git.to_path_buf()).chain(rest))
            .unwrap_or_else(|_| run::PATH.into());
        command.env("PATH", path);
    }
}

/// Whether switching to `system` leaves it unbooted until a boot check
/// passes, as `switch` would: on NixOS with a boot check, when its kernel,
/// initrd or kernel parameters differ from the booted system's.
pub fn waits_on_its_boot_check(config: &Config, system: &Path) -> bool {
    config.kind == Kind::Nixos
        && config.boot_check.is_some()
        && config.booted.exists()
        && for_next_boot(&config.booted, system).is_some()
}

/// Builds every piece of the system that nixpkgs doesn't mark light on the
/// machine's builders, with no build here allowed, so it fails rather than
/// compile here when none takes one, unless `here` lets it build them here
/// small. A builder may take only pieces that ask for what it has, as one
/// for big builds does, so the rest is built here then too. The light pieces, such as a
/// written file or a folder of links, are left for the build here, as
/// sending each one away would cost more than making it. Kept pieces go
/// first and only to their own builders. A piece built from one would
/// carry it to whichever builder took it, so it stays for the build here,
/// where the kept one now is: such pieces are a system's links, units and
/// wrappers, not what compiles.
fn build_elsewhere(
    config: &Config,
    flake: &str,
    overrides: &[String],
    pass: Pass,
) -> Result<(), Failure> {
    let needed = needed(config, flake, overrides)?;
    if needed.is_empty() {
        return Ok(());
    }
    let mut show = nix(config);
    show.args(["derivation", "show"]);
    // What the needed pieces are built from is read only when some pieces
    // are kept, since it's the whole system's graph.
    if !config.kept.names.is_empty() {
        show.arg("--recursive");
    }
    let shown = run::output(show, "reading what the system needs", &needed)?;
    let pieces = pieces(&shown)?;
    let (kept, rest) = heavy(&pieces, &needed, &config.kept.names);
    match pass {
        Pass::First => eprintln!(
            "the system needs {} pieces built: {} kept apart, {} on the builders, the rest here",
            needed.len(),
            kept.len(),
            rest.len()
        ),
        Pass::Last if kept.is_empty() && rest.is_empty() => return Ok(()),
        Pass::Last => eprintln!(
            "before the build here, {} pieces that aren't light are still to build, so they \
             go where the first were sent: {} kept apart, {} on the builders",
            kept.len() + rest.len(),
            kept.len(),
            rest.len()
        ),
    }
    if !kept.is_empty() {
        build_kept(config, &pieces, &kept)?;
    }
    if !rest.is_empty() {
        let builders = config.builders.as_deref();
        // A big piece, such as the kernel, goes to the builders before
        // anything is built here when the rest may build here, since built
        // here as another piece's input it held the machine's CPUs for over
        // an hour on 8 November while the lent builders were down.
        let (big, small): (Vec<String>, Vec<String>) = rest
            .iter()
            .cloned()
            .partition(|drv| pieces.get(drv).is_some_and(|p| p.big));
        let rest = if config.here.is_some() && !big.is_empty() {
            beside_the_big(config, &pieces, &big, small, builders)?
        } else {
            rest
        };
        if rest.is_empty() {
            return Ok(());
        }
        if let Err(apart) = away(
            config,
            &pieces,
            &rest,
            builders,
            "building the system on the machine's builders",
        ) {
            // The builders stay for what only they take; the rest builds
            // here without them.
            here(
                config,
                &pieces,
                &rest,
                apart,
                builders,
                "building the rest here",
            )?;
        }
    }
    Ok(())
}

/// Which listing of what the system needs a build elsewhere goes by. The
/// last comes just before the build here, which may use no builders, so
/// what isn't light and is missing again by then, such as an output
/// collected since the first or one its builder sent back and nothing
/// kept, goes to the builders rather than build here: on 11 November the
/// disk guard's collection took the kernel's output between the first
/// listing and the build here, which compiled it on the laptop.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pass {
    First,
    Last,
}

/// The derivations the system needs built, by their paths, as a dry run
/// lists them, each kept from being collected until the next build lists
/// its own.
pub(crate) fn needed(
    config: &Config,
    flake: &str,
    overrides: &[String],
) -> Result<Vec<String>, Failure> {
    let mut listing = nix(config);
    listing
        .args(["build", "--dry-run", "--no-link"])
        .args(overrides);
    // Nix says what it would build on its error stream.
    let said = run::said(listing, "listing what the system needs", [flake])?;
    let needed = to_build(&said);
    keep(config, &needed);
    Ok(needed)
}

/// Keeps `drvs`, and what each is built from, from being collected, in
/// place of those the last build kept. The dry run writes each derivation
/// with nothing holding it, and the build of the pieces kept apart can run
/// for many minutes before anything else builds: on 11 November the disk
/// guard's collection took the launcher's derivation 13 minutes into one,
/// and the switch failed when its build came to it. A derivation's own
/// path, with no outputs named, is linked as it is, with nothing built. A
/// derivation left unkept only risks that again, so a failure is said and
/// the build goes on. What the needed pieces are built from and is built
/// already is kept too, since the dry run counts it built and so lists it
/// nowhere: on 11 November the disk guard's collection took the kernel's
/// output, which nothing else held, three minutes after a dry run, and the
/// build here compiled the kernel for `boot.json`.
fn keep(config: &Config, drvs: &[String]) {
    let folder = config.evaluated_folder();
    let kept = match fs::remove_dir_all(&folder) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        _ => fs::create_dir_all(&folder),
    };
    if let Err(error) = kept {
        eprintln!(
            "keeping what the system needs: {}: {error}",
            folder.display()
        );
        return;
    }
    if drvs.is_empty() {
        return;
    }
    let mut link = nix(config);
    link.args(["build", "--out-link"]).arg(folder.join("drv"));
    if let Err(failure) = run::output(link, "keeping what the system needs", drvs) {
        eprintln!("{}", failure.why);
    }
    let built = match built_from(config, drvs) {
        Ok(built) => built,
        Err(failure) => {
            eprintln!("{}", failure.why);
            return;
        }
    };
    if built.is_empty() {
        return;
    }
    // Each is in the store, so linking it builds nothing.
    let mut link = nix(config);
    link.args(["build", "--out-link"]).arg(folder.join("built"));
    if let Err(failure) = run::output(link, "keeping what the system is built from", &built) {
        eprintln!("{}", failure.why);
    }
}

/// The outputs in the store of the derivations `drvs` are built from that
/// aren't among them.
fn built_from(config: &Config, drvs: &[String]) -> Result<Vec<String>, Failure> {
    let show = |what: &[String]| {
        let mut show = nix(config);
        show.args(["derivation", "show"]);
        run::output(show, "reading what the system is built from", what)
    };
    let needed = pieces(&show(drvs)?)?;
    let inputs: Vec<String> = needed
        .values()
        .flat_map(|piece| piece.inputs.iter())
        .filter(|input| !needed.contains_key(*input))
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if inputs.is_empty() {
        return Ok(Vec::new());
    }
    Ok(output_paths(&show(&inputs)?)?
        .into_iter()
        .filter(|path| Path::new(path).exists())
        .collect())
}

/// Every output path of the derivations `nix derivation show` gave, which
/// newer Nix names in the store and older by its whole path.
fn output_paths(shown: &str) -> Result<Vec<String>, Failure> {
    let shown: serde_json::Value = serde_json::from_str(shown)
        .map_err(|e| Failure::new(format!("reading what the system is built from: {e}")))?;
    let derivations = shown.get("derivations").unwrap_or(&shown);
    Ok(derivations
        .as_object()
        .into_iter()
        .flat_map(|derivations| derivations.values())
        .filter_map(|d| d["outputs"].as_object())
        .flat_map(|outputs| outputs.values())
        .filter_map(|output| output["path"].as_str())
        .map(stored)
        .collect())
}

/// Builds the big pieces on the builders and, beside them, the small ones
/// none of them is built from, giving what's left to build: the small
/// pieces built from a big one, and those beside it if they didn't build.
/// Neither may build here, so a builder that is down leaves the kernel for
/// another rather than this machine. On 8 November a switch built the
/// kernel alone for 94 minutes, then OpenVINO and ONNX Runtime, which
/// need nothing of it, for an hour more after.
fn beside_the_big(
    config: &Config,
    pieces: &BTreeMap<String, Piece>,
    big: &[String],
    small: Vec<String>,
    builders: Option<&str>,
) -> Result<Vec<String>, Failure> {
    let mut known = BTreeMap::new();
    let (after, beside): (Vec<String>, Vec<String>) = small
        .into_iter()
        .partition(|drv| built_from_big(drv, pieces, &mut known));
    let update = thread::current().id();
    let (big_built, beside_built) = thread::scope(|scope| {
        let alongside = (!beside.is_empty()).then(|| {
            scope.spawn(|| {
                run::helps(update);
                away(
                    config,
                    pieces,
                    &beside,
                    builders,
                    "building the small pieces beside the big on the machine's builders",
                )
            })
        });
        let big_built = away(
            config,
            pieces,
            big,
            builders,
            "building the big pieces on the machine's builders",
        );
        let beside_built = alongside.map(|building| {
            let helper = building.thread().id();
            // Nothing more is built once a big piece fails, so what builds
            // beside it is stopped rather than waited on.
            if big_built.is_err() {
                run::stop(helper, run::Granted::Ends);
            }
            let built = building
                .join()
                .unwrap_or_else(|_| Err(Failure::new("building beside the big pieces panicked")));
            run::helped(update, helper);
            built
        });
        (big_built, beside_built)
    });
    big_built.map_err(|failed| Failure {
        why: format!("{}, which never build here", failed.why),
        lines: failed.lines,
    })?;
    Ok(match beside_built {
        Some(Err(failed)) => {
            eprintln!("{}", gone_on(&failed));
            beside.into_iter().chain(after).collect()
        }
        _ => after,
    })
}

/// What the journal says of the small pieces beside the big when they
/// failed: why, and the lines that tell it, since the update goes on and
/// nothing else says them. On 11 November that step failed after 169
/// seconds with no reason in the journal, and its 328 pieces then took 12
/// minutes more.
fn gone_on(failed: &Failure) -> String {
    std::iter::once(format!(
        "{}; they're built after the big pieces instead",
        failed.why
    ))
    .chain(failed.lines.iter().map(|line| format!("  {line}")))
    .collect::<Vec<_>>()
    .join("\n")
}

/// Whether a derivation asks for `big-parallel` or is built from one that
/// does, remembering each answer in `known` as `is_kept` does.
fn built_from_big(
    drv: &str,
    pieces: &BTreeMap<String, Piece>,
    known: &mut BTreeMap<String, bool>,
) -> bool {
    if let Some(answer) = known.get(drv) {
        return *answer;
    }
    let answer = pieces.get(drv).is_some_and(|piece| {
        piece.big
            || piece
                .inputs
                .iter()
                .any(|input| built_from_big(input, pieces, known))
    });
    known.insert(drv.to_owned(), answer);
    answer
}

/// Builds pieces on builders, the daemon's when none are given, with no
/// build here allowed, trying once more when the first try lost its
/// builder. On 11 November two switches fell to building here, one of
/// them compiling for minutes, each after a single corrupted stream on the
/// tunnel to the one builder root's list names: Nix then drops that
/// builder and, with none left, says local builds are disabled. In
/// batches, each batch is a build of its own, `shown` saying what each
/// piece is built from.
fn away(
    config: &Config,
    shown: &BTreeMap<String, Piece>,
    pieces: &[String],
    builders: Option<&str>,
    what: &str,
) -> Result<(), Failure> {
    in_turn(config, shown, pieces, what, |batch, what| {
        let once = || {
            let mut away = nix(config);
            away.args(["build", "--no-link", "--max-jobs", "0"]);
            if let Some(builders) = builders {
                away.args(["--builders", builders]);
            }
            told(config, away, what, batch)
        };
        match once() {
            Err(failed) if lost_its_builder(&failed) && !run::stopping() => {
                eprintln!("{}", tried_again(what, &failed));
                once()
            }
            ran => ran,
        }
    })
}

/// Builds `pieces` with `build`, given each batch and what it's called, a
/// batch at a time when the config sets batches and they need more than
/// one, or all at once. The Nix daemon's worker serving a build grows with
/// the pieces it's given wherever they build, so one build sending a whole
/// system away can run a small machine out of memory as one building it
/// here can. A batch that fails ends it, saying why.
fn in_turn(
    config: &Config,
    shown: &BTreeMap<String, Piece>,
    pieces: &[String],
    what: &str,
    build: impl Fn(&[String], &str) -> Result<(), Failure>,
) -> Result<(), Failure> {
    let planned = match &config.batches {
        Some(batches) if pieces.len() > batches.pieces => {
            let inputs: BTreeMap<String, Vec<String>> = shown
                .iter()
                .map(|(drv, piece)| (drv.clone(), piece.inputs.clone()))
                .collect();
            batches::in_batches(pieces, &inputs, batches.pieces)
        }
        _ => return build(pieces, what),
    };
    let count = planned.len();
    for (at, batch) in planned.iter().enumerate() {
        build(batch, &format!("{what}, batch {} of {count}", at + 1))?;
    }
    Ok(())
}

/// What's said of a try that lost its builder, with the last lines Nix
/// said of it, since the try after says only its own: on 14 November the
/// first of a switch's two failed tries left no reason in the journal.
fn tried_again(what: &str, failed: &Failure) -> String {
    let mut note = format!("{what} lost its builder, so it's tried once more, after:");
    for line in &failed.lines {
        note.push_str("\n  ");
        note.push_str(line);
    }
    note
}

/// Whether a build on the builders failed because its builder went away
/// rather than because a piece did: what Nix says when a builder's
/// connection breaks, and when none is left to take a piece. A piece no
/// builder takes says the last too, and is only tried once more. Nix says
/// a write to a stream that went away as so many "bytes: Broken pipe":
/// on 12 November a switch Joel waited on failed twice so when Google's
/// tunnel to the lent builder dropped, and wasn't tried again. A piece's
/// own log saying "Broken pipe" names no bytes, so it doesn't count.
fn lost_its_builder(failed: &Failure) -> bool {
    const SAID: [&str; 4] = [
        "connection corrupted",
        "cannot build on",
        "local builds are disabled",
        "bytes: broken pipe",
    ];
    std::iter::once(&failed.why)
        .chain(&failed.lines)
        .map(|line| line.to_lowercase())
        .any(|line| SAID.iter().any(|said| line.contains(said)))
}

/// Builds pieces with `build`, saying in the journal how long it took and
/// where each piece was built, since what Nix says of a build that works is
/// otherwise dropped, and a slow switch then can't say what it waited on.
/// The build is stopped once it has said nothing for the config's
/// `silent_for`, so an update waiting on a builder that doesn't answer
/// goes on to build here or fails saying why within five minutes, rather
/// than wait as one did for 20 minutes on 8 November.
pub(crate) fn told(
    config: &Config,
    mut build: std::process::Command,
    what: &str,
    pieces: &[String],
) -> Result<(), Failure> {
    let started = Instant::now();
    // Each piece's log as it builds is what shows the build is moving.
    build.arg("-L");
    let silent = Duration::from_secs(config.silent_for);
    let ran = run::built(build, what, outputs(pieces), silent);
    let took = started.elapsed();
    match &ran {
        Ok(said) => eprintln!("{}", account(what, pieces.len(), took, said)),
        Err(_) => eprintln!(
            "{what}: {} pieces, failed after {}s",
            pieces.len(),
            took.as_secs()
        ),
    }
    ran.map(|_| ())
}

/// How many pieces a build was asked for, how long it took, and where Nix
/// says it built each, the first few by name.
fn account(what: &str, pieces: usize, took: Duration, said: &str) -> String {
    const NAMED: usize = 12;
    let built: Vec<String> = said.lines().filter_map(built_where).collect();
    let took = took.as_secs();
    let named = built[..built.len().min(NAMED)].join(", ");
    match (built.len(), built.len().saturating_sub(NAMED)) {
        (0, _) => format!("{what}: {pieces} pieces in {took}s"),
        (all, 0) => format!("{what}: {pieces} pieces in {took}s, {all} built: {named}"),
        (all, more) => {
            format!("{what}: {pieces} pieces in {took}s, {all} built: {named} and {more} more")
        }
    }
}

/// The derivation's name and its builder from a line in which Nix says it's
/// building one: `building '/nix/store/<hash>-<name>.drv' on '<builder>'...`,
/// or with no builder when it builds here.
pub(crate) fn built_where(line: &str) -> Option<String> {
    let rest = line.trim().strip_prefix("building '")?;
    let (path, rest) = rest.split_once('\'')?;
    let file = path.rsplit('/').next()?;
    let name = file.split_once('-').map_or(file, |(_, name)| name);
    let name = name.strip_suffix(".drv").unwrap_or(name);
    let place = rest
        .strip_prefix(" on '")
        .and_then(|on| on.split_once('\''))
        .map_or("here", |(builder, _)| builder);
    Some(format!("{name} on {place}"))
}

/// The piece nix last started building and hasn't copied back since, and
/// where: a small piece started beside a slow one is often done already,
/// and nix says so with `copying path '/nix/store/<hash>-<name>' from`.
/// A piece built here is never copied back, so the last one started here
/// is named, done or not. Only a copy from the piece's own builder counts,
/// so one of the same name fetched from a cache or another builder doesn't.
/// Nix names the builder with its settings when it starts a piece there,
/// `ssh-ng://hook@lent?compress=true`, but without them when it copies
/// back, `ssh-ng://hook@lent`, so the two are matched without them.
pub(crate) fn building_now(said: &str) -> Option<String> {
    let lines: Vec<&str> = said.lines().collect();
    (0..lines.len())
        .rev()
        .filter(|&at| lines[at].starts_with("building '/nix/store/"))
        .find(|&at| !copied_back(lines[at], &lines[at + 1..]))
        .and_then(|at| built_where(lines[at]))
}

/// The outputs a piece's copied path may be named for beside its name: its
/// default output, `out`, is named for the piece alone.
const OUTPUT_NAMES: [&str; 6] = ["bin", "dev", "doc", "info", "lib", "man"];

/// A store's address without its settings, the `?` and what follows.
fn without_settings(store: &str) -> &str {
    store.split_once('?').map_or(store, |(address, _)| address)
}

/// Whether a line in `later` says nix copied back an output of the piece
/// `building` started, from the builder it started on.
fn copied_back(building: &str, later: &[&str]) -> bool {
    let name = |path: &str| {
        let file = path.rsplit('/').next().unwrap_or(path);
        file.split_once('-')
            .map_or(file, |(_, name)| name)
            .to_owned()
    };
    let Some((piece, builder)) = building
        .strip_prefix("building '")
        .and_then(|rest| rest.split_once(".drv'"))
        .and_then(|(path, rest)| {
            let on = rest.strip_prefix(" on '")?.split_once('\'')?.0;
            Some((name(path), on))
        })
    else {
        return false;
    };
    later
        .iter()
        .filter_map(|line| line.strip_prefix("copying path '"))
        .filter_map(|rest| rest.split_once("' from '"))
        .filter(|(_, from)| {
            from.split_once('\'')
                .is_some_and(|(from, _)| without_settings(from) == without_settings(builder))
        })
        .map(|(path, _)| name(path))
        .any(|copied| {
            copied == piece
                || copied
                    .strip_prefix(&piece)
                    .and_then(|rest| rest.strip_prefix('-'))
                    .is_some_and(|output| OUTPUT_NAMES.contains(&output))
        })
}

/// Every output of each piece, as Nix builds them.
fn outputs(pieces: &[String]) -> impl Iterator<Item = String> + '_ {
    pieces.iter().map(|drv| format!("{drv}^*"))
}

/// Builds the kept pieces on their own builders, or, when those don't and
/// the machine may, here, small and only while it's quiet.
fn build_kept(
    config: &Config,
    shown: &BTreeMap<String, Piece>,
    kept: &[String],
) -> Result<(), Failure> {
    let apart = match &config.kept.builders {
        Some(builders) => match away(
            config,
            shown,
            kept,
            Some(builders),
            "building the kept pieces on their own builders",
        ) {
            Ok(()) => return Ok(()),
            Err(failure) => failure,
        },
        None => Failure {
            why: format!(
                "{} pieces may go only to builders of their own, and none are named",
                kept.len()
            ),
            lines: kept.iter().take(run::TAIL).cloned().collect(),
        },
    };
    // With no builders at all, so a kept piece goes to none of the daemon's.
    here(
        config,
        shown,
        kept,
        apart,
        Some(""),
        "building the kept pieces here",
    )
}

/// Why the builders didn't build what now builds here, with the last lines
/// they said.
fn fell_back(apart: &Failure) -> String {
    let mut note = format!("{}, so they build here, after:", apart.why);
    for line in &apart.lines {
        note.push_str("\n  ");
        note.push_str(line);
    }
    note
}

/// Builds pieces their builders didn't here, small, when `here` lets the
/// machine and only while it's quiet or once it has been behind main for
/// `OVERDUE`; otherwise gives why they weren't.
fn here(
    config: &Config,
    shown: &BTreeMap<String, Piece>,
    pieces: &[String],
    apart: Failure,
    builders: Option<&str>,
    what: &str,
) -> Result<(), Failure> {
    let Some(here) = &config.here else {
        return Err(apart);
    };
    let overdue = behind_for(config).filter(|behind| *behind >= OVERDUE);
    if let Some(behind) = overdue {
        eprintln!(
            "the machine has been behind main for {} minutes, so the rest builds here \
             whatever the CPU pressure",
            behind.as_secs() / 60
        );
    }
    let busy = match cpu_pressure(&config.cpu_pressure) {
        _ if overdue.is_some() => None,
        Some(waited) if waited < here.busy_at => None,
        Some(waited) => Some(format!(
            "CPU pressure here is {waited:.1}%, not below {}%",
            here.busy_at
        )),
        None => Some("CPU pressure here can't be read".to_owned()),
    };
    if let Some(busy) = busy {
        return Err(Failure {
            why: format!("{}, and {busy}, so they wait", apart.why),
            lines: apart.lines,
        });
    }
    // The build here may well succeed, and then nothing else would say why
    // the builders didn't: on 9 November a kept build lost 391s to a cause
    // no line kept.
    eprintln!("{}", fell_back(&apart));
    let small = |pieces: &[String], builders: Option<&str>, what: &str| {
        in_turn(config, shown, pieces, what, |batch, what| {
            let mut local = nix(config);
            local.args(["build", "--no-link"]);
            if let Some(builders) = builders {
                local.args(["--builders", builders]);
            }
            local.args(["--max-jobs", &here.max_jobs.to_string()]);
            local.args(["--cores", &here.cores.to_string()]);
            told(config, local, what, batch)
        })
    };
    if builders == Some("") {
        return small(pieces, builders, what);
    }
    // Nix offers each piece to a builder with room before building it
    // here, so with the builders given, what failed on them went back to
    // them: on 14 November a test that ran out of time on the Mac's VM
    // failed there twice more in the build meant for the laptop. Only what
    // this machine can't build goes to them now, first, so a piece of its
    // own built from one finds it built.
    let (theirs, ours) = match local(config) {
        Ok(local) => theirs_and_ours(shown, pieces, &local),
        Err(failure) => {
            eprintln!("{}, so the builders take what they will", failure.why);
            (pieces.to_vec(), Vec::new())
        }
    };
    if !theirs.is_empty() {
        small(
            &theirs,
            builders,
            &format!("{what}, what only the builders take"),
        )?;
    }
    if ours.is_empty() {
        return Ok(());
    }
    small(&ours, Some(""), what)
}

/// How long the machine has been behind main, from when an update first
/// built a main it doesn't run.
fn behind_for(config: &Config) -> Option<Duration> {
    fs::metadata(config.behind_file())
        .and_then(|meta| meta.modified())
        .ok()?
        .elapsed()
        .ok()
}

/// The share of the last minute that some runnable task waited for a CPU,
/// from Linux's `some ... avg60=` line, when it can be read. This rather
/// than the load average, which counts every runnable task and every one
/// waiting on a disk: on 7 November, with a hundred sessions open, it
/// held at 34 to 38 all evening, so the one small piece no builder took
/// waited rather than build. changed-checks gates on the same line.
fn cpu_pressure(file: &Path) -> Option<f64> {
    let text = fs::read_to_string(file).ok()?;
    let some = text.lines().find(|line| line.starts_with("some "))?;
    some.split_whitespace()
        .find_map(|field| field.strip_prefix("avg60="))?
        .parse()
        .ok()
}

/// The derivations a dry run says it would build, by their paths.
fn to_build(said: &str) -> Vec<String> {
    let mut building = false;
    let mut needed = Vec::new();
    for line in said.lines() {
        let line = line.trim();
        if line.ends_with("will be built:") {
            building = true;
        } else if line.contains("will be fetched") {
            building = false;
        } else if building
            && line.starts_with('/')
            && Path::new(line).extension().is_some_and(|e| e == "drv")
        {
            needed.push(line.to_owned());
        }
    }
    needed
}

/// What `nix derivation show` says of one derivation.
pub(crate) struct Piece {
    names: Vec<String>,
    light: bool,
    /// Whether it asks for `big-parallel`, as nixpkgs' kernel does.
    big: bool,
    /// The system it builds for, such as `x86_64-linux`.
    system: String,
    /// The features it asks of whatever builds it.
    features: Vec<String>,
    /// The derivations it's built from, by their paths.
    pub(crate) inputs: Vec<String>,
}

/// What this machine builds itself, as Nix's settings say: the systems it
/// runs and the features it has.
pub(crate) struct Local {
    systems: Vec<String>,
    features: Vec<String>,
}

impl Local {
    /// Reads `nix config show --json`, each setting's `value`.
    fn from_settings(shown: &str) -> Result<Local, Failure> {
        let shown: serde_json::Value = serde_json::from_str(shown)
            .map_err(|e| Failure::new(format!("reading what this machine builds: {e}")))?;
        let words = |name: &str| -> Vec<String> {
            let value = &shown[name]["value"];
            value
                .as_array()
                .map(|all| {
                    all.iter()
                        .filter_map(|w| w.as_str())
                        .map(str::to_owned)
                        .collect()
                })
                .or_else(|| value.as_str().map(|one| vec![one.to_owned()]))
                .unwrap_or_default()
        };
        let systems: Vec<String> = words("system")
            .into_iter()
            .chain(words("extra-platforms"))
            .collect();
        if systems.is_empty() {
            return Err(Failure::new(
                "reading what this machine builds: Nix names no system",
            ));
        }
        Ok(Local {
            systems,
            features: words("system-features"),
        })
    }

    /// Whether Nix would build `piece` here: its system is one this
    /// machine runs, or Nix's own, and it asks for no feature it lacks.
    fn builds(&self, piece: &Piece) -> bool {
        (piece.system == "builtin" || self.systems.contains(&piece.system))
            && piece.features.iter().all(|f| self.features.contains(f))
    }
}

/// Of `pieces`, those only builders take, then those this machine builds
/// itself. A piece `shown` doesn't name stays with the builders, as every
/// piece did before.
fn theirs_and_ours(
    shown: &BTreeMap<String, Piece>,
    pieces: &[String],
    local: &Local,
) -> (Vec<String>, Vec<String>) {
    pieces
        .iter()
        .cloned()
        .partition(|drv| !shown.get(drv).is_some_and(|piece| local.builds(piece)))
}

/// What this machine builds itself, from Nix's settings, or why that
/// can't be read.
fn local(config: &Config) -> Result<Local, Failure> {
    let shown = run::output(
        nix(config),
        "reading what this machine builds",
        ["config", "show", "--json"],
    )?;
    Local::from_settings(&shown)
}

/// The derivations `nix derivation show` gave, by their paths. Newer Nix
/// keys them by name under `derivations` and lists what each is built from
/// under `inputs.drvs`; older keys them by path at the top, under
/// `inputDrvs`.
pub(crate) fn pieces(shown: &str) -> Result<BTreeMap<String, Piece>, Failure> {
    let shown: serde_json::Value = serde_json::from_str(shown)
        .map_err(|e| Failure::new(format!("reading what the system needs: {e}")))?;
    let derivations = shown.get("derivations").unwrap_or(&shown);
    let derivations = derivations
        .as_object()
        .ok_or_else(|| Failure::new("reading what the system needs: no derivations"))?;
    Ok(derivations
        .iter()
        .map(|(key, d)| {
            let names = [&d["name"], &d["env"]["pname"]]
                .iter()
                .filter_map(|n| n.as_str())
                .map(str::to_owned)
                .collect();
            let inputs = d["inputs"]["drvs"]
                .as_object()
                .or_else(|| d["inputDrvs"].as_object())
                .map(|drvs| drvs.keys().map(|k| stored(k)).collect())
                .unwrap_or_default();
            let features = features(d);
            let piece = Piece {
                names,
                light: is_light(d),
                big: features.iter().any(|f| f == "big-parallel"),
                system: d["system"].as_str().unwrap_or_default().to_owned(),
                features,
                inputs,
            };
            (stored(key), piece)
        })
        .collect())
}

/// Whether nixpkgs marks a derivation to build where it's asked for: in
/// its environment as `"1"`, or, when its attributes are structured, as
/// writeText's are, as `true` among them. Newer Nix shows those under
/// `structuredAttrs`; older keeps them as JSON text in `env.__json`.
fn is_light(derivation: &serde_json::Value) -> bool {
    derivation["env"]["preferLocalBuild"].as_str() == Some("1")
        || structured(derivation)["preferLocalBuild"].as_bool() == Some(true)
}

/// The features a derivation asks for, such as `big-parallel`, in its
/// environment as words or in its structured attributes as a list.
fn features(derivation: &serde_json::Value) -> Vec<String> {
    if let Some(words) = derivation["env"]["requiredSystemFeatures"]
        .as_str()
        .filter(|words| !words.trim().is_empty())
    {
        return words.split_whitespace().map(str::to_owned).collect();
    }
    structured(derivation)["requiredSystemFeatures"]
        .as_array()
        .map(|all| {
            all.iter()
                .filter_map(|f| f.as_str())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// A derivation's structured attributes, from `__json` in older Nix's
/// environment or `structuredAttrs` in newer's, or null when it has none.
fn structured(derivation: &serde_json::Value) -> serde_json::Value {
    derivation["env"]["__json"]
        .as_str()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(text).ok())
        .unwrap_or_else(|| derivation["structuredAttrs"].clone())
}

/// A derivation's path, given by its path or its name in the store.
fn stored(key: &str) -> String {
    if key.starts_with('/') {
        key.to_owned()
    } else {
        format!("/nix/store/{key}")
    }
}

/// Of the needed derivations, the ones not marked to build where they're
/// asked for: first those `kept` names, then those built from none of them.
/// The ones built from a kept one are in neither.
fn heavy(
    pieces: &BTreeMap<String, Piece>,
    needed: &[String],
    kept: &[String],
) -> (Vec<String>, Vec<String>) {
    let mut known = BTreeMap::new();
    let mut held = Vec::new();
    let mut rest = Vec::new();
    for drv in needed {
        if pieces.get(drv).is_none_or(|p| p.light) {
            continue;
        }
        if pieces.get(drv).is_some_and(|p| named(p, kept)) {
            held.push(drv.clone());
        } else if !is_kept(drv, pieces, kept, &mut known) {
            rest.push(drv.clone());
        }
    }
    (held, rest)
}

/// Whether a derivation is named by `kept` or built from one that is,
/// remembering each answer in `known`, since the system's pieces share
/// most of what they're built from.
fn is_kept(
    drv: &str,
    pieces: &BTreeMap<String, Piece>,
    kept: &[String],
    known: &mut BTreeMap<String, bool>,
) -> bool {
    if kept.is_empty() {
        return false;
    }
    if let Some(answer) = known.get(drv) {
        return *answer;
    }
    let answer = pieces.get(drv).is_some_and(|piece| {
        named(piece, kept)
            || piece
                .inputs
                .iter()
                .any(|input| is_kept(input, pieces, kept, known))
    });
    known.insert(drv.to_owned(), answer);
    answer
}

/// Whether one of `kept`'s patterns names the piece.
fn named(piece: &Piece, kept: &[String]) -> bool {
    piece
        .names
        .iter()
        .any(|name| kept.iter().any(|pattern| matches(pattern, name)))
}

/// Whether `name` is what `pattern` says, where `*` stands for any run of
/// characters, none included.
fn matches(pattern: &str, name: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == name,
        Some((first, after)) => {
            let Some(left) = name.strip_prefix(first) else {
                return false;
            };
            (0..=left.len())
                .filter(|&at| left.is_char_boundary(at))
                .any(|at| matches(after, &left[at..]))
        }
    }
}

/// The system the machine runs, which its activation moved to, rather
/// than the profile, which a switch moves first: on 17 November a Mac's
/// activation died after its profile moved, and every update after it
/// found the profile already at main and said nothing changed.
pub fn current(config: &Config) -> Option<PathBuf> {
    fs::canonicalize(&config.current).ok()
}

/// Whether the machine runs `built`, or one of its specialisations, which
/// NixOS runs in its stead when the machine was switched to one.
pub fn runs(config: &Config, built: &Path) -> bool {
    current(config).is_some_and(|current| is_or_specialises(&current, built))
}

/// Whether `current`, a canonical path, is `built` or one of its
/// specialisations, which NixOS runs or boots in its stead when the
/// machine was switched to one.
pub fn is_or_specialises(current: &Path, built: &Path) -> bool {
    fs::canonicalize(built).is_ok_and(|built| built == current)
        || fs::read_dir(built.join("specialisation")).is_ok_and(|mut specialisations| {
            specialisations.any(|entry| {
                entry.is_ok_and(|entry| {
                    fs::canonicalize(entry.path()).is_ok_and(|special| special == current)
                })
            })
        })
}

/// The system to go back to from a switch begun now: what runs, or, when
/// that's a specialisation of what the profile names, the profile's, since
/// a specialisation's own system holds none and booting it would lose
/// them.
pub fn went_from(config: &Config) -> Option<PathBuf> {
    match profiled(config) {
        Some(profiled) if runs(config, &profiled) => Some(profiled),
        _ => current(config),
    }
}

/// The system the profile names, which the machine boots and rolls back
/// by: one a switch that died left elsewhere than what runs.
pub fn profiled(config: &Config) -> Option<PathBuf> {
    fs::canonicalize(&config.profile).ok()
}

/// Points the profile at `system` and switches the machine to it live.
///
/// On NixOS a new kernel, initrd or kernel parameters can only come with a
/// boot, so the system runs now on the kernel the machine booted, as
/// NixOS's own switch does: its modules are still loaded from the booted
/// system, and the boot loader starts the new kernel next time. The switch
/// says so as the restart it needs. With a boot check, such a system is
/// only activated, and the boot loader keeps what it had until the check
/// passes: on 15 November switch968 made a new initrd the boot default
/// that nothing had booted.
pub fn switch(config: &Config, system: &Path) -> Result<Switched, Failure> {
    let previous = current(config);
    set_profile(config, system)?;
    match config.kind {
        Kind::Nixos => {
            let waits = next_boot(config, system);
            let unbooted = waits.is_some() && config.boot_check.is_some();
            // It says what it stopped, started and restarted on its error
            // stream.
            let said = run::said(
                run::command(&system.join("bin/switch-to-configuration"), &config.state),
                "switching",
                [if unbooted { "test" } else { "switch" }],
            )
            .map_err(|failure| with_journals(config, failure))?;
            Ok(Switched {
                applied: Applied::Now,
                restart: waits,
                restarted: restarted_units(&said),
                unbooted,
            })
        }
        Kind::Darwin => {
            let restarted = previous
                .as_deref()
                .map(|p| changed_daemons(p, system))
                .unwrap_or_default();
            run::logged(
                run::command(&system.join("activate"), &config.state),
                "switching",
                std::iter::empty::<&str>(),
                &activation_log(config),
            )?;
            Ok(Switched {
                applied: Applied::Now,
                restart: None,
                restarted,
                unbooted: false,
            })
        }
    }
}

/// What only the next boot brings in switching to NixOS system `system`
/// from the one the machine booted, as `for_next_boot` says it.
fn next_boot(config: &Config, system: &Path) -> Option<String> {
    let booted = &config.booted;
    booted
        .exists()
        .then(|| for_next_boot(booted, system))
        .flatten()
}

/// Whether switching to `system` makes it the boot default at once, as
/// NixOS's switch does for one that needn't wait on its boot check.
pub fn boots_at_once(config: &Config, system: &Path) -> bool {
    matches!(config.kind, Kind::Nixos)
        && (config.boot_check.is_none() || next_boot(config, system).is_none())
}

/// How many units a failed switch quotes, and how many of each one's
/// last lines.
const UNITS_QUOTED: usize = 3;
const JOURNAL_LINES: &str = "10";

/// `failure` with the last lines of each unit it says failed, read before
/// the machine goes back, which would start them again: on 16 November two
/// switches said only that home-manager failed, and finding the step it
/// hung on took an hour.
fn with_journals(config: &Config, mut failure: Failure) -> Failure {
    let Some(journalctl) = &config.tools.journalctl else {
        return failure;
    };
    for unit in failed_units(&failure.lines).into_iter().take(UNITS_QUOTED) {
        let mut command = run::command(journalctl, &config.state);
        command.args(["-u", &unit, "-n", JOURNAL_LINES, "-o", "cat", "--no-pager"]);
        // The journal only adds to what's said, so one that can't be read
        // leaves the failure as it was.
        if let Ok(said) = run::output(command, "reading a unit's journal", ["-q"]) {
            failure.lines.extend(
                said.lines()
                    .filter(|line| !line.trim().is_empty())
                    .map(|line| format!("{unit}: {line}")),
            );
        }
    }
    failure
}

/// The units switch-to-configuration says failed, in its last lines.
fn failed_units(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|l| l.strip_prefix("warning: the following units failed: "))
        .flat_map(|units| units.split(", "))
        .map(|u| u.trim().to_owned())
        .filter(|u| !u.is_empty())
        .collect()
}

/// Switches back to `system`, the one the machine left. One `unchecked`,
/// whose boot check failed or never ended, is only activated, as `switch`
/// activates it: going back with `switch` made it the boot default that
/// nothing had checked. Whether a system waits on its boot check can't
/// say so, since the booted system may be many switches old, and a system
/// that passed its check since would be left off the boot default.
pub fn go_back(config: &Config, system: &Path, unchecked: bool) -> Result<(), Failure> {
    set_profile(config, system)?;
    match config.kind {
        Kind::Nixos => run::output(
            run::command(&system.join("bin/switch-to-configuration"), &config.state),
            "switching back",
            [if unchecked { "test" } else { "switch" }],
        ),
        Kind::Darwin => run::logged(
            run::command(&system.join("activate"), &config.state),
            "switching back",
            std::iter::empty::<&str>(),
            &activation_log(config),
        ),
    }
    .map(|_| ())
}

/// Where a Mac's activation writes what it says, which outlives the
/// daemon it may stop, as pipes to that daemon wouldn't.
fn activation_log(config: &Config) -> PathBuf {
    config.state.join("activation.log")
}

/// A system update-to-main built, and what it built it from.
pub struct Built<'a> {
    /// The system's path in the store.
    pub system: &'a Path,
    /// The flake reference and output it was built from, as `build` took.
    pub flake: &'a str,
    /// The words overriding the followed inputs it was built with.
    pub overrides: &'a [String],
}

/// Runs the boot check on `built`, main's `commit`, which runs but isn't
/// yet what the machine boots, and once it passes makes it the boot
/// default. Beside the system's path the check is told, in its
/// environment, the commit, the flake reference without its output, and
/// the override words a line each, so one that builds a test of the
/// system builds it from the same tree and inputs: the path alone names
/// neither.
pub fn boot_once_checked(config: &Config, built: &Built, commit: &str) -> Result<(), Failure> {
    let system = built.system;
    if let Some(check) = &config.boot_check
        && let Some((program, args)) = check.split_first()
    {
        let output = format!("#{}", config.output);
        let flake = built.flake.strip_suffix(&output).unwrap_or(built.flake);
        let mut command = run::command(Path::new(program), &config.state);
        // A nix it runs fetches a git+file flake with git, as
        // update-to-main's own nix does.
        git_first(config, &mut command);
        command
            .args(args)
            .env("UPDATE_TO_MAIN_COMMIT", commit)
            .env("UPDATE_TO_MAIN_FLAKE", flake)
            .env("UPDATE_TO_MAIN_OVERRIDES", built.overrides.join("\n"));
        let what = format!("the boot check `{}`", check.join(" "));
        run::output(command, &what, [system])?;
    }
    run::said(
        run::command(&system.join("bin/switch-to-configuration"), &config.state),
        "making it what the machine boots",
        ["boot"],
    )
    .map(|_| ())
}

/// Runs the health commands until each has succeeded once in a row of
/// tries, or `health_within` seconds pass.
pub fn healthy(config: &Config) -> Result<(), Failure> {
    let deadline = Instant::now() + Duration::from_secs(config.health_within);
    loop {
        let mut last = None;
        for check in &config.health {
            let Some((program, args)) = check.split_first() else {
                continue;
            };
            if let Err(failure) = run::output(
                run::command(Path::new(program), &config.state),
                &format!("the health check `{}`", check.join(" ")),
                args,
            ) {
                last = Some(failure);
                break;
            }
        }
        match last {
            None => return Ok(()),
            Some(failure) if Instant::now() >= deadline => return Err(failure),
            Some(_) => thread::sleep(HEALTH_EVERY),
        }
    }
}

/// Points the profile at `system`, as a generation of its own, newest of all.
pub fn set_profile(config: &Config, system: &Path) -> Result<(), Failure> {
    let mut nix_env = run::command(&config.tools.nix_env, &config.state);
    nix_env.arg("--profile").arg(&config.profile).arg("--set");
    run::output(nix_env, "pointing the profile at the system", [system]).map(|_| ())
}

/// What only the next boot brings in switching from NixOS system `a` to
/// `b`, as the restart it needs, naming the kernel, initrd or kernel
/// parameters that differ; none when they boot the same.
fn for_next_boot(a: &Path, b: &Path) -> Option<String> {
    let same = |f: &str| fs::canonicalize(a.join(f)).ok() == fs::canonicalize(b.join(f)).ok();
    let params = |s: &Path| fs::read_to_string(s.join("kernel-params")).ok();
    let changed: Vec<&str> = [
        (!same("kernel")).then_some("kernel"),
        (!same("initrd")).then_some("initrd"),
        (params(a) != params(b)).then_some("kernel parameters"),
    ]
    .into_iter()
    .flatten()
    .collect();
    match changed.as_slice() {
        [] => None,
        [one] => Some(format!("its {one} changed")),
        [first @ .., last] => Some(format!("its {} and {last} changed", first.join(", "))),
    }
}

/// The units switch-to-configuration says it restarted, or stopped and
/// started again, as it does a changed service unless that says otherwise.
pub fn restarted_units(said: &str) -> Vec<String> {
    let units = |prefix: &str| -> Vec<String> {
        said.lines()
            .filter_map(|l| l.strip_prefix(prefix))
            .flat_map(|units| units.split(", "))
            .map(|u| u.trim().to_owned())
            .filter(|u| !u.is_empty())
            .collect()
    };
    let started = units("starting the following units: ");
    let mut restarted = units("restarting the following units: ");
    let again: Vec<String> = units("stopping the following units: ")
        .into_iter()
        .filter(|u| started.contains(u) && !restarted.contains(u))
        .collect();
    restarted.extend(again);
    restarted
}

/// Whether a daemon's definition differs between two systems, or only one
/// has it, so switching from `old` to `new` restarts it: a systemd unit's
/// file and its drop-ins on NixOS, a launchd plist on a Mac.
pub fn daemon_changed(kind: Kind, old: &Path, new: &Path, name: &str) -> bool {
    match kind {
        Kind::Nixos => {
            let unit = |system: &Path| {
                let units = system.join("etc/systemd/system");
                (
                    fs::read_to_string(units.join(name)).ok(),
                    folder(&units.join(format!("{name}.d"))),
                )
            };
            unit(old) != unit(new)
        }
        Kind::Darwin => {
            let plist = |system: &Path| {
                fs::read_to_string(system.join(format!("Library/LaunchDaemons/{name}.plist"))).ok()
            };
            plist(old) != plist(new)
        }
    }
}

/// Whether switching from `old` to `new` restarts an account's unit:
/// home-manager restarts one whose file or drop-ins changed, or that only
/// one system has, unless sd-switch keeps the new unit running as it was,
/// as the sessions' kitty holding every session's window is (2026-11-21).
/// Each system's `home-manager-<account>.service` names the generation
/// whose home holds the unit's file.
pub fn account_unit_restarts(old: &Path, new: &Path, account: &str, name: &str) -> bool {
    let unit = |system: &Path| {
        let Some(generation) = home_generation(system, account) else {
            return (None, BTreeMap::new());
        };
        let units = generation.join("home-files/.config/systemd/user");
        (
            fs::read_to_string(units.join(name)).ok(),
            folder(&units.join(format!("{name}.d"))),
        )
    };
    let (before, after) = (unit(old), unit(new));
    let kept = after
        .0
        .as_deref()
        .is_some_and(|file| keeps_old(file, &after.1));
    before != after && !kept
}

/// Whether sd-switch keeps a changed unit running as it was, read in its
/// order (sd-switch 0.6.4's `UnitFile::switch_method`): a unit refusing a
/// manual start is stopped; a set `X-SwitchMethod` decides; else the legacy
/// keys, where `X-ReloadIfChanged=true` reloads before
/// `X-RestartIfChanged=false` keeps. A drop-in that won't read as text
/// keeps nothing, since sd-switch fails on it rather than skip it, and its
/// method can't be known.
fn keeps_old(file: &str, drop_ins: &BTreeMap<String, Option<String>>) -> bool {
    const YES: &[&str] = &["1", "yes", "y", "true", "t", "on"];
    const NO: &[&str] = &["0", "no", "n", "false", "f", "off"];
    if drop_ins
        .iter()
        .any(|(name, text)| is_drop_in(name) && text.is_none())
    {
        return false;
    }
    let says = |key| unit_says(file, drop_ins, key);
    let is = |key, truth: &[&str]| {
        says(key).is_some_and(|value| truth.contains(&value.to_ascii_lowercase().as_str()))
    };
    if is("RefuseManualStart", YES) {
        return false;
    }
    match says("X-SwitchMethod") {
        Some(method) => method == "keep-old",
        None => !is("X-ReloadIfChanged", YES) && is("X-RestartIfChanged", NO),
    }
}

/// Whether a file in a unit's `.d` folder is one of its drop-ins: `.conf`
/// alone, as written, as sd-switch and systemd read them; `.CONF` isn't.
fn is_drop_in(name: &str) -> bool {
    Path::new(name).extension().is_some_and(|e| e == "conf")
}

/// What a unit's `[Unit]` section says `key` is, as sd-switch reads it, as
/// systemd does: the file, then its `.conf` drop-ins in name order, the
/// last saying it winning, so a drop-in setting another method is heard.
fn unit_says(file: &str, drop_ins: &BTreeMap<String, Option<String>>, key: &str) -> Option<String> {
    let mut said = None;
    let read = std::iter::once(file).chain(
        drop_ins
            .iter()
            .filter(|(name, _)| is_drop_in(name))
            .filter_map(|(_, text)| text.as_deref()),
    );
    for text in read {
        let mut in_unit = false;
        for line in text.lines().map(str::trim) {
            if line.starts_with('[') {
                in_unit = line == "[Unit]";
            } else if let Some((name, value)) = line.split_once('=')
                && in_unit
                && name.trim() == key
            {
                said = Some(value.trim().to_owned());
            }
        }
    }
    said
}

/// The home-manager generation a NixOS system activates for an account, as
/// its `home-manager-<account>.service` gives it to the last word it runs.
fn home_generation(system: &Path, account: &str) -> Option<PathBuf> {
    let unit = system.join(format!("etc/systemd/system/home-manager-{account}.service"));
    fs::read_to_string(unit)
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix("ExecStart="))?
        .split_whitespace()
        .last()
        .map(PathBuf::from)
}

/// Whether a path in a system leads somewhere else in another, or only one
/// has it, as a NixOS system's `kernel` does when it boots another kernel.
pub fn path_changed(old: &Path, new: &Path, path: &str) -> bool {
    fs::canonicalize(old.join(path)).ok() != fs::canonicalize(new.join(path)).ok()
}

/// Each file in a folder by its name, with what it holds.
fn folder(path: &Path) -> BTreeMap<String, Option<String>> {
    let Ok(entries) = fs::read_dir(path) else {
        return BTreeMap::new();
    };
    entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            Some((name, fs::read_to_string(e.path()).ok()))
        })
        .collect()
}

/// The labels of the launchd daemons whose definition differs between two
/// nix-darwin systems, or that only the new one has: those activate
/// restarts, such as the Linux VM when its guest changed.
pub fn changed_daemons(old: &Path, new: &Path) -> Vec<String> {
    let old = daemons(old);
    daemons(new)
        .into_iter()
        .filter(|(label, plist)| old.get(label) != Some(plist))
        .map(|(label, _)| label)
        .collect()
}

fn daemons(system: &Path) -> BTreeMap<String, Option<String>> {
    let Ok(entries) = fs::read_dir(system.join("Library/LaunchDaemons")) else {
        return BTreeMap::new();
    };
    entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let label = name.strip_suffix(".plist")?.to_owned();
            Some((label, fs::read_to_string(e.path()).ok()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plans_fallback_says_nixs_innermost_error_not_the_code_after_it() {
        let failure = Failure {
            why: "reading the commit's build settings failed".to_owned(),
            lines: [
                "error:",
                "       ... while evaluating the attribute 'planWith'",
                "       error: attribute 'planWith' missing",
                "       at /nix/store/x-source/flake.nix:3:5:",
                "            3|     planWith = cfg.plan;",
                "             |     ^",
            ]
            .map(str::to_owned)
            .to_vec(),
        };
        assert_eq!(
            innermost(&failure).trim(),
            "error: attribute 'planWith' missing"
        );
        assert_eq!(
            innermost(&Failure::new("no output")),
            "no output",
            "a failure with no lines didn't say its reason"
        );
        let cut = Failure {
            why: "reading the commit's build settings failed".to_owned(),
            lines: [
                "error:",
                "       ... while evaluating the attribute 'planWith'",
            ]
            .map(str::to_owned)
            .to_vec(),
        };
        assert_eq!(
            innermost(&cut).trim(),
            "... while evaluating the attribute 'planWith'",
            "a bare error: was said over the trace after it"
        );
    }

    #[test]
    fn builders_naming_a_file_that_isnt_here_are_missing() {
        let here = std::env::current_exe().expect("the test knows its own path");
        let here = here.to_str().expect("the test's path is text");
        assert_eq!(
            missing_file("@/nix/store/00000000000000000000000000000000-not-built"),
            Some("/nix/store/00000000000000000000000000000000-not-built"),
            "a store file not built yet"
        );
        assert_eq!(
            missing_file("@/run/00000000-builders-not-written"),
            Some("/run/00000000-builders-not-written"),
            "a file in /run the installed system doesn't write"
        );
        assert_eq!(
            missing_file(&format!("@{here}")),
            None,
            "a file that's here"
        );
        assert_eq!(
            missing_file("ssh://its-own"),
            None,
            "builders written inline"
        );
        assert_eq!(
            missing_file(&format!("ssh://its-own x86_64-linux {here} 4")),
            None,
            "an inline builder whose key is here"
        );
        assert_eq!(
            missing_file("ssh://its-own x86_64-linux - 4"),
            None,
            "an inline builder naming no key"
        );
        assert_eq!(
            missing_file("ssh://its-own x86_64-linux /etc/00000000-key-not-written 4"),
            Some("/etc/00000000-key-not-written"),
            "an inline builder whose key the installed system doesn't write"
        );
        assert_eq!(
            missing_file(&format!(
                "@{here}; @/nix/store/00000000000000000000000000000000-not-built"
            )),
            Some("/nix/store/00000000000000000000000000000000-not-built"),
            "a missing file among other entries"
        );
        assert_eq!(
            missing_file("ssh://its-own\n@/nix/store/00000000000000000000000000000000-not-built"),
            Some("/nix/store/00000000000000000000000000000000-not-built"),
            "a missing file on a line of its own"
        );
    }

    /// A plan as a commit's planWith gives it, building elsewhere or not,
    /// with `builders` and `kept` builders as given, keeping a name where
    /// it has kept builders.
    fn a_plan(elsewhere: bool, builders: Option<&str>, kept: Option<&str>) -> Plan {
        let names: Vec<&str> = kept.map(|_| "secret*").into_iter().collect();
        serde_json::from_value(serde_json::json!({
            "elsewhere": elsewhere,
            "builders": builders,
            "kept": { "names": names, "builders": kept },
            "here": null,
            "batches": null,
        }))
        .expect("a plan of every field reads")
    }

    #[test]
    fn a_plan_naming_a_missing_file_is_missing_only_where_it_builds_elsewhere() {
        let file = "/nix/store/00000000000000000000000000000000-not-built";
        let named = format!("@{file}");
        assert_eq!(
            missing(&a_plan(true, Some(&named), None)),
            Some(file),
            "the builders' missing file wasn't seen"
        );
        assert_eq!(
            missing(&a_plan(true, None, Some(&named))),
            Some(file),
            "the kept builders' missing file wasn't seen"
        );
        assert_eq!(
            missing(&a_plan(false, Some(&named), Some(&named))),
            None,
            "a plan building here alone fell back over builders it never reads"
        );
        let mut keeps_none = a_plan(true, None, Some(&named));
        keeps_none.kept.names.clear();
        assert_eq!(
            missing(&keeps_none),
            None,
            "kept builders with no name kept, so never read, held the plan back"
        );
        assert_eq!(
            missing(&a_plan(true, Some("ssh://its-own"), None)),
            None,
            "builders written inline were taken for a file"
        );
    }

    #[test]
    fn what_a_dry_run_would_build_is_read_and_what_it_would_fetch_isnt() {
        let said = "these 2 derivations will be built:\n  /nix/store/a-one.drv\n  \
                    /nix/store/b-two.drv\nthis path will be fetched (1.0 MiB download):\n  \
                    /nix/store/c-three\nwarning: something\n";
        assert_eq!(
            to_build(said),
            ["/nix/store/a-one.drv", "/nix/store/b-two.drv"]
        );
        assert_eq!(
            to_build("this path will be fetched:\n  /nix/store/c.drv\n"),
            [] as [std::string::String; 0]
        );
    }

    #[test]
    fn a_try_that_lost_its_builder_says_what_nix_said_of_it() {
        let lost = Failure {
            why: "building the system on the machine's builders failed (exit status: 1)".to_owned(),
            lines: vec![
                "error: cannot build on 'ssh-ng://far': connection closed".to_owned(),
                "Reason: local builds are disabled (max-jobs = 0)".to_owned(),
            ],
        };
        assert_eq!(
            tried_again("building the system on the machine's builders", &lost),
            "building the system on the machine's builders lost its builder, so it's tried \
             once more, after:\n  error: cannot build on 'ssh-ng://far': connection \
             closed\n  Reason: local builds are disabled (max-jobs = 0)"
        );
    }

    #[test]
    fn a_build_that_falls_back_here_says_why_the_builders_didnt() {
        let apart = Failure {
            why: "building the kept pieces on their own builders failed (exit status: 1)"
                .to_owned(),
            lines: vec![
                "error: path '/nix/store/a-defmt' is required".to_owned(),
                "copying path '/nix/store/a-defmt'".to_owned(),
            ],
        };
        assert_eq!(
            fell_back(&apart),
            "building the kept pieces on their own builders failed (exit status: 1), so \
             they build here, after:\n  error: path '/nix/store/a-defmt' is required\n  \
             copying path '/nix/store/a-defmt'"
        );
    }

    #[test]
    fn what_this_machine_builds_itself_builds_here_and_only_the_rest_goes_to_builders() {
        // On 14 November a test that ran out of time on the builder failed
        // the same way twice more, since the build here still offered
        // every piece to it first.
        let local = Local::from_settings(
            r#"{"system": {"value": "x86_64-linux"},
                "extra-platforms": {"value": ["i686-linux"]},
                "system-features": {"value": ["benchmark", "big-parallel", "kvm"]}}"#,
        )
        .unwrap();
        let shown = pieces(
            r#"{"derivations": {
            "a-sound.drv": {"system": "x86_64-linux", "env": {}},
            "b-kernel.drv": {"system": "x86_64-linux",
                "env": {"requiredSystemFeatures": "big-parallel"}},
            "c-older.drv": {"system": "i686-linux", "env": {}},
            "d-mac.drv": {"system": "aarch64-darwin", "env": {}},
            "e-gpu.drv": {"system": "x86_64-linux", "env": {},
                "structuredAttrs": {"requiredSystemFeatures": ["cuda"]}},
            "f-fetched.drv": {"system": "builtin", "env": {}}}}"#,
        )
        .unwrap();
        let store = |names: &[&str]| -> Vec<String> {
            names
                .iter()
                .map(|n| format!("/nix/store/{n}.drv"))
                .collect()
        };
        let all = store(&[
            "a-sound",
            "b-kernel",
            "c-older",
            "d-mac",
            "e-gpu",
            "f-fetched",
            "g-unshown",
        ]);
        assert_eq!(
            theirs_and_ours(&shown, &all, &local),
            (
                store(&["d-mac", "e-gpu", "g-unshown"]),
                store(&["a-sound", "b-kernel", "c-older", "f-fetched"])
            )
        );
        assert!(
            Local::from_settings("{}").is_err(),
            "settings naming no system leave every piece with the builders"
        );
    }

    fn every(shown: &str) -> Vec<String> {
        pieces(shown).unwrap().into_keys().collect()
    }

    #[test]
    fn a_build_says_how_long_it_took_and_where_each_piece_was_built() {
        let said = "these 2 derivations will be built:\n  /nix/store/a-reader.drv\n  \
                    /nix/store/b-links.drv\n\
                    building '/nix/store/0abc-reader-0.1.0.drv' on 'ssh-ng://far'...\n\
                    copying path '/nix/store/0def-reader-0.1.0' from 'ssh-ng://far'...\n\
                    building '/nix/store/0ghi-links.drv'...\n";
        assert_eq!(
            account(
                "building on the builders",
                2,
                Duration::from_secs(734),
                said
            ),
            "building on the builders: 2 pieces in 734s, 2 built: \
             reader-0.1.0 on ssh-ng://far, links on here"
        );
        assert_eq!(
            account("building here", 3, Duration::from_secs(5), ""),
            "building here: 3 pieces in 5s",
            "a build that built nothing says only its time"
        );
    }

    #[test]
    fn a_long_build_names_its_first_pieces_and_counts_the_rest() {
        let said = (0..14)
            .map(|n| format!("building '/nix/store/0h-p{n}.drv'..."))
            .collect::<Vec<_>>()
            .join("\n");
        let line = account("building here", 14, Duration::from_secs(1), &said);
        assert!(line.ends_with("p11 on here and 2 more"), "{line}");
    }

    #[test]
    fn only_what_nixpkgs_marks_light_stays_here() {
        let newer = r#"{"derivations": {
            "a-light.drv": {"env": {"preferLocalBuild": "1"}},
            "b-heavy.drv": {"env": {}},
            "c-heavy.drv": {"env": {"preferLocalBuild": ""}}}}"#;
        assert_eq!(
            heavy(&pieces(newer).unwrap(), &every(newer), &[]),
            (
                vec![],
                vec![
                    "/nix/store/b-heavy.drv".to_owned(),
                    "/nix/store/c-heavy.drv".to_owned()
                ]
            )
        );
        let older = r#"{"/nix/store/d-heavy.drv": {"env": {}}}"#;
        assert_eq!(
            heavy(&pieces(older).unwrap(), &every(older), &[]).1,
            ["/nix/store/d-heavy.drv"]
        );
    }

    #[test]
    fn a_piece_with_structured_attributes_marked_light_stays_here() {
        // As nixpkgs' writeText writes a unit file now: its attributes are
        // JSON, so the mark is a boolean there and its env holds only `out`.
        let shown = r#"{"derivations": {
            "a-unit.drv": {"env": {"out": "/1rz4g4z"},
                "structuredAttrs": {"preferLocalBuild": true}},
            "b-heavy.drv": {"env": {"out": "/1rz4g4z"},
                "structuredAttrs": {"preferLocalBuild": false}},
            "c-older-unit.drv": {"env": {"out": "/1rz4g4z",
                "__json": "{\"preferLocalBuild\":true}"}}}}"#;
        assert_eq!(
            heavy(&pieces(shown).unwrap(), &every(shown), &[]).1,
            ["/nix/store/b-heavy.drv"],
            "a light piece with structured attributes is left for the build here"
        );
    }

    #[test]
    fn a_kept_piece_goes_apart_and_whatever_is_built_from_one_nowhere() {
        // The secret piece is built already, so only what's built from it
        // is needed, and a second one is needed too; what's built from the
        // first, even at one remove, goes to no builder, and a piece built
        // from none goes to the daemon's.
        let newer = r#"{"derivations": {
            "s-secret-1.0.drv": {"name": "secret-1.0", "env": {}},
            "w-wrapper.drv": {"name": "wrapper", "env": {},
                "inputs": {"drvs": {"s-secret-1.0.drv": {}}}},
            "x-outer.drv": {"name": "outer", "env": {},
                "inputs": {"drvs": {"w-wrapper.drv": {}, "o-open.drv": {}}}},
            "o-open.drv": {"name": "open", "env": {}},
            "t-secret-tool.drv": {"name": "secret-tool-2", "env": {}},
            "l-links.drv": {"name": "links", "env": {"preferLocalBuild": "1"},
                "inputs": {"drvs": {"x-outer.drv": {}}}}}}"#;
        let needed: Vec<String> = [
            "w-wrapper.drv",
            "x-outer.drv",
            "o-open.drv",
            "t-secret-tool.drv",
            "l-links.drv",
        ]
        .iter()
        .map(|k| stored(k))
        .collect();
        let (kept, rest) = heavy(&pieces(newer).unwrap(), &needed, &["secret*".to_owned()]);
        assert_eq!(kept, ["/nix/store/t-secret-tool.drv"]);
        assert_eq!(rest, ["/nix/store/o-open.drv"]);
        // Older Nix lists what a piece is built from by path, and a
        // pattern may name a piece's pname alone.
        let older = r#"{
            "/nix/store/s-secret.drv": {"name": "other", "env": {"pname": "secret"}},
            "/nix/store/w-wrapper.drv": {"name": "wrapper", "env": {},
                "inputDrvs": {"/nix/store/s-secret.drv": ["out"]}}}"#;
        let needed = ["/nix/store/s-secret.drv", "/nix/store/w-wrapper.drv"].map(str::to_owned);
        let (kept, rest) = heavy(&pieces(older).unwrap(), &needed, &["secret".to_owned()]);
        assert_eq!(kept, ["/nix/store/s-secret.drv"]);
        assert_eq!(rest, [] as [std::string::String; 0]);
    }

    #[test]
    fn every_output_a_derivation_names_is_read_by_its_path() {
        let newer = r#"{"version": 4, "derivations": {"k-linux.drv": {"outputs": {
            "out": {"path": "p-linux"}, "dev": {"path": "d-linux-dev"}}}}}"#;
        assert_eq!(
            output_paths(newer).unwrap(),
            ["/nix/store/d-linux-dev", "/nix/store/p-linux"],
            "an output newer Nix names in the store wasn't read"
        );
        let older = r#"{"/nix/store/k-linux.drv": {"outputs": {
            "out": {"path": "/nix/store/p-linux"}}}}"#;
        assert_eq!(
            output_paths(older).unwrap(),
            ["/nix/store/p-linux"],
            "an output older Nix gives by its whole path wasn't read"
        );
    }

    #[test]
    fn small_pieces_that_failed_beside_the_big_say_why_before_going_on() {
        let said = gone_on(&Failure {
            why: "building the small pieces beside the big failed".to_owned(),
            lines: vec!["error: unable to download 'https://x': TLS".to_owned()],
        });
        assert_eq!(
            said,
            "building the small pieces beside the big failed; they're built after the big \
             pieces instead\n  error: unable to download 'https://x': TLS",
            "a failure beside the big didn't say why, or dropped its lines"
        );
    }

    #[test]
    fn only_a_build_whose_builder_went_away_is_tried_again() {
        let failed = |line: &str| Failure {
            why: "building the system on the machine's builders failed".to_owned(),
            lines: vec![line.to_owned()],
        };
        for lost in [
            "Connection to ::1 port 31122: Connection corrupted",
            "error: cannot build on 'ssh-ng://hook@nix-offload': error: ...",
            "       Reason: local builds are disabled (max-jobs = 0)",
            "error: write of 22872 bytes: Broken pipe",
        ] {
            assert!(lost_its_builder(&failed(lost)), "not seen as lost: {lost}");
        }
        for broke in [
            "error: builder for '/nix/store/x-a.drv' failed with exit code 1",
            "x-a> yes: standard output: Broken pipe",
        ] {
            assert!(
                !lost_its_builder(&failed(broke)),
                "a piece that broke was taken for a lost builder: {broke}"
            );
        }
    }

    #[test]
    fn what_is_built_from_a_big_piece_even_at_one_remove_waits_for_it() {
        // The kernel's modules are built from it, and the initrd from them;
        // OpenVINO needs nothing of it, so it builds beside the kernel.
        let shown = r#"{"derivations": {
            "k-linux.drv": {"name": "linux",
                "env": {"requiredSystemFeatures": "big-parallel"}},
            "m-modules.drv": {"name": "modules", "env": {},
                "inputs": {"drvs": {"k-linux.drv": {}}}},
            "i-initrd.drv": {"name": "initrd", "env": {},
                "inputs": {"drvs": {"m-modules.drv": {}, "z-zlib.drv": {}}}},
            "v-openvino.drv": {"name": "openvino", "env": {},
                "inputs": {"drvs": {"z-zlib.drv": {}}}}}}"#;
        let pieces = pieces(shown).unwrap();
        let mut known = BTreeMap::new();
        let waits = |drv: &str, known: &mut BTreeMap<String, bool>| {
            built_from_big(&stored(drv), &pieces, known)
        };
        assert!(waits("i-initrd.drv", &mut known));
        assert!(waits("m-modules.drv", &mut known));
        assert!(!waits("v-openvino.drv", &mut known));
        // What nothing shows, as a piece built already, is built from
        // nothing big.
        assert!(!waits("z-zlib.drv", &mut known));
    }

    #[test]
    fn a_pattern_stands_for_any_run_where_it_says_so() {
        assert!(matches("cistern-link*", "cistern-link-0.1.0"));
        assert!(matches("cistern-link*", "cistern-link"));
        assert!(matches("*-far", "cistern-link-far"));
        assert!(matches("a*b*c", "a-x-b-y-c"));
        assert!(!matches("cistern-link*", "a-cistern-link"));
        assert!(!matches("vault", "vault-people"));
        assert!(!matches("a*c", "a-b"));
    }

    #[test]
    fn the_units_a_switch_restarted_are_read_from_what_it_said() {
        // A changed service is stopped and started again unless it says
        // otherwise, which is a restart as much as one restarted is.
        let said = "stopping the following units: a.service, c.service\n\
                    restarting the following units: nix-daemon.service, sshd.service\n\
                    starting the following units: b.service, c.service\n";
        assert_eq!(
            restarted_units(said),
            ["nix-daemon.service", "sshd.service", "c.service"]
        );
    }

    #[test]
    fn a_mac_daemon_whose_definition_changed_is_one_activate_restarts() {
        let old = tempfile::tempdir().unwrap();
        let new = tempfile::tempdir().unwrap();
        daemon(old.path(), "org.nixos.linux-builder-vz", "guest one");
        daemon(new.path(), "org.nixos.linux-builder-vz", "guest two");
        daemon(old.path(), "org.nixos.nix-daemon", "same");
        daemon(new.path(), "org.nixos.nix-daemon", "same");
        daemon(new.path(), "org.jitsusama.new", "new");
        assert_eq!(
            changed_daemons(old.path(), new.path()),
            ["org.jitsusama.new", "org.nixos.linux-builder-vz"]
        );
    }

    #[test]
    fn the_next_boot_says_which_of_its_pieces_changed() {
        // A system's kernel and initrd are links into the store, so the
        // same one is the same file however it's reached.
        let store = tempfile::tempdir().unwrap();
        for piece in ["one", "two"] {
            fs::write(store.path().join(piece), piece).unwrap();
        }
        let booted = tempfile::tempdir().unwrap();
        let new = tempfile::tempdir().unwrap();
        let boots = |system: &Path, kernel: &str, initrd: &str, params: &str| {
            for (link, piece) in [("kernel", kernel), ("initrd", initrd)] {
                let _ = fs::remove_file(system.join(link));
                std::os::unix::fs::symlink(store.path().join(piece), system.join(link)).unwrap();
            }
            fs::write(system.join("kernel-params"), params).unwrap();
        };
        let (a, b) = (booted.path(), new.path());
        boots(a, "one", "one", "quiet");
        boots(b, "one", "one", "quiet");
        assert_eq!(for_next_boot(a, b), None);
        boots(b, "one", "two", "quiet");
        assert_eq!(for_next_boot(a, b).as_deref(), Some("its initrd changed"));
        boots(b, "two", "two", "quiet");
        assert_eq!(
            for_next_boot(a, b).as_deref(),
            Some("its kernel and initrd changed")
        );
        boots(b, "two", "two", "loud");
        assert_eq!(
            for_next_boot(a, b).as_deref(),
            Some("its kernel, initrd and kernel parameters changed")
        );
    }

    fn daemon(system: &Path, label: &str, text: &str) {
        let dir = system.join("Library/LaunchDaemons");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("{label}.plist")), text).unwrap();
    }
}
