//! What changed-checks keeps of an evaluated base on a lent builder, and
//! how a run asks for it there, reads it and copies it to the other, so
//! a base one builder evaluated is never evaluated again on its twin. A
//! record is copied only whole: a copy cut short fails every run based on
//! its commit.

/// What a lent builder is asked to learn whether its changed-checks keeps
/// `base`'s checks for `system` evaluated, ending 0 when it does: the file
/// changed-checks writes, by rename once whole, under XDG's cache folder.
/// None for a base or system the shell could read as more than a word.
pub fn keeps_base(base: &str, system: &str) -> Option<String> {
    let plain =
        |word: &str, allowed: fn(char) -> bool| !word.is_empty() && word.chars().all(allowed);
    let named = plain(base, |c| c.is_ascii_hexdigit())
        && plain(system, |c| {
            c.is_ascii_alphanumeric() || c == '_' || c == '-'
        });
    named.then(|| {
        let cache = "${XDG_CACHE_HOME:-$HOME/.cache}";
        format!("test -e \"{cache}/changed-checks/{base}-{system}.json\"")
    })
}

/// [`keeps_base`], or the file changed-checks keeps `base`'s `tree` in
/// (its `by_tree.rs`), since a commit holding a tree a run evaluated
/// evaluates nothing there. The train lands each candidate as another
/// commit holding the candidate's tree, which becomes the next candidate's
/// base; asked by commit alone, no builder kept it. On 30 November the
/// train's run on 8af98d90c5e7, landed holding the tree of a candidate a
/// lent builder had just evaluated, went to a VM builder and spent 369 s
/// of its 2772 evaluating that base again. A tree that isn't one hex word is left out.
pub fn keeps_base_or_tree(base: &str, tree: Option<&str>, system: &str) -> Option<String> {
    let by_commit = keeps_base(base, system)?;
    let tree = tree.filter(|tree| !tree.is_empty() && tree.chars().all(|c| c.is_ascii_hexdigit()));
    Some(match tree {
        Some(tree) => {
            let cache = "${XDG_CACHE_HOME:-$HOME/.cache}";
            format!("{by_commit} || test -e \"{cache}/changed-checks/trees/{tree}-{system}.json\"")
        }
        None => by_commit,
    })
}

/// What the lent builder that ran a run is asked to print the checks it
/// keeps evaluated at `base` for `system` by, for the other to take in as
/// [`taking_kept`] says. keep-main keeps each head
/// on one builder, and a run's evaluated base stays on the builder that
/// ran it, so from 11:00 to 15:00 on 12 November 78 runs evaluated a base
/// of only 46: 32 were the other builder evaluating, at about 280 s each,
/// what one had kept. Kept derivations name the same paths on either. The
/// file is put in place whole by rename, and it's taken in the same way,
/// under a name of the writer's own so it never meets changed-checks'
/// writing or another gate's copy of the same base, removed when it
/// fails, and left alone where one is kept. `record` is one of
/// [`KEPT_AS`]. None for a base or system the shell
/// could read as more than a word, or a record changed-checks keeps none
/// of.
pub fn reading_kept(base: &str, system: &str, record: &str) -> Option<String> {
    let kept = kept_record(base, system, record)?;
    // A builder often keeps no record of a base, as when tracing failed,
    // and the copy is then simply not made: cat's complaint said nothing.
    Some(format!("cat \"{kept}\" 2>/dev/null"))
}

/// What the other lent builder is asked to take `bytes` of a base's kept
/// `record` in by, from its standard input, as [`reading_kept`] says. Only
/// all of them are taken, on disk before the copy takes the name: on 29
/// November a builder kept a base's checks cut short at 98,304 bytes,
/// and every run based on that commit failed at once, so the train
/// blamed its riders. A copy that took in anything at all was kept, so a
/// link that dropped partway kept what had come by then. None as
/// [`reading_kept`] gives none.
pub fn taking_kept(base: &str, system: &str, record: &str, bytes: usize) -> Option<String> {
    taking_through(base, system, record, bytes, "cat")
}

