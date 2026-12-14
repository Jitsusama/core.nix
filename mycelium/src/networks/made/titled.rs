//! What a network is called, which every network says: by what gave
//! it a title before one was reckoned, an orchestration's team, a
//! project's quest, a repository's own name, what a folder is for, what
//! most of a network of ties' cells share; else as most of its cells'
//! quests are titled, else by the repository most of them work in,
//! else by its own name.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Serialize;
use serde_json::{Value, json};

use super::{led, slug};
use crate::networks::{Cell, Is, Network, SHARE_FOR_MOST, Shape};
use crate::swarm;

/// Which gave a network its title, so a place draws one something
/// said apart from one reckoned of its cells or its name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TitleBy {
    /// What says what it is about: its team, its quest, its repository's
    /// own name, what its folder is for, what a network of ties' cells
    /// share, or what it is, as the machines' and a source's are.
    #[default]
    Given,
    /// The title most of its cells' quests bear.
    Quests,
    /// The repository most of its cells work in.
    Repository,
    /// Its own name, as a person says it.
    Name,
}

impl Network {
    /// Its title where something gave it one. A terminal draws a
    /// network and a word finds one by this alone, as both did before
    /// any title was reckoned: a repository's name or a quest's title
    /// reckoned for a dozen networks would make each of them answer
    /// to it.
    pub(in crate::networks) fn given(&self) -> Option<&str> {
        let given = self.title_by == TitleBy::Given;
        self.title.as_deref().filter(|_| given)
    }

    /// This network titled by `said`, where that says anything once
    /// [`held`] to a line: else it keeps what was reckoned, named
    /// anew where that is its name, since its short name may have
    /// moved since.
    pub(super) fn give(&mut self, said: Option<&str>) {
        if let Some(title) = said.and_then(held) {
            self.title = Some(title);
            self.title_by = TitleBy::Given;
        } else if self.title_by == TitleBy::Name {
            self.title = Some(plain(self));
        }
    }
}

/// `network`, holding `cells`, with what is reckoned of them: titled
/// as most of its sessions' quests are, else by the repository most
/// of them work in, else by its own name, until something gives it a
/// title; and led by the session that has stood longest, until its
/// team names one.
pub(super) fn reckoned(mut network: Network, cells: &[&Cell]) -> Network {
    let sessions = || cells.iter().filter(|cell| cell.is == Is::Session);
    let quests = sessions()
        .filter(|cell| cell.quested)
        .filter_map(|cell| Some((cell.title.as_deref()?, *cell)));
    let repos = sessions().filter_map(|cell| Some((repo_name(cell.repo.as_deref()?), *cell)));
    let (title, by) = most(quests)
        .map(|title| (title, TitleBy::Quests))
        .or_else(|| most(repos).map(|title| (title, TitleBy::Repository)))
        .unwrap_or_else(|| (plain(&network), TitleBy::Name));
    network.title = Some(title);
    network.title_by = by;
    led::standing(&mut network, cells);
    network
}

/// What most of `said` say, each beside the cell saying it, [`held`]
/// to a line: the most common, of two as common the one whose cells
/// have stood longest, then the first by name. One holding nothing a
/// line keeps is passed over for the next.
fn most<'a>(said: impl Iterator<Item = (&'a str, &'a Cell)>) -> Option<String> {
    // How many say each, and the longest any saying it has stood.
    let mut counted: BTreeMap<&str, (usize, (bool, Option<&str>))> = BTreeMap::new();
    for (each, cell) in said {
        let stood = led::stood(cell);
        let (times, longest) = counted.entry(each).or_insert((0, stood));
        *times += 1;
        *longest = (*longest).min(stood);
    }
    let mut most: Vec<_> = counted.into_iter().collect();
    // Sorted in place from a map's order, so those alike stay by name,
    // and only the one taken is cleaned, never each cell's.
    most.sort_by_key(|(_, (times, stood))| (Reverse(*times), *stood));
    most.into_iter().find_map(|(each, _)| held(each))
}

