use crate::events::*;
use crate::objects::{Boss, Enemy, GridPosition, Orb, PlayerTag, UpgradeOrb};
use crate::plugins::audio::*;
use crate::plugins::world::cleanup::Despawn;
use crate::resources::AsciiGrid;
use crate::resources::CameraOffset;
use crate::resources::kill_count::KillCount;
use crate::resources::scene_lock::SceneLock;
use crate::resources::timers::ProjectileCooldownTimer;
use bevy::prelude::*;
use std::collections::{HashMap, HashSet};

#[derive(Component)]
pub struct Projectile {
    pub position: IVec2,
    pub target: Option<Entity>,
    pub target_last_position: Option<IVec2>,
    pub damage: f32,
    pub speed: f32,
    pub lifetime: f32,
    pub remainder: Vec2, // residual movement remainder between frames
}

#[derive(Component)]
pub struct Fireball;

#[allow(clippy::too_many_arguments)]
pub fn auto_cast(
    mut commands: Commands,
    player_query: Query<&GridPosition, With<PlayerTag>>,
    enemy_query: Query<(Entity, &Enemy)>,
    boss_query: Query<(Entity, &Boss)>,
    time: Res<Time>,
    mut timer: ResMut<ProjectileCooldownTimer>,
    mut audio_events: EventWriter<AudioEvent>,
    _scene_lock: Res<SceneLock>,
    modifiers: Res<crate::upgrades::PlayerModifiers>,
) {
    timer.0.tick(time.delta());

    if timer.0.finished()
        && let Ok(player_pos) = player_query.single()
    {
        // auto_cast always fires 3 base projectiles, distributed across nearest targets
        let target_count = (modifiers.get_total_projectiles(crate::spells::SpellType::MagicMissile)
            as usize)
            .max(3);
        let targets = crate::plugins::player::spell_casting::find_nearest_targets(
            player_pos.world,
            &enemy_query,
            &boss_query,
            target_count,
        );

        if targets.is_empty() {
            return;
        }

        let player_position = player_pos.world;
        let offsets = crate::spells::arcanum::spread_offsets(3);
        for (i, offset) in offsets.iter().enumerate() {
            let target = targets[i % targets.len()];
            commands.spawn((Projectile {
                position: player_position + *offset,
                target: Some(target),
                target_last_position: None,
                damage: 25.0,
                speed: 85.0,
                lifetime: 3.0,
                remainder: Vec2::ZERO,
            },));
        }

        audio_events.write(AudioEvent {
            channel: AudioChannelType::Sfx,
            command: AudioCommand::Play {
                audio: "sfx/25_Wind_01.wav",
                looped: false,
                volume: Some(0.25),
            },
        });

        timer.0.reset();
    }
}

