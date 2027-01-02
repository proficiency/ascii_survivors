use bevy::prelude::*;

use crate::objects::{Boss, Enemy, Orb, UpgradeOrb};
use crate::plugins::world::cleanup::Despawn;
use crate::resources::KillCount;

const ENEMY_EXPERIENCE: u32 = 10;
const BOSS_SEGMENT_EXPERIENCE: u32 = 50;

// checks each target once rather than each hit, so loot can't drop twice
pub fn process_deaths(
    mut commands: Commands,
    enemies: Query<(Entity, &Enemy), Without<Despawn>>,
    bosses: Query<(Entity, &Boss), Without<Despawn>>,
    mut kill_count: ResMut<KillCount>,
) {
    for (entity, enemy) in &enemies {
        if enemy.health <= 0.0 {
            commands.spawn(Orb::new(enemy.position, ENEMY_EXPERIENCE));
            commands.entity(entity).insert(Despawn);
            kill_count.enemies += 1;
        }
    }

    for (entity, boss) in &bosses {
        if boss.health <= 0.0 {
            for segment in &boss.segments {
                commands.spawn(Orb::new(segment.position, BOSS_SEGMENT_EXPERIENCE));
            }
            commands.spawn(UpgradeOrb::new(boss.get_head_position()));
            commands.entity(entity).insert(Despawn);
            kill_count.enemies += 1;
        }
    }
}
