use bevy::prelude::*;

use super::definition::{SpellDefinition, SpellId, SpellTrigger};

// a spell the player has learned, and its cooldown
#[derive(Debug, Clone)]
pub struct KnownSpell {
    pub definition: SpellDefinition,
    pub cooldown: Timer,
}

impl KnownSpell {
    pub fn new(id: SpellId) -> Self {
        let definition = id.definition();
        let cooldown = match definition.trigger {
            SpellTrigger::Cooldown(seconds) => Timer::from_seconds(seconds, TimerMode::Once),
        };
        Self {
            definition,
            cooldown,
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct Arcanum {
    pub known_spells: Vec<KnownSpell>, // in the order learned
    pub mana: f32,
    pub max_mana: f32,
    pub mana_regen_rate: f32, // per second
}

impl Arcanum {
    pub fn knows(&self, id: SpellId) -> bool {
        self.known_spells.iter().any(|s| s.definition.id == id)
    }

    pub fn learn_spell(&mut self, id: SpellId) {
        if !self.knows(id) {
            self.known_spells.push(KnownSpell::new(id));
        }
    }

    pub fn regenerate_mana(&mut self, seconds: f32) {
        self.mana = (self.mana + seconds * self.mana_regen_rate).min(self.max_mana);
    }
}

impl Default for Arcanum {
    fn default() -> Self {
        Self {
            known_spells: Vec::new(),
            mana: 100.0,
            max_mana: 100.0,
            mana_regen_rate: 600.0,
        }
    }
}
