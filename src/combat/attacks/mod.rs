use rand::rngs::SmallRng;

use crate::{combat::limiters::Limiter, simulation::entity::PlayerIndex, types::timers::Tick};

pub mod effects;
pub mod specs;
pub mod standard;

/// Per-attack context passed to every attack and special attack function.
pub struct AttackCtx<'a> {
    pub now: Tick,
    pub attacker: PlayerIndex,
    pub rng: &'a mut SmallRng,
    pub limiter: &'a Option<Box<dyn Limiter>>,
}

impl<'a> AttackCtx<'a> {
    pub fn new(
        now: Tick,
        attacker: PlayerIndex,
        rng: &'a mut SmallRng,
        limiter: &'a Option<Box<dyn Limiter>>,
    ) -> Self {
        Self {
            now,
            attacker,
            rng,
            limiter,
        }
    }
}