/// A repository's plain name: the last part of what a cell says it
/// works in, with no host and no owner, such as `oars` of
/// `github:harbour/oars`.
fn repo_name(repo: &str) -> &str {
    let repo = repo.trim_end_matches(['/', ':']);
    repo.rsplit(['/', ':']).next().unwrap_or(repo)
}

/// `network`'s own name as a person says it: its short name, and a
/// network of ties', whose short name is its whole one, without the
/// `ties.` no one says. Its whole name where that holds nothing a
/// line keeps, so a network is never untitled.
fn plain(network: &Network) -> String {
    let said = match network.shape {
        Shape::Ties => network.name.strip_prefix("ties.").unwrap_or(&network.name),
        _ => network.short.as_str(),
    };
    held(said).unwrap_or_else(|| network.name.clone())
}

/// `said` as a title holds it: on one line with nothing that steers a
/// terminal or turns its text, and cut to [`SHARE_FOR_MOST`]
/// characters, the bound a folder's title is kept to, ended as a cut
/// is. None where nothing is left.
fn held(said: &str) -> Option<String> {
    let mut title = swarm::unmarked(said);
    if let Some((cut, _)) = title.char_indices().nth(SHARE_FOR_MOST) {
        title.truncate(cut);
    }
    Some(swarm::unmarked_and_ended(&title)).filter(|title| !title.is_empty())
}

/// What most of `cells` share, as the title, else the short name, of the
/// project among `networks` holding most of them, or where none holds
/// half, the repository holding most; or where neither does, the project
/// holding most of them while it holds two. None where nothing is shared.
/// `placed` says where each of `networks` is by its name, so only the
/// networks these cells name are counted, however many there are.
pub(super) fn shared_title(
    networks: &[Network],
    placed: &HashMap<&str, usize>,
    cells: &[&Cell],
) -> Option<String> {
    // How many of `cells` each network holds, by its place, in the order
    // networks are made in.
    let mut held: BTreeMap<usize, usize> = BTreeMap::new();
    for cell in cells {
        // A cell names each of its networks once, as they were made.
        for name in &cell.networks {
            if let Some(place) = placed.get(name.as_str()) {
                *held.entry(*place).or_default() += 1;
            }
        }
    }
    let holding = |shape: Shape| {
        held.iter()
            .map(|(place, held)| (*held, &networks[*place]))
            .filter(|(_, network)| network.shape == shape)
            // The first of those holding as many, so the order networks
            // are made in decides, never the order of a map.
            .fold(None, |most: Option<(usize, &Network)>, each| match most {
                Some(most) if most.0 >= each.0 => Some(most),
                _ => Some(each),
            })
    };
    // By what gave it a title, never one reckoned, so a network of ties
    // is titled as it was before any was.
    let said = |network: &Network| network.given().unwrap_or(&network.short).to_owned();
    let project = holding(Shape::Project);
    let half = |held: usize| held * 2 >= cells.len();
    if let Some((_, network)) = project.filter(|(held, _)| half(*held)) {
        return Some(said(network));
    }
    if let Some((_, network)) = holding(Shape::Repository).filter(|(held, _)| half(*held)) {
        return Some(said(network));
    }
    project
        .filter(|(held, _)| *held >= 2)
        .map(|(_, network)| said(network))
}

