use bevy::prelude::*;

use super::definition::SpellArea;
use super::projectile::SpellEntity;

// an area in the world
#[derive(Component, Debug)]
#[require(SpellEntity)]
pub struct ActiveArea {
    pub center: IVec2,
    pub area: SpellArea,
    pub lifetime: Timer,
    pub has_hit: bool,
}

impl ActiveArea {
    pub fn new(center: IVec2, area: SpellArea) -> Self {
        let lifetime = Timer::from_seconds(area.duration, TimerMode::Once);
        Self {
            center,
            area,
            lifetime,
            has_hit: false,
        }
    }

    // every cell inside the area, and its distance from the center
    pub fn cells(&self) -> Vec<(IVec2, f32)> {
        let reach = self.area.radius.floor() as i32;
        let mut cells = Vec::new();
        for x in -reach..=reach {
            for y in -reach..=reach {
                let offset = IVec2::new(x, y);
                let distance = offset.as_vec2().length();
                if distance <= self.area.radius {
                    cells.push((self.center + offset, distance));
                }
            }
        }
        cells
    }

    // the cells on the edge of a ring which slows down as it grows
    pub fn ring_cells(&self) -> Vec<IVec2> {
        let ring_radius = self.area.radius * self.lifetime.fraction().sqrt();
        self.cells()
            .into_iter()
            .filter(|(_, distance)| (distance - ring_radius).abs() <= 0.5)
            .map(|(cell, _)| cell)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spells::{GroundEffect, SpellId};

    #[test]
    fn ring_grows_from_the_center_to_the_edge() {
        let GroundEffect::SpawnArea(area) = SpellId::Fireball.definition().on_impact.remove(0);
        let mut active = ActiveArea::new(IVec2::splat(5), area);
        assert_eq!(active.ring_cells(), [IVec2::splat(5)]);

        let duration = active.lifetime.duration();
        active.lifetime.tick(duration);
        let ring = active.ring_cells();
        assert!(ring.contains(&IVec2::new(8, 5)));
        assert!(ring.contains(&IVec2::new(5, 2)));
        assert!(!ring.contains(&IVec2::new(6, 5)));
    }
}
