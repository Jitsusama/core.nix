//! The quests the node's cells work on, as the finder lists them: a
//! quest is a row where a cell says it works on it. Each is read from
//! the `quest` a session's cell says, so the portal asks the node for
//! nothing more than the cells it already watches.

use std::collections::HashMap;

use crate::cells::{Cell, Standing};

/// A quest a cell works on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quest {
    /// Its id, as its cells' sessions say it.
    pub id: String,
    /// What it's called: the name most of its cells go by.
    pub name: String,
    /// Its cells, in the order the finder lists cells in, so the first
    /// is the one that stands worst.
    pub cells: Vec<Cell>,
}

impl Quest {
    /// How it stands: as the worst of its cells does.
    pub fn worst(&self) -> Standing {
        let first = self.cells.first();
        first.map_or(Standing::Unsaid, |cell| cell.standing)
    }
}

/// The name most of `cells` go by, and of two gone by alike the first
/// by its letters, so a quest keeps its name as its cells take turns.
fn called(cells: &[Cell]) -> String {
    let mut times: HashMap<&str, usize> = HashMap::new();
    for cell in cells {
        *times.entry(&cell.name).or_default() += 1;
    }
    let most = times
        .into_iter()
        .max_by(|(one, held), (other, had)| held.cmp(had).then_with(|| other.cmp(one)));
    most.map(|(name, _)| name.to_owned()).unwrap_or_default()
}

/// The quests `cells` work on. The cells come in the order the finder
/// lists them, and each quest stands where the first of its cells
/// does, so the quests are in the order of their worst cells. A cell
/// that says no quest is in none.
pub fn among(cells: &[Cell]) -> Vec<Quest> {
    let mut quests: Vec<Quest> = Vec::new();
    for cell in cells.iter().filter(|cell| !cell.quest.is_empty()) {
        if let Some(quest) = quests.iter_mut().find(|quest| quest.id == cell.quest) {
            quest.cells.push(cell.clone());
        } else {
            quests.push(Quest {
                id: cell.quest.clone(),
                name: String::new(),
                cells: vec![cell.clone()],
            });
        }
    }
    for quest in &mut quests {
        quest.name = called(&quest.cells);
    }
    quests
}

/// Whether a quest answers what's typed: its name or its id holds
/// every word of it, whatever the case.
pub fn answers(quest: &Quest, typed: &str) -> bool {
    let said = format!("{} {}", quest.name, quest.id).to_lowercase();
    let mut words = typed.split_whitespace();
    words.all(|word| said.contains(&word.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn working(address: &str, name: &str, standing: Standing, quest: &str) -> Cell {
        Cell {
            address: address.to_owned(),
            name: name.to_owned(),
            session: format!("id-{address}"),
            standing,
            quest: quest.to_owned(),
        }
    }

    #[test]
    fn a_quest_is_a_row_where_a_cell_works_on_it_in_the_order_of_its_worst_cell() {
        let cells = [
            working("MIRROR", "The Mirror Builds", Standing::NeedsYou, "QEST-B"),
            working("GATE01", "Gate on a Room", Standing::Stuck, "QEST-A"),
            working("LONE01", "A Cell of No Quest", Standing::Stuck, ""),
            working("GATE02", "Gate on a Room", Standing::Moving, "QEST-A"),
            working("MIRR02", "The Mirror Builds", Standing::Quiet, "QEST-B"),
        ];
        let quests = among(&cells);
        let said = |quest: &Quest| {
            let cells: Vec<&str> = quest.cells.iter().map(|cell| &*cell.address).collect();
            format!(
                "{} {} {:?} {}",
                quest.id,
                quest.name,
                quest.worst(),
                cells.join(",")
            )
        };
        assert_eq!(
            quests.iter().map(said).collect::<Vec<_>>(),
            [
                "QEST-B The Mirror Builds NeedsYou MIRROR,MIRR02",
                "QEST-A Gate on a Room Stuck GATE01,GATE02",
            ]
        );
        assert_eq!(among(&cells[2..3]), [], "a cell of no quest made one");
    }

    #[test]
    fn a_quest_is_called_what_most_of_its_cells_are_and_answers_by_name_or_id() {
        let cells = [
            working("STEW01", "Steward", Standing::Moving, "QEST-C"),
            working("WORK01", "Aquifer Flows", Standing::Quiet, "QEST-C"),
            working("WORK02", "Aquifer Flows", Standing::Quiet, "QEST-C"),
        ];
        let quests = among(&cells);
        assert_eq!(quests[0].name, "Aquifer Flows");
        // Of two names gone by alike, the first by its letters.
        assert_eq!(among(&cells[..2])[0].name, "Aquifer Flows");
        let quest = &quests[0];
        assert!(answers(quest, "  "), "nothing typed is answered by all");
        assert!(answers(quest, "FLOWS aqui"), "words of its name, any case");
        assert!(answers(quest, "qest-c"), "its id");
        assert!(!answers(quest, "aquifer steward"), "a word it doesn't hold");
    }
}
