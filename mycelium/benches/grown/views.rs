//! What a person reads of the realm, and what a cell's need is routed
//! by, asked of the node again and again while it is held: each view
//! of the command run whole as a person runs it, and each ask the
//! launcher, the map, the terminal and a routed need make of the node
//! in the daemon interface, timed to its answer.
//!
//! The programs that draw those asks are not run, only their words to
//! the node: what the node takes to answer, and how much it sends.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::bounds::{self, Measure};
use crate::home::{Home, mb, status};

/// How long passes between one round of asks and the next.
const ROUND_EVERY: Duration = Duration::from_secs(60);

/// How long one ask in the daemon interface is waited on.
const ASK_WITHIN: Duration = Duration::from_secs(120);

/// How long a view of the command waits on each read of the node's
/// answer before it gives up, in milliseconds (`src/main.rs`).
const VIEW_READS_WITHIN: f64 = 4000.0;

/// How long a view waits, and why, where nothing else is said of it.
const READS: (f64, &str) = (
    VIEW_READS_WITHIN,
    "the command gives up on a read of the node's answer after 4 s (src/main.rs); \
     a person feels the wait from about one",
);

/// How long the swarm's health may take to say, counted afresh or as
/// last kept, and why.
const COUNT: (f64, &str) = (
    2000.0,
    "a count of the swarm's health, and the node's answer with the one kept, are held \
     to 2 s (src/vita/day.rs)",
);

/// How long the first count a follower keeps is waited on before the
/// views are asked: a count afresh is given four seconds by its
/// command, and a follower that got none keeps the minute as unread.
const FIRST_COUNT_WITHIN: Duration = Duration::from_secs(30);

/// A megabyte of a million bytes in mebibytes, which the limits on a
/// line are said in.
const MIB: f64 = 1.048_576;

