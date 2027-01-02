use bevy::prelude::*;
use rand::RngExt;

use crate::spells::{Arcanum, SpellChange, SpellId, SpellModifier};
use crate::upgrades::*;

#[derive(Resource)]
pub struct UpgradePool {
    pub definitions: Vec<Upgrade>,
}

impl Default for UpgradePool {
    fn default() -> Self {
        Self {
            definitions: build_upgrade_pool(),
        }
    }
}

pub fn select_random_upgrades(
    pool: &UpgradePool,
    player_upgrades: &PlayerUpgrades,
    arcanum: &Arcanum,
    count: usize,
) -> Vec<Upgrade> {
    let mut rng = rand::rng();

    let eligible: Vec<&Upgrade> = pool
        .definitions
        .iter()
        .filter(|upgrade| is_eligible(upgrade, player_upgrades, arcanum))
        .collect();

    if eligible.is_empty() {
        return Vec::new();
    }

    let total_weight: f32 = eligible.iter().map(|d| d.weight).sum();
    if total_weight <= 0.0 {
        return Vec::new();
    }

    let mut selected = Vec::with_capacity(count);
    let mut used_ids: Vec<&str> = Vec::new();

    for _ in 0..count {
        let available: Vec<&&Upgrade> = eligible
            .iter()
            .filter(|d| !used_ids.contains(&d.id))
            .collect();

        if available.is_empty() {
            break;
        }

        let available_weight: f32 = available.iter().map(|d| d.weight).sum();
        let mut roll = rng.random_range(0.0..available_weight);

        for def in &available {
            roll -= def.weight;
            if roll <= 0.0 {
                used_ids.push(def.id);
                selected.push((**def).clone());
                break;
            }
        }
    }

    selected
}

fn is_eligible(upgrade: &Upgrade, player_upgrades: &PlayerUpgrades, arcanum: &Arcanum) -> bool {
    // zero means unlimited stacks
    if upgrade.max_stacks > 0 && player_upgrades.stack_count(upgrade.id) >= upgrade.max_stacks {
        return false;
    }

    // skip upgrades that no known spell can use
    upgrade.effects.iter().all(|effect| match effect {
        UpgradeEffect::ModifySpell(modifier) => arcanum
            .known_spells
            .iter()
            .any(|known| modifier.is_usable_by(&known.definition)),
        UpgradeEffect::LearnSpell(spell) => !arcanum.knows(*spell),
        _ => true,
    })
}

fn modify_spell(spell: Option<SpellId>, change: SpellChange) -> UpgradeEffect {
    UpgradeEffect::ModifySpell(SpellModifier { spell, change })
}

