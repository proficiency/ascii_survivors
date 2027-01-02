use bevy::prelude::*;

use super::impact::SpellImpactEvent;
use super::targeting::CombatTargets;
use crate::plugins::world::cleanup::Despawn;
use crate::spells::ActiveArea;

pub fn update_areas(
    mut commands: Commands,
    mut areas: Query<(Entity, &mut ActiveArea), Without<Despawn>>,
    targets: CombatTargets,
    mut impacts: EventWriter<SpellImpactEvent>,
    time: Res<Time>,
) {
    for (entity, mut active) in &mut areas {
        if !active.has_hit {
            active.has_hit = true;
            for target in targets.within_radius(active.center, active.area.radius) {
                impacts.write(SpellImpactEvent {
                    target: target.entity,
                    boss_segment: target.boss_segment,
                    position: active.center,
                    on_hit: active.area.on_hit.clone(),
                    on_impact: vec![], // areas can't spawn more areas
                });
            }
        }

        if active.lifetime.tick(time.delta()).finished() {
            commands.entity(entity).insert(Despawn);
        }
    }
}
