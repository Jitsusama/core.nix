//! What the train does, case by case, the git cases against repositories
//! of their own.
//!
//! Long because each case sets up a train of riders, a checkout and the
//! net's folders through the same few helpers here, which a split by
//! case would copy into each part or move away from every case using
//! them.

use super::*;

/// A state folder of the test's own.
pub(super) fn root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("merge-net-train-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    root
}

/// Two builds standing in for merge-net's, under the state folder `root`,
/// and the link the watch follows, pointing at the first.
fn builds(root: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let store = root.join("store");
    fs::create_dir_all(&store).unwrap();
    let (old, new) = (store.join("old"), store.join("new"));
    fs::write(&old, "").unwrap();
    fs::write(&new, "").unwrap();
    let link = root.join("profile");
    std::os::unix::fs::symlink(&old, &link).unwrap();
    (
        fs::canonicalize(old).unwrap(),
        fs::canonicalize(new).unwrap(),
        link,
    )
}

#[test]
fn the_train_starts_as_the_build_installed_not_the_askers() {
    let root = root("starts-installed");
    let (old, new, link) = builds(&root);
    assert_eq!(
        build(&root, Ok(new.clone())),
        Some(new.clone()),
        "with no installed build named, the train didn't start as the asker's"
    );
    install(&root, &link).unwrap();
    assert_eq!(
        build(&root, Ok(new.clone())),
        Some(old.clone()),
        "the train started as the asker's build, not the one the watch follows"
    );
    fs::remove_file(&link).unwrap();
    assert_eq!(
        build(&root, Ok(new.clone())),
        Some(new),
        "an installed build that can't be read didn't leave the asker's"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_ride_goes_on_as_the_build_a_switch_installed() {
    let root = root("goes-on-installed");
    let (old, new, link) = builds(&root);
    assert_eq!(
        newer(&root, Ok(old.clone()), None),
        None,
        "with no installed build named, a ride went on as another"
    );
    install(&root, &link).unwrap();
    assert_eq!(
        newer(&root, Ok(old.clone()), None),
        None,
        "a ride as the installed build went on as another"
    );
    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&new, &link).unwrap();
    assert_eq!(
        newer(&root, Ok(old), None),
        Some(new.clone()),
        "a ride from before the switch didn't go on as the build it installed"
    );
    let unreadable = Err(io::Error::other("no exe"));
    assert_eq!(
        newer(&root, unreadable, Some(&new)),
        None,
        "a ride handed over to the installed build, unable to read its own path, handed over again"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_ride_handed_over_keeps_the_right_of_way_a_fresh_one_takes_back() {
    let root = root("handed-way");
    fs::create_dir_all(folder(&root)).unwrap();
    right_of_way::give(&root, crate::state::now());
    right_of_way::run_begins(&root, crate::state::now(), &root.join("gate.log"));
    begin(&root, true);
    assert!(
        right_of_way::holds(&root, crate::state::now()).is_some(),
        "a ride handed over gave back the right of way its riders held"
    );
    assert!(
        right_of_way::runs(&root, crate::state::now()).is_none(),
        "a ride handed over kept a run the ride before it marked"
    );
    begin(&root, false);
    assert!(
        right_of_way::holds(&root, crate::state::now()).is_none(),
        "a train starting afresh kept a right of way a killed one left"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_watch_names_its_build_absolute_keeping_the_link() {
    let root = root("names-absolute");
    let (old, new, link) = builds(&root);
    let cwd = std::env::current_dir().unwrap();
    install(&root, &pathdiff(&link, &cwd)).unwrap();
    let named = fs::read_to_string(root.join("installed")).unwrap();
    assert!(
        Path::new(named.trim()).is_absolute(),
        "the watch named its build by a path relative to its own folder: {named}"
    );
    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&new, &link).unwrap();
    assert_eq!(
        build(&root, Ok(old)),
        Some(new),
        "the named build didn't follow the link a switch moved"
    );
    fs::remove_dir_all(&root).unwrap();
}

/// `path` relative to `from`, by as many `..` as `from` is deep.
fn pathdiff(path: &Path, from: &Path) -> PathBuf {
    let mut relative = PathBuf::new();
    for _ in from.components().skip(1) {
        relative.push("..");
    }
    relative.join(path.strip_prefix("/").unwrap())
}

/// Whom the train under `root` told what, in the order of whom.
pub(super) fn told(root: &Path) -> Vec<(String, String)> {
    let kept = fs::read_to_string(folder(root).join("told.jsonl")).unwrap();
    let mut told: Vec<(String, String)> = kept
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .map(|line| {
            (
                line["to"].as_str().unwrap().to_owned(),
                line["text"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    told.sort();
    told
}

pub(super) fn rider(head: &str, at: u64) -> Rider {
    Rider {
        head: head.to_owned(),
        branch: format!("jitsusama/{head}"),
        at,
        shares: false,
        tell: None,
    }
}

/// A run of the `merged` heads, begun at the epoch, whose riders' pull
/// requests aren't told.
fn run(merged: &[String]) -> Run<'_> {
    Run::of(&[], merged, 0)
}

/// What the record keeps of a rider that fell: its head, its pull
/// request, who opened it and what became of its merge, a slot each.
type Fallen = (Value, Value, Value, Value);

/// Each line of the record under `root` that says a rider fell, in the
/// order they were kept.
fn fell_lines(root: &Path) -> Vec<Fallen> {
    fs::read_to_string(folder(root).join("landed.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| !line["fell"].is_null())
        .map(|line| {
            (
                line["fell"].clone(),
                line["pulls"].clone(),
                line["authors"].clone(),
                line["merged"].clone(),
            )
        })
        .collect()
}

/// The line of a rider that fell as `head`, its pull request `pull`
/// opened by `author`, its merge left as `merged`, each none where the
/// record can't tell.
fn fallen(head: &str, pull: Option<u64>, author: Option<&str>, merged: Option<&str>) -> Fallen {
    (
        json!([head]),
        json!([pull]),
        json!([author]),
        json!([merged]),
    )
}

/// The rider at `head` of pull request `number`, opened by `author`.
pub(super) fn opened(head: &str, number: u64, author: &str) -> Merging {
    Merging {
        author: Some(author.to_owned()),
        ..merging(head, number)
    }
}

#[test]
fn a_gate_no_builder_took_says_nothing_of_its_riders() {
    assert_eq!(gated(Some(0), ""), Gated::Passed, "a gate that passed");
    assert_eq!(gated(Some(1), ""), Gated::Red, "a check that failed");
    assert_eq!(gated(None, ""), Gated::Red, "a gate a signal ended");
    let lost = "error: failed to start SSH master connection to 'nix-offload-more'\n";
    for code in [75, 69] {
        assert_eq!(
            gated(Some(code), lost),
            Gated::Unsent,
            "nix-offload's {code} says no builder took it, not that a rider broke it"
        );
    }
}

/// nix-offload ends with the first part that failed, and a VM part no
/// builder took comes first: a rider that broke another part's check
/// still reads 75 or 69.
#[test]
fn an_untaken_gate_whose_words_name_a_failed_check_is_red() {
    for words in [
        "error: Cannot build '/nix/store/x-a-check.drv'.\n       Reason: builder failed with \
         exit code 1.\n",
        "\u{2715} a check the change touched failed\n",
    ] {
        for code in [75, 69] {
            assert_eq!(
                gated(Some(code), words),
                Gated::Red,
                "a check that failed read as untaken with {code}: {words}"
            );
            assert!(
                !gated::ran_whole(Some(code)),
                "a red with a part no builder took, exit {code}, read as built whole"
            );
        }
    }
    for code in [1, 100] {
        assert!(
            gated::ran_whole(Some(code)),
            "a red whose builds ran, exit {code}, read as part-built"
        );
    }
    assert!(
        !gated::ran_whole(None),
        "a gate a signal ended read as built whole"
    );
}

/// A builder's words can hold any byte, and nix-offload sets aside a
/// replay onto a newer main that failed, running the change again on its
/// own base: the gate is read by what its last run said.
#[test]
fn a_gate_is_read_by_what_its_last_run_said() {
    let root = root("words");
    fs::create_dir_all(&root).unwrap();
    let log = root.join("candidate.log");
    let failed = "error: Cannot build '/nix/store/x-a-check.drv'.\n       Reason: builder \
                  failed with exit code 1.\n";
    let mut odd = b"a builder said \xff\n".to_vec();
    odd.extend_from_slice(failed.as_bytes());
    fs::write(&log, odd).unwrap();
    assert_eq!(
        gated(Some(75), &words_of(&log)),
        Gated::Red,
        "a failed check beside a byte that isn't UTF-8 read as untaken"
    );
    let replayed = format!(
        "{failed}nix-offload: 1234567 over main failed, so the change runs again on its \
         own base\nnix-offload: no builder took it\n"
    );
    fs::write(&log, replayed).unwrap();
    assert_eq!(
        gated(Some(75), &words_of(&log)),
        Gated::Unsent,
        "a replay nix-offload set aside made an untaken run read as red"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn riders_are_read_back_in_the_order_they_boarded() {
    let root = root("order");
    board(&root, &rider("b2", 20)).unwrap();
    board(&root, &rider("a1", 10)).unwrap();
    assert_eq!(
        riders(&root),
        vec![rider("a1", 10), rider("b2", 20)],
        "the riders weren't read back first boarded first"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_head_aboard_is_found_riding_and_no_other_is() {
    let root = root("aboard");
    board(&root, &rider("a1", 10)).unwrap();
    board(&root, &rider("b2", 20)).unwrap();
    assert_eq!(
        rider_at(&root, "b2"),
        Some(rider("b2", 20)),
        "a head aboard wasn't found riding, so ready would judge it as if it didn't"
    );
    assert_eq!(
        rider_at(&root, "c3"),
        None,
        "a head never aboard was found riding"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_rider_asked_of_again_is_told_it_waits_not_that_it_boarded() {
    let root = root("waits");
    board(&root, &rider("a1", 10)).unwrap();
    board(&root, &rider("b2", 20)).unwrap();
    let said = rides_said(&root);
    assert!(
        said.starts_with("it waits on the train, 2 riders in all"),
        "a rider asked of again wasn't told it waits on the train with the others: {said}"
    );
    assert!(
        !said.contains("put") && !said.contains("started"),
        "a rider asked of again was told it was just put on the train: {said}"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_train_that_gives_up_makes_every_rider_fall_saying_why() {
    let root = root("gives-up");
    for (head, at) in [("a1", 10), ("b2", 20), ("c3", 30)] {
        board(&root, &rider(head, at)).unwrap();
    }
    let mut splitting = Splitting::default();
    let log = Path::new("/state/train/c.log");
    let known = [
        opened("a1", 7997, "someone"),
        opened("b2", 8020, "another"),
        opened("c3", 8030, "a-third"),
    ];
    // Each turn asks GitHub of every rider aboard and its run takes what
    // the search leaves it, as the ride does, every candidate red: the
    // review of #8079, 4 December, found the last run's riders alone
    // were named, though the turn had asked of each.
    let mut fell_alone = 0;
    for candidate in ["c1", "c2", "c3", "c4", "c5", "c6"] {
        let waiting = riders(&root);
        let aboard: Vec<String> = waiting.iter().map(|rider| rider.head.clone()).collect();
        if aboard.is_empty() {
            break;
        }
        splitting.aboard(&aboard);
        let asked: Vec<Merging> = known
            .iter()
            .filter(|merging| aboard.contains(&merging.head))
            .cloned()
            .collect();
        let turn = this_run(&root, &waiting, asked, &mut splitting);
        let merged: Vec<String> = turn
            .takes
            .iter()
            .map(|merging| merging.head.clone())
            .collect();
        let run = turn.run(&merged, 0);
        red(&root, candidate, log, &run, &mut splitting);
        if riders(&root).len() == 2 {
            fell_alone += 1;
        }
    }
    assert!(
        fell_alone > 0,
        "the first rider to fail alone didn't fall by itself"
    );
    assert!(
        riders(&root).is_empty(),
        "riders still rode a train that gave up"
    );
    let why = fell(&root, "c3").unwrap_or_default();
    assert!(
        why.starts_with("the train gave up") && why.contains("c.log"),
        "a rider that never rode alone wasn't told the train gave up, and where: {why}"
    );
    assert_eq!(
        fell_lines(&root),
        [
            fallen("a1", Some(7997), Some("someone"), None),
            fallen("b2", Some(8020), Some("another"), None),
            fallen("c3", Some(8030), Some("a-third"), None),
        ],
        "a rider a train that gave up shed didn't keep its pull request and who opened \
         it, though it rode none of the last candidate"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_partial_landing_keeps_the_landed_drops_the_refused_and_seats_the_rest() {
    let root = root("partly");
    for (head, at, tell) in [
        ("a1", 10, Some("cgfuht")),
        ("b2", 20, Some("ncfyok")),
        ("c3", 30, None),
    ] {
        let mut rider = rider(head, at);
        rider.tell = tell.map(str::to_owned);
        board(&root, &rider).unwrap();
    }
    let merged: Vec<String> = ["a1", "b2", "c3"].map(str::to_owned).into();
    let landing = Landing::Partly {
        landed: "m1".to_owned(),
        kept: vec!["a1".to_owned()],
        refused: "b2".to_owned(),
        why: "GitHub refused #2: it is a draft".to_owned(),
    };
    after_landing(&root, landing, &run(&merged), &mut Splitting::default());
    assert_eq!(
        riders(&root),
        vec![rider("c3", 30)],
        "the rider after the refused one didn't stay aboard alone"
    );
    assert_eq!(fell(&root, "a1"), None, "the landed rider was told it fell");
    let why = fell(&root, "b2").unwrap_or_default();
    assert!(
        why.contains("is a draft") && why.contains("the rider before it landed as m1"),
        "the refused rider wasn't told why, and that the one before it stays: {why}"
    );
    assert_eq!(
        told(&root),
        [
            (
                "cgfuht".to_owned(),
                told::landed_word("a1", "jitsusama/a1", "m1")
            ),
            (
                "ncfyok".to_owned(),
                told::fell_word("b2", "jitsusama/b2", &why)
            ),
        ],
        "the landed rider's asker wasn't told it landed and the refused one's that it fell"
    );
    let kept: Vec<Value> = fs::read_to_string(folder(&root).join("landed.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let said: Vec<(&Value, &Value, &Value)> = kept
        .iter()
        .map(|line| (&line["heads"], &line["fell"], &line["boarded"]))
        .collect();
    assert_eq!(
        said,
        [
            (&json!(["a1"]), &Value::Null, &json!([10])),
            (&Value::Null, &json!(["b2"]), &json!([20])),
        ],
        "the landed rider's boarding wasn't kept beside its head, or the refused one's wait \
         was lost"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_rider_that_steps_off_keeps_its_wait_once_and_one_not_aboard_none() {
    let root = root("off");
    board(&root, &rider("a1", 10)).unwrap();
    leave(&root, "a1", Left::Off);
    leave(&root, "a1", Left::Off);
    leave(&root, "never", Left::Fell(Fell::of(&[])));
    let kept = fs::read_to_string(folder(&root).join("landed.jsonl")).unwrap();
    let lines: Vec<Value> = kept
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        lines
            .iter()
            .map(|line| (&line["off"], &line["fell"], &line["boarded"]))
            .collect::<Vec<_>>(),
        [(&json!(["a1"]), &Value::Null, &json!([10]))],
        "a rider that stepped off wasn't kept once with its boarding, or one not aboard was"
    );
    assert!(riders(&root).is_empty(), "the rider stayed aboard");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_landing_keeps_when_each_rider_boarded_in_its_heads_order() {
    let root = root("boarded");
    for (head, at) in [("a1", 10), ("b2", 20)] {
        board(&root, &rider(head, at)).unwrap();
    }
    // A rider whose file went keeps its slot, as none.
    let merged: Vec<String> = ["b2", "gone", "a1"].map(str::to_owned).into();
    after_landing(
        &root,
        Landing::Landed("m1".to_owned()),
        &run(&merged),
        &mut Splitting::default(),
    );
    let kept = fs::read_to_string(folder(&root).join("landed.jsonl")).unwrap();
    let line: Value = serde_json::from_str(kept.trim()).unwrap();
    assert_eq!(
        line["boarded"],
        json!([20, null, 10]),
        "the boarding times weren't kept in the heads' order: {line}"
    );
    assert!(riders(&root).is_empty(), "the landed riders stayed aboard");
    fs::remove_dir_all(&root).unwrap();
}

// Cadence charged the train's owner for #7997, #8020 and #8030 on
// 4 December: a landing's line named heads alone, so nothing on it said
// whose change each was.
#[test]
fn a_landing_keeps_each_riders_pull_request_and_who_opened_it() {
    let root = root("who");
    for (head, at) in [("a1", 10), ("b2", 20), ("c3", 30)] {
        board(&root, &rider(head, at)).unwrap();
    }
    // Cut in another order than they merged, one more than merged, and
    // one GitHub named no author for.
    let mergings = [
        opened("a1", 7997, "someone"),
        opened("unmerged", 8001, "neither"),
        merging("b2", 8020),
        opened("c3", 8030, "another"),
    ];
    let landing = Landing::Partly {
        landed: "m1".to_owned(),
        kept: heads(&["b2", "a1"]),
        refused: "c3".to_owned(),
        why: "GitHub refused #8030: it is a draft".to_owned(),
    };
    let merged = heads(&["b2", "a1", "c3"]);
    let partly = Run::of(&mergings, &merged, 0);
    after_landing(&root, landing, &partly, &mut Splitting::default());
    assert_eq!(
        fell_lines(&root),
        [fallen("c3", Some(8030), Some("another"), None)],
        "the rider a landing refused didn't keep its pull request and who opened it"
    );
    board(&root, &rider("c3", 30)).unwrap();
    let merged = heads(&["c3", "gone"]);
    let whole = Run::of(&mergings, &merged, 0);
    after_landing(
        &root,
        Landing::Landed("m2".to_owned()),
        &whole,
        &mut Splitting::default(),
    );
    let kept = fs::read_to_string(folder(&root).join("landed.jsonl")).unwrap();
    let landed: Vec<Value> = kept
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|line: &Value| !line["landed"].is_null())
        .collect();
    assert_eq!(
        landed
            .iter()
            .map(|line| (&line["heads"], &line["pulls"], &line["authors"]))
            .collect::<Vec<_>>(),
        [
            (
                &json!(["b2", "a1"]),
                &json!([8020, 7997]),
                &json!([null, "someone"])
            ),
            (
                &json!(["c3", "gone"]),
                &json!([8030, null]),
                &json!(["another", null])
            ),
        ],
        "a landing didn't keep each head's pull request and who opened it, in its heads' \
         order, none where it can't be told: {kept}"
    );
    fs::remove_dir_all(&root).unwrap();
}

// The review of #8068, 4 December: a merge the train couldn't revert
// stands on main though no gate ran that tree, and its line named
// neither its pull request nor who opened it.
#[test]
fn a_rider_that_falls_after_a_landing_keeps_its_pull_request_and_who_opened_it() {
    let root = root("fell-who");
    for (head, at) in [("a1", 10), ("b2", 20), ("c3", 30), ("d4", 40)] {
        board(&root, &rider(head, at)).unwrap();
    }
    let mergings = [opened("a1", 7997, "someone"), merging("b2", 8020)];
    // One reverted, one left on main, and one the run never cut.
    let merged = heads(&["a1", "b2", "c3"]);
    let landing = Landing::Reverted {
        reverted: vec![("a1".to_owned(), 9001)],
        kept: heads(&["b2"]),
        unsure: None,
        why: "main moved under it".to_owned(),
    };
    let reverted = Run::of(&mergings, &merged, 0);
    after_landing(&root, landing, &reverted, &mut Splitting::default());
    // A rider whose run could cut none keeps its slots, each none.
    fall(&root, "d4", "it conflicts with main", Fell::of(&[])).unwrap();
    // The review of #8079, 4 December: a merge GitHub couldn't say it
    // made read as standing on main, so a count of the trees no gate
    // ran charged its author for one that may never have landed.
    for (head, at) in [("e5", 50), ("f6", 60)] {
        board(&root, &rider(head, at)).unwrap();
    }
    let mergings = [merging("e5", 8040), merging("f6", 8050)];
    let merged = heads(&["e5", "f6"]);
    let landing = Landing::Reverted {
        reverted: vec![],
        kept: heads(&["e5"]),
        unsure: Some("f6".to_owned()),
        why: "GitHub can't say whether #8050 merged".to_owned(),
    };
    let unsaid = Run::of(&mergings, &merged, 0);
    after_landing(&root, landing, &unsaid, &mut Splitting::default());
    assert_eq!(
        fell_lines(&root),
        [
            fallen("a1", Some(7997), Some("someone"), Some("reverted")),
            fallen("b2", Some(8020), None, Some("stands")),
            fallen("c3", None, None, None),
            fallen("d4", None, None, None),
            fallen("e5", Some(8040), None, Some("stands")),
            fallen("f6", Some(8050), None, Some("unknown")),
        ],
        "a rider that fell after a landing didn't keep its pull request, who opened it \
         and what became of its merge, none where the run can't tell"
    );
    // The second review of #8079: only the slot was read, so a reason
    // naming the wrong revert, or a standing merge told it never
    // merged, passed; the reason is where an author learns which revert
    // to revert.
    for (head, says) in [
        ("a1", "a revert of #9001"),
        ("b2", "may stand on main"),
        ("c3", "stopped before merging it"),
        ("f6", "may stand on main"),
    ] {
        let why = fell(&root, head).unwrap_or_default();
        assert!(
            why.contains(says),
            "the rider {head} of a landing taken back wasn't told {says:?}: {why}"
        );
    }
    fs::remove_dir_all(&root).unwrap();
}

// The review of #8074, 4 December: only a reverted landing's falls were
// checked for whose they were, so a rider GitHub refused could lose its
// pull request and author with every test green.
#[test]
fn a_rider_a_landing_sheds_unmerged_keeps_its_pull_request_and_who_opened_it() {
    let root = root("shed-who");
    for (head, at) in [("a1", 10), ("b2", 20), ("c3", 30)] {
        board(&root, &rider(head, at)).unwrap();
    }
    let mergings = [
        opened("a1", 7997, "someone"),
        opened("b2", 8020, "another"),
        opened("c3", 8030, "a-third"),
    ];
    let turned = |refused: &str| Landing::Turned {
        refused: refused.to_owned(),
        why: format!("GitHub refused {refused}: 403"),
    };
    let mut splitting = Splitting::default();
    // A first rider refused falls alone, a second in a row sheds its
    // run, the rider behind it too, and so does a landing that can't
    // reach main.
    let merged = heads(&["a1", "b2", "c3"]);
    let first = Run::of(&mergings, &merged, 0);
    after_landing(&root, turned("a1"), &first, &mut splitting);
    let merged = heads(&["b2", "c3"]);
    let second = Run::of(&mergings, &merged, 0);
    after_landing(&root, turned("b2"), &second, &mut splitting);
    board(&root, &rider("d4", 40)).unwrap();
    let mergings = [opened("d4", 8040, "a-fourth")];
    let merged = heads(&["d4"]);
    let unreached = Run::of(&mergings, &merged, 0);
    let landing = Landing::Refused("main is protected".to_owned());
    after_landing(&root, landing, &unreached, &mut splitting);
    assert_eq!(
        fell_lines(&root),
        [
            fallen("a1", Some(7997), Some("someone"), None),
            fallen("b2", Some(8020), Some("another"), None),
            fallen("c3", Some(8030), Some("a-third"), None),
            fallen("d4", Some(8040), Some("a-fourth"), None),
        ],
        "a rider a landing shed unmerged didn't keep its pull request and who opened it"
    );
    fs::remove_dir_all(&root).unwrap();
}

// The review of #8074, 4 December: the falls before a landing is tried
// had their run's riders in hand and named nobody, though they are the
// commonest: a rider that broke the candidate, or conflicted.
#[test]
fn a_rider_shed_before_a_landing_keeps_its_pull_request_and_who_opened_it() {
    let root = root("early-who");
    for (head, at) in [("r9", 10), ("a1", 20), ("b2", 30), ("c3", 40)] {
        board(&root, &rider(head, at)).unwrap();
    }
    let mergings = [
        opened("r9", 9001, "a-reverter"),
        opened("a1", 7997, "someone"),
        opened("b2", 8020, "another"),
        opened("c3", 8030, "a-third"),
    ];
    let log = Path::new("/state/train/c.log");
    let mut splitting = Splitting::default();
    // An urgent rider that failed ahead of a search,
    let merged = heads(&["r9"]);
    let ahead = Run::of(&mergings, &merged, 0);
    fall_ahead(&root, "c1", log, &ahead, &mut splitting);
    // a rider that failed built alone,
    let red = flaky::Red {
        checkout: Path::new("/state/train/checkout"),
        base: "m0",
        candidate: "c2",
        log,
    };
    let breaking = [("a1".to_owned(), PathBuf::from("/state/train/a1.log"))];
    let merged = heads(&["a1", "b2"]);
    fall_breaking(
        &root,
        &red,
        Run::of(&mergings, &merged, 0).fell(),
        &breaking,
    );
    // and the riders of a candidate no builder took.
    let merged = heads(&["b2", "c3"]);
    let untaken = Run::of(&mergings, &merged, 0);
    let mut given_up = Splitting::default();
    assert!(given_up.untaken(0), "the first untaken candidate gave up");
    assert!(
        !unsent(&root, "c3", log, &untaken, &mut given_up, UNTAKEN_FOR),
        "the train never gave up on a candidate no builder took"
    );
    assert_eq!(
        fell_lines(&root),
        [
            fallen("r9", Some(9001), Some("a-reverter"), None),
            fallen("a1", Some(7997), Some("someone"), None),
            fallen("b2", Some(8020), Some("another"), None),
            fallen("c3", Some(8030), Some("a-third"), None),
        ],
        "a rider shed before a landing didn't keep its pull request and who opened it"
    );
    fs::remove_dir_all(&root).unwrap();
}

// The review of #8074, 4 December: a reason that couldn't be written, as
// on a full disk, ended the fall before the rider left, so no line was
// kept and it later read as stepped off, naming nobody, though its merge
// stood on main. The review of #8079 the same day: nothing held what
// the fall returns, that its asker is still told, what became of its
// merge, or that a `ready` of it then boards.
#[test]
fn a_rider_whose_reason_cant_be_written_still_falls_and_keeps_its_line() {
    let root = root("unwritten");
    let mut asked = rider("a1", 10);
    asked.tell = Some("cgfuht".to_owned());
    board(&root, &asked).unwrap();
    board(&root, &rider("b2", 20)).unwrap();
    // A file where the folder of reasons goes, so none can be written.
    fs::write(fell_folder(&root), "").unwrap();
    let mergings = [merging("a1", 7997), opened("b2", 8020, "another")];
    let merged = heads(&["a1"]);
    let landing = Landing::Reverted {
        reverted: vec![],
        kept: heads(&["a1"]),
        unsure: None,
        why: "main moved under it".to_owned(),
    };
    let reverted = Run::of(&mergings, &merged, 0);
    after_landing(&root, landing, &reverted, &mut Splitting::default());
    assert!(
        fall(&root, "b2", "it conflicts with main", reverted.fell()).is_err(),
        "a fall whose reason couldn't be written didn't say so"
    );
    assert!(
        riders(&root).is_empty(),
        "a rider whose reason couldn't be written stayed aboard"
    );
    assert_eq!(
        fell_lines(&root),
        [
            fallen("a1", Some(7997), None, Some("stands")),
            fallen("b2", Some(8020), Some("another"), None),
        ],
        "a rider whose reason couldn't be written kept no line of its fall, or not whose \
         it was and what became of its merge"
    );
    assert_eq!(
        told(&root).first().map(|(to, _)| to.as_str()),
        Some("cgfuht"),
        "the asker of a rider whose reason couldn't be written wasn't told it fell"
    );
    assert_eq!(
        seat(false, fell(&root, "a1")),
        Seat::Board,
        "a rider whose reason couldn't be written didn't board again"
    );
    fs::remove_dir_all(&root).unwrap();
}

// The review of #8079, 4 December: a full disk lets the reason's file be
// made and stops its words, and the empty file read as a reason, so the
// head was held off the train for one nobody could read while the
// train's log said it boards again.
#[test]
fn a_reason_with_nothing_in_it_holds_no_rider_off_the_train() {
    let root = root("blank-reason");
    fs::create_dir_all(fell_folder(&root)).unwrap();
    fs::write(fell_folder(&root).join("a1"), "").unwrap();
    fs::write(fell_folder(&root).join("b2"), "\n").unwrap();
    assert_eq!(
        (
            seat(false, fell(&root, "a1")),
            seat(false, fell(&root, "b2"))
        ),
        (Seat::Board, Seat::Board),
        "a reason with nothing in it held its rider off the train"
    );
    fs::remove_dir_all(&root).unwrap();
}

// The second review of #8079, 4 December: the one case of an unwritten
// reason put a file where the folder goes, so no part of a reason was
// ever there to take away, and taking it away could be deleted with
// every test green. A write stopped part way leaves words that read as
// a reason and hold the head off the train for half a sentence.
#[cfg(unix)]
#[test]
fn a_reason_not_written_whole_is_taken_away_or_said_to_stay() {
    let root = root("part-reason");
    for (head, at) in [("a1", 10), ("b2", 20)] {
        board(&root, &rider(head, at)).unwrap();
    }
    fs::create_dir_all(fell_folder(&root)).unwrap();
    // A link where the reason goes, into a folder that isn't there: it
    // is there to take away and takes no word.
    let linked = fell_folder(&root).join("a1");
    std::os::unix::fs::symlink(root.join("nowhere/a1"), &linked).unwrap();
    let said = fall(&root, "a1", "it conflicts with main", Fell::of(&[]))
        .expect_err("a reason that took no word was said written")
        .to_string();
    assert!(
        fs::symlink_metadata(&linked).is_err(),
        "what stood where a reason couldn't be written wasn't taken away"
    );
    assert!(
        said.contains("a ready of it boards again"),
        "a fall whose part reason was taken away didn't say it boards again: {said}"
    );
    // A folder where the reason goes can't be taken away as a file is.
    let stuck = fell_folder(&root).join("b2");
    fs::create_dir_all(&stuck).unwrap();
    let said = fall(&root, "b2", "it conflicts with main", Fell::of(&[]))
        .expect_err("a reason written over a folder was said written")
        .to_string();
    assert!(
        said.contains("couldn't be taken away") && !said.contains("boards again"),
        "a fall whose part reason stayed said it boards again: {said}"
    );
    assert_eq!(
        (riders(&root).len(), fell_lines(&root).len()),
        (0, 2),
        "a rider whose reason wasn't written whole stayed aboard, or kept no line"
    );
    fs::remove_dir_all(&root).unwrap();
}

// The second review of #8079: on a disk that takes neither the reason
// nor the record's line, the rider left with no trace, its asker told
// at boarding to push nothing and so with nothing to ask again by.
#[test]
fn a_rider_with_neither_its_reason_nor_its_line_kept_stays_aboard() {
    let root = root("no-trace");
    let mut asked = rider("a1", 10);
    asked.tell = Some("cgfuht".to_owned());
    board(&root, &asked).unwrap();
    // A file where the folder of reasons goes and a folder where the
    // record goes, so neither can be written.
    fs::write(fell_folder(&root), "").unwrap();
    fs::create_dir_all(folder(&root).join("landed.jsonl")).unwrap();
    let said = fall(&root, "a1", "it conflicts with main", Fell::of(&[]))
        .expect_err("a fall that kept nothing was said kept")
        .to_string();
    assert_eq!(
        riders(&root).len(),
        1,
        "a rider left the train with neither its reason nor its line kept"
    );
    assert!(
        said.contains("stays aboard"),
        "a fall that kept nothing didn't say its rider stays aboard: {said}"
    );
    let heard = told(&root);
    assert!(
        heard.len() == 1
            && heard[0].1.contains("stays aboard")
            && !heard[0].1.contains("has left the train"),
        "the asker of a rider that stays aboard wasn't told so, once: {heard:?}"
    );
    fs::remove_dir_all(&root).unwrap();
}

// The round on #8084, F1, F2, F12, F15, F16, F19, F22 and F23: a rider
// that stayed aboard rode the next run at once, a gate run each time on
// a disk that kept none of it, and stepped off untraced once its pull
// request read merged; that it stayed was said only in the log the same
// disk refused.
#[test]
fn a_fall_that_left_no_trace_is_tried_again_and_holds_the_train_until_kept() {
    let root = root("falls-again");
    let mut asked = rider("a1", 10);
    asked.tell = Some("cgfuht".to_owned());
    board(&root, &asked).unwrap();
    board(&root, &rider("b2", 20)).unwrap();
    assert!(
        !falls_again(&root),
        "a train no rider fell from untraced was held"
    );
    fs::write(fell_folder(&root), "").unwrap();
    fs::create_dir_all(folder(&root).join("landed.jsonl")).unwrap();
    let merged = [merging("a1", 7)];
    let knew = Fell::of(&merged).merged(Merged::Stands);
    fall(&root, "a1", "its merge may stand on main", knew).unwrap_err();
    // The disk still refuses both, so the train is held, twice over, and
    // its asker hears that it stays aboard the once.
    assert!(
        falls_again(&root) && falls_again(&root),
        "a train whose rider's fall left no trace started a run"
    );
    assert_eq!(
        (riders(&root).len(), told(&root).len()),
        (2, 1),
        "the rider left untraced, or its asker was told again each try"
    );
    // The disk takes both again: the fall is kept as its run knew it,
    // the rider leaves, its asker hears it fell, and the train goes on.
    fs::remove_file(fell_folder(&root)).unwrap();
    fs::remove_dir_all(folder(&root).join("landed.jsonl")).unwrap();
    assert!(
        !falls_again(&root),
        "a train whose rider's fall was kept at last stayed held"
    );
    assert_eq!(
        fell(&root, "a1").as_deref(),
        Some("its merge may stand on main"),
        "the fall tried again kept another reason"
    );
    assert_eq!(
        fell_lines(&root),
        vec![(json!(["a1"]), json!([7]), json!([null]), json!(["stands"]))],
        "the fall tried again didn't keep what its run knew of it"
    );
    let heard = told(&root);
    assert!(
        riders(&root).len() == 1 && heard.len() == 2 && heard[1].1.contains("has left the train"),
        "the rider stayed, or its asker wasn't told it left: {heard:?}"
    );
    assert!(!falls_again(&root), "a fall kept was tried again");
    fs::remove_dir_all(&root).unwrap();
}

// The second review of #8079: a part line was said lost, "and the rider
// leaving starts on one of its own", by each write after it, kept or
// not, so a failed one read as two lines that disagreed, once a rider.
#[test]
fn a_part_line_is_said_lost_only_by_the_line_kept_after_it() {
    let record = Path::new("/state/train/landed.jsonl");
    let full = io::Error::other("no space left");
    let unkept = landed::kept_said(record, "rider a1 leaving", true, Some(&full));
    assert!(
        unkept.contains("wasn't kept") && !unkept.contains("starts on one of its own"),
        "a line that wasn't kept was said to start on one of its own: {unkept}"
    );
    let kept = landed::kept_said(record, "rider a1 leaving", true, None);
    assert!(
        kept.contains("that line is lost") && kept.contains("starts on one of its own"),
        "a line kept after a part line didn't say the part line is lost: {kept}"
    );
    assert_eq!(
        landed::kept_said(record, "rider a1 leaving", false, None),
        "",
        "a line kept after a whole one said something"
    );
}

// The review of #8068, 4 December: the record's doc said a line is only
// ever added whole, but a write stopped short, by a full disk or a
// machine going down, left a part line that the next was joined to, so
// neither read.
#[test]
fn a_line_added_after_a_write_stopped_short_starts_on_its_own() {
    let root = root("short");
    fs::create_dir_all(folder(&root)).unwrap();
    let record = folder(&root).join("landed.jsonl");
    fs::write(&record, "{\"at\":1,\"landed\":\"m1\"}\n{\"at\":2,\"lan").unwrap();
    for (head, at) in [("a1", 10), ("b2", 20)] {
        board(&root, &rider(head, at)).unwrap();
    }
    leave(&root, "a1", Left::Off);
    leave(&root, "b2", Left::Fell(Fell::of(&[])));
    let kept = fs::read_to_string(&record).unwrap();
    let lines: Vec<Option<Value>> = kept
        .lines()
        .map(|line| serde_json::from_str(line).ok())
        .collect();
    assert_eq!(
        lines
            .iter()
            .map(|line| line
                .as_ref()
                .map(|line| (&line["landed"], &line["off"], &line["fell"])))
            .collect::<Vec<_>>(),
        [
            Some((&json!("m1"), &Value::Null, &Value::Null)),
            None,
            Some((&Value::Null, &json!(["a1"]), &Value::Null)),
            Some((&Value::Null, &Value::Null, &json!(["b2"]))),
        ],
        "a line added after a part line didn't start on a line of its own, or a line \
         after a whole one was set apart: {kept:?}"
    );
    // A record that's there and empty is added to as one not there.
    fs::write(&record, "").unwrap();
    board(&root, &rider("c3", 30)).unwrap();
    leave(&root, "c3", Left::Off);
    let kept = fs::read_to_string(&record).unwrap();
    assert!(
        kept.starts_with('{') && kept.lines().count() == 1,
        "a line added to an empty record didn't start it: {kept:?}"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn each_rider_with_an_asker_is_told_it_landed_or_fell_and_one_without_isnt() {
    let root = root("told");
    for (head, tell) in [("a1", Some("cgfuht")), ("b2", None), ("c3", Some("ncfyok"))] {
        let mut rider = rider(head, 10);
        rider.tell = tell.map(str::to_owned);
        board(&root, &rider).unwrap();
    }
    assert_eq!(
        rider_at(&root, "a1").and_then(|rider| rider.tell),
        Some("cgfuht".to_owned()),
        "a rider's asker wasn't kept aboard"
    );
    let merged = heads(&["a1", "b2"]);
    after_landing(
        &root,
        Landing::Landed("m1".to_owned()),
        &run(&merged),
        &mut Splitting::default(),
    );
    fall(&root, "c3", "it conflicts with main", Fell::of(&[])).unwrap();
    assert_eq!(
        told(&root),
        [
            (
                "cgfuht".to_owned(),
                told::landed_word("a1", "jitsusama/a1", "m1")
            ),
            (
                "ncfyok".to_owned(),
                told::fell_word("c3", "jitsusama/c3", "it conflicts with main")
            ),
        ],
        "the askers weren't each told once, or a rider without one was"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_first_rider_github_refuses_falls_alone() {
    let root = root("turned");
    for (head, at) in [("a1", 10), ("b2", 20)] {
        board(&root, &rider(head, at)).unwrap();
    }
    let merged: Vec<String> = ["a1", "b2"].map(str::to_owned).into();
    let landing = Landing::Turned {
        refused: "a1".to_owned(),
        why: "GitHub refused #1: it is a draft".to_owned(),
    };
    after_landing(&root, landing, &run(&merged), &mut Splitting::default());
    assert_eq!(
        riders(&root),
        vec![rider("b2", 20)],
        "the rider after a refused first one didn't stay aboard"
    );
    let why = fell(&root, "a1").unwrap_or_default();
    assert!(
        why.contains("is a draft") && why.contains("merged nothing"),
        "the refused first rider wasn't told why: {why}"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_run_is_clear_only_one_red_or_refusal_from_emptying_nothing() {
    assert!(
        Splitting::default().clear(),
        "a train with nothing behind it wasn't clear"
    );
    let mut searching = Splitting::default();
    searching.red(&heads(&["a1", "b2", "c3", "d4"]));
    assert!(!searching.clear(), "a train searching a red read as clear");
    let mut fell = Splitting::default();
    assert_eq!(
        fell.red(&heads(&["a1"])),
        After::Falls,
        "a lone red didn't fall"
    );
    assert!(
        !fell.clear(),
        "a train one lone red from dropping every rider read as clear"
    );
    fell.landed(&heads(&["b2"]));
    assert!(fell.clear(), "a landing didn't clear a lone fall");
    let mut turned = Splitting::default();
    turned.turned("a1");
    assert!(
        !turned.clear(),
        "a train one refusal from dropping every rider read as clear"
    );
    let mut untaken = Splitting::default();
    assert!(untaken.untaken(0), "the first untaken candidate gave up");
    assert!(
        !untaken.clear(),
        "a train waiting on a builder read as clear"
    );
    untaken.taken();
    assert!(untaken.clear(), "a taken candidate didn't end the wait");
}

#[test]
fn a_refused_first_rider_keeps_the_search_and_a_second_in_a_row_empties_the_train() {
    let root = root("turned-twice");
    for (head, at) in [("a1", 10), ("b2", 20), ("c3", 30), ("d4", 40), ("r9", 50)] {
        board(&root, &rider(head, at)).unwrap();
    }
    let mut splitting = Splitting::default();
    assert_eq!(
        splitting.red(&heads(&["a1", "b2", "c3", "d4"])),
        After::Narrows,
        "a red of four didn't narrow"
    );
    let turned = |refused: &str| Landing::Turned {
        refused: refused.to_owned(),
        why: format!("GitHub refused {refused}: 403"),
    };
    let riding: Vec<String> = ["a1", "b2"].map(str::to_owned).into();
    after_landing(&root, turned("a1"), &run(&riding), &mut splitting);
    assert_eq!(
        splitting.take(),
        1,
        "the search forgot the red lies among the three riders after the refused one"
    );
    // An urgent rider refused ahead of the search counts toward no run.
    let boarding = heads(&["b2", "r9"]);
    let ahead = splitting.ahead(&heads(&["r9"]), &boarding);
    assert_eq!(ahead.as_deref(), Some("r9"), "the revert didn't ride ahead");
    after_landing(&root, turned("r9"), &run(&heads(&["r9"])), &mut splitting);
    assert_eq!(
        splitting.take(),
        1,
        "a refusal ahead of the search ended it"
    );
    let riding: Vec<String> = ["b2"].map(str::to_owned).into();
    assert_eq!(
        splitting.ahead(&[], &boarding),
        None,
        "no urgent rider waits"
    );
    after_landing(&root, turned("b2"), &run(&riding), &mut splitting);
    let why = fell(&root, "b2").unwrap_or_default();
    assert!(
        why.contains("refused the train's first rider before"),
        "a second refusal in a row wasn't read as GitHub refusing the train: {why}"
    );
    assert_eq!(
        splitting,
        Splitting::default(),
        "the train kept a search after GitHub refused it twice"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_candidate_no_builder_took_keeps_its_riders_and_search_until_it_gives_up() {
    let root = root("untaken");
    for (head, at) in [("a1", 10), ("b2", 20), ("c3", 30), ("d4", 40)] {
        board(&root, &rider(head, at)).unwrap();
    }
    let mut splitting = Splitting::default();
    assert_eq!(
        splitting.red(&heads(&["a1", "b2", "c3", "d4"])),
        After::Narrows,
        "a red of four didn't narrow"
    );
    let log = Path::new("/state/train/u.log");
    let riding = ["a1".to_owned(), "b2".to_owned()];
    // A gate that exits at once comes back every few seconds, so the
    // train gives up by time, not by how many it ran.
    let mut now = 1000;
    while now < 1000 + UNTAKEN_FOR {
        assert!(
            unsent(&root, "u1", log, &run(&riding), &mut splitting, now),
            "the train gave up {} s into candidates no builder took",
            now - 1000
        );
        assert_eq!(
            riders(&root).len(),
            4,
            "a rider fell from a run no builder took"
        );
        assert_eq!(
            splitting.take(),
            2,
            "a run no builder took lost the train's search"
        );
        now += 5;
    }
    assert!(
        !unsent(&root, "u1", log, &run(&riding), &mut splitting, now),
        "the train never gave up on candidates no builder took"
    );
    let left: Vec<String> = riders(&root).into_iter().map(|rider| rider.head).collect();
    assert_eq!(
        left,
        ["c3", "d4"],
        "riders that didn't ride the last candidate fell, or its riders didn't"
    );
    assert_eq!(
        splitting.take(),
        usize::MAX,
        "the riders left aboard didn't start a search afresh"
    );
    let why = fell(&root, "b2").unwrap_or_default();
    assert!(
        why.starts_with("no builder or evaluator took") && why.contains("u.log"),
        "a rider wasn't told no builder took the train, and where: {why}"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_run_a_builder_took_counts_the_untaken_afresh() {
    let mut splitting = Splitting::default();
    assert!(splitting.untaken(0), "the train gave up at once");
    assert!(
        splitting.untaken(UNTAKEN_FOR - 1),
        "the train gave up too soon"
    );
    splitting.taken();
    assert!(
        splitting.untaken(UNTAKEN_FOR),
        "untaken time before a run a builder took still counted"
    );
    assert!(
        splitting.untaken(2 * UNTAKEN_FOR - 1),
        "untaken time before a run a builder took still counted"
    );
    assert!(
        !splitting.untaken(2 * UNTAKEN_FOR),
        "the train never gave up"
    );
}

#[test]
fn a_rider_that_fell_rides_no_more_and_runs_again_alone() {
    let root = root("fell");
    board(&root, &rider("a1", 10)).unwrap();
    fall(&root, "a1", "it conflicts with main", Fell::of(&[])).unwrap();
    assert!(riders(&root).is_empty(), "a rider that fell still rode");
    assert_eq!(
        seat(false, fell(&root, "a1")),
        Seat::Fell("it conflicts with main".to_owned()),
        "a head that fell boarded again"
    );
    assert_eq!(seat(true, None), Seat::Rides, "a rider boarded twice");
    assert_eq!(seat(false, None), Seat::Board, "a new head didn't board");
    fs::remove_dir_all(&root).unwrap();
}

/// `said` as the heads they are.
pub(super) fn heads(said: &[&str]) -> Vec<String> {
    said.iter().map(|head| (*head).to_owned()).collect()
}

#[test]
fn an_urgent_rider_the_search_doesnt_lie_among_rides_ahead_of_it() {
    let mut splitting = Splitting::default();
    let boarding = heads(&["a1", "b2", "c3", "d4", "r8", "r9"]);
    assert_eq!(
        splitting.ahead(&heads(&["r9"]), &boarding),
        None,
        "an urgent rider rode apart with no search to ride ahead of"
    );
    splitting.red(&heads(&["a1", "b2", "c3", "d4"]));
    assert_eq!(
        splitting.ahead(&heads(&["b2", "r9", "r8"]), &boarding),
        Some("r9".to_owned()),
        "a revert that boarded mid-search waited it out, a suspect rode ahead of its own \
         search, or two urgent riders rode together"
    );
    assert_eq!(
        splitting.ahead(&heads(&["r7", "r9"]), &boarding),
        Some("r9".to_owned()),
        "an urgent rider that can't board yet held the search up"
    );
    splitting.red_ahead();
    assert_eq!(
        splitting.take(),
        2,
        "a red ahead of the search changed what it searches"
    );
    assert!(!splitting.clear(), "a red ahead of the search ended it");
    splitting.landed(&heads(&["r9"]));
    assert_eq!(
        splitting.take(),
        2,
        "a landing ahead of the search changed what it searches"
    );
}

#[test]
fn a_search_whose_suspect_left_the_train_narrows_only_among_those_left() {
    let mut splitting = Splitting::default();
    splitting.red(&heads(&["a1", "b2", "c3", "d4"]));
    // a1 conflicts with main and falls, and e5 boards behind the search.
    splitting.aboard(&heads(&["b2", "c3", "d4", "e5"]));
    assert_eq!(
        splitting.take(),
        1,
        "the search still counted a rider that left"
    );
    assert!(
        !splitting.may_ride("e5"),
        "a rider that boarded after the red rode the search"
    );
    splitting.aboard(&heads(&["e5"]));
    assert!(
        !splitting.searching() && splitting.may_ride("e5"),
        "a search none of whose riders is left went on"
    );
}

/// Which of `riders` riders land and which fall, in order, and how many
/// candidates it took, when a candidate fails as `fails` says of the
/// riders it holds: `Splitting` choosing whom each takes, as in `ride`.
fn split_out(riders: usize, fails: &dyn Fn(&[usize]) -> bool) -> (Vec<usize>, Vec<usize>, usize) {
    let mut aboard: Vec<usize> = (0..riders).collect();
    let (mut landed, mut fell, mut runs) = (Vec::new(), Vec::new(), 0);
    let mut splitting = Splitting::default();
    while !aboard.is_empty() && runs < 50 {
        let riding: Vec<usize> = aboard
            .iter()
            .copied()
            .filter(|rider| splitting.may_ride(&rider.to_string()))
            .take(splitting.take())
            .collect();
        let named: Vec<String> = riding.iter().map(usize::to_string).collect();
        runs += 1;
        let gone = if fails(&riding) {
            match splitting.red(&named) {
                After::Narrows => continue,
                After::Falls => riding,
                After::AllFall => aboard.clone(),
            }
        } else {
            splitting.landed(&named);
            landed.extend(riding.iter().copied());
            aboard.retain(|rider| !riding.contains(rider));
            continue;
        };
        fell.extend(gone.iter().copied());
        aboard.retain(|rider| !gone.contains(rider));
    }
    (landed, fell, runs)
}

#[test]
fn a_red_train_splits_until_the_rider_that_breaks_it_falls_alone() {
    for breaks in 0..5 {
        let (landed, fell, runs) = split_out(5, &|riding| riding.contains(&breaks));
        assert_eq!(
            fell,
            vec![breaks],
            "not only rider {breaks}, which broke the train, fell"
        );
        let others: Vec<usize> = (0..5).filter(|rider| *rider != breaks).collect();
        assert_eq!(
            landed, others,
            "the riders that broke nothing beside rider {breaks} didn't land"
        );
        assert!(
            runs <= 5,
            "the split took {runs} runs to find rider {breaks} of five"
        );
    }
}

#[test]
fn two_riders_that_break_the_train_each_fall_and_the_rest_land() {
    let (landed, fell, _) = split_out(5, &|riding| riding.contains(&1) || riding.contains(&3));
    assert_eq!(
        fell,
        vec![1, 3],
        "the two riders that broke the train didn't both fall"
    );
    assert_eq!(
        landed,
        vec![0, 2, 4],
        "the riders that broke nothing didn't land"
    );
}

#[test]
fn two_breakers_boarded_one_after_the_other_send_the_riders_behind_back_alone() {
    let (landed, fell, _) = split_out(5, &|riding| riding.contains(&1) || riding.contains(&2));
    assert_eq!(
        landed,
        vec![0],
        "a rider boarded before the two breakers didn't land"
    );
    assert_eq!(
        fell,
        vec![1, 2, 3, 4],
        "the riders from the first breaker on didn't all fall back to running alone"
    );
}

#[test]
fn a_train_red_for_every_rider_gives_up_rather_than_halving_through_them_all() {
    let (landed, fell, runs) = split_out(5, &|_| true);
    assert!(landed.is_empty(), "a rider landed on a train red for all");
    assert_eq!(
        fell,
        vec![0, 1, 2, 3, 4],
        "not every rider of a red train fell"
    );
    assert!(
        runs <= 6,
        "a train red for every rider took {runs} runs to give up, where running each \
         again alone takes five"
    );
}

#[test]
fn a_merge_is_worded_as_githubs_merge_button_words_it() {
    assert_eq!(
        subject(5066, "Jitsusama", "jitsusama/quarantine-stands-apart"),
        "Merge pull request #5066 from Jitsusama/jitsusama/quarantine-stands-apart",
        "the net's searches read a merge's pull request from these words"
    );
}

/// Git in `repo` with no user's or system's config, as the other
/// modules' tests run it, giving what it printed or why it failed.
pub(super) fn git_in(repo: &Path, arguments: &[&str]) -> Result<String, String> {
    let ran = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(arguments)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .map_err(|error| error.to_string())?;
    if ran.status.success() {
        Ok(String::from_utf8_lossy(&ran.stdout).trim().to_owned())
    } else {
        Err(String::from_utf8_lossy(&ran.stderr).into_owned())
    }
}

/// A rider at `head` put aboard the train under `root`.
pub(super) fn aboard(root: &Path, head: &str) {
    board(root, &rider(head, 1)).unwrap();
}

/// A repository at `repo` holding one commit on main, which it gives.
pub(super) fn based(repo: &Path) -> String {
    fs::create_dir_all(repo).unwrap();
    git_in(repo, &["init", "--quiet", "-b", "main"]).unwrap();
    fs::write(repo.join("shared"), "main\n").unwrap();
    git_in(repo, &["add", "shared"]).unwrap();
    git_in(repo, &["commit", "--quiet", "-m", "base"]).unwrap();
    git_in(repo, &["rev-parse", "HEAD"]).unwrap()
}

/// Commit `words` as `file` in `repo` on `from`, giving the commit.
pub(super) fn change(repo: &Path, from: &str, file: &str, words: &str) -> String {
    git_in(repo, &["checkout", "--quiet", "--detach", from]).unwrap();
    fs::write(repo.join(file), words).unwrap();
    git_in(repo, &["add", file]).unwrap();
    git_in(repo, &["commit", "--quiet", "-m", file]).unwrap();
    git_in(repo, &["rev-parse", "HEAD"]).unwrap()
}

pub(super) fn merging(head: &str, number: u64) -> Merging {
    Merging {
        number,
        head: head.to_owned(),
        subject: subject(number, "o", head),
        title: format!("change {number}"),
        author: None,
    }
}

#[test]
fn a_candidate_merges_each_rider_and_leaves_out_one_that_conflicts() {
    let repo = root("cut");
    let base = based(&repo);
    let git = |arguments: &[&str]| git_in(&repo, arguments);
    let apart = change(&repo, &base, "apart", "one\n");
    let clashes = change(&repo, &base, "shared", "theirs\n");
    let main = change(&repo, &base, "shared", "mains\n");
    let done = cut(&git, &main, &[merging(&apart, 1), merging(&clashes, 2)]).unwrap();
    assert_eq!(
        done,
        Cut {
            merged: vec![apart.clone()],
            conflicted: vec![clashes],
        },
        "the candidate didn't merge the rider apart and leave out the one that clashed"
    );
    assert_eq!(
        git(&["log", "-1", "--format=%P"]).unwrap(),
        format!("{main} {apart}"),
        "the candidate's merge doesn't sit on main with the rider beside it"
    );
    assert!(
        git(&["status", "--porcelain"]).unwrap().is_empty(),
        "the conflicted merge was left half done"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_rider_that_clashes_only_with_a_rider_before_it_falls_saying_so() {
    let (root, repo) = (root("fell-why"), root("fell-why-repo"));
    let main = based(&repo);
    let git = |arguments: &[&str]| git_in(&repo, arguments);
    let first = change(&repo, &main, "apart", "one\n");
    let second = change(&repo, &main, "apart", "two\n");
    let mains = change(&repo, &main, "shared", "mains\n");
    let refused = change(&repo, &main, "shared", "theirs\n");
    for (number, head) in [(1, &first), (2, &second), (3, &refused)] {
        board(&root, &rider(head, number)).unwrap();
    }
    let riding = [
        merging(&first, 1),
        merging(&second, 2),
        merging(&refused, 3),
    ];
    let done = cut(&git, &mains, &riding).unwrap();
    super::fall_conflicting(&root, &git, &riding, &done.conflicted, &mains);
    assert_eq!(
        fell_lines(&root),
        [
            fallen(&second, Some(2), None, None),
            fallen(&refused, Some(3), None, None),
        ],
        "a rider that conflicted didn't keep its pull request"
    );
    let short = crate::state::short(&mains);
    assert_eq!(
        seat(false, fell(&root, &second)),
        Seat::Fell(format!(
            "it conflicts with the riders merged before it on main at {short}"
        )),
        "a rider that merges onto main alone fell as conflicting with main"
    );
    assert_eq!(
        seat(false, fell(&root, &refused)),
        Seat::Fell(format!("it conflicts with main at {short}")),
        "a rider main alone refuses fell for another reason"
    );
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_train_nothing_holds_waits_for_nothing() {
    let (nowhere, git) = (Path::new("no state folder"), |_: &[&str]| Ok(String::new()));
    assert!(
        !waits_while_held(nowhere, &git, || None),
        "nothing held, no wait"
    );
}

#[test]
fn a_held_train_waits_until_the_hold_goes() {
    let asked = std::cell::Cell::new(0);
    let held = || {
        asked.set(asked.get() + 1);
        (asked.get() <= 3).then(|| crate::holds::Held {
            why: "a switch holds the net".to_owned(),
            from: Some("16V6F4".to_owned()),
        })
    };
    let (nowhere, git) = (Path::new("no state folder"), |_: &[&str]| Ok(String::new()));
    assert!(
        waits_while_held(nowhere, &git, held),
        "a hold is waited out"
    );
    assert_eq!(asked.get(), 4, "the wait ends only once the hold has gone");
}

#[test]
fn a_pause_file_holds_the_train_as_it_holds_the_watch() {
    let root = root("pause-holds");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("pause"), "").unwrap();
    let held = net_held(&root).expect("a pause file holds the train");
    assert!(held.from.is_none(), "a pause file is no session's hold");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_trains_gate_waits_for_its_turn_where_it_runs() {
    // #8091's second round, F38 and F57: a candidate's gate on a machine
    // that builds for itself was told from a session's by `--lent-only`,
    // which both carry. The train's asks by the mark the run again sets.
    let gate = gate_in(Path::new("/a/candidate"));
    let words: Vec<_> = std::iter::once(gate.get_program())
        .chain(gate.get_args())
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        words,
        ["nix-offload", "there", "--lent-only", "--changed"],
        "the train's gate wasn't the gate a change runs by hand"
    );
    assert_eq!(
        gate.get_current_dir(),
        Some(Path::new("/a/candidate")),
        "the train's gate didn't run in the candidate's checkout"
    );
    let asks: Vec<(String, Option<String>)> = gate
        .get_envs()
        .map(|(name, value)| {
            (
                name.to_string_lossy().into_owned(),
                value.map(|value| value.to_string_lossy().into_owned()),
            )
        })
        .collect();
    assert_eq!(
        asks,
        [
            ("NIX_OFFLOAD_WAITS_HERE".to_owned(), Some("1".to_owned())),
            ("SSH_AUTH_SOCK".to_owned(), None),
        ],
        "the train's gate didn't ask to wait for its turn, or kept a session's keys"
    );
}

// Git gives a fetch no bound of its own. The landing fetches main to
// judge what moved it between the train's merges, with main on a tree
// neither kept nor reverted, and a link that stalled there held the
// train and every merge that waits on its landing, with no word in
// its log. A fetch is stopped at a bound, as a call to GitHub is, and
// said to have given no answer; no other word of git's is bound.
#[test]
fn a_fetch_that_gives_no_answer_is_stopped_at_its_bound_and_said_so() {
    let remote = root("fetch-stalls-remote");
    based(&remote);
    let checkout = root("fetch-stalls");
    let (from, to) = (remote.display().to_string(), checkout.display().to_string());
    git_in(&remote, &["clone", "--quiet", &from, &to]).unwrap();
    // The remote answers a fetch only after `waits`.
    let answers_after = |waits: &str| {
        let serves = format!("{waits}; git upload-pack");
        git_in(&checkout, &["config", "remote.origin.uploadpack", &serves]).unwrap();
    };
    let fetch = ["fetch", "--quiet", "origin", "main"];
    // Longer than the bound given below by more than any load makes
    // git slow to start, and never waited out: the bound cuts it.
    answers_after("sleep 5");
    let stalled = run_git_within(&["timeout", "-k", "1", "0.3"], &checkout, &fetch);
    assert!(
        matches!(&stalled, Err(why) if why.ends_with(STOPPED)),
        "a fetch that gave no answer wasn't stopped at its bound, or wasn't said to have \
         given none: {stalled:?}"
    );
    answers_after("true");
    assert!(
        within(&fetch) == FETCH_WITHIN && run_git(&checkout, &fetch).is_ok(),
        "a fetch isn't run under the train's bound for one, or one that answers fails \
         under it: {:?}",
        within(&fetch)
    );
    assert!(
        within(&["rev-parse", "HEAD"]).is_empty() && within(&["clone", "--quiet"]).is_empty(),
        "a word of git's that reaches no remote, or a clone, is bound as a fetch is"
    );
    for folder in [remote, checkout] {
        fs::remove_dir_all(folder).unwrap();
    }
}
