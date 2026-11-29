use rand::{Rng, rngs::SmallRng};

use crate::{
    combat::{attacks::standard::Hit, thralls::Thrall},
    types::monster::Monster,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PlayerIndex(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct NpcIndex(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntityIndex {
    Player(PlayerIndex),
    Npc(NpcIndex),
}

#[derive(Debug, Clone)]
pub struct ThrallNpc {
    pub variant: Thrall,
    pub owner: PlayerIndex,
    pub hit_delay: u32,
    pub max_hit: u32,
    pub next_attack_tick: u32,
}

impl ThrallNpc {
    pub fn new(variant: Thrall, owner: PlayerIndex) -> Self {
        let max_hit = match variant {
            Thrall::LesserMagic | Thrall::LesserMelee | Thrall::LesserRanged => 1,
            Thrall::SuperiorMagic | Thrall::SuperiorMelee | Thrall::SuperiorRanged => 2,
            Thrall::GreaterMagic | Thrall::GreaterMelee | Thrall::GreaterRanged => 3,
        };

        // Going off the wiki's description of attack delays, but it's probably more nuanced
        // than this. This is a decent default for now, I think, at least until I start adding
        // position/distance calculations.
        let hit_delay = match variant {
            Thrall::LesserMelee | Thrall::SuperiorMelee | Thrall::GreaterMelee => 0,
            Thrall::LesserMagic | Thrall::SuperiorMagic | Thrall::GreaterMagic => 1,
            Thrall::LesserRanged | Thrall::SuperiorRanged | Thrall::GreaterRanged => 2,
        };

        Self {
            variant,
            owner,
            hit_delay,
            max_hit,
            next_attack_tick: hit_delay,
        }
    }

    pub fn attack(&self, rng: &mut SmallRng) -> Hit {
        let damage = rng.random_range(0..=self.max_hit);
        Hit::accurate(damage)
    }
}

#[derive(Debug, Clone)]
pub enum Npc {
    Monster(Monster),
    Thrall(ThrallNpc),
}
