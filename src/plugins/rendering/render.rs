use crate::{
    effects::StatusEffect,
    maps::*,
    objects::*,
    plugins::spell::render::{draw_bolts, draw_projectiles, draw_spell_areas},
    resources::*,
    spells::Arcanum,
};
use bevy::{
    ecs::{schedule::ScheduleConfigs, system::ScheduleSystem},
    prelude::*,
};

// contains every system that draws the game world and hud to the frame
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SceneDrawSet;

pub fn scene_draw_systems() -> ScheduleConfigs<ScheduleSystem> {
    (
        draw_background,
        draw_pickups,
        draw_spell_areas,
        draw_enemies,
        draw_bolts,
        draw_projectiles,
        draw_player,
        draw_world_objects,
        draw_hud,
    )
        .chain()
        .in_set(SceneDrawSet)
}

pub fn world_to_screen(world_position: IVec2, terminal_size: UVec2) -> IVec2 {
    IVec2::new(
        world_position.x,
        terminal_size[1] as i32 - 1 - world_position.y,
    )
}

pub struct ResourceBarConfig<'a> {
    pub resource_name: &'a str,
    pub filled_char: char,
    pub bar_length: usize,
    pub current_value: usize,
    pub max_value: usize,
    pub bar_color: Color,
    pub bar_x_position: usize,
    pub bar_y_position: usize,
}

pub fn draw_resource_bar(frame: &mut AsciiFrame, config: ResourceBarConfig) {
    let resource_ratio = if config.max_value > 0 {
        config.current_value as f32 / config.max_value as f32
    } else {
        0.0
    };
    let filled_length = (resource_ratio * config.bar_length as f32) as usize;

    let formatted_resource_name = format!("{}:", config.resource_name);
    let formatted_name_length = formatted_resource_name.len();
    let formatted_bar_position = config.bar_x_position + formatted_name_length;
    if config.bar_length + formatted_bar_position <= frame.size.x as usize {
        frame.put_string(
            IVec2::new(config.bar_x_position as i32, config.bar_y_position as i32),
            formatted_resource_name.as_str(),
            Color::WHITE,
            Color::NONE,
        );
        for i in 0..config.bar_length {
            if i < filled_length {
                frame.put_char(
                    IVec2::new(
                        (formatted_bar_position + i) as i32,
                        config.bar_y_position as i32,
                    ),
                    config.filled_char,
                    config.bar_color,
                    Color::NONE,
                );
            }
        }
    }
}

pub fn draw_survival_timer(frame: &mut AsciiFrame, seconds_survived: f32, ruleset: &Ruleset) {
    let timer_text = if seconds_survived >= ruleset.portal_spawn_time {
        "Portal Available".to_string()
    } else {
        format!("Time: {:.1}s", seconds_survived)
    };
    let text_length = timer_text.len() as i32;
    let terminal_width = frame.size.x as i32;
    let x_position = (terminal_width - text_length) / 2;
    let x_position = std::cmp::max(0, x_position) as i32;

    frame.put_string(
        IVec2::new(x_position, 0),
        timer_text.as_str(),
        Color::linear_rgba(1.0, 1.0, 1.0, 1.0),
        Color::NONE,
    );
}

fn draw_map(frame: &mut AsciiFrame, map: &Map, camera_offset: IVec2, terminal_size: UVec2) {
    for x in 0..map.width {
        for y in 0..map.height {
            let world_position = IVec2::new(x as i32, y as i32) - camera_offset;
            let draw_position = world_to_screen(world_position, terminal_size);

            if frame.contains(draw_position)
                && let Some(tile) = map.get_tile(x as i32, y as i32)
                && tile.explored
            {
                frame.put_char(
                    draw_position,
                    tile.tile_type.to_char(),
                    tile.tile_type.to_color(),
                    tile.tile_type.to_bg_color(),
                );
            }
        }
    }
}

pub fn draw_glyph(
    frame: &mut AsciiFrame,
    camera_offset: &CameraOffset,
    position: IVec2,
    character: char,
    color: Color,
) {
    let draw_position = world_to_screen(position - camera_offset.0, frame.size);
    frame.put_char(draw_position, character, color, Color::NONE);
}

fn draw_background(
    mut frame: ResMut<AsciiFrame>,
    camera_offset: Res<CameraOffset>,
    map: Option<Res<Map>>,
) {
    frame.clear();

    if let Some(map) = map {
        let terminal_size = frame.size;
        draw_map(&mut frame, &map, camera_offset.0, terminal_size);
    }
}

