use bevy::prelude::*;

use crate::objects::{Health, PlayerTag};
use crate::spells::Arcanum;
use crate::upgrades::PlayerModifiers;
use crate::upgrades::*;

pub fn apply_upgrade(
    upgrade: &Upgrade,
    health: &mut Health,
    arcanum: &mut Arcanum,
    modifiers: &mut PlayerModifiers,
    player_upgrades: &mut PlayerUpgrades,
) {
    for effect in &upgrade.effects {
        match effect {
            UpgradeEffect::IncreaseMaxHealth(amount) => {
                health.max += amount;
                health.current = (health.current + amount).max(1.0);
                health.current = health.current.min(health.max);
            }
            UpgradeEffect::IncreaseMaxMana(amount) => {
                arcanum.max_mana += amount;
                arcanum.mana = (arcanum.mana + amount).min(arcanum.max_mana);
            }
            UpgradeEffect::IncreaseManaRegen(amount) => {
                arcanum.mana_regen_rate += amount;
            }
            UpgradeEffect::IncomingDamageMultiplier(multiplier) => {
                modifiers.incoming_damage_multiplier *= multiplier;
            }
            // read from `PlayerUpgrades` when casting
            UpgradeEffect::ModifySpell(_) => {}
            UpgradeEffect::LearnSpell(spell) => {
                arcanum.learn_spell(*spell);
            }
        }
    }

    if let Some(existing) = player_upgrades
        .acquired
        .iter_mut()
        .find(|a| a.upgrade.id == upgrade.id)
    {
        existing.stacks = existing.stacks.saturating_add(1);
    } else {
        player_upgrades.acquired.push(AcquiredUpgrade {
            upgrade: upgrade.clone(),
            stacks: 1,
        });
    }
}

pub fn apply_selected_upgrade(
    mut events: EventReader<UpgradeSelectedEvent>,
    mut player_query: Query<(&mut Health, &mut Arcanum, &mut PlayerUpgrades), With<PlayerTag>>,
    mut modifiers: ResMut<PlayerModifiers>,
) {
    for event in events.read() {
        if let Ok((mut health, mut arcanum, mut upgrades)) = player_query.single_mut() {
            apply_upgrade(
                &event.upgrade,
                &mut health,
                &mut arcanum,
                &mut modifiers,
                &mut upgrades,
            );
        }
    }
}
