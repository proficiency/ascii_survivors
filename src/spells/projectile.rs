use bevy::prelude::*;

use super::definition::{GroundEffect, HitEffect, Propagation};

// marks anything created by a spell, so level changes can clean it up
#[derive(Component, Debug, Default)]
pub struct SpellEntity;

#[derive(Component, Debug)]
#[require(SpellEntity)]
pub struct Projectile {
    pub position: Vec2, // in cells, whole numbers are cell centers
    pub speed: f32,     // cells per second
    pub lifetime: Timer,
    pub target: Entity,
    pub destination: IVec2, // where the target was last seen
    pub on_hit: Vec<HitEffect>,
    pub on_impact: Vec<GroundEffect>, // emptied by the first hit
    pub propagation: Propagation,     // chains remaining
    pub already_hit: Vec<Entity>,
}

impl Projectile {
    // moves towards the destination and returns every cell crossed, in order
    pub fn advance(&mut self, seconds: f32) -> Vec<IVec2> {
        let start = self.position;
        self.position = start.move_towards(self.destination.as_vec2(), self.speed * seconds);
        cells_crossed(start, self.position)
    }

    pub fn has_arrived(&self) -> bool {
        self.position == self.destination.as_vec2()
    }
}

// includes the first and last cell
pub fn cells_crossed(from: Vec2, to: Vec2) -> Vec<IVec2> {
    // steps are at most one cell long on each axis, so no cell is skipped
    let steps = (to - from).abs().max_element().ceil().max(1.0) as u32;
    let mut cells: Vec<IVec2> = (0..=steps)
        .map(|step| cell_at(from.lerp(to, step as f32 / steps as f32)))
        .collect();
    cells.dedup();
    cells
}

// unlike `round`, this treats positive and negative halves the same way
pub fn cell_at(position: Vec2) -> IVec2 {
    (position + 0.5).floor().as_ivec2()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossed_cells_have_no_gaps() {
        let paths = [
            (Vec2::ZERO, Vec2::new(20.0, 7.0)),
            (Vec2::new(-3.5, 0.5), Vec2::new(3.5, -0.5)),
            (Vec2::new(4.3, 9.9), Vec2::new(-12.7, -30.2)),
        ];
        for (from, to) in paths {
            let cells = cells_crossed(from, to);
            assert_eq!(cells.first(), Some(&cell_at(from)));
            assert_eq!(cells.last(), Some(&cell_at(to)));
            for pair in cells.windows(2) {
                let step = (pair[1] - pair[0]).abs();
                assert!(step.max_element() == 1, "gap in {cells:?}");
            }
        }
    }

    #[test]
    fn standing_still_stays_on_one_cell() {
        assert_eq!(cells_crossed(Vec2::ONE, Vec2::ONE), [IVec2::ONE]);
    }
}
