use bevy::prelude::*;

use super::casting::play_sound;
use crate::events::AudioEvent;
use crate::objects::{Boss, Enemy};
use crate::spells::{ActiveArea, GroundEffect, HitEffect};

// sent when a spell hits a target, all spell damage goes through this
#[derive(Event, Debug)]
pub struct SpellImpactEvent {
    pub target: Entity,
    pub boss_segment: Option<usize>, // none means the head
    pub position: IVec2,             // where ground effects happen
    pub on_hit: Vec<HitEffect>,
    pub on_impact: Vec<GroundEffect>,
}

pub fn apply_spell_impacts(
    mut commands: Commands,
    mut impacts: EventReader<SpellImpactEvent>,
    mut enemies: Query<&mut Enemy>,
    mut bosses: Query<&mut Boss>,
    mut audio_events: EventWriter<AudioEvent>,
) {
    for impact in impacts.read() {
        if let Ok(mut enemy) = enemies.get_mut(impact.target) {
            // an earlier hit this frame may have killed it
            if enemy.health <= 0.0 {
                continue;
            }
            for effect in &impact.on_hit {
                match effect {
                    HitEffect::Damage { amount, .. } => enemy.health -= amount,
                }
            }
        } else if let Ok(mut boss) = bosses.get_mut(impact.target) {
            if boss.health <= 0.0 {
                continue;
            }
            let segment = impact.boss_segment.unwrap_or(0);
            for effect in &impact.on_hit {
                match effect {
                    HitEffect::Damage { amount, .. } => {
                        boss.take_damage(*amount, segment);
                    }
                }
            }
        } else {
            continue;
        }

        for effect in &impact.on_impact {
            match effect {
                // it hits on the next frame, when `update_areas` first sees it
                GroundEffect::SpawnArea(area) => {
                    play_sound(&area.presentation, &mut audio_events);
                    commands.spawn(ActiveArea::new(impact.position, area.clone()));
                }
            }
        }
    }
}