/// Each orchestration's network titled, short-named and nested as the
/// swarm's team of its address is. One no team leads, as when its cells
/// hear its group while none answers to it, is still a network: titled
/// as its quest is among `quests`, and short-named as a team of that
/// title would be where that takes no real team's short name. A team's
/// own short name is the swarm's, kept beside the living `sessions` as
/// its pages keep it, which a network with no leader never changes, so
/// the name typed to steer it is the one shown and reaches it.
pub(super) fn titled_by_teams(
    networks: &mut [Network],
    teams: &[Value],
    sessions: &[Cell],
    quests: &BTreeMap<String, String>,
) {
    let living = || {
        sessions
            .iter()
            .filter(|cell| matches!(cell.is, Is::Session))
            .map(|cell| (cell.name.as_str(), cell.id.as_deref()))
    };
    let leaderless: Vec<Value> = networks
        .iter()
        .filter(|each| each.shape == Shape::Orchestration)
        .filter(|each| {
            !teams
                .iter()
                .any(|team| swarm::address(team).eq_ignore_ascii_case(&each.short))
        })
        .filter_map(|each| {
            let title = quests.get(&each.short)?;
            Some(json!({
                "key": format!("team:{}", each.short.to_ascii_uppercase()),
                "title": title,
            }))
        })
        .collect();
    let mut shorts = swarm::shorts_beside(teams, living());
    let taken: BTreeSet<String> = shorts.values().cloned().collect();
    let all: Vec<Value> = teams.iter().chain(&leaderless).cloned().collect();
    let mut beside = swarm::shorts_beside(&all, living());
    for stand_in in &leaderless {
        let address = swarm::address(stand_in);
        if let Some(short) = beside
            .remove(address)
            .filter(|short| !taken.contains(short))
        {
            shorts.insert(address.to_owned(), short);
        }
    }
    let by_name: BTreeMap<String, &Value> = all
        .iter()
        .map(|team| (swarm::address(team).to_ascii_lowercase(), team))
        .collect();
    for each in networks
        .iter_mut()
        .filter(|each| each.shape == Shape::Orchestration)
    {
        let Some(team) = by_name.get(&each.short.to_ascii_lowercase()) else {
            continue;
        };
        each.glyph = team["glyph"].as_str().map(str::to_owned);
        if let Some(short) = shorts.get(swarm::address(team)) {
            each.short.clone_from(short);
        }
        each.give(Some(swarm::title(team)));
        each.within = team["within"]
            .as_str()
            .map(str::to_ascii_lowercase)
            .filter(|above| by_name.contains_key(above))
            .map(|above| format!("orchestration.{above}"));
    }
}

/// Each project's network titled as its quest is, among `quests`, and
/// nested in the nearest network of a quest it is within.
pub(super) fn titled_by_quests(networks: &mut [Network], quests: &BTreeMap<String, String>) {
    let projects: BTreeSet<String> = networks
        .iter()
        .filter(|each| each.shape == Shape::Project)
        .map(|each| each.name.clone())
        .collect();
    for each in networks
        .iter_mut()
        .filter(|each| each.shape == Shape::Project)
    {
        each.give(quests.get(&each.short).map(String::as_str));
        let mut above = each.name.as_str();
        each.within = loop {
            match above.rsplit_once('.') {
                Some((up, _)) if projects.contains(up) => break Some(up.to_owned()),
                Some((up, _)) => above = up,
                None => break None,
            }
        };
    }
}

/// Each repository's network titled by the repository's own name, as its
/// cells say it, where that name is the one its group was made from:
/// `core.nix` for `repo.core-nix`. A name that reads as its short one
/// does, `skiff` for `repo.skiff`, would only say it twice, so titles
/// nothing.
///
/// A network's cells are in the order of `sessions`, so the first of them
/// naming it is the first session that does; each is looked up by name
/// rather than every session searched for each network, which at
/// thousands of cells took most of a second.
pub(super) fn titled_by_repos(networks: &mut [Network], sessions: &[Cell]) {
    let mut repos: HashMap<&str, &str> = HashMap::new();
    for cell in sessions {
        if let Some(repo) = cell.repo.as_deref() {
            repos.entry(cell.name.as_str()).or_insert(repo);
        }
    }
    for each in networks
        .iter_mut()
        .filter(|each| each.shape == Shape::Repository)
    {
        let own = each
            .cells
            .iter()
            .filter_map(|name| repos.get(name.as_str()).copied())
            .find(|repo| *repo != each.short && slug(repo) == each.short);
        each.give(own);
    }
}
