use bevy::prelude::*;

use super::casting::mana_regen_system;
use super::impact::SpellImpactEvent;
use super::systems::{SpellSet, spell_systems};
use crate::plugins::core::GameSet;
use crate::plugins::enemy::boss_ai;
use crate::plugins::rendering::SceneDrawSet;
use crate::plugins::world::portal_transition_system;
use crate::resources::GameState;

pub struct SpellPlugin;

impl Plugin for SpellPlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<SpellImpactEvent>().add_systems(
            Update,
            (mana_regen_system.before(SpellSet), spell_systems())
                .run_if(in_state(GameState::Game))
                .in_set(GameSet::Gameplay)
                .after(boss_ai)
                .after(portal_transition_system)
                .before(SceneDrawSet),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use std::time::Duration;

    use crate::events::AudioEvent;
    use crate::objects::{Enemy, PlayerBundle};
    use crate::resources::{AsciiGrid, CameraOffset, KillCount};
    use crate::spells::{Projectile, SpellId};

    #[test]
    fn spells_only_run_during_the_game_state() {
        let mut app = App::new();
        app.add_plugins((StatesPlugin, SpellPlugin))
            .insert_state(GameState::UpgradeSelection)
            .insert_resource(AsciiGrid {
                cell_size: Vec2::ONE,
                grid_size: UVec2::new(100, 60),
            })
            .init_resource::<CameraOffset>()
            .init_resource::<Time>()
            .init_resource::<KillCount>()
            .add_event::<AudioEvent>();

        let mut player = PlayerBundle::at_screen(IVec2::ZERO, IVec2::ZERO);
        player.arcanum.learn_spell(SpellId::Fireball);
        app.world_mut().spawn(player);
        app.world_mut().spawn(Enemy::new(IVec2::new(50, 0)));

        let mut cast_count = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(1.2));
            app.update();
            app.world_mut()
                .query::<&Projectile>()
                .iter(app.world())
                .count()
        };
        assert_eq!(cast_count(&mut app), 0);

        app.insert_state(GameState::Game);
        assert_eq!(cast_count(&mut app), 1);
    }
}
