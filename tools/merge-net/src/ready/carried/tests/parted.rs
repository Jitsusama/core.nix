//! How nix is asked of many VM tests: in which parts, how many at
//! once, under what limit, and what is told where a part says
//! nothing.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::super::*;

/// A folder of this case's own, empty.
pub(super) fn folder(name: &str) -> PathBuf {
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
fn told(first: &str, kept: &Path) -> impl Fn(&str) -> Command + Sync {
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

/// What a nix made by [`told`] says of `tests` at `commit`: the
/// derivation it gives each there.
pub(super) fn at(commit: &str, tests: &[&str]) -> Vec<String> {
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
            at_both(&told(first, &asked), "/a", ("h", "m"), &tests, (3, OR)),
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
    fs::remove_dir_all(&kept).expect("the case's folder wasn't cleared");
    assert_eq!(
        [within(2), within(32), within(1000), within(usize::MAX)],
        ["360", "1260", "3600", "3600"],
        "the seconds nix has don't grow with the tests asked of, or pass an hour"
    );
    // Eight of the desktop's tests held 6.2 GB in one nix.
    assert_eq!(
        [memory_to(8), memory_to(1), memory_to(usize::MAX)],
        [9 << 30, 2 << 30, u64::MAX],
        "the memory a nix wants doesn't grow with the tests it says"
    );
}

/// A shell's `await NAME`, which waits until the file NAME is in
/// `$KEPT`: for thirty seconds, long enough for another thread to
/// start under any load, and then fails saying so, so a case whose
/// nix never run beside each other ends rather than waits for ever.
const AWAIT: &str = r#"await() {
    tries=0
    until [ -e "$KEPT/$1" ]; do
        tries=$((tries + 1)); sleep 0.1
        [ "$tries" -le 300 ] || { echo "the case waited too long for $1" >&2; exit 1; }
    done
}"#;

#[test]
fn parts_are_asked_at_once_and_no_more_than_told() {
    let names = vms(8);
    let tests: Vec<&str> = names.iter().map(String::as_str).collect();
    let whole = Ok((at("h", &tests), at("m", &tests)));
    // A nix that answers only once another has begun beside it: the
    // first to begin waits for the second.
    let beside = format!(
        r#"{AWAIT}
if mkdir "$KEPT/first" 2>/dev/null; then await second; else : > "$KEPT/second"; fi"#
    );
    let (two, one) = (folder("beside"), folder("alone"));
    let at_once = at_both(&told(&beside, &two), "/a", ("h", "m"), &tests, (2, OR));
    // A nix that fails where another runs beside it: each leaves its
    // mark before it looks, so two begun together both see two.
    let alone = r#": > "$KEPT/$$"; trap 'rm -f "$KEPT/$$"' EXIT
[ $(($(ls "$KEPT" | wc -l))) -eq 1 ] || { echo 'another nix runs beside' >&2; exit 1; }"#;
    let in_turn = at_both(&told(alone, &one), "/a", ("h", "m"), &tests, (1, OR));
    for kept in [two, one] {
        fs::remove_dir_all(&kept).expect("the case's folder wasn't cleared");
    }
    assert_eq!(
        at_once, whole,
        "two parts weren't asked at once where two nix may run together"
    );
    assert_eq!(
        in_turn, whole,
        "more than one nix ran at once where one may"
    );
}

#[test]
fn a_part_nix_refuses_is_told_though_the_rest_answer_or_one_was_stopped() {
    let names = vms(8);
    let tests: Vec<&str> = names.iter().map(String::as_str).collect();
    let refused = |commit: &str, test: &str| {
        Uncarried::owed(format!(
            "nix didn't say how {commit} builds the VM tests merge-net needs named: error: \
             no {test}"
        ))
    };
    let asked = |first: &str, at_once: usize| {
        let kept = folder("refused");
        let said = at_both(&told(first, &kept), "/a", ("h", "m"), &tests, (at_once, OR));
        let asked = fs::read_to_string(kept.join("asked")).unwrap_or_default();
        fs::remove_dir_all(&kept).expect("the case's folder wasn't cleared");
        (said, asked)
    };
    // The merge's second part is refused; the three others answer.
    let one = r#"case "$commit $*" in "m "*vm-07*) echo 'error: no vm-07' >&2; exit 1;; esac"#;
    assert_eq!(
        asked(one, 4).0,
        Err(refused("m", "vm-07")),
        "a part nix refused was lost among the parts it answered"
    );
    // One part is refused and another stopped, each only once the
    // other has begun, so both end whatever order their threads start
    // in: the refusal is told, whichever comes first among the parts.
    let both = |refuses: &str, test: &str, stops: &str| {
        format!(
            r#"{AWAIT}
case "$commit $*" in
{refuses}) await began; : > "$KEPT/refused"; echo 'error: no {test}' >&2; exit 1;;
{stops}) : > "$KEPT/began"; await refused; exit 124;;
esac"#
        )
    };
    let (first, last) = (r#""h "*vm-00*"#, r#""m "*vm-07*"#);
    assert_eq!(
        asked(&both(last, "vm-07", first), 4).0,
        Err(refused("m", "vm-07")),
        "a part that was stopped was told in place of one nix refused after it, which \
         asking again doesn't mend"
    );
    assert_eq!(
        asked(&both(first, "vm-00", last), 4).0,
        Err(refused("h", "vm-00")),
        "a part stopped after one nix refused was told in its place"
    );
    // Asked one at a time, nothing is asked once a part has failed.
    let ends = r#"echo "$commit" >> "$KEPT/asked"
case "$*" in *vm-00*) echo 'error: no vm-00' >&2; exit 1;; esac"#;
    assert_eq!(
        asked(ends, 1),
        (Err(refused("h", "vm-00")), "h\n".to_owned()),
        "the first part nix refused wasn't what was told, or nix was asked of more \
         parts after it"
    );
}