/// One ask in the daemon interface, and what its asker bears.
struct Ask {
    /// The part of the mycelium that makes it.
    part: &'static str,
    /// What it is.
    name: &'static str,
    /// Its words, as its asker sends them.
    words: Value,
    /// The longest its asker waits, in milliseconds, and why.
    within: Option<(f64, &'static str)>,
    /// The most its answer's one line may be, in MiB, and why.
    line: Option<(f64, &'static str)>,
}

/// What one way of asking came to over its rounds.
#[derive(Default)]
struct Rounds {
    /// How long each round took, in milliseconds.
    each: Vec<f64>,
    /// The most bytes any round was answered with.
    bytes: u64,
    /// The most memory the command held, where it is one.
    peak: u64,
    /// Why it failed, the last time it did.
    failed: Option<String>,
}

/// `mycelium vita --follow` running against a home's node, as the
/// service of every machine in a realm does: a count each minute,
/// kept for the node to serve. Ended as this drops.
struct Follower(Child);

impl Follower {
    /// Starts one in `home` and waits for the first count it keeps,
    /// no longer than a count afresh may take or until `done`.
    fn started(home: &Home, mycelium: &Path, done: &AtomicBool) -> io::Result<Self> {
        let child = home
            .command(mycelium, &["vita", "--follow", "-o", "json"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let begun = Instant::now();
        let kept = home.count_kept();
        while !kept.exists()
            && begun.elapsed() < FIRST_COUNT_WITHIN
            && !done.load(Ordering::Relaxed)
        {
            thread::sleep(Duration::from_millis(100));
        }
        Ok(Self(child))
    }
}

impl Drop for Follower {
    fn drop(&mut self) {
        // A follower that has ended already can't be killed, and one
        // that can't be waited on is the system's to reap: either way
        // nothing more is measured of it.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Asks every view and every ask of the node in `home`, a round each
/// minute, until `done`, and says what each came to. The swarm's
/// health is followed meanwhile, so the node has a count kept to say.
pub fn asked_until(
    home: &Home,
    mycelium: &Path,
    network: &str,
    cell: &str,
    done: &AtomicBool,
) -> Vec<Measure> {
    let views: [(&str, Vec<&str>, (f64, &str)); 14] = [
        ("networks", vec!["networks"], READS),
        ("networks NAME", vec!["networks", network], READS),
        ("networks --cells", vec!["networks", "--cells"], READS),
        ("cells", vec!["cells"], READS),
        ("cells NAME", vec!["cells", cell], READS),
        ("swarm", vec!["swarm"], READS),
        ("sessions", vec!["sessions"], READS),
        ("health", vec!["health"], READS),
        ("balance", vec!["balance"], READS),
        ("forage", vec!["forage"], READS),
        ("unanswered", vec!["unanswered"], READS),
        ("hyphae list", vec!["hyphae", "list"], READS),
        ("vita -o json", vec!["vita", "-o", "json"], COUNT),
        (
            "vita --kept -o json",
            vec!["vita", "--kept", "-o", "json"],
            COUNT,
        ),
    ];
    // A follower that can't be started leaves the node no count to
    // say, which the view of the count kept then says in its words.
    let _follower = Follower::started(home, mycelium, done).ok();
    let asks = asks();
    let mut viewed: Vec<Rounds> = views.iter().map(|_| Rounds::default()).collect();
    let mut asked: Vec<Rounds> = asks.iter().map(|_| Rounds::default()).collect();
    let socket = home.socket();
    loop {
        let round = Instant::now();
        for ((_, words, _), rounds) in views.iter().zip(&mut viewed) {
            match viewed_once(home, mycelium, words) {
                Ok((ms, printed, peak)) => {
                    rounds.each.push(ms);
                    rounds.bytes = rounds.bytes.max(printed);
                    rounds.peak = rounds.peak.max(peak);
                }
                Err(why) => rounds.failed = Some(why.to_string()),
            }
        }
        for (ask, rounds) in asks.iter().zip(&mut asked) {
            match answered(&socket, &ask.words) {
                Ok((ms, bytes)) => {
                    rounds.each.push(ms);
                    rounds.bytes = rounds.bytes.max(bytes);
                }
                Err(why) => rounds.failed = Some(why.to_string()),
            }
        }
        while round.elapsed() < ROUND_EVERY && !done.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(100));
        }
        if done.load(Ordering::Relaxed) {
            break;
        }
    }
    let mut measures = Vec::new();
    for ((name, _, within), rounds) in views.iter().zip(&mut viewed) {
        measures.extend(view_measures(name, *within, rounds));
    }
    for (ask, rounds) in asks.iter().zip(&mut asked) {
        measures.extend(ask_measures(ask, rounds));
    }
    measures.push(count_kept(home));
    measures
}

/// Whether the count the follower last kept in `home` holds numbers:
/// a minute the node gave it no count is kept as one with none
/// (`src/vita/followed.rs`), which the node then serves as fast as any
/// and which says nothing of the swarm.
fn count_kept(home: &Home) -> Measure {
    let kept = std::fs::read(home.count_kept())
        .map_err(|error| format!("no count was kept ({error})"))
        .and_then(|said| {
            serde_json::from_slice::<Value>(&said)
                .map_err(|error| format!("the count kept is no JSON ({error})"))
        });
    let unread = match &kept {
        Ok(count) => count["unread"].as_str().map(str::to_owned),
        Err(why) => Some(why.clone()),
    };
    let none = f64::from(u8::from(unread.is_some()));
    Measure::said("views", "the count last kept, with no numbers", none, "")
        .within(
            0.0,
            "a count kept with no numbers says nothing of the swarm, however fast it is said",
        )
        .noted(first_line(&unread.unwrap_or_default()))
}

/// The asks made of the node in the daemon interface, each as its
/// asker makes it.
fn asks() -> Vec<Ask> {
    const NEED: (f64, &str) = (
        2000.0,
        "a need's sender waits 2 s on each list it is routed by, and past that is told \
         no node answered (harness/lib/mesh/need-route.ts)",
    );
    const LINE: (f64, &str) = (
        16.0,
        "a harness reads 16 MiB of a line at the most (harness/lib/mesh/node-watch.ts)",
    );
    vec![
        Ask {
            part: "needs",
            name: "list cell, as a need is routed",
            words: json!({"ask": "list", "kind": "cell", "fields": ["title", "repo", "subjects"]}),
            within: Some(NEED),
            line: None,
        },
        Ask {
            part: "needs",
            name: "list tie, as a need is routed",
            words: json!({"ask": "list", "kind": "tie", "fields": ["strength", "heard", "today"]}),
            within: Some(NEED),
            line: None,
        },
        Ask {
            part: "needs",
            name: "list hub, as a need is routed",
            words: json!({"ask": "list", "kind": "hub", "fields": ["hub", "fits", "hubs"]}),
            within: Some(NEED),
            line: None,
        },
        Ask {
            part: "launcher",
            name: "watch session whole, first answer",
            words: json!({"ask": "watch", "kind": "session"}),
            within: None,
            line: None,
        },
        Ask {
            part: "shell",
            name: "watch session when told, first answer",
            words: json!({
                "ask": "watch", "kind": "session", "when": ["told"], "deep": ["presence"],
            }),
            within: None,
            line: None,
        },
        Ask {
            part: "terminal",
            name: "watch cell, first answer",
            words: json!({"ask": "watch", "kind": "cell"}),
            within: Some((
                5000.0,
                "the terminal gives up on the cells' first answer after 5 s and exits \
                 (modules/portal/src/node.rs)",
            )),
            line: Some((
                61.0,
                "the terminal reads 64 MB of a line at the most (modules/portal/src/node.rs)",
            )),
        },
        Ask {
            part: "harness",
            name: "list session, as a hosted feed",
            words: json!({"ask": "list", "kind": "session"}),
            within: None,
            line: Some(LINE),
        },
        Ask {
            part: "quests",
            name: "list hypha",
            words: json!({"ask": "list", "kind": "hypha"}),
            within: None,
            line: None,
        },
    ]
}

/// One view's rounds as measures, its slowest held to `within`.
fn view_measures(name: &str, within: (f64, &'static str), rounds: &mut Rounds) -> Vec<Measure> {
    rounds.each.sort_by(f64::total_cmp);
    let slowest = match &rounds.failed {
        Some(why) => Measure::said("views", format!("mycelium {name}, failed"), 1.0, "")
            .within(
                0.0,
                "a view a person asks for that fails shows them nothing",
            )
            .noted(first_line(why)),
        None => Measure::said(
            "views",
            format!("mycelium {name}, slowest"),
            bounds::at(&rounds.each, 1000),
            "ms",
        )
        .within(within.0, within.1),
    };
    vec![
        Measure::said(
            "views",
            format!("mycelium {name}, median"),
            bounds::at(&rounds.each, 500),
            "ms",
        )
        .noted(format!(
            "{} rounds, {:.1} MB held, {} bytes printed",
            rounds.each.len(),
            mb(rounds.peak),
            rounds.bytes
        )),
        slowest,
    ]
}

/// One ask's rounds as measures.
fn ask_measures(ask: &Ask, rounds: &mut Rounds) -> Vec<Measure> {
    rounds.each.sort_by(f64::total_cmp);
    if let Some(why) = &rounds.failed {
        return vec![
            Measure::said(ask.part, format!("{}, failed", ask.name), 1.0, "")
                .within(
                    0.0,
                    "an ask the node doesn't answer leaves its asker with nothing",
                )
                .noted(first_line(why)),
        ];
    }
    let mut slowest = Measure::said(
        ask.part,
        format!("{}, slowest", ask.name),
        bounds::at(&rounds.each, 1000),
        "ms",
    );
    if let Some((most, why)) = ask.within {
        slowest = slowest.within(most, why);
    }
    let mut line = Measure::said(
        ask.part,
        format!("{}, its line", ask.name),
        mb(rounds.bytes) / MIB,
        "MiB",
    );
    if let Some((most, why)) = ask.line {
        line = line.within(most, why);
    }
    vec![
        Measure::said(
            ask.part,
            format!("{}, median", ask.name),
            bounds::at(&rounds.each, 500),
            "ms",
        )
        .noted(format!("{} rounds", rounds.each.len())),
        slowest,
        line,
    ]
}

/// The first line of `words`, as far as a table's note is long.
fn first_line(words: &str) -> String {
    words
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(160)
        .collect()
}

/// Runs `mycelium` with `words` in `home` once, as a person does, its
/// output into a pipe this drains: how long it took in milliseconds,
/// how much it printed and the most memory it held.
fn viewed_once(home: &Home, mycelium: &Path, words: &[&str]) -> io::Result<(f64, u64, u64)> {
    let begun = Instant::now();
    let mut child = home
        .command(mycelium, words)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdout = child.stdout.take().expect("its output is piped");
    let drained = thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout.read_to_end(&mut bytes).map(|_| bytes.len())
    });
    let mut stderr = child.stderr.take().expect("its errors are piped");
    let said = thread::spawn(move || {
        let mut why = String::new();
        stderr.read_to_string(&mut why).map(|_| why)
    });
    let pid = child.id();
    let mut peak = 0;
    let ended = loop {
        if let Some(ended) = child.try_wait()? {
            break ended;
        }
        peak = peak.max(status(pid, "VmHWM:").unwrap_or(0));
        thread::sleep(Duration::from_millis(1));
    };
    let took = begun.elapsed().as_secs_f64() * 1000.0;
    let printed = drained.join().expect("the drain doesn't panic")?;
    let why = said.join().expect("the read doesn't panic")?;
    if !ended.success() {
        return Err(io::Error::other(format!(
            "mycelium {} failed: {why}",
            words.join(" ")
        )));
    }
    Ok((took, u64::try_from(printed).unwrap_or(u64::MAX), peak))
}

/// What the daemon interface answers an ask with, read no further than
/// whose it is and whether it is a refusal.
#[derive(Deserialize)]
struct Answer {
    /// The ask it answers.
    id: u64,
    /// Why it was refused, where it was.
    #[serde(default)]
    error: Option<Value>,
}

/// Asks the node at `socket` one ask in the daemon interface, after
/// its hello: how long its answer's first line took, in milliseconds,
/// and how many bytes that line is.
fn answered(socket: &Path, words: &Value) -> io::Result<(f64, u64)> {
    let begun = Instant::now();
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(ASK_WITHIN))?;
    let mut asked = words.clone();
    asked["id"] = json!(1);
    stream.write_all(format!("{}\n{asked}\n", json!({"id": 0, "ask": "hello"})).as_bytes())?;
    let mut reading = BufReader::new(stream);
    let mut line = String::new();
    loop {
        line.clear();
        if reading.read_line(&mut line)? == 0 {
            return Err(io::Error::other("the node hung up before it answered"));
        }
        let answer: Answer = serde_json::from_str(&line).map_err(io::Error::other)?;
        if let Some(why) = answer.error {
            return Err(io::Error::other(format!("the node refuses: {why}")));
        }
        if answer.id == 1 {
            let took = begun.elapsed().as_secs_f64() * 1000.0;
            return Ok((took, u64::try_from(line.len()).unwrap_or(u64::MAX)));
        }
    }
}
