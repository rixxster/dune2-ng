//! Playable faction identities shown in the skirmish menu. The initial prototype uses
//! faction choice for the menu presentation; combat stats remain data-driven and shared.

use bevy::prelude::*;

use crate::models::TeamColor;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FactionChoice {
    index: usize,
}

impl FactionChoice {
    pub const ALL: [FactionChoice; 3] = [
        FactionChoice { index: 0 },
        FactionChoice { index: 1 },
        FactionChoice { index: 2 },
    ];

    pub const fn name(self) -> &'static str {
        match self.index % 3 {
            0 => "The Ember Concord",
            1 => "Verdant Reach",
            _ => "Ironwake Directorate",
        }
    }

    pub fn next(self) -> Self {
        Self { index: (self.index + 1) % Self::ALL.len() }
    }

    pub fn previous(self) -> Self {
        Self { index: (self.index + Self::ALL.len() - 1) % Self::ALL.len() }
    }

    pub const fn team_color(self) -> TeamColor {
        match self.index % 3 {
            0 => TeamColor::Blue,
            1 => TeamColor::Green,
            _ => TeamColor::Red,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faction_selection_cycles_and_has_distinct_names() {
        let first = FactionChoice::default();
        assert_eq!(first.previous().next(), first);
        assert_ne!(first.name(), first.next().name());
        assert_ne!(first.next().name(), first.next().next().name());
    }
}
