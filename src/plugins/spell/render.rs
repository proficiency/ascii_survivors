use bevy::{color::Mix, prelude::*};

use crate::plugins::rendering::{draw_glyph, world_to_screen};
use crate::plugins::world::cleanup::Despawn;
use crate::resources::{AsciiFrame, CameraOffset};
use crate::spells::{ActiveArea, AreaStyle, Bolt, Projectile, SpellPresentation, cell_at};

// ordered with the other layers by `scene_draw_systems`
pub fn draw_projectiles(
    mut frame: ResMut<AsciiFrame>,
    camera_offset: Res<CameraOffset>,
    projectiles: Query<(&Projectile, &SpellPresentation)>,
) {
    for (projectile, presentation) in &projectiles {
        draw_glyph(
            &mut frame,
            &camera_offset,
            cell_at(projectile.position),
            presentation.character,
            presentation.color,
        );
    }
}

const GLOW_STRENGTH: f32 = 0.8;

// drawn beneath enemies, so explosions don't hide them
pub fn draw_spell_areas(
    mut frame: ResMut<AsciiFrame>,
    camera_offset: Res<CameraOffset>,
    areas: Query<&ActiveArea>,
) {
    for active in &areas {
        let area = &active.area;
        let remaining = active.lifetime.fraction_remaining();
        match area.style {
            AreaStyle::Ring => {
                let color = scale_brightness(area.presentation.color, 0.2 + 0.8 * remaining);
                for cell in active.ring_cells() {
                    draw_glyph(
                        &mut frame,
                        &camera_offset,
                        cell,
                        area.presentation.character,
                        color,
                    );
                }
            }
            AreaStyle::Glow => {
                for (cell, distance) in active.cells() {
                    let falloff = 1.0 - 0.6 * distance / area.radius;
                    let strength = GLOW_STRENGTH * remaining * falloff;
                    tint_background(
                        &mut frame,
                        &camera_offset,
                        cell,
                        area.presentation.color,
                        strength,
                    );
                }
            }
        }
    }
}

fn tint_background(
    frame: &mut AsciiFrame,
    camera_offset: &CameraOffset,
    position: IVec2,
    color: Color,
    strength: f32,
) {
    let screen = world_to_screen(position - camera_offset.0, frame.size);
    if frame.contains(screen)
        && let Some(mut cell) = frame.cell_at(screen.x as u32, screen.y as u32)
    {
        cell.bg = cell.bg.mix(&color, strength);
        frame.put_cell(screen.x, screen.y, cell);
    }
}

fn scale_brightness(color: Color, brightness: f32) -> Color {
    let linear = color.to_linear();
    Color::from((linear * brightness).with_alpha(linear.alpha))
}

pub fn draw_bolts(
    mut frame: ResMut<AsciiFrame>,
    camera_offset: Res<CameraOffset>,
    bolts: Query<(&Bolt, &SpellPresentation)>,
) {
    for (bolt, presentation) in &bolts {
        let color = scale_brightness(presentation.color, bolt.brightness());
        for (cell, character) in &bolt.cells {
            draw_glyph(&mut frame, &camera_offset, *cell, *character, color);
        }
    }
}

pub fn expire_bolts(
    mut commands: Commands,
    mut bolts: Query<(Entity, &mut Bolt), Without<Despawn>>,
    time: Res<Time>,
) {
    for (entity, mut bolt) in &mut bolts {
        if bolt.lifetime.tick(time.delta()).finished() {
            commands.entity(entity).insert(Despawn);
        }
    }
}
