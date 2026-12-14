//! What a network is called: an orchestration's by its team, a
//! project's by its quest, a repository's by its own name, and a
//! network of ties' by what most of its cells share.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::{Value, json};

use super::slug;
use crate::networks::{Cell, Is, Network, Shape};
use crate::swarm;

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
    let said = |network: &Network| {
        network
            .title
            .clone()
            .unwrap_or_else(|| network.short.clone())
    };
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
        each.title = Some(swarm::title(team).to_owned());
        each.glyph = team["glyph"].as_str().map(str::to_owned);
        if let Some(short) = shorts.get(swarm::address(team)) {
            each.short.clone_from(short);
        }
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
        each.title = quests.get(&each.short).cloned();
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
        each.title = each
            .cells
            .iter()
            .filter_map(|name| repos.get(name.as_str()).copied())
            .find(|repo| *repo != each.short && slug(repo) == each.short)
            .map(str::to_owned);
    }
}
