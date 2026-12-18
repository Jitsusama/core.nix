//! The quests the node's cells work on, as the finder lists them: a
//! quest is a row where a cell says it works on it. Each is read from
//! the `quest` a session's cell says, so the portal asks the node for
//! nothing more than the cells it already watches.

use std::collections::HashMap;

use crate::cells::{Cell, Standing};
use crate::finder::Lists;

/// A quest a cell works on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quest {
    /// Its id, as its cells' sessions say it.
    pub id: String,
    /// What it's called: the name most of its cells go by, and of
    /// names as many go by, the one its first cell does.
    pub name: String,
    /// Its cells, in the order the finder lists cells in: one that
    /// needs Joel first where any does, and else the one that took a
    /// turn last.
    pub cells: Vec<Cell>,
}

impl Lists {
    /// The name a list had while the finder called a hypha a quest, in
    /// small letters, and nothing for a list that had no other: typed,
    /// it still finds the list (`finder::lists`), and no row shows it.
    pub fn once(self) -> &'static str {
        match self {
            Self::Quests => "quests",
            Self::Quest => "quest",
            Self::All
            | Self::Cells
            | Self::Needing
            | Self::Changed
            | Self::Receptors
            | Self::Said
            | Self::Outline
            | Self::Search
            | Self::Keys
            | Self::Buffers
            | Self::Looks
            | Self::Look => "",
        }
    }
}

/// How bad a standing is for a quest to stand as: what needs Joel
/// worst, then what's stuck, and a dormant cell least. One out of
/// reach says less than any cell that is reached, and more than
/// one that says nothing.
fn rank(standing: Standing) -> u8 {
    match standing {
        Standing::NeedsYou => 0,
        Standing::Stuck => 1,
        Standing::Moving => 2,
        Standing::Quiet | Standing::Shows | Standing::Answered => 3,
        Standing::Unreachable => 4,
        Standing::Unsaid => 5,
        Standing::Dormant => 6,
    }
}

impl Quest {
    /// How it stands: as the worst of its cells does, wherever the
    /// list has that one, so a cell that moves and took the last turn
    /// hides none of its quest's that is stuck.
    pub fn worst(&self) -> Standing {
        let stand = self.cells.iter().map(|cell| cell.standing);
        stand
            .min_by_key(|standing| rank(*standing))
            .unwrap_or(Standing::Unsaid)
    }
}

/// The name most of `cells` go by, and of names as many go by, the
/// one the first of them does. The cells come as the finder lists
/// them, so a quest whose cells each have a name of their own is
/// called what its cell that needs Joel is, or else the one that took
/// a turn last, and typing what that row says finds it.
fn called(cells: &[Cell]) -> String {
    let mut times: HashMap<&str, usize> = HashMap::new();
    for cell in cells {
        *times.entry(&cell.name).or_default() += 1;
    }
    let most = times.values().copied().max();
    let goes_by = |cell: &&Cell| times.get(cell.name.as_str()).copied() == most;
    let first = cells.iter().find(goes_by);
    first.map(|cell| cell.name.clone()).unwrap_or_default()
}

/// The quests `cells` work on. The cells come in the order the finder
/// lists them, and each quest stands where the first of its cells
/// does, so the quests that need Joel are first and then the one
/// worked on last. A cell that says no quest is in none.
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

