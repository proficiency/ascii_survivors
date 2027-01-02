use bevy::ecs::{schedule::ScheduleConfigs, system::ScheduleSystem};
use bevy::prelude::*;

use super::area::update_areas;
use super::casting::cast_spells;
use super::death::process_deaths;
use super::impact::apply_spell_impacts;
use super::projectile::move_projectiles;
use super::render::expire_bolts;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SpellSet;

// ordered/chained so a hit is handled entirely on the frame it happens
pub fn spell_systems() -> ScheduleConfigs<ScheduleSystem> {
    (
        expire_bolts,
        cast_spells,
        move_projectiles,
        update_areas,
        apply_spell_impacts,
        process_deaths,
    )
        .chain()
        .in_set(SpellSet)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    use crate::events::*;
    use crate::objects::{Boss, BossType, Enemy, GridPosition, Orb, PlayerTag, UpgradeOrb};
    use crate::plugins::audio::*;
    use crate::plugins::spell::impact::SpellImpactEvent;
    use crate::plugins::world::cleanup::Despawn;
    use crate::resources::scene_lock::SceneLock;
    use crate::resources::{AsciiGrid, CameraOffset, KillCount};
    use crate::spells::*;
    use crate::upgrades::*;

    const FRAME: f32 = 0.01;

    // the player stands at the origin, in the middle of the screen
    fn test_app(spells: &[SpellId]) -> App {
        let mut app = App::new();
        app.insert_resource(AsciiGrid {
            cell_size: Vec2::ONE,
            grid_size: UVec2::new(100, 60),
        })
        .insert_resource(CameraOffset(IVec2::new(-50, -30)))
        .init_resource::<Time>()
        .init_resource::<KillCount>()
        .add_event::<AudioEvent>()
        .add_event::<SpellImpactEvent>()
        .add_systems(Update, spell_systems());

        let mut arcanum = Arcanum::default();
        for id in spells {
            arcanum.learn_spell(*id);
        }
        app.world_mut().spawn((
            PlayerTag,
            GridPosition::new(IVec2::ZERO),
            arcanum,
            PlayerUpgrades::default(),
        ));
        app
    }

    fn run(app: &mut App, seconds: f32) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(seconds));
        app.update();
    }

    fn player<T: Component<Mutability = bevy::ecs::component::Mutable>>(
        app: &mut App,
    ) -> Mut<'_, T> {
        app.world_mut()
            .query_filtered::<&mut T, With<PlayerTag>>()
            .single_mut(app.world_mut())
            .unwrap()
    }

    fn count<T: Component>(app: &mut App) -> usize {
        app.world_mut().query::<&T>().iter(app.world()).count()
    }

    fn spawn_enemy(app: &mut App, x: i32, y: i32) -> Entity {
        app.world_mut().spawn(Enemy::new(IVec2::new(x, y))).id()
    }

    fn enemy_health(app: &App, enemy: Entity) -> f32 {
        app.world().get::<Enemy>(enemy).unwrap().health
    }

    // flies from the origin and deals 25 damage
    fn spawn_projectile(app: &mut App, target: Entity, destination: IVec2, speed: f32) -> Entity {
        app.world_mut()
            .spawn(Projectile {
                position: Vec2::ZERO,
                speed,
                lifetime: Timer::from_seconds(3.0, TimerMode::Once),
                target,
                destination,
                on_hit: SpellId::Fireball.definition().on_hit,
                on_impact: vec![],
                propagation: Propagation {
                    chains: 0,
                    chain_range: 12.0,
                },
                already_hit: vec![],
            })
            .id()
    }

    #[test]
    fn casting_waits_for_mana() {
        let mut app = test_app(&[SpellId::Fireball]);
        spawn_enemy(&mut app, 20, 0);
        player::<Arcanum>(&mut app).mana = 19.0;
        run(&mut app, 1.2);
        assert_eq!(count::<Projectile>(&mut app), 0);
        assert_eq!(player::<Arcanum>(&mut app).mana, 19.0);

        player::<Arcanum>(&mut app).mana = 100.0;
        run(&mut app, FRAME);
        assert_eq!(count::<Projectile>(&mut app), 1);
        assert_eq!(player::<Arcanum>(&mut app).mana, 80.0);
    }

    #[test]
    fn casting_waits_for_a_target() {
        let mut app = test_app(&[SpellId::Fireball]);
        run(&mut app, 1.2);
        assert_eq!(player::<Arcanum>(&mut app).mana, 100.0);
        assert_eq!(app.world().resource::<Events<AudioEvent>>().len(), 0);

        spawn_enemy(&mut app, 20, 0);
        run(&mut app, FRAME);
        assert_eq!(count::<Projectile>(&mut app), 1);
        assert_eq!(app.world().resource::<Events<AudioEvent>>().len(), 1);
    }

    #[test]
    fn cooldown_restarts_after_casting() {
        let mut app = test_app(&[SpellId::Fireball]);
        spawn_enemy(&mut app, 45, 0);
        run(&mut app, 1.2 - FRAME);
        assert_eq!(count::<Projectile>(&mut app), 0);
        run(&mut app, FRAME * 2.0);
        assert_eq!(count::<Projectile>(&mut app), 1);
        run(&mut app, FRAME);
        assert_eq!(count::<Projectile>(&mut app), 1);
    }

    #[test]
    fn spells_fire_while_a_portal_is_open() {
        let mut app = test_app(&[SpellId::Fireball, SpellId::MagicMissile]);
        app.insert_resource(SceneLock(true));
        spawn_enemy(&mut app, 45, 0);
        run(&mut app, 2.0);
        // one fireball and three missiles
        assert_eq!(count::<Projectile>(&mut app), 4);
    }

    #[test]
    fn acquired_upgrades_change_the_cast() {
        let mut app = test_app(&[SpellId::Fireball]);
        spawn_enemy(&mut app, 45, 0);
        let modify = |change| {
            UpgradeEffect::ModifySpell(SpellModifier {
                spell: Some(SpellId::Fireball),
                change,
            })
        };
        player::<PlayerUpgrades>(&mut app)
            .acquired
            .push(AcquiredUpgrade {
                upgrade: Upgrade {
                    id: "test",
                    name: "test",
                    description: "",
                    rarity: UpgradeRarity::Common,
                    effects: vec![
                        modify(SpellChange::ExtraProjectiles(1)),
                        modify(SpellChange::DamageMultiplier(2.0)),
                        modify(SpellChange::CooldownMultiplier(0.5)),
                    ],
                    weight: 1.0,
                    max_stacks: 2,
                },
                stacks: 2,
            });
        // cast on a short frame, so the projectiles are still in flight
        run(&mut app, 1.2 - FRAME);
        run(&mut app, FRAME * 2.0);

        let mut projectiles = app.world_mut().query::<&Projectile>();
        assert_eq!(projectiles.iter(app.world()).count(), 3);
        for projectile in projectiles.iter(app.world()) {
            let HitEffect::Damage { amount, .. } = projectile.on_hit[0];
            assert_eq!(amount, 100.0);
        }
        let cooldown = player::<Arcanum>(&mut app).known_spells[0]
            .cooldown
            .duration();
        assert!((cooldown.as_secs_f32() - 0.3).abs() < 0.001);
    }

    #[test]
    fn projectiles_spread_across_nearest_targets() {
        let mut app = test_app(&[SpellId::MagicMissile]);
        let far = spawn_enemy(&mut app, 40, 0);
        let near = spawn_enemy(&mut app, 0, 20);
        let boss = app
            .world_mut()
            .spawn(Boss::new(IVec2::new(-45, 0), BossType::Snake))
            .id();
        run(&mut app, 2.0 - FRAME);
        let excluded = spawn_enemy(&mut app, 45, 0);
        run(&mut app, FRAME * 2.0);

        let mut query = app.world_mut().query::<&Projectile>();
        let targets: Vec<Entity> = query.iter(app.world()).map(|p| p.target).collect();
        assert_eq!(targets.len(), 3);
        for target in [boss, near, far] {
            assert!(targets.contains(&target));
        }
        assert!(!targets.contains(&excluded));
    }

    #[test]
    fn fast_projectile_hits_the_first_enemy_in_its_way() {
        let mut app = test_app(&[]);
        let blocker = spawn_enemy(&mut app, 5, 0);
        let target = spawn_enemy(&mut app, 20, 0);
        let projectile = spawn_projectile(&mut app, target, IVec2::new(20, 0), 1000.0);
        run(&mut app, 1.0);

        assert_eq!(enemy_health(&app, blocker), 25.0);
        assert_eq!(enemy_health(&app, target), 50.0);
        assert!(app.world().get::<Despawn>(projectile).is_some());
    }

    #[test]
    fn projectile_hits_one_enemy_per_cell() {
        let mut app = test_app(&[]);
        let enemies = [spawn_enemy(&mut app, 5, 0), spawn_enemy(&mut app, 5, 0)];
        spawn_projectile(&mut app, enemies[0], IVec2::new(5, 0), 1000.0);
        run(&mut app, 1.0);

        let total: f32 = enemies.iter().map(|e| enemy_health(&app, *e)).sum();
        assert_eq!(total, 75.0);
    }

    #[test]
    fn projectile_follows_a_moving_target() {
        let mut app = test_app(&[]);
        let target = spawn_enemy(&mut app, 10, 0);
        spawn_projectile(&mut app, target, IVec2::new(10, 0), 5.0);
        run(&mut app, 1.0);
        app.world_mut().get_mut::<Enemy>(target).unwrap().position = IVec2::new(5, 4);
        run(&mut app, 1.0);
        assert_eq!(enemy_health(&app, target), 25.0);
    }

    #[test]
    fn projectile_despawns_where_its_target_died() {
        let mut app = test_app(&[]);
        let target = spawn_enemy(&mut app, 10, 0);
        let bystander = spawn_enemy(&mut app, 12, 0);
        let projectile = spawn_projectile(&mut app, target, IVec2::new(10, 0), 6.0);
        app.world_mut().despawn(target);

        run(&mut app, 1.0);
        assert!(app.world().get::<Despawn>(projectile).is_none());
        run(&mut app, 1.0);
        assert!(app.world().get::<Despawn>(projectile).is_some());
        assert_eq!(enemy_health(&app, bystander), 50.0);
    }

    #[test]
    fn expired_projectile_hits_nothing() {
        let mut app = test_app(&[]);
        let target = spawn_enemy(&mut app, 1, 0);
        let projectile = spawn_projectile(&mut app, target, IVec2::new(1, 0), 10.0);
        run(&mut app, 3.0);
        assert!(app.world().get::<Despawn>(projectile).is_some());
        assert_eq!(enemy_health(&app, target), 50.0);
    }

    #[test]
    fn enemy_drops_one_orb() {
        let mut app = test_app(&[]);
        let target = spawn_enemy(&mut app, 3, 0);
        for _ in 0..3 {
            spawn_projectile(&mut app, target, IVec2::new(3, 0), 1000.0);
        }
        run(&mut app, 1.0);
        run(&mut app, 1.0);
        assert_eq!(count::<Orb>(&mut app), 1);
        assert_eq!(app.world().resource::<KillCount>().enemies, 1);
    }

    #[test]
    fn boss_weak_spot_takes_more_damage_and_loot_drops_once() {
        let mut app = test_app(&[]);
        let head = IVec2::new(3, 0);
        let mut boss = Boss::new(head, BossType::Giant);
        boss.health = 50.0;
        let segments = boss.segments.len();
        let boss = app.world_mut().spawn(boss).id();

        spawn_projectile(&mut app, boss, head, 1000.0);
        run(&mut app, 1.0);
        assert_eq!(app.world().get::<Boss>(boss).unwrap().health, 5.0);

        for _ in 0..3 {
            spawn_projectile(&mut app, boss, head, 1000.0);
        }
        run(&mut app, 1.0);
        run(&mut app, 1.0);
        assert_eq!(count::<Orb>(&mut app), segments);
        assert_eq!(count::<UpgradeOrb>(&mut app), 1);
        assert_eq!(app.world().resource::<KillCount>().enemies, 1);
    }

    #[test]
    fn chained_projectile_hits_each_enemy_once() {
        let mut app = test_app(&[]);
        // the first two share a cell
        let enemies = [(5, 0), (5, 0), (5, 6), (5, 15)].map(|(x, y)| spawn_enemy(&mut app, x, y));
        let projectile = spawn_projectile(&mut app, enemies[0], IVec2::new(5, 0), 1000.0);
        app.world_mut()
            .get_mut::<Projectile>(projectile)
            .unwrap()
            .propagation
            .chains = 2;
        for _ in 0..5 {
            run(&mut app, 0.1);
        }
        assert_eq!(
            enemies.map(|enemy| enemy_health(&app, enemy)),
            [25.0, 25.0, 25.0, 50.0]
        );
        assert!(app.world().get::<Despawn>(projectile).is_some());
    }

    #[test]
    fn chained_projectile_hits_a_boss_once() {
        let mut app = test_app(&[]);
        let head = IVec2::new(5, 0);
        let boss = app.world_mut().spawn(Boss::new(head, BossType::Snake)).id();
        let projectile = spawn_projectile(&mut app, boss, head, 1000.0);
        app.world_mut()
            .get_mut::<Projectile>(projectile)
            .unwrap()
            .propagation
            .chains = 3;
        for _ in 0..5 {
            run(&mut app, 0.1);
        }
        // the snake was hit on its body, which it reaches first
        assert_eq!(app.world().get::<Boss>(boss).unwrap().health, 175.0);
    }

    #[test]
    fn chain_lightning_strikes_up_to_four_enemies() {
        let mut app = test_app(&[SpellId::ChainLightning]);
        let enemies = [10, 20, 30, 40, 50].map(|x| spawn_enemy(&mut app, x, 0));
        run(&mut app, 2.5);
        assert_eq!(
            enemies.map(|enemy| enemy_health(&app, enemy)),
            [30.0, 30.0, 30.0, 30.0, 50.0]
        );
        assert_eq!(player::<Arcanum>(&mut app).mana, 70.0);
        assert_eq!(count::<Bolt>(&mut app), 4);
        assert_eq!(count::<Despawn>(&mut app), 0);

        run(&mut app, 0.5);
        assert_eq!(count::<Despawn>(&mut app), 4);
    }

    #[test]
    fn chain_lightning_stops_when_nothing_is_in_range() {
        let mut app = test_app(&[SpellId::ChainLightning]);
        let far = spawn_enemy(&mut app, 31, 0);
        run(&mut app, 2.5);
        assert_eq!(player::<Arcanum>(&mut app).mana, 100.0);

        // near enough to cast, but the far enemy is too distant to chain to
        let near = spawn_enemy(&mut app, 10, 0);
        run(&mut app, FRAME);
        assert_eq!(enemy_health(&app, near), 30.0);
        assert_eq!(enemy_health(&app, far), 50.0);
    }

    fn spawn_exploding_projectile(app: &mut App, target: Entity, destination: IVec2) -> Entity {
        let projectile = spawn_projectile(app, target, destination, 1000.0);
        app.world_mut()
            .get_mut::<Projectile>(projectile)
            .unwrap()
            .on_impact = SpellId::Fireball.definition().on_impact;
        projectile
    }

    #[test]
    fn explosion_hits_everything_in_its_radius_once() {
        let mut app = test_app(&[]);
        let enemies = [(10, 0), (10, 3), (10, 4)].map(|(x, y)| spawn_enemy(&mut app, x, y));
        spawn_exploding_projectile(&mut app, enemies[0], IVec2::new(10, 0));
        for _ in 0..4 {
            run(&mut app, 0.05);
        }
        assert_eq!(
            enemies.map(|enemy| enemy_health(&app, enemy)),
            [15.0, 40.0, 50.0]
        );
        assert_eq!(count::<ActiveArea>(&mut app), 1);

        run(&mut app, 0.35);
        let area = app
            .world_mut()
            .query_filtered::<Entity, With<ActiveArea>>()
            .single(app.world())
            .unwrap();
        assert!(app.world().get::<Despawn>(area).is_some());
    }

    #[test]
    fn killing_hit_still_explodes() {
        let mut app = test_app(&[]);
        let target = spawn_enemy(&mut app, 10, 0);
        let neighbor = spawn_enemy(&mut app, 11, 0);
        app.world_mut().get_mut::<Enemy>(target).unwrap().health = 5.0;
        // the second projectile hits an enemy that just died, so it does nothing
        for _ in 0..2 {
            spawn_exploding_projectile(&mut app, target, IVec2::new(10, 0));
        }
        run(&mut app, 0.05);
        run(&mut app, 0.05);
        assert_eq!(count::<ActiveArea>(&mut app), 1);
        assert_eq!(enemy_health(&app, neighbor), 40.0);
    }

    #[test]
    fn chained_projectile_explodes_once() {
        let mut app = test_app(&[]);
        let first = spawn_enemy(&mut app, 5, 0);
        let second = spawn_enemy(&mut app, 5, 10);
        let projectile = spawn_exploding_projectile(&mut app, first, IVec2::new(5, 0));
        app.world_mut()
            .get_mut::<Projectile>(projectile)
            .unwrap()
            .propagation
            .chains = 1;
        for _ in 0..4 {
            run(&mut app, 0.05);
        }
        assert_eq!(enemy_health(&app, first), 15.0);
        assert_eq!(enemy_health(&app, second), 25.0);
        assert_eq!(count::<ActiveArea>(&mut app), 1);
    }

    #[test]
    fn explosion_hits_a_boss_once() {
        let mut app = test_app(&[]);
        let boss = app
            .world_mut()
            .spawn(Boss::new(IVec2::new(10, 0), BossType::Snake))
            .id();
        // covers several body segments, but not the head
        let GroundEffect::SpawnArea(area) = SpellId::Fireball.definition().on_impact.remove(0);
        app.world_mut()
            .spawn(ActiveArea::new(IVec2::new(4, 0), area));
        run(&mut app, FRAME);
        run(&mut app, FRAME);
        assert_eq!(app.world().get::<Boss>(boss).unwrap().health, 190.0);
    }
}
