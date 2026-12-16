//! What `mycelium balance` takes and prints: the realm's balance now,
//! each minute or over the hours kept, and, asked of its providers'
//! programs, what they rent against what the node's book names.

use std::collections::BTreeSet;
use std::io::{self, Write as _};
use std::path::Path;

use mycelium::balance::Reading;
use mycelium::lines::tell;
use mycelium::place;
use mycelium::unlisted::{self, Linked, Names, Shown, With};

use super::{
    Client, HEALTH_WITHIN, Here, Output, Request, Response, kept_lines, look, print_line,
    read_reply, runtime,
};

/// What is asked of the realm's balance.
#[derive(clap::Args)]
pub(super) struct BalanceAsked {
    /// Reads each minute until stopped, keeping each line.
    #[arg(long, conflicts_with = "hours")]
    follow: bool,
    /// Says what the machines that cost money carried over this many
    /// hours, from the lines kept, rather than reading now.
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..))]
    hours: Option<u16>,
    /// Asks this provider's program which machines it rents, rather
    /// than reading the balance, and says each that runs on no list
    /// of the node's and each the node holds as running that doesn't;
    /// what it finds is kept, and said by each read after. Its
    /// hourly unit asks it, of every program the node is given.
    #[arg(long = "provider", value_name = "PROGRAM", conflicts_with_all = ["follow", "hours"])]
    providers: Vec<String>,
    #[command(flatten)]
    output: Output,
    #[command(flatten)]
    here: Here,
}

/// How often `balance --follow` reads the realm: as often as a link says
/// another machine's facts.
const BALANCE_EVERY: std::time::Duration = std::time::Duration::from_secs(60);

/// Prints how evenly the realm's machines carry its work, as
/// [`mycelium::balance`] reads it, for a person or as a JSON line, once
/// or, following, each minute; or, asked of its providers, what they
/// rent against the node's book ([`against_the_book`]). Each read says
/// last what was last found so, where anything was.
pub(super) fn balance(socket: &Path, realm: &str, asked: BalanceAsked) -> io::Result<()> {
    let BalanceAsked {
        follow,
        hours,
        providers,
        output,
        here,
    } = asked;
    let state = here.state.unwrap_or_else(place::state);
    let kept = state.join("balance");
    if !providers.is_empty() {
        return against_the_book(socket, realm, &providers, &state, output.json());
    }
    if let Some(hours) = hours {
        return balance_over(realm, hours, &kept, output.json());
    }
    let print = |reading: &Reading| {
        let found = last_found(&kept, realm);
        if output.json() {
            return print_line(&With {
                read: reading,
                unlisted: found.as_ref(),
            });
        }
        let look = look();
        let mut shown = mycelium::balance::said(reading, realm, look.width, look.colour);
        if let Some(found) = found {
            shown = format!("{}\n{}", shown.trim_end(), found.said);
        }
        writeln!(io::stdout().lock(), "{shown}")
    };
    if !follow {
        return print(&balance_read(socket)?);
    }
    std::fs::create_dir_all(&kept)?;
    let mut watch = mycelium::balance::Watch::default();
    loop {
        let began = std::time::Instant::now();
        // A node restarting or slow to answer misses a minute, not the
        // watch, so say why and read again at the next.
        match balance_read(socket) {
            Ok(mut reading) => {
                let day = jiff::Zoned::now().date();
                // The latest whole is for a node to serve; missing it a
                // minute loses nothing the day's line doesn't keep.
                let unkept = mycelium::balance::follow(&mut watch, &kept, &mut reading, day)?;
                if let Some(error) = unkept {
                    tell(&format!(
                        "mycelium balance: couldn't keep the latest reading: {error}"
                    ));
                }
                print(&reading)?;
            }
            Err(error) => tell(&format!(
                "mycelium balance: couldn't read the node: {error}"
            )),
        }
        // A minute after this reading began, however long it took, so
        // ten of them fit in the ten minutes a verdict is held over.
        std::thread::sleep(mycelium::balance::rest(BALANCE_EVERY, began.elapsed()));
    }
}

/// What was last found of the providers against the book, as the
/// folder `kept` holds it, said for `realm` as of now: none where no
/// read of a provider was ever kept there.
fn last_found(kept: &Path, realm: &str) -> Option<Shown> {
    Some(Shown::of(
        unlisted::kept(kept)?,
        realm,
        jiff::Timestamp::now(),
    ))
}

