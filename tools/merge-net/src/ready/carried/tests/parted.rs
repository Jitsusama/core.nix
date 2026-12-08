//! How nix is asked of many VM tests: in which parts, how many at
//! once, under what limit, and what is told where a part says
//! nothing.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::super::*;

/// A folder of this case's own, empty.
fn folder(name: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("merge-net-parted-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the case's folder wasn't made");
    folder
}

/// A nix that names each test's derivation by the commit asked of,
/// once it has run `first`: a script told the commit as `$commit`,
/// the tests as its words, its limit as `$WITHIN` and `kept` as
/// `$KEPT`.
fn told(first: &'static str, kept: &Path) -> impl Fn(&str) -> Command + Sync {
    let script = format!(
        r#"names=$(printf '%s' "$5" | sed 's/.*\[ //; s/ \]//; s/"//g')
set -- "$3" $names
commit=${{1#*rev=}}; commit=${{commit%%#*}}; shift
{first}
out=; for name in "$@"; do out="$out,\"/nix/store/$commit-$name.drv\""; done
echo "[${{out#,}}]""#
    );
    let kept = kept.to_owned();
    move |within: &str| {
        let mut shell = Command::new("sh");
        shell.args(["-c", &script, "nix"]);
        shell.env("KEPT", &kept).env("WITHIN", within);
        shell
    }
}

/// As many VM tests as `count`, named by their place.
fn vms(count: usize) -> Vec<String> {
    (0..count).map(|n| format!("vm-{n:02}")).collect()
}

/// What a nix made by [`told`] says of `tests` at `commit`.
fn at(commit: &str, tests: &[&str]) -> Vec<String> {
    let drv = |test: &&str| format!("/nix/store/{commit}-{test}.drv");
    tests.iter().map(drv).collect()
}

// On 8 December nix took 488 seconds to say 32 VM tests, under one
// limit of 300 whatever their count, so no ask of them could end.
#[test]
fn many_tests_are_asked_in_even_parts_each_given_longer_the_more_it_holds() {
    let kept = folder("parts");
    // Fails where its limit isn't that of the tests it holds, and
    // keeps the commit and the count it was asked of.
    let first = r#"[ "$WITHIN" = $((300 + 30 * $#)) ] || exit 1
echo "$commit $#" >> "$KEPT""#;
    // Fewer than eight go to one nix; thirteen go in three parts and
    // seventeen in four, none more than a test larger than another;
    // the 32 of 8 December go eight to a nix.
    let table: [(usize, &[usize]); 6] = [
        (2, &[2]),
        (7, &[7]),
        (8, &[4, 4]),
        (13, &[4, 4, 5]),
        (17, &[4, 4, 4, 5]),
        (32, &[8, 8, 8, 8]),
    ];
    for (count, sizes) in table {
        let names = vms(count);
        let tests: Vec<&str> = names.iter().map(String::as_str).collect();
        let asked = kept.join(format!("asked-{count}"));
        assert_eq!(
            at_both(&told(first, &asked), "/a", ("h", "m"), &tests, 3),
            Ok((at("h", &tests), at("m", &tests))),
            "{count} tests weren't said in their order at each commit, each part given \
             its own limit"
        );
        let mut parts: Vec<String> = fs::read_to_string(&asked)
            .expect("no nix kept what it was asked")
            .lines()
            .map(str::to_owned)
            .collect();
        parts.sort();
        let of = |commit: &str| -> Vec<String> {
            sizes
                .iter()
                .map(|size| format!("{commit} {size}"))
                .collect()
        };
        assert_eq!(
            parts,
            [of("h"), of("m")].concat(),
            "{count} tests weren't asked of nix in parts of {sizes:?} at each commit"
        );
    }
    assert_eq!(
        [within(2), within(32), within(1000), within(usize::MAX)],
        ["360", "1260", "3600", "3600"],
        "the seconds nix has don't grow with the tests asked of, or pass an hour"
    );
}

#[test]
fn parts_are_asked_at_once_and_no_more_than_told() {
    let names = vms(8);
    let tests: Vec<&str> = names.iter().map(String::as_str).collect();
    let whole = Ok((at("h", &tests), at("m", &tests)));
    // A nix that answers only once another has begun beside it. It
    // looks for thirty seconds, long enough for a second thread to
    // start under any load, so asks made one after another fail here
    // rather than wait for ever.
    let beside = r#": > "$KEPT/$$"
tries=0
until [ $(($(ls "$KEPT" | wc -l))) -ge 2 ]; do
    tries=$((tries + 1)); [ "$tries" -le 300 ] || exit 1; sleep 0.1
done"#;
    assert_eq!(
        at_both(
            &told(beside, &folder("beside")),
            "/a",
            ("h", "m"),
            &tests,
            2
        ),
        whole,
        "two parts weren't asked at once where two nix may run together"
    );
    // A nix that fails where another runs beside it.
    let alone = r#"[ -z "$(ls "$KEPT")" ] || exit 1
: > "$KEPT/$$"; trap 'rm -f "$KEPT/$$"' EXIT"#;
    assert_eq!(
        at_both(&told(alone, &folder("alone")), "/a", ("h", "m"), &tests, 1),
        whole,
        "more than one nix ran at once where one may"
    );
}

#[test]
fn a_part_nix_refuses_is_told_though_the_rest_answer_or_one_was_stopped() {
    let names = vms(8);
    let tests: Vec<&str> = names.iter().map(String::as_str).collect();
    let refused = Uncarried::owed(
        "nix didn't say how m builds the VM tests merge-net needs named: error: no vm-07"
            .to_owned(),
    );
    // The merge's second part is refused; the three others answer.
    let one = r#"case "$commit $*" in "m "*vm-07*) echo 'error: no vm-07' >&2; exit 1;; esac"#;
    assert_eq!(
        at_both(&told(one, &folder("one")), "/a", ("h", "m"), &tests, 4),
        Err(refused.clone()),
        "a part nix refused was lost among the parts it answered"
    );
    // The head's first part is stopped as well, once the merge's
    // second is refused: it looks for that for thirty seconds, so the
    // two both end whatever order their threads start in.
    let two = r#"case "$commit $*" in
"m "*vm-07*) : > "$KEPT/refused"; echo 'error: no vm-07' >&2; exit 1;;
"h "*vm-00*)
    tries=0
    until [ -e "$KEPT/refused" ]; do
        tries=$((tries + 1)); [ "$tries" -le 300 ] || exit 1; sleep 0.1
    done
    exit 124;;
esac"#;
    assert_eq!(
        at_both(&told(two, &folder("two")), "/a", ("h", "m"), &tests, 4),
        Err(refused),
        "a part that was stopped was told in place of one nix refused, which asking \
         again doesn't mend"
    );
    // And the other way about: the head's first refused, the merge's
    // second stopped after it.
    let turned = r#"case "$commit $*" in
"h "*vm-00*) : > "$KEPT/refused"; echo 'error: no vm-00' >&2; exit 1;;
"m "*vm-07*)
    tries=0
    until [ -e "$KEPT/refused" ]; do
        tries=$((tries + 1)); [ "$tries" -le 300 ] || exit 1; sleep 0.1
    done
    exit 124;;
esac"#;
    let first = Uncarried::owed(
        "nix didn't say how h builds the VM tests merge-net needs named: error: no vm-00"
            .to_owned(),
    );
    assert_eq!(
        at_both(
            &told(turned, &folder("turned")),
            "/a",
            ("h", "m"),
            &tests,
            4
        ),
        Err(first.clone()),
        "a part stopped after one nix refused was told in its place"
    );
    // Asked one at a time, nothing is asked once a part has failed.
    let kept = folder("ends");
    let ends = r#"echo "$commit" >> "$KEPT/asked"
case "$*" in *vm-00*) echo 'error: no vm-00' >&2; exit 1;; esac"#;
    assert_eq!(
        at_both(&told(ends, &kept), "/a", ("h", "m"), &tests, 1),
        Err(first),
        "the first part nix refused wasn't what was told"
    );
    assert_eq!(
        fs::read_to_string(kept.join("asked")).expect("no nix kept what it was asked"),
        "h\n",
        "nix was asked of more parts after one had failed"
    );
}
