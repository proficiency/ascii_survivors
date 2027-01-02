use bevy::prelude::*;

#[derive(Resource, Clone, Debug)]
pub struct PlayerModifiers {
    pub incoming_damage_multiplier: f32,
}

impl Default for PlayerModifiers {
    fn default() -> Self {
        Self {
            incoming_damage_multiplier: 1.0,
        }
    }
}
