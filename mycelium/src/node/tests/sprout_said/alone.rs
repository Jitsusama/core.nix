//! What a sprout's own command begins within, by what its machine
//! declares of pi: as pi alone, told the strict fence to keep, on a
//! machine that declares pi fences itself, where the fence's launcher
//! lets its login shell read no profile of the home and so find no
//! pi; and within that launcher on every other machine, as any
//! command that is no sprout's own word for word does wherever it
//! lands. Skiff's launcher is a stand-in that says `FENCED=strict` to
//! what it starts, and its holder one that writes down the words it
//! was given. Each start is relayed to skiff declaring the strict
//! fence, as an agent's sprout lands.

use super::*;

/// Skiff, declaring a launcher for each of its fences and whether pi
/// fences itself there as `pi_fences_itself` says, and fencing its
/// held starts where `fences_held`.
fn skiff_declaring(dir: &Path, pi_fences_itself: bool, fences_held: bool) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into());
    let mut skiff = holding_skiff(dir, Memory::default(), None, processes);
    runs_commands(&mut skiff, dir);
    // The node's own process relays, as a linked node's does.
    skiff.client = i32::try_from(std::process::id()).ok();
    skiff.fences_held = fences_held;
    let mut said = crate::declared::read(&skiff.declared).expect("it declares");
    said.pi_fences_itself = pi_fences_itself;
    fs::write(
        &skiff.declared,
        serde_json::to_vec(&said).expect("it is JSON"),
    )
    .expect("this machine's declaration is written");
    skiff
}

/// The words skiff's holder is given for `command`, relayed to skiff
/// declaring the strict fence and begun in `dir`, its work's folder
/// and never home.
async fn given_for(skiff: &Shared<Memory>, dir: &Path, command: &[String]) -> Vec<String> {
    let strict = Start {
        work: Work {
            fence: Some(DeclaredFence {
                kind: FenceKind::Strict,
                from: FenceFrom::Default,
            }),
            ..work(vec![Need::Machine("skiff".to_owned())])
        },
        folder: Some(dir.to_owned()),
        command: command.to_vec(),
        ..bare_start()
    };
    skiff
        .relayed("tern", strict)
        .await
        .expect("it starts on skiff, in its fence");
    fs::read_to_string(dir.join("given"))
        .expect("the holder was given its words")
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Whether `given`, a holder's words, begin `command` as pi alone,
/// told the strict fence to keep: no launcher's words among them, and
/// the word that holds the fence's name before the command's, whole
/// and last.
fn as_pi_alone(given: &[String], command: &[String]) -> bool {
    let told = given
        .iter()
        .position(|one| one.contains("PI_SANDBOX=strict"));
    !given.iter().any(|one| one.contains("FENCED="))
        && told.is_some_and(|told| given.len() - command.len() > told)
        && given.ends_with(command)
}

/// A sprout's own commands, as a node makes them: with no seed, with
/// one, and naming a model and leaving its session no screen.
fn sprouts_own() -> Vec<Vec<String>> {
    let seeded = sprout::command("mend the harbour", Some(r#"{"v":1,"from":"7WRKR1"}"#));
    let mut told = seeded.clone();
    told.insert(told.len() - 1, "PI_SCREEN=none".to_owned());
    told.extend([
        "--model".to_owned(),
        "anthropic/claude-fable-5-2".to_owned(),
    ]);
    vec![sprout::command("mend the harbour", None), seeded, told]
}

// On a Mac an agent's sprout for no repository was no longer refused
// and still began nothing: its command ran within the fence's
// launcher, whose login shell read no profile of the home, and ended
// 127 for want of a pi. A machine that declares pi fences itself
// begins a sprout's own command as it begins a bare pi there.
#[tokio::test]
async fn a_sprouts_own_command_begins_as_pi_alone_where_its_machine_declares_pi_fences_itself() {
    for command in sprouts_own() {
        assert!(
            sprout::is_a_sprouts(&command),
            "it is a sprout's own, word for word: {command:?}"
        );
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_declaring(dir.path(), true, true);
        let given = given_for(&skiff, dir.path(), &command).await;
        assert!(
            as_pi_alone(&given, &command),
            "told the strict fence to keep, within no launcher: {given:?}"
        );
    }
}
