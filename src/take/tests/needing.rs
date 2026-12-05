//! What a build needs that the machine's running system already holds
//! is asked no signature, and nothing else is let by: not a path that
//! is merely in the store, not the build itself, and nothing at all
//! where nix doesn't say what the system holds.

use super::*;

/// What nix is asked to learn what the running system needs.
pub(super) const ASKED_OF_THE_SYSTEM: &str = "nix-store --query --requisites /run/current-system";

/// Has `tern`'s stand-in for nix say `paths`, a line each, from its
/// file `file`: `system` for what the running system needs, `needs`
/// for what a build does.
fn says(tern: &Stood, file: &str, paths: &[&Path]) {
    let lines = paths.iter().fold(String::new(), |lines, path| {
        format!("{lines}{}\n", path.display())
    });
    std::fs::write(tern.dir.path().join(file), lines).expect("what nix says is written");
}

/// What nix is asked to learn what the build at `path` needs.
fn asked_needs(path: &Path) -> String {
    format!("nix-store --query --requisites {}", path.display())
}

/// What nix is asked to find `paths` signed, each alone.
fn asked_signed(paths: &[&Path]) -> String {
    paths.iter().fold(
        "nix store verify --sigs-needed 1".to_owned(),
        |asked, path| format!("{asked} {}", path.display()),
    )
}

/// What nix is asked to find `path` and all it needs signed.
fn asked_whole(path: &Path) -> String {
    format!(
        "nix store verify --sigs-needed 1 --recursive {}",
        path.display()
    )
}

/// What nix refuses `path` with for `unsigned`, as the node says it.
fn untrusted(path: &Path, unsigned: &Path) -> String {
    format!(
        "nix couldn't find signed {}: error: path '{}' is untrusted",
        path.display(),
        unsigned.display()
    )
}

#[tokio::test]
async fn a_need_the_running_system_holds_is_asked_no_signature() {
    let tern = stood();
    let path = tern.path("aaa-harness");
    // The image's own, laid in its store with no signature.
    let laid = tern.path("bbb-unsigned-node");
    let fetched_too = tern.path("ccc-library");
    says(&tern, "system", &[&tern.path("sss-system"), &laid]);
    says(&tern, "needs", &[&fetched_too, &laid, &path]);

    fetched(&tern.given, &path, None, None)
        .await
        .expect("a harness that needs the image's own node is found signed");
    assert_eq!(
        tern.asked_of_nix(),
        [
            format!("nix-store --realise {}", path.display()),
            ASKED_OF_THE_SYSTEM.to_owned(),
            asked_needs(&path),
            asked_signed(&[&fetched_too, &path]),
            format!("nix path-info --json {}", path.display()),
        ],
        "what the system holds is read from its one link and nowhere else, and only the \
         build and what it needs beyond the system are asked their signatures"
    );
}

#[tokio::test]
async fn a_need_merely_in_the_store_unsigned_refuses_the_take() {
    let tern = stood();
    let path = tern.build("ddd-mycelium", true);
    // One a session built there: valid in the store, signed by nothing.
    let built = tern.path("eee-unsigned-library");
    std::fs::create_dir_all(&built).expect("it is in the store");
    says(&tern, "system", &[&tern.path("sss-system")]);
    says(&tern, "needs", &[&built, &path]);

    assert_eq!(
        here(&tern.given, &mycelium_at(&path)).await,
        Err(untrusted(&path, &built)),
        "being in the store excuses nothing"
    );
    assert_eq!(
        tern.asked_of_nix().last(),
        Some(&asked_signed(&[&built, &path])),
        "it was asked its signature, as what the system doesn't hold"
    );
    assert_eq!(tern.linked(), None, "no link is pointed");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_build_the_running_system_holds_is_still_asked_its_own_signature() {
    let tern = stood();
    // The image's older harness, say, or any program the system runs.
    let path = tern.path("fff-unsigned-harness");
    let need = tern.path("ggg-unsigned-node");
    says(&tern, "system", &[&need, &path]);
    says(&tern, "needs", &[&need, &path]);

    assert_eq!(
        fetched(&tern.given, &path, None, None).await,
        Err(untrusted(&path, &path)),
        "what the system runs is no build to take for that"
    );
    assert_eq!(
        tern.asked_of_nix().last(),
        Some(&asked_signed(&[&path])),
        "the build alone was asked, its need being the system's own"
    );
}

#[tokio::test]
async fn a_system_nix_doesnt_say_whole_lets_nothing_by() {
    let said: [fn(&Path) -> Option<String>; 3] = [
        // Nix refuses: this machine has no such link.
        |_| None,
        |_| Some(String::new()),
        // A word among them that is no path of the store.
        |laid| Some(format!("{}\nwarning: a word of nix's\n", laid.display())),
    ];
    for said in said {
        let tern = stood();
        let path = tern.path("hhh-harness");
        let laid = tern.path("iii-unsigned-node");
        let system = said(&laid);
        says(&tern, "needs", &[&laid, &path]);
        if let Some(system) = &system {
            std::fs::write(tern.dir.path().join("system"), system).expect("it is written");
        }
        assert_eq!(
            fetched(&tern.given, &path, None, None).await,
            Err(untrusted(&path, &laid)),
            "{system:?}"
        );
        assert_eq!(
            tern.asked_of_nix(),
            [
                format!("nix-store --realise {}", path.display()),
                ASKED_OF_THE_SYSTEM.to_owned(),
                asked_whole(&path),
            ],
            "the build and all it needs are asked, as before: {system:?}"
        );
    }
}

#[tokio::test]
async fn a_build_whose_needs_nix_doesnt_say_whole_is_asked_with_all_it_needs() {
    let tern = stood();
    let path = tern.path("jjj-harness");
    says(&tern, "system", &[&tern.path("sss-system")]);
    std::fs::write(tern.dir.path().join("needs"), "warning: a word of nix's\n")
        .expect("it is written");

    fetched(&tern.given, &path, None, None)
        .await
        .expect("nix finds it and all it needs signed");
    assert_eq!(
        tern.asked_of_nix(),
        [
            format!("nix-store --realise {}", path.display()),
            ASKED_OF_THE_SYSTEM.to_owned(),
            asked_needs(&path),
            asked_whole(&path),
            format!("nix path-info --json {}", path.display()),
        ]
    );
}
