use bevy::{ecs::system::SystemParam, prelude::*};
use std::collections::HashMap;

use crate::objects::{Boss, Enemy};
use crate::plugins::world::cleanup::Despawn;

#[derive(Debug, Clone, Copy)]
pub struct CombatTarget {
    pub entity: Entity,
    pub boss_segment: Option<usize>,
}

#[derive(SystemParam)]
pub struct CombatTargets<'w, 's> {
    enemies: Query<'w, 's, (Entity, &'static Enemy), Without<Despawn>>,
    bosses: Query<'w, 's, (Entity, &'static Boss), Without<Despawn>>,
}

impl CombatTargets<'_, '_> {
    fn living_enemies(&self) -> impl Iterator<Item = (Entity, &Enemy)> {
        self.enemies.iter().filter(|(_, enemy)| enemy.health > 0.0)
    }

    fn living_bosses(&self) -> impl Iterator<Item = (Entity, &Boss)> {
        self.bosses.iter().filter(|(_, boss)| boss.health > 0.0)
    }

    // up to `count` targets and their positions, bosses first, then by distance
    pub fn nearest(&self, position: IVec2, count: usize) -> Vec<(Entity, IVec2)> {
        let distance = |(_, target): &(Entity, IVec2)| target.distance_squared(position);

        let mut targets: Vec<(Entity, IVec2)> = self
            .living_bosses()
            .map(|(entity, boss)| (entity, boss.get_head_position()))
            .collect();
        targets.sort_by_key(distance);

        let mut enemies: Vec<(Entity, IVec2)> = self
            .living_enemies()
            .map(|(entity, enemy)| (entity, enemy.position))
            .collect();
        enemies.sort_by_key(distance);

        targets.extend(enemies);
        targets.truncate(count);
        targets
    }

    // none if the target is dead or gone
    pub fn position_of(&self, target: Entity) -> Option<IVec2> {
        if let Ok((_, enemy)) = self.enemies.get(target) {
            return (enemy.health > 0.0).then_some(enemy.position);
        }
        match self.bosses.get(target) {
            Ok((_, boss)) if boss.health > 0.0 => Some(boss.get_head_position()),
            _ => None,
        }
    }

    // the nearest target that isn't excluded, bosses get no priority
    pub fn nearest_within(
        &self,
        position: IVec2,
        range: f32,
        excluded: &[Entity],
    ) -> Option<(Entity, IVec2)> {
        self.nearest(position, usize::MAX)
            .into_iter()
            .filter(|(entity, target)| {
                !excluded.contains(entity) && in_range(position, *target, range)
            })
            .min_by_key(|(_, target)| target.distance_squared(position))
    }

    // each target once, a boss is hit on its nearest segment
    pub fn within_radius(&self, center: IVec2, radius: f32) -> Vec<CombatTarget> {
        let bosses = self.living_bosses().filter_map(|(entity, boss)| {
            let (index, segment) = boss
                .segments
                .iter()
                .enumerate()
                .min_by_key(|(_, segment)| segment.position.distance_squared(center))?;
            in_range(center, segment.position, radius).then_some(CombatTarget {
                entity,
                boss_segment: Some(index),
            })
        });
        let enemies = self
            .living_enemies()
            .filter(|(_, enemy)| in_range(center, enemy.position, radius))
            .map(|(entity, _)| CombatTarget {
                entity,
                boss_segment: None,
            });
        bosses.chain(enemies).collect()
    }

    // bosses are listed before enemies on the same cell
    pub fn by_cell(&self) -> HashMap<IVec2, Vec<CombatTarget>> {
        let mut cells: HashMap<IVec2, Vec<CombatTarget>> = HashMap::new();
        for (entity, boss) in self.living_bosses() {
            for (index, segment) in boss.segments.iter().enumerate() {
                cells
                    .entry(segment.position)
                    .or_default()
                    .push(CombatTarget {
                        entity,
                        boss_segment: Some(index),
                    });
            }
        }
        for (entity, enemy) in self.living_enemies() {
            cells.entry(enemy.position).or_default().push(CombatTarget {
                entity,
                boss_segment: None,
            });
        }
        cells
    }
}

pub fn in_range(from: IVec2, to: IVec2, range: f32) -> bool {
    from.as_vec2().distance(to.as_vec2()) <= range
}