#[allow(clippy::too_many_arguments)]
pub fn process_projectiles(
    mut commands: Commands,
    mut projectile_query: Query<(Entity, &mut Projectile), Without<Fireball>>,
    enemy_query: Query<&Enemy>,
    boss_query: Query<&Boss>,
    grid: Res<AsciiGrid>,
    camera_offset: Res<CameraOffset>,
    time: Res<Time>,
    _scene_lock: Res<SceneLock>,
) {
    let terminal_size = grid.grid_size;

    for (entity, mut projectile) in projectile_query.iter_mut() {
        projectile.lifetime -= time.delta_secs();
        if projectile.lifetime <= 0.0 {
            commands.entity(entity).insert(Despawn);
            continue;
        }

        let speed = projectile.speed * time.delta_secs();
        let mut target_exists = false;

        if let Some(target_entity) = projectile.target {
            if let Ok(target_enemy) = enemy_query.get(target_entity) {
                projectile.target_last_position = Some(target_enemy.position);

                let direction = (target_enemy.position - projectile.position)
                    .as_vec2()
                    .normalize_or_zero();

                target_exists = true;
                let step: IVec2 = projectile.take_whole_cells(direction * speed);
                projectile.position += step;
            }
            // we can't find an enemy, but are there any bosses?
            else if let Ok(target_boss) = boss_query.get(target_entity) {
                projectile.target_last_position = Some(target_boss.get_head_position());

                let direction = (target_boss.get_head_position() - projectile.position)
                    .as_vec2()
                    .normalize_or_zero();

                target_exists = true;
                let step: IVec2 = projectile.take_whole_cells(direction * speed);
                projectile.position += step;
            }

            if projectile.target_last_position.is_some() {
                let last_position = projectile.target_last_position.unwrap();
                let direction = (last_position - projectile.position)
                    .as_vec2()
                    .normalize_or_zero();

                let step: IVec2 = projectile
                    .take_whole_cells(direction * speed)
                    .clamp(IVec2::new(-1, -1), IVec2::new(1, 1));
                projectile.position += step;

                target_exists = projectile.position != last_position;
            }
        }

        if !target_exists {
            commands.entity(entity).insert(Despawn);
            continue;
        }

        let draw_position = projectile.position - camera_offset.0;
        if draw_position.x < 0
            || draw_position.x >= terminal_size.x as i32
            || draw_position.y < 0
            || draw_position.y >= terminal_size.y as i32
        {
            // despawn
            commands.entity(entity).insert(Despawn);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn process_fireballs(
    mut commands: Commands,
    mut fireball_query: Query<(Entity, &mut Projectile, &Fireball)>,
    enemy_query: Query<&Enemy>,
    boss_query: Query<&Boss>,
    grid: Res<AsciiGrid>,
    camera_offset: Res<CameraOffset>,
    time: Res<Time>,
    _scene_lock: Res<SceneLock>,
) {
    let terminal_size = grid.grid_size;

    for (entity, mut fireball, _fireball_marker) in fireball_query.iter_mut() {
        fireball.lifetime -= time.delta_secs();

        if fireball.lifetime <= 0.0 {
            commands.entity(entity).insert(Despawn);
            continue;
        }

        let speed = fireball.speed * time.delta_secs();
        let mut target_exists = false;
        let mut target_position = None;

        if let Some(target_entity) = fireball.target {
            if let Ok(target_enemy) = enemy_query.get(target_entity) {
                target_position = Some(target_enemy.position);
                target_exists = true;
            } else if let Ok(target_boss) = boss_query.get(target_entity) {
                target_position = Some(target_boss.get_head_position());
                target_exists = true;
            } else if let Some(last_position) = fireball.target_last_position {
                target_position = Some(last_position);
            }
        }

        if let Some(target_pos) = target_position {
            fireball.target_last_position = Some(target_pos);

            let direction = (target_pos - fireball.position).as_vec2();
            let distance = direction.length();

            if distance <= speed {
                fireball.position = target_pos;
                commands.entity(entity).insert(Despawn);
                continue;
            } else {
                let move_vector = direction.normalize_or_zero() * speed;
                let step: IVec2 = fireball.take_whole_cells(move_vector);
                fireball.position += step;
                target_exists = true;
            }
        }

        if !target_exists {
            commands.entity(entity).insert(Despawn);
            continue;
        }

        let draw_position = fireball.position - camera_offset.0;
        if draw_position.x < -10
            || draw_position.x > terminal_size.x as i32 + 10
            || draw_position.y < -10
            || draw_position.y > terminal_size.y as i32 + 10
        {
            // despawn
            commands.entity(entity).insert(Despawn);
        }
    }
}

pub fn process_collisions(
    mut commands: Commands,
    projectile_query: Query<(Entity, &Projectile)>,
    mut enemy_query: Query<(Entity, &mut Enemy), Without<Despawn>>,
    mut boss_query: Query<(Entity, &mut Boss), Without<Despawn>>,
    mut kill_count: ResMut<KillCount>,
    _scene_lock: Res<SceneLock>,
) {
    // todo: currently only checking projectiles against enemies
    let mut projectiles_by_pos: HashMap<IVec2, Vec<(Entity, f32)>> = HashMap::new();
    for (projectile_entity, projectile) in projectile_query.iter() {
        projectiles_by_pos
            .entry(projectile.position)
            .or_default()
            .push((projectile_entity, projectile.damage));
    }

    for (enemy_entity, mut enemy) in enemy_query.iter_mut() {
        let Some(projectiles) = projectiles_by_pos.get(&enemy.position) else {
            continue;
        };

        if enemy.health <= 0.0 {
            continue;
        }

        for (projectile_entity, damage) in projectiles {
            enemy.health -= *damage;
            commands.entity(*projectile_entity).insert(Despawn);
            if enemy.health <= 0.0 {
                commands.spawn(Orb::new(enemy.position, 10));
                commands.entity(enemy_entity).insert(Despawn);
                kill_count.enemies += 1;
                break;
            }
        }
    }

    let mut boss_used_projectiles: HashSet<Entity> = HashSet::new();
    for (boss_entity, mut boss) in boss_query.iter_mut() {
        let segment_count = boss.segments.len();
        for segment_index in 0..segment_count {
            let segment_position = boss.segments[segment_index].position;
            let Some(projectiles) = projectiles_by_pos.get(&segment_position) else {
                continue;
            };

            for (projectile_entity, damage) in projectiles {
                if boss_used_projectiles.contains(projectile_entity) {
                    continue;
                }

                let is_defeated = boss.take_damage(*damage, segment_index);
                boss_used_projectiles.insert(*projectile_entity);
                commands.entity(*projectile_entity).insert(Despawn);

                if is_defeated {
                    for segment in &boss.segments {
                        commands.spawn(Orb::new(segment.position, 50));
                    }
                    // bosses drop a rare upgrade orb
                    let head_pos = boss.get_head_position();
                    commands.spawn(UpgradeOrb::new(head_pos));
                    commands.entity(boss_entity).insert(Despawn);
                    kill_count.enemies += 1;
                }
            }
        }
    }
}

impl Projectile {
    // accumulates fractional/residual movement and returns the whole cells to move in each direction
    fn take_whole_cells(&mut self, delta: Vec2) -> IVec2 {
        self.remainder += delta;
        let movement: IVec2 = self.remainder.as_ivec2();
        self.remainder -= movement.as_vec2();
        movement
    }
}
