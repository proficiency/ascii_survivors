use bevy::prelude::*;

use super::projectile::{SpellEntity, cells_crossed};

const BOLT_LIFETIME: f32 = 0.35; // seconds
const BOLT_FLASHES: f32 = 2.0;
const BOLT_MIN_BRIGHTNESS: f32 = 0.25;

// a line drawn briefly between two points, purely visual
#[derive(Component, Debug)]
#[require(SpellEntity)]
pub struct Bolt {
    pub cells: Vec<(IVec2, char)>,
    pub lifetime: Timer,
}

impl Bolt {
    // starts beside `from` and ends on `to`, which is marked with `hit_character`
    pub fn new(from: IVec2, to: IVec2, hit_character: char) -> Self {
        let mut cells: Vec<(IVec2, char)> = cells_crossed(from.as_vec2(), to.as_vec2())
            .windows(2)
            .map(|pair| (pair[1], line_character(pair[1] - pair[0])))
            .collect();
        if let Some((_, character)) = cells.last_mut() {
            *character = hit_character;
        }
        Self {
            cells,
            lifetime: Timer::from_seconds(BOLT_LIFETIME, TimerMode::Once),
        }
    }

    // starts at full brightness, dims between flashes and ends dim
    pub fn brightness(&self) -> f32 {
        let half_waves = BOLT_FLASHES * 2.0 - 1.0;
        let angle = self.lifetime.fraction() * half_waves * std::f32::consts::PI;
        let wave = (angle.cos() + 1.0) / 2.0; // 0.0 to 1.0
        BOLT_MIN_BRIGHTNESS.lerp(1.0, wave)
    }
}

// world y points up, so moving up and right is a forward slash
fn line_character(step: IVec2) -> char {
    match (step.x, step.y) {
        (_, 0) => '-',
        (0, _) => '|',
        (x, y) if x == y => '/',
        _ => '\\',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(to: IVec2) -> String {
        let bolt = Bolt::new(IVec2::ZERO, to, '*');
        bolt.cells.iter().map(|(_, character)| character).collect()
    }

    #[test]
    fn bolt_characters_follow_its_direction() {
        assert_eq!(drawn(IVec2::new(4, 0)), "---*");
        assert_eq!(drawn(IVec2::new(0, -4)), "|||*");
        assert_eq!(drawn(IVec2::new(3, 3)), "//*");
        assert_eq!(drawn(IVec2::new(3, -3)), "\\\\*");
        assert_eq!(drawn(IVec2::ZERO), "");
    }

    #[test]
    fn bolt_flashes_and_ends_dim() {
        let mut bolt = Bolt::new(IVec2::ZERO, IVec2::X, '*');
        let third = std::time::Duration::from_secs_f32(BOLT_LIFETIME / 3.0);
        for expected in [1.0, BOLT_MIN_BRIGHTNESS, 1.0, BOLT_MIN_BRIGHTNESS] {
            assert!((bolt.brightness() - expected).abs() < 0.01);
            bolt.lifetime.tick(third);
        }
    }
}
