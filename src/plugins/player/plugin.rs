use bevy::prelude::*;

use super::{level_up_system, player_movement};
use crate::objects::{
    orb_movement, process_orb_collection, process_upgrade_orb_collection, upgrade_orb_movement,
};
use crate::plugins::core::GameSet;
use crate::plugins::enemy::spawn_enemies;
use crate::plugins::spell::SpellSet;
use crate::plugins::world::{spawn_portal_after_survival, update_scene_lock};
use crate::resources::GameState;

pub struct PlayerMovementPlugin;
pub struct PlayerPlugin;

impl Plugin for PlayerMovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                player_movement
                    .run_if(in_state(GameState::Game))
                    .in_set(GameSet::Gameplay)
                    .after(update_scene_lock)
                    .after(spawn_portal_after_survival)
                    .before(spawn_enemies),
                orb_movement
                    .run_if(in_state(GameState::Game))
                    .in_set(GameSet::Gameplay)
                    .after(SpellSet),
                process_orb_collection
                    .run_if(in_state(GameState::Game))
                    .in_set(GameSet::Gameplay)
                    .after(orb_movement),
                upgrade_orb_movement
                    .run_if(in_state(GameState::Game))
                    .in_set(GameSet::Gameplay)
                    .after(SpellSet),
                process_upgrade_orb_collection
                    .run_if(in_state(GameState::Game))
                    .in_set(GameSet::Gameplay)
                    .after(upgrade_orb_movement),
            ),
        );
    }
}

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(PlayerMovementPlugin).add_systems(
            Update,
            level_up_system
                .run_if(in_state(GameState::Game))
                .in_set(GameSet::Gameplay)
                .after(process_orb_collection),
        );
    }
}
