use bevy::prelude::*;

use super::definition::*;

// todo: experiment with minimum cooldowns
const MIN_COOLDOWN: f32 = 0.05;

#[derive(Debug, Clone)]
pub struct SpellModifier {
    pub spell: Option<SpellId>, // none means every spell
    pub change: SpellChange,
}

#[derive(Debug, Clone)]
pub enum SpellChange {
    ExtraProjectiles(u8),
    DamageMultiplier(f32),
    SpeedMultiplier(f32),
    ManaCostMultiplier(f32),
    CooldownMultiplier(f32),
    ExtraChains(u8),
}

impl SpellModifier {
    // would this do anything for the given spell?
    pub fn is_usable_by(&self, spell: &SpellDefinition) -> bool {
        self.spell.is_none_or(|id| id == spell.id) && spell.supports(&self.change)
    }
}

// a definition with upgrades applied, created by calling `resolve`
// this is the highest level spell structure, used in casting
#[derive(Debug, Clone, Deref)]
pub struct ResolvedSpell(SpellDefinition);

impl SpellDefinition {
    // returns a `ResolvedSpell` carrying all upgrades applied to the spell
    pub fn resolve(&self, modifiers: &[SpellModifier]) -> ResolvedSpell {
        let mut spell = self.clone();
        for modifier in modifiers {
            if modifier.spell.is_none_or(|id| id == self.id) {
                spell.apply(&modifier.change);
            }
        }

        match &mut spell.trigger {
            // ensure the spell cooldown never goes below `MIN_COOLDOWN`
            SpellTrigger::Cooldown(seconds) => *seconds = seconds.max(MIN_COOLDOWN),
        }
        ResolvedSpell(spell)
    }

    fn supports(&self, change: &SpellChange) -> bool {
        match change {
            SpellChange::ExtraProjectiles(_) | SpellChange::SpeedMultiplier(_) => match self.form {
                SpellForm::Projectile { .. } => true,
                SpellForm::Direct { .. } => false,
            },
            SpellChange::DamageMultiplier(_) => self.on_hit.iter().any(|effect| match effect {
                HitEffect::Damage { .. } => true,
            }),
            SpellChange::ManaCostMultiplier(_) => self.mana_cost > 0.0,
            SpellChange::CooldownMultiplier(_) => match self.trigger {
                SpellTrigger::Cooldown(_) => true,
            },
            SpellChange::ExtraChains(_) => match &self.form {
                SpellForm::Projectile { propagation, .. }
                | SpellForm::Direct { propagation, .. } => propagation.chain_range > 0.0,
            },
        }
    }

    // apply a `SpellChange` from an `Upgrade` to the copy made by `resolve`
    fn apply(&mut self, change: &SpellChange) {
        match change {
            SpellChange::ExtraProjectiles(extra) => match &mut self.form {
                SpellForm::Projectile { count, .. } => *count = count.saturating_add(*extra),
                SpellForm::Direct { .. } => {}
            },
            SpellChange::DamageMultiplier(multiplier) => {
                scale_damage(&mut self.on_hit, *multiplier);
                for effect in &mut self.on_impact {
                    match effect {
                        GroundEffect::SpawnArea(area) => {
                            scale_damage(&mut area.on_hit, *multiplier);
                        }
                    }
                }
            }
            SpellChange::SpeedMultiplier(multiplier) => match &mut self.form {
                SpellForm::Projectile { speed, .. } => *speed *= multiplier,
                SpellForm::Direct { .. } => {}
            },
            SpellChange::ManaCostMultiplier(multiplier) => self.mana_cost *= multiplier,
            SpellChange::CooldownMultiplier(multiplier) => match &mut self.trigger {
                SpellTrigger::Cooldown(seconds) => *seconds *= multiplier,
            },
            SpellChange::ExtraChains(extra) => match &mut self.form {
                SpellForm::Projectile { propagation, .. }
                | SpellForm::Direct { propagation, .. } => {
                    propagation.chains = propagation.chains.saturating_add(*extra);
                }
            },
        }
    }
}

