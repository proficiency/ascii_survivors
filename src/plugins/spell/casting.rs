use bevy::prelude::*;
use std::time::Duration;

use super::impact::SpellImpactEvent;
use super::targeting::{CombatTargets, in_range};
use crate::events::*;
use crate::objects::{GridPosition, PlayerTag};
use crate::plugins::audio::*;
use crate::spells::{
    Arcanum, Bolt, Projectile, ResolvedSpell, SpellForm, SpellPresentation, SpellTargeting,
    SpellTrigger,
};
use crate::upgrades::PlayerUpgrades;

const SPELL_VOLUME: f64 = 0.25;

pub fn mana_regen_system(mut player_query: Query<&mut Arcanum, With<PlayerTag>>, time: Res<Time>) {
    if let Ok(mut arcanum) = player_query.single_mut() {
        arcanum.regenerate_mana(time.delta_secs());
    }
}

// casts every ready spell in the order learned
// a spell without enough mana or a target stays ready for next cast
pub fn cast_spells(
    mut commands: Commands,
    mut player_query: Query<(&GridPosition, &mut Arcanum, &PlayerUpgrades), With<PlayerTag>>,
    targets: CombatTargets,
    time: Res<Time>,
    mut impacts: EventWriter<SpellImpactEvent>,
    mut audio_events: EventWriter<AudioEvent>,
) {
    let Ok((position, mut arcanum, upgrades)) = player_query.single_mut() else {
        return;
    };
    let arcanum = &mut *arcanum;
    let modifiers = upgrades.spell_modifiers();

    for known in &mut arcanum.known_spells {
        known.cooldown.tick(time.delta());
        if !known.cooldown.finished() {
            continue;
        }

        let spell = known.definition.resolve(&modifiers);
        if arcanum.mana < spell.mana_cost {
            continue;
        }
        if !spawn_spell(
            &mut commands,
            &spell,
            position.world,
            &targets,
            &mut impacts,
        ) {
            continue;
        }

        arcanum.mana -= spell.mana_cost;
        match spell.trigger {
            SpellTrigger::Cooldown(seconds) => {
                known
                    .cooldown
                    .set_duration(Duration::from_secs_f32(seconds));
                known.cooldown.reset();
            }
        }

        play_sound(&spell.presentation, &mut audio_events);
    }
}

pub fn play_sound(presentation: &SpellPresentation, audio_events: &mut EventWriter<AudioEvent>) {
    if let Some(audio) = presentation.sound {
        audio_events.write(AudioEvent {
            channel: AudioChannelType::Sfx,
            command: AudioCommand::Play {
                audio,
                looped: false,
                volume: Some(SPELL_VOLUME),
            },
        });
    }
}

// returns false if there was nothing to target
fn spawn_spell(
    commands: &mut Commands,
    spell: &ResolvedSpell,
    origin: IVec2,
    targets: &CombatTargets,
    impacts: &mut EventWriter<SpellImpactEvent>,
) -> bool {
    match &spell.form {
        SpellForm::Projectile {
            count,
            speed,
            lifetime,
            targeting,
            propagation,
        } => {
            let found = match targeting {
                SpellTargeting::NearestEnemy => targets.nearest(origin, usize::from(*count)),
            };

            // with fewer targets than projectiles, targets are shared
            let offsets = spread_offsets(*count);
            for (offset, (target, destination)) in offsets.iter().zip(found.iter().cycle()) {
                commands.spawn((
                    Projectile {
                        position: (origin + *offset).as_vec2(),
                        speed: *speed,
                        lifetime: Timer::from_seconds(*lifetime, TimerMode::Once),
                        target: *target,
                        destination: *destination,
                        on_hit: spell.on_hit.clone(),
                        on_impact: spell.on_impact.clone(),
                        propagation: propagation.clone(),
                        already_hit: vec![],
                    },
                    spell.presentation.clone(),
                ));
            }
            !found.is_empty()
        }
        SpellForm::Direct {
            range,
            targeting,
            propagation,
        } => {
            let mut next = match targeting {
                SpellTargeting::NearestEnemy => targets
                    .nearest(origin, usize::MAX)
                    .into_iter()
                    .find(|(_, position)| in_range(origin, *position, *range)),
            };

            let mut from = origin;
            let mut already_hit = vec![];
            let mut on_impact = spell.on_impact.clone();
            for _ in 0..=propagation.chains {
                let Some((target, position)) = next else {
                    break;
                };
                impacts.write(SpellImpactEvent {
                    target,
                    boss_segment: None, // strikes the head
                    position,
                    on_hit: spell.on_hit.clone(),
                    on_impact: std::mem::take(&mut on_impact),
                });
                commands.spawn((
                    Bolt::new(from, position, spell.presentation.character),
                    spell.presentation.clone(),
                ));
                already_hit.push(target);
                from = position;
                next = targets.nearest_within(from, propagation.chain_range, &already_hit);
            }
            !already_hit.is_empty()
        }
    }
}

// fan projectiles out from center in case of multiple projectiles
fn spread_offsets(count: u8) -> Vec<IVec2> {
    let half = i32::from(count) / 2;
    (0..i32::from(count))
        .map(|i| {
            let offset = i - half;
            IVec2::new(offset, offset.abs() % 2)
        })
        .collect()
}
