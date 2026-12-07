//! Advice for new players: tips shown once each, when they first matter, and a word on
//! what went wrong after a death.

use crate::game::{BESTIARY, Game, Pattern, State, TORCH_MAX};
use crate::map::{HEIGHT, Pos, Tile, WIDTH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tip {
    Danger,
    Dark,
    Potion,
    WayOut,
    Attack,
    Abilities,
    Torch,
    Stairs,
    Gold,
    Move,
}

impl Tip {
    /// The most pressing first.
    pub const ALL: [Tip; 10] = [
        Tip::Danger,
        Tip::Dark,
        Tip::Potion,
        Tip::WayOut,
        Tip::Attack,
        Tip::Abilities,
        Tip::Torch,
        Tip::Stairs,
        Tip::Gold,
        Tip::Move,
    ];

    /// Names it in the profile, among the tips already seen.
    pub fn id(self) -> &'static str {
        match self {
            Tip::Danger => "danger",
            Tip::Dark => "dark",
            Tip::Potion => "potion",
            Tip::WayOut => "way out",
            Tip::Attack => "attack",
            Tip::Abilities => "abilities",
            Tip::Torch => "torch",
            Tip::Stairs => "stairs",
            Tip::Gold => "gold",
            Tip::Move => "move",
        }
    }

    /// Two short lines.
    pub fn lines(self) -> [&'static str; 2] {
        match self {
            Tip::Danger => ["Red cells are about to be hit!", "Step out of them, or kill the monster first."],
            Tip::Dark => {
                ["Your torch is out: shades will keep coming.", "Look for oil or the stairs, do not stay and fight."]
            }
            Tip::Potion => ["You are badly hurt.", "Press P to drink a potion: it heals half your health."],
            Tip::WayOut => ["This glowing door is a way out.", "Leave with your gold, or risk it and go deeper?"],
            Tip::Attack => ["A monster! Walk into it to attack.", "Hover it with the mouse to see what it can do."],
            Tip::Abilities => {
                ["You have three abilities: D, F and T.", "Press one, then a direction: dash, bash or throw fire."]
            }
            Tip::Torch => {
                ["Your torch is half gone, and lights less and less.", "Oil feeds it. No need to explore every corner."]
            }
            Tip::Stairs => ["You found the stairs.", "Stand on them and press Enter to go deeper."],
            Tip::Gold => ["Gold is lost if you die down here.", "Floors 3, 6 and 9 have a way out to bring it home."],
            Tip::Move => {
                ["Move with the arrow keys, or click where to go.", "Find the stairs down before your torch burns out."]
            }
        }
    }

    /// Whether it must show at once, whatever is on screen.
    pub fn urgent(self) -> bool {
        self == Tip::Danger
    }

    fn applies(self, game: &Game) -> bool {
        let monster = |awake: bool| game.monsters.iter().any(|m| game.map.is_visible(m.pos) && (m.awake || !awake));
        match self {
            Tip::Danger => game.threatened(game.player),
            Tip::Dark => game.torch == 0,
            Tip::Potion => game.potions > 0 && game.stats.hp * 2 < game.stats.max_hp,
            Tip::WayOut => sees(game, Tile::Exit),
            Tip::Attack => monster(false),
            Tip::Abilities => game.kills >= 1 && monster(true),
            Tip::Torch => game.torch <= TORCH_MAX / 2,
            Tip::Stairs => sees(game, Tile::StairsDown),
            // The gold of a challenge never reaches the purse.
            Tip::Gold => game.gold > 0 && game.challenge.is_none(),
            Tip::Move => game.turn == 0,
        }
    }

    /// The tip to show now, if any, out of those whose id is not in `seen`.
    pub fn next(game: &Game, seen: &[String]) -> Option<Tip> {
        if game.state != State::Playing {
            return None;
        }
        Tip::ALL.into_iter().find(|t| !seen.iter().any(|s| s == t.id()) && t.applies(game))
    }
}

fn sees(game: &Game, tile: Tile) -> bool {
    (0..HEIGHT)
        .flat_map(|y| (0..WIDTH).map(move |x| Pos::new(x, y)))
        .any(|p| game.map.tile(p) == tile && game.map.is_visible(p))
}

/// What a dead hero could have done better.
pub fn advice(game: &Game) -> Option<&'static str> {
    if game.state != State::Dead {
        return None;
    }
    if game.potions > 0 {
        return Some("You still had a potion: press P before it is too late.");
    }
    if game.torch == 0 {
        return Some("Darkness breeds shades: go down sooner, and save oil for later.");
    }
    let killer = BESTIARY.iter().find(|k| Some(k.name) == game.killed_by.as_deref())?;
    Some(match killer.pattern {
        _ if killer.fast => "It outruns you: fight it with your back in a corridor.",
        Pattern::Bite => "Bites hit one cell: step aside, then strike back.",
        Pattern::Lunge => "Lunges go two cells in a straight line: step off that line.",
        Pattern::Cleave => "Cleaves sweep the cells beside you: step back, not aside.",
        Pattern::Smash => "A smash hits all around it: bash it, or dash away.",
        Pattern::Bolt => "Bolts fly in straight lines: approach off its lines.",
        Pattern::Blast => "Blasts cover all around you: dash two cells out of them.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Action;

    #[test]
    fn each_tip_shows_once() {
        let mut game = Game::new(1);
        game.monsters.clear();
        let mut seen = vec![];
        while let Some(tip) = Tip::next(&game, &seen) {
            seen.push(tip.id().to_string());
            assert!(seen.len() <= Tip::ALL.len());
        }
        assert!(seen.iter().any(|s| s == "move"));
        assert!(!seen.iter().any(|s| s == "danger" || s == "dark"));
        game.torch = 0;
        assert_eq!(Tip::next(&game, &seen), Some(Tip::Dark));
    }

    #[test]
    fn ids_are_unique() {
        for (i, a) in Tip::ALL.iter().enumerate() {
            assert!(Tip::ALL[i + 1..].iter().all(|b| a.id() != b.id()));
        }
    }

    #[test]
    fn advice_is_for_the_dead() {
        let mut game = Game::new(1);
        game.act(Action::Wait);
        assert_eq!(advice(&game), None);
        game.state = State::Dead;
        assert!(advice(&game).unwrap().contains("potion"));
        game.potions = 0;
        for kind in BESTIARY {
            game.killed_by = Some(kind.name.into());
            assert!(advice(&game).is_some());
        }
    }
}