#[rustfmt::skip]
fn build_upgrade_pool() -> Vec<Upgrade> {
    // we could choose to derive the weight directly from the rarity, but it'd be nice to have uniquely rare upgrades
    const COMMON_WEIGHT: f32 = 12.0;
    const UNCOMMON_WEIGHT: f32 = 6.0;
    const RARE_WEIGHT: f32 = 3.0;
    const EPIC_WEIGHT: f32 = 1.0;

    vec![
        // tiered upgrades
        Upgrade {
            id: "fireball_dmg_2",
            name: "Fireball II",
            description: "+25% Fireball Damage",

            rarity: UpgradeRarity::Uncommon,
            effects: vec![modify_spell(Some(SpellId::Fireball), SpellChange::DamageMultiplier(1.25))],
            weight: UNCOMMON_WEIGHT,
            max_stacks: 1,
        },
        Upgrade {
            id: "fireball_dmg_3",
            name: "Fireball III",
            description: "+30% Fireball Damage",

            rarity: UpgradeRarity::Rare,
            effects: vec![modify_spell(Some(SpellId::Fireball), SpellChange::DamageMultiplier(1.30))],
            weight: RARE_WEIGHT,
            max_stacks: 1,
        },

        Upgrade {
            id: "missile_dmg_2",
            name: "Magic Missile II",
            description: "+25% Magic Missile Damage",

            rarity: UpgradeRarity::Uncommon,
            effects: vec![modify_spell(Some(SpellId::MagicMissile), SpellChange::DamageMultiplier(1.25))],
            weight: UNCOMMON_WEIGHT,
            max_stacks: 1,
        },
        Upgrade {
            id: "missile_dmg_3",
            name: "Magic Missile III",
            description: "+30% Magic Missile Damage",

            rarity: UpgradeRarity::Rare,
            effects: vec![modify_spell(Some(SpellId::MagicMissile), SpellChange::DamageMultiplier(1.30))],
            weight: RARE_WEIGHT,
            max_stacks: 1,
        },

        Upgrade {
            id: "health_1",
            name: "Vitality I",
            description: "+10 Max Health",

            rarity: UpgradeRarity::Common,
            effects: vec![UpgradeEffect::IncreaseMaxHealth(10.0)],
            weight: COMMON_WEIGHT,
            max_stacks: 5,
        },
        Upgrade {
            id: "health_2",
            name: "Vitality II",
            description: "+30 Max Health",

            rarity: UpgradeRarity::Uncommon,
            effects: vec![UpgradeEffect::IncreaseMaxHealth(30.0)],
            weight: UNCOMMON_WEIGHT,
            max_stacks: 3,
        },

        Upgrade {
            id: "mana_1",
            name: "Intelligence I",
            description: "+15 Max Mana",

            rarity: UpgradeRarity::Common,
            effects: vec![UpgradeEffect::IncreaseMaxMana(15.0)],
            weight: COMMON_WEIGHT,
            max_stacks: 5,
        },
        Upgrade {
            id: "mana_2",
            name: "Intelligence II",
            description: "+30 Max Mana",

            rarity: UpgradeRarity::Uncommon,
            effects: vec![UpgradeEffect::IncreaseMaxMana(30.0)],
            weight: UNCOMMON_WEIGHT,
            max_stacks: 5,
        },

        Upgrade {
            id: "mana_regen_1",
            name: "Mana Flow I",
            description: "+50 Mana Regen",

            rarity: UpgradeRarity::Common,
            effects: vec![UpgradeEffect::IncreaseManaRegen(50.0)],
            weight: COMMON_WEIGHT,
            max_stacks: 5,
        },
        Upgrade {
            id: "mana_regen_2",
            name: "Mana Flow II",
            description: "+100 Mana Regen",

            rarity: UpgradeRarity::Uncommon,
            effects: vec![UpgradeEffect::IncreaseManaRegen(100.0)],
            weight: UNCOMMON_WEIGHT,
            max_stacks: 3,
        },

        Upgrade {
            id: "mana_cost_1",
            name: "Discipline I",
            description: "-15% Mana Cost",

            rarity: UpgradeRarity::Uncommon,
            effects: vec![modify_spell(None, SpellChange::ManaCostMultiplier(0.85))],
            weight: UNCOMMON_WEIGHT,
            max_stacks: 4,
        },
        Upgrade {
            id: "mana_cost_2",
            name: "Discipline II",
            description: "-35% Mana Cost",

            rarity: UpgradeRarity::Rare,
            effects: vec![modify_spell(None, SpellChange::ManaCostMultiplier(0.65))],
            weight: RARE_WEIGHT,
            max_stacks: 2,
        },

        // single-tier upgrades
        Upgrade {
            id: "all_dmg",
            name: "Arcane Insight",
            description: "+15% All Spell Damage",

            rarity: UpgradeRarity::Uncommon,
            effects: vec![modify_spell(None, SpellChange::DamageMultiplier(1.15))],
            weight: UNCOMMON_WEIGHT,
            max_stacks: 5,
        },

        Upgrade {
            id: "spell_speed",
            name: "Quickcast",
            description: "+20% All Spell Speed",

            rarity: UpgradeRarity::Uncommon,
            effects: vec![modify_spell(None, SpellChange::SpeedMultiplier(1.2))],
            weight: UNCOMMON_WEIGHT,
            max_stacks: 4,
        },

        Upgrade {
            id: "rapid_fire",
            name: "Arcane Mastery",
            description: "-20% Cast Cooldown",

            rarity: UpgradeRarity::Uncommon,
            effects: vec![modify_spell(None, SpellChange::CooldownMultiplier(0.8))],
            weight: RARE_WEIGHT,
            max_stacks: 4,
        },

        Upgrade {
            id: "extra_proj",
            name: "Multicast",
            description: "+1 Extra Projectile",

            rarity: UpgradeRarity::Rare,
            effects: vec![modify_spell(None, SpellChange::ExtraProjectiles(1))],
            weight: RARE_WEIGHT,
            max_stacks: 3,
        },

        Upgrade {
            id: "extra_fireball",
            name: "Evocation",
            description: "+1 Extra Fireball",

            rarity: UpgradeRarity::Rare,
            effects: vec![modify_spell(Some(SpellId::Fireball), SpellChange::ExtraProjectiles(1))],
            weight: RARE_WEIGHT,
            max_stacks: 2,
        },

        Upgrade {
            id: "extra_magicmissile",
            name: "Arcane Battery",
            description: "+1 Extra Magic Missile",

            rarity: UpgradeRarity::Rare,
            effects: vec![modify_spell(Some(SpellId::MagicMissile), SpellChange::ExtraProjectiles(1))],
            weight: RARE_WEIGHT,
            max_stacks: 2,
        },

        // chaining
        Upgrade {
            id: "learn_chain_lightning",
            name: "Chain Lightning",
            description: "Learn Chain Lightning",

            rarity: UpgradeRarity::Rare,
            effects: vec![UpgradeEffect::LearnSpell(SpellId::ChainLightning)],
            weight: RARE_WEIGHT,
            max_stacks: 1,
        },
        Upgrade {
            id: "chain_lightning_chains",
            name: "Conduction",
            description: "+1 Chain Lightning Target",

            rarity: UpgradeRarity::Uncommon,
            effects: vec![modify_spell(Some(SpellId::ChainLightning), SpellChange::ExtraChains(1))],
            weight: UNCOMMON_WEIGHT,
            max_stacks: 3,
        },
        Upgrade {
            id: "fireball_chains",
            name: "Wildfire",
            description: "Fireball Chains to +1 Target",

            rarity: UpgradeRarity::Rare,
            effects: vec![modify_spell(Some(SpellId::Fireball), SpellChange::ExtraChains(1))],
            weight: RARE_WEIGHT,
            max_stacks: 2,
        },

        Upgrade {
            id: "glass_cannon",
            name: "Glass Cannon",
            description: "+50% Outgoing Damage, +25% Incoming Damage",

            rarity: UpgradeRarity::Rare,
            effects: vec![
                modify_spell(None, SpellChange::DamageMultiplier(1.5)),
                UpgradeEffect::IncomingDamageMultiplier(1.25),
            ],
            weight: RARE_WEIGHT,
            max_stacks: 2,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spells::SpellForm;

    fn eligible_ids(player_upgrades: &PlayerUpgrades, spells: &[SpellId]) -> Vec<&'static str> {
        let mut arcanum = Arcanum::default();
        for spell in spells {
            arcanum.learn_spell(*spell);
        }
        build_upgrade_pool()
            .iter()
            .filter(|upgrade| is_eligible(upgrade, player_upgrades, &arcanum))
            .map(|upgrade| upgrade.id)
            .collect()
    }

    #[test]
    fn every_upgrade_can_be_offered() {
        let start = eligible_ids(
            &PlayerUpgrades::default(),
            &[SpellId::Fireball, SpellId::MagicMissile],
        );
        assert!(start.contains(&"learn_chain_lightning"));
        assert!(!start.contains(&"chain_lightning_chains"));

        // knowing every spell only rules out learning one
        let all = eligible_ids(
            &PlayerUpgrades::default(),
            &[
                SpellId::Fireball,
                SpellId::MagicMissile,
                SpellId::ChainLightning,
            ],
        );
        assert!(!all.contains(&"learn_chain_lightning"));
        assert_eq!(all.len(), build_upgrade_pool().len() - 1);
    }

    #[test]
    fn arcane_battery_adds_a_magic_missile() {
        let mut pool = build_upgrade_pool();
        pool.retain(|upgrade| upgrade.id == "extra_magicmissile");
        let player_upgrades = PlayerUpgrades {
            acquired: vec![AcquiredUpgrade {
                upgrade: pool.remove(0),
                stacks: 1,
            }],
        };
        let modifiers = player_upgrades.spell_modifiers();
        let count = |spell: SpellId| match spell.definition().resolve(&modifiers).form {
            SpellForm::Projectile { count, .. } => count,
            SpellForm::Direct { .. } => 0,
        };
        assert_eq!(count(SpellId::MagicMissile), 4);
        assert_eq!(count(SpellId::Fireball), 1);
    }

    #[test]
    fn upgrades_for_unknown_spells_are_not_offered() {
        let ids = eligible_ids(&PlayerUpgrades::default(), &[SpellId::Fireball]);
        assert!(ids.contains(&"fireball_dmg_2"));
        assert!(ids.contains(&"all_dmg"));
        assert!(!ids.contains(&"missile_dmg_2"));
        assert!(!ids.contains(&"extra_magicmissile"));

        // only upgrades that don't affect spells are left
        let ids = eligible_ids(&PlayerUpgrades::default(), &[]);
        assert!(ids.contains(&"health_1"));
        assert!(!ids.contains(&"all_dmg"));
    }

    #[test]
    fn maxed_upgrades_are_not_offered() {
        let upgrade = build_upgrade_pool().remove(0);
        let (id, stacks) = (upgrade.id, upgrade.max_stacks);
        let player_upgrades = PlayerUpgrades {
            acquired: vec![AcquiredUpgrade { upgrade, stacks }],
        };
        assert!(!eligible_ids(&player_upgrades, &[SpellId::Fireball]).contains(&id));
    }
}
