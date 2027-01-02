pub mod modifiers;

use std::collections::VecDeque;

use bevy::prelude::*;

pub use modifiers::PlayerModifiers;

use crate::spells::{SpellId, SpellModifier};

#[derive(Clone, Debug)]
pub enum UpgradeEffect {
    IncreaseMaxHealth(f32),
    IncreaseMaxMana(f32),
    IncreaseManaRegen(f32),
    IncomingDamageMultiplier(f32),
    ModifySpell(SpellModifier),
    LearnSpell(SpellId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpgradeRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
}

impl UpgradeRarity {
    pub fn color(&self) -> Color {
        match self {
            UpgradeRarity::Common => Color::WHITE,
            UpgradeRarity::Uncommon => Color::linear_rgb(0.3, 0.8, 1.0),
            UpgradeRarity::Rare => Color::linear_rgb(1.0, 0.85, 0.0),
            UpgradeRarity::Epic => Color::linear_rgb(0.85, 0.84, 0.17),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Upgrade {
    pub id: &'static str, // todo: since this is strictly used for comparison, we should probably compare hashes instead
    pub name: &'static str,
    pub description: &'static str,
    pub rarity: UpgradeRarity,
    pub effects: Vec<UpgradeEffect>,
    pub weight: f32,
    pub max_stacks: u8,
}

#[derive(Clone, Debug)]
pub struct AcquiredUpgrade {
    pub upgrade: Upgrade,
    pub stacks: u8,
}

#[derive(Component, Default, Clone, Debug)]
pub struct PlayerUpgrades {
    pub acquired: Vec<AcquiredUpgrade>,
}

impl PlayerUpgrades {
    pub fn stack_count(&self, id: &str) -> u8 {
        self.acquired
            .iter()
            .find(|a| a.upgrade.id == id)
            .map(|a| a.stacks)
            .unwrap_or(0)
    }

    // every spell change from acquired upgrades, once per stack
    pub fn spell_modifiers(&self) -> Vec<SpellModifier> {
        let mut modifiers = Vec::new();
        for acquired in &self.acquired {
            for effect in &acquired.upgrade.effects {
                if let UpgradeEffect::ModifySpell(modifier) = effect {
                    for _ in 0..acquired.stacks {
                        modifiers.push(modifier.clone());
                    }
                }
            }
        }
        modifiers
    }
}

#[derive(Clone, Copy, Debug)]
pub enum UpgradeSource {
    LevelUp,
    BossOrb,
}

#[derive(Resource)]
pub struct UpgradeSelectionState {
    pub options: Vec<Upgrade>,
    pub selected_index: usize,
    pub source: UpgradeSource,
}

#[derive(Resource, Default)]
pub struct PendingUpgradeSelections {
    pub queue: VecDeque<UpgradeSource>,
}

#[derive(Event)]
pub struct ShowUpgradeSelectionEvent {
    pub source: UpgradeSource,
}

#[derive(Event)]
pub struct UpgradeSelectedEvent {
    pub upgrade: Upgrade,
}
