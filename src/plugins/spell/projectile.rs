use bevy::prelude::*;

use super::impact::SpellImpactEvent;
use super::targeting::CombatTargets;
use crate::plugins::world::cleanup::Despawn;
use crate::resources::{AsciiGrid, CameraOffset};
use crate::spells::{Projectile, cell_at};

const OFFSCREEN_MARGIN: i32 = 10; // cells

// movement and hit detection happen together, so fast projectiles can't skip enemies
pub fn move_projectiles(
    mut commands: Commands,
    mut projectiles: Query<(Entity, &mut Projectile), Without<Despawn>>,
    targets: CombatTargets,
    mut impacts: EventWriter<SpellImpactEvent>,
    grid: Res<AsciiGrid>,
    camera_offset: Res<CameraOffset>,
    time: Res<Time>,
) {
    if projectiles.is_empty() {
        return;
    }
    let targets_by_cell = targets.by_cell();

    for (entity, mut projectile) in &mut projectiles {
        if projectile.lifetime.tick(time.delta()).finished() {
            commands.entity(entity).insert(Despawn);
            continue;
        }

        // a projectile whose target is gone continues to where it was last seen
        if let Some(position) = targets.position_of(projectile.target) {
            projectile.destination = position;
        }

        let path = projectile.advance(time.delta_secs());
        let hit = path.iter().find_map(|cell| {
            targets_by_cell
                .get(cell)?
                .iter()
                .find(|target| !projectile.already_hit.contains(&target.entity))
                .map(|target| (*cell, *target))
        });

        let finished = match hit {
            Some((cell, target)) => {
                impacts.write(SpellImpactEvent {
                    target: target.entity,
                    boss_segment: target.boss_segment,
                    position: cell,
                    on_hit: projectile.on_hit.clone(),
                    on_impact: std::mem::take(&mut projectile.on_impact),
                });
                projectile.already_hit.push(target.entity);
                !chain_to_next(&mut projectile, cell, &targets)
            }
            None => {
                let screen_cell = cell_at(projectile.position) - camera_offset.0;
                projectile.has_arrived() || is_offscreen(screen_cell, grid.grid_size)
            }
        };
        if finished {
            commands.entity(entity).insert(Despawn);
        }
    }
}

// aims at a new target from the cell that was hit, returns false if it can't
fn chain_to_next(projectile: &mut Projectile, cell: IVec2, targets: &CombatTargets) -> bool {
    if projectile.propagation.chains == 0 {
        return false;
    }
    let range = projectile.propagation.chain_range;
    let Some((target, destination)) = targets.nearest_within(cell, range, &projectile.already_hit)
    else {
        return false;
    };

    projectile.propagation.chains -= 1;
    projectile.position = cell.as_vec2();
    projectile.target = target;
    projectile.destination = destination;
    true
}

fn is_offscreen(cell: IVec2, grid_size: UVec2) -> bool {
    let min = IVec2::splat(-OFFSCREEN_MARGIN);
    let max = grid_size.as_ivec2() + OFFSCREEN_MARGIN;
    cell.cmplt(min).any() || cell.cmpgt(max).any()
}
