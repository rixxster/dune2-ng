//! Faction identities for the main menu.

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
        Self { index: (self.index + 1) % 3 }
    }

    pub fn previous(self) -> Self {
        Self { index: (self.index + 2) % 3 }
    }

    pub const fn team_color(self) -> TeamColor {
        match self.index % 3 {
            0 => TeamColor::Blue,
            1 => TeamColor::Green,
            _ => TeamColor::Red,
        }
    }
}