fn draw_pickups(
    mut frame: ResMut<AsciiFrame>,
    camera_offset: Res<CameraOffset>,
    orb_query: Query<&Orb>,
    upgrade_orb_query: Query<&UpgradeOrb>,
) {
    for orb in orb_query.iter() {
        let color = Color::linear_rgb(0.8, 0.2, 0.8);
        draw_glyph(&mut frame, &camera_offset, orb.position, 'o', color);
    }

    for orb in upgrade_orb_query.iter() {
        let color = Color::linear_rgb(1.0, 0.85, 0.0);
        draw_glyph(&mut frame, &camera_offset, orb.position, 'O', color);
    }
}

fn draw_enemies(
    mut frame: ResMut<AsciiFrame>,
    camera_offset: Res<CameraOffset>,
    enemy_query: Query<&Enemy>,
    boss_query: Query<&Boss>,
) {
    for enemy in enemy_query.iter() {
        let color = Color::linear_rgb(1.0, 1.0, 1.0);
        draw_glyph(&mut frame, &camera_offset, enemy.position, 'd', color);
    }

    for segment in boss_query.iter().flat_map(|boss| &boss.segments) {
        draw_glyph(
            &mut frame,
            &camera_offset,
            segment.position,
            segment.character,
            segment.color,
        );
    }
}

fn draw_player(
    mut frame: ResMut<AsciiFrame>,
    camera_offset: Res<CameraOffset>,
    player_query: Query<(&GridPosition, Option<&StatusEffect>), With<PlayerTag>>,
) {
    if let Ok((position, status_effect)) = player_query.single() {
        let color = status_effect.map_or(Color::linear_rgb(1.0, 1.0, 1.0), |effect| effect.color);
        draw_glyph(&mut frame, &camera_offset, position.world, '@', color);
    }
}

fn draw_world_objects(
    mut frame: ResMut<AsciiFrame>,
    camera_offset: Res<CameraOffset>,
    portal_query: Query<&Portal>,
    campfire_query: Query<&Campfire>,
    ember_query: Query<&Ember>,
    shop_npc_query: Query<&ShopNpc>,
) {
    for portal in portal_query.iter() {
        let color = Color::linear_rgb(0.0, 1.0, 1.0);
        draw_glyph(&mut frame, &camera_offset, portal.position, 'P', color);
    }

    for campfire in campfire_query.iter() {
        // the wood sits one cell below the flame
        let wood_position = campfire.position - IVec2::Y;
        let wood_color = Color::linear_rgb(0.5, 0.25, 0.0);
        draw_glyph(&mut frame, &camera_offset, wood_position, '=', wood_color);

        let (character, color) = campfire.get_current_visual();
        draw_glyph(
            &mut frame,
            &camera_offset,
            campfire.position,
            character,
            color,
        );
    }

    for ember in ember_query.iter() {
        let color = Color::linear_rgb(1.0, 0.5, 0.0);
        draw_glyph(&mut frame, &camera_offset, ember.position, '.', color);
    }

    for shop_npc in shop_npc_query.iter() {
        let color = Color::linear_rgb(0.0, 1.0, 1.0);
        draw_glyph(&mut frame, &camera_offset, shop_npc.position, 'S', color);
    }
}

