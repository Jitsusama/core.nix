//! Where an agent's held start goes by what a Mac declares of pi. A
//! Mac whose configuration says pi fences itself starts the agent's
//! own program outside its launcher, told the agent fence, which pi
//! lifts there: so no such start in that fence is placed on it,
//! `pi` named bare or a sprout's own command, each refused in the
//! words a Mac that fences no held start is. What that Mac starts
//! within a fence still goes there: any other program an agent holds
//! in the agent fence, which its node runs within the launcher, and
//! the agent's own held strictly fenced. A Mac that declares nothing
//! of pi takes each as it did. Osprey is a Mac skiff knows and has no
//! link to, so a start placed there goes as far as the link.

use super::*;
use crate::declared::Kind;

/// What a start placed on osprey is answered, skiff having no link
/// there.
const AS_FAR_AS_THE_LINK: &str = "no link reaches osprey now";

/// Skiff, whose agent and strict fences each run a command, asked by
/// an agent nothing shows unfenced, and knowing osprey: a Mac whose
/// node fences its held starts, declaring the fences skiff does and
/// of pi what `pi_fences_itself` says.
fn skiff_knowing_a_mac(dir: &Path, pi_fences_itself: bool) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into());
    let mut skiff = holding_skiff(dir, Memory::default(), None, processes);
    runs_commands(&mut skiff, dir);
    declares_agent_fence(&skiff.declared, |_| {});
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(Kind::Fence),
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let mut said = crate::declared::read(&skiff.declared).expect("it declares");
    said.pi_fences_itself = pi_fences_itself;
    let osprey = facts::Machine {
        system: Some("macos".to_owned()),
        fences_held: true,
        declared: Some(said),
        ..fenced("osprey", &["remote"])
    };
    skiff
        .store
        .put_machine(&osprey)
        .expect("what it said is kept");
    skiff
}

/// Why `skiff` starts `command`, held on osprey for an agent running
/// in the fence `kind`, nowhere.
async fn held_on_osprey(skiff: &Shared<Memory>, kind: Kind, command: Vec<String>) -> String {
    let asked = Start {
        work: work(vec![Need::Machine("osprey".to_owned())]),
        command,
        ..bare_start()
    };
    let at = jiff::Timestamp::now().as_millisecond();
    tokio::time::timeout(
        PATIENCE,
        skiff.placed_held(asked, By::Agent(kind), false, at),
    )
    .await
    .expect("the start is answered in time")
    .expect_err("no link reaches osprey, so nothing starts there")
}

// KP0L6A e02f381b: a Mac's node says it fences its held starts, so an
// agent's was placed there, and one in the agent fence that ran the
// agent's own program began as pi alone, told a fence pi lifts on a
// Mac: it ran outside any fence.
#[tokio::test]
async fn the_agents_own_program_held_in_the_agent_fence_goes_to_no_mac_whose_pi_fences_itself() {
    const LIFTED: &str = "this asks as a fenced agent, so it starts nothing held on a Mac: \
                          osprey is a Mac, where a fenced session started held would run \
                          outside any fence";
    let bare = vec!["pi".to_owned()];
    for command in [bare, sprout::command("mend the harbour", None)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_knowing_a_mac(dir.path(), true);
        assert_eq!(
            held_on_osprey(&skiff, Kind::Fence, command.clone()).await,
            LIFTED,
            "refused as a Mac that fences no held start refuses one: {command:?}"
        );
    }
}

// Only the start such a Mac begins outside its launcher, told a fence
// pi lifts there, is kept off it: what its node starts within a
// fence is placed there still, and so is every held start on a Mac
// that declares nothing of pi.
#[tokio::test]
async fn what_a_mac_starts_within_its_fence_goes_there_whatever_it_declares_of_pi() {
    let bare = || vec!["pi".to_owned()];
    let shelled = ["bash", "-c", "pi"].map(str::to_owned).to_vec();
    let mut longer = sprout::command("mend the harbour", None);
    longer.push("-e".to_owned());
    for (pi_fences_itself, kind, command, what) in [
        (true, Kind::Fence, shelled, "a shell in the agent fence"),
        (true, Kind::Fence, longer, "what is no sprout's own command"),
        (true, Kind::Strict, bare(), "the agent's own held strictly"),
        (false, Kind::Fence, bare(), "the agent's own, fenced"),
        (false, Kind::Strict, bare(), "or held strictly"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_knowing_a_mac(dir.path(), pi_fences_itself);
        let refused = held_on_osprey(&skiff, kind, command).await;
        assert!(
            refused.contains(AS_FAR_AS_THE_LINK) && !refused.contains("held on a Mac"),
            "{what} is placed on osprey ({pi_fences_itself}), as far as the link: {refused}"
        );
    }
}
