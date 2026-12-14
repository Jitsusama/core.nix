//! A start asked beside one that waits for a machine to be fed. What
//! is here is read by these cases alone, and the cases lie beside,
//! by what each is of.

use super::*;

mod asked;
mod ends;
mod weighed;

/// What the log is told as a start begins to wait beside the
/// start a machine linked for, and as it goes on with that
/// machine stopped.
const WAITS_BESIDE: &str = "so it waits beside the start that machine linked for";
const BESIDE_PLACED_AS_IT_STANDS: &str =
    "waited beside the one it linked for is placed as it stands";

/// Runs `placed`, a start, until the log is told it waits beside
/// the start a machine linked for: no clock says a start waits, so
/// one that answers first fails here, and a stall fails nothing.
async fn until_beside<F>(placed: &mut std::pin::Pin<&mut F>)
where
    F: Future,
    F::Output: std::fmt::Debug,
{
    let waits = async {
        while !told(WAITS_BESIDE) {
            let answered = turn(placed).await;
            assert!(
                answered.is_none(),
                "it waits beside the start osprey linked for: {answered:?}"
            );
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(PATIENCE, waits)
        .await
        .expect("the log is told it waits beside the start osprey linked for");
}

/// A stand-in for skiff's provider that writes each thing it is
/// asked, a line, to the file answered, starts what it is asked
/// to and offers nothing.
fn provider_saying_what_it_is_asked(dir: &Path) -> PathBuf {
    let said = dir.join("said");
    crate::stand_in::program(
        &dir.join("provider"),
        &format!(
            "#!/bin/sh\necho \"$1\" >> '{said}'\n[ \"$1\" = start ] || exit 1\nexit 0\n",
            said = said.display()
        ),
    );
    said
}

/// How often the provider that writes to `said` was asked what it
/// offers, which is how a make begins.
fn asked_for_offers(said: &Path) -> usize {
    let said = fs::read_to_string(said).unwrap_or_default();
    said.lines().filter(|&asked| asked == "offers").count()
}

/// Whether `refused` ends by saying its start waited beside the
/// start osprey linked for until `ended`, and how many seconds
/// that was in all, whatever the count.
fn waited_beside_until(refused: &str, ended: &str) -> bool {
    refused
        .rsplit_once("; it waited beside the start osprey linked for until ")
        .and_then(|(_, waited)| waited.strip_prefix(ended))
        .and_then(|after| after.strip_prefix(", "))
        .and_then(|after| after.strip_suffix("s in all"))
        .is_some_and(|count| !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
}

/// Heron, another machine every agent's work may go to, as it
/// links lacking nothing; kept, and the node told
/// its machines moved.
fn heron_links(skiff: &Shared<Memory>) {
    let mut heron = fenced("heron", &["remote"]);
    heron.declared = Some(crate::declared::Declared::default());
    links_lacking(&mut heron, &[]);
    skiff.store.put_machine(&heron).expect("heron is kept");
    skiff.said.machines.send_modify(|moved| *moved += 1);
}

/// How many lines holding `words` this test's log was told.
fn told_times(words: &str) -> usize {
    (crate::lines::said().iter())
        .filter(|line| line.contains(words))
        .count()
}

/// The starts the placements' log in `folder` keeps, none where it
/// has kept no day.
fn starts_kept(folder: &Path) -> Vec<placements::Record> {
    let Ok(days) = fs::read_dir(folder) else {
        return Vec::new();
    };
    days.flat_map(|day| {
        fs::read_to_string(day.expect("an entry").path())
            .expect("a day's file")
            .lines()
            .map(|line| serde_json::from_str(line).expect("a record"))
            .collect::<Vec<placements::Record>>()
    })
    .filter(|record| record.start)
    .collect()
}