fn scale_damage(effects: &mut [HitEffect], multiplier: f32) {
    for effect in effects {
        match effect {
            HitEffect::Damage { amount, .. } => *amount *= multiplier,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // damage, count, speed, mana cost, cooldown
    fn stats(spell: &ResolvedSpell) -> [f32; 5] {
        let HitEffect::Damage { amount, .. } = &spell.on_hit[0];
        let SpellForm::Projectile { count, speed, .. } = &spell.form else {
            panic!("expected a projectile");
        };
        let SpellTrigger::Cooldown(cooldown) = &spell.trigger;
        [
            *amount,
            f32::from(*count),
            *speed,
            spell.mana_cost,
            *cooldown,
        ]
    }

    fn assert_stats(spell: SpellId, modifiers: &[SpellModifier], expected: [f32; 5]) {
        let actual = stats(&spell.definition().resolve(modifiers));
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 0.001, "{actual:?} != {expected:?}");
        }
    }

    fn modifier(spell: Option<SpellId>, change: SpellChange) -> SpellModifier {
        SpellModifier { spell, change }
    }

    fn mixed_modifiers() -> Vec<SpellModifier> {
        vec![
            modifier(None, SpellChange::DamageMultiplier(1.5)),
            modifier(Some(SpellId::Fireball), SpellChange::DamageMultiplier(1.2)),
            modifier(None, SpellChange::ExtraProjectiles(1)),
            modifier(Some(SpellId::Fireball), SpellChange::ExtraProjectiles(2)),
            modifier(None, SpellChange::SpeedMultiplier(2.0)),
            modifier(None, SpellChange::ManaCostMultiplier(0.5)),
            modifier(None, SpellChange::CooldownMultiplier(0.5)),
        ]
    }

    #[test]
    fn no_modifiers_keeps_base_values() {
        assert_stats(SpellId::Fireball, &[], [25.0, 1.0, 45.0, 20.0, 1.2]);
        assert_stats(SpellId::MagicMissile, &[], [25.0, 3.0, 70.0, 15.0, 2.0]);
    }

    #[test]
    fn global_and_single_spell_modifiers_combine() {
        let modifiers = mixed_modifiers();
        assert_stats(SpellId::Fireball, &modifiers, [45.0, 4.0, 90.0, 10.0, 0.6]);
        // unaffected by the fireball modifiers
        assert_stats(
            SpellId::MagicMissile,
            &modifiers,
            [37.5, 4.0, 140.0, 7.5, 1.0],
        );
    }

    #[test]
    fn modifier_order_does_not_matter() {
        let mut modifiers = mixed_modifiers();
        modifiers.reverse();
        assert_stats(SpellId::Fireball, &modifiers, [45.0, 4.0, 90.0, 10.0, 0.6]);
    }

    #[test]
    fn cooldown_has_a_minimum() {
        let modifiers = [modifier(None, SpellChange::CooldownMultiplier(0.01))];
        assert_stats(
            SpellId::Fireball,
            &modifiers,
            [25.0, 1.0, 45.0, 20.0, MIN_COOLDOWN],
        );
    }

    #[test]
    fn projectile_count_does_not_overflow() {
        let modifiers = [modifier(None, SpellChange::ExtraProjectiles(u8::MAX))];
        assert_stats(
            SpellId::MagicMissile,
            &modifiers,
            [25.0, 255.0, 70.0, 15.0, 2.0],
        );
    }

    #[test]
    fn chains_are_added_to_any_form() {
        let modifiers = [modifier(None, SpellChange::ExtraChains(2))];
        for (spell, expected) in [(SpellId::Fireball, 2), (SpellId::ChainLightning, 5)] {
            let resolved = spell.definition().resolve(&modifiers);
            let (SpellForm::Projectile { propagation, .. } | SpellForm::Direct { propagation, .. }) =
                &resolved.form;
            assert_eq!(propagation.chains, expected);
        }
    }

    #[test]
    fn direct_spells_have_no_use_for_projectile_upgrades() {
        let lightning = SpellId::ChainLightning.definition();
        assert!(!modifier(None, SpellChange::ExtraProjectiles(1)).is_usable_by(&lightning));
        assert!(!modifier(None, SpellChange::SpeedMultiplier(2.0)).is_usable_by(&lightning));
        assert!(modifier(None, SpellChange::ExtraChains(1)).is_usable_by(&lightning));
    }

    #[test]
    fn damage_upgrades_boost_the_explosion() {
        let modifiers = [modifier(None, SpellChange::DamageMultiplier(1.5))];
        let fireball = SpellId::Fireball.definition().resolve(&modifiers);
        let GroundEffect::SpawnArea(area) = &fireball.on_impact[0];
        let HitEffect::Damage { amount, .. } = area.on_hit[0];
        assert_eq!(amount, 15.0);
    }
}
