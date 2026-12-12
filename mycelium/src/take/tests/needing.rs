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

/// The running system as a line of the log names it: what its link
/// leads to on this machine, or the link itself where there is none.
fn system_said() -> String {
    std::fs::read_link("/run/current-system").map_or_else(
        |_| "/run/current-system".to_owned(),
        |system| system.display().to_string(),
    )
}

/// The lines the node said of what it let by, or of why it let
/// nothing by, on this thread.
fn said_of_needs() -> Vec<String> {
    (crate::lines::said().into_iter())
        .filter(|line| line.contains("running system's own"))
        .collect()
}

/// The line that says nothing `path` needs was let by, since `why`.
fn nothing_let_by(path: &Path, why: &str) -> String {
    format!(
        "mycelium: nothing {} needs is let by as the running system's own, since {why}: it \
         and all it needs are asked their signatures",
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

/// What nix says a path laid at the path given needs, or its refusal.
type Needs = fn(&Path) -> Option<String>;

#[tokio::test]
async fn a_system_nix_doesnt_say_whole_lets_nothing_by() {
    let said: [(Needs, &str); 10] = [
        // Nix refuses: this machine has no such link.
        (
            |_| None,
            "nix couldn't say what is needed by /run/current-system: error: path \
             '/run/current-system' is not in the Nix store",
        ),
        (
            |_| Some(String::new()),
            "nix said nothing of what /run/current-system needs",
        ),
        // A word among them that is no path of the store.
        (
            |laid| Some(format!("{}\nwarning: a word of nix's\n", laid.display())),
            "nix said /run/current-system needs \"warning: a word of nix's\", which is no entry of",
        ),
        // A file below an entry (763AEF5F, 825aa6b3): an entry's
        // folder is no store.
        (
            |laid| Some(format!("{}\n{}/bin/node\n", laid.display(), laid.display())),
            "/bin/node\", which is no entry of",
        ),
        // A name in the store spelled as no entry is: no hash.
        (
            |laid| {
                let unhashed = laid.with_file_name("unsigned-node");
                Some(format!("{}\n{}\n", laid.display(), unhashed.display()))
            },
            "/unsigned-node\", which is no entry of",
        ),
        // And one nix would read more into than a path.
        (
            |laid| Some(format!("{}\n{}^out\n", laid.display(), laid.display())),
            "^out\", which is no entry of",
        ),
        // Our round on this (000003 F5, F13, F16): one a path reads
        // as an entry and a line's letters don't, a slash after it or
        // two before it.
        (
            |laid| Some(format!("{}\n{}/\n", laid.display(), laid.display())),
            "-unsigned-node/\", which is no entry of",
        ),
        (
            |laid| {
                let entry = laid.file_name().expect("its name").display();
                let store = laid.parent().expect("its store").display();
                Some(format!("{}\n{store}//{entry}\n", laid.display()))
            },
            "//",
        ),
        // A word that is none is said only so far (F11): its first
        // three hundred letters, the last of them the `y`, counted
        // as letters whatever bytes each takes.
        (
            |laid| {
                let word = format!("{}y{}", "é".repeat(299), "z".repeat(100));
                Some(format!("{}\n{word}\n", laid.display()))
            },
            "éy\", which is no entry of",
        ),
        // And said as no terminal reads it.
        (
            |laid| Some(format!("{}\n\u{1b}[2J\n", laid.display())),
            "needs \"\\u{1b}[2J\", which is no entry of",
        ),
    ];
    for (said, why) in said {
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
        let lines = said_of_needs();
        let line = lines.last().expect("why nothing was let by is said");
        let (opens, closes) = nothing_let_by(&path, "\n")
            .split_once('\n')
            .map(|(opens, closes)| (opens.to_owned(), closes.to_owned()))
            .expect("it holds its why");
        assert!(
            line.starts_with(&opens) && line.ends_with(&closes) && line.contains(why),
            "a room still refused says whether this was tried, and why not: {line}"
        );
    }
}

#[tokio::test]
async fn a_take_says_what_it_let_by_and_by_which_system() {
    let tern = stood();
    let path = tern.build("kkk-mycelium", true);
    // Named as real entries are (000003 F12): each mark a name holds
    // but `?`, which the stand-in's shell would read, and a capital.
    let laid = tern.path("lll-unsigned-Node_2.4+b=1");
    let fetched_too = tern.path("mmm-library");
    says(&tern, "system", &[&tern.path("sss-system"), &laid]);
    says(&tern, "needs", &[&fetched_too, &laid, &path]);

    let said = here(&tern.given, &mycelium_at(&path))
        .await
        .expect("a build that needs the image's own node is taken whole");
    assert_eq!(said["ended"], "restarting");
    assert_eq!(tern.linked(), Some(path.clone()), "its link is pointed");
    assert_eq!(
        said_of_needs(),
        [format!(
            "mycelium: 1 of the 2 paths {} needs are the running system's own ({}), and are \
             asked no signature",
            path.display(),
            system_said()
        )],
        "how many were asked no signature, and the system that held them then"
    );
}

#[tokio::test]
async fn a_take_that_lets_nothing_by_says_so() {
    let tern = stood();
    let path = tern.path("nnn-harness");
    let fetched_too = tern.path("ooo-library");
    says(&tern, "system", &[&tern.path("sss-system")]);
    says(&tern, "needs", &[&fetched_too, &path]);

    fetched(&tern.given, &path, None, None)
        .await
        .expect("nix finds both signed");
    assert_eq!(
        tern.asked_of_nix().get(3),
        Some(&asked_signed(&[&fetched_too, &path])),
        "each is asked by name"
    );
    assert_eq!(
        said_of_needs(),
        [format!(
            "mycelium: none of the 1 paths {} needs is the running system's own ({}), so \
             each is asked its signature",
            path.display(),
            system_said()
        )]
    );

    // Our round on this (000003 F4, F10, F17, F23): one that needs
    // nothing but itself said no line, so its silence read as untried.
    says(&tern, "needs", &[&path]);
    fetched(&tern.given, &path, None, None)
        .await
        .expect("nix finds it signed");
    assert_eq!(
        tern.asked_of_nix().last_chunk::<2>().map(|last| &last[0]),
        Some(&asked_signed(&[&path])),
        "it alone is asked"
    );
    assert_eq!(
        said_of_needs().last(),
        Some(&format!(
            "mycelium: {} needs nothing but itself, so nothing is let by as the running \
             system's own ({}) and it alone is asked its signature",
            path.display(),
            system_said()
        ))
    );
}

#[tokio::test]
async fn a_derivation_among_the_needs_is_asked_with_all_it_needs() {
    let tern = stood();
    let path = tern.path("ppp-harness");
    // Nix reads one named so as what it builds, on some versions.
    let derivation = tern.path("qqq-library.drv");
    let held = tern.path("rrr-held.drv");
    says(&tern, "system", &[&tern.path("sss-system"), &held]);
    says(&tern, "needs", &[&held, &path]);
    fetched(&tern.given, &path, None, None)
        .await
        .expect("one the system holds is only left out, never named");
    assert_eq!(
        tern.asked_of_nix().get(3),
        Some(&asked_signed(&[&path])),
        "so the build is asked by name"
    );

    says(&tern, "needs", &[&derivation, &held, &path]);
    fetched(&tern.given, &path, None, None)
        .await
        .expect("nix finds it and all it needs signed");
    assert_eq!(
        tern.asked_of_nix().last_chunk::<2>().map(|last| &last[0]),
        Some(&asked_whole(&path)),
        "nix is handed no derivation by name"
    );
    let why = format!(
        "{} among them is a derivation, which nix may read as what it builds",
        derivation.display()
    );
    assert_eq!(
        said_of_needs().last(),
        Some(&nothing_let_by(&path, &why)),
        "and the log says why nothing was let by"
    );
}

#[tokio::test]
async fn more_needs_than_a_command_names_are_asked_in_another() {
    let tern = stood();
    let path = tern.path("ttt-harness");
    let needs: Vec<PathBuf> = (0..1_001)
        .map(|one| tern.path(&format!("need-{one}")))
        .collect();
    let named = |many: usize| {
        let mut named: Vec<&Path> = needs[..many].iter().map(PathBuf::as_path).collect();
        named.push(&path);
        named
    };
    says(&tern, "system", &[&tern.path("sss-system")]);

    says(&tern, "needs", &named(1_000));
    fetched(&tern.given, &path, None, None)
        .await
        .expect("nix finds each signed");
    assert_eq!(
        tern.asked_of_nix().get(3),
        Some(&asked_signed(&named(1_000))),
        "a thousand are asked by name"
    );

    // Our round on this (000003 F3, F9, F21): one more fell back to
    // the whole check, which refuses a room's take the change before
    // this took; it is asked in a second command, the build with it.
    says(&tern, "needs", &named(1_001));
    fetched(&tern.given, &path, None, None)
        .await
        .expect("nix finds each signed");
    assert_eq!(
        tern.asked_of_nix().last_chunk::<3>().map(|last| &last[..2]),
        Some(
            &[
                asked_signed(&named(1_000)),
                asked_signed(&[&needs[1_000], &path])
            ][..]
        ),
        "one more is asked in a command after, and nothing by `--recursive`"
    );

    // And is refused there as one among the first thousand is.
    let unsigned = tern.path("uuu-unsigned-library");
    let mut last = named(1_000);
    last.insert(1_000, &unsigned);
    says(&tern, "needs", &last);
    assert_eq!(
        fetched(&tern.given, &path, None, None).await,
        Err(untrusted(&path, &unsigned)),
        "one unsigned past the first thousand refuses the take"
    );
    assert_eq!(
        said_of_needs().len(),
        3,
        "and each take said what it let by: {:?}",
        said_of_needs()
    );
}

#[tokio::test]
async fn a_build_whose_needs_nix_doesnt_say_whole_is_asked_with_all_it_needs() {
    // A word of nix's alone, and then, among entries, four of the
    // spellings the system's needs are refused for (our round on
    // #982, F4): a file below an entry, one nix would read an output
    // into, a slash after one, and a name with no hash. None is named
    // to nix, and the log says which word it was.
    let said: [fn(&Path, &Path) -> String; 5] = [
        |_, _| "warning: a word of nix's\n".to_owned(),
        |laid, path| format!("{0}\n{0}/bin/node\n{1}\n", laid.display(), path.display()),
        |laid, path| format!("{0}\n{0}^out\n{1}\n", laid.display(), path.display()),
        |laid, path| format!("{0}\n{0}/\n{1}\n", laid.display(), path.display()),
        |laid, path| {
            let unhashed = laid.with_file_name("library");
            format!("{}\n{}\n", unhashed.display(), path.display())
        },
    ];
    for said in said {
        let tern = stood();
        let path = tern.path("jjj-harness");
        let needs = said(&tern.path("kkk-library"), &path);
        says(&tern, "system", &[&tern.path("sss-system")]);
        std::fs::write(tern.dir.path().join("needs"), &needs).expect("it is written");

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
            ],
            "{needs:?}"
        );
        let lines = said_of_needs();
        let line = lines.last().expect("why nothing was let by is said");
        let opens = format!("nix said {} needs \"", path.display());
        assert!(
            line.contains(&opens) && line.contains("\", which is no entry of"),
            "the log names the build and the word that is no entry: {line}"
        );
    }
}
