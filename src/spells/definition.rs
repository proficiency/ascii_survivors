use bevy::prelude::*;

// implemented "base" spells
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpellId {
    Fireball,
    MagicMissile,
    ChainLightning,
}

#[derive(Debug, Clone)]
pub struct SpellDefinition {
    pub id: SpellId,
    pub trigger: SpellTrigger,
    pub mana_cost: f32,
    pub form: SpellForm,
    pub on_hit: Vec<HitEffect>,
    pub on_impact: Vec<GroundEffect>, // once per projectile or cast, on its first hit
    pub presentation: SpellPresentation,
}

#[derive(Debug, Clone)]
pub enum SpellTrigger {
    Cooldown(f32), // seconds
}

#[derive(Debug, Clone)]
pub enum SpellForm {
    Projectile {
        count: u8,
        speed: f32,    // cells per second
        lifetime: f32, // seconds
        targeting: SpellTargeting,
        propagation: Propagation,
    },
    // hits instantly, without a projectile
    Direct {
        range: f32, // cells
        targeting: SpellTargeting,
        propagation: Propagation,
    },
}

// how a hit continues to more targets
#[derive(Debug, Clone)]
pub struct Propagation {
    pub chains: u8,
    pub chain_range: f32, // cells
}

// todo: maybe the player can configure this once we add mouse-interactable UI?
#[derive(Debug, Clone, Copy)]
pub enum SpellTargeting {
    NearestEnemy, // bosses are priority targets
}

#[derive(Debug, Clone)]
pub enum HitEffect {
    Damage {
        amount: f32,
        damage_type: DamageType,
    },
}

// what happens at the location of a hit
#[derive(Debug, Clone)]
pub enum GroundEffect {
    SpawnArea(SpellArea),
}

// hits everything inside once, then stays visible for its duration
#[derive(Debug, Clone)]
pub struct SpellArea {
    pub radius: f32,   // cells
    pub duration: f32, // seconds
    pub on_hit: Vec<HitEffect>,
    pub style: AreaStyle,
    pub presentation: SpellPresentation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AreaStyle {
    Ring, // characters expanding outwards
    Glow, // lights up the background
}

// todo: no use until enemies have resistances/weaknesses
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageType {
    Fire,
    Arcane,
    Lightning,
}

// describes how the player perceives the spell
#[derive(Component, Debug, Clone)]
pub struct SpellPresentation {
    pub character: char,
    pub color: Color,
    pub sound: Option<&'static str>, // played once per cast or area
}