fn draw_hud(
    mut frame: ResMut<AsciiFrame>,
    player_query: Query<(&Health, &Experience, &Arcanum), With<PlayerTag>>,
    survival_timer: Res<SurvivalTimer>,
    ruleset: Res<Ruleset>,
    level: Res<Level>,
) {
    if let Ok((health, xp, arcanum)) = player_query.single() {
        let height = frame.size.y as i32;
        let base_y = (height - 3).max(0) as usize;
        // 1 bar char per 5 hp/mana/xp, clamped to fit on screen
        let max_bar_len = (frame.size.x as usize).saturating_sub(15);
        let health_bar_len = (health.max as usize / 5).clamp(20, max_bar_len);
        let mana_bar_len = (arcanum.max_mana as usize / 5).clamp(20, max_bar_len);
        let xp_bar_len = (xp.to_next as usize / 5).clamp(20, max_bar_len);

        draw_resource_bar(
            &mut frame,
            ResourceBarConfig {
                resource_name: "Health",
                filled_char: '#',
                bar_length: health_bar_len,
                current_value: health.current as usize,
                max_value: health.max as usize,
                bar_color: Color::linear_rgba(0.0, 1.0, 0.1, 1.0),
                bar_x_position: 0,
                bar_y_position: base_y,
            },
        );
        draw_resource_bar(
            &mut frame,
            ResourceBarConfig {
                resource_name: "Mana",
                filled_char: '#',
                bar_length: mana_bar_len,
                current_value: arcanum.mana as usize,
                max_value: arcanum.max_mana as usize,
                bar_color: Color::linear_rgba(0.15, 0.45, 1.0, 1.0),
                bar_x_position: 0,
                bar_y_position: base_y + 1,
            },
        );
        draw_resource_bar(
            &mut frame,
            ResourceBarConfig {
                resource_name: &format!("XP (Lvl {})", xp.level),
                filled_char: '#',
                bar_length: xp_bar_len,
                current_value: xp.current as usize,
                max_value: xp.to_next as usize,
                bar_color: Color::linear_rgba(0.1, 0.25, 1.0, 1.0),
                bar_x_position: 0,
                bar_y_position: base_y + 2,
            },
        );
    }

    if matches!(*level, Level::Survival) {
        draw_survival_timer(&mut frame, survival_timer.0.elapsed_secs(), &ruleset);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spells::{
        ActiveArea, AreaStyle, GroundEffect, Projectile, Propagation, SpellId, SpellPresentation,
    };

    const SIZE: UVec2 = UVec2::new(60, 40);

    fn render_app() -> App {
        let mut app = App::new();
        app.insert_resource(AsciiFrame::new(SIZE))
            .init_resource::<CameraOffset>()
            .init_resource::<SurvivalTimer>()
            .init_resource::<Ruleset>()
            .init_resource::<Level>()
            .add_systems(Update, scene_draw_systems());
        app
    }

    fn character_at(app: &App, position: IVec2) -> char {
        let screen = world_to_screen(position, SIZE);
        let frame = app.world().resource::<AsciiFrame>();
        frame
            .cell_at(screen.x as u32, screen.y as u32)
            .expect("position should be on screen")
            .ch
    }

    fn projectile(position: IVec2) -> (Projectile, SpellPresentation) {
        let projectile = Projectile {
            position: position.as_vec2(),
            speed: 0.0,
            lifetime: Timer::default(),
            target: Entity::PLACEHOLDER,
            destination: position,
            on_hit: vec![],
            on_impact: vec![],
            propagation: Propagation {
                chains: 0,
                chain_range: 0.0,
            },
            already_hit: vec![],
        };
        (projectile, SpellId::MagicMissile.definition().presentation)
    }

    #[test]
    fn later_layers_cover_earlier_ones() {
        let mut app = render_app();
        let cells: [IVec2; 5] = std::array::from_fn(|i| IVec2::new(10 + i as i32 * 5, 20));

        // spawned top layer first, so spawn order can't produce the right result
        let world = app.world_mut();
        world.spawn(Portal::new(cells[4]));
        world.spawn(PlayerBundle::at_screen(cells[3], cells[3]));
        world.spawn_batch(
            cells[2..]
                .iter()
                .map(|cell| projectile(*cell))
                .collect::<Vec<_>>(),
        );
        world.spawn_batch(
            cells[1..]
                .iter()
                .map(|cell| Enemy::new(*cell))
                .collect::<Vec<_>>(),
        );
        world.spawn_batch(cells.map(|cell| Orb::new(cell, 1)));
        app.update();

        assert_eq!(
            cells.map(|cell| character_at(&app, cell)),
            ['o', 'd', '*', '@', 'P']
        );
    }

    #[test]
    fn hud_covers_the_world() {
        let mut app = render_app();
        let health_label = IVec2::new(0, 2);
        app.world_mut()
            .spawn(PlayerBundle::at_screen(IVec2::splat(20), IVec2::splat(20)));
        app.world_mut().spawn(Enemy::new(health_label));
        app.update();

        assert_eq!(character_at(&app, health_label), 'H');
    }

    #[test]
    fn explosions_never_hide_enemies() {
        for style in [AreaStyle::Ring, AreaStyle::Glow] {
            let mut app = render_app();
            let center = IVec2::splat(20);
            let beside = center + IVec2::X;
            let GroundEffect::SpawnArea(mut area) =
                SpellId::Fireball.definition().on_impact.remove(0);
            area.style = style;
            app.world_mut().spawn(ActiveArea::new(center, area));
            app.world_mut()
                .spawn_batch([Enemy::new(center), Enemy::new(beside)]);
            app.world_mut().spawn(Orb::new(center - IVec2::X, 1));
            app.update();

            assert_eq!(character_at(&app, center), 'd');
            assert_eq!(character_at(&app, beside), 'd');
            let screen = world_to_screen(center, SIZE);
            let frame = app.world().resource::<AsciiFrame>();
            let background = frame.cell_at(screen.x as u32, screen.y as u32).unwrap().bg;
            // only the glow changes the background, and it shows behind the enemy
            assert_eq!(background != Color::BLACK, style == AreaStyle::Glow);
        }
    }
}