/// Asks each of `providers` which machines it rents, once, lays them
/// against what the node at `socket` lists and the book in `state`
/// names, keeps what that finds in `state`'s `balance` and prints it,
/// as a JSON line or, for a person, a line for `realm`. It changes no
/// machine. A program that fails, or a node that doesn't answer, ends
/// it with nothing kept, so what was kept before grows old and is said
/// as old, never written over by a list cut short.
fn against_the_book(
    socket: &Path,
    realm: &str,
    providers: &[String],
    state: &Path,
    json: bool,
) -> io::Result<()> {
    let mut rented = Vec::new();
    for program in providers {
        rented.extend(
            runtime()?
                .block_on(unlisted::asked(program))
                .map_err(io::Error::other)?,
        );
    }
    let mut client = Client::connect_within(socket, HEALTH_WITHIN)?;
    let machines = read_reply(client.ask(&Request::Machines)?)?;
    let Response::Machines(machines) = machines.map_err(io::Error::other)? else {
        return Err(io::Error::other(
            "the node answered machines with something else",
        ));
    };
    let book = state.join("made.jsonl");
    let made = match std::fs::read(&book) {
        Ok(bytes) => unlisted::standing(&String::from_utf8_lossy(&bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => BTreeSet::default(),
        Err(error) => return Err(error),
    };
    let names = Names {
        made,
        declared: mycelium::made::Book::at(book).agent_machines(),
        listed: machines
            .iter()
            .map(|one| {
                let held = Linked::of(one.state, one.stopped.as_ref());
                (one.name.clone(), held)
            })
            .collect(),
    };
    let kept = state.join("balance");
    std::fs::create_dir_all(&kept)?;
    let now = jiff::Timestamp::now();
    let found = unlisted::compare(&rented, &names, unlisted::kept(&kept).as_ref(), now);
    unlisted::keep(&kept, &found)?;
    let shown = Shown::of(found, realm, now);
    if json {
        return print_line(&shown);
    }
    writeln!(io::stdout().lock(), "{realm} · {}", shown.said)
}

/// Prints what the machines that cost money carried over the last
/// `hours`, by the readings kept in the folder `kept`, as a JSON line
/// or, for a person, a line for `realm`, each ending with what was
/// last found of the providers against the book, where anything was.
/// Where no reading of those hours says what they carried, what was
/// found is printed alone if it is new and names a machine that runs
/// where the book doesn't say so, or the other way: an hour with no
/// machine linked is the hour a machine on no list stands alone in.
fn balance_over(realm: &str, hours: u16, kept: &Path, json: bool) -> io::Result<()> {
    let now = jiff::Zoned::now();
    let since = now
        .timestamp()
        .checked_sub(jiff::SignedDuration::from_hours(i64::from(hours)))
        .map_err(io::Error::other)?;
    // A follower names a day's file by its own calendar, which may be a
    // day behind this asker's: the file of the day before is read too,
    // and each line's own time says whether it is of the stretch.
    let since_day = since.to_zoned(now.time_zone().clone()).date();
    let since_day = since_day.yesterday().unwrap_or(since_day);
    let readings: Vec<Reading> = kept_lines(kept, since_day)?;
    let found = last_found(kept, realm);
    let Some(stretch) = mycelium::balance::over(&readings, since, hours) else {
        if let Some(found) = found.as_ref().filter(|found| found.differs && !found.old) {
            if json {
                return print_line(&serde_json::json!({ "hours": hours, "unlisted": found }));
            }
            return writeln!(io::stdout().lock(), "{realm} · {}", found.said);
        }
        let last = if hours == 1 {
            "hour".to_owned()
        } else {
            format!("{hours} hours")
        };
        // A machine that keeps no line is sent to where one is kept; one
        // that keeps them is told what they don't say, not to start what
        // already runs.
        let silent = mycelium::balance::within(&readings, since, hours).len();
        let why = match silent {
            0 => format!(
                "no reading was kept in the last {last}; \
                 `mycelium balance --follow` keeps one each minute, in {}, \
                 on the machine that runs it, and no other keeps any",
                kept.display()
            ),
            _ => format!(
                "none of the {silent} {} kept in the last {last} says what the machines that \
                 cost money carry: none cost money then, or an older \
                 `mycelium balance --follow` kept {}, in {}",
                if silent == 1 { "reading" } else { "readings" },
                if silent == 1 { "it" } else { "them" },
                kept.display()
            ),
        };
        return Err(io::Error::other(why));
    };
    if json {
        return print_line(&With {
            read: &stretch,
            unlisted: found.as_ref(),
        });
    }
    let mut shown = mycelium::balance::stretch_said(&stretch, realm);
    if let Some(found) = found {
        shown = format!("{shown} · {}", found.said);
    }
    writeln!(io::stdout().lock(), "{shown}")
}

/// Reads the realm's balance from the node's machines and sessions.
fn balance_read(socket: &Path) -> io::Result<Reading> {
    let mut client = Client::connect_within(socket, HEALTH_WITHIN)?;
    let machines = read_reply(client.ask(&Request::Machines)?)?;
    let Response::Machines(machines) = machines.map_err(io::Error::other)? else {
        return Err(io::Error::other(
            "the node answered machines with something else",
        ));
    };
    let Response::Sessions(sessions) = client.ask(&Request::Sessions)?.map_err(io::Error::other)?
    else {
        return Err(io::Error::other(
            "the node answered sessions with something else",
        ));
    };
    Ok(mycelium::balance::read(
        &machines,
        &sessions,
        jiff::Timestamp::now(),
    ))
}
