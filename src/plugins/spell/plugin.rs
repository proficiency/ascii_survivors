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
    }
}