/// [`taking_kept`], of a record gzip packed on its way: its `bytes` are
/// the record's own, counted once gzip has unpacked it, so one cut short
/// on the way is refused as one sent plain is. JSON packs to about a
/// tenth, and on 4 December the keeper's copies of each head of main,
/// about 4 MB a builder, were the sweeps up the home line a relay saw.
pub fn taking_kept_packed(base: &str, system: &str, record: &str, bytes: usize) -> Option<String> {
    taking_through(base, system, record, bytes, "gzip -dc")
}

/// What a lent builder is asked to learn whether it holds `base`'s kept
/// `record` already, ending 0 when it does, so a copy it would only
/// refuse is never sent up to it: a keep sent again after one builder
/// failed to take it sent every other builder the record anew. An empty
/// file holds nothing, so it's asked with `test -s`, and the take's own
/// `test -e` keeps what it finds. None as [`reading_kept`] gives none.
pub fn holding_kept(base: &str, system: &str, record: &str) -> Option<String> {
    let kept = kept_record(base, system, record)?;
    Some(format!("test -s \"{kept}\""))
}

/// `record` packed by gzip, for [`taking_kept_packed`] to unpack, or none
/// where gzip couldn't be run here or failed. The pack names no file or
/// time, so a record packs the same on every run.
pub fn packed(record: &[u8]) -> Option<Vec<u8>> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut gzip = Command::new("gzip")
        .args(["-c", "-n"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut input = gzip.stdin.take()?;
    // Written beside the read, since a record is larger than a pipe holds
    // and gzip writes its pack while still reading.
    let written = std::thread::scope(|scope| {
        let writing = scope.spawn(move || input.write_all(record));
        let output = gzip.wait_with_output();
        (writing.join(), output)
    });
    match written {
        (Ok(Ok(())), Ok(output)) if output.status.success() && !output.stdout.is_empty() => {
            Some(output.stdout)
        }
        _ => None,
    }
}

/// [`taking_kept`], reading its standard input through `reader`.
fn taking_through(
    base: &str,
    system: &str,
    record: &str,
    bytes: usize,
    reader: &str,
) -> Option<String> {
    let kept = kept_record(base, system, record)?;
    let folder = "${XDG_CACHE_HOME:-$HOME/.cache}/changed-checks";
    Some(format!(
        "test -e \"{kept}\" || {{ mkdir -p \"{folder}\" && \
         t=\"{kept}.copying.$$\" && {{ {reader} > \"$t\" && \
         test \"$(wc -c < \"$t\")\" -eq {bytes} && sync \"$t\" && \
         mv \"$t\" \"{kept}\" || {{ rm -f \"$t\"; false; }}; }}; }}"
    ))
}

/// Whether `kept`, a record read from a lent builder, is whole: every
/// record changed-checks keeps is one JSON value, and one cut short
/// anywhere isn't.
pub fn whole_json(kept: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(kept).is_ok()
}

/// Where a lent builder's changed-checks keeps `base`'s `record` for
/// `system`, as its shell reads it, or none for a base or system the
/// shell could read as more than a word, or a record changed-checks keeps
/// none of.
fn kept_record(base: &str, system: &str, record: &str) -> Option<String> {
    keeps_base(base, system)?;
    KEPT_AS.contains(&record).then(|| {
        format!("${{XDG_CACHE_HOME:-$HOME/.cache}}/changed-checks/{base}-{system}.{record}")
    })
}

/// What changed-checks keeps of an evaluated base, each file named after
/// it and its system: the checks' derivations, then what its VM tests
/// read, which a gate uses only beside the derivations, then what each
/// other check read alone, by which a gate evaluates only the checks its
/// change reaches. The rest are no use without the derivations, so none
/// is copied when they aren't kept; otherwise each is copied where kept.
/// Keeps now trace each VM test alone and seldom keep the joint trace, and
/// on 14 November stopping at the first one missing left each builder
/// without the other's alone records.
pub const KEPT_AS: [&str; 3] = ["json", "reads.json", "alone.reads.json"];
