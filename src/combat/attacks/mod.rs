use rand::rngs::SmallRng;

use crate::{simulation::entity::PlayerIndex, types::timers::Tick};

pub mod effects;
pub mod specs;
pub mod standard;

/// Per-attack context passed to every attack and special attack function.
pub struct AttackCtx<'a> {
    pub now: Tick,
    pub attacker: PlayerIndex,
    pub rng: &'a mut SmallRng,
}

impl<'a> AttackCtx<'a> {
    pub fn new(now: Tick, attacker: PlayerIndex, rng: &'a mut SmallRng) -> Self {
        Self { now, attacker, rng }
    }
}
