use bevy::prelude::*;

use super::definition::*;

const CHAIN_RANGE: f32 = 12.0; // cells

impl SpellId {
    // matches a `SpellId` to a `SpellDefinition`
    pub fn definition(self) -> SpellDefinition {
        match self {
            SpellId::Fireball => fireball(),
            SpellId::MagicMissile => magic_missile(),
            SpellId::ChainLightning => chain_lightning(),
        }
    }
}

fn fireball() -> SpellDefinition {
    SpellDefinition {
        id: SpellId::Fireball,
        trigger: SpellTrigger::Cooldown(1.2),
        mana_cost: 20.0,
        form: SpellForm::Projectile {
            count: 1,
            speed: 45.0,
            lifetime: 3.0,
            targeting: SpellTargeting::NearestEnemy,
            propagation: Propagation {
                chains: 0, // added by upgrades
                chain_range: CHAIN_RANGE,
            },
        },
        on_hit: vec![HitEffect::Damage {
            amount: 25.0,
            damage_type: DamageType::Fire,
        }],
        // note: the explosion also hits the original target, for 35 total damage
        on_impact: vec![GroundEffect::SpawnArea(SpellArea {
            radius: 3.0,
            duration: 0.35,
            on_hit: vec![HitEffect::Damage {
                amount: 10.0,
                damage_type: DamageType::Fire,
            }],
            style: AreaStyle::Ring,
            presentation: SpellPresentation {
                character: '*',
                color: Color::linear_rgb(1.0, 0.3, 0.0),
                sound: None,
            },
        })],
        presentation: SpellPresentation {
            character: '@',
            color: Color::linear_rgb(1.0, 0.3, 0.0),
            sound: Some("sfx/13_Ice_explosion_01.wav"),
        },
    }
}

fn magic_missile() -> SpellDefinition {
    SpellDefinition {
        id: SpellId::MagicMissile,
        trigger: SpellTrigger::Cooldown(2.0),
        mana_cost: 15.0,
        form: SpellForm::Projectile {
            count: 3,
            speed: 70.0,
            lifetime: 3.0,
            targeting: SpellTargeting::NearestEnemy,
            propagation: Propagation {
                chains: 0, // added by upgrades
                chain_range: CHAIN_RANGE,
            },
        },
        on_hit: vec![HitEffect::Damage {
            amount: 25.0,
            damage_type: DamageType::Arcane,
        }],
        on_impact: vec![],
        presentation: SpellPresentation {
            character: '*',
            color: Color::linear_rgb(0.7, 0.2, 1.0),
            sound: Some("sfx/25_Wind_01.wav"),
        },
    }
}

// starting values, to be tuned
fn chain_lightning() -> SpellDefinition {
    SpellDefinition {
        id: SpellId::ChainLightning,
        trigger: SpellTrigger::Cooldown(2.5),
        mana_cost: 30.0,
        form: SpellForm::Direct {
            range: 30.0,
            targeting: SpellTargeting::NearestEnemy,
            propagation: Propagation {
                chains: 3,
                chain_range: CHAIN_RANGE,
            },
        },
        on_hit: vec![HitEffect::Damage {
            amount: 20.0,
            damage_type: DamageType::Lightning,
        }],
        on_impact: vec![],
        presentation: SpellPresentation {
            character: '*',
            color: Color::linear_rgb(0.4, 0.8, 1.0),
            sound: Some("sfx/18_Thunder_02.wav"),
        },
    }
}