/// Whether a quest answers what's typed: every word of it is held by
/// its name, its id, or the name or address of a cell of its,
/// whatever the case, so a cell he knows finds the quest it works on.
pub fn answers(quest: &Quest, typed: &str) -> bool {
    let cells = quest.cells.iter();
    let cells = cells.flat_map(|cell| [cell.name.as_str(), cell.address.as_str()]);
    let said: Vec<&str> = [quest.name.as_str(), quest.id.as_str()]
        .into_iter()
        .chain(cells)
        .collect();
    let said = said.join(" ").to_lowercase();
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
    fn a_quest_is_a_row_where_a_cell_works_on_it_in_the_order_of_its_first_cell() {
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
        // A cell that only shows him a look makes its quest no worse
        // than a quiet one does: one that moves stands before it.
        let shows = working("MIRR03", "The Mirror Builds", Standing::Shows, "QEST-A");
        let moves = among(&[shows, cells[3].clone()]);
        assert_eq!(moves[0].worst(), Standing::Moving, "a look stood its quest");
        // Listed by the turns they took, a quest's stuck cell may come
        // after one that moves: the quest stands stuck all the same.
        let moving_first = [cells[3].clone(), cells[1].clone()];
        let quests = among(&moving_first);
        assert_eq!(
            (quests[0].worst(), quests[0].cells[0].standing),
            (Standing::Stuck, Standing::Moving),
            "a quest stands as its first cell and not as its worst"
        );
        let none = Quest {
            id: "QEST-D".to_owned(),
            name: String::new(),
            cells: Vec::new(),
        };
        assert_eq!(none.worst(), Standing::Unsaid, "a quest of no cell");
    }

    #[test]
    fn a_quest_whose_cell_he_answered_stands_as_one_at_rest_does() {
        let stands = |others: &[Standing]| {
            let answered = Standing::Answered;
            let mut cells = vec![working("KELP01", "Kelp Is Cut", answered, "QEST-K")];
            for (nth, standing) in others.iter().enumerate() {
                let address = format!("REEF{nth:02}");
                cells.insert(0, working(&address, "Kelp Is Cut", *standing, "QEST-K"));
            }
            among(&cells)[0].worst().word()
        };
        assert_eq!(stands(&[]), "has your answer", "alone");
        // A cell that needs him, is stuck or moves says more of it.
        for worse in [Standing::NeedsYou, Standing::Stuck, Standing::Moving] {
            assert_eq!(stands(&[worse]), worse.word(), "under {worse:?}");
        }
        let lesser = [Standing::Unreachable, Standing::Dormant];
        assert_eq!(stands(&lesser), "has your answer", "over the lesser");
    }

    #[test]
    fn a_quest_with_a_cell_out_of_reach_stands_so_over_one_that_says_nothing_or_sleeps() {
        let unreachable = Standing::of(Some("unreachable"));
        let stands = |others: &[Standing]| {
            let mut cells = vec![working("KELP01", "Kelp Is Cut", unreachable, "QEST-K")];
            for (nth, standing) in others.iter().enumerate() {
                let address = format!("REEF{nth:02}");
                cells.insert(0, working(&address, "Kelp Is Cut", *standing, "QEST-K"));
            }
            among(&cells)[0].worst().word()
        };
        // It says more of a quest than a cell that says nothing
        // or one that sleeps.
        assert_eq!(stands(&[]), "out of reach", "alone");
        let lesser = [Standing::Unsaid, Standing::Dormant];
        assert_eq!(stands(&lesser), "out of reach", "over the lesser");
        // And any cell that is reached says more of its quest.
        for reached in [Standing::Quiet, Standing::Moving, Standing::Stuck] {
            assert_eq!(stands(&[reached]), reached.word(), "under {reached:?}");
        }
    }

    #[test]
    fn a_quest_is_called_what_most_of_its_cells_are_and_answers_by_name_or_id() {
        let cells = [
            working("STEW01", "Steward", Standing::Moving, "QEST-C"),
            working("WORK01", "Harbour Opens", Standing::Quiet, "QEST-C"),
            working("WORK02", "Harbour Opens", Standing::Quiet, "QEST-C"),
        ];
        let quests = among(&cells);
        assert_eq!(quests[0].name, "Harbour Opens");
        // Of names as many go by, the one its first cell does.
        assert_eq!(among(&cells[..2])[0].name, "Steward");
        let quest = &quests[0];
        assert!(answers(quest, "  "), "nothing typed is answered by all");
        assert!(answers(quest, "OPENS harb"), "words of its name, any case");
        assert!(answers(quest, "qest-c"), "its id");
        assert!(answers(quest, "steward work02"), "a cell's name or address");
        assert!(!answers(quest, "harbour mirror"), "a word it doesn't hold");
    }
}
